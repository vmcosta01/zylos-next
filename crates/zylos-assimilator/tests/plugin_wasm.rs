//! F33.10 + aceite da 34.4: a skill Python `divisao.py` portada para plugin `wasm32-wasip2`
//! passa no portão com 100% dos casos gravados e de fuzz, e o self-test recusa os 5 portes
//! errados. O plugin está em `crates/zylos-sandbox/tests/plugins/divisao.wasm`
//! (fonte em `crates/zylos-sandbox/plugins/divisao`).
#![cfg(feature = "wasm")]

use std::path::PathBuf;
use std::process::Command;

use serde_json::json;
use zylos_assimilator::porte_wasm::PorteWasm;
use zylos_assimilator::selftest::selftest;
use zylos_assimilator::{
    gate, record, ComandoOriginal, GateOpts, HttpResponseRule, OpcoesGravacao,
};

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn plugin() -> PorteWasm {
    PorteWasm::de_arquivo(&raiz().join("../zylos-sandbox/tests/plugins/divisao.wasm")).unwrap()
}

#[test]
fn plugin_wasm_passa_no_portao_contra_a_skill_python() {
    let Some(py) = ["python3", "python"].into_iter().find(|p| {
        Command::new(p)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }) else {
        eprintln!("sem python: pulando");
        return;
    };
    let original = ComandoOriginal::novo(py, &["divisao.py"])
        .com_arquivo(raiz().join("tests/fixtures/divisao/divisao.py"));
    let mut op = OpcoesGravacao::nova("divisao");
    op.regras_http = vec![HttpResponseRule::nova("POST", "/alertas", 202, "{}")];
    op.fuzz = 32;
    let rec = record(
        &original,
        &[
            json!({"a": 10, "b": 3}),
            json!({"a": 7, "b": 0}),
            json!({"a": 250, "b": 5}),
            json!({"a": 9, "b": 2, "avisar": true}),
            json!({"a": -8, "b": 3}),
        ],
        &op,
    )
    .unwrap();
    let pasta = tempfile::tempdir().unwrap();
    rec.salvar(pasta.path()).unwrap();
    let opts = GateOpts {
        exigir_caso_de_erro: true,
        proibidos: vec![pasta.path().to_path_buf()],
        ..Default::default()
    };
    let porte = plugin();
    assert_eq!(porte.sha256.len(), 64);
    let g = gate(&rec, &porte, &opts);
    assert!(g.aprovado(), "{:#?}", g);
    assert!(selftest(&rec, &opts).confiavel());
}

#[test]
fn plugin_wasm_contra_a_gravacao_de_referencia() {
    // Sem Python: a referência em Rust tem o mesmo comportamento.
    let rec = zylos_assimilator::selftest::gravacao_de_referencia();
    let g = gate(&rec, &plugin(), &GateOpts::default());
    assert!(g.aprovado(), "{:#?}", g.checks);
}

#[test]
fn entrada_inesperada_vira_erro_da_skill_e_nao_derruba_o_host() {
    let p = plugin();
    let mut amb = zylos_assimilator::Ambiente::default();
    // `Value::String` serializa como texto JSON válido; o plugin recebe uma string, não objeto.
    let r = zylos_assimilator::Porte::chamar(&p, &json!("x"), &mut amb);
    assert_eq!(
        r,
        zylos_assimilator::Resultado::erro("ZeroDivisionError", "division by zero")
    );
}
