//! Importa fluxos do langflow (JSON exportado, testado com os projetos de exemplo do langflow
//! 1.13). Cada componente com equivalente vira um bloco; os que não têm saem do fluxo, com
//! aviso.
//!
//! - `ChatInput`/`TextInput`/`File` viram `entrada`; `ChatOutput`/`TextOutput`, `saida`.
//! - `Prompt` e os parsers viram `juntar`, com as variáveis `{x}` trocadas pela saída do bloco
//!   ligado ao campo `x` (ou por `{{entrada.x}}` quando nada está ligado).
//! - `Agent`, os modelos e o `StructuredOutput` viram `agente`. Cada um pede um bot
//!   ([`BotImportado`]): a alma é o prompt de sistema do componente e as ferramentas são as
//!   ligadas na porta `tools` (busca → `web.buscar`, URL → `web.ler`, calculadora →
//!   `matematica.calcular`, data → `relogio.agora`). O gateway cria esses bots com o modelo
//!   padrão da instalação, e o fluxo roda sem ajuste.
//! - Busca, URL, calculadora e `Knowledge` fora da porta `tools` viram blocos `ferramenta`.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{Aresta, Fluxo, No, Posicao, TipoNo};

/// Um bot que o fluxo importado usa (um por bloco agente).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BotImportado {
    pub nome: String,
    pub nome_exibicao: String,
    pub alma: String,
    pub permitidas: Vec<String>,
}

/// O resultado da importação.
#[derive(Debug, Clone, PartialEq)]
pub struct Importacao {
    pub fluxo: Fluxo,
    pub avisos: Vec<String>,
    pub bots: Vec<BotImportado>,
}

fn valor_do_template<'a>(n: &'a Value, campo: &str) -> Option<&'a Value> {
    n.pointer(&format!("/data/node/template/{campo}/value"))
}

fn texto_do_template(n: &Value, campo: &str) -> Option<String> {
    valor_do_template(n, campo)
        .and_then(Value::as_str)
        .map(str::to_string)
        .filter(|s| !s.trim().is_empty())
}

fn ligado(n: &Value, campo: &str) -> bool {
    matches!(valor_do_template(n, campo), Some(Value::Bool(true)))
        || texto_do_template(n, campo).is_some_and(|s| s.eq_ignore_ascii_case("true"))
}

/// As variáveis `{x}` (ou `{{x}}`) de um modelo de texto do langflow.
fn variaveis_de(t: &str, duplas: bool) -> Vec<String> {
    let mut v = Vec::new();
    let (abre, fecha) = if duplas { ("{{", "}}") } else { ("{", "}") };
    let mut resto = t;
    while let Some(i) = resto.find(abre) {
        let depois = &resto[i + abre.len()..];
        match depois.find(fecha) {
            Some(j) if j > 0 && depois[..j].chars().all(|c| c.is_alphanumeric() || c == '_') => {
                if !v.iter().any(|x: &String| x == &depois[..j]) {
                    v.push(depois[..j].to_string());
                }
                resto = &depois[j + fecha.len()..];
            }
            _ => resto = depois,
        }
    }
    v
}

/// Troca cada `{x}` do modelo por `subst(x)`.
fn trocar_variaveis(t: &str, duplas: bool, subst: &dyn Fn(&str) -> String) -> String {
    let (abre, fecha) = if duplas { ("{{", "}}") } else { ("{", "}") };
    let mut out = String::new();
    let mut resto = t;
    while let Some(i) = resto.find(abre) {
        out.push_str(&resto[..i]);
        let depois = &resto[i + abre.len()..];
        match depois.find(fecha) {
            Some(j) if j > 0 && depois[..j].chars().all(|c| c.is_alphanumeric() || c == '_') => {
                out.push_str(&subst(&depois[..j]));
                resto = &depois[j + fecha.len()..];
            }
            _ => {
                out.push_str(abre);
                resto = depois;
            }
        }
    }
    out.push_str(resto);
    out
}

/// `{variavel}` do langflow vira `{{entrada.variavel}}` (sem saber o que está ligado).
pub fn variaveis(t: &str) -> String {
    trocar_variaveis(t, false, &|x| format!("{{{{entrada.{x}}}}}"))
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

/// Nome de bot válido (minúsculas, dígitos e `-`, até 64) e único.
fn nome_de_bot(fluxo: &str, no: &str, usados: &mut BTreeSet<String>) -> String {
    let limpo = |s: &str| -> String {
        s.to_ascii_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect()
    };
    let mut base: String = format!("lf-{}-{}", limpo(fluxo), limpo(no))
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    base.truncate(60);
    let base = base.trim_end_matches('-').to_string();
    let mut nome = base.clone();
    let mut n = 2;
    while !usados.insert(nome.clone()) {
        nome = format!("{base}-{n}");
        n += 1;
    }
    nome
}

#[derive(Debug, Clone, PartialEq)]
enum Tipo {
    Entrada,
    Saida,
    Prompt,
    Parser,
    /// Agente com ferramentas (`Agent`), modelo puro ou saída estruturada.
    Agente {
        estruturado: bool,
    },
    Ferramenta(&'static str),
    Fora,
}

fn classificar(tipo: &str) -> Tipo {
    match tipo {
        "ChatInput" | "TextInput" | "File" | "Webhook" => Tipo::Entrada,
        "ChatOutput" | "TextOutput" => Tipo::Saida,
        "Prompt" | "Prompt Template" | "PromptTemplate" => Tipo::Prompt,
        "parser"
        | "ParserComponent"
        | "ParseData"
        | "ParseDataFrame"
        | "TypeConverterComponent" => Tipo::Parser,
        "Agent" | "LanguageModelComponent" => Tipo::Agente { estruturado: false },
        "StructuredOutput" | "StructuredOutputComponent" => Tipo::Agente { estruturado: true },
        "UnifiedWebSearch"
        | "SearchAPI"
        | "SerpAPI"
        | "TavilySearchComponent"
        | "DuckDuckGoSearch"
        | "DuckDuckGoSearchComponent"
        | "WebSearchComponent"
        | "GoogleSearchAPI"
        | "ArXivComponent"
        | "WikipediaComponent" => Tipo::Ferramenta("web.buscar"),
        "URL" | "URLComponent" => Tipo::Ferramenta("web.ler"),
        "CalculatorComponent" | "CalculatorToolComponent" => {
            Tipo::Ferramenta("matematica.calcular")
        }
        "CurrentDate" | "CurrentDateComponent" => Tipo::Ferramenta("relogio.agora"),
        "Knowledge" | "KnowledgeRetrieval" => Tipo::Ferramenta("documentos.buscar"),
        t if t.ends_with("Model") || t.contains("LLM") => Tipo::Agente { estruturado: false },
        _ => Tipo::Fora,
    }
}

struct Ligacao {
    de: String,
    para: String,
    campo: String,
}

/// Importa e devolve só o fluxo e os avisos (os bots ficam com o nome que teriam).
pub fn importar(v: &Value, id: &str) -> Result<(Fluxo, Vec<String>), String> {
    importar_completo(v, id).map(|i| (i.fluxo, i.avisos))
}

/// Importa o fluxo, os avisos e os bots que os blocos agente usam.
pub fn importar_completo(v: &Value, id: &str) -> Result<Importacao, String> {
    let dados = v.get("data").unwrap_or(v);
    let nos_lf: Vec<&Value> = dados
        .get("nodes")
        .and_then(Value::as_array)
        .ok_or("não parece um fluxo do langflow (falta data.nodes)")?
        .iter()
        .filter(|n| n["type"] != "noteNode")
        .collect();
    let mut avisos = Vec::new();
    // Classificação e ids novos.
    let mut usados = Vec::new();
    let mut info: BTreeMap<String, (Tipo, String, &Value)> = BTreeMap::new();
    let mut ordem = Vec::new();
    for n in &nos_lf {
        let lf_id = n["id"].as_str().unwrap_or_default().to_string();
        let tipo_lf = n
            .pointer("/data/type")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let t = classificar(tipo_lf);
        let nid = id_limpo(&lf_id, &mut usados);
        ordem.push(lf_id.clone());
        info.insert(lf_id, (t, nid, *n));
    }
    let rotulo = |n: &Value| -> String {
        n.pointer("/data/node/display_name")
            .and_then(Value::as_str)
            .or_else(|| n.pointer("/data/type").and_then(Value::as_str))
            .unwrap_or("componente")
            .to_string()
    };
    let ligacoes: Vec<Ligacao> = dados
        .get("edges")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|e| {
            Some(Ligacao {
                de: e["source"].as_str()?.to_string(),
                para: e["target"].as_str()?.to_string(),
                campo: e
                    .pointer("/data/targetHandle/fieldName")
                    .and_then(Value::as_str)
                    .unwrap_or("input_value")
                    .to_string(),
            })
        })
        .collect();
    // Ferramentas ligadas na porta `tools` de um agente.
    let mut ferramentas_do: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut so_ferramenta: BTreeSet<String> = BTreeSet::new();
    for l in ligacoes.iter().filter(|l| l.campo == "tools") {
        let (Some((td, _, nd)), Some((tp, _, _))) = (info.get(&l.de), info.get(&l.para)) else {
            continue;
        };
        if !matches!(tp, Tipo::Agente { .. }) {
            continue;
        }
        match td {
            Tipo::Ferramenta(f) => {
                let lista = ferramentas_do.entry(l.para.clone()).or_default();
                if !lista.iter().any(|x| x == f) {
                    lista.push(f.to_string());
                }
            }
            _ => avisos.push(format!(
                "{}: ferramenta sem equivalente no zylos; o agente fica sem ela",
                rotulo(nd)
            )),
        }
        so_ferramenta.insert(l.de.clone());
    }
    // Componente usado só como ferramenta não vira bloco.
    for l in ligacoes.iter().filter(|l| l.campo != "tools") {
        so_ferramenta.remove(&l.de);
    }
    let fica = |lf: &str| -> bool {
        info.get(lf)
            .is_some_and(|(t, _, _)| *t != Tipo::Fora && !so_ferramenta.contains(lf))
    };
    // A saída de cada bloco, como referência `{{...}}`.
    let referencia = |lf: &str| -> Option<String> {
        let (t, nid, _) = info.get(lf)?;
        if !fica(lf) {
            return None;
        }
        Some(match t {
            Tipo::Entrada => format!("{{{{{nid}}}}}"),
            Tipo::Prompt | Tipo::Parser => format!("{{{{{nid}.texto}}}}"),
            Tipo::Agente { .. } => format!("{{{{{nid}.resposta}}}}"),
            Tipo::Ferramenta(_) => format!("{{{{{nid}.texto}}}}"),
            Tipo::Saida | Tipo::Fora => return None,
        })
    };
    let entra = |lf: &str, campo: &str| -> Option<String> {
        ligacoes
            .iter()
            .filter(|l| l.para == lf && l.campo == campo)
            .find_map(|l| referencia(&l.de))
    };
    // Qualquer entrada de dados ligada (para blocos com um campo só).
    let alguma = |lf: &str| -> Option<String> {
        ligacoes
            .iter()
            .filter(|l| l.para == lf && l.campo != "tools")
            .find_map(|l| referencia(&l.de))
    };
    let mut usados_bots = BTreeSet::new();
    let mut bots = Vec::new();
    let mut nos = Vec::new();
    for lf in &ordem {
        let (t, nid, n) = &info[lf];
        let r = rotulo(n);
        if *t == Tipo::Fora {
            let tipo_lf = n
                .pointer("/data/type")
                .and_then(Value::as_str)
                .unwrap_or("?");
            avisos.push(format!(
                "{r} ({tipo_lf}) não tem equivalente e ficou de fora"
            ));
            continue;
        }
        if so_ferramenta.contains(lf) {
            continue;
        }
        let posicao = Posicao {
            x: n.pointer("/position/x")
                .and_then(Value::as_f64)
                .unwrap_or(0.0),
            y: n.pointer("/position/y")
                .and_then(Value::as_f64)
                .unwrap_or(0.0),
        };
        let (tipo, config) = match t {
            Tipo::Entrada => {
                if n.pointer("/data/type").and_then(Value::as_str) == Some("File") {
                    avisos.push(format!(
                        "{r}: o arquivo do langflow não vem junto; mande o texto dele na entrada"
                    ));
                }
                (
                    TipoNo::Entrada,
                    json!({"padrao": texto_do_template(n, "input_value").unwrap_or_default()}),
                )
            }
            Tipo::Saida => (
                TipoNo::Saida,
                match alguma(lf) {
                    Some(x) => json!({"valor": x}),
                    None => json!({}),
                },
            ),
            Tipo::Prompt => {
                let modelo = texto_do_template(n, "template").unwrap_or_default();
                let duplas = ligado(n, "use_double_brackets");
                let texto = trocar_variaveis(&modelo, duplas, &|x| {
                    entra(lf, x).unwrap_or_else(|| format!("{{{{entrada.{x}}}}}"))
                });
                (TipoNo::Juntar, json!({"modelo": texto}))
            }
            Tipo::Parser => {
                let base = alguma(lf).unwrap_or_else(|| "{{entrada}}".into());
                (TipoNo::Juntar, json!({"modelo": base}))
            }
            Tipo::Ferramenta(f) => {
                let valor = alguma(lf);
                let args = match *f {
                    "web.ler" => {
                        let url = valor_do_template(n, "urls")
                            .and_then(|u| u.as_array().and_then(|a| a.first()).or(Some(u)))
                            .and_then(Value::as_str)
                            .map(str::to_string)
                            .filter(|s| !s.is_empty())
                            .or(valor)
                            .unwrap_or_default();
                        json!({"url": url})
                    }
                    "documentos.buscar" => {
                        let mut a =
                            json!({"consulta": valor.unwrap_or_else(|| "{{entrada}}".into())});
                        if let Some(c) = texto_do_template(n, "knowledge_base") {
                            a["colecao"] = json!(c);
                        }
                        a
                    }
                    "matematica.calcular" => {
                        json!({"expressao": valor.unwrap_or_else(|| "{{entrada}}".into())})
                    }
                    "relogio.agora" => json!({}),
                    _ => {
                        let q = valor
                            .or_else(|| texto_do_template(n, "input_value"))
                            .or_else(|| texto_do_template(n, "search_query"))
                            .or_else(|| texto_do_template(n, "query"))
                            .unwrap_or_else(|| "{{entrada}}".into());
                        json!({"consulta": q})
                    }
                };
                (
                    TipoNo::Ferramenta,
                    json!({"ferramenta": f, "argumentos": args}),
                )
            }
            Tipo::Agente { estruturado } => {
                // O que o agente recebe: a entrada ligada, senão o texto do campo.
                let mut tarefa = entra(lf, "input_value")
                    .or_else(|| texto_do_template(n, "input_value").map(|t| variaveis(&t)))
                    .unwrap_or_else(|| "{{entrada}}".into());
                // Prompt de sistema: o texto do campo, ou o bloco ligado nele.
                let mut alma = texto_do_template(n, "system_prompt")
                    .or_else(|| texto_do_template(n, "system_message"))
                    .unwrap_or_default();
                let sistema_ligado =
                    entra(lf, "system_message").or_else(|| entra(lf, "system_prompt"));
                if let Some(s) = sistema_ligado {
                    // Um prompt sem variáveis é texto fixo: vai para a alma; senão, na tarefa.
                    let fixo = ligacoes
                        .iter()
                        .find(|l| {
                            l.para == *lf
                                && (l.campo == "system_message" || l.campo == "system_prompt")
                        })
                        .and_then(|l| info.get(&l.de))
                        .filter(|(t, _, _)| *t == Tipo::Prompt)
                        .and_then(|(_, _, p)| texto_do_template(p, "template"))
                        .filter(|m| variaveis_de(m, false).is_empty());
                    match fixo {
                        Some(m) => alma = m,
                        None => tarefa = format!("{s}\n\n{tarefa}"),
                    }
                }
                if *estruturado {
                    let campos: Vec<String> = valor_do_template(n, "output_schema")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(|c| c["name"].as_str().map(str::to_string))
                        .collect();
                    alma.push_str(&format!(
                        "\n\nResponda só com um objeto JSON{}.",
                        if campos.is_empty() {
                            String::new()
                        } else {
                            format!(" com os campos: {}", campos.join(", "))
                        }
                    ));
                }
                let mut permitidas = ferramentas_do.get(lf).cloned().unwrap_or_default();
                for (campo, f) in [
                    ("add_calculator_tool", "matematica.calcular"),
                    ("add_current_date_tool", "relogio.agora"),
                ] {
                    if ligado(n, campo) && !permitidas.iter().any(|x| x == f) {
                        permitidas.push(f.to_string());
                    }
                }
                let nome = nome_de_bot(id, nid, &mut usados_bots);
                bots.push(BotImportado {
                    nome: nome.clone(),
                    nome_exibicao: r.clone(),
                    alma: if alma.trim().is_empty() {
                        "Você é um assistente prestativo.".into()
                    } else {
                        alma.trim().to_string()
                    },
                    permitidas,
                });
                (TipoNo::Agente, json!({"bot": nome, "tarefa": tarefa}))
            }
            Tipo::Fora => unreachable!(),
        };
        nos.push(No {
            id: nid.clone(),
            tipo,
            rotulo: r,
            config,
            posicao,
        });
    }
    // As ligações de dados entre blocos que ficaram.
    let mut arestas: Vec<Aresta> = Vec::new();
    for l in ligacoes.iter().filter(|l| l.campo != "tools") {
        match (fica(&l.de), fica(&l.para)) {
            (true, true) => {
                let (d, p) = (info[&l.de].1.clone(), info[&l.para].1.clone());
                if !arestas.iter().any(|a| a.de == d && a.para == p) {
                    arestas.push(Aresta {
                        de: d,
                        para: p,
                        porta: None,
                    });
                }
            }
            _ => {
                let nome = |x: &str| {
                    info.get(x)
                        .map(|(_, _, n)| rotulo(n))
                        .unwrap_or_else(|| x.to_string())
                };
                avisos.push(format!(
                    "a ligação {} → {} passava por um componente que ficou de fora",
                    nome(&l.de),
                    nome(&l.para)
                ));
            }
        }
    }
    let nome = v
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("Importado do langflow")
        .to_string();
    Ok(Importacao {
        fluxo: Fluxo {
            id: id.to_string(),
            nome,
            descricao: v
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            versao: 0,
            nos,
            arestas,
            entradas_schema: None,
            saidas_schema: None,
            agenda: None,
            entradas_agenda: None,
            webhook: false,
            incidente: None,
            gatilho_evento: None,
            base: None,
            encaixes: Default::default(),
            pasta: None,
        },
        avisos,
        bots,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aresta(de: &str, para: &str, campo: &str) -> Value {
        json!({"source": de, "target": para, "data": {"targetHandle": {"fieldName": campo}}})
    }

    #[test]
    fn importa_chat_prompt_modelo_e_avisa() {
        let lf = json!({
            "name": "Básico", "data": {
                "nodes": [
                    {"id": "ChatInput-1", "position": {"x": 10, "y": 20}, "data": {"type": "ChatInput", "node": {"display_name": "Chat Input", "template": {"input_value": {"value": "oi"}}}}},
                    {"id": "Prompt-2", "data": {"type": "Prompt", "node": {"template": {"template": {"value": "Responda a {pergunta} com cuidado sobre {tema}. {"}}}}},
                    {"id": "OpenAIModel-3", "data": {"type": "OpenAIModel", "node": {"display_name": "OpenAI", "template": {"system_message": {"value": "Seja breve."}}}}},
                    {"id": "Memory-4", "data": {"type": "Memory", "node": {"display_name": "Memória"}}},
                    {"id": "ChatOutput-5", "data": {"type": "ChatOutput", "node": {}}},
                    {"id": "nota", "type": "noteNode", "data": {}}
                ],
                "edges": [
                    aresta("ChatInput-1", "Prompt-2", "pergunta"),
                    aresta("Prompt-2", "OpenAIModel-3", "input_value"),
                    aresta("Memory-4", "OpenAIModel-3", "memory"),
                    aresta("OpenAIModel-3", "ChatOutput-5", "input_value")
                ]
            }
        });
        let i = importar_completo(&lf, "basico").unwrap();
        let f = &i.fluxo;
        assert_eq!(f.nome, "Básico");
        assert_eq!(f.nos.len(), 4);
        assert_eq!(f.nos[0].id, "chatinput-1");
        assert_eq!(f.nos[0].posicao.x, 10.0);
        // A variável ligada vira a saída do bloco; a solta, a entrada do fluxo.
        assert_eq!(
            f.nos[1].config["modelo"],
            "Responda a {{chatinput-1}} com cuidado sobre {{entrada.tema}}. {"
        );
        assert_eq!(f.nos[2].tipo, TipoNo::Agente);
        assert_eq!(f.nos[2].config["tarefa"], "{{prompt-2.texto}}");
        assert_eq!(f.nos[2].config["bot"], "lf-basico-openaimodel-3");
        assert_eq!(f.nos[3].config["valor"], "{{openaimodel-3.resposta}}");
        assert_eq!(i.bots.len(), 1);
        assert_eq!(i.bots[0].alma, "Seja breve.");
        assert!(i.bots[0].permitidas.is_empty());
        assert_eq!(f.arestas.len(), 3);
        assert!(i.avisos.iter().any(|a| a.contains("Memória")));
        assert!(i.avisos.iter().any(|a| a.contains("ficou de fora")));
        assert!(crate::validar(f).is_empty(), "{:?}", crate::validar(f));
        assert!(importar(&json!({"x": 1}), "y").is_err());
    }

    #[test]
    fn ferramentas_do_agente_viram_permissoes_do_bot() {
        let lf = json!({"data": {
            "nodes": [
                {"id": "ChatInput-a", "data": {"type": "ChatInput", "node": {"template": {}}}},
                {"id": "Agent-b", "data": {"type": "Agent", "node": {"display_name": "Agente", "template": {
                    "system_prompt": {"value": "Você ajuda."},
                    "add_calculator_tool": {"value": true}
                }}}},
                {"id": "URLComponent-c", "data": {"type": "URLComponent", "node": {"template": {"urls": {"value": ["https://x.com"]}}}}},
                {"id": "UnifiedWebSearch-d", "data": {"type": "UnifiedWebSearch", "node": {"template": {}}}},
                {"id": "Prompt-e", "data": {"type": "Prompt", "node": {"template": {"template": {"value": "Fixo, sem variável."}}}}},
                {"id": "ChatOutput-f", "data": {"type": "ChatOutput", "node": {}}}
            ],
            "edges": [
                aresta("ChatInput-a", "Agent-b", "input_value"),
                aresta("URLComponent-c", "Agent-b", "tools"),
                aresta("UnifiedWebSearch-d", "Agent-b", "tools"),
                aresta("Agent-b", "ChatOutput-f", "input_value")
            ]
        }});
        let i = importar_completo(&lf, "simples_agente").unwrap();
        // As ferramentas não viram blocos; viram permissões do bot.
        let ids: Vec<&str> = i.fluxo.nos.iter().map(|n| n.id.as_str()).collect();
        assert_eq!(ids, ["chatinput-a", "agent-b", "prompt-e", "chatoutput-f"]);
        let b = &i.bots[0];
        assert_eq!(b.nome, "lf-simples-agente-agent-b");
        assert_eq!(
            b.permitidas,
            ["web.ler", "web.buscar", "matematica.calcular"]
        );
        assert_eq!(b.alma, "Você ajuda.");
        assert_eq!(i.fluxo.nos[1].config["tarefa"], "{{chatinput-a}}");
        assert!(
            crate::validar(&i.fluxo).is_empty(),
            "{:?}",
            crate::validar(&i.fluxo)
        );
    }
}
