//! `midia.*` (93.1): criar imagem, vídeo, voz e música com preço antes e teto de gasto por dia.
//!
//! `midia.preco` guarda uma cotação; `midia.criar` só aceita uma cotação guardada, então o que a
//! pessoa aprova (modelo, entrada e preço) é exatamente o que vai ao serviço. O teto é por tenant
//! e soma todos os bots.

pub mod fal;
pub mod livro;

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};

use crate::{
    arquivos, web, Cancelamento, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida,
};
use fal::{Fal, NaFila};
use livro::{formatar, hoje, Cotacao, Livro, Reserva};

const MAX_ARQUIVO: usize = 500 * 1024 * 1024;
const TENANT_LOCAL: &str = "local";
const TIPOS: [&str; 4] = ["imagem", "video", "voz", "musica"];

/// O livro abre na primeira chamada: montar o registro não cria arquivo.
struct Estado {
    casa: PathBuf,
    livro: OnceLock<Livro>,
}

impl Estado {
    fn livro(&self) -> Result<&Livro, String> {
        if let Some(l) = self.livro.get() {
            return Ok(l);
        }
        let aberto = Livro::abrir(&self.casa)?;
        Ok(self.livro.get_or_init(|| aberto))
    }

    /// Roda `f` no livro sem segurar o executor.
    async fn com<T: Send + 'static>(
        self: &Arc<Self>,
        f: impl FnOnce(&Livro) -> Result<T, String> + Send + 'static,
    ) -> Result<T, ErroFerramenta> {
        let eu = self.clone();
        no_disco(move || f(eu.livro()?)).await
    }
}

async fn no_disco<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, ErroFerramenta> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| ErroFerramenta::falhou(e.to_string()))?
        .map_err(ErroFerramenta::falhou)
}

pub fn ferramentas(casa: &Path, fal: Fal) -> Vec<Arc<dyn Ferramenta>> {
    let estado = Arc::new(Estado {
        casa: casa.to_path_buf(),
        livro: OnceLock::new(),
    });
    vec![
        Arc::new(PrecoMidia {
            perfil: Perfil::novo(
                "midia.preco",
                "Diz o preço de criar uma imagem, um vídeo, uma voz ou uma música, sem criar nem \
                 cobrar nada. Devolve o id da cotação, que midia.criar usa.",
                json!({
                    "type": "object",
                    "properties": {
                        "tipo": { "type": "string", "enum": TIPOS },
                        "modelo": { "type": "string", "description": "Modelo do fal.ai, por exemplo fal-ai/flux/dev." },
                        "entrada": { "type": "object", "description": "Campos do modelo, como prompt." }
                    },
                    "required": ["tipo", "modelo", "entrada"]
                }),
                Efeito::Rede,
            ),
            estado: estado.clone(),
            fal: fal.clone(),
        }),
        Arc::new(CriarMidia {
            // Dinheiro gasto não volta: com este efeito, o sim nunca vale para a conversa toda.
            perfil: Perfil::novo(
                "midia.criar",
                "Cria a imagem, o vídeo, a voz ou a música de uma cotação de midia.preco e guarda \
                 o arquivo na pasta midia do trabalho. É pago: a pessoa aprova cada criação.",
                json!({
                    "type": "object",
                    "properties": {
                        "cotacao": { "type": "string", "description": "O id que midia.preco devolveu." },
                        "nome": { "type": "string", "maxLength": 80, "description": "Nome do arquivo, sem a extensão." }
                    },
                    "required": ["cotacao"]
                }),
                Efeito::Irreversivel,
            )
            .com_aprovacao_obrigatoria(true)
            .com_tempo_limite(Duration::from_secs(1200)),
            estado,
            fal,
        }),
    ]
}

pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Vec<Arc<dyn Ferramenta>> {
    ferramentas(&zylos_pensar::casa_zylos(ambiente), Fal::default())
}

fn invalido(m: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(m.into())
}

fn texto<'a>(a: &'a Value, campo: &str) -> Result<&'a str, ErroFerramenta> {
    a.get(campo)
        .and_then(Value::as_str)
        .ok_or_else(|| invalido(format!("falta o campo {campo}")))
}

fn tenant(ctx: &Contexto) -> String {
    ctx.tenant.clone().unwrap_or_else(|| TENANT_LOCAL.into())
}

fn conferir_chave(ctx: &Contexto) -> Result<(), ErroFerramenta> {
    match ctx.segredos.valor(fal::CHAVE) {
        Some(_) => Ok(()),
        None => Err(ErroFerramenta::falhou(format!(
            "falta a chave do fal.ai; a pessoa cria a conta (o serviço é pago) e guarda a chave \
             com o nome {} em Preferências → Cofre",
            fal::CHAVE
        ))),
    }
}

struct PrecoMidia {
    perfil: Perfil,
    estado: Arc<Estado>,
    fal: Fal,
}

#[async_trait]
impl Ferramenta for PrecoMidia {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let tipo = texto(&a, "tipo")?.to_string();
        if !TIPOS.contains(&tipo.as_str()) {
            return Err(invalido(format!("tipo desconhecido: {tipo}")));
        }
        let modelo = texto(&a, "modelo")?.to_string();
        let entrada = a
            .get("entrada")
            .filter(|e| e.is_object())
            .cloned()
            .ok_or_else(|| invalido("entrada precisa ser um objeto com os campos do modelo"))?;
        conferir_chave(ctx)?;
        let preco = self.fal.preco(&modelo, &entrada, &ctx.segredos).await?;
        let tenant = tenant(ctx);
        let (cotacao, dia) = self
            .estado
            .com(move |l| {
                let c = l.cotar(&tenant, &tipo, &modelo, &entrada, preco)?;
                let dia = l.dia(&tenant, &hoje())?;
                Ok((c, dia))
            })
            .await?;
        let cabe = match preco.reserva() {
            Some(v) if dia.cabe(v) => "Cabe no teto de hoje.",
            Some(_) => "Passa do teto de hoje: a criação vai ser recusada.",
            None => "O serviço não diz quanto isto pode custar no máximo, então fica fora da conta do teto.",
        };
        Ok(Saida::texto(format!(
            "Preço: {}. {cabe} Gasto de hoje: US$ {} de US$ {}.\nCotação: {}\nNada foi criado nem \
             cobrado. Para criar, use midia.criar com esta cotação; a pessoa ainda precisa aprovar.",
            preco.texto(),
            formatar(dia.gasto_usd, 2),
            formatar(dia.teto_usd, 2),
            cotacao.id,
        ))
        .com_dados(json!({ "cotacao": cotacao.id, "preco": preco.texto() })))
    }
}

struct CriarMidia {
    perfil: Perfil,
    estado: Arc<Estado>,
    fal: Fal,
}

#[async_trait]
impl Ferramenta for CriarMidia {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn aprovacao_pelo_alvo(&self, a: &Value, _c: &Cancelamento) -> Option<String> {
        let id = a.get("cotacao")?.as_str()?.to_string();
        let (c, dia) = self
            .estado
            .com(move |l| {
                let Some(c) = l.cotacao(&id)? else {
                    return Ok(None);
                };
                let dia = l.dia(&c.tenant, &hoje())?;
                Ok(Some((c, dia)))
            })
            .await
            .ok()??;
        let aviso = match c.preco.reserva() {
            Some(_) => format!(
                "Hoje já foram US$ {} do teto de US$ {}.",
                formatar(dia.gasto_usd, 2),
                formatar(dia.teto_usd, 2)
            ),
            None => "O serviço não diz o preço máximo deste modelo: a cobrança pode ser de \
                     qualquer valor e não entra no teto."
                .to_string(),
        };
        let mut motivo = format!(
            "Criar {} com {}, preço: {}. {aviso}",
            c.tipo,
            c.modelo,
            c.preco.texto()
        );
        let pedido = ["prompt", "text"]
            .iter()
            .find_map(|k| c.entrada.get(k).and_then(Value::as_str));
        if let Some(p) = pedido {
            let trecho: String = p.chars().take(200).collect();
            motivo.push_str(&format!(" Pedido: \"{trecho}\""));
        }
        Some(motivo)
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let id = texto(&a, "cotacao")?.to_string();
        // Tudo o que pode falhar por configuração falha antes de gastar.
        conferir_chave(ctx)?;
        let raiz = arquivos::raiz(ctx)?;
        let meu = tenant(ctx);
        let c = self
            .estado
            .com(move |l| l.cotacao(&id))
            .await?
            .filter(|c| c.tenant == meu)
            .ok_or_else(|| {
                invalido(
                    "esta cotação não existe, venceu ou já foi usada; peça outra com midia.preco",
                )
            })?;
        let base = format!(
            "midia/{}-{}",
            nome_limpo(a.get("nome").and_then(Value::as_str), &c.tipo),
            c.id.get(..8).unwrap_or(&c.id)
        );
        arquivos::resolver(&raiz, &format!("{base}.json"))?;

        self.reservar(&c, ctx).await?;
        let na_fila = match self.fal.pedir(&c.modelo, &c.entrada, &ctx.segredos).await? {
            Ok(n) => n,
            Err(recusa) => {
                let id = c.id.clone();
                self.estado.com(move |l| l.devolver(&id)).await?;
                return Err(ErroFerramenta::falhou(format!(
                    "{recusa}. Nada foi criado, e o valor voltou ao teto."
                )));
            }
        };
        ctx.avisar(format!(
            "Pedido aceito pelo serviço ({}).",
            na_fila.request_id
        ));
        let resultado = self
            .fal
            .esperar(&na_fila, &ctx.segredos, &ctx.cancelar, &|t| ctx.avisar(t))
            .await?;
        self.guardar(&c, &na_fila, resultado, raiz, base).await
    }
}

impl CriarMidia {
    async fn reservar(&self, c: &Cotacao, ctx: &Contexto) -> Result<(), ErroFerramenta> {
        let bot = ctx.bot.clone().unwrap_or_default();
        let c2 = c.clone();
        match self
            .estado
            .com(move |l| l.reservar(&c2, &bot, &hoje()))
            .await?
        {
            Reserva::Feita => Ok(()),
            Reserva::JaUsada => Err(invalido(
                "esta cotação já foi usada; peça outra com midia.preco",
            )),
            Reserva::PassaDoTeto(dia) => Err(ErroFerramenta::Negada(format!(
                "este pedido ({}) passaria do teto de hoje: já foram US$ {} de US$ {}. Nada foi \
                 pedido ao serviço. Só a pessoa muda o teto, na tela Integrações.",
                c.preco.texto(),
                formatar(dia.gasto_usd, 2),
                formatar(dia.teto_usd, 2)
            ))),
        }
    }

    /// Baixa o que o serviço criou. A criação já foi cobrada: o que não baixar volta com o
    /// endereço, para a pessoa não perder o que pagou.
    async fn guardar(
        &self,
        c: &Cotacao,
        na_fila: &NaFila,
        resultado: Value,
        raiz: PathBuf,
        base: String,
    ) -> Result<Saida, ErroFerramenta> {
        let ficha = json!({
            "servico": "fal.ai",
            "modelo": c.modelo,
            "tipo": c.tipo,
            "pedido": c.entrada,
            "preco": c.preco.texto(),
            "custo_previsto_usd": c.preco.reserva(),
            "criado_em": chrono::Local::now().to_rfc3339(),
            "request_id": na_fila.request_id,
        });
        let op = web::OpcoesWeb {
            permitir_privados: self.fal.rede.permitir_privados,
            max_bytes: MAX_ARQUIVO,
            tempo_limite: Duration::from_secs(300),
            ..Default::default()
        };
        let mut salvos: Vec<String> = Vec::new();
        let mut falhas: Vec<String> = Vec::new();
        for url in fal::arquivos(&resultado) {
            let pagina = match web::baixar(&url, &op, MAX_ARQUIVO).await {
                Ok(p) if p.status == 200 => p,
                Ok(p) => {
                    falhas.push(format!("{url} (código {})", p.status));
                    continue;
                }
                Err(e) => {
                    falhas.push(format!("{url} ({e})"));
                    continue;
                }
            };
            let ordem = match salvos.len() {
                0 => String::new(),
                n => format!("-{}", n + 1),
            };
            let relativo = format!("{base}{ordem}.{}", extensao(&pagina.tipo, &url));
            // Já foi pago: se não der para gravar, a pessoa ainda recebe o endereço.
            if let Err(e) = gravar(&raiz, relativo.clone(), pagina.corpo).await {
                falhas.push(format!("{url} ({e})"));
                continue;
            }
            if let Err(e) = gravar(&raiz, format!("{relativo}.json"), bonito(&ficha)).await {
                falhas.push(format!("a ficha de {relativo} ({e})"));
            }
            salvos.push(relativo);
        }
        let mut t = if salvos.is_empty() {
            let mut inteira = ficha;
            inteira["resultado"] = resultado;
            let relativo = format!("{base}.json");
            let onde = match gravar(&raiz, relativo.clone(), bonito(&inteira)).await {
                Ok(()) => format!("A resposta está em {relativo}."),
                Err(e) => format!("A resposta também não foi guardada: {e}."),
            };
            format!("O serviço respondeu, mas nenhum arquivo foi guardado. {onde}")
        } else {
            format!("Criado em: {}.", salvos.join(", "))
        };
        t.push_str(&format!(" Preço previsto: {}.", c.preco.texto()));
        if !falhas.is_empty() {
            t.push_str(&format!(" Não consegui guardar: {}.", falhas.join(", ")));
        }
        Ok(Saida::texto(t).com_dados(json!({
            "arquivos": salvos,
            "custo_previsto_usd": c.preco.reserva(),
        })))
    }
}

fn bonito(v: &Value) -> Vec<u8> {
    format!("{v:#}").into_bytes()
}

async fn gravar(raiz: &Path, relativo: String, conteudo: Vec<u8>) -> Result<(), ErroFerramenta> {
    let p = arquivos::resolver(raiz, &relativo)?;
    no_disco(move || {
        if let Some(pasta) = p.parent() {
            std::fs::create_dir_all(pasta)
                .map_err(|e| format!("não consegui criar a pasta: {e}"))?;
        }
        arquivos::gravar(&p, &conteudo).map_err(|e| format!("não consegui gravar {relativo}: {e}"))
    })
    .await
}

fn nome_limpo(nome: Option<&str>, tipo: &str) -> String {
    let limpo: String = nome
        .unwrap_or_default()
        .chars()
        .take(80)
        .map(|c| {
            if c.is_alphanumeric() || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    match limpo.trim_matches('-') {
        "" => tipo.to_string(),
        n => n.to_string(),
    }
}

fn extensao(tipo: &str, url: &str) -> &'static str {
    const CONHECIDAS: [(&str, &str); 13] = [
        ("image/png", "png"),
        ("image/jpeg", "jpg"),
        ("image/webp", "webp"),
        ("image/gif", "gif"),
        ("image/svg+xml", "svg"),
        ("video/mp4", "mp4"),
        ("video/webm", "webm"),
        ("video/quicktime", "mov"),
        ("audio/mpeg", "mp3"),
        ("audio/wav", "wav"),
        ("audio/ogg", "ogg"),
        ("audio/flac", "flac"),
        ("audio/mp4", "m4a"),
    ];
    let tipo = tipo.split(';').next().unwrap_or_default().trim();
    let caminho = url.split(['?', '#']).next().unwrap_or_default();
    let do_url = caminho.rsplit_once('.').map(|(_, e)| e).unwrap_or_default();
    CONHECIDAS
        .iter()
        .find(|(t, _)| t.eq_ignore_ascii_case(tipo))
        .or_else(|| {
            CONHECIDAS
                .iter()
                .find(|(_, e)| e.eq_ignore_ascii_case(do_url))
        })
        .map_or("bin", |(_, e)| e)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nome_nao_sai_da_pasta() {
        assert_eq!(nome_limpo(Some("meu vídeo 1"), "video"), "meu-vídeo-1");
        assert_eq!(nome_limpo(Some("../../x"), "video"), "x");
        assert_eq!(nome_limpo(Some("..."), "video"), "video");
        assert_eq!(nome_limpo(None, "voz"), "voz");
    }

    #[test]
    fn extensao_pelo_tipo_e_pelo_endereco() {
        assert_eq!(extensao("video/mp4; charset=utf-8", "https://x/a"), "mp4");
        assert_eq!(
            extensao("application/octet-stream", "https://x/a.MP3?b=.exe"),
            "mp3"
        );
        assert_eq!(
            extensao("application/octet-stream", "https://x/a.exe"),
            "bin"
        );
    }
}
