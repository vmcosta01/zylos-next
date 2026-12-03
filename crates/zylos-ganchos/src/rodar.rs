//! Os tipos que rodam aqui mesmo: `comando` (um processo na máquina) e `http` (um POST).
//!
//! Protocolo do comando (o mesmo espírito do Claude Code, em português):
//! - recebe a [`Entrada`] em JSON no stdin; `ZYLOS_GANCHO_EVENTO` e `ZYLOS_GANCHO_FERRAMENTA`
//!   no ambiente;
//! - sai com 0: stdout vazio = libera; stdout com um objeto JSON = essa [`Resposta`]; outro
//!   texto = contexto para o agente;
//! - sai com 2: barra, com o stderr (ou o stdout) como motivo;
//! - qualquer outro código, erro ao iniciar ou tempo esgotado = o gancho falhou (barra ou
//!   segue conforme `se_falhar`).

use std::path::Path;
use std::process::Stdio;

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::{Entrada, Gancho, Resposta};

/// Quanto de stdout/stderr é lido de um comando.
pub const MAX_SAIDA: usize = 16 * 1024;

/// O que um gancho devolveu: uma resposta ou uma falha (com o motivo).
#[derive(Debug, Clone, PartialEq)]
pub enum Saida {
    Resposta(Resposta),
    Falhou(String),
}

fn cortar(b: &[u8]) -> String {
    let t = String::from_utf8_lossy(&b[..b.len().min(MAX_SAIDA)]);
    t.trim().to_string()
}

/// Interpreta o stdout de um comando que saiu com 0.
pub fn de_stdout(stdout: &str) -> Resposta {
    let t = stdout.trim();
    if t.is_empty() {
        return Resposta::default();
    }
    if t.starts_with('{') {
        if let Ok(r) = serde_json::from_str::<Resposta>(t) {
            return r;
        }
    }
    Resposta {
        contexto: Some(t.to_string()),
        ..Default::default()
    }
}

pub async fn rodar_comando(g: &Gancho, entrada: &Entrada, pasta: Option<&Path>) -> Saida {
    let cmd = g.comando.as_deref().unwrap_or_default();
    // No Windows o `cmd /C` lê a linha como está (sem as aspas que o Rust poria em volta).
    #[cfg(windows)]
    let mut c = {
        let mut c = tokio::process::Command::new("cmd");
        c.arg("/C").raw_arg(cmd);
        c
    };
    #[cfg(not(windows))]
    let mut c = {
        let mut c = tokio::process::Command::new("sh");
        c.arg("-c").arg(cmd);
        c
    };
    if let Some(p) = pasta.filter(|p| p.is_dir()) {
        c.current_dir(p);
    }
    c.env("ZYLOS_GANCHO_EVENTO", evento_nome(entrada))
        .env(
            "ZYLOS_GANCHO_FERRAMENTA",
            entrada.ferramenta.as_deref().unwrap_or_default(),
        )
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let mut filho = match c.spawn() {
        Ok(f) => f,
        Err(e) => return Saida::Falhou(format!("não consegui rodar `{cmd}`: {e}")),
    };
    let json = serde_json::to_vec(entrada).unwrap_or_default();
    let mut stdin = filho.stdin.take();
    let mut out = filho.stdout.take();
    let mut err = filho.stderr.take();
    let trabalho = async {
        // Escreve e lê ao mesmo tempo: um comando que não lê o stdin não pode travar o laço.
        let escrever = async {
            if let Some(mut s) = stdin.take() {
                let _ = s.write_all(&json).await;
                let _ = s.shutdown().await;
            }
        };
        let ler_out = async {
            let mut b = Vec::new();
            if let Some(o) = out.as_mut() {
                let _ = o.take(MAX_SAIDA as u64 * 4).read_to_end(&mut b).await;
            }
            b
        };
        let ler_err = async {
            let mut b = Vec::new();
            if let Some(o) = err.as_mut() {
                let _ = o.take(MAX_SAIDA as u64 * 4).read_to_end(&mut b).await;
            }
            b
        };
        let ((), o, e) = tokio::join!(escrever, ler_out, ler_err);
        let st = filho.wait().await;
        (st, o, e)
    };
    match tokio::time::timeout(g.tempo_limite(), trabalho).await {
        Err(_) => Saida::Falhou(format!(
            "`{cmd}` passou de {} s",
            g.tempo_limite().as_secs()
        )),
        Ok((Err(e), _, _)) => Saida::Falhou(format!("`{cmd}`: {e}")),
        Ok((Ok(st), o, e)) => {
            let (o, e) = (cortar(&o), cortar(&e));
            match st.code() {
                Some(0) => Saida::Resposta(de_stdout(&o)),
                Some(2) => Saida::Resposta(Resposta {
                    decisao: Some(crate::Decisao::Bloquear),
                    motivo: Some(if e.is_empty() { o } else { e }),
                    ..Default::default()
                }),
                codigo => {
                    let detalhe = if e.is_empty() { o } else { e };
                    let detalhe: String = detalhe.chars().take(600).collect();
                    Saida::Falhou(match codigo {
                        Some(n) => format!("`{cmd}` saiu com código {n}: {detalhe}"),
                        None => format!("`{cmd}` foi interrompido: {detalhe}"),
                    })
                }
            }
        }
    }
}

fn evento_nome(entrada: &Entrada) -> String {
    serde_json::to_value(entrada.evento)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

pub async fn rodar_http(g: &Gancho, entrada: &Entrada) -> Saida {
    let url = g.url.as_deref().unwrap_or_default();
    let cliente = match reqwest::Client::builder()
        .timeout(g.tempo_limite())
        .redirect(reqwest::redirect::Policy::none())
        .build()
    {
        Ok(c) => c,
        Err(e) => return Saida::Falhou(format!("cliente HTTP: {e}")),
    };
    let r = match cliente.post(url).json(entrada).send().await {
        Ok(r) => r,
        Err(e) => return Saida::Falhou(format!("POST {url}: {e}")),
    };
    let status = r.status();
    let corpo = match r.bytes().await {
        Ok(b) => cortar(&b),
        Err(e) => return Saida::Falhou(format!("POST {url}: {e}")),
    };
    if !status.is_success() {
        let c: String = corpo.chars().take(300).collect();
        return Saida::Falhou(format!("POST {url} respondeu {status}: {c}"));
    }
    if corpo.is_empty() {
        return Saida::Resposta(Resposta::default());
    }
    match serde_json::from_str::<Resposta>(&corpo) {
        Ok(r) => Saida::Resposta(r),
        Err(e) => Saida::Falhou(format!("POST {url}: resposta não é o JSON esperado ({e})")),
    }
}
