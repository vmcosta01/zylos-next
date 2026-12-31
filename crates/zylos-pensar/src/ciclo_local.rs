use std::time::Duration;

use reqwest::Client;
use serde::{Deserialize, Serialize};
use tokio::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Motor {
    #[default]
    Nenhum,
    Vllm,
    Ollama,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub enum EstadoLocal {
    Desligado,
    Carregando,
    Pronto,
    Dormindo,
    Erro { detalhe: String },
}

#[derive(Debug, thiserror::Error)]
pub enum ErroCiclo {
    #[error("este motor não tem como dormir/acordar pela API")]
    NaoSuporta,
    #[error("o servidor local não respondeu: {0}")]
    SemResposta(String),
    #[error("o servidor local não ficou {esperado} em {segundos} s (último estado: {ultimo:?})")]
    Prazo {
        esperado: &'static str,
        segundos: u64,
        ultimo: EstadoLocal,
    },
    #[error("o servidor local recusou: HTTP {status}: {corpo}")]
    Recusou { status: u16, corpo: String },
}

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

/// Raiz do servidor a partir do endereço da ficha: tira um "/v1" do fim (e barra final).
pub fn raiz(endereco: &str) -> String {
    let mut s = endereco.trim_end_matches('/').to_string();
    if s.ends_with("/v1") {
        s.truncate(s.len() - 3);
        s = s.trim_end_matches('/').to_string();
    }
    s
}

/// Consulta o estado atual do servidor local.
pub async fn estado(
    cli: &Client,
    endereco: &str,
    motor: Motor,
    modelo: Option<&str>,
) -> EstadoLocal {
    let base = raiz(endereco);
    let timeout = Duration::from_secs(2);

    match motor {
        Motor::Vllm => {
            let res = cli
                .get(format!("{}/is_sleeping", base))
                .timeout(timeout)
                .send()
                .await;

            match res {
                Err(e) if e.is_connect() => EstadoLocal::Desligado,
                Err(_) => EstadoLocal::Desligado,
                Ok(r) => {
                    if let Ok(json) = r.json::<serde_json::Value>().await {
                        if json.get("is_sleeping").and_then(|v| v.as_bool()) == Some(true) {
                            return EstadoLocal::Dormindo;
                        }
                    }

                    let health = cli
                        .get(format!("{}/health", base))
                        .timeout(timeout)
                        .send()
                        .await;

                    match health {
                        Ok(r) if r.status().as_u16() == 200 => EstadoLocal::Pronto,
                        Ok(r) if r.status().as_u16() == 503 => EstadoLocal::Carregando,
                        Ok(r) => EstadoLocal::Erro {
                            detalhe: format!("HTTP {}", r.status()),
                        },
                        Err(_) => EstadoLocal::Desligado,
                    }
                }
            }
        }
        Motor::Ollama => {
            let res = cli.get(&base).timeout(timeout).send().await;

            match res {
                Err(_) => EstadoLocal::Desligado,
                Ok(r) if !r.status().is_success() => EstadoLocal::Desligado,
                Ok(_) => {
                    let ps = cli
                        .get(format!("{}/api/ps", base))
                        .timeout(timeout)
                        .send()
                        .await;

                    match ps {
                        Ok(r) if r.status().is_success() => {
                            if let Ok(json) = r.json::<serde_json::Value>().await {
                                let modelos = json
                                    .get("models")
                                    .and_then(|v| v.as_array())
                                    .map(|arr| {
                                        arr.iter()
                                            .filter_map(|m| m.get("name").and_then(|n| n.as_str()))
                                            .collect::<Vec<_>>()
                                    })
                                    .unwrap_or_default();

                                match modelo {
                                    Some(m) => {
                                        if modelos.contains(&m) {
                                            EstadoLocal::Pronto
                                        } else {
                                            EstadoLocal::Dormindo
                                        }
                                    }
                                    None => {
                                        if modelos.is_empty() {
                                            EstadoLocal::Dormindo
                                        } else {
                                            EstadoLocal::Pronto
                                        }
                                    }
                                }
                            } else {
                                EstadoLocal::Dormindo
                            }
                        }
                        _ => EstadoLocal::Dormindo,
                    }
                }
            }
        }
        Motor::Nenhum => {
            let res = cli
                .get(format!("{}/models", endereco))
                .timeout(timeout)
                .send()
                .await;

            match res {
                Err(e) if e.is_connect() => EstadoLocal::Desligado,
                Err(_) => EstadoLocal::Desligado,
                Ok(r) if r.status().as_u16() == 200 => EstadoLocal::Pronto,
                Ok(r) if r.status().as_u16() == 503 => EstadoLocal::Carregando,
                Ok(r) => EstadoLocal::Erro {
                    detalhe: format!("HTTP {}", r.status()),
                },
            }
        }
    }
}

/// Dorme e confirma que a memória foi solta antes de devolver Ok.
pub async fn dormir(
    cli: &Client,
    endereco: &str,
    motor: Motor,
    modelo: Option<&str>,
    prazo: Duration,
) -> Result<(), ErroCiclo> {
    let base = raiz(endereco);
    let timeout = Duration::from_secs(2);
    let inicio = Instant::now();

    match motor {
        Motor::Vllm => {
            let res = cli
                .post(format!("{}/sleep?level=1", base))
                .timeout(timeout)
                .send()
                .await
                .map_err(|e| ErroCiclo::SemResposta(e.to_string()))?;

            if !res.status().is_success() {
                let status = res.status().as_u16();
                let corpo = res.text().await.unwrap_or_default();
                return Err(ErroCiclo::Recusou { status, corpo });
            }

            loop {
                let est = estado(cli, endereco, motor, modelo).await;
                if est == EstadoLocal::Dormindo {
                    return Ok(());
                }
                if inicio.elapsed() >= prazo {
                    return Err(ErroCiclo::Prazo {
                        esperado: "dormindo",
                        segundos: prazo.as_secs(),
                        ultimo: est,
                    });
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }
        Motor::Ollama => {
            let nome_modelo = modelo.ok_or_else(|| {
                ErroCiclo::SemResposta("Ollama exige o nome do modelo para dormir".into())
            })?;

            let payload = serde_json::json!({
                "model": nome_modelo,
                "keep_alive": 0
            });

            let res = cli
                .post(format!("{}/api/generate", base))
                .json(&payload)
                .timeout(timeout)
                .send()
                .await
                .map_err(|e| ErroCiclo::SemResposta(e.to_string()))?;

            if !res.status().is_success() {
                let status = res.status().as_u16();
                let corpo = res.text().await.unwrap_or_default();
                return Err(ErroCiclo::Recusou { status, corpo });
            }

            loop {
                let est = estado(cli, endereco, motor, modelo).await;
                if est == EstadoLocal::Dormindo {
                    return Ok(());
                }
                if inicio.elapsed() >= prazo {
                    return Err(ErroCiclo::Prazo {
                        esperado: "dormindo",
                        segundos: prazo.as_secs(),
                        ultimo: est,
                    });
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }
        Motor::Nenhum => Err(ErroCiclo::NaoSuporta),
    }
}

/// Acorda o servidor e espera ficar pronto dentro do prazo.
pub async fn acordar(
    cli: &Client,
    endereco: &str,
    motor: Motor,
    prazo: Duration,
) -> Result<(), ErroCiclo> {
    let base = raiz(endereco);
    let timeout = Duration::from_secs(2);
    let inicio = Instant::now();
    let mut wake_enviado = false;

    loop {
        let est = estado(cli, endereco, motor, None).await;

        match est {
            EstadoLocal::Pronto => return Ok(()),
            EstadoLocal::Carregando => {
                // Continua esperando sem repetir wake_up
            }
            EstadoLocal::Dormindo => {
                if motor == Motor::Vllm && !wake_enviado {
                    let res = cli
                        .post(format!("{}/wake_up", base))
                        .timeout(timeout)
                        .send()
                        .await
                        .map_err(|e| ErroCiclo::SemResposta(e.to_string()))?;

                    if !res.status().is_success() {
                        let status = res.status().as_u16();
                        let corpo = res.text().await.unwrap_or_default();
                        return Err(ErroCiclo::Recusou { status, corpo });
                    }
                    wake_enviado = true;
                }
                // Ollama carrega sozinho no próximo pedido, só espera
            }
            EstadoLocal::Desligado | EstadoLocal::Erro { .. } => {
                // Continua tentando enquanto houver prazo
            }
        }

        if inicio.elapsed() >= prazo {
            return Err(ErroCiclo::Prazo {
                esperado: "pronto",
                segundos: prazo.as_secs(),
                ultimo: est,
            });
        }

        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}
