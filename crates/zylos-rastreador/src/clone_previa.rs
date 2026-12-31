//! Servidor da prévia do clone (F39.98): serve a pasta do clone em 127.0.0.1.
//!
//! Soltar o [`ServidorClone`] não fecha o servidor: a prévia continua depois que a ferramenta
//! acaba, até `fechar()` ou o limite de 4 h.

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{header, HeaderValue, Method, Request, StatusCode};
use axum::response::Response;
use axum::Router;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

/// Quanto tempo a prévia fica aberta sem ninguém fechar.
const LIMITE: std::time::Duration = std::time::Duration::from_secs(4 * 60 * 60);

/// Cabeçalho de segurança da prévia: sem script, para o clone não rodar código.
const CSP: &str = "script-src 'none'; object-src 'none'; frame-ancestors 'self' http://127.0.0.1:* http://localhost:* tauri://localhost https://tauri.localhost";

/// Servidor da prévia do clone, já ouvindo em 127.0.0.1 numa porta livre.
pub struct ServidorClone {
    url: String,
    parar: CancellationToken,
}

impl ServidorClone {
    /// Abre o servidor na pasta (canonicalizada) e devolve a URL da prévia.
    pub async fn abrir(pasta: &Path) -> std::io::Result<Self> {
        let pasta = std::fs::canonicalize(pasta)?;
        let listener = TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], 0))).await?;
        let porta = listener.local_addr()?.port();
        let url = format!("http://127.0.0.1:{porta}/");
        let parar = CancellationToken::new();
        let app = Router::new()
            .fallback(handler)
            .with_state(Arc::new(Estado { pasta, porta }));
        let fim = parar.clone();
        tokio::spawn(async move {
            // Quem guarda o token (o registro de prévias) fica sabendo que o tempo acabou.
            let relogio = fim.clone();
            let espera = async move {
                if tokio::time::timeout(LIMITE, relogio.cancelled())
                    .await
                    .is_err()
                {
                    relogio.cancel();
                }
            };
            let _ = axum::serve(listener, app)
                .with_graceful_shutdown(espera)
                .await;
            fim.cancel();
        });
        Ok(Self { url, parar })
    }

    /// A URL da prévia, com a barra final.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// O token de parar, para quem quiser fechar de fora.
    pub fn parar_quando(&self) -> CancellationToken {
        self.parar.clone()
    }

    /// Fecha o servidor agora.
    pub fn fechar(&self) {
        self.parar.cancel();
    }
}

/// O que o handler precisa: a pasta e a porta (para conferir o Host).
struct Estado {
    pasta: std::path::PathBuf,
    porta: u16,
}

async fn handler(State(estado): State<Arc<Estado>>, req: Request<axum::body::Body>) -> Response {
    // Só GET/HEAD: a prévia é só leitura.
    if !matches!(req.method(), &Method::GET | &Method::HEAD) {
        return resposta(StatusCode::METHOD_NOT_ALLOWED, Vec::new());
    }
    // Só o próprio endereço: evita DNS rebinding.
    let host_ok = req
        .headers()
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|h| {
            h == format!("127.0.0.1:{}", estado.porta) || h == format!("localhost:{}", estado.porta)
        });
    if !host_ok {
        return resposta(StatusCode::FORBIDDEN, Vec::new());
    }
    let caminho = match resolver(&estado.pasta, req.uri().path()) {
        Some(c) => c,
        None => return resposta(StatusCode::NOT_FOUND, Vec::new()),
    };
    let Ok(bytes) = tokio::fs::read(&caminho).await else {
        return resposta(StatusCode::NOT_FOUND, Vec::new());
    };
    let mut resp = resposta(StatusCode::OK, bytes);
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(tipo_por_extensao(&caminho)),
    );
    if req.method() == Method::HEAD {
        // HEAD: cabeçalhos iguais, corpo vazio.
        *resp.body_mut() = axum::body::Body::empty();
    }
    resp
}

/// O arquivo pedido, se existe e fica dentro da pasta.
fn resolver(pasta: &Path, bruto: &str) -> Option<std::path::PathBuf> {
    let decodificado = decodificar(bruto);
    let mut alvo = pasta.to_path_buf();
    for parte in decodificado.split('/') {
        if parte.is_empty() {
            continue;
        }
        // `..`, arquivo oculto e o que no Windows vira outra pasta ou disco: recusa antes de
        // tocar no disco.
        if parte.starts_with('.') || parte.contains(['\\', ':', '\0']) {
            return None;
        }
        alvo.push(parte);
    }
    if decodificado.ends_with('/') {
        alvo.push("index.html");
    }
    // Link simbólico para fora da pasta não vale.
    let alvo = std::fs::canonicalize(&alvo).ok()?;
    (alvo.starts_with(pasta) && alvo.is_file()).then_some(alvo)
}

/// Decodifica %XX. Sequência inválida fica como está (o caminho não casa com nada).
fn decodificar(bruto: &str) -> String {
    let bytes = bruto.as_bytes();
    let mut saida = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if let [b'%', hi, lo, ..] = bytes[i..] {
            if let (Some(hi), Some(lo)) = (hex(hi), hex(lo)) {
                saida.push(hi << 4 | lo);
                i += 3;
                continue;
            }
        }
        saida.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&saida).into_owned()
}

fn hex(b: u8) -> Option<u8> {
    char::from(b).to_digit(16).map(|d| d as u8)
}

/// Tipo pelo final do nome; o resto é binário genérico.
fn tipo_por_extensao(caminho: &Path) -> &'static str {
    match caminho
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("svg") => "image/svg+xml",
        Some("webp") => "image/webp",
        Some("avif") => "image/avif",
        Some("ico") => "image/x-icon",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        Some("otf") => "font/otf",
        Some("json") => "application/json",
        Some("txt") => "text/plain; charset=utf-8",
        Some("mp4") => "video/mp4",
        Some("webm") => "video/webm",
        _ => "application/octet-stream",
    }
}

/// Resposta com os cabeçalhos de segurança em toda resposta.
fn resposta(status: StatusCode, corpo: Vec<u8>) -> Response {
    Response::builder()
        .status(status)
        .header(header::CONTENT_SECURITY_POLICY, CSP)
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::CACHE_CONTROL, "no-store")
        .header(header::REFERRER_POLICY, "no-referrer")
        .body(axum::body::Body::from(Bytes::from(corpo)))
        .expect("resposta válida")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    /// HTTP cru: cliente nenhum limpa o caminho antes de mandar. Devolve a resposta inteira.
    async fn pedir(s: &ServidorClone, metodo: &str, caminho: &str, host: Option<&str>) -> String {
        let aqui = s.url()["http://".len()..].trim_end_matches('/');
        let mut tcp = tokio::net::TcpStream::connect(aqui).await.unwrap();
        let host = host.unwrap_or(aqui);
        let req =
            format!("{metodo} {caminho} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
        tcp.write_all(req.as_bytes()).await.unwrap();
        let mut r = String::new();
        tcp.read_to_string(&mut r).await.unwrap();
        r
    }

    fn codigo(resposta: &str) -> &str {
        resposta.split(' ').nth(1).unwrap_or_default()
    }

    #[tokio::test]
    async fn serve_so_a_pasta_e_so_para_este_computador() {
        let d = tempfile::tempdir().unwrap();
        let pasta = d.path().join("clone");
        std::fs::create_dir_all(pasta.join("recursos")).unwrap();
        std::fs::write(d.path().join("fora.txt"), "segredo").unwrap();
        std::fs::write(pasta.join("index.html"), "<h1>clone</h1>").unwrap();
        std::fs::write(pasta.join(".oculto"), "x").unwrap();
        std::fs::write(pasta.join("recursos/a b.css"), "p{}").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(d.path().join("fora.txt"), pasta.join("link.txt")).unwrap();
        let s = ServidorClone::abrir(&pasta).await.unwrap();

        let r = pedir(&s, "GET", "/", None).await;
        assert!(
            r.starts_with("HTTP/1.1 200") && r.ends_with("<h1>clone</h1>"),
            "{r}"
        );
        assert!(r.contains(CSP) && r.contains("nosniff") && r.contains("no-store"));
        let css = pedir(&s, "GET", "/recursos/a%20b.css?v=1", None).await;
        assert!(css.contains("text/css") && css.ends_with("p{}"), "{css}");
        let so_cabeca = pedir(&s, "HEAD", "/", None).await;
        assert!(so_cabeca.starts_with("HTTP/1.1 200") && so_cabeca.ends_with("\r\n\r\n"));
        for fuga in [
            "/../fora.txt",
            "/%2e%2e/fora.txt",
            "/..%5cfora.txt",
            "/recursos%5C..%5Cindex.html",
            "/C:%5Cfora.txt",
            "/.oculto",
            "/link.txt",
            "/recursos",
            "/recursos/",
        ] {
            assert_eq!(codigo(&pedir(&s, "GET", fuga, None).await), "404", "{fuga}");
        }
        let alheio = pedir(&s, "GET", "/", Some("exemplo.test")).await;
        assert_eq!(codigo(&alheio), "403");
        assert_eq!(codigo(&pedir(&s, "POST", "/", None).await), "405");

        s.fechar();
        let aqui = s.url()["http://".len()..].trim_end_matches('/').to_string();
        let mut fechou = false;
        for _ in 0..50 {
            fechou = tokio::net::TcpStream::connect(&aqui).await.is_err();
            if fechou {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        assert!(fechou, "a porta continuou aberta");
    }
}
