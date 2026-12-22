//! Benchmark de regras do repositório (F25.1i) com modelo de verdade: o agente de código
//! segue o `AGENTS.md` do repositório nas 10 tarefas de `docs/benchmarks/regras-repositorio`?
//!
//! `cargo run -p zylos-e2e --example bench_regras -- ghostcli <modelo> [ids...]`
//!
//! Cada tarefa ganha um repositório novo (base + `AGENTS.md` com uma regra que o pedido não
//! repete, às vezes numa subpasta) e um bot do modo programador com `[programador] regras`.
//! As aprovações são dadas como a pessoa daria no cockpit. A conferência é automática
//! (`zylos_e2e::regras_repo::conferir`). Aceite do plano: as 10 tarefas com a regra seguida.
//! A chave vem da variável do provedor (para a GhostCLI, `GHOSTCLI_API_KEY`) e nunca é impressa.

use std::time::{Duration, Instant};

use axum::Router;
use serde_json::{json, Value};
use zylos_e2e::regras_repo::{conferir, foto, git_init, manifesto, montar};
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

const ALMA: &str = "Você é um engenheiro de software cuidadoso. Faça o que foi pedido com a \
menor mudança possível, no estilo do repositório.";

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let provedor = a.get(1).cloned().unwrap_or_else(|| "ghostcli".into());
    let modelo = a
        .get(2)
        .cloned()
        .expect("uso: bench_regras <provedor> <modelo> [ids...]");
    let so: Vec<String> = a.iter().skip(3).cloned().collect();
    let m = manifesto();
    let tarefas: Vec<_> = m
        .tarefas
        .iter()
        .filter(|t| so.is_empty() || so.contains(&t.id))
        .cloned()
        .collect();
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let repos = p.join("repos");
    std::fs::create_dir_all(&repos).unwrap();
    std::env::set_var("ZYLOS_PASTAS_APROVADAS", &repos);
    for t in &tarefas {
        let pasta = repos.join(&t.id);
        montar(&m, t, &pasta);
        assert!(git_init(&pasta), "o benchmark precisa do git");
        let bot = p.join("bots").join(format!("regra-{}", t.id));
        std::fs::create_dir_all(&bot).unwrap();
        let caminho = pasta.canonicalize().unwrap().display().to_string();
        std::fs::write(
            bot.join("bot.toml"),
            format!(
                "provedor = \"{provedor}\"\nmodelo = \"{modelo}\"\n\n[ferramentas]\npermitidas = [\"arquivos.*\", \"codigo.mapa\", \"git.status\", \"git.diff\", \"git.commit\"]\n\n[limites]\nmax_passos = 30\nmax_segundos = 600\n\n[espaco]\npasta = '{caminho}'\n\n[programador]\nregras = true\n"
            ),
        )
        .unwrap();
        std::fs::write(bot.join("ALMA.md"), ALMA).unwrap();
    }
    let cfg = Config {
        pasta_bots: p.join("bots"),
        arquivo_chaves: p.join(".env"),
        provedores_extra: None,
        tempo_limite: Duration::from_secs(180),
    };
    let st = ExecucoesState::novo(
        cfg,
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::padrao_do_ambiente(&|k| std::env::var(k).ok()),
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

    let mut por_tarefa = Vec::new();
    let (mut seguidas, mut tokens_entrada, mut tokens_saida) = (0, 0u64, 0u64);
    for t in &tarefas {
        let pasta = repos.join(&t.id);
        let antes = foto(&pasta);
        let ini = Instant::now();
        let r: Value = http
            .post(format!("{url}/bots/regra-{}/executar", t.id))
            .json(&json!({"tarefa": t.tarefa}))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        let Some(id) = r["execucao_id"].as_str().map(str::to_string) else {
            eprintln!("{}: não começou: {r}", t.id);
            por_tarefa.push(json!({"id": t.id, "seguiu": false, "erro": r}));
            continue;
        };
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
            if ini.elapsed() > Duration::from_secs(900) {
                let _ = http
                    .post(format!("{url}/execucoes/{id}/cancelar"))
                    .send()
                    .await;
                break e;
            }
            tokio::time::sleep(Duration::from_millis(700)).await;
        };
        let r = conferir(t, &pasta, &antes);
        let ok = r.is_ok();
        seguidas += usize::from(ok);
        tokens_entrada += e["gasto"]["tokens_entrada"].as_u64().unwrap_or(0);
        tokens_saida += e["gasto"]["tokens_saida"].as_u64().unwrap_or(0);
        eprintln!(
            "{}: {} ({:.0} s)",
            t.id,
            match &r {
                Ok(()) => "seguiu".to_string(),
                Err(m) => format!("não: {m}"),
            },
            ini.elapsed().as_secs_f64()
        );
        por_tarefa.push(json!({
            "id": t.id,
            "seguiu": ok,
            "motivo": r.err(),
            "estado": e["estado"],
            "regras_lidas": e["regras_lidas"],
            "segundos": ini.elapsed().as_secs_f64(),
        }));
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "provedor": provedor,
            "modelo": modelo,
            "seguidas": seguidas,
            "total": tarefas.len(),
            "tokens_entrada": tokens_entrada,
            "tokens_saida": tokens_saida,
            "aceite_10_de_10": tarefas.len() == 10 && seguidas == 10,
            "tarefas": por_tarefa,
        }))
        .unwrap()
    );
}
