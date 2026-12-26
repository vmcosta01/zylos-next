//! O que os testes dos gatilhos dividem: um gateway com três bots e um provedor falso que
//! guarda os pedidos recebidos.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::extract::State;
use axum::http::{Request, StatusCode};
use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

/// O que os bots pediram ao provedor falso.
#[derive(Clone, Default)]
pub struct Pedidos(Arc<Mutex<Vec<String>>>);

impl Pedidos {
    pub fn com(&self, trecho: &str) -> usize {
        let ps = self.0.lock().unwrap();
        ps.iter().filter(|p| p.contains(trecho)).count()
    }

    /// Espera um pedido com `trecho` e diz quanto demorou.
    pub async fn esperar(&self, trecho: &str) -> Duration {
        let inicio = Instant::now();
        while self.com(trecho) == 0 {
            assert!(
                inicio.elapsed() < Duration::from_secs(20),
                "nenhum bot recebeu {trecho:?}"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        inicio.elapsed()
    }
}

async fn provedor(State(p): State<Pedidos>, Json(c): Json<Value>) -> Json<Value> {
    p.0.lock().unwrap().push(c["messages"].to_string());
    Json(json!({
        "choices": [{"message": {"content": "feito"}, "finish_reason": "stop"}],
        "usage": {"prompt_tokens": 1, "completion_tokens": 1}
    }))
}

pub async fn servir(app: Router) -> String {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endereco = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    endereco
}

/// O gateway com os dados em `d`, onde `d/projeto` é a única pasta aprovada. Mexe no ambiente
/// do processo: cada binário de teste só pode chamar uma vez.
pub async fn montar(d: &Path) -> (Router, ExecucoesState, Pedidos) {
    let pedidos = Pedidos::default();
    let endereco = servir(
        Router::new()
            .route("/v1/chat/completions", post(provedor))
            .with_state(pedidos.clone()),
    )
    .await;
    let provedores = d.join("provedores.toml");
    std::fs::write(
        &provedores,
        format!("[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{endereco}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"),
    )
    .unwrap();
    std::fs::write(d.join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
    for nome in ["forte", "barato", "plantao"] {
        let b = d.join("bots").join(nome);
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("bot.toml"), "provedor = \"falso\"\nmodelo = \"m\"\n").unwrap();
        std::fs::write(b.join("ALMA.md"), format!("Você é {nome}.")).unwrap();
    }
    std::fs::create_dir_all(d.join("projeto/.zylos")).unwrap();
    std::env::set_var("ZYLOS_PASTAS_APROVADAS", d.join("projeto"));
    std::env::set_var("ZYLOS_GATILHOS_DIR", d.join("dados-gatilhos"));
    let cfg = Config {
        pasta_bots: d.join("bots"),
        arquivo_chaves: d.join(".env"),
        provedores_extra: Some(provedores),
        tempo_limite: Duration::from_secs(30),
    };
    let precos = Precos::de_json(r#"{"modelos": {}}"#).unwrap();
    let st =
        ExecucoesState::novo(cfg, precos, Registro::com_nativas()).com_espacos(d.join("espacos"));
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(st.clone()))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    (app, st, pedidos)
}

pub async fn mandar(app: &Router, r: Request<Body>) -> (StatusCode, Value) {
    let r = app.clone().oneshot(r).await.unwrap();
    let status = r.status();
    let corpo = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    (
        status,
        serde_json::from_slice(&corpo).unwrap_or(Value::Null),
    )
}

pub async fn pedir(app: &Router, metodo: &str, uri: &str, corpo: Value) -> (StatusCode, Value) {
    let r = Request::builder()
        .method(metodo)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(corpo.to_string()))
        .unwrap();
    mandar(app, r).await
}
