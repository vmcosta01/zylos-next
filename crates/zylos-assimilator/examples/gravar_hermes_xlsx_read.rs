//! Grava o comportamento de `xlsx_read.py` (Hermes Agent) para o lote 1 do assimilador.
//! Precisa de `python3` com `openpyxl` instalado:
//! ```text
//! cargo run -p zylos-assimilator --example gravar_hermes_xlsx_read
//! ```
//!
//! Grava em `tests/fixtures/hermes_xlsx_read/gravacao/` (recording.json e heldout.json).

use std::path::PathBuf;

use serde_json::{json, Value};
use zylos_assimilator::{record, ComandoOriginal, OpcoesGravacao};

fn main() {
    let pasta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/hermes_xlsx_read");

    let b64 = |nome: &str| -> String {
        let bytes = std::fs::read(pasta.join("documentos").join(nome)).expect("ler documento");
        codificar(&bytes)
    };

    let livro = b64("livro.xlsx");
    let vazio = b64("vazio.xlsx");
    let quadros = b64("quadros.xlsx");

    // Bytes aleatórios que não são um .xlsx válido
    let nao_xlsx = codificar(b"isto nao e um arquivo xlsx valido");

    let entradas: Vec<Value> = vec![
        // 1. Modo folhas no livro completo
        json!({"arquivo_b64": livro, "modo": "folhas"}),
        // 2. Modo json na aba específica
        json!({"arquivo_b64": livro, "modo": "json", "aba": "Dados"}),
        // 3. Modo csv na aba Resumo
        json!({"arquivo_b64": livro, "modo": "csv", "aba": "Resumo"}),
        // 4. Modo formulas (lê o arquivo duas vezes internamente)
        json!({"arquivo_b64": livro, "modo": "formulas"}),
        // 5. Modo notas
        json!({"arquivo_b64": livro, "modo": "notas"}),
        // 6. Modo nomes definidos
        json!({"arquivo_b64": livro, "modo": "nomes"}),
        // 7. Livro vazio no modo json
        json!({"arquivo_b64": vazio, "modo": "json"}),
        // 8. Erro: modo inválido
        json!({"arquivo_b64": livro, "modo": "inexistente"}),
        // 9. Erro: base64 inválido (caractere proibido)
        json!({"arquivo_b64": "x!!!", "modo": "folhas"}),
        // 10. Erro: bytes válidos em base64, mas não são .xlsx
        json!({"arquivo_b64": nao_xlsx, "modo": "folhas"}),
        // 11. Erro: falta o campo 'modo'
        json!({"arquivo_b64": livro}),
        // 12. Modo json com so_valores ativado
        json!({"arquivo_b64": livro, "modo": "json", "aba": "Dados", "so_valores": true}),
        // 13. Erro: aba que não existe
        json!({"arquivo_b64": livro, "modo": "json", "aba": "NaoExiste"}),
        // 14. Erro: tipo errado na opção so_valores
        json!({"arquivo_b64": livro, "modo": "json", "so_valores": "sim"}),
        // 15 e 16. Tabelas, gráficos e imagens: contados no inventário, sem atrapalhar as células
        json!({"arquivo_b64": quadros, "modo": "folhas"}),
        json!({"arquivo_b64": quadros, "modo": "json"}),
    ];

    // Precisamos passar o adaptador e o script original para o comando
    let original = ComandoOriginal::novo("python3", &["adaptador.py"])
        .com_arquivo(pasta.join("adaptador.py"))
        .com_arquivo(pasta.join("xlsx_read.py"));

    let mut op = OpcoesGravacao::nova("hermes_xlsx_read");
    op.fuzz = 24;

    let rec = record(&original, &entradas, &op).expect("falha na gravação");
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

/// Codifica bytes em base64 padrão (sem dependências externas além do core).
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
