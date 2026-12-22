//! Benchmark de pesquisa profunda (F25.1d): o Zylos contra o deepagents com o mesmo modelo, na
//! mesma web local (30 páginas sobre Merovia, `zylos_e2e::corpus_pesquisa`).
//!
//! - `bench_pesquisa servir <porta>`: só a web local (para o script do deepagents).
//! - `bench_pesquisa medir <provedor> <modelo> [base-da-web]`: roda os bots de
//!   `docs/exemplos/bots/pesquisa-profunda` e `pesquisador-web` com esse modelo e imprime JSON
//!   com a conferência das citações e os tokens da árvore inteira (pai + subagentes).
//! - `bench_pesquisa conferir <relatorio.md> <lidas.json> [min]`: a mesma conferência para o
//!   relatório de outro agente (as URLs lidas vêm do registro de ferramentas dele).
//!
//! Aceite do plano: 20 fontes citadas e lidas, com menos tokens que o deepagents.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use axum::Router;
use serde_json::{json, Value};
use zylos_agente::pesquisa;
use zylos_e2e::corpus_pesquisa::{servir, PERGUNTA};
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

fn exemplo(nome: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/exemplos/bots")
        .join(nome)
}

/// Copia o bot de exemplo trocando provedor e modelo.
fn bot(pasta: &std::path::Path, nome: &str, provedor: &str, modelo: &str) {
    let destino = pasta.join(nome);
    std::fs::create_dir_all(&destino).unwrap();
    let toml = std::fs::read_to_string(exemplo(nome).join("bot.toml")).unwrap();
    let toml: String = toml
        .lines()
        .map(|l| {
            if l.starts_with("provedor = ") {
                format!("provedor = \"{provedor}\"")
            } else if l.starts_with("modelo = ") {
                format!("modelo = \"{modelo}\"")
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(destino.join("bot.toml"), toml).unwrap();
    std::fs::copy(exemplo(nome).join("ALMA.md"), destino.join("ALMA.md")).unwrap();
}

async fn medir(provedor: &str, modelo: &str, web: Option<String>) -> Value {
    let web = match web {
        Some(w) => w,
        None => servir(0).await,
    };
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    bot(&p.join("bots"), "pesquisa-profunda", provedor, modelo);
    bot(&p.join("bots"), "pesquisador-web", provedor, modelo);
    let w = web.clone();
    let amb = move |k: &str| match k {
        "ZYLOS_SEARXNG_URL" => Some(w.clone()),
        "ZYLOS_BUSCA_PROVEDORES" => Some("searxng".into()),
        "ZYLOS_WEB_PERMITIR_PRIVADOS" => Some("1".into()),
        _ => std::env::var(k).ok(),
    };
    let st = ExecucoesState::novo(
        Config {
            pasta_bots: p.join("bots"),
            arquivo_chaves: p.join(".env"),
            provedores_extra: None,
            tempo_limite: Duration::from_secs(240),
        },
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::padrao_do_ambiente(&amb),
    )
    .com_espacos(p.join("espacos"));
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://127.0.0.1:{}/api/v1", l.local_addr().unwrap().port());
    let app = Router::new().nest(
        "/api/v1",
        create_execucoes_router(st).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    );
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    let http = reqwest::Client::builder().no_proxy().build().unwrap();
    let ini = Instant::now();
    let r: Value = http
        .post(format!("{url}/bots/pesquisa-profunda/executar"))
        .json(&json!({"tarefa": PERGUNTA}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let id = r["execucao_id"]
        .as_str()
        .unwrap_or_else(|| panic!("não começou: {r}"))
        .to_string();
    let e: Value = loop {
        let e: Value = http
            .get(format!("{url}/execucoes/{id}"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        match e["estado"].as_str().unwrap_or_default() {
            "aguardando_aprovacao" => {
                http.post(format!("{url}/execucoes/{id}/decidir"))
                    .json(&json!({"aprovar": true}))
                    .send()
                    .await
                    .unwrap();
            }
            "concluida" | "falhou" | "cancelada" => break e,
            _ => {}
        }
        if ini.elapsed() > Duration::from_secs(1800) {
            let _ = http
                .post(format!("{url}/execucoes/{id}/cancelar"))
                .send()
                .await;
            break e;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    };
    // Tokens da árvore inteira: o pai e cada subagente.
    let lista: Value = http
        .get(format!("{url}/execucoes?limite=200"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let execs = lista["execucoes"].as_array().cloned().unwrap_or_default();
    let soma = |k: &str| -> u64 {
        execs
            .iter()
            .map(|x| x["gasto"][k].as_u64().unwrap_or(0))
            .sum()
    };
    let (entrada, saida) = (soma("tokens_entrada"), soma("tokens_saida"));
    let relatorio = e["resposta"].as_str().unwrap_or_default().to_string();
    json!({
        "agente": "zylos",
        "provedor": provedor,
        "modelo": modelo,
        "estado": e["estado"],
        "citacoes": e["citacoes"],
        "fontes_validas": e["citacoes"]["fontes_validas"],
        "execucoes": execs.len(),
        "tokens_entrada": entrada,
        "tokens_saida": saida,
        "tokens_total": entrada + saida,
        "segundos": ini.elapsed().as_secs_f64(),
        "relatorio": relatorio,
    })
}

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("servir") => {
            let porta = a.get(2).and_then(|p| p.parse().ok()).unwrap_or(8765);
            let base = servir(porta).await;
            eprintln!("web de Merovia em {base}");
            std::future::pending::<()>().await;
        }
        Some("medir") => {
            let provedor = a.get(2).cloned().unwrap_or_else(|| "ghostcli".into());
            let modelo = a
                .get(3)
                .cloned()
                .expect("uso: bench_pesquisa medir <provedor> <modelo> [web]");
            let r = medir(&provedor, &modelo, a.get(4).cloned()).await;
            println!("{}", serde_json::to_string_pretty(&r).unwrap());
        }
        Some("conferir") => {
            let texto = std::fs::read_to_string(&a[2]).expect("relatório");
            let lidas: Vec<String> =
                serde_json::from_str(&std::fs::read_to_string(&a[3]).expect("lidas.json")).unwrap();
            let lidas: BTreeSet<String> = lidas
                .iter()
                .filter_map(|u| pesquisa::normalizar(u))
                .collect();
            let min = a.get(4).and_then(|m| m.parse().ok()).unwrap_or(20);
            let c = pesquisa::conferir(&texto, &lidas, min);
            println!("{}", serde_json::to_string_pretty(&c).unwrap());
        }
        _ => {
            eprintln!("uso: bench_pesquisa servir <porta> | medir <provedor> <modelo> [web] | conferir <relatorio.md> <lidas.json> [min]");
            std::process::exit(2);
        }
    }
}
