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
use std::time::{Duration, Instant};
use zylos_sentinel::honesto::{self, sem_dados, Componente, EstadoComponente};
use zylos_sentinel::{HealthCheck, Severity};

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
/// Erro de leitura da pasta vira um componente `bancos` falhou (não lista vazia silenciosa).
pub fn bancos_da_pasta(pasta: &Path) -> (BTreeMap<String, String>, Option<Componente>) {
    let mut v = BTreeMap::new();
    let Ok(ls) = std::fs::read_dir(pasta) else {
        return (
            v,
            Some(Componente::com_detalhe(
                "bancos",
                EstadoComponente::Falhou,
                "não foi possível ler a pasta de dados",
            )),
        );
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
        .unwrap_or_else(|e| format!("erro: {}", sem_dados(&e.to_string())));
        v.insert(nome, estado);
    }
    (v, None)
}

#[derive(Clone)]
struct Estado {
    aprovacoes: Arc<zylos_approval::ApprovalStore>,
}

/// Idade máxima do marcador do backup antes de virar alerta.
pub const BACKUP_IDADE_MAXIMA_DIAS: i64 = 8;

/// 63.18: nome da verificação dos recibos de saída.
pub const RECIBOS_SAIDA: &str = "recibos_saida";
/// 63.18: nome da verificação da sentinela.
pub const SENTINELA: &str = "sentinela";
/// 63.18: nome da verificação da fila de PRs.
pub const FILA_PRS: &str = "fila_prs";
/// 63.18: nome da verificação da limpeza de memória.
pub const LIMPEZA_MEMORIA: &str = "limpeza_memoria";

/// 63.18: grava o marcador de uma verificação na pasta de marcadores da casa.
pub fn anotar_verificacao(nome: &str, estado: zylos_sentinel::marcador::Estado) {
    let casa = zylos_pensar::casa_zylos(&|n| std::env::var(n).ok());
    if let Err(e) =
        zylos_sentinel::marcador::gravar(&crate::backup::pasta_marcadores(&casa), nome, estado)
    {
        tracing::warn!(nome, erro = %e, "não foi possível gravar o marcador da verificação");
    }
}

/// 63.18: situação de cada verificação ligada que grava marcador.
pub fn verificacoes(
    pasta: &Path,
    agora: chrono::DateTime<chrono::Utc>,
) -> BTreeMap<String, HealthCheck> {
    let marcadores = crate::backup::pasta_marcadores(pasta);
    let mut saida = BTreeMap::new();
    let checar = |nome: &str, idade_maxima: Duration| {
        zylos_sentinel::marcador::checar(&marcadores, nome, idade_maxima, agora)
    };
    saida.insert(
        crate::backup::VERIFICACAO_BACKUP.to_string(),
        checar(
            crate::backup::VERIFICACAO_BACKUP,
            Duration::from_secs(BACKUP_IDADE_MAXIMA_DIAS as u64 * 86_400),
        ),
    );
    saida.insert(
        RECIBOS_SAIDA.to_string(),
        checar(RECIBOS_SAIDA, Duration::from_secs(15 * 60)),
    );
    saida.insert(
        SENTINELA.to_string(),
        checar(SENTINELA, Duration::from_secs(15 * 60)),
    );
    if crate::limpeza_memoria::ligada() {
        saida.insert(
            LIMPEZA_MEMORIA.to_string(),
            checar(LIMPEZA_MEMORIA, Duration::from_secs(3 * 86_400)),
        );
    }
    if let Some(intervalo) = crate::prs_api::intervalo_automatico() {
        saida.insert(
            FILA_PRS.to_string(),
            checar(FILA_PRS, intervalo * 3 + Duration::from_secs(2 * 3_600)),
        );
    }
    if crate::esquecidos::ha_pendente(pasta) {
        saida.insert(
            "esquecer_de_novo".into(),
            HealthCheck::new(
                "marcador_verificacao",
                "esquecer_de_novo",
                Severity::Critical,
                "nome_esquecido_voltou",
                Some(
                    "uma cópia antiga foi restaurada e os nomes esquecidos ainda não saíram".into(),
                ),
                0,
            ),
        );
    }
    saida
}

fn estado_da_verificacao(severidade: Severity) -> EstadoComponente {
    match severidade {
        Severity::Healthy => EstadoComponente::Ok,
        Severity::Warning => EstadoComponente::Degradado,
        Severity::Critical => EstadoComponente::Falhou,
    }
}

/// Ok com ao menos um executor disponível; todos fora é degradado; sem dado, desconhecido.
fn estado_executores(diagnostico: &Value) -> EstadoComponente {
    let disponiveis: Vec<bool> = diagnostico["executores"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| e["disponivel"].as_bool())
        .collect();
    if disponiveis.is_empty() {
        EstadoComponente::Desconhecido
    } else if disponiveis.contains(&true) {
        EstadoComponente::Ok
    } else {
        EstadoComponente::Degradado
    }
}

/// Há quanto tempo este gateway está no ar.
pub fn no_ar_ha() -> Duration {
    INICIO.get().map_or(Duration::ZERO, Instant::elapsed)
}

/// A trava fica na rota (`so_admin_da_instalacao`); a identidade aqui só confirma que há login.
async fn detalhada(_quem: crate::identidade::Identidade, State(st): State<Estado>) -> Json<Value> {
    Json(retrato(&st.aprovacoes).await)
}

/// O corpo de `GET /health/detalhada`.
pub async fn retrato(aprovacoes: &zylos_approval::ApprovalStore) -> Value {
    let amb = |n: &str| std::env::var(n).ok();
    let pasta = zylos_pensar::casa_zylos(&amb);
    let p = pasta.clone();
    let (bancos, bancos_erro) = tokio::task::spawn_blocking(move || bancos_da_pasta(&p))
        .await
        .unwrap_or_else(|_| {
            let sem_dado = Componente::novo("bancos", EstadoComponente::Desconhecido);
            (BTreeMap::new(), Some(sem_dado))
        });
    let op = zylos_ferramentas::codigo::OpcoesCodigo::do_ambiente(&amb);
    let executores = zylos_ferramentas::codigo::diagnostico(&op).await;
    let cfg = zylos_pensar::Config::de(&amb);
    let provedores = tokio::task::spawn_blocking(move || {
        zylos_pensar::provedores_com_chave(&cfg, &|n| std::env::var(n).ok())
    })
    .await
    .unwrap_or_default();
    let pendentes = aprovacoes.list_pending().await.map(|v| v.len()).ok();
    // 63.18: só conta como verificado o que deixou marcador recente dizendo que verificou.
    let p = pasta.clone();
    let verificacoes = tokio::task::spawn_blocking(move || verificacoes(&p, chrono::Utc::now()))
        .await
        .unwrap_or_default();
    let mut componentes: Vec<Componente> = Vec::new();
    if let Some(c) = bancos_erro {
        componentes.push(c);
    }
    for (nome, estado) in &bancos {
        let est = if estado == "ok" {
            EstadoComponente::Ok
        } else {
            EstadoComponente::Falhou
        };
        componentes.push(Componente::com_detalhe(
            format!("banco:{nome}"),
            est,
            estado.clone(),
        ));
    }
    // aprovacoes: falhou se a lista não pôde ser lida.
    componentes.push(match pendentes {
        Some(_) => Componente::novo("aprovacoes", EstadoComponente::Ok),
        None => Componente::com_detalhe(
            "aprovacoes",
            EstadoComponente::Falhou,
            "não foi possível ler as aprovações pendentes",
        ),
    });
    // vigia: degradado se houve travamento; sem vigia no ar, desconhecido.
    let vigia = vigia_json();
    componentes.push(Componente::novo(
        "vigia",
        match vigia.get("travamentos").and_then(Value::as_u64) {
            Some(0) => EstadoComponente::Ok,
            Some(_) => EstadoComponente::Degradado,
            None => EstadoComponente::Desconhecido,
        },
    ));
    // cérebro (F39.20): o módulo que caiu fica degradado; os outros seguem.
    let quedas = zylos_agente::degradacao::quedas();
    if quedas.is_empty() {
        componentes.push(Componente::novo("cerebro", EstadoComponente::Ok));
    }
    for q in quedas {
        componentes.push(Componente::com_detalhe(
            format!("cerebro:{}", q.modulo),
            EstadoComponente::Degradado,
            q.motivo,
        ));
    }
    // 63.18: uma componente por verificação, conforme verificacoes.
    for (nome, v) in &verificacoes {
        componentes.push(Componente::novo(nome, estado_da_verificacao(v.severity)));
    }
    componentes.push(Componente::novo(
        "executores",
        estado_executores(&executores),
    ));
    let geral = honesto::geral(&componentes);
    json!({
        "versao": env!("CARGO_PKG_VERSION"),
        "uptime_s": INICIO.get().map(|i| i.elapsed().as_secs()),
        "pasta_dados": pasta,
        "bancos": bancos,
        "executores": executores,
        "provedores_configurados": provedores,
        "pendentes_aprovacao": pendentes,
        "vigia": vigia,
        "verificacoes": verificacoes,
        "geral": geral,
        "componentes": componentes,
    })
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
        let (b, erro) = bancos_da_pasta(d.path());
        assert_eq!(b.len(), 2, "{b:?}");
        assert_eq!(b["bom.db"], "ok");
        assert!(b["quebrado.db"].starts_with("erro"), "{b:?}");
        assert!(erro.is_none());
    }

    #[test]
    fn pasta_inexistente_vira_componente_bancos_falhou() {
        let d = tempfile::tempdir().unwrap();
        let (b, erro) = bancos_da_pasta(&d.path().join("nao-existe"));
        assert!(b.is_empty());
        let c = erro.expect("pasta ilegível deve virar componente");
        assert_eq!(c.nome, "bancos");
        assert_eq!(c.estado, EstadoComponente::Falhou);
    }

    #[test]
    fn executores_so_ficam_ok_com_um_disponivel() {
        let com = |v: Value| estado_executores(&json!({ "executores": v }));
        let item = |d: bool| json!({"nome": "x", "disponivel": d});
        assert_eq!(com(json!([item(false), item(true)])), EstadoComponente::Ok);
        assert_eq!(com(json!([item(false)])), EstadoComponente::Degradado);
        assert_eq!(com(json!([])), EstadoComponente::Desconhecido);
        assert_eq!(
            estado_executores(&Value::Null),
            EstadoComponente::Desconhecido
        );
    }

    #[test]
    fn verificacao_que_parou_vira_alerta() {
        let d = tempfile::tempdir().unwrap();
        zylos_sentinel::marcador::gravar(
            &crate::backup::pasta_marcadores(d.path()),
            RECIBOS_SAIDA,
            zylos_sentinel::marcador::Estado::Verificou { ok: true },
        )
        .unwrap();
        let agora = chrono::Utc::now();
        let v = verificacoes(d.path(), agora);
        assert_eq!(v["recibos_saida"].severity, Severity::Healthy);
        assert_eq!(v["sentinela"].reason, "marcador_ausente");
        let v = verificacoes(d.path(), agora + chrono::Duration::minutes(16));
        assert_eq!(v["recibos_saida"].reason, "verificacao_parou");
        assert_eq!(
            estado_da_verificacao(v["recibos_saida"].severity),
            EstadoComponente::Falhou
        );
    }
}
