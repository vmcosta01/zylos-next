use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::identidade::Identidade;

/// Cria o roteador de endpoints de investigação de CI.
pub fn router<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route("/ci/investigar", post(post_investigar))
        .route("/ci/metricas", post(post_metricas))
        .route("/ci/mencao", post(post_mencao))
}

/// Requisição para investigar jobs vermelhos.
#[derive(Deserialize)]
struct PedirInvestigacao {
    jobs: Vec<zylos_soar::ci_repair::JobVermelho>,
    #[serde(default)]
    link: Option<String>,
}

/// Requisição para calcular métricas de execuções.
#[derive(Deserialize)]
struct PedirMetricas {
    runs: Vec<zylos_soar::ci_repair::RunCi>,
}

/// Requisição para detectar menção ao agente.
#[derive(Deserialize)]
struct PedirMencao {
    corpo: String,
}

/// Resposta da detecção de menção.
#[derive(Serialize)]
struct RespostaMencao {
    acionado: bool,
    pedido: Option<String>,
}

/// Retorna erro padronizado com status e mensagem.
fn recusa(status: StatusCode, msg: impl Into<String>) -> Response {
    (status, Json(json!({ "erro": msg.into() }))).into_response()
}

/// Verifica se a identidade tem permissão de execução.
fn verificar_permissao(quem: &Identidade) -> Result<(), Box<Response>> {
    if quem.pode_executar() {
        Ok(())
    } else {
        Err(Box::new(recusa(
            StatusCode::FORBIDDEN,
            "permissão insuficiente para executar ações de CI",
        )))
    }
}

/// Corta uma string mantendo apenas os últimos `max` bytes válidos em UTF-8.
fn cauda(s: &str, max: usize) -> &str {
    if s.len() <= max {
        return s;
    }
    let inicio = s.len() - max;
    // Ajusta para o próximo limite de caractere UTF-8 válido
    let mut idx = inicio;
    while idx < s.len() && !s.is_char_boundary(idx) {
        idx += 1;
    }
    &s[idx..]
}

/// Investiga jobs vermelhos, classificando cada um e gerando comentário de progresso.
async fn post_investigar(quem: Identidade, Json(pedido): Json<PedirInvestigacao>) -> Response {
    if let Err(resp) = verificar_permissao(&quem) {
        return *resp;
    }

    if pedido.jobs.len() > 50 {
        return recusa(
            StatusCode::UNPROCESSABLE_ENTITY,
            "limite de 50 jobs excedido na requisição de investigação",
        );
    }

    let diagnosticos: Vec<_> = pedido
        .jobs
        .iter()
        .map(|job| {
            let log_cortado = cauda(&job.log, 200_000);
            let job_ajustado = zylos_soar::ci_repair::JobVermelho {
                log: log_cortado.to_string(),
                ..job.clone()
            };
            zylos_soar::ci_repair::classificar(&job_ajustado)
        })
        .collect();

    let saida = zylos_soar::ci_repair::saida_json(&diagnosticos);
    let comentario = zylos_soar::ci_repair::comentario_progresso(
        zylos_soar::ci_repair::Etapa::Pronto,
        &diagnosticos,
        pedido.link.as_deref(),
    );

    let mut resposta = saida;
    if let Some(obj) = resposta.as_object_mut() {
        obj.insert("comentario".to_string(), json!(comentario));
    }

    (StatusCode::OK, Json(resposta)).into_response()
}

/// Calcula métricas agregadas de execuções de CI.
async fn post_metricas(quem: Identidade, Json(pedido): Json<PedirMetricas>) -> Response {
    if let Err(resp) = verificar_permissao(&quem) {
        return *resp;
    }

    if pedido.runs.len() > 10_000 {
        return recusa(
            StatusCode::UNPROCESSABLE_ENTITY,
            "no máximo 10.000 execuções por pedido",
        );
    }
    let metricas = zylos_soar::ci_repair::metricas(&pedido.runs);
    (StatusCode::OK, Json(metricas)).into_response()
}

/// Detecta menção ao agente no corpo de texto fornecido.
async fn post_mencao(quem: Identidade, Json(pedido): Json<PedirMencao>) -> Response {
    if let Err(resp) = verificar_permissao(&quem) {
        return *resp;
    }

    // Comentário do GitHub tem no máximo 65.536 caracteres; o resto não é lido.
    let corpo: String = pedido.corpo.chars().take(65_536).collect();
    let mencao = zylos_soar::ci_repair::mencao(&corpo, "@zylos");
    let resposta = RespostaMencao {
        acionado: mencao.is_some(),
        pedido: mencao.map(|m| m.pedido),
    };

    (StatusCode::OK, Json(resposta)).into_response()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cauda_respeita_limite_de_bytes_com_acentos() {
        // 'ã' ocupa 2 bytes em UTF-8
        let texto = "olá mundo ã";
        assert_eq!(cauda(texto, 3), " ã");
        assert_eq!(cauda(texto, 2), "ã");
        // O corte cairia no meio do "ã": anda para a frente até a fronteira.
        assert_eq!(cauda(texto, 1), "");
        assert_eq!(cauda(texto, 100), texto);
    }

    #[test]
    fn cauda_retorna_string_inteira_quando_dentro_do_limite() {
        let texto = "teste simples";
        assert_eq!(cauda(texto, 100), texto);
        assert_eq!(cauda(texto, texto.len()), texto);
    }

    #[test]
    fn cauda_lida_com_string_vazia() {
        assert_eq!(cauda("", 10), "");
        assert_eq!(cauda("", 0), "");
    }

    #[test]
    fn cauda_corta_exatamente_no_limite_sem_quebrar_caractere() {
        // Cada 'é' ocupa 2 bytes; string com 6 bytes no total
        let texto = "ééé";
        assert_eq!(cauda(texto, 4), "éé");
        assert_eq!(cauda(texto, 5), "éé");
        assert_eq!(cauda(texto, 6), "ééé");
    }
}
