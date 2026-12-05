### ARQUIVO: crates/zylos-memgym/src/sweep.rs
```rust
use serde::Serialize;

use crate::{avaliar, Knobs, Scorecard};

#[derive(Serialize)]
pub struct Tentativa {
    pub knob: String,
    pub valor: String,
    pub scorecard: Scorecard,
    pub aceita: bool,
}

#[derive(Serialize)]
pub struct ResultadoSweep {
    pub inicial: Knobs,
    pub final_: Knobs,
    pub scorecard_inicial: Scorecard,
    pub scorecard_final: Scorecard,
    pub tentativas: Vec<Tentativa>,
}

fn grades_limite() -> Vec<usize> { vec![2000, 3000, 4000, 6000] }
fn grades_recencia() -> Vec<f64> { vec![0.0, 0.25, 0.5, 0.75, 1.0] }
fn grades_tipo() -> Vec<f64> { vec![0.0, 0.15, 0.3, 0.6] }
fn grades_usos() -> Vec<u32> { vec![2, 3, 5] }
fn grades_dias() -> Vec<u32> { vec![7, 14, 30, 60] }

fn aplicar(k: &Knobs, knob: &str, val: &str) -> Option<Knobs> {
    let mut c = k.clone();
    match knob {
        "limite_prompt" => c.limite_prompt = val.parse().ok()?,
        "peso_recencia" => c.peso_recencia = val.parse().ok()?,
        "peso_tipo" => c.peso_tipo = val.parse().ok()?,
        "usos_para_promover" => c.usos_para_promover = val.parse().ok()?,
        "dias_para_podar" => c.dias_para_podar = val.parse().ok()?,
        _ => return None,
    }
    Some(c)
}

pub fn sweep(inicial: Knobs, passadas: usize) -> ResultadoSweep {
    let scorecard_inicial = avaliar(&inicial);
    let mut atual = inicial.clone();
    let mut nota_atual = scorecard_inicial.nota;
    let mut tentativas = Vec::new();

    for _ in 0..passadas {
        let mut mudou = false;

        for (nome, vals) in [
            ("limite_prompt", grades_limite().iter().map(|v| v.to_string()).collect::<Vec<_>>()),
            ("peso_recencia", grades_recencia().iter().map(|v| v.to_string()).collect::<Vec<_>>()),
            ("peso_tipo", grades_tipo().iter().map(|v| v.to_string()).collect::<Vec<_>>()),
            ("usos_para_promover", grades_usos().iter().map(|v| v.to_string()).collect::<Vec<_>>()),
            ("dias_para_podar", grades_dias().iter().map(|v| v.to_string()).collect::<Vec<_>>()),
        ] {
            for val in &vals {
                if let Some(cand) = aplicar(&atual, nome, val) {
                    let sc = avaliar(&cand);
                    let rejeitada = sc.rejeitado.is_some();
                    let aceita = !rejeitada && sc.nota > nota_atual;
                    if aceita {
                        nota_atual = sc.nota;
                        atual = cand;
                        mudou = true;
                    }
                    tentativas.push(Tentativa {
                        knob: nome.to_string(),
                        valor: val.clone(),
                        scorecard: sc,
                        aceita,
                    });
                }
            }
        }

        if !mudou {
            break;
        }
    }

    let scorecard_final = avaliar(&atual);
    ResultadoSweep {
        inicial,
        final_: atual,
        scorecard_inicial,
        scorecard_final,
        tentativas,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nota_final_maior_ou_igual_inicial() {
        let ini = Knobs::default();
        let res = sweep(ini.clone(), 3);
        assert!(res.scorecard_final.nota >= res.scorecard_inicial.nota);
    }

    #[test]
    fn empate_mantem_atual() {
        let ini = Knobs::default();
        let r1 = sweep(ini.clone(), 3);
        let r2 = sweep(ini, 3);
        assert_eq!(r1.final_, r2.final_);
        // nenhuma tentativa aceita tem nota <= a nota vigente no momento
        let mut nota_vigente = r1.scorecard_inicial.nota;
        for t in &r1.tentativas {
            if t.aceita {
                assert!(t.scorecard.nota > nota_vigente);
                nota_vigente = t.scorecard.nota;
            }
        }
    }

    #[test]
    fn deterministico_json_identico() {
        let ini = Knobs::default();
        let r1 = sweep(ini.clone(), 2);
        let r2 = sweep(ini, 2);
        let j1 = serde_json::to_string(&r1).unwrap_or_default();
        let j2 = serde_json::to_string(&r2).unwrap_or_default();
        assert_eq!(j1, j2);
    }
}
### ARQUIVO: crates/zylos-memgym/src/main.rs
```rust
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

use zylos_memgym::{avaliar, Knobs};
use zylos_memgym::sweep::sweep;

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
    if resultado.inicial.limite_prompt != resultado.final_.limite_prompt { mudados.push("limite_prompt"); }
    if (resultado.inicial.peso_recencia - resultado.final_.peso_recencia).abs() > f64::EPSILON { mudados.push("peso_recencia"); }
    if (resultado.inicial.peso_tipo - resultado.final_.peso_tipo).abs() > f64::EPSILON { mudados.push("peso_tipo"); }
    if resultado.inicial.usos_para_promover != resultado.final_.usos_para_promover { mudados.push("usos_para_promover"); }
    if resultado.inicial.dias_para_podar != resultado.final_.dias_para_podar { mudados.push("dias_para_podar"); }

    let rejeitadas = resultado.tentativas.iter().filter(|t| t.scorecard.rejeitado.is_some()).count();

    println!("nota inicial: {}", resultado.scorecard_inicial.nota);
    println!("nota final: {}", resultado.scorecard_final.nota);
    println!("knobs mudados: {}", if mudados.is_empty() { "nenhum".to_string() } else { mudados.join(", ") });
    println!("tentativas: {}", resultado.tentativas.len());
    println!("rejeitadas: {rejeitadas}");
}
```

Notas:
- Parse manual de argumentos conforme exigido; sem crate extra.
- A descida coordenada itera knobs na ordem fixa declarada no array.
- `avaliar` é chamada do `lib.rs` escrito pelo colega, assumida determinística.
- Empate rigoroso: troca só com nota estritamente maior (`>`).
- Cores/paleta não se aplicam a esta saída CLI/JSON pura.