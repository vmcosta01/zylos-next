//! `ler <pasta de saída> <arquivos…>`: grava o texto e a imagem de cada um, sem o sandbox.
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};

fn main() {
    let mut a = std::env::args().skip(1);
    let pasta = a.next().expect("pasta de saída");
    for f in a {
        let nome = f.rsplit('/').next().unwrap_or(&f);
        let bytes = std::fs::read(&f).expect("arquivo");
        let entrada = serde_json::json!({ "arquivo_b64": B64.encode(bytes) }).to_string();
        match zylos_plugin_craft_design::chamar(&entrada) {
            Ok(r) => {
                let r: serde_json::Value = serde_json::from_str(&r).expect("json");
                let texto = r["texto"].as_str().unwrap_or_default();
                std::fs::write(format!("{pasta}/{nome}.md"), texto).expect("texto");
                if let Some(i) = r["imagem_b64"].as_str() {
                    let i = B64.decode(i).expect("imagem");
                    std::fs::write(format!("{pasta}/{nome}.png"), i).expect("imagem");
                }
                println!("ok {nome}: {} letras {}", texto.len(), r["avisos"]);
            }
            Err(e) => println!("ERRO {nome}: {e:?}"),
        }
    }
}
