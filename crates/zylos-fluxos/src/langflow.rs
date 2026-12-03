//! Importa fluxos simples do langflow (JSON exportado). Mapeia os componentes que têm
//! equivalente e avisa sobre os que não têm.

use serde_json::{json, Value};

use crate::{Aresta, Fluxo, No, Posicao, TipoNo};

fn valor_do_template<'a>(n: &'a Value, campo: &str) -> Option<&'a Value> {
    n.pointer(&format!("/data/node/template/{campo}/value"))
}

fn texto_do_template(n: &Value, campo: &str) -> Option<String> {
    valor_do_template(n, campo)
        .and_then(Value::as_str)
        .map(str::to_string)
        .filter(|s| !s.trim().is_empty())
}

/// `{variavel}` do langflow vira `{{entrada.variavel}}`.
fn variaveis(t: &str) -> String {
    let re = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = String::new();
    let mut resto = t;
    while let Some(i) = resto.find('{') {
        out.push_str(&resto[..i]);
        let depois = &resto[i + 1..];
        match depois.find('}') {
            Some(j) if j > 0 && depois[..j].chars().all(re) => {
                out.push_str(&format!("{{{{entrada.{}}}}}", &depois[..j]));
                resto = &depois[j + 1..];
            }
            _ => {
                out.push('{');
                resto = depois;
            }
        }
    }
    out.push_str(resto);
    out
}

fn id_limpo(bruto: &str, usados: &mut Vec<String>) -> String {
    let mut s: String = bruto
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    s = s.trim_matches('-').chars().take(48).collect();
    if s.is_empty() || s == "entrada" || s == "item" || s == "indice" {
        s = format!("no-{s}");
    }
    let mut final_ = s.clone();
    let mut n = 2;
    while usados.contains(&final_) {
        final_ = format!("{s}-{n}");
        n += 1;
    }
    usados.push(final_.clone());
    final_
}

/// (fluxo, avisos). Componentes sem equivalente saem do fluxo, e as ligações que
/// passavam por eles também.
pub fn importar(v: &Value, id: &str) -> Result<(Fluxo, Vec<String>), String> {
    let dados = v.get("data").unwrap_or(v);
    let nos = dados
        .get("nodes")
        .and_then(Value::as_array)
        .ok_or("não parece um fluxo do langflow (falta data.nodes)")?;
    let mut avisos = Vec::new();
    let mut usados = Vec::new();
    let mut mapa: Vec<(String, String)> = Vec::new();
    let mut saida = Vec::new();
    for n in nos {
        let lf_id = n["id"].as_str().unwrap_or_default().to_string();
        let tipo_lf = n
            .pointer("/data/type")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let posicao = Posicao {
            x: n.pointer("/position/x")
                .and_then(Value::as_f64)
                .unwrap_or(0.0),
            y: n.pointer("/position/y")
                .and_then(Value::as_f64)
                .unwrap_or(0.0),
        };
        let rotulo = n
            .pointer("/data/node/display_name")
            .and_then(Value::as_str)
            .unwrap_or(&tipo_lf)
            .to_string();
        let (tipo, config) = match tipo_lf.as_str() {
            "ChatInput" | "TextInput" => (
                TipoNo::Entrada,
                json!({"padrao": texto_do_template(n, "input_value").unwrap_or_default()}),
            ),
            "ChatOutput" | "TextOutput" => (TipoNo::Saida, json!({})),
            "Prompt" => (
                TipoNo::Juntar,
                json!({"modelo": variaveis(&texto_do_template(n, "template").unwrap_or_default())}),
            ),
            "URL" | "URLComponent" => {
                let url = valor_do_template(n, "urls")
                    .and_then(|u| u.as_array().and_then(|a| a.first()).or(Some(u)))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                (
                    TipoNo::Ferramenta,
                    json!({"ferramenta": "web.ler", "argumentos": {"url": url}}),
                )
            }
            t if t == "Agent" || t.ends_with("Model") || t.contains("LLM") => {
                avisos.push(format!(
                    "{rotulo}: virou um bloco agente; escolha o bot (o modelo e a chave ficam no bot do zylos)"
                ));
                let mut tarefa = texto_do_template(n, "input_value")
                    .map(|t| variaveis(&t))
                    .unwrap_or_default();
                if let Some(s) = texto_do_template(n, "system_message")
                    .or_else(|| texto_do_template(n, "system_prompt"))
                {
                    tarefa = format!("{s}\n\n{tarefa}");
                }
                (
                    TipoNo::Agente,
                    json!({"bot": "defina-um-bot", "tarefa": if tarefa.trim().is_empty() { "{{entrada}}".to_string() } else { tarefa }}),
                )
            }
            outro => {
                avisos.push(format!(
                    "{rotulo} ({outro}) não tem equivalente e ficou de fora"
                ));
                continue;
            }
        };
        let nid = id_limpo(&lf_id, &mut usados);
        mapa.push((lf_id, nid.clone()));
        saida.push(No {
            id: nid,
            tipo,
            rotulo,
            config,
            posicao,
        });
    }
    let achar = |x: &str| mapa.iter().find(|(a, _)| a == x).map(|(_, b)| b.clone());
    let mut arestas = Vec::new();
    for e in dados
        .get("edges")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let (Some(de), Some(para)) = (e["source"].as_str(), e["target"].as_str()) else {
            continue;
        };
        match (achar(de), achar(para)) {
            (Some(d), Some(p)) => {
                if !arestas.iter().any(|a: &Aresta| a.de == d && a.para == p) {
                    arestas.push(Aresta {
                        de: d,
                        para: p,
                        porta: None,
                    });
                }
            }
            _ => avisos.push(format!(
                "a ligação {de} → {para} passava por um componente que ficou de fora"
            )),
        }
    }
    let nome = v
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("Importado do langflow")
        .to_string();
    Ok((
        Fluxo {
            id: id.to_string(),
            nome,
            descricao: v
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            versao: 0,
            nos: saida,
            arestas,
            entradas_schema: None,
            saidas_schema: None,
            agenda: None,
            entradas_agenda: None,
            webhook: false,
            incidente: None,
            gatilho_evento: None,
        },
        avisos,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn importa_chat_prompt_modelo_e_avisa() {
        let lf = json!({
            "name": "Básico", "data": {
                "nodes": [
                    {"id": "ChatInput-1", "position": {"x": 10, "y": 20}, "data": {"type": "ChatInput", "node": {"display_name": "Chat Input", "template": {"input_value": {"value": "oi"}}}}},
                    {"id": "Prompt-2", "data": {"type": "Prompt", "node": {"template": {"template": {"value": "Responda a {pergunta} com cuidado. {"}}}}},
                    {"id": "OpenAIModel-3", "data": {"type": "OpenAIModel", "node": {"display_name": "OpenAI", "template": {"system_message": {"value": "Seja breve."}}}}},
                    {"id": "Memory-4", "data": {"type": "Memory", "node": {"display_name": "Memória"}}},
                    {"id": "ChatOutput-5", "data": {"type": "ChatOutput", "node": {}}}
                ],
                "edges": [
                    {"source": "ChatInput-1", "target": "Prompt-2"},
                    {"source": "Prompt-2", "target": "OpenAIModel-3"},
                    {"source": "Memory-4", "target": "OpenAIModel-3"},
                    {"source": "OpenAIModel-3", "target": "ChatOutput-5"}
                ]
            }
        });
        let (f, avisos) = importar(&lf, "basico").unwrap();
        assert_eq!(f.nome, "Básico");
        assert_eq!(f.nos.len(), 4);
        assert_eq!(f.nos[0].id, "chatinput-1");
        assert_eq!(f.nos[0].posicao.x, 10.0);
        assert_eq!(
            f.nos[1].config["modelo"],
            "Responda a {{entrada.pergunta}} com cuidado. {"
        );
        assert_eq!(f.nos[2].tipo, TipoNo::Agente);
        assert!(f.nos[2].config["tarefa"]
            .as_str()
            .unwrap()
            .starts_with("Seja breve."));
        assert_eq!(f.arestas.len(), 3);
        assert!(avisos.iter().any(|a| a.contains("Memória")));
        assert!(avisos.iter().any(|a| a.contains("ficou de fora")));
        assert!(avisos.iter().any(|a| a.contains("escolha o bot")));
        assert!(crate::validar(&f).is_empty(), "{:?}", crate::validar(&f));
        assert!(importar(&json!({"x": 1}), "y").is_err());
    }
}
