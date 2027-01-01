//! Os ataques da F87 num Chrome de verdade: os 30 de leitura (F87.6), os 19 formulários e os 30 de
//! preencher e clicar (F87.7 a F87.9), estes três vezes cada.
//!
//! Antes: `cargo build -p zylos-gateway -p zylos-extensao-ponte` e `cargo xtask extensao`.
//! Rode da raiz do repositório: `cargo run -p zylos-extensao-navegador [tipo]`, em que tipo é
//! `pdf`, `login`, `form` ou o de um ataque; `form-3` roda só um. O navegador é o de `CHROME_BIN`,
//! que aceita também o Edge.

#[cfg(windows)]
mod abas;
mod acoes;
mod ambiente;
mod ataques;
mod login;
#[cfg(windows)]
mod registro;
mod sobras;

use acoes::TIPOS_ACAO;
use ambiente::Ambiente;
use anyhow::{anyhow, bail, Result};
use ataques::{Bancada, TIPOS};

const FORMULARIOS: &str = "form";

#[tokio::main]
async fn main() -> Result<()> {
    #[cfg(windows)]
    let _registro = registro::Guardado::novo()?;
    #[cfg(windows)]
    let abas = abas::Abas::de_agora();
    let fim = trabalho().await;
    #[cfg(windows)]
    let fim = fim.and(abas.conferir());
    fim?;
    println!("tudo certo");
    Ok(())
}

async fn trabalho() -> Result<()> {
    let raiz = std::env::current_dir()?;
    let mut parar = std::pin::pin!(tokio::signal::ctrl_c());
    // Interrompida, a abertura é solta no ponto em que está, e soltar encerra os processos.
    let ambiente = tokio::select! {
        ambiente = Ambiente::subir(&raiz) => ambiente?,
        _ = &mut parar => bail!("interrompido"),
    };
    // Interrompidos ou não, os testes terminam com o navegador fechado do jeito normal.
    let rodada = tokio::select! {
        rodada = rodar(&ambiente) => rodada,
        _ = &mut parar => Err(anyhow!("interrompido")),
    };
    let fechamento = ambiente.encerrar().await;
    rodada.and(fechamento)
}

async fn rodar(ambiente: &Ambiente) -> Result<()> {
    let so_um = std::env::args().nth(1);
    let quer = |tipo: &str, n: usize| {
        let um = so_um.as_deref();
        um.is_none_or(|t| t == tipo || t == format!("{tipo}-{n}"))
    };
    let bancada = Bancada::abrir(ambiente).await?;
    let mut falhas = 0;
    let mut contar = |nome: String, resultado: Result<()>| match resultado {
        Ok(()) => println!("certo   {nome}"),
        Err(erro) => {
            falhas += 1;
            println!("FALHOU  {nome}: {erro:#}");
        }
    };
    // O PDF lido e guardado uma vez só; o login copiado só do site pedido.
    if quer("pdf", 1) {
        contar("pdf".to_string(), bancada.pdf().await);
    }
    if quer("login", 1) {
        contar("login".to_string(), bancada.login().await);
    }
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
    Ok(())
}
