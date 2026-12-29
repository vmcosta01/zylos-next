//! Lista o que há dentro de um arquivo GGUF sem carregar os pesos: os
//! metadados curtos e, para cada tensor, nome, tipo ggml, formas e bytes.
//!
//! Uso: `cargo run --release -p zylos-motor --example inventario_gguf -- ARQUIVO.gguf`
//!
//! Lê só o cabeçalho (alguns MB), então roda em segundos mesmo num
//! arquivo de 20 GB. Listas longas (vocabulário) aparecem só com o tamanho.

use std::fs::File;
use std::io::BufReader;
use std::process::ExitCode;

use zylos_motor::gguf::{Gguf, Valor};

/// Resume um valor de metadado numa linha curta.
fn resumo(v: &Valor) -> String {
    match v {
        Valor::Lista(itens) if itens.len() > 16 => format!("[lista com {} itens]", itens.len()),
        Valor::Lista(itens) => {
            let partes: Vec<String> = itens.iter().map(resumo).collect();
            format!("[{}]", partes.join(", "))
        }
        Valor::Texto(t) if t.chars().count() > 80 => {
            let corte: String = t.chars().take(80).collect();
            format!("{corte:?}…")
        }
        Valor::Texto(t) => format!("{t:?}"),
        outro => outro
            .como_u64()
            .map(|n| n.to_string())
            .or_else(|| outro.como_f64().map(|f| f.to_string()))
            .unwrap_or_else(|| format!("{outro:?}")),
    }
}

fn main() -> ExitCode {
    let Some(caminho) = std::env::args().nth(1) else {
        eprintln!("uso: inventario_gguf ARQUIVO.gguf");
        return ExitCode::FAILURE;
    };
    let arquivo = match File::open(&caminho) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("não abriu o arquivo: {e}");
            return ExitCode::FAILURE;
        }
    };
    let gguf = match Gguf::ler(&mut BufReader::new(arquivo)) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("não leu o cabeçalho: {e}");
            return ExitCode::FAILURE;
        }
    };
    println!("# versao\t{}", gguf.versao);
    for (chave, valor) in &gguf.metadados {
        println!("meta\t{chave}\t{}", resumo(valor));
    }
    println!("# tensores\t{}", gguf.tensores.len());
    for t in &gguf.tensores {
        let dims: Vec<String> = t.dims.iter().map(u64::to_string).collect();
        println!(
            "tensor\t{}\t{}\t{}\t{}",
            t.nome,
            t.tipo,
            dims.join("x"),
            t.bytes
        );
    }
    ExitCode::SUCCESS
}
