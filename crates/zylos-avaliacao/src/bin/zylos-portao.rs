//! Portão de qualidade das execuções noturnas do zylos.

#![forbid(unsafe_code)]

use std::path::PathBuf;
use zylos_avaliacao::{avaliadores_padrao, avaliar_portao, ler_pasta, Custo, Politica};

fn main() {
    let mut pasta: Option<PathBuf> = None;
    let mut teto_usd: Option<f64> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--teto-usd" => {
                match args
                    .next()
                    .and_then(|v| v.parse::<f64>().ok())
                    .filter(|v| v.is_finite() && *v > 0.0)
                {
                    Some(v) => teto_usd = Some(v),
                    None => sair_com_erro("--teto-usd precisa de um número > 0"),
                }
            }
            outro if outro.starts_with("--") => {
                sair_com_erro(&format!("opção desconhecida: {outro}"));
            }
            _ if pasta.is_some() => sair_com_erro("passe só uma pasta"),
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
        // Sem execuções não há o que avaliar: falhar evita que um exemplo que parou de
        // gravar passe o portão em silêncio.
        eprintln!(
            "nenhuma execução gravada em {}: portão não avaliado",
            pasta.display()
        );
        std::process::exit(1);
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

fn sair_com_erro(msg: &str) -> ! {
    eprintln!("{msg}\nuso: zylos-portao <pasta> [--teto-usd X]");
    std::process::exit(2);
}
