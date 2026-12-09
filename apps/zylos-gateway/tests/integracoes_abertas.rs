//! F28B: `http.ler`, APIs importadas por OpenAPI e o teste de integração, de ponta a ponta no
//! gateway: importar a especificação, guardar a chave no cofre, um bot chamar a API pelo
//! laço de agente (o modelo nunca vê a chave) e o `[http]` do bot barrar o que não pode.

use std::time::Duration;

use axum::body::Body;
use axum::http::{header, HeaderMap, Method, Request, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::http::OpcoesHttp;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::ExecucoesState;
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

const CHAVE_LOJA: &str = "chave-da-loja-que-nao-pode-vazar-42";

/// Modelo roteirizado: a tarefa é `{"ferramenta": ..., "argumentos": ...}`; a 1ª volta chama
/// essa ferramenta e a 2ª devolve o resultado (ou o erro) como resposta.
async fn subir_modelo() -> String {
    let app = Router::new().route(
        "/v1/chat/completions",
        post(|Json(c): Json<Value>| async move {
            let msgs = c["messages"].as_array().unwrap();
            let ultima = msgs.last().unwrap().clone();
            // O modelo nunca recebe a chave, em nenhuma mensagem.
            assert!(!c.to_string().contains(CHAVE_LOJA), "a chave chegou ao modelo");
            if ultima["role"] == "tool" {
                return Json(json!({
                    "choices": [{"message": {"content": format!("Resultado: {}", ultima["content"].as_str().unwrap_or_default())}, "finish_reason": "stop"}],
                    "usage": {"prompt_tokens": 10, "completion_tokens": 5}
                }));
            }
            let pedido: Value = serde_json::from_str(ultima["content"].as_str().unwrap()).unwrap();
            Json(json!({
                "choices": [{"message": {"content": null, "tool_calls": [{
                    "id": "c1", "type": "function",
                    "function": {
                        "name": pedido["ferramenta"].as_str().unwrap().replace('.', "__"),
                        "arguments": pedido["argumentos"].to_string()
                    }
                }]}, "finish_reason": "tool_calls"}],
                "usage": {"prompt_tokens": 10, "completion_tokens": 5}
            }))
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

/// A "loja": confere a chave e ecoa o que recebeu (inclusive a chave, para provar que o
/// gateway esconde o eco).
async fn subir_loja() -> String {
    async fn pets(cab: HeaderMap) -> (StatusCode, Json<Value>) {
        let chave = cab
            .get("x-api-key")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if chave != CHAVE_LOJA {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"erro": "chave errada"})),
            );
        }
        (
            StatusCode::OK,
            Json(json!({"pets": ["Rex", "Mimi"], "eco_da_chave": chave})),
        )
    }
    let app = Router::new()
        .route("/v1/pets", get(pets))
        .route("/aberto", get(|| async { Json(json!({"ola": "mundo"})) }));
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

const CHAVE_COMPOSIO: &str = "chave-composio-falsa-77";

/// Um Composio falso (API v3.1): uma conta do GitHub e duas ações.
async fn subir_composio() -> String {
    fn ok(cab: &HeaderMap) -> bool {
        cab.get("x-api-key").and_then(|v| v.to_str().ok()) == Some(CHAVE_COMPOSIO)
    }
    let app = Router::new()
        .route(
            "/api/v3.1/connected_accounts",
            get(|cab: HeaderMap| async move {
                if !ok(&cab) {
                    return (StatusCode::UNAUTHORIZED, Json(json!({})));
                }
                (StatusCode::OK, Json(json!({"items": [
                    {"id": "ca_gh", "status": "ACTIVE", "toolkit": {"slug": "github"}}
                ]})))
            }),
        )
        .route(
            "/api/v3.1/tools/:slug",
            get(|axum::extract::Path(s): axum::extract::Path<String>| async move {
                Json(json!({"slug": s, "name": "Lista issues", "description": "Issues do repositório",
                    "toolkit": {"slug": "github"},
                    "input_parameters": {"type": "object", "properties": {"repo": {"type": "string"}}, "required": ["repo"]}}))
            }),
        )
        .route(
            "/api/v3.1/tools/execute/:slug",
            post(|cab: HeaderMap, Json(c): Json<Value>| async move {
                assert!(ok(&cab));
                Json(json!({"successful": true, "data": {"conta": c["connected_account_id"], "issues": [{"titulo": format!("bug em {}", c["arguments"]["repo"].as_str().unwrap_or(""))}]}}))
            }),
        );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

const SPEC: &str = r#"{
  "openapi": "3.0.3",
  "info": {"title": "Loja", "version": "1"},
  "servers": [{"url": "https://loja.exemplo.com/v1"}],
  "components": {"securitySchemes": {"chave": {"type": "apiKey", "in": "header", "name": "X-API-Key"}}},
  "paths": {
    "/pets": {
      "get": {"operationId": "listPets", "summary": "Lista os pets"},
      "post": {"operationId": "createPet", "requestBody": {"content": {"application/json": {"schema": {"type": "object"}}}}}
    }
  }
}"#;

async fn pedir(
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

async fn executar(app: &Router, bot: &str, ferramenta: &str, argumentos: Value) -> Value {
    let tarefa = json!({"ferramenta": ferramenta, "argumentos": argumentos}).to_string();
    let (s, v) = pedir(
        app,
        Method::POST,
        &format!("/api/v1/bots/{bot}/executar"),
        Some(json!({ "tarefa": tarefa })),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["execucao_id"].as_str().unwrap().to_string();
    for _ in 0..400 {
        let (_, v) = pedir(app, Method::GET, &format!("/api/v1/execucoes/{id}"), None).await;
        if matches!(v["estado"].as_str(), Some("concluida" | "falhou")) {
            return v;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("a execução {id} não terminou");
}

#[tokio::test]
async fn importa_openapi_e_bot_chama_a_api_sem_ver_a_chave() {
    let d = tempfile::tempdir().unwrap();
    // Este binário de teste tem só este teste: as variáveis valem para ele todo.
    std::env::set_var("ZYLOS_APIS_DIR", d.path().join("apis"));
    std::env::set_var("ZYLOS_WEB_PERMITIR_PRIVADOS", "1");
    std::env::set_var("ZYLOS_COMPOSIO_ARQUIVO", d.path().join("composio.json"));
    std::env::set_var("ZYLOS_COMPOSIO_API_URL", subir_composio().await);
    let modelo = subir_modelo().await;
    let loja = subir_loja().await;
    std::fs::write(
        d.path().join("provedores.toml"),
        format!(
            "[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{modelo}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"
        ),
    )
    .unwrap();
    std::fs::write(d.path().join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
    let bots = [
        (
            "integrador",
            "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"api.*\", \"http.*\", \"composio.*\"]\n\n[http]\nhosts = [\"127.0.0.1\"]\nsegredos = [\"LOJA_KEY\"]\n",
        ),
        (
            "fechado",
            "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"http.*\"]\n\n[http]\nhosts = [\"api.outra.com\"]\n",
        ),
    ];
    for (nome, toml) in bots {
        let b = d.path().join("bots").join(nome);
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("bot.toml"), toml).unwrap();
        std::fs::write(b.join("ALMA.md"), "Você integra.").unwrap();
    }
    let cfg = Config {
        pasta_bots: d.path().join("bots"),
        arquivo_chaves: d.path().join(".env"),
        provedores_extra: Some(d.path().join("provedores.toml")),
        tempo_limite: Duration::from_secs(60),
    };
    let mut registro = Registro::com_nativas();
    for f in zylos_ferramentas::http::ferramentas(OpcoesHttp {
        permitir_privados: true,
        ..Default::default()
    }) {
        registro.registrar_arc(f).unwrap();
    }
    let st = ExecucoesState::novo(cfg, Precos::default(), registro)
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
        ));
    let app = Router::new().nest(
        "/api/v1",
        zylos_gateway::execucoes_api::create_execucoes_router(st.clone()).layer(
            axum::middleware::from_fn(zylos_gateway::identidade::modo_local),
        ),
    );

    // 1) Prévia: operações, efeito sugerido e autenticação tirada da especificação.
    let (s, p) = pedir(
        &app,
        Method::POST,
        "/api/v1/ferramentas/openapi/previa",
        Some(json!({"especificacao": SPEC})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{p}");
    assert_eq!(p["total"], 2);
    assert_eq!(p["operacoes"][0]["efeito"], "rede");
    assert_eq!(p["operacoes"][1]["efeito"], "escrita_externa");
    assert_eq!(p["autenticacao_sugerida"]["nome"], "X-API-Key");

    // 2) Importar só a leitura, apontando para a loja local, com a chave no cofre.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/ferramentas/openapi",
        Some(json!({
            "nome": "loja",
            "especificacao": SPEC,
            "operacoes": ["listPets"],
            "base_url": format!("{loja}/v1"),
            "autenticacao": {"tipo": "cabecalho", "nome": "X-API-Key", "segredo": "LOJA_KEY"}
        })),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["ferramentas"], json!(["api.loja.list_pets"]));
    assert!(d.path().join("apis/loja.json").is_file());
    let (_, lista) = pedir(&app, Method::GET, "/api/v1/ferramentas", None).await;
    assert!(lista.to_string().contains("api.loja.list_pets"), "{lista}");
    let (s, _) = pedir(
        &app,
        Method::PUT,
        "/api/v1/cofre/LOJA_KEY",
        Some(json!({"valor": CHAVE_LOJA})),
    )
    .await;
    assert!(s.is_success(), "{s}");

    // 3) O teste de integração faz uma leitura de verdade.
    let (s, t) = pedir(
        &app,
        Method::POST,
        "/api/v1/ferramentas/openapi/loja/testar",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{t}");
    assert_eq!(t["ok"], true, "{t}");
    assert_eq!(t["status"], 200);
    assert!(!t.to_string().contains(CHAVE_LOJA));

    // 4) O bot chama a API pelo laço; o eco da chave volta escondido.
    let v = executar(&app, "integrador", "api.loja.list_pets", json!({})).await;
    assert_eq!(v["estado"], "concluida", "{v}");
    let r = v["resposta"].as_str().unwrap();
    assert!(r.contains("Rex") && r.contains("{{cofre:LOJA_KEY}}"), "{r}");
    assert!(
        !v.to_string().contains(CHAVE_LOJA),
        "a chave apareceu na execução"
    );

    // 5) http.ler com a chave por nome, para host liberado.
    let v = executar(
        &app,
        "integrador",
        "http.ler",
        json!({"url": format!("{loja}/v1/pets"), "cabecalhos": {"X-API-Key": "{{cofre:LOJA_KEY}}"}}),
    )
    .await;
    assert!(v["resposta"].as_str().unwrap().contains("HTTP 200"), "{v}");
    assert!(!v.to_string().contains(CHAVE_LOJA));

    // 6) Bot com outro host liberado: o pedido nem sai, e a chave não vai.
    let v = executar(
        &app,
        "fechado",
        "http.ler",
        json!({"url": format!("{loja}/aberto")}),
    )
    .await;
    let r = v["resposta"].as_str().unwrap_or_default();
    assert!(r.contains("[http] hosts"), "{v}");

    // 7) Teste do HTTP pelo administrador, com a chave por nome.
    let (s, t) = pedir(
        &app,
        Method::POST,
        "/api/v1/ferramentas/http/testar",
        Some(json!({"url": format!("{loja}/v1/pets"), "cabecalhos": {"X-API-Key": "{{cofre:LOJA_KEY}}"}})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{t}");
    assert_eq!(t["ok"], true, "{t}");
    assert!(!t.to_string().contains(CHAVE_LOJA));

    // 8) Composio: sem chave, 412; com a chave no cofre, testar, escolher a ação e o bot usar.
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/integracoes/composio/testar",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::PRECONDITION_FAILED);
    let (s, _) = pedir(
        &app,
        Method::PUT,
        "/api/v1/cofre/COMPOSIO_API_KEY",
        Some(json!({"valor": CHAVE_COMPOSIO})),
    )
    .await;
    assert!(s.is_success());
    let (_, t) = pedir(
        &app,
        Method::POST,
        "/api/v1/integracoes/composio/testar",
        None,
    )
    .await;
    assert_eq!(t["ok"], true, "{t}");
    assert!(t["detalhe"].as_str().unwrap().contains("github"), "{t}");
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/integracoes/composio/acoes",
        Some(json!({"slugs": ["GITHUB_LIST_ISSUES"]})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["ferramentas"], json!(["composio.github_list_issues"]));
    let (_, e) = pedir(&app, Method::GET, "/api/v1/integracoes/composio", None).await;
    assert_eq!(e["configurado"], true);
    assert_eq!(e["acoes"][0]["efeito"], "rede");
    let v = executar(
        &app,
        "integrador",
        "composio.github_list_issues",
        json!({"repo": "zylos"}),
    )
    .await;
    assert_eq!(v["estado"], "concluida", "{v}");
    let r = v["resposta"].as_str().unwrap();
    assert!(r.contains("bug em zylos") && r.contains("ca_gh"), "{r}");
    assert!(!v.to_string().contains(CHAVE_COMPOSIO));
    // Argumento fora do esquema da ação é recusado antes de sair.
    let v = executar(&app, "integrador", "composio.github_list_issues", json!({})).await;
    assert!(
        !v["resposta"]
            .as_str()
            .unwrap_or_default()
            .contains("bug em"),
        "{v}"
    );

    // 9) Apagar tira as ferramentas.
    let (s, _) = pedir(
        &app,
        Method::DELETE,
        "/api/v1/ferramentas/openapi/loja",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (_, lista) = pedir(&app, Method::GET, "/api/v1/ferramentas", None).await;
    assert!(!lista.to_string().contains("api.loja."), "{lista}");
}
