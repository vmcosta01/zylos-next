//! `slides <pedido.json> <pasta>`: grava `a.pptx` e as imagens, fora do sandbox, para testar.
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use serde_json::Value;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let pedido = std::fs::read_to_string(&a[0]).unwrap();
    let r = zylos_plugin_craft_slides::chamar(&pedido).unwrap();
    let mut r: Value = serde_json::from_str(&r).unwrap();
    let r = r.as_object_mut().unwrap();
    let gravar = |nome: String, v: &Value| {
        let bytes = B64.decode(v.as_str().unwrap()).unwrap();
        std::fs::write(format!("{}/{nome}", a[1]), bytes).unwrap();
    };
    if let Some(p) = r.remove("pptx_b64") {
        gravar("a.pptx".into(), &p);
    }
    for (i, p) in r.remove("imagens").iter().flat_map(|v| v.as_array().unwrap()).enumerate() {
        gravar(format!("slide-{:02}.png", i + 1), p);
    }
    println!("{}", serde_json::to_string(&r).unwrap());
}
