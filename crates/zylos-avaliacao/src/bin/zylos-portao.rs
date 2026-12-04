//! Portão de qualidade das execuções noturnas do zylos.

use std::path::PathBuf;
use zylos_avaliacao::{avaliadores_padrao, avaliar_portao, ler_pasta, Custo, Politica};

fn main() {
    let mut pasta: Option<PathBuf> = None;
    let mut teto_usd: Option<f64> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--teto-usd" => {
                teto_usd = args.next().and_then(|v| v.parse().ok());
            }
            _ => pasta = Some(PathBuf::from(arg)),
        }
    }
    let Some(pasta) = pasta else {
        eprintln!("uso: zylos-portao <pasta> [--teto-usd X]");
        std::process::exit(2);
    };

    let execs = match ler_pasta(&pasta) {
        Ok(e) => e,
        Err(erro) => {
            eprintln!("{}", erro);
            std::process::exit(2);
        }
    };

    if execs.is_empty() {
        println!("nenhuma execução gravada");
        std::process::exit(0);
    }

    let mut avaliadores = avaliadores_padrao();
    if let Some(teto) = teto_usd {
        // Troca só o teto do avaliador de custo; o piso da política continua o mesmo.
        avaliadores.retain(|a| a.nome() != "custo");
        avaliadores.insert(
            0,
            Box::new(Custo {
                teto_usd: teto,
                teto_tokens: 200_000,
            }),
        );
    }
    let politica = Politica::default();
    let veredito = avaliar_portao(&execs, &avaliadores, &politica);
    print!("{}", veredito.relatorio());
    std::process::exit(if veredito.passou() { 0 } else { 1 });
}
