//! 72.7: a limpeza diária da memória (o que ficou sem uso e o que está repetido) e as rotas que
//! mostram o que ela apagou e trazem de volta.
#![allow(
    clippy::result_large_err,
    reason = "o Err é a resposta HTTP pronta, como nas outras rotas"
)]

use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use zylos_memory_system::memory_agent::{MemoryAgent, MemoryAgentConfig};
use zylos_memory_system::{
    ContextGraph, Disposition, Lapide, MemoryScope, NodeId, Restauro, WriteGateEvidenceCapsule,
};
use zylos_sentinel::marcador::{checar, Estado};
use zylos_sentinel::Severity;

use crate::caderno_api::{falhou, sem_permissao};
use crate::cerebro_busca::lembranca_do_tenant;
use crate::execucoes_api::problema_simples;
use crate::identidade::Identidade;

const ESPERA_INICIAL: Duration = Duration::from_secs(10 * 60);
const INTERVALO: Duration = Duration::from_secs(60 * 60);
const JANELA: Duration = Duration::from_secs(24 * 60 * 60);

/// A limpeza automática está ligada, salvo `ZYLOS_LIMPEZA_MEMORIA=0`.
pub fn ligada() -> bool {
    std::env::var("ZYLOS_LIMPEZA_MEMORIA")
        .map(|v| v != "0")
        .unwrap_or(true)
}

/// Se ligada, inicia o laço que limpa a memória quando a última limpeza boa
/// tem mais de 24 h. O laço espera 10 min depois de o zylos ligar e então
/// olha a cada hora.
pub fn ligar(grafo: Arc<ContextGraph>) {
    if !ligada() {
        return;
    }
    tokio::spawn(async move {
        // Sem isto, quem ligou o PC depois de dias veria um alerta falso até a primeira limpeza.
        if vencida() {
            crate::saude::anotar_verificacao(
                crate::saude::LIMPEZA_MEMORIA,
                Estado::NaoVerificou {
                    motivo: "a limpeza ainda não rodou desde que o zylos ligou".to_string(),
                },
            );
        }
        tokio::time::sleep(ESPERA_INICIAL).await;
        loop {
            limpar_se_precisar(&grafo).await;
            tokio::time::sleep(INTERVALO).await;
        }
    });
}

/// A última limpeza boa passou de [`JANELA`], ou nunca houve uma?
fn vencida() -> bool {
    let casa = zylos_pensar::casa_zylos(&crate::bots_api::ambiente);
    let pasta = crate::backup::pasta_marcadores(&casa);
    let marcador = checar(
        &pasta,
        crate::saude::LIMPEZA_MEMORIA,
        JANELA,
        chrono::Utc::now(),
    );
    marcador.severity != Severity::Healthy
}

async fn limpar_se_precisar(grafo: &Arc<ContextGraph>) {
    if !vencida() {
        return;
    }
    match MemoryAgent::new(grafo.clone(), MemoryAgentConfig::default())
        .limpar()
        .await
    {
        Ok(limpeza) => {
            tracing::info!(
                esquecidas = limpeza.esquecidas,
                repetidas = limpeza.repetidas,
                "limpeza da memória feita"
            );
            crate::saude::anotar_verificacao(
                crate::saude::LIMPEZA_MEMORIA,
                Estado::Verificou { ok: true },
            );
        }
        Err(e) => {
            tracing::warn!(erro = %e, "limpeza da memória falhou");
            crate::saude::anotar_verificacao(
                crate::saude::LIMPEZA_MEMORIA,
                Estado::NaoVerificou {
                    motivo: e.to_string(),
                },
            );
        }
    }
}

/// Rotas das lápides: listar e restaurar, só do próprio tenant.
pub fn rotas(grafo: Arc<ContextGraph>) -> Router {
    Router::new()
        .route("/cerebro/lapides", get(listar))
        .route("/cerebro/lapides/:id/restaurar", post(restaurar))
        .with_state(grafo)
}

async fn do_tenant(grafo: &ContextGraph, tenant: &str) -> Result<Vec<Lapide>, Response> {
    grafo
        .lapides_dos_donos(MemoryScope::Agent, |dono| lembranca_do_tenant(dono, tenant))
        .await
        .map_err(|e| falhou(&e.to_string()))
}

fn nao_achada() -> Response {
    problema_simples(
        StatusCode::NOT_FOUND,
        "lapide-nao-encontrada",
        "Lembrança não encontrada",
        "não há lembrança apagada com esse id".to_string(),
    )
}

async fn listar(
    State(grafo): State<Arc<ContextGraph>>,
    quem: Identidade,
) -> Result<Json<Value>, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    let lapides = do_tenant(&grafo, &quem.tenant).await?;
    Ok(Json(json!({ "lapides": lapides })))
}

async fn restaurar(
    State(grafo): State<Arc<ContextGraph>>,
    Path(id): Path<String>,
    quem: Identidade,
) -> Result<Json<Value>, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    let id: NodeId = id.parse().map_err(|_| nao_achada())?;
    let lapide = do_tenant(&grafo, &quem.tenant)
        .await?
        .into_iter()
        .find(|l| l.id == id.as_str())
        .ok_or_else(nao_achada)?;
    let capsula = WriteGateEvidenceCapsule::new(
        "restaurar lápide pela tela ou pela API",
        vec!["pedido da pessoa".into()],
        "restaurar",
        Disposition::Approved,
    );
    match grafo
        .restaurar(id, MemoryScope::Agent, &lapide.owner_id, &capsula)
        .await
        .map_err(|e| falhou(&e.to_string()))?
    {
        Restauro::Voltou => Ok(Json(json!({ "voltou": true }))),
        Restauro::NaoHa => Err(nao_achada()),
        Restauro::Barrada(motivo) => Err(problema_simples(
            StatusCode::CONFLICT,
            "restaurar-barrado",
            "Restauração barrada",
            motivo,
        )),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;
    use zylos_memory_system::ContextNode;

    async fn cena() -> (Arc<ContextGraph>, NodeId, NodeId) {
        let g = Arc::new(ContextGraph::in_memory().unwrap());
        let mut ids = vec![];
        for (dono, texto) in [("bot", "segredo local"), ("t:outro/bot", "alheio")] {
            let no = ContextNode::new(json!({ "texto": texto }), MemoryScope::Agent, dono);
            let id = g.add_node(no).await.unwrap();
            assert!(g.enterrar(id, "repetida").await.unwrap());
            ids.push(id);
        }
        (g, ids[0], ids[1])
    }

    async fn pedir(g: &Arc<ContextGraph>, metodo: &str, uri: &str) -> (StatusCode, String) {
        let app = rotas(g.clone()).layer(axum::Extension(Identidade::local()));
        let r = app
            .oneshot(
                Request::builder()
                    .method(metodo)
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let st = r.status();
        let b = axum::body::to_bytes(r.into_body(), usize::MAX)
            .await
            .unwrap();
        (st, String::from_utf8(b.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn lista_so_as_do_proprio_tenant_e_sem_o_texto() {
        let (g, meu, alheio) = cena().await;
        let (st, corpo) = pedir(&g, "GET", "/cerebro/lapides").await;
        assert_eq!(st, StatusCode::OK);
        assert!(corpo.contains(&meu.as_str()), "{corpo}");
        assert!(!corpo.contains(&alheio.as_str()), "{corpo}");
        assert!(!corpo.contains("segredo local"), "{corpo}");
    }

    #[tokio::test]
    async fn restaura_a_propria_e_nao_a_de_outro_tenant() {
        let (g, meu, alheio) = cena().await;
        for id in [alheio.as_str(), "torto".to_string()] {
            let (st, _) = pedir(&g, "POST", &format!("/cerebro/lapides/{id}/restaurar")).await;
            assert_eq!(st, StatusCode::NOT_FOUND);
        }
        let uri = format!("/cerebro/lapides/{}/restaurar", meu.as_str());
        let (st, corpo) = pedir(&g, "POST", &uri).await;
        assert_eq!(st, StatusCode::OK, "{corpo}");
        assert!(g.get_node(meu).await.unwrap().is_some());
        assert!(g.get_node(alheio).await.unwrap().is_none());
        assert_eq!(pedir(&g, "POST", &uri).await.0, StatusCode::NOT_FOUND);
    }
}
