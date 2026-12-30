//! Porte da skill `pptx_read.py` do Hermes Agent: lê apresentações `.pptx` e devolve
//! metadados, textos, tabelas, imagens, gráficos e notas no mesmo formato JSON do adaptador Python.
//!
//! Contrato (o mesmo do adaptador da gravação):
//! entrada `{"arquivo_b64": "<base64 canônico>", "modo": "padrao"|"outline"|"notas"}`,
//! saída `{"modo", "resultado"}`; erros com o tipo e a mensagem do adaptador.

mod figuras;
pub mod pptx;
mod zip;

#[cfg(target_arch = "wasm32")]
mod plugin {
    wit_bindgen::generate!({
        path: "../../wit/skill.wit",
        world: "skill",
    });

    struct PptxRead;

    impl Guest for PptxRead {
        fn chamar(entrada: String) -> Result<String, Erro> {
            // Toda a validação do adaptador (inclusive a ordem) fica em `pptx::ler`.
            let v: serde_json::Value = serde_json::from_str(&entrada).map_err(|_| Erro {
                tipo: "EntradaInvalidaError".into(),
                mensagem: "entrada não é um JSON válido".into(),
            })?;
            crate::pptx::ler(&v)
                .map(|r| r.to_string())
                .map_err(|(tipo, mensagem)| Erro { tipo, mensagem })
        }
    }

    export!(PptxRead);
}
