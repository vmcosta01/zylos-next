//! F18.8: saúde detalhada, para a bandeja do desktop e o supervisor do daemon.
//!
//! `GET /api/v1/health` continua público e curto (só diz que o gateway responde). O detalhe
//! (`GET /api/v1/health/detalhada`) conta o que existe na instalação, então só quem a
//! administra lê: `{versao, uptime_s, pasta_dados, bancos: {nome: "ok" | "erro: ..."},
//! executores, provedores_configurados, pendentes_aprovacao, vigia}`. Provedores saem só pelo nome.
//! `vigia` (F62.4) diz se o laço do gateway travou: `{voltas, travamentos, sem_folego,
//! pior_atraso_ms, dormido_s}`; `sem_folego` são os atrasos do computador inteiro, não do gateway.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use axum::{extract::State, routing::get, Json, Router};
use serde_json::{json, Value};

static INICIO: OnceLock<Instant> = OnceLock::new();
static VIGIA: OnceLock<zylos_relogio::vigia::VigiaAtivo> = OnceLock::new();

/// F62.4: começa a vigiar o laço do gateway (a primeira chamada vale). Precisa do runtime.
pub fn iniciar_vigia() {
    VIGIA.get_or_init(|| {
        zylos_relogio::vigia::iniciar(
            "gateway",
            Arc::new(zylos_relogio::RelogioSistema),
            zylos_relogio::vigia::Config::default(),
        )
    });
}

/// O relatório do vigia em JSON: travamentos, pior atraso e quanto o PC dormiu.
pub fn vigia_json() -> Value {
    VIGIA.get().map_or(Value::Null, |v| {
        let r = v.relatorio();
        json!({
            "voltas": r.voltas,
            "travamentos": r.travamentos,
            "sem_folego": r.sem_folego,
            "pior_atraso_ms": r.pior.map(|t| t.atraso.as_millis() as u64),
            "dormido_s": r.dormido.as_secs(),
        })
    })
}

/// Marca a subida do gateway (a primeira chamada vale).
pub fn marcar_inicio() {
    INICIO.get_or_init(Instant::now);
}

/// Cada `.db` direto na pasta de dados: abre só para leitura e lê o esquema.
pub fn bancos_da_pasta(pasta: &Path) -> BTreeMap<String, String> {
    let mut v = BTreeMap::new();
    let Ok(ls) = std::fs::read_dir(pasta) else {
        return v;
    };
    for e in ls.flatten() {
        let p = e.path();
        if p.extension().is_none_or(|x| x != "db") || !p.is_file() {
            continue;
        }
        let nome = e.file_name().to_string_lossy().into_owned();
        let estado = rusqlite::Connection::open_with_flags(
            &p,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .and_then(|c| {
            c.query_row("SELECT count(*) FROM sqlite_master", [], |r| {
                r.get::<_, i64>(0)
            })
        })
        .map(|_| "ok".to_string())
        .unwrap_or_else(|e| format!("erro: {e}"));
        v.insert(nome, estado);
    }
    v
}

#[derive(Clone)]
struct Estado {
    aprovacoes: Arc<zylos_approval::ApprovalStore>,
}

/// Idade máxima do marcador do backup antes de virar alerta.
pub const BACKUP_IDADE_MAXIMA_DIAS: i64 = 8;

/// 63.18: situação de cada verificação que grava marcador.
pub fn verificacoes(pasta: &Path, agora: chrono::DateTime<chrono::Utc>) -> Value {
    let c = zylos_sentinel::marcador::checar(
        &crate::backup::pasta_marcadores(pasta),
        crate::backup::VERIFICACAO_BACKUP,
        std::time::Duration::from_secs(BACKUP_IDADE_MAXIMA_DIAS as u64 * 86_400),
        agora,
    );
    json!({ crate::backup::VERIFICACAO_BACKUP: c })
}

/// A trava fica na rota (`so_admin_da_instalacao`); a identidade aqui só confirma que há login.
async fn detalhada(_quem: crate::identidade::Identidade, State(st): State<Estado>) -> Json<Value> {
    let amb = |n: &str| std::env::var(n).ok();
    let pasta = zylos_pensar::casa_zylos(&amb);
    let p = pasta.clone();
    let bancos = tokio::task::spawn_blocking(move || bancos_da_pasta(&p))
        .await
        .unwrap_or_default();
    let op = zylos_ferramentas::codigo::OpcoesCodigo::do_ambiente(&amb);
    let executores = zylos_ferramentas::codigo::diagnostico(&op).await;
    let cfg = zylos_pensar::Config::de(&amb);
    let provedores = tokio::task::spawn_blocking(move || {
        zylos_pensar::provedores_com_chave(&cfg, &|n| std::env::var(n).ok())
    })
    .await
    .unwrap_or_default();
    let pendentes = st.aprovacoes.list_pending().await.map(|v| v.len()).ok();
    // 63.18: só conta como verificado o que deixou marcador recente dizendo que verificou.
    let p = pasta.clone();
    let verificacoes = tokio::task::spawn_blocking(move || verificacoes(&p, chrono::Utc::now()))
        .await
        .unwrap_or_default();
    Json(json!({
        "versao": env!("CARGO_PKG_VERSION"),
        "uptime_s": INICIO.get().map(|i| i.elapsed().as_secs()),
        "pasta_dados": pasta,
        "bancos": bancos,
        "executores": executores,
        "provedores_configurados": provedores,
        "pendentes_aprovacao": pendentes,
        "vigia": vigia_json(),
        "verificacoes": verificacoes,
    }))
}

/// `GET /health/detalhada` (aninhar em `/api/v1`), só para quem administra a instalação.
pub fn rotas(aprovacoes: Arc<zylos_approval::ApprovalStore>) -> Router {
    marcar_inicio();
    Router::new()
        .route("/health/detalhada", get(detalhada))
        .route_layer(axum::middleware::from_fn(
            crate::identidade::so_admin_da_instalacao,
        ))
        .with_state(Estado { aprovacoes })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn banco_bom_e_banco_quebrado() {
        let d = tempfile::tempdir().unwrap();
        rusqlite::Connection::open(d.path().join("bom.db"))
            .unwrap()
            .execute_batch("CREATE TABLE t(x)")
            .unwrap();
        std::fs::write(
            d.path().join("quebrado.db"),
            b"isto nao e sqlite, so lixo qualquer",
        )
        .unwrap();
        std::fs::write(d.path().join("notas.txt"), b"x").unwrap();
        let b = bancos_da_pasta(d.path());
        assert_eq!(b.len(), 2, "{b:?}");
        assert_eq!(b["bom.db"], "ok");
        assert!(b["quebrado.db"].starts_with("erro"), "{b:?}");
    }
}
