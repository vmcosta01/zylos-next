//! F37.1: a fila de PRs do zylos dentro do gateway.
//!
//! - Rodada automática a cada `ZYLOS_PRS_INTERVALO_MIN` minutos (mínimo 5; sem a variável,
//!   não roda sozinha). Só liga se existe `<dados>/prs/config.json`.
//! - Avisos e pedidos de sim vão para o Telegram, com os botões "Pode entrar" e "Agora não"
//!   (só nos chats listados em `ZYLOS_TELEGRAM_CHATS`, nunca com `*`).
//! - Rotas: `GET /prs/estado`, `POST /prs/rodar` (`{"simular": true}` só mostra),
//!   `POST /prs/:numero/nao`, `POST /prs/:numero/pedir` (manda de novo o pedido com os
//!   botões no Telegram; não aprova nada) e `POST /prs/:numero/sim-janela`.
//! - O sim por HTTP só existe em `sim-janela`, e só com o segredo do cabeçalho
//!   `x-zylos-janela`. Esse segredo só o processo do app de desktop tem: chega ao gateway em
//!   `ZYLOS_PRS_SEGREDO_JANELA` e é apagado do ambiente ao ler, para as ferramentas dos
//!   agentes (processos filhos) não herdarem. Sem ele, um agente com acesso ao gateway
//!   poderia aprovar o próprio PR. Fora isso, o sim vem da CLI ou do botão do Telegram, que
//!   só o Victor vê. As rotas pedem quem administra a instalação.

use crate::identidade::IdentidadeAdmin;
use crate::prs_investigador::InvestigadorCi;
use axum::extract::{Path as AxumPath, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use zylos_prs::arquivo;
use zylos_prs::ciclo::{Ambiente, Avisos};
use zylos_prs::forja::Forja;
use zylos_prs::{Aviso, Estado, Relatorio};

/// Uma só trava no processo inteiro para tudo que lê e grava `estado.json` (rodada, botões,
/// rotas): duas instâncias de [`PrsGateway`] não podem gravar uma por cima da outra.
static TRAVA: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Segredo da janela de aprovação do app de desktop (`None` = rota `sim-janela` sempre 403).
static SEGREDO_JANELA: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();

/// Lê `ZYLOS_PRS_SEGREDO_JANELA` uma vez (32 caracteres ou mais, senão fica sem segredo) e
/// apaga a variável do ambiente, para os processos filhos não herdarem. O `main` chama na
/// primeira linha, antes de montar rotas, laços e agentes.
pub fn ler_segredo_janela() {
    let segredo = std::env::var("ZYLOS_PRS_SEGREDO_JANELA")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| s.chars().count() >= 32);
    std::env::remove_var("ZYLOS_PRS_SEGREDO_JANELA");
    let _ = SEGREDO_JANELA.set(segredo);
}

/// O acesso ao GitHub só da fila de PRs, da trilha D e da porta do GitHub (`None` = não há).
static ACESSO_PROPRIO: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();

/// Defeito 107: lê `ZYLOS_PRS_GITHUB_TOKEN` uma vez e apaga a variável do ambiente, para as
/// ferramentas dos agentes e os processos filhos não a verem. O `main` chama junto com
/// [`ler_segredo_janela`].
pub fn ler_acesso_ao_github() {
    let t = arquivo::acesso_proprio(&|k| std::env::var(k).ok());
    std::env::remove_var(arquivo::VAR_ACESSO_PROPRIO);
    let _ = ACESSO_PROPRIO.set(t);
}

pub(crate) fn acesso_proprio() -> Option<&'static str> {
    ACESSO_PROPRIO.get().and_then(|s| s.as_deref())
}

/// O acesso de quem abre e mescla PR em nome do zylos: o próprio ou, sem ele, o comum.
pub(crate) fn token_github() -> Option<String> {
    acesso_proprio()
        .map(str::to_string)
        .or_else(|| arquivo::token(&|k| std::env::var(k).ok()))
}

const FALTA_TOKEN: &str = "defina ZYLOS_PRS_GITHUB_TOKEN com um token do GitHub";

fn segredo_janela() -> Option<&'static str> {
    SEGREDO_JANELA.get().and_then(|s| s.as_deref())
}

/// Forja e clone da fila de PRs, para a trilha D abrir PRs. `None` se a fila não está
/// configurada (`<dados>/prs/config.json`); `Some(Err)` se está mas falta token ou o arquivo é inválido.
pub fn forja_e_git() -> Option<Result<(zylos_prs::forja::Github, zylos_prs::git::GitLocal), String>>
{
    let g = do_ambiente()?;
    let cfg = match arquivo::ler(&g.pasta) {
        Ok(c) => c,
        Err(e) => return Some(Err(e)),
    };
    let Some(token) = token_github() else {
        return Some(Err(FALTA_TOKEN.to_string()));
    };
    Some(arquivo::montar(&cfg, &g.pasta, &token))
}

/// A fila ligada: onde ficam config, estado e clone.
pub struct PrsGateway {
    pasta: PathBuf,
}

impl PrsGateway {
    fn estado_arq(&self) -> PathBuf {
        self.pasta.join("estado.json")
    }
}

/// Liga só se `<dados>/prs/config.json` existe.
pub fn do_ambiente() -> Option<Arc<PrsGateway>> {
    let pasta = arquivo::pasta_em(&zylos_pensar::casa_zylos(&|k| std::env::var(k).ok()));
    pasta
        .join("config.json")
        .exists()
        .then(|| Arc::new(PrsGateway { pasta }))
}

/// O intervalo da rodada automática: `None` com a fila sem configuração, com
/// `ZYLOS_PRS_INTERVALO_MIN` faltando ou abaixo do mínimo de 5 minutos.
pub fn intervalo_automatico() -> Option<Duration> {
    do_ambiente()?;
    let valor = std::env::var("ZYLOS_PRS_INTERVALO_MIN").ok()?;
    let minutos = valor.trim().parse::<u64>().ok().filter(|m| *m >= 5)?;
    Some(Duration::from_secs(minutos * 60))
}

/// Rodada em segundo plano a cada `ZYLOS_PRS_INTERVALO_MIN` minutos (mínimo 5).
pub fn ligar_laco(g: Arc<PrsGateway>) {
    let Some(intervalo) = intervalo_automatico() else {
        if let Ok(valor) = std::env::var("ZYLOS_PRS_INTERVALO_MIN") {
            tracing::warn!(valor = %valor, "fila de PRs: ZYLOS_PRS_INTERVALO_MIN precisa ser 5 ou mais; rodada automática desligada");
        }
        return;
    };
    let Ok(h) = tokio::runtime::Handle::try_current() else {
        tracing::warn!("fila de PRs: sem runtime do tokio; rodada automática desligada");
        return;
    };
    tracing::info!(
        minutos = intervalo.as_secs() / 60,
        "fila de PRs: rodada automática ligada"
    );
    h.spawn(async move {
        crate::saude::anotar_verificacao(
            crate::saude::FILA_PRS,
            zylos_sentinel::marcador::Estado::NaoVerificou {
                motivo: "a rodada automática ainda não aconteceu desde que o zylos ligou"
                    .to_string(),
            },
        );
        let mut t = tokio::time::interval(intervalo);
        t.tick().await;
        loop {
            t.tick().await;
            let Ok(_trava) = TRAVA.try_lock() else {
                tracing::info!("fila de PRs: rodada automática pulada, outra está em curso");
                continue;
            };
            match rodada(&g, false).await {
                Ok(_) => crate::saude::anotar_verificacao(
                    crate::saude::FILA_PRS,
                    zylos_sentinel::marcador::Estado::Verificou { ok: true },
                ),
                Err(e) => {
                    let e = zylos_prs::seguranca::mascarar(&e, &[]);
                    tracing::warn!(erro = %e, "fila de PRs: rodada falhou");
                    crate::canais_api::avisar(&format!("A fila de PRs não rodou: {e}")).await;
                    crate::saude::anotar_verificacao(
                        crate::saude::FILA_PRS,
                        zylos_sentinel::marcador::Estado::NaoVerificou { motivo: e },
                    );
                }
            }
        }
    });
}

/// Uma rodada completa. Quem chama segura a trava.
async fn rodada(g: &PrsGateway, simular: bool) -> Result<Relatorio, String> {
    let mut cfg = arquivo::ler(&g.pasta)?;
    cfg.fila.simular |= simular;
    let token = token_github().ok_or(FALTA_TOKEN)?;
    let (forja, mut repo) = arquivo::montar(&cfg, &g.pasta, &token)?;
    let caminho = g.estado_arq();
    let mut estado = Estado::ler(&caminho).map_err(|e| format!("estado.json: {e}"))?;
    let (revisor, falha_revisor) =
        zylos_prs::revisor::montar(cfg.fila.revisor.clone(), &|k| std::env::var(k).ok());
    let (revisao_codigo, falha_revisao) =
        zylos_prs::revisor_codigo::montar(cfg.fila.revisao_codigo.clone(), &|k| {
            std::env::var(k).ok()
        });
    let h = tokio::runtime::Handle::current();
    // O teste do lote é síncrono e longo: fora das threads do tokio.
    tokio::task::spawn_blocking(move || {
        let agora = chrono::Utc::now().to_rfc3339();
        let mut r = h.block_on(zylos_prs::rodar(
            Ambiente {
                forja: &forja,
                repo: &mut repo,
                avisos: &AvisosTelegram,
                investigador: &InvestigadorCi,
                revisor: revisor.as_ref(),
                revisao: revisao_codigo.as_deref(),
            },
            &mut estado,
            &cfg.fila,
            &agora,
        ));
        r.erros.extend(falha_revisor);
        r.erros.extend(falha_revisao);
        if !cfg.fila.simular {
            estado
                .gravar(&caminho)
                .map_err(|e| format!("não gravei o estado: {e}"))?;
            // 54.12: o pior teste instável do dia vira pedido de conserto na trilha D.
            if let Some((nome, vezes)) = r.pior_instavel.clone().filter(|(_, v)| *v >= 2) {
                if let Err(e) = anotar_instavel(&nome, vezes) {
                    r.erros
                        .push(format!("não anotei o teste instável {nome}: {e}"));
                }
            }
        }
        Ok(r)
    })
    .await
    .map_err(|e| format!("a rodada caiu: {e}"))?
}

/// Põe o teste instável na lista da trilha D (que abre o PR de conserto pelo caminho de
/// sempre). Já estando lá, não faz nada.
fn anotar_instavel(nome: &str, vezes: u32) -> Result<(), String> {
    use zylos_evolucao::melhorias;
    let p = zylos_evolucao::Pastas::na_casa(&zylos_pensar::casa_zylos(&crate::bots_api::ambiente));
    let mut b = melhorias::Backlog::ler(&p)?;
    if b.adicionar(melhorias::de_teste_instavel(
        nome,
        vezes,
        chrono::Utc::now(),
    )) {
        b.gravar(&p)?;
    }
    Ok(())
}

/// Avisos da fila no Telegram; pedido de sim vai com os botões.
struct AvisosTelegram;

#[async_trait::async_trait]
impl Avisos for AvisosTelegram {
    async fn avisar(&self, aviso: &Aviso) {
        match &aviso.pedir_sim {
            Some((numero, sha)) => {
                crate::canais_api::avisar_pr(&aviso.texto, *numero, sha).await;
            }
            None => {
                crate::canais_api::avisar(&aviso.texto).await;
            }
        }
    }
}

/// Botão "Pode entrar": o sim vale só se o PR ainda está no commit do botão.
pub async fn sim_por_botao(numero: u64, sha_prefixo: &str, canal: &str) -> String {
    if sha_prefixo.len() != 40 || !sha_prefixo.chars().all(|c| c.is_ascii_hexdigit()) {
        return format!("O botão do #{numero} veio sem o commit; use `zylos prs sim {numero}`.");
    }
    let Some(g) = do_ambiente() else {
        return "A fila de PRs está desligada.".into();
    };
    // Uma rodada pode levar o tempo do teste do lote; o laço do Telegram não fica parado
    // esperando por ela.
    let Ok(_trava) = tokio::time::timeout(std::time::Duration::from_secs(10), TRAVA.lock()).await
    else {
        return format!(
            "A fila está no meio de uma rodada agora; toque em \"Pode entrar\" do #{numero} de novo daqui a alguns minutos."
        );
    };
    let cfg = match arquivo::ler(&g.pasta) {
        Ok(c) => c,
        Err(e) => return e,
    };
    let Some(token) = token_github() else {
        return "Falta o token do GitHub (ZYLOS_PRS_GITHUB_TOKEN).".into();
    };
    let forja = match arquivo::montar(&cfg, &g.pasta, &token) {
        Ok((f, _)) => f,
        Err(e) => return zylos_prs::seguranca::mascarar(&e, std::slice::from_ref(&token)),
    };
    let pr = match forja.prs_abertos().await {
        Ok(l) => l.into_iter().find(|p| p.numero == numero),
        Err(e) => {
            return zylos_prs::seguranca::mascarar(
                &format!("Não consegui ler os PRs: {e}"),
                std::slice::from_ref(&token),
            )
        }
    };
    let Some(pr) = pr else {
        return format!("O #{numero} não está mais aberto.");
    };
    if !pr.sha.starts_with(sha_prefixo) {
        return format!(
            "O #{numero} recebeu um commit novo depois deste pedido; o sim não vale para ele. Na próxima rodada chega um pedido novo."
        );
    }
    let caminho = g.estado_arq();
    let mut estado = match Estado::ler(&caminho) {
        Ok(e) => e,
        Err(e) => return format!("Não li o estado da fila: {e}"),
    };
    estado.dar_sim(numero, &pr.sha, canal, &chrono::Utc::now().to_rfc3339());
    match estado.gravar(&caminho) {
        Ok(()) => format!(
            "Sim registrado para o #{numero} \"{}\". Ele entra na próxima rodada se o teste do lote passar.",
            pr.titulo
        ),
        Err(e) => format!("Não gravei o sim: {e}"),
    }
}

/// Botão "Agora não" (ou a rota): tira o sim, se havia.
pub async fn nao_por_botao(numero: u64) -> String {
    let Some(g) = do_ambiente() else {
        return "A fila de PRs está desligada.".into();
    };
    tirar_sim(&g, numero).await
}

async fn tirar_sim(g: &PrsGateway, numero: u64) -> String {
    let _trava = TRAVA.lock().await;
    let caminho = g.estado_arq();
    let mut estado = match Estado::ler(&caminho) {
        Ok(e) => e,
        Err(e) => return format!("Não li o estado da fila: {e}"),
    };
    let tinha = estado.sims.remove(&numero).is_some();
    if let Err(e) = estado.gravar(&caminho) {
        return format!("Não gravei: {e}");
    }
    if tinha {
        format!("Sim do #{numero} retirado.")
    } else {
        format!("Certo, o #{numero} fica de fora.")
    }
}

type Resposta = (StatusCode, Json<Value>);

fn desligada() -> Resposta {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(json!({"error": "a fila de PRs está desligada (sem prs/config.json)"})),
    )
}

async fn rota_estado(
    _quem: IdentidadeAdmin,
    State(st): State<Option<Arc<PrsGateway>>>,
) -> Resposta {
    // Desligada não é erro para quem só olha: o cockpit abre o painel de aprovações em toda
    // instalação e não deve ver 503 só porque a fila de PRs não foi configurada.
    let Some(g) = st else {
        return (
            StatusCode::OK,
            Json(json!({"ligada": false, "pedidos": {}})),
        );
    };
    match Estado::ler(&g.estado_arq()) {
        Ok(e) => (StatusCode::OK, Json(json!(e))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": format!("estado.json: {e}")})),
        ),
    }
}

/// 51.6: `GET /prs/metricas` — medianas da fila de revisão (todos e por risco) e os PRs que
/// pedem atenção (risco alto ou fila acima do histórico).
async fn rota_metricas(
    _quem: IdentidadeAdmin,
    State(st): State<Option<Arc<PrsGateway>>>,
) -> Resposta {
    let Some(g) = st else {
        return (StatusCode::OK, Json(json!({"ligada": false})));
    };
    match Estado::ler(&g.estado_arq()) {
        Ok(e) => (
            StatusCode::OK,
            Json(metricas(&e, &chrono::Utc::now().to_rfc3339())),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": format!("estado.json: {e}")})),
        ),
    }
}

fn metricas(e: &Estado, agora: &str) -> Value {
    use zylos_prs::auditavel;
    let (todos, por_risco) = auditavel::resumo(&e.medidas, agora);
    json!({
        "ligada": true,
        "todos": todos,
        "por_risco": por_risco,
        "avisos": auditavel::avisos(&e.medidas, agora),
    })
}

#[derive(Deserialize, Default)]
struct CorpoRodar {
    #[serde(default)]
    simular: bool,
}

async fn rota_rodar(
    _quem: IdentidadeAdmin,
    State(st): State<Option<Arc<PrsGateway>>>,
    corpo: Option<Json<CorpoRodar>>,
) -> Resposta {
    let Some(g) = st else { return desligada() };
    let simular = corpo.map(|Json(c)| c.simular).unwrap_or(false);
    let Ok(_trava) = TRAVA.try_lock() else {
        return (
            StatusCode::CONFLICT,
            Json(json!({"error": "já tem uma rodada da fila acontecendo"})),
        );
    };
    match rodada(&g, simular).await {
        Ok(r) => (
            StatusCode::OK,
            Json(json!({"texto": r.texto(), "relatorio": r})),
        ),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))),
    }
}

#[derive(Deserialize)]
struct CorpoJanela {
    sha: String,
}

/// Sim vindo da janela de confirmação do app de desktop: só vale com o segredo do cabeçalho.
async fn rota_sim_janela(
    _quem: IdentidadeAdmin,
    headers: axum::http::HeaderMap,
    AxumPath(numero): AxumPath<u64>,
    Json(c): Json<CorpoJanela>,
) -> Resposta {
    let recusa = || {
        (
            StatusCode::FORBIDDEN,
            Json(json!({"error": "só o app de desktop aprova por aqui"})),
        )
    };
    let Some(segredo) = segredo_janela() else {
        return recusa();
    };
    let recebido = headers
        .get("x-zylos-janela")
        .map(|v| v.as_bytes())
        .unwrap_or_default();
    if !crate::tempo_constante::iguais(segredo.as_bytes(), recebido) {
        return recusa();
    }
    (
        StatusCode::OK,
        Json(json!({"texto": sim_por_botao(numero, &c.sha, "janela").await})),
    )
}

/// Último "Pedir no Telegram" de cada PR, para não encher os chats.
static ULTIMOS_PEDIDOS: std::sync::LazyLock<std::sync::Mutex<HashMap<u64, Instant>>> =
    std::sync::LazyLock::new(Default::default);

/// No máximo um pedido por PR a cada 60 s.
fn pode_pedir(ultimo: Option<Instant>, agora: Instant) -> bool {
    ultimo.is_none_or(|u| agora.saturating_duration_since(u) >= Duration::from_secs(60))
}

/// Título do PR (escrito por quem abriu o PR) sem caracteres de controle e com no máximo
/// 120 caracteres, antes de ir ao Telegram.
fn titulo_limpo(t: &str) -> String {
    let filtrado: String = t.chars().filter(|c| !c.is_control()).collect();
    let filtrado = filtrado.trim();
    if filtrado.chars().count() <= 120 {
        return filtrado.to_string();
    }
    let mut s: String = filtrado.chars().take(120).collect();
    s.push('…');
    s
}

/// Manda de novo ao Telegram o pedido de sim com os botões. Não aprova nada.
async fn rota_pedir(
    _quem: IdentidadeAdmin,
    State(st): State<Option<Arc<PrsGateway>>>,
    AxumPath(numero): AxumPath<u64>,
) -> Resposta {
    let Some(g) = st else { return desligada() };
    let estado = match Estado::ler(&g.estado_arq()) {
        Ok(e) => e,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": format!("estado.json: {e}")})),
            )
        }
    };
    let Some(pedido) = estado.pedidos.get(&numero) else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({"error": format!("o #{numero} não está esperando o seu sim")})),
        );
    };
    {
        let mut ultimos = ULTIMOS_PEDIDOS.lock().unwrap_or_else(|e| e.into_inner());
        let agora = Instant::now();
        if !pode_pedir(ultimos.get(&numero).copied(), agora) {
            return (
                StatusCode::TOO_MANY_REQUESTS,
                Json(
                    json!({"error": format!("Espere um minuto antes de pedir de novo o #{numero}.")}),
                ),
            );
        }
        ultimos.insert(numero, agora);
    }
    let texto = format!(
        "O PR #{numero} \"{}\" espera o seu sim. Motivos: {}.",
        titulo_limpo(&pedido.titulo),
        pedido.motivos.join("; ")
    );
    if crate::canais_api::avisar_pr(&texto, numero, &pedido.sha).await == 0 {
        // Nada foi mandado: o minuto de espera não conta.
        ULTIMOS_PEDIDOS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&numero);
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"error": "o Telegram não está configurado para a fila"})),
        );
    }
    (
        StatusCode::OK,
        Json(json!({"texto": "Pedido mandado ao Telegram."})),
    )
}

async fn rota_nao(
    _quem: IdentidadeAdmin,
    State(st): State<Option<Arc<PrsGateway>>>,
    AxumPath(numero): AxumPath<u64>,
) -> Resposta {
    let Some(g) = st else { return desligada() };
    (
        StatusCode::OK,
        Json(json!({"texto": tirar_sim(&g, numero).await})),
    )
}

/// Rotas da fila (`None` = desligada: respondem 503).
pub fn router(st: Option<Arc<PrsGateway>>) -> Router {
    Router::new()
        .route("/prs/estado", get(rota_estado))
        .route("/prs/metricas", get(rota_metricas))
        .route("/prs/rodar", post(rota_rodar))
        .route("/prs/:numero/nao", post(rota_nao))
        .route("/prs/:numero/pedir", post(rota_pedir))
        .route("/prs/:numero/sim-janela", post(rota_sim_janela))
        .with_state(st)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identidade::Identidade;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    fn app(st: Option<Arc<PrsGateway>>) -> Router {
        router(st).layer(axum::Extension(Identidade::local()))
    }

    fn ligada(d: &tempfile::TempDir) -> Option<Arc<PrsGateway>> {
        Some(Arc::new(PrsGateway {
            pasta: d.path().to_path_buf(),
        }))
    }

    #[tokio::test]
    async fn desligada_responde_503() {
        // Só olhar o estado com a fila desligada não é erro (o cockpit chama em toda instalação).
        let r = app(None)
            .oneshot(Request::get("/prs/estado").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::OK);
        let r = app(None)
            .oneshot(Request::post("/prs/rodar").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn estado_e_nao() {
        let d = tempfile::tempdir().unwrap();
        let mut e = Estado::default();
        e.dar_sim(7, "abc1234", "cli", "2026-12-03T00:00:00Z");
        e.gravar(&d.path().join("estado.json")).unwrap();
        let r = app(ligada(&d))
            .oneshot(Request::get("/prs/estado").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::OK);
        let r = app(ligada(&d))
            .oneshot(Request::post("/prs/7/nao").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::OK);
        assert!(Estado::ler(&d.path().join("estado.json"))
            .unwrap()
            .sims
            .is_empty());
    }

    #[tokio::test]
    async fn metricas_da_fila() {
        let d = tempfile::tempdir().unwrap();
        let mut e = Estado::default();
        let mut m = zylos_prs::auditavel::Medida::nova(
            zylos_prs::auditavel::Risco::Alto,
            "2026-12-01T00:00:00Z",
        );
        m.observar(false, "a", true, "2026-12-01T01:00:00Z");
        e.medidas.insert(9, m);
        e.gravar(&d.path().join("estado.json")).unwrap();
        let r = app(ligada(&d))
            .oneshot(Request::get("/prs/metricas").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::OK);
        let v: Value =
            serde_json::from_slice(&axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap())
                .unwrap();
        assert_eq!(v["todos"]["prs"], 1);
        assert_eq!(v["por_risco"]["alto"]["horas_ate_comentario"], 1.0);
        assert!(v["avisos"][0]
            .as_str()
            .unwrap()
            .starts_with("#9: risco alto"));
    }

    #[tokio::test]
    async fn sem_identidade_nao_entra() {
        let d = tempfile::tempdir().unwrap();
        let r = router(ligada(&d))
            .oneshot(Request::get("/prs/estado").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn nao_tem_rota_de_sim() {
        let d = tempfile::tempdir().unwrap();
        let r = app(ligada(&d))
            .oneshot(
                Request::post("/prs/7/sim")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"sha":"abcdef1"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn sim_janela_sem_segredo_da_403() {
        // Os testes nunca chamam ler_segredo_janela: o segredo fica ausente.
        assert!(segredo_janela().is_none());
        let d = tempfile::tempdir().unwrap();
        let r = app(ligada(&d))
            .oneshot(
                Request::post("/prs/7/sim-janela")
                    .header("content-type", "application/json")
                    .header("x-zylos-janela", "x".repeat(40))
                    .body(Body::from(format!(r#"{{"sha":"{}"}}"#, "a".repeat(40))))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::FORBIDDEN);
    }

    #[test]
    fn um_pedido_por_minuto() {
        let agora = Instant::now();
        assert!(pode_pedir(None, agora));
        assert!(!pode_pedir(Some(agora), agora));
        assert!(!pode_pedir(Some(agora), agora + Duration::from_secs(59)));
        assert!(pode_pedir(Some(agora), agora + Duration::from_secs(60)));
        // Relógio "para trás" (instante futuro) não libera.
        assert!(!pode_pedir(Some(agora + Duration::from_secs(5)), agora));
    }

    #[test]
    fn titulo_para_o_telegram() {
        assert_eq!(titulo_limpo("a\nb\u{1b}[31m"), "ab[31m");
        assert_eq!(titulo_limpo(&"x".repeat(130)).chars().count(), 121);
        assert_eq!(titulo_limpo("  ok "), "ok");
    }

    #[tokio::test]
    async fn pedir_sem_pedido_da_404() {
        let d = tempfile::tempdir().unwrap();
        Estado::default()
            .gravar(&d.path().join("estado.json"))
            .unwrap();
        let r = app(ligada(&d))
            .oneshot(Request::post("/prs/7/pedir").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn botao_sem_commit_nao_da_sim() {
        assert!(sim_por_botao(3, "xyz", "telegram")
            .await
            .contains("sem o commit"));
    }
}
