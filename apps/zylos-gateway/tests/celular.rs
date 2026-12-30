//! Porta do celular (F29, 29.B4): a camada `so_celular` no roteador completo e o TLS real.
//!
//! Cobre: sem token 401 com `erro: aparelho`; `Origin` 403; rota fora da lista 403; o
//! pareamento em dois passos pela porta do celular (pendente só vê `/celular/eu`, confirmar
//! no PC ativa, desparear revoga); origem pública e pedido sem endereço 403; e um cliente
//! Rust que fixa a impressão do certificado (aceita a certa, recusa outra).

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{header, Method, Request, StatusCode};
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower::ServiceExt;

use zylos_agent_shield::{AgentShield, ShieldConfig};
use zylos_browser_takeover::TakeoverStore;
use zylos_gateway::{
    goals_api::GoalsHandleInner, memory_api::MemoryHandleInner,
    personalities_api::PersonalitiesHandleInner, sentinel_api::SentinelHandleInner, ApiHandles,
    AppState,
};
use zylos_goals::GoalStore;
use zylos_live_comm::{skills_api::SkillsApiState, EventBus};
use zylos_memory_sync::MemoryStore;
use zylos_personalities::PersonalityRegistry;
use zylos_skills::{EvalFlywheel, SkillRegistry, SkillValidator};
use zylos_swarm_orchestrator::SwarmOrchestrator;

async fn roteadores() -> zylos_gateway::Roteadores {
    std::env::set_var("ZYLOS_RELAY_DB", ":memory:");
    std::env::set_var(
        "ZYLOS_CELULAR_DIR",
        std::env::temp_dir().join(format!("zylos-celular-cert-{}", std::process::id())),
    );
    // Auditoria num arquivo do teste (o padrão é ~/.zylos); o mesmo para todos deste arquivo.
    std::env::set_var(
        "ZYLOS_AUDITORIA_DB",
        std::env::temp_dir().join(format!("zylos-celular-auditoria-{}.db", std::process::id())),
    );
    let event_bus = EventBus::new(64, None);
    let state = AppState {
        event_bus,
        skills_state: SkillsApiState {
            registry: Arc::new(RwLock::new(SkillRegistry::empty(std::path::Path::new(".")))),
            validator: Arc::new(SkillValidator::default_schema().unwrap()),
            eval_flywheel: Arc::new(RwLock::new(EvalFlywheel::empty())),
        },
        swarm: Arc::new(
            SwarmOrchestrator::open(":memory:")
                .await
                .expect("swarm em memória"),
        ),
        ready: Arc::new(AtomicBool::new(true)),
    };
    let goals_store = GoalStore::in_memory().expect("goals in-memory");
    let memory_store = MemoryStore::open(":memory:")
        .await
        .expect("memory in-memory");
    let personalities_registry = PersonalityRegistry::open(":memory:")
        .await
        .expect("personalities in-memory");
    let shield = AgentShield::new(ShieldConfig::default(), None)
        .await
        .expect("shield in-memory");
    let takeover_store =
        TakeoverStore::open(std::path::Path::new(":memory:")).expect("takeover in-memory");
    let handles = ApiHandles {
        goals: Arc::new(GoalsHandleInner { store: goals_store }),
        memory: Arc::new(MemoryHandleInner {
            store: memory_store,
        }),
        personalities: Arc::new(PersonalitiesHandleInner {
            registry: personalities_registry,
        }),
        sentinel: Arc::new(SentinelHandleInner {
            shield,
            takeover: takeover_store,
        }),
        evidence: Arc::new(zylos_gateway::livro::LivroGateway::em_memoria().await),
    };
    zylos_gateway::build_roteadores(state, handles)
}

const CELULAR: &str = "192.168.0.50:40000";

fn pedido(metodo: Method, uri: &str, token: Option<&str>, corpo: Option<Value>) -> Request<Body> {
    let mut b = Request::builder().method(metodo).uri(uri);
    if let Some(t) = token {
        b = b.header(header::AUTHORIZATION, format!("Bearer {t}"));
    }
    if corpo.is_some() {
        b = b.header(header::CONTENT_TYPE, "application/json");
    }
    let mut r = b
        .body(
            corpo
                .map(|c| Body::from(c.to_string()))
                .unwrap_or_else(Body::empty),
        )
        .unwrap();
    r.extensions_mut()
        .insert(ConnectInfo(CELULAR.parse::<SocketAddr>().unwrap()));
    r
}

async fn chamar(app: &axum::Router, req: Request<Body>) -> (StatusCode, Value) {
    let resp = app.clone().oneshot(req).await.unwrap();
    let st = resp.status();
    let b = axum::body::to_bytes(resp.into_body(), 1 << 20)
        .await
        .unwrap();
    (st, serde_json::from_slice(&b).unwrap_or(Value::Null))
}

/// Pedido ao PC pela porta principal: vem da própria máquina (sem `ZYLOS_AUTH_SECRET`, o
/// gateway só atende 127.0.0.1).
async fn chamar_pc(app: &axum::Router, mut req: Request<Body>) -> (StatusCode, Value) {
    req.extensions_mut().insert(ConnectInfo(
        "127.0.0.1:50000".parse::<SocketAddr>().unwrap(),
    ));
    chamar(app, req).await
}

/// Gera o código pela porta principal (o PC) e pareia pela do celular. Devolve (id, token).
async fn parear(r: &zylos_gateway::Roteadores) -> (String, String, String) {
    let (st, v) = chamar_pc(
        &r.principal,
        pedido(
            Method::POST,
            "/api/v1/hermes/desktop/relay/pair-code",
            None,
            None,
        ),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    let codigo = v["code"].as_str().unwrap().to_string();
    let (st, v) = chamar(
        &r.celular,
        pedido(
            Method::POST,
            "/api/v1/celular/parear",
            None,
            Some(json!({"codigo": codigo, "nome": "Pixel 8", "plataforma": "android"})),
        ),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    (
        v["device"]["id"].as_str().unwrap().to_string(),
        v["token"].as_str().unwrap().to_string(),
        v["conferencia"].as_str().unwrap().to_string(),
    )
}

#[tokio::test(flavor = "multi_thread")]
async fn porta_do_celular_sem_token_da_401() {
    let r = roteadores().await;
    for uri in [
        "/api/v1/execucoes",
        "/api/v1/aprovacoes",
        "/api/v1/celular/eu",
    ] {
        let (st, v) = chamar(&r.celular, pedido(Method::GET, uri, None, None)).await;
        assert_eq!(
            (st, v["erro"].as_str()),
            (StatusCode::UNAUTHORIZED, Some("aparelho")),
            "{uri}"
        );
        let (st, _) = chamar(
            &r.celular,
            pedido(Method::GET, uri, Some("zyl_cel_dev-1_00"), None),
        )
        .await;
        assert_eq!(st, StatusCode::UNAUTHORIZED, "{uri}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn porta_do_celular_recusa_origin() {
    let r = roteadores().await;
    let (_, token, _) = parear(&r).await;
    for origem in ["https://site.example", "null", "http://localhost:3001"] {
        let mut req = pedido(Method::GET, "/api/v1/execucoes", Some(&token), None);
        req.headers_mut()
            .insert(header::ORIGIN, origem.parse().unwrap());
        let (st, v) = chamar(&r.celular, req).await;
        assert_eq!(
            (st, v["erro"].as_str()),
            (StatusCode::FORBIDDEN, Some("origem")),
            "{origem}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn rota_fora_da_lista_da_403_mesmo_com_token_ativo() {
    let r = roteadores().await;
    let (id, token, _) = parear(&r).await;
    let (st, _) = chamar_pc(
        &r.principal,
        pedido(
            Method::POST,
            &format!("/api/v1/hermes/desktop/relay/devices/{id}/confirmar"),
            None,
            None,
        ),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    for (m, uri) in [
        (Method::POST, "/api/v1/hermes/desktop/relay/pair-code"),
        (Method::GET, "/api/v1/hermes/desktop/relay/devices"),
        (
            Method::POST,
            &*format!("/api/v1/hermes/desktop/relay/devices/{id}/confirmar"),
        ),
        (Method::GET, "/api/v1/aprovacoes/regras"),
        (Method::GET, "/api/v1/provedores"),
        (Method::GET, "/api/v1/mcp/servidores"),
        (Method::GET, "/api/v1/auditoria"),
        (Method::GET, "/api/v1/tokens"),
        (Method::POST, "/api/v1/auth/login"),
        (Method::GET, "/api/v1/ws"),
        (Method::GET, "/health"),
        (Method::DELETE, "/api/v1/threads/t1"),
    ] {
        let (st, v) = chamar(&r.celular, pedido(m.clone(), uri, Some(&token), None)).await;
        assert_eq!(
            (st, v["erro"].as_str()),
            (StatusCode::FORBIDDEN, Some("rota")),
            "{m} {uri}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn pareamento_pela_porta_do_celular_em_dois_passos() {
    let r = roteadores().await;
    let (id, token, conferencia) = parear(&r).await;
    assert!(token.starts_with("zyl_cel_"));

    // Pendente: só pergunta o próprio estado.
    let (st, v) = chamar(
        &r.celular,
        pedido(Method::GET, "/api/v1/celular/eu", Some(&token), None),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        (v["estado"].as_str(), v["conferencia"].as_str()),
        (Some("pendente"), Some(conferencia.as_str()))
    );
    let (st, v) = chamar(
        &r.celular,
        pedido(Method::GET, "/api/v1/execucoes", Some(&token), None),
    )
    .await;
    assert_eq!(
        (st, v["erro"].as_str()),
        (StatusCode::UNAUTHORIZED, Some("pendente"))
    );

    // O PC vê o mesmo número e confirma.
    let (_, v) = chamar_pc(
        &r.principal,
        pedido(
            Method::GET,
            "/api/v1/hermes/desktop/relay/devices",
            None,
            None,
        ),
    )
    .await;
    assert_eq!(v["devices"][0]["conferencia"], conferencia);
    let (st, _) = chamar_pc(
        &r.principal,
        pedido(
            Method::POST,
            &format!("/api/v1/hermes/desktop/relay/devices/{id}/confirmar"),
            None,
            None,
        ),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let (st, v) = chamar(
        &r.celular,
        pedido(Method::GET, "/api/v1/celular/eu", Some(&token), None),
    )
    .await;
    assert_eq!((st, v["estado"].as_str()), (StatusCode::OK, Some("ativo")));
    let (st, v) = chamar(
        &r.celular,
        pedido(Method::GET, "/api/v1/execucoes", Some(&token), None),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let (st, _) = chamar(
        &r.celular,
        pedido(Method::GET, "/api/v1/health", None, None),
    )
    .await;
    assert_eq!(
        st,
        StatusCode::UNAUTHORIZED,
        "até a saúde pede token na porta do celular"
    );

    // Desparear pelo celular revoga no PC.
    let (st, _) = chamar(
        &r.celular,
        pedido(Method::DELETE, "/api/v1/celular/eu", Some(&token), None),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = chamar(
        &r.celular,
        pedido(Method::GET, "/api/v1/execucoes", Some(&token), None),
    )
    .await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    let (_, v) = chamar_pc(
        &r.principal,
        pedido(
            Method::GET,
            "/api/v1/hermes/desktop/relay/devices",
            None,
            None,
        ),
    )
    .await;
    assert_eq!(v["total"], 0);

    // Na porta principal, /celular/eu não existe para ninguém.
    let (st, _) = chamar_pc(
        &r.principal,
        pedido(Method::GET, "/api/v1/celular/eu", None, None),
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn pareamento_de_origem_publica_ou_sem_endereco_da_403_e_formulario_415() {
    let r = roteadores().await;
    let corpo = || Some(json!({"codigo": "ABCD-EFGH", "nome": "x"}));
    let mut req = pedido(Method::POST, "/api/v1/celular/parear", None, corpo());
    req.extensions_mut()
        .insert(ConnectInfo("8.8.8.8:1".parse::<SocketAddr>().unwrap()));
    let (st, v) = chamar(&r.celular, req).await;
    assert_eq!(
        (st, v["error"].as_str()),
        (StatusCode::FORBIDDEN, Some("origem_publica"))
    );

    let mut req = pedido(Method::POST, "/api/v1/celular/parear", None, corpo());
    req.extensions_mut().remove::<ConnectInfo<SocketAddr>>();
    let (st, _) = chamar(&r.celular, req).await;
    assert_eq!(st, StatusCode::FORBIDDEN, "sem endereço conta como pública");

    let mut req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/celular/parear")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from("codigo=ABCD-EFGH&nome=x"))
        .unwrap();
    req.extensions_mut()
        .insert(ConnectInfo(CELULAR.parse::<SocketAddr>().unwrap()));
    let (st, _) = chamar(&r.celular, req).await;
    assert_eq!(st, StatusCode::UNSUPPORTED_MEDIA_TYPE);
}

#[tokio::test(flavor = "multi_thread")]
async fn aprovar_pelo_celular_grava_dono_e_aparelho() {
    let r = roteadores().await;
    let (id, token, _) = parear(&r).await;
    chamar_pc(
        &r.principal,
        pedido(
            Method::POST,
            &format!("/api/v1/hermes/desktop/relay/devices/{id}/confirmar"),
            None,
            None,
        ),
    )
    .await;
    // Um pedido de aprovação criado no PC.
    let (st, v) = chamar_pc(
        &r.principal,
        pedido(
            Method::POST,
            "/api/v1/approvals",
            None,
            Some(
                json!({"bot_id": "bot-celular", "tool_name": "shell", "action_category": "deploy",
                        "summary": format!("teste do celular {id}")}),
            ),
        ),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    let pedido_id = v["id"].as_str().unwrap().to_string();

    // O celular vê e aprova; o corpo tenta assinar como outra pessoa.
    let (st, v) = chamar(
        &r.celular,
        pedido(
            Method::GET,
            &format!("/api/v1/aprovacoes/{pedido_id}"),
            Some(&token),
            None,
        ),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let decidir = || {
        pedido(
            Method::POST,
            &format!("/api/v1/aprovacoes/{pedido_id}/decidir"),
            Some(&token),
            Some(json!({"decisao": "aprovar", "decidido_por": "intruso"})),
        )
    };
    // 38.3: aparelho novo é leitor; decidir dá 403 e /celular/eu diz o que ele pode.
    let (st, v) = chamar(&r.celular, decidir()).await;
    assert_eq!(st, StatusCode::FORBIDDEN, "{v}");
    assert_eq!(v["erro"], "papel");
    let (_, eu) = chamar(
        &r.celular,
        pedido(Method::GET, "/api/v1/celular/eu", Some(&token), None),
    )
    .await;
    assert_eq!(eu["papel"], "leitor", "{eu}");
    assert_eq!(eu["pode"]["aprovar"], false, "{eu}");
    // O dono sobe o papel no PC; a lista anunciada muda junto.
    let (st, v) = chamar_pc(
        &r.principal,
        pedido(
            Method::POST,
            &format!("/api/v1/hermes/desktop/relay/devices/{id}/papel"),
            None,
            Some(json!({"papel": "aprovador"})),
        ),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let (_, eu) = chamar(
        &r.celular,
        pedido(Method::GET, "/api/v1/celular/eu", Some(&token), None),
    )
    .await;
    assert_eq!(eu["papel"], "aprovador", "{eu}");
    assert_eq!(eu["pode"]["aprovar"], true, "{eu}");
    assert_eq!(eu["pode"]["executar"], false, "{eu}");
    // Travado por PINs errados: a decisão é recusada e o pedido continua esperando.
    let (st, v) = chamar(
        &r.celular,
        pedido(
            Method::POST,
            "/api/v1/celular/eu/travar",
            Some(&token),
            None,
        ),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let (st, v) = chamar(&r.celular, decidir()).await;
    assert_eq!(
        (st, &v["erro"]),
        (StatusCode::FORBIDDEN, &json!("travado")),
        "{v}"
    );
    let (_, v) = chamar(
        &r.celular,
        pedido(
            Method::GET,
            &format!("/api/v1/aprovacoes/{pedido_id}"),
            Some(&token),
            None,
        ),
    )
    .await;
    let ainda = serde_json::to_string(&v).unwrap();
    assert!(!ainda.contains("local:dono"), "decidiu travado: {ainda}");
    let (st, v) = chamar_pc(
        &r.principal,
        pedido(
            Method::POST,
            &format!("/api/v1/hermes/desktop/relay/devices/{id}/destravar"),
            None,
            None,
        ),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let (st, v) = chamar(
        &r.celular,
        pedido(
            Method::POST,
            &format!("/api/v1/aprovacoes/{pedido_id}/decidir"),
            Some(&token),
            Some(json!({"decisao": "aprovar", "decidido_por": "intruso"})),
        ),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let decidido = serde_json::to_string(&v).unwrap();
    assert!(
        decidido.contains("local:dono"),
        "autoria = quem pareou: {decidido}"
    );
    assert!(!decidido.contains("intruso"));

    // A auditoria (lida no PC) tem a decisão com o aparelho.
    let (st, v) = chamar_pc(
        &r.principal,
        pedido(
            Method::GET,
            "/api/v1/auditoria?acao=aprovacao.decidir&limite=500",
            None,
            None,
        ),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let todos = serde_json::to_string(&v).unwrap();
    assert!(
        todos.contains(&format!(
            "/api/v1/aprovacoes/{pedido_id}/decidir [aparelho {id}]"
        )),
        "{todos}"
    );
    // E o pareamento também ficou registrado.
    let (_, v) = chamar_pc(
        &r.principal,
        pedido(
            Method::GET,
            "/api/v1/auditoria?acao=celular.confirmar&limite=500",
            None,
            None,
        ),
    )
    .await;
    assert!(serde_json::to_string(&v).unwrap().contains(&id));
}

/// SEGURANCA D1: um celular com defeito não ocupa o PC, e os outros seguem atendidos.
#[tokio::test(flavor = "multi_thread")]
async fn limite_por_aparelho() {
    use zylos_gateway::celular::acesso::PEDIDOS_DO_APARELHO;
    let r = roteadores().await;
    let mut tokens = Vec::new();
    for _ in 0..2 {
        let (id, token, _) = parear(&r).await;
        let confirmar = format!("/api/v1/hermes/desktop/relay/devices/{id}/confirmar");
        let (st, v) = chamar_pc(&r.principal, pedido(Method::POST, &confirmar, None, None)).await;
        assert_eq!(st, StatusCode::OK, "{v}");
        tokens.push((id, token));
    }
    let agora = zylos_gateway::relay_api::agora();
    for _ in 0..PEDIDOS_DO_APARELHO {
        r.relay
            .limite_aparelho
            .permitir(tokens[0].0.clone(), PEDIDOS_DO_APARELHO, agora);
    }
    for ((_, token), esperado) in tokens
        .iter()
        .zip([StatusCode::TOO_MANY_REQUESTS, StatusCode::OK])
    {
        let eu = pedido(Method::GET, "/api/v1/celular/eu", Some(token), None);
        assert_eq!(chamar(&r.celular, eu).await.0, esperado);
    }
}

/// SEGURANCA E6: o painel avisa quando um aparelho conecta de endereço da internet.
#[tokio::test(flavor = "multi_thread")]
async fn aviso_origem_publica() {
    let r = roteadores().await;
    let (id, token, _) = parear(&r).await;
    let confirmar = format!("/api/v1/hermes/desktop/relay/devices/{id}/confirmar");
    chamar_pc(&r.principal, pedido(Method::POST, &confirmar, None, None)).await;
    for (origem, avisa) in [(CELULAR, false), ("8.8.8.8:1", true), (CELULAR, true)] {
        let mut eu = pedido(Method::GET, "/api/v1/celular/eu", Some(&token), None);
        eu.extensions_mut()
            .insert(ConnectInfo(origem.parse::<SocketAddr>().unwrap()));
        assert_eq!(chamar(&r.celular, eu).await.0, StatusCode::OK);
        let lista = pedido(
            Method::GET,
            "/api/v1/hermes/desktop/relay/devices",
            None,
            None,
        );
        let (_, v) = chamar_pc(&r.principal, lista).await;
        assert_eq!(v["devices"][0]["origem_publica"], avisa, "{origem}: {v}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn trocar_identidade_invalida_aparelhos() {
    let r = roteadores().await;
    let (id, token, _) = parear(&r).await;
    chamar_pc(
        &r.principal,
        pedido(
            Method::POST,
            &format!("/api/v1/hermes/desktop/relay/devices/{id}/confirmar"),
            None,
            None,
        ),
    )
    .await;
    let (st, _) = chamar(
        &r.celular,
        pedido(Method::GET, "/api/v1/celular/eu", Some(&token), None),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let (st, v) = chamar_pc(
        &r.principal,
        pedido(
            Method::GET,
            "/api/v1/hermes/desktop/relay/celular",
            None,
            None,
        ),
    )
    .await;
    assert_eq!(
        (st, v["ligada"].as_bool()),
        (StatusCode::OK, Some(false)),
        "{v}"
    );

    let (st, v) = chamar_pc(
        &r.principal,
        pedido(
            Method::POST,
            "/api/v1/hermes/desktop/relay/trocar-identidade",
            None,
            None,
        ),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["reiniciar"], true);
    assert_eq!(v["impressao"].as_str().map(str::len), Some(64));
    let (st, _) = chamar(
        &r.celular,
        pedido(Method::GET, "/api/v1/celular/eu", Some(&token), None),
    )
    .await;
    assert_eq!(
        st,
        StatusCode::UNAUTHORIZED,
        "o aparelho antigo precisa de QR novo"
    );
    let (_, v) = chamar_pc(
        &r.principal,
        pedido(
            Method::GET,
            "/api/v1/hermes/desktop/relay/devices",
            None,
            None,
        ),
    )
    .await;
    assert_eq!(v["total"], 0);
    // Pela porta do celular, nem o estado nem a troca existem.
    for (m, uri) in [
        (Method::GET, "/api/v1/hermes/desktop/relay/celular"),
        (
            Method::POST,
            "/api/v1/hermes/desktop/relay/trocar-identidade",
        ),
    ] {
        let (st, _) = chamar(&r.celular, pedido(m, uri, Some(&token), None)).await;
        assert_eq!(st, StatusCode::FORBIDDEN);
    }
}

/// Varre todas as rotas declaradas no código do gateway (`.route("…"`) com todos os métodos:
/// só a lista do celular passa pela porta do celular. Rota nova que entrar na lista sem
/// querer faz este teste falhar.
#[tokio::test(flavor = "multi_thread")]
async fn rota_fora_da_lista_da_403_varrendo_o_roteador() {
    use zylos_gateway::celular::acesso::rota_do_celular;
    fn arquivos(d: &std::path::Path, v: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                arquivos(&p, v);
            } else if p.extension().is_some_and(|x| x == "rs") {
                v.push(p);
            }
        }
    }
    let mut fontes = Vec::new();
    arquivos(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut fontes,
    );
    let mut rotas = std::collections::BTreeSet::new();
    for f in fontes {
        let txt = std::fs::read_to_string(&f).unwrap();
        // Rotas de teste (roteadores de mentira nos `mod tests`) não contam.
        let mut resto = txt.split("#[cfg(test)]").next().unwrap_or("");
        while let Some(i) = resto.find(".route(") {
            resto = &resto[i + 7..];
            let t = resto.trim_start();
            if let Some(t) = t.strip_prefix('"') {
                if let Some(fim) = t.find('"') {
                    rotas.insert(t[..fim].to_string());
                }
            }
        }
    }
    assert!(rotas.len() > 150, "achou só {} rotas", rotas.len());

    let r = roteadores().await;
    let (id, token, _) = parear(&r).await;
    chamar_pc(
        &r.principal,
        pedido(
            Method::POST,
            &format!("/api/v1/hermes/desktop/relay/devices/{id}/confirmar"),
            None,
            None,
        ),
    )
    .await;
    let mut passaram = Vec::new();
    for rota in &rotas {
        let caminho = format!(
            "/api/v1{}",
            rota.split('/')
                .map(|p| if p.starts_with(':') || p.starts_with('*') {
                    "x"
                } else {
                    p
                })
                .collect::<Vec<_>>()
                .join("/")
        );
        for m in [
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ] {
            if rota_do_celular(&m, &caminho) {
                passaram.push(format!("{m} {rota}"));
                continue;
            }
            let (st, v) = chamar(&r.celular, pedido(m.clone(), &caminho, Some(&token), None)).await;
            assert_eq!(
                (st, v["erro"].as_str()),
                (StatusCode::FORBIDDEN, Some("rota")),
                "{m} {caminho}"
            );
        }
    }
    passaram.sort();
    let esperado = [
        "DELETE /celular/eu",
        "DELETE /files/tus/:id",
        "GET /aprovacoes",
        "GET /aprovacoes/:id",
        "GET /bots",
        "GET /celular/arquivos",
        "GET /celular/arquivos/baixar",
        "GET /celular/canal",
        "GET /celular/eu",
        "GET /celular/tela",
        "GET /celular/tela/copiado",
        "GET /celular/tela/quadros",
        "GET /eventos/painel",
        "GET /execucoes",
        "GET /execucoes/:id",
        "GET /execucoes/:id/eventos",
        "GET /threads",
        "GET /threads/:id",
        "GET /threads/:id/messages",
        "PATCH /files/tus/:id",
        "POST /aprovacoes/:id/decidir",
        "POST /bots/:nome/executar",
        "POST /bots/:nome/perguntar",
        "POST /celular/eu/fora",
        "POST /celular/eu/travar",
        "POST /celular/parear",
        "POST /celular/tela/abrir",
        "POST /celular/tela/acoes",
        "POST /celular/tela/copiado",
        "POST /celular/tela/fechar",
        "POST /cerebro/anotar",
        "POST /execucoes/:id/cancelar",
        "POST /execucoes/:id/decidir",
        "POST /execucoes/:id/responder",
        "POST /files/tus",
        "POST /threads",
        "POST /threads/:id",
        "POST /threads/:id/messages",
    ];
    let faltam: Vec<_> = esperado
        .iter()
        .filter(|e| !passaram.iter().any(|p| p == *e))
        .collect();
    let sobram: Vec<_> = passaram
        .iter()
        .filter(|p| !esperado.contains(&p.as_str()))
        .collect();
    assert!(
        faltam.is_empty() && sobram.is_empty(),
        "faltam {faltam:?}; sobram {sobram:?}"
    );
}

/// F89.12: pela porta do celular a anotação chega ao caderno, e só a frase volta.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_celular_anota_e_nao_le_o_caderno() {
    let r = roteadores().await;
    let (id, token, _) = parear(&r).await;
    let confirmar = format!("/api/v1/hermes/desktop/relay/devices/{id}/confirmar");
    chamar_pc(&r.principal, pedido(Method::POST, &confirmar, None, None)).await;
    let corpo = json!({
        "chave": "c1", "texto": "Comprar café", "quando": "2026-12-26T10:00:00Z", "canal": "tela",
    });
    let anotar = "/api/v1/cerebro/anotar";
    let anota = || pedido(Method::POST, anotar, Some(&token), Some(corpo.clone()));
    // O aparelho nasce leitor: anotar muda o caderno, e quem deixa é o dono, no PC.
    let (st, v) = chamar(&r.celular, anota()).await;
    assert_eq!((st, &v["erro"]), (StatusCode::FORBIDDEN, &json!("papel")));
    let papel = format!("/api/v1/hermes/desktop/relay/devices/{id}/papel");
    let operador = json!({"papel": "operador"});
    chamar_pc(
        &r.principal,
        pedido(Method::POST, &papel, None, Some(operador)),
    )
    .await;
    let (st, v) = chamar(&r.celular, anota()).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v.as_object().unwrap().keys().collect::<Vec<_>>(), ["frase"]);
    let caixa = "/api/v1/cerebro/caixa";
    let (st, _) = chamar(&r.celular, pedido(Method::GET, caixa, Some(&token), None)).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (_, v) = chamar_pc(&r.principal, pedido(Method::GET, caixa, None, None)).await;
    assert_eq!(v[0]["texto"], "Comprar café");
}

mod tls_fixado {
    use super::*;
    use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
    use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
    use rustls::{DigitallySignedStruct, SignatureScheme};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use zylos_gateway::celular::{porta, tls};

    /// O que o app faz (29.E1): aceita só o certificado cuja impressão veio no QR.
    #[derive(Debug)]
    struct Fixado(String);

    impl ServerCertVerifier for Fixado {
        fn verify_server_cert(
            &self,
            cert: &CertificateDer<'_>,
            _: &[CertificateDer<'_>],
            _: &ServerName<'_>,
            _: &[u8],
            _: UnixTime,
        ) -> Result<ServerCertVerified, rustls::Error> {
            if tls::impressao_digital(cert) == self.0 {
                Ok(ServerCertVerified::assertion())
            } else {
                Err(rustls::Error::General("impressão diferente".into()))
            }
        }
        fn verify_tls12_signature(
            &self,
            _: &[u8],
            _: &CertificateDer<'_>,
            _: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, rustls::Error> {
            Err(rustls::Error::General("só TLS 1.3".into()))
        }
        fn verify_tls13_signature(
            &self,
            msg: &[u8],
            cert: &CertificateDer<'_>,
            dss: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, rustls::Error> {
            rustls::crypto::verify_tls13_signature(
                msg,
                cert,
                dss,
                &rustls::crypto::ring::default_provider().signature_verification_algorithms,
            )
        }
        fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
            rustls::crypto::ring::default_provider()
                .signature_verification_algorithms
                .supported_schemes()
        }
    }

    async fn get(
        addr: SocketAddr,
        impressao: &str,
        uri: &str,
        token: &str,
    ) -> Result<String, String> {
        let cfg = rustls::ClientConfig::builder_with_provider(Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(Fixado(impressao.into())))
        .with_no_client_auth();
        let tcp = tokio::net::TcpStream::connect(addr)
            .await
            .map_err(|e| e.to_string())?;
        let mut s = tokio_rustls::TlsConnector::from(Arc::new(cfg))
            .connect(ServerName::try_from("zylos.local").unwrap(), tcp)
            .await
            .map_err(|e| e.to_string())?;
        let pedido = format!(
            "GET {uri} HTTP/1.1\r\nHost: zylos.local\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n"
        );
        s.write_all(pedido.as_bytes())
            .await
            .map_err(|e| e.to_string())?;
        let mut resp = String::new();
        let _ = s.read_to_string(&mut resp).await;
        Ok(resp)
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn cliente_fixado_fala_com_a_porta_e_recusa_outro_certificado() {
        let r = roteadores().await;
        let d = tempfile::tempdir().unwrap();
        let id = tls::IdentidadeTls::carregar_ou_criar(d.path(), "pc").unwrap();
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = l.local_addr().unwrap();
        let parar = tokio_util::sync::CancellationToken::new();
        let (did, token, _) = parear(&r).await;
        chamar_pc(
            &r.principal,
            pedido(
                Method::POST,
                &format!("/api/v1/hermes/desktop/relay/devices/{did}/confirmar"),
                None,
                None,
            ),
        )
        .await;
        tokio::spawn(porta::servir(
            l,
            id.config_servidor().unwrap(),
            r.celular.clone(),
            parar.clone(),
        ));

        let resp = get(addr, &id.impressao, "/api/v1/celular/eu", &token)
            .await
            .unwrap();
        assert!(resp.starts_with("HTTP/1.1 200"), "{resp}");
        assert!(resp.contains("\"ativo\""), "{resp}");
        let resp = get(addr, &id.impressao, "/api/v1/execucoes", "zyl_cel_x")
            .await
            .unwrap();
        assert!(resp.starts_with("HTTP/1.1 401"), "{resp}");

        let outro = tls::IdentidadeTls::gerar("outro").unwrap();
        let e = get(addr, &outro.impressao, "/api/v1/celular/eu", &token).await;
        assert!(e.is_err(), "o cliente devia recusar o certificado: {e:?}");

        // Texto puro (sem TLS) não recebe HTTP.
        let mut tcp = tokio::net::TcpStream::connect(addr).await.unwrap();
        tcp.write_all(b"GET /api/v1/health HTTP/1.1\r\nHost: x\r\n\r\n")
            .await
            .unwrap();
        let mut buf = Vec::new();
        let _ = tokio::time::timeout(std::time::Duration::from_secs(5), tcp.read_to_end(&mut buf))
            .await;
        assert!(!String::from_utf8_lossy(&buf).contains("HTTP/1.1 200"));
        parar.cancel();
    }
}

/// F95: a tela nasce proibida, só o PC libera, e parar no PC derruba a sessão do celular.
#[tokio::test(flavor = "multi_thread")]
async fn tela_do_pc_so_com_permissao_dada_no_pc() {
    let r = roteadores().await;
    let (id, token, _) = parear(&r).await;
    let aparelho = format!("/api/v1/hermes/desktop/relay/devices/{id}");
    let no_pc = |metodo: Method, uri: String, corpo: Option<Value>| {
        chamar_pc(&r.principal, pedido(metodo, &uri, None, corpo))
    };
    let no_celular = |metodo: Method, uri: String, corpo: Option<Value>| {
        chamar(&r.celular, pedido(metodo, &uri, Some(&token), corpo))
    };
    let abrir = |modo: &'static str| {
        no_celular(
            Method::POST,
            "/api/v1/celular/tela/abrir".into(),
            Some(json!({ "modo": modo })),
        )
    };
    let permitir = |valor: &'static str| {
        no_pc(
            Method::POST,
            format!("{aparelho}/tela"),
            Some(json!({ "permissao": valor })),
        )
    };
    no_pc(Method::POST, format!("{aparelho}/confirmar"), None).await;

    let (_, v) = no_celular(Method::GET, "/api/v1/celular/tela".into(), None).await;
    assert_eq!(v, json!({ "permissao": "nenhuma", "ocupada": false }));
    let (st, v) = abrir("ver").await;
    assert_eq!(
        (st, v["erro"].as_str()),
        (StatusCode::FORBIDDEN, Some("permissao"))
    );
    // O celular não alcança a rota que dá a permissão.
    let (st, _) = no_celular(
        Method::POST,
        format!("{aparelho}/tela"),
        Some(json!({ "permissao": "mexer" })),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    assert_eq!(permitir("tudo").await.0, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(permitir("ver").await.0, StatusCode::OK);
    assert_eq!(abrir("mexer").await.0, StatusCode::FORBIDDEN);
    let (st, v) = abrir("ver").await;
    assert_eq!(
        (st, v["segundos"].as_u64()),
        (StatusCode::OK, Some(900)),
        "{v}"
    );
    let sessao = v["sessao"].as_str().unwrap().to_string();

    let resp = r
        .celular
        .clone()
        .oneshot(pedido(
            Method::GET,
            &format!("/api/v1/celular/tela/quadros?sessao={sessao}"),
            Some(&token),
            None,
        ))
        .await
        .unwrap();
    assert_eq!(resp.headers()["content-type"], "application/x-zylos-tela");
    let acoes = |eventos: Value| {
        no_celular(
            Method::POST,
            "/api/v1/celular/tela/acoes".into(),
            Some(json!({ "sessao": sessao, "eventos": eventos })),
        )
    };
    assert_eq!(acoes(json!([])).await.0, StatusCode::OK);
    let clique = json!([{ "tipo": "botao", "botao": "left", "apertado": true }]);
    assert_eq!(acoes(clique).await.0, StatusCode::FORBIDDEN);

    let tela = "/api/v1/hermes/desktop/relay/tela";
    let (_, v) = no_pc(Method::GET, tela.into(), None).await;
    assert_eq!(
        (v["nome"].as_str(), v["modo"].as_str()),
        (Some("Pixel 8"), Some("ver"))
    );
    no_pc(Method::POST, format!("{tela}/parar"), None).await;
    assert_eq!(acoes(json!([])).await.0, StatusCode::GONE);
    let stream = axum::body::to_bytes(resp.into_body(), 1 << 24)
        .await
        .unwrap();
    assert!(String::from_utf8_lossy(&stream).contains("parada no PC"));

    // Baixar a permissão também fecha.
    assert_eq!(abrir("ver").await.0, StatusCode::OK);
    permitir("nenhuma").await;
    let (_, v) = no_pc(Method::GET, tela.into(), None).await;
    assert_eq!(v, json!({ "aberta": false }));
}

/// F95 95.4: sem pasta escolhida nada aparece, o celular não escolhe a pasta, e o texto
/// copiado só anda no modo `mexer`.
#[tokio::test(flavor = "multi_thread")]
async fn arquivos_e_texto_do_pc_so_com_o_que_o_dono_liberou() {
    let r = roteadores().await;
    let (id, token, _) = parear(&r).await;
    let aparelho = format!("/api/v1/hermes/desktop/relay/devices/{id}");
    let pasta = "/api/v1/hermes/desktop/relay/pasta";
    let no_pc = |uri: String, corpo: Value| {
        chamar_pc(&r.principal, pedido(Method::POST, &uri, None, Some(corpo)))
    };
    let ler = |uri: &'static str| chamar(&r.celular, pedido(Method::GET, uri, Some(&token), None));
    let lista = "/api/v1/celular/arquivos";
    let baixar = "/api/v1/celular/arquivos/baixar?arquivo=sub/conta.txt";
    chamar_pc(
        &r.principal,
        pedido(Method::POST, &format!("{aparelho}/confirmar"), None, None),
    )
    .await;

    assert_eq!(ler(lista).await.0, StatusCode::FORBIDDEN);
    no_pc(format!("{aparelho}/tela"), json!({ "permissao": "ver" })).await;
    assert_eq!(ler(lista).await.1["escolhida"], json!(false));
    assert_eq!(ler(baixar).await.0, StatusCode::NOT_FOUND);

    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("sub")).unwrap();
    std::fs::write(dir.path().join("sub/conta.txt"), "doze reais").unwrap();
    let escolha = json!({ "pasta": dir.path() });
    let (st, _) = chamar(
        &r.celular,
        pedido(Method::POST, pasta, Some(&token), Some(escolha.clone())),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN, "o celular não escolhe a pasta");
    let (st, v) = no_pc(pasta.into(), escolha).await;
    assert_eq!(st, StatusCode::OK, "{v}");

    let (_, v) = ler(lista).await;
    assert_eq!(v["itens"][0]["nome"], json!("sub"), "{v}");
    let resp = r
        .celular
        .clone()
        .oneshot(pedido(Method::GET, baixar, Some(&token), None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let corpo = axum::body::to_bytes(resp.into_body(), 1 << 20)
        .await
        .unwrap();
    assert_eq!(&corpo[..], b"doze reais");
    let fora = "/api/v1/celular/arquivos/baixar?arquivo=../conta.txt";
    assert_eq!(ler(fora).await.0, StatusCode::NOT_FOUND);

    // Só ver a tela não dá o texto copiado.
    let (_, v) = chamar(
        &r.celular,
        pedido(
            Method::POST,
            "/api/v1/celular/tela/abrir",
            Some(&token),
            Some(json!({ "modo": "ver" })),
        ),
    )
    .await;
    let sessao = v["sessao"].as_str().unwrap();
    let copiado = format!("/api/v1/celular/tela/copiado?sessao={sessao}");
    let (st, _) = chamar(
        &r.celular,
        pedido(Method::GET, &copiado, Some(&token), None),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    no_pc(pasta.into(), json!({ "pasta": null })).await;
    assert_eq!(ler(baixar).await.0, StatusCode::NOT_FOUND);
}
