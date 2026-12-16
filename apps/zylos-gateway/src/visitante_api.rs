//! Link de visitante (F61.14): mostrar uma execução a alguém sem conta.
//!
//! - `POST /api/v1/execucoes/:id/visitante` `{validade_horas?}` → `{id, link, expira_em}`.
//!   Só quem pode mexer na execução cria. Padrão 24 h, no máximo 7 dias.
//! - `GET /api/v1/execucoes/:id/visitantes` → os links ainda válidos daquela execução.
//! - `DELETE /api/v1/visitantes/:id` → revoga na hora.
//! - `GET /api/v1/visitante/:token` (sem login: o token assinado é a autorização) → página só
//!   de leitura; `?formato=json` devolve o mesmo em JSON.
//!
//! O token diz a execução, o tenant, o id do link e o vencimento, assinado com uma chave
//! derivada da dos links de aprovação, só para visitante (um token não vale no lugar de
//! outro). Revogar tira o link do registro, gravado na pasta de dados para valer depois de
//! reiniciar.
//! O visitante vê a tarefa e a resposta como estão (quem cria o link escolhe mostrá-las), o
//! estado e a lista de passos com o nome da ferramenta; nunca os argumentos, as saídas das
//! ferramentas, o sistema nem as mensagens.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::execucoes_api::{alteravel, nao_encontrada, visivel, ExecucoesState};
use crate::identidade::Identidade;

/// Validade padrão, em horas.
pub const VALIDADE_PADRAO_H: i64 = 24;
/// Validade máxima, em horas (7 dias).
pub const VALIDADE_MAX_H: i64 = 7 * 24;
/// Nome do arquivo do registro, na pasta de dados.
pub const ARQUIVO: &str = "visitantes.json";

/// O que o token diz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Token {
    #[serde(rename = "i")]
    pub id: String,
    #[serde(rename = "x")]
    pub execucao: String,
    #[serde(rename = "t")]
    pub tenant: String,
    #[serde(rename = "e")]
    pub expira_em: i64,
}

fn b64() -> base64::engine::GeneralPurpose {
    base64::engine::general_purpose::URL_SAFE_NO_PAD
}

fn chave_de(base: &[u8]) -> Vec<u8> {
    crate::cofre_tenant::hmac_sha256(base, b"zylos-visitante-v1").to_vec()
}

pub fn assinar(base: &[u8], t: &Token) -> String {
    let corpo = b64().encode(serde_json::to_vec(t).unwrap_or_default());
    let ass = b64().encode(crate::cofre_tenant::hmac_sha256(
        &chave_de(base),
        corpo.as_bytes(),
    ));
    format!("{corpo}.{ass}")
}

/// O token, se a assinatura confere e não venceu.
pub fn conferir(base: &[u8], token: &str, agora: i64) -> Option<Token> {
    if token.len() > 2048 {
        return None;
    }
    let (corpo, ass) = token.split_once('.')?;
    let veio = b64().decode(ass).ok()?;
    let certa = crate::cofre_tenant::hmac_sha256(&chave_de(base), corpo.as_bytes());
    if !crate::tempo_constante::iguais(&veio, &certa) {
        return None;
    }
    let t: Token = serde_json::from_slice(&b64().decode(corpo).ok()?).ok()?;
    (t.expira_em > agora).then_some(t)
}

/// Um link emitido, como fica no registro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Emitido {
    pub execucao: String,
    pub tenant: String,
    pub dono: String,
    pub expira_em: i64,
}

/// Os links emitidos, por id. Vencidos saem na próxima gravação.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Registro {
    pub links: HashMap<String, Emitido>,
}

impl Registro {
    /// Arquivo ilegível vira registro vazio: nenhum link abre (falha fechada), com aviso.
    fn ler(caminho: &std::path::Path) -> Registro {
        let Ok(b) = std::fs::read(caminho) else {
            return Registro::default();
        };
        serde_json::from_slice(&b).unwrap_or_else(|e| {
            tracing::warn!(erro = %e, "visitantes.json ilegível; links de visitante antigos não abrem");
            Registro::default()
        })
    }

    fn gravar(&mut self, caminho: &std::path::Path, agora: i64) -> Result<(), String> {
        self.links.retain(|_, l| l.expira_em > agora);
        if let Some(p) = caminho.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let tmp = caminho.with_extension("json.tmp");
        let txt = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, txt).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, caminho).map_err(|e| e.to_string())
    }

    /// O link vale: emitido aqui (revogar tira do registro), da mesma execução e tenant, e
    /// ainda no prazo.
    pub fn vale(&self, t: &Token, agora: i64) -> bool {
        self.links.get(&t.id).is_some_and(|l| {
            l.execucao == t.execucao && l.tenant == t.tenant && l.expira_em > agora
        })
    }
}

/// O registro fica na memória (lido do arquivo no primeiro uso): abrir o link não toca no
/// disco; só criar e revogar gravam. Um gateway por pasta de dados.
static REGISTRO: OnceLock<Mutex<Registro>> = OnceLock::new();

fn com_registro<R>(f: impl FnOnce(&mut Registro, &std::path::Path) -> R) -> R {
    let caminho = crate::dados::caminho(ARQUIVO);
    let m = REGISTRO.get_or_init(|| Mutex::new(Registro::ler(&caminho)));
    let mut r = m.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut r, &caminho)
}

fn erro(s: StatusCode, tipo: &str, titulo: &str) -> Response {
    (s, Json(json!({"type": tipo, "title": titulo}))).into_response()
}

#[derive(Debug, Default, Deserialize)]
pub struct PedidoLink {
    #[serde(default)]
    pub validade_horas: Option<i64>,
}

/// `POST /api/v1/execucoes/:id/visitante`.
pub async fn post_criar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    corpo: Option<Json<PedidoLink>>,
) -> Response {
    if let Err(r) = alteravel(&st, &quem, &id) {
        return r;
    }
    let Some(entrada) = visivel(&st, &quem, &id) else {
        return nao_encontrada(&id);
    };
    let Ok((tenant, dono)) = entrada
        .execucao
        .lock()
        .map(|e| (e.tenant.clone(), e.dono.clone()))
    else {
        return nao_encontrada(&id);
    };
    let Ok(base) = crate::link_assinado::chave() else {
        return erro(
            StatusCode::SERVICE_UNAVAILABLE,
            "sem-chave",
            "links desligados",
        );
    };
    let horas = corpo
        .and_then(|Json(p)| p.validade_horas)
        .unwrap_or(VALIDADE_PADRAO_H)
        .clamp(1, VALIDADE_MAX_H);
    let agora = chrono::Utc::now().timestamp();
    let t = Token {
        id: uuid::Uuid::new_v4().simple().to_string(),
        execucao: id.clone(),
        tenant: tenant.clone(),
        expira_em: agora + horas * 3600,
    };
    let gravado = com_registro(|r, caminho| {
        r.links.insert(
            t.id.clone(),
            Emitido {
                execucao: id.clone(),
                tenant,
                dono,
                expira_em: t.expira_em,
            },
        );
        r.gravar(caminho, agora)
    });
    if let Err(e) = gravado {
        tracing::warn!(erro = %e, "registro de visitantes não gravou");
        return erro(
            StatusCode::INTERNAL_SERVER_ERROR,
            "registro",
            "não deu para guardar o link",
        );
    }
    let caminho = format!("/api/v1/visitante/{}", assinar(&base, &t));
    let link = match crate::link_assinado::url_publica() {
        Some(u) => format!("{u}{caminho}"),
        None => caminho,
    };
    (
        StatusCode::CREATED,
        Json(json!({"id": t.id, "link": link, "expira_em": t.expira_em})),
    )
        .into_response()
}

/// `GET /api/v1/execucoes/:id/visitantes`.
pub async fn get_lista(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    if visivel(&st, &quem, &id).is_none() {
        return nao_encontrada(&id);
    }
    let agora = chrono::Utc::now().timestamp();
    let links: Vec<Value> = com_registro(|r, _| {
        let mut v: Vec<Value> = r
            .links
            .iter()
            .filter(|(_, l)| l.execucao == id && l.expira_em > agora)
            .map(|(k, l)| json!({"id": k, "expira_em": l.expira_em}))
            .collect();
        v.sort_by_key(|l| l["expira_em"].as_i64());
        v
    });
    Json(json!({"visitantes": links})).into_response()
}

/// `DELETE /api/v1/visitantes/:id`.
pub async fn delete_revogar(quem: Identidade, Path(vid): Path<String>) -> Response {
    let agora = chrono::Utc::now().timestamp();
    let r = com_registro(|r, caminho| {
        let Some(l) = r.links.get(&vid) else {
            return Err(StatusCode::NOT_FOUND);
        };
        if !quem.pode_ver(&l.tenant) {
            return Err(StatusCode::NOT_FOUND);
        }
        if !quem.pode_alterar(&l.tenant, &l.dono) {
            return Err(StatusCode::FORBIDDEN);
        }
        r.links.remove(&vid);
        r.gravar(caminho, agora)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
    });
    match r {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(StatusCode::FORBIDDEN) => erro(
            StatusCode::FORBIDDEN,
            "sem-permissao",
            "o link é de outra pessoa",
        ),
        Err(StatusCode::NOT_FOUND) => erro(
            StatusCode::NOT_FOUND,
            "visitante-inexistente",
            "link não existe ou já venceu",
        ),
        Err(s) => erro(s, "registro", "não deu para revogar"),
    }
}

/// O que o visitante vê: sem argumentos, saídas, sistema nem mensagens.
pub fn visao(e: &zylos_agente::Execucao) -> Value {
    let passos: Vec<Value> = e
        .passos
        .iter()
        .map(|p| match p.ferramenta() {
            Some(f) => json!({"numero": p.numero, "tipo": "ferramenta", "ferramenta": f.nome, "erro": f.erro}),
            None => json!({"numero": p.numero, "tipo": p.tipo}),
        })
        .collect();
    json!({
        "bot": e.bot,
        "tarefa": e.tarefa,
        "estado": e.estado,
        "motivo_fim": e.motivo_fim,
        "resposta": e.resposta,
        "criada_em": e.criada_em,
        "atualizada_em": e.atualizada_em,
        "passos": passos,
    })
}

fn escapar(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn texto(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        outro => outro.to_string(),
    }
}

/// A página só de leitura.
pub fn pagina(v: &Value) -> String {
    let passos: String = v["passos"]
        .as_array()
        .map(|ps| {
            ps.iter()
                .map(|p| {
                    let o_que = if p["tipo"] == "ferramenta" {
                        let marca = if p["erro"] == true { " (falhou)" } else { "" };
                        format!("{}{marca}", texto(&p["ferramenta"]))
                    } else {
                        texto(&p["tipo"])
                    };
                    format!("<li>{}. {}</li>", texto(&p["numero"]), escapar(&o_que))
                })
                .collect()
        })
        .unwrap_or_default();
    format!(
        "<!DOCTYPE html><html lang=\"pt-BR\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><meta name=\"robots\" content=\"noindex\"><title>Execução do zylos</title></head><body style=\"font-family:sans-serif;max-width:46rem;margin:2rem auto;padding:0 1rem\"><p><small>Visualização só de leitura, por link de visitante.</small></p><h1>{bot}</h1><p><strong>Tarefa:</strong> {tarefa}</p><p><strong>Estado:</strong> {estado}</p><h2>Resposta</h2><pre style=\"white-space:pre-wrap\">{resposta}</pre><h2>Passos</h2><ol style=\"list-style:none;padding:0\">{passos}</ol></body></html>",
        bot = escapar(&texto(&v["bot"])),
        tarefa = escapar(&texto(&v["tarefa"])),
        estado = escapar(&texto(&v["estado"])),
        resposta = escapar(&texto(&v["resposta"])),
    )
}

#[derive(Debug, Default, Deserialize)]
pub struct Formato {
    #[serde(default)]
    pub formato: Option<String>,
}

/// `GET /api/v1/visitante/:token`.
pub async fn get_ver(
    State(st): State<ExecucoesState>,
    Path(token): Path<String>,
    Query(f): Query<Formato>,
) -> Response {
    let invalido = || {
        erro(
            StatusCode::NOT_FOUND,
            "link-invalido",
            "link inválido, vencido ou revogado",
        )
    };
    let Ok(base) = crate::link_assinado::chave() else {
        return erro(
            StatusCode::SERVICE_UNAVAILABLE,
            "sem-chave",
            "links desligados",
        );
    };
    let Some(t) = conferir(&base, &token, chrono::Utc::now().timestamp()) else {
        return invalido();
    };
    if !com_registro(|r, _| r.vale(&t, chrono::Utc::now().timestamp())) {
        return invalido();
    }
    let Some(entrada) = st.execucoes.get(&t.execucao).map(|e| e.value().clone()) else {
        return invalido();
    };
    let Ok(v) = entrada
        .execucao
        .lock()
        .map(|e| (e.tenant == t.tenant).then(|| visao(&e)))
    else {
        return invalido();
    };
    let Some(v) = v else {
        return invalido();
    };
    let cabecalhos = [
        (header::CACHE_CONTROL, "no-store"),
        (header::REFERRER_POLICY, "no-referrer"),
    ];
    if f.formato.as_deref() == Some("json") {
        return (cabecalhos, Json(v)).into_response();
    }
    (
        cabecalhos,
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        pagina(&v),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token(exp: i64) -> Token {
        Token {
            id: "v1".into(),
            execucao: "x1".into(),
            tenant: "local".into(),
            expira_em: exp,
        }
    }

    #[test]
    fn assinatura_vencimento_e_chave_separada() {
        let base = b"chave-de-teste-com-32-caracteres!!";
        let s = assinar(base, &token(100));
        assert_eq!(conferir(base, &s, 50), Some(token(100)));
        assert_eq!(conferir(base, &s, 100), None, "venceu");
        assert_eq!(
            conferir(b"outra-chave-qualquer-32-caracteres", &s, 50),
            None
        );
        // O token de eventos (mesma base) não vale aqui.
        let ev = crate::eventos_api::assinar(
            base,
            &crate::eventos_api::LinkEvento {
                execucao: "x1".into(),
                tenant: "local".into(),
                fonte: "ci".into(),
                expira_em: 100,
            },
        );
        assert_eq!(conferir(base, &ev, 50), None);
    }

    #[test]
    fn revogado_vencido_ou_de_outra_execucao_nao_vale() {
        let mut r = Registro::default();
        let t = token(100);
        assert!(!r.vale(&t, 50), "não emitido");
        r.links.insert(
            "v1".into(),
            Emitido {
                execucao: "x1".into(),
                tenant: "local".into(),
                dono: "local:dono".into(),
                expira_em: 100,
            },
        );
        assert!(r.vale(&t, 50));
        assert!(!r.vale(&t, 100), "venceu no registro");
        let outra = Token {
            execucao: "x2".into(),
            ..t.clone()
        };
        assert!(!r.vale(&outra, 50));
        r.links.remove("v1");
        assert!(!r.vale(&t, 50), "revogado");
    }

    #[test]
    fn pagina_escapa_o_texto() {
        let v = json!({"bot": "<b>", "tarefa": "a & b", "estado": "concluida", "resposta": "<script>x</script>",
            "passos": [{"numero": 1, "tipo": "ferramenta", "ferramenta": "web.ler", "erro": true}]});
        let h = pagina(&v);
        assert!(!h.contains("<script>"), "{h}");
        assert!(h.contains("&lt;script&gt;") && h.contains("a &amp; b"));
        assert!(h.contains("web.ler (falhou)"));
    }
}
