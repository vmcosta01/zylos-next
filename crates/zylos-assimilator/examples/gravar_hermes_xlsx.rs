//! Grava o comportamento de `xlsx_to_csv.py` (Hermes Agent) para o lote 1 do assimilador
//! (F33.17). Precisa de `python3` com `openpyxl`:
//!
//! ```text
//! cargo run -p zylos-assimilator --example gravar_hermes_xlsx
//! ```
//!
//! Grava em `tests/fixtures/hermes_xlsx_to_csv/gravacao/` (recording.json e heldout.json).

use std::path::PathBuf;

use serde_json::{json, Value};
use zylos_assimilator::{record, ComandoOriginal, OpcoesGravacao};

fn main() {
    let pasta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/hermes_xlsx_to_csv");
    let b64 = |nome: &str| -> String {
        let bytes = std::fs::read(pasta.join("planilhas").join(nome)).expect("planilha");
        codificar(&bytes)
    };
    let vendas = b64("vendas.xlsx");
    let duas = b64("duas_abas.xlsx");
    let entradas: Vec<Value> = vec![
        json!({"arquivo_b64": vendas}),
        json!({"arquivo_b64": vendas, "aba": "Datas"}),
        json!({"arquivo_b64": vendas, "so_valores": true}),
        json!({"arquivo_b64": vendas, "aba": "Vazia"}),
        json!({"arquivo_b64": vendas, "aba": "Nada"}),
        json!({"arquivo_b64": vendas, "aba": "Vendas", "delimitador": " "}),
        json!({"arquivo_b64": vendas, "delimitador": ";;"}),
        json!({"arquivo_b64": duas, "delimitador": ";"}),
        json!({"arquivo_b64": duas, "aba": "Primeira", "delimitador": "\t", "so_valores": false}),
        json!({"arquivo_b64": "bm9wZQ=="}),
        json!({"arquivo_b64": "x"}),
    ];
    let original = ComandoOriginal::novo("python3", &["adaptador.py"])
        .com_arquivo(pasta.join("adaptador.py"))
        .com_arquivo(pasta.join("xlsx_to_csv.py"));
    let mut op = OpcoesGravacao::nova("hermes_xlsx_to_csv");
    op.fuzz = 24;
    let rec = record(&original, &entradas, &op).expect("gravação");
    let destino = pasta.join("gravacao");
    rec.salvar(&destino).expect("salvar");
    println!(
        "{} casos, {} de fuzz, {} instáveis, fingerprint {} → {}",
        rec.cases.len(),
        rec.heldout.len(),
        rec.instaveis.len(),
        rec.fingerprint,
        destino.display()
    );
}

fn codificar(b: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() {
                s.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}
