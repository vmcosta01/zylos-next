//! `zylos-cli bot executar|decidir|responder`: o agente com ferramentas pela linha de comando.
//!
//! `executar` inicia a execução (`POST /bots/:nome/executar`) e acompanha `GET /execucoes/:id`:
//! imprime cada ferramenta chamada e o resultado, e, quando o agente para à espera de uma
//! pessoa, pergunta no terminal (aprovar? qual a resposta?). Fora de um terminal, imprime o
//! comando `bot decidir` / `bot responder` e sai com código 2.

use crate::http::Falar;
use std::io::{BufRead, Write};
use std::time::Duration;

use anyhow::{Context, Result};
use serde_json::{json, Value};
use zylos_egress::tela;

const INTERVALO: Duration = Duration::from_millis(400);
const TRECHO: usize = 300;

fn url(base: &str, caminho: &str) -> String {
    format!("{}/api/v1/{}", base.trim_end_matches('/'), caminho)
}

fn cliente() -> Result<reqwest::Client> {
    crate::http::cliente(Duration::from_secs(60))
}

/// Lê a resposta: JSON se deu certo, senão um erro com o `detail`/`error` do gateway.
async fn ler(r: reqwest::Response) -> Result<Value> {
    let status = r.status();
    let txt = r.text().await.context("resposta do gateway ilegível")?;
    let v: Value = serde_json::from_str(&txt).unwrap_or(Value::Null);
    if status.is_success() {
        return Ok(v);
    }
    let msg = v["detail"]
        .as_str()
        .or_else(|| v["error"].as_str())
        .map(str::to_string)
        .unwrap_or_else(|| txt.trim().to_string());
    anyhow::bail!("HTTP {status}: {msg}")
}

fn cortar(s: &str) -> String {
    let mut t: String = s.chars().take(TRECHO).collect();
    if s.chars().count() > TRECHO {
        t.push('…');
    }
    t.replace('\n', " ")
}

/// O texto das partes, sem o raciocínio do modelo (partes `raciocinio`).
pub(crate) fn texto_das_partes(m: &Value) -> String {
    m["partes"]
        .as_array()
        .map(|ps| {
            ps.iter()
                .filter(|p| p["tipo"] != "raciocinio")
                .filter_map(|p| p["texto"].as_str())
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

/// As linhas para imprimir de uma mensagem nova da execução.
pub fn linhas_da_mensagem(m: &Value) -> Vec<String> {
    match m["papel"].as_str() {
        Some("assistente") => m["chamadas"]
            .as_array()
            .map(|cs| {
                cs.iter()
                    .map(|c| {
                        format!(
                            "→ {} {}",
                            c["nome"].as_str().unwrap_or("?"),
                            cortar(&c["argumentos"].to_string())
                        )
                    })
                    .collect()
            })
            .unwrap_or_default(),
        Some("resultado_ferramenta") => {
            let marca = if m["erro"] == true { "✗" } else { "←" };
            vec![format!("  {marca} {}", cortar(&texto_das_partes(m)))]
        }
        _ => Vec::new(),
    }
}

/// O essencial de uma execução, para `task status`.
pub fn resumo_da_execucao(e: &Value) -> Value {
    json!({
        "id": e["id"],
        "bot": e["bot"],
        "estado": e["estado"],
        "motivo_fim": e["motivo_fim"],
        "resposta": e["resposta"],
        "erro": e["erro"],
        "pendentes": e["pendentes"].as_array().map(|p| {
            p.iter().map(|c| json!({"ferramenta": c["nome"], "argumentos": c["argumentos"]})).collect::<Vec<_>>()
        }),
        "passos": e["passos"].as_array().map(Vec::len),
        "gasto": e["gasto"],
        "atualizada_em": e["atualizada_em"],
    })
}

fn ler_linha(pergunta: &str) -> Result<String> {
    print!("{pergunta}");
    std::io::stdout().flush().ok();
    let mut l = String::new();
    std::io::stdin().lock().read_line(&mut l)?;
    Ok(l.trim().to_string())
}

pub async fn executar(
    base: &str,
    bot: &str,
    tarefa: &str,
    sem_esperar: bool,
    json_saida: bool,
    modo: Option<&str>,
) -> Result<()> {
    let c = cliente()?;
    let mut corpo = json!({ "tarefa": tarefa });
    if !sem_esperar && !json_saida && crate::pergunta::ha_tela() {
        corpo["plateia"] = json!("pessoa");
    }
    if let Some(m) = modo {
        corpo["modo"] = json!(m);
    }
    let r = c
        .post(url(base, &format!("bots/{bot}/executar")))
        .json(&corpo)
        .falar()
        .await?;
    let v = ler(r).await?;
    let id = v["execucao_id"]
        .as_str()
        .context("o gateway não devolveu execucao_id")?
        .to_string();
    if sem_esperar {
        println!("{id}");
        return Ok(());
    }
    if !json_saida {
        eprintln!("execução {id}");
    }
    let mut vistas = 0usize;
    loop {
        let e = ler(crate::http::acompanhar(&c, url(base, &format!("execucoes/{id}")), &id).await?)
            .await?;
        let msgs = e["mensagens"].as_array().cloned().unwrap_or_default();
        if !json_saida {
            for m in msgs.iter().skip(vistas) {
                for l in linhas_da_mensagem(m) {
                    println!("{}", tela::limpar(&l));
                }
            }
        }
        vistas = vistas.max(msgs.len());
        match e["estado"].as_str().unwrap_or("") {
            "concluida" | "falhou" | "cancelada" => {
                if json_saida {
                    println!("{}", serde_json::to_string_pretty(&resumo_da_execucao(&e))?);
                } else if let Some(r) = e["resposta"].as_str() {
                    println!("\n{}", tela::limpar(r));
                } else {
                    let motivo = e["erro"]
                        .as_str()
                        .or_else(|| e["motivo_fim"].as_str())
                        .unwrap_or("sem resposta");
                    eprintln!(
                        "\nexecução {}: {motivo}",
                        e["estado"].as_str().unwrap_or("?")
                    );
                }
                if e["estado"] != "concluida" {
                    std::process::exit(1);
                }
                return Ok(());
            }
            // "travada" (F72.2): o livro não anotou uma ação; a pessoa manda tentar ou encerra.
            "aguardando_aprovacao" | "travada" => esperar_pessoa(base, &id, &e, true).await?,
            "aguardando_resposta" => esperar_pessoa(base, &id, &e, false).await?,
            _ => tokio::time::sleep(INTERVALO).await,
        }
    }
}

/// As ações que a pessoa decide: as pendentes ou, numa execução travada (F72.2), a que ficou
/// sem anotação.
pub(crate) fn a_decidir(e: &Value) -> Vec<Value> {
    if e["trava"]["chamada"].is_object() {
        return vec![e["trava"]["chamada"].clone()];
    }
    e["pendentes"].as_array().cloned().unwrap_or_default()
}

/// Pergunta no terminal (ou explica como seguir, se não há terminal) e manda a decisão.
async fn esperar_pessoa(base: &str, id: &str, e: &Value, aprovacao: bool) -> Result<()> {
    let pend = a_decidir(e);
    let terminal = crate::pergunta::ha_tela();
    if aprovacao {
        if e["trava"].is_object() {
            if let Some(por_que) = e["pedido"]["detalhe"].as_str() {
                eprintln!("\n{}", tela::limpar(por_que));
            }
        }
        for c in &pend {
            eprintln!(
                "\nO agente quer usar {} com {}",
                c["nome"].as_str().unwrap_or("?"),
                cortar(&c["argumentos"].to_string())
            );
        }
        if !terminal {
            eprintln!("Para seguir: zylos-cli bot decidir {id}   (ou --recusar)");
            std::process::exit(2);
        }
        let sim = crate::resposta_e_sim(&ler_linha("Aprovar? [s/N] ")?);
        let motivo = if sim {
            None
        } else {
            Some(ler_linha("Motivo (opcional): ")?).filter(|m| !m.is_empty())
        };
        decidir(base, id, sim, motivo).await
    } else {
        let pergunta = pend
            .iter()
            .find(|c| c["argumentos"]["pergunta"].is_string())
            .map(|c| zylos_ferramentas::embutidas::pergunta_em_texto(&c["argumentos"]))
            .unwrap_or_else(|| "O agente fez uma pergunta.".to_string());
        eprintln!("\n{}", tela::limpar(&pergunta));
        if let Some(op) = pend
            .iter()
            .find_map(|c| c["argumentos"]["opcoes"].as_array())
        {
            let ops: Vec<&str> = op.iter().filter_map(Value::as_str).collect();
            eprintln!("Opções: {}", ops.join(", "));
        }
        if !terminal {
            eprintln!("Para seguir: zylos-cli bot responder {id} \"sua resposta\"");
            std::process::exit(2);
        }
        let r = ler_linha("> ")?;
        responder(base, id, &r).await
    }
}

/// `bot modo`: troca o modo de permissão (37.4) de uma execução parada.
pub async fn trocar_modo(base: &str, id: &str, modo: &str) -> Result<()> {
    let r = cliente()?
        .post(url(base, &format!("execucoes/{id}/modo")))
        .json(&json!({ "modo": modo }))
        .falar()
        .await?;
    let v = ler(r).await?;
    eprintln!(
        "modo agora: {} ({})",
        v["modo"].as_str().unwrap_or(modo),
        v["descricao"].as_str().unwrap_or_default()
    );
    Ok(())
}

pub async fn decidir(base: &str, id: &str, aprovar: bool, motivo: Option<String>) -> Result<()> {
    let mut corpo = json!({ "aprovar": aprovar });
    if let Some(m) = motivo {
        corpo["motivo"] = Value::String(m);
    }
    let r = cliente()?
        .post(url(base, &format!("execucoes/{id}/decidir")))
        .json(&corpo)
        .falar()
        .await?;
    ler(r).await?;
    eprintln!("{}", if aprovar { "aprovado" } else { "recusado" });
    Ok(())
}

pub async fn responder(base: &str, id: &str, resposta: &str) -> Result<()> {
    let r = cliente()?
        .post(url(base, &format!("execucoes/{id}/responder")))
        .json(&json!({ "resposta": resposta }))
        .falar()
        .await?;
    ler(r).await?;
    eprintln!("resposta enviada");
    Ok(())
}

/// Junta os pedaços de um fluxo SSE e devolve o `data:` de cada evento completo.
#[derive(Default)]
pub struct LeitorSse {
    resto: String,
}

impl LeitorSse {
    pub fn empurrar(&mut self, pedaco: &[u8]) -> Vec<String> {
        self.resto
            .push_str(&String::from_utf8_lossy(pedaco).replace("\r\n", "\n"));
        let mut eventos = Vec::new();
        while let Some(fim) = self.resto.find("\n\n") {
            let bloco: String = self.resto.drain(..fim + 2).collect();
            let dados: Vec<&str> = bloco
                .lines()
                .filter_map(|l| l.strip_prefix("data:"))
                .map(|d| d.strip_prefix(' ').unwrap_or(d))
                .collect();
            if !dados.is_empty() {
                eventos.push(dados.join("\n"));
            }
        }
        eventos
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mensagens_viram_linhas() {
        let a = json!({"papel": "assistente", "partes": [], "chamadas": [
            {"id": "c1", "nome": "matematica.calcular", "argumentos": {"expressao": "2*3"}}
        ]});
        assert_eq!(
            linhas_da_mensagem(&a),
            vec![r#"→ matematica.calcular {"expressao":"2*3"}"#]
        );
        let r = json!({"papel": "resultado_ferramenta", "erro": false, "partes": [{"tipo": "texto", "texto": "6"}]});
        assert_eq!(linhas_da_mensagem(&r), vec!["  ← 6"]);
        let e = json!({"papel": "resultado_ferramenta", "erro": true, "partes": [{"tipo": "texto", "texto": "falhou"}]});
        assert_eq!(linhas_da_mensagem(&e), vec!["  ✗ falhou"]);
        assert!(linhas_da_mensagem(&json!({"papel": "usuario"})).is_empty());
    }

    #[test]
    fn resumo_tira_mensagens_e_mostra_pendentes() {
        let e = json!({"id": "x", "bot": "b", "estado": "aguardando_aprovacao", "mensagens": [1, 2],
            "pendentes": [{"nome": "slack.enviar", "argumentos": {"a": 1}}], "passos": [1, 2, 3]});
        let r = resumo_da_execucao(&e);
        assert_eq!(r["pendentes"][0]["ferramenta"], "slack.enviar");
        assert_eq!(r["passos"], 3);
        assert!(r.get("mensagens").is_none());
    }

    #[test]
    fn leitor_sse_junta_pedacos() {
        let mut l = LeitorSse::default();
        assert!(l.empurrar(b"id: 1\ndata: {\"a\"").is_empty());
        assert_eq!(
            l.empurrar(b":1}\n\n: comentario\n\ndata: b\r\n\r\n"),
            vec!["{\"a\":1}".to_string(), "b".to_string()]
        );
    }

    #[test]
    fn corta_texto_longo() {
        let s = "a".repeat(400);
        assert_eq!(cortar(&s).chars().count(), TRECHO + 1);
        assert_eq!(cortar("x\ny"), "x y");
    }
}
