//! Benchmark do otimizador de prompt (F25.1e) com modelo de verdade.
//!
//! `cargo run -p zylos-e2e --example bench_otimizador -- ghostcli <modelo> evals/otimizador/formato-50.jsonl`
//!
//! Sobe o gateway neste processo com um bot `alvo` (`ALMA.md` genérica) no provedor e modelo
//! pedidos, importa o dataset, roda `POST /otimizacoes` (2 rodadas, 3 variações, divisão
//! 60/40) e imprime as notas da validação. O propositor é o mesmo modelo, a não ser que
//! `ZYLOS_PROPOSITOR_MODELO` diga outro. A chave vem da variável do provedor (para a GhostCLI,
//! `GHOSTCLI_API_KEY`) e nunca é impressa. Aceite do plano: ganho ≥ 10 pontos.

use std::time::Duration;

use axum::Router;
use serde_json::{json, Value};
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

const ALMA: &str = "Você é um assistente prestativo.";

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let provedor = a.get(1).cloned().unwrap_or_else(|| "ghostcli".into());
    let modelo = a
        .get(2)
        .cloned()
        .expect("uso: bench_otimizador <provedor> <modelo> <dataset.jsonl>");
    let arquivo = a
        .get(3)
        .cloned()
        .unwrap_or_else(|| "evals/otimizador/formato-50.jsonl".into());
    let propositor = std::env::var("ZYLOS_PROPOSITOR_MODELO").unwrap_or_else(|_| modelo.clone());

    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    for (nome, m) in [("alvo", &modelo), ("propositor", &propositor)] {
        let b = p.join("bots").join(nome);
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(
            b.join("bot.toml"),
            format!("provedor = \"{provedor}\"\nmodelo = \"{m}\"\n"),
        )
        .unwrap();
        std::fs::write(b.join("ALMA.md"), ALMA).unwrap();
    }
    let cfg = Config {
        pasta_bots: p.join("bots"),
        // As chaves vêm das variáveis de ambiente do processo.
        arquivo_chaves: p.join(".env"),
        provedores_extra: None,
        tempo_limite: Duration::from_secs(120),
    };
    let st = ExecucoesState::novo(
        cfg,
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::novo(),
    )
    .com_espacos(p.join("espacos"))
    .com_avaliacoes(p.join("avaliacoes"));
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://127.0.0.1:{}/api/v1", l.local_addr().unwrap().port());
    let app = Router::new().nest(
        "/api/v1",
        create_execucoes_router(st).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    );
    tokio::spawn(async move { axum::serve(l, app).tcp_nodelay(true).await.unwrap() });
    let http = reqwest::Client::builder().no_proxy().build().unwrap();

    let casos: Vec<Value> = std::fs::read_to_string(&arquivo)
        .expect("não li o dataset")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("linha inválida"))
        .collect();
    let ds: Value = http
        .post(format!("{url}/datasets"))
        .json(&json!({"nome": "bench", "casos": casos}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let ds = ds["id"].as_str().expect("dataset não criado").to_string();
    let r: Value = http
        .post(format!("{url}/otimizacoes"))
        .json(
            &json!({"bot": "alvo", "dataset": ds, "rodadas": 2, "variacoes": 3,
            "propositor": "propositor", "limites": {"max_passos": 4, "max_segundos": 90}}),
        )
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let id = r["otimizacao_id"]
        .as_str()
        .unwrap_or_else(|| panic!("otimização não começou: {r}"))
        .to_string();
    let mut etapa = String::new();
    let x: Value = loop {
        let x: Value = http
            .get(format!("{url}/otimizacoes/{id}"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        if x["estado"] != "rodando" {
            break x;
        }
        let e = x["etapa"].as_str().unwrap_or_default().to_string();
        if e != etapa {
            eprintln!("{e}");
            etapa = e;
        }
        tokio::time::sleep(Duration::from_secs(3)).await;
    };
    let melhor = x["melhor"]
        .as_u64()
        .map(|i| x["candidatas"][i as usize]["alma"].clone())
        .unwrap_or(Value::Null);
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "modelo": modelo,
            "propositor": propositor,
            "estado": x["estado"],
            "treino_original": x["original"]["pontos_treino"],
            "candidatas_treino": x["candidatas"].as_array().map(|c| c.iter().map(|c| c["pontos_treino"].clone()).collect::<Vec<_>>()),
            "validacao_original": x["validacao_original"],
            "validacao_melhor": x["validacao_melhor"],
            "ganho_pontos": x["ganho_pontos"],
            "aceite_10_pontos": x["ganho_pontos"].as_f64().unwrap_or(0.0) >= 10.0,
            "melhor_alma": melhor,
            "explicacao": x["explicacao"],
            "erro": x["erro"],
        }))
        .unwrap()
    );
}
