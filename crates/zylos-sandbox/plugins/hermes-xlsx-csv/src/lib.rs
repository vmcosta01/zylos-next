//! Porte da skill `xlsx_to_csv.py` do Hermes Agent: exporta uma aba de uma planilha `.xlsx`
//! para CSV com as mesmas regras do openpyxl (datas em ISO, fórmulas como texto ou o valor em
//! cache, números como o `repr` do Python) e do módulo `csv` do Python.
//!
//! Contrato (o mesmo do adaptador da gravação):
//! entrada `{"arquivo_b64", "aba"?, "delimitador"?, "so_valores"?}`,
//! saída `{"csv", "aba", "linhas"}`.

pub mod xlsx;
pub mod zip;

#[cfg(all(target_arch = "wasm32", feature = "plugin"))]
mod plugin {
    wit_bindgen::generate!({
        path: "../../wit/skill.wit",
        world: "skill",
    });

    struct XlsxCsv;

    impl Guest for XlsxCsv {
        fn chamar(entrada: String) -> Result<String, Erro> {
            let v: serde_json::Value = serde_json::from_str(&entrada).map_err(|e| Erro {
                tipo: "JSONDecodeError".into(),
                mensagem: e.to_string(),
            })?;
            crate::xlsx::converter(&v)
                .map(|r| r.to_string())
                .map_err(|(tipo, mensagem)| Erro { tipo, mensagem })
        }
    }

    export!(XlsxCsv);
}
