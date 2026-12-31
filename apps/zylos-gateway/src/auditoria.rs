//! Auditoria de acesso (fase F16, tarefa 16.8), ligando o `zylos-audit-log`.
//!
//! O middleware [`auditar`] fica por dentro do [`crate::api_auth::exigir_auth`] (já vê a
//! [`Identidade`]) e registra, com tenant e dono, o resultado de cada pedido que muda acesso:
//! tokens pessoais, decisões de aprovação, revogação de regras, cofre e cotas. O login se
//! registra no próprio handler (ainda não há identidade). Só a ação, o caminho e o status:
//! nunca o corpo nem um segredo.
//!
//! `GET /api/v1/auditoria`: dono ou admin do tenant veem o tenant; quem administra a instalação
//! vê todos com `?todos=1`. Banco: `ZYLOS_AUDITORIA_DB`, senão `~/.zylos/auditoria.db`.

use std::path::PathBuf;
use std::sync::Arc;

use axum::{
    extract::{Query, Request, State},
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;
use tokio::sync::OnceCell;
use zylos_audit_log::{AcessoStore, NovoAcesso};

/// Quanto tempo entre dois logs de falha ao abrir o banco da auditoria.
const LOG_FALHA_MS: u128 = 60_000;

use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;

/// O banco da auditoria, aberto (e criado) só no primeiro registro ou leitura.
pub struct Auditoria {
    arquivo: PathBuf,
    loja: OnceCell<AcessoStore>,
    ultimo_log_falha: std::sync::Mutex<Option<std::time::Instant>>,
}

impl std::fmt::Debug for Auditoria {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Auditoria")
            .field("arquivo", &self.arquivo)
            .finish()
    }
}

impl Auditoria {
    pub fn novo(arquivo: impl Into<PathBuf>) -> Self {
        Auditoria {
            arquivo: arquivo.into(),
            loja: OnceCell::new(),
            ultimo_log_falha: std::sync::Mutex::new(None),
        }
    }

    pub fn do_ambiente() -> Self {
        let arquivo = std::env::var("ZYLOS_AUDITORIA_DB")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                zylos_pensar::casa_zylos(&crate::bots_api::ambiente).join("auditoria.db")
            });
        Self::novo(arquivo)
    }

    async fn loja(&self) -> Option<&AcessoStore> {
        if let Some(l) = self.loja.get() {
            return Some(l);
        }
        match self
            .loja
            .get_or_try_init(|| async {
                if let Some(p) = self.arquivo.parent() {
                    std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
                }
                let opcoes = sqlx::sqlite::SqliteConnectOptions::new()
                    .filename(&self.arquivo)
                    .create_if_missing(true);
                let pool = sqlx::SqlitePool::connect_with(opcoes)
                    .await
                    .map_err(|e| e.to_string())?;
                let l = AcessoStore::new(pool);
                l.migrar().await.map_err(|e| e.to_string())?;
                Ok::<_, String>(l)
            })
            .await
        {
            Ok(l) => Some(l),
            Err(e) => {
                self.log_falha(&e);
                None
            }
        }
    }

    /// Loga a falha de abertura no máximo uma vez por minuto.
    fn log_falha(&self, e: &str) {
        let agora = std::time::Instant::now();
        let mut ultimo = self
            .ultimo_log_falha
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        if ultimo.is_none_or(|u| agora.duration_since(u).as_millis() >= LOG_FALHA_MS) {
            *ultimo = Some(agora);
            tracing::error!(erro = %e, arquivo = %self.arquivo.display(), "auditoria de acesso indisponível");
        }
    }

    /// Para testes: (ação, alvo) dos registros do tenant, mais novos primeiro.
    #[cfg(test)]
    pub(crate) async fn registros(&self, tenant: &str) -> Vec<(String, String)> {
        match self.loja().await {
            Some(l) => l
                .listar(Some(tenant), None, 100)
                .await
                .unwrap_or_default()
                .into_iter()
                .map(|r| (r.acao, r.alvo))
                .collect(),
            None => Vec::new(),
        }
    }

    /// Grava um registro. Falha vira só um log: a auditoria não derruba o pedido.
    pub async fn registrar(&self, tenant: &str, ator: &str, acao: &str, alvo: &str, status: u16) {
        tracing::info!(tenant, ator, acao, alvo, status, "auditoria de acesso");
        if let Some(l) = self.loja().await {
            if let Err(e) = l
                .registrar(NovoAcesso {
                    tenant: tenant.into(),
                    ator: ator.into(),
                    acao: acao.into(),
                    alvo: alvo.into(),
                    status,
                })
                .await
            {
                tracing::error!(erro = %e, "registro de auditoria perdido");
            }
        }
    }
}

/// O nome da ação auditada para um pedido, se ele muda acesso.
pub fn acao(metodo: &Method, caminho: &str) -> Option<&'static str> {
    let c = caminho.strip_prefix("/api/v1")?;
    let partes: Vec<&str> = c.trim_matches('/').split('/').collect();
    Some(match (metodo.as_str(), partes.as_slice()) {
        ("POST", ["tokens"]) => "token.criar",
        ("DELETE", ["tokens", _]) => "token.revogar",
        ("POST", ["aprovacoes", _, "decidir"]) => "aprovacao.decidir",
        ("POST", ["aprovacoes", "grupos", _, "decidir"]) => "aprovacao.decidir_grupo",
        ("POST", ["approvals", "resolve"]) | ("POST", ["approval", "resolve"]) => {
            "aprovacao.decidir"
        }
        ("POST", ["execucoes", _, "decidir"]) => "aprovacao.decidir",
        ("POST", ["aprovacoes", "regras", _, "revogar"]) => "regra.revogar",
        ("POST", ["approvals", "rules", "revoke"]) => "regra.revogar",
        ("PUT", ["cofre", _]) => "cofre.guardar",
        ("DELETE", ["cofre", _]) => "cofre.apagar",
        // F85.1: quem liberou processo sigiloso e quem mandou repetir a senha recusada.
        ("POST", ["pje", "tentar-de-novo"]) => "pje.tentar_de_novo",
        ("PUT", ["pje", "liberacoes", _]) => "pje.liberar_sigiloso",
        ("DELETE", ["pje", "liberacoes", _]) => "pje.revogar_sigiloso",
        ("PUT", ["cotas", _]) => "cota.definir",
        // 90.5: ligar ou desligar o que nasce desligado.
        ("PUT", ["recursos", _]) => "recurso.mudar",
        // F29: pareamento de celulares.
        ("POST", ["hermes", "desktop", "relay", "pair-code"]) => "celular.codigo",
        ("POST", ["hermes", "desktop", "relay", "pair"]) | ("POST", ["celular", "parear"]) => {
            "celular.parear"
        }
        ("POST", ["hermes", "desktop", "relay", "devices", _, "confirmar"]) => "celular.confirmar",
        ("POST", ["hermes", "desktop", "relay", "devices", _, "recusar"]) => "celular.recusar",
        ("DELETE", ["hermes", "desktop", "relay", "tokens", "revoke"]) => "celular.revogar",
        ("DELETE", ["celular", "eu"]) => "celular.desparear",
        ("POST", ["aprovacoes", _, "link"]) => "aprovacao.criar_link",
        ("POST", ["aprovacoes", "link", _]) => "aprovacao.decidir_link",
        _ => return None,
    })
}

/// Middleware: registra o resultado dos pedidos de [`acao`].
pub async fn auditar(State(a): State<Arc<Auditoria>>, req: Request, next: Next) -> Response {
    let Some(nome) = acao(req.method(), req.uri().path()) else {
        return next.run(req).await;
    };
    let caminho = req.uri().path().to_string();
    // O link assinado não registra o token (ele é a autorização).
    let mut caminho = match caminho.strip_prefix("/api/v1/aprovacoes/link/") {
        Some(_) => "/api/v1/aprovacoes/link/…".to_string(),
        None => caminho,
    };
    // F29: pedido feito pelo celular leva o aparelho junto (autoria = quem pareou).
    if let Some(a) = req.extensions().get::<crate::relay_api::AparelhoAtivo>() {
        caminho = format!("{caminho} [aparelho {}]", a.id);
    }
    let quem = req.extensions().get::<Identidade>().cloned();
    let resp = next.run(req).await;
    // Rota pública (o link assinado): quem decidiu vem na resposta.
    let quem = quem.or_else(|| resp.extensions().get::<Identidade>().cloned());
    let (tenant, ator) = quem
        .map(|q| (q.tenant, q.dono))
        .unwrap_or_else(|| ("?".into(), "?".into()));
    a.registrar(&tenant, &ator, nome, &caminho, resp.status().as_u16())
        .await;
    resp
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new().route("/auditoria", get(get_auditoria))
}

#[derive(Deserialize)]
struct Filtro {
    #[serde(default)]
    todos: Option<String>,
    #[serde(default)]
    acao: Option<String>,
    #[serde(default)]
    limite: Option<i64>,
}

async fn get_auditoria(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Query(f): Query<Filtro>,
) -> Response {
    if !quem.papel_amplo() {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({"error": "só o dono ou um admin do tenant vê a auditoria"})),
        )
            .into_response();
    }
    let todos = matches!(f.todos.as_deref(), Some("1" | "true"));
    if todos && !quem.administra_a_instalacao() {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({"error": "todos os tenants: só quem administra a instalação"})),
        )
            .into_response();
    }
    let Some(l) = st.seguranca.auditoria.loja().await else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"error": "auditoria indisponível"})),
        )
            .into_response();
    };
    let tenant = (!todos).then_some(quem.tenant.as_str());
    match l
        .listar(tenant, f.acao.as_deref(), f.limite.unwrap_or(100))
        .await
    {
        Ok(v) => Json(json!({ "registros": v })).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_pedidos_que_mudam_acesso() {
        let p = Method::POST;
        assert_eq!(acao(&p, "/api/v1/tokens"), Some("token.criar"));
        assert_eq!(
            acao(&Method::DELETE, "/api/v1/tokens/ab"),
            Some("token.revogar")
        );
        assert_eq!(
            acao(&p, "/api/v1/aprovacoes/x/decidir"),
            Some("aprovacao.decidir")
        );
        assert_eq!(
            acao(&p, "/api/v1/aprovacoes/grupos/h/decidir"),
            Some("aprovacao.decidir_grupo")
        );
        assert_eq!(
            acao(&p, "/api/v1/aprovacoes/regras/r/revogar"),
            Some("regra.revogar")
        );
        assert_eq!(acao(&Method::PUT, "/api/v1/cofre/K"), Some("cofre.guardar"));
        assert_eq!(
            acao(&Method::PUT, "/api/v1/cotas/acme"),
            Some("cota.definir")
        );
        assert_eq!(
            acao(&Method::PUT, "/api/v1/recursos/x"),
            Some("recurso.mudar")
        );
        assert_eq!(acao(&Method::GET, "/api/v1/tokens"), None);
        assert_eq!(acao(&p, "/api/v1/bots/x/executar"), None);
        assert_eq!(acao(&p, "/tokens"), None);
    }
}
