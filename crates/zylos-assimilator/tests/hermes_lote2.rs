//! F33.17, lote 2 do assimilador: as skills de leitura do Hermes Agent (MIT, Nous Research)
//! `docx_read.py`, `pptx_read.py` e `xlsx_read.py`, gravadas com as bibliotecas de verdade,
//! portadas para plugins WebAssembly (`crates/zylos-sandbox/plugins/hermes-*-read`) e julgadas
//! pelo portão.
//!
//! As gravações ficam versionadas em `tests/fixtures/hermes_*_read/gravacao/` (refazer com
//! `cargo run -p zylos-assimilator --example gravar_hermes_docx|gravar_hermes_pptx|
//! gravar_hermes_xlsx_read`), então este teste roda sem Python. Com `python3` e as bibliotecas
//! na máquina, o teste de deriva confere que cada gravação ainda bate com o original.
#![cfg(feature = "wasm")]

use std::path::PathBuf;
use std::process::Command;

use zylos_assimilator::porte_wasm::PorteWasm;
use zylos_assimilator::record::drift;
use zylos_assimilator::selftest::selftest;
use zylos_assimilator::{gate, ComandoOriginal, GateOpts, Recording};

struct Skill {
    fixture: &'static str,
    script: &'static str,
    plugin: &'static str,
    modulo_python: &'static str,
}

const XLSX: Skill = Skill {
    fixture: "hermes_xlsx_read",
    script: "xlsx_read.py",
    plugin: "hermes-xlsx-read",
    modulo_python: "openpyxl",
};

const DOCX: Skill = Skill {
    fixture: "hermes_docx_read",
    script: "docx_read.py",
    plugin: "hermes-docx-read",
    modulo_python: "docx",
};

const PPTX: Skill = Skill {
    fixture: "hermes_pptx_read",
    script: "pptx_read.py",
    plugin: "hermes-pptx-read",
    modulo_python: "pptx",
};

fn pasta(s: &Skill) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(s.fixture)
}

fn opts(s: &Skill) -> GateOpts {
    GateOpts {
        exigir_caso_de_erro: true,
        proibidos: vec![pasta(s).join("gravacao")],
        ..Default::default()
    }
}

fn portao(s: &Skill) {
    let rec = Recording::carregar(&pasta(s).join("gravacao")).unwrap();
    assert!(
        rec.integra(),
        "a gravação versionada de {} foi mexida",
        s.fixture
    );
    assert!(rec.cases.len() >= 12 && rec.heldout.len() >= 20);
    let porte = PorteWasm::de_arquivo(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../zylos-sandbox/tests/plugins")
            .join(format!("{}.wasm", s.plugin)),
    )
    .unwrap();
    let g = gate(&rec, &porte, &opts(s));
    assert!(
        g.aprovado(),
        "{}: {}\n{:#?}",
        s.fixture,
        g.resumo(),
        g.mismatches
    );
    assert!(selftest(&rec, &opts(s)).confiavel());
}

fn deriva(s: &Skill) {
    let tem = Command::new("python3")
        .args(["-c", &format!("import {}", s.modulo_python)])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if !tem {
        eprintln!(
            "sem python3 + {}: pulando a deriva de {}",
            s.modulo_python, s.fixture
        );
        return;
    }
    let original = ComandoOriginal::novo("python3", &["adaptador.py"])
        .com_arquivo(pasta(s).join("adaptador.py"))
        .com_arquivo(pasta(s).join(s.script));
    let rec = Recording::carregar(&pasta(s).join("gravacao")).unwrap();
    let d = drift(&original, &rec).unwrap();
    assert!(d.is_empty(), "{}: {d:#?}", s.fixture);
}

#[test]
fn porte_wasm_do_xlsx_read_passa_no_portao() {
    portao(&XLSX);
}

#[test]
fn gravacao_do_xlsx_read_ainda_bate_com_o_original() {
    deriva(&XLSX);
}

#[test]
fn porte_wasm_do_pptx_read_passa_no_portao() {
    portao(&PPTX);
}

#[test]
fn gravacao_do_pptx_read_ainda_bate_com_o_original() {
    deriva(&PPTX);
}

#[test]
fn porte_wasm_do_docx_read_passa_no_portao() {
    portao(&DOCX);
}

#[test]
fn gravacao_do_docx_read_ainda_bate_com_o_original() {
    deriva(&DOCX);
}
