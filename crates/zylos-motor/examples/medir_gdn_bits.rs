//! Mede, com o modelo real, o que se perde ao guardar o resumo do GDN em menos bits.
//!
//! ```text
//! cargo run --release -p zylos-motor --example medir_gdn_bits -- \
//!     --modelo <arquivo.gguf> --tabela-ple <arquivo.gguf> --texto <arquivo.txt> \
//!     [--palavras 3072] [--passo 64] [--cache-mb 8192] [--nucleos <n>]
//! ```
//!
//! Lê o mesmo texto várias vezes ao mesmo tempo, trecho a trecho: uma leitura sem parar
//! e uma por número de bits, que guarda e retoma o resumo a cada `--passo` palavras-pedaço.
//! 23 bits é o controle: mostra o desvio que qualquer mudança mínima já causa.
//! Usa a conta rápida, como o servidor. A saída só tem números, nunca o texto.

use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use zylos_motor::carregador::{ConfigQwen4, Leitor};
use zylos_motor::gdn::EstadoGdnMotor;
use zylos_motor::leitura::{ler, Opcoes};
use zylos_motor::montagem::montar_no_disco;
use zylos_motor::servidor::FontePle;
use zylos_motor::sob_demanda::ArquivoEspecialistas;
use zylos_motor::tabela_ple::TabelaPle;
use zylos_motor::tokenizador::Tokenizador;
use zylos_motor::tronco::{EstadoMotor, ModeloMotor};

const BITS: [u32; 4] = [23, 16, 12, 8];

/// Guarda e devolve `v` em inteiros de `bits` bits, com uma escala por linha.
fn ida_e_volta(v: &[f32], linha: usize, bits: u32) -> Vec<f32> {
    let teto = ((1u32 << (bits - 1)) - 1) as f32;
    v.chunks(linha)
        .flat_map(|l| {
            let maior = l.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            let escala = if maior > 0.0 { maior / teto } else { 1.0 };
            l.iter().map(move |x| (x / escala).round() * escala)
        })
        .collect()
}

fn guardar_e_retomar(e: &mut EstadoMotor, linha: usize, bits: u32) -> Result<(), String> {
    for g in e.gdn.iter_mut().flatten() {
        let conv = g.conv().to_vec();
        let s = ida_e_volta(g.s(), linha, bits);
        let (canais, n) = (conv.len() / 3, s.len());
        *g = EstadoGdnMotor::de_partes(conv, s, canais, 1, 1, n).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Logaritmo das probabilidades.
fn log_prob(logits: &[f32]) -> Vec<f64> {
    let maior = logits.iter().fold(f32::MIN, |m, &x| m.max(x)) as f64;
    let soma: f64 = logits.iter().map(|&x| (x as f64 - maior).exp()).sum();
    logits
        .iter()
        .map(|&x| x as f64 - maior - soma.ln())
        .collect()
}

fn mais_provavel(p: &[f64]) -> Option<usize> {
    (0..p.len()).max_by(|&a, &b| p[a].total_cmp(&p[b]))
}

/// Somas de uma variante ao longo do texto.
#[derive(Default)]
struct Placar {
    iguais: usize,
    kl: f64,
    kl_segunda_metade: f64,
    perda: f64,
}

struct Pedido {
    modelo: PathBuf,
    tabela_ple: Option<PathBuf>,
    texto: PathBuf,
    palavras: usize,
    passo: usize,
    cache_mb: usize,
    tarefas: usize,
}

fn ler_pedido() -> Result<Pedido, String> {
    let (mut modelo, mut tabela_ple, mut texto) = (None, None, None);
    let (mut palavras, mut passo, mut cache_mb) = (3072, 64, 8192);
    let mut tarefas = Opcoes::default().tarefas;
    let mut args = std::env::args().skip(1);
    while let Some(chave) = args.next() {
        let valor = args.next().ok_or(format!("{chave} sem valor"))?;
        let numero = || match valor.parse::<usize>() {
            Ok(n) if n > 0 => Ok(n),
            _ => Err(format!("{chave}: {valor} não é um número maior que zero")),
        };
        match chave.as_str() {
            "--modelo" => modelo = Some(PathBuf::from(&valor)),
            "--tabela-ple" => tabela_ple = Some(PathBuf::from(&valor)),
            "--texto" => texto = Some(PathBuf::from(&valor)),
            "--palavras" => palavras = numero()?,
            "--passo" => passo = numero()?,
            "--cache-mb" => cache_mb = numero()?,
            "--nucleos" => tarefas = numero()?,
            _ => return Err(format!("opção desconhecida {chave}")),
        }
    }
    Ok(Pedido {
        modelo: modelo.ok_or("falta --modelo")?,
        tabela_ple,
        texto: texto.ok_or("falta --texto")?,
        palavras,
        passo,
        cache_mb,
        tarefas,
    })
}

fn medir(
    m: &ModeloMotor,
    ple: &FontePle,
    tokens: &[u32],
    p: &Pedido,
    dk: usize,
) -> Result<(), String> {
    let voltas = (tokens.len() - 1) / p.passo;
    let opcoes = Opcoes {
        tarefas: p.tarefas,
        ..Opcoes::default()
    };
    let molde = EstadoMotor::novo(m);
    let mut certo = molde.clone();
    let mut variantes: Vec<_> = BITS
        .iter()
        .map(|&b| (b, molde.clone(), Placar::default()))
        .collect();
    let mut perda_certa = 0.0;
    for volta in 0..voltas {
        let trecho = volta * p.passo..(volta + 1) * p.passo;
        let palavras: Vec<usize> = tokens[trecho.clone()].iter().map(|&t| t as usize).collect();
        let embs = trecho
            .clone()
            .map(|pos| ple.entrada(tokens, pos))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        let embs: Vec<_> = embs.iter().map(Option::as_deref).collect();
        let seguinte = tokens[trecho.end] as usize;
        let avancar = |e: &mut EstadoMotor| {
            ler(m, e, &palavras, trecho.start, &embs, opcoes)
                .map(|fim| log_prob(&fim.logits))
                .map_err(|e| e.to_string())
        };
        let base = avancar(&mut certo)?;
        perda_certa -= base[seguinte];
        for (bits, e, placar) in &mut variantes {
            let outro = avancar(e)?;
            guardar_e_retomar(e, dk, *bits)?;
            let kl: f64 = base
                .iter()
                .zip(&outro)
                .map(|(a, b)| a.exp() * (a - b))
                .sum();
            placar.iguais += usize::from(mais_provavel(&base) == mais_provavel(&outro));
            placar.kl += kl;
            if volta >= voltas / 2 {
                placar.kl_segunda_metade += kl;
            }
            placar.perda -= outro[seguinte];
        }
        eprintln!("trecho {}/{voltas}", volta + 1);
    }
    let n = voltas as f64;
    println!("sem parar: perda média {:.4}", perda_certa / n);
    for (bits, _, placar) in &variantes {
        println!(
            "{bits} bits: mesma palavra {}/{voltas}, KL média {:.2e} (segunda metade {:.2e}), perda média {:.4}",
            placar.iguais,
            placar.kl / n,
            placar.kl_segunda_metade / (voltas - voltas / 2) as f64,
            placar.perda / n,
        );
    }
    Ok(())
}

fn rodar() -> Result<(), String> {
    let p = ler_pedido()?;
    zylos_motor::conta_rapida::ligar(true);
    let abrir = File::open(&p.modelo).map_err(|e| format!("abrir o modelo: {e}"))?;
    let mut leitor =
        Leitor::novo(BufReader::new(abrir)).map_err(|e| format!("ler o GGUF: {e:?}"))?;
    let config = ConfigQwen4::do_gguf(leitor.gguf()).map_err(|e| format!("configuração: {e:?}"))?;
    let tok = Tokenizador::do_gguf(leitor.gguf()).map_err(|e| format!("tokenizador: {e:?}"))?;
    let texto = std::fs::read_to_string(&p.texto).map_err(|e| format!("abrir o texto: {e}"))?;
    let mut tokens = tok
        .codificar(&texto, false)
        .map_err(|e| format!("texto: {e:?}"))?;
    tokens.truncate(p.palavras.saturating_add(1));
    if tokens.len() <= 2 * p.passo {
        return Err("texto curto demais: precisa de pelo menos dois trechos".into());
    }
    let arquivo = ArquivoEspecialistas::abrir(&p.modelo, p.cache_mb.saturating_mul(1 << 20))
        .map_err(|e| format!("especialistas: {e:?}"))?;
    let modelo = montar_no_disco(&mut leitor, &config, Arc::clone(&arquivo))
        .map_err(|e| format!("montar o modelo: {e:?}"))?;
    let ple = match &p.tabela_ple {
        Some(caminho) => FontePle::Tabela(
            TabelaPle::abrir(leitor.gguf(), caminho).map_err(|e| format!("tabela PLE: {e:?}"))?,
        ),
        None if config.ple_dim > 0 => return Err("este modelo precisa de --tabela-ple".into()),
        None => FontePle::Nenhuma,
    };
    medir(&modelo, &ple, &tokens, &p, config.dk)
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
