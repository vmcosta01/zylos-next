//! TURN por TCP e por TLS (F49.10): para redes que bloqueiam UDP, em especial a porta 443
//! com certificado, que passa pela maioria dos firewalls de empresa.
//!
//! O servidor do crate `turn` lê de um `util::Conn` uma mensagem por chamada, como no UDP.
//! [`ConexaoTcp`] faz esse papel: aceita conexões, separa os quadros do fluxo (STUN e
//! ChannelData, RFC 8656 §12.5) e manda as respostas pela conexão de quem pediu.

use std::borrow::Cow;
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex as MutexStd, MutexGuard};
use std::time::Duration;

use async_trait::async_trait;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::{self, error::TrySendError};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tokio::time::timeout;
use tokio_rustls::TlsAcceptor;
use util::Conn;

/// Conexões TCP simultâneas por IP de origem (um escritório inteiro pode sair pelo mesmo IP).
const MAX_CONEXOES_POR_IP: usize = 64;
/// Prazo do handshake TLS e da 1ª mensagem.
const PRAZO_INICIAL: Duration = Duration::from_secs(10);
/// Conexão sem nenhuma mensagem por esse tempo é fechada (o cliente renova a cada ~5 min).
const OCIOSIDADE_MAXIMA: Duration = Duration::from_secs(15 * 60);
/// Maior quadro aceito. Mensagens de controle e mídia do navegador ficam bem abaixo; o teto
/// segura a memória e mantém tudo dentro do buffer de leitura do servidor (64 KiB), que
/// encerraria a escuta inteira se recebesse algo maior.
const MAX_QUADRO: usize = 8 * 1024;
/// Fila de mensagens recebidas de todas as conexões.
const FILA_ENTRADA: usize = 1024;
/// Fila de saída de cada conexão.
const FILA_SAIDA: usize = 256;

/// TCP cru ou TLS, tratados do mesmo jeito.
trait Io: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> Io for T {}

type Fluxo = Box<dyn Io>;

/// Quem está conectado: escritor de cada origem e quantas conexões cada IP tem.
#[derive(Default)]
struct Registro {
    escritores: HashMap<SocketAddr, mpsc::Sender<Vec<u8>>>,
    por_ip: HashMap<IpAddr, usize>,
}

fn travar(r: &MutexStd<Registro>) -> MutexGuard<'_, Registro> {
    r.lock().unwrap_or_else(|e| e.into_inner())
}

/// (bytes a ler do fio, bytes úteis) do quadro que começa com `cabecalho`.
/// `None` quando não é STUN nem ChannelData ou passa de [`MAX_QUADRO`] (a conexão é fechada).
pub fn tamanho_do_quadro(cabecalho: &[u8; 4]) -> Option<(usize, usize)> {
    let tamanho = usize::from(u16::from_be_bytes([cabecalho[2], cabecalho[3]]));
    if 20 + tamanho > MAX_QUADRO {
        return None;
    }
    match cabecalho[0] {
        // STUN: cabeçalho de 20 bytes; o corpo é sempre múltiplo de 4.
        0x00..=0x3F if tamanho % 4 == 0 => Some((20 + tamanho, 20 + tamanho)),
        // ChannelData (canais 0x4000-0x4FFF): no TCP vem completado com zeros até múltiplo de 4.
        0x40..=0x4F => Some(((4 + tamanho).next_multiple_of(4), 4 + tamanho)),
        _ => None,
    }
}

/// ChannelData completado com zeros até múltiplo de 4 (STUN já vem alinhado).
pub fn completar_channel_data(buf: &[u8]) -> Cow<'_, [u8]> {
    let alinhado = buf.len().next_multiple_of(4);
    if alinhado == buf.len() {
        return Cow::Borrowed(buf);
    }
    let mut completo = buf.to_vec();
    completo.resize(alinhado, 0);
    Cow::Owned(completo)
}

/// Escuta TURN por TCP (ou TLS) e se apresenta ao servidor como um `Conn`.
pub struct ConexaoTcp {
    local: SocketAddr,
    entrada: Mutex<mpsc::Receiver<(Vec<u8>, SocketAddr)>>,
    registro: Arc<MutexStd<Registro>>,
    aceitar: JoinHandle<()>,
}

impl ConexaoTcp {
    /// Abre a porta e começa a aceitar conexões; com `tls`, cada conexão faz o handshake.
    pub async fn ouvir(
        endereco: SocketAddr,
        tls: Option<Arc<rustls::ServerConfig>>,
    ) -> std::io::Result<Arc<ConexaoTcp>> {
        let ouvinte = TcpListener::bind(endereco).await?;
        let local = ouvinte.local_addr()?;
        let (tx, rx) = mpsc::channel(FILA_ENTRADA);
        let registro = Arc::new(MutexStd::new(Registro::default()));
        let aceitar = tokio::spawn(aceitar(
            ouvinte,
            tls.map(TlsAcceptor::from),
            tx,
            Arc::clone(&registro),
        ));
        Ok(Arc::new(ConexaoTcp {
            local,
            entrada: Mutex::new(rx),
            registro,
            aceitar,
        }))
    }
}

impl Drop for ConexaoTcp {
    fn drop(&mut self) {
        self.aceitar.abort();
    }
}

async fn aceitar(
    ouvinte: TcpListener,
    tls: Option<TlsAcceptor>,
    entrada: mpsc::Sender<(Vec<u8>, SocketAddr)>,
    registro: Arc<MutexStd<Registro>>,
) {
    loop {
        let Ok((fluxo, origem)) = ouvinte.accept().await else {
            // Falta de descritores etc.: espera um pouco em vez de girar.
            tokio::time::sleep(Duration::from_millis(50)).await;
            continue;
        };
        {
            let mut r = travar(&registro);
            let n = r.por_ip.entry(origem.ip()).or_insert(0);
            if *n >= MAX_CONEXOES_POR_IP {
                continue; // `fluxo` cai aqui e a conexão fecha
            }
            *n += 1;
        }
        let tls = tls.clone();
        let entrada = entrada.clone();
        let registro = Arc::clone(&registro);
        tokio::spawn(async move {
            atender(fluxo, origem, tls, entrada, &registro).await;
            let mut r = travar(&registro);
            r.escritores.remove(&origem);
            if let Some(n) = r.por_ip.get_mut(&origem.ip()) {
                *n -= 1;
                if *n == 0 {
                    r.por_ip.remove(&origem.ip());
                }
            }
        });
    }
}

/// Uma conexão: handshake, escritor próprio e leitura dos quadros até fechar.
async fn atender(
    fluxo: TcpStream,
    origem: SocketAddr,
    tls: Option<TlsAcceptor>,
    entrada: mpsc::Sender<(Vec<u8>, SocketAddr)>,
    registro: &MutexStd<Registro>,
) {
    let _ = fluxo.set_nodelay(true);
    let fluxo: Fluxo = match tls {
        Some(tls) => match timeout(PRAZO_INICIAL, tls.accept(fluxo)).await {
            Ok(Ok(f)) => Box::new(f),
            _ => return,
        },
        None => Box::new(fluxo),
    };
    let (mut leitor, mut escritor) = tokio::io::split(fluxo);
    let (tx, mut saida) = mpsc::channel::<Vec<u8>>(FILA_SAIDA);
    travar(registro).escritores.insert(origem, tx);
    let escrever = tokio::spawn(async move {
        while let Some(buf) = saida.recv().await {
            if escritor.write_all(&buf).await.is_err() {
                break;
            }
        }
    });

    let mut prazo = PRAZO_INICIAL;
    loop {
        let mut cabecalho = [0u8; 4];
        match timeout(prazo, leitor.read_exact(&mut cabecalho)).await {
            Ok(Ok(_)) => {}
            _ => break,
        }
        let Some((total, util)) = tamanho_do_quadro(&cabecalho) else {
            break;
        };
        let mut quadro = vec![0u8; total];
        quadro[..4].copy_from_slice(&cabecalho);
        match timeout(PRAZO_INICIAL, leitor.read_exact(&mut quadro[4..])).await {
            Ok(Ok(_)) => {}
            _ => break,
        }
        quadro.truncate(util);
        if entrada.send((quadro, origem)).await.is_err() {
            break;
        }
        prazo = OCIOSIDADE_MAXIMA;
    }
    escrever.abort();
}

fn erro(texto: &str) -> util::Error {
    util::Error::Other(texto.into())
}

#[async_trait]
impl Conn for ConexaoTcp {
    async fn connect(&self, _addr: SocketAddr) -> util::Result<()> {
        Err(erro("TURN TCP: connect não se aplica"))
    }

    async fn recv(&self, buf: &mut [u8]) -> util::Result<usize> {
        Ok(self.recv_from(buf).await?.0)
    }

    async fn recv_from(&self, buf: &mut [u8]) -> util::Result<(usize, SocketAddr)> {
        let mut entrada = self.entrada.lock().await;
        let (quadro, origem) = entrada
            .recv()
            .await
            .ok_or_else(|| erro("TURN TCP fechado"))?;
        if quadro.len() > buf.len() {
            return Err(erro("TURN TCP: quadro maior que o buffer"));
        }
        buf[..quadro.len()].copy_from_slice(&quadro);
        Ok((quadro.len(), origem))
    }

    async fn send(&self, _buf: &[u8]) -> util::Result<usize> {
        Err(erro("TURN TCP: envio sem destino"))
    }

    async fn send_to(&self, buf: &[u8], alvo: SocketAddr) -> util::Result<usize> {
        let tx = travar(&self.registro)
            .escritores
            .get(&alvo)
            .cloned()
            .ok_or_else(|| erro("TURN TCP: destino desconectado"))?;
        match tx.try_send(completar_channel_data(buf).into()) {
            Ok(()) => Ok(buf.len()),
            Err(TrySendError::Full(_)) => Err(erro("TURN TCP: fila de saída cheia")),
            Err(TrySendError::Closed(_)) => Err(erro("TURN TCP: destino desconectado")),
        }
    }

    fn local_addr(&self) -> util::Result<SocketAddr> {
        Ok(self.local)
    }

    fn remote_addr(&self) -> Option<SocketAddr> {
        None
    }

    async fn close(&self) -> util::Result<()> {
        self.aceitar.abort();
        Ok(())
    }

    fn as_any(&self) -> &(dyn std::any::Any + Send + Sync) {
        self
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn quadros_stun_e_channel_data() {
        assert_eq!(tamanho_do_quadro(&[0x00, 0x03, 0x00, 0x08]), Some((28, 28)));
        assert_eq!(tamanho_do_quadro(&[0x00, 0x03, 0x00, 0x03]), None);
        assert_eq!(tamanho_do_quadro(&[0x40, 0x00, 0x00, 0x05]), Some((12, 9)));
        assert_eq!(tamanho_do_quadro(&[0x40, 0x00, 0x00, 0x04]), Some((8, 8)));
        assert_eq!(tamanho_do_quadro(&[0x80, 0x00, 0x00, 0x00]), None);
        assert_eq!(
            tamanho_do_quadro(&[0x00, 0x03, 0xFF, 0xFC]),
            None,
            "grande demais"
        );
        assert_eq!(
            tamanho_do_quadro(&[0x40, 0x00, 0xFF, 0xFF]),
            None,
            "grande demais"
        );
        assert_eq!(
            tamanho_do_quadro(&[0x50, 0x00, 0x00, 0x00]),
            None,
            "canal reservado"
        );
        assert_eq!(
            tamanho_do_quadro(&[0x16, 0x03, 0x01, 0x02]),
            None,
            "TLS cru numa porta sem TLS"
        );
    }

    #[test]
    fn completa_so_o_que_precisa() {
        assert!(matches!(
            completar_channel_data(&[1, 2, 3, 4]),
            Cow::Borrowed(_)
        ));
        assert_eq!(
            &*completar_channel_data(&[1, 2, 3, 4, 5]),
            &[1, 2, 3, 4, 5, 0, 0, 0]
        );
    }

    #[tokio::test]
    async fn separa_quadros_e_responde_pela_conexao_certa() {
        let servidor = ConexaoTcp::ouvir("127.0.0.1:0".parse().unwrap(), None)
            .await
            .unwrap();
        let mut cliente = TcpStream::connect(servidor.local_addr().unwrap())
            .await
            .unwrap();
        let mut stun = vec![0x00, 0x01, 0x00, 0x00, 0x21, 0x12, 0xA4, 0x42];
        stun.extend_from_slice(&[7; 12]);
        // Os dois quadros juntos e o 2º em pedaços: o leitor precisa remontar.
        cliente.write_all(&stun).await.unwrap();
        cliente
            .write_all(&[0x40, 0x00, 0x00, 0x05, 1, 2])
            .await
            .unwrap();
        cliente.write_all(&[3, 4, 5, 0, 0, 0]).await.unwrap();

        let mut buf = [0u8; 1500];
        let (n, origem) = servidor.recv_from(&mut buf).await.unwrap();
        assert_eq!(&buf[..n], &stun[..]);
        assert_eq!(origem, cliente.local_addr().unwrap());
        let (n, _) = servidor.recv_from(&mut buf).await.unwrap();
        assert_eq!(&buf[..n], &[0x40, 0x00, 0x00, 0x05, 1, 2, 3, 4, 5]);

        servidor.send_to(&buf[..n], origem).await.unwrap();
        let mut volta = [0u8; 12];
        cliente.read_exact(&mut volta).await.unwrap();
        assert_eq!(volta, [0x40, 0x00, 0x00, 0x05, 1, 2, 3, 4, 5, 0, 0, 0]);
    }

    #[tokio::test]
    async fn lixo_fecha_a_conexao() {
        let servidor = ConexaoTcp::ouvir("127.0.0.1:0".parse().unwrap(), None)
            .await
            .unwrap();
        let mut cliente = TcpStream::connect(servidor.local_addr().unwrap())
            .await
            .unwrap();
        cliente.write_all(&[0xFF; 8]).await.unwrap();
        let mut buf = [0u8; 8];
        let lido = timeout(Duration::from_secs(5), cliente.read(&mut buf))
            .await
            .unwrap();
        assert!(matches!(lido, Ok(0) | Err(_)), "o servidor deveria fechar");
    }
}
