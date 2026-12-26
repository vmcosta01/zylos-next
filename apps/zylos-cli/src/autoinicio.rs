use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

use anyhow::{anyhow, Context};
use reqwest::Client;

use crate::servico;

/// Opções de configuração para o autoinício do gateway.
pub struct Opcoes {
    /// URL já resolvida do gateway.
    pub url: String,
    /// Verdadeiro se a URL veio de --gateway-url ou ZYLOS_GATEWAY_URL.
    pub url_explicita: bool,
    /// Pasta de dados do zylos.
    pub dados: PathBuf,
    /// Caminho para o binário do daemon.
    pub daemon: PathBuf,
    /// Tempo máximo de espera para o gateway subir.
    pub prazo: Duration,
    /// Verdadeiro se `ZYLOS_SEM_AUTOINICIO` estiver definida (lido uma vez em `do_ambiente`).
    pub sem_autoinicio: bool,
}

/// Resultado da tentativa de garantir um gateway ativo.
#[derive(Debug, PartialEq)]
pub enum Desfecho {
    /// O gateway já estava respondendo antes de qualquer ação.
    JaDePe(String),
    /// O gateway foi iniciado automaticamente e está respondendo.
    Iniciado(String),
    /// O autoinício foi desativado (URL explícita, env var ou host remoto).
    Desligado(String),
}

impl Opcoes {
    /// Constrói as opções a partir do ambiente e dos parâmetros fornecidos.
    pub fn do_ambiente(url: String, url_explicita: bool) -> Self {
        let dados = pasta_dados();
        let daemon = servico::achar_daemon();
        let prazo_segundos = std::env::var("ZYLOS_AUTOINICIO_SEGUNDOS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(10);

        Self {
            url,
            url_explicita,
            dados,
            daemon,
            prazo: Duration::from_secs(prazo_segundos),
            sem_autoinicio: std::env::var("ZYLOS_SEM_AUTOINICIO")
                .map(|v| !v.is_empty())
                .unwrap_or(false),
        }
    }
}

/// Retorna a pasta de dados padrão (~/.zylos ou equivalente no Windows).
pub fn pasta_dados() -> PathBuf {
    if let Ok(d) = std::env::var("ZYLOS_DADOS") {
        if !d.is_empty() {
            return PathBuf::from(d);
        }
    }

    #[cfg(windows)]
    {
        if let Ok(p) = std::env::var("USERPROFILE") {
            return PathBuf::from(p).join(".zylos");
        }
    }

    #[cfg(not(windows))]
    {
        if let Ok(h) = std::env::var("HOME") {
            return PathBuf::from(h).join(".zylos");
        }
    }

    // Fallback seguro caso nenhuma variável exista
    PathBuf::from(".zylos")
}

/// Garante que existe um gateway de pé e devolve o desfecho apropriado.
pub async fn garantir_gateway(o: &Opcoes) -> anyhow::Result<Desfecho> {
    let cliente = Client::builder()
        .timeout(Duration::from_millis(1500))
        .build()
        .context("falha ao criar cliente HTTP para health check")?;

    // 1. Health check inicial
    if health_ok(&cliente, &o.url).await {
        return Ok(Desfecho::JaDePe(o.url.clone()));
    }

    // 2. Verifica se o autoinício está desabilitado
    if o.url_explicita || o.sem_autoinicio {
        return Ok(Desfecho::Desligado(o.url.clone()));
    }

    // 3. Verifica se a URL é local
    if !eh_url_local(&o.url) {
        return Ok(Desfecho::Desligado(o.url.clone()));
    }

    // 4. Prepara e inicia o daemon
    if !o.daemon.exists() {
        return Err(anyhow!(
            "não achei o zylos-daemon em {}; instale ou defina ZYLOS_DAEMON_BIN",
            o.daemon.display()
        ));
    }

    eprintln!("Nenhum gateway respondeu; iniciando o serviço do zylos (zylos-daemon)...");

    let logs_dir = o.dados.join("logs");
    std::fs::create_dir_all(&logs_dir)
        .with_context(|| format!("não consegui criar pasta de logs {}", logs_dir.display()))?;

    let log_partida = logs_dir.join("partida-cli.log");
    let arquivo_log = std::fs::File::create(&log_partida).with_context(|| {
        format!(
            "não consegui criar log de partida {}",
            log_partida.display()
        )
    })?;

    let mut cmd = Command::new(&o.daemon);
    cmd.arg("rodar")
        .stdin(Stdio::null())
        .stdout(Stdio::from(arquivo_log.try_clone()?))
        .stderr(Stdio::from(arquivo_log))
        .env("ZYLOS_DADOS", &o.dados);

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // Grupo de processos próprio: o daemon não morre junto com o terminal da CLI.
        cmd.process_group(0);
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        // Sem DETACHED_PROCESS: com ele o Windows ignora esta marca, e o serviço fica sem console
        // nenhum para passar aos programas que abre (133).
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    // O serviço vive mais que a CLI: se herdasse a saída dela, quem lê essa saída esperaria o
    // serviço acabar (150).
    zylos_processos::saida::nao_passar_adiante();

    let mut filho = cmd.spawn().context("falha ao iniciar o zylos-daemon")?;

    // 6. Laço de espera
    let intervalo = Duration::from_millis(250);
    let inicio = std::time::Instant::now();
    let gateway_json = o.dados.join("gateway.json");

    loop {
        // Verifica se o processo filho já terminou
        if let Some(status) = filho
            .try_wait()
            .context("falha ao verificar status do daemon")?
        {
            let codigo = status.code().unwrap_or(-1);
            let log_conteudo = std::fs::read_to_string(&log_partida).unwrap_or_default();
            let trecho = trecho_do_erro(&log_conteudo);
            return Err(anyhow!(
                "o serviço do zylos não subiu (saiu com código {}). Trecho do log de partida ({}):\n{}",
                codigo,
                log_partida.display(),
                trecho
            ));
        }

        // Tenta descobrir a URL anunciada e fazer health
        if let Some(url_nova) = servico::url_anunciada(&gateway_json) {
            if health_ok(&cliente, &url_nova).await {
                return Ok(Desfecho::Iniciado(url_nova));
            }
        }

        // Verifica timeout
        if inicio.elapsed() >= o.prazo {
            let log_conteudo = std::fs::read_to_string(&log_partida).unwrap_or_default();
            let trecho = trecho_do_erro(&log_conteudo);
            return Err(anyhow!(
                "o serviço do zylos não respondeu em {} s. Trecho do log de partida ({}):\n{}",
                o.prazo.as_secs(),
                log_partida.display(),
                trecho
            ));
        }

        tokio::time::sleep(intervalo).await;
    }
}

/// Extrai as últimas linhas relevantes de um log de erro.
/// Prioriza linhas com ERROR/erro/panicked (até 20), removendo códigos ANSI.
/// Se nenhuma linha de erro for encontrada, retorna as últimas 20 linhas limpas.
pub fn trecho_do_erro(log: &str) -> String {
    let linhas: Vec<&str> = log.lines().collect();
    let limpas: Vec<String> = linhas.iter().map(|l| remover_ansi(l)).collect();

    let erros: Vec<&String> = limpas
        .iter()
        .filter(|l| {
            let min = l.to_lowercase();
            min.contains("error") || min.contains("erro") || min.contains("panicked")
        })
        .take(20)
        .collect();

    if !erros.is_empty() {
        return erros
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n");
    }

    // Fallback: últimas 20 linhas
    let total = limpas.len();
    let inicio = total.saturating_sub(20);
    limpas[inicio..].join("\n")
}

// --- Funções auxiliares privadas ---

async fn health_ok(cliente: &Client, url: &str) -> bool {
    let endpoint = format!("{}/api/v1/health", url.trim_end_matches('/'));
    match cliente.get(&endpoint).send().await {
        Ok(resp) => resp.status().is_success(),
        Err(_) => false,
    }
}

fn eh_url_local(url: &str) -> bool {
    // Extrai o host da URL de forma simples e robusta
    let sem_esquema = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))
        .unwrap_or(url);

    let host_port = sem_esquema.split('/').next().unwrap_or(sem_esquema);
    let host = host_port.rsplit(':').nth(1).unwrap_or(host_port);

    // Remove colchetes de IPv6
    let host_limpo = host.trim_start_matches('[').trim_end_matches(']');

    matches!(host_limpo, "127.0.0.1" | "localhost" | "::1")
}

fn remover_ansi(s: &str) -> String {
    // Remove sequências de escape ANSI comuns: ESC[...m, ESC[...K, etc.
    let mut resultado = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // Pula até encontrar uma letra (finalizador da sequência ANSI)
            for inner in chars.by_ref() {
                if inner.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            resultado.push(c);
        }
    }
    resultado
}

#[cfg(test)]
mod testes {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn trecho_do_error_pega_linhas_de_erro_e_remove_ansi() {
        let log =
            "\x1b[31mERROR\x1b[0m banco falhou\nINFO ok\n\x1b[33merro\x1b[0m conexão\nDEBUG x";
        let resultado = trecho_do_erro(log);
        assert!(resultado.contains("ERROR banco falhou"));
        assert!(resultado.contains("erro conexão"));
        assert!(!resultado.contains("\x1b["));
        assert!(!resultado.contains("INFO ok"));
    }

    #[test]
    fn trecho_do_error_fallback_ultimas_20_sem_erro() {
        let linhas: Vec<String> = (0..30).map(|i| format!("linha {}", i)).collect();
        let log = linhas.join("\n");
        let resultado = trecho_do_erro(&log);
        assert!(resultado.contains("linha 29"));
        assert!(resultado.contains("linha 10"));
        assert!(!resultado.contains("linha 9"));
    }

    #[tokio::test]
    async fn url_explicita_retorna_desligado_sem_iniciar() {
        let tmp = TempDir::new().unwrap();
        let opts = Opcoes {
            url: "http://127.0.0.1:19999".into(),
            url_explicita: true,
            dados: tmp.path().to_path_buf(),
            daemon: PathBuf::from("/caminho/inexistente/zylos-daemon"),
            prazo: Duration::from_secs(1),
            sem_autoinicio: false,
        };

        let resultado = garantir_gateway(&opts).await.unwrap();
        assert_eq!(
            resultado,
            Desfecho::Desligado("http://127.0.0.1:19999".into())
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn daemon_falso_com_erro_mostra_trecho_e_codigo() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = TempDir::new().unwrap();
        let script = tmp.path().join("daemon-falso.sh");
        std::fs::write(
            &script,
            "#!/bin/sh\necho 'ERROR banco: não deu para abrir dados.db: permissão negada' >&2\nexit 3\n",
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

        let porta_livre = {
            let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            l.local_addr().unwrap().port()
        };

        let opts = Opcoes {
            url: format!("http://127.0.0.1:{}", porta_livre),
            url_explicita: false,
            dados: tmp.path().to_path_buf(),
            daemon: script,
            prazo: Duration::from_secs(5),
            sem_autoinicio: false,
        };

        let err = garantir_gateway(&opts).await.unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("permissão negada"), "mensagem: {}", msg);
        assert!(msg.contains("código 3"), "mensagem: {}", msg);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn daemon_falso_com_sucesso_retorna_iniciado() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = TempDir::new().unwrap();

        // Porta onde o "gateway falso" vai escutar
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let porta_gateway = listener.local_addr().unwrap().port();

        // Porta inicial (sem nada escutando) para forçar o autoinício
        let porta_inicial = {
            let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            l.local_addr().unwrap().port()
        };

        // Servidor HTTP falso mínimo
        let handle_servidor = tokio::spawn(async move {
            loop {
                if let Ok((mut stream, _)) = listener.accept().await {
                    tokio::spawn(async move {
                        use tokio::io::{AsyncReadExt, AsyncWriteExt};
                        let mut buf = [0u8; 1024];
                        let _ = stream.read(&mut buf).await;
                        let resp = b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\nok";
                        let _ = stream.write_all(resp).await;
                    });
                }
            }
        });

        let script = tmp.path().join("daemon-ok.sh");
        let conteudo_script = format!(
            "#!/bin/sh\ncat > \"$ZYLOS_DADOS/gateway.json\" <<EOF\n{{\"porta\": {}, \"host\":\"127.0.0.1\"}}\nEOF\nsleep 5\n",
            porta_gateway
        );
        std::fs::write(&script, conteudo_script).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

        let opts = Opcoes {
            url: format!("http://127.0.0.1:{}", porta_inicial),
            url_explicita: false,
            dados: tmp.path().to_path_buf(),
            daemon: script,
            prazo: Duration::from_secs(5),
            sem_autoinicio: false,
        };

        let resultado = garantir_gateway(&opts).await.unwrap();
        assert_eq!(
            resultado,
            Desfecho::Iniciado(format!("http://127.0.0.1:{}", porta_gateway))
        );

        handle_servidor.abort();
    }
}
