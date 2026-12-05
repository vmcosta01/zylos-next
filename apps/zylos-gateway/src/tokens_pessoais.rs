//! Tokens pessoais (fase F16, tarefa 16.6).
//!
//! Para a CLI, scripts e clientes MCP, que não fazem login no navegador: cada pessoa cria os
//! seus tokens, com nome, escopos e validade, e o valor aparece uma vez só.
//!
//! - `POST /api/v1/tokens` `{ nome, escopos?, papeis?, expira_em_dias? }` → 201 com o `token`.
//! - `GET /api/v1/tokens`: os da pessoa (dono ou admin do tenant veem os do tenant todo).
//! - `DELETE /api/v1/tokens/:id`: revoga (o próprio dono ou dono/admin do tenant).
//!
//! O token é `zyl_pat_<id>_<segredo>`; só o SHA-256 do segredo fica no banco
//! (`ZYLOS_TOKENS_DB`, senão `~/.zylos/tokens.db`). Ele carrega o tenant, o dono e os papéis de
//! quem o criou (no máximo os mesmos), e os escopos:
//! - `ler`: só `GET` e `HEAD`;
//! - `escrever`: o resto do que os papéis deixam;
//! - `mcp:ferramentas` e `mcp:bots`: só o servidor MCP (`/api/v1/mcp`, F27.6), para chamar
//!   ferramentas e bots (`escrever` vale pelos dois).
//!
//! Um token pessoal não cria outro token: isso pede o login de verdade.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get},
    Json, Router,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::execucoes_api::ExecucoesState;
use crate::identidade::{Identidade, Papel};

pub const PREFIXO: &str = "zyl_pat_";
pub const ESCOPOS: [&str; 4] = ["ler", "escrever", "mcp:ferramentas", "mcp:bots"];
/// Validade padrão e máxima, em dias.
const DIAS_PADRAO: i64 = 90;
const DIAS_MAX: i64 = 365;
/// Mais tokens ativos por pessoa.
const MAX_POR_DONO: i64 = 50;

/// Marca que o pedido veio com um token pessoal (e com quais escopos).
#[derive(Debug, Clone)]
pub struct ViaTokenPessoal {
    pub id: String,
    pub escopos: Vec<String>,
}

/// Um token como aparece na lista (nunca o segredo nem o hash).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Ficha {
    pub id: String,
    pub nome: String,
    pub tenant: String,
    pub dono: String,
    pub papeis: Vec<String>,
    pub escopos: Vec<String>,
    pub criado_em: i64,
    pub expira_em: i64,
    pub ultimo_uso: Option<i64>,
    /// Criado no modo local, sem login. Um token assim só vale enquanto o gateway não tem login:
    /// ligar `ZYLOS_AUTH_SECRET` não pode transformar o "dono da máquina" em admin de um tenant.
    pub criado_sem_login: bool,
}

/// O banco dos tokens. Só abre (e cria) o arquivo no primeiro uso.
pub struct TokensPessoais {
    arquivo: PathBuf,
    conn: Mutex<Option<Connection>>,
}

impl std::fmt::Debug for TokensPessoais {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TokensPessoais")
            .field("arquivo", &self.arquivo)
            .finish()
    }
}

fn agora() -> i64 {
    chrono::Utc::now().timestamp()
}

fn hash(segredo: &str) -> String {
    hex::encode(Sha256::digest(segredo.as_bytes()))
}

fn iguais(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn aleatorio_hex(bytes: usize) -> String {
    let mut b = vec![0u8; bytes];
    rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut b);
    hex::encode(b)
}

pub fn nome_do_papel(p: Papel) -> &'static str {
    match p {
        Papel::DonoTenant => "dono_tenant",
        Papel::Admin => "admin",
        Papel::Operador => "operador",
        Papel::Aprovador => "aprovador",
        Papel::Leitor => "leitor",
    }
}

impl TokensPessoais {
    pub fn novo(arquivo: impl Into<PathBuf>) -> Self {
        TokensPessoais {
            arquivo: arquivo.into(),
            conn: Mutex::new(None),
        }
    }

    pub fn do_ambiente() -> Self {
        let arquivo = std::env::var("ZYLOS_TOKENS_DB")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                zylos_pensar::casa_zylos(&crate::bots_api::ambiente).join("tokens.db")
            });
        Self::novo(arquivo)
    }

    fn com_conn<T>(&self, f: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> Result<T, String> {
        let mut g = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        if g.is_none() {
            if let Some(p) = self.arquivo.parent() {
                std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
            }
            let c = Connection::open(&self.arquivo).map_err(|e| e.to_string())?;
            zylos_migracoes::aplicar_nomeado(&c, "tokens_pessoais", MIGRACOES)
                .map(|_| ())
                .map_err(|e| e.to_string())?;
            migrar_sem_login(&c).map_err(|e| e.to_string())?;
            migrar_origem(&c).map_err(|e| e.to_string())?;
            *g = Some(c);
        }
        f(g.as_ref().expect("aberta acima")).map_err(|e| e.to_string())
    }

    /// Guarda de que sessão de login (o `jti` do JWT) o token nasceu: quando essa sessão sai
    /// (logout), os tokens dela deixam de valer ([`Self::revogar_da_origem`]).
    pub fn marcar_origem(&self, id: &str, jti: &str) -> Result<(), String> {
        self.com_conn(|c| {
            c.execute(
                "UPDATE tokens_pessoais SET origem = ?2 WHERE id = ?1",
                params![id, jti],
            )
        })
        .map(|_| ())
    }

    /// Apaga os tokens criados na sessão de login `jti`. Devolve quantos saíram.
    pub fn revogar_da_origem(&self, jti: &str) -> Result<usize, String> {
        self.com_conn(|c| {
            c.execute(
                "DELETE FROM tokens_pessoais WHERE origem = ?1",
                params![jti],
            )
        })
    }

    /// Cria um token e devolve o valor (a única vez que ele aparece) e a ficha.
    pub fn criar(
        &self,
        quem: &Identidade,
        nome: &str,
        papeis: &[Papel],
        escopos: &[String],
        dias: i64,
        sem_login: bool,
    ) -> Result<(String, Ficha), String> {
        let id = aleatorio_hex(8);
        let segredo = aleatorio_hex(32);
        let criado_em = agora();
        let expira_em = criado_em + dias * 86_400;
        let papeis: Vec<String> = papeis
            .iter()
            .map(|p| nome_do_papel(*p).to_string())
            .collect();
        let ficha = Ficha {
            id: id.clone(),
            nome: nome.to_string(),
            tenant: quem.tenant.clone(),
            dono: quem.dono.clone(),
            papeis: papeis.clone(),
            escopos: escopos.to_vec(),
            criado_em,
            expira_em,
            ultimo_uso: None,
            criado_sem_login: sem_login,
        };
        let ativos = self.com_conn(|c| {
            c.query_row(
                "SELECT COUNT(*) FROM tokens_pessoais WHERE tenant = ?1 AND dono = ?2 AND expira_em > ?3",
                params![quem.tenant, quem.dono, criado_em],
                |r| r.get::<_, i64>(0),
            )
        })?;
        if ativos >= MAX_POR_DONO {
            return Err(format!("já há {MAX_POR_DONO} tokens ativos; revogue algum"));
        }
        self.com_conn(|c| {
            c.execute(
                "INSERT INTO tokens_pessoais
                 (id, tenant, dono, nome, papeis, escopos, hash, criado_em, expira_em, sem_login)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    id,
                    quem.tenant,
                    quem.dono,
                    nome,
                    papeis.join(","),
                    escopos.join(","),
                    hash(&segredo),
                    criado_em,
                    expira_em,
                    sem_login
                ],
            )
        })?;
        Ok((format!("{PREFIXO}{id}_{segredo}"), ficha))
    }

    fn ficha_da_linha(r: &rusqlite::Row<'_>) -> rusqlite::Result<Ficha> {
        let lista = |s: String| -> Vec<String> {
            s.split(',')
                .filter(|x| !x.is_empty())
                .map(str::to_string)
                .collect()
        };
        Ok(Ficha {
            id: r.get(0)?,
            tenant: r.get(1)?,
            dono: r.get(2)?,
            nome: r.get(3)?,
            papeis: lista(r.get(4)?),
            escopos: lista(r.get(5)?),
            criado_em: r.get(6)?,
            expira_em: r.get(7)?,
            ultimo_uso: r.get(8)?,
            criado_sem_login: r.get::<_, i64>(9)? != 0,
        })
    }

    /// Os tokens de um tenant (todos, ou só os de `dono`).
    pub fn listar(&self, tenant: &str, dono: Option<&str>) -> Result<Vec<Ficha>, String> {
        self.com_conn(|c| {
            let mut st = c.prepare(
                "SELECT id, tenant, dono, nome, papeis, escopos, criado_em, expira_em, ultimo_uso, sem_login
                 FROM tokens_pessoais WHERE tenant = ?1 AND (?2 IS NULL OR dono = ?2)
                 ORDER BY criado_em DESC",
            )?;
            let v = st
                .query_map(params![tenant, dono], Self::ficha_da_linha)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(v)
        })
    }

    pub fn ficha(&self, id: &str) -> Result<Option<Ficha>, String> {
        self.com_conn(|c| {
            c.query_row(
                "SELECT id, tenant, dono, nome, papeis, escopos, criado_em, expira_em, ultimo_uso, sem_login
                 FROM tokens_pessoais WHERE id = ?1",
                params![id],
                Self::ficha_da_linha,
            )
            .optional()
        })
    }

    pub fn revogar(&self, id: &str) -> Result<bool, String> {
        self.com_conn(|c| c.execute("DELETE FROM tokens_pessoais WHERE id = ?1", params![id]))
            .map(|n| n > 0)
    }

    /// Confere um `zyl_pat_...`: existe, o segredo bate e não venceu. Marca o último uso.
    pub fn validar(&self, token: &str) -> Option<Ficha> {
        let resto = token.strip_prefix(PREFIXO)?;
        let (id, segredo) = resto.split_once('_')?;
        if id.len() != 16 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let (ficha, guardado) = self
            .com_conn(|c| {
                c.query_row(
                    "SELECT id, tenant, dono, nome, papeis, escopos, criado_em, expira_em, ultimo_uso, sem_login, hash
                     FROM tokens_pessoais WHERE id = ?1",
                    params![id],
                    |r| Ok((Self::ficha_da_linha(r)?, r.get::<_, String>(10)?)),
                )
                .optional()
            })
            .ok()??;
        if !iguais(hash(segredo).as_bytes(), guardado.as_bytes()) || ficha.expira_em <= agora() {
            return None;
        }
        let _ = self.com_conn(|c| {
            c.execute(
                "UPDATE tokens_pessoais SET ultimo_uso = ?2 WHERE id = ?1",
                params![id, agora()],
            )
        });
        Some(ficha)
    }
}

impl Ficha {
    /// As claims equivalentes, para o resto do caminho tratar o pedido como o de um JWT.
    pub fn claims(&self) -> zylos_auth::Claims {
        let sub = self
            .dono
            .strip_prefix(&format!("{}:", self.tenant))
            .unwrap_or(&self.dono)
            .to_string();
        zylos_auth::Claims::new(
            sub,
            self.tenant.clone(),
            self.papeis.clone(),
            (self.expira_em - agora()).max(0),
        )
    }

    pub fn pode_escrever(&self) -> bool {
        self.escopos.iter().any(|e| e == "escrever")
    }

    /// Tem `ler` ou `escrever`: serve às rotas comuns da API.
    pub fn pode_ler_api(&self) -> bool {
        self.escopos.iter().any(|e| e == "ler" || e == "escrever")
    }

    /// Serve ao servidor MCP (`mcp:*` ou `escrever`).
    pub fn pode_mcp(&self) -> bool {
        self.escopos
            .iter()
            .any(|e| e.starts_with("mcp:") || e == "escrever")
    }
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/tokens", get(get_tokens).post(post_token))
        .route("/tokens/:id", delete(delete_token))
}

fn erro(status: StatusCode, msg: impl Into<String>) -> Response {
    (status, Json(json!({ "error": msg.into() }))).into_response()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NovoToken {
    nome: String,
    #[serde(default)]
    escopos: Option<Vec<String>>,
    #[serde(default)]
    papeis: Option<Vec<String>>,
    #[serde(default)]
    expira_em_dias: Option<i64>,
}

async fn post_token(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    via: Option<axum::Extension<ViaTokenPessoal>>,
    login: Option<axum::Extension<zylos_auth::middleware::AuthContext>>,
    Json(p): Json<NovoToken>,
) -> Response {
    // Sem login (modo local) o token nasce marcado: deixa de valer quando o login for ligado.
    let sem_login = login.is_none();
    if via.is_some() {
        return erro(
            StatusCode::FORBIDDEN,
            "um token pessoal não cria outro; entre com login",
        );
    }
    let nome = p.nome.trim().to_string();
    if nome.is_empty() || nome.chars().count() > 80 {
        return erro(StatusCode::BAD_REQUEST, "nome de 1 a 80 caracteres");
    }
    let escopos = p.escopos.unwrap_or_else(|| vec!["escrever".into()]);
    if escopos.is_empty() || escopos.iter().any(|e| !ESCOPOS.contains(&e.as_str())) {
        return erro(
            StatusCode::BAD_REQUEST,
            format!("escopos aceitos: {}", ESCOPOS.join(", ")),
        );
    }
    let mut escopos = escopos;
    escopos.sort();
    escopos.dedup();
    let papeis = match p.papeis {
        None => quem.papeis.clone(),
        Some(lista) => {
            let mut v = Vec::new();
            for r in &lista {
                match Papel::do_texto(r) {
                    Some(papel) if quem.tem(papel) => v.push(papel),
                    _ => {
                        return erro(
                            StatusCode::BAD_REQUEST,
                            format!("papel {r:?} não é seu; o token tem no máximo os seus papéis"),
                        )
                    }
                }
            }
            v.sort();
            v.dedup();
            if v.is_empty() {
                return erro(StatusCode::BAD_REQUEST, "ao menos um papel");
            }
            v
        }
    };
    let dias = p.expira_em_dias.unwrap_or(DIAS_PADRAO);
    if !(1..=DIAS_MAX).contains(&dias) {
        return erro(
            StatusCode::BAD_REQUEST,
            format!("expira_em_dias de 1 a {DIAS_MAX}"),
        );
    }
    let t = st.tokens.clone();
    // F16 (auditoria): o token fica preso à sessão de login que o criou; o logout dela o derruba.
    let origem = login.map(|l| l.0.claims.jti.clone());
    match tokio::task::spawn_blocking(move || {
        let (valor, ficha) = t.criar(&quem, &nome, &papeis, &escopos, dias, sem_login)?;
        if let Some(jti) = origem {
            t.marcar_origem(&ficha.id, &jti)?;
        }
        Ok::<_, String>((valor, ficha))
    })
    .await
    {
        Ok(Ok((token, ficha))) => (
            StatusCode::CREATED,
            Json(json!({
                "token": token,
                "aviso": "guarde agora: o valor não aparece de novo",
                "ficha": ficha,
            })),
        )
            .into_response(),
        Ok(Err(e)) => erro(StatusCode::CONFLICT, e),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn get_tokens(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    let t = st.tokens.clone();
    let dono = (!quem.papel_amplo()).then(|| quem.dono.clone());
    let tenant = quem.tenant.clone();
    match tokio::task::spawn_blocking(move || t.listar(&tenant, dono.as_deref())).await {
        Ok(Ok(v)) => Json(json!({ "tokens": v })).into_response(),
        Ok(Err(e)) => erro(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn delete_token(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let t = st.tokens.clone();
    let r = tokio::task::spawn_blocking(move || -> Result<StatusCode, String> {
        let Some(f) = t.ficha(&id)? else {
            return Ok(StatusCode::NOT_FOUND);
        };
        if !quem.pode_ver(&f.tenant) {
            return Ok(StatusCode::NOT_FOUND);
        }
        if !quem.pode_alterar(&f.tenant, &f.dono) {
            return Ok(StatusCode::FORBIDDEN);
        }
        t.revogar(&id)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await;
    match r {
        Ok(Ok(StatusCode::NO_CONTENT)) => StatusCode::NO_CONTENT.into_response(),
        Ok(Ok(s)) => erro(s, "token não encontrado ou não é seu"),
        Ok(Err(e)) => erro(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

/// Coluna `origem` (o `jti` da sessão de login que criou o token); bancos antigos não a têm.
fn migrar_origem(c: &Connection) -> rusqlite::Result<()> {
    let tem = c
        .prepare("SELECT 1 FROM pragma_table_info('tokens_pessoais') WHERE name = 'origem'")?
        .exists([])?;
    if tem {
        return Ok(());
    }
    match c.execute("ALTER TABLE tokens_pessoais ADD COLUMN origem TEXT", []) {
        Ok(_) => Ok(()),
        Err(e) if e.to_string().contains("duplicate column") => Ok(()),
        Err(e) => Err(e),
    }
}

/// Bancos antigos não têm a coluna `sem_login`. Ao criá-la, os tokens que já existiam do dono
/// do modo local ficam marcados como criados sem login (é de onde eles vieram).
fn migrar_sem_login(c: &Connection) -> rusqlite::Result<()> {
    let tem = c
        .prepare("SELECT 1 FROM pragma_table_info('tokens_pessoais') WHERE name = 'sem_login'")?
        .exists([])?;
    if tem {
        return Ok(());
    }
    match c.execute(
        "ALTER TABLE tokens_pessoais ADD COLUMN sem_login INTEGER NOT NULL DEFAULT 0",
        [],
    ) {
        Ok(_) => {}
        // Outro processo criou a coluna entre a conferência e o ALTER.
        Err(e) if e.to_string().contains("duplicate column") => return Ok(()),
        Err(e) => return Err(e),
    }
    c.execute(
        "UPDATE tokens_pessoais SET sem_login = 1 WHERE tenant = ?1 AND dono = ?2",
        params![zylos_agente::TENANT_LOCAL, zylos_agente::DONO_LOCAL],
    )?;
    Ok(())
}

/// O banco num arquivo dado (testes).
pub fn em(arquivo: impl Into<PathBuf>) -> Arc<TokensPessoais> {
    Arc::new(TokensPessoais::novo(arquivo))
}

/// F18.3: as migrações do esquema `tokens_pessoais`, em ordem (versão na tabela `zylos_migracoes`).
const MIGRACOES: &[&str] = &[include_str!("../migracoes/tokens_pessoais/001_inicial.sql")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_vale_uma_vez_guardado_so_o_hash_e_vence() {
        let d = tempfile::tempdir().unwrap();
        let t = TokensPessoais::novo(d.path().join("tokens.db"));
        let ana = Identidade {
            tenant: "acme".into(),
            dono: "acme:ana".into(),
            papeis: vec![Papel::Operador],
        };
        let (token, f) = t
            .criar(&ana, "cli", &[Papel::Operador], &["ler".into()], 1, false)
            .unwrap();
        assert!(token.starts_with("zyl_pat_"));
        let v = t.validar(&token).unwrap();
        assert_eq!(v.dono, "acme:ana");
        let c = v.claims();
        assert_eq!((c.sub.as_str(), c.tenant_id.as_str()), ("ana", "acme"));
        assert_eq!(Identidade::do_token(&c), ana);
        // O banco não guarda o segredo.
        let bruto = std::fs::read(d.path().join("tokens.db")).unwrap();
        let segredo = token.rsplit('_').next().unwrap();
        assert!(!bruto
            .windows(segredo.len())
            .any(|w| w == segredo.as_bytes()));
        // Segredo errado, id inválido e token vencido não passam.
        // Troca o último dígito (sempre outro: se já fosse `0`, a cópia seria igual).
        let ultimo = if token.ends_with('0') { '1' } else { '0' };
        let errado = format!("{}{ultimo}", &token[..token.len() - 1]);
        assert!(errado != token && t.validar(&errado).is_none());
        assert!(t.validar("zyl_pat_x_y").is_none());
        t.com_conn(|c| {
            c.execute(
                "UPDATE tokens_pessoais SET expira_em = 0 WHERE id = ?1",
                params![f.id],
            )
        })
        .unwrap();
        assert!(t.validar(&token).is_none());
        assert!(t.revogar(&f.id).unwrap());
        assert!(t.listar("acme", None).unwrap().is_empty());
    }

    /// Banco de antes da coluna `sem_login`: os tokens do dono do modo local passam a ser
    /// marcados como criados sem login; os de um tenant de verdade, não.
    #[test]
    fn banco_antigo_marca_os_tokens_do_modo_local() {
        let d = tempfile::tempdir().unwrap();
        let arq = d.path().join("tokens.db");
        {
            let c = Connection::open(&arq).unwrap();
            c.execute_batch(
                "CREATE TABLE tokens_pessoais (
                    id TEXT PRIMARY KEY, tenant TEXT NOT NULL, dono TEXT NOT NULL,
                    nome TEXT NOT NULL, papeis TEXT NOT NULL, escopos TEXT NOT NULL,
                    hash TEXT NOT NULL, criado_em INTEGER NOT NULL, expira_em INTEGER NOT NULL,
                    ultimo_uso INTEGER);",
            )
            .unwrap();
            let fim = agora() + 86_400;
            for (id, tenant, dono) in [
                (
                    "0123456789abcdef",
                    zylos_agente::TENANT_LOCAL,
                    zylos_agente::DONO_LOCAL,
                ),
                ("fedcba9876543210", "acme", "acme:ana"),
            ] {
                c.execute(
                    "INSERT INTO tokens_pessoais VALUES (?1, ?2, ?3, 'x', 'dono_tenant', 'escrever', ?4, 1, ?5, NULL)",
                    params![id, tenant, dono, hash("segredo"), fim],
                )
                .unwrap();
            }
        }
        let t = TokensPessoais::novo(&arq);
        let local = t.validar("zyl_pat_0123456789abcdef_segredo").unwrap();
        assert!(local.criado_sem_login);
        let acme = t.validar("zyl_pat_fedcba9876543210_segredo").unwrap();
        assert!(!acme.criado_sem_login);
        // Abrir de novo não migra outra vez.
        let t2 = TokensPessoais::novo(&arq);
        assert!(
            !t2.validar("zyl_pat_fedcba9876543210_segredo")
                .unwrap()
                .criado_sem_login
        );
    }
}
