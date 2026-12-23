//! `zylos-cli mcp`: o zylos como servidor MCP por stdio (F27.2, `docs/mcp.md`).
//!
//! Por padrão é uma ponte: cada linha JSON-RPC da entrada vira um `POST /api/v1/mcp` no
//! gateway, e o que volta (JSON ou SSE, com progresso e perguntas) sai linha a linha na saída.
//! Assim execução, aprovação, rastro e evidência ficam no gateway. Sem gateway respondendo,
//! sobe um embutido (`zylos-gateway` ao lado deste executável ou no `PATH`) numa porta livre,
//! com token de processo, e o encerra ao sair. `--autonomo` roda `zylos-gateway --mcp-stdio`,
//! o motor num processo só, sem porta.
//!
//! A saída padrão é só do protocolo; avisos vão para o stderr.

use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{anyhow, bail, Context, Result};
use clap::Args;
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::mpsc;

#[derive(Args, Debug, Clone, Default)]
pub struct ArgsMcp {
    /// Só este bot vira ferramenta (`bot.<nome>`)
    #[arg(long)]
    pub bot: Option<String>,
    /// Só estas ferramentas (separadas por vírgula; `prefixo.*` vale)
    #[arg(long)]
    pub ferramentas: Option<String>,
    /// Perfil do servidor (`hermes`)
    #[arg(long)]
    pub perfil: Option<String>,
    /// Roda o motor neste processo, sem gateway (aprovação só pela pergunta do cliente ou regra)
    #[arg(long)]
    pub autonomo: bool,
    /// `login`/`logout` de um servidor MCP remoto (37.16); sem subcomando, o servidor por stdio
    #[command(subcommand)]
    pub acao: Option<crate::mcp_login::McpAcao>,
}

impl ArgsMcp {
    /// A query de `/api/v1/mcp` com as opções.
    pub fn query(&self) -> String {
        let mut q: Vec<String> = Vec::new();
        for (k, v) in [
            ("bot", &self.bot),
            ("ferramentas", &self.ferramentas),
            ("perfil", &self.perfil),
        ] {
            if let Some(v) = v.as_deref().filter(|v| !v.is_empty()) {
                q.push(format!("{k}={}", codificar(v)));
            }
        }
        if q.is_empty() {
            String::new()
        } else {
            format!("?{}", q.join("&"))
        }
    }

    fn args_gateway(&self) -> Vec<String> {
        let mut a = vec!["--mcp-stdio".to_string()];
        for (k, v) in [
            ("--bot", &self.bot),
            ("--ferramentas", &self.ferramentas),
            ("--perfil", &self.perfil),
        ] {
            if let Some(v) = v {
                a.push(k.to_string());
                a.push(v.clone());
            }
        }
        a
    }
}

fn codificar(s: &str) -> String {
    s.bytes()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.' | b'*' | b',') {
                (c as char).to_string()
            } else {
                format!("%{c:02X}")
            }
        })
        .collect()
}

/// `gateway.json` em `ZYLOS_DADOS` ou `~/.zylos` (F20.1): `{ "porta": 3000, "host": "127.0.0.1" }`.
fn gateway_anunciado() -> Option<String> {
    use zylos_contrato::gateway::env;
    let casa = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    let arq = env::arquivo_anuncio(std::env::var_os(env::DADOS), casa)?;
    let v: Value = serde_json::from_str(&std::fs::read_to_string(arq).ok()?).ok()?;
    let porta = v["porta"].as_u64()?;
    let host = v["host"].as_str().unwrap_or("127.0.0.1");
    matches!(host, "127.0.0.1" | "localhost" | "::1").then(|| format!("http://127.0.0.1:{porta}"))
}

async fn responde(url: &str) -> bool {
    let Ok(c) = reqwest::Client::builder()
        .timeout(Duration::from_millis(1500))
        .build()
    else {
        return false;
    };
    c.get(format!("{}/api/v1/health", url.trim_end_matches('/')))
        .send()
        .await
        .is_ok_and(|r| r.status().is_success())
}

/// O `zylos-gateway` ao lado deste executável, ou o do `PATH`.
fn binario_gateway() -> Option<PathBuf> {
    let nome = if cfg!(windows) {
        "zylos-gateway.exe"
    } else {
        "zylos-gateway"
    };
    if let Some(p) = std::env::var_os("ZYLOS_GATEWAY_BIN").map(PathBuf::from) {
        return p.is_file().then_some(p);
    }
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(PathBuf::from))
    {
        let p = dir.join(nome);
        if p.is_file() {
            return Some(p);
        }
    }
    std::env::var_os("PATH").and_then(|path| {
        std::env::split_paths(&path)
            .map(|d| d.join(nome))
            .find(|p| p.is_file())
    })
}

fn token_aleatorio() -> String {
    use rand::RngCore;
    let mut b = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut b);
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Gateway embutido: sobe numa porta livre com token de processo e espera a saúde.
async fn subir_embutido() -> Result<(String, String, tokio::process::Child)> {
    let bin = binario_gateway().ok_or_else(|| {
        anyhow!("nenhum gateway respondeu e não achei o zylos-gateway (ao lado da CLI, no PATH ou em ZYLOS_GATEWAY_BIN)")
    })?;
    let porta = std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    let token = token_aleatorio();
    let url = format!("http://127.0.0.1:{porta}");
    // Os bancos relativos do gateway (`data/...`) ficam numa pasta própria, não na pasta de
    // quem abriu o cliente MCP.
    let pasta = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join(".zylos")
        .join("gateway-embutido");
    std::fs::create_dir_all(&pasta)?;
    let filho = tokio::process::Command::new(&bin)
        .current_dir(&pasta)
        .env("ZYLOS_LISTEN", format!("127.0.0.1:{porta}"))
        .env("ZYLOS_TOKEN_PROCESSO", &token)
        .env_remove("ZYLOS_AUTH_SECRET")
        // O gateway sai quando este cano fecha: se a CLI morrer (o cliente MCP costuma matar
        // com sinal, e aí o `kill_on_drop` não roda), o embutido não fica órfão.
        .env("ZYLOS_SAIR_COM_ENTRADA", "1")
        .stdin(Stdio::piped())
        // A saída padrão é do protocolo: o log do gateway vai para o stderr.
        .stdout(Stdio::from(std::io::stderr()))
        .stderr(Stdio::inherit())
        .kill_on_drop(true)
        .spawn()
        .with_context(|| format!("não subi {}", bin.display()))?;
    for _ in 0..240 {
        if responde(&url).await {
            eprintln!("zylos mcp: gateway embutido em {url}");
            return Ok((url, token, filho));
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    bail!("o gateway embutido não respondeu em 60 s")
}

/// Entra no modo MCP. `gateway` é o `--gateway-url` (ou `ZYLOS_GATEWAY_URL`), `explicito`
/// diz se veio de quem chamou; `token` é o `--token`/`ZYLOS_TOKEN`/login.
pub async fn mcp(
    args: ArgsMcp,
    gateway: &str,
    explicito: bool,
    token: Option<String>,
) -> Result<()> {
    if args.autonomo {
        let bin = binario_gateway().ok_or_else(|| {
            anyhow!("--autonomo precisa do zylos-gateway (ao lado da CLI ou no PATH)")
        })?;
        let st = tokio::process::Command::new(bin)
            .args(args.args_gateway())
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
            .await?;
        if !st.success() {
            bail!("zylos-gateway --mcp-stdio saiu com {st}");
        }
        return Ok(());
    }
    let mut candidatos = vec![gateway.to_string()];
    if !explicito {
        if let Some(a) = gateway_anunciado() {
            candidatos.insert(0, a);
        }
    }
    let mut achado = None;
    for c in &candidatos {
        if responde(c).await {
            achado = Some(c.clone());
            break;
        }
    }
    let (url, token, _filho) = match achado {
        Some(u) => (u, token, None),
        None => {
            let (u, t, f) = subir_embutido().await?;
            (u, Some(t), Some(f))
        }
    };
    let destino = format!("{}/api/v1/mcp{}", url.trim_end_matches('/'), args.query());
    ponte(&destino, token, tokio::io::stdin(), tokio::io::stdout()).await
}

/// A ponte stdio ↔ HTTP. Cada mensagem vai num `POST` próprio (uma chamada esperando
/// aprovação não segura as outras); uma tarefa só escreve na saída.
pub async fn ponte<R, W>(destino: &str, token: Option<String>, entrada: R, saida: W) -> Result<()>
where
    R: tokio::io::AsyncRead + Unpin,
    W: tokio::io::AsyncWrite + Unpin + Send + 'static,
{
    let cliente = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .build()?;
    let sessao: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let (tx, mut rx) = mpsc::unbounded_channel::<Value>();
    let escritor = tokio::spawn(async move {
        let mut saida = saida;
        while let Some(m) = rx.recv().await {
            let mut l = m.to_string();
            l.push('\n');
            if saida.write_all(l.as_bytes()).await.is_err() || saida.flush().await.is_err() {
                break;
            }
        }
    });
    let mut tarefas = tokio::task::JoinSet::new();
    let mut linhas = BufReader::new(entrada).lines();
    while let Some(linha) = linhas.next_line().await? {
        let linha = linha.trim().to_string();
        if linha.is_empty() {
            continue;
        }
        let msg: Value = match serde_json::from_str(&linha) {
            Ok(v) => v,
            Err(e) => {
                let _ = tx.send(erro_rpc(
                    &Value::Null,
                    -32700,
                    &format!("JSON inválido: {e}"),
                ));
                continue;
            }
        };
        let eh_initialize = msg["method"] == "initialize";
        let pedido = enviar(
            &cliente,
            destino,
            token.as_deref(),
            &sessao,
            msg,
            tx.clone(),
        );
        if eh_initialize {
            // O id da sessão precisa existir antes das próximas mensagens.
            pedido.await;
        } else {
            tarefas.spawn(pedido);
        }
        while tarefas.try_join_next().is_some() {}
    }
    // O cliente fechou a entrada: encerra a sessão no gateway.
    tarefas.abort_all();
    let id = sessao.lock().ok().and_then(|s| s.clone());
    if let Some(id) = id {
        let mut r = cliente.delete(destino).header("mcp-session-id", id);
        if let Some(t) = &token {
            r = r.bearer_auth(t);
        }
        let _ = tokio::time::timeout(Duration::from_secs(2), r.send()).await;
    }
    drop(tx);
    let _ = escritor.await;
    Ok(())
}

fn erro_rpc(id: &Value, codigo: i64, msg: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": codigo, "message": msg}})
}

fn enviar(
    cliente: &reqwest::Client,
    destino: &str,
    token: Option<&str>,
    sessao: &Arc<Mutex<Option<String>>>,
    msg: Value,
    tx: mpsc::UnboundedSender<Value>,
) -> impl std::future::Future<Output = ()> + Send + 'static {
    let id = msg.get("id").cloned();
    let mut r = cliente
        .post(destino)
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream")
        .body(msg.to_string());
    if let Some(t) = token {
        r = r.bearer_auth(t);
    }
    if let Some(s) = sessao.lock().ok().and_then(|s| s.clone()) {
        r = r.header("mcp-session-id", s);
    }
    let sessao = sessao.clone();
    async move {
        let falhar = |m: String| {
            if let Some(id) = &id {
                let _ = tx.send(erro_rpc(id, -32603, &m));
            } else {
                eprintln!("zylos mcp: {m}");
            }
        };
        let mut resp = match r.send().await {
            Ok(x) => x,
            Err(e) => return falhar(format!("gateway inacessível: {e}")),
        };
        if let Some(s) = resp
            .headers()
            .get("mcp-session-id")
            .and_then(|v| v.to_str().ok())
        {
            if let Ok(mut g) = sessao.lock() {
                *g = Some(s.to_string());
            }
        }
        let status = resp.status();
        if status == reqwest::StatusCode::ACCEPTED {
            return;
        }
        let sse = resp
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.starts_with("text/event-stream"));
        if sse {
            let mut buf = String::new();
            loop {
                match resp.chunk().await {
                    Ok(Some(b)) => {
                        buf.push_str(&String::from_utf8_lossy(&b));
                        // Normaliza CRLF e corta nos eventos completos.
                        if buf.contains('\r') {
                            buf = buf.replace("\r\n", "\n");
                        }
                        while let Some(fim) = buf.find("\n\n") {
                            let evento: String = buf.drain(..fim + 2).collect();
                            let dados: Vec<&str> = evento
                                .lines()
                                .filter_map(|l| l.strip_prefix("data:"))
                                .map(|l| l.strip_prefix(' ').unwrap_or(l))
                                .collect();
                            if dados.is_empty() {
                                continue;
                            }
                            if let Ok(v) = serde_json::from_str::<Value>(&dados.join("\n")) {
                                let _ = tx.send(v);
                            }
                        }
                    }
                    Ok(None) => break,
                    Err(e) => return falhar(format!("fluxo do gateway caiu: {e}")),
                }
            }
            return;
        }
        let texto = resp.text().await.unwrap_or_default();
        match serde_json::from_str::<Value>(&texto) {
            Ok(Value::Null) => {}
            Ok(mut v) if v.get("jsonrpc").is_some() => {
                // Erro HTTP com corpo JSON-RPC sem id: devolve com o id do pedido.
                if v.get("id").is_none_or(Value::is_null) {
                    if let Some(id) = &id {
                        v["id"] = id.clone();
                    }
                }
                let _ = tx.send(v);
            }
            _ => falhar(format!(
                "o gateway respondeu HTTP {}: {}",
                status.as_u16(),
                texto.chars().take(300).collect::<String>()
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_das_opcoes() {
        let a = ArgsMcp {
            bot: Some("pesquisador".into()),
            ferramentas: Some("web.*,matematica.calcular".into()),
            ..Default::default()
        };
        assert_eq!(
            a.query(),
            "?bot=pesquisador&ferramentas=web.*,matematica.calcular"
        );
        assert_eq!(ArgsMcp::default().query(), "");
        assert_eq!(
            ArgsMcp {
                perfil: Some("hermes".into()),
                ..Default::default()
            }
            .args_gateway(),
            vec!["--mcp-stdio", "--perfil", "hermes"]
        );
    }

    #[test]
    fn token_tem_64_hexadecimais_diferentes() {
        let a = token_aleatorio();
        assert_eq!(a.len(), 64);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, token_aleatorio());
    }

    /// Gateway falso: confere token e sessão, responde JSON ao `initialize`, SSE ao
    /// `tools/call` (com uma notificação antes do resultado) e 202 às notificações.
    #[tokio::test]
    async fn ponte_leva_e_traz_json_e_sse_e_fecha_a_sessao() {
        use axum::http::{HeaderMap, StatusCode};
        use axum::response::{IntoResponse, Response};
        use axum::routing::post;
        use tokio::io::AsyncReadExt;

        #[derive(Default)]
        struct Visto {
            apagadas: Vec<String>,
            sem_sessao: usize,
        }
        let visto = Arc::new(Mutex::new(Visto::default()));

        async fn post_mcp(
            axum::extract::State(v): axum::extract::State<Arc<Mutex<Visto>>>,
            cab: HeaderMap,
            corpo: String,
        ) -> Response {
            if cab.get("authorization").and_then(|x| x.to_str().ok()) != Some("Bearer tk") {
                return StatusCode::UNAUTHORIZED.into_response();
            }
            let m: Value = serde_json::from_str(&corpo).unwrap();
            if m["method"] == "initialize" {
                let mut r = axum::Json(
                    json!({"jsonrpc":"2.0","id":m["id"],"result":{"protocolVersion":"2025-06-18"}}),
                )
                .into_response();
                r.headers_mut()
                    .insert("mcp-session-id", "s1".parse().unwrap());
                return r;
            }
            if cab.get("mcp-session-id").and_then(|x| x.to_str().ok()) != Some("s1") {
                v.lock().unwrap().sem_sessao += 1;
                return StatusCode::NOT_FOUND.into_response();
            }
            if m.get("id").is_none() {
                return StatusCode::ACCEPTED.into_response();
            }
            if m["method"] == "tools/call" {
                let prog = json!({"jsonrpc":"2.0","method":"notifications/progress","params":{"progressToken":"p","progress":1}});
                let fim = json!({"jsonrpc":"2.0","id":m["id"],"result":{"content":[{"type":"text","text":"ok"}]}});
                return (
                    [("content-type", "text/event-stream")],
                    format!("event: message\r\ndata: {prog}\r\n\r\ndata: {fim}\n\n"),
                )
                    .into_response();
            }
            (
                StatusCode::BAD_REQUEST,
                axum::Json(json!({"jsonrpc":"2.0","error":{"code":-32601,"message":"não existe"}})),
            )
                .into_response()
        }
        async fn delete_mcp(
            axum::extract::State(v): axum::extract::State<Arc<Mutex<Visto>>>,
            cab: HeaderMap,
        ) -> StatusCode {
            let s = cab
                .get("mcp-session-id")
                .and_then(|x| x.to_str().ok())
                .unwrap_or("")
                .to_string();
            v.lock().unwrap().apagadas.push(s);
            StatusCode::NO_CONTENT
        }
        let app = axum::Router::new()
            .route("/api/v1/mcp", post(post_mcp).delete(delete_mcp))
            .with_state(visto.clone());
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = l.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });

        let (mut cliente_escreve, ponte_le) = tokio::io::duplex(1 << 16);
        let (ponte_escreve, mut cliente_le) = tokio::io::duplex(1 << 16);
        let destino = format!("http://{end}/api/v1/mcp");
        let tarefa = tokio::spawn(async move {
            ponte(&destino, Some("tk".into()), ponte_le, ponte_escreve).await
        });
        let msgs = [
            json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
            json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"x"}}),
            json!({"jsonrpc":"2.0","id":3,"method":"nada"}),
        ];
        let mut texto = String::new();
        for m in &msgs {
            texto.push_str(&format!("{m}\n"));
        }
        texto.push_str("isto não é json\n");
        cliente_escreve.write_all(texto.as_bytes()).await.unwrap();
        // Espera as respostas antes de fechar a entrada (fechar cancela o que está em curso).
        let mut lido = String::new();
        let mut buf = vec![0u8; 4096];
        let ate = tokio::time::Instant::now() + Duration::from_secs(10);
        while lido.lines().count() < 5 {
            let n = tokio::time::timeout_at(ate, cliente_le.read(&mut buf))
                .await
                .unwrap()
                .unwrap();
            lido.push_str(&String::from_utf8_lossy(&buf[..n]));
        }
        drop(cliente_escreve);
        tarefa.await.unwrap().unwrap();

        let saida: Vec<Value> = lido
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        let por_id = |id: Value| saida.iter().find(|m| m["id"] == id).cloned().unwrap();
        assert_eq!(por_id(json!(1))["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(por_id(json!(2))["result"]["content"][0]["text"], "ok");
        assert!(saida
            .iter()
            .any(|m| m["method"] == "notifications/progress"));
        // Erro HTTP com corpo JSON-RPC sem id volta com o id do pedido.
        assert_eq!(por_id(json!(3))["error"]["code"], -32601);
        assert_eq!(por_id(Value::Null)["error"]["code"], -32700);
        let v = visto.lock().unwrap();
        assert_eq!(
            v.sem_sessao, 0,
            "toda mensagem depois do initialize leva a sessão"
        );
        assert_eq!(v.apagadas, vec!["s1".to_string()]);
    }
}
