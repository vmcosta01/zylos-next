//! Roda o porte nativo contra a gravação do original (mesma conferência do portão, sem WASM),
//! para achar diferenças com mensagens legíveis.

use serde_json::Value;

fn casos(arquivo: &str) -> Vec<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../zylos-assimilator/tests/fixtures/hermes_xlsx_to_csv/gravacao")
        .join(arquivo);
    let v: Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    match v {
        Value::Array(a) => a,
        Value::Object(o) => o["cases"].as_array().unwrap().clone(),
        _ => panic!(),
    }
}

#[test]
fn porte_nativo_bate_com_a_gravacao() {
    let mut falhas = Vec::new();
    for c in casos("recording.json")
        .into_iter()
        .chain(casos("heldout.json"))
    {
        let obtido = match zylos_plugin_hermes_xlsx_csv::xlsx::converter(&c["entrada"]) {
            Ok(v) => serde_json::json!({"tipo": "ok", "valor": v}),
            Err((e, m)) => serde_json::json!({"tipo": "erro", "erro": e, "mensagem": m}),
        };
        if obtido != c["resultado"] {
            falhas.push(format!(
                "{}: esperado {}\n obtido {}",
                c["id"], c["resultado"], obtido
            ));
        }
    }
    assert!(falhas.is_empty(), "{}", falhas.join("\n"));
}
