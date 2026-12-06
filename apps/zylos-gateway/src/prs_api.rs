//! F37.1: a fila de PRs do zylos dentro do gateway.
//!
//! - Rodada automática a cada `ZYLOS_PRS_INTERVALO_MIN` minutos (mínimo 5; sem a variável,
//!   não roda sozinha). Só liga se existe `<dados>/prs/config.json`.
//! - Avisos e pedidos de sim vão para o Telegram, com os botões "Pode entrar" e "Agora não"
//!   (só nos chats listados em `ZYLOS_TELEGRAM_CHATS`, nunca com `*`).
//! - Rotas: `GET /prs/estado`, `POST /prs/rodar` (`{"simular": true}` só mostra) e
//!   `POST /prs/:numero/nao`. Dar o sim por HTTP fica de fora de propósito: qualquer agente
//!   com acesso ao gateway poderia aprovar o próprio PR. O sim vem da CLI ou do botão do
//!   Telegram, que só o Victor vê. As rotas pedem quem administra a instalação.

use crate::identidade::IdentidadeAdmin;
use axum::extract::{Path as AxumPath, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use zylos_prs::arquivo;
use zylos_prs::ciclo::{Ambiente, Avisos, InvestigadorBasico};
use zylos_prs::forja::Forja;
use zylos_prs::{Aviso, Estado, Relatorio};

/// Uma só trava no processo inteiro para tudo que lê e grava `estado.json` (rodada, botões,
/// rotas): duas instâncias de [`PrsGateway`] não podem gravar uma por cima da outra.
static TRAVA: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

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

/// Rodada em segundo plano a cada `ZYLOS_PRS_INTERVALO_MIN` minutos (mínimo 5).
pub fn ligar_laco(g: Arc<PrsGateway>) {
    let Ok(valor) = std::env::var("ZYLOS_PRS_INTERVALO_MIN") else {
        return;
    };
    let Some(minutos) = valor.trim().parse::<u64>().ok().filter(|m| *m >= 5) else {
        tracing::warn!(valor = %valor, "fila de PRs: ZYLOS_PRS_INTERVALO_MIN precisa ser 5 ou mais; rodada automática desligada");
        return;
    };
    let Ok(h) = tokio::runtime::Handle::try_current() else {
        tracing::warn!("fila de PRs: sem runtime do tokio; rodada automática desligada");
        return;
    };
    tracing::info!(minutos, "fila de PRs: rodada automática ligada");
    h.spawn(async move {
        let mut t = tokio::time::interval(Duration::from_secs(minutos * 60));
        t.tick().await;
        loop {
            t.tick().await;
            let Ok(_trava) = TRAVA.try_lock() else {
                tracing::info!("fila de PRs: rodada automática pulada, outra está em curso");
                continue;
            };
            if let Err(e) = rodada(&g, false).await {
                let e = zylos_prs::seguranca::mascarar(&e, &[]);
                tracing::warn!(erro = %e, "fila de PRs: rodada falhou");
                crate::canais_api::avisar(&format!("A fila de PRs não rodou: {e}")).await;
            }
        }
    });
}

/// Uma rodada completa. Quem chama segura a trava.
async fn rodada(g: &PrsGateway, simular: bool) -> Result<Relatorio, String> {
    let mut cfg = arquivo::ler(&g.pasta)?;
    cfg.fila.simular |= simular;
    let token = arquivo::token(&|k| std::env::var(k).ok())
        .ok_or("defina ZYLOS_GITHUB_TOKEN com um token do GitHub")?;
    let (forja, mut repo) = arquivo::montar(&cfg, &g.pasta, &token)?;
    let caminho = g.estado_arq();
    let mut estado = Estado::ler(&caminho).map_err(|e| format!("estado.json: {e}"))?;
    let (revisor, falha_revisor) =
        zylos_prs::revisor::montar(cfg.fila.revisor.clone(), &|k| std::env::var(k).ok());
    let h = tokio::runtime::Handle::current();
    // O teste do lote é síncrono e longo: fora das threads do tokio.
    tokio::task::spawn_blocking(move || {
        let agora = chrono::Utc::now().to_rfc3339();
        let mut r = h.block_on(zylos_prs::rodar(
            Ambiente {
                forja: &forja,
                repo: &mut repo,
                avisos: &AvisosTelegram,
                investigador: &InvestigadorBasico,
                revisor: revisor.as_ref(),
                revisao: None,
            },
            &mut estado,
            &cfg.fila,
            &agora,
        ));
        r.erros.extend(falha_revisor);
        if !cfg.fila.simular {
            estado
                .gravar(&caminho)
                .map_err(|e| format!("não gravei o estado: {e}"))?;
        }
        Ok(r)
    })
    .await
    .map_err(|e| format!("a rodada caiu: {e}"))?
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
    let Some(token) = arquivo::token(&|k| std::env::var(k).ok()) else {
        return "Falta o token do GitHub (ZYLOS_GITHUB_TOKEN).".into();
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
    let Some(g) = st else { return desligada() };
    match Estado::ler(&g.estado_arq()) {
        Ok(e) => (StatusCode::OK, Json(json!(e))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": format!("estado.json: {e}")})),
        ),
    }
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
        .route("/prs/rodar", post(rota_rodar))
        .route("/prs/:numero/nao", post(rota_nao))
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
        let r = app(None)
            .oneshot(Request::get("/prs/estado").body(Body::empty()).unwrap())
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
    async fn botao_sem_commit_nao_da_sim() {
        assert!(sim_por_botao(3, "xyz", "telegram")
            .await
            .contains("sem o commit"));
    }
}
