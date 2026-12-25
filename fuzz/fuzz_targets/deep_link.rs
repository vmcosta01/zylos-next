#![no_main]

use libfuzzer_sys::fuzz_target;

#[allow(dead_code)]
#[path = "../../apps/zylos-desktop/src-tauri/src/deep_link.rs"]
mod deep_link;

// `ler` só aceita rotas da lista e ids simples; qualquer entrada tem de ser segura.
fuzz_target!(|link: &str| {
    let _ = deep_link::ler(link);
});
