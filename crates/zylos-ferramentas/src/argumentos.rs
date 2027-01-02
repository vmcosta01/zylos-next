//! F80.4: traduz apelidos de outros agentes para os nomes em português.
//!
//! A tradução é feita antes da checagem de risco e da aprovação, e
//! `Registro::chamar` não traduz, para que ninguém confira um nome e
//! execute outro.

use jsonschema::error::{TypeKind, ValidationError, ValidationErrorKind};
use jsonschema::paths::PathChunk;
use jsonschema::primitive_type::PrimitiveType;
use serde_json::{Map, Value};

/// Nome nosso → apelidos aceitos.
pub const APELIDOS: &[(&str, &[&str])] = &[
    (
        "caminho",
        &[
            "path",
            "file_path",
            "filePath",
            "filepath",
            "filename",
            "directory",
            "dir",
            "folder",
        ],
    ),
    ("conteudo", &["content", "contents", "file_text"]),
    (
        "antigo",
        &["old_string", "old_str", "old_text", "oldString", "oldText"],
    ),
    (
        "novo",
        &["new_string", "new_str", "new_text", "newString", "newText"],
    ),
    ("todas", &["replace_all", "replaceAll"]),
    ("edicoes", &["edits"]),
    ("codigo", &["code", "command", "cmd"]),
    ("linguagem", &["language", "lang"]),
    (
        "tempo_limite_s",
        &["timeout_s", "timeout_sec", "timeout_seconds"],
    ),
    ("padrao", &["pattern"]),
    ("consulta", &["query"]),
    ("recursivo", &["recursive"]),
    ("inicio_linha", &["start_line", "offset"]),
    ("max_linhas", &["max_lines", "limit"]),
    ("mensagem", &["message"]),
    ("arquivos", &["files"]),
];

/// Campos de várias linhas: o modelo às vezes manda uma lista de linhas no lugar do texto.
const DE_LINHAS: &[&str] = &["texto", "texto2", "notas"];

/// Um campo com os nomes presentes no objeto, na ordem do esquema.
struct Campo {
    nome: &'static str,
    presentes: Vec<&'static str>,
}

/// Acha, para cada campo do esquema, os nomes presentes no objeto.
fn campos_presentes(properties: &Map<String, Value>, objeto: &Map<String, Value>) -> Vec<Campo> {
    APELIDOS
        .iter()
        .filter(|(nome, _)| properties.contains_key(*nome))
        .map(|(nome, apelidos)| {
            let mut presentes = Vec::new();
            if objeto.contains_key(*nome) {
                presentes.push(*nome);
            }
            for apelido in *apelidos {
                if !properties.contains_key(*apelido) && objeto.contains_key(*apelido) {
                    presentes.push(apelido);
                }
            }
            Campo { nome, presentes }
        })
        .collect()
}

/// Traduz um nível já com `properties` e o objeto correspondente.
fn traduzir_nivel(properties: &Map<String, Value>, objeto: &mut Map<String, Value>) {
    for campo in campos_presentes(properties, objeto) {
        if campo.presentes.iter().all(|n| *n == campo.nome) {
            continue;
        }
        let valores: Vec<&Value> = campo
            .presentes
            .iter()
            .filter_map(|nome| objeto.get(*nome))
            .collect();
        if valores.iter().all(|valor| *valor == valores[0]) {
            let valor = valores[0].clone();
            for nome in &campo.presentes {
                objeto.remove(*nome);
            }
            objeto.insert(campo.nome.to_string(), valor);
        }
    }
    for nome in DE_LINHAS {
        if properties.get(*nome).is_none_or(|p| p["type"] != "string") {
            continue;
        }
        let Some(valor) = objeto.get_mut(*nome) else {
            continue;
        };
        let linhas: Option<Vec<&str>> = valor
            .as_array()
            .and_then(|lista| lista.iter().map(Value::as_str).collect());
        if let Some(linhas) = linhas {
            *valor = linhas.join("\n").into();
        }
    }
    for (nome, subesquema) in properties {
        let Some(subobjeto) = objeto.get_mut(nome).and_then(Value::as_object_mut) else {
            continue;
        };
        if let Some(subproperties) = subesquema.get("properties").and_then(Value::as_object) {
            traduzir_nivel(subproperties, subobjeto);
        }
    }
    for (nome, subesquema) in properties {
        let Some(lista) = objeto.get_mut(nome).and_then(Value::as_array_mut) else {
            continue;
        };
        let Some(subproperties) = subesquema
            .get("items")
            .and_then(|itens| itens.get("properties"))
            .and_then(Value::as_object)
        else {
            continue;
        };
        for item in lista.iter_mut() {
            if let Some(item_objeto) = item.as_object_mut() {
                traduzir_nivel(subproperties, item_objeto);
            }
        }
    }
}

/// Traduz os apelidos do objeto conforme o esquema, e junta em texto a lista de linhas.
pub fn traduzir(esquema: &Value, argumentos: &mut Value) {
    let Some(properties) = esquema.get("properties").and_then(Value::as_object) else {
        return;
    };
    let Some(objeto) = argumentos.as_object_mut() else {
        return;
    };
    traduzir_nivel(properties, objeto);
}

/// Devolve a mensagem quando o mesmo campo veio com valores diferentes.
pub fn conflito(esquema: &Value, argumentos: &Value) -> Option<String> {
    let properties = esquema.get("properties").and_then(Value::as_object)?;
    let objeto = argumentos.as_object()?;
    conflito_nivel(properties, objeto)
}

/// Procura conflito em um nível já com `properties` e o objeto.
fn conflito_nivel(properties: &Map<String, Value>, objeto: &Map<String, Value>) -> Option<String> {
    for campo in campos_presentes(properties, objeto) {
        if campo.presentes.len() < 2 {
            continue;
        }
        let valores: Vec<&Value> = campo
            .presentes
            .iter()
            .filter_map(|nome| objeto.get(*nome))
            .collect();
        if valores.iter().any(|valor| *valor != valores[0]) {
            let primeiro = campo.presentes[0];
            let segundo = campo.presentes[1];
            return Some(format!(
                "o campo `{}` veio com valores diferentes em `{}` e `{}`; mande só `{}`",
                campo.nome, primeiro, segundo, campo.nome
            ));
        }
    }
    for (nome, subesquema) in properties {
        if let Some(subobjeto) = objeto.get(nome).and_then(Value::as_object) {
            if let Some(subproperties) = subesquema.get("properties").and_then(Value::as_object) {
                if let Some(mensagem) = conflito_nivel(subproperties, subobjeto) {
                    return Some(mensagem);
                }
            }
        }
        if let Some(lista) = objeto.get(nome).and_then(Value::as_array) {
            if let Some(subproperties) = subesquema
                .get("items")
                .and_then(|itens| itens.get("properties"))
                .and_then(Value::as_object)
            {
                for item in lista {
                    if let Some(item_objeto) = item.as_object() {
                        if let Some(mensagem) = conflito_nivel(subproperties, item_objeto) {
                            return Some(mensagem);
                        }
                    }
                }
            }
        }
    }
    None
}
/// Os erros do esquema em português, sem repetir os valores recebidos.
pub fn explicar<'a>(esquema: &Value, erros: impl Iterator<Item = ValidationError<'a>>) -> String {
    let mut frases: Vec<String> = Vec::new();
    for erro in erros.take(5) {
        let caminho = erro.instance_path.to_string();
        let mut frase = explicar_erro(&erro);
        if !caminho.is_empty() {
            frase = format!("{caminho}: {frase}");
        }
        let de_nome = matches!(
            erro.kind,
            ValidationErrorKind::AdditionalProperties { .. } | ValidationErrorKind::Required { .. }
        );
        if let Some(aceitos) = campos_aceitos(esquema, &erro).filter(|_| de_nome) {
            let lista = format!(" (campos aceitos: {aceitos})");
            // A mesma lista não se repete a cada campo errado.
            if !frases.iter().any(|f| f.ends_with(&lista)) {
                frase.push_str(&lista);
            }
        }
        frases.push(frase);
    }
    frases.join("; ")
}

fn explicar_erro(erro: &ValidationError) -> String {
    match &erro.kind {
        ValidationErrorKind::AdditionalProperties { unexpected } => {
            format!("campo desconhecido: `{}`", unexpected.join("`, `"))
        }
        ValidationErrorKind::Required { property } => {
            let nome = property.as_str().unwrap_or("");
            format!("falta o campo `{nome}`")
        }
        ValidationErrorKind::Type { kind } => {
            let esperado = match kind {
                TypeKind::Single(t) => nome_tipo(*t).to_string(),
                TypeKind::Multiple(ts) => (*ts)
                    .into_iter()
                    .map(nome_tipo)
                    .collect::<Vec<_>>()
                    .join(" ou "),
            };
            let veio = nome_tipo(PrimitiveType::from(erro.instance.as_ref()));
            format!("veio {veio}, esperado {esperado}")
        }
        ValidationErrorKind::Enum { options } => {
            let lista: Vec<String> = options
                .as_array()
                .into_iter()
                .flatten()
                .map(|o| o.as_str().map_or_else(|| o.to_string(), str::to_string))
                .collect();
            let veio: String = erro.instance.to_string().chars().take(60).collect();
            format!("{veio} não serve; deve ser um de: {}", lista.join(", "))
        }
        ValidationErrorKind::MinLength { limit } => {
            format!("é curto demais: mínimo de {limit} caracteres")
        }
        ValidationErrorKind::MaxLength { limit } => {
            format!("é longo demais: máximo de {limit} caracteres")
        }
        ValidationErrorKind::Minimum { limit } => {
            format!("é pequeno demais: mínimo de {limit}")
        }
        ValidationErrorKind::Maximum { limit } => {
            format!("é grande demais: máximo de {limit}")
        }
        ValidationErrorKind::MinItems { limit } => {
            format!("tem poucos itens: mínimo de {limit}")
        }
        ValidationErrorKind::MaxItems { limit } => {
            format!("tem muitos itens: máximo de {limit}")
        }
        ValidationErrorKind::Pattern { pattern } => {
            format!("não segue o padrão `{pattern}`")
        }
        // O texto da biblioteca traz o valor recebido, que pode ser enorme.
        _ => "valor inválido".to_string(),
    }
}

fn nome_tipo(tipo: PrimitiveType) -> &'static str {
    match tipo {
        PrimitiveType::Array => "uma lista",
        PrimitiveType::Boolean => "um valor verdadeiro ou falso",
        PrimitiveType::Integer => "número inteiro",
        PrimitiveType::Number => "número",
        PrimitiveType::Null => "nulo",
        PrimitiveType::Object => "um objeto",
        PrimitiveType::String => "texto",
    }
}

/// O campo que falta é obrigatório, mas o esquema diz quanto ele vale sem ele? Assim o modelo é
/// levado a escrever o campo, e quem já chamava sem ele continua sendo aceito (300: no llama.cpp,
/// o campo opcional fora da ordem do esquema não pode mais ser escrito).
pub fn falta_com_padrao(esquema: &Value, erro: &ValidationError) -> bool {
    let ValidationErrorKind::Required { property } = &erro.kind else {
        return false;
    };
    property
        .as_str()
        .and_then(|nome| {
            ponto_do_erro(esquema, erro)?
                .get("properties")?
                .get(nome)?
                .get("default")
        })
        .is_some()
}

/// A parte do esquema em que o erro aconteceu.
fn ponto_do_erro<'e>(esquema: &'e Value, erro: &ValidationError) -> Option<&'e Value> {
    let mut ponto = esquema;
    for parte in erro.instance_path.iter() {
        ponto = match parte {
            PathChunk::Property(nome) => ponto.get("properties")?.get(nome.as_ref())?,
            _ => ponto.get("items")?,
        };
    }
    Some(ponto)
}

/// Os campos aceitos no ponto do esquema em que o erro aconteceu.
fn campos_aceitos(esquema: &Value, erro: &ValidationError) -> Option<String> {
    let ponto = ponto_do_erro(esquema, erro)?;
    let obrigatorios = ponto.get("required").and_then(Value::as_array);
    let nomes: Vec<String> = ponto
        .get("properties")?
        .as_object()?
        .keys()
        .map(|nome| {
            let obrigatorio = obrigatorios.is_some_and(|o| o.iter().any(|v| v == nome));
            format!(
                "`{nome}`{}",
                if obrigatorio { " (obrigatório)" } else { "" }
            )
        })
        .collect();
    Some(if nomes.is_empty() {
        "nenhum".to_string()
    } else {
        nomes.join(", ")
    })
}

#[cfg(test)]
#[path = "argumentos_testes.rs"]
mod testes;
