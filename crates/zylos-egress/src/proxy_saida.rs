//! Proxy de saída (F56.12): o código do sandbox só tem marcadores; aqui o marcador vira a
//! chave real só nos hosts que a política manda injetar, o resto é negado ou passa sem chave,
//! e cada pedido fica no log com a versão da política.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::Path;
use std::sync::Arc;

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;
use tokio::sync::{Mutex, RwLock};
use tokio::task::JoinHandle;
use tracing::error;

use crate::mitm::Autoridade;
use crate::saida::{
    aviso_nao_inspecionado, Acao, Caso, Desfecho, GerentePolitica, Injetor, Log, Politica, Registro,
};

/// Configuracao do proxy de saida.
pub struct Config {
    pub politica: GerentePolitica,
    pub injetor: Arc<dyn Injetor>,
    pub log: Log,
    /// Certificados PEM extras em que o proxy confia ao falar com o destino (testes).
    pub raizes_destino_pem: Vec<String>,
    /// Teto do corpo do pedido, em bytes. Padrao sugerido 32 MiB.
    pub max_corpo: usize,
    /// Teto do corpo da resposta, em bytes: ela fica inteira na memoria para trocar a chave pelo
    /// marcador. Maior que o do pedido, porque por aqui passam pacotes baixados.
    pub max_resposta: usize,
}

/// Proxy HTTP local de saida para o codigo que o agente roda no sandbox.
pub struct ProxySaida {
    endereco: SocketAddr,
    ca_pem: String,
    politica: Arc<RwLock<GerentePolitica>>,
    log: Arc<Mutex<Log>>,
    tarefa: JoinHandle<()>,
}

#[derive(Clone)]
struct Estado {
    politica: Arc<RwLock<GerentePolitica>>,
    injetor: Arc<dyn Injetor>,
    log: Arc<Mutex<Log>>,
    cliente: reqwest::Client,
    max_corpo: usize,
    max_resposta: usize,
    autoridade: Arc<Autoridade>,
}

const HOP_BY_HOP: &[&str] = &[
    "connection",
    "proxy-connection",
    "proxy-authorization",
    "keep-alive",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
    "host",
];

fn eh_hop(c: &str) -> bool {
    HOP_BY_HOP.iter().any(|h| h.eq_ignore_ascii_case(c))
}

impl ProxySaida {
    /// Escuta em 127.0.0.1:0 e comeca a atender.
    pub async fn iniciar(cfg: Config) -> std::io::Result<Self> {
        let ouvinte = TcpListener::bind("127.0.0.1:0").await?;
        let endereco = ouvinte.local_addr()?;

        let autoridade = Autoridade::nova().map_err(std::io::Error::other)?;
        let ca_pem = autoridade.ca_pem();

        let mut construtor = reqwest::Client::builder()
            .use_rustls_tls()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(std::time::Duration::from_secs(120));

        for pem in &cfg.raizes_destino_pem {
            if let Ok(cert) = reqwest::Certificate::from_pem(pem.as_bytes()) {
                construtor = construtor.add_root_certificate(cert);
            }
        }

        let politica_arc = Arc::new(RwLock::new(cfg.politica));
        let construtor = construtor.dns_resolver(Arc::new(Resolvedor {
            politica: Arc::clone(&politica_arc),
        }));
        let cliente = construtor.build().map_err(std::io::Error::other)?;

        let estado = Estado {
            politica: politica_arc,
            injetor: cfg.injetor,
            log: Arc::new(Mutex::new(cfg.log)),
            cliente,
            max_corpo: cfg.max_corpo,
            max_resposta: cfg.max_resposta,
            autoridade: Arc::new(autoridade),
        };

        let (politica, log) = (estado.politica.clone(), estado.log.clone());
        let tarefa = tokio::spawn(async move {
            loop {
                match ouvinte.accept().await {
                    Ok((fluxo, _)) => {
                        let est = estado.clone();
                        tokio::spawn(async move {
                            let servico = service_fn(move |req| {
                                let est = est.clone();
                                async move { tratar_pedido(est, req).await }
                            });
                            if let Err(e) = http1::Builder::new()
                                .serve_connection(TokioIo::new(fluxo), servico)
                                .with_upgrades()
                                .await
                            {
                                error!("erro na conexao: {}", e);
                            }
                        });
                    }
                    Err(e) => {
                        error!("erro ao aceitar: {}", e);
                    }
                }
            }
        });

        Ok(Self {
            endereco,
            ca_pem,
            politica,
            log,
            tarefa,
        })
    }

    pub fn endereco(&self) -> SocketAddr {
        self.endereco
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.endereco.port())
    }

    pub fn ca_pem(&self) -> &str {
        &self.ca_pem
    }

    /// Arquivo de CAs para o sandbox: a CA do proxy e as raízes da Mozilla. Só a do proxy
    /// não basta: num túnel (`Permitir`) o programa vê o certificado verdadeiro do site.
    pub fn pacote_ca_pem(&self) -> String {
        let mut s = self.ca_pem.clone();
        if !s.ends_with('\n') {
            s.push('\n');
        }
        for c in webpki_root_certs::TLS_SERVER_ROOT_CERTS {
            s.push_str(&pem::encode(&pem::Pem::new(
                "CERTIFICATE",
                c.as_ref().to_vec(),
            )));
        }
        s
    }

    /// Variaveis para o processo do sandbox.
    pub fn ambiente(&self, caminho_ca: &Path) -> Vec<(String, String)> {
        let u = self.url();
        let c = caminho_ca.display().to_string();
        vec![
            ("HTTP_PROXY".into(), u.clone()),
            ("HTTPS_PROXY".into(), u.clone()),
            ("http_proxy".into(), u.clone()),
            ("https_proxy".into(), u.clone()),
            ("NO_PROXY".into(), String::new()),
            ("no_proxy".into(), String::new()),
            ("SSL_CERT_FILE".into(), c.clone()),
            ("REQUESTS_CA_BUNDLE".into(), c.clone()),
            ("CURL_CA_BUNDLE".into(), c.clone()),
            ("NODE_EXTRA_CA_CERTS".into(), c),
        ]
    }

    pub async fn trocar_politica(
        &self,
        p: Politica,
        casos: &[Caso],
    ) -> Result<String, Vec<String>> {
        self.politica.write().await.trocar(p, casos)
    }

    pub async fn registros(&self, n: usize) -> Vec<Registro> {
        self.log.lock().await.recentes(n)
    }

    pub fn parar(self) {
        self.tarefa.abort();
    }
}

/// Pedido que chega ao proxy: CONNECT ou forma absoluta (`GET http://host/...`).
async fn tratar_pedido(
    est: Estado,
    req: Request<Incoming>,
) -> Result<Response<Full<Bytes>>, hyper::Error> {
    if req.method() == hyper::Method::CONNECT {
        return tratar_connect(est, req).await;
    }
    let uri = req.uri();
    let (Some("http"), Some(auth)) = (uri.scheme_str(), uri.authority()) else {
        return Ok(resposta_erro(
            StatusCode::BAD_REQUEST,
            "zylos: o proxy de saída só aceita CONNECT ou pedido http:// em forma absoluta",
        ));
    };
    let host = auth.host().trim_matches(['[', ']']).to_ascii_lowercase();
    let porta = auth.port_u16().unwrap_or(80);
    atender(est, "http", host, porta, req).await
}

/// IP que não é da internet pública: loopback, rede privada, link-local, CGNAT, sem
/// endereço, e os mesmos escondidos em IPv6 (mapeado `::ffff:a.b.c.d`, ULA, link-local).
pub fn ip_interno(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            let o = v.octets();
            v.is_loopback()
                || v.is_private()
                || v.is_link_local()
                || v.is_unspecified()
                || v.is_broadcast()
                || v.is_multicast()
                || v.is_documentation()
                || o[0] == 0
                || (o[0] == 100 && (o[1] & 0xc0) == 64)
                || (o[0] == 192 && o[1] == 0 && o[2] == 0)
                || (o[0] == 198 && (o[1] == 18 || o[1] == 19))
                || o[0] >= 240
        }
        IpAddr::V6(v) => {
            if let Some(v4) = v.to_ipv4_mapped() {
                return ip_interno(IpAddr::V4(v4));
            }
            let s = v.segments();
            if s[0] == 0x0064 && s[1] == 0xff9b {
                if s[2] == 0x0001 {
                    return true;
                }
                if s[2] == 0 && s[3] == 0 && s[4] == 0 && s[5] == 0 {
                    let v4 = Ipv4Addr::new(
                        (s[6] >> 8) as u8,
                        (s[6] & 0xff) as u8,
                        (s[7] >> 8) as u8,
                        (s[7] & 0xff) as u8,
                    );
                    return ip_interno(IpAddr::V4(v4));
                }
            }
            if s[0] == 0x2002 {
                let v4 = Ipv4Addr::new(
                    (s[1] >> 8) as u8,
                    (s[1] & 0xff) as u8,
                    (s[2] >> 8) as u8,
                    (s[2] & 0xff) as u8,
                );
                return ip_interno(IpAddr::V4(v4));
            }
            // `::ffff:0:a.b.c.d` (traduzido) e `::a.b.c.d` (antigo) também levam um IPv4 dentro.
            if s[..4] == [0; 4] && matches!((s[4], s[5]), (0xffff, 0) | (0, 0)) {
                let [a, b] = s[6].to_be_bytes();
                let [c, d] = s[7].to_be_bytes();
                return ip_interno(IpAddr::V4(Ipv4Addr::new(a, b, c, d)));
            }
            let s0 = s[0];
            v.is_loopback()
                || v.is_unspecified()
                || v.is_multicast()
                || (s0 & 0xfe00) == 0xfc00
                || (s0 & 0xffc0) == 0xfe80
                || (s0 & 0xffc0) == 0xfec0
                || (s0 == 0x2001 && s[1] == 0x0db8)
                // Teredo: túnel que leva um IPv4 escondido.
                || (s0 == 0x2001 && s[1] == 0)
        }
    }
}

fn tem_regra_exata(pol: &Politica, host: &str) -> bool {
    pol.regras.iter().any(|r| r.host.eq_ignore_ascii_case(host))
}

/// Destino interno só sai com regra exata para ele: um curinga ou o padrão da política não
/// abrem o computador nem a rede da casa. Só serve para negar cedo com mensagem clara;
/// a conexão em si usa os endereços conferidos por `enderecos`.
async fn interno_sem_regra(pol: &Politica, host: &str, porta: u16) -> bool {
    if tem_regra_exata(pol, host) {
        return false;
    }
    if host == "localhost" || host.ends_with(".localhost") {
        return true;
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        return ip_interno(ip);
    }
    match tokio::net::lookup_host((host, porta)).await {
        Ok(enderecos) => enderecos.into_iter().any(|a| ip_interno(a.ip())),
        Err(_) => false, // não resolve: o envio falha sozinho
    }
}

/// Resolve uma vez e confere os IPs: sem regra exata, qualquer IP interno (ou localhost)
/// nega a conexão. O chamador só conecta nos endereços devolvidos, sem resolver de novo.
async fn enderecos(
    politica: &Arc<RwLock<GerentePolitica>>,
    host: &str,
    porta: u16,
) -> std::io::Result<Vec<SocketAddr>> {
    let pol = politica.read().await;
    let exata = tem_regra_exata(pol.ativa(), host);
    drop(pol);
    if !exata && (host == "localhost" || host.ends_with(".localhost")) {
        return Err(negado(host));
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        if !exata && ip_interno(ip) {
            return Err(negado(host));
        }
        return Ok(vec![SocketAddr::new(ip, porta)]);
    }
    let lista: Vec<SocketAddr> = tokio::net::lookup_host((host, porta)).await?.collect();
    if lista.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("o nome {host} não resolveu"),
        ));
    }
    if !exata && lista.iter().any(|a| ip_interno(a.ip())) {
        return Err(negado(host));
    }
    Ok(lista)
}

fn negado(host: &str) -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::PermissionDenied,
        format!("o nome {host} aponta para um endereço interno"),
    )
}

/// Resolve o nome uma vez e devolve só os endereços conferidos; o reqwest conecta neles.
struct Resolvedor {
    politica: Arc<RwLock<GerentePolitica>>,
}

impl reqwest::dns::Resolve for Resolvedor {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let politica = Arc::clone(&self.politica);
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let lista = enderecos(&politica, &host, 0).await?;
            Ok(Box::new(lista.into_iter()) as reqwest::dns::Addrs)
        })
    }
}

/// Decisão e versão lidas sob o mesmo lock.
async fn decidir(est: &Estado, host: &str, porta: u16) -> (Acao, String) {
    let (politica, versao) = {
        let pol = est.politica.read().await;
        (pol.ativa().clone(), pol.versao())
    };
    let acao = politica.decidir(host);
    let acao = if acao != Acao::Negar && interno_sem_regra(&politica, host, porta).await {
        Acao::Negar
    } else {
        acao
    };
    (acao, versao)
}

/// Encaminha um pedido comum (direto em http:// ou já dentro do TLS aberto pelo proxy).
async fn atender(
    est: Estado,
    esquema: &'static str,
    host: String,
    porta: u16,
    req: Request<Incoming>,
) -> Result<Response<Full<Bytes>>, hyper::Error> {
    let caminho = req
        .uri()
        .path_and_query()
        .map(|pq| pq.as_str().to_string())
        .unwrap_or_else(|| "/".to_string());
    let (acao, versao) = decidir(&est, &host, porta).await;

    let metodo_str = req.method().to_string();

    match acao {
        Acao::Negar => {
            let cabecalhos: Vec<(String, String)> = req
                .headers()
                .iter()
                .map(|(n, v)| (n.to_string(), v.to_str().unwrap_or("").to_string()))
                .collect();
            let corpo_vazio: Vec<u8> = Vec::new();
            let negados = est.injetor.negados(&cabecalhos, &corpo_vazio);
            let reg = Registro::novo(&metodo_str, &host, Desfecho::Negado, &versao);
            let mut r = reg;
            r.segredos_negados = negados;
            est.log.lock().await.registrar(r);
            let msg = format!("zylos: saída para {} negada pela política {}", host, versao);
            Ok(resposta_erro(StatusCode::FORBIDDEN, &msg))
        }
        Acao::Injetar | Acao::Permitir => {
            let partes = req.into_parts();
            let corpo_res = http_body_util::Limited::new(partes.1, est.max_corpo)
                .collect()
                .await;
            let corpo_bytes = match corpo_res {
                Ok(c) => c.to_bytes(),
                Err(_) => {
                    let reg = Registro::novo(&metodo_str, &host, Desfecho::Erro, &versao);
                    est.log.lock().await.registrar(reg);
                    return Ok(resposta_erro(
                        StatusCode::PAYLOAD_TOO_LARGE,
                        &format!(
                            "zylos: corpo do pedido passou de {} bytes ou falhou",
                            est.max_corpo
                        ),
                    ));
                }
            };

            let mut corpo_vec = corpo_bytes.to_vec();
            let mut cabecalhos: Vec<(String, String)> = partes
                .0
                .headers
                .iter()
                // Content-Length sai: a troca do marcador muda o tamanho do corpo.
                .filter(|(n, _)| !eh_hop(n.as_str()) && *n != "content-length")
                .map(|(n, v)| (n.to_string(), v.to_str().unwrap_or("").to_string()))
                .collect();

            let segredos_negados = if acao == Acao::Injetar {
                est.injetor.trocar(&host, &mut cabecalhos, &mut corpo_vec)
            } else {
                est.injetor.negados(&cabecalhos, &corpo_vec)
            };

            let hp = if host.contains(':') {
                format!("[{host}]")
            } else {
                host.clone()
            };
            let url_destino = format!("{esquema}://{hp}:{porta}{caminho}");
            let metodo_req = partes.0.method.clone();

            let mut rb = est.cliente.request(metodo_req, &url_destino);
            for (nome, valor) in &cabecalhos {
                rb = rb.header(nome.as_str(), valor.as_str());
            }
            rb = rb.body(corpo_vec.clone());

            match rb.send().await {
                Ok(resp) => {
                    let status = resp.status();
                    let resp_cabecalhos: Vec<(String, String)> = resp
                        .headers()
                        .iter()
                        .filter(|(n, _)| !eh_hop(n.as_str()) && *n != "content-length")
                        .map(|(n, v)| (n.to_string(), v.to_str().unwrap_or("").to_string()))
                        .collect();
                    let mut resp_corpo = match ler_ate(resp, est.max_resposta).await {
                        Ok(b) => b,
                        Err(motivo) => {
                            let reg = Registro::novo(&metodo_str, &host, Desfecho::Erro, &versao);
                            est.log.lock().await.registrar(reg);
                            return Ok(resposta_erro(
                                StatusCode::BAD_GATEWAY,
                                &format!("zylos: resposta de {host}: {motivo}"),
                            ));
                        }
                    };

                    est.injetor.mascarar(&mut resp_corpo);

                    let desfecho = if acao == Acao::Injetar {
                        Desfecho::Injetado
                    } else {
                        Desfecho::Permitido
                    };
                    let mut reg = Registro::novo(&metodo_str, &host, desfecho, &versao);
                    reg.segredos_negados = segredos_negados;
                    est.log.lock().await.registrar(reg);

                    let mut r = Response::new(Full::new(Bytes::from(resp_corpo)));
                    *r.status_mut() = status;
                    for (n, v) in resp_cabecalhos {
                        if let (Ok(n), Ok(v)) = (
                            hyper::header::HeaderName::from_bytes(n.as_bytes()),
                            hyper::header::HeaderValue::from_str(&v),
                        ) {
                            r.headers_mut().append(n, v);
                        }
                    }
                    Ok(r)
                }
                Err(e) => {
                    let reg = Registro::novo(&metodo_str, &host, Desfecho::Erro, &versao);
                    est.log.lock().await.registrar(reg);
                    let msg = format!("zylos: erro ao falar com {}: {}", host, e);
                    Ok(resposta_erro(StatusCode::BAD_GATEWAY, &msg))
                }
            }
        }
    }
}

/// O corpo da resposta, parando no teto em vez de guardar tudo o que o destino mandar (277).
async fn ler_ate(mut resp: reqwest::Response, teto: usize) -> Result<Vec<u8>, String> {
    let mut corpo = Vec::new();
    while let Some(parte) = resp.chunk().await.map_err(|_| "erro ao ler".to_string())? {
        if corpo.len() + parte.len() > teto {
            return Err(format!("passou de {teto} bytes"));
        }
        corpo.extend_from_slice(&parte);
    }
    Ok(corpo)
}

async fn tratar_connect(
    est: Estado,
    req: Request<Incoming>,
) -> Result<Response<Full<Bytes>>, hyper::Error> {
    let auth = req.uri().authority().cloned();
    let (host, porta) = match &auth {
        Some(a) => (
            a.host().trim_matches(['[', ']']).to_ascii_lowercase(),
            a.port_u16().unwrap_or(443),
        ),
        None => {
            return Ok(resposta_erro(
                StatusCode::BAD_REQUEST,
                "zylos: CONNECT sem authority",
            ))
        }
    };

    let (acao, versao) = decidir(&est, &host, porta).await;

    match acao {
        Acao::Negar => {
            let reg = Registro::novo("CONNECT", &host, Desfecho::Negado, &versao);
            est.log.lock().await.registrar(reg);
            let msg = format!("zylos: saída para {} negada pela política {}", host, versao);
            Ok(resposta_erro(StatusCode::FORBIDDEN, &msg))
        }
        Acao::Permitir => {
            let mut reg = Registro::novo("CONNECT", &host, Desfecho::Tunel, &versao);
            reg.inspecionado = false;
            reg.aviso = aviso_nao_inspecionado(&host, &est.injetor.segredos());
            est.log.lock().await.registrar(reg);

            tokio::spawn(async move {
                match hyper::upgrade::on(req).await {
                    Ok(cliente_io) => {
                        let mut cliente_io = TokioIo::new(cliente_io);
                        // Conecta só nos endereços conferidos, sem resolver o nome de novo.
                        let conexao = match enderecos(&est.politica, &host, porta).await {
                            Ok(lista) => tokio::net::TcpStream::connect(&*lista).await,
                            Err(e) => Err(e),
                        };
                        match conexao {
                            Ok(mut destino) => {
                                let _ =
                                    tokio::io::copy_bidirectional(&mut cliente_io, &mut destino)
                                        .await;
                            }
                            Err(e) => {
                                error!("erro tunel {}: {}", host, e);
                            }
                        }
                    }
                    Err(e) => {
                        error!("erro upgrade {}: {}", host, e);
                    }
                }
            });

            Ok(Response::new(Full::new(Bytes::new())))
        }
        Acao::Injetar => {
            let est_clone = est.clone();
            let host_clone = host.clone();
            let porta_clone = porta;
            let versao_clone = versao.clone();

            tokio::spawn(async move {
                match hyper::upgrade::on(req).await {
                    Ok(cliente_io) => match est_clone.autoridade.aceitador(&host_clone) {
                        Ok(aceitador) => match aceitador.accept(TokioIo::new(cliente_io)).await {
                            Ok(tls) => {
                                let io = TokioIo::new(tls);
                                let svc = service_fn(move |r| {
                                    let est = est_clone.clone();
                                    let h = host_clone.clone();
                                    let p = porta_clone;
                                    async move { atender(est, "https", h, p, r).await }
                                });
                                if let Err(e) =
                                    http1::Builder::new().serve_connection(io, svc).await
                                {
                                    error!("erro https mitm: {}", e);
                                }
                            }
                            Err(e) => {
                                error!("erro tls accept: {}", e);
                            }
                        },
                        Err(e) => {
                            error!("erro aceitador: {}", e);
                        }
                    },
                    Err(e) => {
                        error!("erro upgrade inject: {}", e);
                    }
                }
            });

            let mut reg = Registro::novo("CONNECT", &host, Desfecho::Injetado, &versao_clone);
            reg.inspecionado = true;
            est.log.lock().await.registrar(reg);

            Ok(Response::new(Full::new(Bytes::new())))
        }
    }
}

fn resposta_erro(status: StatusCode, msg: &str) -> Response<Full<Bytes>> {
    let mut r = Response::new(Full::new(Bytes::from(msg.to_string())));
    *r.status_mut() = status;
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ip_interno_pega_os_disfarces() {
        for t in [
            "127.0.0.1",
            "10.1.2.3",
            "192.168.0.1",
            "169.254.1.1",
            "100.64.0.1",
            "0.0.0.0",
            "::1",
            "::ffff:127.0.0.1",
            "::ffff:192.168.1.1",
            "fe80::1",
            "fd00::1",
        ] {
            assert!(ip_interno(t.parse().unwrap()), "{t}");
        }
        for t in ["8.8.8.8", "2606:4700::1111", "100.128.0.1"] {
            assert!(!ip_interno(t.parse().unwrap()), "{t}");
        }
    }

    #[tokio::test]
    async fn nome_que_resolve_para_dentro_e_interno() {
        let pol = Politica {
            regras: vec![],
            padrao: Acao::Permitir,
        };
        assert!(interno_sem_regra(&pol, "localhost", 80).await);
        let com_regra = Politica {
            regras: vec![crate::saida::Regra {
                host: "localhost".into(),
                acao: Acao::Permitir,
            }],
            padrao: Acao::Negar,
        };
        assert!(!interno_sem_regra(&com_regra, "localhost", 80).await);
    }

    #[test]
    fn ip_interno_cobre_os_novos_blocos() {
        for ip in [
            "::ffff:0:7f00:1",
            "::7f00:1",
            "2001:0:1::7f00:1",
            "::1",
            "::",
        ] {
            assert!(ip_interno(ip.parse::<IpAddr>().unwrap()), "{ip}");
        }
        assert!(ip_interno("64:ff9b::7f00:1".parse::<IpAddr>().unwrap()));
        assert!(ip_interno("2002:7f00:1::".parse::<IpAddr>().unwrap()));
        assert!(ip_interno("224.0.0.1".parse::<IpAddr>().unwrap()));
        assert!(ip_interno("240.0.0.1".parse::<IpAddr>().unwrap()));
        assert!(!ip_interno("64:ff9b::808:808".parse::<IpAddr>().unwrap()));
    }

    fn com_politica(p: Politica) -> GerentePolitica {
        let caso = crate::saida::Caso {
            host: "localhost".into(),
            esperado: p.decidir("localhost"),
        };
        GerentePolitica::nova(p, &[caso]).unwrap()
    }

    #[tokio::test]
    async fn enderecos_nega_localhost_sem_regra_e_aceita_com_regra() {
        let pol = Politica {
            regras: vec![],
            padrao: Acao::Permitir,
        };
        let gerente = Arc::new(RwLock::new(com_politica(pol)));
        assert!(enderecos(&gerente, "localhost", 80).await.is_err());
        let com_regra = Politica {
            regras: vec![crate::saida::Regra {
                host: "localhost".into(),
                acao: Acao::Permitir,
            }],
            padrao: Acao::Negar,
        };
        let gerente = Arc::new(RwLock::new(com_politica(com_regra)));
        assert!(!enderecos(&gerente, "localhost", 80)
            .await
            .unwrap()
            .is_empty());
    }
}
