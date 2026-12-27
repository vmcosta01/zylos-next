//! Programa que o navegador abre para a extensão falar com o zylos. A saída padrão é só do canal.

use std::process::ExitCode;

use zylos_extensao_nucleo::identidade::origem_e_nossa;
use zylos_extensao_ponte::repasse::{atender, Pastas};

#[tokio::main]
async fn main() -> ExitCode {
    // O navegador passa a origem de quem chamou como argumento.
    if !std::env::args().skip(1).any(|a| origem_e_nossa(&a)) {
        eprintln!("zylos: este programa só atende a extensão do zylos");
        return ExitCode::from(2);
    }
    let programa = std::env::current_exe().unwrap_or_default();
    let Some(pastas) = Pastas::do_programa(&programa).or_else(Pastas::do_ambiente) else {
        eprintln!("zylos: não achei a pasta do usuário");
        return ExitCode::FAILURE;
    };
    match atender(tokio::io::stdin(), tokio::io::stdout(), pastas).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(erro) => {
            eprintln!("zylos: {erro}");
            ExitCode::FAILURE
        }
    }
}
