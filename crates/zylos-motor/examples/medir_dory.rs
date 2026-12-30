//! Roda o protótipo do Dory 2.0 no nosso motor, a partir de tokens já prontos.
//!
//! ```text
//! cargo run --release -p zylos-motor --example medir_dory -- \
//!     <modelo.gguf> <tokens.txt> <voltas> <palavras a escrever> [núcleos] [logits.bin]
//! ```
//!
//! `tokens.txt` traz os números dos tokens separados por espaço (do `/tokenize` do gabarito).
//! Com `logits.bin`, grava os logits de cada posição lida, em `f32`. Escreve sempre a palavra
//! mais provável.

use std::fs::File;
use std::io::{BufReader, BufWriter, Write};
use std::process::ExitCode;
use std::time::Instant;
use zylos_motor::carregador::Leitor;
use zylos_motor::dory::ModeloDory;
use zylos_motor::especular::maior;

fn rodar() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [modelo, tokens, voltas, escrever, resto @ ..] = args.as_slice() else {
        return Err("uso: <modelo> <tokens> <voltas> <escrever> [núcleos] [logits]".into());
    };
    let numero = |s: &str| s.parse::<usize>().map_err(|e| format!("{s}: {e}"));
    let tarefas = match resto.first() {
        Some(n) => numero(n)?,
        None => zylos_motor::paralelo::tarefas_da_maquina(),
    };
    zylos_motor::conta_rapida::ligar(true);
    let tokens: Vec<usize> = std::fs::read_to_string(tokens)
        .map_err(|e| e.to_string())?
        .split_whitespace()
        .map(numero)
        .collect::<Result<_, _>>()?;

    let inicio = Instant::now();
    let arquivo = File::open(modelo).map_err(|e| e.to_string())?;
    let mut leitor = Leitor::novo(BufReader::new(arquivo)).map_err(|e| e.to_string())?;
    let m = ModeloDory::montar(&mut leitor, numero(voltas)?).map_err(|e| e.to_string())?;
    println!("abrir: {:.1} s", inicio.elapsed().as_secs_f64());

    let mut estado = m.estado();
    let mut gravar = match resto.get(1) {
        Some(c) => Some(BufWriter::new(File::create(c).map_err(|e| e.to_string())?)),
        None => None,
    };
    let inicio = Instant::now();
    let mut ultimo = Vec::new();
    for bloco in tokens.chunks(64) {
        let logits = m
            .passo(&mut estado, bloco, tarefas, gravar.is_some())
            .map_err(|e| e.to_string())?;
        if let Some(g) = &mut gravar {
            for x in logits.iter().flatten() {
                g.write_all(&x.to_le_bytes()).map_err(|e| e.to_string())?;
            }
        }
        ultimo = logits.into_iter().last().unwrap_or_default();
    }
    let seg = inicio.elapsed().as_secs_f64();
    println!(
        "ler: {} tokens, {:.1} por segundo",
        tokens.len(),
        tokens.len() as f64 / seg
    );

    let escrever = numero(escrever)?;
    let inicio = Instant::now();
    let mut saida = Vec::with_capacity(escrever);
    for _ in 0..escrever {
        let t = maior(&ultimo);
        saida.push(t.to_string());
        ultimo = m
            .passo(&mut estado, &[t], tarefas, false)
            .map_err(|e| e.to_string())?
            .swap_remove(0);
    }
    let seg = inicio.elapsed().as_secs_f64();
    println!("escrever: {:.2} por segundo", escrever as f64 / seg);
    println!("tokens: {}", saida.join(" "));
    Ok(())
}

fn main() -> ExitCode {
    match rodar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
