//! Peças comuns aos testes do servidor MCP do gateway (`mcp_servidor.rs`, `mcp_prazo.rs`).
#![allow(
    dead_code,
    unused_imports,
    reason = "auxiliares comuns que nem todo teste usa"
)]
pub use std::sync::Arc;
pub use std::time::Duration;

pub use async_trait::async_trait;
pub use axum::body::Body;
pub use axum::http::{header, HeaderMap, Method, Request, StatusCode};
pub use axum::{routing::post, Json, Router};
pub use serde_json::{json, Value};
pub use tower::ServiceExt;
pub use zylos_ferramentas::{
    Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida,
};
pub use zylos_gateway::execucoes_api::ExecucoesState;
pub use zylos_gateway::identidade::{Identidade, Papel};
pub use zylos_gateway::tokens_pessoais::ViaTokenPessoal;
pub use zylos_pensar::Config;

pub const CHAVE: &str = "sk-falsa-mcp-servidor-91";
/// A única chave que a lista de modelos do provedor falso aceita.
pub const CHAVE_BOA: &str = "sk-boa-do-teste-56";

/// Uma ferramenta que "manda" algo para fora (pede aprovação e passa pelo egress).
pub struct Enviar(Perfil);

impl Enviar {
    pub fn novo() -> Self {
        let mut p = Perfil::novo(
            "teste.enviar",
            "Envia uma mensagem para fora.",
            json!({"type": "object", "properties": {"para": {"type": "string"}, "texto": {"type": "string"}}, "required": ["para", "texto"]}),
            Efeito::EscritaExterna,
        );
        p.envia_para_fora = true;
        Enviar(p)
    }
}

#[async_trait]
impl Ferramenta for Enviar {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        Ok(Saida::texto(format!(
            "enviado para {}",
            a["para"].as_str().unwrap_or("")
        )))
    }
}

/// Modelo falso: `/v1` pede `matematica.calcular` e responde "Dá N."; `/pergunta` chama
/// `humano.perguntar` e repete a resposta.
pub async fn subir_falso() -> String {
    // Lista de modelos (o teste grátis da chave, F56.14): só a chave `CHAVE_BOA` passa.
    let modelos = |cab: HeaderMap| async move {
        let boa = cab.get("authorization").and_then(|v| v.to_str().ok())
            == Some(&format!("Bearer {CHAVE_BOA}")[..]);
        if boa {
            (StatusCode::OK, Json(json!({"data": [{"id": "m"}]})))
        } else {
            (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": {"message": "Incorrect API key"}})),
            )
        }
    };
    let app = Router::new()
        .route("/v1/models", axum::routing::get(modelos))
        .route("/pergunta/models", axum::routing::get(modelos))
        .route(
            "/v1/chat/completions",
            post(|Json(c): Json<Value>| async move {
                let ultima = c["messages"].as_array().unwrap().last().unwrap().clone();
                if ultima["role"] == "tool" {
                    return Json(json!({
                        "choices": [{"message": {"content": format!("Dá {}.", ultima["content"].as_str().unwrap().split("\nrecibo zylos: ").next().unwrap_or_default())}, "finish_reason": "stop"}],
                        "usage": {"prompt_tokens": 100, "completion_tokens": 10}
                    }));
                }
                Json(json!({
                    "choices": [{"message": {"content": null, "tool_calls": [{
                        "id": "c1", "type": "function",
                        "function": {"name": "matematica__calcular", "arguments": "{\"expressao\":\"6*7\"}"}
                    }]}, "finish_reason": "tool_calls"}],
                    "usage": {"prompt_tokens": 100, "completion_tokens": 10}
                }))
            }),
        )
        .route(
            "/pergunta/chat/completions",
            post(|Json(c): Json<Value>| async move {
                let ultima = c["messages"].as_array().unwrap().last().unwrap().clone();
                if ultima["role"] == "tool" {
                    return Json(json!({
                        "choices": [{"message": {"content": format!("Você disse {}.", ultima["content"].as_str().unwrap())}, "finish_reason": "stop"}],
                        "usage": {"prompt_tokens": 1, "completion_tokens": 1}
                    }));
                }
                Json(json!({
                    "choices": [{"message": {"content": null, "tool_calls": [{
                        "id": "q1", "type": "function",
                        "function": {"name": "humano__perguntar", "arguments": "{\"pergunta\":\"Qual a cor?\"}"}
                    }]}, "finish_reason": "tool_calls"}],
                    "usage": {"prompt_tokens": 1, "completion_tokens": 1}
                }))
            }),
        );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

pub struct Ambiente {
    pub _d: tempfile::TempDir,
    pub app: Router,
    pub st: ExecucoesState,
    pub livro: Arc<zylos_gateway::livro::LivroGateway>,
}

/// Quem chama: identidade e, se for token pessoal, os escopos.
#[derive(Clone)]
pub struct Quem(pub Identidade, pub Option<Vec<String>>);

pub async fn montar(quem: Quem) -> Ambiente {
    use zylos_gateway::approvals_api::{create_approvals_router, ApprovalsState};
    use zylos_gateway::caixa_aprovacoes::Ponte;
    let end = subir_falso().await;
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("provedores.toml"),
        format!(
            "[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{end}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n\n\
             [[provedor]]\nnome = \"pergunta\"\nlingua = \"openai_chat\"\nendereco = \"{end}/pergunta\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"
        ),
    )
    .unwrap();
    std::fs::write(d.path().join(".env"), format!("FALSA_KEY={CHAVE}\n")).unwrap();
    for (nome, toml) in [
        ("calc", "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"matematica.*\"]\n"),
        ("cuidadoso", "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"matematica.*\"]\n\n[aprovacao]\nsempre = [\"matematica.calcular\"]\n"),
        ("curioso", "provedor = \"pergunta\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"humano.*\"]\n"),
    ] {
        let b = d.path().join("bots").join(nome);
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("bot.toml"), toml).unwrap();
        std::fs::write(b.join("ALMA.md"), "Você calcula.").unwrap();
    }
    let cfg = Config {
        pasta_bots: d.path().join("bots"),
        arquivo_chaves: d.path().join(".env"),
        provedores_extra: Some(d.path().join("provedores.toml")),
        tempo_limite: Duration::from_secs(60),
    };
    let mut reg = Registro::com_nativas();
    reg.registrar(Enviar::novo()).unwrap();
    let store = zylos_approval::ApprovalStore::connect("sqlite::memory:")
        .await
        .unwrap();
    store.run_migrations().await.unwrap();
    let store = Arc::new(store);
    let ponte = Ponte::nova(store.clone());
    let livro = Arc::new(zylos_gateway::livro::LivroGateway::em_memoria().await);
    let st = ExecucoesState::novo(cfg, Default::default(), reg)
        .com_espacos(d.path().join("espacos"))
        .com_cofres(zylos_gateway::cofre_tenant::para_teste(
            &d.path().join("cofres"),
        ))
        .com_tokens(zylos_gateway::tokens_pessoais::em(
            d.path().join("tokens.db"),
        ))
        .com_cotas(zylos_gateway::cotas::Cotas::novo(
            d.path().join("cotas.json"),
            Default::default(),
        ))
        .com_documentos(d.path().join("documentos"))
        .com_arquivos(d.path().join("files"))
        .com_caixa(ponte.clone())
        .com_livro(livro.clone());
    let identidade = move |mut req: axum::extract::Request, next: axum::middleware::Next| {
        let quem = quem.clone();
        async move {
            req.extensions_mut().insert(quem.0.clone());
            if let Some(e) = quem.1 {
                req.extensions_mut().insert(ViaTokenPessoal {
                    id: "t".into(),
                    escopos: e,
                });
            }
            next.run(req).await
        }
    };
    let app = Router::new().nest(
        "/api/v1",
        zylos_gateway::execucoes_api::create_execucoes_router(st.clone())
            .merge(create_approvals_router(
                ApprovalsState::new(store).with_ponte(ponte),
            ))
            .layer(axum::middleware::from_fn(identidade)),
    );
    Ambiente {
        _d: d,
        app,
        st,
        livro,
    }
}

pub fn local() -> Quem {
    Quem(Identidade::local(), None)
}

/// Manda uma mensagem MCP; devolve os cabeçalhos e as mensagens (JSON ou cada evento SSE).
pub async fn mcp(
    app: &Router,
    query: &str,
    sessao: Option<&str>,
    corpo: Value,
    sse: bool,
) -> (StatusCode, HeaderMap, Vec<Value>) {
    let mut b = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/mcp{query}"))
        .header(header::CONTENT_TYPE, "application/json");
    if sse {
        b = b.header(header::ACCEPT, "application/json, text/event-stream");
    }
    if let Some(s) = sessao {
        b = b.header("mcp-session-id", s);
    }
    let r = app
        .clone()
        .oneshot(b.body(Body::from(corpo.to_string())).unwrap())
        .await
        .unwrap();
    let (st, cab) = (r.status(), r.headers().clone());
    let bytes = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    let texto = String::from_utf8_lossy(&bytes).to_string();
    let msgs = if cab
        .get(header::CONTENT_TYPE)
        .is_some_and(|v| v.to_str().unwrap().starts_with("text/event-stream"))
    {
        texto
            .lines()
            .filter_map(|l| l.strip_prefix("data: ").or_else(|| l.strip_prefix("data:")))
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect()
    } else {
        serde_json::from_str(&texto)
            .map(|v| vec![v])
            .unwrap_or_default()
    };
    (st, cab, msgs)
}

pub async fn iniciar(app: &Router, query: &str, caps: Value) -> String {
    let (s, cab, v) = mcp(
        app,
        query,
        None,
        json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{
            "protocolVersion":"2025-06-18","capabilities":caps,"clientInfo":{"name":"Cliente de Teste","version":"1"}}}),
        false,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v:?}");
    assert_eq!(v[0]["result"]["protocolVersion"], "2025-06-18");
    cab["mcp-session-id"].to_str().unwrap().to_string()
}

pub async fn pedir(
    app: &Router,
    metodo: Method,
    uri: &str,
    corpo: Option<Value>,
) -> (StatusCode, Value) {
    let mut b = Request::builder().method(metodo).uri(uri);
    let body = match corpo {
        Some(c) => {
            b = b.header(header::CONTENT_TYPE, "application/json");
            Body::from(c.to_string())
        }
        None => Body::empty(),
    };
    let r = app.clone().oneshot(b.body(body).unwrap()).await.unwrap();
    let s = r.status();
    let bytes = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    (s, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

/// Espera aparecer um pedido pendente do bot `mcp` na caixa.
pub async fn pedido_pendente(app: &Router) -> Value {
    for _ in 0..200 {
        let (_, v) = pedir(app, Method::GET, "/api/v1/aprovacoes", None).await;
        if let Some(p) = v["aprovacoes"]
            .as_array()
            .and_then(|l| l.iter().find(|p| p["bot_id"] == "mcp").cloned())
        {
            return p;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("nenhum pedido do MCP na caixa");
}

pub fn resultado(msgs: &[Value]) -> Value {
    msgs.iter()
        .find(|m| m.get("result").is_some() || m.get("error").is_some())
        .cloned()
        .unwrap_or(Value::Null)
}
