//! F39.109, lote 8: partes puras do omni-video2note do QwenLM/Qwen-MM-Plugins (Apache-2.0):
//! evidência e JSON da resposta do modelo, entendimento do vídeo, documento de reserva, esquemas,
//! tempos de amostragem de quadros, duplicatas e rótulos do PDF, gravadas com o Python
//! original, portadas para plugin WebAssembly (`crates/zylos-sandbox/plugins/qwen-mm-video2note`) e
//! julgadas pelo portão.
//!
//! A gravação fica versionada em `tests/fixtures/qwen_mm_video2note/gravacao/` (refazer com
//! `cargo run -p zylos-assimilator --example gravar_qwen_mm_video2note`), então este teste roda sem
//! Python. Com `python3` e pydantic, openai, docstring_parser, o teste de deriva confere que a gravação ainda bate.
#![cfg(feature = "wasm")]

use std::path::PathBuf;
use std::process::Command;

use zylos_assimilator::porte_wasm::PorteWasm;
use zylos_assimilator::record::drift;
use zylos_assimilator::selftest::selftest;
use zylos_assimilator::{gate, ComandoOriginal, GateOpts, Recording};

const ARQUIVOS: &[&str] = &[
    "shared_init.py",
    "api_omni.py",
    "api_openai.py",
    "dashscope_upload.py",
    "env.py",
    "syscmd.py",
    "video.py",
    "schemas.py",
    "note_builder.py",
    "model_gateway.py",
    "media.py",
    "frame_selection.py",
    "image_quality.py",
    "rendering.py",
    "config.py",
    "omni_client.py",
    "artifacts.py",
];

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qwen_mm_video2note")
}

fn opts() -> GateOpts {
    GateOpts {
        exigir_caso_de_erro: true,
        proibidos: vec![fixtures().join("gravacao")],
        ..Default::default()
    }
}

#[test]
fn porte_wasm_passa_no_portao() {
    let rec = Recording::carregar(&fixtures().join("gravacao")).unwrap();
    assert!(rec.integra(), "a gravação versionada foi mexida");
    assert!(rec.cases.len() >= 300 && rec.heldout.len() >= 250);
    let porte = PorteWasm::de_arquivo(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../zylos-sandbox/tests/plugins/qwen-mm-video2note.wasm"),
    )
    .unwrap();
    let g = gate(&rec, &porte, &opts());
    assert!(g.aprovado(), "{}\n{:#?}", g.resumo(), g.mismatches);
    assert!(selftest(&rec, &opts()).confiavel());
}

#[test]
fn gravacao_ainda_bate_com_o_original() {
    let mods = "pydantic, openai, docstring_parser".replace(' ', "");
    let tem = Command::new("python3")
        .args(["-c", &format!("import {mods}")])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if !tem {
        eprintln!("sem python3 + pydantic, openai, docstring_parser: pulando a deriva");
        return;
    }
    let pasta = fixtures();
    let mut original =
        ComandoOriginal::novo("python3", &["adaptador.py"]).com_arquivo(pasta.join("adaptador.py"));
    for nome in ARQUIVOS {
        original = original.com_arquivo(pasta.join("original").join(nome));
    }
    let rec = Recording::carregar(&pasta.join("gravacao")).unwrap();
    let d = drift(&original, &rec).unwrap();
    assert!(d.is_empty(), "o original mudou desde a gravação: {d:#?}");
}
