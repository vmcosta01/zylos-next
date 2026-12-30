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
        // Um `#[cfg(test)]` numa função solta não fecha o arquivo: o que vem depois conta.
        let mut resto = txt.split("\n#[cfg(test)]\nmod ").next().unwrap_or("");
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

/// F95 no Windows de verdade: um celular simulado, dentro deste processo, vê a tela, mexe só no
/// Bloco de Notas, copia, cola, baixa um arquivo e é parado pelo PC. Roda só à mão, com o dono
/// longe do PC: `ZYLOS_PROVA_TELA=1 celular --ignored --exact prova_no_windows::prova --nocapture`.
#[cfg(windows)]
mod prova_no_windows {
    use super::*;
    use futures_util::StreamExt;
    use std::path::Path;
    use std::process::Command;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    use zylos_gateway::celular::tela::{Computador, EsteComputador};
    use zylos_tela::mensagem::{Leitor, Mensagem};

    const DIGITADO: &str = "teste 95 com ação, café e 100%";
    const COLADO: &str = "texto que veio do celular: coração";

    /// O mínimo de janelas do Windows para nunca clicar nem digitar fora do Bloco de Notas.
    #[allow(
        unsafe_code,
        reason = "a API de janelas do Windows só existe por FFI; cada bloco tem SAFETY"
    )]
    mod janela {
        #[repr(C)]
        #[derive(Default, Clone, Copy)]
        struct Ponto {
            x: i32,
            y: i32,
        }
        #[repr(C)]
        #[derive(Default)]
        struct Retangulo {
            esquerda: i32,
            topo: i32,
            direita: i32,
            fundo: i32,
        }
        #[repr(C)]
        struct UltimaEntrada {
            tamanho: u32,
            quando: u32,
        }
        type Achar = unsafe extern "system" fn(isize, isize) -> i32;

        #[link(name = "user32")]
        extern "system" {
            fn EnumWindows(cada: Achar, dado: isize) -> i32;
            fn IsWindowVisible(h: isize) -> i32;
            fn GetWindowTextW(h: isize, texto: *mut u16, max: i32) -> i32;
            fn GetForegroundWindow() -> isize;
            fn GetWindowRect(h: isize, r: *mut Retangulo) -> i32;
            fn GetSystemMetrics(qual: i32) -> i32;
            fn WindowFromPoint(p: Ponto) -> isize;
            fn GetAncestor(h: isize, qual: u32) -> isize;
            fn ShowWindow(h: isize, como: i32) -> i32;
            fn SetWindowPos(h: isize, z: isize, x: i32, y: i32, l: i32, a: i32, f: u32) -> i32;
            fn GetWindowThreadProcessId(h: isize, pid: *mut u32) -> u32;
            fn CountClipboardFormats() -> i32;
            fn IsClipboardFormatAvailable(qual: u32) -> i32;
            fn GetLastInputInfo(u: *mut UltimaEntrada) -> i32;
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn GetTickCount() -> u32;
        }

        fn titulo(h: isize) -> String {
            let mut b = [0u16; 256];
            // SAFETY: o buffer é nosso e o tamanho passado é o dele.
            let n = unsafe { GetWindowTextW(h, b.as_mut_ptr(), 256) };
            String::from_utf16_lossy(&b[..usize::try_from(n).unwrap_or(0)])
        }

        /// SAFETY: só o `EnumWindows` de `achar` chama, com um ponteiro para `isize` vivo.
        unsafe extern "system" fn cada(h: isize, dado: isize) -> i32 {
            if IsWindowVisible(h) != 0 && titulo(h).contains(&super::nome()) {
                *(dado as *mut isize) = h;
                return 0;
            }
            1
        }

        pub fn achar() -> Option<isize> {
            let mut h = 0isize;
            // SAFETY: `h` vive até o fim da chamada, que é síncrona.
            unsafe { EnumWindows(cada, std::ptr::addr_of_mut!(h) as isize) };
            (h != 0).then_some(h)
        }

        /// Deixa a janela por cima das outras, num lugar conhecido.
        pub fn arrumar(h: isize) {
            // SAFETY: só muda a janela que o teste abriu; HWND inválido só faz falhar.
            unsafe {
                ShowWindow(h, 9);
                SetWindowPos(h, -1, 80, 80, 1200, 720, 0x0040);
            }
        }

        /// O meio da janela, de 0 a 1 na tela, só se o ponto cair mesmo nela.
        pub fn meio(h: isize) -> Option<(f64, f64)> {
            let mut r = Retangulo::default();
            // SAFETY: consultas; `r` é nosso.
            unsafe {
                if GetWindowRect(h, &mut r) == 0 {
                    return None;
                }
                let p = Ponto {
                    x: (r.esquerda + r.direita) / 2,
                    y: (r.topo + r.fundo) / 2,
                };
                let (l, a) = (GetSystemMetrics(0), GetSystemMetrics(1));
                let dentro = p.x > 0 && p.y > 0 && p.x < l && p.y < a;
                (dentro && GetAncestor(WindowFromPoint(p), 2) == h)
                    .then(|| (f64::from(p.x) / f64::from(l), f64::from(p.y) / f64::from(a)))
            }
        }

        pub fn na_frente(h: isize) -> bool {
            // SAFETY: consulta sem argumentos.
            unsafe { GetForegroundWindow() == h && titulo(h).contains(&super::nome()) }
        }

        /// O processo dono da janela; 0 se ela não existe mais.
        pub fn processo(h: isize) -> u32 {
            let mut pid = 0;
            // SAFETY: consulta; `pid` é nosso.
            unsafe { GetWindowThreadProcessId(h, &mut pid) };
            pid
        }

        /// Nada copiado, ou só texto puro: imagem, arquivo e formatação não voltariam iguais.
        pub fn da_para_devolver() -> bool {
            // Texto, OEM, Unicode e idioma: o Windows cria os quatro a partir de qualquer um.
            let puros = [1, 7, 13, 16];
            // SAFETY: consultas sem ponteiros.
            let (formatos, de_texto) = unsafe {
                let tem = |f: &&u32| IsClipboardFormatAvailable(**f) != 0;
                (CountClipboardFormats(), puros.iter().filter(tem).count())
            };
            usize::try_from(formatos) == Ok(de_texto)
        }

        pub fn segundos_parado() -> u32 {
            let mut u = UltimaEntrada {
                tamanho: 8,
                quando: 0,
            };
            // SAFETY: a estrutura é nossa, com o tamanho certo.
            unsafe {
                if GetLastInputInfo(&mut u) == 0 {
                    return 0;
                }
                GetTickCount().wrapping_sub(u.quando) / 1000
            }
        }
    }

    /// O que o celular recebeu num stream.
    #[derive(Default)]
    struct Recebido {
        jpeg: Vec<(Instant, usize)>,
        video: Vec<(Instant, usize)>,
        lados: (u32, u32),
        comeco_certo: Option<bool>,
        fim: Option<String>,
        erro: Option<String>,
    }

    struct Celular {
        porta: axum::Router,
        token: String,
        sessao: String,
        janela: isize,
    }

    impl Celular {
        async fn pedir(
            &self,
            metodo: Method,
            uri: &str,
            corpo: Option<Value>,
        ) -> (StatusCode, Value) {
            chamar(&self.porta, pedido(metodo, uri, Some(&self.token), corpo)).await
        }

        async fn agir(&self, eventos: Value) -> Result<(), String> {
            let corpo = json!({ "sessao": self.sessao, "eventos": eventos });
            let uri = "/api/v1/celular/tela/acoes";
            let (st, v) = self.pedir(Method::POST, uri, Some(corpo)).await;
            if st == StatusCode::OK && v["modo"] == "mexer" {
                return Ok(());
            }
            Err(format!("ação recusada ou alguém mexeu no PC: {st} {v}"))
        }

        /// Clica no meio do Bloco de Notas e confere que ele ficou na frente.
        async fn clicar(&self) -> Result<(), String> {
            let (x, y) = janela::meio(self.janela).ok_or("o Bloco de Notas está coberto")?;
            self.agir(json!([
                { "tipo": "mover", "x": x, "y": y },
                { "tipo": "botao", "botao": "left", "apertado": true },
                { "tipo": "botao", "botao": "left", "apertado": false }
            ]))
            .await?;
            dormir(400).await;
            self.conferir_frente()
        }

        fn conferir_frente(&self) -> Result<(), String> {
            exigir(
                janela::na_frente(self.janela),
                "o Bloco de Notas saiu da frente",
            )
        }

        async fn mandar(&self, eventos: Value) -> Result<(), String> {
            self.conferir_frente()?;
            self.agir(eventos).await?;
            dormir(700).await;
            Ok(())
        }

        async fn atalho(&self, nome: &str) -> Result<(), String> {
            self.mandar(json!([{ "tipo": "atalho", "nome": nome }]))
                .await
        }

        async fn copiado(&self) -> Result<String, String> {
            let uri = format!("/api/v1/celular/tela/copiado?sessao={}", self.sessao);
            let (st, v) = self.pedir(Method::GET, &uri, None).await;
            // Nunca mostra `v`: pode ser o que o dono tinha copiado.
            v["texto"]
                .as_str()
                .map(str::to_string)
                .ok_or(format!("ler o texto copiado: {st}"))
        }

        async fn copiar(&self, texto: &str) -> Result<(), String> {
            let corpo = json!({ "sessao": self.sessao, "texto": texto });
            let uri = "/api/v1/celular/tela/copiado";
            let (st, _) = self.pedir(Method::POST, uri, Some(corpo)).await;
            exigir(st == StatusCode::OK, "mudar o texto copiado")
        }

        /// Abre um stream e confirma os quadros, como o app; devolve o que vai chegando.
        async fn assistir(
            &self,
            video: bool,
        ) -> Result<(Arc<Mutex<Recebido>>, tokio::task::JoinSet<()>), String> {
            let uri = format!(
                "/api/v1/celular/tela/quadros?sessao={}&video={}",
                self.sessao,
                u8::from(video)
            );
            let resp = self
                .porta
                .clone()
                .oneshot(pedido(Method::GET, &uri, Some(&self.token), None))
                .await
                .unwrap();
            exigir(resp.status() == StatusCode::OK, "abrir o stream")?;
            let recebido = Arc::new(Mutex::new(Recebido::default()));
            let visto = Arc::new(AtomicU32::new(0));
            let mut tarefas = tokio::task::JoinSet::new();
            let (r, v) = (recebido.clone(), visto.clone());
            tarefas.spawn(async move {
                let mut corpo = resp.into_body().into_data_stream();
                let mut leitor = Leitor::default();
                while let Some(parte) = corpo.next().await {
                    let Ok(parte) = parte else { break };
                    leitor.juntar(&parte);
                    loop {
                        match leitor.proxima() {
                            Ok(Some(m)) => guardar(&r, &v, m),
                            Ok(None) => break,
                            Err(e) => {
                                r.lock().unwrap().erro = Some(e.into());
                                return;
                            }
                        }
                    }
                }
            });
            let (porta, token, sessao) =
                (self.porta.clone(), self.token.clone(), self.sessao.clone());
            tarefas.spawn(async move {
                let mut dito = 0;
                loop {
                    dormir(60).await;
                    let agora = visto.load(Ordering::Relaxed);
                    if agora != dito {
                        dito = agora;
                        let corpo = json!({ "sessao": sessao, "visto": agora, "eventos": [] });
                        let uri = "/api/v1/celular/tela/acoes";
                        let req = pedido(Method::POST, uri, Some(&token), Some(corpo));
                        chamar(&porta, req).await;
                    }
                }
            });
            Ok((recebido, tarefas))
        }

        /// Mede um stream com o texto rolando: quadros por segundo, atraso e tamanho.
        async fn medir(&self, video: bool) -> Result<(), String> {
            let nome = if video { "vídeo" } else { "JPEG" };
            let (recebido, _tarefas) = self.assistir(video).await?;
            dormir(3000).await;
            let quantos = |r: &Recebido| r.jpeg.len() + r.video.len();
            exigir(
                quantos(&recebido.lock().unwrap()) > 0,
                "nenhum quadro chegou",
            )?;

            // Atraso: da ação ao primeiro quadro novo, com a tela parada antes.
            // Negativo desce: o arquivo abre no começo, e rolar para cima ali não muda nada.
            let mut atrasos = Vec::new();
            let mut perdidas = 0;
            for _ in 0..10 {
                dormir(1500).await;
                self.conferir_frente()?;
                let antes = quantos(&recebido.lock().unwrap());
                let t = Instant::now();
                self.agir(json!([{ "tipo": "rolar", "passos": -3 }]))
                    .await?;
                while quantos(&recebido.lock().unwrap()) == antes
                    && t.elapsed() < Duration::from_secs(3)
                {
                    dormir(2).await;
                }
                if quantos(&recebido.lock().unwrap()) == antes {
                    perdidas += 1;
                } else {
                    atrasos.push(t.elapsed().as_millis());
                }
            }
            atrasos.sort_unstable();

            let (inicio, cpu) = (Instant::now(), segundos_de_cpu());
            for i in 0..100 {
                self.conferir_frente()?;
                let passos = if i % 50 < 25 { -2 } else { 2 };
                self.agir(json!([{ "tipo": "rolar", "passos": passos }]))
                    .await?;
                dormir(100).await;
            }
            let (durou, cpu) = (inicio.elapsed().as_secs_f64(), segundos_de_cpu() - cpu);
            let r = recebido.lock().unwrap();
            let lista = if video { &r.video } else { &r.jpeg };
            let n: Vec<usize> = lista
                .iter()
                .filter(|q| q.0 >= inicio)
                .map(|q| q.1)
                .collect();
            println!(
                "{nome}: {:.1} quadros/s, atraso mediano {} ms (pior {}), {:.2} Mbit/s, {:.0}% de um núcleo, imagem {}x{}",
                n.len() as f64 / durou,
                atrasos.get(atrasos.len() / 2).copied().unwrap_or_default(),
                atrasos.last().copied().unwrap_or_default(),
                n.iter().sum::<usize>() as f64 * 8.0 / 1e6 / durou,
                cpu / durou * 100.0,
                r.lados.0,
                r.lados.1,
            );
            println!(
                "{nome}: {} quadros em vídeo, {} em JPEG, {perdidas} de 10 rolagens sem quadro",
                r.video.len(),
                r.jpeg.len()
            );
            if let Some(e) = &r.erro {
                return Err(format!("mensagem estragada: {e}"));
            }
            exigir(r.comeco_certo == Some(true), "o primeiro quadro não serve")?;
            if video {
                exigir(r.jpeg.is_empty(), "pediu vídeo e veio JPEG")?;
            }
            exigir(!n.is_empty(), "nenhum quadro com a tela em movimento")?;
            exigir(perdidas == 0, "uma rolagem não apareceu")
        }

        async fn digitar(&self, arquivo: &Path) -> Result<(), String> {
            let ler = || std::fs::read_to_string(arquivo).map_err(|e| e.to_string());
            self.clicar().await?;
            self.mandar(json!([{ "tipo": "texto", "texto": DIGITADO }]))
                .await?;
            self.atalho("salvar").await?;
            exigir(
                ler()?.contains(DIGITADO),
                "o texto digitado não chegou ao arquivo",
            )?;
            println!("clique e digitação com acento: ok");
            Ok(())
        }

        /// Só troca o que o dono tinha copiado se der para devolver igual.
        async fn copiar_e_colar(&self, arquivo: &Path) -> Result<(), String> {
            // Lido direto: o que é do dono pode passar do limite da rota, e só volta para o PC.
            let pc = EsteComputador::default();
            let guardado = pc.copiado()?;
            exigir(
                janela::da_para_devolver(),
                "o que está copiado no PC não é só texto puro; nada foi trocado, e o copiar e colar não foi provado",
            )?;
            let copiou = self.trocar_o_copiado(arquivo).await;
            // Direto no PC: se o dono mexeu no mouse, a rota já recusa. O que ele copiou depois fica.
            let nosso = |t: &str| t == COLADO || t.contains(DIGITADO);
            let devolveu = match pc.copiado() {
                Ok(t) if !nosso(&t) => Ok(()),
                // Não havia texto: esvazia, em vez de deixar um texto vazio no lugar.
                _ if guardado.is_empty() => arboard::Clipboard::new()
                    .and_then(|mut c| c.clear())
                    .map_err(|e| e.to_string()),
                _ => pc.copiar(&guardado).and_then(|()| {
                    let voltou = pc.copiado()? == guardado;
                    exigir(voltou, "o texto devolvido ficou diferente")
                }),
            };
            copiou?;
            devolveu.map_err(|_| "não deu para devolver o texto que estava copiado".into())
        }

        async fn baixar(&self, grande: &[u8]) -> Result<(), String> {
            let uri = "/api/v1/celular/arquivos/baixar?arquivo=para-baixar.bin";
            let req = pedido(Method::GET, uri, Some(&self.token), None);
            let resp = self.porta.clone().oneshot(req).await.unwrap();
            let corpo = axum::body::to_bytes(resp.into_body(), 1 << 24)
                .await
                .map_err(|e| e.to_string())?;
            exigir(corpo[..] == *grande, "o arquivo baixado veio diferente")?;
            println!("baixar 5 MB: ok, igual byte a byte");
            Ok(())
        }

        async fn trocar_o_copiado(&self, arquivo: &Path) -> Result<(), String> {
            let ler = || std::fs::read_to_string(arquivo).map_err(|e| e.to_string());
            self.atalho("selecionar_tudo").await?;
            self.atalho("copiar").await?;
            exigir(
                self.copiado().await?.contains(DIGITADO),
                "o copiado não veio do PC",
            )?;
            self.copiar(COLADO).await?;
            self.atalho("colar").await?;
            self.atalho("salvar").await?;
            exigir(
                ler()?.trim_start_matches('\u{feff}').trim() == COLADO,
                "o texto do celular não foi colado",
            )?;
            println!("copiar do PC e colar no PC: ok");
            Ok(())
        }
    }

    fn guardar(recebido: &Mutex<Recebido>, visto: &AtomicU32, m: Mensagem) {
        let mut r = recebido.lock().unwrap();
        let agora = Instant::now();
        match m {
            Mensagem::Quadro { numero, quadro } => {
                let tamanho = quadro.pedacos.iter().map(|p| p.jpeg.len()).sum();
                r.lados = (quadro.largura.into(), quadro.altura.into());
                r.comeco_certo.get_or_insert_with(|| {
                    // O primeiro traz a tela inteira, e ela não pode ser uma cor só.
                    quadro
                        .pedacos
                        .iter()
                        .all(|p| p.jpeg.starts_with(&[0xFF, 0xD8]))
                        && tamanho > 20_000
                });
                r.jpeg.push((agora, tamanho));
                visto.store(numero, Ordering::Relaxed);
            }
            Mensagem::Video {
                numero,
                largura,
                altura,
                chave,
                h264,
            } => {
                r.lados = (largura.into(), altura.into());
                let sps = h264
                    .windows(4)
                    .take(64)
                    .any(|j| j[..3] == [0, 0, 1] && j[3] & 31 == 7);
                r.comeco_certo.get_or_insert(chave && sps);
                r.video.push((agora, h264.len()));
                visto.store(numero, Ordering::Relaxed);
            }
            Mensagem::Estado(v) => {
                if let Some(fim) = v["fim"].as_str() {
                    r.fim = Some(fim.into());
                }
            }
            _ => {}
        }
    }

    /// Um nome por corrida: a janela é achada pelo título.
    fn nome() -> String {
        format!("prova-f95-tela-{}", std::process::id())
    }

    fn exigir(certo: bool, senao: &str) -> Result<(), String> {
        certo.then_some(()).ok_or_else(|| senao.to_string())
    }

    async fn dormir(ms: u64) {
        tokio::time::sleep(Duration::from_millis(ms)).await;
    }

    fn segundos_de_cpu() -> f64 {
        let comando = format!(
            "(Get-Process -Id {}).CPU.ToString([cultureinfo]::InvariantCulture)",
            std::process::id()
        );
        let saida = Command::new("powershell")
            .args(["-NoProfile", "-Command", &comando])
            .output()
            .expect("powershell");
        String::from_utf8_lossy(&saida.stdout)
            .trim()
            .parse()
            .unwrap_or(f64::NAN)
    }

    /// O Bloco de Notas clássico, copiado para a pasta do teste: o da loja reabre as abas do dono,
    /// e o Windows só desvia para ele quem roda de `System32`.
    fn bloco_de_notas(pasta: &Path) -> Command {
        let sistema = Path::new(&std::env::var("SystemRoot").unwrap()).join("System32");
        let copia = pasta.join("notepad.exe");
        std::fs::copy(sistema.join("notepad.exe"), &copia).unwrap();
        for idioma in ["pt-BR", "en-US"] {
            let textos = sistema.join(idioma).join("notepad.exe.mui");
            if textos.exists() {
                std::fs::create_dir(pasta.join(idioma)).unwrap();
                std::fs::copy(textos, pasta.join(idioma).join("notepad.exe.mui")).unwrap();
            }
        }
        Command::new(copia)
    }

    /// Fecha o Bloco de Notas do teste mesmo quando algo falha no meio.
    struct Fechar(std::process::Child);
    impl Drop for Fechar {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "mexe na tela do PC de verdade"]
    async fn prova() {
        if std::env::var("ZYLOS_PROVA_TELA").as_deref() != Ok("1") {
            return println!("pulado: falta ZYLOS_PROVA_TELA=1");
        }
        let parado = janela::segundos_parado();
        assert!(
            parado >= 300,
            "o PC foi usado há {parado} s; espere 5 minutos parado"
        );
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .init();

        let pasta = tempfile::tempdir().unwrap();
        let arquivo = pasta.path().join(format!("{}.log", nome()));
        // Menos de 100 mil letras: a prova copia o arquivo inteiro, e a rota recusa mais que isso.
        let linhas: String = (1..=1200)
            .map(|i| format!("linha {i} do teste da tela, com texto para rolar e ler\r\n"))
            .collect();
        std::fs::write(&arquivo, format!("\u{feff}{linhas}")).unwrap();
        let grande: Vec<u8> = (0..5_000_000u32).map(|i| ((i * 31) >> 3) as u8).collect();
        std::fs::write(pasta.path().join("para-baixar.bin"), &grande).unwrap();

        let notas = Fechar(bloco_de_notas(pasta.path()).arg(&arquivo).spawn().unwrap());
        let mut janela = None;
        for _ in 0..50 {
            dormir(200).await;
            janela = janela::achar();
            if janela.is_some() {
                break;
            }
        }
        let janela = janela.expect("o Bloco de Notas não abriu");
        assert_eq!(
            janela::processo(janela),
            notas.0.id(),
            "abriu o Bloco de Notas com abas; nada foi capturado"
        );
        janela::arrumar(janela);
        dormir(1000).await;

        let r = roteadores().await;
        let (id, token, _) = parear(&r).await;
        let relay = "/api/v1/hermes/desktop/relay";
        let no_pc = |uri: String, corpo: Value| {
            chamar_pc(&r.principal, pedido(Method::POST, &uri, None, Some(corpo)))
        };
        no_pc(format!("{relay}/devices/{id}/confirmar"), json!({})).await;
        no_pc(
            format!("{relay}/devices/{id}/tela"),
            json!({ "permissao": "mexer" }),
        )
        .await;
        let (st, _) = no_pc(format!("{relay}/pasta"), json!({ "pasta": pasta.path() })).await;
        assert_eq!(st, StatusCode::OK, "escolher a pasta de teste");

        let mut celular = Celular {
            porta: r.celular.clone(),
            token,
            sessao: String::new(),
            janela,
        };
        let abrir = Some(json!({ "modo": "mexer", "minutos": 15 }));
        let (st, v) = celular
            .pedir(Method::POST, "/api/v1/celular/tela/abrir", abrir)
            .await;
        assert_eq!(st, StatusCode::OK, "{v}");
        celular.sessao = v["sessao"].as_str().unwrap().to_string();

        // Um passo que falha não impede os outros. O clique antes de cada um confere que o Bloco de
        // Notas está à vista e que ninguém mexeu no PC; se não, a prova acaba ali.
        let mut falhas = Vec::new();
        for passo in ["vídeo", "JPEG", "digitar", "copiar e colar", "baixar"] {
            if let Err(e) = celular.clicar().await {
                no_pc(format!("{relay}/tela/parar"), json!({})).await;
                panic!("parou antes de {passo}: {e}; falhas até ali: {falhas:?}");
            }
            let feito = match passo {
                "vídeo" => celular.medir(true).await,
                "JPEG" => celular.medir(false).await,
                "digitar" => celular.digitar(&arquivo).await,
                "copiar e colar" => celular.copiar_e_colar(&arquivo).await,
                _ => celular.baixar(&grande).await,
            };
            if let Err(e) = feito {
                println!("FALHOU {passo}: {e}");
                falhas.push(format!("{passo}: {e}"));
            }
        }
        let (recebido, mut tarefas) = celular.assistir(true).await.expect("stream final");
        dormir(1500).await;
        let t = Instant::now();
        no_pc(format!("{relay}/tela/parar"), json!({})).await;
        while recebido.lock().unwrap().fim.is_none() && t.elapsed() < Duration::from_secs(5) {
            dormir(5).await;
        }
        let fim = recebido.lock().unwrap().fim.clone();
        println!("Parar no PC: {fim:?} em {} ms", t.elapsed().as_millis());
        tarefas.abort_all();
        let depois = celular.agir(json!([])).await;

        assert!(falhas.is_empty(), "a prova falhou: {falhas:?}");
        assert_eq!(fim.as_deref(), Some("parada no PC"));
        assert!(depois.unwrap_err().contains("410"), "a sessão seguiu viva");
        println!("PROVA F95 COMPLETA");
    }
}
