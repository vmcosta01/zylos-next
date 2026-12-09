//! Plugin WASM para leitura de planilhas XLSX (porte de xlsx_read.py).
//! Reutiliza a lógica de parsing do hermes-xlsx-csv para garantir consistência.

pub mod ler;

#[cfg(target_arch = "wasm32")]
mod plugin {
    wit_bindgen::generate!({
        path: "../../wit/skill.wit",
        world: "skill",
    });

    struct XlsxRead;

    impl Guest for XlsxRead {
        fn chamar(entrada: String) -> Result<String, Erro> {
            // Parse inicial apenas para passar o Value para a função de negócio
            let v: serde_json::Value = serde_json::from_str(&entrada).map_err(|e| Erro {
                tipo: "EntradaInvalidaError".into(),
                mensagem: e.to_string(),
            })?;
            crate::ler::ler(&v)
                .map(|r| r.to_string())
                .map_err(|(tipo, mensagem)| Erro { tipo, mensagem })
        }
    }

    export!(XlsxRead);
}
