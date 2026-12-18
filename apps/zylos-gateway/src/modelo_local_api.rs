//! Rotas de controle do ciclo de vida de modelos locais (vLLM e Ollama).
//!
//! Expõe para o cockpit e para a CLI as operações de consultar estado, dormir e acordar
//! servidores locais já configurados em `zylos-pensar`. As rotas são:
//! - `GET  /modelos/local/:provedor` — devolve o estado atual do servidor local.
//! - `POST /modelos/local/:provedor/dormir` — manda o servidor liberar recursos (GPU/RAM).
//! - `POST /modelos/local/:provedor/acordar` — recarrega o modelo no servidor local.
//!
//! Todas exigem papel de administração da instalação (`quem.administra_a_instalacao()`).
//! O corpo dos POSTs é opcional; quando ausente, usa-se o motor deduzido do provedor e
//! prazo padrão de 120 s (máximo 600 s). Para Ollama, dormir sem modelo explícito usa
//! o `modelo_padrao` do provedor; se não houver, retorna erro 400.

use std::time::Duration;

use axum::extract::{Path, State};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::json;
use zylos_pensar::ciclo_local::{self, ErroCiclo, EstadoLocal, Motor};
use zylos_pensar::InfoProvedor;

use crate::bots_api::{ambiente, BotsState};
use crate::identidade::Identidade;

/// Ação executada sobre o servidor local. `Estado` nunca falha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acao {
    Estado,
    Dormir,
    Acordar,
}

/// Corpo opcional das rotas de dormir/acordar.
#[derive(Debug, Deserialize, Default)]
pub struct Pedido {
    #[serde(default)]
    pub modelo: Option<String>,
    /// Prazo máximo em segundos para concluir a transição. Padrão 120, máximo 600.
    #[serde(default)]
    pub prazo_s: Option<u64>,
    /// Motor explícito vence a dedução por nome/endereço.
    #[serde(default)]
    pub motor: Option<Motor>,
}

const PRAZO_PADRAO_S: u64 = 120;
const PRAZO_MAXIMO_S: u64 = 600;

/// Deduz o motor a partir do nome do provedor ou da porta do endereço.
/// Case-insensitive; porta 11434 ou nome contendo "ollama" → Ollama;
/// nome contendo "vllm" → Vllm; senão Nenhum.
pub fn motor_do_provedor(nome: &str, endereco: &str) -> Motor {
    let nome_lc = nome.to_lowercase();
    if nome_lc.contains("ollama") || endereco.ends_with(":11434") || endereco.contains(":11434/") {
        return Motor::Ollama;
    }
    if nome_lc.contains("vllm") {
        return Motor::Vllm;
    }
    Motor::Nenhum
}

fn erro(
    status: axum::http::StatusCode,
    tipo: &str,
    titulo: &str,
    detalhe: impl Into<String>,
) -> Response {
    (
        status,
        Json(json!({"type": tipo, "title": titulo, "detail": detalhe.into()})),
    )
        .into_response()
}

fn mapear_erro_ciclo(e: ErroCiclo) -> Response {
    match e {
        ErroCiclo::NaoSuporta => erro(
            axum::http::StatusCode::BAD_REQUEST,
            "nao-suporta",
            "Motor não suporta esta operação",
            e.to_string(),
        ),
        ErroCiclo::SemResposta(_) => erro(
            axum::http::StatusCode::BAD_GATEWAY,
            "sem-resposta",
            "Servidor local não respondeu",
            e.to_string(),
        ),
        ErroCiclo::Prazo { .. } => erro(
            axum::http::StatusCode::GATEWAY_TIMEOUT,
            "prazo-excedido",
            "Tempo esgotado na transição",
            e.to_string(),
        ),
        ErroCiclo::Recusou { .. } => erro(
            axum::http::StatusCode::BAD_GATEWAY,
            "recusado",
            "Servidor local recusou a requisição",
            e.to_string(),
        ),
    }
}

#[allow(
    clippy::result_large_err,
    reason = "o Err já é a resposta HTTP pronta, devolvida uma vez"
)]
fn validar_pedido(p: &Pedido) -> Result<Duration, Response> {
    let s = p.prazo_s.unwrap_or(PRAZO_PADRAO_S);
    if s == 0 || s > PRAZO_MAXIMO_S {
        return Err(erro(
            axum::http::StatusCode::BAD_REQUEST,
            "prazo-invalido",
            "Prazo fora do intervalo permitido",
            format!("prazo_s deve estar entre 1 e {PRAZO_MAXIMO_S}"),
        ));
    }
    Ok(Duration::from_secs(s))
}

#[allow(
    clippy::result_large_err,
    reason = "o Err já é a resposta HTTP pronta, devolvida uma vez"
)]
async fn achar_provedor(st: &BotsState, nome: &str) -> Result<InfoProvedor, Response> {
    if !zylos_pensar::provedores::nome_simples(nome) {
        return Err(erro(
            axum::http::StatusCode::BAD_REQUEST,
            "nome-invalido",
            "Nome de provedor inválido",
            "Use o nome simples do provedor conforme listado em /provedores.",
        ));
    }

    let cfg = st.cfg.clone();
    let nome_owned = nome.to_string();
    let lista =
        tokio::task::spawn_blocking(move || zylos_pensar::listar_provedores(&cfg, &ambiente))
            .await
            .map_err(|e| {
                erro(
                    axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                    "tarefa-falhou",
                    "Falha ao listar provedores",
                    e.to_string(),
                )
            })?
            .map_err(|e| {
                erro(
                    axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                    "config-invalida",
                    "Erro ao carregar provedores",
                    e.to_string(),
                )
            })?;

    lista
        .into_iter()
        .find(|p| p.nome == nome_owned)
        .ok_or_else(|| {
            erro(
                axum::http::StatusCode::NOT_FOUND,
                "provedor-nao-encontrado",
                "Provedor não encontrado",
                format!("Nenhum provedor chamado '{nome_owned}' está configurado."),
            )
        })
}

/// Executa uma ação contra um servidor local. `Acao::Estado` nunca retorna erro.
pub async fn executar(
    cli: &reqwest::Client,
    endereco: &str,
    motor: Motor,
    acao: Acao,
    modelo: Option<&str>,
    prazo: Duration,
) -> Result<EstadoLocal, ErroCiclo> {
    match acao {
        Acao::Estado => Ok(ciclo_local::estado(cli, endereco, motor, modelo).await),
        Acao::Dormir => {
            ciclo_local::dormir(cli, endereco, motor, modelo, prazo).await?;
            Ok(ciclo_local::estado(cli, endereco, motor, modelo).await)
        }
        Acao::Acordar => {
            ciclo_local::acordar(cli, endereco, motor, prazo).await?;
            Ok(ciclo_local::estado(cli, endereco, motor, None).await)
        }
    }
}

/// `GET /modelos/local/:provedor`
pub async fn get_estado(
    State(st): State<BotsState>,
    quem: Identidade,
    Path(provedor): Path<String>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return erro(
            axum::http::StatusCode::FORBIDDEN,
            "sem-permissao",
            "Sem permissão",
            "Só o dono ou admin da instalação pode controlar modelos locais.",
        );
    }

    let info = match achar_provedor(&st, &provedor).await {
        Ok(i) => i,
        Err(r) => return r,
    };

    if info.nome_chave.is_some() {
        return erro(
            axum::http::StatusCode::BAD_REQUEST,
            "nao-e-local",
            "Só servidores locais",
            "Esta rota só funciona com provedores locais (sem chave).",
        );
    }

    let motor = motor_do_provedor(&info.nome, &info.endereco);
    if motor == Motor::Nenhum {
        return erro(
            axum::http::StatusCode::BAD_REQUEST,
            "motor-desconhecido",
            "Motor não identificado",
            "Não foi possível deduzir o motor. Passe 'motor' explicitamente no corpo.",
        );
    }

    let estado = ciclo_local::estado(&st.cliente, &info.endereco, motor, None).await;
    Json(json!({
        "provedor": info.nome,
        "motor": motor,
        "estado": estado,
    }))
    .into_response()
}

/// `POST /modelos/local/:provedor/dormir`
pub async fn post_dormir(
    State(st): State<BotsState>,
    quem: Identidade,
    Path(provedor): Path<String>,
    pedido: Option<Json<Pedido>>,
) -> Response {
    let pedido = pedido.map(|j| j.0).unwrap_or_default();
    if !quem.administra_a_instalacao() {
        return erro(
            axum::http::StatusCode::FORBIDDEN,
            "sem-permissao",
            "Sem permissão",
            "Só o dono ou admin da instalação pode controlar modelos locais.",
        );
    }

    let info = match achar_provedor(&st, &provedor).await {
        Ok(i) => i,
        Err(r) => return r,
    };

    if info.nome_chave.is_some() {
        return erro(
            axum::http::StatusCode::BAD_REQUEST,
            "nao-e-local",
            "Só servidores locais",
            "Esta rota só funciona com provedores locais (sem chave).",
        );
    }

    let motor = pedido
        .motor
        .unwrap_or_else(|| motor_do_provedor(&info.nome, &info.endereco));
    if motor == Motor::Nenhum {
        return erro(
            axum::http::StatusCode::BAD_REQUEST,
            "motor-desconhecido",
            "Motor não identificado",
            "Não foi possível deduzir o motor. Passe 'motor' explicitamente no corpo.",
        );
    }

    let prazo = match validar_pedido(&pedido) {
        Ok(d) => d,
        Err(r) => return r,
    };

    // Ollama exige modelo para dormir; usar padrão do provedor se não veio no pedido.
    let modelo_opt = match motor {
        Motor::Ollama => {
            let m = pedido.modelo.as_deref().or(info.modelo_padrao.as_deref());
            if m.is_none() {
                return erro(
                    axum::http::StatusCode::BAD_REQUEST,
                    "modelo-obrigatorio",
                    "Modelo obrigatório para dormir no Ollama",
                    "Informe 'modelo' no corpo ou configure 'modelo_padrao' no provedor.",
                );
            }
            m
        }
        _ => pedido.modelo.as_deref(),
    };

    match executar(
        &st.cliente,
        &info.endereco,
        motor,
        Acao::Dormir,
        modelo_opt,
        prazo,
    )
    .await
    {
        Ok(estado) => Json(json!({"ok": true, "estado": estado})).into_response(),
        Err(e) => mapear_erro_ciclo(e),
    }
}

/// `POST /modelos/local/:provedor/acordar`
pub async fn post_acordar(
    State(st): State<BotsState>,
    quem: Identidade,
    Path(provedor): Path<String>,
    pedido: Option<Json<Pedido>>,
) -> Response {
    let pedido = pedido.map(|j| j.0).unwrap_or_default();
    if !quem.administra_a_instalacao() {
        return erro(
            axum::http::StatusCode::FORBIDDEN,
            "sem-permissao",
            "Sem permissão",
            "Só o dono ou admin da instalação pode controlar modelos locais.",
        );
    }

    let info = match achar_provedor(&st, &provedor).await {
        Ok(i) => i,
        Err(r) => return r,
    };

    if info.nome_chave.is_some() {
        return erro(
            axum::http::StatusCode::BAD_REQUEST,
            "nao-e-local",
            "Só servidores locais",
            "Esta rota só funciona com provedores locais (sem chave).",
        );
    }

    let motor = pedido
        .motor
        .unwrap_or_else(|| motor_do_provedor(&info.nome, &info.endereco));
    if motor == Motor::Nenhum {
        return erro(
            axum::http::StatusCode::BAD_REQUEST,
            "motor-desconhecido",
            "Motor não identificado",
            "Não foi possível deduzir o motor. Passe 'motor' explicitamente no corpo.",
        );
    }

    let prazo = match validar_pedido(&pedido) {
        Ok(d) => d,
        Err(r) => return r,
    };

    // Acordar não precisa de modelo; ignora campo se vier.
    match executar(
        &st.cliente,
        &info.endereco,
        motor,
        Acao::Acordar,
        None,
        prazo,
    )
    .await
    {
        Ok(estado) => Json(json!({"ok": true, "estado": estado})).into_response(),
        Err(e) => mapear_erro_ciclo(e),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::time::Duration;
    use zylos_modelo_falso::{Config, ModeloFalso};
    use zylos_pensar::ciclo_local::EstadoLocal;

    #[test]
    fn motor_do_provedor_casos() {
        assert_eq!(
            motor_do_provedor("meu-ollama", "http://localhost:8080"),
            Motor::Ollama
        );
        assert_eq!(
            motor_do_provedor("servidor", "http://localhost:11434"),
            Motor::Ollama
        );
        assert_eq!(
            motor_do_provedor("vllm-prod", "http://gpu:8000/v1"),
            Motor::Vllm
        );
        assert_eq!(
            motor_do_provedor("openai", "https://api.openai.com/v1"),
            Motor::Nenhum
        );
    }

    #[tokio::test]
    async fn ciclo_vllm_com_modelo_falso() {
        let falso = ModeloFalso::iniciar(Config {
            tempo_carga: Duration::from_millis(50),
            ..Default::default()
        })
        .await
        .expect("iniciar modelo falso");

        let cli = reqwest::Client::new();
        let end = falso.endereco_v1();
        let prazo = Duration::from_secs(5);

        // O falso começa carregando (503) por `tempo_carga`; espera ficar pronto.
        let mut est = EstadoLocal::Desligado;
        for _ in 0..40 {
            est = executar(&cli, &end, Motor::Vllm, Acao::Estado, None, prazo)
                .await
                .expect("estado inicial");
            if est == EstadoLocal::Pronto {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert_eq!(est, EstadoLocal::Pronto);

        let dormindo = executar(&cli, &end, Motor::Vllm, Acao::Dormir, None, prazo)
            .await
            .expect("dormir");
        assert_eq!(dormindo, EstadoLocal::Dormindo);

        let pronto = executar(&cli, &end, Motor::Vllm, Acao::Acordar, None, prazo)
            .await
            .expect("acordar");
        assert_eq!(pronto, EstadoLocal::Pronto);
    }
}
