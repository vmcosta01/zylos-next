//! A prova da F89.13 com um modelo de verdade, sobre `evals/cerebro/sentido.json`.
//!
//! `cargo run -p zylos-verification --example sentido -- pedidos PASTA` grava os pedidos em
//! `PASTA/pedido-N.txt`. Com a resposta de cada um em `PASTA/resposta-N.txt`,
//! `... -- contas PASTA` diz quantos errados foram barrados e quantos certos foram recusados.

use std::path::Path;

use serde_json::Value;
use zylos_verification::sentido::{ler, pedido, Juizo, Par};

const POR_PEDIDO: usize = 20;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [modo, pasta] = &args[..] else {
        return Err("uso: sentido pedidos|contas PASTA".into());
    };
    let lista: Value = serde_json::from_str(include_str!("../../../evals/cerebro/sentido.json"))?;
    let casos = ["casos", "respostas"].map(|k| lista[k].as_array().into_iter().flatten());
    let casos: Vec<&Value> = casos.into_iter().flatten().collect();
    let txt = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let mut todas: Vec<(bool, String, Par)> = casos
        .iter()
        .flat_map(|c| [("certo", true), ("errado", false)].map(|(k, certo)| (c, k, certo)))
        .map(|(c, k, certo)| {
            let (dito, fonte) = (txt(&c[k]), txt(&c["texto"]));
            let pergunta = c["pergunta"].as_str().map(str::to_string);
            let par = Par {
                pergunta,
                dito,
                fonte,
            };
            (certo, txt(&c["tipo"]), par)
        })
        .collect();
    // Embaralha sempre igual, sem padrão: alternar certo e errado entregaria a resposta.
    // As respostas vão nos últimos pedidos, porque o texto do pedido delas é outro.
    todas.sort_by_key(|(_, _, p)| {
        let bytes = p.dito.bytes().chain(p.fonte.bytes());
        let ordem = bytes.fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
        (p.pergunta.is_some(), ordem)
    });
    let (mut barrados, mut recusados) = (0, 0);
    for (n, lote) in todas.chunks(POR_PEDIDO).enumerate() {
        let pares: Vec<Par> = lote.iter().map(|(_, _, p)| p.clone()).collect();
        if modo == "pedidos" {
            std::fs::write(
                Path::new(pasta).join(format!("pedido-{n}.txt")),
                pedido(&pares),
            )?;
            continue;
        }
        let resposta = std::fs::read_to_string(Path::new(pasta).join(format!("resposta-{n}.txt")))?;
        for ((certo, tipo, p), j) in lote.iter().zip(ler(&resposta, lote.len())?) {
            match (certo, j == Juizo::Confirma) {
                (false, false) => barrados += 1,
                (true, false) => {
                    recusados += 1;
                    println!("recusou o certo ({tipo}, {j:?}): {}", p.dito);
                }
                (false, true) => println!("deixou passar ({tipo}): {}", p.dito),
                (true, true) => {}
            }
        }
    }
    if modo == "contas" {
        let n = casos.len();
        println!("barrados {barrados} de {n}; certos recusados {recusados} de {n}");
    }
    Ok(())
}
