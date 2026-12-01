//! F16 (auditoria): o `/events` e o `/ws` do `zylos-live-comm` levam o barramento da instalação
//! inteira (aprovações, estados dos bots, alertas), que não tem tenant. Só quem administra a
//! instalação assina; o catálogo de skills pede identidade para ler e a instalação para avaliar.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::response::Response;
use axum::Router;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower::ServiceExt;
use zylos_gateway::identidade::{Identidade, Papel};
use zylos_live_comm::skills_api::SkillsApiState;
use zylos_live_comm::EventBus;

fn app() -> Router {
    async fn quem(mut req: Request<Body>, next: axum::middleware::Next) -> Response {
        let id = {
            let h = |n: &str| {
                req.headers()
                    .get(n)
                    .and_then(|v| v.to_str().ok())
                    .map(str::to_string)
            };
            h("x-tenant").map(|tenant| Identidade {
                dono: format!("{tenant}:pessoa"),
                papeis: vec![Papel::do_texto(&h("x-papel").unwrap_or_default()).unwrap()],
                tenant,
            })
        };
        if let Some(id) = id {
            req.extensions_mut().insert(id);
        }
        next.run(req).await
    }
    let skills = SkillsApiState {
        registry: Arc::new(RwLock::new(zylos_skills::SkillRegistry::empty(Path::new(
            ".",
        )))),
        validator: Arc::new(zylos_skills::SkillValidator::default_schema().unwrap()),
        eval_flywheel: Arc::new(RwLock::new(zylos_skills::EvalFlywheel::empty())),
    };
    Router::new()
        .nest(
            "/api/v1",
            zylos_gateway::rotas_do_barramento(EventBus::new(16, None), skills),
        )
        .layer(axum::middleware::from_fn(quem))
}

async fn status(metodo: &str, uri: &str, quem: Option<(&str, &str)>) -> StatusCode {
    let mut r = Request::builder().method(metodo).uri(uri);
    if let Some((tenant, papel)) = quem {
        r = r.header("x-tenant", tenant).header("x-papel", papel);
    }
    let corpo = if metodo == "POST" {
        r = r.header("content-type", "application/json");
        Body::from("{}")
    } else {
        Body::empty()
    };
    app()
        .oneshot(r.body(corpo).unwrap())
        .await
        .unwrap()
        .status()
}

#[tokio::test]
async fn eventos_e_skills_da_instalacao() {
    // Sem identidade: 401 em tudo.
    for (m, u) in [
        ("GET", "/api/v1/events"),
        ("GET", "/api/v1/ws"),
        ("GET", "/api/v1/skills"),
        ("POST", "/api/v1/eval/run"),
    ] {
        assert_eq!(
            status(m, u, None).await,
            StatusCode::UNAUTHORIZED,
            "{m} {u}"
        );
    }
    // Admin de outro tenant não assina o barramento nem roda avaliação, mas lê o catálogo.
    let acme = Some(("acme", "admin"));
    assert_eq!(
        status("GET", "/api/v1/events", acme).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        status("GET", "/api/v1/ws", acme).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        status("POST", "/api/v1/eval/run", acme).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(status("GET", "/api/v1/skills", acme).await, StatusCode::OK);
    // Leitor do tenant local também não assina (não administra a instalação).
    let leitor = Some(("local", "leitor"));
    assert_eq!(
        status("GET", "/api/v1/events", leitor).await,
        StatusCode::FORBIDDEN
    );
    // Quem administra a instalação assina o SSE.
    let dono = Some(("local", "dono_tenant"));
    assert_eq!(status("GET", "/api/v1/events", dono).await, StatusCode::OK);
    // Rota que não existe segue 404 (a trava fica só nas rotas).
    assert_eq!(
        status("GET", "/api/v1/nao-existe", acme).await,
        StatusCode::NOT_FOUND
    );
}
