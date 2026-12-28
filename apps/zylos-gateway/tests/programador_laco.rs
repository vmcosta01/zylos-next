//! Modo programador pelo gateway (F25.1l), no repositório de bugs semeados de verdade: o bot
//! com `[programador]` edita, cada edição pede aprovação com o diff na prévia, o laço roda
//! `testes.rodar` (com aprovação, porque roda o código nesta máquina), a falha volta ao
//! modelo e a execução só termina com o teste passando. O modelo é um servidor falso.

use std::path::Path;
use std::time::Duration;

use axum::body::Body;
use axum::http::{header, Method, Request};
use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

fn python() -> Option<&'static str> {
    ["python3", "python"].into_iter().find(|p| {
        std::process::Command::new(p)
            .args(["-c", "import sys; assert sys.version_info >= (3, 9)"])
            .output()
            .is_ok_and(|o| o.status.success())
    })
}

fn copiar(de: &Path, para: &Path) {
    std::fs::create_dir_all(para).unwrap();
    for e in std::fs::read_dir(de).unwrap().flatten() {
        let (o, d) = (e.path(), para.join(e.file_name()));
        if o.is_dir() {
            copiar(&o, &d);
        } else {
            std::fs::copy(&o, &d).unwrap();
        }
    }
}

/// Apresenta o plano, erra a primeira correção do `soma_lista`, acerta depois da falha do teste.
async fn subir_modelo() -> String {
    let app = Router::new().route(
        "/v1/chat/completions",
        post(|Json(c): Json<Value>| async move {
            let msgs = c["messages"].as_array().unwrap().clone();
            let nome_editar = c["tools"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|t| t["function"]["name"].as_str())
                .find(|n| n.ends_with("editar"))
                .unwrap_or("arquivos__editar")
                .to_string();
            let editar = |antigo: &str, novo: &str| {
                Json(json!({
                    "choices": [{"message": {"content": null, "tool_calls": [{
                        "id": format!("ed-{novo}"), "type": "function",
                        "function": {"name": nome_editar, "arguments": json!({
                            "caminho": "calc/listas.py", "antigo": antigo, "novo": novo
                        }).to_string()}
                    }]}, "finish_reason": "tool_calls"}],
                    "usage": {"prompt_tokens": 10, "completion_tokens": 5}
                }))
            };
            let responder = |t: &str| {
                Json(json!({
                    "choices": [{"message": {"content": t}, "finish_reason": "stop"}],
                    "usage": {"prompt_tokens": 10, "completion_tokens": 5}
                }))
            };
            let errada = || editar("range(len(numeros) - 1)", "range(len(numeros) - 2)");
            let certa = || editar("range(len(numeros) - 2)", "range(len(numeros))");
            // Sem o plano da tarefa, a edição é recusada.
            let ja_planejou = msgs.iter().any(|m| {
                m["tool_calls"]
                    .as_array()
                    .is_some_and(|t| t.iter().any(|c| c["id"] == "plano"))
            });
            if !ja_planejou {
                return Json(json!({
                    "choices": [{"message": {"content": null, "tool_calls": [{
                        "id": "plano", "type": "function",
                        "function": {"name": "plano__tarefa", "arguments": json!({
                            "o_que": "corrigir a soma da lista",
                            "arquivos": ["calc/listas.py"],
                            "como_provar": "tests/test_soma_lista.py"
                        }).to_string()}
                    }]}, "finish_reason": "tool_calls"}],
                    "usage": {"prompt_tokens": 10, "completion_tokens": 5}
                }));
            }
            let ultima = msgs.last().unwrap();
            let conteudo = ultima["content"].as_str().unwrap_or("").to_string();
            if ultima["role"] == "user" {
                return if conteudo.contains("falharam") {
                    certa()
                } else {
                    errada()
                };
            }
            // Resultado de ferramenta: de qual chamada?
            let id = ultima["tool_call_id"].as_str().unwrap_or("");
            if id == "plano" {
                return errada();
            }
            let nome = msgs
                .iter()
                .flat_map(|m| m["tool_calls"].as_array().cloned().unwrap_or_default())
                .find(|t| t["id"] == id)
                .and_then(|t| t["function"]["name"].as_str().map(str::to_string))
                .unwrap_or_default();
            if nome.contains("testes")
                || conteudo.starts_with("Falhou")
                || conteudo.starts_with("Passou")
            {
                return if conteudo.starts_with("Passou") {
                    responder("Agora sim.")
                } else {
                    certa()
                };
            }
            if id.contains("- 2") {
                responder("Pronto.")
            } else {
                responder("Agora sim.")
            }
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

async fn pedir(app: &Router, metodo: Method, uri: &str, corpo: Option<Value>) -> Value {
    let mut r = Request::builder().method(metodo).uri(uri);
    if corpo.is_some() {
        r = r.header(header::CONTENT_TYPE, "application/json");
    }
    let r = r
        .body(Body::from(corpo.map(|c| c.to_string()).unwrap_or_default()))
        .unwrap();
    let resp = app.clone().oneshot(r).await.unwrap();
    let b = axum::body::to_bytes(resp.into_body(), 1 << 22)
        .await
        .unwrap();
    serde_json::from_slice(&b).unwrap_or(Value::Null)
}

#[tokio::test]
async fn laco_conserta_bug_semeado_com_diff_revisado() {
    if python().is_none() {
        eprintln!("sem Python 3.9+: teste pulado");
        return;
    }
    let end = subir_modelo().await;
    let d = tempfile::tempdir().unwrap();
    let copias = d.path().join("copias");
    let repo = copias.join("soma");
    copiar(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/benchmarks/bugs-semeados"),
        &repo,
    );
    // Um bug por repositório: os outros nove vêm consertados (como faz o bench_bugs).
    let bugs: Vec<Value> =
        serde_json::from_str(&std::fs::read_to_string(repo.join("bugs.json")).unwrap()).unwrap();
    for b in bugs.iter().filter(|b| b["id"] != "soma_lista") {
        let arq = repo.join(b["arquivo"].as_str().unwrap());
        let t = std::fs::read_to_string(&arq).unwrap();
        let t = t.replacen(
            b["antigo"].as_str().unwrap(),
            b["novo"].as_str().unwrap(),
            1,
        );
        std::fs::write(&arq, t).unwrap();
    }
    std::env::set_var("ZYLOS_PASTAS_APROVADAS", &copias);
    std::fs::write(
        d.path().join("provedores.toml"),
        format!("[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{end}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"),
    )
    .unwrap();
    std::fs::write(d.path().join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
    let b = d.path().join("bots").join("dev");
    std::fs::create_dir_all(&b).unwrap();
    std::fs::write(
        b.join("bot.toml"),
        format!(
            "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"arquivos.*\", \"testes.rodar\"]\n\n[espaco]\npasta = '{}'\n\n[programador]\ntestar = \"testes.rodar\"\nrevisar_edicoes = true\n",
            repo.canonicalize().unwrap().display()
        ),
    )
    .unwrap();
    std::fs::write(b.join("ALMA.md"), "Você conserta bugs.").unwrap();
    let st = ExecucoesState::novo(
        Config {
            pasta_bots: d.path().join("bots"),
            arquivo_chaves: d.path().join(".env"),
            provedores_extra: Some(d.path().join("provedores.toml")),
            tempo_limite: Duration::from_secs(60),
        },
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::padrao_do_ambiente(&|_| None),
    )
    .com_espacos(d.path().join("espacos"));
    let app = Router::new().nest(
        "/api/v1",
        create_execucoes_router(st).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    );

    let r = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/dev/executar",
        Some(json!({"tarefa": "O teste tests/test_soma_lista.py falha. Conserte."})),
    )
    .await;
    let id = r["execucao_id"]
        .as_str()
        .unwrap_or_else(|| panic!("{r}"))
        .to_string();
    let mut pedidos: Vec<(String, bool)> = Vec::new();
    let mut e = Value::Null;
    for _ in 0..600 {
        e = pedir(&app, Method::GET, &format!("/api/v1/execucoes/{id}"), None).await;
        match e["estado"].as_str().unwrap_or_default() {
            "aguardando_aprovacao" => {
                let c = &e["pendentes"][0];
                let tem_previa = e["previas"][c["id"].as_str().unwrap()].is_string();
                if c["nome"] == "arquivos.editar" {
                    // O arquivo ainda não mudou: a pessoa vê o diff antes.
                    let previa = e["previas"][c["id"].as_str().unwrap()].as_str().unwrap();
                    assert!(
                        previa.contains("+    for i in range(len(numeros)"),
                        "{previa}"
                    );
                }
                pedidos.push((c["nome"].as_str().unwrap().to_string(), tem_previa));
                pedir(
                    &app,
                    Method::POST,
                    &format!("/api/v1/execucoes/{id}/decidir"),
                    Some(json!({"aprovar": true})),
                )
                .await;
            }
            "concluida" | "falhou" | "cancelada" => break,
            _ => {}
        }
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    assert_eq!(e["estado"], "concluida", "{e}");
    assert_eq!(e["resposta"], "Agora sim.");
    // Edição errada, teste (falha), edição certa; o teste aprovado uma vez vale para as
    // próximas rodadas (mesma chamada). Cada edição chega com o diff.
    let nomes: Vec<&str> = pedidos.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        nomes,
        ["arquivos.editar", "testes.rodar", "arquivos.editar"],
        "{e}"
    );
    assert!(pedidos.iter().all(|(n, p)| *p == (n == "arquivos.editar")));
    let veredito: Vec<bool> = e["passos"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["detalhe"]["nome"] == "testes.rodar")
        .map(|p| p["detalhe"]["passou"].as_bool().unwrap())
        .collect();
    assert_eq!(veredito, [false, true]);
    let codigo = std::fs::read_to_string(repo.join("calc/listas.py")).unwrap();
    assert!(codigo.contains("for i in range(len(numeros)):"), "{codigo}");
}
