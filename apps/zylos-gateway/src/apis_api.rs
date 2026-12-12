//! APIs importadas por OpenAPI (F28.8).
//!
//! - `POST   /api/v1/ferramentas/openapi/previa` `{especificacao | url}` → título, base,
//!   operações (com o efeito sugerido), autenticação sugerida e avisos. Não grava nada.
//! - `POST   /api/v1/ferramentas/openapi` `{nome, especificacao | url, operacoes?, base_url?,
//!   autenticacao?, efeitos?}` → grava `~/.zylos/apis/<nome>.json` e liga as ferramentas
//!   `api.<nome>.*` na hora (201). Mais de 40 operações exige `operacoes`.
//! - `GET    /api/v1/ferramentas/openapi` → as APIs importadas (sem segredo: só o nome dele).
//! - `DELETE /api/v1/ferramentas/openapi/:nome` → apaga o arquivo e tira as ferramentas.
//! - `POST   /api/v1/ferramentas/openapi/:nome/testar` `{operacao?, argumentos?}` → uma
//!   leitura de verdade (F28.10): a operação dada ou a primeira GET sem parâmetro
//!   obrigatório, com a chave do cofre de quem pede. Devolve `{ok, status, latencia_ms,
//!   detalhe}` com o segredo escondido.
//!
//! Só administrador. O segredo da autenticação fica no cofre; a API guarda só o nome.

use std::path::PathBuf;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_ferramentas::http::OpcoesHttp;
use zylos_ferramentas::openapi::{self, ApiImportada, Escolha};

use crate::execucoes_api::{problema_simples, ExecucoesState};
use crate::identidade::IdentidadeAdmin;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/ferramentas/openapi", get(get_apis).post(post_importar))
        .route("/ferramentas/openapi/previa", post(post_previa))
        .route("/ferramentas/openapi/:nome", delete(delete_api))
        .route("/ferramentas/openapi/:nome/testar", post(post_testar))
}

/// `ZYLOS_APIS_DIR` ou `~/.zylos/apis`.
pub fn pasta() -> PathBuf {
    crate::bots_api::ambiente("ZYLOS_APIS_DIR")
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| zylos_pensar::casa_zylos(&crate::bots_api::ambiente).join("apis"))
}

fn opcoes_http() -> OpcoesHttp {
    OpcoesHttp::do_ambiente(&crate::bots_api::ambiente)
}

/// Põe (ou troca) as ferramentas de uma API no registro.
fn ligar(st: &ExecucoesState, api: &ApiImportada) -> Result<Vec<String>, String> {
    let mut r = st
        .ferramentas
        .write()
        .map_err(|_| "registro indisponível".to_string())?;
    r.remover_prefixo(&format!("api.{}.", api.nome));
    let mut nomes = Vec::new();
    for f in openapi::ferramentas(api, opcoes_http()) {
        nomes.push(f.perfil().nome.clone());
        r.registrar_arc(f).map_err(|e| e.to_string())?;
    }
    Ok(nomes)
}

/// Liga as APIs gravadas (na subida do gateway). Devolve quantas.
pub fn carregar(st: &ExecucoesState) -> usize {
    let mut n = 0;
    for api in openapi::carregar_pasta(&pasta()) {
        match ligar(st, &api) {
            Ok(_) => n += 1,
            Err(e) => tracing::warn!(api = %api.nome, erro = %e, "API importada não ligou"),
        }
    }
    n
}

#[derive(Debug, Deserialize)]
struct Fonte {
    #[serde(default)]
    especificacao: Option<String>,
    #[serde(default)]
    url: Option<String>,
}

const LIMITE_SPEC: usize = 8 * 1024 * 1024;

/// O texto da especificação: o que veio no corpo ou o que a URL devolve (com a proteção de
/// SSRF do `web.ler`).
async fn obter(f: &Fonte) -> Result<(Value, Option<String>), Box<Response>> {
    let ruim = |m: String| {
        Box::new(problema_simples(
            StatusCode::UNPROCESSABLE_ENTITY,
            "especificacao-invalida",
            "Especificação OpenAPI inválida",
            m,
        ))
    };
    let (texto, origem) = match (&f.especificacao, &f.url) {
        (Some(t), _) if !t.trim().is_empty() => (t.clone(), None),
        (_, Some(u)) if !u.trim().is_empty() => {
            let op = zylos_ferramentas::web::OpcoesWeb::do_ambiente(&crate::bots_api::ambiente);
            let p = zylos_ferramentas::web::baixar(u, &op, LIMITE_SPEC)
                .await
                .map_err(|e| ruim(format!("não consegui baixar {u}: {e}")))?;
            if p.status >= 400 {
                return Err(ruim(format!("{u} respondeu HTTP {}", p.status)));
            }
            (
                String::from_utf8_lossy(&p.corpo).into_owned(),
                Some(p.url.to_string()),
            )
        }
        _ => return Err(ruim("mande `especificacao` (texto) ou `url`".into())),
    };
    if texto.len() > LIMITE_SPEC {
        return Err(ruim("a especificação passa de 8 MB".into()));
    }
    let spec = openapi::ler_especificacao(&texto).map_err(ruim)?;
    Ok((spec, origem))
}

async fn post_previa(_quem: IdentidadeAdmin, Json(f): Json<Fonte>) -> Response {
    let (spec, _) = match obter(&f).await {
        Ok(x) => x,
        Err(r) => return *r,
    };
    let p = openapi::previa(&spec);
    let mut v = serde_json::to_value(&p).unwrap_or_default();
    v["total"] = json!(p.operacoes.len());
    v["max_sem_escolha"] = json!(openapi::MAX_SEM_ESCOLHA);
    let ja: Vec<String> = openapi::carregar_pasta(&pasta())
        .into_iter()
        .map(|a| a.nome)
        .collect();
    v["ja_importadas"] = json!(ja);
    Json(v).into_response()
}

#[derive(Debug, Deserialize)]
struct PedidoImportar {
    nome: String,
    #[serde(flatten)]
    fonte: Fonte,
    #[serde(flatten)]
    escolha: Escolha,
}

async fn post_importar(
    _quem: IdentidadeAdmin,
    State(st): State<ExecucoesState>,
    Json(p): Json<PedidoImportar>,
) -> Response {
    let (spec, origem) = match obter(&p.fonte).await {
        Ok(x) => x,
        Err(r) => return *r,
    };
    let api = match openapi::importar(&p.nome, &spec, &p.escolha, origem.as_deref()) {
        Ok(a) => a,
        Err(m) => {
            return problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "importacao-invalida",
                "Não deu para importar a API",
                m,
            )
        }
    };
    let dir = pasta();
    let a2 = api.clone();
    let gravou = tokio::task::spawn_blocking(move || openapi::gravar(&dir, &a2)).await;
    if let Err(m) = gravou.map_err(|e| e.to_string()).and_then(|r| r) {
        return problema_simples(
            StatusCode::INTERNAL_SERVER_ERROR,
            "erro-ao-gravar",
            "Não consegui gravar a API",
            m,
        );
    }
    match ligar(&st, &api) {
        Ok(nomes) => (
            StatusCode::CREATED,
            Json(json!({
                "nome": api.nome,
                "base_url": api.base_url,
                "autenticacao": api.autenticacao,
                "ferramentas": nomes,
            })),
        )
            .into_response(),
        Err(m) => problema_simples(
            StatusCode::INTERNAL_SERVER_ERROR,
            "erro-interno",
            "As ferramentas não ligaram",
            m,
        ),
    }
}

fn resumo(a: &ApiImportada) -> Value {
    json!({
        "nome": a.nome,
        "titulo": a.titulo,
        "base_url": a.base_url,
        "origem": a.origem,
        "autenticacao": a.autenticacao,
        "operacoes": a.operacoes.iter().map(|o| json!({
            "ferramenta": openapi::nome_da_ferramenta(&a.nome, &o.id),
            "metodo": o.metodo.to_ascii_uppercase(),
            "caminho": o.caminho,
            "efeito": o.efeito,
        })).collect::<Vec<_>>(),
    })
}

async fn get_apis(_quem: IdentidadeAdmin) -> Json<Value> {
    let apis: Vec<Value> = openapi::carregar_pasta(&pasta())
        .iter()
        .map(resumo)
        .collect();
    Json(json!({"apis": apis}))
}

async fn delete_api(
    _quem: IdentidadeAdmin,
    State(st): State<ExecucoesState>,
    Path(nome): Path<String>,
) -> Response {
    if !openapi::nome_valido(&nome) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let arq = pasta().join(format!("{nome}.json"));
    if std::fs::remove_file(&arq).is_err() {
        return StatusCode::NOT_FOUND.into_response();
    }
    if let Ok(mut r) = st.ferramentas.write() {
        r.remover_prefixo(&format!("api.{nome}."));
    }
    StatusCode::NO_CONTENT.into_response()
}

#[derive(Debug, Default, Deserialize)]
struct PedidoTeste {
    #[serde(default)]
    operacao: Option<String>,
    #[serde(default)]
    argumentos: Option<Value>,
}

/// Resultado de um teste de integração (o mesmo formato para OpenAPI, HTTP e Composio).
pub(crate) fn resultado_teste(
    r: Result<zylos_ferramentas::Saida, zylos_ferramentas::ErroFerramenta>,
    inicio: std::time::Instant,
) -> Value {
    let latencia_ms = inicio.elapsed().as_millis() as u64;
    match r {
        Ok(s) => {
            let status = s.dados.as_ref().and_then(|d| d.get("status").cloned());
            let texto: String = s
                .partes
                .iter()
                .filter_map(|p| match p {
                    zylos_pensar::conversa::Parte::Texto { texto } => Some(texto.as_str()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("\n");
            json!({
                "ok": true,
                "status": status,
                "latencia_ms": latencia_ms,
                "detalhe": texto.chars().take(500).collect::<String>(),
            })
        }
        Err(e) => json!({
            "ok": false,
            "status": Value::Null,
            "latencia_ms": latencia_ms,
            "detalhe": e.to_string().chars().take(500).collect::<String>(),
        }),
    }
}

async fn post_testar(
    IdentidadeAdmin(quem): IdentidadeAdmin,
    State(st): State<ExecucoesState>,
    Path(nome): Path<String>,
    corpo: Option<Json<PedidoTeste>>,
) -> Response {
    let pedido = corpo.map(|Json(p)| p).unwrap_or_default();
    let Some(api) = openapi::carregar_pasta(&pasta())
        .into_iter()
        .find(|a| a.nome == nome)
    else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let fs = openapi::ferramentas_concretas(&api, opcoes_http());
    let escolhida = match &pedido.operacao {
        Some(id) => fs.iter().find(|f| &f.operacao().id == id),
        None => fs
            .iter()
            .find(|f| f.operacao().metodo == "get" && f.sem_obrigatorios()),
    };
    let Some(f) = escolhida else {
        return problema_simples(
            StatusCode::UNPROCESSABLE_ENTITY,
            "sem-leitura",
            "Nada para testar",
            "nenhuma operação GET sem parâmetro obrigatório; diga qual em `operacao`".into(),
        );
    };
    if f.operacao().efeito != zylos_ferramentas::Efeito::Rede {
        return problema_simples(
            StatusCode::UNPROCESSABLE_ENTITY,
            "teste-so-leitura",
            "O teste só faz leitura",
            format!(
                "{} muda coisas ({:?})",
                f.operacao().id,
                f.operacao().efeito
            ),
        );
    }
    let cofres = st.seguranca.cofres.clone();
    let tenant = quem.tenant.clone();
    let cofre = match tokio::task::spawn_blocking(move || cofres.valores(&tenant)).await {
        Ok(Ok(c)) => c,
        _ => {
            return problema_simples(
                StatusCode::INTERNAL_SERVER_ERROR,
                "cofre-ilegivel",
                "Cofre do tenant ilegível",
                String::new(),
            )
        }
    };
    let segredos = crate::execucoes_api::segredos_da_execucao(&quem.tenant, &cofre);
    let inicio = std::time::Instant::now();
    let r = f
        .chamar(&pedido.argumentos.unwrap_or_else(|| json!({})), &segredos)
        .await;
    let mut v = resultado_teste(r, inicio);
    v["operacao"] = json!(f.operacao().id);
    Json(v).into_response()
}
