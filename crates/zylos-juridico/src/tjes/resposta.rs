//! Lê a resposta do tribunal e recusa a que não é a do pedido.

use chrono::NaiveDate;
use serde_json::Value;

use super::texto::sem_html;
use super::{Base, Decisao, Pagina, POR_PAGINA};
use crate::divisao::Janela;

/// Lê a resposta e confere que ela é mesmo da base, da página e do período pedidos: o tribunal
/// responde 200 com outra busca quando não entende a consulta.
pub fn ler_resposta(
    corpo: &str,
    base: Base,
    pagina: u32,
    janela: Option<Janela>,
) -> Result<Pagina, String> {
    let raiz: Value = serde_json::from_str(corpo)
        .map_err(|e| format!("a resposta do tribunal não é JSON: {e}"))?;
    let total = raiz["total"]
        .as_u64()
        .ok_or("a resposta do tribunal veio sem o total")?;
    let docs = raiz["docs"]
        .as_array()
        .ok_or("a resposta do tribunal veio sem a lista de decisões")?;
    conferir(&raiz, "core_used", &base.codigo().into())?;
    conferir(&raiz, "page", &pagina.into())?;
    conferir(&raiz, "per_page", &POR_PAGINA.into())?;
    if pagina == 1 && total > 0 && docs.is_empty() {
        return Err(format!(
            "o tribunal diz ter {total} decisões, mas não mandou nenhuma"
        ));
    }
    let decisoes = docs
        .iter()
        .map(|d| decisao(d, base))
        .collect::<Result<Vec<_>, _>>()?;
    let fora = |d: &Decisao| {
        janela.is_some_and(|j| d.data.is_none_or(|data| data < j.inicio || data > j.fim))
    };
    if decisoes.iter().any(fora) {
        return Err("o tribunal não aplicou o filtro de data".into());
    }
    Ok(Pagina { total, decisoes })
}

fn conferir(raiz: &Value, campo: &str, pedido: &Value) -> Result<(), String> {
    let veio = &raiz[campo];
    if veio == pedido {
        return Ok(());
    }
    Err(format!(
        "o tribunal respondeu outra busca: {campo} veio {veio} e o pedido era {pedido}"
    ))
}

fn decisao(doc: &Value, base: Base) -> Result<Decisao, String> {
    let id = campo(doc, &["id"]);
    if id.is_empty() {
        return Err("o tribunal mandou uma decisão sem identificação".into());
    }
    let data = campo(doc, &[base.campo_data()]);
    Ok(Decisao {
        base,
        id,
        numero: campo(doc, &[base.campo_numero()]),
        classe: campo(doc, &["classe_judicial", "classe_processo"]),
        orgao: campo(doc, &["orgao_julgador"]),
        relator: campo(doc, &["magistrado", "nome_desembargador", "nome_juiz"]),
        data: data
            .get(..10)
            .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok()),
        ementa: campo(doc, &["ementa", "cont_ementa", "ementa_html"]),
        inteiro_teor: campo(
            doc,
            &[
                "inteiro_teor",
                "acordao",
                "decisao",
                "conteudo_decisao_completa_html",
                "conteudo_decisao_html",
                "conteudo_dispositivo_decisao_html",
                "inteiro_teor_html",
                "acordao_html",
                "decisao_html",
            ],
        ),
        repetidas: Vec::new(),
    })
}

/// O primeiro dos campos com algum texto, já sem HTML.
fn campo(doc: &Value, nomes: &[&str]) -> String {
    nomes
        .iter()
        .map(|n| sem_html(&em_texto(&doc[*n])))
        .find(|t| !t.is_empty())
        .unwrap_or_default()
}

/// O mesmo campo vem como texto, número ou lista, conforme a base.
fn em_texto(valor: &Value) -> String {
    match valor {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Array(itens) => itens.iter().map(em_texto).collect::<Vec<_>>().join("\n"),
        _ => String::new(),
    }
}
