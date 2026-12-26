#![no_main]

use libfuzzer_sys::fuzz_target;
use serde_json::Value;

// Bytes viram JSON; só o que é JSON válido chega ao importador.
fuzz_target!(|bytes: &[u8]| {
    if let Ok(valor) = serde_json::from_slice::<Value>(bytes) {
        let _ = zylos_fluxos::langflow::importar(&valor, "x");
    }
});
