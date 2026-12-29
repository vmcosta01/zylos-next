//! Cofre por tenant (fase F16, tarefa 16.5).
//!
//! Cada tenant guarda as próprias chaves de provedor e tokens de integração num cofre
//! `zylos-vault` só dele (`<cofres>/<pasta_do_tenant>.db`, AES-256-GCM). A senha de cada cofre
//! é derivada da senha da instalação com HMAC-SHA256 e o nome do tenant, então um cofre não abre
//! com a senha de outro, e a senha da instalação continua sendo a única coisa a guardar.
//!
//! - `GET /api/v1/cofre`: os nomes guardados no cofre do tenant (nunca os valores).
//! - `PUT /api/v1/cofre/:nome` `{ "valor": "..." }`: guarda (dono ou admin do tenant).
//!   Antes de guardar, se algum provedor usa esta chave, ela é testada com uma chamada que
//!   não gasta (lista de modelos, F56.14): recusada (HTTP 401/403) → 422 e nada é guardado.
//!   O cabeçalho `x-zylos-chave` diz `aceita`, `nao-conferida` (rede, prazo) ou `sem-teste`.
//!   `?testar=nao` pula o teste.
//! - `DELETE /api/v1/cofre/:nome`: apaga (dono ou admin do tenant).
//!
//! Quem usa: ao montar o agente de uma execução, a chave do provedor vem primeiro do cofre do
//! tenant (e, sem ela lá, da instalação); os tokens de integração (Slack, Notion, Linear) vêm
//! só do cofre do tenant, fora o tenant local, que também usa os da instalação. Os valores do
//! cofre entram no egress daquela execução, então nunca saem numa chamada.
//!
//! Pastas: `ZYLOS_COFRES_DIR`, senão `~/.zylos/cofres`. Senha: `ZYLOS_COFRE_SENHA`, senão
//! `~/.zylos/cofre.senha` (a mesma do cofre do livro de evidências).

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use axum::{
    extract::{Path as Caminho, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, put},
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::execucoes_api::ExecucoesState;
use crate::identidade::{pasta_do_tenant, Identidade};

/// Os valores do cofre de um tenant, por nome.
pub type Valores = Arc<BTreeMap<String, String>>;

/// Tokens de integração e o serviço de cada um (o prefixo das ferramentas `integracoes.<s>.`).
pub const INTEGRACOES: [(&str, &str); 3] = [
    ("SLACK_BOT_TOKEN", "slack"),
    ("NOTION_TOKEN", "notion"),
    ("LINEAR_TOKEN", "linear"),
];

/// Maior valor aceito (uma chave ou token, não um arquivo).
const VALOR_MAX: usize = 8 * 1024;

/// Os cofres dos tenants. Nada é aberto nem criado até alguém guardar ou ler.
pub struct Cofres {
    raiz: PathBuf,
    senha_fixa: Option<String>,
    arquivo_senha: PathBuf,
    /// Valores já lidos, por tenant (abrir o cofre deriva a chave com Argon2, que é lento).
    cache: Mutex<HashMap<String, Valores>>,
    /// Uma escrita por vez.
    trava: Mutex<()>,
}

impl std::fmt::Debug for Cofres {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Cofres").field("raiz", &self.raiz).finish()
    }
}

impl Cofres {
    /// `raiz` guarda um arquivo por tenant; `senha` é a da instalação (sem ela, lê ou cria
    /// `arquivo_senha` na primeira escrita).
    pub fn novo(raiz: impl Into<PathBuf>, senha: Option<String>, arquivo_senha: PathBuf) -> Self {
        Cofres {
            raiz: raiz.into(),
            senha_fixa: senha.filter(|s| !s.is_empty()),
            arquivo_senha,
            cache: Mutex::new(HashMap::new()),
            trava: Mutex::new(()),
        }
    }

    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Self {
        let casa = zylos_pensar::casa_zylos(ambiente);
        let raiz = ambiente("ZYLOS_COFRES_DIR")
            .filter(|v| !v.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| casa.join("cofres"));
        Self::novo(
            raiz,
            ambiente("ZYLOS_COFRE_SENHA"),
            casa.join("cofre.senha"),
        )
    }

    fn arquivo(&self, tenant: &str) -> PathBuf {
        self.raiz.join(format!("{}.db", pasta_do_tenant(tenant)))
    }

    fn senha_da_instalacao(&self) -> Result<String, String> {
        match &self.senha_fixa {
            Some(s) => Ok(s.clone()),
            None => crate::livro::senha_do_arquivo(&self.arquivo_senha),
        }
    }

    fn abrir(&self, tenant: &str) -> Result<zylos_vault::Vault, String> {
        std::fs::create_dir_all(&self.raiz).map_err(|e| format!("{}: {e}", self.raiz.display()))?;
        let senha = senha_do_tenant(&self.senha_da_instalacao()?, tenant);
        zylos_vault::Vault::open(&self.arquivo(tenant), &senha).map_err(|e| format!("cofre: {e}"))
    }

    /// Os valores do cofre do tenant (vazio se ele nunca guardou nada). Bloqueia: chame
    /// dentro de `spawn_blocking`.
    pub fn valores(&self, tenant: &str) -> Result<Valores, String> {
        if let Some(v) = self
            .cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(tenant)
        {
            return Ok(v.clone());
        }
        let arquivo = self.arquivo(tenant);
        let existe = arquivo.metadata().map(|m| m.len() > 0).unwrap_or(false);
        // Tenant sem cofre não entra no cache: o webhook do SOAR é público e recebe
        // `?tenant=` de qualquer um (cada tenant inventado viraria uma entrada para sempre).
        if !existe {
            return Ok(Arc::new(BTreeMap::new()));
        }
        let mut mapa = BTreeMap::new();
        {
            let v = self.abrir(tenant)?;
            for e in v.list_keys(None).map_err(|e| format!("cofre: {e}"))? {
                if let Some(b) = v
                    .retrieve_secret(&e.key, "execucao")
                    .map_err(|e| format!("cofre: {e}"))?
                {
                    mapa.insert(e.key, String::from_utf8_lossy(&b).into_owned());
                }
            }
        }
        let mapa = Arc::new(mapa);
        self.cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(tenant.to_string(), mapa.clone());
        Ok(mapa)
    }

    /// Os nomes guardados, com datas (nunca os valores).
    pub fn listar(&self, tenant: &str) -> Result<Vec<zylos_vault::VaultEntry>, String> {
        if !self.arquivo(tenant).exists() {
            return Ok(Vec::new());
        }
        self.abrir(tenant)?
            .list_keys(None)
            .map_err(|e| format!("cofre: {e}"))
    }

    pub fn guardar(&self, tenant: &str, nome: &str, valor: &str, quem: &str) -> Result<(), String> {
        let _vez = self.trava.lock().unwrap_or_else(|e| e.into_inner());
        self.abrir(tenant)?
            .store_secret(nome, valor.as_bytes(), &["tenant"], quem)
            .map_err(|e| format!("cofre: {e}"))?;
        self.esquecer(tenant);
        Ok(())
    }

    /// `Ok(false)` quando o nome não estava lá.
    pub fn apagar(&self, tenant: &str, nome: &str, quem: &str) -> Result<bool, String> {
        let _vez = self.trava.lock().unwrap_or_else(|e| e.into_inner());
        if !self.arquivo(tenant).exists() {
            return Ok(false);
        }
        let r = match self.abrir(tenant)?.delete_secret(nome, quem) {
            Ok(()) => Ok(true),
            Err(zylos_vault::VaultError::NotFound(_)) => Ok(false),
            Err(e) => Err(format!("cofre: {e}")),
        };
        self.esquecer(tenant);
        r
    }

    fn esquecer(&self, tenant: &str) {
        self.cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(tenant);
    }
}

/// A senha do cofre de um tenant: HMAC-SHA256(senha da instalação, rótulo + tenant), em hex.
pub fn senha_do_tenant(senha_instalacao: &str, tenant: &str) -> String {
    let msg = format!("zylos-cofre-tenant\0{tenant}");
    hex::encode(hmac_sha256(senha_instalacao.as_bytes(), msg.as_bytes()))
}

pub(crate) fn hmac_sha256(chave: &[u8], msg: &[u8]) -> [u8; 32] {
    const BLOCO: usize = 64;
    let mut k = [0u8; BLOCO];
    if chave.len() > BLOCO {
        k[..32].copy_from_slice(&Sha256::digest(chave));
    } else {
        k[..chave.len()].copy_from_slice(chave);
    }
    let mut dentro = Sha256::new();
    dentro.update(k.map(|b| b ^ 0x36));
    dentro.update(msg);
    let mut fora = Sha256::new();
    fora.update(k.map(|b| b ^ 0x5c));
    fora.update(dentro.finalize());
    fora.finalize().into()
}

/// Nome aceito no cofre: como uma variável de ambiente (`OPENAI_API_KEY`), sem o prefixo
/// `ZYLOS_` (configuração da instalação, como as URLs das integrações, não vem do tenant).
pub fn nome_valido(nome: &str) -> bool {
    nome.len() <= 64
        && nome.starts_with(|c: char| c.is_ascii_uppercase())
        && nome
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        && !nome.starts_with("ZYLOS_")
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/cofre", get(get_cofre))
        .route("/cofre/:nome", put(put_cofre).delete(delete_cofre))
}

fn erro(status: StatusCode, msg: impl Into<String>) -> Response {
    (status, Json(json!({ "error": msg.into() }))).into_response()
}

fn cofres(st: &ExecucoesState) -> Arc<Cofres> {
    st.seguranca.cofres.clone()
}

async fn get_cofre(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    let c = cofres(&st);
    let tenant = quem.tenant.clone();
    match tokio::task::spawn_blocking(move || c.listar(&tenant)).await {
        Ok(Ok(lista)) => Json(json!({
            "tenant": quem.tenant,
            "chaves": lista.iter().map(|e| json!({
                "nome": e.key,
                "criada_em": e.created_at,
                "atualizada_em": e.updated_at,
            })).collect::<Vec<_>>(),
        }))
        .into_response(),
        Ok(Err(e)) => erro(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NovoValor {
    valor: String,
}

#[derive(Deserialize, Default)]
struct OpcoesGuardar {
    #[serde(default)]
    testar: Option<String>,
}

/// O que o teste da chave (F56.14) achou: `Ok(cabeçalho)` guarda; `Err(motivo)` recusa.
async fn conferir_chave(
    st: &ExecucoesState,
    nome: &str,
    valor: &str,
) -> Result<&'static str, String> {
    use zylos_pensar::TesteChave;
    match zylos_pensar::testar_chave(&st.cfg, &st.cliente, nome, valor).await {
        Ok(TesteChave::SemProvedor) => Ok("sem-teste"),
        Ok(TesteChave::Aceita { .. }) => Ok("aceita"),
        Ok(TesteChave::Recusada {
            provedor,
            status,
            trecho,
        }) => {
            let http = if status == 0 {
                String::new()
            } else {
                format!(" (HTTP {status})")
            };
            Err(format!(
                "{provedor} recusou esta chave{http}: {trecho}. Nada foi guardado; confira a chave."
            ))
        }
        Ok(TesteChave::NaoConferida { provedor, motivo }) => {
            tracing::warn!(%provedor, %motivo, chave = nome, "chave guardada sem conferir");
            Ok("nao-conferida")
        }
        Err(e) => {
            tracing::warn!(erro = %e, chave = nome, "teste da chave não rodou; guardando");
            Ok("nao-conferida")
        }
    }
}

async fn put_cofre(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Caminho(nome): Caminho<String>,
    opcoes: Option<axum::extract::Query<OpcoesGuardar>>,
    Json(p): Json<NovoValor>,
) -> Response {
    if !quem.papel_amplo() {
        return erro(
            StatusCode::FORBIDDEN,
            "só o dono ou um admin do tenant mexe no cofre",
        );
    }
    if !nome_valido(&nome) {
        return erro(
            StatusCode::BAD_REQUEST,
            "nome como variável de ambiente (A-Z, 0-9, _), até 64, sem ZYLOS_",
        );
    }
    let valor = p.valor.trim().to_string();
    if valor.is_empty() || valor.len() > VALOR_MAX {
        return erro(StatusCode::BAD_REQUEST, "valor vazio ou grande demais");
    }
    let pular = opcoes
        .and_then(|axum::extract::Query(o)| o.testar)
        .is_some_and(|t| matches!(t.trim(), "nao" | "não" | "0" | "false"));
    let conferida = if pular {
        "sem-teste"
    } else {
        match conferir_chave(&st, &nome, &valor).await {
            Ok(c) => c,
            Err(m) => return erro(StatusCode::UNPROCESSABLE_ENTITY, m),
        }
    };
    let c = cofres(&st);
    let (tenant, dono) = (quem.tenant.clone(), quem.dono.clone());
    match tokio::task::spawn_blocking(move || c.guardar(&tenant, &nome, &valor, &dono)).await {
        Ok(Ok(())) => (StatusCode::NO_CONTENT, [("x-zylos-chave", conferida)]).into_response(),
        Ok(Err(e)) => erro(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn delete_cofre(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Caminho(nome): Caminho<String>,
) -> Response {
    if !quem.papel_amplo() {
        return erro(
            StatusCode::FORBIDDEN,
            "só o dono ou um admin do tenant mexe no cofre",
        );
    }
    let c = cofres(&st);
    let (tenant, dono) = (quem.tenant.clone(), quem.dono.clone());
    match tokio::task::spawn_blocking(move || c.apagar(&tenant, &nome, &dono)).await {
        Ok(Ok(true)) => StatusCode::NO_CONTENT.into_response(),
        Ok(Ok(false)) => erro(StatusCode::NOT_FOUND, "não está no cofre"),
        Ok(Err(e)) => erro(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

// peça solta: cofre dos testes de integração do gateway
/// Uma pasta de cofres para testes, com senha fixa.
pub fn para_teste(raiz: &Path) -> Cofres {
    Cofres::novo(
        raiz,
        Some("senha-de-teste".into()),
        raiz.join("cofre.senha"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hmac_bate_com_o_vetor_da_rfc_4231() {
        // RFC 4231, caso 2.
        let h = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
        assert_eq!(
            hex::encode(h),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    #[test]
    fn cada_tenant_tem_cofre_e_senha_proprios() {
        assert_ne!(senha_do_tenant("s", "acme"), senha_do_tenant("s", "outra"));
        assert_ne!(senha_do_tenant("s", "acme"), senha_do_tenant("t", "acme"));
        let d = tempfile::tempdir().unwrap();
        let c = para_teste(d.path());
        assert!(c.valores("acme").unwrap().is_empty());
        assert!(!d.path().join("acme.db").exists(), "ler não cria cofre");
        c.guardar("acme", "OPENAI_API_KEY", "sk-acme", "acme:ana")
            .unwrap();
        assert_eq!(
            c.valores("acme").unwrap().get("OPENAI_API_KEY").unwrap(),
            "sk-acme"
        );
        assert!(c.valores("outra").unwrap().is_empty());
        // O arquivo da acme não abre com a senha derivada para outro tenant.
        let errada = senha_do_tenant("senha-de-teste", "outra");
        assert!(zylos_vault::Vault::open(&d.path().join("acme.db"), &errada).is_err());
        // Tenant com caractere estranho não sai da pasta.
        c.guardar("../fora", "X", "y", "z").unwrap();
        assert!(d.path().join("x.2e2e2f666f7261.db").exists());
        assert!(c.apagar("acme", "OPENAI_API_KEY", "acme:ana").unwrap());
        assert!(!c.apagar("acme", "OPENAI_API_KEY", "acme:ana").unwrap());
        assert!(c.valores("acme").unwrap().is_empty());
    }

    #[test]
    fn nomes_aceitos() {
        assert!(nome_valido("OPENAI_API_KEY"));
        assert!(nome_valido("SLACK_BOT_TOKEN"));
        for ruim in ["", "openai", "1X", "ZYLOS_SLACK_API_URL", "A-B", "A B"] {
            assert!(!nome_valido(ruim), "{ruim:?}");
        }
    }
}
