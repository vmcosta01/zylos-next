use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

use zylos_memgym::sweep::sweep;
use zylos_memgym::{avaliar, Knobs};

fn uso() {
    eprintln!("uso: zylos-memgym <comando> [opcoes]");
    eprintln!("  sweep [--saida DIR] [--passadas N]");
    eprintln!("  avaliar");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        uso();
        process::exit(2);
    }

    match args[0].as_str() {
        "sweep" => cmd_sweep(&args[1..]),
        "avaliar" => cmd_avaliar(),
        _ => {
            uso();
            process::exit(2);
        }
    }
}

fn cmd_avaliar() {
    let k = Knobs::default();
    let sc = avaliar(&k);
    match serde_json::to_string_pretty(&sc) {
        Ok(j) => println!("{j}"),
        Err(e) => {
            eprintln!("erro serializando: {e}");
            process::exit(1);
        }
    }
}

fn cmd_sweep(args: &[String]) {
    let mut dir_saida: PathBuf = PathBuf::from("target/memgym");
    let mut passadas: usize = 3;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "--saida" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("erro: --saida requer argumento");
                    process::exit(1);
                }
                dir_saida = PathBuf::from(&args[i]);
            }
            "--passadas" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("erro: --passadas requer argumento");
                    process::exit(1);
                }
                match args[i].parse::<usize>() {
                    Ok(v) => passadas = v,
                    Err(_) => {
                        eprintln!("erro: --passadas invalido");
                        process::exit(1);
                    }
                }
            }
            _ => {
                uso();
                process::exit(2);
            }
        }
        i += 1;
    }

    let ini = Knobs::default();
    let resultado = sweep(ini, passadas);

    if let Err(e) = fs::create_dir_all(&dir_saida) {
        eprintln!("erro criando diretorio: {e}");
        process::exit(1);
    }

    let caminho = dir_saida.join("sweep-summary.json");
    match serde_json::to_string_pretty(&resultado) {
        Ok(json) => {
            if let Err(e) = fs::write(&caminho, json) {
                eprintln!("erro escrevendo arquivo: {e}");
                process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("erro serializando: {e}");
            process::exit(1);
        }
    }

    let mut mudados = Vec::new();
    if resultado.inicial.limite_prompt != resultado.final_.limite_prompt {
        mudados.push("limite_prompt");
    }
    if (resultado.inicial.peso_recencia - resultado.final_.peso_recencia).abs() > f64::EPSILON {
        mudados.push("peso_recencia");
    }
    if (resultado.inicial.peso_tipo - resultado.final_.peso_tipo).abs() > f64::EPSILON {
        mudados.push("peso_tipo");
    }
    if resultado.inicial.usos_para_promover != resultado.final_.usos_para_promover {
        mudados.push("usos_para_promover");
    }
    if resultado.inicial.dias_para_podar != resultado.final_.dias_para_podar {
        mudados.push("dias_para_podar");
    }

    let rejeitadas = resultado
        .tentativas
        .iter()
        .filter(|t| t.scorecard.rejeitado.is_some())
        .count();

    println!("nota inicial: {}", resultado.scorecard_inicial.nota);
    println!("nota final: {}", resultado.scorecard_final.nota);
    println!(
        "knobs mudados: {}",
        if mudados.is_empty() {
            "nenhum".to_string()
        } else {
            mudados.join(", ")
        }
    );
    println!("tentativas: {}", resultado.tentativas.len());
    println!("rejeitadas: {rejeitadas}");
}
