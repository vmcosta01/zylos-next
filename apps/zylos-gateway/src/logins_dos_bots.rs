//! Logins dos bots no navegador (F32.14): a pessoa entra num site, com a própria mão, na janela
//! de um bot, e só aquele bot usa o login, só naquele site.
//!
//! - `GET /api/v1/navegador/logins`: os logins, nunca o que há neles.
//! - `POST /api/v1/navegador/logins` `{bot, site}`: abre a janela (cria o login na primeira vez).
//! - `DELETE /api/v1/navegador/logins/:id`: apaga o login.
//!
//! Só para quem administra a instalação, porque a janela abre no computador do zylos. A porta da
//! extensão tem lista fechada de rotas, e estas não estão nela.

use std::path::PathBuf;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use zylos_ferramentas::navegador::logins::Logins;
use zylos_ferramentas::ErroFerramenta;

use crate::execucoes_api::problema_simples;
use crate::identidade::IdentidadeAdmin;

#[derive(Clone)]
pub struct Estado {
    pub logins: Logins,
    pub pasta_bots: PathBuf,
}

pub fn rotas(st: Estado) -> Router {
    Router::new()
        .route("/navegador/logins", get(get_logins).post(post_login))
        .route("/navegador/logins/:id", delete(delete_login))
        .with_state(st)
}

#[derive(Serialize)]
struct Item {
    id: String,
    bot: String,
    site: String,
    criado_em: String,
    janela_aberta: bool,
}

async fn lista(logins: &Logins, tenant: &str) -> Response {
    let mut itens = Vec::new();
    for l in logins.listar(tenant) {
        itens.push(Item {
            janela_aberta: logins.janela_aberta(&l).await,
            id: l.id,
            bot: l.bot,
            site: l.site,
            criado_em: l.criado_em,
        });
    }
    Json(itens).into_response()
}

fn recusa(e: ErroFerramenta) -> Response {
    let (status, detalhe) = match e {
        ErroFerramenta::ArgumentosInvalidos(m) => (StatusCode::UNPROCESSABLE_ENTITY, m),
        e => (StatusCode::CONFLICT, e.to_string()),
    };
    problema_simples(status, "login-do-bot", "Login do bot", detalhe)
}

async fn get_logins(IdentidadeAdmin(quem): IdentidadeAdmin, State(st): State<Estado>) -> Response {
    lista(&st.logins, &quem.tenant).await
}

#[derive(Deserialize)]
struct Pedido {
    bot: String,
    site: String,
}

async fn post_login(
    IdentidadeAdmin(quem): IdentidadeAdmin,
    State(st): State<Estado>,
    Json(p): Json<Pedido>,
) -> Response {
    if !zylos_pensar::bots::nome_valido(&p.bot) || !st.pasta_bots.join(&p.bot).is_dir() {
        let detalhe = format!("não existe um bot chamado {:?}", p.bot);
        return problema_simples(
            StatusCode::NOT_FOUND,
            "bot-inexistente",
            "Bot não existe",
            detalhe,
        );
    }
    let login = match st.logins.criar(&quem.tenant, &p.bot, &p.site) {
        Ok(l) => l,
        Err(e) => return recusa(e),
    };
    match st.logins.abrir_janela(&login).await {
        Ok(()) => lista(&st.logins, &quem.tenant).await,
        Err(e) => recusa(e),
    }
}

async fn delete_login(
    IdentidadeAdmin(quem): IdentidadeAdmin,
    State(st): State<Estado>,
    Path(id): Path<String>,
) -> Response {
    let Some(login) = st.logins.achar(&quem.tenant, &id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match st.logins.apagar(&login).await {
        Ok(()) => lista(&st.logins, &quem.tenant).await,
        Err(e) => recusa(e),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::identidade::{Identidade, Papel};
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    async fn pedir(app: &Router, quem: &Identidade, req: (&str, &str, &str)) -> (u16, String) {
        let (metodo, rota, corpo) = req;
        let req = Request::builder()
            .method(metodo)
            .uri(rota)
            .header("content-type", "application/json")
            .extension(quem.clone())
            .body(Body::from(corpo.to_string()))
            .unwrap();
        let r = app.clone().oneshot(req).await.unwrap();
        let status = r.status().as_u16();
        let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
        (status, String::from_utf8_lossy(&b).into_owned())
    }

    /// Com um executável que não existe: nada abre no computador que roda o teste.
    #[tokio::test]
    async fn so_o_administrador_ve_cria_e_apaga() {
        let pasta = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(pasta.path().join("bots/vendas")).unwrap();
        let logins = Logins::novo(pasta.path().join("logins"), Some("nao-existe".into()));
        let app = rotas(Estado {
            logins: logins.clone(),
            pasta_bots: pasta.path().join("bots"),
        });
        let dono = Identidade::local();
        let mut leitor = dono.clone();
        leitor.papeis = vec![Papel::Leitor];
        let raiz = "/navegador/logins";
        let novo = |bot: &str, site: &str| format!(r#"{{"bot":"{bot}","site":"{site}"}}"#);

        assert_eq!(pedir(&app, &leitor, ("GET", raiz, "")).await.0, 403);
        let bom = novo("vendas", "exemplo.com");
        assert_eq!(pedir(&app, &leitor, ("POST", raiz, &bom)).await.0, 403);
        let sem_bot = novo("outro", "exemplo.com");
        assert_eq!(pedir(&app, &dono, ("POST", raiz, &sem_bot)).await.0, 404);
        let banco = novo("vendas", "itau.com.br");
        assert_eq!(pedir(&app, &dono, ("POST", raiz, &banco)).await.0, 422);
        assert_eq!(
            pedir(&app, &dono, ("GET", raiz, "")).await,
            (200, "[]".into())
        );

        // O Chrome não abriu: a pessoa sabe por quê e pode tentar de novo pela lista.
        let (status, texto) = pedir(&app, &dono, ("POST", raiz, &bom)).await;
        assert_eq!(status, 409, "{texto}");
        let (_, texto) = pedir(&app, &dono, ("GET", raiz, "")).await;
        assert!(texto.contains(r#""site":"exemplo.com""#), "{texto}");
        assert!(texto.contains(r#""janela_aberta":false"#), "{texto}");

        let id = logins.listar("local")[0].id.clone();
        let rota = format!("{raiz}/{id}");
        assert_eq!(pedir(&app, &leitor, ("DELETE", &rota, "")).await.0, 403);
        let mut vizinho = dono.clone();
        vizinho.tenant = "outra".into();
        assert_ne!(pedir(&app, &vizinho, ("DELETE", &rota, "")).await.0, 200);
        assert_eq!(pedir(&app, &dono, ("DELETE", &rota, "")).await.0, 200);
        assert_eq!(pedir(&app, &dono, ("DELETE", &rota, "")).await.0, 404);
    }
}
