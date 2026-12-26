//! Túnel cifrado entre o celular e o PC pela internet, sobre QUIC (`iroh`).
//!
//! O PC é o [`Ouvinte`]: só aceita chaves registradas e autorizadas.
//! O celular é a [`Saida`]: um ouvinte TCP em `127.0.0.1` que abre o túnel
//! sob demanda e repassa os bytes para o PC. Nada é publicado: os dois
//! lados conhecem só as pontes (relays) e o id do destino.

use std::fmt;
use std::future::Future;
use std::net::SocketAddr;
use std::str::FromStr;
use std::sync::Arc;

use iroh::endpoint::{presets, Connection, RecvStream, SendStream, VarInt};
use iroh::{Endpoint, EndpointAddr, EndpointId, RelayMode, RelayUrl, SecretKey};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::io::{AsyncReadExt, AsyncWriteExt, Join};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Mutex, Semaphore};
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;

/// ALPN do túnel: só conexões com este valor são aceitas.
pub const ALPN: &[u8] = b"zylos/celular/1";

/// As 4 pontes públicas do projeto iroh.
pub const PONTES_PUBLICAS: &[&str] = &[
    "https://use1-1.relay.n0.iroh.link./",
    "https://usw1-1.relay.n0.iroh.link./",
    "https://euc1-1.relay.n0.iroh.link./",
    "https://aps1-1.relay.n0.iroh.link./",
];

/// Máximo de pontes aceitas num destino.
const MAX_PONTES: usize = 8;
/// Máximo de conexões ainda em aperto de mão ao mesmo tempo.
const MAX_APERTO: usize = 8;
/// Prazo do aperto de mão (conexão e primeiro fluxo).
const PRAZO_APERTO: std::time::Duration = std::time::Duration::from_secs(10);
/// Prazo para o primeiro byte do PC num fluxo novo.
const PRAZO_RESPOSTA: std::time::Duration = std::time::Duration::from_secs(8);
/// Prazo para fechar o endpoint ao parar.
const PRAZO_FECHAMENTO: std::time::Duration = std::time::Duration::from_secs(3);

/// Erros do túnel, com mensagens em português.
#[derive(Debug, Error)]
pub enum ErroTunel {
    /// Chave em hex inválida (comprimento ou dígitos).
    #[error("chave inválida: {0}")]
    Chave(String),
    /// Lista de pontes inválida.
    #[error("pontes inválidas: {0}")]
    Pontes(String),
    /// Id de destino inválido.
    #[error("id de destino inválido: {0}")]
    Id(String),
    /// Falha ao abrir o endpoint.
    #[error("falha ao abrir o endpoint: {0}")]
    Endpoint(String),
    /// Falha ao conectar.
    #[error("falha ao conectar: {0}")]
    Conectar(String),
    /// Falha ao abrir um fluxo.
    #[error("falha ao abrir o fluxo: {0}")]
    Fluxo(String),
    /// Falha de I/O no túnel.
    #[error("falha de leitura/escrita: {0}")]
    Io(#[from] std::io::Error),
    /// O túnel foi fechado antes de responder.
    #[error("túnel fechado")]
    Fechado,
}

/// Chave secreta do túnel. O `Debug` nunca mostra o segredo.
#[derive(Clone)]
pub struct Chave(SecretKey);

impl fmt::Debug for Chave {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Chave").field("id", &self.id()).finish()
    }
}

impl Chave {
    /// Gera uma chave nova.
    pub fn nova() -> Self {
        Self(SecretKey::generate())
    }

    /// Lê uma chave de 64 hex minúsculos (32 bytes).
    pub fn de_hex(texto: &str) -> Result<Self, ErroTunel> {
        let bytes = hex::decode(texto).map_err(|e| ErroTunel::Chave(e.to_string()))?;
        let bytes: [u8; 32] = bytes
            .try_into()
            .map_err(|_| ErroTunel::Chave("comprimento diferente de 32 bytes".to_string()))?;
        Ok(Self(SecretKey::from_bytes(&bytes)))
    }

    /// A chave em hex minúsculo.
    pub fn para_hex(&self) -> String {
        hex::encode(self.0.to_bytes())
    }

    /// Id público (chave pública), 64 hex minúsculos.
    pub fn id(&self) -> String {
        hex::encode(self.0.public().as_bytes())
    }
}

fn ler_id(id: &str) -> Option<EndpointId> {
    // Só minúsculas: a chave é comparada como texto no banco do PC.
    if id.len() != 64 || id.bytes().any(|b| b.is_ascii_uppercase()) {
        return None;
    }
    let bytes: [u8; 32] = hex::decode(id).ok()?.try_into().ok()?;
    EndpointId::from_bytes(&bytes).ok()
}

/// `true` se `id` é uma chave pública de verdade, em 64 hex minúsculos.
pub fn id_valido(id: &str) -> bool {
    ler_id(id).is_some()
}

/// Destino do túnel: id do PC e as pontes conhecidas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Destino {
    pub id: String,
    pub pontes: Vec<String>,
}

impl Destino {
    /// Valida id e pontes (1 a 8, todas `https`).
    pub fn validar(&self) -> Result<(), ErroTunel> {
        if !id_valido(&self.id) {
            return Err(ErroTunel::Id(self.id.clone()));
        }
        validar_pontes(&self.pontes)
    }
}

/// Lê uma lista de pontes separadas por vírgula: 1 a 8, só `https`.
pub fn ler_pontes(lista: &str) -> Result<Vec<String>, ErroTunel> {
    let pontes: Vec<String> = lista
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    validar_pontes(&pontes)?;
    Ok(pontes)
}

fn validar_pontes(pontes: &[String]) -> Result<(), ErroTunel> {
    if pontes.is_empty() || pontes.len() > MAX_PONTES {
        return Err(ErroTunel::Pontes(format!(
            "quantidade de pontes fora de 1..={MAX_PONTES}"
        )));
    }
    for p in pontes {
        if !p.starts_with("https://") {
            return Err(ErroTunel::Pontes(format!("ponte sem https: {p}")));
        }
        RelayUrl::from_str(p).map_err(|e| ErroTunel::Pontes(e.to_string()))?;
    }
    Ok(())
}

/// Construtor único do endpoint: só criptografia (`Minimal`), sem publicar
/// nem consultar endereço em lugar nenhum.
fn construtor(chave: &Chave, pontes: &[String]) -> Result<iroh::endpoint::Builder, ErroTunel> {
    let urls: Vec<RelayUrl> = pontes
        .iter()
        .map(|p| RelayUrl::from_str(p).map_err(|e| ErroTunel::Pontes(e.to_string())))
        .collect::<Result<_, _>>()?;
    #[cfg(any(test, feature = "teste"))]
    let so_ponte_local = urls
        .iter()
        .all(|u| matches!(u.host_str(), Some("localhost" | "127.0.0.1")));
    let construtor = Endpoint::builder(presets::Minimal)
        .relay_mode(RelayMode::custom(urls))
        .secret_key(chave.0.clone());
    // Só com a ponte de teste nesta máquina, mesmo que alguém compile com a feature: não
    // confere o certificado dela e tira a ligação direta, que esconderia a ponte.
    #[cfg(any(test, feature = "teste"))]
    if so_ponte_local {
        return Ok(construtor
            .ca_tls_config(iroh::tls::CaTlsConfig::insecure_skip_verify())
            .clear_ip_transports());
    }
    Ok(construtor)
}

/// Lado do PC: aceita conexões e fluxos de chaves autorizadas.
pub struct Ouvinte {
    endpoint: Endpoint,
    id: String,
}

impl Ouvinte {
    /// Abre o ouvinte com a chave e as pontes dadas.
    pub async fn abrir(chave: &Chave, pontes: &[String]) -> Result<Self, ErroTunel> {
        let endpoint = construtor(chave, pontes)?
            .alpns(vec![ALPN.to_vec()])
            .bind()
            .await
            .map_err(|e| ErroTunel::Endpoint(e.to_string()))?;
        let id = hex::encode(endpoint.id().as_bytes());
        Ok(Self { endpoint, id })
    }

    /// Id público deste ouvinte.
    pub fn id(&self) -> String {
        self.id.clone()
    }

    /// Aceita conexões até `parar` ser cancelado.
    ///
    /// `autorizar(id)` é chamado na conexão e de novo a cada fluxo; `None`
    /// recusa. Cada conexão roda numa tarefa própria.
    pub async fn servir<D, A, FA, T>(self, autorizar: A, atender: T, parar: CancellationToken)
    where
        D: Send + 'static,
        A: Fn(String) -> FA + Send + Sync + 'static,
        FA: Future<Output = Option<D>> + Send,
        T: Fn(Fluxo, D) + Send + Sync + 'static,
    {
        let autorizar = Arc::new(autorizar);
        let atender = Arc::new(atender);
        let semaforo = Arc::new(Semaphore::new(MAX_APERTO));
        let mut tarefas: JoinSet<()> = JoinSet::new();
        loop {
            // Colhe as tarefas terminadas antes de aceitar a próxima.
            while tarefas.try_join_next().is_some() {}
            tokio::select! {
                biased;
                _ = parar.cancelled() => break,
                incoming = self.endpoint.accept() => {
                    let Some(incoming) = incoming else { break };
                    let autorizar = Arc::clone(&autorizar);
                    let atender = Arc::clone(&atender);
                    // Lotado: recusa na hora, para desconhecidos não formarem fila.
                    let Ok(vaga) = Arc::clone(&semaforo).try_acquire_owned() else {
                        incoming.refuse();
                        continue;
                    };
                    tarefas.spawn(async move {
                        let conn = match tokio::time::timeout(PRAZO_APERTO, incoming).await {
                            Ok(Ok(c)) => c,
                            _ => return,
                        };
                        let id = hex::encode(conn.remote_id().as_bytes());
                        if autorizar(id.clone()).await.is_none() {
                                tracing::warn!(
                                    target: "auditoria",
                                    id_curta = id.get(..8),
                                    "conexão recusada: chave não autorizada"
                                );
                                conn.close(VarInt::from_u32(1), b"recusado");
                                return;
                        }
                        // Aperto de mão feito: libera o semáforo.
                        drop(vaga);
                        loop {
                            let (send, recv) = match conn.accept_bi().await {
                                Ok(par) => par,
                                Err(_) => break,
                            };
                            // Reautoriza a cada fluxo: aparelho revogado
                            // para de entrar mesmo com a conexão aberta.
                            match autorizar(id.clone()).await {
                                Some(d) => atender(tokio::io::join(recv, send), d),
                                None => {
                                    conn.close(VarInt::from_u32(1), b"recusado");
                                    break;
                                }
                            }
                        }
                    });
                }
            }
        }
        // Ao parar: aborta as tarefas e fecha o endpoint com prazo.
        tarefas.abort_all();
        let _ = tokio::time::timeout(PRAZO_FECHAMENTO, self.endpoint.close()).await;
    }
}

/// Um fluxo do túnel: leitura e escrita juntas.
pub type Fluxo = Join<RecvStream, SendStream>;

/// Lado do celular: ouvinte TCP local que abre o túnel sob demanda.
pub struct Saida {
    endereco: SocketAddr,
    parar: CancellationToken,
}

impl Saida {
    /// Só abre o ouvinte local; o túnel nasce no primeiro uso.
    pub async fn abrir(chave: Chave, destino: Destino) -> Result<Self, ErroTunel> {
        destino.validar()?;
        let local = TcpListener::bind("127.0.0.1:0").await?;
        let endereco = local.local_addr()?;
        let parar = CancellationToken::new();
        let tunel = Arc::new(Tunel {
            chave,
            destino,
            atual: Mutex::new(Atual::default()),
        });
        tokio::spawn(atender_local(local, tunel, parar.clone()));
        Ok(Self { endereco, parar })
    }

    /// Endereço local do ouvinte.
    pub fn endereco(&self) -> SocketAddr {
        self.endereco
    }
}

impl Drop for Saida {
    fn drop(&mut self) {
        // Solto: cancela a tarefa, que fecha o endpoint.
        self.parar.cancel();
    }
}

/// O túnel do celular: um endpoint e uma conexão para todos os fluxos.
struct Tunel {
    chave: Chave,
    destino: Destino,
    atual: Mutex<Atual>,
}

#[derive(Default)]
struct Atual {
    endpoint: Option<Endpoint>,
    conexao: Option<Connection>,
}

impl Tunel {
    /// Abre um fluxo na conexão guardada ou numa nova. A trava fica presa durante a
    /// conexão de propósito: vários pedidos juntos esperam o mesmo túnel.
    async fn abrir_fluxo(&self) -> Result<(Connection, SendStream, RecvStream), ErroTunel> {
        let mut atual = self.atual.lock().await;
        if let Some(c) = atual.conexao.take() {
            if let Ok((envio, chegada)) = c.open_bi().await {
                atual.conexao = Some(c.clone());
                return Ok((c, envio, chegada));
            }
        }
        let endpoint = match &atual.endpoint {
            Some(e) => {
                // O Android não avisa o iroh da troca de rede (Wi-Fi para dados móveis).
                e.network_change().await;
                e.clone()
            }
            None => {
                let e = construtor(&self.chave, &self.destino.pontes)?
                    .bind()
                    .await
                    .map_err(|e| ErroTunel::Endpoint(e.to_string()))?;
                atual.endpoint = Some(e.clone());
                e
            }
        };
        let id = ler_id(&self.destino.id).ok_or_else(|| ErroTunel::Id(self.destino.id.clone()))?;
        let mut para = EndpointAddr::new(id);
        for p in &self.destino.pontes {
            let ponte = RelayUrl::from_str(p).map_err(|e| ErroTunel::Pontes(e.to_string()))?;
            para = para.with_relay_url(ponte);
        }
        let c = tokio::time::timeout(PRAZO_APERTO, endpoint.connect(para, ALPN))
            .await
            .map_err(|_| ErroTunel::Conectar("sem resposta do PC".into()))?
            .map_err(|e| ErroTunel::Conectar(e.to_string()))?;
        let (envio, chegada) = c
            .open_bi()
            .await
            .map_err(|e| ErroTunel::Fluxo(e.to_string()))?;
        atual.conexao = Some(c.clone());
        Ok((c, envio, chegada))
    }

    /// Esquece a conexão `ruim`, se ela ainda é a guardada.
    async fn esquecer(&self, ruim: &Connection) {
        let mut atual = self.atual.lock().await;
        if atual
            .conexao
            .as_ref()
            .is_some_and(|c| c.stable_id() == ruim.stable_id())
        {
            atual.conexao = None;
        }
    }
}

/// Aceita conexões TCP desta máquina e repassa cada uma por um fluxo do túnel.
async fn atender_local(local: TcpListener, tunel: Arc<Tunel>, parar: CancellationToken) {
    let mut tarefas: JoinSet<()> = JoinSet::new();
    loop {
        while tarefas.try_join_next().is_some() {}
        tokio::select! {
            biased;
            _ = parar.cancelled() => break,
            r = local.accept() => match r {
                Ok((tcp, _)) => {
                    let tunel = Arc::clone(&tunel);
                    tarefas.spawn(async move {
                        if let Err(e) = repassar(tcp, &tunel).await {
                            tracing::debug!(erro = %e, "celular: fluxo do túnel terminou");
                        }
                    });
                }
                Err(e) => {
                    tracing::warn!(erro = %e, "celular: accept local falhou");
                    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                }
            }
        }
    }
    // Espera as tarefas saírem: uma delas pode estar com a trava, no meio da conexão.
    tarefas.shutdown().await;
    if let Some(e) = tunel.atual.lock().await.endpoint.take() {
        let _ = tokio::time::timeout(PRAZO_FECHAMENTO, e.close()).await;
    }
}

/// Copia os bytes nos dois sentidos entre a conexão TCP e um fluxo do túnel.
async fn repassar(mut tcp: TcpStream, tunel: &Tunel) -> Result<(), ErroTunel> {
    let _ = tcp.set_nodelay(true);
    let (conexao, envio, chegada) = tunel.abrir_fluxo().await?;
    let mut fluxo = tokio::io::join(chegada, envio);
    let r = async {
        // Quem usa o túnel fala primeiro (aperto de mão TLS) e o PC responde logo. Sem
        // resposta no prazo, a rede deve ter mudado: a próxima tentativa abre outra conexão.
        let (mut leitura, mut escrita) = tcp.split();
        let mut ida = [0u8; 4096];
        let n = leitura.read(&mut ida).await?;
        if n == 0 {
            return Ok(());
        }
        fluxo.write_all(&ida[..n]).await?;
        fluxo.flush().await?;
        let mut volta = [0u8; 4096];
        let n = tokio::time::timeout(PRAZO_RESPOSTA, fluxo.read(&mut volta))
            .await
            .map_err(|_| std::io::Error::from(std::io::ErrorKind::TimedOut))??;
        if n == 0 {
            return Err(std::io::Error::from(std::io::ErrorKind::UnexpectedEof));
        }
        escrita.write_all(&volta[..n]).await?;
        Ok(())
    }
    .await;
    if let Err(e) = r {
        tunel.esquecer(&conexao).await;
        return Err(ErroTunel::Io(e));
    }
    tokio::io::copy_bidirectional(&mut tcp, &mut fluxo).await?;
    Ok(())
}

#[cfg(any(test, feature = "teste"))]
pub mod teste {
    /// Sobe uma ponte local e devolve a URL e um guarda que a mantém viva.
    ///
    /// # Panics
    /// Se a ponte não subir (só existe em teste).
    pub async fn ponte() -> (String, impl Send + Sync) {
        let (_mapa, url, servidor) = match iroh::test_utils::run_relay_server().await {
            Ok(v) => v,
            Err(e) => panic!("a ponte de teste não subiu: {e}"),
        };
        (url.to_string(), servidor)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::time::Duration;

    const PRAZO: Duration = Duration::from_secs(30);

    struct Cena {
        ponte: String,
        _guarda: Box<dyn Send + Sync>,
        chave_pc: Chave,
        saida: Saida,
    }

    /// Ponte local + ouvinte + saída prontos para um teste.
    async fn montar() -> (Cena, Ouvinte) {
        let (ponte, guarda) = crate::teste::ponte().await;
        let chave_pc = Chave::nova();
        let destino = Destino {
            id: chave_pc.id(),
            pontes: vec![ponte.clone()],
        };
        let ouvinte = Ouvinte::abrir(&chave_pc, std::slice::from_ref(&ponte))
            .await
            .unwrap();
        let saida = Saida::abrir(Chave::nova(), destino).await.unwrap();
        let cena = Cena {
            ponte,
            _guarda: Box::new(guarda),
            chave_pc,
            saida,
        };
        (cena, ouvinte)
    }

    /// Eco: devolve os mesmos bytes.
    fn eco(fluxo: Fluxo, _d: ()) {
        tokio::spawn(async move {
            let (mut r, mut w) = tokio::io::split(fluxo);
            let _ = tokio::io::copy(&mut r, &mut w).await;
            let _ = w.shutdown().await;
        });
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn ida_e_volta_so_pela_ponte() {
        tokio::time::timeout(PRAZO, async {
            let (cena, ouvinte) = montar().await;
            let parar = CancellationToken::new();
            let p = parar.clone();
            tokio::spawn(async move {
                ouvinte.servir(|_id| async { Some(()) }, eco, p).await;
            });
            let mut cli = TcpStream::connect(cena.saida.endereco()).await.unwrap();
            let dados: Vec<u8> = (0..1_000_000u32).map(|i| (i % 251) as u8).collect();
            let (mut le, mut escreve) = cli.split();
            let mut recebido = vec![0u8; dados.len()];
            // Juntos: escrever tudo antes de ler encheria os buffers do eco.
            let (a, b) = tokio::join!(escreve.write_all(&dados), le.read_exact(&mut recebido));
            a.unwrap();
            b.unwrap();
            assert_eq!(recebido, dados);
            parar.cancel();
        })
        .await
        .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn chave_desconhecida_nao_abre_fluxo() {
        tokio::time::timeout(PRAZO, async {
            let (cena, ouvinte) = montar().await;
            let chamado = Arc::new(AtomicBool::new(false));
            let c = chamado.clone();
            let parar = CancellationToken::new();
            let p = parar.clone();
            tokio::spawn(async move {
                ouvinte
                    .servir(
                        |_id| async { None::<()> },
                        move |_fluxo, _d| {
                            c.store(true, Ordering::SeqCst);
                        },
                        p,
                    )
                    .await;
            });
            let mut cli = TcpStream::connect(cena.saida.endereco()).await.unwrap();
            cli.write_all(b"oi").await.unwrap();
            let mut buf = [0u8; 16];
            // Fecha sem devolver nada (fim ou conexão desfeita, conforme o sistema).
            assert_eq!(cli.read(&mut buf).await.unwrap_or(0), 0);
            assert!(!chamado.load(Ordering::SeqCst));
            parar.cancel();
        })
        .await
        .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn revogada_para_no_fluxo_seguinte() {
        tokio::time::timeout(PRAZO, async {
            let (cena, ouvinte) = montar().await;
            let ativo = Arc::new(AtomicBool::new(true));
            let a = ativo.clone();
            let atendidos = Arc::new(AtomicUsize::new(0));
            let at = atendidos.clone();
            let parar = CancellationToken::new();
            let p = parar.clone();
            tokio::spawn(async move {
                ouvinte
                    .servir(
                        move |_id| {
                            let a = a.clone();
                            async move {
                                if a.load(Ordering::SeqCst) {
                                    Some(())
                                } else {
                                    None
                                }
                            }
                        },
                        move |fluxo, _d| {
                            at.fetch_add(1, Ordering::SeqCst);
                            eco(fluxo, ());
                        },
                        p,
                    )
                    .await;
            });
            // Primeiro fluxo funciona.
            let mut cli = TcpStream::connect(cena.saida.endereco()).await.unwrap();
            cli.write_all(b"oi").await.unwrap();
            let mut buf = [0u8; 2];
            cli.read_exact(&mut buf).await.unwrap();
            assert_eq!(&buf, b"oi");
            cli.shutdown().await.unwrap();
            // Revoga: o próximo fluxo não chega ao atender.
            ativo.store(false, Ordering::SeqCst);
            let mut cli2 = TcpStream::connect(cena.saida.endereco()).await.unwrap();
            cli2.write_all(b"oi").await.unwrap();
            let mut buf2 = [0u8; 16];
            assert_eq!(cli2.read(&mut buf2).await.unwrap_or(0), 0);
            assert_eq!(atendidos.load(Ordering::SeqCst), 1);
            parar.cancel();
        })
        .await
        .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn varias_conexoes_um_tunel_so() {
        tokio::time::timeout(PRAZO, async {
            let (cena, ouvinte) = montar().await;
            let autorizacoes = Arc::new(AtomicUsize::new(0));
            let cx = autorizacoes.clone();
            let parar = CancellationToken::new();
            let p = parar.clone();
            tokio::spawn(async move {
                ouvinte
                    .servir(
                        move |_id| {
                            let cx = cx.clone();
                            async move {
                                cx.fetch_add(1, Ordering::SeqCst);
                                Some(())
                            }
                        },
                        eco,
                        p,
                    )
                    .await;
            });
            let mut tarefas = JoinSet::new();
            for _ in 0..20 {
                let endereco = cena.saida.endereco();
                tarefas.spawn(async move {
                    let mut cli = TcpStream::connect(endereco).await.unwrap();
                    cli.write_all(b"ping").await.unwrap();
                    let mut buf = [0u8; 4];
                    cli.read_exact(&mut buf).await.unwrap();
                    assert_eq!(&buf, b"ping");
                });
            }
            while let Some(r) = tarefas.join_next().await {
                r.unwrap();
            }
            // 20 fluxos + 1 conexão: uma segunda conexão daria 22.
            assert_eq!(autorizacoes.load(Ordering::SeqCst), 21);
            parar.cancel();
        })
        .await
        .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn reconecta_quando_o_pc_volta() {
        tokio::time::timeout(PRAZO, async {
            let (cena, ouvinte) = montar().await;
            let parar = CancellationToken::new();
            let p = parar.clone();
            tokio::spawn(async move {
                ouvinte.servir(|_id| async { Some(()) }, eco, p).await;
            });
            // Confirma que funciona.
            let mut cli = TcpStream::connect(cena.saida.endereco()).await.unwrap();
            cli.write_all(b"a").await.unwrap();
            let mut buf = [0u8; 1];
            cli.read_exact(&mut buf).await.unwrap();
            assert_eq!(&buf, b"a");
            cli.shutdown().await.unwrap();
            // Derruba o ouvinte e sobe outro com a mesma chave.
            parar.cancel();
            tokio::time::sleep(Duration::from_millis(200)).await;
            let ouvinte2 = Ouvinte::abrir(&cena.chave_pc, std::slice::from_ref(&cena.ponte))
                .await
                .unwrap();
            let parar2 = CancellationToken::new();
            let p2 = parar2.clone();
            tokio::spawn(async move {
                ouvinte2.servir(|_id| async { Some(()) }, eco, p2).await;
            });
            // Tenta por até 20 s até o túnel voltar.
            let inicio = std::time::Instant::now();
            loop {
                if std::time::Instant::now() - inicio > Duration::from_secs(20) {
                    panic!("túnel não voltou em 20 s");
                }
                if let Ok(mut cli) = TcpStream::connect(cena.saida.endereco()).await {
                    if cli.write_all(b"b").await.is_ok()
                        && cli.read_exact(&mut buf).await.is_ok()
                        && &buf == b"b"
                    {
                        break;
                    }
                }
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
            parar2.cancel();
        })
        .await
        .unwrap();
    }

    #[test]
    fn pontes_publicas_sao_as_do_iroh() {
        use iroh::defaults::prod as p;
        let do_iroh = [
            p::NA_EAST_RELAY_HOSTNAME,
            p::NA_WEST_RELAY_HOSTNAME,
            p::EU_RELAY_HOSTNAME,
            p::AP_RELAY_HOSTNAME,
        ]
        .map(|h| format!("https://{h}/"));
        assert_eq!(PONTES_PUBLICAS, do_iroh);
        let nossas = PONTES_PUBLICAS.join(",");
        assert_eq!(ler_pontes(&nossas).unwrap(), do_iroh);
    }

    #[test]
    fn pontes_e_chaves_mal_formadas_recusadas() {
        assert!(ler_pontes("").is_err());
        assert!(ler_pontes("http://exemplo").is_err());
        assert!(ler_pontes("https://a, https://b").is_ok());
        let muitas: Vec<String> = (0..9).map(|i| format!("https://ponte{i}")).collect();
        assert!(ler_pontes(&muitas.join(",")).is_err());
        assert!(Chave::de_hex("zz").is_err());
        assert!(Chave::de_hex(&"ab".repeat(31)).is_err());
        let chave = Chave::nova();
        assert_eq!(chave.para_hex().len(), 64);
        assert!(id_valido(&chave.id()));
        assert!(!id_valido("abc"));
        assert!(!id_valido(&chave.id().to_uppercase()));
        let destino = Destino {
            id: chave.id(),
            pontes: vec![],
        };
        assert!(destino.validar().is_err());
        let destino = Destino {
            id: chave.id(),
            pontes: vec!["https://ponte".to_string()],
        };
        assert!(destino.validar().is_ok());
    }

    #[test]
    fn debug_nao_mostra_a_chave() {
        let chave = Chave::nova();
        let texto = format!("{chave:?}");
        assert!(!texto.contains(&chave.para_hex()));
        assert!(texto.contains(&chave.id()));
    }
}
