//! zylos-daemon — serviço do sistema que mantém o `zylos-gateway` vivo.
//!
//! O daemon NÃO reimplementa o gateway; ele apenas supervisiona. Ele sobe o
//! binário `zylos-gateway`, monitora `GET /api/v1/health` em um intervalo,
//! reinicia quando o processo cai, limita a quantidade de reinícios por
//! janela de tempo e pede encerramento limpo (`POST /api/v1/sistema/encerrar`)
//! quando o próprio daemon é parado.
//!
//! O daemon também expõe, em `127.0.0.1:<porta_estado>`, um único endpoint
//! `GET /estado` protegido pela trava "só desta máquina"
//! (`local_guard::so_desta_maquina`), que devolve o estado do supervisor e a
//! versão do daemon. Esse endpoint é consumido por `zylos-daemon estado`
//! para saber, de fora, se o daemon em execução está saudável.
//!
//! Roda em três modos:
//! - `zylos-daemon rodar` (padrão): primeiro plano, SIGTERM/SIGINT param.
//! - `zylos-daemon servico-windows`: modo oculto invocado pelo SCM do Windows.
//! - `zylos-daemon instalar/remover/iniciar/parar/estado`: subcomandos de
//!   gerenciamento do serviço do sistema.

mod desfecho;
use desfecho::{Desfecho, ErroDesfecho};
mod aviso_sistema;
mod local_guard;
mod terminais_api;
// F39.53: guarda de identidade antes de sinalizar um PID; o supervisor passa a usá-la ao
// limpar gateways órfãos (próximo passo).
#[allow(
    dead_code,
    reason = "guarda de identidade usada só em parte dos sistemas"
)]
mod processo;
mod sentinela;
mod servico;
#[cfg(windows)]
mod servico_windows;
mod supervisor;
mod troca;
mod vigia;

use anyhow::{Context, Result};
use axum::{extract::State, response::Json, routing::get, Router};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tracing::{error, info, warn};
use tracing_subscriber::EnvFilter;

use supervisor::{ConfigSupervisor, EstadoCompartilhado};

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

/// zylos-daemon — supervisor do zylos-gateway em modo serviço.
#[derive(Parser, Debug)]
#[command(name = "zylos-daemon", version, about = "Supervisor do zylos-gateway")]
struct Cli {
    /// Caminho do arquivo de configuração TOML (padrão: `<dados>/daemon.toml`).
    #[arg(long, env = "ZYLOS_DAEMON_CONFIG")]
    config: Option<PathBuf>,

    #[command(subcommand)]
    comando: Option<Comando>,
}

#[derive(Subcommand, Debug, Clone)]
enum Comando {
    /// Roda o daemon em primeiro plano (padrão quando nenhum subcomando é dado).
    Rodar,

    /// Modo oculto, chamado pelo SCM do Windows.
    #[command(hide = true, name = "servico-windows")]
    ServicoWindows,

    /// Instala o daemon como serviço do sistema.
    Instalar {
        /// Lê a senha da conta do Windows da entrada padrão, sem prompt.
        #[arg(long = "senha-da-entrada")]
        senha_da_entrada: bool,
        /// Só Windows: conta que roda o serviço (padrão: você). Ex.: `.\\maria`.
        #[arg(long)]
        conta: Option<String>,
    },

    /// Remove o serviço instalado.
    Remover,

    /// Inicia o serviço instalado.
    Iniciar,

    /// Para o serviço instalado.
    Parar,

    /// Mostra o estado do serviço e, se o daemon estiver de pé, o estado do supervisor.
    Estado {
        /// Saída em JSON (um único objeto com `servico`, `supervisor` e `gateway_json`).
        #[arg(long)]
        json: bool,
    },
}

// ---------------------------------------------------------------------------
// Configuração
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DaemonConfig {
    #[serde(default = "padrao_porta_estado")]
    porta_estado: u16,

    #[serde(default = "padrao_porta_gateway")]
    porta_gateway: u16,

    /// Caminho do binário do gateway. Se ausente, usa ZYLOS_GATEWAY_BIN ou
    /// `zylos-gateway`(`.exe`) ao lado do executável do daemon.
    binario_gateway: Option<PathBuf>,

    #[serde(default = "padrao_intervalo_saude_s")]
    intervalo_saude_s: u64,

    #[serde(default = "padrao_limite_reinicios")]
    limite_reinicios: u32,

    #[serde(default = "padrao_janela_reinicios_min")]
    janela_reinicios_min: u64,

    #[serde(default = "padrao_dias_de_log")]
    dias_de_log: usize,

    /// F32.13: programas que `POST /terminais` pode abrir (nome sem pasta nem extensão).
    #[serde(default = "padrao_terminais_programas")]
    terminais_programas: Vec<String>,
}

fn padrao_porta_estado() -> u16 {
    3916
}
fn padrao_porta_gateway() -> u16 {
    zylos_contrato::gateway::PORTA_PADRAO
}
fn padrao_intervalo_saude_s() -> u64 {
    10
}
fn padrao_limite_reinicios() -> u32 {
    5
}
fn padrao_janela_reinicios_min() -> u64 {
    10
}
fn padrao_dias_de_log() -> usize {
    14
}
fn padrao_terminais_programas() -> Vec<String> {
    vec!["claude".into(), "codex".into()]
}

impl Default for DaemonConfig {
    fn default() -> Self {
        Self {
            porta_estado: padrao_porta_estado(),
            porta_gateway: padrao_porta_gateway(),
            binario_gateway: None,
            intervalo_saude_s: padrao_intervalo_saude_s(),
            limite_reinicios: padrao_limite_reinicios(),
            janela_reinicios_min: padrao_janela_reinicios_min(),
            dias_de_log: padrao_dias_de_log(),
            terminais_programas: padrao_terminais_programas(),
        }
    }
}

/// Resolve a pasta de dados: `ZYLOS_DADOS` ou `~/.zylos`.
fn pasta_dados() -> Result<PathBuf> {
    if let Ok(v) = std::env::var("ZYLOS_DADOS") {
        if !v.is_empty() {
            return Ok(PathBuf::from(v));
        }
    }
    let home = dirs::home_dir().context("não foi possível descobrir a pasta do usuário (HOME)")?;
    Ok(home.join(".zylos"))
}

/// Resolve o caminho efetivo do TOML: argumento > env > `<dados>/daemon.toml`.
fn caminho_config(cli: &Cli, dados: &Path) -> PathBuf {
    if let Some(p) = cli.config.clone() {
        return p;
    }
    if let Ok(v) = std::env::var("ZYLOS_DAEMON_CONFIG") {
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    dados.join("daemon.toml")
}

fn carregar_config(cli: &Cli, dados: &Path) -> Result<DaemonConfig> {
    let caminho = caminho_config(cli, dados);
    if !caminho.exists() {
        // arquivo ausente = padrões, sem aviso
        return Ok(DaemonConfig::default());
    }
    let texto = std::fs::read_to_string(&caminho)
        .with_context(|| format!("não consegui ler o arquivo de configuração {:?}", caminho))?;
    let cfg: DaemonConfig =
        toml::from_str(&texto).with_context(|| format!("TOML inválido em {:?}", caminho))?;
    Ok(cfg)
}

/// Resolve o binário do gateway: config > ZYLOS_GATEWAY_BIN > ao lado do exe.
fn resolver_binario_gateway(cfg: &DaemonConfig) -> Result<PathBuf> {
    if let Some(ref b) = cfg.binario_gateway {
        return Ok(b.clone());
    }
    if let Ok(v) = std::env::var("ZYLOS_GATEWAY_BIN") {
        if !v.is_empty() {
            return Ok(PathBuf::from(v));
        }
    }
    let exe = std::env::current_exe().context("não consegui descobrir o caminho do daemon")?;
    let dir = exe
        .parent()
        .context("executável do daemon sem diretório pai")?;
    let nome = if cfg!(windows) {
        "zylos-gateway.exe"
    } else {
        "zylos-gateway"
    };
    Ok(dir.join(nome))
}

// ---------------------------------------------------------------------------
// Log (tracing-appender + stderr quando em primeiro plano)
// ---------------------------------------------------------------------------

struct GuardaLog {
    // o `WorkerGuard` precisa ficar vivo enquanto houver logs
    _guard: tracing_appender::non_blocking::WorkerGuard,
}

fn configurar_log(dados: &Path, dias_de_log: usize, stderr: bool) -> Result<GuardaLog> {
    use tracing_appender::rolling::{RollingFileAppender, Rotation};

    let pasta_logs = dados.join("logs");
    std::fs::create_dir_all(&pasta_logs)
        .with_context(|| format!("não consegui criar a pasta de logs {:?}", pasta_logs))?;

    let file_appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("daemon")
        .filename_suffix("log")
        .max_log_files(dias_de_log)
        .build(&pasta_logs)
        .context("não consegui criar o appender de arquivo do daemon")?;

    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

    let filtro = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    if stderr {
        // primeiro plano: arquivo + stderr (texto legível, sem JSON)
        tracing_subscriber::fmt()
            .with_env_filter(filtro)
            .with_writer(move || {
                // multiplex: stderr + arquivo
                // usamos um wrapper simples escrevendo em ambos
                let nb = non_blocking.clone();
                DupWriter {
                    stderr: std::io::stderr(),
                    arquivo: nb,
                }
            })
            .with_ansi(true)
            .init();
    } else {
        // modo serviço: só arquivo
        tracing_subscriber::fmt()
            .with_env_filter(filtro)
            .with_writer(non_blocking)
            .with_ansi(false)
            .init();
    }

    Ok(GuardaLog { _guard: guard })
}

/// Writer que duplica a saída para stderr e para o arquivo não-bloqueante.
struct DupWriter {
    stderr: std::io::Stderr,
    arquivo: tracing_appender::non_blocking::NonBlocking,
}

impl std::io::Write for DupWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        // escreve nos dois; o tamanho reportado é o do arquivo (o principal)
        let _ = self.stderr.write(buf);
        self.arquivo.write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        let _ = self.stderr.flush();
        self.arquivo.flush()
    }
}

// ---------------------------------------------------------------------------
// Servidor local: GET /estado
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
struct RespostaEstado {
    daemon_versao: String,
    /// F62.4: se o laço do daemon travou (`null` antes de o vigia começar).
    vigia: serde_json::Value,
    #[serde(flatten)]
    supervisor: serde_json::Value,
}

static VIGIA: std::sync::OnceLock<zylos_relogio::vigia::VigiaAtivo> = std::sync::OnceLock::new();

fn vigia_json() -> serde_json::Value {
    VIGIA.get().map_or(serde_json::Value::Null, |v| {
        let r = v.relatorio();
        serde_json::json!({
            "voltas": r.voltas,
            "travamentos": r.travamentos,
            "sem_folego": r.sem_folego,
            "pior_atraso_ms": r.pior.map(|t| t.atraso.as_millis() as u64),
            "dormido_s": r.dormido.as_secs(),
        })
    })
}

/// Roteador com as rotas do daemon. Separada para testes.
fn rotas(estado: EstadoCompartilhado) -> Router {
    let base = Router::new()
        .route("/estado", get(handler_estado))
        .with_state(estado);
    match TERMINAIS.get() {
        Some(t) => base.merge(terminais_api::rotas(t.clone())),
        None => base,
    }
}

/// F32.13: os terminais vivos do daemon (montados uma vez, na subida).
static TERMINAIS: std::sync::OnceLock<terminais_api::EstadoTerminais> = std::sync::OnceLock::new();

/// Liga os terminais vivos: manifestos extras de `<dados>/terminais/manifestos/*.toml`.
fn ligar_terminais(dados: &Path, programas: Vec<String>) {
    let pasta = dados.join("terminais").join("manifestos");
    let extras = zylos_terminais::ler_pasta(&pasta).unwrap_or_else(|e| {
        warn!("manifestos de terminal ignorados: {e}");
        Vec::new()
    });
    let _ = TERMINAIS.set(terminais_api::EstadoTerminais {
        gerente: std::sync::Arc::new(zylos_terminais::Gerente::novo(extras)),
        permitidos: std::sync::Arc::new(programas),
    });
}

/// Roteador de produção, embrulhado na trava "só desta máquina".
fn app(estado: EstadoCompartilhado) -> Router {
    rotas(estado).layer(axum::middleware::from_fn(local_guard::so_desta_maquina))
}

async fn handler_estado(State(estado): State<EstadoCompartilhado>) -> Json<RespostaEstado> {
    let snap = estado.read().await.clone();
    let valor = serde_json::to_value(snap).unwrap_or_else(|_| serde_json::json!({}));
    Json(RespostaEstado {
        daemon_versao: env!("CARGO_PKG_VERSION").to_string(),
        vigia: vigia_json(),
        supervisor: valor,
    })
}

/// Toca o servidor local. Se a porta estiver ocupada, apenas avisa e devolve
/// `Ok(None)` — o supervisor é o que realmente importa.
async fn subir_servidor_local(
    porta: u16,
    estado: EstadoCompartilhado,
) -> Result<Option<tokio::task::JoinHandle<()>>> {
    let addr: SocketAddr = ([127, 0, 0, 1], porta).into();
    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(e) => {
            warn!(
                porta = porta,
                "não consegui ligar o servidor local do daemon ({}); seguindo sem ele", e
            );
            return Ok(None);
        }
    };
    info!(%addr, "servidor local do daemon no ar");
    let rota = app(estado);
    let handle = tokio::spawn(async move {
        if let Err(e) = axum::serve(listener, rota).await {
            error!("servidor local do daemon caiu: {}", e);
        }
    });
    Ok(Some(handle))
}

// ---------------------------------------------------------------------------
// Fluxo principal de `rodar`
// ---------------------------------------------------------------------------

fn montar_supervisor(cfg: &DaemonConfig, dados: &Path) -> Result<ConfigSupervisor> {
    let binario = resolver_binario_gateway(cfg)?;
    let mut s = ConfigSupervisor::padrao(binario, dados.to_path_buf());
    s.porta_preferida = cfg.porta_gateway;
    s.intervalo_saude = Duration::from_secs(cfg.intervalo_saude_s);
    s.limite_reinicios = cfg.limite_reinicios;
    s.janela_reinicios = Duration::from_secs(cfg.janela_reinicios_min * 60);
    // O anúncio fica em `dados` (o padrão do supervisor): na casa do usuário, um daemon com
    // outra `ZYLOS_DADOS` apagava o anúncio do serviço instalado e encerrava o gateway dele.
    Ok(s)
}

/// Um daemon por pasta de dados: o segundo encerraria o gateway do primeiro como se fosse
/// órfão e tomaria o anúncio dele. O sistema solta a trava quando o processo acaba; `prazo`
/// cobre o reinício, em que o anterior ainda está saindo.
async fn travar_pasta(dados: &Path, prazo: Duration) -> Result<std::fs::File> {
    std::fs::create_dir_all(dados)?;
    let caminho = dados.join("daemon.trava");
    let arquivo = std::fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&caminho)
        .with_context(|| format!("não abri {}", caminho.display()))?;
    let fim = std::time::Instant::now() + prazo;
    loop {
        match arquivo.try_lock() {
            Ok(()) => return Ok(arquivo),
            Err(std::fs::TryLockError::WouldBlock) => {
                if std::time::Instant::now() >= fim {
                    return Err(anyhow::Error::new(ErroDesfecho::novo(
                        Desfecho::Conflito,
                        format!(
                            "já há um zylos-daemon usando {}: pare o outro ou aponte \
                             ZYLOS_DADOS para outra pasta",
                            dados.display()
                        ),
                    )));
                }
                tokio::time::sleep(Duration::from_millis(250)).await;
            }
            // Disco sem suporte a trava (algumas pastas de rede): segue sem ela.
            Err(std::fs::TryLockError::Error(e)) => {
                warn!("sem trava em {}: {e}", caminho.display());
                return Ok(arquivo);
            }
        }
    }
}

/// Bloco executado pelo modo de primeiro plano e pelo `servico-windows`
/// (que cria o runtime por conta própria). Recebe um canal de parada que é
/// acionado por Ctrl+C/SIGTERM (no modo rodar) ou pelo SCM (no modo serviço).
async fn rodar_bloqueante(
    cfg_supervisor: ConfigSupervisor,
    porta_estado: u16,
    parar_rx: tokio::sync::watch::Receiver<bool>,
) -> Result<()> {
    let estado = supervisor::estado_inicial();
    // F62.4: vigia de travamento do laço do daemon (aparece em GET /estado).
    VIGIA.get_or_init(|| {
        zylos_relogio::vigia::iniciar(
            "daemon",
            std::sync::Arc::new(zylos_relogio::RelogioSistema),
            zylos_relogio::vigia::Config::default(),
        )
    });

    let _trava = travar_pasta(&cfg_supervisor.dados, Duration::from_secs(10)).await?;
    gravar_sentinela(&cfg_supervisor.dados);

    // F57.4: quem pede a parada (sinal, serviço do Windows ou o marcador em disco) aciona o
    // mesmo canal; o supervisor encerra o gateway limpo, que termina a resposta em curso.
    let (parar_tx, parar_rx_local) = tokio::sync::watch::channel(false);
    let parar_tx = std::sync::Arc::new(parar_tx);
    let repassar = {
        let parar_tx = parar_tx.clone();
        let mut parar_rx = parar_rx;
        tokio::spawn(async move {
            while !*parar_rx.borrow_and_update() {
                if parar_rx.changed().await.is_err() {
                    // Quem pedia a parada sumiu: fica só o marcador.
                    return;
                }
            }
            let _ = parar_tx.send(true);
        })
    };
    let marcador = tokio::spawn(vigiar_marcador(cfg_supervisor.dados.clone(), parar_tx));
    let parar_rx = parar_rx_local;

    let servidor = subir_servidor_local(porta_estado, estado.clone()).await?;

    // o supervisor usa o mesmo canal de parada; quando `parar` fica true,
    // ele encerra o gateway e retorna.
    // Quando `parar` vira true, o supervisor encerra o gateway limpo e devolve.
    // 63.15: sinal de vida para um serviço de fora, só se configurado.
    let vigia = match vigia::do_ambiente() {
        Ok(Some(c)) => Some(tokio::spawn(vigia::rodar(
            c,
            estado.clone(),
            parar_rx.clone(),
        ))),
        Ok(None) => None,
        Err(e) => {
            warn!("vigia do vigia desligado: {e}");
            None
        }
    };
    // C17: dois ciclos sem batimento do gateway viram um aviso na tela.
    let dados = cfg_supervisor.dados.clone();
    let sentinela = tokio::spawn(sentinela::rodar(
        sentinela::Sentinela::nova(&dados),
        estado.clone(),
        cfg_supervisor.intervalo_saude,
        parar_rx.clone(),
        |texto| {
            // Fora do laço: o programa de aviso pode levar segundos.
            let texto = texto.to_string();
            std::thread::spawn(move || avisar_na_tela(&texto));
        },
    ));
    let resultado = supervisor::rodar(cfg_supervisor, estado.clone(), parar_rx).await;
    sentinela.abort();
    let _ = sentinela.await;
    if resultado.is_err() {
        sentinela::ao_desistir(&dados, &*estado.read().await, avisar_na_tela);
    }
    if let Some(h) = vigia {
        h.abort();
    }
    if let Some(h) = servidor {
        h.abort();
    }
    repassar.abort();
    marcador.abort();
    match &resultado {
        Ok(()) => info!("zylos-daemon parou"),
        Err(e) => error!("zylos-daemon parou com erro: {e:#}"),
    }
    resultado
}

/// Mostra o aviso da sentinela, salvo com `ZYLOS_AVISO_PARADA=0`. Falhar só vai para o log.
fn avisar_na_tela(texto: &str) {
    if std::env::var("ZYLOS_AVISO_PARADA").is_ok_and(|v| v.trim() == "0") {
        return;
    }
    if let Err(e) = aviso_sistema::mostrar("Zylos parou de responder", texto) {
        warn!("sentinela: o aviso não apareceu na tela: {e}");
    }
}

/// F57.4: a cada 2 s olha `<dados>/parar-daemon`; achou, apaga e pede a parada. Um marcador
/// que sobrou de antes de subir é apagado sem parar nada.
async fn vigiar_marcador(
    dados: PathBuf,
    parar_tx: std::sync::Arc<tokio::sync::watch::Sender<bool>>,
) {
    let marcador = dados.join(zylos_contrato::instalacao::MARCADOR_PARAR);
    let _ = std::fs::remove_file(&marcador);
    let mut relogio = tokio::time::interval(std::time::Duration::from_secs(2));
    relogio.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    relogio.tick().await;
    loop {
        relogio.tick().await;
        if marcador.exists() {
            let _ = std::fs::remove_file(&marcador);
            info!("marcador de parada encontrado; terminando a resposta em curso e saindo");
            let _ = parar_tx.send(true);
            return;
        }
    }
}

/// F57.4: grava `.zylos-pasta` na pasta de dados, a prova que o desinstalador exige antes de
/// apagar a pasta. Falhar aqui só avisa.
fn gravar_sentinela(dados: &Path) {
    let sentinela = dados.join(zylos_contrato::instalacao::SENTINELA_PASTA);
    if sentinela.exists() {
        return;
    }
    let gravou = std::fs::create_dir_all(dados).and_then(|()| {
        std::fs::write(
            &sentinela,
            "Pasta de dados do zylos. Não apague este arquivo: o desinstalador só apaga pastas que o têm.\n",
        )
    });
    if let Err(e) = gravou {
        warn!("não deu para gravar {}: {e}", sentinela.display());
    }
}

async fn rodar_em_primeiro_plano(cli: &Cli) -> Result<()> {
    let dados = pasta_dados()?;
    let cfg = carregar_config(cli, &dados)?;
    let _guarda = configurar_log(&dados, cfg.dias_de_log, true)?;

    info!("zylos-daemon iniciando em primeiro plano");
    // 133: no Windows, sem console próprio, cada programa aberto daqui deixaria o dele para trás.
    if let Err(e) = zylos_processos::console::garantir_invisivel() {
        warn!("sem console invisível: {e}");
    }
    info!(pasta_dados = ?dados, "pasta de dados");

    let cfg_sup = montar_supervisor(&cfg, &dados)?;

    let (parar_tx, parar_rx) = tokio::sync::watch::channel(false);

    // dispara o sinal de parada em Ctrl+C / SIGTERM
    tokio::spawn(async move {
        crate::sinal_parada().await;
        info!("sinal de encerramento recebido");
        let _ = parar_tx.send(true);
        // Mantém o canal aberto até o processo sair.
        std::future::pending::<()>().await;
    });
    ligar_terminais(&dados, cfg.terminais_programas.clone());
    rodar_bloqueante(cfg_sup, cfg.porta_estado, parar_rx).await
}

async fn sinal_parada() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        let mut s = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("falha ao registrar SIGTERM");
        s.recv().await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

// ---------------------------------------------------------------------------
// Subcomandos de serviço
// ---------------------------------------------------------------------------

fn cmd_instalar(senha_da_entrada: bool, conta: Option<String>) -> Result<()> {
    let exe = std::env::current_exe().context("não consegui descobrir o executável do daemon")?;
    let argumentos = if cfg!(windows) {
        vec!["servico-windows".to_string()]
    } else {
        vec!["rodar".to_string()]
    };

    let senha = if senha_da_entrada {
        // Para scripts: lê uma linha da entrada padrão, sem pergunta.
        ler_linha(false)?
    } else if cfg!(windows) {
        eprint!(
            "Digite a senha da sua conta do Windows (fica guardada pelo Windows, não pelo zylos): "
        );
        let s = ler_linha(true)?;
        eprintln!();
        s
    } else {
        None
    };

    let opcoes = servico::OpcoesInstalar {
        executavel: exe,
        argumentos,
        senha_windows: senha,
        conta_windows: conta,
    };
    let frase = servico::instalar(&opcoes)?;
    println!("{}", frase);
    Ok(())
}

/// Lê uma linha da entrada padrão (sem o fim de linha). `sem_eco`: no Windows, o que se digita
/// não aparece na tela.
fn ler_linha(sem_eco: bool) -> Result<Option<String>> {
    let _eco = if sem_eco { SemEco::ligar() } else { None };
    let mut linha = String::new();
    std::io::stdin()
        .read_line(&mut linha)
        .context("não consegui ler a senha")?;
    let linha = linha.trim_end_matches(['\r', '\n']).to_string();
    Ok((!linha.is_empty()).then_some(linha))
}

/// Desliga o eco do console enquanto existir (só Windows; nos outros não faz nada).
struct SemEco {
    #[cfg(windows)]
    modo_antes: u32,
}

impl SemEco {
    #[cfg(windows)]
    #[allow(
        unsafe_code,
        reason = "FFI do console sobre o stdin do próprio processo"
    )]
    fn ligar() -> Option<Self> {
        use windows_sys::Win32::System::Console::{
            GetConsoleMode, GetStdHandle, SetConsoleMode, ENABLE_ECHO_INPUT, STD_INPUT_HANDLE,
        };
        // SAFETY: chamadas de console sobre o handle da entrada padrão do próprio processo.
        unsafe {
            let h = GetStdHandle(STD_INPUT_HANDLE);
            let mut modo = 0u32;
            if GetConsoleMode(h, &mut modo) == 0 {
                return None; // não é um console (entrada redirecionada)
            }
            SetConsoleMode(h, modo & !ENABLE_ECHO_INPUT);
            Some(Self { modo_antes: modo })
        }
    }

    #[cfg(not(windows))]
    fn ligar() -> Option<Self> {
        None
    }
}

impl Drop for SemEco {
    #[cfg(windows)]
    #[allow(
        unsafe_code,
        reason = "Drop só devolve o modo anterior do console via FFI"
    )]
    fn drop(&mut self) {
        use windows_sys::Win32::System::Console::{GetStdHandle, SetConsoleMode, STD_INPUT_HANDLE};
        // SAFETY: devolve o modo que estava antes.
        unsafe {
            SetConsoleMode(GetStdHandle(STD_INPUT_HANDLE), self.modo_antes);
        }
    }

    #[cfg(not(windows))]
    fn drop(&mut self) {}
}

fn cmd_remover() -> Result<()> {
    println!("{}", servico::remover()?);
    Ok(())
}
fn cmd_iniciar() -> Result<()> {
    println!("{}", servico::iniciar()?);
    Ok(())
}
fn cmd_parar() -> Result<()> {
    println!("{}", servico::parar()?);
    Ok(())
}

#[derive(Debug, Serialize)]
struct SaidaEstado {
    servico: servico::EstadoServico,
    supervisor: Option<serde_json::Value>,
    gateway_json: Option<serde_json::Value>,
}

async fn cmd_estado(mostrar_json: bool) -> Result<()> {
    let dados = pasta_dados()?;
    let estado_srv = servico::estado().unwrap_or_else(|e| servico::EstadoServico {
        instalado: false,
        rodando: false,
        detalhe: format!("erro ao consultar o serviço: {e}"),
    });

    // tenta descobrir a porta do daemon a partir da config (padrão 3916)
    let cli_dummy = Cli {
        config: None,
        comando: None,
    };
    let cfg = carregar_config(&cli_dummy, &dados).unwrap_or_default();
    let porta = cfg.porta_estado;

    let supervisor: Option<serde_json::Value> =
        tokio::time::timeout(Duration::from_secs(2), consultar_estado_local(porta))
            .await
            .ok()
            .flatten();

    let gateway_json: Option<serde_json::Value> = {
        std::fs::read_to_string(dados.join("gateway.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
    };

    if mostrar_json {
        let saida = SaidaEstado {
            servico: estado_srv,
            supervisor,
            gateway_json,
        };
        let txt = serde_json::to_string_pretty(&saida).context("falha ao serializar o estado")?;
        println!("{}", txt);
    } else {
        println!(
            "Serviço: instalado={}, rodando={} ({})",
            estado_srv.instalado, estado_srv.rodando, estado_srv.detalhe
        );
        match &supervisor {
            Some(v) => println!("Supervisor (via GET /estado): {}", v),
            None => println!("Supervisor: daemon não respondeu em 127.0.0.1:{porta} (timeout 2s)"),
        }
        match &gateway_json {
            Some(v) => println!("gateway.json: {}", v),
            None => println!("gateway.json: ausente ou inválido"),
        }
    }
    Ok(())
}

async fn consultar_estado_local(porta: u16) -> Option<serde_json::Value> {
    let url = format!("http://127.0.0.1:{porta}/estado");
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(2))
        .build()
        .ok()?;
    let resp = client.get(&url).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    resp.json::<serde_json::Value>().await.ok()
}

// ---------------------------------------------------------------------------
// main
// ---------------------------------------------------------------------------

/// Corpo do serviço do Windows: o SCM chama numa thread própria e manda o sinal de parada.
#[cfg(windows)]
fn rodar_servico_windows(parar_rx: tokio::sync::watch::Receiver<bool>) -> Result<()> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("não deu para criar o runtime do serviço")?;
    rt.block_on(async move {
        let cli = Cli::parse();
        let dados = pasta_dados()?;
        let cfg = carregar_config(&cli, &dados)?;
        let _guarda = configurar_log(&dados, cfg.dias_de_log, false)?;
        info!("zylos-daemon iniciando como serviço do Windows");
        let cfg_sup = montar_supervisor(&cfg, &dados)?;
        ligar_terminais(&dados, cfg.terminais_programas.clone());
        rodar_bloqueante(cfg_sup, cfg.porta_estado, parar_rx).await
    })
}

fn runtime() -> Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("não deu para criar o runtime")
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let cmd = cli.comando.clone().unwrap_or(Comando::Rodar);

    match cmd {
        Comando::Rodar => {
            if let Err(e) = runtime()?.block_on(rodar_em_primeiro_plano(&cli)) {
                eprintln!("zylos-daemon: {e:#}");
                std::process::exit(Desfecho::de_erro(&e).codigo());
            }
        }
        Comando::ServicoWindows => {
            #[cfg(windows)]
            servico_windows::rodar_como_servico(rodar_servico_windows)?;
            #[cfg(not(windows))]
            anyhow::bail!("o subcomando `servico-windows` só existe no Windows");
        }
        Comando::Instalar {
            senha_da_entrada,
            conta,
        } => cmd_instalar(senha_da_entrada, conta)?,
        Comando::Remover => cmd_remover()?,
        Comando::Iniciar => cmd_iniciar()?,
        Comando::Parar => cmd_parar()?,
        Comando::Estado { json } => runtime()?.block_on(cmd_estado(json))?,
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Testes
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    #[tokio::test]
    async fn marcador_pede_a_parada_e_some() {
        let tmp = tempfile::tempdir().unwrap();
        let marcador = tmp.path().join(zylos_contrato::instalacao::MARCADOR_PARAR);
        std::fs::write(&marcador, "velho").unwrap();
        let (tx, mut rx) = tokio::sync::watch::channel(false);
        tokio::spawn(vigiar_marcador(
            tmp.path().to_path_buf(),
            std::sync::Arc::new(tx),
        ));
        // O velho some sem parar nada.
        tokio::time::sleep(std::time::Duration::from_millis(2500)).await;
        assert!(!marcador.exists());
        assert!(!*rx.borrow());
        std::fs::write(&marcador, "").unwrap();
        tokio::time::timeout(std::time::Duration::from_secs(5), rx.wait_for(|v| *v))
            .await
            .expect("o marcador não parou o daemon em 5 s")
            .unwrap();
        assert!(!marcador.exists());
    }

    #[test]
    fn sentinela_e_gravada_uma_vez() {
        let tmp = tempfile::tempdir().unwrap();
        let dados = tmp.path().join(".zylos");
        gravar_sentinela(&dados);
        let s = dados.join(zylos_contrato::instalacao::SENTINELA_PASTA);
        std::fs::write(&s, "meu").unwrap();
        gravar_sentinela(&dados);
        assert_eq!(std::fs::read_to_string(&s).unwrap(), "meu");
    }

    /// Dois serviços com pastas de dados diferentes não dividem o anúncio.
    #[test]
    fn anuncio_fica_na_pasta_de_dados() {
        let tmp = tempfile::tempdir().unwrap();
        let binario = tmp.path().join("zylos-gateway");
        std::fs::write(&binario, "").unwrap();
        let cfg = DaemonConfig {
            binario_gateway: Some(binario),
            ..Default::default()
        };
        for pasta in ["instalado", "teste"] {
            let dados = tmp.path().join(pasta);
            let s = montar_supervisor(&cfg, &dados).unwrap();
            assert_eq!(s.arquivo_anuncio, dados.join("gateway.json"));
        }
    }

    #[tokio::test]
    async fn uma_pasta_de_dados_tem_um_daemon_so() {
        let tmp = tempfile::tempdir().unwrap();
        let curto = Duration::from_millis(300);
        let primeiro = travar_pasta(tmp.path(), curto).await.unwrap();
        let e = travar_pasta(tmp.path(), curto).await.unwrap_err();
        assert!(e.to_string().contains("já há um zylos-daemon"), "{e}");
        assert_eq!(Desfecho::de_erro(&e), Desfecho::Conflito);
        travar_pasta(&tmp.path().join("outra"), curto)
            .await
            .unwrap();
        drop(primeiro);
        travar_pasta(tmp.path(), curto).await.unwrap();
    }

    fn estado_vazio() -> EstadoCompartilhado {
        supervisor::estado_inicial()
    }

    // --- parse da CLI ---

    #[test]
    fn cli_sem_subcomando_e_rodar() {
        let cli = Cli::try_parse_from(["zylos-daemon"]).unwrap();
        assert!(
            cli.comando.is_none(),
            "sem subcomando vira None, tratado como Rodar no main"
        );
    }

    #[test]
    fn cli_rodar_explicito() {
        let cli = Cli::try_parse_from(["zylos-daemon", "rodar"]).unwrap();
        matches!(cli.comando, Some(Comando::Rodar));
    }

    #[test]
    fn cli_instalar_com_senha_da_entrada() {
        let cli = Cli::try_parse_from(["zylos-daemon", "instalar", "--senha-da-entrada"]).unwrap();
        match cli.comando {
            Some(Comando::Instalar {
                senha_da_entrada, ..
            }) => assert!(senha_da_entrada),
            other => panic!("esperado Instalar, veio {other:?}"),
        }
    }

    #[test]
    fn cli_estado_json() {
        let cli = Cli::try_parse_from(["zylos-daemon", "estado", "--json"]).unwrap();
        match cli.comando {
            Some(Comando::Estado { json }) => assert!(json),
            other => panic!("esperado Estado, veio {other:?}"),
        }
    }

    // --- config TOML parcial ---

    #[test]
    fn config_toml_parcial_preenche_padroes() {
        let texto = r#"
            porta_estado = 4000
            limite_reinicios = 9
        "#;
        let cfg: DaemonConfig = toml::from_str(texto).unwrap();
        assert_eq!(cfg.porta_estado, 4000);
        assert_eq!(cfg.limite_reinicios, 9);
        assert_eq!(cfg.porta_gateway, padrao_porta_gateway());
        assert_eq!(cfg.intervalo_saude_s, padrao_intervalo_saude_s());
        assert_eq!(cfg.janela_reinicios_min, padrao_janela_reinicios_min());
        assert_eq!(cfg.dias_de_log, padrao_dias_de_log());
        assert!(cfg.binario_gateway.is_none());
    }

    #[test]
    fn config_vazia_usa_padroes() {
        let cfg: DaemonConfig = toml::from_str("").unwrap();
        assert_eq!(cfg.porta_estado, padrao_porta_estado());
        assert_eq!(cfg.porta_gateway, padrao_porta_gateway());
    }

    // --- servidor local: GET /estado e a trava "só desta máquina" ---

    async fn status(metodo: &str, caminho: &str, cabecalhos: &[(&str, &str)]) -> StatusCode {
        let estado = estado_vazio();
        let mut req = Request::builder().method(metodo).uri(caminho);
        for (k, v) in cabecalhos {
            req = req.header(*k, *v);
        }
        let corpo = if metodo == "POST" {
            Body::from(r#"{"tipo":"teste"}"#)
        } else {
            Body::empty()
        };
        app(estado)
            .oneshot(req.body(corpo).unwrap())
            .await
            .unwrap()
            .status()
    }

    const JSON: (&str, &str) = ("content-type", "application/json");

    #[tokio::test]
    async fn get_estado_local_sem_origin_passa() {
        let s = status("GET", "/estado", &[("host", "127.0.0.1:3916")]).await;
        assert_eq!(s, StatusCode::OK);
    }

    #[tokio::test]
    async fn post_estado_e_recusado_com_405_ou_403() {
        let s = status("POST", "/estado", &[("host", "127.0.0.1:3916"), JSON]).await;
        assert!(
            s == StatusCode::METHOD_NOT_ALLOWED || s == StatusCode::FORBIDDEN,
            "POST /estado deveria ser 405 ou 403, veio {s}"
        );
    }

    #[tokio::test]
    async fn get_estado_com_origin_de_fora_e_recusado() {
        let s = status(
            "GET",
            "/estado",
            &[
                ("host", "127.0.0.1:3916"),
                ("origin", "https://evil.example"),
            ],
        )
        .await;
        assert_eq!(s, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn get_estado_com_origin_null_e_recusado() {
        let s = status(
            "GET",
            "/estado",
            &[("host", "127.0.0.1:3916"), ("origin", "null")],
        )
        .await;
        assert_eq!(s, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn dns_rebinding_recusa_estado() {
        let s = status("GET", "/estado", &[("host", "evil.example:3916")]).await;
        assert_eq!(s, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn uri_absoluta_de_fora_sem_host_e_recusada() {
        let estado = estado_vazio();
        let req = Request::builder()
            .method("GET")
            .uri("http://evil.example:3916/estado")
            .body(Body::empty())
            .unwrap();
        let s = app(estado).oneshot(req).await.unwrap().status();
        assert_eq!(s, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn cabecalho_host_nao_utf8_e_recusado() {
        use axum::http::HeaderValue;
        let estado = estado_vazio();
        let req = Request::builder()
            .method("GET")
            .uri("/estado")
            .header("host", HeaderValue::from_bytes(b"127.0.0.1\xff").unwrap())
            .body(Body::empty())
            .unwrap();
        let s = app(estado).oneshot(req).await.unwrap().status();
        assert_eq!(s, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn sem_host_nem_autoridade_nao_e_navegador_e_passa() {
        let estado = estado_vazio();
        let req = Request::builder()
            .method("GET")
            .uri("/estado")
            .body(Body::empty())
            .unwrap();
        let s = app(estado).oneshot(req).await.unwrap().status();
        assert_eq!(s, StatusCode::OK);
    }

    #[tokio::test]
    async fn cliente_local_sem_origin_continua_passando() {
        let s = status("GET", "/estado", &[("host", "127.0.0.1:3916")]).await;
        assert_eq!(s, StatusCode::OK);
    }

    #[tokio::test]
    async fn origem_local_passa() {
        let s = status(
            "GET",
            "/estado",
            &[
                ("host", "127.0.0.1:3916"),
                ("origin", "http://localhost:3001"),
            ],
        )
        .await;
        assert_eq!(s, StatusCode::OK);
    }

    // rotas antigas devem devolver 404
    #[tokio::test]
    async fn agents_e_soar_devolvem_404() {
        for caminho in ["/agents", "/soar/events", "/soar/playbooks"] {
            let s = status("GET", caminho, &[("host", "127.0.0.1:3916")]).await;
            // a trava pode bater antes (FORBIDDEN) se host/origin estiverem ruins;
            // aqui host é local, então esperamos NOT_FOUND.
            assert_eq!(s, StatusCode::NOT_FOUND, "rota {caminho} não virou 404");
        }
    }

    // --- resposta de /estado traz daemon_versao ---
    #[tokio::test]
    async fn resposta_estado_tem_daemon_versao() {
        let estado = estado_vazio();
        let req = Request::builder()
            .method("GET")
            .uri("/estado")
            .header("host", "127.0.0.1:3916")
            .body(Body::empty())
            .unwrap();
        let resp = app(estado).oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(resp.into_body(), 1024 * 1024)
            .await
            .unwrap();
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert!(
            v.get("daemon_versao").is_some(),
            "faltou daemon_versao: {v}"
        );
        assert!(!v["daemon_versao"].as_str().unwrap().is_empty());
    }
}
