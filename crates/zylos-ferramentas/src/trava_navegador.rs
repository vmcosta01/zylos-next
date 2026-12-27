//! Trava de rede do navegador (F69.1): um proxy local por onde passa toda conexão do Chromium
//! (página, imagem, script, redirecionamento, websocket). O destino é resolvido uma vez,
//! conferido e ligado no IP conferido, então a página não alcança a rede interna nem por troca
//! de DNS no meio.

use std::io;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;
use tokio::task::{JoinHandle, JoinSet};
use tokio::time::timeout;
use url::Url;

use crate::web::{resolver_seguro, OpcoesWeb};

const MAX_CABECALHO: usize = 64 * 1024;
const TEMPO: Duration = Duration::from_secs(15);
/// Conexão sem um byte em nenhum sentido por este tempo fecha.
const PARADA: Duration = Duration::from_secs(300);
const MAX_CONEXOES: usize = 256;

/// Por onde sair: um proxy de fora escolhido para o domínio (F69.3). Sem ela, direto.
#[async_trait]
pub trait Saida: Send + Sync {
    async fn ligar(&self, host: &str, destino: SocketAddr) -> io::Result<TcpStream>;
}

pub struct TravaNavegador {
    endereco: SocketAddr,
    tarefa: JoinHandle<()>,
}

impl TravaNavegador {
    pub async fn iniciar(op: OpcoesWeb, saida: Option<Arc<dyn Saida>>) -> io::Result<Self> {
        let escuta = TcpListener::bind("127.0.0.1:0").await?;
        let endereco = escuta.local_addr()?;
        let regras = Arc::new(Regras { op, saida });
        let tarefa = tokio::spawn(async move {
            let vagas = Arc::new(Semaphore::new(MAX_CONEXOES));
            // As conexões morrem junto com a trava.
            let mut conexoes = JoinSet::new();
            loop {
                let Ok(vaga) = vagas.clone().acquire_owned().await else {
                    return;
                };
                match escuta.accept().await {
                    Ok((cliente, _)) => {
                        let regras = regras.clone();
                        conexoes.spawn(async move {
                            let _vaga = vaga;
                            let _ = regras.atender(cliente).await;
                        });
                    }
                    // Falta passageira de descritores não derruba a trava.
                    Err(_) => tokio::time::sleep(Duration::from_millis(50)).await,
                }
                while conexoes.try_join_next().is_some() {}
            }
        });
        Ok(TravaNavegador { endereco, tarefa })
    }

    /// O endereço do proxy, para outro programa passar por ele.
    pub(crate) fn proxy(&self) -> String {
        format!("http://{}", self.endereco)
    }

    /// Opções para o Chromium passar tudo por aqui, até o loopback.
    pub fn argumentos(&self) -> Vec<String> {
        vec![
            format!("--proxy-server=http://{}", self.endereco),
            "--proxy-bypass-list=<-loopback>".into(),
            "--force-webrtc-ip-handling-policy=disable_non_proxied_udp".into(),
            "--disable-quic".into(),
        ]
    }
}

impl Drop for TravaNavegador {
    fn drop(&mut self) {
        self.tarefa.abort();
    }
}

struct Regras {
    op: OpcoesWeb,
    saida: Option<Arc<dyn Saida>>,
}

/// O pedido lido do navegador.
struct Pedido {
    url: Url,
    /// `CONNECT`: vira túnel. Senão, o cabeçalho já reescrito para o servidor.
    cabecalho: Option<String>,
}

impl Regras {
    async fn atender(&self, mut cliente: TcpStream) -> io::Result<()> {
        let Some((cabecalho, resto)) = ler_cabecalho(&mut cliente).await? else {
            return recusar(&mut cliente, "400 Bad Request", "pedido inválido").await;
        };
        let Some(pedido) = entender(&cabecalho) else {
            return recusar(&mut cliente, "400 Bad Request", "pedido inválido").await;
        };
        let destino = match resolver_seguro(&pedido.url, &self.op).await {
            Ok(d) => d,
            Err(e) => {
                tracing::debug!(host = ?pedido.url.host_str(), erro = %e, "trava recusou");
                return recusar(
                    &mut cliente,
                    "403 Forbidden",
                    "endereço recusado pelo zylos",
                )
                .await;
            }
        };
        let host = pedido.url.host_str().unwrap_or_default();
        let ligacao = async {
            match &self.saida {
                Some(s) => s.ligar(host, destino).await,
                None => timeout(TEMPO, TcpStream::connect(destino)).await?,
            }
        };
        let Ok(mut servidor) = ligacao.await else {
            return recusar(&mut cliente, "502 Bad Gateway", "o site não respondeu").await;
        };
        match &pedido.cabecalho {
            Some(c) => servidor.write_all(c.as_bytes()).await?,
            None => {
                cliente
                    .write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
                    .await?
            }
        }
        servidor.write_all(&resto).await?;
        copiar(cliente, servidor).await
    }
}

async fn recusar(cliente: &mut TcpStream, status: &str, texto: &str) -> io::Result<()> {
    let r = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\n\
         Connection: close\r\n\r\n{texto}",
        texto.len()
    );
    cliente.write_all(r.as_bytes()).await?;
    cliente.shutdown().await
}

/// O cabeçalho e o que já veio depois dele. `None` = grande demais, cortado ou lento.
async fn ler_cabecalho(cliente: &mut TcpStream) -> io::Result<Option<(String, Vec<u8>)>> {
    let mut lido = Vec::with_capacity(4096);
    let prazo = tokio::time::Instant::now() + TEMPO;
    loop {
        let visto = lido.len();
        match tokio::time::timeout_at(prazo, cliente.read_buf(&mut lido)).await {
            Ok(Ok(1..)) => {}
            Ok(Err(e)) => return Err(e),
            _ => return Ok(None),
        }
        // O fim pode ter vindo partido entre duas leituras.
        let desde = visto.saturating_sub(3);
        if let Some(i) = lido[desde..].windows(4).position(|j| j == b"\r\n\r\n") {
            let resto = lido.split_off(desde + i + 4);
            return Ok(String::from_utf8(lido).ok().map(|c| (c, resto)));
        }
        if lido.len() > MAX_CABECALHO {
            return Ok(None);
        }
    }
}

fn entender(cabecalho: &str) -> Option<Pedido> {
    let mut linhas = cabecalho.split("\r\n");
    let mut inicio = linhas.next()?.split(' ');
    let (metodo, alvo, versao) = (inicio.next()?, inicio.next()?, inicio.next()?);
    if inicio.next().is_some() || !versao.starts_with("HTTP/1.") {
        return None;
    }
    if metodo == "CONNECT" {
        let url = Url::parse(&format!("https://{alvo}/")).ok()?;
        // Só `host:porta`, sem caminho nem usuário escondidos.
        let limpo = !alvo.contains(['/', '@', '?', '#', '\\']);
        return (limpo && url.host_str().is_some()).then_some(Pedido {
            url,
            cabecalho: None,
        });
    }
    let url = Url::parse(alvo).ok().filter(|u| u.scheme() == "http")?;
    let mut host = url.host_str()?.to_string();
    if let Some(p) = url.port() {
        host.push_str(&format!(":{p}"));
    }
    let caminho = &url[url::Position::BeforePath..url::Position::AfterQuery];
    let mut novo = format!("{metodo} {caminho} {versao}\r\nHost: {host}\r\n");
    let mut conexao = "close";
    for linha in linhas.filter(|l| !l.is_empty()) {
        let (nome, valor) = linha.split_once(':')?;
        match nome.trim().to_ascii_lowercase().as_str() {
            "host" | "connection" | "proxy-connection" | "proxy-authorization" => {}
            outro => {
                if outro == "upgrade" && valor.trim().eq_ignore_ascii_case("websocket") {
                    conexao = "Upgrade";
                }
                novo.push_str(linha);
                novo.push_str("\r\n");
            }
        }
    }
    // Um pedido por conexão: o segundo poderia ir a outro host sem passar pela conferência.
    novo.push_str(&format!("Connection: {conexao}\r\n\r\n"));
    Some(Pedido {
        url,
        cabecalho: Some(novo),
    })
}

/// Copia nos dois sentidos até os dois acabarem ou a conexão ficar parada.
async fn copiar(cliente: TcpStream, servidor: TcpStream) -> io::Result<()> {
    let inicio = Instant::now();
    let ultimo = AtomicU64::new(0);
    let (do_cliente, ao_cliente) = cliente.into_split();
    let (do_servidor, ao_servidor) = servidor.into_split();
    let ida = async {
        // O navegador para de mandar e ainda lê: não encerra a volta.
        let _ = passar(do_cliente, ao_servidor, inicio, &ultimo).await;
        std::future::pending::<()>().await;
    };
    let vigia = async {
        loop {
            let parada = inicio.elapsed().as_secs() - ultimo.load(Ordering::Relaxed);
            let Some(falta) = PARADA.as_secs().checked_sub(parada).filter(|f| *f > 0) else {
                return;
            };
            tokio::time::sleep(Duration::from_secs(falta)).await;
        }
    };
    tokio::select! {
        r = passar(do_servidor, ao_cliente, inicio, &ultimo) => r,
        () = ida => Ok(()),
        () = vigia => Ok(()),
    }
}

async fn passar(
    mut de: impl AsyncRead + Unpin,
    mut para: impl AsyncWrite + Unpin,
    inicio: Instant,
    ultimo: &AtomicU64,
) -> io::Result<()> {
    let mut pedaco = vec![0u8; 16 * 1024];
    loop {
        let n = de.read(&mut pedaco).await?;
        if n == 0 {
            return para.shutdown().await;
        }
        ultimo.store(inicio.elapsed().as_secs(), Ordering::Relaxed);
        para.write_all(&pedaco[..n]).await?;
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    async fn trava(permitir_privados: bool) -> TravaNavegador {
        let op = OpcoesWeb {
            permitir_privados,
            ..Default::default()
        };
        TravaNavegador::iniciar(op, None).await.unwrap()
    }

    /// Manda `pedido` à trava, encerra o envio e devolve tudo que voltar.
    async fn conversar(t: &TravaNavegador, pedido: &str) -> String {
        let mut c = TcpStream::connect(t.endereco).await.unwrap();
        c.write_all(pedido.as_bytes()).await.unwrap();
        c.shutdown().await.unwrap();
        let mut r = Vec::new();
        c.read_to_end(&mut r).await.unwrap();
        String::from_utf8_lossy(&r).into_owned()
    }

    /// Servidor que devolve o que recebeu até o outro lado parar de mandar.
    async fn eco() -> SocketAddr {
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = l.local_addr().unwrap();
        tokio::spawn(async move {
            while let Ok((mut s, _)) = l.accept().await {
                tokio::spawn(async move {
                    let (mut r, mut w) = s.split();
                    let _ = tokio::io::copy(&mut r, &mut w).await;
                });
            }
        });
        end
    }

    #[tokio::test]
    async fn pedido_comum_vai_reescrito_e_com_o_corpo() {
        let (t, end) = (trava(true).await, eco().await);
        let r = conversar(
            &t,
            &format!(
                "POST http://{end}/a?b=1 HTTP/1.1\r\nHost: mentira.com\r\nProxy-Connection: \
                 keep-alive\r\nX-Um: 1\r\nContent-Length: 5\r\n\r\ncorpo"
            ),
        )
        .await;
        assert_eq!(
            r,
            format!(
                "POST /a?b=1 HTTP/1.1\r\nHost: {end}\r\nX-Um: 1\r\nContent-Length: 5\r\n\
                 Connection: close\r\n\r\ncorpo"
            )
        );
    }

    #[tokio::test]
    async fn connect_vira_tunel() {
        let (t, end) = (trava(true).await, eco().await);
        let r = conversar(&t, &format!("CONNECT {end} HTTP/1.1\r\n\r\nolá")).await;
        assert_eq!(r, "HTTP/1.1 200 Connection Established\r\n\r\nolá");
    }

    #[tokio::test]
    async fn rede_interna_e_recusada() {
        let (t, end) = (trava(false).await, eco().await);
        for pedido in [
            format!("CONNECT {end} HTTP/1.1\r\n\r\n"),
            format!("CONNECT localhost:{} HTTP/1.1\r\n\r\n", end.port()),
            "CONNECT [::1]:443 HTTP/1.1\r\n\r\n".into(),
            "GET http://169.254.169.254/latest/meta-data HTTP/1.1\r\n\r\n".into(),
        ] {
            let r = conversar(&t, &pedido).await;
            assert!(r.starts_with("HTTP/1.1 403"), "{pedido}: {r}");
        }
    }

    #[tokio::test]
    async fn lixo_da_400() {
        let t = trava(true).await;
        for pedido in [
            "oi\r\n\r\n",
            "GET /so-caminho HTTP/1.1\r\n\r\n",
            "GET ftp://x/ HTTP/1.1\r\n\r\n",
            "CONNECT a@b/c:1 HTTP/1.1\r\n\r\n",
            "sem fim",
        ] {
            let r = conversar(&t, pedido).await;
            assert!(r.starts_with("HTTP/1.1 400"), "{pedido}: {r}");
        }
    }

    /// Negativo de SSRF pelo navegador de verdade: a página tenta chegar à rede interna por
    /// todos os caminhos e nada bate no servidor.
    #[tokio::test]
    async fn chrome_travado_nao_alcanca_a_rede_interna() {
        let Some(chrome) = std::env::var_os("ZYLOS_CHROME")
            .map(std::path::PathBuf::from)
            .or_else(zylos_browser::cdp::achar_executavel)
        else {
            eprintln!("sem Chrome: teste pulado");
            return;
        };
        let _um = crate::navegador::UM_CHROME.lock().await;
        for (permitir_privados, chega) in [(true, true), (false, false)] {
            let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let porta = l.local_addr().unwrap().port();
            let batidas = Arc::new(AtomicU64::new(0));
            let contador = batidas.clone();
            tokio::spawn(async move {
                while let Ok((mut s, _)) = l.accept().await {
                    contador.fetch_add(1, Ordering::Relaxed);
                    let _ = s
                        .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\noi")
                        .await;
                }
            });
            let pagina = format!(
                "data:text/html,<iframe src='http://127.0.0.1:{porta}/a'></iframe>\
                 <img src='http://localhost:{porta}/b'>\
                 <script>fetch('http://[::ffff:127.0.0.1]:{porta}/c',{{mode:'no-cors'}});\
                 new WebSocket('ws://127.0.0.1:{porta}/d')</script>"
            );
            let t = trava(permitir_privados).await;
            let perfil = tempfile::tempdir().unwrap();
            let saida = tokio::process::Command::new(&chrome)
                .args(["--headless=new", "--no-sandbox", "--disable-gpu"])
                .args(["--virtual-time-budget=3000", "--dump-dom"])
                .arg(format!("--user-data-dir={}", perfil.path().display()))
                .env("TMPDIR", perfil.path())
                .args(t.argumentos())
                .arg(pagina)
                .kill_on_drop(true)
                .output();
            let saida = tokio::time::timeout(Duration::from_secs(60), saida)
                .await
                .unwrap()
                .unwrap();
            let dom = String::from_utf8_lossy(&saida.stdout);
            assert!(dom.contains("<iframe"), "a página não abriu: {dom}");
            assert_eq!(batidas.load(Ordering::Relaxed) > 0, chega);
        }
    }

    #[test]
    fn websocket_mantem_a_troca_de_protocolo() {
        let p = entender(
            "GET http://a.com/ws HTTP/1.1\r\nConnection: Upgrade\r\nUpgrade: websocket\r\n\r\n",
        )
        .unwrap();
        let c = p.cabecalho.unwrap();
        assert!(
            c.contains("Upgrade: websocket\r\nConnection: Upgrade\r\n"),
            "{c}"
        );
    }
}
