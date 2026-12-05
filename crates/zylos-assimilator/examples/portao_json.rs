//! Roda o portão de um porte WebAssembly contra uma gravação e imprime as diferenças em JSON
//! (uma por linha), com a entrada de cada caso. Ferramenta das rodadas de correção da F39.109:
//! os casos `Fuzz` nunca vão para quem porta; deles só sai o resumo por função.
//!
//! ```text
//! cargo run -p zylos-assimilator --features wasm --example portao_json -- GRAVACAO PLUGIN.wasm
//! ```

use std::path::PathBuf;

use serde_json::json;
use zylos_assimilator::porte_wasm::PorteWasm;
use zylos_assimilator::{gate, GateOpts, Recording};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let rec = Recording::carregar(&PathBuf::from(&a[0])).expect("gravação");
    let porte = PorteWasm::de_arquivo(&PathBuf::from(&a[1])).expect("plugin");
    let opts = GateOpts {
        exigir_caso_de_erro: true,
        ..Default::default()
    };
    let g = gate(&rec, &porte, &opts);
    eprintln!("{}", g.resumo());
    for m in &g.mismatches {
        let entrada = rec
            .cases
            .iter()
            .chain(rec.heldout.iter())
            .find(|c| c.id == m.caso)
            .map(|c| c.entrada.clone());
        println!(
            "{}",
            json!({"caso": m.caso, "conjunto": format!("{:?}", m.conjunto), "entrada": entrada,
                   "esperado": m.esperado, "obtido": m.obtido})
        );
    }
}
