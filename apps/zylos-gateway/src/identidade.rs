//! Quem faz o pedido (fase F16, tarefa 16.2).
//!
//! O middleware [`crate::api_auth::exigir_auth`] põe uma [`Identidade`] em todo pedido
//! `/api/v1/*` que não é público: a do token, quando há `ZYLOS_AUTH_SECRET`, ou a do modo
//! local (tenant `local`, dono `local:dono`, papel `dono_tenant`) quando não há. As rotas de
//! dados recebem a identidade pelo extrator: sem ela o pedido nem chega no handler (401).
//!
//! A regra de visibilidade fica aqui, num lugar só:
//! - ler: só o que é do mesmo tenant;
//! - alterar (cancelar, decidir, apagar): mesmo tenant e (papel amplo ou o próprio dono).
//!
//! Recurso de outro tenant responde 404, não 403, para não contar que ele existe.

use axum::{
    async_trait,
    extract::{FromRequestParts, Request},
    http::{request::Parts, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use zylos_agente::{DONO_LOCAL, TENANT_LOCAL};
use zylos_auth::Claims;

/// Papel dentro do tenant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Papel {
    DonoTenant,
    Admin,
    /// Executa e aprova.
    Operador,
    /// Só aprova.
    Aprovador,
    /// Só lê.
    Leitor,
}

impl Papel {
    /// Lê um papel do token. Aceita os nomes em português e os antigos em inglês.
    pub fn do_texto(s: &str) -> Option<Papel> {
        Some(match s.trim().to_ascii_lowercase().as_str() {
            "dono_tenant" | "owner" | "tenant_owner" => Papel::DonoTenant,
            "admin" => Papel::Admin,
            "operador" | "operator" => Papel::Operador,
            "aprovador" | "approver" => Papel::Aprovador,
            "leitor" | "viewer" | "reader" => Papel::Leitor,
            _ => return None,
        })
    }

    /// Nome canônico (o mesmo do serde), aceito de volta por [`Papel::do_texto`].
    pub fn texto(self) -> &'static str {
        match self {
            Papel::DonoTenant => "dono_tenant",
            Papel::Admin => "admin",
            Papel::Operador => "operador",
            Papel::Aprovador => "aprovador",
            Papel::Leitor => "leitor",
        }
    }
}

/// Quem faz o pedido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Identidade {
    pub tenant: String,
    pub dono: String,
    pub papeis: Vec<Papel>,
}

impl Identidade {
    /// O modo local sem login: a pessoa sentada na máquina é dona de tudo.
    pub fn local() -> Self {
        Identidade {
            tenant: TENANT_LOCAL.into(),
            dono: DONO_LOCAL.into(),
            papeis: vec![Papel::DonoTenant],
        }
    }

    /// A identidade de um token válido. O dono é `tenant:sub`: o mesmo `sub` em outro
    /// tenant é outra pessoa. Papel desconhecido é ignorado; sem nenhum, vira leitor.
    pub fn do_token(c: &Claims) -> Self {
        let mut papeis: Vec<Papel> = c.roles.iter().filter_map(|r| Papel::do_texto(r)).collect();
        papeis.sort();
        papeis.dedup();
        if papeis.is_empty() {
            papeis.push(Papel::Leitor);
        }
        Identidade {
            tenant: c.tenant_id.clone(),
            dono: format!("{}:{}", c.tenant_id, c.sub),
            papeis,
        }
    }

    pub fn tem(&self, p: Papel) -> bool {
        self.papeis.contains(&p)
    }

    /// Dono do tenant ou admin: mexe em qualquer recurso do tenant.
    pub fn papel_amplo(&self) -> bool {
        self.tem(Papel::DonoTenant) || self.tem(Papel::Admin)
    }

    /// Pode ler um recurso deste tenant.
    pub fn pode_ver(&self, tenant: &str) -> bool {
        self.tenant == tenant
    }

    /// Pode alterar um recurso deste tenant e deste dono.
    pub fn pode_alterar(&self, tenant: &str, dono: &str) -> bool {
        self.pode_ver(tenant) && (self.papel_amplo() || self.dono == dono)
    }

    /// Pode decidir aprovações (leitor não pode).
    pub fn pode_aprovar(&self) -> bool {
        self.papel_amplo() || self.tem(Papel::Operador) || self.tem(Papel::Aprovador)
    }

    /// Pode começar execuções (leitor e aprovador não podem).
    pub fn pode_executar(&self) -> bool {
        self.papel_amplo() || self.tem(Papel::Operador)
    }

    /// Cuida da instalação (provedores, chaves, varredura da rede): dono ou admin do tenant
    /// da instalação, que é o local ou o de `ZYLOS_TENANT_INSTALACAO` (com login, o tenant
    /// de quem é dono da máquina). Os outros tenants usam o que ele configurou.
    pub fn administra_a_instalacao(&self) -> bool {
        self.papel_amplo()
            && (self.tenant == TENANT_LOCAL || Some(&self.tenant) == tenant_da_instalacao())
    }
}

#[async_trait]
impl<S: Send + Sync> FromRequestParts<S> for Identidade {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<Identidade>()
            .cloned()
            .ok_or_else(|| {
                (
                    StatusCode::UNAUTHORIZED,
                    Json(serde_json::json!({ "error": "pedido sem identidade" })),
                )
                    .into_response()
            })
    }
}

/// O tenant é o da instalação (o local, ou o de `ZYLOS_TENANT_INSTALACAO`)? Só ele usa o que
/// é da máquina: navegador com os logins do dono, tela, celular, servidores MCP.
pub fn eh_tenant_da_instalacao(tenant: &str) -> bool {
    tenant == TENANT_LOCAL || Some(&tenant.to_string()) == tenant_da_instalacao()
}

/// O tenant que, com login, administra a instalação (`ZYLOS_TENANT_INSTALACAO`), lido uma vez.
fn tenant_da_instalacao() -> Option<&'static String> {
    static T: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        std::env::var("ZYLOS_TENANT_INSTALACAO")
            .ok()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
    })
    .as_ref()
}

/// Quem administra a instalação (ver [`Identidade::administra_a_instalacao`]). Serve de
/// extrator nas rotas que mexem na máquina inteira (segurança, Sentinel, Hermes, provedores,
/// servidores MCP, dispositivos pareados, integrações): sem identidade é 401; com identidade de
/// outro papel ou de outro tenant, 403.
#[derive(Debug, Clone)]
pub struct IdentidadeAdmin(pub Identidade);

#[async_trait]
impl<S: Send + Sync> FromRequestParts<S> for IdentidadeAdmin {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, st: &S) -> Result<Self, Self::Rejection> {
        let quem = Identidade::from_request_parts(parts, st).await?;
        if quem.administra_a_instalacao() {
            Ok(IdentidadeAdmin(quem))
        } else {
            Err((
                StatusCode::FORBIDDEN,
                Json(serde_json::json!({
                    "error": "só quem administra a instalação (dono ou admin do tenant local)"
                })),
            )
                .into_response())
        }
    }
}

/// Subpasta, dentro de cada raiz por área, onde ficam os tenants que não são o local.
pub const PASTA_TENANTS: &str = ".tenants";

/// A pasta de um tenant dentro de `raiz`: o local usa a própria raiz; os outros,
/// `<raiz>/.tenants/<pasta_do_tenant>`.
pub fn raiz_do_tenant(raiz: &std::path::Path, tenant: &str) -> std::path::PathBuf {
    if tenant == zylos_agente::TENANT_LOCAL {
        raiz.to_path_buf()
    } else {
        raiz.join(PASTA_TENANTS).join(pasta_do_tenant(tenant))
    }
}

/// Nome de pasta seguro para um tenant: letras, dígitos, `-` e `_` ficam como estão; qualquer
/// outra coisa (inclusive `.` e `/`) vira hexadecimal, para que dois tenants nunca caiam na
/// mesma pasta nem saiam da raiz.
pub fn pasta_do_tenant(tenant: &str) -> String {
    let simples = !tenant.is_empty()
        && tenant.len() <= 64
        && tenant
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if simples {
        tenant.to_string()
    } else {
        let hex: String = tenant.bytes().map(|b| format!("{b:02x}")).collect();
        format!("x.{hex}")
    }
}

/// Garante as colunas `tenant` e `dono` numa tabela SQLite. Linhas antigas ficam no tenant
/// e no dono do modo local, que é de quem elas eram antes do F16.
pub fn colunas_de_tenant(conn: &rusqlite::Connection, tabela: &str) -> rusqlite::Result<()> {
    for (coluna, padrao) in [("tenant", TENANT_LOCAL), ("dono", DONO_LOCAL)] {
        let existe = conn
            .prepare(&format!(
                "SELECT 1 FROM pragma_table_info('{tabela}') WHERE name = '{coluna}'"
            ))?
            .exists([])?;
        if !existe {
            // Dois processos (ou duas lojas no mesmo arquivo) podem migrar ao mesmo tempo:
            // quem perde a corrida acha a coluna já criada, e isso é sucesso.
            match conn.execute(
                &format!(
                    "ALTER TABLE {tabela} ADD COLUMN {coluna} TEXT NOT NULL DEFAULT '{padrao}'"
                ),
                [],
            ) {
                Ok(_) => {}
                Err(e) if e.to_string().contains("duplicate column name") => {}
                Err(e) => return Err(e),
            }
        }
    }
    conn.execute(
        &format!("CREATE INDEX IF NOT EXISTS {tabela}_tenant ON {tabela}(tenant)"),
        [],
    )?;
    Ok(())
}

// peça solta: os testes e exemplos montam pedaços do roteador com ela
/// Middleware que põe a identidade do modo local quando nenhuma veio. Serve para montar só
/// um pedaço do roteador (testes, ferramentas embutidas) sem o [`crate::api_auth::exigir_auth`].
pub async fn modo_local(mut req: Request, next: Next) -> Response {
    if req.extensions().get::<Identidade>().is_none() {
        req.extensions_mut().insert(Identidade::local());
    }
    next.run(req).await
}

/// Middleware (`route_layer`) para roteadores de outros crates, que não conhecem a
/// [`Identidade`]: só quem administra a instalação passa (401 sem identidade, 403 para os
/// outros). Usado no `/events` e no `/ws` do `zylos-live-comm`, cujo barramento é da instalação
/// inteira (aprovações, estados dos bots, alertas) e não tem tenant.
pub async fn so_admin_da_instalacao(
    IdentidadeAdmin(_): IdentidadeAdmin,
    req: Request,
    next: Next,
) -> Response {
    next.run(req).await
}

/// Como [`so_admin_da_instalacao`], mas só para pedidos que mudam algo: ler segue aberto a
/// quem tem identidade (catálogos), executar ou gravar pede quem administra a instalação.
pub async fn admin_da_instalacao_para_mudar(req: Request, next: Next) -> Response {
    let (mut parts, body) = req.into_parts();
    let ler = matches!(
        parts.method,
        axum::http::Method::GET | axum::http::Method::HEAD
    );
    let quem = if ler {
        Identidade::from_request_parts(&mut parts, &())
            .await
            .map(|_| ())
    } else {
        IdentidadeAdmin::from_request_parts(&mut parts, &())
            .await
            .map(|_| ())
    };
    match quem {
        Ok(()) => next.run(Request::from_parts(parts, body)).await,
        Err(r) => r,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claims(tenant: &str, sub: &str, roles: &[&str]) -> Claims {
        Claims::new(
            sub.into(),
            tenant.into(),
            roles.iter().map(|r| r.to_string()).collect(),
            60,
        )
    }

    #[test]
    fn raiz_do_tenant_separa_os_tenants_do_local() {
        let r = std::path::Path::new("/r");
        assert_eq!(raiz_do_tenant(r, zylos_agente::TENANT_LOCAL), r);
        assert_eq!(raiz_do_tenant(r, "acme"), r.join(".tenants").join("acme"));
        assert_eq!(
            raiz_do_tenant(r, "a/b"),
            r.join(".tenants").join("x.612f62")
        );
    }

    #[test]
    fn migrar_ao_mesmo_tempo_nao_falha() {
        let d = tempfile::tempdir().unwrap();
        let arq = d.path().join("x.db");
        rusqlite::Connection::open(&arq)
            .unwrap()
            .execute("CREATE TABLE t (id TEXT)", [])
            .unwrap();
        let fios: Vec<_> = (0..8)
            .map(|_| {
                let arq = arq.clone();
                std::thread::spawn(move || {
                    let c = rusqlite::Connection::open(&arq).unwrap();
                    c.busy_timeout(std::time::Duration::from_secs(5)).unwrap();
                    colunas_de_tenant(&c, "t")
                })
            })
            .collect();
        for f in fios {
            f.join().unwrap().unwrap();
        }
    }

    #[test]
    fn o_token_vira_identidade_com_dono_por_tenant() {
        let i = Identidade::do_token(&claims("acme", "ana", &["viewer", "operator", "x"]));
        assert_eq!(i.tenant, "acme");
        assert_eq!(i.dono, "acme:ana");
        assert_eq!(i.papeis, vec![Papel::Operador, Papel::Leitor]);
        let sem_papel = Identidade::do_token(&claims("acme", "bia", &[]));
        assert_eq!(sem_papel.papeis, vec![Papel::Leitor]);
        assert!(!sem_papel.pode_executar());
    }

    #[tokio::test]
    async fn rota_da_instalacao_so_para_quem_a_administra() {
        use axum::body::Body;
        use tower::ServiceExt;
        async fn h(IdentidadeAdmin(q): IdentidadeAdmin) -> String {
            q.dono
        }
        let base = axum::Router::new().route("/x", axum::routing::get(h));
        let chamar = |i: Option<Identidade>| {
            let app = base.clone();
            async move {
                let mut req = axum::http::Request::get("/x").body(Body::empty()).unwrap();
                if let Some(i) = i {
                    req.extensions_mut().insert(i);
                }
                app.oneshot(req).await.unwrap().status()
            }
        };
        assert_eq!(chamar(None).await, StatusCode::UNAUTHORIZED);
        assert_eq!(chamar(Some(Identidade::local())).await, StatusCode::OK);
        let admin_acme = Identidade::do_token(&claims("acme", "chefe", &["admin"]));
        assert_eq!(chamar(Some(admin_acme)).await, StatusCode::FORBIDDEN);
        let operador_local = Identidade::do_token(&claims(TENANT_LOCAL, "op", &["operador"]));
        assert_eq!(chamar(Some(operador_local)).await, StatusCode::FORBIDDEN);
        let admin_local = Identidade::do_token(&claims(TENANT_LOCAL, "chefe", &["admin"]));
        assert_eq!(chamar(Some(admin_local)).await, StatusCode::OK);
    }

    #[test]
    fn ver_e_alterar_seguem_tenant_e_dono() {
        let ana = Identidade::do_token(&claims("acme", "ana", &["operador"]));
        let admin = Identidade::do_token(&claims("acme", "chefe", &["admin"]));
        let fora = Identidade::do_token(&claims("outra", "ana", &["admin"]));

        assert!(ana.pode_ver("acme"));
        assert!(ana.pode_alterar("acme", "acme:ana"));
        assert!(!ana.pode_alterar("acme", "acme:bia"));
        assert!(admin.pode_alterar("acme", "acme:bia"));
        assert!(!fora.pode_ver("acme"));
        assert!(!fora.pode_alterar("acme", "acme:ana"));

        let local = Identidade::local();
        assert!(local.administra_a_instalacao());
        assert!(!admin.administra_a_instalacao());
        assert!(local.pode_alterar(TENANT_LOCAL, DONO_LOCAL));
        assert!(!local.pode_ver("acme"));
    }
}
