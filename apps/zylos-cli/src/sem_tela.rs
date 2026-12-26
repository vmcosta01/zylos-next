//! Modo sem tela (F37.20): `zylos -p "pedido" --bot nome` para scripts e CI.
//!
//! Dá a tarefa ao bot pelo gateway, acompanha sem perguntar nada no terminal e imprime:
//! - `--saida texto` (padrão): só a resposta final em stdout;
//! - `--saida json`: um objeto com estado, resposta, `resposta_estruturada`, gasto e erro;
//! - `--saida fluxo`: uma linha JSON por mensagem nova e uma linha `{"tipo":"fim",...}`.
//!
//! O código de saída é fixo (veja [`codigo_saida`]): 0 concluiu, 1 falhou, 2 parou à espera de
//! uma pessoa, 3 bateu num limite (passos, tempo ou dólar), 4 cancelada, 5 erro de uso ou de
//! conexão.

use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result};
use serde_json::{json, Value};

use crate::executar::{linhas_da_mensagem, resumo_da_execucao, texto_das_partes};

pub const OK: i32 = 0;
pub const FALHOU: i32 = 1;
pub const PRECISA_PESSOA: i32 = 2;
pub const LIMITE: i32 = 3;
pub const CANCELADA: i32 = 4;
pub const ERRO_USO: i32 = 5;

const INTERVALO: Duration = Duration::from_millis(400);

/// Como imprimir o resultado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Saida {
    Texto,
    Json,
    Fluxo,
}

/// O pedido sem tela, como veio da linha de comando.
#[derive(Debug, Clone, Default)]
pub struct Opcoes {
    pub pedido: String,
    pub bot: Option<String>,
    pub esquema: Option<PathBuf>,
    pub max_usd: Option<f64>,
    pub max_passos: Option<u32>,
    pub max_segundos: Option<u64>,
    pub modo: Option<String>,
    pub modelo: Option<String>,
    pub objetivo: Option<String>,
    /// Modo rápido/prioridade do provedor (F37.25); `None` = o do bot.
    pub rapido: Option<bool>,
}

/// O código de saída de uma execução que parou (pelo JSON de `GET /execucoes/:id`).
pub fn codigo_saida(e: &Value) -> Option<i32> {
    Some(match e["estado"].as_str()? {
        "concluida" => OK,
        "cancelada" => CANCELADA,
        "aguardando_aprovacao" | "aguardando_resposta" | "travada" => PRECISA_PESSOA,
        "falhou" => match e["motivo_fim"].as_str() {
            Some("limite_passos" | "limite_tempo" | "orcamento") => LIMITE,
            _ => FALHOU,
        },
        "pendente" | "rodando" => return None,
        // Estado que esta versão não conhece: não fica esperando para sempre.
        _ => FALHOU,
    })
}

/// O corpo de `POST /bots/:nome/executar`.
pub fn corpo(o: &Opcoes, esquema: Option<Value>) -> Value {
    let mut c = json!({ "tarefa": o.pedido });
    let mut limites = serde_json::Map::new();
    if let Some(v) = o.max_usd {
        limites.insert("max_custo_usd".into(), json!(v));
    }
    if let Some(v) = o.max_passos {
        limites.insert("max_passos".into(), json!(v));
    }
    if let Some(v) = o.max_segundos {
        limites.insert("max_segundos".into(), json!(v));
    }
    if !limites.is_empty() {
        c["limites"] = Value::Object(limites);
    }
    for (k, v) in [
        ("modo", &o.modo),
        ("modelo", &o.modelo),
        ("objetivo", &o.objetivo),
    ] {
        if let Some(v) = v {
            c[k] = json!(v);
        }
    }
    if let Some(r) = o.rapido {
        c["rapido"] = json!(r);
    }
    if let Some(e) = esquema {
        c["formato"] = e;
    }
    let marca = std::env::var(zylos_processos::ninhada::VARIAVEL).ok();
    com_origem(c, zylos_processos::ninhada::atual(marca.as_deref()))
}

/// Marca a origem no corpo: subagente só quando a marca aponta para um ancestral.
fn com_origem(mut c: Value, sessao: zylos_processos::ninhada::Sessao) -> Value {
    if sessao.aninhada() {
        c["aninhada"] = json!(true);
    }
    c
}

/// Lê o pedido: `-` (ou vazio) lê da entrada padrão.
fn ler_pedido(p: &str) -> Result<String> {
    if p != "-" {
        return Ok(p.to_string());
    }
    let mut s = String::new();
    std::io::stdin()
        .read_to_string(&mut s)
        .context("não deu para ler o pedido da entrada padrão")?;
    Ok(s)
}

/// Roda e devolve o código de saída. Erros de uso e de conexão viram [`ERRO_USO`].
pub async fn rodar(base: &str, o: Opcoes, saida: Saida) -> i32 {
    match rodar_ou_erro(base, o, saida).await {
        Ok(c) => c,
        Err(e) => {
            if saida == Saida::Texto {
                eprintln!("erro: {e:#}");
            } else {
                println!(
                    "{}",
                    json!({"tipo": "erro", "estado": "erro", "erro": format!("{e:#}")})
                );
            }
            ERRO_USO
        }
    }
}

async fn rodar_ou_erro(base: &str, mut o: Opcoes, saida: Saida) -> Result<i32> {
    let bot = o
        .bot
        .clone()
        .or_else(|| std::env::var("ZYLOS_BOT").ok())
        .filter(|b| !b.is_empty())
        .context("diga o bot com --bot (ou ZYLOS_BOT)")?;
    o.pedido = ler_pedido(&o.pedido)?;
    anyhow::ensure!(!o.pedido.trim().is_empty(), "o pedido está vazio");
    let esquema = match &o.esquema {
        Some(p) => Some(
            serde_json::from_str::<Value>(
                &std::fs::read_to_string(p)
                    .with_context(|| format!("não deu para ler {}", p.display()))?,
            )
            .with_context(|| format!("{} não é JSON", p.display()))?,
        ),
        None => None,
    };
    let c = crate::http::cliente(Duration::from_secs(60))?;
    let url = |caminho: &str| format!("{}/api/v1/{caminho}", base.trim_end_matches('/'));
    let r = c
        .post(url(&format!("bots/{bot}/executar")))
        .json(&corpo(&o, esquema))
        .send()
        .await
        .context("não deu para falar com o gateway")?;
    let status = r.status();
    let v: Value = r.json().await.unwrap_or(Value::Null);
    anyhow::ensure!(
        status.is_success(),
        "HTTP {status}: {}",
        v["detail"]
            .as_str()
            .or_else(|| v["error"].as_str())
            .or_else(|| v["title"].as_str())
            .unwrap_or("")
    );
    let id = v["execucao_id"]
        .as_str()
        .context("o gateway não devolveu execucao_id")?
        .to_string();
    if saida == Saida::Fluxo {
        println!("{}", json!({"tipo": "inicio", "id": id, "bot": bot}));
    }
    let mut vistas = 0usize;
    // Teto no cliente também: se o gateway não parar no tempo pedido, a CLI não fica presa.
    let prazo = o
        .max_segundos
        .map(|s| tokio::time::Instant::now() + Duration::from_secs(s.saturating_add(60)));
    loop {
        if prazo.is_some_and(|p| tokio::time::Instant::now() >= p) {
            let e = json!({"tipo": "fim", "id": id, "estado": "rodando", "erro": "passou do --max-segundos sem o gateway encerrar", "codigo_saida": LIMITE});
            match saida {
                Saida::Texto => {
                    eprintln!("execução {id}: passou do --max-segundos sem o gateway encerrar")
                }
                _ => println!("{e}"),
            }
            return Ok(LIMITE);
        }
        let r = c
            .get(url(&format!("execucoes/{id}")))
            .send()
            .await
            .context("não deu para falar com o gateway")?;
        anyhow::ensure!(r.status().is_success(), "HTTP {}", r.status());
        let e: Value = r.json().await.context("resposta ilegível do gateway")?;
        let msgs = e["mensagens"].as_array().cloned().unwrap_or_default();
        if saida == Saida::Fluxo {
            for m in msgs.iter().skip(vistas) {
                println!(
                    "{}",
                    json!({"tipo": "mensagem", "papel": m["papel"].as_str().or_else(|| m["tipo"].as_str()), "texto": texto_das_partes(m), "linhas": linhas_da_mensagem(m)})
                );
            }
        }
        vistas = vistas.max(msgs.len());
        if let Some(codigo) = codigo_saida(&e) {
            let mut resumo = resumo_da_execucao(&e);
            resumo["resposta_estruturada"] = e["resposta_estruturada"].clone();
            resumo["codigo_saida"] = json!(codigo);
            match saida {
                Saida::Texto => {
                    if let Some(r) = e["resposta"].as_str() {
                        println!("{r}");
                    } else if !e["resposta_estruturada"].is_null() {
                        println!("{}", e["resposta_estruturada"]);
                    }
                    if codigo == PRECISA_PESSOA {
                        eprintln!(
                            "a execução {id} parou à espera de uma pessoa: use `zylos bot decidir {id}` ou `zylos bot responder {id} ...`"
                        );
                    } else if codigo != OK {
                        eprintln!(
                            "execução {id}: {}",
                            e["erro"]
                                .as_str()
                                .or_else(|| e["motivo_fim"].as_str())
                                .unwrap_or("?")
                        );
                    }
                }
                Saida::Json => println!("{}", serde_json::to_string_pretty(&resumo)?),
                Saida::Fluxo => {
                    resumo["tipo"] = json!("fim");
                    println!("{resumo}");
                }
            }
            return Ok(codigo);
        }
        tokio::time::sleep(INTERVALO).await;
    }
}

/// Resposta final de um bot pedida por outro comando (F50.8, F50.12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RespostaBot {
    pub texto: String,
    /// A resposta bateu no teto de tokens e veio cortada.
    pub cortada: bool,
}

/// Dá `pedido` ao bot em modo plano (só leitura: nenhuma ferramenta muda nada), espera o fim e
/// devolve o texto final. Parar à espera de uma pessoa, falhar ou passar de `max_segundos` é
/// erro; resposta cortada volta com `cortada`.
pub async fn resposta_do_bot(
    base: &str,
    bot: &str,
    pedido: &str,
    max_segundos: u64,
) -> Result<RespostaBot> {
    let o = Opcoes {
        pedido: pedido.to_string(),
        modo: Some("plano".into()),
        max_segundos: Some(max_segundos),
        ..Default::default()
    };
    let c = crate::http::cliente(Duration::from_secs(60))?;
    let url = |caminho: &str| format!("{}/api/v1/{caminho}", base.trim_end_matches('/'));
    let mut corpo = corpo(&o, None);
    // O pedido é da CLI: sem isto, "escreva" no meio dele virava o fluxo /rascunho.
    corpo["texto_pronto"] = json!(true);
    let r = c
        .post(url(&format!("bots/{bot}/executar")))
        .json(&corpo)
        .send()
        .await
        .context("não deu para falar com o gateway")?;
    let status = r.status();
    let v: Value = r.json().await.unwrap_or(Value::Null);
    anyhow::ensure!(
        status.is_success(),
        "HTTP {status}: {}",
        v["detail"]
            .as_str()
            .or_else(|| v["title"].as_str())
            .unwrap_or("")
    );
    let id = v["execucao_id"]
        .as_str()
        .context("o gateway não devolveu execucao_id")?
        .to_string();
    let prazo = tokio::time::Instant::now() + Duration::from_secs(max_segundos.saturating_add(60));
    loop {
        anyhow::ensure!(
            tokio::time::Instant::now() < prazo,
            "a execução {id} passou de {max_segundos} s sem terminar"
        );
        let r = c
            .get(url(&format!("execucoes/{id}")))
            .send()
            .await
            .context("não deu para falar com o gateway")?;
        anyhow::ensure!(r.status().is_success(), "HTTP {}", r.status());
        let e: Value = r.json().await.context("resposta ilegível do gateway")?;
        if let Some(resposta) = fim_da_resposta(&e) {
            return resposta.with_context(|| format!("execução {id} do bot {bot}"));
        }
        tokio::time::sleep(INTERVALO).await;
    }
}

/// `None` enquanto a execução roda; depois, o texto final, `cortada` ou o erro.
fn fim_da_resposta(e: &Value) -> Option<Result<RespostaBot>> {
    let codigo = codigo_saida(e)?;
    if e["motivo_fim"] == "truncada" {
        return Some(Ok(RespostaBot {
            texto: e["resposta"].as_str().unwrap_or_default().to_string(),
            cortada: true,
        }));
    }
    Some(match (codigo, e["resposta"].as_str()) {
        (OK, Some(t)) => Ok(RespostaBot {
            texto: t.to_string(),
            cortada: false,
        }),
        (OK, None) => Err(anyhow::anyhow!("terminou sem resposta")),
        (PRECISA_PESSOA, _) => Err(anyhow::anyhow!("parou à espera de uma pessoa")),
        _ => Err(anyhow::anyhow!(
            "{}",
            e["erro"]
                .as_str()
                .or_else(|| e["motivo_fim"].as_str())
                .unwrap_or("falhou")
        )),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codigos_fixos() {
        assert_eq!(codigo_saida(&json!({"estado": "concluida"})), Some(OK));
        assert_eq!(
            codigo_saida(&json!({"estado": "falhou", "motivo_fim": "orcamento"})),
            Some(LIMITE)
        );
        assert_eq!(
            codigo_saida(&json!({"estado": "falhou", "motivo_fim": "erro_provedor"})),
            Some(FALHOU)
        );
        assert_eq!(
            codigo_saida(&json!({"estado": "aguardando_aprovacao"})),
            Some(PRECISA_PESSOA)
        );
        assert_eq!(
            codigo_saida(&json!({"estado": "cancelada"})),
            Some(CANCELADA)
        );
        assert_eq!(codigo_saida(&json!({"estado": "rodando"})), None);
        assert_eq!(codigo_saida(&json!({"estado": "pendente"})), None);
        assert_eq!(
            codigo_saida(&json!({"estado": "novo_estado"})),
            Some(FALHOU)
        );
    }

    #[test]
    fn fim_da_resposta_do_bot() {
        assert!(fim_da_resposta(&json!({"estado": "rodando"})).is_none());
        let r = fim_da_resposta(&json!({"estado": "concluida", "resposta": "oi"}));
        assert_eq!(
            r.unwrap().unwrap(),
            RespostaBot {
                texto: "oi".into(),
                cortada: false
            }
        );
        let r = fim_da_resposta(&json!({"estado": "falhou", "motivo_fim": "truncada"}));
        assert!(r.unwrap().unwrap().cortada);
        let r = fim_da_resposta(&json!({"estado": "aguardando_aprovacao"}));
        assert!(format!("{:#}", r.unwrap().unwrap_err()).contains("pessoa"));
        let r = fim_da_resposta(&json!({"estado": "falhou", "erro": "sem chave"}));
        assert!(format!("{:#}", r.unwrap().unwrap_err()).contains("sem chave"));
    }

    #[test]
    fn monta_o_corpo() {
        let o = Opcoes {
            pedido: "faça".into(),
            max_usd: Some(0.5),
            max_passos: Some(10),
            modo: Some("plano".into()),
            ..Default::default()
        };
        let c = corpo(&o, Some(json!({"type": "object"})));
        assert_eq!(c["tarefa"], "faça");
        assert_eq!(c["limites"]["max_custo_usd"], 0.5);
        assert_eq!(c["limites"]["max_passos"], 10);
        assert!(c["limites"].get("max_segundos").is_none());
        assert_eq!(c["modo"], "plano");
        assert!(c.get("modelo").is_none());
        assert_eq!(c["formato"]["type"], "object");
        assert!(corpo(&Opcoes::default(), None).get("limites").is_none());
        assert!(corpo(&Opcoes::default(), None).get("rapido").is_none());
        let o = Opcoes {
            rapido: Some(false),
            ..Default::default()
        };
        assert_eq!(corpo(&o, None)["rapido"], false);
    }
}
