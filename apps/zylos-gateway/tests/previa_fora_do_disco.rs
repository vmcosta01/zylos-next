//! F39.105 pelo gateway: a prévia de uma edição que espera aprovação mostra o arquivo da
//! pessoa, então não vai para o banco de execuções em tabela nenhuma; depois de um reinício
//! ela é refeita e volta para a tela.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::Request;
use axum::{routing::post, Json, Router};
use futures_util::StreamExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_agente::duravel::Banco;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, restaurar, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

/// Está só no arquivo, ao lado da linha editada: aparece na prévia e em mais lugar nenhum.
const VIZINHA: &str = "vizinha-que-so-o-arquivo-tem";

async fn subir_modelo() -> String {
    let app = Router::new().route(
        "/v1/chat/completions",
        post(|| async {
            Json(json!({
                "choices": [{"message": {"content": null, "tool_calls": [{
                    "id": "ed-1", "type": "function",
                    "function": {"name": "arquivos__editar", "arguments": json!({
                        "caminho": "nota.txt", "antigo": "velho", "novo": "novo"
                    }).to_string()}
                }]}, "finish_reason": "tool_calls"}],
                "usage": {"prompt_tokens": 10, "completion_tokens": 5}
            }))
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fim = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    fim
}

fn estado(d: &Path) -> ExecucoesState {
    ExecucoesState::novo(
        Config {
            pasta_bots: d.join("bots"),
            arquivo_chaves: d.join(".env"),
            provedores_extra: Some(d.join("provedores.toml")),
            tempo_limite: Duration::from_secs(60),
        },
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::padrao_do_ambiente(&|_| None),
    )
    .com_espacos(d.join("espacos"))
    .com_banco(Arc::new(Banco::abrir(&d.join("execucoes.db")).unwrap()))
}

fn rotas(st: ExecucoesState) -> Router {
    Router::new().nest(
        "/api/v1",
        create_execucoes_router(st).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    )
}

async fn ler(app: &Router, uri: &str) -> Value {
    let r = Request::get(uri).body(Body::empty()).unwrap();
    let r = app.clone().oneshot(r).await.unwrap();
    let b = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    serde_json::from_slice(&b).unwrap_or(Value::Null)
}

/// A prévia como a API de execuções e como o evento da tela a mostram.
async fn previas(app: &Router, id: &str) -> [String; 2] {
    let uri = format!("/api/v1/execucoes/{id}");
    let mut e = Value::Null;
    for _ in 0..200 {
        e = ler(app, &uri).await;
        if e["estado"] == "aguardando_aprovacao" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    assert_eq!(e["estado"], "aguardando_aprovacao", "{e}");
    let r = Request::get(format!("{uri}/eventos")).body(Body::empty());
    let r = app.clone().oneshot(r.unwrap()).await.unwrap();
    let mut corpo = r.into_body().into_data_stream();
    let mut texto = String::new();
    let evento = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            texto.push_str(&String::from_utf8_lossy(
                &corpo.next().await.unwrap().unwrap(),
            ));
            let achado = texto
                .lines()
                .filter_map(|l| l.strip_prefix("data: "))
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .find(|v| v["name"] == "zylos.aprovacao_pendente");
            if let Some(v) = achado {
                break v;
            }
        }
    })
    .await
    .unwrap();
    [&e["previas"], &evento["value"]["previas"]]
        .map(|p| p["ed-1"].as_str().unwrap_or_default().to_string())
}

/// `tabela.coluna` de tudo o que guarda `texto`, em todas as tabelas do banco.
fn onde_esta(banco: &Path, texto: &str) -> Vec<String> {
    let c = rusqlite::Connection::open(banco).unwrap();
    let lista = |sql: &str| -> Vec<String> {
        let mut q = c.prepare(sql).unwrap();
        let linhas = q.query_map([], |r| r.get(0)).unwrap();
        linhas.map(Result::unwrap).collect()
    };
    let mut achados = Vec::new();
    for t in lista("SELECT name FROM sqlite_master WHERE type = 'table'") {
        for col in lista(&format!("SELECT name FROM pragma_table_info('{t}')")) {
            let sql = format!("SELECT COUNT(*) FROM \"{t}\" WHERE instr(\"{col}\", ?1) > 0");
            let n: i64 = c.query_row(&sql, [texto], |r| r.get(0)).unwrap();
            if n > 0 {
                achados.push(format!("{t}.{col}"));
            }
        }
    }
    achados
}

#[tokio::test]
async fn previa_nao_vai_para_tabela_nenhuma_e_volta_depois_do_reinicio() {
    let d = tempfile::tempdir().unwrap();
    let (raiz, repo) = (d.path(), d.path().join("copias/notas"));
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("nota.txt"), format!("{VIZINHA}\nvelho\n")).unwrap();
    std::env::set_var("ZYLOS_PASTAS_APROVADAS", raiz.join("copias"));
    std::fs::write(
        raiz.join("provedores.toml"),
        format!(
            "[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n",
            subir_modelo().await
        ),
    )
    .unwrap();
    std::fs::write(raiz.join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
    let bot = raiz.join("bots/dev");
    std::fs::create_dir_all(&bot).unwrap();
    std::fs::write(
        bot.join("bot.toml"),
        format!(
            "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"arquivos.*\"]\n\n[espaco]\npasta = '{}'\n\n[programador]\nrevisar_edicoes = true\n",
            repo.canonicalize().unwrap().display()
        ),
    )
    .unwrap();
    std::fs::write(bot.join("ALMA.md"), "Você edita notas.").unwrap();

    let app = rotas(estado(raiz));
    let r = Request::post("/api/v1/bots/dev/executar")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"tarefa": "Troque a palavra."}).to_string(),
        ))
        .unwrap();
    let r = app.clone().oneshot(r).await.unwrap();
    let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
    let r: Value = serde_json::from_slice(&b).unwrap();
    let id = r["execucao_id"].as_str().unwrap_or_else(|| panic!("{r}"));

    for previa in previas(&app, id).await {
        assert!(previa.contains(VIZINHA), "{previa:?}");
    }
    let banco = raiz.join("execucoes.db");
    // A procura funciona: o pedido em si está no banco.
    let pedido = onde_esta(&banco, "zylos.aprovacao_pendente");
    assert_eq!(pedido, ["eventos.corpo_json"]);
    assert_eq!(onde_esta(&banco, VIZINHA), Vec::<String>::new());
    drop(app);

    let st = estado(raiz);
    assert_eq!(restaurar(&st).await, 1);
    for previa in previas(&rotas(st), id).await {
        assert!(previa.contains(VIZINHA), "{previa:?}");
    }
    assert_eq!(onde_esta(&banco, VIZINHA), Vec::<String>::new());
}
