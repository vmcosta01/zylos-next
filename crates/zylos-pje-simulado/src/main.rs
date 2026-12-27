//! Programa de linha de comando do PJe simulado.
//! Sobe o servidor e lê comandos do teclado para a senha e o relatório.

use std::io::BufRead;
use std::sync::Arc;
use zylos_pje_simulado::cenario::Cenario;
use zylos_pje_simulado::PjeSimulado;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let nome = args.next();
    let porta: u16 = match args.next() {
        Some(texto) => texto.parse()?,
        None => 4787,
    };
    let cenario = match nome {
        Some(n) => match Cenario::por_nome(&n) {
            Some(c) => c,
            None => {
                eprintln!("Cenário desconhecido: {n}");
                eprintln!("Nomes: {}", Cenario::NOMES.join(", "));
                std::process::exit(1);
            }
        },
        None => Cenario::default(),
    };
    let simulado = Arc::new(PjeSimulado::subir(cenario, porta).await?);
    println!("PJe simulado em {}", simulado.endereco());
    // A leitura do teclado trava; numa linha própria, ela não segura o servidor.
    let encerrar = tokio::task::spawn_blocking({
        let simulado = Arc::clone(&simulado);
        move || comandos(&simulado)
    })
    .await??;
    if !encerrar {
        tokio::signal::ctrl_c().await?;
    }
    Ok(())
}

/// Atende os comandos até "sair" (verdadeiro) ou até a entrada acabar (falso).
fn comandos(simulado: &PjeSimulado) -> anyhow::Result<bool> {
    for linha in std::io::stdin().lock().lines() {
        match linha?.trim() {
            "senha" => simulado.digitar_senha_do_token(true),
            "errada" => simulado.digitar_senha_do_token(false),
            "relatorio" => println!("{}", serde_json::to_string(&simulado.relatorio())?),
            "sair" => return Ok(true),
            _ => {}
        }
    }
    Ok(false)
}
