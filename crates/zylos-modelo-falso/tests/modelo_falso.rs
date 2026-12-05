use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use zylos_modelo_falso::{tempos_esperados, Config, ModeloFalso};

// -----------------------------------------------------------------------------
// Helper HTTP/1.1 mínimo usando TcpStream (Connection: close)
// -----------------------------------------------------------------------------

async fn http_async(metodo: &str, url: &str, corpo: Option<&str>) -> (u16, String) {
    // "http://host:porta/caminho?consulta"
    let resto = url.strip_prefix("http://").expect("só http://");
    let (autoridade, path_query) = match resto.find('/') {
        Some(i) => (&resto[..i], resto[i..].to_string()),
        None => (resto, "/".to_string()),
    };
    let (host, port) = match autoridade.rsplit_once(':') {
        Some((h, p)) => (h, p.parse::<u16>().expect("porta")),
        None => (autoridade, 80),
    };

    let mut stream = TcpStream::connect((host, port)).await.unwrap();
    stream.set_nodelay(true).unwrap();

    let mut req =
        format!("{metodo} {path_query} HTTP/1.1\r\nHost: {host}:{port}\r\nConnection: close\r\n");
    if let Some(c) = corpo {
        req.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            c.len()
        ));
        req.push_str("\r\n");
        req.push_str(c);
    } else {
        req.push_str("\r\n");
    }

    stream.write_all(req.as_bytes()).await.unwrap();

    let mut buf = Vec::new();
    stream.read_to_end(&mut buf).await.unwrap();

    let texto = String::from_utf8_lossy(&buf).into_owned();

    // Separa cabeçalho e corpo pelo primeiro "\r\n\r\n"
    let mut parts = texto.splitn(2, "\r\n\r\n");
    let cabecalho = parts.next().unwrap_or("");
    let corpo_resposta = parts.next().unwrap_or("").to_string();

    let linha_status = cabecalho.lines().next().unwrap_or("");
    let status: u16 = linha_status
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    (status, corpo_resposta)
}

// Não queremos depender de `url` no workspace; reimplementamos um parser bem simples.
// Para manter o helper acima compilando, substituímos `url::Url` por uma versão manual.
struct UrlSimples {
    host: String,
    port: u16,
    path_query: String,
}

impl UrlSimples {
    fn parse(u: &str) -> Self {
        let sem_scheme = u.strip_prefix("http://").unwrap_or(u);
        let (host_port, resto) = sem_scheme.split_once('/').unwrap_or((sem_scheme, ""));
        let (host, port) = if let Some((h, p)) = host_port.split_once(':') {
            (h.to_string(), p.parse::<u16>().unwrap_or(80))
        } else {
            (host_port.to_string(), 80)
        };
        let path_query = format!("/{resto}");
        UrlSimples {
            host,
            port,
            path_query,
        }
    }
}

async fn http_async_simples(metodo: &str, url: &str, corpo: Option<&str>) -> (u16, String) {
    let u = UrlSimples::parse(url);
    let mut stream = TcpStream::connect((&*u.host, u.port)).await.unwrap();
    stream.set_nodelay(true).unwrap();

    let mut req = format!(
        "{metodo} {} HTTP/1.1\r\nHost: {}:{}\r\nConnection: close\r\n",
        u.path_query, u.host, u.port
    );
    if let Some(c) = corpo {
        req.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            c.len()
        ));
        req.push_str("\r\n");
        req.push_str(c);
    } else {
        req.push_str("\r\n");
    }

    stream.write_all(req.as_bytes()).await.unwrap();

    let mut buf = Vec::new();
    stream.read_to_end(&mut buf).await.unwrap();

    let texto = String::from_utf8_lossy(&buf).into_owned();
    let mut parts = texto.splitn(2, "\r\n\r\n");
    let cabecalho = parts.next().unwrap_or("");
    let corpo_resposta = parts.next().unwrap_or("").to_string();

    let linha_status = cabecalho.lines().next().unwrap_or("");
    let status: u16 = linha_status
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    (status, corpo_resposta)
}

// Re-exporta o helper com o parser simples, ignorando a versão com `url::Url`.
#[allow(dead_code)]
async fn http_async_wrap(metodo: &str, url: &str, corpo: Option<&str>) -> (u16, String) {
    http_async_simples(metodo, url, corpo).await
}

// -----------------------------------------------------------------------------
// Testes
// -----------------------------------------------------------------------------

#[tokio::test]
async fn test_1_tempo_carga() {
    let mut cfg = Config::default();
    cfg.tempo_carga = Duration::from_millis(300);

    let inicio = Instant::now();
    let servidor = ModeloFalso::iniciar(cfg).await.unwrap();

    // Imediatamente após iniciar, deve estar carregando (503).
    let (status, corpo) =
        http_async_simples("GET", &format!("{}/health", servidor.base()), None).await;
    assert_eq!(
        status, 503,
        "esperado 503 logo após iniciar, corpo: {corpo}"
    );
    assert!(corpo.contains("loading"));

    // Aguarda ~400 ms e verifica 200.
    tokio::time::sleep(Duration::from_millis(400) - inicio.elapsed()).await;
    let (status, corpo) =
        http_async_simples("GET", &format!("{}/health", servidor.base()), None).await;
    assert_eq!(status, 200, "esperado 200 após carga, corpo: {corpo}");
    assert!(corpo.contains("ok"));
}

#[tokio::test]
async fn test_2_chat_sem_stream() {
    let cfg = Config::default();
    let servidor = ModeloFalso::iniciar(cfg.clone()).await.unwrap();

    // Aguarda o servidor ficar pronto.
    tokio::time::sleep(Duration::from_millis(50)).await;

    let payload = r#"{"messages":[{"role":"user","content":"Olá mundo, tudo bem com você?"}]}"#;
    let tokens_prompt = 8u32; // 32 caracteres / 4

    let esperado = tempos_esperados(&cfg, tokens_prompt);
    let inicio = Instant::now();

    let (status, corpo) = http_async_simples(
        "POST",
        &format!("{}/v1/chat/completions", servidor.base()),
        Some(payload),
    )
    .await;

    let duracao = inicio.elapsed();

    assert_eq!(status, 200, "corpo: {corpo}");

    let valor: serde_json::Value = serde_json::from_str(&corpo).unwrap();
    let timings = valor.get("timings").unwrap();

    let prompt_ms: f64 = timings["prompt_ms"].as_f64().unwrap();
    let predicted_ms: f64 = timings["predicted_ms"].as_f64().unwrap();

    // Tolerância de 0,01 ms
    assert!(
        (prompt_ms - esperado.prompt_ms).abs() < 0.01,
        "prompt_ms {prompt_ms} != {}",
        esperado.prompt_ms
    );
    assert!(
        (predicted_ms - esperado.predicted_ms).abs() < 0.01,
        "predicted_ms {predicted_ms} != {}",
        esperado.predicted_ms
    );

    let minimo = Duration::from_secs_f64((prompt_ms + predicted_ms - 20.0) / 1000.0);
    assert!(
        duracao >= minimo,
        "duração {duracao:?} menor que {minimo:?}"
    );
}

#[tokio::test]
async fn test_3_chat_com_stream() {
    let cfg = Config::default();
    let servidor = ModeloFalso::iniciar(cfg.clone()).await.unwrap();
    tokio::time::sleep(Duration::from_millis(50)).await;

    let payload = r#"{"messages":[{"role":"user","content":"oi"}],"stream":true}"#;

    let u = UrlSimples::parse(&format!("{}/v1/chat/completions", servidor.base()));
    let mut stream = TcpStream::connect((&*u.host, u.port)).await.unwrap();
    stream.set_nodelay(true).unwrap();

    let mut req = format!(
        "POST {} HTTP/1.1\r\nHost: {}:{}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
        u.path_query,
        u.host,
        u.port,
        payload.len()
    );
    stream.write_all(req.as_bytes()).await.unwrap();

    let mut buf = Vec::new();
    loop {
        let mut chunk = [0u8; 4096];
        match stream.read(&mut chunk).await {
            Ok(0) => break,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(_) => break,
        }
    }

    let texto = String::from_utf8_lossy(&buf).into_owned();
    assert!(texto.contains("data:"), "sem chunks SSE no corpo: {texto}");

    // Extrai os eventos
    let eventos: Vec<String> = texto
        .lines()
        .filter_map(|linha| linha.strip_prefix("data:"))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    assert!(!eventos.is_empty(), "nenhum evento SSE");

    // Primeiro evento deve ter role = assistant
    let primeiro: serde_json::Value = serde_json::from_str(&eventos[0]).unwrap();
    assert_eq!(
        primeiro["choices"][0]["delta"]["role"].as_str().unwrap(),
        "assistant"
    );

    // Deve haver eventos de conteúdo
    let conteudos: Vec<_> = eventos
        .iter()
        .filter(|e| {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(e) {
                v["choices"][0]["delta"]["content"].is_string()
            } else {
                false
            }
        })
        .collect();
    assert!(!conteudos.is_empty(), "nenhum chunk de conteúdo");

    // Penúltimo deve ter finish_reason = "stop"
    let penultimo: serde_json::Value = serde_json::from_str(&eventos[eventos.len() - 2]).unwrap();
    assert_eq!(
        penultimo["choices"][0]["finish_reason"].as_str().unwrap(),
        "stop"
    );
    assert!(penultimo.get("timings").is_some());

    // Último deve ser [DONE]
    assert_eq!(eventos.last().unwrap().as_str(), "[DONE]");
}

#[tokio::test]
async fn test_4_sleep_e_wake() {
    let mut cfg = Config::default();
    cfg.tempo_carga = Duration::from_millis(200);

    let servidor = ModeloFalso::iniciar(cfg).await.unwrap();
    // Aguarda ficar pronto inicialmente.
    tokio::time::sleep(Duration::from_millis(300)).await;

    // Dormir
    let (status, _) =
        http_async_simples("POST", &format!("{}/sleep?level=1", servidor.base()), None).await;
    assert_eq!(status, 200);

    // /health 503 sleeping
    let (status, corpo) =
        http_async_simples("GET", &format!("{}/health", servidor.base()), None).await;
    assert_eq!(status, 503);
    assert!(corpo.contains("sleeping"));

    // /is_sleeping true
    let (status, corpo) =
        http_async_simples("GET", &format!("{}/is_sleeping", servidor.base()), None).await;
    assert_eq!(status, 200);
    let v: serde_json::Value = serde_json::from_str(&corpo).unwrap();
    assert_eq!(v["is_sleeping"].as_bool().unwrap(), true);

    // Chat dá 503
    let payload = r#"{"messages":[{"role":"user","content":"oi"}]}"#;
    let (status, _) = http_async_simples(
        "POST",
        &format!("{}/v1/chat/completions", servidor.base()),
        Some(payload),
    )
    .await;
    assert_eq!(status, 503);

    // Acordar
    let (status, _) =
        http_async_simples("POST", &format!("{}/wake_up", servidor.base()), None).await;
    assert_eq!(status, 200);

    // Imediatamente após, está carregando
    let (status, corpo) =
        http_async_simples("GET", &format!("{}/health", servidor.base()), None).await;
    assert_eq!(status, 503);
    assert!(corpo.contains("loading"));

    // Após tempo de carga, fica pronto
    tokio::time::sleep(Duration::from_millis(300)).await;
    let (status, corpo) =
        http_async_simples("GET", &format!("{}/health", servidor.base()), None).await;
    assert_eq!(status, 200);
    assert!(corpo.contains("ok"));

    // Contadores
    let c = servidor.contadores();
    assert_eq!(c.sonos, 1, "contadores: {c:?}");
    assert_eq!(c.despertares, 1, "contadores: {c:?}");
}

#[tokio::test]
async fn test_5_max_tokens() {
    let cfg = Config::default();
    let servidor = ModeloFalso::iniciar(cfg).await.unwrap();
    tokio::time::sleep(Duration::from_millis(50)).await;

    let payload = r#"{"messages":[{"role":"user","content":"oi"}],"max_tokens":3}"#;
    let (status, corpo) = http_async_simples(
        "POST",
        &format!("{}/v1/chat/completions", servidor.base()),
        Some(payload),
    )
    .await;
    assert_eq!(status, 200, "corpo: {corpo}");

    let v: serde_json::Value = serde_json::from_str(&corpo).unwrap();
    let completion_tokens = v["usage"]["completion_tokens"].as_u64().unwrap();
    assert_eq!(completion_tokens, 3, "usage: {:?}", v["usage"]);
}
