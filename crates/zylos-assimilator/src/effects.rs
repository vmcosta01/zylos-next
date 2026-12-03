//! Efeitos colaterais e os dublês locais que os capturam.
//!
//! Um porte que devolve o valor certo mas "esquece de mandar o webhook" precisa falhar. Por
//! isso o original roda com um servidor HTTP e um servidor SMTP falsos em `127.0.0.1:0`:
//! cada pedido vira um [`Efeito`] gravado, e a resposta sai das [`HttpResponseRule`] da skill.
//! O porte recebe as mesmas respostas pelo [`crate::porte::Ambiente`], então os dois lados veem
//! o mesmo mundo.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Um efeito colateral observado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Efeito {
    Http {
        metodo: String,
        /// Caminho com consulta (`/hook?x=1`) ou URL absoluta quando veio por proxy.
        url: String,
        /// Corpo em JSON quando der para ler como JSON; senão texto; vazio vira `null`.
        corpo: Value,
    },
    Email {
        de: String,
        para: Vec<String>,
        /// Mensagem sem os cabeçalhos que mudam a cada envio (`Date`, `Message-ID`).
        dados: String,
    },
}

impl Efeito {
    pub fn http(metodo: &str, url: &str, corpo: Value) -> Self {
        Efeito::Http {
            metodo: metodo.to_ascii_uppercase(),
            url: url.to_string(),
            corpo,
        }
    }

    /// Forma comparável: e-mail sem cabeçalhos voláteis, quebras de linha unificadas.
    pub fn normalizado(&self) -> Efeito {
        match self {
            Efeito::Email { de, para, dados } => Efeito::Email {
                de: de.clone(),
                para: para.clone(),
                dados: normalizar_email(dados),
            },
            outro => outro.clone(),
        }
    }
}

/// Resposta que o dublê HTTP devolve. `metodo` e `url` aceitam `*` como curinga.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HttpResponseRule {
    #[serde(default = "curinga")]
    pub metodo: String,
    pub url: String,
    #[serde(default = "status_ok")]
    pub status: u16,
    #[serde(default)]
    pub corpo: String,
}

fn curinga() -> String {
    "*".into()
}
fn status_ok() -> u16 {
    200
}

impl HttpResponseRule {
    pub fn nova(metodo: &str, url: &str, status: u16, corpo: &str) -> Self {
        HttpResponseRule {
            metodo: metodo.into(),
            url: url.into(),
            status,
            corpo: corpo.into(),
        }
    }
}

/// Casa `texto` com `padrao`, em que `*` vale qualquer sequência (inclusive vazia).
pub fn casa_curinga(padrao: &str, texto: &str) -> bool {
    let p: Vec<char> = padrao.chars().collect();
    let t: Vec<char> = texto.chars().collect();
    let (mut i, mut j) = (0usize, 0usize);
    let (mut estrela, mut volta) = (None::<usize>, 0usize);
    while j < t.len() {
        if i < p.len() && p[i] != '*' && p[i] == t[j] {
            i += 1;
            j += 1;
        } else if i < p.len() && p[i] == '*' {
            estrela = Some(i);
            volta = j;
            i += 1;
        } else if let Some(e) = estrela {
            i = e + 1;
            volta += 1;
            j = volta;
        } else {
            return false;
        }
    }
    while i < p.len() && p[i] == '*' {
        i += 1;
    }
    i == p.len()
}

/// A primeira regra que casa decide; sem regra, `404` com corpo vazio.
pub fn resposta_para(regras: &[HttpResponseRule], metodo: &str, url: &str) -> (u16, String) {
    regras
        .iter()
        .find(|r| {
            casa_curinga(&r.metodo.to_ascii_uppercase(), &metodo.to_ascii_uppercase())
                && casa_curinga(&r.url, url)
        })
        .map(|r| (r.status, r.corpo.clone()))
        .unwrap_or((404, String::new()))
}

/// Corpo cru em JSON quando possível.
pub fn corpo_como_valor(cru: &[u8]) -> Value {
    if cru.is_empty() {
        return Value::Null;
    }
    let texto = String::from_utf8_lossy(cru).to_string();
    serde_json::from_str(&texto).unwrap_or(Value::String(texto))
}

fn normalizar_email(dados: &str) -> String {
    let dados = dados.replace("\r\n", "\n");
    let (cab, corpo) = match dados.split_once("\n\n") {
        Some((c, b)) => (c.to_string(), Some(b.to_string())),
        None => (dados.clone(), None),
    };
    let cab: Vec<&str> = cab
        .lines()
        .filter(|l| {
            let m = l.to_ascii_lowercase();
            !(m.starts_with("date:") || m.starts_with("message-id:"))
        })
        .collect();
    let mut s = cab.join("\n");
    if let Some(b) = corpo {
        s.push_str("\n\n");
        s.push_str(b.trim_end());
    }
    s
}

type Gravados = Arc<Mutex<Vec<Efeito>>>;

struct Servidor {
    endereco: SocketAddr,
    gravados: Gravados,
    parar: Arc<AtomicBool>,
    fio: Option<JoinHandle<()>>,
}

impl Servidor {
    fn iniciar(
        atender: impl Fn(TcpStream, &Gravados) + Send + 'static,
    ) -> std::io::Result<Servidor> {
        let ouvinte = TcpListener::bind("127.0.0.1:0")?;
        ouvinte.set_nonblocking(true)?;
        let endereco = ouvinte.local_addr()?;
        let gravados: Gravados = Arc::default();
        let parar = Arc::new(AtomicBool::new(false));
        let (g, p) = (gravados.clone(), parar.clone());
        let fio = std::thread::spawn(move || {
            while !p.load(Ordering::SeqCst) {
                match ouvinte.accept() {
                    Ok((conexao, _)) => {
                        let _ = conexao.set_nonblocking(false);
                        let _ = conexao.set_read_timeout(Some(Duration::from_secs(10)));
                        atender(conexao, &g);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => std::thread::sleep(Duration::from_millis(5)),
                }
            }
        });
        Ok(Servidor {
            endereco,
            gravados,
            parar,
            fio: Some(fio),
        })
    }

    fn tirar(&self) -> Vec<Efeito> {
        std::mem::take(&mut *self.gravados.lock().unwrap_or_else(|e| e.into_inner()))
    }
}

impl Drop for Servidor {
    fn drop(&mut self) {
        self.parar.store(true, Ordering::SeqCst);
        if let Some(f) = self.fio.take() {
            let _ = f.join();
        }
    }
}

/// Dublê HTTP em `127.0.0.1:0`. Serve tanto como servidor (`http://127.0.0.1:porta/caminho`)
/// quanto como proxy (`HTTP_PROXY`), caso em que a URL gravada é a absoluta. `CONNECT` (HTTPS
/// por proxy) é gravado só com o destino e recusado: o original precisa aceitar a URL base
/// por variável (`ZYLOS_HTTP_DUBLE`) para o corpo ser gravado.
pub struct SinkHttp {
    servidor: Servidor,
}

impl SinkHttp {
    pub fn iniciar(regras: Vec<HttpResponseRule>) -> std::io::Result<SinkHttp> {
        let regras = Arc::new(regras);
        let servidor = Servidor::iniciar(move |c, g| atender_http(c, g, &regras))?;
        Ok(SinkHttp { servidor })
    }
    pub fn endereco(&self) -> SocketAddr {
        self.servidor.endereco
    }
    pub fn url_base(&self) -> String {
        format!("http://{}", self.servidor.endereco)
    }
    /// Devolve e esvazia os efeitos gravados até agora.
    pub fn tirar(&self) -> Vec<Efeito> {
        self.servidor.tirar()
    }
}

fn atender_http(conexao: TcpStream, gravados: &Gravados, regras: &[HttpResponseRule]) {
    let mut leitor = BufReader::new(match conexao.try_clone() {
        Ok(c) => c,
        Err(_) => return,
    });
    let mut linha = String::new();
    if leitor.read_line(&mut linha).unwrap_or(0) == 0 {
        return;
    }
    let partes: Vec<&str> = linha.split_whitespace().collect();
    let (metodo, alvo) = match partes.as_slice() {
        [m, a, ..] => (m.to_ascii_uppercase(), a.to_string()),
        _ => return,
    };
    let mut tamanho = 0usize;
    loop {
        let mut cab = String::new();
        if leitor.read_line(&mut cab).unwrap_or(0) == 0 {
            break;
        }
        let cab = cab.trim_end();
        if cab.is_empty() {
            break;
        }
        if let Some((k, v)) = cab.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                tamanho = v.trim().parse().unwrap_or(0);
            }
        }
    }
    let mut corpo = vec![0u8; tamanho.min(16 * 1024 * 1024)];
    if leitor.read_exact(&mut corpo).is_err() {
        corpo.clear();
    }
    let mut saida = conexao;
    if metodo == "CONNECT" {
        empurrar(gravados, Efeito::http("CONNECT", &alvo, Value::Null));
        let _ = saida.write_all(
            b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        );
        return;
    }
    let url = normalizar_alvo(&alvo);
    let efeito = Efeito::http(&metodo, &url, corpo_como_valor(&corpo));
    // Grava antes de responder: quando o original termina, o efeito já está na lista.
    empurrar(gravados, efeito);
    let (status, resposta) = resposta_para(regras, &metodo, &url);
    let cabecalho = format!(
        "HTTP/1.1 {status} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        motivo_status(status),
        resposta.len()
    );
    let _ = saida.write_all(cabecalho.as_bytes());
    let _ = saida.write_all(resposta.as_bytes());
    let _ = saida.flush();
}

/// `http://127.0.0.1:5555/x` (proxy apontando para o próprio dublê) vira `/x`; outras URLs
/// absolutas ficam como estão.
fn normalizar_alvo(alvo: &str) -> String {
    if let Some(resto) = alvo.strip_prefix("http://127.0.0.1:") {
        if let Some(i) = resto.find('/') {
            return resto[i..].to_string();
        }
    }
    alvo.to_string()
}

fn motivo_status(s: u16) -> &'static str {
    match s {
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        400 => "Bad Request",
        404 => "Not Found",
        500 => "Internal Server Error",
        _ => "Status",
    }
}

fn empurrar(g: &Gravados, e: Efeito) {
    g.lock().unwrap_or_else(|e| e.into_inner()).push(e);
}

/// Dublê SMTP mínimo (`EHLO`, `MAIL FROM`, `RCPT TO`, `DATA`, `QUIT`) em `127.0.0.1:0`.
pub struct SinkSmtp {
    servidor: Servidor,
}

impl SinkSmtp {
    pub fn iniciar() -> std::io::Result<SinkSmtp> {
        let servidor = Servidor::iniciar(atender_smtp)?;
        Ok(SinkSmtp { servidor })
    }
    pub fn endereco(&self) -> SocketAddr {
        self.servidor.endereco
    }
    pub fn tirar(&self) -> Vec<Efeito> {
        self.servidor.tirar()
    }
}

fn endereco_smtp(arg: &str) -> String {
    let a = arg.split_once(':').map(|(_, r)| r).unwrap_or(arg).trim();
    let a = a.split_whitespace().next().unwrap_or("");
    a.trim_start_matches('<').trim_end_matches('>').to_string()
}

fn atender_smtp(conexao: TcpStream, gravados: &Gravados) {
    let mut saida = match conexao.try_clone() {
        Ok(c) => c,
        Err(_) => return,
    };
    let mut leitor = BufReader::new(conexao);
    let _ = saida.write_all(b"220 zylos-duble ESMTP\r\n");
    let (mut de, mut para) = (String::new(), Vec::<String>::new());
    loop {
        let mut linha = String::new();
        if leitor.read_line(&mut linha).unwrap_or(0) == 0 {
            return;
        }
        let comando = linha.trim_end().to_string();
        let maiusc = comando.to_ascii_uppercase();
        if maiusc.starts_with("EHLO") {
            let _ = saida.write_all(b"250-zylos-duble\r\n250 8BITMIME\r\n");
        } else if maiusc.starts_with("HELO") {
            let _ = saida.write_all(b"250 zylos-duble\r\n");
        } else if maiusc.starts_with("MAIL FROM") {
            de = endereco_smtp(&comando);
            para.clear();
            let _ = saida.write_all(b"250 OK\r\n");
        } else if maiusc.starts_with("RCPT TO") {
            para.push(endereco_smtp(&comando));
            let _ = saida.write_all(b"250 OK\r\n");
        } else if maiusc == "DATA" {
            let _ = saida.write_all(b"354 fim com <CRLF>.<CRLF>\r\n");
            let mut dados = String::new();
            loop {
                let mut l = String::new();
                if leitor.read_line(&mut l).unwrap_or(0) == 0 {
                    return;
                }
                if l.trim_end_matches(['\r', '\n']) == "." {
                    break;
                }
                let l = l.strip_prefix("..").map(|r| format!(".{r}")).unwrap_or(l);
                dados.push_str(&l);
            }
            empurrar(
                gravados,
                Efeito::Email {
                    de: de.clone(),
                    para: para.clone(),
                    dados: normalizar_email(&dados),
                },
            );
            let _ = saida.write_all(b"250 OK\r\n");
        } else if maiusc == "QUIT" {
            let _ = saida.write_all(b"221 tchau\r\n");
            return;
        } else {
            let _ = saida.write_all(b"250 OK\r\n");
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_sink_http_casa_regra_wildcard() {
        let sink = SinkHttp::iniciar(vec![
            HttpResponseRule::nova("POST", "/hooks/*", 201, r#"{"ok":true}"#),
            HttpResponseRule::nova("*", "*", 500, "falhou"),
        ])
        .unwrap();
        let mut c = TcpStream::connect(sink.endereco()).unwrap();
        let corpo = r#"{"evento":"pago"}"#;
        write!(
            c,
            "POST /hooks/abc?x=1 HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{corpo}",
            corpo.len()
        )
        .unwrap();
        let mut resp = String::new();
        c.read_to_string(&mut resp).unwrap();
        assert!(resp.starts_with("HTTP/1.1 201"), "{resp}");
        assert!(resp.ends_with(r#"{"ok":true}"#));
        assert_eq!(
            sink.tirar(),
            vec![Efeito::http(
                "POST",
                "/hooks/abc?x=1",
                json!({"evento": "pago"})
            )]
        );
        assert!(sink.tirar().is_empty());
    }

    #[test]
    fn curinga_casa_e_recusa() {
        assert!(casa_curinga("/a/*/c", "/a/b/x/c"));
        assert!(casa_curinga("*", ""));
        assert!(!casa_curinga("/a/*", "/b/a"));
        assert_eq!(resposta_para(&[], "GET", "/"), (404, String::new()));
    }

    #[test]
    fn sink_smtp_grava_email_sem_cabecalho_volatil() {
        let sink = SinkSmtp::iniciar().unwrap();
        let c = TcpStream::connect(sink.endereco()).unwrap();
        let mut l = BufReader::new(c.try_clone().unwrap());
        let mut w = c;
        let ler = |l: &mut BufReader<TcpStream>| {
            let mut s = String::new();
            l.read_line(&mut s).unwrap();
            s
        };
        ler(&mut l);
        for cmd in ["HELO x", "MAIL FROM:<a@x>", "RCPT TO:<b@y>", "DATA"] {
            write!(w, "{cmd}\r\n").unwrap();
            ler(&mut l);
        }
        write!(
            w,
            "Subject: oi\r\nDate: agora\r\n\r\ncorpo\r\n.\r\nQUIT\r\n"
        )
        .unwrap();
        ler(&mut l);
        ler(&mut l);
        assert_eq!(
            sink.tirar(),
            vec![Efeito::Email {
                de: "a@x".into(),
                para: vec!["b@y".into()],
                dados: "Subject: oi\n\ncorpo".into()
            }]
        );
    }
}
