use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

use async_trait::async_trait;
use chrono::NaiveDate;
use serde_json::{json, Value};
use tokio::task;

use zylos_ferramentas::arquivos::{raiz, resolver};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use zylos_juridico::pasta_protocolo::{Dados, Papel, Protocolo, Situacao};

use zylos_juridico::conferencia_pje::{Achado, Gravidade};

use super::guarda::{Guarda, Novo};

pub struct Protocolar {
    casa: PathBuf,
}

impl Protocolar {
    pub fn nova(casa: PathBuf) -> Self {
        Self { casa }
    }
}

fn texto_acao(acao: &str) -> Result<&'static str, ErroFerramenta> {
    match acao {
        "criar" => Ok("criar"),
        "juntar" => Ok("juntar"),
        "retirar" => Ok("retirar"),
        "ver" => Ok("ver"),
        "listar" => Ok("listar"),
        outro => Err(ErroFerramenta::ArgumentosInvalidos(format!(
            "ação desconhecida: {outro}. Use criar, juntar, retirar, ver ou listar."
        ))),
    }
}

fn campo_texto(argumentos: &Value, nome: &str) -> Result<String, ErroFerramenta> {
    match argumentos.get(nome).and_then(Value::as_str) {
        Some(v) if !v.trim().is_empty() => Ok(v.trim().to_string()),
        _ => Err(ErroFerramenta::ArgumentosInvalidos(format!(
            "campo obrigatório ausente ou vazio: {nome}"
        ))),
    }
}

fn campo_id(argumentos: &Value) -> Result<String, ErroFerramenta> {
    campo_texto(argumentos, "id")
}

fn campo_booleano(argumentos: &Value, nome: &str, padrao: bool) -> Result<bool, ErroFerramenta> {
    match argumentos.get(nome) {
        None => Ok(padrao),
        Some(Value::Bool(v)) => Ok(*v),
        Some(_) => Err(ErroFerramenta::ArgumentosInvalidos(format!(
            "campo {nome} deve ser verdadeiro ou falso"
        ))),
    }
}

fn campo_partes(argumentos: &Value) -> Result<Vec<String>, ErroFerramenta> {
    match argumentos.get("partes") {
        None => Ok(Vec::new()),
        Some(Value::Array(itens)) => {
            let mut nomes = Vec::new();
            for item in itens {
                match item.as_str() {
                    Some(n) if !n.trim().is_empty() => nomes.push(n.trim().to_string()),
                    _ => {
                        return Err(ErroFerramenta::ArgumentosInvalidos(
                            "partes deve ser uma lista de nomes não vazios".to_string(),
                        ));
                    }
                }
            }
            Ok(nomes)
        }
        Some(_) => Err(ErroFerramenta::ArgumentosInvalidos(
            "partes deve ser uma lista de nomes".to_string(),
        )),
    }
}

fn campo_prazo(argumentos: &Value) -> Result<Option<NaiveDate>, ErroFerramenta> {
    match argumentos.get("prazo") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => match NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d") {
            Ok(d) => Ok(Some(d)),
            Err(_) => Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "prazo deve ser uma data no formato AAAA-MM-DD: {s}"
            ))),
        },
        Some(_) => Err(ErroFerramenta::ArgumentosInvalidos(
            "prazo deve ser uma data no formato AAAA-MM-DD".to_string(),
        )),
    }
}

fn campo_grau(argumentos: &Value) -> Result<u8, ErroFerramenta> {
    match argumentos.get("grau").and_then(Value::as_u64) {
        Some(1) => Ok(1),
        Some(2) => Ok(2),
        _ => Err(ErroFerramenta::ArgumentosInvalidos(
            "grau deve ser 1 ou 2".to_string(),
        )),
    }
}

fn campo_papel(argumentos: &Value) -> Result<Papel, ErroFerramenta> {
    match argumentos.get("papel").and_then(Value::as_str) {
        Some("peticao") => Ok(Papel::Peticao),
        Some("anexo") => Ok(Papel::Anexo),
        _ => Err(ErroFerramenta::ArgumentosInvalidos(
            "papel deve ser peticao ou anexo".to_string(),
        )),
    }
}

fn campo_arquivo_id(argumentos: &Value) -> Result<u32, ErroFerramenta> {
    match argumentos.get("arquivo_id").and_then(Value::as_u64) {
        Some(v) if v <= u32::MAX as u64 => Ok(v as u32),
        _ => Err(ErroFerramenta::ArgumentosInvalidos(
            "arquivo_id deve ser um número inteiro".to_string(),
        )),
    }
}

fn resumo_arquivo(a: &zylos_juridico::pasta_protocolo::Arquivo) -> String {
    let papel = match a.papel {
        Papel::Peticao => "petição",
        Papel::Anexo => "anexo",
    };
    let especie = match a.especie {
        zylos_juridico::pasta_protocolo::Especie::Pdf => "PDF",
        zylos_juridico::pasta_protocolo::Especie::Audio => "áudio",
        zylos_juridico::pasta_protocolo::Especie::Video => "vídeo",
    };
    let mut linha = format!(
        "- #{id} {papel} ({especie}) {nome} — {tipo} — {bytes} bytes — sha256 {sha}",
        id = a.id,
        nome = a.nome_original,
        tipo = a.tipo_documento,
        bytes = a.bytes,
        sha = a.sha256,
    );
    if !a.partes.is_empty() {
        linha.push_str(&format!(" — {} parte(s)", a.partes.len()));
    }
    for aviso in &a.avisos {
        linha.push_str(&format!("\n    aviso: {aviso}"));
    }
    linha
}

fn texto_situacao(situacao: Situacao) -> &'static str {
    match situacao {
        Situacao::Preparando => "preparando",
        Situacao::Conferido => "conferido",
        Situacao::NaoConfirmado => "não confirmado",
        Situacao::Protocolado => "protocolado",
    }
}

fn texto_ver(p: &Protocolo, achados: &[Achado]) -> String {
    let mut s = format!(
        "Protocolo {id} — situação: {situacao}\n",
        id = p.id,
        situacao = texto_situacao(p.situacao),
    );
    s.push_str(&format!(
        "Processo: {numero} (grau {grau})\nRepresentado: {rep}\n",
        numero = p.dados.numero,
        grau = p.dados.grau,
        rep = p.dados.representado,
    ));
    if !p.dados.partes.is_empty() {
        s.push_str(&format!("Partes: {}\n", p.dados.partes.join(", ")));
    }
    match p.dados.prazo {
        Some(d) => s.push_str(&format!("Prazo: {}\n", d.format("%d/%m/%Y"))),
        None => {
            if p.dados.sem_prazo {
                s.push_str("Prazo: sem prazo\n");
            } else {
                s.push_str("Prazo: não informado\n");
            }
        }
    }
    if p.dados.procuracao_nos_autos {
        s.push_str("Procuração nos autos: sim\n");
    }
    if p.dados.gratuidade {
        s.push_str("Gratuidade: sim\n");
    }
    if p.arquivos.is_empty() {
        s.push_str("Arquivos: nenhum ainda.\n");
    } else {
        s.push_str("Arquivos:\n");
        for a in &p.arquivos {
            s.push_str(&resumo_arquivo(a));
            s.push('\n');
        }
    }
    if achados.is_empty() {
        s.push_str("Achados da conferência: nenhum.\n");
    } else {
        s.push_str("Achados da conferência:\n");
        for a in achados {
            let gravidade = match a.gravidade {
                Gravidade::Impede => "impede",
                Gravidade::Atencao => "atenção",
            };
            s.push_str(&format!("- [{gravidade}] {}\n", a.texto));
        }
    }
    s.push_str("A pessoa confere e protocola na aba Protocolos.\n");
    s
}

fn texto_listar(protocolos: &[Protocolo]) -> String {
    if protocolos.is_empty() {
        return "Nenhum protocolo ainda. A pessoa confere e protocola na aba Protocolos.\n"
            .to_string();
    }
    let mut s = String::new();
    for p in protocolos {
        s.push_str(&format!(
            "- {id} — {numero} — {situacao} — {n} arquivo(s)\n",
            id = p.id,
            numero = p.dados.numero,
            situacao = texto_situacao(p.situacao),
            n = p.arquivos.len(),
        ));
    }
    s.push_str("A pessoa confere e protocola na aba Protocolos.\n");
    s
}

#[async_trait]
impl Ferramenta for Protocolar {
    fn perfil(&self) -> &Perfil {
        static P: OnceLock<Perfil> = OnceLock::new();
        P.get_or_init(|| {
            Perfil::novo(
                "juridico.protocolo",
                "Monta e consulta pastas de protocolo do PJe. \
 O bot não confere, não envia e não confirma recibo: \
 isso é feito pela pessoa na aba Protocolos.",
                json!({
                                  "type": "object",
                                  "additionalProperties": false,
                                  "properties": {
                                      "acao": {
                "type": "string",
                "enum": ["criar", "juntar", "retirar", "ver", "listar"]
                },
                                      "numero": { "type": "string" },
                                      "grau": { "type": "integer", "enum": [1, 2] },
                                      "representado": { "type": "string" },
                                      "partes": { "type": "array", "items": { "type": "string" } },
                                      "prazo": { "type": "string", "format": "date" },
                                      "sem_prazo": { "type": "boolean" },
                                      "procuracao_nos_autos": { "type": "boolean" },
                                      "gratuidade": { "type": "boolean" },
                                      "id": { "type": "string" },
                                      "papel": { "type": "string", "enum": ["peticao", "anexo"] },
                                      "arquivo": { "type": "string" },
                                      "tipo_documento": { "type": "string" },
                                      "descricao": { "type": "string" },
                                      "arquivo_id": { "type": "integer" }
                                  },
                                  "required": ["acao"]
                              }),
                Efeito::EscritaLocal,
            )
            .com_tempo_limite(Duration::from_secs(300))
        })
    }

    async fn executar(&self, argumentos: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let acao = match argumentos.get("acao").and_then(Value::as_str) {
            Some(v) => texto_acao(v)?,
            None => {
                return Err(ErroFerramenta::ArgumentosInvalidos(
                    "campo obrigatório ausente: acao".to_string(),
                ));
            }
        };
        let casa = self.casa.clone();
        let tenant = ctx.tenant.clone().unwrap_or_else(|| "local".to_string());
        let raiz = raiz(ctx)?;
        let resultado = task::spawn_blocking(move || -> Result<String, ErroFerramenta> {
            let guarda = Guarda::novo(&casa, &tenant);
            match acao {
                "criar" => {
                    let numero = campo_texto(&argumentos, "numero")?;
                    let grau = campo_grau(&argumentos)?;
                    let representado = campo_texto(&argumentos, "representado")?;
                    let partes = campo_partes(&argumentos)?;
                    let prazo = campo_prazo(&argumentos)?;
                    let sem_prazo = campo_booleano(&argumentos, "sem_prazo", false)?;
                    let procuracao_nos_autos =
                        campo_booleano(&argumentos, "procuracao_nos_autos", false)?;
                    let gratuidade = campo_booleano(&argumentos, "gratuidade", false)?;
                    let dados = Dados {
                        numero,
                        grau,
                        representado,
                        partes,
                        prazo,
                        sem_prazo,
                        procuracao_nos_autos,
                        gratuidade,
                    };
                    let p = guarda.criar("bot", dados).map_err(|e| {
                        ErroFerramenta::falhou(format!("não foi possível criar o protocolo: {e}"))
                    })?;
                    Ok(format!(
                        "Protocolo criado: {id}\n\
 A pessoa confere e protocola na aba Protocolos.\n",
                        id = p.id
                    ))
                }
                "juntar" => {
                    let id = campo_id(&argumentos)?;
                    let papel = campo_papel(&argumentos)?;
                    let caminho_relativo = campo_texto(&argumentos, "arquivo")?;
                    let tipo_documento = campo_texto(&argumentos, "tipo_documento")?;
                    let descricao = campo_texto(&argumentos, "descricao")?;
                    let caminho = resolver(&raiz, &caminho_relativo)?;
                    let bytes = std::fs::read(&caminho).map_err(|e| {
                        ErroFerramenta::falhou(format!(
                            "não foi possível ler o arquivo {caminho_relativo}: {e}"
                        ))
                    })?;
                    let nome = caminho
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| caminho_relativo.clone());
                    guarda
                        .juntar(
                            &id,
                            "bot",
                            Novo {
                                papel,
                                tipo_documento,
                                descricao,
                                nome,
                                bytes,
                            },
                        )
                        .map_err(|e| {
                            ErroFerramenta::falhou(format!(
                                "não foi possível juntar o arquivo: {e}"
                            ))
                        })?;
                    Ok(format!(
                        "Arquivo juntado ao protocolo {id}.\n\
 A pessoa confere e protocola na aba Protocolos.\n"
                    ))
                }
                "retirar" => {
                    let id = campo_id(&argumentos)?;
                    let arquivo_id = campo_arquivo_id(&argumentos)?;
                    guarda.retirar(&id, "bot", arquivo_id).map_err(|e| {
                        ErroFerramenta::falhou(format!("não foi possível retirar o arquivo: {e}"))
                    })?;
                    Ok(format!(
                        "Arquivo #{arquivo_id} retirado do protocolo {id}.\n\
 A pessoa confere e protocola na aba Protocolos.\n"
                    ))
                }
                "ver" => {
                    let id = campo_id(&argumentos)?;
                    let p = guarda.abrir(&id).map_err(|e| {
                        ErroFerramenta::falhou(format!("não foi possível abrir o protocolo: {e}"))
                    })?;
                    let hoje = chrono::Local::now().date_naive();
                    let achados = guarda.achados(&p, hoje).map_err(|e| {
                        ErroFerramenta::falhou(format!("não foi possível conferir: {e}"))
                    })?;
                    Ok(texto_ver(&p, &achados))
                }
                "listar" => {
                    let lista = guarda.listar().map_err(|e| {
                        ErroFerramenta::falhou(format!(
                            "não foi possível listar os protocolos: {e}"
                        ))
                    })?;
                    Ok(texto_listar(&lista))
                }
                _ => Err(ErroFerramenta::ArgumentosInvalidos(
                    "ação desconhecida".to_string(),
                )),
            }
        })
        .await
        .map_err(|e| ErroFerramenta::falhou(format!("falha ao executar a ferramenta: {e}")))?;
        Ok(Saida::texto(resultado?))
    }
}
