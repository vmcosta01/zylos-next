//! Pareamento de celulares (fase F29, tarefa 29.B1; antes "Phone Relay").
//!
//! Pareamento em dois passos (ADR-F29-9): quem tem o código cria um aparelho **pendente**
//! com um número de conferência de 4 dígitos; o token só passa a valer quando alguém que
//! administra a instalação confirma no PC, vendo o mesmo número. O aparelho herda a
//! identidade (tenant, dono, papéis) de quem gerou o código.
//!
//! Rotas (montadas sob `/api/v1`):
//! - `POST   /hermes/desktop/relay/pair-code` — gera código (5 min) + QR SVG (admin)
//! - `POST   /hermes/desktop/relay/pair` — o aparelho consome o código; recebe token
//!   (inativo) e número de conferência, uma vez só
//! - `GET    /hermes/desktop/relay/devices` — aparelhos do tenant (admin)
//! - `POST   /hermes/desktop/relay/devices/:id/confirmar` — ativa o pendente (admin)
//! - `POST   /hermes/desktop/relay/devices/:id/recusar` — apaga o pendente (admin)
//! - `DELETE /hermes/desktop/relay/tokens/revoke` — revoga o aparelho (admin)
//!
//! Token: `zyl_cel_<id>_<segredo>`; só o SHA-256 do token e do código vai ao banco. O token
//! vence depois de 30 dias sem uso (cada uso só atualiza `last_seen`). Banco:
//! `ZYLOS_RELAY_DB` (padrão `<pasta de dados>/relay.db`; `:memory:` nos testes).

use std::collections::HashSet;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::celular::acesso::{
    AparelhoPendente, LimitePorMinuto, PelaPortaDoCelular, PEDIDOS_POR_MINUTO,
};
use crate::identidade::{Identidade, IdentidadeAdmin, Papel};
use axum::{
    extract::{ConnectInfo, Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Extension, Json, Router,
};
use rand::Rng;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};

/// Validade do código de pareamento, em segundos.
pub const PAIR_CODE_TTL_SECS: u64 = 300;

/// Quanto um aparelho pendente espera a confirmação no PC, em segundos.
pub const PENDENTE_TTL_SECS: u64 = 120;

/// Um token sem uso por mais que isto deixa de valer (30 dias).
pub const TOKEN_OCIOSO_SECS: u64 = 30 * 24 * 3600;

/// Erros seguidos de código que fecham o pareamento (SEGURANCA S2).
pub const ERROS_ATE_FECHAR: i64 = 10;

/// Quanto o pareamento fica fechado depois de [`ERROS_ATE_FECHAR`] erros, em segundos.
pub const FECHADO_POR_SECS: u64 = 300;

/// Prefixo dos tokens de aparelho.
pub const PREFIXO_TOKEN: &str = "zyl_cel_";

/// Teto padrão de aparelhos (ativos ou pendentes) por tenant (38.2). Muda com
/// `ZYLOS_CELULAR_MAX_APARELHOS` (1 a 50).
pub const MAX_APARELHOS: usize = 5;

/// Alfabeto do código (sem 0/O/1/I para leitura fácil).
const CODE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// Estado de um aparelho na lista.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoAparelho {
    /// Consumiu o código e espera a confirmação no PC; o token ainda não vale.
    Pendente,
    /// Confirmado; o token vale.
    Ativo,
    /// Ativo, mas sem uso há mais de 30 dias; o token não vale mais.
    Vencido,
    /// Pareado antes do F29 (sem confirmação nem identidade); o token não vale.
    Legado,
}

impl EstadoAparelho {
    fn do_banco(s: &str) -> Self {
        match s {
            "pendente" => Self::Pendente,
            "ativo" => Self::Ativo,
            _ => Self::Legado,
        }
    }
}

/// Aparelho pareado (nunca inclui o token).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RelayDevice {
    pub id: String,
    pub name: String,
    pub platform: String,
    /// Unix seconds.
    pub paired_at: u64,
    /// Unix seconds.
    pub last_seen: u64,
    pub estado: EstadoAparelho,
    /// Papel do aparelho (38.3): `leitor` por padrão; o dono sobe no PC.
    #[serde(default = "papel_leitor")]
    pub papel: String,
    /// Número de conferência; só aparece enquanto pendente.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conferencia: Option<String>,
    /// Controle do celular ligado no PC (ADR-F29-12).
    #[serde(default)]
    pub controle_permitido: bool,
    /// Aprovações travadas por PINs errados (ADR-F29-12).
    #[serde(default)]
    pub travado: bool,
    /// Canal aberto agora; a rota GET devices preenche (aqui fica falso).
    #[serde(default)]
    pub online: bool,
    /// Controle ligado agora; a rota GET devices preenche (aqui fica falso).
    #[serde(default)]
    pub controle_ligado: bool,
    /// Já conectou de um endereço da internet desde que o gateway abriu (SEGURANCA E6); a
    /// rota GET devices preenche (aqui fica falso).
    #[serde(default)]
    pub origem_publica: bool,
    /// O que o aparelho pode com a tela do PC (95.1): `nenhuma`, `ver` ou `mexer`.
    #[serde(default = "tela_nenhuma")]
    pub tela: String,
}

fn tela_nenhuma() -> String {
    crate::celular::tela::Permissao::Nenhuma.texto().to_string()
}

fn papel_leitor() -> String {
    Papel::Leitor.texto().to_string()
}

/// Papéis que um aparelho pode ter (38.3). Admin e dono ficam no PC.
pub const PAPEIS_DO_APARELHO: [Papel; 3] = [Papel::Leitor, Papel::Aprovador, Papel::Operador];

/// O que o aparelho vale de verdade: o papel dele, nunca acima do que tinha quem gerou o
/// código (em `Papel`, menor é mais forte).
pub fn papeis_efetivos(do_aparelho: &str, do_emissor: &[Papel]) -> Vec<Papel> {
    let aparelho = Papel::do_texto(do_aparelho)
        .filter(|p| PAPEIS_DO_APARELHO.contains(p))
        .unwrap_or(Papel::Leitor);
    let teto = do_emissor.iter().min().copied().unwrap_or(Papel::Leitor);
    vec![aparelho.max(teto)]
}

/// Código emitido para o QR.
#[derive(Debug, Clone, Serialize)]
pub struct PairCode {
    pub code: String,
    pub expires_at: u64,
    /// Conteúdo codificado no QR.
    pub payload: String,
    /// QR code renderizado em SVG.
    pub qr_svg: String,
}

/// O que o aparelho recebe ao consumir o código (uma vez só).
#[derive(Debug, Clone)]
pub struct Pareamento {
    pub device: RelayDevice,
    /// Token completo `zyl_cel_<id>_<segredo>`; inativo até a confirmação.
    pub token: String,
    /// Número de 4 dígitos que o PC também mostra.
    pub conferencia: String,
}

/// Aparelho com token válido: quem ele representa.
#[derive(Debug, Clone, PartialEq)]
pub struct AparelhoAtivo {
    pub id: String,
    pub nome: String,
    pub identidade: Identidade,
    /// Aprovações travadas por PINs errados (ADR-F29-12).
    pub travado: bool,
    /// Controle do celular ligado no PC (ADR-F29-12).
    pub controle_permitido: bool,
}

/// Resultado de conferir um token de aparelho.
#[derive(Debug, Clone, PartialEq)]
pub enum Autenticacao {
    Ativo(AparelhoAtivo),
    /// Token certo, mas o PC ainda não confirmou.
    Pendente {
        id: String,
        conferencia: String,
    },
    /// Token desconhecido, revogado, vencido, legado ou mal formado.
    Invalido,
}

/// Erros do store.
#[derive(Debug)]
pub enum RelayError {
    InvalidCode,
    NotFound,
    /// O pedido não está pendente (já confirmado) ou já venceu.
    NaoPendente,
    /// Pareamento fechado até `ate` (Unix seconds) por erros demais.
    Fechado {
        ate: u64,
    },
    /// O tenant já tem o máximo de aparelhos ativos e pendentes (38.2).
    TetoAparelhos {
        max: usize,
    },
    /// Papel que um aparelho não pode ter (38.3).
    PapelInvalido,
    /// A chave do túnel já é de outro aparelho (32.12).
    ChaveDeOutro,
    Db(String),
}

impl From<rusqlite::Error> for RelayError {
    fn from(e: rusqlite::Error) -> Self {
        Self::Db(e.to_string())
    }
}

fn sha256_hex(s: &str) -> String {
    hex::encode(Sha256::digest(s.as_bytes()))
}

/// Agora, em segundos Unix (o relógio que o store usa).
pub fn agora() -> u64 {
    now_secs()
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Normaliza o código digitado: maiúsculas, sem hífen/espaço; 0 e O valem o mesmo, 1 e I
/// também (APP_FLOW §2). O alfabeto não gera nenhum dos quatro, então um código com eles é
/// erro de digitação e não casa com nada.
fn normalize_code(code: &str) -> String {
    code.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| match c.to_ascii_uppercase() {
            '0' => 'O',
            '1' => 'I',
            o => o,
        })
        .collect()
}

fn random_code() -> String {
    let mut rng = rand::thread_rng();
    let raw: String = (0..8)
        .map(|_| CODE_ALPHABET[rng.gen_range(0..CODE_ALPHABET.len())] as char)
        .collect();
    format!("{}-{}", &raw[..4], &raw[4..])
}

fn random_hex(bytes: usize) -> String {
    let mut buf = vec![0u8; bytes];
    rand::thread_rng().fill(&mut buf[..]);
    hex::encode(buf)
}

fn papeis_texto(p: &[Papel]) -> String {
    p.iter().map(|p| p.texto()).collect::<Vec<_>>().join(",")
}

fn papeis_do_texto(s: &str) -> Vec<Papel> {
    let mut v: Vec<Papel> = s.split(',').filter_map(Papel::do_texto).collect();
    v.sort();
    v.dedup();
    if v.is_empty() {
        v.push(Papel::Leitor);
    }
    v
}

/// Separa `zyl_cel_<id>_<segredo>` em id; `None` se o formato não bate.
fn id_do_token(token: &str) -> Option<&str> {
    let resto = token.strip_prefix(PREFIXO_TOKEN)?;
    let (id, segredo) = resto.rsplit_once('_')?;
    let ok = id.starts_with("dev-")
        && id.len() <= 40
        && segredo.len() == 64
        && segredo
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    ok.then_some(id)
}

/// Renderiza `data` como QR code SVG.
pub fn qr_svg(data: &str) -> Result<String, String> {
    let code = qrcode::QrCode::new(data.as_bytes()).map_err(|e| e.to_string())?;
    Ok(code
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(200, 200)
        .quiet_zone(true)
        .build())
}

/// Store SQLite de aparelhos e códigos de pareamento.
pub struct RelayStore {
    conn: Mutex<Connection>,
    /// Teto de aparelhos ativos e pendentes por tenant.
    max_aparelhos: usize,
}

impl RelayStore {
    /// Abre (ou cria) o banco e migra o esquema antigo. `":memory:"` abre em memória.
    ///
    /// Aparelhos de antes do F29 ficam `legado`: aparecem na lista para revogar, mas o
    /// token deles não vale (nunca passaram pela confirmação nem têm identidade).
    pub fn open(path: &str) -> Result<Self, RelayError> {
        let conn = if path == ":memory:" {
            Connection::open_in_memory()?
        } else {
            if let Some(parent) = std::path::Path::new(path).parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            Connection::open(path)?
        };
        zylos_migracoes::aplicar_nomeado(&conn, "relay", MIGRACOES).map(|_| ())?;
        Ok(Self {
            conn: Mutex::new(conn),
            max_aparelhos: MAX_APARELHOS,
        })
    }

    /// Troca o teto de aparelhos por tenant (padrão [`MAX_APARELHOS`]).
    pub fn com_max_aparelhos(mut self, n: usize) -> Self {
        self.max_aparelhos = n;
        self
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Emite um código novo válido até `now + PAIR_CODE_TTL_SECS`, guardando quem gerou.
    pub fn issue_code(&self, now: u64, quem: &Identidade) -> Result<(String, u64), RelayError> {
        let code = random_code();
        let expires_at = now + PAIR_CODE_TTL_SECS;
        let c = self.conn();
        c.execute(
            "DELETE FROM relay_pair_codes WHERE expires_at <= ?1",
            params![now as i64],
        )?;
        c.execute(
            "INSERT INTO relay_pair_codes (code_hash, expires_at, tenant, dono, papeis)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                sha256_hex(&normalize_code(&code)),
                expires_at as i64,
                quem.tenant,
                quem.dono,
                papeis_texto(&quem.papeis)
            ],
        )?;
        Ok((code, expires_at))
    }

    /// Consome o código (uso único) e cria o aparelho **pendente**, com a identidade de quem
    /// gerou o código. O token devolvido só vale depois de [`RelayStore::confirmar`].
    ///
    /// Erros seguidos contam no banco: o décimo fecha o pareamento por 5 min (`Fechado`) e
    /// fica no registro de auditoria; um acerto zera a conta. Fechado, o código nem é
    /// consultado (e continua valendo para depois).
    pub fn pair(
        &self,
        code: &str,
        name: &str,
        platform: &str,
        now: u64,
    ) -> Result<Pareamento, RelayError> {
        let hash = sha256_hex(&normalize_code(code));
        let mut c = self.conn();
        let tx = c.transaction()?;
        let fechado_ate: i64 = tx.query_row(
            "SELECT fechado_ate FROM relay_tentativas WHERE chave = 1",
            [],
            |r| r.get(0),
        )?;
        if (fechado_ate as u64) > now {
            return Err(RelayError::Fechado {
                ate: fechado_ate as u64,
            });
        }
        tx.execute(
            "DELETE FROM relay_devices WHERE estado = 'pendente' AND pendente_ate <= ?1",
            params![now as i64],
        )?;
        let codigo: Option<(i64, String, String, String)> = tx
            .query_row(
                "SELECT expires_at, tenant, dono, papeis FROM relay_pair_codes
                 WHERE code_hash = ?1",
                params![hash],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()?;
        let (tenant, dono, papeis) = match codigo {
            Some((exp, t, d, p)) if (exp as u64) > now => (t, d, p),
            // Código que existiu e venceu: não é tentativa de adivinhar, não conta erro.
            Some(_) => {
                tx.execute(
                    "DELETE FROM relay_pair_codes WHERE code_hash = ?1",
                    params![hash],
                )?;
                tx.commit()?;
                return Err(RelayError::InvalidCode);
            }
            None => {
                let erros: i64 = tx.query_row(
                    "UPDATE relay_tentativas SET erros = erros + 1 WHERE chave = 1
                     RETURNING erros",
                    [],
                    |r| r.get(0),
                )?;
                if erros >= ERROS_ATE_FECHAR {
                    let ate = now + FECHADO_POR_SECS;
                    tx.execute(
                        "UPDATE relay_tentativas SET erros = 0, fechado_ate = ?1 WHERE chave = 1",
                        params![ate as i64],
                    )?;
                    tracing::warn!(
                        target: "auditoria",
                        ate,
                        "celular: pareamento fechado por {ERROS_ATE_FECHAR} códigos errados"
                    );
                    tx.commit()?;
                    return Err(RelayError::Fechado { ate });
                }
                tx.commit()?;
                return Err(RelayError::InvalidCode);
            }
        };
        // Teto antes de gastar o código: com o teto cheio, o mesmo código vale depois de
        // revogar um aparelho.
        let ocupados: i64 = tx.query_row(
            "SELECT COUNT(*) FROM relay_devices
             WHERE tenant = ?1 AND estado IN ('ativo', 'pendente')",
            params![tenant],
            |r| r.get(0),
        )?;
        if ocupados as usize >= self.max_aparelhos {
            tx.commit()?;
            return Err(RelayError::TetoAparelhos {
                max: self.max_aparelhos,
            });
        }
        tx.execute(
            "DELETE FROM relay_pair_codes WHERE code_hash = ?1",
            params![hash],
        )?;
        tx.execute("UPDATE relay_tentativas SET erros = 0 WHERE chave = 1", [])?;
        let id = format!("dev-{}", random_hex(8));
        let token = format!("{PREFIXO_TOKEN}{id}_{}", random_hex(32));
        let conferencia = format!("{:04}", rand::thread_rng().gen_range(0..10_000u32));
        tx.execute(
            "INSERT INTO relay_devices (id, name, platform, token_hash, paired_at, last_seen,
                 tenant, dono, papeis, estado, conferencia, pendente_ate)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5, ?6, ?7, ?8, 'pendente', ?9, ?10)",
            params![
                id,
                name,
                platform,
                sha256_hex(&token),
                now as i64,
                tenant,
                dono,
                papeis,
                conferencia,
                (now + PENDENTE_TTL_SECS) as i64
            ],
        )?;
        tx.commit()?;
        Ok(Pareamento {
            device: RelayDevice {
                id,
                name: name.to_string(),
                platform: platform.to_string(),
                paired_at: now,
                last_seen: now,
                estado: EstadoAparelho::Pendente,
                papel: papel_leitor(),
                conferencia: Some(conferencia.clone()),
                controle_permitido: false,
                travado: false,
                online: false,
                controle_ligado: false,
                origem_publica: false,
                tela: tela_nenhuma(),
            },
            token,
            conferencia,
        })
    }

    /// Ativa um aparelho pendente do tenant. Pendente vencido é apagado e dá `NaoPendente`.
    pub fn confirmar(&self, tenant: &str, id: &str, now: u64) -> Result<(), RelayError> {
        let c = self.conn();
        let linha: Option<(String, i64)> = c
            .query_row(
                "SELECT estado, pendente_ate FROM relay_devices WHERE id = ?1 AND tenant = ?2",
                params![id, tenant],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        match linha {
            None => Err(RelayError::NotFound),
            Some((estado, ate)) if estado == "pendente" && (ate as u64) > now => {
                c.execute(
                    "UPDATE relay_devices SET estado = 'ativo', conferencia = NULL,
                         last_seen = ?1 WHERE id = ?2",
                    params![now as i64, id],
                )?;
                Ok(())
            }
            Some((estado, _)) => {
                if estado == "pendente" {
                    c.execute("DELETE FROM relay_devices WHERE id = ?1", params![id])?;
                }
                Err(RelayError::NaoPendente)
            }
        }
    }

    /// Muda o papel de um aparelho do tenant (38.3). Só `leitor`, `aprovador` ou `operador`;
    /// o que ele vale continua limitado pelo papel de quem gerou o código.
    pub fn definir_papel(&self, tenant: &str, id: &str, papel: Papel) -> Result<(), RelayError> {
        if !PAPEIS_DO_APARELHO.contains(&papel) {
            return Err(RelayError::PapelInvalido);
        }
        let n = self.conn().execute(
            "UPDATE relay_devices SET papel = ?1 WHERE id = ?2 AND tenant = ?3",
            params![papel.texto(), id, tenant],
        )?;
        if n == 0 {
            Err(RelayError::NotFound)
        } else {
            Ok(())
        }
    }

    /// Recusa (apaga) um aparelho pendente do tenant.
    pub fn recusar(&self, tenant: &str, id: &str) -> Result<(), RelayError> {
        let n = self.conn().execute(
            "DELETE FROM relay_devices WHERE id = ?1 AND tenant = ?2 AND estado = 'pendente'",
            params![id, tenant],
        )?;
        if n == 0 {
            Err(RelayError::NotFound)
        } else {
            Ok(())
        }
    }

    /// Aparelhos do tenant, mais recentes primeiro. Some com os pendentes vencidos.
    pub fn list(&self, tenant: &str, now: u64) -> Result<Vec<RelayDevice>, RelayError> {
        let c = self.conn();
        c.execute(
            "DELETE FROM relay_devices WHERE estado = 'pendente' AND pendente_ate <= ?1",
            params![now as i64],
        )?;
        let mut st = c.prepare(
            "SELECT id, name, platform, paired_at, last_seen, estado, conferencia, papel,
  controle_permitido, aprovacao_travada, tela_pc
 FROM relay_devices WHERE tenant =?1
 ORDER BY paired_at DESC, id",
        )?;
        let rows = st.query_map(params![tenant], |r| {
            let last_seen = r.get::<_, i64>(4)? as u64;
            let mut estado = EstadoAparelho::do_banco(&r.get::<_, String>(5)?);
            if estado == EstadoAparelho::Ativo && last_seen + TOKEN_OCIOSO_SECS <= now {
                estado = EstadoAparelho::Vencido;
            }
            Ok(RelayDevice {
                id: r.get(0)?,
                name: r.get(1)?,
                platform: r.get(2)?,
                paired_at: r.get::<_, i64>(3)? as u64,
                last_seen,
                estado,
                papel: r.get(7)?,
                conferencia: r.get(6)?,
                controle_permitido: r.get::<_, i64>(8)? != 0,
                travado: r.get::<_, i64>(9)? != 0,
                online: false,
                controle_ligado: false,
                origem_publica: false,
                tela: crate::celular::tela::Permissao::do_texto(&r.get::<_, String>(10)?)
                    .unwrap_or(crate::celular::tela::Permissao::Nenhuma)
                    .texto()
                    .to_string(),
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Confere um token de aparelho. Ativo e dentro do prazo atualiza `last_seen` (o
    /// segredo não muda); o resto não muda nada no banco.
    pub fn authenticate(&self, token: &str, now: u64) -> Result<Autenticacao, RelayError> {
        let Some(id) = id_do_token(token) else {
            return Ok(Autenticacao::Invalido);
        };
        let c = self.conn();
        type Linha = (
            String,
            String,
            i64,
            String,
            String,
            String,
            Option<String>,
            i64,
            String,
            i64,
            i64,
        );
        let linha: Option<Linha> = c
            .query_row(
                "SELECT name, estado, last_seen, tenant, dono, papeis, conferencia, pendente_ate,
  papel, aprovacao_travada, controle_permitido
 FROM relay_devices WHERE id =?1 AND token_hash =?2",
                params![id, sha256_hex(token)],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                        r.get(8)?,
                        r.get(9)?,
                        r.get(10)?,
                    ))
                },
            )
            .optional()?;
        let Some((
            nome,
            estado,
            last_seen,
            tenant,
            dono,
            papeis,
            conferencia,
            ate,
            papel,
            travado,
            controle_permitido,
        )) = linha
        else {
            return Ok(Autenticacao::Invalido);
        };
        match EstadoAparelho::do_banco(&estado) {
            EstadoAparelho::Pendente if (ate as u64) > now => Ok(Autenticacao::Pendente {
                id: id.to_string(),
                conferencia: conferencia.unwrap_or_default(),
            }),
            EstadoAparelho::Ativo if (last_seen as u64) + TOKEN_OCIOSO_SECS > now => {
                c.execute(
                    "UPDATE relay_devices SET last_seen = ?1 WHERE id = ?2",
                    params![now.max(last_seen as u64) as i64, id],
                )?;
                Ok(Autenticacao::Ativo(AparelhoAtivo {
                    id: id.to_string(),
                    nome,
                    identidade: Identidade {
                        tenant,
                        dono,
                        papeis: papeis_efetivos(&papel, &papeis_do_texto(&papeis)),
                    },
                    travado: travado != 0,
                    controle_permitido: controle_permitido != 0,
                }))
            }
            _ => Ok(Autenticacao::Invalido),
        }
    }

    /// Apaga todos os aparelhos e códigos (troca de identidade do PC). Devolve quantos
    /// aparelhos saíram.
    pub fn revogar_todos(&self) -> Result<usize, RelayError> {
        let c = self.conn();
        c.execute("DELETE FROM relay_pair_codes", [])?;
        Ok(c.execute("DELETE FROM relay_devices", [])?)
    }

    /// Controle do celular ligado para um aparelho ativo do tenant; não achou = false.
    pub fn controle_permitido(&self, tenant: &str, id: &str) -> Result<bool, RelayError> {
        let v: Option<i64> = self
            .conn()
            .query_row(
                "SELECT controle_permitido FROM relay_devices
 WHERE id =?1 AND tenant =?2 AND estado = 'ativo'",
                params![id, tenant],
                |r| r.get(0),
            )
            .optional()?;
        Ok(v.is_some_and(|v| v != 0))
    }

    /// Liga ou desliga o controle do celular (ADR-F29-12).
    pub fn definir_controle(&self, tenant: &str, id: &str, ligado: bool) -> Result<(), RelayError> {
        let n = self.conn().execute(
            "UPDATE relay_devices SET controle_permitido =?1 WHERE id =?2 AND tenant = ?3",
            params![ligado as i64, id, tenant],
        )?;
        if n == 0 {
            Err(RelayError::NotFound)
        } else {
            Ok(())
        }
    }

    /// Permissão da tela do aparelho; texto desconhecido no banco vale `Nenhuma`.
    pub fn permissao_tela(
        &self,
        tenant: &str,
        id: &str,
    ) -> Result<crate::celular::tela::Permissao, RelayError> {
        let v: Option<String> = self
            .conn()
            .query_row(
                "SELECT tela_pc FROM relay_devices WHERE id = ?1 AND tenant = ?2",
                params![id, tenant],
                |r| r.get(0),
            )
            .optional()?;
        Ok(
            v.and_then(|t| crate::celular::tela::Permissao::do_texto(&t))
                .unwrap_or(crate::celular::tela::Permissao::Nenhuma),
        )
    }

    pub fn definir_tela(
        &self,
        tenant: &str,
        id: &str,
        permissao: crate::celular::tela::Permissao,
    ) -> Result<(), RelayError> {
        let n = self.conn().execute(
            "UPDATE relay_devices SET tela_pc = ?1 WHERE id = ?2 AND tenant = ?3",
            params![permissao.texto(), id, tenant],
        )?;
        if n == 0 {
            Err(RelayError::NotFound)
        } else {
            Ok(())
        }
    }

    /// A pasta do PC que os celulares podem ler (95.4); `None` até o dono escolher.
    pub fn pasta(&self, tenant: &str) -> Result<Option<String>, RelayError> {
        Ok(self
            .conn()
            .query_row(
                "SELECT pasta FROM relay_pasta WHERE tenant = ?1",
                params![tenant],
                |r| r.get(0),
            )
            .optional()?)
    }

    pub fn definir_pasta(&self, tenant: &str, pasta: Option<&str>) -> Result<(), RelayError> {
        match pasta {
            Some(p) => self.conn().execute(
                "INSERT INTO relay_pasta (tenant, pasta) VALUES (?1, ?2)
                 ON CONFLICT(tenant) DO UPDATE SET pasta = excluded.pasta",
                params![tenant, p],
            )?,
            None => self
                .conn()
                .execute("DELETE FROM relay_pasta WHERE tenant = ?1", params![tenant])?,
        };
        Ok(())
    }

    /// Trava as aprovações do aparelho (PINs errados).
    pub fn travar_aprovacao(&self, tenant: &str, id: &str) -> Result<(), RelayError> {
        self.definir_travado(tenant, id, true)
    }

    /// Destrava as aprovações do aparelho.
    pub fn destravar_aprovacao(&self, tenant: &str, id: &str) -> Result<(), RelayError> {
        self.definir_travado(tenant, id, false)
    }

    fn definir_travado(&self, tenant: &str, id: &str, travado: bool) -> Result<(), RelayError> {
        let n = self.conn().execute(
            "UPDATE relay_devices SET aprovacao_travada = ?1 WHERE id = ?2 AND tenant = ?3",
            params![travado, id, tenant],
        )?;
        if n == 0 {
            Err(RelayError::NotFound)
        } else {
            Ok(())
        }
    }

    /// Aparelho ativo por id, sem token e sem renovar `last_seen` (mesmas regras de
    /// `authenticate`: estado ativo e dentro do prazo de ociosidade).
    pub fn ativo_por_id(&self, id: &str, now: u64) -> Result<Option<AparelhoAtivo>, RelayError> {
        let c = self.conn();
        let linha: Option<(String, i64, AparelhoAtivo)> = c
            .query_row(
                "SELECT estado, last_seen, id, name, tenant, dono, papeis, aprovacao_travada,
                        controle_permitido, papel
                 FROM relay_devices WHERE id = ?1",
                params![id],
                |r| {
                    let papeis: String = r.get(6)?;
                    let papel: String = r.get(9)?;
                    let aparelho = AparelhoAtivo {
                        id: r.get(2)?,
                        nome: r.get(3)?,
                        identidade: Identidade {
                            tenant: r.get(4)?,
                            dono: r.get(5)?,
                            papeis: papeis_efetivos(&papel, &papeis_do_texto(&papeis)),
                        },
                        travado: r.get::<_, i64>(7)? != 0,
                        controle_permitido: r.get::<_, i64>(8)? != 0,
                    };
                    Ok((r.get(0)?, r.get(1)?, aparelho))
                },
            )
            .optional()?;
        Ok(linha
            .filter(|(estado, visto, _)| {
                EstadoAparelho::do_banco(estado) == EstadoAparelho::Ativo
                    && (*visto as u64) + TOKEN_OCIOSO_SECS > now
            })
            .map(|(_, _, aparelho)| aparelho))
    }

    /// Registra a chave do túnel do aparelho, só se ele está ativo. Chave que já é de outro
    /// aparelho não troca de dono.
    pub fn definir_chave_fora(
        &self,
        tenant: &str,
        id: &str,
        chave: &str,
    ) -> Result<(), RelayError> {
        let c = self.conn();
        let de_outro: bool = c.query_row(
            "SELECT EXISTS(SELECT 1 FROM relay_devices WHERE chave_fora = ?1 AND id != ?2)",
            params![chave, id],
            |r| r.get(0),
        )?;
        if de_outro {
            return Err(RelayError::ChaveDeOutro);
        }
        let n = c.execute(
            "UPDATE relay_devices SET chave_fora = ?1
             WHERE id = ?2 AND tenant = ?3 AND estado = 'ativo'",
            params![chave, id, tenant],
        )?;
        if n == 0 {
            return Err(RelayError::NotFound);
        }
        Ok(())
    }

    /// Id do aparelho ativo e dentro do prazo de ociosidade (como em `ativo_por_id`) dono da
    /// chave do túnel.
    pub fn aparelho_da_chave_fora(
        &self,
        chave: &str,
        now: u64,
    ) -> Result<Option<String>, RelayError> {
        let id: Option<String> = self
            .conn()
            .query_row(
                "SELECT id FROM relay_devices WHERE chave_fora = ?1",
                params![chave],
                |r| r.get(0),
            )
            .optional()?;
        Ok(match id {
            Some(id) => self.ativo_por_id(&id, now)?.map(|a| a.id),
            None => None,
        })
    }

    /// Se o aparelho tem chave do túnel registrada.
    pub fn tem_chave_fora(&self, id: &str) -> Result<bool, RelayError> {
        let c = self.conn();
        let n: i64 = c.query_row(
            "SELECT COUNT(*) FROM relay_devices WHERE id = ?1 AND chave_fora IS NOT NULL",
            params![id],
            |r| r.get(0),
        )?;
        Ok(n > 0)
    }

    /// Revoga o aparelho do tenant (o token deixa de valer).
    pub fn revoke(&self, tenant: &str, device_id: &str) -> Result<(), RelayError> {
        let n = self.conn().execute(
            "DELETE FROM relay_devices WHERE id = ?1 AND tenant = ?2",
            params![device_id, tenant],
        )?;
        if n == 0 {
            Err(RelayError::NotFound)
        } else {
            Ok(())
        }
    }
}

/// Estado do router de relay.
#[derive(Clone)]
pub struct RelayState {
    pub store: Arc<RelayStore>,
    /// Canais WebSocket abertos dos aparelhos (ADR-F29-12).
    pub canais: Arc<crate::celular::aparelhos::CanaisCelular>,
    /// Pedidos de pareamento por origem (só a porta do celular passa a origem).
    pub limite: Arc<LimitePorMinuto<IpAddr>>,
    /// Pedidos por minuto de cada aparelho pareado (SEGURANCA D1).
    pub limite_aparelho: Arc<LimitePorMinuto<String>>,
    /// Aparelhos que já conectaram de um endereço da internet (SEGURANCA E6).
    pub origem_publica: Arc<Mutex<HashSet<String>>>,
    /// Com a porta do celular ligada: endereços, impressão do certificado e nome do PC que
    /// vão no QR. Desligada, o QR leva só o código.
    pub qr: Arc<std::sync::RwLock<Option<DadosQr>>>,
    /// Por que a porta do celular não ligou (porta ocupada, certificado), para o painel.
    pub erro_porta: Arc<std::sync::RwLock<Option<String>>>,
    /// Destino do túnel QUIC (fora de casa) quando o PC está no ar; `None` se desligado.
    pub fora: Arc<std::sync::RwLock<Option<zylos_celular_tunel::Destino>>>,
    /// Por que o túnel não ligou (chave, pontes, ouvinte), para o painel.
    pub erro_fora: Arc<std::sync::RwLock<Option<String>>>,
    /// A tela do PC aberta num celular (F95).
    pub tela: Arc<crate::celular::tela::TelaDoPc>,
}

/// O que o QR leva além do código (29.B3).
#[derive(Debug, Clone)]
pub struct DadosQr {
    pub enderecos: Vec<std::net::SocketAddr>,
    pub impressao: String,
    pub nome_pc: String,
}

impl RelayState {
    /// Conteúdo do QR para um código.
    pub fn payload(&self, codigo: &str) -> String {
        match &*self.qr.read().unwrap_or_else(|p| p.into_inner()) {
            Some(q) => {
                crate::celular::tls::payload_qr(codigo, &q.enderecos, &q.impressao, &q.nome_pc)
            }
            None => format!("zylos://parear?c={codigo}"),
        }
    }
}

impl RelayState {
    /// Abre `ZYLOS_RELAY_DB` (padrão `<pasta de dados>/relay.db`); se falhar, cai para memória.
    pub fn from_env() -> Self {
        let path = crate::dados::caminho_ou("ZYLOS_RELAY_DB", "relay.db");
        let mut store = RelayStore::open(&path).unwrap_or_else(|e| {
            tracing::warn!(error = ?e, path = %path, "relay: falha ao abrir store, usando memória");
            RelayStore::open(":memory:").expect("sqlite em memória")
        });
        if let Some(n) = std::env::var("ZYLOS_CELULAR_MAX_APARELHOS")
            .ok()
            .and_then(|v| v.trim().parse::<usize>().ok())
            .filter(|n| (1..=50).contains(n))
        {
            store = store.com_max_aparelhos(n);
        }
        Self {
            store: Arc::new(store),
            canais: Arc::default(),
            limite: Arc::default(),
            limite_aparelho: Arc::default(),
            origem_publica: Arc::default(),
            qr: Arc::default(),
            erro_porta: Arc::default(),
            fora: Arc::default(),
            erro_fora: Arc::default(),
            tela: Arc::default(),
        }
    }

    /// Store em memória (testes).
    pub fn in_memory() -> Self {
        Self {
            store: Arc::new(RelayStore::open(":memory:").expect("sqlite em memória")),
            canais: Arc::default(),
            limite: Arc::default(),
            limite_aparelho: Arc::default(),
            origem_publica: Arc::default(),
            qr: Arc::default(),
            erro_porta: Arc::default(),
            fora: Arc::default(),
            erro_fora: Arc::default(),
            tela: Arc::default(),
        }
    }
}

fn err(status: StatusCode, msg: &str) -> Response {
    (status, Json(json!({ "error": msg }))).into_response()
}

fn db_err(e: RelayError) -> Response {
    match e {
        RelayError::InvalidCode => err(StatusCode::BAD_REQUEST, "invalid_or_expired_code"),
        RelayError::NotFound => err(StatusCode::NOT_FOUND, "device_not_found"),
        RelayError::NaoPendente => err(StatusCode::CONFLICT, "nao_pendente_ou_vencido"),
        RelayError::ChaveDeOutro => err(StatusCode::CONFLICT, "chave"),
        RelayError::TetoAparelhos { max } => err(
            StatusCode::CONFLICT,
            &format!("limite de {max} aparelhos atingido; revogue um no PC"),
        ),
        RelayError::PapelInvalido => err(
            StatusCode::BAD_REQUEST,
            "papel do aparelho deve ser leitor, aprovador ou operador",
        ),
        RelayError::Fechado { ate } => {
            let espera = ate.saturating_sub(now_secs()).max(1);
            (
                StatusCode::TOO_MANY_REQUESTS,
                [(axum::http::header::RETRY_AFTER, espera.to_string())],
                Json(json!({ "error": "pareamento_fechado", "tentar_em": ate })),
            )
                .into_response()
        }
        RelayError::Db(d) => {
            tracing::error!(error = %d, "relay store");
            err(StatusCode::INTERNAL_SERVER_ERROR, "relay_store_error")
        }
    }
}

async fn post_pair_code(
    State(st): State<RelayState>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
) -> Response {
    let (code, expires_at) = match st.store.issue_code(now_secs(), &quem) {
        Ok(v) => v,
        Err(e) => return db_err(e),
    };
    let payload = st.payload(&code);
    match qr_svg(&payload) {
        Ok(svg) => (
            StatusCode::CREATED,
            Json(PairCode {
                code,
                expires_at,
                payload,
                qr_svg: svg,
            }),
        )
            .into_response(),
        Err(e) => {
            tracing::error!(error = %e, "relay: falha ao gerar QR");
            err(StatusCode::INTERNAL_SERVER_ERROR, "qr_error")
        }
    }
}

/// Pedido de pareamento. Aceita os nomes do F29 (`codigo`, `nome`, `plataforma`) e os
/// antigos.
#[derive(Deserialize)]
pub struct PairRequest {
    #[serde(alias = "codigo")]
    code: String,
    #[serde(alias = "nome")]
    device_name: String,
    #[serde(default, alias = "plataforma")]
    platform: Option<String>,
}

async fn post_pair(
    State(st): State<RelayState>,
    // O dispositivo entra na instalação: quem pareia é quem a administra (F16, auditoria).
    _quem: IdentidadeAdmin,
    Json(req): Json<PairRequest>,
) -> Response {
    // A porta principal só atende a própria máquina (local_guard): sem conta por origem.
    parear(&st, None, req)
}

/// Consome o código e responde `{device, token, conferencia}` (201). Compartilhado com a
/// rota de pareamento da porta do celular, que passa a `origem`: pública dá 403
/// (`origem_publica`); mais de 5 pedidos por minuto da mesma origem dá 429.
pub fn parear(st: &RelayState, origem: Option<IpAddr>, req: PairRequest) -> Response {
    if let Some(ip) = origem {
        if !crate::celular::acesso::origem_privada(ip) {
            tracing::warn!(target: "auditoria", %ip, "celular: pareamento de origem pública recusado");
            return err(StatusCode::FORBIDDEN, "origem_publica");
        }
        if !st
            .limite
            .permitir(ip.to_canonical(), PEDIDOS_POR_MINUTO, now_secs())
        {
            return (
                StatusCode::TOO_MANY_REQUESTS,
                [(axum::http::header::RETRY_AFTER, "60")],
                Json(json!({ "error": "pedidos_demais" })),
            )
                .into_response();
        }
    }
    let name = req.device_name.trim();
    if name.is_empty() || name.chars().count() > 100 || name.chars().any(char::is_control) {
        return err(StatusCode::BAD_REQUEST, "invalid_device_name");
    }
    let platform = match req
        .platform
        .as_deref()
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("android") => "android",
        Some("ios") => "ios",
        _ => "other",
    };
    match st.store.pair(&req.code, name, platform, now_secs()) {
        Ok(p) => (
            StatusCode::CREATED,
            Json(json!({
                "device": p.device,
                "token": p.token,
                "conferencia": p.conferencia,
                "pendente_ate": p.device.paired_at + PENDENTE_TTL_SECS,
            })),
        )
            .into_response(),
        Err(e) => db_err(e),
    }
}

async fn get_devices(
    State(st): State<RelayState>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
) -> Response {
    match st.store.list(&quem.tenant, now_secs()) {
        Ok(mut devices) => {
            // online/controle_ligado vêm do canal aberto agora, não do banco.
            let ligados = st.canais.online(&quem.tenant);
            let de_fora = st.origem_publica.lock().unwrap_or_else(|p| p.into_inner());
            for d in &mut devices {
                let ligado = ligados.iter().find(|l| l.id == d.id);
                d.online = ligado.is_some();
                d.controle_ligado = ligado.is_some_and(|l| l.controle);
                d.origem_publica = de_fora.contains(&d.id);
            }
            Json(json!({ "total": devices.len(), "devices": devices })).into_response()
        }
        Err(e) => db_err(e),
    }
}

#[derive(Deserialize)]
struct ControleRequest {
    permitido: bool,
}

/// `POST /hermes/desktop/relay/devices/:id/controle` `{permitido}` — liga/desliga o
/// controle do celular (ADR-F29-12).
async fn post_controle(
    State(st): State<RelayState>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
    Path(id): Path<String>,
    Json(req): Json<ControleRequest>,
) -> Response {
    match st.store.definir_controle(&quem.tenant, &id, req.permitido) {
        Ok(()) => {
            tracing::info!(target: "auditoria", aparelho = %id, permitido = req.permitido, por = %quem.dono, "celular: controle do celular mudou");
            Json(json!({ "device_id": id, "controle_permitido": req.permitido })).into_response()
        }
        Err(e) => db_err(e),
    }
}

/// `POST /hermes/desktop/relay/devices/:id/destravar` — destrava as aprovações do aparelho.
async fn post_destravar(
    State(st): State<RelayState>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
    Path(id): Path<String>,
) -> Response {
    match st.store.destravar_aprovacao(&quem.tenant, &id) {
        Ok(()) => {
            tracing::info!(target: "auditoria", aparelho = %id, por = %quem.dono, "celular: aprovações destravadas");
            Json(json!({ "device_id": id, "travado": false })).into_response()
        }
        Err(e) => db_err(e),
    }
}

#[derive(Deserialize)]
struct RevokeRequest {
    /// Aceita `device_id` ou o nome antigo `token_id`.
    #[serde(alias = "token_id")]
    device_id: String,
}

async fn post_confirmar(
    State(st): State<RelayState>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
    Path(id): Path<String>,
) -> Response {
    match st.store.confirmar(&quem.tenant, &id, now_secs()) {
        Ok(()) => {
            tracing::info!(target: "auditoria", aparelho = %id, por = %quem.dono, "celular: pareamento confirmado");
            Json(json!({ "confirmado": true, "device_id": id })).into_response()
        }
        Err(e) => db_err(e),
    }
}

#[derive(Deserialize)]
struct TelaRequest {
    permissao: String,
}

/// `POST /hermes/desktop/relay/devices/:id/tela` `{permissao}` — o que o aparelho pode com
/// a tela do PC (95.1). Baixar a permissão encerra a sessão daquele aparelho.
async fn post_tela(
    State(st): State<RelayState>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
    Path(id): Path<String>,
    Json(req): Json<TelaRequest>,
) -> Response {
    let Some(permissao) = crate::celular::tela::Permissao::do_texto(&req.permissao) else {
        return err(StatusCode::UNPROCESSABLE_ENTITY, "permissao_invalida");
    };
    let anterior = st.store.permissao_tela(&quem.tenant, &id);
    match st.store.definir_tela(&quem.tenant, &id, permissao) {
        Ok(()) => {
            if anterior.is_ok_and(|a| a > permissao) {
                st.tela.parar_aparelho(&id, "permissão mudada no PC");
            }
            tracing::info!(target: "auditoria", aparelho = %id, permissao = permissao.texto(), por = %quem.dono, "celular: permissão da tela mudou");
            Json(json!({ "device_id": id, "permissao": permissao.texto() })).into_response()
        }
        Err(e) => db_err(e),
    }
}

/// `GET /hermes/desktop/relay/tela` — quem está com a tela do PC aberta.
async fn get_tela(
    State(st): State<RelayState>,
    IdentidadeAdmin(_quem): IdentidadeAdmin,
) -> Response {
    match st.tela.situacao() {
        Some(s) => Json(json!({
            "aberta": true, "aparelho": s.aparelho, "nome": s.nome, "modo": s.modo, "segundos": s.segundos
        }))
        .into_response(),
        None => Json(json!({ "aberta": false })).into_response(),
    }
}

/// `POST /hermes/desktop/relay/tela/parar` — encerra a sessão da tela do PC.
async fn post_tela_parar(
    State(st): State<RelayState>,
    IdentidadeAdmin(_quem): IdentidadeAdmin,
) -> Response {
    st.tela.parar("parada no PC");
    Json(json!({ "parada": true })).into_response()
}

#[derive(Deserialize)]
struct PapelRequest {
    papel: String,
}

/// `POST /hermes/desktop/relay/devices/:id/papel` `{papel}` — o dono muda o papel do
/// aparelho no PC (38.3). Vale no próximo pedido do celular.
async fn post_papel(
    State(st): State<RelayState>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
    Path(id): Path<String>,
    Json(req): Json<PapelRequest>,
) -> Response {
    let Some(papel) = Papel::do_texto(&req.papel) else {
        return db_err(RelayError::PapelInvalido);
    };
    match st.store.definir_papel(&quem.tenant, &id, papel) {
        Ok(()) => {
            tracing::info!(target: "auditoria", aparelho = %id, papel = papel.texto(), por = %quem.dono, "celular: papel do aparelho mudou");
            Json(json!({ "device_id": id, "papel": papel })).into_response()
        }
        Err(e) => db_err(e),
    }
}

async fn post_recusar(
    State(st): State<RelayState>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
    Path(id): Path<String>,
) -> Response {
    match st.store.recusar(&quem.tenant, &id) {
        Ok(()) => {
            tracing::warn!(target: "auditoria", aparelho = %id, por = %quem.dono, "celular: pareamento recusado");
            Json(json!({ "recusado": true, "device_id": id })).into_response()
        }
        Err(e) => db_err(e),
    }
}

async fn delete_revoke(
    State(st): State<RelayState>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
    Json(req): Json<RevokeRequest>,
) -> Response {
    match st.store.revoke(&quem.tenant, &req.device_id) {
        Ok(()) => {
            st.canais.derrubar(&req.device_id);
            st.tela.parar_aparelho(&req.device_id, "aparelho revogado");
            Json(json!({ "revoked": true, "device_id": req.device_id })).into_response()
        }
        Err(e) => db_err(e),
    }
}

/// `POST /api/v1/celular/parear` — o mesmo pareamento, com a origem do socket quando o
/// pedido vem pela porta do celular (sem endereço lá, a origem conta como pública: 403).
async fn post_celular_parear(
    State(st): State<RelayState>,
    conexao: Option<ConnectInfo<SocketAddr>>,
    porta: Option<Extension<PelaPortaDoCelular>>,
    Json(req): Json<PairRequest>,
) -> Response {
    let origem = porta.map(|_| {
        conexao
            .map(|ConnectInfo(a)| a.ip())
            .unwrap_or(IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED))
    });
    parear(&st, origem, req)
}

/// `GET /api/v1/celular/eu` — o aparelho pergunta o próprio estado (o app consulta a cada
/// 2 s enquanto pendente). Só existe pela porta do celular.
async fn get_celular_eu(
    State(st): State<RelayState>,
    ativo: Option<Extension<AparelhoAtivo>>,
    pendente: Option<Extension<AparelhoPendente>>,
) -> Response {
    match (ativo, pendente) {
        (Some(Extension(a)), _) => {
            let registrada = st.store.tem_chave_fora(&a.id).unwrap_or(false);
            let fora = st
                .fora
                .read()
                .unwrap_or_else(|p| p.into_inner())
                .clone()
                .map(|d| json!({ "id": d.id, "pontes": d.pontes, "registrada": registrada }));
            Json(json!({
            "id": a.id,
            "nome": a.nome,
            "estado": EstadoAparelho::Ativo,
            // 38.3: o app mostra só os botões que o papel deixa usar.
            "papel": a.identidade.papeis.iter().min().copied().unwrap_or(Papel::Leitor),
             "travado": a.travado,
            "controle_permitido": a.controle_permitido,
            "pode": {
            "ler": true,
            "aprovar": a.identidade.pode_aprovar() && !a.travado,
             "executar": a.identidade.pode_executar(),
            },
            "fora": fora,
            }))
            .into_response()
        }
        (None, Some(Extension(p))) => Json(json!({
            "id": p.id,
            "estado": EstadoAparelho::Pendente,
            "conferencia": p.conferencia,
        }))
        .into_response(),
        (None, None) => err(StatusCode::NOT_FOUND, "so_pela_porta_do_celular"),
    }
}

/// `DELETE /api/v1/celular/eu` — Desparear pelo celular: revoga o próprio token no PC.
async fn delete_celular_eu(
    State(st): State<RelayState>,
    ativo: Option<Extension<AparelhoAtivo>>,
) -> Response {
    let Some(Extension(a)) = ativo else {
        return err(StatusCode::NOT_FOUND, "so_pela_porta_do_celular");
    };
    match st.store.revoke(&a.identidade.tenant, &a.id) {
        Ok(()) => {
            st.canais.derrubar(&a.id);
            st.tela.parar_aparelho(&a.id, "aparelho revogado");
            tracing::info!(target: "auditoria", aparelho = %a.id, "celular: despareado pelo próprio celular");
            Json(json!({ "revogado": true, "device_id": a.id })).into_response()
        }
        Err(e) => db_err(e),
    }
}

/// `POST /api/v1/celular/eu/travar` — o próprio celular trava as aprovações (PINs errados).
async fn post_celular_eu_travar(
    State(st): State<RelayState>,
    ativo: Option<Extension<AparelhoAtivo>>,
) -> Response {
    let Some(Extension(a)) = ativo else {
        return err(StatusCode::NOT_FOUND, "so_pela_porta_do_celular");
    };
    match st.store.travar_aprovacao(&a.identidade.tenant, &a.id) {
        Ok(()) => {
            tracing::warn!(target: "auditoria", aparelho = %a.id, "celular: aprovações travadas por PINs errados");
            Json(json!({ "travado": true, "device_id": a.id })).into_response()
        }
        Err(e) => db_err(e),
    }
}

/// `GET /hermes/desktop/relay/celular` — estado da porta do celular para o painel do PC.
async fn get_estado_celular(State(st): State<RelayState>, _quem: IdentidadeAdmin) -> Response {
    let qr = st.qr.read().unwrap_or_else(|p| p.into_inner()).clone();
    let erro = st
        .erro_porta
        .read()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    let fora = st.fora.read().unwrap_or_else(|p| p.into_inner()).is_some();
    let erro_fora = st
        .erro_fora
        .read()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    Json(json!({
        "ligada": qr.is_some(),
        "enderecos": qr.as_ref().map(|q| q.enderecos.iter().map(|a| a.to_string()).collect::<Vec<_>>()).unwrap_or_default(),
        "impressao": qr.as_ref().map(|q| q.impressao.clone()),
        "nome_pc": qr.as_ref().map(|q| q.nome_pc.clone()),
        "erro": erro,
        "fora": fora,
        "erro_fora": erro_fora,
    }))
    .into_response()
}

#[derive(Deserialize)]
struct PedidoFora {
    /// Chave pública do túnel do aparelho.
    chave: String,
}

/// `POST /api/v1/celular/eu/fora` — registra a chave do túnel do próprio aparelho.
/// Só pela rede privada (a chave só é registrada em casa) e só com o túnel ligado.
async fn post_celular_eu_fora(
    State(st): State<RelayState>,
    ativo: Option<Extension<AparelhoAtivo>>,
    conexao: Option<ConnectInfo<SocketAddr>>,
    Json(req): Json<PedidoFora>,
) -> Response {
    let Some(Extension(a)) = ativo else {
        return err(StatusCode::NOT_FOUND, "so_pela_porta_do_celular");
    };
    // O túnel chega com um endereço que não é privado (`fora::ORIGEM_TUNEL`).
    if !conexao.is_some_and(|ConnectInfo(o)| crate::celular::acesso::origem_privada(o.ip())) {
        return err(StatusCode::FORBIDDEN, "rede");
    }
    let destino = st.fora.read().unwrap_or_else(|p| p.into_inner()).clone();
    let Some(destino) = destino else {
        return err(StatusCode::CONFLICT, "desligado");
    };
    let chave = req.chave;
    if !zylos_celular_tunel::id_valido(&chave) {
        return err(StatusCode::BAD_REQUEST, "chave");
    }
    let store = st.store.clone();
    let id = a.id.clone();
    let tenant = a.identidade.tenant.clone();
    let dono = id.clone();
    let r =
        tokio::task::spawn_blocking(move || store.definir_chave_fora(&tenant, &dono, &chave)).await;
    match r {
        Ok(Ok(())) => {
            tracing::info!(target: "auditoria", aparelho = %id, "celular: chave do túnel registrada");
            Json(destino).into_response()
        }
        Ok(Err(e)) => db_err(e),
        Err(_) => err(StatusCode::INTERNAL_SERVER_ERROR, "relay_store_error"),
    }
}

/// `POST /hermes/desktop/relay/trocar-identidade` — gera certificado novo e desfaz todos os
/// pareamentos (SEGURANCA E5). O certificado novo vale depois que o gateway reinicia (o
/// desktop reinicia em seguida); até lá nenhum aparelho antigo entra, porque os tokens
/// sumiram.
async fn post_trocar_identidade(
    State(st): State<RelayState>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
) -> Response {
    let pasta = crate::celular::tls::pasta_padrao();
    let nome = crate::celular::tls::nome_do_pc();
    let store = st.store.clone();
    let canais = st.canais.clone();
    let r = tokio::task::spawn_blocking(move || {
        let n = store.revogar_todos()?;
        let id = crate::celular::tls::IdentidadeTls::trocar(&pasta, &nome)
            .map_err(|e| RelayError::Db(e.to_string()))?;
        // O túnel também muda de identidade: quem tinha o endereço antigo não acha mais o PC.
        crate::celular::fora::trocar_chave(&pasta).map_err(|e| RelayError::Db(e.to_string()))?;
        Ok::<_, RelayError>((n, id.impressao))
    })
    .await;
    match r {
        Ok(Ok((n, impressao))) => {
            canais.derrubar_todos();
            st.tela.parar("aparelhos revogados");
            tracing::warn!(target: "auditoria", por = %quem.dono, aparelhos = n, "celular: identidade do PC trocada");
            Json(json!({ "impressao": impressao, "aparelhos_revogados": n, "reiniciar": true }))
                .into_response()
        }
        Ok(Err(e)) => db_err(e),
        Err(_) => err(StatusCode::INTERNAL_SERVER_ERROR, "relay_store_error"),
    }
}

/// Router do relay (paths completos sob `/api/v1`).
pub fn create_relay_router(state: RelayState) -> Router {
    Router::new()
        .route("/hermes/desktop/relay/pair-code", post(post_pair_code))
        .route("/hermes/desktop/relay/pair", post(post_pair))
        .route("/hermes/desktop/relay/devices", get(get_devices))
        .route(
            "/hermes/desktop/relay/devices/:id/confirmar",
            post(post_confirmar),
        )
        .route(
            "/hermes/desktop/relay/devices/:id/recusar",
            post(post_recusar),
        )
        .route("/hermes/desktop/relay/devices/:id/papel", post(post_papel))
        .route(
            "/hermes/desktop/relay/devices/:id/controle",
            post(post_controle),
        )
        .route(
            "/hermes/desktop/relay/devices/:id/destravar",
            post(post_destravar),
        )
        .route("/hermes/desktop/relay/devices/:id/tela", post(post_tela))
        .route("/hermes/desktop/relay/tela", get(get_tela))
        .route("/hermes/desktop/relay/tela/parar", post(post_tela_parar))
        .route("/hermes/desktop/relay/tokens/revoke", delete(delete_revoke))
        .route("/hermes/desktop/relay/celular", get(get_estado_celular))
        .route(
            "/hermes/desktop/relay/trocar-identidade",
            post(post_trocar_identidade),
        )
        .route("/celular/parear", post(post_celular_parear))
        .route("/celular/eu", get(get_celular_eu).delete(delete_celular_eu))
        .route("/celular/eu/fora", post(post_celular_eu_fora))
        .route("/celular/eu/travar", post(post_celular_eu_travar))
        .route("/celular/canal", get(crate::celular::canal::canal))
        .merge(crate::celular::tela::rotas())
        .merge(crate::celular::pasta::rotas())
        .with_state(state)
}

/// F18.3: as migrações do esquema `relay`, em ordem (versão na tabela `zylos_migracoes`).
const MIGRACOES: &[&str] = &[
    include_str!("../migracoes/relay_api/001_inicial.sql"),
    include_str!("../migracoes/relay_api/002_celular.sql"),
    include_str!("../migracoes/relay_api/003_papel.sql"),
    include_str!("../migracoes/relay_api/004_controle.sql"),
    include_str!("../migracoes/relay_api/005_fora.sql"),
    include_str!("../migracoes/relay_api/006_tela.sql"),
    include_str!("../migracoes/relay_api/007_pasta.sql"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;
    use zylos_agente::TENANT_LOCAL;

    async fn call(
        app: &Router,
        method: &str,
        uri: &str,
        body: Option<serde_json::Value>,
    ) -> (StatusCode, serde_json::Value) {
        let mut b = Request::builder().method(method).uri(uri);
        if body.is_some() {
            b = b.header("content-type", "application/json");
        }
        let req = b
            .body(
                body.map(|v| Body::from(v.to_string()))
                    .unwrap_or_else(Body::empty),
            )
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        let st = resp.status();
        let bytes = axum::body::to_bytes(resp.into_body(), 1 << 20)
            .await
            .unwrap();
        (
            st,
            serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null),
        )
    }

    fn eu() -> Identidade {
        Identidade::local()
    }

    /// Aparelho pareado antes da 004 fica sem controle e sem trava.
    #[test]
    fn migracao_004_deixa_controle_e_travado_falsos() {
        let conn = Connection::open_in_memory().unwrap();
        zylos_migracoes::aplicar_nomeado(&conn, "relay", &MIGRACOES[..3]).unwrap();
        let s = RelayStore {
            conn: Mutex::new(conn),
            max_aparelhos: MAX_APARELHOS,
        };
        let (id, _) = ativo(&s, 100);
        zylos_migracoes::aplicar_nomeado(&s.conn(), "relay", MIGRACOES).unwrap();
        let d = s.list(TENANT_LOCAL, 100).unwrap();
        assert_eq!(d.len(), 1);
        assert!(!d[0].controle_permitido);
        assert!(!d[0].travado);
        assert!(!d[0].online);
        assert!(!d[0].controle_ligado);
        assert!(!s.controle_permitido(TENANT_LOCAL, &id).unwrap());
    }

    /// Travado não decide; destravado volta a decidir.
    #[test]
    fn travado_nao_decide_e_destravar_volta() {
        let s = RelayStore::open(":memory:").unwrap();
        let (id, token) = ativo(&s, 100);
        s.travar_aprovacao(TENANT_LOCAL, &id).unwrap();
        let a = match s.authenticate(&token, 100).unwrap() {
            Autenticacao::Ativo(a) => a,
            _ => panic!("esperava ativo"),
        };
        assert!(a.travado);
        s.destravar_aprovacao(TENANT_LOCAL, &id).unwrap();
        let a = match s.authenticate(&token, 100).unwrap() {
            Autenticacao::Ativo(a) => a,
            _ => panic!("esperava ativo"),
        };
        assert!(!a.travado);
    }

    /// Outro tenant não muda o controle nem o travado.
    #[test]
    fn outro_tenant_nao_muda_controle_nem_trava() {
        let s = RelayStore::open(":memory:").unwrap();
        let (id, _) = ativo(&s, 100);
        for r in [
            s.definir_controle("outro", &id, true),
            s.definir_tela("outro", &id, crate::celular::tela::Permissao::Mexer),
            s.travar_aprovacao("outro", &id),
            s.destravar_aprovacao("outro", &id),
        ] {
            assert!(matches!(r, Err(RelayError::NotFound)), "{r:?}");
        }
        assert!(!s.controle_permitido(TENANT_LOCAL, &id).unwrap());
        assert!(!s.controle_permitido("outro", &id).unwrap());
        assert_eq!(
            s.permissao_tela(TENANT_LOCAL, &id).unwrap(),
            crate::celular::tela::Permissao::Nenhuma
        );
    }

    /// `ativo_por_id` não renova o prazo: o aparelho vence no horário original.
    #[test]
    fn ativo_por_id_nao_renova_prazo() {
        let s = RelayStore::open(":memory:").unwrap();
        let (id, _) = ativo(&s, 100);
        assert!(s.ativo_por_id(&id, 100).unwrap().is_some());
        assert!(s
            .ativo_por_id(&id, 100 + TOKEN_OCIOSO_SECS)
            .unwrap()
            .is_none());
        assert!(s
            .ativo_por_id(&id, 100 + TOKEN_OCIOSO_SECS - 1)
            .unwrap()
            .is_some());
    }

    /// As duas leituras do aparelho respondem com o mesmo papel.
    #[test]
    fn ativo_por_id_vale_o_mesmo_papel_do_token() {
        let s = RelayStore::open(":memory:").unwrap();
        let (id, token) = ativo(&s, 100);
        s.definir_papel(TENANT_LOCAL, &id, Papel::Operador).unwrap();
        let Autenticacao::Ativo(pelo_token) = s.authenticate(&token, 100).unwrap() else {
            panic!("o token devia valer");
        };
        assert_eq!(pelo_token.identidade.papeis, vec![Papel::Operador]);
        assert_eq!(s.ativo_por_id(&id, 100).unwrap(), Some(pelo_token));
    }

    /// A chave do túnel só abre para o aparelho ativo que a registrou (32.12).
    #[test]
    fn chave_fora_so_de_aparelho_ativo_e_sem_troca_de_dono() {
        let s = RelayStore::open(":memory:").unwrap();
        let (id, _) = ativo(&s, 100);
        let (outro, _) = ativo(&s, 100);
        assert!(!s.tem_chave_fora(&id).unwrap());
        s.definir_chave_fora(TENANT_LOCAL, &id, "k1").unwrap();
        assert!(s.tem_chave_fora(&id).unwrap());
        assert_eq!(
            s.aparelho_da_chave_fora("k1", 100).unwrap(),
            Some(id.clone())
        );
        assert_eq!(s.aparelho_da_chave_fora("k2", 100).unwrap(), None);
        assert!(matches!(
            s.definir_chave_fora(TENANT_LOCAL, &outro, "k1"),
            Err(RelayError::ChaveDeOutro)
        ));
        assert!(matches!(
            s.definir_chave_fora("outro", &outro, "k2"),
            Err(RelayError::NotFound)
        ));
        let ocioso = 100 + TOKEN_OCIOSO_SECS;
        assert_eq!(s.aparelho_da_chave_fora("k1", ocioso).unwrap(), None);
        s.revoke(TENANT_LOCAL, &id).unwrap();
        assert_eq!(s.aparelho_da_chave_fora("k1", 100).unwrap(), None);
    }

    /// Pareia e confirma; devolve (id, token).
    fn ativo(s: &RelayStore, now: u64) -> (String, String) {
        let (code, _) = s.issue_code(now, &eu()).unwrap();
        let p = s.pair(&code, "Pixel", "android", now).unwrap();
        s.confirmar(TENANT_LOCAL, &p.device.id, now).unwrap();
        (p.device.id, p.token)
    }

    /// `papeis_efetivos` depende desta ordem (menor = mais forte); papel novo fora do lugar
    /// derruba este teste antes de virar escalada de privilégio.
    #[test]
    fn ordem_dos_papeis_do_mais_forte_ao_mais_fraco() {
        let mut p = vec![
            Papel::Leitor,
            Papel::Admin,
            Papel::Aprovador,
            Papel::DonoTenant,
            Papel::Operador,
        ];
        p.sort();
        assert_eq!(
            p,
            vec![
                Papel::DonoTenant,
                Papel::Admin,
                Papel::Operador,
                Papel::Aprovador,
                Papel::Leitor
            ]
        );
    }

    #[test]
    fn papel_do_aparelho_nunca_passa_de_quem_gerou_o_codigo() {
        assert_eq!(
            papeis_efetivos("leitor", &[Papel::DonoTenant]),
            vec![Papel::Leitor]
        );
        assert_eq!(
            papeis_efetivos("operador", &[Papel::Aprovador]),
            vec![Papel::Aprovador]
        );
        assert_eq!(
            papeis_efetivos("operador", &[Papel::Admin]),
            vec![Papel::Operador]
        );
        assert_eq!(
            papeis_efetivos("admin", &[Papel::DonoTenant]),
            vec![Papel::Leitor]
        );
        assert_eq!(
            papeis_efetivos("lixo", &[Papel::DonoTenant]),
            vec![Papel::Leitor]
        );
        assert_eq!(papeis_efetivos("operador", &[]), vec![Papel::Leitor]);
    }

    #[test]
    fn definir_papel_recusa_admin_e_outro_tenant() {
        let s = RelayStore::open(":memory:").unwrap();
        let (id, _) = ativo(&s, 10);
        assert_eq!(s.list(TENANT_LOCAL, 10).unwrap()[0].papel, "leitor");
        assert!(matches!(
            s.definir_papel(TENANT_LOCAL, &id, Papel::Admin),
            Err(RelayError::PapelInvalido)
        ));
        assert!(matches!(
            s.definir_papel("outro", &id, Papel::Operador),
            Err(RelayError::NotFound)
        ));
        s.definir_papel(TENANT_LOCAL, &id, Papel::Aprovador)
            .unwrap();
        assert_eq!(s.list(TENANT_LOCAL, 10).unwrap()[0].papel, "aprovador");
    }

    #[test]
    fn codigo_expira_e_e_uso_unico() {
        let s = RelayStore::open(":memory:").unwrap();
        let (code, exp) = s.issue_code(1000, &eu()).unwrap();
        assert_eq!(exp, 1000 + PAIR_CODE_TTL_SECS);
        assert!(matches!(
            s.pair(&code, "x", "ios", exp),
            Err(RelayError::InvalidCode)
        ));
        let (code, _) = s.issue_code(1000, &eu()).unwrap();
        let lower = code.to_lowercase().replace('-', "");
        let p = s.pair(&lower, "Pixel", "android", 1001).unwrap();
        assert!(p.token.starts_with("zyl_cel_dev-"));
        assert_eq!(p.conferencia.len(), 4);
        assert!(matches!(
            s.pair(&code, "y", "ios", 1002),
            Err(RelayError::InvalidCode)
        ));
    }

    #[test]
    fn codigo_normaliza_caixa_hifen_e_zero_um() {
        assert_eq!(normalize_code("ab cd-ef0g1"), "ABCDEFOGI");
        assert_eq!(normalize_code("O0-I1"), normalize_code("00-11"));
    }

    #[test]
    fn aparelho_pendente_nao_acessa() {
        let s = RelayStore::open(":memory:").unwrap();
        let (code, _) = s.issue_code(10, &eu()).unwrap();
        let p = s.pair(&code, "Pixel", "android", 11).unwrap();
        assert_eq!(
            s.authenticate(&p.token, 12).unwrap(),
            Autenticacao::Pendente {
                id: p.device.id.clone(),
                conferencia: p.conferencia.clone()
            }
        );
        let lista = s.list(TENANT_LOCAL, 12).unwrap();
        assert_eq!(lista[0].estado, EstadoAparelho::Pendente);
        assert_eq!(
            lista[0].conferencia.as_deref(),
            Some(p.conferencia.as_str())
        );
    }

    #[test]
    fn confirmar_ativa_token_e_aparelho_herda_identidade() {
        let s = RelayStore::open(":memory:").unwrap();
        let quem = Identidade {
            tenant: "acme".into(),
            dono: "acme:ana".into(),
            papeis: vec![Papel::Aprovador, Papel::Operador],
        };
        let (code, _) = s.issue_code(10, &quem).unwrap();
        let p = s.pair(&code, "Pixel", "android", 11).unwrap();
        // Outro tenant não vê nem confirma.
        assert!(matches!(
            s.confirmar(TENANT_LOCAL, &p.device.id, 12),
            Err(RelayError::NotFound)
        ));
        assert!(s.list(TENANT_LOCAL, 12).unwrap().is_empty());
        s.confirmar("acme", &p.device.id, 12).unwrap();
        let Autenticacao::Ativo(a) = s.authenticate(&p.token, 13).unwrap() else {
            panic!("devia estar ativo")
        };
        // 38.3: herda tenant e dono, mas entra só como leitor.
        assert_eq!(
            a.identidade,
            Identidade {
                papeis: vec![Papel::Leitor],
                ..quem.clone()
            }
        );
        assert_eq!(a.id, p.device.id);
        // O dono sobe para operador; vale no próximo pedido.
        s.definir_papel("acme", &p.device.id, Papel::Operador)
            .unwrap();
        let Autenticacao::Ativo(a) = s.authenticate(&p.token, 13).unwrap() else {
            panic!("devia estar ativo")
        };
        assert_eq!(a.identidade.papeis, vec![Papel::Operador]);
        let lista = s.list("acme", 13).unwrap();
        assert_eq!(lista[0].estado, EstadoAparelho::Ativo);
        assert!(lista[0].conferencia.is_none());
        // Confirmar de novo não é pendente.
        assert!(matches!(
            s.confirmar("acme", &p.device.id, 14),
            Err(RelayError::NaoPendente)
        ));
    }

    #[test]
    fn pendente_vence_em_dois_minutos_e_recusar_apaga() {
        let s = RelayStore::open(":memory:").unwrap();
        let (code, _) = s.issue_code(10, &eu()).unwrap();
        let p = s.pair(&code, "Pixel", "android", 10).unwrap();
        let tarde = 10 + PENDENTE_TTL_SECS;
        assert_eq!(
            s.authenticate(&p.token, tarde).unwrap(),
            Autenticacao::Invalido
        );
        assert!(matches!(
            s.confirmar(TENANT_LOCAL, &p.device.id, tarde),
            Err(RelayError::NaoPendente)
        ));
        assert!(s.list(TENANT_LOCAL, tarde).unwrap().is_empty());

        let (code, _) = s.issue_code(10, &eu()).unwrap();
        let p = s.pair(&code, "Pixel", "android", 10).unwrap();
        s.recusar(TENANT_LOCAL, &p.device.id).unwrap();
        assert_eq!(
            s.authenticate(&p.token, 11).unwrap(),
            Autenticacao::Invalido
        );
        assert!(matches!(
            s.recusar(TENANT_LOCAL, &p.device.id),
            Err(RelayError::NotFound)
        ));
    }

    #[test]
    fn token_vence_com_30_dias_sem_uso_e_uso_renova() {
        let s = RelayStore::open(":memory:").unwrap();
        let (id, token) = ativo(&s, 100);
        let quase = 100 + TOKEN_OCIOSO_SECS - 1;
        assert!(matches!(
            s.authenticate(&token, quase).unwrap(),
            Autenticacao::Ativo(_)
        ));
        // O uso atualizou last_seen: mais 29 dias ainda vale.
        let depois = quase + TOKEN_OCIOSO_SECS - 1;
        assert!(matches!(
            s.authenticate(&token, depois).unwrap(),
            Autenticacao::Ativo(_)
        ));
        let vencido = depois + TOKEN_OCIOSO_SECS;
        assert_eq!(
            s.authenticate(&token, vencido).unwrap(),
            Autenticacao::Invalido
        );
        let lista = s.list(TENANT_LOCAL, vencido).unwrap();
        assert_eq!(
            (lista[0].id.as_str(), lista[0].estado),
            (id.as_str(), EstadoAparelho::Vencido)
        );
    }

    #[test]
    fn token_mal_formado_ou_revogado_e_invalido() {
        let s = RelayStore::open(":memory:").unwrap();
        let (id, token) = ativo(&s, 10);
        for ruim in [
            "",
            "zyl_cel_",
            "Bearer x",
            &token[..token.len() - 1],
            &token.replace("zyl_cel_", "zyl_xxx_"),
        ] {
            assert_eq!(
                s.authenticate(ruim, 11).unwrap(),
                Autenticacao::Invalido,
                "{ruim}"
            );
        }
        // Segredo de um aparelho com o id de outro não passa.
        let (_, outro) = ativo(&s, 10);
        let (_, segredo) = outro.rsplit_once('_').unwrap();
        let trocado = format!("{PREFIXO_TOKEN}{id}_{segredo}");
        assert_eq!(
            s.authenticate(&trocado, 11).unwrap(),
            Autenticacao::Invalido
        );
        assert!(matches!(s.revoke("outro", &id), Err(RelayError::NotFound)));
        s.revoke(TENANT_LOCAL, &id).unwrap();
        assert_eq!(s.authenticate(&token, 12).unwrap(), Autenticacao::Invalido);
    }

    #[test]
    fn token_nao_e_persistido_em_claro() {
        let s = RelayStore::open(":memory:").unwrap();
        let (_, token) = ativo(&s, 10);
        let stored: String = s
            .conn()
            .query_row("SELECT token_hash FROM relay_devices", [], |r| r.get(0))
            .unwrap();
        assert_ne!(stored, token);
        assert_eq!(stored, sha256_hex(&token));
    }

    #[test]
    fn persiste_em_arquivo() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub").join("relay.db");
        let p = path.to_str().unwrap();
        let token = {
            let s = RelayStore::open(p).unwrap();
            ativo(&s, 10).1
        };
        let s = RelayStore::open(p).unwrap();
        assert_eq!(s.list(TENANT_LOCAL, 11).unwrap().len(), 1);
        assert!(matches!(
            s.authenticate(&token, 11).unwrap(),
            Autenticacao::Ativo(_)
        ));
    }

    #[test]
    fn banco_antigo_migra_e_aparelho_antigo_fica_legado() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("relay.db");
        {
            let c = Connection::open(&path).unwrap();
            c.execute_batch(
                "CREATE TABLE relay_devices (id TEXT PRIMARY KEY, name TEXT NOT NULL,
                    platform TEXT NOT NULL, token_hash TEXT NOT NULL UNIQUE,
                    paired_at INTEGER NOT NULL, last_seen INTEGER NOT NULL);
                 CREATE TABLE relay_pair_codes (code_hash TEXT PRIMARY KEY,
                    expires_at INTEGER NOT NULL);",
            )
            .unwrap();
            let antigo = "a".repeat(64);
            c.execute(
                "INSERT INTO relay_devices VALUES ('dev-velho', 'iPhone', 'ios', ?1, 5, 5)",
                params![sha256_hex(&antigo)],
            )
            .unwrap();
        }
        let p = path.to_str().unwrap();
        let s = RelayStore::open(p).unwrap();
        let lista = s.list(TENANT_LOCAL, 10).unwrap();
        assert_eq!(lista[0].estado, EstadoAparelho::Legado);
        assert_eq!(
            s.authenticate(&"a".repeat(64), 10).unwrap(),
            Autenticacao::Invalido
        );
        // Abrir de novo (já migrado) não falha, e o fluxo novo funciona no banco migrado.
        let s = RelayStore::open(p).unwrap();
        ativo(&s, 20);
        s.revoke(TENANT_LOCAL, "dev-velho").unwrap();
    }

    #[tokio::test]
    async fn rotas_pareamento_confirmacao_e_revogacao() {
        let app = create_relay_router(RelayState::in_memory())
            .layer(axum::middleware::from_fn(crate::identidade::modo_local));
        let (st, v) = call(&app, "GET", "/hermes/desktop/relay/devices", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(v["total"], 0);

        let (st, v) = call(&app, "POST", "/hermes/desktop/relay/pair-code", None).await;
        assert_eq!(st, StatusCode::CREATED);
        let code = v["code"].as_str().unwrap().to_string();
        assert_eq!(code.len(), 9);
        assert!(v["qr_svg"].as_str().unwrap().contains("<svg"));
        assert_eq!(v["payload"], format!("zylos://parear?c={code}"));

        let (st, v) = call(
            &app,
            "POST",
            "/hermes/desktop/relay/pair",
            Some(json!({"code": "ZZZZ-ZZZZ", "device_name": "x"})),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert_eq!(v["error"], "invalid_or_expired_code");

        for nome in ["", "  ", &"x".repeat(101), "a\nb"] {
            let (st, v) = call(
                &app,
                "POST",
                "/hermes/desktop/relay/pair",
                Some(json!({"codigo": code, "nome": nome})),
            )
            .await;
            assert_eq!(
                (st, v["error"].as_str()),
                (StatusCode::BAD_REQUEST, Some("invalid_device_name"))
            );
        }

        let (st, v) = call(
            &app,
            "POST",
            "/hermes/desktop/relay/pair",
            Some(json!({"codigo": code, "nome": "Pixel 8", "plataforma": "Android"})),
        )
        .await;
        assert_eq!(st, StatusCode::CREATED);
        assert_eq!(v["device"]["platform"], "android");
        assert_eq!(v["device"]["estado"], "pendente");
        let conferencia = v["conferencia"].as_str().unwrap().to_string();
        assert!(v["token"].as_str().unwrap().starts_with(PREFIXO_TOKEN));
        let id = v["device"]["id"].as_str().unwrap().to_string();

        let (_, v) = call(&app, "GET", "/hermes/desktop/relay/devices", None).await;
        assert_eq!(v["total"], 1);
        assert_eq!(v["devices"][0]["name"], "Pixel 8");
        assert_eq!(v["devices"][0]["conferencia"], conferencia);
        assert!(v["devices"][0].get("token_hash").is_none());

        let confirmar = format!("/hermes/desktop/relay/devices/{id}/confirmar");
        let (st, _) = call(&app, "POST", &confirmar, None).await;
        assert_eq!(st, StatusCode::OK);
        let (st, v) = call(&app, "POST", &confirmar, None).await;
        assert_eq!(
            (st, v["error"].as_str()),
            (StatusCode::CONFLICT, Some("nao_pendente_ou_vencido"))
        );
        let (st, _) = call(
            &app,
            "POST",
            "/hermes/desktop/relay/devices/dev-x/recusar",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        let (_, v) = call(&app, "GET", "/hermes/desktop/relay/devices", None).await;
        assert_eq!(v["devices"][0]["estado"], "ativo");

        let revoke = "/hermes/desktop/relay/tokens/revoke";
        let (st, _) = call(&app, "DELETE", revoke, Some(json!({"device_id": id}))).await;
        assert_eq!(st, StatusCode::OK);
        let (st, _) = call(&app, "DELETE", revoke, Some(json!({"token_id": id}))).await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        let (_, v) = call(&app, "GET", "/hermes/desktop/relay/devices", None).await;
        assert_eq!(v["total"], 0);
    }

    #[test]
    fn pareamento_fecha_depois_de_10_erros_e_acerto_zera() {
        let s = RelayStore::open(":memory:").unwrap();
        let errar = |now| s.pair("ZZZZ-ZZZZ", "x", "ios", now);
        let (bom, _) = s.issue_code(10, &eu()).unwrap();
        // Nove erros, um acerto: a conta zera.
        for _ in 0..ERROS_ATE_FECHAR - 1 {
            assert!(matches!(errar(11), Err(RelayError::InvalidCode)));
        }
        s.pair(&bom, "Pixel", "android", 11).unwrap();
        for _ in 0..ERROS_ATE_FECHAR - 1 {
            assert!(matches!(errar(12), Err(RelayError::InvalidCode)));
        }
        // O décimo seguido fecha por 5 min, e fechado nem o código certo entra.
        let (bom, _) = s.issue_code(13, &eu()).unwrap();
        let ate = 12 + FECHADO_POR_SECS;
        assert!(matches!(errar(12), Err(RelayError::Fechado { ate: a }) if a == ate));
        assert!(matches!(
            s.pair(&bom, "x", "ios", 100),
            Err(RelayError::Fechado { .. })
        ));
        // Reabre sozinho; o código não foi gasto enquanto fechado.
        assert!(s.pair(&bom, "Pixel", "android", ate).is_ok());
    }

    #[tokio::test]
    async fn rota_responde_429_fechado_e_403_origem_publica() {
        let st = RelayState::in_memory();
        for _ in 0..ERROS_ATE_FECHAR {
            let _ = st.store.pair("ZZZZ-ZZZZ", "x", "ios", now_secs());
        }
        let req = || PairRequest {
            code: "ZZZZ-ZZZZ".into(),
            device_name: "x".into(),
            platform: None,
        };
        let r = parear(&st, None, req());
        assert_eq!(r.status(), StatusCode::TOO_MANY_REQUESTS);
        assert!(r.headers().contains_key(axum::http::header::RETRY_AFTER));
        let r = parear(&st, Some("8.8.8.8".parse().unwrap()), req());
        assert_eq!(r.status(), StatusCode::FORBIDDEN);

        let st = RelayState::in_memory();
        let ip = Some("192.168.0.9".parse().unwrap());
        for _ in 0..PEDIDOS_POR_MINUTO {
            assert_eq!(parear(&st, ip, req()).status(), StatusCode::BAD_REQUEST);
        }
        // O mesmo endereço escrito como IPv6 não ganha outra conta.
        for mesmo in ["192.168.0.9", "::ffff:192.168.0.9"] {
            assert_eq!(
                parear(&st, Some(mesmo.parse().unwrap()), req()).status(),
                StatusCode::TOO_MANY_REQUESTS
            );
        }
    }

    #[test]
    fn qr_leva_enderecos_e_impressao_com_a_porta_ligada() {
        let st = RelayState::in_memory();
        assert_eq!(st.payload("ABCD-EFGH"), "zylos://parear?c=ABCD-EFGH");
        *st.qr.write().unwrap() = Some(DadosQr {
            enderecos: vec!["192.168.0.10:3918".parse().unwrap()],
            impressao: "ab".repeat(32),
            nome_pc: "PC".into(),
        });
        let p = st.payload("ABCD-EFGH");
        assert!(
            p.starts_with("zylos://parear?c=ABCD-EFGH&e=192.168.0.10%3A3918&f=abab"),
            "{p}"
        );
        assert!(p.ends_with("&n=PC"));
    }

    #[tokio::test]
    async fn so_quem_administra_gera_codigo_e_confirma() {
        let app = create_relay_router(RelayState::in_memory()).layer(axum::middleware::from_fn(
            |mut req: axum::extract::Request, next: axum::middleware::Next| async move {
                req.extensions_mut().insert(Identidade {
                    tenant: TENANT_LOCAL.into(),
                    dono: "local:leitor".into(),
                    papeis: vec![Papel::Leitor],
                });
                next.run(req).await
            },
        ));
        for (m, uri) in [
            ("POST", "/hermes/desktop/relay/pair-code"),
            ("GET", "/hermes/desktop/relay/devices"),
            ("POST", "/hermes/desktop/relay/devices/dev-1/confirmar"),
            ("POST", "/hermes/desktop/relay/devices/dev-1/recusar"),
        ] {
            let (st, _) = call(&app, m, uri, None).await;
            assert_eq!(st, StatusCode::FORBIDDEN, "{m} {uri}");
        }
    }

    #[test]
    fn token_so_aceita_hex_minusculo() {
        let min = format!("zyl_cel_dev-abc_{}", "a".repeat(64));
        assert_eq!(id_do_token(&min), Some("dev-abc"));
        let mai = format!("zyl_cel_dev-abc_{}", "A".repeat(64));
        assert_eq!(id_do_token(&mai), None);
        assert_eq!(id_do_token("zyl_cel_dev-abc_curto"), None);
    }

    #[test]
    fn teto_de_aparelhos_recusa_e_nao_gasta_o_codigo() {
        let s = RelayStore::open(":memory:").unwrap().com_max_aparelhos(2);
        let (primeiro, _) = ativo(&s, 100);
        // O segundo fica pendente: pendente também ocupa vaga.
        let (c2, _) = s.issue_code(100, &eu()).unwrap();
        s.pair(&c2, "Cel2", "android", 100).unwrap();
        let (c3, _) = s.issue_code(100, &eu()).unwrap();
        assert!(matches!(
            s.pair(&c3, "Cel3", "android", 100),
            Err(RelayError::TetoAparelhos { max: 2 })
        ));
        // Teto cheio não é código errado.
        let erros: i64 = s
            .conn()
            .query_row("SELECT erros FROM relay_tentativas", [], |r| r.get(0))
            .unwrap();
        assert_eq!(erros, 0);
        s.revoke(TENANT_LOCAL, &primeiro).unwrap();
        // O mesmo código vale depois de abrir vaga.
        assert_eq!(
            s.pair(&c3, "Cel3", "android", 100).unwrap().device.name,
            "Cel3"
        );
    }

    #[test]
    fn outro_tenant_nao_conta_para_o_teto() {
        let s = RelayStore::open(":memory:").unwrap().com_max_aparelhos(1);
        let outro = Identidade {
            tenant: "outro".into(),
            dono: "outro:ana".into(),
            papeis: vec![Papel::Admin],
        };
        let (c1, _) = s.issue_code(200, &outro).unwrap();
        s.pair(&c1, "DelaCel", "ios", 200).unwrap();
        let (c2, _) = s.issue_code(200, &eu()).unwrap();
        assert!(s.pair(&c2, "MeuCel", "android", 200).is_ok());
        let (c3, _) = s.issue_code(200, &eu()).unwrap();
        assert!(matches!(
            s.pair(&c3, "Outro", "android", 200),
            Err(RelayError::TetoAparelhos { max: 1 })
        ));
    }

    #[test]
    fn codigo_vencido_nao_conta_como_erro() {
        let s = RelayStore::open(":memory:").unwrap();
        let (c, _) = s.issue_code(100, &eu()).unwrap();
        let depois = 100 + PAIR_CODE_TTL_SECS + 1;
        assert!(matches!(
            s.pair(&c, "Pixel", "android", depois),
            Err(RelayError::InvalidCode)
        ));
        let erros: i64 = s
            .conn()
            .query_row("SELECT erros FROM relay_tentativas", [], |r| r.get(0))
            .unwrap();
        assert_eq!(erros, 0);
        // Usado de novo, já não existe: aí sim conta.
        assert!(s.pair(&c, "Pixel", "android", depois).is_err());
        let erros: i64 = s
            .conn()
            .query_row("SELECT erros FROM relay_tentativas", [], |r| r.get(0))
            .unwrap();
        assert_eq!(erros, 1);
    }
}
