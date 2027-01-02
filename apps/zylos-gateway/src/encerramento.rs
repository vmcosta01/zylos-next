//! F18.7: encerramento limpo.
//!
//! Ctrl+C, SIGTERM ou `POST /api/v1/sistema/encerrar` disparam o mesmo [`sinal`]: o gateway
//! para de aceitar conexões, espera as que estão abertas até o prazo e, antes de sair, faz
//! `PRAGMA wal_checkpoint(TRUNCATE)` em cada banco da pasta de dados (o `-wal` volta para o
//! arquivo principal, e um backup ou cópia da pasta fica completo). As execuções já ficam
//! gravadas passo a passo no `execucoes.db` e são retomadas na próxima subida.
//!
//! A rota é só para quem administra a instalação; com o gateway do app desktop
//! (`ZYLOS_TOKEN_PROCESSO`), só o próprio app chega nela.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use zylos_sentinel::honesto::{sem_dados, Limpeza};

use axum::{http::StatusCode, response::IntoResponse, routing::post, Json, Router};
use tokio_util::sync::CancellationToken;

static SINAL: OnceLock<CancellationToken> = OnceLock::new();

/// O sinal de encerramento do processo.
pub fn sinal() -> CancellationToken {
    SINAL.get_or_init(CancellationToken::new).clone()
}

static REINICIAR: AtomicBool = AtomicBool::new(false);

/// Há quem suba outro gateway se este sair (serviço ou aplicativo)? Sem isso, reiniciar
/// tiraria o zylos do ar.
pub fn pode_reiniciar() -> Result<(), String> {
    if crate::bots_api::ambiente(zylos_contrato::gateway::env::SUPERVISIONADO).as_deref()
        != Some("1")
    {
        return Err(
            "este zylos foi aberto à mão, e nada o abriria de novo: feche e abra você mesmo".into(),
        );
    }
    Ok(())
}

/// F100.4: encerra com calma e pede a quem supervisiona outro gateway.
pub fn reiniciar() -> Result<(), String> {
    pode_reiniciar()?;
    REINICIAR.store(true, Ordering::SeqCst);
    sinal().cancel();
    Ok(())
}

/// O código de saída do processo: o de reinício, se foi pedido; senão, o dado.
pub fn codigo_de_saida(senao: i32) -> i32 {
    if REINICIAR.load(Ordering::SeqCst) {
        zylos_contrato::gateway::saida::REINICIO
    } else {
        senao
    }
}

/// Caminhos de saúde seguem respondendo durante o encerramento nas conexões que já estavam
/// abertas (o supervisor e o desktop reaproveitam a conexão); conexão nova é recusada desde
/// o sinal, porque o gateway para de aceitar (conferido no PC em 2026-12-22).
fn e_de_saude(caminho: &str) -> bool {
    matches!(
        caminho,
        "/health"
            | "/api/v1/health"
            | "/api/v1/cockpit/health"
            | "/gateway/health"
            | "/gateway/ready"
            | "/gateway/live"
    ) || caminho.starts_with("/health/")
        || caminho.starts_with("/api/v1/health/")
}

/// F39.50: com o encerramento em andamento, trabalho novo numa conexão já aberta recebe 503
/// (e `Retry-After`); só as rotas de saúde passam. Estado: o [`sinal`] do processo (nos testes, um próprio).
pub async fn recusar_durante_encerramento(
    axum::extract::State(sinal): axum::extract::State<CancellationToken>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    if sinal.is_cancelled() && !e_de_saude(req.uri().path()) {
        let corpo = Json(serde_json::json!({
            "erro": "encerrando",
            "detalhe": "o gateway está parando; tente de novo depois",
        }));
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            [(axum::http::header::RETRY_AFTER, "5")],
            corpo,
        )
            .into_response();
    }
    next.run(req).await
}

/// `PRAGMA wal_checkpoint(TRUNCATE)` em cada `.db` direto na pasta. Devolve a limpeza
/// agregada: banco que falhou aparece pelo nome do arquivo, sem caminho.
pub fn checkpoint_dos_bancos(pasta: &Path) -> Limpeza {
    let Ok(ls) = std::fs::read_dir(pasta) else {
        return Limpeza::Incerta(vec!["não foi possível ler a pasta de dados".to_string()]);
    };
    let mut partes: Vec<Limpeza> = Vec::new();
    for e in ls {
        let Ok(e) = e else {
            partes.push(Limpeza::Incerta(vec![
                "não foi possível ler um item da pasta de dados".to_string(),
            ]));
            continue;
        };
        let p = e.path();
        if p.extension().is_none_or(|x| x != "db") || !p.is_file() {
            continue;
        }
        let nome = e.file_name().to_string_lossy().into_owned();
        let feito = rusqlite::Connection::open(&p).and_then(|c| {
            c.busy_timeout(std::time::Duration::from_secs(2))?;
            c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
        });
        match feito {
            Ok(()) => partes.push(Limpeza::Completa),
            Err(e) => {
                tracing::warn!(banco = %nome, erro = %e, "checkpoint falhou");
                partes.push(Limpeza::Falhou(vec![format!(
                    "{nome}: {}",
                    sem_dados(&e.to_string())
                )]));
            }
        }
    }
    Limpeza::combinar(&partes)
}

/// Checkpoint da pasta de dados do ambiente (no encerramento).
pub fn checkpoint_da_pasta_de_dados() {
    let pasta = zylos_pensar::casa_zylos(&crate::bots_api::ambiente);
    let limpeza = checkpoint_dos_bancos(&pasta);
    tracing::info!(limpeza = ?limpeza, pasta = %pasta.display(), "checkpoint dos bancos feito");
}

async fn encerrar(_quem: crate::identidade::Identidade) -> impl IntoResponse {
    tracing::info!("encerramento pedido pela rota /sistema/encerrar");
    sinal().cancel();
    (
        StatusCode::ACCEPTED,
        Json(serde_json::json!({"encerrando": true})),
    )
}

/// F18.4: `POST /sistema/backup` grava `<dados>/backups/zylos-<data>.zip` e devolve o manifesto.
async fn backup(_quem: crate::identidade::Identidade) -> impl IntoResponse {
    let pasta = zylos_pensar::casa_zylos(&crate::bots_api::ambiente);
    let feito = tokio::task::spawn_blocking(move || {
        let destino = crate::backup::destino_padrao(&pasta);
        let lugares = crate::backup_lugares::Lugares::do_ambiente(&pasta);
        crate::backup::fazer_e_marcar(&pasta, &lugares, &destino)
    })
    .await;
    match feito {
        Ok(Ok((destino, m))) => (
            StatusCode::CREATED,
            Json(serde_json::json!({"arquivo": destino, "manifesto": m})),
        ),
        Ok(Err(e)) => {
            tracing::warn!(erro = %e, "backup falhou");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"erro": e})),
            )
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"erro": e.to_string()})),
        ),
    }
}

/// `POST /sistema/encerrar` e `POST /sistema/backup` (aninhar em `/api/v1`).
pub fn rotas() -> Router {
    Router::new()
        .route(zylos_contrato::gateway::rotas::ENCERRAR, post(encerrar))
        .route(zylos_contrato::gateway::rotas::BACKUP, post(backup))
        .merge(crate::backup_chave::rotas())
        .route_layer(axum::middleware::from_fn(
            crate::identidade::so_admin_da_instalacao,
        ))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn checkpoint_esvazia_o_wal() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("x.db");
        let c = rusqlite::Connection::open(&p).unwrap();
        c.query_row("PRAGMA journal_mode=WAL", [], |_| Ok(()))
            .unwrap();
        c.execute_batch("CREATE TABLE t(x); INSERT INTO t VALUES (1), (2), (3);")
            .unwrap();
        let wal = d.path().join("x.db-wal");
        assert!(std::fs::metadata(&wal).unwrap().len() > 0, "WAL com dados");
        assert_eq!(checkpoint_dos_bancos(d.path()), Limpeza::Completa);
        assert_eq!(std::fs::metadata(&wal).map(|m| m.len()).unwrap_or(0), 0);
        drop(c);
        let n: i64 = rusqlite::Connection::open(&p)
            .unwrap()
            .query_row("SELECT count(*) FROM t", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 3);
    }

    #[tokio::test]
    async fn durante_o_encerramento_so_a_saude_passa() {
        use tower::ServiceExt;
        let sinal = CancellationToken::new();
        let app = Router::new()
            .route("/api/v1/x", axum::routing::get(|| async { "ok" }))
            .route("/gateway/health", axum::routing::get(|| async { "ok" }))
            .layer(axum::middleware::from_fn_with_state(
                sinal.clone(),
                recusar_durante_encerramento,
            ));
        let pedir = |uri: &str| {
            let app = app.clone();
            let req = axum::http::Request::builder()
                .uri(uri)
                .body(axum::body::Body::empty())
                .unwrap();
            async move { app.oneshot(req).await.unwrap() }
        };
        assert_eq!(pedir("/api/v1/x").await.status(), StatusCode::OK);
        sinal.cancel();
        let r = pedir("/api/v1/x").await;
        assert_eq!(r.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(r.headers()["retry-after"], "5");
        assert_eq!(pedir("/gateway/health").await.status(), StatusCode::OK);
        assert!(e_de_saude("/api/v1/health/detalhada") && e_de_saude("/gateway/live"));
        assert!(!e_de_saude("/api/v1/x/health") && !e_de_saude("/api/v1/healthy"));
    }

    #[test]
    fn checkpoint_com_banco_quebrado_e_falhou_com_nome() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("quebrado.db"), b"lixo").unwrap();
        let l = checkpoint_dos_bancos(d.path());
        match l {
            Limpeza::Falhou(m) => {
                assert!(m[0].contains("quebrado.db"), "{m:?}");
                assert!(
                    !m[0].contains(&d.path().to_string_lossy().to_string()),
                    "{m:?}"
                );
            }
            _ => panic!("esperava Falhou, veio {l:?}"),
        }
    }

    #[test]
    fn checkpoint_pasta_inexistente_e_incerta() {
        let d = tempfile::tempdir().unwrap();
        let l = checkpoint_dos_bancos(&d.path().join("nao-existe"));
        assert!(matches!(l, Limpeza::Incerta(_)));
    }
}
