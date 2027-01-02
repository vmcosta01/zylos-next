//! `juridico.contratos` e `juridico.acompanhar_contrato` (F99.6): os contratos já assinados que o
//! zylos acompanha. Cada regra guardada traz o trecho do contrato, conferido no arquivo; os avisos
//! saem no painel do dia.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use anyhow::{bail, Context as _, Result};
use async_trait::async_trait;
use chrono::NaiveDate;
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_ferramentas::arquivos::{raiz, resolver};
use zylos_ferramentas::normaliza::normalizar;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use zylos_juridico::cobertura::{lida_da_imagem, por_ler, LIDA_DA_IMAGEM};
use zylos_juridico::contrato_assinado::{Aviso, Contrato, Dados};

use crate::dia::guarda::trancar;
use crate::pje::estado::{gravar_json, ler_json, pasta_do_tenant};

const ARQUIVO: &str = "assinados.json";

fn pasta(casa: &Path, tenant: &str) -> PathBuf {
    pasta_do_tenant(casa, "contratos", tenant)
}

pub fn lista(casa: &Path, tenant: &str) -> Result<Vec<Contrato>> {
    Ok(ler_json(&pasta(casa, tenant).join(ARQUIVO))?.unwrap_or_default())
}

/// Os avisos de hoje de todos os contratos, o mais próximo primeiro.
pub fn avisos(casa: &Path, tenant: &str, hoje: NaiveDate) -> Result<Vec<Aviso>> {
    let contratos = lista(casa, tenant)?;
    let mut v: Vec<Aviso> = contratos.iter().flat_map(|c| c.avisos(hoje)).collect();
    v.sort_by_key(|a| a.data);
    Ok(v)
}

/// Lê, muda e grava sob a mesma trava. Se `f` falhar, nada é gravado.
fn mudar<T>(
    casa: &Path,
    tenant: &str,
    f: impl FnOnce(&mut Vec<Contrato>) -> Result<T>,
) -> Result<T> {
    let pasta = pasta(casa, tenant);
    let _trava = trancar(&pasta)?;
    let mut contratos = lista(casa, tenant)?;
    let r = f(&mut contratos)?;
    gravar_json(&pasta.join(ARQUIVO), &contratos)?;
    Ok(r)
}

fn achar(contratos: &mut [Contrato], id: u64) -> Result<&mut Contrato> {
    contratos.iter_mut().find(|c| c.id == id).with_context(|| {
        format!("não há contrato {id} acompanhado; para um contrato novo, mande `contrato` null")
    })
}

/// A pessoa resolveu o aviso. `false`: não há contrato com esse id.
pub fn resolver_aviso(casa: &Path, tenant: &str, id: u64, chave: &str) -> Result<bool> {
    mudar(casa, tenant, |cs| {
        let Some(c) = cs.iter_mut().find(|c| c.id == id) else {
            return Ok(false);
        };
        c.resolvidos.insert(chave.to_string());
        Ok(true)
    })
}

/// Quanto cada chamada lê das páginas em imagem; o resto fica para a próxima.
const LEITURA: Duration = Duration::from_secs(40);

/// O texto do contrato, sem acento nem quebra de linha, para achar os trechos, e se alguma página
/// dele foi lida da imagem.
fn texto_do_arquivo(caminho: &Path) -> Result<(String, bool)> {
    let extensao = caminho
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let texto = match extensao.as_str() {
        "pdf" => {
            let paginas = crate::pdf::paginas_lidas(caminho, LEITURA)?;
            if paginas.iter().any(|p| por_ler(p)) {
                bail!("o contrato tem muitas páginas em imagem, e a leitura ainda não acabou: chame de novo para continuar");
            }
            let da_imagem = paginas.iter().any(|p| lida_da_imagem(p));
            let texto = paginas.join("\n").replace(LIDA_DA_IMAGEM, "");
            return Ok((corrido(&texto), da_imagem));
        }
        "docx" => zylos_word::ler_texto(&std::fs::read(caminho)?).map_err(anyhow::Error::msg)?,
        "txt" | "md" => std::fs::read_to_string(caminho)?,
        _ => bail!("leio o contrato em .docx, .pdf, .txt ou .md"),
    };
    Ok((corrido(&texto), false))
}

fn corrido(t: &str) -> String {
    normalizar(t)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Deserialize)]
struct Args {
    acao: String,
    #[serde(default)]
    contrato: Option<u64>,
    #[serde(default)]
    arquivo: Option<String>,
    #[serde(default)]
    dados: Option<Dados>,
}

fn mexer(casa: &Path, ctx: &Contexto, a: Args) -> Result<String> {
    let tenant = crate::pje::tenant(ctx);
    let hoje = chrono::Local::now().date_naive();
    match a.acao.as_str() {
        "guardar" => {
            let dados = a.dados.context("falta o campo `dados`")?;
            let arquivo = a.arquivo.context("falta o campo `arquivo`")?;
            if let Some(p) = dados.problema() {
                bail!("{p}");
            }
            let (texto, da_imagem) = texto_do_arquivo(&resolver(&raiz(ctx)?, &arquivo)?)?;
            for (nome, trecho) in dados.trechos() {
                if !texto.contains(&corrido(trecho)) {
                    bail!("o trecho de {nome} não está no contrato: copie palavra por palavra");
                }
            }
            let por = format!("bot {}", ctx.bot.as_deref().unwrap_or("sem nome"));
            let c = mudar(casa, &tenant, |cs| {
                let novo = Contrato {
                    id: a
                        .contrato
                        .unwrap_or_else(|| cs.iter().map(|c| c.id).max().unwrap_or(0) + 1),
                    dados,
                    arquivo,
                    guardado_em: hoje,
                    por,
                    encerrado_em: None,
                    resolvidos: Default::default(),
                };
                if a.contrato.is_some() {
                    let antigo = achar(cs, novo.id)?;
                    // Corrigir uma regra não traz de volta o que já foi resolvido.
                    *antigo = Contrato {
                        guardado_em: antigo.guardado_em,
                        resolvidos: std::mem::take(&mut antigo.resolvidos),
                        ..novo.clone()
                    };
                } else {
                    cs.push(novo.clone());
                }
                Ok(novo)
            })?;
            let aviso = if da_imagem {
                "ATENÇÃO: o contrato é digitalizado e foi lido da imagem; confira datas e valores no original.\n"
            } else {
                ""
            };
            Ok(format!("guardado\n{aviso}{}", descrever(&c, hoje)))
        }
        "encerrar" => {
            let id = a.contrato.context("falta o campo `contrato`")?;
            mudar(casa, &tenant, |cs| {
                achar(cs, id)?.encerrado_em = Some(hoje);
                Ok(())
            })?;
            Ok(format!("contrato {id} encerrado: não avisa mais"))
        }
        outra => bail!("ação desconhecida: {outra}"),
    }
}

fn br(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

fn descrever(c: &Contrato, hoje: NaiveDate) -> String {
    let d = &c.dados;
    let mut t = format!("contrato {}: {}, com {}", c.id, d.titulo, d.outra_parte);
    if let Some(f) = c.encerrado_em {
        return format!("{t} (encerrado em {})\n", br(f));
    }
    if let Some(f) = d.fim {
        t.push_str(&format!("; vigência até {}", br(f)));
    }
    if let Some(m) = d.renova_meses {
        t.push_str(&format!("; renova sozinho por {m} meses"));
    }
    if let Some(n) = d.aviso_dias {
        t.push_str(&format!("; aviso prévio de {n} dias"));
    }
    t.push('\n');
    for o in &d.obrigacoes {
        let vez = match o.cada_meses {
            Some(m) => format!("a cada {m} meses, desde {}", br(o.primeira)),
            None => format!("em {}", br(o.primeira)),
        };
        t.push_str(&format!("  obrigação: {}, {vez}\n", o.descricao));
    }
    for a in c.avisos(hoje) {
        t.push_str(&format!("  AVISO: {}\n", a.motivo));
    }
    t
}

/// `juridico.contratos`.
pub struct Contratos {
    casa: PathBuf,
}

impl Contratos {
    pub fn novo(casa: PathBuf) -> Self {
        Self { casa }
    }
}

#[async_trait]
impl Ferramenta for Contratos {
    fn perfil(&self) -> &Perfil {
        static P: OnceLock<Perfil> = OnceLock::new();
        P.get_or_init(|| {
            Perfil::novo(
                "juridico.contratos",
                "Lista os contratos já assinados que o zylos acompanha: vigência, renovação automática, aviso prévio, obrigações e os avisos de hoje.",
                json!({"type": "object", "properties": {}, "additionalProperties": false}),
                Efeito::Leitura,
            )
        })
    }

    async fn executar(&self, _args: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let (casa, tenant) = (self.casa.clone(), crate::pje::tenant(ctx));
        let contratos = tokio::task::spawn_blocking(move || lista(&casa, &tenant))
            .await
            .map_err(|e| ErroFerramenta::falhou(e.to_string()))?
            .map_err(|e| ErroFerramenta::falhou(format!("{e:#}")))?;
        let hoje = chrono::Local::now().date_naive();
        let t: String = contratos.iter().map(|c| descrever(c, hoje)).collect();
        Ok(Saida::texto(if t.is_empty() {
            "Nenhum contrato acompanhado.".into()
        } else {
            t
        }))
    }
}

/// `juridico.acompanhar_contrato`.
pub struct AcompanharContrato {
    casa: PathBuf,
}

impl AcompanharContrato {
    pub fn novo(casa: PathBuf) -> Self {
        Self { casa }
    }
}

#[async_trait]
impl Ferramenta for AcompanharContrato {
    fn perfil(&self) -> &Perfil {
        static P: OnceLock<Perfil> = OnceLock::new();
        P.get_or_init(|| {
            // Tudo obrigatório, com null para o que o contrato não diz: o servidor do modelo
            // local só deixa escrever campo opcional na ordem do esquema, e o que o modelo pulava
            // não tinha mais como entrar.
            let ou_null = |tipo: &str, d: &str| {
                json!({"type": [tipo, "null"], "description": format!("{d}; null se o contrato não diz")})
            };
            let trecho = |regra: &str| {
                ou_null("string", &format!("trecho do contrato que diz {regra}, palavra por palavra"))
            };
            Perfil::novo(
                "juridico.acompanhar_contrato",
                "Passa a acompanhar um contrato já assinado: o painel do dia avisa do fim, da renovação automática, do aviso prévio e das obrigações. Leia o contrato antes e mande só o que ele diz, com o trecho exato de cada regra; o que não estiver no arquivo é recusado. Com `contrato`, corrige um já guardado.",
                json!({
                    "type": "object",
                    "properties": {
                        "acao": {"type": "string", "enum": ["guardar", "encerrar"]},
                        "contrato": {"type": ["integer", "null"], "minimum": 1, "description": "id de um contrato já acompanhado, para corrigir ou encerrar; null quando o contrato é novo"},
                        "arquivo": {"type": ["string", "null"], "description": "o contrato na pasta de trabalho: .docx, .pdf, .txt ou .md; null para encerrar"},
                        "dados": {
                            "type": ["object", "null"],
                            "description": "o que o contrato diz; null para encerrar",
                            "properties": {
                                "titulo": {"type": "string", "description": "do que é o contrato"},
                                "outra_parte": {"type": "string"},
                                "fim": ou_null("string", "último dia da vigência, AAAA-MM-DD"),
                                "fim_trecho": trecho("o fim"),
                                "renova_meses": ou_null("integer", "por quantos meses renova sozinho"),
                                "renova_trecho": trecho("a renovação"),
                                "aviso_dias": ou_null("integer", "dias corridos antes do fim para avisar que não quer renovar"),
                                "aviso_trecho": trecho("o aviso prévio"),
                                "obrigacoes": {
                                    "type": "array",
                                    "maxItems": 30,
                                    "description": "o que tem data para ser feito: entrega, certidão, reajuste; lista vazia se não há",
                                    "items": {
                                        "type": "object",
                                        "properties": {
                                            "descricao": {"type": "string"},
                                            "primeira": {"type": "string", "description": "a primeira data, AAAA-MM-DD"},
                                            "cada_meses": {"type": ["integer", "null"], "description": "de quantos em quantos meses; null se é uma vez só"},
                                            "trecho": {"type": "string", "description": "trecho do contrato que diz isto, palavra por palavra"}
                                        },
                                        "required": ["descricao", "primeira", "cada_meses", "trecho"],
                                        "additionalProperties": false
                                    }
                                }
                            },
                            "required": [
                                "titulo", "outra_parte", "fim", "fim_trecho", "renova_meses",
                                "renova_trecho", "aviso_dias", "aviso_trecho", "obrigacoes"
                            ],
                            "additionalProperties": false
                        }
                    },
                    "required": ["acao", "arquivo", "contrato", "dados"],
                    "additionalProperties": false
                }),
                Efeito::EscritaLocal,
            )
            .com_aprovacao_obrigatoria(true)
            .com_tempo_limite(Duration::from_secs(60))
        })
    }

    async fn executar(&self, args: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let a: Args = serde_json::from_value(args)
            .map_err(|e| ErroFerramenta::ArgumentosInvalidos(e.to_string()))?;
        let (casa, ctx) = (self.casa.clone(), ctx.clone());
        tokio::task::spawn_blocking(move || mexer(&casa, &ctx, a))
            .await
            .map_err(|e| ErroFerramenta::falhou(e.to_string()))?
            .map(Saida::texto)
            .map_err(|e| ErroFerramenta::falhou(format!("{e:#}")))
    }
}
