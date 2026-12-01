//! Vínculo de uma conta de canal a uma pessoa do zylos (fase F15, tarefa 15.8).
//!
//! Quem fala com o zylos pelo Telegram (ou por um webhook de canal) só começa tarefas e
//! decide aprovações depois de vincular aquela conta a um `dono` (F16):
//!
//! 1. no cockpit ou na CLI, a pessoa pede um código: `POST /api/v1/canais/vinculos/codigo`
//!    (8 letras, vale 10 minutos e uma vez só);
//! 2. no canal, manda `/vincular CÓDIGO`;
//! 3. a partir daí a conta age como ela: tenant, dono e os papéis que ela tinha ao pedir o
//!    código (aprovar exige `pode_aprovar`, começar tarefa exige `pode_executar`).
//!
//! `GET /api/v1/canais/vinculos` lista os vínculos da pessoa (dono ou admin do tenant veem os
//! do tenant); `DELETE /api/v1/canais/vinculos/:canal/:usuario` desfaz. Só o SHA-256 do
//! código fica no banco (`ZYLOS_VINCULOS_DB`, senão `~/.zylos/vinculos.db`).

use std::path::PathBuf;
use std::sync::Mutex;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::execucoes_api::ExecucoesState;
use crate::identidade::{Identidade, Papel};
use crate::tokens_pessoais::nome_do_papel;

/// Quanto o código vale, em segundos.
const VALIDADE: i64 = 600;
/// Códigos ainda válidos por pessoa.
const MAX_CODIGOS: i64 = 5;
/// Sem letras que se confundem (0/O, 1/I/L).
const ALFABETO: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
const TAMANHO: usize = 8;

/// Uma conta de canal vinculada.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Vinculo {
    pub canal: String,
    pub usuario: String,
    pub tenant: String,
    pub dono: String,
    pub papeis: Vec<String>,
    pub criado_em: i64,
}

impl Vinculo {
    /// A identidade com que a conta do canal age.
    pub fn identidade(&self) -> Identidade {
        let mut papeis: Vec<Papel> = self
            .papeis
            .iter()
            .filter_map(|p| Papel::do_texto(p))
            .collect();
        papeis.sort();
        papeis.dedup();
        Identidade {
            tenant: self.tenant.clone(),
            dono: self.dono.clone(),
            papeis,
        }
    }
}

pub struct Vinculos {
    arquivo: PathBuf,
    conn: Mutex<Option<Connection>>,
}

impl std::fmt::Debug for Vinculos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Vinculos")
            .field("arquivo", &self.arquivo)
            .finish()
    }
}

fn agora() -> i64 {
    chrono::Utc::now().timestamp()
}

/// O código como a pessoa digita: sem espaços nem hífens, em maiúsculas.
fn normalizar(codigo: &str) -> String {
    codigo
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .flat_map(char::to_uppercase)
        .collect()
}

fn hash(codigo: &str) -> String {
    hex::encode(Sha256::digest(normalizar(codigo).as_bytes()))
}

fn codigo_novo() -> String {
    use rand::Rng;
    let mut r = rand::rngs::OsRng;
    (0..TAMANHO)
        .map(|_| ALFABETO[r.gen_range(0..ALFABETO.len())] as char)
        .collect()
}

impl Vinculos {
    pub fn novo(arquivo: impl Into<PathBuf>) -> Self {
        Vinculos {
            arquivo: arquivo.into(),
            conn: Mutex::new(None),
        }
    }

    pub fn do_ambiente() -> Self {
        let arquivo = crate::bots_api::ambiente("ZYLOS_VINCULOS_DB")
            .filter(|v| !v.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                zylos_pensar::casa_zylos(&crate::bots_api::ambiente).join("vinculos.db")
            });
        Self::novo(arquivo)
    }

    fn com_conn<T>(
        &self,
        f: impl FnOnce(&mut Connection) -> rusqlite::Result<T>,
    ) -> Result<T, String> {
        let mut g = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        if g.is_none() {
            if let Some(p) = self.arquivo.parent() {
                std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
            }
            let c = Connection::open(&self.arquivo).map_err(|e| e.to_string())?;
            c.execute_batch(
                "CREATE TABLE IF NOT EXISTS vinculos_canais (
                    canal TEXT NOT NULL,
                    usuario TEXT NOT NULL,
                    tenant TEXT NOT NULL,
                    dono TEXT NOT NULL,
                    papeis TEXT NOT NULL,
                    criado_em INTEGER NOT NULL,
                    PRIMARY KEY (canal, usuario)
                );
                CREATE INDEX IF NOT EXISTS vinculos_canais_dono ON vinculos_canais(tenant, dono);
                CREATE TABLE IF NOT EXISTS codigos_vinculo (
                    hash TEXT PRIMARY KEY,
                    tenant TEXT NOT NULL,
                    dono TEXT NOT NULL,
                    papeis TEXT NOT NULL,
                    expira_em INTEGER NOT NULL
                );",
            )
            .map_err(|e| e.to_string())?;
            *g = Some(c);
        }
        f(g.as_mut().expect("aberta acima")).map_err(|e| e.to_string())
    }

    /// Um código novo para `quem` vincular uma conta de canal. Devolve o código (a única vez
    /// que ele aparece) e quando ele vence.
    pub fn codigo(&self, quem: &Identidade) -> Result<(String, i64), String> {
        let t = agora();
        let papeis: Vec<&str> = quem.papeis.iter().map(|p| nome_do_papel(*p)).collect();
        let codigo = codigo_novo();
        let expira_em = t + VALIDADE;
        let ativos = self.com_conn(|c| {
            c.execute(
                "DELETE FROM codigos_vinculo WHERE expira_em <= ?1",
                params![t],
            )?;
            c.query_row(
                "SELECT COUNT(*) FROM codigos_vinculo WHERE tenant = ?1 AND dono = ?2",
                params![quem.tenant, quem.dono],
                |r| r.get::<_, i64>(0),
            )
        })?;
        if ativos >= MAX_CODIGOS {
            return Err(format!(
                "já há {MAX_CODIGOS} códigos esperando uso; espere eles vencerem"
            ));
        }
        self.com_conn(|c| {
            c.execute(
                "INSERT INTO codigos_vinculo (hash, tenant, dono, papeis, expira_em)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    hash(&codigo),
                    quem.tenant,
                    quem.dono,
                    papeis.join(","),
                    expira_em
                ],
            )
        })?;
        Ok((codigo, expira_em))
    }

    /// Usa o código (uma vez só) e vincula `canal`/`usuario`. `None`: código errado ou
    /// vencido. Um vínculo que já existia para a mesma conta é trocado.
    pub fn vincular(
        &self,
        codigo: &str,
        canal: &str,
        usuario: &str,
    ) -> Result<Option<Vinculo>, String> {
        let h = hash(codigo);
        let t = agora();
        self.com_conn(|c| {
            let tx = c.transaction()?;
            let linha = tx
                .query_row(
                    "SELECT tenant, dono, papeis, expira_em FROM codigos_vinculo WHERE hash = ?1",
                    params![h],
                    |r| {
                        Ok((
                            r.get::<_, String>(0)?,
                            r.get::<_, String>(1)?,
                            r.get::<_, String>(2)?,
                            r.get::<_, i64>(3)?,
                        ))
                    },
                )
                .optional()?;
            tx.execute("DELETE FROM codigos_vinculo WHERE hash = ?1", params![h])?;
            let Some((tenant, dono, papeis, _)) = linha.filter(|l| l.3 > t) else {
                tx.commit()?;
                return Ok(None);
            };
            tx.execute(
                "INSERT INTO vinculos_canais (canal, usuario, tenant, dono, papeis, criado_em)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(canal, usuario) DO UPDATE SET
                   tenant = excluded.tenant, dono = excluded.dono,
                   papeis = excluded.papeis, criado_em = excluded.criado_em",
                params![canal, usuario, tenant, dono, papeis, t],
            )?;
            tx.commit()?;
            Ok(Some(Vinculo {
                canal: canal.into(),
                usuario: usuario.into(),
                tenant,
                dono,
                papeis: lista(papeis),
                criado_em: t,
            }))
        })
    }

    /// O vínculo de uma conta de canal, se houver.
    pub fn de(&self, canal: &str, usuario: &str) -> Option<Vinculo> {
        self.com_conn(|c| {
            c.query_row(
                "SELECT canal, usuario, tenant, dono, papeis, criado_em FROM vinculos_canais
                 WHERE canal = ?1 AND usuario = ?2",
                params![canal, usuario],
                vinculo_da_linha,
            )
            .optional()
        })
        .map_err(|e| tracing::error!(erro = %e, "vínculos de canal indisponíveis"))
        .ok()
        .flatten()
    }

    /// Os vínculos de um tenant (todos, ou só os de `dono`).
    pub fn listar(&self, tenant: &str, dono: Option<&str>) -> Result<Vec<Vinculo>, String> {
        self.com_conn(|c| {
            let mut st = c.prepare(
                "SELECT canal, usuario, tenant, dono, papeis, criado_em FROM vinculos_canais
                 WHERE tenant = ?1 AND (?2 IS NULL OR dono = ?2) ORDER BY criado_em DESC",
            )?;
            let v = st
                .query_map(params![tenant, dono], vinculo_da_linha)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(v)
        })
    }

    pub fn desfazer(&self, canal: &str, usuario: &str) -> Result<bool, String> {
        self.com_conn(|c| {
            c.execute(
                "DELETE FROM vinculos_canais WHERE canal = ?1 AND usuario = ?2",
                params![canal, usuario],
            )
        })
        .map(|n| n > 0)
    }
}

fn lista(s: String) -> Vec<String> {
    s.split(',')
        .filter(|x| !x.is_empty())
        .map(str::to_string)
        .collect()
}

fn vinculo_da_linha(r: &rusqlite::Row<'_>) -> rusqlite::Result<Vinculo> {
    Ok(Vinculo {
        canal: r.get(0)?,
        usuario: r.get(1)?,
        tenant: r.get(2)?,
        dono: r.get(3)?,
        papeis: lista(r.get(4)?),
        criado_em: r.get(5)?,
    })
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/canais/vinculos", get(get_vinculos))
        .route("/canais/vinculos/codigo", post(post_codigo))
        .route("/canais/vinculos/:canal/:usuario", delete(delete_vinculo))
}

fn erro(status: StatusCode, msg: impl Into<String>) -> Response {
    (status, Json(json!({ "error": msg.into() }))).into_response()
}

async fn post_codigo(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    let v = st.vinculos.clone();
    let quem2 = quem.clone();
    match tokio::task::spawn_blocking(move || v.codigo(&quem2)).await {
        Ok(Ok((codigo, expira_em))) => (
            StatusCode::CREATED,
            Json(json!({
                "codigo": codigo,
                "expira_em": expira_em,
                "como_usar": format!("mande /vincular {codigo} no canal"),
                "dono": quem.dono,
            })),
        )
            .into_response(),
        Ok(Err(e)) => erro(StatusCode::TOO_MANY_REQUESTS, e),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn get_vinculos(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    let v = st.vinculos.clone();
    let dono = (!quem.papel_amplo()).then(|| quem.dono.clone());
    let tenant = quem.tenant.clone();
    match tokio::task::spawn_blocking(move || v.listar(&tenant, dono.as_deref())).await {
        Ok(Ok(l)) => Json(json!({ "vinculos": l })).into_response(),
        Ok(Err(e)) => erro(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn delete_vinculo(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((canal, usuario)): Path<(String, String)>,
) -> Response {
    let v = st.vinculos.clone();
    let r = tokio::task::spawn_blocking(move || {
        let Some(atual) = v.de(&canal, &usuario) else {
            return Ok(StatusCode::NOT_FOUND);
        };
        // Outro tenant nem fica sabendo que existe.
        if !quem.pode_ver(&atual.tenant) {
            return Ok(StatusCode::NOT_FOUND);
        }
        if !quem.pode_alterar(&atual.tenant, &atual.dono) {
            return Ok(StatusCode::FORBIDDEN);
        }
        v.desfazer(&canal, &usuario)?;
        Ok::<_, String>(StatusCode::NO_CONTENT)
    })
    .await;
    match r {
        Ok(Ok(StatusCode::NO_CONTENT)) => StatusCode::NO_CONTENT.into_response(),
        Ok(Ok(s)) => erro(s, "vínculo não encontrado ou não é seu"),
        Ok(Err(e)) => erro(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

/// O banco num arquivo dado (testes).
pub fn em(arquivo: impl Into<PathBuf>) -> std::sync::Arc<Vinculos> {
    std::sync::Arc::new(Vinculos::novo(arquivo))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ana() -> Identidade {
        Identidade {
            tenant: "acme".into(),
            dono: "acme:ana".into(),
            papeis: vec![Papel::Aprovador],
        }
    }

    #[test]
    fn codigo_vincula_uma_vez_e_carrega_a_identidade() {
        let d = tempfile::tempdir().unwrap();
        let v = Vinculos::novo(d.path().join("v.db"));
        let (codigo, expira) = v.codigo(&ana()).unwrap();
        assert_eq!(codigo.len(), TAMANHO);
        assert!(expira > agora());
        assert!(v.de("telegram", "42").is_none());
        // Digitado com espaço e em minúsculas também vale.
        let digitado = format!("{} {}", &codigo[..4], &codigo[4..]).to_lowercase();
        let vin = v.vincular(&digitado, "telegram", "42").unwrap().unwrap();
        assert_eq!(vin.identidade(), ana());
        assert_eq!(v.de("telegram", "42").unwrap().dono, "acme:ana");
        assert!(
            v.vincular(&codigo, "telegram", "43").unwrap().is_none(),
            "uma vez só"
        );
        assert!(v.vincular("ERRADO99", "telegram", "43").unwrap().is_none());
        assert_eq!(v.listar("acme", Some("acme:ana")).unwrap().len(), 1);
        assert!(v.listar("outra", None).unwrap().is_empty());
        // O banco não guarda o código.
        let bruto = std::fs::read(d.path().join("v.db")).unwrap();
        assert!(!bruto.windows(TAMANHO).any(|w| w == codigo.as_bytes()));
        assert!(v.desfazer("telegram", "42").unwrap());
        assert!(v.de("telegram", "42").is_none());
    }

    #[test]
    fn codigo_vencido_nao_vincula_e_ha_limite() {
        let d = tempfile::tempdir().unwrap();
        let v = Vinculos::novo(d.path().join("v.db"));
        let (codigo, _) = v.codigo(&ana()).unwrap();
        v.com_conn(|c| c.execute("UPDATE codigos_vinculo SET expira_em = 0", []))
            .unwrap();
        assert!(v.vincular(&codigo, "telegram", "1").unwrap().is_none());
        for _ in 0..MAX_CODIGOS {
            v.codigo(&ana()).unwrap();
        }
        assert!(v.codigo(&ana()).is_err());
    }
}
