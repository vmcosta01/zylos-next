//! Monta o grafo de uma pasta e mostra números e os chamadores de um símbolo.
//! `cargo run --release -p zylos-grafo-codigo --example grafo_do_repo -- <pasta> [símbolo | --json saida.json | --raio diff.txt]`
//! `--raio` lê um `git diff -U0` e imprime os arquivos afetados (profundidade 3).

use std::path::PathBuf;
use std::time::Instant;

use zylos_grafo_codigo::{GrafoCodigo, OpcoesGrafo};

fn main() {
    let mut args = std::env::args().skip(1);
    let raiz = PathBuf::from(args.next().unwrap_or_else(|| ".".into()));
    let simbolo = args.next();
    let t = Instant::now();
    let g = match GrafoCodigo::construir(&raiz, &OpcoesGrafo::default()) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("erro: {e}");
            std::process::exit(1);
        }
    };
    println!(
        "{} arquivos, {} símbolos, {} ligações, {} pulados, {:?}",
        g.arquivos_lidos,
        g.simbolos.len(),
        g.arestas.len(),
        g.arquivos_pulados.len(),
        t.elapsed()
    );
    if simbolo.as_deref() == Some("--json") {
        let saida = args.next().unwrap_or_else(|| "grafo.json".into());
        match serde_json::to_vec(&g) {
            Ok(b) => {
                if let Err(e) = std::fs::write(&saida, b) {
                    eprintln!("erro ao gravar {saida}: {e}");
                }
            }
            Err(e) => eprintln!("erro ao serializar: {e}"),
        }
        return;
    }
    if simbolo.as_deref() == Some("--raio") {
        let caminho = args.next().unwrap_or_else(|| "diff.txt".into());
        let diff = std::fs::read_to_string(&caminho).unwrap_or_default();
        let r = g.raio_por_linhas(&zylos_grafo_codigo::linhas_do_diff(&diff), 3, 5000);
        println!("alvos: {}", r.alvos.join(", "));
        for a in &r.arquivos {
            println!("arquivo: {a}");
        }
        return;
    }
    if let Some(nome) = simbolo {
        for s in g.buscar(&nome) {
            println!("== {}:{} {:?} {:?}", s.arquivo, s.linha, s.tipo, s.dono);
            for a in g.chamadores(s.id) {
                println!("  {}:{} {:?}", a.arquivo, a.linha, a.confianca);
            }
        }
    }
}
