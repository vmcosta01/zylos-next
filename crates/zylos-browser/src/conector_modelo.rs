//! F56.1: o pedido gravado de um conector de site, com os parâmetros, e o preenchimento.
//! Só depende de serde e serde_json: o mod `conector-site` (F41, wasm) usa este mesmo
//! arquivo por `#[path]`, para o pedido sair igual pelo zylos e pelo mod.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoParametro {
    Texto,
    Numero,
    Booleano,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parametro {
    pub nome: String,
    pub tipo: TipoParametro,
    pub exemplo: String,
}

pub fn percent_encode(s: &str) -> String {
    let mut resultado = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                resultado.push(b as char)
            }
            _ => {
                resultado.push('%');
                resultado.push_str(&format!("{:02X}", b));
            }
        }
    }
    resultado
}

/// (método, url, cabeçalhos, corpo) prontos para enviar.
pub type PedidoPreenchido = (String, String, Vec<(String, String)>, Option<String>);

/// O pedido gravado, com `{{nome}}` no lugar de cada parâmetro.
pub struct ModeloPedido<'a> {
    pub metodo: &'a str,
    pub url_modelo: &'a str,
    pub cabecalhos: &'a [(String, String)],
    pub corpo_modelo: Option<&'a str>,
    pub parametros: &'a [Parametro],
}

/// Põe os argumentos no modelo, conferindo os tipos.
pub fn preencher_modelo(
    c: &ModeloPedido,
    args: &serde_json::Map<String, serde_json::Value>,
) -> Result<PedidoPreenchido, String> {
    for p in c.parametros {
        if !args.contains_key(&p.nome) {
            return Err(format!("parâmetro obrigatório ausente: {}", p.nome));
        }
        let val = &args[&p.nome];
        match p.tipo {
            TipoParametro::Texto => {
                if !val.is_string() {
                    return Err(format!("parâmetro {} deveria ser texto", p.nome));
                }
            }
            TipoParametro::Numero => {
                if !val.is_number() {
                    return Err(format!("parâmetro {} deveria ser número", p.nome));
                }
            }
            TipoParametro::Booleano => {
                if !val.is_boolean() {
                    return Err(format!("parâmetro {} deveria ser booleano", p.nome));
                }
            }
        }
    }

    let mut url_resultado = c.url_modelo.to_string();
    let mut corpo_resultado = c.corpo_modelo.map(str::to_string);

    for p in c.parametros {
        let marcador = format!("{{{{{}}}}}", p.nome);
        let val = &args[&p.nome];

        // URL: sempre percent-encoded
        let texto = match val {
            serde_json::Value::String(s) => s.clone(),
            serde_json::Value::Number(n) => n.to_string(),
            serde_json::Value::Bool(b) => b.to_string(),
            _ => val.to_string(),
        };
        let codificado = percent_encode(&texto);
        url_resultado = url_resultado.replace(&marcador, &codificado);

        // Corpo
        if let Some(ref corpo) = corpo_resultado {
            let ct = c
                .cabecalhos
                .iter()
                .find(|(k, _)| k.to_lowercase() == "content-type")
                .map(|(_, v)| v.to_lowercase())
                .unwrap_or_default();

            if ct.contains("json")
                || corpo.trim_start().starts_with('{')
                || corpo.trim_start().starts_with('[')
            {
                // JSON: número/booleano sem aspas se marcador ocupa posição de valor inteiro
                match val {
                    serde_json::Value::Number(_) | serde_json::Value::Bool(_) => {
                        let com_aspas = format!("\"{}\"", marcador);
                        if corpo.contains(&com_aspas) {
                            corpo_resultado = Some(corpo.replace(&com_aspas, &texto));
                        } else {
                            corpo_resultado = Some(corpo.replace(&marcador, &texto));
                        }
                    }
                    serde_json::Value::String(s) => {
                        let escapado =
                            serde_json::to_string(s).unwrap_or_else(|_| format!("\"{}\"", s));
                        // se o marcador está dentro de uma string JSON, substitui só o conteúdo
                        let marcador_dentro = marcador.clone();
                        if corpo.contains(&marcador_dentro) {
                            // remove as aspas do escapado para inserir dentro da string existente
                            let conteudo_escapado = &escapado[1..escapado.len() - 1];
                            corpo_resultado =
                                Some(corpo.replace(&marcador_dentro, conteudo_escapado));
                        }
                    }
                    _ => {
                        corpo_resultado = Some(corpo.replace(&marcador, &texto));
                    }
                }
            } else if ct.contains("form-urlencoded") {
                corpo_resultado = Some(corpo.replace(&marcador, &percent_encode(&texto)));
            } else {
                corpo_resultado = Some(corpo.replace(&marcador, &texto));
            }
        }
    }

    let corpo_json = corpo_resultado
        .as_deref()
        .is_some_and(|t| t.trim_start().starts_with(['{', '[']));
    if corpo_json {
        let texto = corpo_resultado.as_deref().unwrap_or_default();
        if serde_json::from_str::<serde_json::Value>(texto).is_err() {
            return Err("os argumentos quebraram o JSON do corpo".to_string());
        }
    }

    Ok((
        c.metodo.to_string(),
        url_resultado,
        c.cabecalhos.to_vec(),
        corpo_resultado,
    ))
}
