#![no_main]

use libfuzzer_sys::fuzz_target;
use url::Url;

const LIMITE: usize = 64 * 1024;

// URL fixa: o fuzzer só varia o HTML, com teto de 64 KB.
fuzz_target!(|html: &str| {
    if html.len() > LIMITE {
        return;
    }
    let url = Url::parse("https://exemplo.test/").unwrap();
    let _ = zylos_rastreador::extrair::analisar(html, &url);
});
