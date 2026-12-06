//! Porte da skill `docx_read.py` do Hermes Agent: extrai texto, estrutura ou estilos
//! de um arquivo .docx (OpenXML) seguindo a semântica exata do python-docx 1.2.0.
//! Contrato (o mesmo do adaptador da gravação):
//! entrada `{"arquivo_b64": str, "modo": "texto"|"estrutura"|"estilos"}`,
//! saída `{"modo", "resultado"}`; erros com o tipo e a mensagem do adaptador.

pub mod entrada;
pub mod modelo;
mod zip;

#[cfg(target_arch = "wasm32")]
mod plugin {
    wit_bindgen::generate!({
        path: "../../wit/skill.wit",
        world: "skill",
    });

    struct DocxRead;

    impl Guest for DocxRead {
        fn chamar(entrada: String) -> Result<String, Erro> {
            // Toda a validação do adaptador (inclusive a ordem) fica em `entrada::ler`.
            let v: serde_json::Value = serde_json::from_str(&entrada).map_err(|_| Erro {
                tipo: "EntradaInvalidaError".into(),
                mensagem: "entrada não é um JSON válido".into(),
            })?;
            crate::entrada::ler(&v)
                .map(|r| r.to_string())
                .map_err(|(tipo, mensagem)| Erro { tipo, mensagem })
        }
    }

    export!(DocxRead);
}
