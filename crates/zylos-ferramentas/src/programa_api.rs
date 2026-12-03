//! API tipada do code mode (F30.5): as ferramentas viram declarações TypeScript (para o
//! JavaScript) ou stubs Python, geradas dos esquemas JSON, por namespace. O modelo vê só a
//! lista de namespaces na descrição de `programa.executar` e pede as assinaturas de um
//! namespace com `programa.api` quando precisa (revelação progressiva).

use std::collections::BTreeMap;

use serde_json::Value;

use crate::Perfil;

/// O namespace de uma ferramenta: o nome sem o último segmento (`mcp.github.create_issue` →
/// `mcp.github`).
pub fn namespace_de(nome: &str) -> &str {
    nome.rsplit_once('.').map(|(n, _)| n).unwrap_or("")
}

/// Namespaces com quantas ferramentas cada um tem, em ordem alfabética.
pub fn namespaces<'a>(perfis: impl IntoIterator<Item = &'a Perfil>) -> Vec<(String, usize)> {
    let mut m = BTreeMap::<String, usize>::new();
    for p in perfis {
        *m.entry(namespace_de(&p.nome).to_string()).or_default() += 1;
    }
    m.into_iter().collect()
}

fn primeira_frase(t: &str) -> String {
    let t = t.trim();
    let fim = t
        .char_indices()
        .find(|(i, c)| *c == '.' && (t[i + 1..].starts_with(' ') || t[i + 1..].starts_with('\n')))
        .map(|(i, _)| i + 1)
        .unwrap_or(t.len());
    let f: String = t[..fim].chars().take(240).collect();
    f.replace("*/", "* /").replace("\"\"\"", "'''")
}

fn tipos_do(esquema: &Value) -> Vec<String> {
    match &esquema["type"] {
        Value::String(t) => vec![t.clone()],
        Value::Array(v) => v
            .iter()
            .filter_map(|x| x.as_str().map(str::to_string))
            .collect(),
        _ => vec![],
    }
}

fn obrigatorios(esquema: &Value) -> Vec<&str> {
    esquema["required"]
        .as_array()
        .map(|v| v.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

/// Tipo TypeScript de um esquema JSON.
pub fn tipo_ts(esquema: &Value, nivel: usize) -> String {
    if nivel > 4 {
        return "any".into();
    }
    if let Some(e) = esquema["enum"].as_array().filter(|e| !e.is_empty()) {
        return e
            .iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join(" | ");
    }
    for k in ["anyOf", "oneOf"] {
        if let Some(v) = esquema[k].as_array().filter(|v| !v.is_empty()) {
            return v
                .iter()
                .map(|x| tipo_ts(x, nivel + 1))
                .collect::<Vec<_>>()
                .join(" | ");
        }
    }
    let tipos = tipos_do(esquema);
    if tipos.is_empty() {
        return if esquema["properties"].is_object() {
            objeto_ts(esquema, nivel)
        } else {
            "any".into()
        };
    }
    tipos
        .iter()
        .map(|t| match t.as_str() {
            "string" => "string".to_string(),
            "number" | "integer" => "number".into(),
            "boolean" => "boolean".into(),
            "null" => "null".into(),
            "array" => {
                let i = tipo_ts(&esquema["items"], nivel + 1);
                if i.contains(' ') {
                    format!("Array<{i}>")
                } else {
                    format!("{i}[]")
                }
            }
            "object" => objeto_ts(esquema, nivel),
            _ => "any".into(),
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

fn objeto_ts(esquema: &Value, nivel: usize) -> String {
    let Some(props) = esquema["properties"].as_object() else {
        return "Record<string, any>".into();
    };
    let req = obrigatorios(esquema);
    let campos: Vec<String> = props
        .iter()
        .map(|(k, v)| {
            let opcional = if req.contains(&k.as_str()) { "" } else { "?" };
            let nome = if k.chars().all(|c| c.is_alphanumeric() || c == '_') {
                k.clone()
            } else {
                format!("{k:?}")
            };
            format!("{nome}{opcional}: {}", tipo_ts(v, nivel + 1))
        })
        .collect();
    format!("{{ {} }}", campos.join("; "))
}

/// Anotação Python de um esquema JSON.
pub fn tipo_py(esquema: &Value, nivel: usize) -> String {
    if nivel > 4 {
        return "Any".into();
    }
    if let Some(e) = esquema["enum"].as_array().filter(|e| !e.is_empty()) {
        let v: Vec<String> = e
            .iter()
            .map(|x| match x {
                Value::String(s) => format!("{s:?}"),
                o => o.to_string(),
            })
            .collect();
        return format!("Literal[{}]", v.join(", "));
    }
    for k in ["anyOf", "oneOf"] {
        if let Some(v) = esquema[k].as_array().filter(|v| !v.is_empty()) {
            return v
                .iter()
                .map(|x| tipo_py(x, nivel + 1))
                .collect::<Vec<_>>()
                .join(" | ");
        }
    }
    let tipos = tipos_do(esquema);
    if tipos.is_empty() {
        return if esquema["properties"].is_object() {
            "dict".into()
        } else {
            "Any".into()
        };
    }
    tipos
        .iter()
        .map(|t| match t.as_str() {
            "string" => "str".to_string(),
            "number" => "float".into(),
            "integer" => "int".into(),
            "boolean" => "bool".into(),
            "null" => "None".into(),
            "array" => format!("list[{}]", tipo_py(&esquema["items"], nivel + 1)),
            "object" => "dict".into(),
            _ => "Any".into(),
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

/// Declarações das ferramentas cujo nome começa com `prefixo` (namespace ou nome completo;
/// vazio = todas), em `javascript` (TypeScript) ou `python` (stub).
pub fn declaracoes<'a>(
    perfis: impl IntoIterator<Item = &'a Perfil>,
    prefixo: &str,
    linguagem: &str,
) -> String {
    let prefixo = prefixo
        .trim()
        .trim_start_matches("zylos.")
        .trim_end_matches('.');
    let mut por_ns = BTreeMap::<String, Vec<&Perfil>>::new();
    for p in perfis {
        if prefixo.is_empty() || p.nome == prefixo || p.nome.starts_with(&format!("{prefixo}.")) {
            por_ns
                .entry(namespace_de(&p.nome).to_string())
                .or_default()
                .push(p);
        }
    }
    let python = linguagem == "python";
    let mut t = String::new();
    for (ns, ps) in por_ns {
        if python {
            t.push_str(&format!("# zylos.{ns}\n"));
        } else {
            t.push_str(&format!("declare namespace zylos.{ns} {{\n"));
        }
        for p in ps {
            let curto = p.nome.rsplit('.').next().unwrap_or(&p.nome);
            let doc = primeira_frase(&p.descricao);
            if python {
                let req = obrigatorios(&p.esquema);
                let mut args = Vec::new();
                if let Some(props) = p.esquema["properties"].as_object() {
                    for (k, v) in props.iter().filter(|(k, _)| req.contains(&k.as_str())) {
                        args.push(format!("{k}: {}", tipo_py(v, 1)));
                    }
                    for (k, v) in props.iter().filter(|(k, _)| !req.contains(&k.as_str())) {
                        args.push(format!("{k}: {} = ...", tipo_py(v, 1)));
                    }
                }
                let lista = if args.is_empty() {
                    String::new()
                } else {
                    format!("*, {}", args.join(", "))
                };
                t.push_str(&format!(
                    "def {curto}({lista}) -> Any:  # zylos.{}(...)\n    \"\"\"{doc}\"\"\"\n",
                    p.nome
                ));
            } else {
                t.push_str(&format!(
                    "  /** {doc} */\n  function {curto}(args: {}): Promise<any>;\n",
                    tipo_ts(&p.esquema, 1)
                ));
            }
        }
        if !python {
            t.push_str("}\n");
        }
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Efeito;
    use serde_json::json;

    fn perfis() -> Vec<Perfil> {
        vec![
            Perfil::novo(
                "web.buscar",
                "Busca na web. Devolve links.",
                json!({"type":"object","properties":{
                    "consulta":{"type":"string"},
                    "limite":{"type":"integer"},
                    "modo":{"enum":["rapido","fundo"]}
                },"required":["consulta"]}),
                Efeito::Rede,
            ),
            Perfil::novo(
                "mcp.github.create_issue",
                "Create an issue",
                json!({"type":"object","properties":{
                    "title":{"type":"string"},
                    "labels":{"type":"array","items":{"type":"string"}},
                    "meta":{"type":["object","null"],"properties":{"a":{"type":"number"}}}
                },"required":["title"]}),
                Efeito::EscritaExterna,
            ),
        ]
    }

    #[test]
    fn lista_namespaces() {
        let p = perfis();
        assert_eq!(
            namespaces(&p),
            vec![("mcp.github".to_string(), 1), ("web".to_string(), 1)]
        );
    }

    #[test]
    fn typescript() {
        let p = perfis();
        let t = declaracoes(&p, "web", "javascript");
        assert!(t.contains("declare namespace zylos.web {"), "{t}");
        assert!(t.contains("/** Busca na web. */"), "{t}");
        assert!(t.contains(
            "function buscar(args: { consulta: string; limite?: number; modo?: \"rapido\" | \"fundo\" }): Promise<any>;"
        ), "{t}");
        assert!(!t.contains("github"));
        let g = declaracoes(&p, "zylos.mcp", "javascript");
        assert!(
            g.contains("labels?: string[]; meta?: { a?: number } | null"),
            "{g}"
        );
    }

    #[test]
    fn python() {
        let p = perfis();
        let t = declaracoes(&p, "", "python");
        assert!(t.contains("# zylos.web"), "{t}");
        assert!(t.contains(
            "def buscar(*, consulta: str, limite: int = ..., modo: Literal[\"rapido\", \"fundo\"] = ...) -> Any:  # zylos.web.buscar(...)"
        ), "{t}");
        assert!(
            t.contains(
                "def create_issue(*, title: str, labels: list[str] = ..., meta: dict | None = ...)"
            ),
            "{t}"
        );
    }
}
