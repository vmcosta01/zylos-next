//! Grava o comportamento de `pptx_read.py` (Hermes Agent) para o lote do assimilador.
//! Precisa de `python3` com `python-pptx==1.0.2`:
//!
//! ```text
//! cargo run -p zylos-assimilator --example gravar_hermes_pptx
//! ```
//! Grava em `tests/fixtures/hermes_pptx_read/gravacao/` (recording.json e heldout.json).

use std::path::PathBuf;

use serde_json::{json, Value};
use zylos_assimilator::{record, ComandoOriginal, OpcoesGravacao};

fn main() {
    let pasta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/hermes_pptx_read");

    let b64 = |nome: &str| -> String {
        let bytes = std::fs::read(pasta.join("documentos").join(nome)).expect("documento pptx");
        codificar(&bytes)
    };

    let apresentacao = b64("apresentacao.pptx");
    let vazia = b64("vazia.pptx");
    let grupos = b64("grupos.pptx");
    let bordas = b64("bordas.pptx");
    let imagens = b64("imagens.pptx");
    let graficos = b64("graficos.pptx");
    let imagem_ilegivel = b64("imagem-ilegivel.pptx");
    let grafico_3d = b64("grafico-3d.pptx");

    // Bytes arbitrários que não formam um .pptx válido (ZIP corrompido/inexistente)
    let nao_pptx = codificar(b"isso nao e um arquivo pptx valido de jeito nenhum");
    // Base64 inválido (caracteres fora do alfabeto e padding errado)
    let b64_invalido = "x!@#invalido";

    let entradas: Vec<Value> = vec![
        // Modos válidos no documento completo
        json!({"arquivo_b64": apresentacao, "modo": "padrao"}),
        json!({"arquivo_b64": apresentacao, "modo": "outline"}),
        json!({"arquivo_b64": apresentacao, "modo": "notas"}),
        // Modos válidos no documento vazio
        json!({"arquivo_b64": vazia, "modo": "padrao"}),
        json!({"arquivo_b64": vazia, "modo": "outline"}),
        json!({"arquivo_b64": vazia, "modo": "notas"}),
        // Modos válidos no documento com grupos
        json!({"arquivo_b64": grupos, "modo": "padrao"}),
        json!({"arquivo_b64": grupos, "modo": "outline"}),
        json!({"arquivo_b64": grupos, "modo": "notas"}),
        // Espaços, a:br, parágrafo vazio, grupos aninhados, célula mesclada, notas vazias
        json!({"arquivo_b64": bordas, "modo": "padrao"}),
        json!({"arquivo_b64": bordas, "modo": "notas"}),
        // Inventário de imagens e dados dos gráficos
        json!({"arquivo_b64": imagens, "modo": "outline"}),
        json!({"arquivo_b64": graficos, "modo": "outline"}),
        // O original falha no arquivo todo, mas só no outline
        json!({"arquivo_b64": imagem_ilegivel, "modo": "outline"}),
        json!({"arquivo_b64": imagem_ilegivel, "modo": "notas"}),
        json!({"arquivo_b64": grafico_3d, "modo": "outline"}),
        // Casos de erro
        json!({"arquivo_b64": apresentacao, "modo": "imagens"}), // Modo inválido/desconhecido
        json!({"arquivo_b64": b64_invalido, "modo": "padrao"}),  // Base64 inválido
        json!({"arquivo_b64": nao_pptx, "modo": "padrao"}),      // Bytes que não são .pptx
        json!({"arquivo_b64": apresentacao}),                    // Falta o campo "modo"
    ];

    let original = ComandoOriginal::novo("python3", &["adaptador.py"])
        .com_arquivo(pasta.join("adaptador.py"))
        .com_arquivo(pasta.join("pptx_read.py"));

    let mut op = OpcoesGravacao::nova("hermes_pptx_read");
    op.fuzz = 24;

    let rec = record(&original, &entradas, &op).expect("gravação falhou");
    let destino = pasta.join("gravacao");
    rec.salvar(&destino).expect("falha ao salvar gravação");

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
