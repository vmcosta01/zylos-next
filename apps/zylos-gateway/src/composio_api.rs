//! Composio como fonte de ferramentas (F28.9) e o teste de integração do HTTP (F28.10).
//!
//! Com `COMPOSIO_API_KEY` no cofre do tenant (no tenant local, também a da instalação), as
//! ações escolhidas viram ferramentas `composio.<slug>` em cada execução, com o mesmo perfil
//! de risco e aprovação das outras (efeito pela marca da ação ou pelo nome, trocável). O
//! OAuth de cada app fica no Composio; o zylos guarda só a chave, no cofre.
//!
//! - `GET    /api/v1/integracoes/composio` → se há chave e as ações escolhidas
//! - `GET    /api/v1/integracoes/composio/contas` → contas conectadas na conta do Composio
//! - `GET    /api/v1/integracoes/composio/ferramentas?toolkit=github` → ações de um app
//! - `POST   /api/v1/integracoes/composio/acoes` `{slugs, efeitos?}` → escolhe (busca o
//!   esquema de cada uma e grava em `~/.zylos/composio.json`)
//! - `DELETE /api/v1/integracoes/composio/acoes/:slug`
//! - `POST   /api/v1/integracoes/composio/testar` → lista as contas (leitura)
//! - `POST   /api/v1/ferramentas/http/testar` `{url, cabecalhos?}` → um GET com a proteção do
//!   `http.ler` e os segredos do cofre por nome (só para o host da URL, por HTTPS)
//!
//! Tudo só para administrador; a chave nunca aparece em resposta nem em erro.

use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::sync::OnceCell;
use url::Url;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_integrations::composio::{ClienteComposio, ComposioError, FerramentaComposio};

use crate::execucoes_api::{problema_simples, ExecucoesState};
use crate::identidade::IdentidadeAdmin;

pub const CHAVE: &str = "COMPOSIO_API_KEY";
/// Teto de ações escolhidas.
pub const MAX_ACOES: usize = 100;
const MAX_CARACTERES: usize = 30_000;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/integracoes/composio", get(get_estado))
        .route("/integracoes/composio/contas", get(get_contas))
        .route("/integracoes/composio/ferramentas", get(get_ferramentas))
        .route("/integracoes/composio/acoes", post(post_acoes))
        .route("/integracoes/composio/acoes/:slug", delete(delete_acao))
        .route("/integracoes/composio/testar", post(post_testar))
        .route("/ferramentas/http/testar", post(post_testar_http))
}

/// Uma ação escolhida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Acao {
    pub slug: String,
    pub nome: String,
    pub descricao: String,
    pub toolkit: String,
    pub esquema: Value,
    pub efeito: Efeito,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Escolhidas {
    #[serde(default)]
    pub acoes: Vec<Acao>,
}

/// `ZYLOS_COMPOSIO_ARQUIVO` ou `~/.zylos/composio.json`.
pub fn arquivo() -> PathBuf {
    crate::bots_api::ambiente("ZYLOS_COMPOSIO_ARQUIVO")
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            zylos_pensar::casa_zylos(&crate::bots_api::ambiente).join("composio.json")
        })
}

pub fn carregar() -> Escolhidas {
    std::fs::read(arquivo())
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn gravar(e: &Escolhidas) -> Result<(), String> {
    let a = arquivo();
    if let Some(p) = a.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    let tmp = a.with_extension("json.tmp");
    std::fs::write(
        &tmp,
        serde_json::to_vec_pretty(e).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &a).map_err(|e| e.to_string())
}

/// Efeito de uma ação: as marcas do Composio (`readOnlyHint`, `destructiveHint`) e, sem
/// elas, o verbo no nome. Na dúvida, escrita externa (pede aprovação).
pub fn efeito_sugerido(f: &FerramentaComposio) -> Efeito {
    let tem = |t: &str| f.tags.iter().any(|x| x.eq_ignore_ascii_case(t));
    if tem("destructiveHint") {
        return Efeito::Irreversivel;
    }
    if tem("readOnlyHint") {
        return Efeito::Rede;
    }
    let partes: Vec<String> = f
        .slug
        .to_ascii_uppercase()
        .split('_')
        .map(str::to_string)
        .collect();
    let le = [
        "GET", "LIST", "SEARCH", "FETCH", "FIND", "READ", "RETRIEVE", "QUERY",
    ];
    let apaga = ["DELETE", "REMOVE", "DESTROY", "PURGE"];
    if partes.iter().any(|p| apaga.contains(&p.as_str())) {
        Efeito::Irreversivel
    } else if partes
        .iter()
        .skip(1)
        .take(2)
        .any(|p| le.contains(&p.as_str()))
    {
        Efeito::Rede
    } else {
        Efeito::EscritaExterna
    }
}

/// `GITHUB_CREATE_ISSUE` → `composio.github_create_issue`.
pub fn nome_da_ferramenta(slug: &str) -> String {
    let mut s = String::new();
    for c in slug.to_ascii_lowercase().chars() {
        let c = if c.is_ascii_alphanumeric() { c } else { '_' };
        if c == '_' && (s.is_empty() || s.ends_with('_')) {
            continue;
        }
        s.push(c);
    }
    let s: String = s.trim_end_matches('_').chars().take(52).collect();
    format!("composio.{}", s.trim_end_matches('_'))
}

/// A ferramenta de uma ação, com o cliente do tenant da execução.
struct FerramentaAcao {
    perfil: Perfil,
    acao: Acao,
    cliente: ClienteComposio,
    /// Conta conectada do toolkit, achada na primeira chamada.
    conta: Arc<OnceCell<Option<String>>>,
}

fn erro_composio(e: ComposioError) -> ErroFerramenta {
    match e {
        ComposioError::RateLimited(s) => {
            ErroFerramenta::passageiro(format!("o Composio pediu para esperar {s}s"))
        }
        ComposioError::AuthRequired(m) => ErroFerramenta::Negada(m),
        e => ErroFerramenta::falhou(e.to_string()),
    }
}

#[async_trait]
impl Ferramenta for FerramentaAcao {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        let toolkit = self.acao.toolkit.clone();
        let conta = self
            .conta
            .get_or_try_init(|| async {
                let contas = self.cliente.contas().await.map_err(erro_composio)?;
                Ok::<_, ErroFerramenta>(
                    contas
                        .into_iter()
                        .find(|c| c.toolkit == toolkit && c.status.eq_ignore_ascii_case("active"))
                        .map(|c| c.id),
                )
            })
            .await?
            .clone();
        let Some(conta) = conta else {
            return Err(ErroFerramenta::Negada(format!(
                "não há conta do {} conectada no Composio; conecte em app.composio.dev",
                self.acao.toolkit
            )));
        };
        let dados = self
            .cliente
            .executar(&self.acao.slug, a, Some(&conta), None)
            .await
            .map_err(erro_composio)?;
        let mut t = serde_json::to_string_pretty(&dados).unwrap_or_default();
        let cortado = t.chars().count() > MAX_CARACTERES;
        if cortado {
            t = t.chars().take(MAX_CARACTERES).collect();
            t.push_str("\n\n[resultado cortado]");
        }
        Ok(Saida::texto(t).com_dados(json!({
            "slug": self.acao.slug,
            "toolkit": self.acao.toolkit,
            "cortado": cortado,
        })))
    }
}

/// O cliente do Composio para um tenant, se houver chave.
fn cliente(tenant: &str, cofre: &crate::cofre_tenant::Valores) -> Option<ClienteComposio> {
    let chave = crate::execucoes_api::segredos_da_execucao(tenant, cofre).valor(CHAVE)?;
    Some(ClienteComposio::novo(
        chave,
        crate::bots_api::ambiente("ZYLOS_COMPOSIO_API_URL"),
    ))
}

fn perfil_da(a: &Acao) -> Perfil {
    let mut esquema = a.esquema.clone();
    if !esquema.is_object() || esquema.get("type").is_none() {
        esquema = json!({"type": "object"});
    }
    let titulo = if a.nome.is_empty() { &a.slug } else { &a.nome };
    let desc: String = a.descricao.chars().take(600).collect();
    Perfil::novo(
        nome_da_ferramenta(&a.slug),
        format!("{titulo} ({}, via Composio). {desc}", a.toolkit),
        esquema,
        a.efeito,
    )
    .com_tempo_limite(std::time::Duration::from_secs(90))
}

/// Põe as ações escolhidas no registro da execução, se o tenant tem chave.
pub fn acrescentar(r: &mut Registro, tenant: &str, cofre: &crate::cofre_tenant::Valores) {
    let escolhidas = carregar();
    if escolhidas.acoes.is_empty() {
        return;
    }
    let Some(c) = cliente(tenant, cofre) else {
        return;
    };
    for a in escolhidas.acoes {
        let f = FerramentaAcao {
            perfil: perfil_da(&a),
            acao: a,
            cliente: c.clone(),
            conta: Arc::new(OnceCell::new()),
        };
        if let Err(e) = r.registrar(f) {
            tracing::warn!(erro = %e, "ação do Composio ignorada");
        }
    }
}

async fn cofre_de(
    st: &ExecucoesState,
    tenant: &str,
) -> Result<crate::cofre_tenant::Valores, Box<Response>> {
    let cofres = st.seguranca.cofres.clone();
    let t = tenant.to_string();
    match tokio::task::spawn_blocking(move || cofres.valores(&t)).await {
        Ok(Ok(c)) => Ok(c),
        _ => Err(Box::new(problema_simples(
            StatusCode::INTERNAL_SERVER_ERROR,
            "cofre-ilegivel",
            "Cofre do tenant ilegível",
            String::new(),
        ))),
    }
}

async fn cliente_ou_erro(
    st: &ExecucoesState,
    tenant: &str,
) -> Result<ClienteComposio, Box<Response>> {
    let cofre = cofre_de(st, tenant).await?;
    cliente(tenant, &cofre).ok_or_else(|| {
        Box::new(problema_simples(
            StatusCode::PRECONDITION_FAILED,
            "sem-chave-composio",
            "Composio sem chave",
            format!("guarde {CHAVE} no cofre (Preferências → Cofre)"),
        ))
    })
}

fn falha_composio(e: ComposioError) -> Response {
    let s = match e {
        ComposioError::AuthRequired(_) => StatusCode::UNAUTHORIZED,
        ComposioError::RateLimited(_) => StatusCode::TOO_MANY_REQUESTS,
        _ => StatusCode::BAD_GATEWAY,
    };
    problema_simples(
        s,
        "composio",
        "O Composio respondeu com erro",
        e.to_string(),
    )
}

async fn get_estado(
    IdentidadeAdmin(quem): IdentidadeAdmin,
    State(st): State<ExecucoesState>,
) -> Response {
    let cofre = match cofre_de(&st, &quem.tenant).await {
        Ok(c) => c,
        Err(r) => return *r,
    };
    let e = carregar();
    Json(json!({
        "configurado": cliente(&quem.tenant, &cofre).is_some(),
        "chave": CHAVE,
        "acoes": e.acoes.iter().map(|a| json!({
            "slug": a.slug,
            "ferramenta": nome_da_ferramenta(&a.slug),
            "nome": a.nome,
            "toolkit": a.toolkit,
            "efeito": a.efeito,
        })).collect::<Vec<_>>(),
    }))
    .into_response()
}

async fn get_contas(
    IdentidadeAdmin(quem): IdentidadeAdmin,
    State(st): State<ExecucoesState>,
) -> Response {
    let c = match cliente_ou_erro(&st, &quem.tenant).await {
        Ok(c) => c,
        Err(r) => return *r,
    };
    match c.contas().await {
        Ok(v) => Json(json!({"contas": v})).into_response(),
        Err(e) => falha_composio(e),
    }
}

#[derive(Debug, Deserialize)]
struct FiltroToolkit {
    toolkit: String,
}

async fn get_ferramentas(
    IdentidadeAdmin(quem): IdentidadeAdmin,
    State(st): State<ExecucoesState>,
    Query(f): Query<FiltroToolkit>,
) -> Response {
    let c = match cliente_ou_erro(&st, &quem.tenant).await {
        Ok(c) => c,
        Err(r) => return *r,
    };
    match c.ferramentas(f.toolkit.trim(), 500).await {
        Ok(v) => Json(json!({"ferramentas": v.iter().map(|x| json!({
            "slug": x.slug,
            "nome": x.nome,
            "descricao": x.descricao,
            "efeito_sugerido": efeito_sugerido(x),
        })).collect::<Vec<_>>()}))
        .into_response(),
        Err(e) => falha_composio(e),
    }
}

#[derive(Debug, Deserialize)]
struct PedidoAcoes {
    slugs: Vec<String>,
    #[serde(default)]
    efeitos: std::collections::HashMap<String, Efeito>,
}

async fn post_acoes(
    IdentidadeAdmin(quem): IdentidadeAdmin,
    State(st): State<ExecucoesState>,
    Json(p): Json<PedidoAcoes>,
) -> Response {
    let c = match cliente_ou_erro(&st, &quem.tenant).await {
        Ok(c) => c,
        Err(r) => return *r,
    };
    let mut e = carregar();
    for slug in &p.slugs {
        let f = match c.ferramenta(slug.trim()).await {
            Ok(f) => f,
            Err(ComposioError::AppNotFound(s)) => {
                return problema_simples(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "acao-desconhecida",
                    "Ação desconhecida",
                    format!("o Composio não tem a ação {s}"),
                )
            }
            Err(err) => return falha_composio(err),
        };
        let a = Acao {
            efeito: p
                .efeitos
                .get(&f.slug)
                .copied()
                .unwrap_or_else(|| efeito_sugerido(&f)),
            slug: f.slug.clone(),
            nome: f.nome,
            descricao: f.descricao,
            toolkit: f.toolkit,
            esquema: f.esquema,
        };
        // Confere que vira ferramenta válida antes de gravar.
        let mut r = Registro::novo();
        if let Err(err) = r.registrar(FerramentaAcao {
            perfil: perfil_da(&a),
            acao: a.clone(),
            cliente: c.clone(),
            conta: Arc::new(OnceCell::new()),
        }) {
            return problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "acao-invalida",
                "A ação não vira ferramenta",
                err.to_string(),
            );
        }
        e.acoes.retain(|x| x.slug != a.slug);
        e.acoes.push(a);
    }
    if e.acoes.len() > MAX_ACOES {
        return problema_simples(
            StatusCode::UNPROCESSABLE_ENTITY,
            "acoes-demais",
            "Ações demais",
            format!("no máximo {MAX_ACOES} ações do Composio"),
        );
    }
    let e2 = e.clone();
    match tokio::task::spawn_blocking(move || gravar(&e2)).await {
        Ok(Ok(())) => (
            StatusCode::CREATED,
            Json(json!({"ferramentas": e.acoes.iter().map(|a| nome_da_ferramenta(&a.slug)).collect::<Vec<_>>()})),
        )
            .into_response(),
        _ => problema_simples(
            StatusCode::INTERNAL_SERVER_ERROR,
            "erro-ao-gravar",
            "Não consegui gravar as ações",
            String::new(),
        ),
    }
}

async fn delete_acao(_quem: IdentidadeAdmin, Path(slug): Path<String>) -> Response {
    let mut e = carregar();
    let antes = e.acoes.len();
    e.acoes.retain(|a| a.slug != slug);
    if e.acoes.len() == antes {
        return StatusCode::NOT_FOUND.into_response();
    }
    match gravar(&e) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(m) => problema_simples(
            StatusCode::INTERNAL_SERVER_ERROR,
            "erro-ao-gravar",
            "Não consegui gravar as ações",
            m,
        ),
    }
}

async fn post_testar(
    IdentidadeAdmin(quem): IdentidadeAdmin,
    State(st): State<ExecucoesState>,
) -> Response {
    let c = match cliente_ou_erro(&st, &quem.tenant).await {
        Ok(c) => c,
        Err(r) => return *r,
    };
    let inicio = std::time::Instant::now();
    let r = c.contas().await;
    let latencia_ms = inicio.elapsed().as_millis() as u64;
    Json(match r {
        Ok(v) => {
            let apps: Vec<&str> = v.iter().map(|c| c.toolkit.as_str()).collect();
            json!({
                "ok": true,
                "status": 200,
                "latencia_ms": latencia_ms,
                "detalhe": format!("{} conta(s) conectada(s): {}", v.len(), apps.join(", ")),
            })
        }
        Err(e) => json!({
            "ok": false,
            "status": Value::Null,
            "latencia_ms": latencia_ms,
            "detalhe": e.to_string(),
        }),
    })
    .into_response()
}

#[derive(Debug, Deserialize)]
struct PedidoTesteHttp {
    url: String,
    #[serde(default)]
    cabecalhos: std::collections::BTreeMap<String, String>,
}

async fn post_testar_http(
    IdentidadeAdmin(quem): IdentidadeAdmin,
    State(st): State<ExecucoesState>,
    Json(p): Json<PedidoTesteHttp>,
) -> Response {
    let cofre = match cofre_de(&st, &quem.tenant).await {
        Ok(c) => c,
        Err(r) => return *r,
    };
    // Quem testa é o administrador, que digitou a URL: os segredos podem ir para esse host.
    let marcado = p.url.replace("{{", "").replace("}}", "");
    let host = Url::parse(&marcado)
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
        .unwrap_or_default();
    let politica = zylos_ferramentas::http::PoliticaHttp {
        hosts: vec![host],
        segredos: vec!["*".into()],
    };
    let ctx = Contexto {
        segredos: crate::execucoes_api::segredos_da_execucao(&quem.tenant, &cofre),
        http: politica,
        ..Default::default()
    };
    let f = zylos_ferramentas::http::FerramentaHttp::ler(
        zylos_ferramentas::http::OpcoesHttp::do_ambiente(&crate::bots_api::ambiente),
    );
    let inicio = std::time::Instant::now();
    let r = f
        .executar(json!({"url": p.url, "cabecalhos": p.cabecalhos}), &ctx)
        .await;
    Json(crate::apis_api::resultado_teste(r, inicio)).into_response()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn f(slug: &str, tags: &[&str]) -> FerramentaComposio {
        FerramentaComposio {
            slug: slug.into(),
            nome: String::new(),
            descricao: String::new(),
            toolkit: "github".into(),
            esquema: json!({"type": "object"}),
            tags: tags.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn efeitos_e_nomes() {
        assert_eq!(efeito_sugerido(&f("GITHUB_LIST_ISSUES", &[])), Efeito::Rede);
        assert_eq!(efeito_sugerido(&f("GMAIL_FETCH_EMAILS", &[])), Efeito::Rede);
        assert_eq!(
            efeito_sugerido(&f("GITHUB_CREATE_ISSUE", &[])),
            Efeito::EscritaExterna
        );
        assert_eq!(
            efeito_sugerido(&f("GITHUB_DELETE_REPO", &[])),
            Efeito::Irreversivel
        );
        assert_eq!(
            efeito_sugerido(&f("SLACK_SEND", &["readOnlyHint"])),
            Efeito::Rede
        );
        assert_eq!(
            efeito_sugerido(&f("X_LIST", &["destructiveHint"])),
            Efeito::Irreversivel
        );
        assert_eq!(
            nome_da_ferramenta("GITHUB__CREATE_ISSUE_"),
            "composio.github_create_issue"
        );
        assert!(zylos_pensar::conversa::nome_ferramenta_valido(
            &nome_da_ferramenta(&"A_".repeat(80))
        ));
    }
}
