//! Item 84.1, parte 1: formato de conversa do Qwen4, portado do codificador
//! oficial `encoding_qwen4.py` (Qwen/Qwen4-35B-A3B, Apache-2.0).
//!
//! Só texto: imagem, áudio e vídeo não entram. `controle` é o `allow_special`
//! do original e `treina` é o `trainable`. Trechos de texto vazio são pulados,
//! como no original.

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};

const IM_START: &str = "<|im_start|>";
const IM_END: &str = "<|im_end|>";
const THINK_O: &str = "<think>";
const THINK_C: &str = "</think>";
const TOOL_CALL_O: &str = "<tool_call>";
const TOOL_CALL_C: &str = "</tool_call>";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trecho {
    pub texto: String,
    pub controle: bool,
    pub treina: bool,
}

/// Uma mensagem da conversa. O conteúdo em partes (`[{"type": "text", ...}]`) vira texto na leitura.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Mensagem {
    pub role: String,
    #[serde(default, deserialize_with = "ler_conteudo")]
    pub content: Option<String>,
    #[serde(default, alias = "reasoning")]
    pub reasoning_content: Option<String>,
    #[serde(default, deserialize_with = "nulo_vira_vazio")]
    pub tool_calls: Vec<serde_json::Value>,
}

impl Mensagem {
    /// Mensagem só com texto.
    pub fn nova(role: &str, content: &str) -> Self {
        Mensagem {
            role: role.to_string(),
            content: Some(content.to_string()),
            reasoning_content: None,
            tool_calls: Vec::new(),
        }
    }
}

fn ler_conteudo<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Conteudo {
        Texto(String),
        Partes(Vec<Parte>),
    }
    #[derive(Deserialize)]
    struct Parte {
        #[serde(rename = "type")]
        tipo: String,
        #[serde(default)]
        text: String,
    }
    match Option::<Conteudo>::deserialize(d)? {
        None => Ok(None),
        Some(Conteudo::Texto(texto)) => Ok(Some(texto)),
        Some(Conteudo::Partes(partes)) => {
            if let Some(outra) = partes.iter().find(|p| p.tipo != "text") {
                return Err(D::Error::custom(format!(
                    "parte que não é texto: {}",
                    outra.tipo
                )));
            }
            Ok(Some(partes.into_iter().map(|p| p.text).collect()))
        }
    }
}

fn nulo_vira_vazio<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<serde_json::Value>, D::Error> {
    Ok(Option::deserialize(d)?.unwrap_or_default())
}

/// Quanto o modelo pensa antes de responder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Esforco {
    Xhigh,
    #[default]
    High,
    Low,
    Off,
}

impl Esforco {
    fn rotulo(self) -> &'static str {
        match self {
            Esforco::Xhigh => "xhigh",
            Esforco::High => "high",
            Esforco::Low => "low",
            Esforco::Off => "off",
        }
    }
}

fn sp(segs: &mut Vec<Trecho>, texto: &str, treina: bool) {
    if !texto.is_empty() {
        segs.push(Trecho {
            texto: texto.to_string(),
            controle: true,
            treina,
        });
    }
}

fn dt(segs: &mut Vec<Trecho>, texto: &str, treina: bool) {
    if !texto.is_empty() {
        segs.push(Trecho {
            texto: texto.to_string(),
            controle: false,
            treina,
        });
    }
}

fn render_system(
    segs: &mut Vec<Trecho>,
    conteudo: &str,
    ferramentas: &[serde_json::Value],
) -> Result<(), String> {
    sp(segs, &format!("{IM_START}system\n"), false);
    dt(segs, conteudo, false);
    if !ferramentas.is_empty() {
        if !conteudo.is_empty() {
            sp(segs, "\n\n", false);
        }
        render_bloco_ferramentas(segs, ferramentas)?;
    }
    sp(segs, &format!("{IM_END}\n"), false);
    Ok(())
}

fn render_assistant(segs: &mut Vec<Trecho>, m: &Mensagem, esforco: Esforco) -> Result<(), String> {
    sp(segs, &format!("{IM_START}assistant\n"), false);
    let raciocinio = m.reasoning_content.as_deref().unwrap_or("").trim();
    sp(segs, THINK_O, false);
    dt(segs, raciocinio, true);
    // com o pensamento desligado o bloco vazio já vem pronto na entrada e não é aprendido
    sp(
        segs,
        THINK_C,
        esforco != Esforco::Off || !raciocinio.is_empty(),
    );
    dt(segs, m.content.as_deref().unwrap_or("").trim(), true);
    for chamada in &m.tool_calls {
        render_chamada_ferramenta(segs, chamada)?;
    }
    sp(segs, IM_END, true);
    sp(segs, "\n", false);
    Ok(())
}

fn render_chamada_ferramenta(
    segs: &mut Vec<Trecho>,
    chamada: &serde_json::Value,
) -> Result<(), String> {
    // formato da OpenAI (`function`) ou direto
    let funcao = chamada.get("function").unwrap_or(chamada);
    let nome = funcao
        .get("name")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "chamada de ferramenta sem nome".to_string())?;
    let pares = normalizar_argumentos(funcao.get("arguments"))?;
    let mut corpo = String::from("<function=");
    corpo.push_str(nome);
    corpo.push_str(">\n");
    for (chave, valor) in &pares {
        corpo.push_str("<parameter=");
        corpo.push_str(chave);
        corpo.push_str(">\n");
        corpo.push_str(&como_texto(valor));
        corpo.push_str("\n</parameter>\n");
    }
    corpo.push_str("</function>\n");
    sp(segs, &format!("{TOOL_CALL_O}\n"), true);
    dt(segs, &corpo, true);
    sp(segs, TOOL_CALL_C, true);
    Ok(())
}

fn normalizar_argumentos(
    argumentos: Option<&serde_json::Value>,
) -> Result<Vec<(String, serde_json::Value)>, String> {
    match argumentos {
        None | Some(serde_json::Value::Null) => Ok(Vec::new()),
        Some(serde_json::Value::String(texto)) => {
            if texto.trim().is_empty() {
                return Ok(Vec::new());
            }
            let valor: serde_json::Value = serde_json::from_str(texto)
                .map_err(|e| format!("argumentos de ferramenta não são JSON válido: {e}"))?;
            let objeto = valor
                .as_object()
                .ok_or_else(|| "argumentos de ferramenta devem ser um objeto JSON".to_string())?;
            Ok(objeto.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
        }
        Some(serde_json::Value::Object(objeto)) => {
            Ok(objeto.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
        }
        Some(_) => Err("argumentos de ferramenta devem ser string JSON ou objeto".to_string()),
    }
}

fn como_texto(valor: &serde_json::Value) -> String {
    match valor {
        serde_json::Value::String(texto) => texto.clone(),
        outro => json_python(outro),
    }
}

fn render_bloco_ferramentas(
    segs: &mut Vec<Trecho>,
    ferramentas: &[serde_json::Value],
) -> Result<(), String> {
    sp(
 segs,
 "# Tools\n\nYou may call one or more functions to assist with the user query.\n\nYou are provided with function signatures within <tools></tools> XML tags:\n<tools>\n",
 false,
 );
    for ferramenta in ferramentas {
        dt(segs, &ferramenta_em_json(ferramenta)?, false);
        sp(segs, "\n", false);
    }
    sp(
        segs,
        "</tools>\n\nIf you choose to call a function, use exactly this format:\n",
        false,
    );
    sp(segs, &format!("{TOOL_CALL_O}\n"), false);
    dt(
 segs,
 "<function={function-name}>\n<parameter={parameter-name}>\n{parameter-value}\n</parameter>\n</function>\n",
 false,
 );
    sp(segs, TOOL_CALL_C, false);
    Ok(())
}

/// Sempre `{"type": "function", "function": {...}}` nesta ordem, que o serde_json não garante.
fn ferramenta_em_json(ferramenta: &serde_json::Value) -> Result<String, String> {
    if !ferramenta.is_object() {
        return Err(format!(
            "especificação de ferramenta inválida: {}",
            json_python(ferramenta)
        ));
    }
    let funcao = ferramenta.get("function").unwrap_or(ferramenta);
    Ok(format!(
        "{{\"type\": \"function\", \"function\": {}}}",
        json_python(funcao)
    ))
}

/// JSON com os espaços do `json.dumps` do Python, que é como o modelo o viu.
fn json_python(valor: &serde_json::Value) -> String {
    match valor {
        serde_json::Value::Null => "null".to_string(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::String(s) => json_escape(s),
        serde_json::Value::Array(itens) => {
            let partes: Vec<String> = itens.iter().map(json_python).collect();
            format!("[{}]", partes.join(", "))
        }
        serde_json::Value::Object(objeto) => {
            let partes: Vec<String> = objeto
                .iter()
                .map(|(k, v)| format!("{}: {}", json_escape(k), json_python(v)))
                .collect();
            format!("{{{}}}", partes.join(", "))
        }
    }
}

fn json_escape(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len() + 2);
    saida.push('"');
    for c in texto.chars() {
        match c {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                saida.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => saida.push(c),
        }
    }
    saida.push('"');
    saida
}

/// Monta a conversa como o Qwen4 a vê. A ordem dos resultados de ferramenta é a recebida: o
/// original os reordena pelo id, o que não muda a contagem nem o que é treinado.
pub fn codificar(
    mensagens: &[Mensagem],
    ferramentas: &[serde_json::Value],
    esforco: Esforco,
) -> Result<Vec<Trecho>, String> {
    let mut segs: Vec<Trecho> = Vec::new();
    let instrucao = format!("Reasoning effort is set to {}.", esforco.rotulo());
    render_system(&mut segs, &instrucao, ferramentas)?;
    for m in mensagens {
        let conteudo = m.content.as_deref().unwrap_or("");
        match m.role.as_str() {
            "system" | "developer" => render_system(&mut segs, conteudo, &[])?,
            "user" => {
                sp(&mut segs, &format!("{IM_START}user\n"), false);
                dt(&mut segs, conteudo, false);
                sp(&mut segs, &format!("{IM_END}\n"), false);
            }
            "assistant" => render_assistant(&mut segs, m, esforco)?,
            "tool" => {
                sp(&mut segs, &format!("{IM_START}tool\n"), false);
                dt(&mut segs, conteudo, false);
                sp(&mut segs, &format!("\n{IM_END}\n"), false);
            }
            outro => return Err(format!("papel desconhecido: {outro}")),
        }
    }
    Ok(segs)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[derive(Deserialize)]
    struct Caso {
        nome: String,
        mensagens: Vec<Mensagem>,
        #[serde(default)]
        ferramentas: Vec<serde_json::Value>,
        #[serde(default)]
        esforco: Esforco,
        trechos: Vec<Trecho>,
    }

    #[test]
    fn casos_do_codificador_oficial() {
        let texto = include_str!("../tests/dados/conversa-qwen4.json");
        let casos: Vec<Caso> = serde_json::from_str(texto).expect("JSON de casos válido");
        assert_eq!(casos.len(), 4);
        for caso in &casos {
            let obtido = codificar(&caso.mensagens, &caso.ferramentas, caso.esforco)
                .unwrap_or_else(|e| panic!("caso {}: {e}", caso.nome));
            assert_eq!(obtido, caso.trechos, "caso {}", caso.nome);
        }
    }

    #[test]
    fn papel_desconhecido_da_erro() {
        let mensagens = vec![Mensagem::nova("humano", "oi")];
        assert!(codificar(&mensagens, &[], Esforco::High).is_err());
    }

    #[test]
    fn argumento_invalido_da_erro() {
        let chamada = serde_json::json!({
         "function": {
         "name": "bash",
          "arguments": "[1, 2]"
         }
        });
        let mut mensagem = Mensagem::nova("assistant", "");
        mensagem.tool_calls = vec![chamada];
        assert!(codificar(&[mensagem], &[], Esforco::High).is_err());
    }

    #[test]
    fn ultimo_trecho_treinado_e_im_end() {
        let mensagens = vec![
            Mensagem::nova("user", "oi"),
            Mensagem::nova("assistant", "olá"),
        ];
        let trechos = codificar(&mensagens, &[], Esforco::High).expect("codifica");
        let ultimo = trechos
            .iter()
            .rev()
            .find(|t| t.treina)
            .expect("há trecho treinado");
        assert_eq!(ultimo.texto, IM_END);
    }

    #[test]
    fn conteudo_em_partes_e_nulos() {
        let m: Mensagem = serde_json::from_str(
            r#"{"role":"user","content":[{"type":"text","text":"a"},{"type":"text","text":"b"}],"tool_calls":null}"#,
        )
        .expect("lê partes");
        assert_eq!(m, Mensagem::nova("user", "ab"));
        assert!(serde_json::from_str::<Mensagem>(
            r#"{"role":"user","content":[{"type":"image","image":"x"}]}"#
        )
        .is_err());
    }
}
