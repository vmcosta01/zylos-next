//! Grava o comportamento de `docx_read.py` (Hermes Agent) para o lote do assimilador.
//! Precisa de `python3` com `python-docx` (1.2.0):
//!
//! ```text
//! cargo run -p zylos-assimilator --example gravar_hermes_docx
//! Grava em `tests/fixtures/hermes_docx_read/gravacao/` (recording.json e heldout.json).

use std::path::PathBuf;

use serde_json::{json, Value};
use zylos_assimilator::{record, ComandoOriginal, OpcoesGravacao};

fn main() {
    let pasta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/hermes_docx_read");
    
    let b64 = |nome: &str| -> String {
        let bytes = std::fs::read(pasta.join("documentos").join(nome)).expect("documento");
        codificar(&bytes)
    };
    
    let relatorio = b64("relatorio.docx");
    let vazio = b64("vazio.docx");
    let estilos = b64("estilos.docx");
    let mesclas = b64("mesclas.docx");

    let mut entradas: Vec<Value> = vec![
        // Casos válidos: 4 documentos x 3 modos = 12 entradas
        json!({"arquivo_b64": relatorio, "modo": "texto"}),
        json!({"arquivo_b64": relatorio, "modo": "estrutura"}),
        json!({"arquivo_b64": relatorio, "modo": "estilos"}),
        
        json!({"arquivo_b64": vazio, "modo": "texto"}),
        json!({"arquivo_b64": vazio, "modo": "estrutura"}),
        json!({"arquivo_b64": vazio, "modo": "estilos"}),
        
        json!({"arquivo_b64": estilos, "modo": "texto"}),
        json!({"arquivo_b64": estilos, "modo": "estrutura"}),
        json!({"arquivo_b64": estilos, "modo": "estilos"}),
        // Células mescladas, tabela aninhada, cabeçalhos entre seções, w:ins e campo
        json!({"arquivo_b64": mesclas, "modo": "texto"}),
        json!({"arquivo_b64": mesclas, "modo": "estrutura"}),
        json!({"arquivo_b64": mesclas, "modo": "estilos"}),

        // Erros esperados
        json!({"arquivo_b64": relatorio, "modo": "imagens"}), // modo inválido
        json!({"arquivo_b64": "x!y@z#", "modo": "texto"}), // base64 inválido
        json!({"arquivo_b64": "bm9wZQ==", "modo": "texto"}), // bytes que não são docx ("nope")
        json!({"arquivo_b64": relatorio}), // falta campo "modo"
    ];

    let original = ComandoOriginal::novo("python3", &["adaptador.py"])
        .com_arquivo(pasta.join("adaptador.py"))
        .com_arquivo(pasta.join("docx_read.py"));
    
    let mut op = OpcoesGravacao::nova("hermes_docx_read");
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
