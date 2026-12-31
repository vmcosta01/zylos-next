//! Quanto uma conversa guardada no SSD ocupa e quanto a resposta muda depois da volta.
//!
//! ```text
//! cargo run --release -p zylos-motor --example medir_ssd -- \
//!     <modelo.gguf> <tabela-ple.gguf> <texto.txt> <pasta> <guardar> <seguir>
//! ```
//!
//! Lê `guardar` palavras-pedaço, guarda a conversa em `pasta`, abre de novo e lê mais
//! `seguir` nos dois estados, comparando a distância KL palavra a palavra.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;
use zylos_motor::carregador::{ConfigQwen4, Leitor};
use zylos_motor::conversas::ArmazemConversas;
use zylos_motor::foto::ChaveFoto;
use zylos_motor::leitura::{ler, Opcoes};
use zylos_motor::montagem::montar_no_disco;
use zylos_motor::servidor::FontePle;
use zylos_motor::sob_demanda::ArquivoEspecialistas;
use zylos_motor::tabela_ple::TabelaPle;
use zylos_motor::tokenizador::Tokenizador;
use zylos_motor::tronco::EstadoMotor;

const CACHE: usize = 2048 << 20;

fn log_prob(logits: &[f32]) -> Vec<f64> {
    let maior = f64::from(logits.iter().fold(f32::MIN, |m, &x| m.max(x)));
    let soma: f64 = logits.iter().map(|&x| (f64::from(x) - maior).exp()).sum();
    logits
        .iter()
        .map(|&x| f64::from(x) - maior - soma.ln())
        .collect()
}

fn rodar() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [modelo, tabela, texto, pasta, guardar, seguir] = &args[..] else {
        return Err(
            "uso: medir_ssd <modelo> <tabela-ple> <texto> <pasta> <guardar> <seguir>".into(),
        );
    };
    let numero = |s: &str| s.parse::<usize>().map_err(|e| format!("{s}: {e}"));
    let (guardar, seguir) = (numero(guardar)?, numero(seguir)?);
    zylos_motor::conta_rapida::ligar(true);

    let abrir = |p: &str| {
        let arquivo = File::open(p).map_err(|e| format!("{p}: {e}"))?;
        Leitor::novo(BufReader::new(arquivo)).map_err(|e| format!("{p}: {e:?}"))
    };
    let mut leitor = abrir(modelo)?;
    let config = ConfigQwen4::do_gguf(leitor.gguf()).map_err(|e| format!("{e:?}"))?;
    let tok = Tokenizador::do_gguf(leitor.gguf()).map_err(|e| format!("{e:?}"))?;
    let arquivo =
        ArquivoEspecialistas::abrir(Path::new(modelo), CACHE).map_err(|e| format!("{e:?}"))?;
    let m = montar_no_disco(&mut leitor, &config, arquivo).map_err(|e| format!("{e:?}"))?;
    let ple = FontePle::Tabela(
        TabelaPle::abrir(abrir(tabela)?.gguf(), Path::new(tabela))
            .map_err(|e| format!("tabela: {e:?}"))?,
    );

    let texto = std::fs::read_to_string(texto).map_err(|e| format!("{texto}: {e}"))?;
    let mut tokens = tok.codificar(&texto, false).map_err(|e| format!("{e:?}"))?;
    if tokens.len() < guardar + seguir {
        return Err(format!("o texto só tem {} palavras-pedaço", tokens.len()));
    }
    tokens.truncate(guardar + seguir);
    let entradas: Vec<Option<Vec<f32>>> = (0..tokens.len())
        .map(|pos| ple.entrada(&tokens, pos).map_err(|e| e.to_string()))
        .collect::<Result<_, _>>()?;
    let avancar = |e: &mut EstadoMotor, de: usize, ate: usize| -> Result<Vec<f32>, String> {
        let palavras: Vec<usize> = tokens[de..ate].iter().map(|&t| t as usize).collect();
        let ples: Vec<Option<&[f32]>> = entradas[de..ate].iter().map(|p| p.as_deref()).collect();
        ler(&m, e, &palavras, de, &ples, Opcoes::default())
            .map(|fim| fim.logits)
            .map_err(|e| e.to_string())
    };

    let molde = EstadoMotor::novo(&m);
    let mut seguiu = molde.clone();
    avancar(&mut seguiu, 0, guardar)?;
    let chave = ChaveFoto {
        dono: "medida".into(),
        conversa: "medida".into(),
        modelo: "medida".into(),
        contexto: 0,
        formato: "medida".into(),
        modelo_conversa: "medida".into(),
    };
    let armazem = ArmazemConversas::abrir(pasta, u64::MAX, u64::MAX).map_err(|e| e.to_string())?;
    let inicio = Instant::now();
    let bytes = armazem
        .guardar(&chave, &tokens[..guardar], &seguiu, u64::MAX)
        .map_err(|e| e.to_string())?;
    let gravar = inicio.elapsed();
    let inicio = Instant::now();
    let (mut voltou, _) = armazem
        .ultima(&chave, &molde)
        .map_err(|e| e.to_string())?
        .ok_or("a conversa não voltou")?;
    println!(
        "{guardar} palavras: {:.1} MB gravados em {gravar:.2?}, volta em {:.2?}",
        bytes as f64 / 1e6,
        inicio.elapsed()
    );

    let (mut soma, mut iguais) = (0.0, 0);
    for pos in guardar..guardar + seguir {
        let p = log_prob(&avancar(&mut seguiu, pos, pos + 1)?);
        let q = log_prob(&avancar(&mut voltou, pos, pos + 1)?);
        soma += p
            .iter()
            .zip(&q)
            .map(|(a, b)| a.exp() * (a - b))
            .sum::<f64>();
        let maior = |v: &[f64]| (0..v.len()).max_by(|&a, &b| v[a].total_cmp(&v[b]));
        iguais += usize::from(maior(&p) == maior(&q));
    }
    println!(
        "{seguir} palavras depois da volta: mesma escolha em {iguais}, KL média {:.2e}",
        soma / seguir as f64
    );
    armazem
        .apagar_conversa("medida", "medida")
        .map_err(|e| e.to_string())?;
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
