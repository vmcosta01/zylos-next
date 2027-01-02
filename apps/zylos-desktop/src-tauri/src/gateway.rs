//! Ciclo de vida do gateway que o desktop usa (F19.A3 e F19.A4).
//!
//! Dois jeitos de ter um gateway:
//!
//! - **Embutido**: o desktop sobe o binário `zylos-gateway` que vem no instalador, numa porta
//!   livre só de `127.0.0.1`, com a pasta de dados como diretório de trabalho. Lê stdout e
//!   stderr para o log, espera `GET /api/v1/health` responder (20 s), reinicia sozinho com
//!   espera exponencial (1, 2, 4, 8, 30 s) quando o processo cai e avisa depois de 3 quedas
//!   seguidas. Ao sair, pede o encerramento limpo e só mata depois de 10 s. No Windows o
//!   processo nasce sem console e preso a um Job Object com `KILL_ON_JOB_CLOSE`, e no Linux
//!   com `PR_SET_PDEATHSIG`: se o desktop travar ou for morto, o gateway vai junto.
//! - **Externo**: um gateway que já roda (serviço do F20, servidor, outro computador). O desktop
//!   só confere a saúde dele e nunca o encerra.
//!
//! Nenhum lock atravessa um `.await`: a situação fica num `std::sync::RwLock` lido e escrito
//! em trechos curtos, e o processo filho pertence só à tarefa supervisora.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::{broadcast, mpsc, oneshot};

use crate::config::PORTA_INICIAL;

/// Linhas de log do gateway guardadas em memória (a tela de erro mostra o fim).
const LINHAS_EM_MEMORIA: usize = 2000;

/// Em que pé está o gateway.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Fase {
    Iniciando,
    Pronto,
    /// Caiu e vai subir de novo depois da espera.
    Reiniciando,
    /// Não subiu (binário faltando, porta, banco, antivírus...). Espera "tentar de novo".
    Falhou,
    Encerrado,
}

/// O que a interface e a bandeja precisam saber.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Situacao {
    pub fase: Fase,
    pub url: String,
    pub embutido: bool,
    pub pid: Option<u32>,
    /// Causa legível da falha ou da queda.
    pub mensagem: Option<String>,
    /// Quedas seguidas depois de ter ficado pronto.
    pub quedas_seguidas: u32,
    /// Instante (segundos Unix) em que ficou pronto pela última vez.
    pub pronto_desde: Option<u64>,
}

/// Avisos para a bandeja e as notificações.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Aviso {
    Pronto,
    /// O gateway caiu `n` vezes seguidas (a partir de 3).
    QuedasRepetidas(u32),
    Falhou(String),
    /// Ficou pronto, mas parou de responder ao health.
    SemSinal(String),
    /// Voltou a responder depois de um `SemSinal`.
    SinalVoltou,
}

/// De onde vem o gateway.
#[derive(Debug, Clone)]
pub enum Origem {
    Embutido {
        binario: PathBuf,
        porta: u16,
        /// Diretório de trabalho e `ZYLOS_DADOS` do gateway.
        dados: PathBuf,
        /// Pasta dos logs (`gateway-AAAA-MM-DD.log`, 19.E4).
        logs: PathBuf,
    },
    Externo {
        url: String,
    },
}

impl Origem {
    pub fn url(&self) -> String {
        match self {
            Origem::Embutido { porta, .. } => format!("http://127.0.0.1:{porta}"),
            Origem::Externo { url } => url.trim_end_matches('/').to_string(),
        }
    }
}

/// Checagens seguidas sem resposta antes de avisar que o gateway calou.
const CICLOS_SEM_SINAL: u32 = 2;

/// Prazos do supervisor. O padrão é o do plano; os testes encurtam.
#[derive(Debug, Clone)]
pub struct Opcoes {
    /// Quanto esperar `GET /api/v1/health` responder depois de subir o processo.
    pub prazo_partida: Duration,
    /// Esperas entre quedas seguidas (a última se repete).
    pub esperas: Vec<Duration>,
    /// Partidas seguidas que falham antes de desistir e mostrar a tela de erro.
    pub maximo_falhas_partida: u32,
    /// Quanto esperar o encerramento limpo antes de matar.
    pub prazo_encerrar: Duration,
    /// Uma queda depois de tanto tempo pronto zera a contagem de quedas seguidas.
    pub zera_quedas_apos: Duration,
    /// Intervalo da checagem de saúde de um gateway externo.
    pub intervalo_externo: Duration,
    /// Intervalo da checagem de saúde do gateway embutido depois de pronto.
    pub intervalo_sinal: Duration,
    /// Versão do gateway embutido (a do pacote do app): quando muda, os bancos são copiados antes.
    pub versao_gateway: String,
}

impl Default for Opcoes {
    fn default() -> Self {
        Self {
            prazo_partida: Duration::from_secs(20),
            esperas: [1, 2, 4, 8, 30].map(Duration::from_secs).to_vec(),
            maximo_falhas_partida: 3,
            prazo_encerrar: Duration::from_secs(10),
            zera_quedas_apos: Duration::from_secs(60),
            intervalo_externo: Duration::from_secs(5),
            intervalo_sinal: Duration::from_secs(10),
            versao_gateway: env!("CARGO_PKG_VERSION").to_string(),
        }
    }
}

impl Opcoes {
    /// Espera antes da `n`-ésima nova tentativa (n começa em 1).
    pub fn espera(&self, n: u32) -> Duration {
        let i = (n.max(1) as usize - 1).min(self.esperas.len().saturating_sub(1));
        self.esperas
            .get(i)
            .copied()
            .unwrap_or(Duration::from_secs(1))
    }
}

enum Comando {
    Reiniciar,
    Encerrar(oneshot::Sender<()>),
}

/// Controle do gateway, compartilhado entre comandos, bandeja e janela.
pub struct GatewayControle {
    origem: Origem,
    opcoes: Opcoes,
    http: reqwest::Client,
    situacao: RwLock<Situacao>,
    log: Arc<Mutex<VecDeque<String>>>,
    comandos: mpsc::UnboundedSender<Comando>,
    avisos: broadcast::Sender<Aviso>,
    /// Variáveis extras do processo do gateway embutido (chaves vindas do cofre do sistema,
    /// 19.B9). Valem a partir da próxima partida.
    ambiente: RwLock<Vec<(String, String)>>,
    /// Token do processo (19.D3): novo a cada partida do app, só no gateway embutido. O
    /// gateway recusa qualquer pedido sem ele, menos a saúde.
    token: Option<String>,
    /// Segredo da janela de aprovação de PR (F37.1): novo a cada partida do app, só no
    /// embutido. Vai ao gateway em [`VAR_SEGREDO_JANELA`], que o lê e apaga do próprio
    /// ambiente. Nunca vai para log.
    segredo_janela: Option<String>,
}

/// Variável que leva o token do processo ao gateway embutido.
pub const VAR_TOKEN: &str = "ZYLOS_TOKEN_PROCESSO";

/// Variável que leva o segredo da janela de aprovação de PR ao gateway embutido.
pub const VAR_SEGREDO_JANELA: &str = "ZYLOS_PRS_SEGREDO_JANELA";

/// 32 bytes aleatórios em hexadecimal (64 caracteres).
pub fn novo_token() -> String {
    use rand::RngCore;
    let mut b = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut b);
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn agora_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl GatewayControle {
    /// Cria o controle e já põe a tarefa supervisora para rodar.
    pub fn iniciar(origem: Origem, opcoes: Opcoes, http: reqwest::Client) -> Arc<Self> {
        Self::iniciar_com_ambiente(origem, opcoes, http, Vec::new())
    }

    /// Como [`Self::iniciar`], com variáveis extras para o processo do gateway embutido.
    pub fn iniciar_com_ambiente(
        origem: Origem,
        opcoes: Opcoes,
        http: reqwest::Client,
        ambiente: Vec<(String, String)>,
    ) -> Arc<Self> {
        let (tx, rx) = mpsc::unbounded_channel();
        let (avisos, _) = broadcast::channel(32);
        let embutido = matches!(origem, Origem::Embutido { .. });
        let controle = Arc::new(Self {
            situacao: RwLock::new(Situacao {
                fase: Fase::Iniciando,
                url: origem.url(),
                embutido,
                pid: None,
                mensagem: None,
                quedas_seguidas: 0,
                pronto_desde: None,
            }),
            origem,
            opcoes,
            http,
            log: Arc::new(Mutex::new(VecDeque::with_capacity(256))),
            comandos: tx,
            avisos,
            ambiente: RwLock::new(ambiente),
            token: embutido.then(novo_token),
            segredo_janela: embutido.then(novo_token),
        });
        let c = controle.clone();
        tauri::async_runtime::spawn(async move {
            if embutido {
                c.supervisionar_embutido(rx).await
            } else {
                c.supervisionar_externo(rx).await
            }
        });
        controle
    }

    /// Token que o cockpit e o próprio desktop mandam ao gateway embutido. `None` no externo.
    pub fn token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    /// Segredo que a janela de aprovação de PR manda ao gateway embutido. `None` no externo.
    pub fn segredo_janela(&self) -> Option<&str> {
        self.segredo_janela.as_deref()
    }

    /// Troca as variáveis extras (valem na próxima partida; chame [`Self::reiniciar`]).
    pub fn trocar_ambiente(&self, ambiente: Vec<(String, String)>) {
        if let Ok(mut a) = self.ambiente.write() {
            *a = ambiente;
        }
    }

    pub fn situacao(&self) -> Situacao {
        self.situacao.read().map(|s| s.clone()).unwrap_or_else(|e| {
            // Um pânico com o lock na mão não pode travar a interface.
            e.into_inner().clone()
        })
    }

    pub fn url(&self) -> String {
        self.origem.url()
    }

    pub fn assinar_avisos(&self) -> broadcast::Receiver<Aviso> {
        self.avisos.subscribe()
    }

    /// As últimas `n` linhas do log do gateway.
    pub fn log_final(&self, n: usize) -> Vec<String> {
        let log = self.log.lock().unwrap_or_else(|e| e.into_inner());
        let inicio = log.len().saturating_sub(n);
        log.iter().skip(inicio).cloned().collect()
    }

    /// Pede para subir de novo (botão "Tentar de novo", ou troca de configuração).
    pub fn reiniciar(&self) {
        // Já marca "reiniciando": o gateway antigo pode levar segundos para encerrar e, enquanto
        // isso, quem espera a volta (o assistente depois de guardar uma chave) não pode achar
        // que o pronto antigo é o novo.
        self.atualizar(|s| {
            if s.fase == Fase::Pronto {
                s.fase = Fase::Reiniciando;
                s.mensagem = Some("aplicando a configuração nova".into());
            }
        });
        let _ = self.comandos.send(Comando::Reiniciar);
    }

    /// Encerra o gateway embutido (limpo; mata depois do prazo) e espera terminar.
    /// Num gateway externo não faz nada além de parar de supervisionar.
    pub async fn encerrar(&self) {
        let (tx, rx) = oneshot::channel();
        if self.comandos.send(Comando::Encerrar(tx)).is_ok() {
            let _ = rx.await;
        }
    }

    fn atualizar(&self, f: impl FnOnce(&mut Situacao)) {
        let mut s = self.situacao.write().unwrap_or_else(|e| e.into_inner());
        f(&mut s);
    }

    fn avisar(&self, a: Aviso) {
        let _ = self.avisos.send(a);
    }

    fn anotar(&self, linha: String) {
        tracing::info!(target: "zylos_desktop::gateway", "{linha}");
        guardar(&self.log, linha);
    }

    /// `GET /api/v1/health` respondeu 2xx.
    pub async fn saudavel(&self) -> bool {
        saudavel(&self.http, &self.url()).await
    }

    async fn supervisionar_externo(self: Arc<Self>, mut rx: mpsc::UnboundedReceiver<Comando>) {
        let mut perdidas = 0u32;
        loop {
            let ok = self.saudavel().await;
            let antes = self.situacao().fase;
            perdidas = if ok { 0 } else { perdidas + 1 };
            // Uma checagem perdida pode ser só lentidão: quem estava pronto cai na segunda.
            let calou = !ok && antes == Fase::Pronto;
            if !calou || perdidas >= CICLOS_SEM_SINAL {
                self.atualizar(|s| {
                    if ok {
                        if s.fase != Fase::Pronto {
                            s.pronto_desde = Some(agora_unix());
                        }
                        s.fase = Fase::Pronto;
                        s.mensagem = None;
                    } else {
                        s.fase = Fase::Falhou;
                        s.mensagem = Some(format!("o gateway em {} não responde", s.url));
                    }
                });
                let mensagem = || self.situacao().mensagem.unwrap_or_default();
                match (antes, ok) {
                    (Fase::Pronto, true) | (Fase::Falhou, false) => {}
                    (_, true) => self.avisar(Aviso::Pronto),
                    (Fase::Pronto, false) => self.avisar(Aviso::SemSinal(mensagem())),
                    (_, false) => self.avisar(Aviso::Falhou(mensagem())),
                }
            }
            tokio::select! {
                _ = tokio::time::sleep(self.opcoes.intervalo_externo) => {}
                c = rx.recv() => match c {
                    Some(Comando::Reiniciar) => {}
                    Some(Comando::Encerrar(tx)) => {
                        self.atualizar(|s| s.fase = Fase::Encerrado);
                        let _ = tx.send(());
                        return;
                    }
                    None => return,
                }
            }
        }
    }

    async fn supervisionar_embutido(self: Arc<Self>, mut rx: mpsc::UnboundedReceiver<Comando>) {
        let Origem::Embutido {
            binario,
            porta,
            dados,
            logs,
        } = self.origem.clone()
        else {
            return;
        };
        let escritor = crate::logs::ArquivoDiario::novo(logs, "gateway");
        let mut falhas_partida = 0u32;
        let mut quedas = 0u32;
        let versao = self.opcoes.versao_gateway.clone();
        let mut copia = self.copiar_antes(&dados, &versao);

        loop {
            self.atualizar(|s| {
                s.fase = Fase::Iniciando;
                s.pid = None;
            });

            let resultado = match self.lancar(&binario, porta, &dados, &escritor) {
                Ok(filho) => self.esperar_pronto(filho, &mut rx).await,
                Err(msg) => Partida::NaoSubiu(msg),
            };

            match resultado {
                Partida::Pronto(filho) => {
                    let filho = *filho;
                    falhas_partida = 0;
                    let pid = filho.id();
                    if let Err(e) = crate::backup_gateway::confirmar(&dados, &versao) {
                        self.anotar(format!("[desktop] não deu para anotar a versão: {e}"));
                    }
                    copia = None;
                    self.atualizar(|s| {
                        s.fase = Fase::Pronto;
                        s.pid = pid;
                        s.mensagem = None;
                        s.quedas_seguidas = quedas;
                        s.pronto_desde = Some(agora_unix());
                    });
                    self.anotar(format!(
                        "[desktop] gateway pronto (pid {pid:?}, porta {porta})"
                    ));
                    self.avisar(Aviso::Pronto);
                    match self.vigiar(filho, &mut rx).await {
                        Fim::Caiu { status, durou } => {
                            if durou >= self.opcoes.zera_quedas_apos {
                                quedas = 0;
                            }
                            quedas += 1;
                            let msg = format!("o gateway parou sozinho ({status})");
                            self.anotar(format!("[desktop] {msg}; queda {quedas} seguida"));
                            self.atualizar(|s| {
                                s.fase = Fase::Reiniciando;
                                s.pid = None;
                                s.mensagem = Some(msg);
                                s.quedas_seguidas = quedas;
                            });
                            if quedas >= 3 {
                                self.avisar(Aviso::QuedasRepetidas(quedas));
                            }
                            if !self.esperar(self.opcoes.espera(quedas), &mut rx).await {
                                return;
                            }
                        }
                        Fim::Reiniciar => {
                            quedas = 0;
                        }
                        Fim::Encerrar(tx) => {
                            self.atualizar(|s| {
                                s.fase = Fase::Encerrado;
                                s.pid = None;
                            });
                            let _ = tx.send(());
                            return;
                        }
                    }
                }
                Partida::NaoSubiu(msg) => {
                    falhas_partida += 1;
                    self.anotar(format!("[desktop] {msg}"));
                    // Binário faltando não melhora tentando de novo.
                    let desistir =
                        falhas_partida >= self.opcoes.maximo_falhas_partida || !binario.exists();
                    if desistir {
                        let msg = match copia.take() {
                            Some(c) => self.restaurar_copia(&dados, &c, msg),
                            None => msg,
                        };
                        self.atualizar(|s| {
                            s.fase = Fase::Falhou;
                            s.pid = None;
                            s.mensagem = Some(msg.clone());
                        });
                        self.avisar(Aviso::Falhou(msg));
                        // Fica parado até "tentar de novo" ou sair.
                        match rx.recv().await {
                            Some(Comando::Reiniciar) => {
                                falhas_partida = 0;
                                quedas = 0;
                                copia = self.copiar_antes(&dados, &versao);
                            }
                            Some(Comando::Encerrar(tx)) => {
                                self.atualizar(|s| s.fase = Fase::Encerrado);
                                let _ = tx.send(());
                                return;
                            }
                            None => return,
                        }
                    } else {
                        self.atualizar(|s| {
                            s.fase = Fase::Reiniciando;
                            s.mensagem = Some(msg);
                        });
                        if !self
                            .esperar(self.opcoes.espera(falhas_partida), &mut rx)
                            .await
                        {
                            return;
                        }
                    }
                }
                Partida::Reiniciar => {
                    falhas_partida = 0;
                    quedas = 0;
                }
                Partida::Encerrar(tx) => {
                    self.atualizar(|s| {
                        s.fase = Fase::Encerrado;
                        s.pid = None;
                    });
                    let _ = tx.send(());
                    return;
                }
            }
        }
    }

    /// Copia os bancos se a versão do gateway mudou desde a última partida boa (19.E2).
    fn copiar_antes(&self, dados: &Path, versao: &str) -> Option<crate::backup_gateway::Copia> {
        match crate::backup_gateway::preparar(dados, versao, agora_unix()) {
            Ok(Some(c)) => {
                self.anotar(format!(
                    "[desktop] gateway mudou de {} para {versao}; bancos copiados em {}",
                    c.versao_anterior,
                    c.pasta.display()
                ));
                Some(c)
            }
            Ok(None) => None,
            Err(e) => {
                self.anotar(format!(
                    "[desktop] não deu para copiar os bancos antes da versão {versao}: {e}"
                ));
                None
            }
        }
    }

    /// A versão nova não subiu: devolve os bancos da cópia e diz isso na mensagem.
    fn restaurar_copia(
        &self,
        dados: &Path,
        c: &crate::backup_gateway::Copia,
        msg: String,
    ) -> String {
        match crate::backup_gateway::restaurar(dados, c) {
            Ok(()) => {
                self.anotar(format!(
                    "[desktop] bancos restaurados de {}",
                    c.pasta.display()
                ));
                format!(
                    "{msg}. Os dados voltaram para a cópia de antes da atualização (versão {}); \
                     reinstale essa versão ou tente de novo",
                    c.versao_anterior
                )
            }
            Err(e) => format!(
                "{msg}. A cópia dos dados de antes da atualização está em {} (não deu para \
                 restaurar sozinho: {e})",
                c.pasta.display()
            ),
        }
    }

    /// Espera `d` atendendo comandos. `false` = foi pedido para encerrar (já respondido).
    async fn esperar(&self, d: Duration, rx: &mut mpsc::UnboundedReceiver<Comando>) -> bool {
        tokio::select! {
            _ = tokio::time::sleep(d) => true,
            c = rx.recv() => match c {
                Some(Comando::Reiniciar) => true,
                Some(Comando::Encerrar(tx)) => {
                    self.atualizar(|s| s.fase = Fase::Encerrado);
                    let _ = tx.send(());
                    false
                }
                None => false,
            }
        }
    }

    fn lancar(
        &self,
        binario: &Path,
        porta: u16,
        dados: &Path,
        escritor: &Arc<crate::logs::ArquivoDiario>,
    ) -> Result<Child, String> {
        if !binario.exists() {
            return Err(format!(
                "o gateway embutido não foi encontrado em {}",
                binario.display()
            ));
        }
        // O gateway grava `data/memory.db` relativo ao diretório de trabalho.
        let _ = std::fs::create_dir_all(dados.join("data"));
        let mut cmd = Command::new(binario);
        cmd.current_dir(dados)
            .env("ZYLOS_LISTEN", format!("127.0.0.1:{porta}"))
            .env("ZYLOS_EMBEDDED", "1")
            .env("ZYLOS_SUPERVISIONADO", "1")
            .env("ZYLOS_DADOS", dados)
            // O cockpit vem do próprio Tauri; o gateway não precisa servir arquivos.
            .env("ZYLOS_COCKPIT_DIR", "")
            // Encerramento curto: o desktop espera o gateway sair antes de fechar.
            .env("ZYLOS_SHUTDOWN_TIMEOUT_SECS", "2")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .kill_on_drop(true);
        if let Ok(extra) = self.ambiente.read() {
            cmd.envs(extra.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        }
        if let Some(t) = &self.token {
            // O token do processo é a autenticação do embutido; um JWT herdado do ambiente
            // da pessoa faria o gateway recusar o próprio cockpit.
            cmd.env(VAR_TOKEN, t).env_remove("ZYLOS_AUTH_SECRET");
        }
        if let Some(s) = &self.segredo_janela {
            cmd.env(VAR_SEGREDO_JANELA, s);
        }
        sistema::preparar(&mut cmd);

        let mut filho = cmd
            .spawn()
            .map_err(|e| format!("não deu para iniciar {}: {e}", binario.display()))?;
        sistema::depois_de_criar(&filho);
        self.anotar(format!(
            "[desktop] gateway iniciado: {} (pid {:?}, porta {porta})",
            binario.display(),
            filho.id()
        ));

        let (tx, mut rx) = mpsc::unbounded_channel::<String>();
        if let Some(out) = filho.stdout.take() {
            let tx = tx.clone();
            tauri::async_runtime::spawn(async move {
                let mut linhas = BufReader::new(out).lines();
                while let Ok(Some(l)) = linhas.next_line().await {
                    let _ = tx.send(l);
                }
            });
        }
        if let Some(err) = filho.stderr.take() {
            tauri::async_runtime::spawn(async move {
                let mut linhas = BufReader::new(err).lines();
                while let Ok(Some(l)) = linhas.next_line().await {
                    let _ = tx.send(l);
                }
            });
        }
        let escritor = escritor.clone();
        let log = self.log.clone();
        tauri::async_runtime::spawn(async move {
            while let Some(l) = rx.recv().await {
                escritor.linha(&l);
                guardar(&log, l);
            }
        });
        Ok(filho)
    }

    /// Espera a saúde responder, o processo morrer ou chegar um comando.
    async fn esperar_pronto(
        &self,
        mut filho: Child,
        rx: &mut mpsc::UnboundedReceiver<Comando>,
    ) -> Partida {
        let limite = Instant::now() + self.opcoes.prazo_partida;
        loop {
            if self.saudavel().await {
                return Partida::Pronto(Box::new(filho));
            }
            if let Ok(Some(status)) = filho.try_wait() {
                return Partida::NaoSubiu(format!(
                    "o gateway fechou logo ao iniciar ({status}); veja o fim do log"
                ));
            }
            if Instant::now() >= limite {
                let _ = filho.kill().await;
                return Partida::NaoSubiu(format!(
                    "o gateway não respondeu em {} s em {}",
                    self.opcoes.prazo_partida.as_secs(),
                    self.url()
                ));
            }
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_millis(250)) => {}
                c = rx.recv() => match c {
                    Some(Comando::Reiniciar) => {
                        self.parar_filho(filho).await;
                        return Partida::Reiniciar;
                    }
                    Some(Comando::Encerrar(tx)) => {
                        self.parar_filho(filho).await;
                        return Partida::Encerrar(tx);
                    }
                    None => {
                        self.parar_filho(filho).await;
                        return Partida::Encerrar(oneshot::channel().0);
                    }
                }
            }
        }
    }

    /// Acompanha o processo pronto até ele cair ou chegar um comando.
    async fn vigiar(&self, mut filho: Child, rx: &mut mpsc::UnboundedReceiver<Comando>) -> Fim {
        let inicio = Instant::now();
        tokio::select! {
            st = filho.wait() => Fim::Caiu {
                status: st.map(|s| s.to_string()).unwrap_or_else(|e| e.to_string()),
                durou: inicio.elapsed(),
            },
            c = rx.recv() => match c {
                Some(Comando::Reiniciar) => {
                    self.parar_filho(filho).await;
                    Fim::Reiniciar
                }
                Some(Comando::Encerrar(tx)) => {
                    self.parar_filho(filho).await;
                    Fim::Encerrar(tx)
                }
                None => {
                    self.parar_filho(filho).await;
                    Fim::Encerrar(oneshot::channel().0)
                }
            },
            nunca = self.ouvir_sinal() => match nunca {},
        }
    }

    /// Checa o health do embutido pronto; avisa uma vez quando cala e quando volta.
    async fn ouvir_sinal(&self) -> std::convert::Infallible {
        let mut perdidas = 0u32;
        let mut avisado = false;
        loop {
            tokio::time::sleep(self.opcoes.intervalo_sinal).await;
            if self.saudavel().await {
                perdidas = 0;
                if avisado {
                    avisado = false;
                    self.atualizar(|s| s.mensagem = None);
                    self.anotar("[desktop] o gateway voltou a responder".into());
                    self.avisar(Aviso::SinalVoltou);
                }
            } else {
                perdidas += 1;
                if !avisado && perdidas >= CICLOS_SEM_SINAL {
                    avisado = true;
                    let mensagem = "O zylos está aberto, mas não responde. Ele pode estar \
                                    ocupado; se continuar, feche e abra o aplicativo."
                        .to_string();
                    self.atualizar(|s| s.mensagem = Some(mensagem.clone()));
                    self.anotar(format!(
                        "[desktop] gateway sem responder há {perdidas} checagens"
                    ));
                    self.avisar(Aviso::SemSinal(mensagem));
                }
            }
        }
    }

    /// Encerramento limpo: `POST /api/v1/sistema/encerrar` (F18.7); sem a rota, Ctrl+C
    /// (SIGINT) onde existe; depois do prazo, mata.
    async fn parar_filho(&self, mut filho: Child) {
        let pid = filho.id();
        let mut pedido = self
            .http
            .post(format!("{}/api/v1/sistema/encerrar", self.url()))
            .timeout(Duration::from_secs(2));
        if let Some(t) = &self.token {
            pedido = pedido.bearer_auth(t);
        }
        let pedido = pedido.send().await;
        let pediu_pela_rota = matches!(&pedido, Ok(r) if r.status().is_success());
        if !pediu_pela_rota {
            if let Some(pid) = pid {
                sistema::pedir_para_sair(pid);
            }
        }
        match tokio::time::timeout(self.opcoes.prazo_encerrar, filho.wait()).await {
            Ok(_) => self.anotar(format!("[desktop] gateway encerrado (pid {pid:?})")),
            Err(_) => {
                self.anotar(format!(
                    "[desktop] gateway não saiu em {} s; matando (pid {pid:?})",
                    self.opcoes.prazo_encerrar.as_secs()
                ));
                let _ = filho.kill().await;
                let _ = filho.wait().await;
            }
        }
    }
}

fn guardar(log: &Mutex<VecDeque<String>>, linha: String) {
    let mut log = log.lock().unwrap_or_else(|e| e.into_inner());
    if log.len() >= LINHAS_EM_MEMORIA {
        log.pop_front();
    }
    log.push_back(linha);
}

enum Partida {
    Pronto(Box<Child>),
    NaoSubiu(String),
    Reiniciar,
    Encerrar(oneshot::Sender<()>),
}

enum Fim {
    Caiu { status: String, durou: Duration },
    Reiniciar,
    Encerrar(oneshot::Sender<()>),
}

/// `GET <base>/api/v1/health` respondeu 2xx em até 3 s.
pub async fn saudavel(http: &reqwest::Client, base: &str) -> bool {
    http.get(format!("{}/api/v1/health", base.trim_end_matches('/')))
        .timeout(Duration::from_secs(3))
        .send()
        .await
        .map(|r| r.status().is_success())
        .unwrap_or(false)
}

/// Escolhe a porta do gateway embutido: a preferida (gravada na configuração) se estiver
/// livre; senão a primeira livre a partir de [`PORTA_INICIAL`]; em último caso, uma do sistema.
pub fn escolher_porta(preferida: Option<u16>) -> u16 {
    let livre = |p: u16| std::net::TcpListener::bind(("127.0.0.1", p)).is_ok();
    if let Some(p) = preferida.filter(|p| *p != 0 && livre(*p)) {
        return p;
    }
    (PORTA_INICIAL..PORTA_INICIAL.saturating_add(200))
        .find(|p| livre(*p))
        .or_else(|| {
            std::net::TcpListener::bind(("127.0.0.1", 0))
                .ok()
                .and_then(|l| l.local_addr().ok())
                .map(|a| a.port())
        })
        .unwrap_or(PORTA_INICIAL)
}

/// Onde está o binário do gateway: `ZYLOS_GATEWAY_BIN`, ou ao lado do executável do desktop
/// (é onde o instalador põe o sidecar e onde o `cargo build` deixa os dois em dev).
pub fn achar_binario() -> PathBuf {
    if let Some(p) = std::env::var_os("ZYLOS_GATEWAY_BIN") {
        return PathBuf::from(p);
    }
    let nome = if cfg!(windows) {
        "zylos-gateway.exe"
    } else {
        "zylos-gateway"
    };
    std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|d| d.join(nome)))
        .unwrap_or_else(|| PathBuf::from(nome))
}

#[cfg(unix)]
#[allow(
    unsafe_code,
    reason = "prctl e kill do libc no processo filho; cada bloco tem SAFETY"
)]
mod sistema {
    use tokio::process::{Child, Command};

    pub fn preparar(cmd: &mut Command) {
        #[cfg(target_os = "linux")]
        // SAFETY: Entre fork e exec só chama `prctl` com constantes: nada aloca nem trava, como o POSIX exige ali.
        unsafe {
            // Se o desktop morrer (até com kill -9), o kernel manda SIGINT ao gateway,
            // que encerra limpo. Sem isso o gateway ficaria órfão segurando a porta.
            cmd.pre_exec(|| {
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGINT);
                Ok(())
            });
        }
        #[cfg(not(target_os = "linux"))]
        let _ = cmd;
    }

    pub fn depois_de_criar(_filho: &Child) {}

    /// Ctrl+C: o gateway trata SIGINT como pedido de encerramento limpo.
    pub fn pedir_para_sair(pid: u32) {
        // SAFETY: `kill` só recebe números (pid do filho que o app abriu e SIGINT).
        unsafe {
            libc::kill(pid as i32, libc::SIGINT);
        }
    }
}

#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "Job Object do Windows por FFI; cada bloco tem SAFETY"
)]
mod sistema {
    use std::sync::OnceLock;
    use tokio::process::{Child, Command};
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

    /// Job Object do processo do desktop. O handle nunca é fechado à mão: quando o desktop
    /// termina (de qualquer jeito), o Windows fecha o handle e mata o que está no job.
    struct Job(HANDLE);
    // SAFETY: O `OnceLock` garante uma única inicialização; nenhum ponteiro é guardado além do handle do job.
    unsafe impl Send for Job {}
    // SAFETY: `CreateJobObjectW` com nulos cria um job anônimo; o handle fica guardado para a vida do processo.
    unsafe impl Sync for Job {}

    fn job() -> Option<&'static Job> {
        static JOB: OnceLock<Option<Job>> = OnceLock::new();
        // SAFETY: A struct de limites é só de inteiros (zero é válido) e o ponteiro aponta para a variável local na pilha.
        JOB.get_or_init(|| unsafe {
            let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if h.is_null() {
                return None;
            }
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let ok = SetInformationJobObject(
                h,
                JobObjectExtendedLimitInformation,
                &info as *const _ as *const core::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            );
            if ok == 0 {
                CloseHandle(h);
                return None;
            }
            Some(Job(h))
        })
        .as_ref()
    }

    pub fn preparar(cmd: &mut Command) {
        // Sem janela de console piscando.
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    pub fn depois_de_criar(filho: &Child) {
        let (Some(job), Some(h)) = (job(), filho.raw_handle()) else {
            tracing::warn!("sem Job Object: o gateway pode ficar órfão se o desktop travar");
            return;
        };
        // SAFETY: O handle bruto vem do `Child` vivo do tokio e o job foi criado com sucesso.
        let ok = unsafe { AssignProcessToJobObject(job.0, h as HANDLE) };
        if ok == 0 {
            tracing::warn!("não deu para pôr o gateway no Job Object");
        }
    }

    /// Processo sem console não recebe Ctrl+C; o encerramento limpo no Windows depende da
    /// rota `POST /api/v1/sistema/encerrar` (F18.7). Sem ela, o prazo vence e o processo é morto.
    pub fn pedir_para_sair(_pid: u32) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_do_processo_e_novo_e_longo() {
        let a = novo_token();
        let b = novo_token();
        assert_eq!(a.len(), 64);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }

    #[test]
    fn esperas_seguem_o_plano_e_param_em_30s() {
        let o = Opcoes::default();
        let s: Vec<u64> = (1..=7).map(|n| o.espera(n).as_secs()).collect();
        assert_eq!(s, vec![1, 2, 4, 8, 30, 30, 30]);
        assert_eq!(o.espera(0).as_secs(), 1);
    }

    #[test]
    fn porta_ocupada_e_pulada() {
        let ocupada = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let p = ocupada.local_addr().unwrap().port();
        let escolhida = escolher_porta(Some(p));
        assert_ne!(escolhida, p);
        drop(ocupada);
        // Livre de novo: a preferida volta a valer.
        assert_eq!(escolher_porta(Some(p)), p);
    }

    #[test]
    fn url_da_origem() {
        let o = Origem::Externo {
            url: "http://h:3000/".into(),
        };
        assert_eq!(o.url(), "http://h:3000");
        let e = Origem::Embutido {
            binario: "x".into(),
            porta: 3917,
            dados: ".".into(),
            logs: ".".into(),
        };
        assert_eq!(e.url(), "http://127.0.0.1:3917");
    }
}
