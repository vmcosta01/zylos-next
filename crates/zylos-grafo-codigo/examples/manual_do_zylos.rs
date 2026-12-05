//! Gera o manual de comportamentos do zylos (F40.8) a partir do catálogo e do grafo.
//! `cargo run -p zylos-grafo-codigo --example manual_do_zylos [-- <raiz do repositório>]`
//! Lê `docs/manual-zylos/comportamentos.toml` e grava `docs/manual-zylos/README.md`.

use std::path::PathBuf;

use zylos_grafo_codigo::manual::{ler_catalogo, markdown, montar};
use zylos_grafo_codigo::{GrafoCodigo, OpcoesGrafo};

fn main() {
    let raiz = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    let pasta = raiz.join("docs/manual-zylos");
    let cat = match std::fs::read_to_string(pasta.join("comportamentos.toml"))
        .map_err(|e| e.to_string())
        .and_then(|t| ler_catalogo(&t))
    {
        Ok(c) => c,
        Err(e) => {
            eprintln!("erro no catálogo: {e}");
            std::process::exit(1);
        }
    };
    let alvo = raiz.join("crates/zylos-agente/src");
    let g = match GrafoCodigo::construir(&alvo, &OpcoesGrafo::default()) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("erro no grafo: {e}");
            std::process::exit(1);
        }
    };
    let fonte = |arq: &str| std::fs::read_to_string(alvo.join(arq)).ok();
    let mut entradas = montar(&g, &cat, &fonte, 1, 25);
    // Caminhos a partir da raiz do repositório.
    for l in entradas.iter_mut().flat_map(|e| e.locais.iter_mut()) {
        l.arquivo = format!("crates/zylos-agente/src/{}", l.arquivo);
    }
    let faltando: Vec<&String> = entradas.iter().flat_map(|e| &e.faltando).collect();
    if let Err(e) = std::fs::write(pasta.join("README.md"), markdown(&entradas)) {
        eprintln!("erro ao gravar o manual: {e}");
        std::process::exit(1);
    }
    println!(
        "{} comportamentos; âncoras faltando: {faltando:?}",
        entradas.len()
    );
}
