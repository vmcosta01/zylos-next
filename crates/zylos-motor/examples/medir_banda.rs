//! Quanto da banda da RAM o motor usa ao escrever (ideia do Hummingbird, arXiv 2507.03308).
//!
//! `medir_banda <modelo.gguf> <especialistas por camada> [palavras por segundo medidas]`
//!
//! Lê um bloco grande da RAM com todos os núcleos, soma no GGUF os pesos que cada palavra
//! nova percorre e diz o teto de palavras por segundo se tudo estivesse na RAM.

use std::fs::File;
use std::hint::black_box;
use std::thread;
use std::time::Instant;

use zylos_motor::gguf::Gguf;
use zylos_motor::paralelo::tarefas_da_maquina;

const PALAVRAS_DE_8: usize = (1 << 30) / 8;
const RODADAS: usize = 5;

/// GB/s da melhor de `RODADAS` leituras de 1 GB, repartidas entre `nucleos`.
fn banda(memoria: &[u64], nucleos: usize) -> f64 {
    let mut melhor = f64::MAX;
    for _ in 0..RODADAS {
        let inicio = Instant::now();
        thread::scope(|escopo| {
            for parte in memoria.chunks(memoria.len().div_ceil(nucleos)) {
                escopo.spawn(move || {
                    black_box(parte.iter().fold(0u64, |soma, v| soma.wrapping_add(*v)))
                });
            }
        });
        melhor = melhor.min(inicio.elapsed().as_secs_f64());
    }
    std::mem::size_of_val(memoria) as f64 / melhor / 1e9
}

/// Bytes de pesos que uma palavra percorre: (os de toda palavra, os dos especialistas).
fn bytes_por_palavra(gguf: &Gguf, usados: u64) -> Option<(f64, f64)> {
    let numero = |fim: &str| {
        let achado = gguf.metadados.iter().find(|(nome, _)| nome.ends_with(fim));
        achado.and_then(|(_, valor)| valor.como_u64())
    };
    let especialistas = numero(".expert_count")?;
    let blocos = numero(".block_count")?;
    let rascunho = numero(".nextn_predict_layers").unwrap_or(0);
    let (mut fixos, mut escolhidos) = (0u64, 0u64);
    for t in &gguf.tensores {
        // A tabela de entrada lê uma linha só, e a camada do rascunho não entra na passada.
        let do_rascunho = (blocos.saturating_sub(rascunho)..blocos)
            .any(|i| t.nome.starts_with(&format!("blk.{i}.")));
        if do_rascunho || t.nome.starts_with("token_embd") {
            continue;
        }
        if t.nome.contains("_exps") {
            escolhidos += t.bytes * usados / especialistas;
        } else {
            fixos += t.bytes;
        }
    }
    Some((fixos as f64 / 1e9, escolhidos as f64 / 1e9))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [modelo, usados, resto @ ..] = args.as_slice() else {
        return Err(
            "uso: medir_banda <modelo.gguf> <especialistas por camada> [palavras/s]".into(),
        );
    };
    let gguf = Gguf::ler(&mut File::open(modelo)?)?;
    let (fixos, escolhidos) =
        bytes_por_palavra(&gguf, usados.parse()?).ok_or("o modelo não diz os especialistas")?;
    let memoria: Vec<u64> = (0..PALAVRAS_DE_8 as u64).collect();
    let nucleos = tarefas_da_maquina();
    let um = banda(&memoria, 1);
    let todos = banda(&memoria, nucleos);
    let total = fixos + escolhidos;
    println!("RAM: {um:.1} GB/s com 1 núcleo, {todos:.1} GB/s com {nucleos}");
    println!(
        "por palavra: {total:.2} GB ({fixos:.2} de toda palavra, {escolhidos:.2} de especialistas)"
    );
    println!("teto só com a RAM: {:.1} palavras/s", todos / total);
    println!(
        "teto da RAM com os pesos de toda palavra na placa: {:.1}",
        todos / escolhidos
    );
    if let Some(medidas) = resto.first() {
        let usada = medidas.parse::<f64>()? * total / todos * 100.0;
        println!("a {medidas} palavras/s, o motor usa {usada:.0}% da banda");
    }
    Ok(())
}
