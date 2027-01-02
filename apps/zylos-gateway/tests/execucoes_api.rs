//! `POST /api/v1/bots/:nome/executar` e `/execucoes` contra um provedor falso nesta máquina.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::extract::State;
use axum::http::{header, Method, Request, StatusCode};
use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_agente::duravel::Banco;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{restaurar, ExecucoesState};

/// O resultado da ferramenta sem a linha do recibo (F35.1), como o modelo falso o repete.
fn sem_recibo(t: &str) -> &str {
    t.split("\nrecibo zylos: ").next().unwrap_or(t)
}

/// O roteador de execuções com a identidade do modo local (sem o middleware de login).
fn create_execucoes_router(st: ExecucoesState) -> Router {
    zylos_gateway::execucoes_api::create_execucoes_router(st).layer(axum::middleware::from_fn(
        zylos_gateway::identidade::modo_local,
    ))
}
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

const CHAVE: &str = "sk-falsa-execucoes-77";

/// Responde: 1ª volta pede `matematica.calcular`; 2ª responde texto.
/// O caminho `/anota` pede `notas.anotar` (que não existe no gateway) e depois responde.
async fn subir_falso() -> String {
    let vez = Arc::new(AtomicUsize::new(0));
    let app = Router::new()
        .route(
            "/v1/chat/completions",
            post(
                |State(vez): State<Arc<AtomicUsize>>, Json(c): Json<Value>| async move {
                    let ultima = c["messages"].as_array().unwrap().last().unwrap().clone();
                    if ultima["role"] == "tool" {
                        return Json(json!({
                            "choices": [{"message": {"content": format!("Dá {}.", sem_recibo(ultima["content"].as_str().unwrap()))}, "finish_reason": "stop"}],
                            "usage": {"prompt_tokens": 100, "completion_tokens": 10}
                        }));
                    }
                    vez.fetch_add(1, Ordering::SeqCst);
                    Json(json!({
                        "choices": [{"message": {"content": null, "tool_calls": [{
                            "id": "c1", "type": "function",
                            "function": {"name": "matematica__calcular", "arguments": "{\"expressao\":\"(17*23)+sqrt(144)\"}"}
                        }]}, "finish_reason": "tool_calls"}],
                        "usage": {"prompt_tokens": 100, "completion_tokens": 10}
                    }))
                },
            ),
        )
        .route(
            "/chefe/chat/completions",
            post(|Json(c): Json<Value>| async move {
                let msgs = c["messages"].as_array().unwrap();
                let ultima = msgs.last().unwrap().clone();
                if ultima["role"] == "tool" {
                    // Do erro, só a primeira linha: com a economia de tokens (F25.2) o erro de argumentos
                    // traz também a descrição e o esquema, e a descrição ("marcadas") faria o juiz
                    // de objetivo achar que o relatório alega uma ação.
                    let t = sem_recibo(ultima["content"].as_str().unwrap_or_default());
                    let t = if t.starts_with("ERRO") {
                        t.lines().next().unwrap_or_default().to_string()
                    } else {
                        t.to_string()
                    };
                    return Json(json!({
                        "choices": [{"message": {"content": format!("Relatório: {t}")}, "finish_reason": "stop"}],
                        "usage": {"prompt_tokens": 50, "completion_tokens": 5}
                    }));
                }
                // Pedido que cita o bot "cuidadoso" delega a ele (que pede aprovação, B7).
                let pede = |p: &str| {
                    msgs.iter().any(|m| {
                        m["role"] == "user" && m["content"].as_str().is_some_and(|t| t.contains(p))
                    })
                };
                // "fantasma" não existe (B14: o modelo inventa um bot).
                let perfil = ["cuidadoso", "fantasma", "revisor"]
                    .into_iter()
                    .find(|p| pede(p))
                    .unwrap_or("calc");
                let delegar = json!({"tarefa": "(17*23)+sqrt(144)", "perfil": perfil}).to_string();
                Json(json!({
                    "choices": [{"message": {"content": null, "tool_calls": [
                        {"id": "p1", "type": "function", "function": {"name": "plano__escrever", "arguments": "{\"itens\":[{\"descricao\":\"delegar a conta\"}]}"}},
                        {"id": "d1", "type": "function", "function": {"name": "agente__delegar", "arguments": delegar}}
                    ]}, "finish_reason": "tool_calls"}],
                    "usage": {"prompt_tokens": 50, "completion_tokens": 5}
                }))
            }),
        )
        .route(
            "/cofre/chat/completions",
            post(|cab: axum::http::HeaderMap| async move {
                // Diz se a chave do cofre da acme chegou, sem repetir o valor.
                let ok = cab.get("authorization").and_then(|v| v.to_str().ok())
                    == Some("Bearer sk-do-cofre-acme-123");
                Json(json!({
                    "choices": [{"message": {"content": format!("chave do cofre: {}", if ok { "sim" } else { "nao" })}, "finish_reason": "stop"}],
                    "usage": {"prompt_tokens": 1, "completion_tokens": 1}
                }))
            }),
        )
        .route(
            "/segredo/chat/completions",
            post(|Json(c): Json<Value>| async move {
                let ultima = c["messages"].as_array().unwrap().last().unwrap().clone();
                if ultima["role"] == "tool" {
                    let t = sem_recibo(ultima["content"].as_str().unwrap_or_default()).to_string();
                    return Json(json!({
                        "choices": [{"message": {"content": format!("Visto: {t}")}, "finish_reason": "stop"}],
                        "usage": {"prompt_tokens": 1, "completion_tokens": 1}
                    }));
                }
                Json(json!({
                    "choices": [{"message": {"content": null, "tool_calls": [{
                        "id": "s1", "type": "function",
                        "function": {"name": "humano__pedir_segredo", "arguments": "{\"nome\":\"GITHUB_TOKEN\",\"motivo\":\"abrir o PR\"}"}
                    }]}, "finish_reason": "tool_calls"}],
                    "usage": {"prompt_tokens": 1, "completion_tokens": 1}
                }))
            }),
        )
        .route(
            "/pensa/chat/completions",
            post(|Json(c): Json<Value>| async move {
                // Devolve o raciocínio em campo próprio (como DeepSeek e vLLM), dizendo qual
                // esforço chegou no pedido.
                Json(json!({
                    "choices": [{"message": {
                        "content": "Resposta pensada.",
                        "reasoning_content": format!("esforço pedido: {}", c["reasoning_effort"].as_str().unwrap_or("nenhum"))
                    }, "finish_reason": "stop"}],
                    "usage": {"prompt_tokens": 1, "completion_tokens": 1}
                }))
            }),
        )
        .route(
            "/fora/chat/completions",
            post(|| async {
                (
                    axum::http::StatusCode::SERVICE_UNAVAILABLE,
                    Json(json!({"error": {"message": "fora do ar"}})),
                )
            }),
        )
        .route(
            "/lento/chat/completions",
            post(|| async {
                tokio::time::sleep(Duration::from_secs(30)).await;
                Json(json!({}))
            }),
        )
        .with_state(vez);
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

async fn roteador() -> (tempfile::TempDir, Router) {
    let d = pasta().await;
    let st = estado(d.path());
    (
        d,
        Router::new().nest("/api/v1", create_execucoes_router(st)),
    )
}

async fn pasta() -> tempfile::TempDir {
    let end = subir_falso().await;
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("provedores.toml"),
        format!(
            "[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{end}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n\n\
             [[provedor]]\nnome = \"chefe\"\nlingua = \"openai_chat\"\nendereco = \"{end}/chefe\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n\n\
             [[provedor]]\nnome = \"segredo\"\nlingua = \"openai_chat\"\nendereco = \"{end}/segredo\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n\n\
             [[provedor]]\nnome = \"fora\"\nlingua = \"openai_chat\"\nendereco = \"{end}/fora\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n\n\
             [[provedor]]\nnome = \"do-tenant\"\nlingua = \"openai_chat\"\nendereco = \"{end}/cofre\"\nnome_chave = \"TENANT_KEY\"\nsuporta_ferramentas = true\n\n\
             [[provedor]]\nnome = \"pensa\"\nlingua = \"openai_chat\"\nendereco = \"{end}/pensa\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n\n\
             [[provedor]]\nnome = \"lento\"\nlingua = \"openai_chat\"\nendereco = \"{end}/lento\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"
        ),
    )
    .unwrap();
    std::fs::write(d.path().join(".env"), format!("FALSA_KEY={CHAVE}\n")).unwrap();
    let bots = [
        (
            "calc",
            "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"matematica.*\"]\n",
        ),
        (
            "cuidadoso",
            "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"*\"]\n\n[aprovacao]\nsempre = [\"matematica.calcular\"]\n",
        ),
        ("mudo", "provedor = \"falso\"\nmodelo = \"m\"\n"),
        (
            "lembra",
            "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"matematica.*\"]\n\n[contexto]\nrecuperacao = true\n",
        ),
        ("pensador", "provedor = \"pensa\"\nmodelo = \"m\"\n"),
        (
            "resiliente",
            "provedor = \"fora\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"matematica.*\"]\n\n[modelos]\nreserva = [\"inexistente/x\", \"falso/m\"]\n",
        ),
        (
            "chefe",
            "provedor = \"chefe\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"plano.*\", \"agente.delegar\"]\n",
        ),
        ("inquilino", "provedor = \"do-tenant\"\nmodelo = \"m\"\n"),
        (
            "guardiao",
            "provedor = \"segredo\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"humano.*\"]\n",
        ),
        (
            "rigido",
            "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"matematica.*\"]\n\n[aprovacao]\nmodo = \"manual\"\n",
        ),
        (
            "lerdo",
            "provedor = \"lento\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"*\"]\n",
        ),
    ];
    for (nome, toml) in bots {
        let b = d.path().join("bots").join(nome);
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("bot.toml"), toml).unwrap();
        std::fs::write(b.join("ALMA.md"), "SEGREDO-DA-ALMA").unwrap();
    }
    d
}

fn estado(d: &std::path::Path) -> ExecucoesState {
    let cfg = Config {
        pasta_bots: d.join("bots"),
        arquivo_chaves: d.join(".env"),
        provedores_extra: Some(d.join("provedores.toml")),
        tempo_limite: Duration::from_secs(60),
    };
    let precos = Precos::de_json(
        r#"{"modelos": {"m": {"entrada_por_milhao_usd": 3.0, "saida_por_milhao_usd": 15.0}}}"#,
    )
    .unwrap();
    ExecucoesState::novo(cfg, precos, Registro::com_nativas())
        .com_espacos(d.join("espacos"))
        .com_cofres(zylos_gateway::cofre_tenant::para_teste(&d.join("cofres")))
        .com_tokens(zylos_gateway::tokens_pessoais::em(d.join("tokens.db")))
        .com_cotas(zylos_gateway::cotas::Cotas::novo(
            d.join("cotas.json"),
            Default::default(),
        ))
}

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

async fn esperar(app: &Router, id: &str, ate: impl Fn(&str) -> bool) -> Value {
    for _ in 0..200 {
        let (_, v) = pedir(app, Method::GET, &format!("/api/v1/execucoes/{id}"), None).await;
        if ate(v["estado"].as_str().unwrap_or("")) {
            return v;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("a execução {id} não chegou ao estado esperado");
}

async fn executar(app: &Router, bot: &str, tarefa: &str) -> String {
    let (s, v) = pedir(
        app,
        Method::POST,
        &format!("/api/v1/bots/{bot}/executar"),
        Some(json!({ "tarefa": tarefa })),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    v["execucao_id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn executa_com_ferramenta_ate_o_fim() {
    let d = pasta().await;
    let livro = zylos_gateway::livro::LivroGateway::em_memoria().await;
    let app = Router::new().nest(
        "/api/v1",
        create_execucoes_router(estado(d.path()).com_livro(std::sync::Arc::new(livro))),
    );
    let id = executar(&app, "calc", "Quanto é (17*23)+sqrt(144)?").await;
    let v = esperar(&app, &id, |e| e == "concluida").await;
    assert_eq!(v["resposta"], "Dá 403.");
    assert_eq!(v["motivo_fim"], "resposta");
    assert_eq!(v["gasto"]["chamadas_ferramenta"], 1);
    // 200 entrada * 3/1e6 + 20 saída * 15/1e6
    let custo = v["gasto"]["custo_usd"].as_f64().unwrap();
    assert!((custo - 0.0009).abs() < 1e-9, "{custo}");
    let tudo = v.to_string();
    assert!(!tudo.contains("SEGREDO-DA-ALMA"), "a ALMA vazou");
    assert!(!tudo.contains(CHAVE), "a chave vazou");
    // F35.1: o resultado da calculadora tem recibo, e a conferência não marca nada.
    assert_eq!(v["verificacao_recibos"]["validos"], 1, "{v}");
    let (s, r) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{id}/recibos"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(r["marcado"], false, "{r}");
    assert_eq!(r["recibos"][0]["ferramenta"], "matematica.calcular");
    // F39.58: o recibo cita o fato da chamada no livro.
    let fato = r["recibos"][0]["fato"].as_str().unwrap_or_default();
    assert!(fato.starts_with("fato:"), "{r}");
    // F61.9: sem ação no celular nem no navegador não há roteiro; a resposta diz o motivo.
    let (s, r) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{id}/roteiro"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    assert!(r["erro"].as_str().unwrap_or("").contains("celular"), "{r}");
    assert!(
        r["erro"].as_str().unwrap_or("").contains("navegador"),
        "{r}"
    );

    let (s, lista) = pedir(&app, Method::GET, "/api/v1/execucoes?bot=calc", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(lista["execucoes"][0]["id"], id.as_str());
    let (_, vazia) = pedir(&app, Method::GET, "/api/v1/execucoes?bot=outro", None).await;
    assert_eq!(vazia["execucoes"], json!([]));
}

#[tokio::test]
async fn provedor_fora_do_ar_cai_para_a_reserva() {
    let (_d, app) = roteador().await;
    let id = executar(&app, "resiliente", "Quanto é (17*23)+sqrt(144)?").await;
    let v = esperar(&app, &id, |e| e == "concluida" || e == "falhou").await;
    assert_eq!(v["estado"], "concluida", "{v}");
    assert_eq!(v["resposta"], "Dá 403.");
    let pensou = v["passos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["tipo"] == "pensamento")
        .unwrap()
        .clone();
    assert_eq!(pensou["detalhe"]["provedor"], "falso", "{pensou}");
}

#[tokio::test]
async fn bot_sem_ferramentas_nao_ve_a_calculadora() {
    let (_d, app) = roteador().await;
    let id = executar(&app, "mudo", "conta").await;
    let v = esperar(&app, &id, |e| e == "concluida").await;
    // O falso pediu a ferramenta; o bot não a tem, então o resultado é erro e o modelo responde.
    let msgs = v["mensagens"].as_array().unwrap();
    let r = msgs
        .iter()
        .find(|m| m["papel"] == "resultado_ferramenta")
        .unwrap();
    assert_eq!(r["erro"], true);
    assert!(r["partes"][0]["texto"]
        .as_str()
        .unwrap()
        .contains("desconhecida"));
}

#[tokio::test]
async fn aprovacao_pela_api() {
    let (_d, app) = roteador().await;
    let id = executar(&app, "cuidadoso", "conta").await;
    let v = esperar(&app, &id, |e| e == "aguardando_aprovacao").await;
    assert_eq!(v["pendentes"][0]["nome"], "matematica.calcular");

    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/decidir"),
        Some(json!({"aprovar": true, "quem": "victor"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    let v = esperar(&app, &id, |e| e == "concluida").await;
    assert_eq!(v["resposta"], "Dá 403.");

    // Decidir de novo não vale.
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/decidir"),
        Some(json!({"aprovar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
}

/// F35.3: o pedido de segredo aparece em `/pedidos`, o valor vai para o cofre do tenant e
/// nunca para a execução.
#[tokio::test]
async fn segredo_pedido_vai_para_o_cofre_e_nao_para_a_execucao() {
    const VALOR: &str = "ghp_valor_que_nao_pode_vazar_42";
    let (_d, app) = roteador().await;
    let id = executar(&app, "guardiao", "abra o PR").await;
    let v = esperar(&app, &id, |e| e == "aguardando_resposta").await;
    assert_eq!(v["pedido"]["tipo"], "segredo", "{v}");
    let (s, lista) = pedir(&app, Method::GET, "/api/v1/pedidos", None).await;
    assert_eq!(s, StatusCode::OK);
    let item = &lista["pedidos"][0];
    assert_eq!(item["execucao_id"], id.as_str());
    assert_eq!(item["pedido"]["dados"]["nome"], "GITHUB_TOKEN");
    assert_eq!(item["rotulo"], "Segredo");
    assert_eq!(
        item["acao"],
        format!("/api/v1/execucoes/{id}/responder").as_str()
    );

    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/responder"),
        Some(json!({"resposta": VALOR, "quem": "victor"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    let v = esperar(&app, &id, |e| e == "concluida").await;
    assert!(
        v["resposta"]
            .as_str()
            .unwrap()
            .contains("guardou o segredo GITHUB_TOKEN"),
        "{v}"
    );
    assert!(
        !v.to_string().contains(VALOR),
        "o segredo vazou na execução"
    );
    let (_, cofre) = pedir(&app, Method::GET, "/api/v1/cofre", None).await;
    assert!(cofre.to_string().contains("GITHUB_TOKEN"), "{cofre}");
    assert!(!cofre.to_string().contains(VALOR));
    let (_, lista) = pedir(&app, Method::GET, "/api/v1/pedidos", None).await;
    assert_eq!(lista["pedidos"], json!([]));
}

#[tokio::test]
async fn cancelar_termina_rapido() {
    let (_d, app) = roteador().await;
    let id = executar(&app, "lerdo", "pensa devagar").await;
    esperar(&app, &id, |e| e == "rodando").await;
    let inicio = std::time::Instant::now();
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/cancelar"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    esperar(&app, &id, |e| e == "cancelada").await;
    assert!(inicio.elapsed() < Duration::from_secs(2));
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/cancelar"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
}

#[tokio::test]
async fn limites_do_pedido_so_apertam() {
    let (_d, app) = roteador().await;
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({"tarefa": "x", "limites": {"max_passos": 1}})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    let id = v["execucao_id"].as_str().unwrap();
    let v = esperar(&app, id, |e| e == "falhou").await;
    assert_eq!(v["motivo_fim"], "limite_passos");
    assert_eq!(v["limites"]["max_passos"], 1);
}

#[tokio::test]
async fn cada_execucao_tem_seu_espaco() {
    let (d, _app) = roteador().await;
    let st = ExecucoesState::novo(
        Config {
            pasta_bots: d.path().join("bots"),
            arquivo_chaves: d.path().join(".env"),
            provedores_extra: Some(d.path().join("provedores.toml")),
            tempo_limite: Duration::from_secs(5),
        },
        Precos::default(),
        Registro::com_nativas(),
    )
    .com_espacos(d.path().join("espacos"));
    assert!(st
        .ferramentas
        .read()
        .unwrap()
        .perfil("arquivos.escrever")
        .is_some());
    assert_eq!(st.espacos, d.path().join("espacos"));
}

/// Lê um SSE inteiro (até o servidor fechar) e devolve (id, evento) de cada `data:`.
async fn ler_sse(app: &Router, req: Request<Body>) -> Vec<(usize, Value)> {
    let r = tokio::time::timeout(Duration::from_secs(20), app.clone().oneshot(req))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    assert!(r.headers()[header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .starts_with("text/event-stream"));
    let bytes = tokio::time::timeout(
        Duration::from_secs(20),
        axum::body::to_bytes(r.into_body(), 1 << 22),
    )
    .await
    .unwrap()
    .unwrap();
    let texto = String::from_utf8(bytes.to_vec()).unwrap();
    let mut v = Vec::new();
    let mut id = 0;
    for linha in texto.lines() {
        if let Some(i) = linha.strip_prefix("id:") {
            id = i.trim().parse().unwrap();
        } else if let Some(d) = linha.strip_prefix("data:") {
            v.push((id, serde_json::from_str(d.trim()).unwrap()));
        }
    }
    v
}

fn tipos(v: &[(usize, Value)]) -> Vec<String> {
    v.iter()
        .map(|(_, e)| e["type"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn eventos_ao_vivo_com_replay() {
    let (_d, app) = roteador().await;
    let id = executar(&app, "calc", "Quanto é (17*23)+sqrt(144)?").await;
    let get = |extra: Option<&str>| {
        let mut b = Request::builder().uri(format!("/api/v1/execucoes/{id}/eventos"));
        if let Some(u) = extra {
            b = b.header("last-event-id", u);
        }
        b.body(Body::empty()).unwrap()
    };
    let todos = ler_sse(&app, get(None)).await;
    let t = tipos(&todos);
    assert_eq!(t.first().unwrap(), "RUN_STARTED");
    assert_eq!(t.last().unwrap(), "RUN_FINISHED");
    for k in [
        "TOOL_CALL_START",
        "TOOL_CALL_ARGS",
        "TOOL_CALL_RESULT",
        "TEXT_MESSAGE_CONTENT",
        "STATE_DELTA",
    ] {
        assert!(t.iter().any(|x| x == k), "falta {k} em {t:?}");
    }
    // ids em sequência, começando em 1.
    assert!(todos.iter().enumerate().all(|(i, (n, _))| *n == i + 1));
    let fim = &todos.last().unwrap().1;
    assert_eq!(fim["runId"], id.as_str());
    assert_eq!(fim["result"]["resposta"], "Dá 403.");

    // Reconectar continua do ponto, sem repetir.
    let resto = ler_sse(&app, get(Some("3"))).await;
    assert_eq!(resto.len(), todos.len() - 3);
    assert_eq!(resto[0], todos[3]);
    let tudo = format!("{todos:?}");
    assert!(!tudo.contains("SEGREDO-DA-ALMA") && !tudo.contains(CHAVE));
}

/// F62.12: depois do fim e do SSE fechado, só o mapa segura a execução. Uma referência a
/// mais (ciclo, tarefa esquecida) faz a execução nunca ser solta quando sai do mapa.
#[tokio::test]
async fn execucao_terminada_fica_solta() {
    let d = pasta().await;
    let st = estado(d.path());
    let app = Router::new().nest("/api/v1", create_execucoes_router(st.clone()));
    let id = executar(&app, "calc", "Quanto é (17*23)+sqrt(144)?").await;
    let req = Request::builder()
        .uri(format!("/api/v1/execucoes/{id}/eventos"))
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        tipos(&ler_sse(&app, req).await).last().unwrap(),
        "RUN_FINISHED"
    );
    esperar(&app, &id, |e| e == "concluida").await;
    // As tarefas soltam a execução logo depois do fim; espera um pouco antes de acusar.
    let mut presas = st.presas();
    for _ in 0..80 {
        if presas.is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
        presas = st.presas();
    }
    assert!(
        presas.is_empty(),
        "execuções presas depois do fim: {presas:?}"
    );
}

/// F71.2: o que o endpoint devolve é o que o agente recebeu.
#[tokio::test]
async fn execucao_nova_da_mesma_conversa_recebe_o_resumo_da_anterior() {
    let (_d, app) = roteador().await;
    let executar_conversa = |app: &Router, bot: &str, tarefa: &str, conversa_id: &str| {
        let app = app.clone();
        let bot = bot.to_string();
        let tarefa = tarefa.to_string();
        let conversa_id = conversa_id.to_string();
        async move {
            let (s, v) = pedir(
                &app,
                Method::POST,
                &format!("/api/v1/bots/{bot}/executar"),
                Some(json!({ "tarefa": tarefa, "conversa_id": conversa_id })),
            )
            .await;
            assert_eq!(s, StatusCode::ACCEPTED, "{v}");
            let id = v["execucao_id"].as_str().unwrap().to_string();
            esperar(&app, &id, |e| e == "concluida").await
        }
    };
    let primeira = executar_conversa(&app, "lembra", "Some a planilha de custos", "c-1").await;
    // Ligada e sem nada a recuperar: fica o aviso, não "desligada".
    assert_eq!(
        primeira["recuperacao"]["situacao"], "sem_dados",
        "{primeira}"
    );
    let segunda = executar_conversa(&app, "lembra", "Continue", "c-1").await;
    assert_eq!(
        segunda["recuperacao"]["situacao"], "recuperado",
        "{segunda}"
    );
    let texto = segunda["recuperacao"]["texto"].as_str().unwrap();
    assert!(texto.contains("Some a planilha de custos"), "{segunda}");
    // O bloco diz que o trabalho anterior acabou e o que ele respondeu.
    assert!(
        texto.contains("- situação: a execução terminou e não havia plano"),
        "{segunda}"
    );
    let resposta = primeira["resposta"].as_str().unwrap();
    assert!(
        texto.contains(&format!("- resultado: {resposta}")),
        "{segunda}"
    );
    // Mensagem refeita na tela: a execução que ela substitui não volta.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/lembra/executar",
        Some(json!({"tarefa": "Continue", "conversa_id": "c-1", "refeita": true})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["execucao_id"].as_str().unwrap();
    let refeita = esperar(&app, id, |e| e == "concluida").await;
    assert_eq!(refeita["conversa_id"], "c-1", "{refeita}");
    assert_eq!(refeita["recuperacao"]["situacao"], "sem_dados", "{refeita}");
    let trecho = serde_json::to_string(texto).unwrap();
    let trecho = &trecho[1..trecho.len() - 1];
    assert!(
        segunda["mensagens"].to_string().contains(trecho),
        "{segunda}"
    );
    let outra = executar_conversa(&app, "lembra", "Some a planilha de custos", "c-2").await;
    assert_eq!(outra["recuperacao"]["situacao"], "sem_dados", "{outra}");
    let _ = executar_conversa(&app, "calc", "Quanto é 1+1?", "c-3").await;
    let segunda_calc = executar_conversa(&app, "calc", "Quanto é 2+2?", "c-3").await;
    assert!(segunda_calc["recuperacao"].is_null(), "{segunda_calc}");
}

/// C10: `a_partir_de` faz a conversa nova começar do envelope da anterior, mesmo
/// com a recuperação desligada no bot.
#[tokio::test]
async fn conversa_nova_comeca_a_partir_da_anterior() {
    let (_d, app) = roteador().await;
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({ "tarefa": "Quanto é 1+1?", "conversa_id": "velha" })),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id_velha = v["execucao_id"].as_str().unwrap().to_string();
    esperar(&app, &id_velha, |e| e == "concluida").await;

    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({ "tarefa": "Quanto é 2+2?", "conversa_id": "nova", "a_partir_de": "velha" })),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id_nova = v["execucao_id"].as_str().unwrap().to_string();
    let nova = esperar(&app, &id_nova, |e| e == "concluida").await;
    assert_eq!(nova["recuperacao"]["situacao"], "recuperado", "{nova}");
    let texto = nova["recuperacao"]["texto"].as_str().unwrap();
    assert!(texto.contains("Quanto é 1+1?"), "{nova}");

    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({ "tarefa": "Quanto é 3+3?", "conversa_id": "outra", "a_partir_de": id_velha })),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id_outra = v["execucao_id"].as_str().unwrap().to_string();
    let outra = esperar(&app, &id_outra, |e| e == "concluida").await;
    assert_eq!(outra["recuperacao"]["situacao"], "recuperado", "{outra}");
    assert!(
        outra["recuperacao"]["texto"]
            .as_str()
            .unwrap()
            .contains("Quanto é 1+1?"),
        "{outra}"
    );

    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({ "tarefa": "Quanto é 4+4?", "conversa_id": "nova", "a_partir_de": "inexistente" })),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND, "{v}");
    assert_eq!(
        v["type"], "https://zylos.dev/errors/origem-inexistente",
        "{v}"
    );

    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({ "tarefa": "Quanto é 5+5?", "conversa_id": "temp", "temporaria": true })),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id_temp = v["execucao_id"].as_str().unwrap().to_string();
    esperar(&app, &id_temp, |e| e == "concluida").await;
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({ "tarefa": "Quanto é 6+6?", "conversa_id": "nova", "a_partir_de": id_temp })),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert_eq!(
        v["type"], "https://zylos.dev/errors/origem-nao-continua",
        "{v}"
    );
}

/// F71.35 e F71.38: com `reuse`, o nó de um bot que mudou roda de novo.
#[tokio::test]
async fn reuse_nao_devolve_a_saida_de_um_bot_que_mudou() {
    use zylos_gateway::orchestrate_api::{execute_dag_com_reuso, DagNode};
    let d = pasta().await;
    let st = estado(d.path());
    let app = zylos_gateway::AppState {
        event_bus: zylos_live_comm::EventBus::new(64, None),
        skills_state: zylos_live_comm::skills_api::SkillsApiState {
            registry: Arc::new(tokio::sync::RwLock::new(
                zylos_skills::SkillRegistry::empty(d.path()),
            )),
            validator: Arc::new(zylos_skills::SkillValidator::default_schema().unwrap()),
            eval_flywheel: Arc::new(tokio::sync::RwLock::new(zylos_skills::EvalFlywheel::empty())),
        },
        swarm: Arc::new(
            zylos_swarm_orchestrator::SwarmOrchestrator::open(":memory:")
                .await
                .unwrap(),
        ),
        ready: Arc::new(std::sync::atomic::AtomicBool::new(true)),
    };
    let nos: Vec<DagNode> = serde_json::from_value(json!([
        {"id": "um", "subsystem": "agente", "action": "calc",
         "payload": {"tarefa": "conta do teste de reuso"}},
    ]))
    .unwrap();
    let reaproveitou = || async {
        let r = execute_dag_com_reuso(&app, Some(&st), &nos, false, true).await;
        assert_eq!(r.succeeded, 1, "{:?}", r.results);
        r.results[0].reused
    };
    assert!(!reaproveitou().await);
    assert!(reaproveitou().await, "nada mudou: vale a saída guardada");
    let bot = d.path().join("bots/calc");
    std::fs::write(bot.join("ALMA.md"), "Outra ALMA").unwrap();
    assert!(!reaproveitou().await, "a ALMA mudou");
    assert!(reaproveitou().await);
    let toml = std::fs::read_to_string(bot.join("bot.toml")).unwrap();
    std::fs::write(
        bot.join("bot.toml"),
        toml.replace("matematica.*", "matematica.calcular"),
    )
    .unwrap();
    assert!(!reaproveitou().await, "as ferramentas mudaram");
    std::fs::write(
        bot.join("bot.toml"),
        toml.replace("modelo = \"m\"", "modelo = \"m2\""),
    )
    .unwrap();
    assert!(!reaproveitou().await, "o modelo mudou");
}

#[tokio::test]
async fn agui_run_compativel_com_http_agent() {
    let (_d, app) = roteador().await;
    let corpo = json!({
        "threadId": "conversa-1",
        "runId": "run-abc",
        "state": {},
        "tools": [],
        "context": [],
        "messages": [
            {"id": "1", "role": "user", "content": "oi"},
            {"id": "2", "role": "assistant", "content": "olá"},
            {"id": "3", "role": "user", "content": [{"type": "text", "text": "Quanto é (17*23)+sqrt(144)?"}]}
        ],
        "forwardedProps": {"bot": "calc"}
    });
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/agui/run")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(corpo.to_string()))
        .unwrap();
    let ev = ler_sse(&app, req).await;
    assert_eq!(ev[0].1["type"], "RUN_STARTED");
    assert_eq!(ev[0].1["threadId"], "conversa-1");
    assert_eq!(ev[0].1["runId"], "run-abc");
    assert_eq!(ev.last().unwrap().1["type"], "RUN_FINISHED");
    // A execução fica consultável pelo mesmo id.
    let (s, v) = pedir(&app, Method::GET, "/api/v1/execucoes/run-abc", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["conversa_id"], "conversa-1");
    assert!(v["mensagens"].as_array().unwrap().len() >= 3);

    // Mesmo runId de novo: conflito. Sem bot: 422.
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/agui/calc/run")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(corpo.to_string()))
        .unwrap();
    let r = app.clone().oneshot(req).await.unwrap();
    assert_eq!(r.status(), StatusCode::CONFLICT);
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/agui/run",
        Some(json!({"messages": [{"role": "user", "content": "x"}]})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn eventos_param_aprovacao_e_cancelamento() {
    let (_d, app) = roteador().await;
    let id = executar(&app, "cuidadoso", "Quanto é 2+2?").await;
    esperar(&app, &id, |e| e == "aguardando_aprovacao").await;
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/cancelar"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let req = Request::builder()
        .uri(format!("/api/v1/execucoes/{id}/eventos"))
        .body(Body::empty())
        .unwrap();
    let ev = ler_sse(&app, req).await;
    let t = tipos(&ev);
    assert!(
        ev.iter()
            .any(|(_, e)| e["name"] == "zylos.aprovacao_pendente"),
        "{t:?}"
    );
    assert_eq!(ev.last().unwrap().1["type"], "RUN_ERROR");
    assert_eq!(ev.last().unwrap().1["code"], "cancelada");
}

fn com_banco(d: &std::path::Path) -> ExecucoesState {
    let b = Banco::abrir(&d.join("execucoes.db")).unwrap();
    estado(d).com_banco(Arc::new(b))
}

#[tokio::test]
async fn execucao_sobrevive_a_reiniciar_o_gateway() {
    let d = pasta().await;
    let app = Router::new().nest("/api/v1", create_execucoes_router(com_banco(d.path())));
    let id = executar(&app, "cuidadoso", "conta").await;
    esperar(&app, &id, |e| e == "aguardando_aprovacao").await;
    let terminada = executar(&app, "calc", "conta").await;
    esperar(&app, &terminada, |e| e == "concluida").await;
    drop(app);

    // "Reinicia": estado novo, mesmo arquivo de banco.
    let st = com_banco(d.path());
    assert!(restaurar(&st).await >= 2);
    let app = Router::new().nest("/api/v1", create_execucoes_router(st));
    let v = esperar(&app, &id, |e| e == "aguardando_aprovacao").await;
    assert_eq!(v["pendentes"][0]["nome"], "matematica.calcular");
    let v = esperar(&app, &terminada, |e| e == "concluida").await;
    assert_eq!(v["resposta"], "Dá 403.");

    // Os eventos de antes continuam lá para quem reconectar.
    let req = Request::builder()
        .uri(format!("/api/v1/execucoes/{id}/eventos"))
        .body(Body::empty())
        .unwrap();
    let antes: Vec<(usize, Value)> = tokio::time::timeout(Duration::from_secs(5), async {
        let r = app.clone().oneshot(req).await.unwrap();
        let mut corpo = r.into_body().into_data_stream();
        use futures_util::StreamExt;
        let mut txt = String::new();
        while let Some(Ok(b)) = corpo.next().await {
            txt.push_str(&String::from_utf8_lossy(&b));
            if txt.contains("aprovacao_pendente") {
                break;
            }
        }
        txt.lines()
            .filter_map(|l| l.strip_prefix("data: "))
            .filter_map(|l| serde_json::from_str(l).ok())
            .enumerate()
            .collect()
    })
    .await
    .unwrap();
    assert_eq!(antes[0].1["type"], "RUN_STARTED");

    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/decidir"),
        Some(json!({"aprovar": true, "quem": "victor"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    let v = esperar(&app, &id, |e| e == "concluida").await;
    assert_eq!(v["resposta"], "Dá 403.");
}

/// 76.1: a execução que esperava aprovação não volta com outro modelo.
#[tokio::test]
async fn espera_de_aprovacao_com_outro_modelo_falha_ao_reiniciar() {
    let d = pasta().await;
    let app = Router::new().nest("/api/v1", create_execucoes_router(com_banco(d.path())));
    let id = executar(&app, "cuidadoso", "conta").await;
    esperar(&app, &id, |e| e == "aguardando_aprovacao").await;
    drop(app);

    let b = Banco::abrir(&d.path().join("execucoes.db")).unwrap();
    let mut gravadas = b.carregar(10).unwrap();
    let e = &mut gravadas[0].execucao;
    e.config_fixada.as_mut().unwrap().modelo = "outro-modelo".into();
    b.salvar(e).unwrap();
    drop(b);

    let st = com_banco(d.path());
    restaurar(&st).await;
    let app = Router::new().nest("/api/v1", create_execucoes_router(st));
    let v = esperar(&app, &id, |e| e == "falhou").await;
    let erro = v["erro"].as_str().unwrap();
    assert!(erro.starts_with("retomada recusada"), "{erro}");
}

#[tokio::test]
async fn bifurcar_de_um_passo() {
    let d = pasta().await;
    let app = Router::new().nest("/api/v1", create_execucoes_router(com_banco(d.path())));
    let id = executar(&app, "calc", "conta").await;
    esperar(&app, &id, |e| e == "concluida").await;

    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/bifurcar"),
        Some(json!({"passo": 1})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let novo = v["execucao_id"].as_str().unwrap().to_string();
    assert_ne!(novo, id);
    let v = esperar(&app, &novo, |e| e == "concluida").await;
    assert_eq!(v["resposta"], "Dá 403.");
    assert_eq!(v["origem"]["execucao_id"], id.as_str());

    // Passo que não existe.
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/execucoes/nao-existe/bifurcar",
        Some(json!({"passo": 1})),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

async fn com_caixa() -> (tempfile::TempDir, Router) {
    use zylos_gateway::approvals_api::{create_approvals_router, ApprovalsState};
    use zylos_gateway::caixa_aprovacoes::Ponte;
    let d = pasta().await;
    let store = zylos_approval::ApprovalStore::connect("sqlite::memory:")
        .await
        .unwrap();
    store.run_migrations().await.unwrap();
    let store = Arc::new(store);
    let ponte = Ponte::nova(store.clone());
    let st = estado(d.path()).com_caixa(ponte.clone());
    let app = Router::new().nest(
        "/api/v1",
        create_execucoes_router(st).merge(
            create_approvals_router(ApprovalsState::new(store).with_ponte(ponte)).layer(
                axum::middleware::from_fn(zylos_gateway::identidade::modo_local),
            ),
        ),
    );
    (d, app)
}

async fn pendentes_na_caixa(app: &Router) -> Vec<Value> {
    let (_, v) = pedir(app, Method::GET, "/api/v1/approvals", None).await;
    v["approvals"].as_array().cloned().unwrap_or_default()
}

#[tokio::test]
async fn pausa_aparece_na_caixa_e_decidir_la_destrava() {
    let (_d, app) = com_caixa().await;
    let id = executar(&app, "cuidadoso", "conta").await;
    esperar(&app, &id, |e| e == "aguardando_aprovacao").await;
    let mut lista = Vec::new();
    for _ in 0..100 {
        lista = pendentes_na_caixa(&app).await;
        if !lista.is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(lista.len(), 1, "{lista:?}");
    assert_eq!(lista[0]["tool_name"], "matematica.calcular");
    assert_eq!(lista[0]["bot_id"], "cuidadoso");

    // "Sempre permitir" na caixa: esta execução segue...
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/approvals/resolve",
        Some(json!({"approval_id": lista[0]["id"], "decision": "allow_always"})),
    )
    .await;
    assert!(s.is_success(), "{s} {v}");
    let v = esperar(&app, &id, |e| e == "concluida").await;
    assert_eq!(v["resposta"], "Dá 403.");

    // ...e a próxima do mesmo bot e ferramenta nem para.
    let id2 = executar(&app, "cuidadoso", "conta de novo").await;
    let v = esperar(&app, &id2, |e| e == "concluida").await;
    assert_eq!(v["resposta"], "Dá 403.");
    assert!(pendentes_na_caixa(&app).await.is_empty());
}

#[tokio::test]
async fn decidir_pela_execucao_limpa_a_caixa() {
    let (_d, app) = com_caixa().await;
    let id = executar(&app, "cuidadoso", "conta").await;
    esperar(&app, &id, |e| e == "aguardando_aprovacao").await;
    for _ in 0..100 {
        if !pendentes_na_caixa(&app).await.is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/decidir"),
        Some(json!({"aprovar": false, "motivo": "não"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    esperar(&app, &id, |e| e != "aguardando_aprovacao" && e != "rodando").await;
    for _ in 0..100 {
        if pendentes_na_caixa(&app).await.is_empty() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("o pedido continuou aberto na caixa");
}

#[tokio::test]
async fn fatos_da_f52_por_bot() {
    let d = pasta().await;
    let app = Router::new().nest("/api/v1", create_execucoes_router(estado(d.path())));
    let id = executar(&app, "calc", "conta").await;
    esperar(&app, &id, |e| e == "concluida").await;
    let (s, v) = pedir(&app, Method::GET, "/api/v1/fatos/calc", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["bot"], "calc");
    assert_eq!(v["modo"], "sombra");
    assert!(v["fatos"].as_array().unwrap().is_empty());
    assert!(v["bloco"].is_null());
    let (s, _) = pedir(&app, Method::DELETE, "/api/v1/fatos/calc/abc123", None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    // F39.62: o histórico do grafo responde (vazio sem fatos ativos) e recusa data inválida.
    let (s, v) = pedir(&app, Method::GET, "/api/v1/fatos/calc/historico", None).await;
    assert_eq!(s, StatusCode::OK);
    assert!(v["fatos"].as_array().unwrap().is_empty());
    let (s, _) = pedir(
        &app,
        Method::GET,
        "/api/v1/fatos/calc/historico?as_of=ontem",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn rastro_custos_e_otlp() {
    // Coletor OTLP falso: guarda o que recebe.
    let recebidos: Arc<std::sync::Mutex<Vec<Value>>> = Default::default();
    let r2 = recebidos.clone();
    let coletor = Router::new()
        .route(
            "/v1/traces",
            post(
                |State(r): State<Arc<std::sync::Mutex<Vec<Value>>>>, Json(v): Json<Value>| async move {
                    r.lock().unwrap().push(v);
                    Json(json!({}))
                },
            ),
        )
        .with_state(r2);
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, coletor).await.unwrap() });

    let d = pasta().await;
    let st = estado(d.path()).com_otlp(zylos_agente::rastro::ExportadorOtlp::novo(&end));
    let app = Router::new().nest("/api/v1", create_execucoes_router(st));
    let id = executar(&app, "calc", "conta").await;
    esperar(&app, &id, |e| e == "concluida").await;

    let (s, v) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{id}/rastro"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let spans = v["spans"].as_array().unwrap();
    assert_eq!(spans[0]["tipo"], "execucao");
    let chat = spans.iter().find(|s| s["tipo"] == "pensamento").unwrap();
    assert_eq!(chat["atributos"]["gen_ai.request.model"], "m");
    assert_eq!(chat["atributos"]["gen_ai.system"], "falso");
    let tool = spans.iter().find(|s| s["tipo"] == "ferramenta").unwrap();
    assert_eq!(tool["atributos"]["gen_ai.tool.name"], "matematica.calcular");
    let soma: f64 = spans[1..]
        .iter()
        .filter_map(|s| s["atributos"]["zylos.custo_usd"].as_f64())
        .sum();
    let total = spans[0]["atributos"]["zylos.custo_usd"].as_f64().unwrap();
    assert!((soma - total).abs() < 1e-12, "{soma} != {total}");

    let (s, v) = pedir(&app, Method::GET, "/api/v1/custos?dias=1", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["por_bot"][0]["bot"], "calc");
    assert_eq!(v["por_modelo"][0]["modelo"], "m");
    assert_eq!(v["por_ferramenta"][0]["ferramenta"], "matematica.calcular");
    assert!((v["total_usd"].as_f64().unwrap() - total).abs() < 1e-12);

    for _ in 0..100 {
        if !recebidos.lock().unwrap().is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let r = recebidos.lock().unwrap();
    assert_eq!(r.len(), 1, "o coletor devia ter recebido um rastro");
    let spans = r[0]["resourceSpans"][0]["scopeSpans"][0]["spans"]
        .as_array()
        .unwrap();
    assert!(spans.iter().any(|s| s["name"] == "chat m"));
}

#[tokio::test]
async fn dataset_e_experimento_ab() {
    let d = pasta().await;
    let st = estado(d.path()).com_avaliacoes(d.path().join("avaliacoes"));
    let app = Router::new().nest("/api/v1", create_execucoes_router(st));

    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/datasets",
        Some(json!({
            "nome": "contas",
            "casos": [
                {"entrada": "quanto é (17*23)+sqrt(144)?", "criterios": [{"tipo": "contem", "valor": "403"}]},
                {"entrada": "quanto é 1+1?", "esperado": "2"},
            ]
        })),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let ds = v["id"].as_str().unwrap().to_string();

    // Critério ruim é recusado.
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/datasets/{ds}/casos"),
        Some(json!({"entrada": "x", "criterios": [{"tipo": "regex", "padrao": "("}]})),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);

    // Uma execução vira caso.
    let id = executar(&app, "calc", "conta da execução").await;
    esperar(&app, &id, |e| e == "concluida").await;
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/datasets/{ds}/casos"),
        Some(json!({"execucao_id": id})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["entrada"], "conta da execução");
    assert_eq!(v["esperado"], "Dá 403.");

    let (s, v) = pedir(&app, Method::GET, "/api/v1/datasets", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["datasets"][0]["casos"], 3);

    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/experimentos",
        Some(json!({"dataset": ds, "lados": [{"bot": "calc", "rotulo": "A"}, {"bot": "calc", "rotulo": "B"}]})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let ex = v["experimento_id"].as_str().unwrap().to_string();
    let mut v = Value::Null;
    for _ in 0..300 {
        v = pedir(
            &app,
            Method::GET,
            &format!("/api/v1/experimentos/{ex}"),
            None,
        )
        .await
        .1;
        if v["estado"] == "concluido" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert_eq!(v["estado"], "concluido", "{v}");
    assert_eq!(v["rodadas"].as_array().unwrap().len(), 6);
    // 63.14: sem juiz, três casos.
    assert_eq!(v["regua"]["motor"], "sem juiz", "{v}");
    assert_eq!(v["regua"]["amostra"], 3);
    for lado in v["resumo"].as_array().unwrap() {
        // O falso sempre responde "Dá 403.": acerta 2 de 3.
        let n = lado["nota_media"].as_f64().unwrap();
        assert!((n - 2.0 / 3.0).abs() < 1e-9, "{lado}");
        assert!(lado["custo_usd"].as_f64().unwrap() > 0.0);
        assert_eq!(lado["falhas"], 0);
    }
    // Cada rodada é uma execução normal, com rastro.
    let eid = v["rodadas"][0]["execucao_id"].as_str().unwrap();
    let (s, _) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{eid}/rastro"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
}

#[tokio::test]
async fn delega_para_um_subagente_de_verdade() {
    let (_d, app) = roteador().await;
    let id = executar(&app, "chefe", "faça a conta com ajuda").await;
    let v = esperar(&app, &id, |e| e == "concluida" || e == "falhou").await;
    assert_eq!(v["estado"], "concluida", "{v}");
    let r = v["resposta"].as_str().unwrap();
    assert!(r.contains("Subagente calc") && r.contains("Dá 403."), "{r}");
    assert_eq!(v["plano"][0]["descricao"], "delegar a conta");

    // A filha é uma execução normal, com pai e na lista.
    let (_, l) = pedir(&app, Method::GET, "/api/v1/execucoes?bot=calc", None).await;
    let filha = l["execucoes"][0]["id"].as_str().unwrap().to_string();
    let (_, f) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{filha}"),
        None,
    )
    .await;
    assert_eq!(f["pai_id"], id.as_str());
    assert_eq!(f["estado"], "concluida");
    // O custo da filha entrou no pai.
    let custo_filha = f["gasto"]["custo_usd"].as_f64().unwrap();
    assert!(v["gasto"]["custo_usd"].as_f64().unwrap() > custo_filha);

    // 104.3: a economia da mãe diz quanto custou dividir; a da filha, que não delegou, não.
    let (_, eco) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{id}/economia"),
        None,
    )
    .await;
    let d = &eco["divisao"];
    assert_eq!((&d["ajudantes"], &d["terminaram"]), (&json!(1), &json!(1)));
    assert_eq!(d["custo_ajudantes_usd"], custo_filha);
    let (_, eco) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{filha}/economia"),
        None,
    )
    .await;
    assert!(
        eco["linhas"].is_array() && eco["divisao"].is_null(),
        "{eco}"
    );

    // O evento de delegação aparece no fluxo AG-UI do pai.
    let req = Request::builder()
        .uri(format!("/api/v1/execucoes/{id}/eventos"))
        .body(Body::empty())
        .unwrap();
    let evs = ler_sse(&app, req).await;
    assert!(evs.iter().any(|(_, e)| e["name"] == "zylos.delegou"));
    assert!(evs
        .iter()
        .any(|(_, e)| e["type"] == "STATE_DELTA" && e["delta"][0]["path"] == "/plano"));
}

#[tokio::test]
async fn aprovacao_do_subagente_aparece_na_mae_e_a_decisao_chega_nele() {
    // B7 (rodada 2): a filha parava pedindo aprovação, a mãe não mostrava nada, o prazo da mãe
    // corria enquanto ninguém aprovava e ela terminava sem resposta.
    let (_d, app) = roteador().await;
    // O prazo tem folga para o trabalho da mãe: com 2 s, uma máquina cheia estourava sozinha.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/chefe/executar",
        Some(json!({"tarefa": "faça a conta com o cuidadoso", "limites": {"max_segundos": 6}})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["execucao_id"].as_str().unwrap().to_string();

    // A filha para pedindo aprovação; a mãe mostra o pedido dela.
    let mut mae = Value::Null;
    for _ in 0..200 {
        mae = pedir(&app, Method::GET, &format!("/api/v1/execucoes/{id}"), None)
            .await
            .1;
        if mae["aguardando_subagente"].is_object() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    let pedido = &mae["aguardando_subagente"];
    assert_eq!(pedido["estado"], "aguardando_aprovacao", "{mae}");
    assert_eq!(pedido["bot"], "cuidadoso");
    assert!(
        pedido["pendentes"][0]["nome"]
            .as_str()
            .is_some_and(|n| n.contains("calcular")),
        "{pedido}"
    );
    assert_eq!(mae["estado"], "rodando");
    let filha = pedido["execucao_id"].as_str().unwrap().to_string();
    assert_ne!(filha, id);

    // A pessoa demora mais que o prazo inteiro da mãe (6 s): a espera não conta no prazo.
    tokio::time::sleep(Duration::from_millis(6_500)).await;

    // A decisão dada na mãe chega à filha.
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/decidir"),
        Some(json!({"aprovar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let v = esperar(&app, &id, |e| e == "concluida" || e == "falhou").await;
    assert_eq!(v["estado"], "concluida", "{v}");
    let r = v["resposta"].as_str().unwrap();
    assert!(
        r.contains("Subagente cuidadoso") && r.contains("Dá 403."),
        "{r}"
    );
    assert!(v.get("aguardando_subagente").is_none(), "{v}");
    assert!(
        v["gasto"]["segundos_esperando_subagentes"]
            .as_f64()
            .unwrap()
            >= 6.0,
        "{}",
        v["gasto"]
    );
    let (_, f) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{filha}"),
        None,
    )
    .await;
    assert_eq!(f["estado"], "concluida");

    let req = Request::builder()
        .uri(format!("/api/v1/execucoes/{id}/eventos"))
        .body(Body::empty())
        .unwrap();
    // O fluxo da mãe avisou do pedido e da volta da filha.
    let evs = ler_sse(&app, req).await;
    let nomes: Vec<&str> = evs.iter().filter_map(|(_, e)| e["name"].as_str()).collect();
    let a = nomes
        .iter()
        .position(|n| *n == "zylos.subagente_aguardando");
    let b = nomes.iter().position(|n| *n == "zylos.subagente_retomou");
    assert!(a.is_some() && b > a, "{nomes:?}");
}

#[tokio::test]
async fn delegar_lista_os_bots_e_recusa_nome_inventado() {
    // B14 (rodada 2): o esquema não dizia os bots; o modelo inventava um nome e levava 404.
    let (_d, app) = roteador().await;
    let id = executar(&app, "chefe", "faça a conta com o fantasma").await;
    let v = esperar(&app, &id, |e| e == "concluida" || e == "falhou").await;
    let r = v["resposta"].as_str().unwrap_or_default();
    // O erro volta ao modelo com os nomes certos, e nenhuma filha foi criada.
    assert!(
        r.contains("fantasma") && r.contains("calc") && r.contains("cuidadoso"),
        "{r}"
    );
    let (_, l) = pedir(&app, Method::GET, "/api/v1/execucoes", None).await;
    assert_eq!(l["execucoes"].as_array().unwrap().len(), 1, "{l}");
}

#[tokio::test]
async fn fluxo_com_agentes_em_paralelo_condicao_e_ferramenta() {
    let d = pasta().await;
    let st = estado(d.path());
    let nos: Vec<zylos_gateway::orchestrate_api::DagNode> = serde_json::from_value(json!([
        {"id": "um", "subsystem": "agente", "action": "calc", "payload": {"tarefa": "conta"}},
        {"id": "dois", "subsystem": "agente", "action": "calc", "payload": {"tarefa": "outra conta"}},
        {"id": "deu", "subsystem": "condicao", "action": "se",
         "payload": {"valor": "{{um.resposta}}", "contem": "403"}, "depends_on": ["um", "dois"]},
        {"id": "soma", "subsystem": "ferramenta", "action": "matematica.calcular",
         "payload": {"expressao": "{{um.passos}} + {{dois.passos}}"}, "depends_on": ["deu"]},
        {"id": "senao", "subsystem": "ferramenta", "action": "matematica.calcular",
         "payload": {"expressao": "0"}, "depends_on": ["deu"], "ramo": false}
    ]))
    .unwrap();
    let r = zylos_gateway::orchestrate_api::executar_fluxo(&st, &nos, false)
        .await
        .unwrap();
    let v = serde_json::to_value(&r).unwrap();
    assert_eq!(r.succeeded, 4, "{v}");
    assert_eq!(r.skipped, 1, "{v}");
    let ids: Vec<&str> = r.results.iter().map(|x| x.node_id.as_str()).collect();
    assert_eq!(ids, ["um", "dois", "deu", "soma", "senao"]);
    let um = &r.results[0].output;
    assert_eq!(um["estado"], "concluida");
    assert!(um["resposta"].as_str().unwrap().contains("403"), "{um}");
    assert!(um["custo_usd"].as_f64().unwrap() > 0.0);
    // Cada nó agente é uma execução de verdade, com id próprio.
    assert_ne!(
        r.results[0].output["execucao_id"],
        r.results[1].output["execucao_id"]
    );
    let passos = um["passos"].as_u64().unwrap();
    assert_eq!(
        r.results[3].output["texto"],
        (passos * 2).to_string(),
        "{v}"
    );
    assert!(r.results[4].skipped);

    // DAG inválido não roda nada.
    let ruim: Vec<zylos_gateway::orchestrate_api::DagNode> = serde_json::from_value(
        json!([{"id": "a", "subsystem": "condicao", "action": "se", "depends_on": ["x"]}]),
    )
    .unwrap();
    let fora = zylos_gateway::orchestrate_api::executar_fluxo(&st, &ruim, false)
        .await
        .unwrap_err();
    assert_eq!(fora[0].node_id, "a");
}

#[tokio::test]
async fn portao_reprovado_para_o_fluxo_e_mostra_o_motivo() {
    use zylos_gateway::orchestrate_api::{executar_fluxo, DagNode};
    let d = pasta().await;
    let st = estado(d.path());
    let proj = tempfile::tempdir().unwrap();
    let etapa = proj.path().join("etapas/01");
    std::fs::create_dir_all(&etapa).unwrap();
    std::fs::write(etapa.join("check.md"), "fail: faltou citar a fonte\n").unwrap();
    let pasta_proj = proj.path().to_string_lossy().to_string();
    let nos: Vec<DagNode> = serde_json::from_value(json!([
        {"id": "checar", "subsystem": "portao", "action": "checar",
         "payload": {"arquivo": "etapas/01/check.md", "pasta": pasta_proj}},
        {"id": "depois", "subsystem": "ferramenta", "action": "matematica.calcular",
         "payload": {"expressao": "1 + 1"}, "depends_on": ["checar"]}
    ]))
    .unwrap();

    let r = executar_fluxo(&st, &nos, false).await.unwrap();
    assert_eq!(r.succeeded, 0);
    assert!(!r.results[0].success);
    let erro = r.results[0].error.clone().unwrap_or_default();
    assert!(erro.contains("faltou citar a fonte"), "{erro}");
    assert!(!r.results[1].success);
    assert_eq!(r.results[1].output, Value::Null);

    std::fs::write(etapa.join("check.md"), "pass\n").unwrap();
    let r = executar_fluxo(&st, &nos, false).await.unwrap();
    assert_eq!(r.succeeded, 2);
    assert_eq!(r.results[1].output["texto"], "2");

    let fora: Vec<DagNode> = serde_json::from_value(json!([
        {"id": "checar", "subsystem": "portao", "action": "checar",
         "payload": {"arquivo": "../fora.md", "pasta": pasta_proj}}
    ]))
    .unwrap();
    let r = executar_fluxo(&st, &fora, false).await.unwrap();
    assert!(!r.results[0].success);
    let erro = r.results[0].error.clone().unwrap_or_default();
    assert!(erro.contains("arquivo do portão"), "{erro}");
}

/// Um nó `agente` do bot "calc" com o contrato da etapa dentro de `pasta`.
fn etapa(pasta: &std::path::Path, contrato: &str) -> Vec<zylos_gateway::orchestrate_api::DagNode> {
    serde_json::from_value(json!([{
        "id": "etapa", "subsystem": "agente", "action": "calc",
        "payload": {"contrato": contrato, "pasta": pasta.to_string_lossy()}
    }]))
    .unwrap()
}

#[tokio::test]
async fn etapa_com_contrato_le_a_saida_editada_da_anterior() {
    use zylos_gateway::orchestrate_api::executar_fluxo;
    let d = pasta().await;
    let st = estado(d.path());
    let proj = tempfile::tempdir().unwrap();
    let etapas = proj.path().join("etapas");
    std::fs::create_dir_all(etapas.join("01")).unwrap();
    std::fs::create_dir_all(etapas.join("02")).unwrap();
    std::fs::write(
        etapas.join("01/CONTEXT.md"),
        "# Etapa 01\n\n## Processo\nResponda.\n\n## Saídas\n- output/r.md\n\n## Checagem\nConfira.\n",
    )
    .unwrap();
    std::fs::write(
        etapas.join("02/CONTEXT.md"),
        "# Etapa 02\n\n## Entradas\n- ../01/output/r.md\n\n## Processo\nRevise.\n\n## Checagem\nConfira.\n",
    )
    .unwrap();

    let r = executar_fluxo(&st, &etapa(proj.path(), "etapas/01/CONTEXT.md"), false)
        .await
        .unwrap();
    let saida = &r.results[0].output;
    assert!(r.results[0].success, "{:?}", r.results[0].error);
    assert_eq!(saida["saida_arquivo"], "etapas/01/output/r.md");
    let gravado = std::fs::read_to_string(etapas.join("01/output/r.md")).unwrap();
    assert_eq!(saida["resposta"], gravado.as_str());

    // Rodar de novo sem ninguém mexer: a saída ainda é a que o zylos gravou, então é regravada.
    let r = executar_fluxo(&st, &etapa(proj.path(), "etapas/01/CONTEXT.md"), false)
        .await
        .unwrap();
    assert_eq!(
        r.results[0].output["saida_arquivo"],
        "etapas/01/output/r.md"
    );

    std::fs::write(etapas.join("01/output/r.md"), "corrigido pela pessoa").unwrap();
    // Editada à mão: rodar a etapa 01 de novo mantém a edição e avisa.
    let r = executar_fluxo(&st, &etapa(proj.path(), "etapas/01/CONTEXT.md"), false)
        .await
        .unwrap();
    assert!(r.results[0].success, "{:?}", r.results[0].error);
    assert!(r.results[0].output.get("saida_arquivo").is_none());
    assert_eq!(
        r.results[0].output["saida_mantida"],
        "etapas/01/output/r.md"
    );
    assert_eq!(
        std::fs::read_to_string(etapas.join("01/output/r.md")).unwrap(),
        "corrigido pela pessoa"
    );
    let r = executar_fluxo(&st, &etapa(proj.path(), "etapas/02/CONTEXT.md"), false)
        .await
        .unwrap();
    assert!(r.results[0].success, "{:?}", r.results[0].error);
    let id = r.results[0].output["execucao_id"]
        .as_str()
        .unwrap()
        .to_string();
    let app = Router::new().nest("/api/v1", create_execucoes_router(st.clone()));
    let (_, v) = pedir(&app, Method::GET, &format!("/api/v1/execucoes/{id}"), None).await;
    let tarefa = v["tarefa"].as_str().unwrap_or_default();
    assert!(tarefa.contains("corrigido pela pessoa"), "{tarefa}");
    assert!(!tarefa.contains(&gravado), "{tarefa}");

    // Apagada: a etapa grava de novo.
    std::fs::remove_file(etapas.join("01/output/r.md")).unwrap();
    let r = executar_fluxo(&st, &etapa(proj.path(), "etapas/01/CONTEXT.md"), false)
        .await
        .unwrap();
    assert_eq!(
        r.results[0].output["saida_arquivo"],
        "etapas/01/output/r.md"
    );
}

/// F45.4: o check.md que ficou de outra rodada (editado à mão, a etapa não o trocou) não vale.
#[tokio::test]
async fn portao_recusa_checagem_mais_velha_que_a_etapa() {
    use zylos_gateway::orchestrate_api::{executar_fluxo, DagNode};
    let d = pasta().await;
    let st = estado(d.path());
    let proj = tempfile::tempdir().unwrap();
    let e = proj.path().join("e");
    std::fs::create_dir_all(&e).unwrap();
    std::fs::write(
        e.join("CONTEXT.md"),
        "## Processo\nConfira.\n\n## Saídas\n- check.md\n\n## Checagem\npass ou fail.\n",
    )
    .unwrap();
    std::fs::write(e.join("check.md"), "pass\n").unwrap();
    // De uma rodada antiga: no Windows o check.md escrito agora pode cair no mesmo
    // milissegundo do começo da etapa e passar por novo.
    std::fs::File::options()
        .write(true)
        .open(e.join("check.md"))
        .unwrap()
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(60))
        .unwrap();
    let pasta_proj = proj.path().to_string_lossy().to_string();
    let nos: Vec<DagNode> = serde_json::from_value(json!([
        {"id": "etapa", "subsystem": "agente", "action": "calc",
         "payload": {"contrato": "e/CONTEXT.md", "pasta": pasta_proj}},
        {"id": "portao", "subsystem": "portao", "action": "checar",
         "payload": {"arquivo": "e/check.md", "pasta": pasta_proj}, "depends_on": ["etapa"]}
    ]))
    .unwrap();
    let r = executar_fluxo(&st, &nos, false).await.unwrap();
    assert_eq!(r.results[0].output["saida_mantida"], "e/check.md");
    let erro = r.results[1].error.clone().unwrap_or_default();
    assert!(erro.contains("check.md mais velho que a etapa"), "{erro}");
}

#[tokio::test]
async fn contrato_que_passa_do_teto_bloqueia_o_no() {
    let d = pasta().await;
    let st = estado(d.path());
    let proj = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(proj.path().join("e")).unwrap();
    std::fs::write(
        proj.path().join("e/CONTEXT.md"),
        "---\nteto_tokens: 5\nao_estourar: bloquear\n---\n## Processo\nResponda.\n\n## Checagem\nConfira.\n",
    )
    .unwrap();
    let r = zylos_gateway::orchestrate_api::executar_fluxo(
        &st,
        &etapa(proj.path(), "e/CONTEXT.md"),
        false,
    )
    .await
    .unwrap();
    assert_eq!(r.succeeded, 0);
    let erro = r.results[0].error.clone().unwrap_or_default();
    assert!(erro.contains("passa do teto"), "{erro}");
}

#[test]
fn pasta_fixa_so_dentro_das_aprovadas() {
    use zylos_gateway::execucoes_api::pasta_aprovada;
    let d = tempfile::tempdir().unwrap();
    let repo = d.path().join("projetos").join("app");
    std::fs::create_dir_all(&repo).unwrap();
    let fora = d.path().join("outro");
    std::fs::create_dir_all(&fora).unwrap();
    let aprovadas = vec![d.path().join("projetos")];
    assert!(pasta_aprovada(&repo, &aprovadas).is_ok());
    // `..` não escapa: a comparação é com o caminho canônico.
    let fuga = d.path().join("projetos").join("..").join("outro");
    assert!(pasta_aprovada(&fuga, &aprovadas).is_err());
    assert!(pasta_aprovada(&fora, &aprovadas).is_err());
    assert!(pasta_aprovada(&repo, &[]).is_err());
    assert!(pasta_aprovada(&d.path().join("nada"), &aprovadas).is_err());
}

/// A imagem anexada chega ao modelo como imagem; se o provedor a recusa, o modelo fica sabendo
/// que não a vê, em vez de inventar (135, 136 e 139).
#[tokio::test]
async fn imagem_anexada_chega_ao_modelo_ou_ele_sabe_que_nao_ve() {
    type Corpos = Arc<std::sync::Mutex<Vec<String>>>;
    let corpos = Corpos::default();
    let falso = Router::new()
        .route(
            "/v1/chat/completions",
            post(|State(corpos): State<Corpos>, c: String| async move {
                let tem_imagem = c.contains("image_url");
                corpos.lock().unwrap().push(c);
                if tem_imagem {
                    let erro = json!({"error": {"message": "this model does not support image input"}});
                    return (StatusCode::BAD_REQUEST, Json(erro));
                }
                let resposta = json!({
                    "choices": [{"message": {"content": "Não consigo ver a imagem."}, "finish_reason": "stop"}],
                    "usage": {"prompt_tokens": 10, "completion_tokens": 1}
                });
                (StatusCode::OK, Json(resposta))
            }),
        )
        .with_state(corpos.clone());
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = l.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(l, falso).await.unwrap() });

    let d = pasta().await;
    std::fs::write(
        d.path().join("provedores.toml"),
        format!("[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"http://{end}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"),
    )
    .unwrap();
    let arquivos = d.path().join("files");
    std::fs::create_dir_all(arquivos.join("anexos")).unwrap();
    std::fs::write(arquivos.join("anexos/foto.png"), b"\x89PNG\r\n\x1a\nresto").unwrap();
    let st = estado(d.path()).com_arquivos(&arquivos);
    let app = Router::new().nest("/api/v1", create_execucoes_router(st));
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/mudo/executar",
        Some(json!({
            "tarefa": "o que há na foto?",
            "anexos": [{"folder": "anexos", "name": "foto.png"}]
        })),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let fim = esperar(&app, v["execucao_id"].as_str().unwrap(), |e| {
        e == "concluida" || e == "falhou"
    })
    .await;
    assert_eq!(fim["estado"], "concluida", "{fim}");
    let corpos = corpos.lock().unwrap();
    // "iVBORw0KGgpyZXN0bw==" é o PNG acima em base64.
    assert!(corpos[0].contains("data:image/png;base64,iVBORw0KGgpyZXN0bw=="));
    assert!(!corpos[1].contains("image_url"));
    assert!(corpos[1].contains("você não consegue ver"), "{}", corpos[1]);
}

#[tokio::test]
async fn anexos_vao_para_o_espaco_da_execucao() {
    let d = pasta().await;
    let arquivos = d.path().join("files");
    std::fs::create_dir_all(arquivos.join("anexos")).unwrap();
    std::fs::write(arquivos.join("anexos").join("notas.csv"), "a,b\n1,2\n").unwrap();
    let st = estado(d.path()).com_arquivos(&arquivos);
    let app = Router::new().nest("/api/v1", create_execucoes_router(st));

    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({
            "tarefa": "some a planilha",
            "anexos": [{"folder": "anexos", "name": "notas.csv"}]
        })),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["execucao_id"].as_str().unwrap().to_string();
    let copia = d
        .path()
        .join("espacos")
        .join(&id)
        .join("anexos")
        .join("notas.csv");
    assert_eq!(std::fs::read_to_string(&copia).unwrap(), "a,b\n1,2\n");
    let fim = esperar(&app, &id, |e| e == "concluida").await;
    assert!(
        fim["tarefa"]
            .as_str()
            .unwrap()
            .contains("anexos/notas.csv (8 B)"),
        "{fim}"
    );

    // Arquivo que não foi enviado antes, ou nome que tenta sair da pasta: 422, nada começa.
    for nome in ["sumiu.csv", "../segredo", ".env"] {
        let (s, v) = pedir(
            &app,
            Method::POST,
            "/api/v1/bots/calc/executar",
            Some(json!({"tarefa": "x", "anexos": [{"folder": "anexos", "name": nome}]})),
        )
        .await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{nome}: {v}");
    }
    let muitos: Vec<Value> = (0..21)
        .map(|_| json!({"folder": "anexos", "name": "notas.csv"}))
        .collect();
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({"tarefa": "x", "anexos": muitos})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn colecao_solta_no_chat_vai_citada_na_tarefa() {
    let d = pasta().await;
    let st = estado(d.path()).com_documentos(d.path().join("documentos"));
    let indice = st
        .areas
        .documentos
        .indice(zylos_agente::TENANT_LOCAL)
        .unwrap();
    for n in ["manual/instalar.md", "manual/usar.md"] {
        indice
            .adicionar("Manual do Produto", n, "soltar", "# Título\ntexto")
            .await
            .unwrap();
    }
    let app = Router::new().nest("/api/v1", create_execucoes_router(st));

    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({"tarefa": "resuma o manual", "colecoes": ["Manual do Produto"]})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["execucao_id"].as_str().unwrap().to_string();
    let fim = esperar(&app, &id, |e| e == "concluida").await;
    let tarefa = fim["tarefa"].as_str().unwrap();
    assert!(
        tarefa.starts_with("resuma o manual")
            && tarefa.contains("\"Manual do Produto\" (2 documentos)")
            && tarefa.contains("documentos.buscar"),
        "{tarefa}"
    );

    // Coleção que não existe, ou coleções demais: 422 e nada começa.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({"tarefa": "x", "colecoes": ["sumiu"]})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert_eq!(
        v["type"].as_str().unwrap_or_default().rsplit('/').next(),
        Some("colecao-inexistente"),
        "{v}"
    );
    let muitas: Vec<&str> = vec!["Manual do Produto"; 6];
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({"tarefa": "x", "colecoes": muitas})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[test]
fn pasta_real_so_leitura_tira_escrita_e_com_escrita_pede_aprovacao() {
    use zylos_ferramentas::Efeito;
    use zylos_gateway::execucoes_api::ajustar_para_pasta_real;
    let todas = Registro::com_nativas();
    let efeito = |r: &Registro, n: &str| r.perfil(n).map(|p| p.efeito);
    assert_eq!(
        efeito(&todas, "arquivos.escrever"),
        Some(Efeito::EscritaLocal)
    );

    let mut ap = zylos_pensar::bots::SecaoAprovacao::default();
    let so_le = ajustar_para_pasta_real(todas.clone(), &mut ap, true);
    assert!(so_le.perfil("arquivos.ler").is_some());
    assert!(so_le.perfil("arquivos.escrever").is_none());
    assert!(so_le.perfil("arquivos.editar").is_none());
    assert!(so_le
        .nomes()
        .all(|n| matches!(efeito(&so_le, n), Some(Efeito::Leitura | Efeito::Rede))));
    assert!(ap.sempre.is_empty());

    let mut ap = zylos_pensar::bots::SecaoAprovacao {
        nunca: vec!["arquivos.*".into()],
        ..Default::default()
    };
    let com_escrita = ajustar_para_pasta_real(todas.clone(), &mut ap, false);
    assert_eq!(com_escrita.len(), todas.len());
    assert!(ap.sempre.contains(&"arquivos.escrever".to_string()));
    assert!(ap.sempre.contains(&"arquivos.editar".to_string()));
    assert!(!ap.sempre.contains(&"arquivos.ler".to_string()));
    // `sempre` vence o `nunca` do bot: a escrita na pasta real pede aprovação mesmo assim.
    let perfil = com_escrita.perfil("arquivos.escrever").unwrap();
    assert!(zylos_agente::precisa_aprovacao(perfil, &ap));
}

// ---- F16: identidade e isolamento por tenant ----

async fn pedir_como(
    app: &Router,
    token: &str,
    metodo: Method,
    uri: &str,
    corpo: Option<Value>,
) -> (StatusCode, Value) {
    let mut b = Request::builder()
        .method(metodo)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"));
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

/// O cenário da auditoria: um leitor de outro tenant listava as execuções do admin.
#[tokio::test]
async fn outro_tenant_nao_ve_nem_mexe_nas_execucoes() {
    use zylos_auth::tokens::CreateTokenRequest;
    use zylos_auth::{TokenConfig, TokenService};
    use zylos_gateway::api_auth::{exigir_auth, ApiAuth};

    let d = pasta().await;
    let svc = TokenService::new(TokenConfig {
        secret: "segredo-de-teste-f16-0123456789abcdef".into(),
        ..TokenConfig::default()
    })
    .unwrap();
    let app = Router::new()
        .nest(
            "/api/v1",
            zylos_gateway::execucoes_api::create_execucoes_router(estado(d.path())),
        )
        .layer(axum::middleware::from_fn_with_state(
            ApiAuth::new(Some(svc.clone())),
            exigir_auth,
        ));
    let token = |user: &str, tenant: &str, papeis: &[&str]| {
        svc.create_token(&CreateTokenRequest {
            user_id: user.into(),
            tenant_id: tenant.into(),
            roles: papeis.iter().map(|r| r.to_string()).collect(),
            name: None,
        })
        .unwrap()
        .access_token
    };
    let ana = token("ana", "acme", &["operador"]);
    let bia = token("bia", "acme", &["viewer"]);
    let intruso_leitor = token("zé", "outra", &["viewer"]);
    let intruso_admin = token("zé", "outra", &["admin"]);

    // Sem token nem chega no handler.
    let (s, _) = pedir(&app, Method::GET, "/api/v1/execucoes", None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);

    let (s, v) = pedir_como(
        &app,
        &ana,
        Method::POST,
        "/api/v1/bots/cuidadoso/executar",
        Some(json!({"tarefa": "conta"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["execucao_id"].as_str().unwrap().to_string();
    let url = format!("/api/v1/execucoes/{id}");
    let mut parada = Value::Null;
    for _ in 0..200 {
        let (_, v) = pedir_como(&app, &ana, Method::GET, &url, None).await;
        if v["estado"] == "aguardando_aprovacao" {
            parada = v;
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert_eq!(parada["tenant"], "acme");
    assert_eq!(parada["dono"], "acme:ana");

    for intruso in [&intruso_leitor, &intruso_admin] {
        let (s, v) = pedir_como(&app, intruso, Method::GET, "/api/v1/execucoes", None).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(v["execucoes"], json!([]), "outro tenant não lista nada");
        for (metodo, caminho, corpo) in [
            (Method::GET, url.clone(), None),
            (Method::GET, format!("{url}/eventos"), None),
            (Method::POST, format!("{url}/cancelar"), None),
            (
                Method::POST,
                format!("{url}/decidir"),
                Some(json!({"aprovar": true})),
            ),
            (
                Method::POST,
                format!("{url}/bifurcar"),
                Some(json!({"passo": 1})),
            ),
        ] {
            let (s, _) = pedir_como(&app, intruso, metodo.clone(), &caminho, corpo).await;
            // Decidir é rota de admin: o leitor para no middleware (403 para qualquer id,
            // então não conta nada); o admin de outro tenant chega no handler e leva 404.
            let esperado = if caminho.ends_with("/decidir") && intruso == &intruso_leitor {
                StatusCode::FORBIDDEN
            } else {
                StatusCode::NOT_FOUND
            };
            assert_eq!(s, esperado, "{metodo} {caminho}");
        }
    }

    // Mesmo tenant: o leitor vê, mas não executa nem cancela a execução da Ana.
    let (_, v) = pedir_como(&app, &bia, Method::GET, "/api/v1/execucoes", None).await;
    assert_eq!(v["execucoes"].as_array().unwrap().len(), 1);
    let (s, _) = pedir_como(&app, &bia, Method::POST, &format!("{url}/cancelar"), None).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = pedir_como(
        &app,
        &bia,
        Method::POST,
        "/api/v1/bots/cuidadoso/executar",
        Some(json!({"tarefa": "conta"})),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // A dona cancela.
    let (s, v) = pedir_como(&app, &ana, Method::POST, &format!("{url}/cancelar"), None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
}

/// Datasets e experimentos ficam no tenant de quem os criou.
#[tokio::test]
async fn cada_tenant_tem_os_seus_datasets() {
    use zylos_auth::tokens::CreateTokenRequest;
    use zylos_auth::{TokenConfig, TokenService};
    use zylos_gateway::api_auth::{exigir_auth, ApiAuth};

    let d = pasta().await;
    let svc = TokenService::new(TokenConfig {
        secret: "segredo-de-teste-f16-0123456789abcdef".into(),
        ..TokenConfig::default()
    })
    .unwrap();
    let app = Router::new()
        .nest(
            "/api/v1",
            zylos_gateway::execucoes_api::create_execucoes_router(
                estado(d.path()).com_avaliacoes(d.path().join("avaliacoes")),
            ),
        )
        .layer(axum::middleware::from_fn_with_state(
            ApiAuth::new(Some(svc.clone())),
            exigir_auth,
        ));
    let token = |user: &str, tenant: &str, papeis: &[&str]| {
        svc.create_token(&CreateTokenRequest {
            user_id: user.into(),
            tenant_id: tenant.into(),
            roles: papeis.iter().map(|r| r.to_string()).collect(),
            name: None,
        })
        .unwrap()
        .access_token
    };
    let ana = token("ana", "acme", &["operador"]);
    let leitor = token("leo", "acme", &["viewer"]);
    let ze = token("zé", "../outra", &["admin"]);

    let ds = serde_json::json!({"nome": "base", "casos": [{"entrada": "oi"}]});
    let (s, v) = pedir_como(
        &app,
        &ana,
        Method::POST,
        "/api/v1/datasets",
        Some(ds.clone()),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let id = v["id"].as_str().unwrap().to_string();
    let (s, _) = pedir_como(&app, &leitor, Method::POST, "/api/v1/datasets", Some(ds)).await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    let (_, v) = pedir_como(&app, &leitor, Method::GET, "/api/v1/datasets", None).await;
    assert_eq!(v["datasets"].as_array().unwrap().len(), 1, "{v}");
    let (_, v) = pedir_como(&app, &ze, Method::GET, "/api/v1/datasets", None).await;
    assert_eq!(v["datasets"], serde_json::json!([]), "{v}");
    let uri = format!("/api/v1/datasets/{id}");
    let (s, _) = pedir_como(&app, &ze, Method::GET, &uri, None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = pedir_como(&app, &ze, Method::DELETE, &uri, None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let exp = serde_json::json!({"dataset": id, "lados": [{"bot": "eco"}]});
    let (s, _) = pedir_como(&app, &ze, Method::POST, "/api/v1/experimentos", Some(exp)).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = pedir_como(&app, &ana, Method::GET, &uri, None).await;
    assert_eq!(s, StatusCode::OK);
    // O tenant estranho não escapou da pasta de avaliações.
    assert!(d.path().join("avaliacoes/.tenants/acme/datasets").is_dir());
    assert!(!d.path().join("outra").exists());
}

/// F16 16.4: o espaço de trabalho de uma execução fica na raiz do tenant de quem a pediu.
#[tokio::test]
async fn espaco_da_execucao_fica_no_tenant() {
    use zylos_auth::tokens::CreateTokenRequest;
    use zylos_auth::{TokenConfig, TokenService};
    use zylos_gateway::api_auth::{exigir_auth, ApiAuth};

    let d = pasta().await;
    let arquivos = d.path().join("files");
    // O anexo da acme mora na pasta de arquivos da acme.
    let da_acme = arquivos.join(".tenants").join("acme").join("anexos");
    std::fs::create_dir_all(&da_acme).unwrap();
    std::fs::write(da_acme.join("notas.csv"), "a,b\n").unwrap();
    let st = estado(d.path()).com_arquivos(&arquivos);
    assert_eq!(st.espacos_do_tenant("local"), d.path().join("espacos"));
    assert_eq!(
        st.espacos_do_tenant("../fora"),
        d.path().join("espacos/.tenants/x.2e2e2f666f7261"),
        "tenant com caractere estranho não sai da raiz"
    );
    let svc = TokenService::new(TokenConfig {
        secret: "segredo-de-teste-f16-0123456789abcdef".into(),
        ..TokenConfig::default()
    })
    .unwrap();
    let app = Router::new()
        .nest(
            "/api/v1",
            zylos_gateway::execucoes_api::create_execucoes_router(st),
        )
        .layer(axum::middleware::from_fn_with_state(
            ApiAuth::new(Some(svc.clone())),
            exigir_auth,
        ));
    let ana = svc
        .create_token(&CreateTokenRequest {
            user_id: "ana".into(),
            tenant_id: "acme".into(),
            roles: vec!["operador".into()],
            name: None,
        })
        .unwrap()
        .access_token;
    let (s, v) = pedir_como(
        &app,
        &ana,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({
            "tarefa": "some a planilha",
            "anexos": [{"folder": "anexos", "name": "notas.csv"}]
        })),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["execucao_id"].as_str().unwrap().to_string();
    let no_tenant = d
        .path()
        .join("espacos/.tenants/acme")
        .join(&id)
        .join("anexos/notas.csv");
    assert!(no_tenant.exists(), "o espaço da acme fica em .tenants/acme");
    assert!(
        !d.path().join("espacos").join(&id).exists(),
        "nada da acme na raiz do tenant local"
    );
}

/// F16 16.5: cada tenant guarda as próprias chaves; a execução usa a do cofre do tenant de
/// quem pediu, e outro tenant não vê nem usa.
#[tokio::test]
async fn cada_tenant_usa_as_chaves_do_seu_cofre() {
    use zylos_auth::tokens::CreateTokenRequest;
    use zylos_auth::{TokenConfig, TokenService};
    use zylos_gateway::api_auth::{exigir_auth, ApiAuth};

    let d = pasta().await;
    let svc = TokenService::new(TokenConfig {
        secret: "segredo-de-teste-f16-0123456789abcdef".into(),
        ..TokenConfig::default()
    })
    .unwrap();
    let app = Router::new()
        .nest(
            "/api/v1",
            zylos_gateway::execucoes_api::create_execucoes_router(estado(d.path())),
        )
        .layer(axum::middleware::from_fn_with_state(
            ApiAuth::new(Some(svc.clone())),
            exigir_auth,
        ));
    let token = |user: &str, tenant: &str, papeis: &[&str]| {
        svc.create_token(&CreateTokenRequest {
            user_id: user.into(),
            tenant_id: tenant.into(),
            roles: papeis.iter().map(|r| r.to_string()).collect(),
            name: None,
        })
        .unwrap()
        .access_token
    };
    let chefe = token("chefe", "acme", &["admin"]);
    let ana = token("ana", "acme", &["operador"]);
    let fora = token("zé", "outra", &["admin"]);

    let (s, v) = pedir_como(&app, &chefe, Method::GET, "/api/v1/cofre", None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["chaves"], json!([]));
    let guardar = json!({"valor": "sk-do-cofre-acme-123"});
    let (s, _) = pedir_como(
        &app,
        &ana,
        Method::PUT,
        "/api/v1/cofre/TENANT_KEY",
        Some(guardar.clone()),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN, "operador não mexe no cofre");
    let (s, _) = pedir_como(
        &app,
        &chefe,
        Method::PUT,
        "/api/v1/cofre/ZYLOS_SLACK_API_URL",
        Some(guardar.clone()),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST, "configuração da instalação não");
    let (s, _) = pedir_como(
        &app,
        &chefe,
        Method::PUT,
        "/api/v1/cofre/TENANT_KEY",
        Some(guardar),
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (_, v) = pedir_como(&app, &ana, Method::GET, "/api/v1/cofre", None).await;
    assert_eq!(v["chaves"][0]["nome"], "TENANT_KEY");
    assert!(
        !v.to_string().contains("sk-do-cofre"),
        "nunca devolve o valor"
    );
    assert!(d.path().join("cofres/acme.db").exists());

    // A execução da Ana usa a chave do cofre da acme.
    let (s, v) = pedir_como(
        &app,
        &ana,
        Method::POST,
        "/api/v1/bots/inquilino/executar",
        Some(json!({"tarefa": "oi"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let url = format!("/api/v1/execucoes/{}", v["execucao_id"].as_str().unwrap());
    let mut fim = Value::Null;
    for _ in 0..200 {
        let (_, v) = pedir_como(&app, &ana, Method::GET, &url, None).await;
        if v["estado"] == "concluida" || v["estado"] == "falhou" {
            fim = v;
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert_eq!(fim["resposta"], "chave do cofre: sim", "{fim}");

    // Outro tenant: não vê o cofre da acme nem usa a chave dela.
    let (_, v) = pedir_como(&app, &fora, Method::GET, "/api/v1/cofre", None).await;
    assert_eq!(v["chaves"], json!([]));
    let (s, v) = pedir_como(
        &app,
        &fora,
        Method::POST,
        "/api/v1/bots/inquilino/executar",
        Some(json!({"tarefa": "oi"})),
    )
    .await;
    assert_ne!(s, StatusCode::ACCEPTED, "sem chave no cofre dele: {v}");
    assert!(v.to_string().contains("TENANT_KEY"), "{v}");
    let (s, _) = pedir_como(
        &app,
        &fora,
        Method::DELETE,
        "/api/v1/cofre/TENANT_KEY",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = pedir_como(
        &app,
        &chefe,
        Method::DELETE,
        "/api/v1/cofre/TENANT_KEY",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
}

/// F16 16.6: tokens pessoais com escopo, papéis no máximo os de quem cria, valor visto uma vez
/// e revogação.
#[tokio::test]
async fn tokens_pessoais_com_escopo_e_revogacao() {
    use zylos_auth::tokens::CreateTokenRequest;
    use zylos_auth::{TokenConfig, TokenService};
    use zylos_gateway::api_auth::{exigir_auth, ApiAuth};

    let d = pasta().await;
    let svc = TokenService::new(TokenConfig {
        secret: "segredo-de-teste-f16-0123456789abcdef".into(),
        ..TokenConfig::default()
    })
    .unwrap();
    let st = estado(d.path());
    let auth = ApiAuth::new(Some(svc.clone())).com_tokens(st.seguranca.tokens.clone());
    let app = Router::new()
        .nest(
            "/api/v1",
            zylos_gateway::execucoes_api::create_execucoes_router(st),
        )
        .layer(axum::middleware::from_fn_with_state(auth, exigir_auth));
    let token = |user: &str, tenant: &str, papeis: &[&str]| {
        svc.create_token(&CreateTokenRequest {
            user_id: user.into(),
            tenant_id: tenant.into(),
            roles: papeis.iter().map(|r| r.to_string()).collect(),
            name: None,
        })
        .unwrap()
        .access_token
    };
    let ana = token("ana", "acme", &["operador"]);
    let bia = token("bia", "acme", &["viewer"]);
    let fora = token("zé", "outra", &["admin"]);

    let (s, v) = pedir_como(
        &app,
        &ana,
        Method::POST,
        "/api/v1/tokens",
        Some(json!({"nome": "cli", "escopos": ["ler"]})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let so_le = v["token"].as_str().unwrap().to_string();
    assert!(so_le.starts_with("zyl_pat_"));
    assert_eq!(v["ficha"]["papeis"], json!(["operador"]));
    let (s, _) = pedir_como(&app, &so_le, Method::GET, "/api/v1/execucoes", None).await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = pedir_como(
        &app,
        &so_le,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({"tarefa": "conta"})),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN, "escopo ler não executa");
    // O upgrade de WebSocket é GET, mas nos sockets que escrevem não é leitura (F16, auditoria).
    for uri in [
        "/api/v1/ws/computer-view/qualquer",
        "/api/v1/crdt/sync/doc-1",
    ] {
        let r = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(uri)
                    .header(header::AUTHORIZATION, format!("Bearer {so_le}"))
                    .header(header::UPGRADE, "websocket")
                    .header(header::CONNECTION, "upgrade")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::FORBIDDEN, "{uri}");
    }

    let (s, _) = pedir_como(
        &app,
        &ana,
        Method::POST,
        "/api/v1/tokens",
        Some(json!({"nome": "x", "papeis": ["admin"]})),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST, "papel que ela não tem");

    let (s, v) = pedir_como(
        &app,
        &ana,
        Method::POST,
        "/api/v1/tokens",
        Some(json!({"nome": "script", "expira_em_dias": 7})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let escreve = v["token"].as_str().unwrap().to_string();
    let id = v["ficha"]["id"].as_str().unwrap().to_string();
    let (s, v) = pedir_como(
        &app,
        &escreve,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({"tarefa": "conta"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let url = format!("/api/v1/execucoes/{}", v["execucao_id"].as_str().unwrap());
    let (_, v) = pedir_como(&app, &ana, Method::GET, &url, None).await;
    assert_eq!(v["dono"], "acme:ana", "o token age como a Ana");
    let (s, _) = pedir_como(
        &app,
        &escreve,
        Method::POST,
        "/api/v1/tokens",
        Some(json!({"nome": "filho"})),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN, "token pessoal não cria token");

    let (_, v) = pedir_como(&app, &ana, Method::GET, "/api/v1/tokens", None).await;
    assert_eq!(v["tokens"].as_array().unwrap().len(), 2);
    let texto = v.to_string();
    assert!(
        !texto.contains(&escreve[escreve.len() - 20..]),
        "lista sem valor"
    );
    assert!(!texto.contains("hash"));
    let (_, v) = pedir_como(&app, &bia, Method::GET, "/api/v1/tokens", None).await;
    assert_eq!(v["tokens"], json!([]), "leitor vê só os dele");

    let del = format!("/api/v1/tokens/{id}");
    let (s, _) = pedir_como(&app, &fora, Method::DELETE, &del, None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = pedir_como(&app, &bia, Method::DELETE, &del, None).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = pedir_como(&app, &ana, Method::DELETE, &del, None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = pedir_como(&app, &escreve, Method::GET, "/api/v1/execucoes", None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED, "revogado");
    let (s, _) = pedir_como(
        &app,
        "zyl_pat_0123456789abcdef_nada",
        Method::GET,
        "/api/v1/execucoes",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
}

/// Achado da auditoria da F16: um token pessoal criado no modo local (sem login, como dono da
/// máquina) não pode continuar valendo quando o login é ligado; o de quem entrou continua.
#[tokio::test]
async fn token_do_modo_local_nao_vale_depois_do_login() {
    use zylos_auth::tokens::CreateTokenRequest;
    use zylos_auth::{TokenConfig, TokenService};
    use zylos_gateway::api_auth::{exigir_auth, ApiAuth};

    let d = pasta().await;
    let st = estado(d.path());
    // Antes: gateway sem ZYLOS_AUTH_SECRET.
    let local = Router::new()
        .nest(
            "/api/v1",
            zylos_gateway::execucoes_api::create_execucoes_router(st.clone()),
        )
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    let (s, v) = pedir_como(
        &local,
        "qualquer",
        Method::POST,
        "/api/v1/tokens",
        Some(json!({"nome": "script", "expira_em_dias": 365})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["ficha"]["criado_sem_login"], true);
    assert_eq!(v["ficha"]["papeis"], json!(["dono_tenant"]));
    let antigo = v["token"].as_str().unwrap().to_string();

    // Depois: o login é ligado, com o mesmo banco de tokens.
    let svc = TokenService::new(TokenConfig {
        secret: "segredo-de-teste-f16-0123456789abcdef".into(),
        ..TokenConfig::default()
    })
    .unwrap();
    let auth = ApiAuth::new(Some(svc.clone())).com_tokens(st.seguranca.tokens.clone());
    let app = Router::new()
        .nest(
            "/api/v1",
            zylos_gateway::execucoes_api::create_execucoes_router(st),
        )
        .layer(axum::middleware::from_fn_with_state(auth, exigir_auth));
    for (metodo, url) in [
        (Method::GET, "/api/v1/execucoes"),
        (Method::GET, "/api/v1/tokens"),
    ] {
        let (s, v) = pedir_como(&app, &antigo, metodo, url, None).await;
        assert_eq!(s, StatusCode::UNAUTHORIZED, "{url}: {v}");
    }

    // Um token criado com login continua valendo.
    let ana = svc
        .create_token(&CreateTokenRequest {
            user_id: "ana".into(),
            tenant_id: "acme".into(),
            roles: vec!["operador".into()],
            name: None,
        })
        .unwrap()
        .access_token;
    let (s, v) = pedir_como(
        &app,
        &ana,
        Method::POST,
        "/api/v1/tokens",
        Some(json!({"nome": "cli"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["ficha"]["criado_sem_login"], false);
    let novo = v["token"].as_str().unwrap().to_string();
    let (s, _) = pedir_como(&app, &novo, Method::GET, "/api/v1/execucoes", None).await;
    assert_eq!(s, StatusCode::OK);
}

/// F16 16.7: cota de execuções simultâneas e de custo diário por tenant.
#[tokio::test]
async fn cota_do_tenant_segura_execucoes_e_custo() {
    use zylos_auth::tokens::CreateTokenRequest;
    use zylos_auth::{TokenConfig, TokenService};
    use zylos_gateway::api_auth::{exigir_auth, ApiAuth};
    use zylos_gateway::cotas::Cota;

    let d = pasta().await;
    let svc = TokenService::new(TokenConfig {
        secret: "segredo-de-teste-f16-0123456789abcdef".into(),
        ..TokenConfig::default()
    })
    .unwrap();
    let st = estado(d.path());
    st.seguranca
        .cotas
        .definir(
            "acme",
            Cota {
                max_simultaneas: Some(1),
                max_custo_diario_usd: None,
                ..Default::default()
            },
        )
        .unwrap();
    st.seguranca
        .cotas
        .definir(
            "pobre",
            Cota {
                max_simultaneas: None,
                max_custo_diario_usd: Some(0.000_001),
                ..Default::default()
            },
        )
        .unwrap();
    let app = Router::new()
        .nest(
            "/api/v1",
            zylos_gateway::execucoes_api::create_execucoes_router(st),
        )
        .layer(axum::middleware::from_fn_with_state(
            ApiAuth::new(Some(svc.clone())),
            exigir_auth,
        ));
    let token = |user: &str, tenant: &str, papeis: &[&str]| {
        svc.create_token(&CreateTokenRequest {
            user_id: user.into(),
            tenant_id: tenant.into(),
            roles: papeis.iter().map(|r| r.to_string()).collect(),
            name: None,
        })
        .unwrap()
        .access_token
    };
    let ana = token("ana", "acme", &["admin"]);
    let beto = token("beto", "pobre", &["operador"]);
    let outra = token("zé", "outra", &["operador"]);
    let executar = |t: String, bot: &'static str| {
        let app = app.clone();
        async move {
            pedir_como(
                &app,
                &t,
                Method::POST,
                &format!("/api/v1/bots/{bot}/executar"),
                Some(json!({"tarefa": "conta"})),
            )
            .await
        }
    };

    // Uma por vez na acme: a segunda espera a primeira (lenta) acabar.
    let (s, v) = executar(ana.clone(), "lerdo").await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let (s, v) = executar(ana.clone(), "calc").await;
    assert_eq!(s, StatusCode::TOO_MANY_REQUESTS, "{v}");
    assert!(v.to_string().contains("cota"), "{v}");
    let (_, v) = pedir_como(&app, &ana, Method::GET, "/api/v1/cotas", None).await;
    assert_eq!(v["cota"]["max_simultaneas"], 1);
    assert_eq!(v["uso"]["simultaneas"], 1);
    // Outro tenant não divide a vaga.
    let (s, v) = executar(outra, "calc").await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    // Mudar cota é de quem administra a instalação, não do admin do tenant.
    let (s, _) = pedir_como(
        &app,
        &ana,
        Method::PUT,
        "/api/v1/cotas/acme",
        Some(json!({"max_simultaneas": 10})),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // Custo: a primeira roda com o que sobra de teto e para ao passar; a seguinte é recusada.
    let (s, v) = executar(beto.clone(), "calc").await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let url = format!("/api/v1/execucoes/{}", v["execucao_id"].as_str().unwrap());
    let mut fim = Value::Null;
    for _ in 0..200 {
        let (_, v) = pedir_como(&app, &beto, Method::GET, &url, None).await;
        if !matches!(v["estado"].as_str(), Some("pendente" | "rodando")) {
            fim = v;
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(
        fim["limites"]["max_custo_usd"].as_f64().unwrap() <= 0.000_001,
        "{fim}"
    );
    let (s, v) = executar(beto, "calc").await;
    assert_eq!(s, StatusCode::TOO_MANY_REQUESTS, "{v}");
    assert!(v.to_string().contains("hoje"), "{v}");
}

/// F16 16.8: login, tokens e cofre ficam na auditoria de acesso, por tenant, sem segredos.
#[tokio::test]
async fn auditoria_registra_acessos_por_tenant() {
    use zylos_auth::tokens::CreateTokenRequest;
    use zylos_auth::{TokenConfig, TokenService};
    use zylos_gateway::api_auth::{exigir_auth, ApiAuth};
    use zylos_gateway::auth_api::{create_auth_router_with, AuthState};

    let d = pasta().await;
    let segredo = "segredo-de-teste-f16-0123456789abcdef";
    let svc = TokenService::new(TokenConfig {
        secret: segredo.into(),
        ..TokenConfig::default()
    })
    .unwrap();
    let auditoria = Arc::new(zylos_gateway::auditoria::Auditoria::novo(
        d.path().join("auditoria.db"),
    ));
    let st = estado(d.path()).com_auditoria(auditoria.clone());
    let auth = ApiAuth::new(Some(svc.clone())).com_tokens(st.seguranca.tokens.clone());
    let bootstrap = "bootstrap-de-teste-0123456789abcdef-xyz";
    let login = create_auth_router_with(
        AuthState::new(
            TokenConfig {
                secret: segredo.into(),
                ..TokenConfig::default()
            },
            Some(bootstrap.into()),
        )
        .com_auditoria(auditoria.clone()),
    );
    let app = Router::new()
        .nest(
            "/api/v1",
            zylos_gateway::execucoes_api::create_execucoes_router(st).merge(login),
        )
        .layer(axum::middleware::from_fn_with_state(
            auditoria,
            zylos_gateway::auditoria::auditar,
        ))
        .layer(axum::middleware::from_fn_with_state(auth, exigir_auth));
    let token = |user: &str, tenant: &str, papeis: &[&str]| {
        svc.create_token(&CreateTokenRequest {
            user_id: user.into(),
            tenant_id: tenant.into(),
            roles: papeis.iter().map(|r| r.to_string()).collect(),
            name: None,
        })
        .unwrap()
        .access_token
    };
    let ana = token("ana", "acme", &["admin"]);
    let bia = token("bia", "acme", &["operador"]);
    let fora = token("zé", "outra", &["admin"]);

    let corpo = json!({"user_id": "ana", "tenant_id": "acme", "roles": ["admin"]});
    let (s, _) = pedir_como(
        &app,
        "errado",
        Method::POST,
        "/api/v1/auth/login",
        Some(corpo.clone()),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let (s, _) = pedir_como(
        &app,
        bootstrap,
        Method::POST,
        "/api/v1/auth/login",
        Some(corpo),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let valor = json!({"valor": "sk-segredo-auditado-999"});
    let (s, _) = pedir_como(
        &app,
        &ana,
        Method::PUT,
        "/api/v1/cofre/OPENAI_API_KEY?testar=nao",
        Some(valor.clone()),
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = pedir_como(
        &app,
        &bia,
        Method::PUT,
        "/api/v1/cofre/OPENAI_API_KEY",
        Some(valor),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = pedir_como(
        &app,
        &ana,
        Method::POST,
        "/api/v1/tokens",
        Some(json!({"nome": "cli"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);

    let (s, v) = pedir_como(&app, &ana, Method::GET, "/api/v1/auditoria", None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let regs = v["registros"].as_array().unwrap();
    let tem = |acao: &str, ator: &str, status: u64| {
        regs.iter()
            .any(|r| r["acao"] == acao && r["ator"] == ator && r["status"] == status)
    };
    assert!(tem("login", "acme:ana", 401), "{v}");
    assert!(tem("login", "acme:ana", 200), "{v}");
    assert!(tem("cofre.guardar", "acme:ana", 204), "{v}");
    assert!(
        tem("cofre.guardar", "acme:bia", 403),
        "tentativa negada também: {v}"
    );
    assert!(tem("token.criar", "acme:ana", 201), "{v}");
    assert!(regs.iter().all(|r| r["tenant"] == "acme"));
    assert!(!v.to_string().contains("sk-segredo-auditado"));
    let bruto = std::fs::read(d.path().join("auditoria.db")).unwrap_or_default();
    assert!(
        !bruto.windows(10).any(|w| w == b"sk-segredo"),
        "nada de valor no banco"
    );

    let (s, _) = pedir_como(&app, &bia, Method::GET, "/api/v1/auditoria", None).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = pedir_como(&app, &ana, Method::GET, "/api/v1/auditoria?todos=1", None).await;
    assert_eq!(
        s,
        StatusCode::FORBIDDEN,
        "admin do tenant não vê os outros tenants"
    );
    let (_, v) = pedir_como(&app, &fora, Method::GET, "/api/v1/auditoria", None).await;
    assert_eq!(v["registros"], json!([]));
}

/// F34.3 e F34.19: `agentes.*` e `sessao.*` estão no registro, mas só para quem permitir.
#[test]
fn coordenacao_e_sessao_longa_ficam_no_registro() {
    let d = tempfile::tempdir().unwrap();
    let st = estado(d.path());
    let r = st.ferramentas.read().unwrap();
    for n in [
        "agentes.listar",
        "agentes.mensagem",
        "sessao.iniciar",
        "sessao.marcar_pronta",
        "sessao.encerrar",
    ] {
        assert!(r.perfil(n).is_some(), "{n}");
    }
}

/// F16 (auditoria): o token pessoal fica preso à sessão de login que o criou; o logout dela o
/// derruba (antes ele seguia valendo por até 365 dias).
#[tokio::test]
async fn logout_derruba_os_tokens_pessoais_da_sessao() {
    use zylos_auth::tokens::CreateTokenRequest;
    use zylos_auth::TokenConfig;
    use zylos_gateway::api_auth::{exigir_auth, ApiAuth};
    use zylos_gateway::auth_api::{create_auth_router_with, AuthState};

    let d = pasta().await;
    std::env::set_var("ZYLOS_REVOKED_DB", d.path().join("revogados.db"));
    let st = estado(d.path());
    let auth = AuthState::new(
        TokenConfig {
            secret: "segredo-de-teste-f16-logout-0123456789".into(),
            ..TokenConfig::default()
        },
        None,
    )
    .com_tokens(st.seguranca.tokens.clone());
    let svc = auth.token_service().unwrap();
    let api = ApiAuth::new(Some(svc.clone())).com_tokens(st.seguranca.tokens.clone());
    let app = Router::new()
        .nest(
            "/api/v1",
            zylos_gateway::execucoes_api::create_execucoes_router(st)
                .merge(create_auth_router_with(auth)),
        )
        .layer(axum::middleware::from_fn_with_state(api, exigir_auth));
    let jwt = |sub: &str| {
        svc.create_token(&CreateTokenRequest {
            user_id: sub.into(),
            tenant_id: "acme".into(),
            roles: vec!["admin".into()],
            name: None,
        })
        .unwrap()
        .access_token
    };
    let (sessao_a, sessao_b) = (jwt("ana"), jwt("ana"));
    let criar = |s: String| {
        let app = app.clone();
        async move {
            let (st, v) = pedir_como(
                &app,
                &s,
                Method::POST,
                "/api/v1/tokens",
                Some(json!({"nome": "cli"})),
            )
            .await;
            assert_eq!(st, StatusCode::CREATED, "{v}");
            v["token"].as_str().unwrap().to_string()
        }
    };
    let (do_a, do_b) = (criar(sessao_a.clone()).await, criar(sessao_b.clone()).await);
    for t in [&do_a, &do_b] {
        let (s, _) = pedir_como(&app, t, Method::GET, "/api/v1/execucoes", None).await;
        assert_eq!(s, StatusCode::OK);
    }
    // Logout da sessão A: o token dela cai; o da sessão B segue.
    let (s, _) = pedir_como(&app, &sessao_a, Method::POST, "/api/v1/auth/logout", None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = pedir_como(&app, &do_a, Method::GET, "/api/v1/execucoes", None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let (s, _) = pedir_como(&app, &do_b, Method::GET, "/api/v1/execucoes", None).await;
    assert_eq!(s, StatusCode::OK);
}

// ---------------------------------------------------------------- modos de permissão (37.4)

#[tokio::test]
async fn modo_sem_perguntar_nao_para_esperando_aprovacao() {
    let (_d, app) = roteador().await;
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/cuidadoso/executar",
        Some(json!({"tarefa": "conta", "modo": "sem_perguntar"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["execucao_id"].as_str().unwrap().to_string();
    let v = esperar(&app, &id, |e| e != "rodando" && e != "pendente").await;
    assert_ne!(v["estado"], "aguardando_aprovacao", "{v}");
    assert_eq!(v["aprovacao"]["modo"], "sem_perguntar");

    // Modo que não existe: 422 antes de começar.
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/cuidadoso/executar",
        Some(json!({"tarefa": "conta", "modo": "tudo_liberado"})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn trocar_modo_de_execucao_parada() {
    let (_d, app) = roteador().await;
    let id = executar(&app, "cuidadoso", "conta").await;
    esperar(&app, &id, |e| e == "aguardando_aprovacao").await;
    let rota = format!("/api/v1/execucoes/{id}/modo");

    let (s, v) = pedir(&app, Method::POST, &rota, Some(json!({"modo": "nada"}))).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");

    let (s, v) = pedir(&app, Method::POST, &rota, Some(json!({"modo": "manual"}))).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["modo"], "manual");
    let (_, e) = pedir(&app, Method::GET, &format!("/api/v1/execucoes/{id}"), None).await;
    assert_eq!(e["aprovacao"]["modo"], "manual");
    let passo = e["passos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["tipo"] == "modo")
        .cloned()
        .expect("sem passo de troca de modo");
    assert_eq!(passo["detalhe"]["de"], "aceitar_edicoes");

    // Depois de terminar, não dá mais para trocar.
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/decidir"),
        Some(json!({"aprovar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    esperar(&app, &id, |e| e == "concluida").await;
    let (s, _) = pedir(&app, Method::POST, &rota, Some(json!({"modo": "plano"}))).await;
    assert_eq!(s, StatusCode::CONFLICT);
}

/// Revisão da 37.4: só dono do tenant ou admin afrouxa o modo (ao começar ou no meio).
#[tokio::test]
async fn so_papel_amplo_afrouxa_o_modo() {
    let d = pasta().await;
    let st = estado(d.path());
    let operador = |mut req: axum::extract::Request, next: axum::middleware::Next| async move {
        req.extensions_mut()
            .insert(zylos_gateway::identidade::Identidade {
                tenant: zylos_gateway::identidade::Identidade::local().tenant,
                dono: "local:bia".into(),
                papeis: vec![zylos_gateway::identidade::Papel::Operador],
            });
        next.run(req).await
    };
    let app = Router::new().nest(
        "/api/v1",
        zylos_gateway::execucoes_api::create_execucoes_router(st)
            .layer(axum::middleware::from_fn(operador)),
    );

    // O bot é `manual`; o operador não pode começar mais solto.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/rigido/executar",
        Some(json!({"tarefa": "conta", "modo": "aceitar_edicoes"})),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{v}");

    // Mais restrito pode.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/cuidadoso/executar",
        Some(json!({"tarefa": "conta", "modo": "manual"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["execucao_id"].as_str().unwrap().to_string();
    esperar(&app, &id, |e| e == "aguardando_aprovacao").await;
    let rota = format!("/api/v1/execucoes/{id}/modo");
    let (s, v) = pedir(
        &app,
        Method::POST,
        &rota,
        Some(json!({"modo": "automatico"})),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{v}");
    let (s, v) = pedir(&app, Method::POST, &rota, Some(json!({"modo": "plano"}))).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    // `quem` não vem mais do corpo: o passo registra o dono da identidade.
    let (s, _) = pedir(
        &app,
        Method::POST,
        &rota,
        Some(json!({"modo": "plano", "quem": "outra pessoa"})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (_, e) = pedir(&app, Method::GET, &format!("/api/v1/execucoes/{id}"), None).await;
    let passo = e["passos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["tipo"] == "modo")
        .cloned()
        .expect("sem passo de troca de modo");
    assert_eq!(passo["detalhe"]["quem"], "local:bia");
}

/// F37.23: o modelo escolhido no chat troca o do bot (até de provedor) só nesta execução e
/// fica guardado nela; nome ruim, provedor que não existe e nível desconhecido dão 422.
#[tokio::test]
async fn modelo_escolhido_no_chat_vence_o_do_bot() {
    let (_d, app) = roteador().await;
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/resiliente/executar",
        Some(json!({"tarefa": "Quanto é (17*23)+sqrt(144)?", "modelo": "falso/m"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["execucao_id"].as_str().unwrap().to_string();
    let v = esperar(&app, &id, |e| e == "concluida" || e == "falhou").await;
    assert_eq!(v["estado"], "concluida", "{v}");
    assert_eq!(v["escolha"]["modelo"], "falso/m");
    let pensou = v["passos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["tipo"] == "pensamento")
        .unwrap()
        .clone();
    // Sem a escolha, o "resiliente" tentaria o provedor "fora" antes.
    assert_eq!(pensou["detalhe"]["provedor"], "falso", "{pensou}");

    for (corpo, tipo) in [
        (
            json!({"tarefa": "x", "raciocinio": "enorme"}),
            "escolha-invalida",
        ),
        (
            json!({"tarefa": "x", "modelo": "um modelo com espaço"}),
            "escolha-invalida",
        ),
        (
            json!({"tarefa": "x", "modelo": "inexistente/x"}),
            "modelo-indisponivel",
        ),
    ] {
        let (s, v) = pedir(
            &app,
            Method::POST,
            "/api/v1/bots/calc/executar",
            Some(corpo),
        )
        .await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
        assert!(
            v["type"].as_str().unwrap_or_default().ends_with(tipo),
            "{v}"
        );
    }
}

/// F37.24: o nível vai ao provedor (`reasoning_effort`), o raciocínio que volta fica na
/// conversa e sai nos eventos REASONING_* do AG-UI, separado da resposta.
#[tokio::test]
async fn raciocinio_vai_ao_provedor_e_volta_visivel() {
    let (_d, app) = roteador().await;
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/pensador/executar",
        Some(json!({"tarefa": "pense", "raciocinio": "máximo"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["execucao_id"].as_str().unwrap().to_string();
    let v = esperar(&app, &id, |e| e == "concluida" || e == "falhou").await;
    assert_eq!(v["estado"], "concluida", "{v}");
    assert_eq!(v["resposta"], "Resposta pensada.");
    assert_eq!(v["escolha"]["raciocinio"], "maximo");
    let tudo = v["mensagens"].to_string();
    assert!(tudo.contains("esforço pedido: high"), "{tudo}");
    let req = Request::builder()
        .uri(format!("/api/v1/execucoes/{id}/eventos"))
        .body(Body::empty())
        .unwrap();
    let evs = ler_sse(&app, req).await;
    let t = tipos(&evs);
    let r = t
        .iter()
        .position(|x| x == "REASONING_MESSAGE_CONTENT")
        .expect("sem raciocínio");
    let m = t.iter().position(|x| x == "TEXT_MESSAGE_CONTENT").unwrap();
    assert!(r < m, "{t:?}");
    assert_eq!(evs[r].1["delta"], "esforço pedido: high");
}

#[tokio::test]
async fn contexto_e_compactar_pela_api() {
    let (_d, app) = roteador().await;
    let id = executar(&app, "cuidadoso", "conta").await;
    esperar(&app, &id, |e| e == "aguardando_aprovacao").await;

    let (s, r) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{id}/contexto"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert!(r["total"].as_u64().unwrap() > 0, "{r}");
    assert!(r["ferramentas"]["itens"].as_u64().unwrap() >= 1, "{r}");
    assert!(r["texto"].as_str().unwrap().contains("Contexto"), "{r}");

    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/compactar"),
        Some(json!({"foco": "o resultado da conta"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/decidir"),
        Some(json!({"aprovar": true, "quem": "victor"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    let v = esperar(&app, &id, |e| e == "concluida").await;
    let pedido = v["passos"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p["tipo"] == "compactacao" && p["detalhe"]["motivo"] == "pedido");
    assert!(pedido, "{v}");

    // Terminada, não aceita mais.
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/compactar"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
}

#[tokio::test]
async fn voltar_o_codigo_de_uma_execucao() {
    let d = tempfile::tempdir().unwrap();
    zylos_ferramentas::pontos::configurar(Some(d.path().join("pontos")));
    let raiz = d.path().join("projeto");
    std::fs::create_dir_all(&raiz).unwrap();
    let arquivo = raiz.join("a.txt");
    std::fs::write(&arquivo, "antes").unwrap();

    let (_d, app) = roteador().await;
    let id = executar(&app, "calc", "Quanto é (17*23)+sqrt(144)?").await;
    esperar(&app, &id, |e| e == "concluida").await;
    // Como se a ferramenta de arquivo tivesse escrito no último passo.
    zylos_ferramentas::pontos::guardar_antes(&id, &raiz, &arquivo);
    std::fs::write(&arquivo, "depois").unwrap();

    let (s, p) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{id}/pontos"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{p}");
    assert_eq!(p["pontos"][0]["caminho"], "a.txt", "{p}");
    assert!(p["pontos"][0]["passo"].as_u64().unwrap() >= 1, "{p}");

    let (s, r) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/voltar"),
        Some(json!({"passo": 0})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(
        r["codigo"]["restaurados"].as_array().unwrap().len(),
        1,
        "{r}"
    );
    assert_eq!(std::fs::read_to_string(&arquivo).unwrap(), "antes");

    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/voltar"),
        Some(json!({"passo": 0, "o_que": "tudo-mesmo"})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn delega_para_um_agente_declarado_em_arquivo() {
    let d = pasta().await;
    // F37.13: papel fixo do bot chefe, só com a calculadora.
    let agentes = d.path().join("bots/chefe/agentes");
    std::fs::create_dir_all(&agentes).unwrap();
    std::fs::write(
        agentes.join("revisor.md"),
        "---\ndescription: confere contas\ntools: matematica.*\n---\nConfira a conta com a calculadora.",
    )
    .unwrap();
    let app = Router::new().nest("/api/v1", create_execucoes_router(estado(d.path())));
    let id = executar(&app, "chefe", "peça ao revisor").await;
    let v = esperar(&app, &id, |e| e == "concluida" || e == "falhou").await;
    assert_eq!(v["estado"], "concluida", "{v}");
    let r = v["resposta"].as_str().unwrap();
    assert!(r.contains("Subagente revisor"), "{r}");

    // A filha roda como o bot do pai, com o papel por cima: as ferramentas fora da lista
    // (plano e delegar) foram negadas.
    let (_, l) = pedir(&app, Method::GET, "/api/v1/execucoes?bot=chefe", None).await;
    let filha = l["execucoes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"] != id.as_str())
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let (_, f) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{filha}"),
        None,
    )
    .await;
    assert_eq!(f["pai_id"], id.as_str(), "{f}");
    let negadas = f["mensagens"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["papel"] == "resultado_ferramenta" && m["erro"] == true)
        .count();
    assert!(negadas >= 1, "{f}");
}

#[tokio::test]
async fn revisao_vira_o_roteiro_com_verificacao() {
    let (_d, app) = roteador().await;
    let id = executar(&app, "calc", "/revisao alto corrigir src/lib.rs").await;
    let fim = esperar(&app, &id, |e| e == "concluida" || e == "falhou").await;
    let tarefa = fim["tarefa"].as_str().unwrap();
    assert!(
        tarefa.contains("revisor-codigo")
            && tarefa.contains("verificador-achado")
            && tarefa.contains("src/lib.rs")
            && tarefa.contains("testes.rodar"),
        "{tarefa}"
    );
}

#[tokio::test]
async fn podar_testes_vira_o_roteiro_com_verificador() {
    let (_d, app) = roteador().await;
    let id = executar(&app, "calc", "/podar-testes crates/x").await;
    let fim = esperar(&app, &id, |e| e == "concluida" || e == "falhou").await;
    let tarefa = fim["tarefa"].as_str().unwrap();
    assert!(
        tarefa.contains("verificador-poda")
            && tarefa.contains("crates/x")
            && tarefa.contains("testes.rodar")
            && !tarefa.starts_with("/podar"),
        "{tarefa}"
    );
}

#[tokio::test]
async fn desembaracar_vira_o_roteiro_com_registro() {
    let (_d, app) = roteador().await;
    let id = executar(&app, "calc", "/desembaracar o gateway").await;
    let fim = esperar(&app, &id, |e| e == "concluida" || e == "falhou").await;
    let tarefa = fim["tarefa"].as_str().unwrap();
    assert!(
        tarefa.contains("cacador-acoplamento")
            && tarefa.contains("docs/desembaracar/registro.md")
            && tarefa.contains("o gateway")
            && tarefa.contains("ANTES de editar")
            && !tarefa.starts_with("/desembaracar"),
        "{tarefa}"
    );
}

#[tokio::test]
async fn simplificar_vira_o_roteiro_com_prova() {
    let (_d, app) = roteador().await;
    let id = executar(&app, "calc", "/simplificar profundo src/lib.rs").await;
    let fim = esperar(&app, &id, |e| e == "concluida" || e == "falhou").await;
    let tarefa = fim["tarefa"].as_str().unwrap();
    assert!(
        tarefa.contains("simplificador-codigo")
            && tarefa.contains("verificador-simplificacao")
            && tarefa.contains("src/lib.rs")
            && tarefa.contains("testes.rodar")
            && tarefa.contains("ANTES de editar")
            && tarefa.contains("desfaça")
            && !tarefa.starts_with("/simplificar"),
        "{tarefa}"
    );
}

/// F37.27: interruptores da conversa desligam grupos de ferramentas e ligam a pesquisa
/// profunda; pesquisa sem web é recusada.
#[tokio::test]
async fn interruptores_da_conversa() {
    let (_d, app) = roteador().await;
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({"tarefa": "oi", "interruptores": {"web": false, "conectores": false}})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["execucao_id"].as_str().unwrap().to_string();
    let fim = esperar(&app, &id, |e| e == "concluida" || e == "falhou").await;
    let negar = fim["aprovacao"]["negar"].to_string();
    assert!(
        negar.contains("web.*") && negar.contains("mcp.*"),
        "{negar}"
    );
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({"tarefa": "pesquise", "interruptores": {"pesquisa_profunda": true}})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["execucao_id"].as_str().unwrap().to_string();
    let fim = esperar(&app, &id, |e| e == "concluida" || e == "falhou").await;
    assert!(fim["tarefa"]
        .as_str()
        .unwrap()
        .contains("Pesquisa profunda"));
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({"tarefa": "x", "interruptores": {"pesquisa_profunda": true, "web": false}})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

/// F39.48: com a assinatura local ligada e sem caixa para dizer o que é o pedido, aprovar
/// pela rota da execução é recusado (428); negar segue livre.
#[tokio::test]
async fn assinatura_ligada_sem_caixa_recusa_aprovar_pela_execucao() {
    let d = pasta().await;
    let mut st = estado(d.path());
    st.seguranca.assinatura_ligada = true;
    let app = Router::new().nest("/api/v1", create_execucoes_router(st));
    let id = executar(&app, "cuidadoso", "conta").await;
    esperar(&app, &id, |e| e == "aguardando_aprovacao").await;
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/decidir"),
        Some(json!({"aprovar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::PRECONDITION_REQUIRED, "{v}");
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/decidir"),
        Some(json!({"aprovar": false, "motivo": "não"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
}

/// F39.77/F39.106: duplo clique em "enviar" (mesma `Idempotency-Key`) não cria duas execuções.
#[tokio::test]
async fn mesma_chave_de_operacao_nao_cria_duas_execucoes() {
    let (_d, app) = roteador().await;
    let pedir_com_chave = |chave: &'static str| {
        let app = app.clone();
        async move {
            let req = Request::builder()
                .method(Method::POST)
                .uri("/api/v1/bots/calc/executar")
                .header(header::CONTENT_TYPE, "application/json")
                .header("idempotency-key", chave)
                .body(Body::from(json!({"tarefa": "Quanto é 2+2?"}).to_string()))
                .unwrap();
            let r = app.oneshot(req).await.unwrap();
            let s = r.status();
            let repetida = r.headers().contains_key("idempotent-replayed");
            let bytes = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
            let v: Value = serde_json::from_slice(&bytes).unwrap();
            (s, repetida, v)
        }
    };
    let (s1, rep1, v1) = pedir_com_chave("clique-1").await;
    let (s2, rep2, v2) = pedir_com_chave("clique-1").await;
    assert_eq!(
        (s1, s2),
        (StatusCode::ACCEPTED, StatusCode::ACCEPTED),
        "{v1} {v2}"
    );
    assert!(!rep1 && rep2);
    assert_eq!(v1["execucao_id"], v2["execucao_id"]);
    assert_eq!(v2["deduplicado"], true);
    let (_, lista) = pedir(&app, Method::GET, "/api/v1/execucoes?bot=calc", None).await;
    assert_eq!(lista["execucoes"].as_array().unwrap().len(), 1, "{lista}");
    // Outra chave = outro envio.
    let (_, _, v3) = pedir_com_chave("clique-2").await;
    assert_ne!(v3["execucao_id"], v1["execucao_id"]);
}

#[tokio::test]
async fn previas_do_app_listam_e_recusam_chave_alheia() {
    let (_d, app) = roteador().await;
    let (s, v) = pedir(&app, Method::GET, "/api/v1/previas", None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert!(v["previas"].is_array(), "{v}");
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/previas",
        Some(json!({"chave": "nao-existe", "acao": "conferir"})),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

/// 57.9: chave que a execução não citou não devolve nada, mesmo guardada no depósito.
#[tokio::test]
async fn contexto_de_chave_que_a_execucao_nao_citou_e_404() {
    use zylos_agente::ccr::Deposito;
    let d = pasta().await;
    let st = estado(d.path());
    let deposito = st.deposito_ccr.clone();
    let app = Router::new().nest("/api/v1", create_execucoes_router(st));
    let id = executar(&app, "calc", "conta").await;
    esperar(&app, &id, |e| e == "concluida").await;
    let chave = zylos_agente::ccr::chave("segredo de outra execução");
    deposito.guardar_em(
        &chave,
        "segredo de outra execução",
        std::time::Instant::now(),
    );
    let (s, v) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{id}/contexto/{chave}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND, "{v}");
    assert!(!v.to_string().contains("segredo de outra"));
    let (s, _) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/nao-existe/contexto/{chave}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

/// Bytes crus da resposta (corpo inteiro, SSE incluído, até o servidor fechar).
async fn bytes_de(app: &Router, uri: &str) -> usize {
    let req = Request::builder().uri(uri).body(Body::empty()).unwrap();
    let r = tokio::time::timeout(Duration::from_secs(20), app.clone().oneshot(req))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK, "{uri}");
    tokio::time::timeout(
        Duration::from_secs(20),
        axum::body::to_bytes(r.into_body(), 1 << 22),
    )
    .await
    .unwrap()
    .unwrap()
    .len()
}

/// F61.13: o PR que fizer a API ou o fluxo de eventos mandar bytes demais é reprovado.
/// Orçamento em `tests/orcamento_bytes.toml`.
#[tokio::test]
async fn bytes_por_rota_dentro_do_orcamento() {
    let orcamento: toml::Value = toml::from_str(include_str!("orcamento_bytes.toml")).unwrap();
    let margem = orcamento["margem"].as_float().unwrap();
    let (_d, app) = roteador().await;
    let id = executar(&app, "calc", "Quanto é (17*23)+sqrt(144)?").await;
    esperar(&app, &id, |e| e == "concluida").await;
    let medidas = [
        (
            "execucao",
            bytes_de(&app, &format!("/api/v1/execucoes/{id}")).await,
        ),
        ("lista", bytes_de(&app, "/api/v1/execucoes?bot=calc").await),
        (
            "eventos",
            bytes_de(&app, &format!("/api/v1/execucoes/{id}/eventos")).await,
        ),
        (
            "recibos",
            bytes_de(&app, &format!("/api/v1/execucoes/{id}/recibos")).await,
        ),
    ];
    let mut estouros = Vec::new();
    for (rota, bytes) in medidas {
        let alvo = orcamento["alvo"][rota]
            .as_integer()
            .unwrap_or_else(|| panic!("orcamento_bytes.toml sem alvo para {rota}"));
        let teto = (alvo as f64 * (1.0 + margem)) as usize;
        eprintln!("{rota}: {bytes} bytes (alvo {alvo}, teto {teto})");
        if bytes > teto {
            estouros.push(format!("{rota}: {bytes} bytes > teto {teto} (alvo {alvo})"));
        }
    }
    assert!(
        estouros.is_empty(),
        "rotas acima do orçamento de bytes (tests/orcamento_bytes.toml):\n{}",
        estouros.join("\n")
    );
}

/// F61.14: link de visitante mostra a execução sem login, só leitura, e para de valer ao
/// revogar.
#[tokio::test]
async fn link_de_visitante_mostra_so_leitura_e_revoga() {
    let (_d, app) = roteador().await;
    let id = executar(&app, "calc", "Quanto é (17*23)+sqrt(144)?").await;
    esperar(&app, &id, |e| e == "concluida").await;
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/visitante"),
        Some(json!({"validade_horas": 2})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let link = v["link"].as_str().unwrap().to_string();
    let caminho = &link[link.find("/api/v1/visitante/").unwrap()..];
    let vid = v["id"].as_str().unwrap().to_string();

    let (s, ver) = pedir(&app, Method::GET, &format!("{caminho}?formato=json"), None).await;
    assert_eq!(s, StatusCode::OK, "{ver}");
    assert_eq!(ver["resposta"], "Dá 403.");
    assert_eq!(ver["passos"].as_array().map(|p| !p.is_empty()), Some(true));
    // Só estes campos, e cada passo só com número, tipo e nome da ferramenta.
    let mut chaves: Vec<&str> = ver
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    chaves.sort();
    assert_eq!(
        chaves,
        [
            "atualizada_em",
            "bot",
            "criada_em",
            "estado",
            "motivo_fim",
            "passos",
            "resposta",
            "tarefa"
        ]
    );
    for p in ver["passos"].as_array().unwrap() {
        for k in p.as_object().unwrap().keys() {
            assert!(
                ["numero", "tipo", "ferramenta", "erro"].contains(&k.as_str()),
                "{p}"
            );
        }
    }
    let r = app
        .clone()
        .oneshot(Request::builder().uri(caminho).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    assert!(r.headers()[header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .starts_with("text/html"));

    let (_, lista) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{id}/visitantes"),
        None,
    )
    .await;
    assert!(
        lista["visitantes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l["id"] == vid.as_str()),
        "{lista}"
    );

    // Token adulterado não abre.
    let (s, _) = pedir(&app, Method::GET, &format!("{caminho}x"), None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    let (s, _) = pedir(
        &app,
        Method::DELETE,
        &format!("/api/v1/visitantes/{vid}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = pedir(&app, Method::GET, &format!("{caminho}?formato=json"), None).await;
    assert_eq!(s, StatusCode::NOT_FOUND, "revogado não abre");
}

/// F61.3: o resultado fica não lido até a dona abrir a execução ou marcar como lida.
#[tokio::test]
async fn resultado_fica_nao_lido_ate_abrir() {
    let (_d, app) = roteador().await;
    async fn nao_lidas(app: &Router) -> Vec<String> {
        let (s, v) = pedir(app, Method::GET, "/api/v1/nao_lidas", None).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        v["nao_lidas"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["id"].as_str().unwrap().to_string())
            .collect()
    }
    async fn ate_aparecer(app: &Router, id: &str) {
        for _ in 0..200 {
            if nao_lidas(app).await.iter().any(|x| x == id) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("{id} não apareceu como não lida");
    }
    // Marcar pela rota.
    let a = executar(&app, "calc", "Quanto é (17*23)+sqrt(144)?").await;
    ate_aparecer(&app, &a).await;
    let (_, v) = pedir(&app, Method::GET, "/api/v1/nao_lidas", None).await;
    let item = v["nao_lidas"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == a.as_str())
        .unwrap()
        .clone();
    assert_eq!(item["estado"], "concluida");
    assert_eq!(item["resumo"], "Dá 403.");
    let uri = format!("/api/v1/nao_lidas/{a}/lida");
    let (s, _) = pedir(&app, Method::POST, &uri, None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    assert!(!nao_lidas(&app).await.contains(&a));
    let (s, _) = pedir(&app, Method::POST, &uri, None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    // Abrir a execução terminada também marca.
    let b = executar(&app, "calc", "Quanto é (17*23)+sqrt(144)?").await;
    ate_aparecer(&app, &b).await;
    let (s, _) = pedir(&app, Method::GET, &format!("/api/v1/execucoes/{b}"), None).await;
    assert_eq!(s, StatusCode::OK);
    assert!(!nao_lidas(&app).await.contains(&b));
}

// ---- F72 ----

/// F72.14: um pedido antigo não decide a execução; só o pedido atual vale.
#[tokio::test]
async fn resposta_de_pedido_antigo_e_recusada() {
    let (_d, app) = roteador().await;
    let id = executar(&app, "cuidadoso", "conta").await;
    let v = esperar(&app, &id, |e| e == "aguardando_aprovacao").await;
    let pedido_id = v["pedido"]["id"].as_str().unwrap().to_string();
    assert!(!pedido_id.is_empty());
    let (s, corpo) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/decidir"),
        Some(json!({"aprovar": true, "pedido": "outro-id"})),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{corpo}");
    assert!(
        corpo.to_string().contains("pedido-antigo"),
        "o corpo deve citar pedido-antigo: {corpo}"
    );
    let v = esperar(&app, &id, |e| e == "aguardando_aprovacao").await;
    assert_eq!(v["pedido"]["id"], pedido_id.as_str());
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/decidir"),
        Some(json!({"aprovar": true, "pedido": pedido_id})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    let v = esperar(&app, &id, |e| e == "concluida").await;
    assert_eq!(v["resposta"], "Dá 403.");
}

/// F72.3: quem abre a execução ou acompanha os eventos não vê o segredo do cofre, nem quando ele
/// veio escrito na tarefa.
#[tokio::test]
async fn segredo_do_cofre_nao_aparece_na_execucao_nem_nos_eventos() {
    const VALOR: &str = "valor-que-nao-pode-vazar-42";
    let (_d, app) = roteador().await;
    let id = executar(&app, "guardiao", "abra o PR").await;
    esperar(&app, &id, |e| e == "aguardando_resposta").await;
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/responder"),
        Some(json!({"resposta": VALOR, "quem": "ana"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    esperar(&app, &id, |e| e == "concluida").await;
    let id = executar(&app, "cuidadoso", &format!("use {VALOR} na conta")).await;
    let v = esperar(&app, &id, |e| e == "aguardando_aprovacao").await;
    assert_eq!(v["tarefa"], "use [segredo removido] na conta");
    assert!(
        !v.to_string().contains(VALOR),
        "o segredo vazou na execução"
    );
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/decidir"),
        Some(json!({"aprovar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    esperar(&app, &id, |e| e == "concluida").await;
    let req = Request::builder()
        .uri(format!("/api/v1/execucoes/{id}/eventos"))
        .body(Body::empty())
        .unwrap();
    let eventos = ler_sse(&app, req).await;
    assert!(!eventos.is_empty());
    assert!(
        !format!("{eventos:?}").contains(VALOR),
        "o segredo vazou nos eventos"
    );
}

/// F72.5: dois processos sobre o mesmo banco esperam a mesma aprovação; só o primeiro que a
/// recebe roda a ação.
#[tokio::test]
async fn outro_processo_nao_repete_a_execucao() {
    let d = pasta().await;
    let app1 = Router::new().nest("/api/v1", create_execucoes_router(com_banco(d.path())));
    let id = executar(&app1, "cuidadoso", "conta").await;
    esperar(&app1, &id, |e| e == "aguardando_aprovacao").await;
    let st2 = com_banco(d.path());
    assert_eq!(restaurar(&st2).await, 1);
    let app2 = Router::new().nest("/api/v1", create_execucoes_router(st2));
    let uri = format!("/api/v1/execucoes/{id}/decidir");
    let (s, _) = pedir(
        &app2,
        Method::POST,
        &uri,
        Some(json!({"aprovar": true, "quem": "segundo"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    let feita = esperar(&app2, &id, |e| e == "concluida").await;
    // O primeiro ainda acha que espera: a decisão dele não roda nada e ele passa a mostrar o que o
    // segundo gravou.
    pedir(
        &app1,
        Method::POST,
        &uri,
        Some(json!({"aprovar": true, "quem": "primeiro"})),
    )
    .await;
    let v = esperar(&app1, &id, |e| e == "concluida").await;
    assert_eq!(v["passos"], feita["passos"]);
}
