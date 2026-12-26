//! 32.12: o celular fora de casa aprova uma execução do PC sem porta aberta e sem servidor que
//! guarde conteúdo. O gateway, o TLS e o núcleo do app são os de verdade; a ponte é uma local,
//! e nos testes o túnel não tem ligação direta: tudo passa por ela.

use std::net::SocketAddr;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{header, Method, Request, StatusCode};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::RwLock;
use tokio_util::sync::CancellationToken;
use tower::ServiceExt;

use zylos_agent_shield::{AgentShield, ShieldConfig};
use zylos_browser_takeover::TakeoverStore;
use zylos_celular_nucleo::pareamento::{self, Convite, Fora, Vinculo};
use zylos_celular_nucleo::ErroNucleo;
use zylos_celular_tunel::{Chave, Destino, Ouvinte, Saida};
use zylos_gateway::celular::{fora, porta, tls::IdentidadeTls};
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

const PRAZO: Duration = Duration::from_secs(90);

/// Pedido ao PC pela porta principal, vindo da própria máquina.
async fn no_pc(
    r: &zylos_gateway::Roteadores,
    metodo: Method,
    uri: &str,
    corpo: Option<Value>,
) -> Value {
    let mut req = Request::builder()
        .method(metodo)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(corpo.map_or_else(Body::empty, |c| Body::from(c.to_string())))
        .unwrap();
    req.extensions_mut()
        .insert(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 50000))));
    let resp = r.principal.clone().oneshot(req).await.unwrap();
    let st = resp.status();
    let b = axum::body::to_bytes(resp.into_body(), 1 << 20)
        .await
        .unwrap();
    let v = serde_json::from_slice(&b).unwrap_or(Value::Null);
    assert!(st.is_success(), "{uri}: {st} {v}");
    v
}

/// Pareia em casa, pelo núcleo do app, e o PC confirma com o papel de aprovador.
async fn parear(
    r: &zylos_gateway::Roteadores,
    casa: SocketAddr,
    impressao: &str,
    nome: &str,
) -> Vinculo {
    let relay = "/api/v1/hermes/desktop/relay";
    let v = no_pc(r, Method::POST, &format!("{relay}/pair-code"), None).await;
    let convite = Convite {
        codigo: v["code"].as_str().unwrap().to_string(),
        enderecos: vec![casa],
        impressao: impressao.to_string(),
        nome_pc: "PC".into(),
    };
    let (vinculo, _) = pareamento::parear(&convite, nome).await.unwrap();
    let aparelho = format!("{relay}/devices/{}", vinculo.aparelho);
    no_pc(r, Method::POST, &format!("{aparelho}/confirmar"), None).await;
    let papel = json!({"papel": "aprovador"});
    no_pc(r, Method::POST, &format!("{aparelho}/papel"), Some(papel)).await;
    vinculo
}

/// O que o app faz em casa: registra uma chave nova do túnel e guarda o destino.
async fn registrar(v: &Vinculo) -> Fora {
    let chave = Chave::nova();
    let destino = pareamento::registrar_fora(v, &chave.id()).await.unwrap();
    let fora = Fora {
        chave: chave.para_hex(),
        destino,
    };
    v.definir_fora(Some(fora.clone())).await;
    fora
}

/// `POST` por uma saída do túnel; devolve o estado e o corpo.
async fn postar(
    saida: &Saida,
    impressao: &str,
    uri: &str,
    token: Option<&str>,
    corpo: Value,
) -> (StatusCode, Value) {
    let cliente = zylos_celular_nucleo::tls::cliente(impressao, Duration::from_secs(12)).unwrap();
    let mut p = cliente
        .post(format!("https://{}{uri}", saida.endereco()))
        .json(&corpo);
    if let Some(t) = token {
        p = p.bearer_auth(t);
    }
    let resp = p.send().await.unwrap();
    let st = StatusCode::from_u16(resp.status().as_u16()).unwrap();
    (st, resp.json().await.unwrap_or(Value::Null))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn celular_fora_de_casa_aprova_so_pela_ponte() {
    tokio::time::timeout(PRAZO, cena()).await.unwrap();
}

async fn cena() {
    let r = roteadores().await;
    let pasta = std::env::temp_dir().join(format!("zylos-celular-fora-{}", std::process::id()));
    let id = IdentidadeTls::carregar_ou_criar(&pasta, "PC").unwrap();
    let (tls, impressao) = (id.config_servidor().unwrap(), id.impressao);

    // A porta de casa, que vai cair no meio do teste.
    let ouvinte = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let casa = ouvinte.local_addr().unwrap();
    let em_casa = CancellationToken::new();
    tokio::spawn(porta::servir(
        ouvinte,
        tls.clone(),
        r.celular.clone(),
        em_casa.clone(),
    ));

    // O túnel do PC, só pela ponte local.
    let (ponte, _guarda) = zylos_celular_tunel::teste::ponte().await;
    let chave_pc = fora::chave_do_pc(&pasta).unwrap();
    let tunel = Ouvinte::abrir(&chave_pc, std::slice::from_ref(&ponte))
        .await
        .unwrap();
    let destino = Destino {
        id: tunel.id(),
        pontes: vec![ponte],
    };
    let parar = CancellationToken::new();
    tokio::spawn(fora::servir(
        tunel,
        tls,
        r.celular.clone(),
        r.relay.store.clone(),
        parar.clone(),
    ));

    let meu = parear(&r, casa, &impressao, "Pixel 8").await;
    let outro = parear(&r, casa, &impressao, "Tablet").await;

    // Com a chave geral desligada, o PC não oferece nem registra.
    assert_eq!(pareamento::situacao(&meu).await.unwrap().fora, None);
    let recusado = pareamento::registrar_fora(&meu, &Chave::nova().id()).await;
    assert!(matches!(recusado, Err(ErroNucleo::Recusado(_))));

    *r.relay.fora.write().unwrap() = Some(destino.clone());
    let oferta = pareamento::situacao(&meu).await.unwrap().fora.unwrap();
    assert_eq!((&oferta.destino, oferta.registrada), (&destino, false));
    let meu_fora = registrar(&meu).await;
    assert!(
        pareamento::situacao(&meu)
            .await
            .unwrap()
            .fora
            .unwrap()
            .registrada
    );
    registrar(&outro).await;

    let v = no_pc(
        &r,
        Method::POST,
        "/api/v1/approvals",
        Some(
            json!({"bot_id": "bot-fora", "tool_name": "shell", "action_category": "deploy",
                    "summary": "teste fora de casa"}),
        ),
    )
    .await;
    let aprovacao = v["id"].as_str().unwrap().to_string();

    // Saiu de casa: a porta não responde mais.
    em_casa.cancel();
    while TcpStream::connect(casa).await.is_ok() {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let (cliente, base) = meu.alcancar().await.unwrap();
    assert!(meu.pelo_tunel());
    let resp = cliente
        .post(format!("{base}/api/v1/aprovacoes/{aprovacao}/decidir"))
        .bearer_auth(&meu.token)
        .json(&json!({"decisao": "aprovar"}))
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status().as_u16(),
        200,
        "{}",
        resp.text().await.unwrap()
    );
    let v = no_pc(
        &r,
        Method::GET,
        &format!("/api/v1/aprovacoes/{aprovacao}"),
        None,
    )
    .await;
    assert_eq!(v["status"], "approved", "{v}");

    // O túnel deste aparelho não serve para mais nada.
    let chave = Chave::de_hex(&meu_fora.chave).unwrap();
    let saida = Saida::abrir(chave, destino.clone()).await.unwrap();
    let eu_fora = "/api/v1/celular/eu/fora";
    let nova = json!({"chave": Chave::nova().id()});
    let (st, v) = postar(&saida, &impressao, eu_fora, Some(&meu.token), nova.clone()).await;
    assert_eq!((st, &v["error"]), (StatusCode::FORBIDDEN, &json!("rede")));
    let (st, v) = postar(&saida, &impressao, eu_fora, Some(&outro.token), nova).await;
    assert_eq!(
        (st, &v["erro"]),
        (StatusCode::FORBIDDEN, &json!("aparelho"))
    );
    let v = no_pc(
        &r,
        Method::POST,
        "/api/v1/hermes/desktop/relay/pair-code",
        None,
    )
    .await;
    let convite = json!({"codigo": v["code"], "nome": "Intruso", "plataforma": "android"});
    let (st, v) = postar(&saida, &impressao, "/api/v1/celular/parear", None, convite).await;
    assert_eq!((st, &v["erro"]), (StatusCode::FORBIDDEN, &json!("rede")));

    // Chave que ninguém registrou: o PC fecha sem nem começar o TLS.
    let estranho = Saida::abrir(Chave::nova(), destino).await.unwrap();
    let mut tcp = TcpStream::connect(estranho.endereco()).await.unwrap();
    tcp.write_all(b"oi").await.unwrap();
    assert_eq!(tcp.read(&mut [0u8; 8]).await.unwrap_or(0), 0);

    // Revogado no PC: o túnel já aberto para de servir.
    no_pc_revogar(&r, &meu.aparelho).await;
    assert!(meu.alcancar().await.is_err());
    assert!(outro.alcancar().await.is_ok(), "o outro aparelho segue");
    parar.cancel();
    let _ = std::fs::remove_dir_all(&pasta);
}

async fn no_pc_revogar(r: &zylos_gateway::Roteadores, aparelho: &str) {
    no_pc(
        r,
        Method::DELETE,
        "/api/v1/hermes/desktop/relay/tokens/revoke",
        Some(json!({"device_id": aparelho})),
    )
    .await;
}
