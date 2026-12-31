//! Plugins promovidos ao núcleo: embutidos no programa, sem instalação.
//!
//! A promoção ao núcleo acrescenta uma entrada por plugin na lista abaixo, com o
//! `.wasm` e o manifesto versionados em `crates/zylos-sandbox/tests/plugins/`.

pub struct Promovido {
    pub wasm: &'static [u8],
    pub manifesto: &'static str,
}

pub const PROMOVIDOS: &[Promovido] = &[
    Promovido {
        wasm: include_bytes!("../../zylos-sandbox/tests/plugins/divisao-prova.wasm"),
        manifesto: include_str!("../../zylos-sandbox/tests/plugins/divisao-prova.json"),
    },
    // zylos:promovidos (a promoção ao núcleo acrescenta aqui)
];

/// Acrescenta a entrada de `slug` antes da linha da marca, no formato do rustfmt.
pub fn acrescentar(texto: &str, slug: &str) -> Result<String, String> {
    if slug.is_empty()
        || !slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err(format!("slug inválido: {slug:?}"));
    }
    if texto.contains(&format!("/{slug}.wasm\"")) {
        return Err(format!("plugin {slug} já está promovido"));
    }
    let marca = texto
        .find("    // zylos:promovidos")
        .ok_or("marca `// zylos:promovidos` não encontrada")?;
    let entrada = format!(
        "    Promovido {{\n        wasm: include_bytes!(\"../../zylos-sandbox/tests/plugins/{slug}.wasm\"),\n        manifesto: include_str!(\"../../zylos-sandbox/tests/plugins/{slug}.json\"),\n    }},\n"
    );
    Ok(format!("{}{entrada}{}", &texto[..marca], &texto[marca..]))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acrescenta_antes_da_marca_deste_arquivo() {
        let texto = include_str!("plugins_promovidos.rs");
        let saida = acrescentar(texto, "exemplo-novo").unwrap();
        let entrada = saida.find("exemplo-novo.wasm").unwrap();
        assert!(entrada < saida.find("// zylos:promovidos (").unwrap());
        assert!(acrescentar(&saida, "exemplo-novo").is_err(), "repetido");
        for ruim in ["", "Maiuscula", "com_underscore", "../fora"] {
            assert!(acrescentar(texto, ruim).is_err(), "{ruim}");
        }
        assert!(acrescentar("sem marca", "exemplo").is_err());
    }
}
