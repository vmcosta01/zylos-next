//! F33.17, lote 1 do assimilador: a skill `xlsx_to_csv.py` do Hermes Agent (MIT, Nous
//! Research), gravada com o openpyxl de verdade, portada para plugin WebAssembly
//! (`crates/zylos-sandbox/plugins/hermes-xlsx-csv`) e julgada pelo portão.
//!
//! A gravação fica versionada em `tests/fixtures/hermes_xlsx_to_csv/gravacao/` (refazer com
//! `cargo run -p zylos-assimilator --example gravar_hermes_xlsx`), então este teste roda sem
//! Python. Com `python3` e `openpyxl` na máquina, o teste de deriva confere que a gravação
//! ainda bate com o original.
#![cfg(feature = "wasm")]

use std::path::PathBuf;
use std::process::Command;

use zylos_assimilator::porte_wasm::PorteWasm;
use zylos_assimilator::record::drift;
use zylos_assimilator::selftest::selftest;
use zylos_assimilator::{gate, ComandoOriginal, GateOpts, Recording};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/hermes_xlsx_to_csv")
}

fn gravacao() -> Recording {
    Recording::carregar(&fixtures().join("gravacao")).unwrap()
}

fn opts() -> GateOpts {
    GateOpts {
        exigir_caso_de_erro: true,
        proibidos: vec![fixtures().join("gravacao")],
        ..Default::default()
    }
}

#[test]
fn porte_wasm_do_xlsx_to_csv_passa_no_portao() {
    let rec = gravacao();
    assert!(rec.integra(), "a gravação versionada foi mexida");
    assert!(rec.cases.len() >= 10 && rec.heldout.len() >= 20);
    let porte = PorteWasm::de_arquivo(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../zylos-sandbox/tests/plugins/hermes-xlsx-csv.wasm"),
    )
    .unwrap();
    let g = gate(&rec, &porte, &opts());
    assert!(g.aprovado(), "{}\n{:#?}", g.resumo(), g.mismatches);
    assert!(selftest(&rec, &opts()).confiavel());
}

#[test]
fn gravacao_ainda_bate_com_o_original() {
    let tem_openpyxl = Command::new("python3")
        .args(["-c", "import openpyxl"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if !tem_openpyxl {
        eprintln!("sem python3 + openpyxl: pulando a deriva");
        return;
    }
    let original = ComandoOriginal::novo("python3", &["adaptador.py"])
        .com_arquivo(fixtures().join("adaptador.py"))
        .com_arquivo(fixtures().join("xlsx_to_csv.py"));
    let d = drift(&original, &gravacao()).unwrap();
    assert!(d.is_empty(), "{d:#?}");
}
