//! Transporte HTTP/1.1 mínimo do servidor do motor, só com a biblioteca
//! padrão: um pedido por conexão, cada um na sua linha de execução. O motor é um só, e a
//! [`crate::fila`] junta os pedidos que chegam ao mesmo tempo. Rotas: `POST /v1/chat/completions` (e `/chat/completions`),
//! `POST /esquecer` (`{"user": "...", "conversa": "..."}`, tira da memória o que
//! foi lido para esse dono e do SSD essa conversa, ou todas as dele),
//! `POST /descansar` (grava no SSD o que só está na RAM, antes de fechar o
//! motor), `GET /health`, `GET /v1/models`, `GET /placa` e `POST /placa/soltar`.
//!
//! Com `"stream": true`, a resposta sai aos pedaços (`text/event-stream`), no formato da
//! OpenAI, e fechar a conexão faz o motor parar de escrever.
//!
//! Feito para ouvir só no próprio computador (`127.0.0.1`): não tem TLS nem
//! senha. Corpo acima de [`MAX_CORPO`] é recusado.

use crate::fila::{self, Recado, Remoto};
use crate::servidor::{responder, Enviar, ErroServidor, Gerador, Limites, PedidoChat};
use crate::tokenizador::Tokenizador;
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::thread::Scope;
use std::time::{Duration, Instant};

/// Maior corpo de pedido aceito (8 MiB).
pub const MAX_CORPO: usize = 8 << 20;
/// Maior linha de cabeçalho aceita.
const MAX_LINHA: usize = 16 << 10;

/// Conexões abertas ao mesmo tempo; as outras esperam na escuta.
const MAX_CONEXOES: usize = 64;
/// De quanto em quanto tempo se olha se chegou um pedido.
const ESPERA: Duration = Duration::from_millis(10);

/// Pedido HTTP já lido.
#[derive(Debug, PartialEq, Eq)]
pub struct PedidoHttp {
    /// Método (`GET`, `POST`, ...).
    pub metodo: String,
    /// Caminho, sem a parte depois de `?`.
    pub caminho: String,
    /// Corpo.
    pub corpo: Vec<u8>,
}

fn invalido(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg.to_string())
}

fn ler_linha<R: BufRead>(r: &mut R) -> io::Result<String> {
    let mut linha = Vec::new();
    r.by_ref()
        .take(MAX_LINHA as u64 + 1)
        .read_until(b'\n', &mut linha)?;
    if linha.len() > MAX_LINHA {
        return Err(invalido("linha longa demais"));
    }
    while matches!(linha.last(), Some(b'\n' | b'\r')) {
        linha.pop();
    }
    String::from_utf8(linha).map_err(|_| invalido("cabeçalho não é UTF-8"))
}

/// Lê um pedido HTTP/1.1: linha inicial, cabeçalhos e o corpo pelo
/// `Content-Length`.
pub fn ler_pedido<R: BufRead>(r: &mut R) -> io::Result<PedidoHttp> {
    let inicial = ler_linha(r)?;
    let mut partes = inicial.split_whitespace();
    let (Some(metodo), Some(alvo)) = (partes.next(), partes.next()) else {
        return Err(invalido("linha inicial"));
    };
    let caminho = alvo.split('?').next().unwrap_or(alvo).to_string();
    let mut tamanho: Option<usize> = None;
    for _ in 0..128 {
        let linha = ler_linha(r)?;
        if linha.is_empty() {
            let mut corpo = vec![0u8; tamanho.unwrap_or(0)];
            r.read_exact(&mut corpo)?;
            return Ok(PedidoHttp {
                metodo: metodo.to_string(),
                caminho,
                corpo,
            });
        }
        if let Some((nome, valor)) = linha.split_once(':') {
            let nome = nome.trim().to_ascii_lowercase();
            if nome == "content-length" {
                let n: usize = valor
                    .trim()
                    .parse()
                    .map_err(|_| invalido("content-length"))?;
                if n > MAX_CORPO {
                    return Err(invalido("corpo grande demais"));
                }
                if tamanho.is_some_and(|t| t != n) {
                    return Err(invalido("content-length repetido"));
                }
                tamanho = Some(n);
            } else if nome == "transfer-encoding" {
                return Err(invalido("transfer-encoding não aceito"));
            }
        }
    }
    Err(invalido("cabeçalhos demais"))
}

/// Corpo de `POST /esquecer`.
#[derive(Deserialize)]
struct PedidoEsquecer {
    user: String,
    #[serde(default)]
    conversa: Option<String>,
}

/// Resposta como (código, corpo JSON) para um pedido, sempre inteira.
pub fn atender(
    pedido: &PedidoHttp,
    gerador: &mut dyn Gerador,
    tok: &Tokenizador,
    limites: &Limites,
) -> (u16, Value) {
    atender_com(pedido, gerador, tok, limites, &mut |_| Ok(()))
}

/// Como [`atender`], mandando a `enviar` os pedaços da resposta de quem pediu `stream`.
fn atender_com(
    pedido: &PedidoHttp,
    gerador: &mut dyn Gerador,
    tok: &Tokenizador,
    limites: &Limites,
    enviar: Enviar<'_>,
) -> (u16, Value) {
    let erro = |codigo: u16, msg: String| {
        (
            codigo,
            json!({ "error": { "code": codigo, "message": msg } }),
        )
    };
    match (pedido.metodo.as_str(), pedido.caminho.as_str()) {
        ("GET", "/health") => {
            let (palavras, usados) = crate::moe::contagem_de_especialistas();
            let (previstos, certos) = crate::moe::acerto_da_prebusca();
            let (bloco_placa, bloco_total) = crate::moe::especialistas_do_bloco_na_placa();
            let (possiveis, feitos) = crate::moe::acerto_da_placa();
            (
                200,
                json!({
                    "status": "ok",
                    "ssd": gerador.conversas_no_ssd(),
                    "especialistas": { "contas": palavras, "usados": usados },
                    "prebusca": { "previstos": previstos, "certos": certos },
                    "leitura_na_placa": { "contas": bloco_total, "na_placa": bloco_placa },
                    "na_placa": {
                        "possiveis": possiveis,
                        "feitos": feitos,
                        "trocas": crate::rodizio::trocas(),
                    },
                }),
            )
        }
        ("GET", "/v1/models" | "/models") => (
            200,
            json!({ "object": "list", "data": [{ "id": limites.nome_modelo, "object": "model" }] }),
        ),
        ("POST", "/v1/chat/completions" | "/chat/completions") => {
            let chat: PedidoChat = match serde_json::from_slice(&pedido.corpo) {
                Ok(c) => c,
                Err(e) => return erro(400, format!("JSON: {e}")),
            };
            match responder(gerador, tok, &chat, limites, enviar) {
                Ok(v) => (200, v),
                Err(ErroServidor::Pedido(m)) => erro(400, m),
                Err(ErroServidor::Motor(m)) => erro(500, m),
            }
        }
        ("POST", "/esquecer") => match serde_json::from_slice::<PedidoEsquecer>(&pedido.corpo) {
            Ok(p) => match gerador.esquecer(&p.user, p.conversa.as_deref()) {
                Ok(()) => (200, json!({ "status": "ok" })),
                Err(e) => erro(500, e.to_string()),
            },
            Err(e) => erro(400, format!("JSON: {e}")),
        },
        ("GET", "/placa") => (200, estado_da_placa()),
        ("POST", "/placa/soltar") => {
            // Pedido de quem usa o PC (por exemplo, para um jogo): a placa só
            // volta reiniciando o motor; as contas seguem na CPU. Vai pela linha do motor,
            // entre duas passadas: soltar daqui, no meio de uma conta, quebrava o pedido.
            gerador.soltar_placa();
            (200, estado_da_placa())
        }
        ("POST", "/descansar") => {
            gerador.descansar();
            (
                200,
                json!({ "status": "ok", "ssd": gerador.conversas_no_ssd() }),
            )
        }
        (
            _,
            "/health"
            | "/v1/models"
            | "/models"
            | "/v1/chat/completions"
            | "/chat/completions"
            | "/esquecer"
            | "/placa"
            | "/placa/soltar"
            | "/descansar",
        ) => erro(405, "método não aceito".into()),
        _ => erro(404, format!("rota {}", pedido.caminho)),
    }
}

/// Se a placa de vídeo está em uso, pausada ou solta, e quanto ocupa.
fn estado_da_placa() -> Value {
    let ocupacao = crate::acelerador::ocupacao();
    json!({
        "em_uso": crate::acelerador::placa_em_uso() && ocupacao.is_some(),
        "solta": crate::acelerador::placa_solta(),
        "instalada": ocupacao.is_some(),
        "bytes": ocupacao.map_or(0, |o| o.bytes),
    })
}

/// Escreve a resposta HTTP com corpo JSON e fecha a conversa.
pub fn escrever_resposta<W: Write>(w: &mut W, codigo: u16, corpo: &Value) -> io::Result<()> {
    let texto = serde_json::to_vec(corpo).map_err(io::Error::other)?;
    let frase = match codigo {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Internal Server Error",
    };
    write!(
        w,
        "HTTP/1.1 {codigo} {frase}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        texto.len()
    )?;
    w.write_all(&texto)?;
    w.flush()
}

/// Escreve um evento do fluxo; o primeiro leva antes o cabeçalho.
fn escrever_evento<W: Write>(w: &mut W, primeiro: bool, dados: &str) -> io::Result<()> {
    let cabecalho = if primeiro {
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n"
    } else {
        ""
    };
    w.write_all(format!("{cabecalho}data: {dados}\n\n").as_bytes())?;
    w.flush()
}

/// Leitura com prazo total: cada `read` espera no máximo o que falta do
/// prazo, para que um cliente que manda um byte por vez não segure um
/// lugar no servidor.
struct ComPrazo {
    conexao: TcpStream,
    fim: Instant,
}

impl Read for ComPrazo {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let falta = self.fim.saturating_duration_since(Instant::now());
        if falta.is_zero() {
            return Err(io::Error::new(io::ErrorKind::TimedOut, "prazo do pedido"));
        }
        self.conexao.set_read_timeout(Some(falta))?;
        self.conexao.read(buf)
    }
}

/// Prazo para ler um pedido inteiro.
const PRAZO_PEDIDO: Duration = Duration::from_secs(30);
/// Prazo de cada escrita: quem para de ler não segura o servidor.
const PRAZO_ESCRITA: Duration = Duration::from_secs(30);

fn uma_conexao(
    conexao: TcpStream,
    gerador: &mut dyn Gerador,
    tok: &Tokenizador,
    limites: &Limites,
) -> io::Result<()> {
    conexao.set_nodelay(true)?;
    conexao.set_write_timeout(Some(PRAZO_ESCRITA))?;
    let mut escrita = conexao.try_clone()?;
    let mut leitura = BufReader::new(ComPrazo {
        conexao,
        fim: Instant::now() + PRAZO_PEDIDO,
    });
    let mut em_fluxo = false;
    let mut enviar = |pedaco: &Value| {
        let primeiro = !std::mem::replace(&mut em_fluxo, true);
        escrever_evento(&mut escrita, primeiro, &pedaco.to_string())
    };
    let (codigo, corpo) = match ler_pedido(&mut leitura) {
        Ok(p) => atender_com(&p, gerador, tok, limites, &mut enviar),
        Err(e) => (
            400,
            json!({ "error": { "code": 400, "message": e.to_string() } }),
        ),
    };
    match (em_fluxo, codigo) {
        (false, _) => escrever_resposta(&mut escrita, codigo, &corpo),
        (true, 200) => escrever_evento(&mut escrita, false, "[DONE]"),
        // O cabeçalho já saiu: o erro vai como último evento.
        (true, _) => escrever_evento(&mut escrita, false, &corpo.to_string()),
    }
}

/// Recebe conexões e atende cada uma na sua linha de execução, até `fim`. Falha numa
/// conexão não derruba o servidor.
fn receber<'e>(
    escuta: &TcpListener,
    canal: Sender<Recado>,
    fim: &AtomicBool,
    (tok, limites): (&'e Tokenizador, &'e Limites),
    abertas: &'e AtomicUsize,
    linhas: &'e Scope<'e, '_>,
) -> io::Result<()> {
    while !fim.load(Ordering::SeqCst) {
        if abertas.load(Ordering::SeqCst) >= MAX_CONEXOES {
            std::thread::sleep(ESPERA);
            continue;
        }
        match escuta.accept() {
            Ok((conexao, _)) => {
                conexao.set_nonblocking(false)?;
                let canal = canal.clone();
                abertas.fetch_add(1, Ordering::SeqCst);
                linhas.spawn(move || {
                    let _ = uma_conexao(conexao, &mut Remoto::novo(&canal), tok, limites);
                    abertas.fetch_sub(1, Ordering::SeqCst);
                    let _ = canal.send(Recado::Fechou);
                });
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => std::thread::sleep(ESPERA),
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

/// Atende conexões até `parar` devolver verdadeiro (conferido quando cada conexão acaba)
/// ou a escuta falhar; as que já estavam abertas vão até o fim. O motor fica nesta linha
/// de execução.
pub fn servir(
    escuta: &TcpListener,
    gerador: &mut dyn Gerador,
    tok: &Tokenizador,
    limites: &Limites,
    mut parar: impl FnMut() -> bool,
) -> io::Result<()> {
    /// Também numa falha do motor, a escuta para, e o erro aparece.
    struct Avisa<'a>(&'a AtomicBool);
    impl Drop for Avisa<'_> {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }
    escuta.set_nonblocking(true)?;
    let (fim, abertas) = (AtomicBool::new(false), AtomicUsize::new(0));
    std::thread::scope(|linhas| {
        let avisa = Avisa(&fim);
        let (canal, recados) = mpsc::channel();
        let (fim, abertas) = (&fim, &abertas);
        let escutando =
            linhas.spawn(move || receber(escuta, canal, fim, (tok, limites), abertas, linhas));
        fila::rodar(gerador, &recados, || {
            if parar() {
                fim.store(true, Ordering::SeqCst);
            }
        });
        drop(avisa);
        escutando
            .join()
            .unwrap_or_else(|_| Err(io::Error::other("a escuta parou")))
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn le_pedido_com_corpo_e_recusa_o_malformado() {
        let bruto = b"POST /v1/chat/completions?x=1 HTTP/1.1\r\nHost: a\r\nContent-Length: 4\r\n\r\nabcdXYZ";
        let p = ler_pedido(&mut Cursor::new(&bruto[..])).unwrap();
        assert_eq!(p.metodo, "POST");
        assert_eq!(p.caminho, "/v1/chat/completions");
        assert_eq!(p.corpo, b"abcd");
        for ruim in [
            &b"\r\n\r\n"[..],
            b"GET / HTTP/1.1\r\nContent-Length: x\r\n\r\n",
            b"POST / HTTP/1.1\r\nContent-Length: 999999999\r\n\r\n",
            b"POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n",
            b"POST / HTTP/1.1\r\nContent-Length: 10\r\n\r\ncurto",
            b"POST / HTTP/1.1\r\nContent-Length: 1\r\nContent-Length: 2\r\n\r\nab",
        ] {
            assert!(
                ler_pedido(&mut Cursor::new(ruim)).is_err(),
                "{:?}",
                String::from_utf8_lossy(ruim)
            );
        }
    }

    #[test]
    fn resposta_tem_cabecalho_e_corpo() {
        let mut saida = Vec::new();
        escrever_resposta(&mut saida, 404, &json!({"a": 1})).unwrap();
        let texto = String::from_utf8(saida).unwrap();
        assert!(texto.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(texto.contains("Content-Length: 7\r\n"));
        assert!(texto.ends_with("\r\n\r\n{\"a\":1}"));
    }
}
