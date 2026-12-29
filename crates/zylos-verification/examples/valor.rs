//! A prova do valor que não bate (F89.5) com um modelo de verdade, sobre
//! `evals/cerebro/outro-valor.json`.
//!
//! `cargo run -p zylos-verification --example valor -- pedidos PASTA` grava os pedidos em
//! `PASTA/pedido-N.txt`. Com a resposta de cada um em `PASTA/resposta-N.txt`,
//! `... -- contas PASTA` diz em quantos casos o aviso saiu, e se devia.

use std::path::Path;

use serde_json::Value;
use zylos_verification::confronto::suspeitas;
use zylos_verification::valor::{ler, pedido, Caso, Registro};

const POR_PEDIDO: usize = 8;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [modo, pasta] = &args[..] else {
        return Err("uso: valor pedidos|contas PASTA".into());
    };
    let lista: Value =
        serde_json::from_str(include_str!("../../../evals/cerebro/outro-valor.json"))?;
    let casos = lista["casos"].as_array().ok_or("a lista não traz casos")?;
    let txt = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let registro = |v: &Value| Registro {
        titulo: txt(&v["titulo"]),
        data: txt(&v["data"]),
        texto: txt(&v["texto"]),
    };
    // Uma pergunta por suspeita, como na resposta de verdade, com o número do caso dela.
    let mut todas: Vec<(usize, Caso)> = Vec::new();
    for (i, c) in casos.iter().enumerate() {
        let (pergunta, resposta) = (txt(&c["pergunta"]), txt(&c["resposta"]));
        let (citado, outro) = (registro(&c["citado"]), registro(&c["outro"]));
        let trechos = [citado.texto.as_str(), outro.texto.as_str()];
        let achadas = suspeitas(&pergunta, &resposta, &trechos, &[true, false], POR_PEDIDO);
        if achadas.is_empty() {
            println!("sem suspeita ({}): {pergunta}", txt(&c["tipo"]));
        }
        todas.extend(achadas.iter().map(|s| {
            let caso = Caso {
                pergunta: pergunta.clone(),
                resposta: resposta.clone(),
                citado: citado.clone(),
                outro: outro.clone(),
                frase: s.frase.to_string(),
            };
            (i, caso)
        }));
    }
    // Embaralha sempre igual: a lista vem agrupada por tipo, o que entregaria a resposta.
    todas.sort_by_key(|(_, c)| {
        let bytes = c.frase.bytes().chain(c.citado.texto.bytes());
        bytes.fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        })
    });
    let mut avisou = vec![false; casos.len()];
    for (n, lote) in todas.chunks(POR_PEDIDO).enumerate() {
        if modo == "pedidos" {
            let do_lote: Vec<Caso> = lote.iter().map(|(_, c)| c.clone()).collect();
            std::fs::write(
                Path::new(pasta).join(format!("pedido-{n}.txt")),
                pedido(&do_lote),
            )?;
            continue;
        }
        let resposta = std::fs::read_to_string(Path::new(pasta).join(format!("resposta-{n}.txt")))?;
        for ((i, c), j) in lote.iter().zip(ler(&resposta, lote.len())?) {
            avisou[*i] |= c.avisar(j);
            if c.avisar(j) != (casos[*i]["avisar"] == true) {
                println!("{} → {j:?}: {}", txt(&casos[*i]["tipo"]), c.frase);
            }
        }
    }
    if modo == "contas" {
        for (deve, nome) in [(true, "avisos certos"), (false, "avisos à toa")] {
            let deles = || {
                let juntos = casos.iter().zip(&avisou);
                juntos.filter(move |(c, _)| (c["avisar"] == true) == deve)
            };
            println!(
                "{nome}: {} de {}",
                deles().filter(|(_, a)| **a).count(),
                deles().count()
            );
        }
    }
    Ok(())
}
