//! Planilhas .xls, .xlsb e .ods para .xlsx (F94.5).

use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use gridcraft_xlsx::Format;
use serde::Deserialize;

type Falha = (String, String);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entrada {
    arquivo_b64: String,
}

fn falha(tipo: &str, mensagem: impl ToString) -> Falha {
    (tipo.into(), mensagem.to_string())
}

pub fn chamar(entrada: &str) -> Result<String, Falha> {
    let e: Entrada = serde_json::from_str(entrada).map_err(|e| falha("ValueError", e))?;
    let arquivo = B64
        .decode(e.arquivo_b64)
        .map_err(|e| falha("ValueError", e))?;
    let lido = match gridcraft_xlsx::sniff(&arquivo) {
        Format::Xls => gridcraft_xlsx::read_xls(&arquivo),
        Format::Xlsb => gridcraft_xlsx::read_xlsb(&arquivo),
        Format::Ods => gridcraft_xlsx::read_ods(&arquivo),
        Format::Encrypted => return Err(falha("SenhaError", "a planilha tem senha")),
        _ => return Err(falha("DocInvalidoError", "não é uma planilha .xls, .xlsb ou .ods")),
    };
    let (planilha, _) = lido.map_err(|e| falha("DocInvalidoError", e))?;
    let xlsx = gridcraft_xlsx::write_xlsx(&planilha).map_err(|e| falha("XlsxError", e))?;
    let saida = serde_json::json!({
        "xlsx_b64": B64.encode(xlsx),
        "avisos": sem_resultado(&planilha),
    });
    Ok(saida.to_string())
}

/// Do .xls, a fórmula que preenche várias células de uma vez (Ctrl+Shift+Enter) só traz o
/// resultado da primeira: as outras o Excel calcula ao abrir, e quem só lê fica sem elas.
fn sem_resultado(planilha: &gridcraft_model::Workbook) -> Vec<String> {
    let mut avisos = Vec::new();
    for aba in &planilha.sheets {
        for (_, c) in aba.cells.iter() {
            let varias = c.formula.as_ref().and_then(|f| f.array);
            let Some(area) = varias.filter(|a| !a.is_single()) else {
                continue;
            };
            let vazia = |onde| aba.cells.get(onde).is_none_or(|c| c.value.is_empty());
            if area.iter().skip(1).take(1000).any(vazia) {
                avisos.push(format!(
                    "{}, {area}: só veio o resultado da primeira célula desta fórmula",
                    aba.name
                ));
            }
        }
    }
    avisos.truncate(20);
    avisos
}

#[cfg(target_arch = "wasm32")]
mod plugin {
    wit_bindgen::generate!({
        path: "../../wit/skill.wit",
        world: "skill",
    });

    struct Planilha;

    impl Guest for Planilha {
        fn chamar(entrada: String) -> Result<String, Erro> {
            crate::chamar(&entrada).map_err(|(tipo, mensagem)| Erro { tipo, mensagem })
        }
    }

    export!(Planilha);
}
