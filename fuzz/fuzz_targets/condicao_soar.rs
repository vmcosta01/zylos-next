#![no_main]

use libfuzzer_sys::fuzz_target;
use serde_json::{json, Value};

// Contexto fixo pequeno: só exercita o compilador e o avaliador, sem estado.
fuzz_target!(|texto: &str| {
    let ctx: Value = json!({
        "nome": "ana",
        "idade": 30,
        "ativo": true,
        "pontos": 42.5,
    });
    let _ = zylos_fluxos::expressao::avaliar(texto, &ctx);
});
