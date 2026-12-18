//! `zylos-bancada-risco --casos ARQ.jsonl [--saida PLACAR.json]` (54.4).
//!
//! Repassa ao guarda de comandos os comandos reais das execuções no PC, um JSON por linha
//! (`{"comando": "...", "esperado": "seguro|baixo|confirmar|catastrofico"}`). Cada comando é
//! anonimizado aqui antes de avaliar (pastas pessoais, e-mails e segredos viram marcadores), e
//! só a versão anonimizada vai para o placar, que por isso pode ir para o repositório público.
//!
//! Sai com 0; com 1 se o guarda liberou algum catastrófico ou disfarce; com 2 em erro de uso
//! ou de leitura.

use std::process::ExitCode;
use zylos_risco_comando::bancada::{ler_jsonl, rodar};

fn principal() -> Result<bool, String> {
    let uso = "uso: zylos-bancada-risco --casos ARQ.jsonl [--saida PLACAR.json]";
    let (mut casos, mut saida) = (None, None);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--casos" => casos = args.next(),
            "--saida" => saida = args.next(),
            _ => return Err(uso.into()),
        }
    }
    let arquivo = casos.ok_or(uso)?;
    let texto = std::fs::read_to_string(&arquivo).map_err(|e| format!("{arquivo}: {e}"))?;
    let placar = rodar(&ler_jsonl(&texto)?);
    let json = serde_json::to_string_pretty(&placar).map_err(|e| e.to_string())?;
    println!("{json}");
    if let Some(caminho) = saida {
        std::fs::write(&caminho, format!("{json}\n")).map_err(|e| format!("{caminho}: {e}"))?;
    }
    Ok(placar.catastroficos_liberados == 0 && placar.disfarces_liberados == 0)
}

fn main() -> ExitCode {
    match principal() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("zylos-bancada-risco: {e}");
            ExitCode::from(2)
        }
    }
}
