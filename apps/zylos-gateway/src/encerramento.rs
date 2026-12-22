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
use std::sync::OnceLock;

use axum::{http::StatusCode, response::IntoResponse, routing::post, Json, Router};
use tokio_util::sync::CancellationToken;

static SINAL: OnceLock<CancellationToken> = OnceLock::new();

/// O sinal de encerramento do processo.
pub fn sinal() -> CancellationToken {
    SINAL.get_or_init(CancellationToken::new).clone()
}

/// `PRAGMA wal_checkpoint(TRUNCATE)` em cada `.db` direto na pasta. Devolve quantos deram certo.
pub fn checkpoint_dos_bancos(pasta: &Path) -> usize {
    let Ok(ls) = std::fs::read_dir(pasta) else {
        return 0;
    };
    let mut ok = 0;
    for e in ls.flatten() {
        let p = e.path();
        if p.extension().is_none_or(|x| x != "db") || !p.is_file() {
            continue;
        }
        let feito = rusqlite::Connection::open(&p).and_then(|c| {
            c.busy_timeout(std::time::Duration::from_secs(2))?;
            c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
        });
        match feito {
            Ok(()) => ok += 1,
            Err(e) => tracing::warn!(banco = %p.display(), erro = %e, "checkpoint falhou"),
        }
    }
    ok
}

/// Checkpoint da pasta de dados do ambiente (no encerramento).
pub fn checkpoint_da_pasta_de_dados() {
    let pasta = zylos_pensar::casa_zylos(&crate::bots_api::ambiente);
    let n = checkpoint_dos_bancos(&pasta);
    tracing::info!(bancos = n, pasta = %pasta.display(), "checkpoint dos bancos feito");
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
        crate::backup::fazer_e_marcar(&pasta, &destino).map(|m| (destino, m))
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
        assert_eq!(checkpoint_dos_bancos(d.path()), 1);
        assert_eq!(std::fs::metadata(&wal).map(|m| m.len()).unwrap_or(0), 0);
        drop(c);
        let n: i64 = rusqlite::Connection::open(&p)
            .unwrap()
            .query_row("SELECT count(*) FROM t", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 3);
    }
}
