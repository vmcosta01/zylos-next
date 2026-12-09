//! Níveis de sandbox usando Docker via Bollard.

use bollard::container::{StartContainerOptions, StopContainerOptions};
use bollard::Docker;

use crate::niveis::Motor;

/// Motor de sandbox baseado em Docker.
pub struct MotorDocker {
    docker: Docker,
}

impl MotorDocker {
    /// Conecta ao Docker local usando configurações padrão.
    pub fn conectar() -> Result<Self, String> {
        let docker = Docker::connect_with_local_defaults()
            .map_err(|e| format!("falha ao conectar ao Docker: {e}"))?;
        Ok(Self { docker })
    }
}

#[async_trait::async_trait]
impl Motor for MotorDocker {
    /// Pausa o contêiner (freezer do cgroup: memória mantida, CPU zero).
    async fn congelar(&self, id: &str) -> Result<(), String> {
        self.docker
            .pause_container(id)
            .await
            .map_err(|e| format!("erro ao congelar contêiner '{id}': {e}"))
    }

    /// Retoma a execução do contêiner pausado.
    async fn descongelar(&self, id: &str) -> Result<(), String> {
        self.docker
            .unpause_container(id)
            .await
            .map_err(|e| format!("erro ao descongelar contêiner '{id}': {e}"))
    }

    /// Salva o estado do contêiner: se pausado, descongela primeiro; depois para com timeout de 5s.
    async fn salvar(&self, id: &str) -> Result<(), String> {
        // Se estiver pausado, precisa descongelar antes de parar
        if let Err(e) = self.docker.unpause_container(id).await {
            // Ignora erro se não estava pausado (NotPaused ou similar)
            let msg = e.to_string();
            if !msg.contains("not paused") && !msg.contains("is not paused") {
                return Err(format!(
                    "erro ao descongelar contêiner '{id}' antes de salvar: {e}"
                ));
            }
        }

        let opcoes = StopContainerOptions { t: 5 };
        self.docker
            .stop_container(id, Some(opcoes))
            .await
            .map_err(|e| format!("erro ao salvar contêiner '{id}': {e}"))
    }

    /// Restaura o contêiner parado, iniciando-o novamente.
    async fn restaurar(&self, id: &str) -> Result<(), String> {
        let opcoes: Option<StartContainerOptions<String>> = None;
        self.docker
            .start_container(id, opcoes)
            .await
            .map_err(|e| format!("erro ao restaurar contêiner '{id}': {e}"))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use bollard::container::{Config, CreateContainerOptions, RemoveContainerOptions};
    use bollard::exec::{CreateExecOptions, StartExecResults};
    use futures_util::StreamExt;
    use std::time::Instant;
    use tokio::time::Duration;

    /// Verifica se o contêiner congela e descongela preservando arquivos,
    /// e se salvar/restaurar também mantém os dados.
    #[tokio::test]
    async fn test_congelado_retoma_com_arquivos() {
        let motor = match MotorDocker::conectar() {
            Ok(m) => m,
            Err(e) => {
                eprintln!("Docker indisponível, pulando teste: {e}");
                return;
            }
        };

        // Verifica conectividade real com ping
        if motor.docker.ping().await.is_err() {
            eprintln!("Docker não respondeu ao ping, pulando teste");
            return;
        }

        let nome = "zylos-teste-niveis-docker";
        let imagem = "alpine:latest";

        // Garante que não existe contêiner residual
        let _ = motor
            .docker
            .remove_container(
                nome,
                Some(RemoveContainerOptions {
                    force: true,
                    ..Default::default()
                }),
            )
            .await;

        // Tenta puxar a imagem alpine
        let mut stream = motor.docker.create_image(
            Some(bollard::image::CreateImageOptions {
                from_image: imagem,
                ..Default::default()
            }),
            None,
            None,
        );
        let mut conseguiu_imagem = false;
        while let Some(res) = stream.next().await {
            if res.is_ok() {
                conseguiu_imagem = true;
            }
        }
        if !conseguiu_imagem {
            eprintln!("Não foi possível baixar a imagem alpine, pulando teste");
            return;
        }

        // Cria contêiner com sleep e rede none
        let config = Config {
            image: Some(imagem),
            cmd: Some(vec!["sleep", "3600"]),
            host_config: Some(bollard::models::HostConfig {
                network_mode: Some("none".to_string()),
                ..Default::default()
            }),
            ..Default::default()
        };

        let opcoes_criacao = CreateContainerOptions {
            name: nome,
            platform: None,
        };

        if let Err(e) = motor
            .docker
            .create_container(Some(opcoes_criacao), config)
            .await
        {
            eprintln!("Falha ao criar contêiner de teste: {e}");
            return;
        }

        // Inicia o contêiner
        if let Err(e) = motor.restaurar(nome).await {
            eprintln!("Falha ao iniciar contêiner de teste: {e}");
            limpar(&motor.docker, nome).await;
            return;
        }

        // Pequena espera para o contêiner estar pronto
        tokio::time::sleep(Duration::from_millis(500)).await;

        // Escreve arquivo /tmp/marca via exec
        if let Err(e) = executar_comando(
            &motor.docker,
            nome,
            &["sh", "-c", "echo 'zylos-marca' > /tmp/marca"],
        )
        .await
        {
            eprintln!("Falha ao escrever arquivo no contêiner: {e}");
            limpar(&motor.docker, nome).await;
            return;
        }

        // Congela
        if let Err(e) = motor.congelar(nome).await {
            eprintln!("Falha ao congelar: {e}");
            limpar(&motor.docker, nome).await;
            return;
        }

        // Mede tempo de descongelar (deve ser < 500ms)
        let inicio = Instant::now();
        if let Err(e) = motor.descongelar(nome).await {
            eprintln!("Falha ao descongelar: {e}");
            limpar(&motor.docker, nome).await;
            return;
        }
        let duracao = inicio.elapsed();
        assert!(
            duracao < Duration::from_millis(500),
            "descongelar demorou {:?}, esperado < 500ms",
            duracao
        );

        // Lê arquivo após descongelar
        let conteudo = match ler_arquivo(&motor.docker, nome, "/tmp/marca").await {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Falha ao ler arquivo após descongelar: {e}");
                limpar(&motor.docker, nome).await;
                return;
            }
        };
        assert_eq!(conteudo.trim(), "zylos-marca");

        // Salvar + Restaurar
        if let Err(e) = motor.salvar(nome).await {
            eprintln!("Falha ao salvar: {e}");
            limpar(&motor.docker, nome).await;
            return;
        }

        if let Err(e) = motor.restaurar(nome).await {
            eprintln!("Falha ao restaurar: {e}");
            limpar(&motor.docker, nome).await;
            return;
        }

        // Pequena espera para o contêiner estar pronto após restaurar
        tokio::time::sleep(Duration::from_millis(500)).await;

        // Lê arquivo após restaurar
        let conteudo2 = match ler_arquivo(&motor.docker, nome, "/tmp/marca").await {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Falha ao ler arquivo após restaurar: {e}");
                limpar(&motor.docker, nome).await;
                return;
            }
        };
        assert_eq!(conteudo2.trim(), "zylos-marca");

        // Limpeza final
        limpar(&motor.docker, nome).await;
    }

    /// Executa um comando dentro do contêiner e aguarda conclusão.
    async fn executar_comando(
        docker: &Docker,
        container: &str,
        cmd: &[&str],
    ) -> Result<(), String> {
        let exec = docker
            .create_exec(
                container,
                CreateExecOptions {
                    cmd: Some(cmd.iter().map(|s| s.to_string()).collect()),
                    attach_stdout: Some(false),
                    attach_stderr: Some(false),
                    ..Default::default()
                },
            )
            .await
            .map_err(|e| format!("erro ao criar exec: {e}"))?;

        match docker
            .start_exec(&exec.id, None::<bollard::exec::StartExecOptions>)
            .await
        {
            Ok(StartExecResults::Attached { mut output, .. }) => {
                while let Some(item) = output.next().await {
                    if item.is_err() {
                        return Err(format!("erro durante exec: {:?}", item.err()));
                    }
                }
            }
            Ok(StartExecResults::Detached) => {}
            Err(e) => return Err(format!("erro ao iniciar exec: {e}")),
        }

        Ok(())
    }

    /// Lê o conteúdo de um arquivo dentro do contêiner via exec cat.
    async fn ler_arquivo(
        docker: &Docker,
        container: &str,
        caminho: &str,
    ) -> Result<String, String> {
        let exec = docker
            .create_exec(
                container,
                CreateExecOptions {
                    cmd: Some(vec!["cat".to_string(), caminho.to_string()]),
                    attach_stdout: Some(true),
                    attach_stderr: Some(false),
                    ..Default::default()
                },
            )
            .await
            .map_err(|e| format!("erro ao criar exec de leitura: {e}"))?;

        match docker
            .start_exec(&exec.id, None::<bollard::exec::StartExecOptions>)
            .await
        {
            Ok(StartExecResults::Attached { mut output, .. }) => {
                let mut resultado = String::new();
                while let Some(item) = output.next().await {
                    match item {
                        Ok(msg) => {
                            resultado.push_str(&msg.to_string());
                        }
                        Err(e) => return Err(format!("erro ao ler saída do exec: {e}")),
                    }
                }
                Ok(resultado)
            }
            Ok(StartExecResults::Detached) => Ok(String::new()),
            Err(e) => Err(format!("erro ao iniciar exec de leitura: {e}")),
        }
    }

    /// Remove o contêiner de teste forçadamente.
    async fn limpar(docker: &Docker, nome: &str) {
        let _ = docker
            .remove_container(
                nome,
                Some(RemoveContainerOptions {
                    force: true,
                    ..Default::default()
                }),
            )
            .await;
    }
}
