//! Perfis de login do rastreador (F25.1a): sites que pedem login são rastreados com um perfil
//! de navegador em que o login já foi feito, ou com cookies importados.
//!
//! - `POST /api/v1/crawl/perfis` `{nome, url, acoes, verificar}`: abre `url` num perfil de
//!   navegador próprio, faz as ações (digitar usuário e senha, clicar em entrar) e confere que
//!   `verificar` (um seletor que só aparece logado) apareceu. Um `texto` de `digitar` pode citar
//!   o cofre do tenant com `{{cofre:NOME}}`, então a senha não passa pelo pedido.
//!   `{nome, cookies}` (sem `url`) só guarda cookies exportados de outro navegador.
//! - `GET /api/v1/crawl/perfis`: os perfis do tenant (nome, quando, quantos cookies; nunca os
//!   valores).
//! - `DELETE /api/v1/crawl/perfis/:nome`: fecha o navegador do perfil e apaga a pasta.
//!
//! Depois, `POST /api/v1/crawl` com `"sessao": {"perfil": "nome"}`. As páginas abrem no perfil
//! (quando o login foi pelo navegador) e os cookies dele vão também nas buscas sem navegador.
//! Os perfis ficam no `zylos-browser-persistent`: metadados e cookies em
//! `<rastreios>/perfis.db`, pastas do Chrome em `<rastreios>/perfis/`, um perfil por
//! `(tenant, nome)`.

use std::path::PathBuf;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::OnceCell;
use zylos_browser_persistent::{
    BrowserManagerConfig, BrowserSession, BrowserSessionManager, StoredCookie,
};
use zylos_ferramentas::navegador::Sessoes;
use zylos_ferramentas::roteiro::{ler_cookies, AcaoPagina, CookieSimples};

use crate::execucoes_api::{problema_simples, ExecucoesState};
use crate::identidade::{pasta_do_tenant, Identidade};

/// Marca do perfil cujo login foi feito no navegador (a pasta do Chrome tem a sessão).
const TAG_NAVEGADOR: &str = "navegador";

/// Os perfis de login de uma pasta de rastreamentos.
pub struct Perfis {
    dir: PathBuf,
    gerente: OnceCell<(BrowserSessionManager, sqlx::SqlitePool)>,
    /// O mesmo navegador do rastreador: um Chrome por pasta de perfil.
    pub nav: Arc<Sessoes>,
}

/// Nome de perfil: minúsculas, dígitos, `-` e `_`, até 40.
pub fn nome_valido(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 40
        && n.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
        && n.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

fn agente(tenant: &str, nome: &str) -> String {
    format!("{}--{nome}", pasta_do_tenant(tenant))
}

impl Perfis {
    pub fn novo(dir: PathBuf, nav: Arc<Sessoes>) -> Self {
        Perfis {
            dir,
            gerente: OnceCell::new(),
            nav,
        }
    }

    async fn gerente(&self) -> Result<&(BrowserSessionManager, sqlx::SqlitePool), String> {
        self.gerente
            .get_or_try_init(|| async {
                std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
                let op = sqlx::sqlite::SqliteConnectOptions::new()
                    .filename(self.dir.join("perfis.db"))
                    .create_if_missing(true)
                    .foreign_keys(true);
                let pool = sqlx::SqlitePool::connect_with(op)
                    .await
                    .map_err(|e| format!("perfis: {e}"))?;
                let g = BrowserSessionManager::new(
                    pool.clone(),
                    BrowserManagerConfig {
                        profiles_base_dir: self.dir.join("perfis"),
                        max_sessions_per_agent: 1,
                        session_ttl_secs: 0,
                        ..Default::default()
                    },
                )
                .await
                .map_err(|e| format!("perfis: {e}"))?;
                Ok((g, pool))
            })
            .await
    }

    /// O perfil `(tenant, nome)`, se existe.
    pub async fn sessao(&self, tenant: &str, nome: &str) -> Result<Option<BrowserSession>, String> {
        let (g, _) = self.gerente().await?;
        Ok(g.list_sessions(&agente(tenant, nome))
            .await
            .map_err(|e| e.to_string())?
            .into_iter()
            .next())
    }

    /// Cria o perfil (ou devolve o que já existe).
    async fn criar(
        &self,
        tenant: &str,
        nome: &str,
        navegador: bool,
    ) -> Result<BrowserSession, String> {
        let (g, _) = self.gerente().await?;
        let tags: Vec<String> = if navegador {
            vec![TAG_NAVEGADOR.into()]
        } else {
            Vec::new()
        };
        g.get_or_create_session(&agente(tenant, nome), &tags)
            .await
            .map_err(|e| e.to_string())
    }

    async fn guardar_cookies(
        &self,
        s: &BrowserSession,
        cs: &[CookieSimples],
    ) -> Result<(), String> {
        let (g, _) = self.gerente().await?;
        let guardados: Vec<StoredCookie> = cs
            .iter()
            .map(|c| StoredCookie {
                name: c.nome.clone(),
                value: c.valor.clone(),
                domain: c.dominio.clone().unwrap_or_default(),
                path: c.caminho.clone(),
                expires: None,
                secure: false,
                http_only: false,
                same_site: "lax".into(),
            })
            .collect();
        g.store_cookies(&s.session_id, &guardados)
            .await
            .map_err(|e| e.to_string())
    }

    /// Cookies e pasta do perfil para o rastreador (pasta só se o login foi no navegador).
    pub async fn pronta(
        &self,
        tenant: &str,
        nome: &str,
    ) -> Result<(Option<PathBuf>, Vec<CookieSimples>), String> {
        let s = self.sessao(tenant, nome).await?.ok_or_else(|| {
            format!("perfil {nome} não existe; faça o login em POST /api/v1/crawl/perfis")
        })?;
        let (g, _) = self.gerente().await?;
        let cookies = g
            .get_cookies(&s.session_id)
            .await
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|c| CookieSimples {
                nome: c.name,
                valor: c.value,
                dominio: Some(c.domain).filter(|d| !d.is_empty()),
                caminho: c.path,
            })
            .collect();
        let pasta = s
            .tags
            .iter()
            .any(|t| t == TAG_NAVEGADOR)
            .then(|| s.profile_dir.clone());
        Ok((pasta, cookies))
    }

    async fn listar(&self, tenant: &str) -> Result<Vec<Value>, String> {
        let (g, pool) = self.gerente().await?;
        let prefixo = format!("{}--", pasta_do_tenant(tenant));
        let agentes: Vec<(String,)> =
            sqlx::query_as("SELECT DISTINCT agent_id FROM browser_sessions ORDER BY agent_id")
                .fetch_all(pool)
                .await
                .map_err(|e| e.to_string())?;
        let mut v = Vec::new();
        for (a,) in agentes {
            let Some(nome) = a.strip_prefix(&prefixo) else {
                continue;
            };
            for s in g.list_sessions(&a).await.map_err(|e| e.to_string())? {
                let n = g
                    .get_cookies(&s.session_id)
                    .await
                    .map(|c| c.len())
                    .unwrap_or(0);
                v.push(json!({
                    "nome": nome,
                    "criado_em": s.created_at,
                    "usado_em": s.last_used_at,
                    "navegador": s.tags.iter().any(|t| t == TAG_NAVEGADOR),
                    "cookies": n,
                }));
            }
        }
        Ok(v)
    }

    async fn apagar(&self, tenant: &str, nome: &str) -> Result<bool, String> {
        let Some(s) = self.sessao(tenant, nome).await? else {
            return Ok(false);
        };
        self.nav.fechar_perfil(&s.profile_dir).await;
        let (g, _) = self.gerente().await?;
        g.destroy_session(&s.session_id)
            .await
            .map_err(|e| e.to_string())?;
        Ok(true)
    }
}

/// Troca `{{cofre:NOME}}` pelo valor do cofre do tenant.
pub fn com_cofre(
    texto: &str,
    cofre: &std::collections::BTreeMap<String, String>,
) -> Result<String, String> {
    let mut saida = String::new();
    let mut resto = texto;
    while let Some(i) = resto.find("{{cofre:") {
        saida.push_str(&resto[..i]);
        let depois = &resto[i + 8..];
        let Some(f) = depois.find("}}") else {
            saida.push_str(&resto[i..]);
            resto = "";
            break;
        };
        let nome = &depois[..f];
        let v = cofre
            .get(nome)
            .ok_or_else(|| format!("o cofre do tenant não tem {nome}"))?;
        saida.push_str(v);
        resto = &depois[f + 2..];
    }
    saida.push_str(resto);
    Ok(saida)
}

/// Troca cada valor do cofre (com pelo menos 4 caracteres) por `"***"` no texto. Os mais
/// longos vão primeiro, para um valor curto não deixar pedaço de um longo à mostra.
pub fn sem_segredos(texto: &str, valores: &[&str]) -> String {
    let mut filtrados: Vec<&str> = valores.iter().copied().filter(|v| v.len() >= 4).collect();
    filtrados.sort_unstable();
    filtrados.dedup();
    filtrados.sort_by_key(|v| std::cmp::Reverse(v.len()));
    let mut saida = texto.to_string();
    for v in filtrados {
        saida = saida.replace(v, "***");
    }
    saida
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/crawl/perfis", get(get_perfis).post(post_perfil))
        .route("/crawl/perfis/:nome", delete(delete_perfil))
}

fn erro(status: StatusCode, tipo: &str, titulo: &str, m: String) -> Response {
    problema_simples(status, tipo, titulo, m)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PedidoPerfil {
    nome: String,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    acoes: Vec<AcaoPagina>,
    #[serde(default)]
    verificar: Option<String>,
    /// Cookies a guardar (lista JSON ou `a=1; b=2`), em vez do login pelo navegador.
    #[serde(default)]
    cookies: Option<Value>,
}

async fn post_perfil(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    corpo: Json<Value>,
) -> Response {
    if !quem.pode_executar() {
        return erro(
            StatusCode::FORBIDDEN,
            "sem-permissao",
            "Sem permissão",
            "seu papel não permite criar perfis de login".into(),
        );
    }
    let p: PedidoPerfil = match serde_json::from_value(corpo.0) {
        Ok(p) => p,
        Err(e) => {
            return erro(
                StatusCode::UNPROCESSABLE_ENTITY,
                "pedido-invalido",
                "Pedido de perfil inválido",
                e.to_string(),
            )
        }
    };
    if !nome_valido(&p.nome) {
        return erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "pedido-invalido",
            "Nome de perfil inválido",
            "use minúsculas, dígitos, - e _ (até 40)".into(),
        );
    }
    let perfis = st.areas.rastreios.perfis.clone();
    let invalido = |m: String| {
        erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "pedido-invalido",
            "Pedido de perfil inválido",
            m,
        )
    };
    match (&p.url, &p.cookies) {
        (None, Some(c)) => {
            let texto = match c {
                Value::String(s) => s.clone(),
                outro => outro.to_string(),
            };
            let cookies = match ler_cookies(&texto) {
                Ok(c) if !c.is_empty() => c,
                Ok(_) => return invalido("nenhum cookie".into()),
                Err(e) => return invalido(e),
            };
            let r = async {
                let s = perfis.criar(&quem.tenant, &p.nome, false).await?;
                perfis.guardar_cookies(&s, &cookies).await?;
                Ok::<_, String>(cookies.len())
            }
            .await;
            match r {
                Ok(n) => (
                    StatusCode::CREATED,
                    Json(json!({"nome": p.nome, "navegador": false, "cookies": n})),
                )
                    .into_response(),
                Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, "perfil", "Perfil", e),
            }
        }
        (Some(url), None) => {
            let cofre = match st.seguranca.cofres.valores(&quem.tenant) {
                Ok(v) => v,
                Err(e) => return erro(StatusCode::INTERNAL_SERVER_ERROR, "cofre", "Cofre", e),
            };
            let mut acoes = p.acoes.clone();
            for a in acoes.iter_mut() {
                if let AcaoPagina::Digitar { texto, .. } = a {
                    match com_cofre(texto, &cofre) {
                        Ok(t) => *texto = t,
                        Err(e) => return invalido(e),
                    }
                }
            }
            let s = match perfis.criar(&quem.tenant, &p.nome, true).await {
                Ok(s) => s,
                Err(e) => return erro(StatusCode::INTERNAL_SERVER_ERROR, "perfil", "Perfil", e),
            };
            match perfis
                .nav
                .entrar(&s.profile_dir, url, &acoes, p.verificar.as_deref())
                .await
            {
                Ok((final_, cookies)) => {
                    if let Err(e) = perfis.guardar_cookies(&s, &cookies).await {
                        return erro(StatusCode::INTERNAL_SERVER_ERROR, "perfil", "Perfil", e);
                    }
                    (
                        StatusCode::CREATED,
                        Json(json!({"nome": p.nome, "navegador": true, "url_final": final_, "cookies": cookies.len()})),
                    )
                        .into_response()
                }
                Err(e) => {
                    // O erro pode citar o que foi digitado: os valores do cofre saem mascarados.
                    let segredos: Vec<&str> = cofre.values().map(String::as_str).collect();
                    let segura = sem_segredos(&e.to_string(), &segredos);
                    // Login que não confirmou não deixa perfil pela metade.
                    let _ = perfis.apagar(&quem.tenant, &p.nome).await;
                    erro(
                        StatusCode::UNPROCESSABLE_ENTITY,
                        "login-falhou",
                        "O login não deu certo",
                        segura,
                    )
                }
            }
        }
        _ => invalido("mande url (login pelo navegador) ou cookies, um dos dois".into()),
    }
}

async fn get_perfis(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    match st.areas.rastreios.perfis.listar(&quem.tenant).await {
        Ok(v) => Json(json!({"perfis": v})).into_response(),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, "perfil", "Perfis", e),
    }
}

async fn delete_perfil(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
) -> Response {
    if !quem.pode_executar() {
        return erro(
            StatusCode::FORBIDDEN,
            "sem-permissao",
            "Sem permissão",
            "seu papel não permite apagar perfis".into(),
        );
    }
    if !nome_valido(&nome) {
        return StatusCode::NOT_FOUND.into_response();
    }
    match st.areas.rastreios.perfis.apagar(&quem.tenant, &nome).await {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => erro(
            StatusCode::NOT_FOUND,
            "perfil-inexistente",
            "Perfil não encontrado",
            format!("não há perfil {nome}"),
        ),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, "perfil", "Perfil", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nomes_e_cofre() {
        assert!(nome_valido("loja-x_1"));
        assert!(!nome_valido("Loja"));
        assert!(!nome_valido("../x"));
        assert!(!nome_valido(""));
        let mut c = std::collections::BTreeMap::new();
        c.insert("SENHA_LOJA".to_string(), "s3nha".to_string());
        assert_eq!(com_cofre("{{cofre:SENHA_LOJA}}", &c).unwrap(), "s3nha");
        assert_eq!(com_cofre("ana", &c).unwrap(), "ana");
        assert!(com_cofre("{{cofre:OUTRA}}", &c)
            .unwrap_err()
            .contains("OUTRA"));
    }

    #[test]
    fn mascara_segredos() {
        assert_eq!(
            sem_segredos("senha abc e xy", &["abc", "xy"]),
            "senha abc e xy"
        );
        assert_eq!(sem_segredos("borda abcd ok", &["abcd"]), "borda *** ok");
        assert_eq!(
            sem_segredos(
                "erro ao usar s3nha com token_longo_123",
                &["s3nha", "token_longo_123"]
            ),
            "erro ao usar *** com ***"
        );
        assert_eq!(
            sem_segredos("texto abcdef fim", &["abcd", "abcdef"]),
            "texto *** fim"
        );
    }
}
