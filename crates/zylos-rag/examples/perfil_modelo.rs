//! Mede quanto o modelo local leva por trecho (tarefa 22.9): um texto de ~400 tokens,
//! vetorizado três vezes depois de um aquecimento. Roda no CI antes da avaliação, com e sem
//! a troca dos pesos u8 por i8 (`ZYLOS_RAG_PESOS_U8=1`) e com o tract escolhendo os núcleos
//! como em outra CPU (`TRACT_X86_KIND`, `TRACT_CPU_ISA`), para achar o que deixa a CPU sem
//! AVX-512 tão lenta.
//!
//! `cargo run --release -p zylos-rag --example perfil_modelo`

use std::time::Instant;

use zylos_rag::embeddings_onnx::{especificacao_do_ambiente, pasta_modelos, Local};
use zylos_rag::Embeddings;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let amb = |k: &str| std::env::var(k).ok();
    let l = Local::com(
        especificacao_do_ambiente(&amb),
        &pasta_modelos(&amb),
        false,
        None,
    );
    if !l.presente() {
        eprintln!("modelo ausente em {}", l.pasta().display());
        std::process::exit(1);
    }
    let frase = "O gateway guarda as execuções de cada tenant numa pasta própria e confere a \
                 cota antes de começar uma nova; ";
    let texto = vec![frase.repeat(16)];
    let ini = Instant::now();
    l.vetores(&texto).await.expect("aquecimento");
    let carga = ini.elapsed();
    let ini = Instant::now();
    for _ in 0..3 {
        l.vetores(&texto).await.expect("vetor");
    }
    let cada = ini.elapsed() / 3;
    let var = |k: &str| std::env::var(k).unwrap_or_else(|_| "-".into());
    println!(
        "[perfil] pesos_u8={} kind={} isa={}: carga e 1º trecho {:.1} s, depois {:.2} s por trecho",
        var("ZYLOS_RAG_PESOS_U8"),
        var("TRACT_X86_KIND"),
        var("TRACT_CPU_ISA"),
        carga.as_secs_f64(),
        cada.as_secs_f64()
    );
    // Nota lida pelo `zylos evolucao experimento` (alvo rag-e5): tempo por trecho, em ms.
    println!("nota: {}", cada.as_millis());
}
