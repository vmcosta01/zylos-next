//! `word <entrada.docx> <saida.pdf> [fonte.ttf ...]`: converte fora do sandbox, para testar.
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let b64 = |c: &String| B64.encode(std::fs::read(c).unwrap());
    let fontes: Vec<_> = a[2..].iter().map(b64).collect();
    let pedido = serde_json::json!({ "fazer": "pdf", "arquivo_b64": b64(&a[0]), "fontes_b64": fontes,
        "marcas": std::env::var_os("MARCAS").is_some() });
    let r = zylos_plugin_craft_word::chamar(&pedido.to_string()).unwrap();
    let mut r: serde_json::Value = serde_json::from_str(&r).unwrap();
    let pdf = r.as_object_mut().unwrap().remove("pdf_b64").unwrap();
    std::fs::write(&a[1], B64.decode(pdf.as_str().unwrap()).unwrap()).unwrap();
    println!("{r}");
}
