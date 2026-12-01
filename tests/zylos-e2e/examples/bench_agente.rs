//! Benchmark do laço do agente (F12): o gateway inteiro neste processo, contra o provedor
//! falso do exemplo `modelo_falso` (`tests/zylos-e2e/examples/modelo_falso.rs`):
//!
//! `cargo run --release -p zylos-e2e --example modelo_falso -- 8766 &`
//!
//! Mede a memória com 10 bots parados, o tempo até o primeiro token além do provedor, o
//! tempo e os tokens por tarefa em sequência, e C execuções ao mesmo tempo.
//!
//! `cargo run --release -p zylos-e2e --example bench_agente -- http://127.0.0.1:8766/v1 30 10`

use std::time::{Duration, Instant};

use axum::Router;
use futures::StreamExt;
use serde_json::{json, Value};
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

fn rss_mb() -> f64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmRSS:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|kb| kb.parse::<f64>().ok())
        })
        .map(|kb| kb / 1000.0)
        .unwrap_or(f64::NAN)
}

/// Roda uma tarefa pelo AG-UI e devolve (ms até o primeiro texto, ms total, texto).
async fn rodar(http: &reqwest::Client, url: &str, bot: &str, tarefa: &str) -> (f64, f64, String) {
    let ini = Instant::now();
    let r = http
        .post(format!("{url}/api/v1/agui/{bot}/run"))
        .json(&json!({"messages": [{"id": "u1", "role": "user", "content": tarefa}]}))
        .send()
        .await
        .unwrap();
    assert!(r.status().is_success(), "{}", r.status());
    let mut corpo = r.bytes_stream();
    let mut resto = String::new();
    let mut primeiro = None;
    let mut texto = String::new();
    while let Some(p) = corpo.next().await {
        resto.push_str(&String::from_utf8_lossy(&p.unwrap()));
        while let Some(fim) = resto.find('\n') {
            let linha = resto[..fim].trim_end().to_string();
            resto.drain(..=fim);
            let Some(d) = linha.strip_prefix("data:") else {
                continue;
            };
            let Ok(ev) = serde_json::from_str::<Value>(d.trim()) else {
                continue;
            };
            match ev["type"].as_str() {
                Some("TEXT_MESSAGE_CONTENT") => {
                    primeiro.get_or_insert_with(|| ini.elapsed().as_secs_f64() * 1000.0);
                    texto.push_str(ev["delta"].as_str().unwrap_or(""));
                }
                Some("RUN_FINISHED") | Some("RUN_ERROR") => {
                    let total = ini.elapsed().as_secs_f64() * 1000.0;
                    return (primeiro.unwrap_or(total), total, texto);
                }
                _ => {}
            }
        }
    }
    let total = ini.elapsed().as_secs_f64() * 1000.0;
    (primeiro.unwrap_or(total), total, texto)
}

fn mediana(v: &mut [f64]) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

fn p95(v: &mut [f64]) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[((v.len() - 1) as f64 * 0.95) as usize]
}

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let provedor = a
        .get(1)
        .cloned()
        .unwrap_or("http://127.0.0.1:8766/v1".into());
    let n: usize = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(30);
    let c: usize = a.get(3).and_then(|x| x.parse().ok()).unwrap_or(10);
    let stats = provedor.trim_end_matches("/v1").to_string();

    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    std::fs::write(
        p.join("provedores.toml"),
        format!("[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{provedor}\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"),
    )
    .unwrap();
    std::fs::write(p.join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
    for i in 0..10 {
        let b = p.join("bots").join(format!("calc{i}"));
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(
            b.join("bot.toml"),
            "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"matematica.calcular\"]\n",
        )
        .unwrap();
        std::fs::write(b.join("ALMA.md"), "Você calcula.").unwrap();
    }
    let cfg = Config {
        pasta_bots: p.join("bots"),
        arquivo_chaves: p.join(".env"),
        provedores_extra: Some(p.join("provedores.toml")),
        tempo_limite: Duration::from_secs(60),
    };
    let st = ExecucoesState::novo(
        cfg,
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::com_nativas(),
    )
    .com_espacos(p.join("espacos"));
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    let app = Router::new().nest(
        "/api/v1",
        create_execucoes_router(st).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    );
    tokio::spawn(async move { axum::serve(l, app).tcp_nodelay(true).await.unwrap() });
    let http = reqwest::Client::new();
    tokio::time::sleep(Duration::from_millis(200)).await;
    let rss_parado = rss_mb();

    // aquece
    rodar(&http, &url, "calc0", "Quanto é 1+1?").await;
    http.post(format!("{stats}/reset"))
        .body("{}")
        .send()
        .await
        .unwrap();
    let (mut ttft, mut tempos, mut certas) = (Vec::new(), Vec::new(), 0);
    for i in 1..=n {
        let (t1, t, txt) = rodar(&http, &url, "calc0", &format!("Quanto é {i}*7+{i}?")).await;
        ttft.push(t1);
        tempos.push(t);
        if txt == format!("Dá {}.", i * 7 + i) {
            certas += 1;
        }
    }
    let s: Value = http.get(&stats).send().await.unwrap().json().await.unwrap();
    let ini = Instant::now();
    let tarefas: Vec<_> = (0..c)
        .map(|i| {
            let (h, u) = (http.clone(), url.clone());
            tokio::spawn(async move {
                rodar(
                    &h,
                    &u,
                    &format!("calc{}", i % 10),
                    &format!("Quanto é {i}+1?"),
                )
                .await
            })
        })
        .collect();
    for t in tarefas {
        t.await.unwrap();
    }
    let paralelo = ini.elapsed().as_secs_f64() * 1000.0;
    let pedidos = s["pedidos"].as_f64().unwrap_or(0.0);
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "framework": "zylos",
            "tarefas": n,
            "certas": certas,
            "ms_ate_primeiro_texto_mediana": mediana(&mut ttft),
            "ms_por_tarefa_mediana": mediana(&mut tempos.clone()),
            "ms_por_tarefa_p95": p95(&mut tempos),
            "tokens_entrada_por_tarefa": s["tokens_entrada_estimados"].as_f64().unwrap_or(0.0) / n as f64,
            "pedidos_por_tarefa": pedidos / n as f64,
            "simultaneas": c,
            "ms_simultaneas_total": paralelo,
            "rss_mb_parado_10_bots": rss_parado,
            "rss_mb_depois": rss_mb(),
        }))
        .unwrap()
    );
}
