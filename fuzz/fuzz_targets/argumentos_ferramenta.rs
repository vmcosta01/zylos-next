#![no_main]

use libfuzzer_sys::fuzz_target;
use serde_json::Value;

// O reparo só devolve um objeto, e um que se escreve e se lê de novo. (Os valores podem mudar
// na última casa: o `serde_json` padrão arredonda números com muitas casas.)
fuzz_target!(|bruto: &str| {
    if let Some(valor) = zylos_pensar::falhas::reparar_json(bruto) {
        assert!(valor.is_object());
        assert!(serde_json::from_str::<Value>(&valor.to_string()).is_ok());
    }
});
