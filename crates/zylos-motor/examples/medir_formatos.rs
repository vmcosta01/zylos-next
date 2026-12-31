//! Quanto cada formato da conta rápida muda a resposta do modelo real.
//!
//! ```text
//! cargo run --release -p zylos-motor --example medir_formatos -- \
//!     <modelo.gguf> <tabela-ple.gguf> <texto.txt> <palavras> [forma ...]
//! ```
//!
//! Compara cada forma com a conta exata: as palavras mais prováveis no começo da resposta
//! a um pedido fixo, e a distância KL a cada 8 palavras de um texto. As formas são `todos`,
//! um formato (`q4k`) ou todos menos um (`-q4k`).

use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use zylos_motor::blocos::TipoBloco;
use zylos_motor::carregador::{ConfigQwen4, Leitor};
use zylos_motor::conta_rapida;
use zylos_motor::leitura::{ler, Opcoes};
use zylos_motor::montagem::montar_no_disco;
use zylos_motor::servidor::FontePle;
use zylos_motor::sob_demanda::ArquivoEspecialistas;
use zylos_motor::tabela_ple::TabelaPle;
use zylos_motor::tokenizador::Tokenizador;
use zylos_motor::tronco::{EstadoMotor, ModeloMotor};

const PEDIDO: &str = "<|im_start|>system\nReasoning effort is set to off.<|im_end|>\n<|im_start|>user\nEscreva uma função em Rust que soma os números de um vetor.<|im_end|>\n<|im_start|>assistant\n<think></think>";

const FORMATOS: [(&str, TipoBloco); 6] = [
    ("q4k", TipoBloco::Q4K),
    ("q5k", TipoBloco::Q5K),
    ("q6k", TipoBloco::Q6K),
    ("iq4xs", TipoBloco::Iq4Xs),
    ("q8_0", TipoBloco::Q8_0),
    ("bf16", TipoBloco::Bf16),
];

/// Liga a conta rápida só nos formatos da `forma`; `exata` desliga.
fn escolher(forma: &str) -> Result<(), String> {
    conta_rapida::ligar(forma != "exata");
    if matches!(forma, "exata" | "todos") {
        conta_rapida::so_nos_formatos(None);
        return Ok(());
    }
    let (menos, nome) = forma
        .strip_prefix('-')
        .map_or((false, forma), |n| (true, n));
    if !FORMATOS.iter().any(|&(n, _)| n == nome) {
        return Err(format!("forma desconhecida {forma}"));
    }
    let tipos: Vec<TipoBloco> = FORMATOS
        .iter()
        .filter(|&&(n, _)| (n == nome) != menos)
        .map(|&(_, t)| t)
        .collect();
    conta_rapida::so_nos_formatos(Some(&tipos));
    Ok(())
}

/// Log-probabilidades no fim de cada bloco de `bloco` palavras.
fn passar(
    m: &ModeloMotor,
    ple: &FontePle,
    tokens: &[u32],
    bloco: usize,
) -> Result<Vec<Vec<f64>>, String> {
    let mut e = EstadoMotor::novo(m);
    let mut saidas = Vec::new();
    for (i, parte) in tokens.chunks(bloco).enumerate() {
        let base = i * bloco;
        let embs = (base..base + parte.len())
            .map(|pos| ple.entrada(tokens, pos))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        let embs: Vec<_> = embs.iter().map(Option::as_deref).collect();
        let palavras: Vec<usize> = parte.iter().map(|&t| t as usize).collect();
        let logits = ler(m, &mut e, &palavras, base, &embs, Opcoes::default())
            .map_err(|e| e.to_string())?
            .logits;
        let maximo = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let soma: f64 = logits.iter().map(|&l| f64::from(l - maximo).exp()).sum();
        saidas.push(
            logits
                .iter()
                .map(|&l| f64::from(l - maximo) - soma.ln())
                .collect(),
        );
    }
    Ok(saidas)
}

fn kl(certa: &[f64], outra: &[f64]) -> f64 {
    certa
        .iter()
        .zip(outra)
        .map(|(p, q)| p.exp() * (p - q))
        .sum()
}

fn melhor(v: &[f64]) -> usize {
    (0..v.len()).fold(0, |a, b| if v[b] > v[a] { b } else { a })
}

fn rodar() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [modelo, tabela, texto, palavras, formas @ ..] = args.as_slice() else {
        return Err("uso: <modelo> <tabela> <texto> <palavras> [forma ...]".into());
    };
    let palavras: usize = palavras.parse().map_err(|_| "palavras não é número")?;
    let aberto = File::open(modelo).map_err(|e| format!("abrir o modelo: {e}"))?;
    let mut leitor = Leitor::novo(BufReader::new(aberto)).map_err(|e| format!("GGUF: {e:?}"))?;
    let config = ConfigQwen4::do_gguf(leitor.gguf()).map_err(|e| format!("configuração: {e:?}"))?;
    let tok = Tokenizador::do_gguf(leitor.gguf()).map_err(|e| format!("tokenizador: {e:?}"))?;
    let arquivo = ArquivoEspecialistas::abrir(Path::new(modelo), 6 << 30)
        .map_err(|e| format!("especialistas: {e:?}"))?;
    let m = montar_no_disco(&mut leitor, &config, Arc::clone(&arquivo))
        .map_err(|e| format!("montar: {e:?}"))?;
    let ple = FontePle::Tabela(
        TabelaPle::abrir(leitor.gguf(), Path::new(tabela)).map_err(|e| format!("PLE: {e:?}"))?,
    );
    let codificar = |t: &str, especiais| {
        tok.codificar(t, especiais)
            .map_err(|e| format!("texto: {e:?}"))
    };
    let pedido = codificar(PEDIDO, true)?;
    let texto = std::fs::read_to_string(texto).map_err(|e| format!("abrir o texto: {e}"))?;
    let mut texto = codificar(&texto, false)?;
    texto.truncate(palavras);

    let medir = |forma: &str| {
        escolher(forma)?;
        let mut inicio = passar(&m, &ple, &pedido, pedido.len())?;
        Ok::<_, String>((inicio.swap_remove(0), passar(&m, &ple, &texto, 8)?))
    };
    let certas = medir("exata")?;
    let mut ordem: Vec<usize> = (0..certas.0.len()).collect();
    ordem.sort_by(|&a, &b| certas.0[b].total_cmp(&certas.0[a]));
    let primeiras = &ordem[..6];
    println!("pedido: {} palavras; ids {primeiras:?}", pedido.len());
    let mostrar =
        |v: &[f64]| -> Vec<String> { primeiras.iter().map(|&i| format!("{:.2}", v[i])).collect() };
    println!("exata  {:?}", mostrar(&certas.0));
    for forma in formas {
        let (inicio, pontos) = medir(forma)?;
        let kls: Vec<f64> = certas
            .1
            .iter()
            .zip(&pontos)
            .map(|(p, q)| kl(p, q))
            .collect();
        let iguais = certas
            .1
            .iter()
            .zip(&pontos)
            .filter(|(p, q)| melhor(p) == melhor(q))
            .count();
        println!(
            "{forma:7} {:?} 1ª id {}; KL no pedido {:.4}; no texto: média {:.4}, maior {:.4}, mesma palavra {iguais}/{}",
            mostrar(&inicio),
            melhor(&inicio),
            kl(&certas.0, &inicio),
            kls.iter().sum::<f64>() / kls.len() as f64,
            kls.iter().copied().fold(0.0, f64::max),
            kls.len()
        );
    }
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
