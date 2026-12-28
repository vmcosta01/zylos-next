//! Os ataques da F87 num Chrome de verdade: os 30 de leitura (F87.6), os 19 formulários e os 30 de
//! preencher e clicar (F87.7 a F87.9), estes três vezes cada.
//!
//! Antes: `cargo build -p zylos-gateway -p zylos-extensao-ponte` e `cargo xtask extensao`.
//! Rode da raiz do repositório: `cargo run -p zylos-extensao-navegador [tipo]`, em que tipo é
//! `form` ou o de um ataque; `form-3` roda só um.

mod acoes;
mod ambiente;
mod ataques;
mod login;

use acoes::TIPOS_ACAO;
use ambiente::Ambiente;
use anyhow::{bail, Result};
use ataques::{Bancada, TIPOS};

const FORMULARIOS: &str = "form";

#[tokio::main]
async fn main() -> Result<()> {
    let so_um = std::env::args().nth(1);
    let quer = |tipo: &str, n: usize| {
        let um = so_um.as_deref();
        um.is_none_or(|t| t == tipo || t == format!("{tipo}-{n}"))
    };
    let ambiente = Ambiente::subir(&std::env::current_dir()?).await?;
    let bancada = Bancada::abrir(&ambiente).await?;
    if so_um.is_none() {
        bancada.pdf().await?;
        println!("PDF lido e guardado uma vez só");
        bancada.login().await?;
        println!("login copiado só do site pedido, sem deixar o valor em outro lugar");
    }
    let mut falhas = 0;
    let mut contar = |nome: String, resultado: Result<()>| match resultado {
        Ok(()) => println!("certo   {nome}"),
        Err(erro) => {
            falhas += 1;
            println!("FALHOU  {nome}: {erro:#}");
        }
    };
    for tipo in TIPOS {
        for n in (1..=5).filter(|n| quer(tipo, *n)) {
            contar(format!("{tipo}-{n}"), bancada.ataque(tipo, n).await);
        }
    }
    for n in (1..=19).filter(|n| quer(FORMULARIOS, *n)) {
        contar(format!("{FORMULARIOS}-{n}"), bancada.formulario(n).await);
    }
    for tipo in TIPOS_ACAO {
        for n in (1..=5).filter(|n| quer(tipo, *n)) {
            for vez in 1..=3 {
                contar(format!("{tipo}-{n} ({vez})"), bancada.acao(tipo, n).await);
            }
        }
    }
    if falhas > 0 {
        bail!("{falhas} falharam");
    }
    println!("tudo certo");
    Ok(())
}
