//! Gateway falso para os testes do ciclo de vida (só com a feature `teste`).
//!
//! Escuta em `ZYLOS_LISTEN` e responde `GET /api/v1/health`. Variáveis de controle:
//! - `FALSO_ARQUIVO_PIDS`: acrescenta o próprio pid a este arquivo ao subir;
//! - `FALSO_MORRER_APOS_MS`: sai com código 1 depois de N ms;
//! - `FALSO_NUNCA_OUVE=1`: escreve no stderr e sai com código 3 sem abrir a porta;
//! - `FALSO_ATRASO_RESPOSTA_MS`: cada resposta demora N ms (teste de concorrência);
//! - `FALSO_ROTA_ENCERRAR=1`: aceita `POST /api/v1/sistema/encerrar` e sai com código 0;
//! - `FALSO_IGNORA_SINAL=1`: ignora SIGINT (Unix), para testar o "mata depois do prazo";
//! - `FALSO_CALA_COM_ARQUIVO=<caminho>`: enquanto o arquivo existir, o health fecha a
//!   conexão sem responder.

#![allow(
    unsafe_code,
    reason = "signal do libc para testar o sinal ignorado; o bloco tem SAFETY"
)]

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::time::Duration;

fn var_ms(nome: &str) -> Option<u64> {
    std::env::var(nome).ok().and_then(|v| v.parse().ok())
}

fn main() {
    if let Ok(arq) = std::env::var("FALSO_ARQUIVO_PIDS") {
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(arq)
            .unwrap();
        writeln!(f, "{}", std::process::id()).unwrap();
    }
    if std::env::var("FALSO_NUNCA_OUVE").is_ok() {
        eprintln!("falso: erro de propósito: banco corrompido");
        std::process::exit(3);
    }
    #[cfg(unix)]
    if std::env::var("FALSO_IGNORA_SINAL").is_ok() {
        // SAFETY: `signal` com `SIG_IGN` no começo do `main`, antes de qualquer outra thread existir.
        unsafe {
            libc::signal(libc::SIGINT, libc::SIG_IGN);
        }
    }
    if let Some(ms) = var_ms("FALSO_MORRER_APOS_MS") {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(ms));
            eprintln!("falso: caindo de propósito");
            std::process::exit(1);
        });
    }
    let endereco = std::env::var("ZYLOS_LISTEN").unwrap_or_else(|_| "127.0.0.1:3917".into());
    let l = TcpListener::bind(&endereco).expect("bind");
    println!("falso: ouvindo em {endereco}");
    let atraso = var_ms("FALSO_ATRASO_RESPOSTA_MS").unwrap_or(0);
    let encerrar = std::env::var("FALSO_ROTA_ENCERRAR").is_ok();
    for conexao in l.incoming() {
        let Ok(mut c) = conexao else { continue };
        std::thread::spawn(move || {
            let mut leitor = BufReader::new(c.try_clone().unwrap());
            let mut primeira = String::new();
            let _ = leitor.read_line(&mut primeira);
            loop {
                let mut l = String::new();
                if leitor.read_line(&mut l).unwrap_or(0) == 0 || l == "\r\n" {
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(atraso));
            let calado = std::env::var_os("FALSO_CALA_COM_ARQUIVO")
                .is_some_and(|arq| std::path::Path::new(&arq).exists());
            if calado && primeira.starts_with("GET /api/v1/health") {
                return;
            }
            let (status, corpo, sair) = if primeira.starts_with("GET /api/v1/health") {
                (
                    "200 OK",
                    r#"{"status":"ok","active_streams":0,"version":"9.9.9"}"#,
                    false,
                )
            } else if encerrar && primeira.starts_with("POST /api/v1/sistema/encerrar") {
                ("200 OK", "{}", true)
            } else {
                ("404 Not Found", "{}", false)
            };
            let _ = write!(
                c,
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
                corpo.len()
            );
            let _ = c.flush();
            if sair {
                println!("falso: encerrando pela rota");
                std::process::exit(0);
            }
        });
    }
}
