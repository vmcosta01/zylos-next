//! Logins dos bots no navegador (F32.14): a pessoa entra num site, com a própria mão, na janela
//! de um bot, e só aquele bot usa o login, só naquele site.
//!
//! - `GET /api/v1/navegador/logins`: os logins, nunca o que há neles.
//! - `POST /api/v1/navegador/logins` `{bot, site}`: abre a janela (cria o login na primeira vez).
//! - `DELETE /api/v1/navegador/logins/:id`: apaga o login.
//! - `POST /api/v1/navegador/logins/copia` `{bot, site}`: em vez da janela, espera a cópia do
//!   login que a pessoa já tem no navegador dela.
//! - `GET` e `POST /api/v1/extensao/logins`: a extensão vê o que foi pedido e manda a cópia.
//!
//! Só para quem administra a instalação, porque a janela abre no computador do zylos. A porta da
//! extensão tem lista fechada de rotas: ela entrega uma cópia pedida no aplicativo, mas não pede.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use zylos_extensao_nucleo::cookies::Cookie;
use zylos_ferramentas::navegador::logins::{Login, Logins};
use zylos_ferramentas::ErroFerramenta;

use crate::execucoes_api::problema_simples;
use crate::extensao::estado::{ExtensaoState, Ligacao};
use crate::identidade::IdentidadeAdmin;

/// Quanto tempo a extensão tem para entregar uma cópia pedida no aplicativo.
const PRAZO_DA_COPIA: Duration = Duration::from_secs(10 * 60);

#[derive(Clone)]
pub struct Estado {
    pub logins: Logins,
    pub pasta_bots: PathBuf,
    pub extensao: ExtensaoState,
    /// As cópias que esperam a extensão: o id do login e até quando.
    pub copias: Arc<Mutex<HashMap<String, Instant>>>,
}

impl Estado {
    /// As cópias que ainda valem.
    fn copias(&self) -> MutexGuard<'_, HashMap<String, Instant>> {
        let mut copias = self.copias.lock().unwrap_or_else(PoisonError::into_inner);
        copias.retain(|_, ate| *ate > Instant::now());
        copias
    }
}

pub fn rotas(st: Estado) -> Router {
    Router::new()
        .route("/navegador/logins", get(get_logins).post(post_login))
        .route("/navegador/logins/copia", post(post_pedir_copia))
        .route("/navegador/logins/:id", delete(delete_login))
        .route("/extensao/logins", get(get_copias).post(post_copia))
        .with_state(st)
}

#[derive(Serialize)]
struct Item {
    id: String,
    bot: String,
    site: String,
    criado_em: String,
    janela_aberta: bool,
    esperando_copia: bool,
}

async fn lista(st: &Estado, tenant: &str) -> Response {
    let esperam = st.copias().clone();
    let mut itens = Vec::new();
    for l in st.logins.listar(tenant) {
        itens.push(Item {
            janela_aberta: st.logins.janela_aberta(&l).await,
            esperando_copia: esperam.contains_key(&l.id),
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
    lista(&st, &quem.tenant).await
}

#[derive(Deserialize)]
struct Pedido {
    bot: String,
    site: String,
}

/// O login pedido, novo ou já existente, ou a resposta que diz por que não.
fn criar(st: &Estado, tenant: &str, p: &Pedido) -> Result<Login, Box<Response>> {
    if !zylos_pensar::bots::nome_valido(&p.bot) || !st.pasta_bots.join(&p.bot).is_dir() {
        let detalhe = format!("não existe um bot chamado {:?}", p.bot);
        return Err(Box::new(problema_simples(
            StatusCode::NOT_FOUND,
            "bot-inexistente",
            "Bot não existe",
            detalhe,
        )));
    }
    st.logins
        .criar(tenant, &p.bot, &p.site)
        .map_err(|e| Box::new(recusa(e)))
}

async fn post_login(
    IdentidadeAdmin(quem): IdentidadeAdmin,
    State(st): State<Estado>,
    Json(p): Json<Pedido>,
) -> Response {
    let login = match criar(&st, &quem.tenant, &p) {
        Ok(l) => l,
        Err(recusado) => return *recusado,
    };
    // A pessoa escolheu entrar com a própria mão: uma cópia atrasada não passa por cima.
    st.copias().remove(&login.id);
    match st.logins.abrir_janela(&login).await {
        Ok(()) => lista(&st, &quem.tenant).await,
        Err(e) => recusa(e),
    }
}

async fn post_pedir_copia(
    IdentidadeAdmin(quem): IdentidadeAdmin,
    State(st): State<Estado>,
    Json(p): Json<Pedido>,
) -> Response {
    if !matches!(st.extensao.atual().ligacao, Ligacao::Aceita { .. }) {
        let detalhe = "ligue antes a extensão do zylos, em Preferências, Extensão do navegador";
        return recusa(ErroFerramenta::falhou(detalhe));
    }
    match criar(&st, &quem.tenant, &p) {
        Ok(login) => {
            st.copias()
                .insert(login.id, Instant::now() + PRAZO_DA_COPIA);
            lista(&st, &quem.tenant).await
        }
        Err(recusado) => *recusado,
    }
}

#[derive(Serialize)]
struct Copia {
    id: String,
    bot: String,
    site: String,
}

async fn get_copias(IdentidadeAdmin(quem): IdentidadeAdmin, State(st): State<Estado>) -> Response {
    let esperam = st.copias().clone();
    let copias: Vec<Copia> = st
        .logins
        .listar(&quem.tenant)
        .into_iter()
        .filter(|l| esperam.contains_key(&l.id))
        .map(|l| Copia {
            id: l.id,
            bot: l.bot,
            site: l.site,
        })
        .collect();
    Json(serde_json::json!({ "copias": copias })).into_response()
}

#[derive(Deserialize)]
struct Entrega {
    id: String,
    cookies: Vec<Cookie>,
}

async fn post_copia(
    IdentidadeAdmin(quem): IdentidadeAdmin,
    State(st): State<Estado>,
    Json(p): Json<Entrega>,
) -> Response {
    let login = st.logins.achar(&quem.tenant, &p.id);
    // Sai da espera já: o mesmo pedido não serve a duas entregas.
    let pedida = login.and_then(|l| st.copias().remove(&l.id).map(|ate| (l, ate)));
    let Some((login, ate)) = pedida else {
        return recusa(ErroFerramenta::falhou(
            "esta cópia não foi pedida no zylos, ou o prazo passou; peça de novo no aplicativo",
        ));
    };
    match st.logins.receber(&login, p.cookies).await {
        Ok(()) => {
            tracing::info!(site = %login.site, bot = %login.bot, "login copiado pela extensão");
            StatusCode::NO_CONTENT.into_response()
        }
        Err(e) => {
            st.copias().insert(login.id, ate);
            recusa(e)
        }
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
    // O mesmo bot e site teriam o mesmo id: a espera não passa para um login criado depois.
    st.copias().remove(&login.id);
    match st.logins.apagar(&login).await {
        Ok(()) => lista(&st, &quem.tenant).await,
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
            extensao: ExtensaoState::carregar(pasta.path().join("extensao")),
            copias: Default::default(),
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
    /// Com um executável que não existe, a cópia chega até o navegador e para ali.
    #[tokio::test]
    async fn a_extensao_so_entrega_a_copia_pedida_no_aplicativo() {
        let pasta = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(pasta.path().join("bots/vendas")).unwrap();
        let st = Estado {
            logins: Logins::novo(pasta.path().join("logins"), Some("nao-existe".into())),
            pasta_bots: pasta.path().join("bots"),
            extensao: ExtensaoState::carregar(pasta.path().join("extensao")),
            copias: Default::default(),
        };
        let app = rotas(st.clone());
        let dono = Identidade::local();
        let mut leitor = dono.clone();
        leitor.papeis = vec![Papel::Leitor];
        let mut vizinho = dono.clone();
        vizinho.tenant = "outra".into();
        let (pedir_copia, entregar) = ("/navegador/logins/copia", "/extensao/logins");
        let pedido = r#"{"bot":"vendas","site":"exemplo.com"}"#;

        // Sem a extensão ligada, nada fica esperando.
        let (status, texto) = pedir(&app, &dono, ("POST", pedir_copia, pedido)).await;
        assert_eq!(status, 409, "{texto}");
        assert!(st.logins.listar("local").is_empty());
        st.extensao.aceitar(dono.clone()).unwrap();

        // O login existe, mas ninguém pediu a cópia dele.
        let id = st
            .logins
            .criar("local", "vendas", "exemplo.com")
            .unwrap()
            .id;
        let entrega = |dominio: &str| {
            format!(
                r#"{{"id":"{id}","cookies":[{{"name":"s","value":"valor-falso","domain":"{dominio}","path":"/","hostOnly":true,"secure":true,"httpOnly":true,"sameSite":"lax"}}]}}"#
            )
        };
        let boa = entrega("exemplo.com");
        assert_eq!(pedir(&app, &dono, ("POST", entregar, &boa)).await.0, 409);
        assert!(!pedir(&app, &dono, ("GET", entregar, ""))
            .await
            .1
            .contains(&id));

        let (status, texto) = pedir(&app, &dono, ("POST", pedir_copia, pedido)).await;
        assert_eq!(status, 200, "{texto}");
        assert!(texto.contains(r#""esperando_copia":true"#), "{texto}");
        for quem in [&leitor, &vizinho] {
            assert_eq!(pedir(&app, quem, ("POST", entregar, &boa)).await.0, 403);
        }
        assert!(pedir(&app, &dono, ("GET", entregar, ""))
            .await
            .1
            .contains(&id));

        // Cookie de outro site não entra, e o erro não mostra o valor de nenhum.
        let (status, texto) = pedir(&app, &dono, ("POST", entregar, &entrega("outro.com"))).await;
        assert_eq!(status, 422, "{texto}");
        let (status, texto) = pedir(&app, &dono, ("POST", entregar, &boa)).await;
        assert_eq!(status, 409);
        assert!(!texto.contains("valor-falso"), "{texto}");
        // Falhou, então dá para tentar de novo, até o prazo.
        assert!(st.copias().contains_key(&id));
        st.copias.lock().unwrap().insert(id.clone(), Instant::now());
        assert_eq!(pedir(&app, &dono, ("POST", entregar, &boa)).await.0, 409);
        assert!(st.copias().is_empty());
    }
}
