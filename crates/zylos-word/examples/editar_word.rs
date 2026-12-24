//! `cargo run -p zylos-word --example editar_word -- contrato.docx pedidos.json "Nome do Advogado"`
//! grava `marcado.docx` e `limpo.docx` na pasta atual.

use zylos_word::edicao::{editar, Assinatura};

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [contrato, pedidos, autor] = args.as_slice() else {
        return Err("use: editar_word contrato.docx pedidos.json \"Nome\"".to_string());
    };
    let ler = |c: &str| std::fs::read(c).map_err(|e| format!("{c}: {e}"));
    let pedidos: Vec<_> =
        serde_json::from_slice(&ler(pedidos)?).map_err(|e| format!("pedidos: {e}"))?;
    let assinatura = Assinatura {
        autor: autor.clone(),
        data: "2026-12-20T12:00:00Z".to_string(),
    };
    let feito = editar(&ler(contrato)?, &pedidos, &assinatura, true)?;
    let gravar = |n: &str, b: &[u8]| std::fs::write(n, b).map_err(|e| format!("{n}: {e}"));
    gravar("marcado.docx", &feito.marcado)?;
    gravar("limpo.docx", &feito.limpo)?;
    println!("{:#?}", feito.renumeradas);
    Ok(())
}
