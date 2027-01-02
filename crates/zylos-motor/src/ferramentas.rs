//! Ferramentas no formato em que o Qwen4 foi treinado (104.1): a lista que vai na abertura
//! da conversa, as chamadas do histórico e a leitura das chamadas que ele escreve.
//!
//! Segue o `encoding_qwen4.py` e o `qwen4_detector.py` oficiais. Só `<tool_call>` e
//! `</tool_call>` são tokens de controle; o que vai entre eles é texto comum.

use crate::servidor::ErroServidor;
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;
use serde_json::{Map, Value};

/// Recebe a conversa em pedaços; `true` diz que o pedaço tem tokens de controle.
pub type Por<'a> = &'a mut dyn FnMut(&str, bool) -> Result<(), ErroServidor>;

/// Abre uma chamada.
pub const ABRE: &str = "<tool_call>";
/// Fecha uma chamada.
pub const FECHA: &str = "</tool_call>";

const FIM_PARAMETRO: &str = "\n</parameter>";

fn ruim(motivo: impl std::fmt::Display) -> ErroServidor {
    ErroServidor::Pedido(format!("ferramentas: {motivo}"))
}

/// O texto do `json.dumps(ensure_ascii=False)` do Python, com que o modelo foi treinado:
/// a ordem das chaves e os números ficam como vieram; só mudam os espaços e os escapes.
fn json_do_python(cru: &RawValue) -> Result<String, ErroServidor> {
    let texto = cru.get();
    let mut saida = String::with_capacity(texto.len() + texto.len() / 8);
    let mut resto = texto;
    while let Some(c) = resto.chars().next() {
        if c == '"' {
            let mut escapado = false;
            let fim = resto[1..]
                .find(|c| {
                    let fecha = c == '"' && !escapado;
                    escapado = c == '\\' && !escapado;
                    fecha
                })
                .ok_or_else(|| ruim("string sem fim"))?
                + 2;
            let s: String = serde_json::from_str(&resto[..fim]).map_err(ruim)?;
            saida.push_str(&serde_json::to_string(&s).map_err(ruim)?);
            resto = &resto[fim..];
            continue;
        }
        match c {
            ',' => saida.push_str(", "),
            ':' => saida.push_str(": "),
            c if c.is_ascii_whitespace() => {}
            c => saida.push(c),
        }
        resto = &resto[c.len_utf8()..];
    }
    Ok(saida)
}

/// Uma ferramenta que o modelo pode chamar.
#[derive(Debug, Clone, Deserialize)]
pub struct Ferramenta {
    #[serde(rename = "type", default)]
    tipo: Option<String>,
    function: Funcao,
}

#[derive(Debug, Clone, Deserialize)]
struct Funcao {
    name: String,
    #[serde(default)]
    description: Option<Box<RawValue>>,
    #[serde(default)]
    parameters: Option<Box<RawValue>>,
    #[serde(default)]
    strict: Option<Box<RawValue>>,
}

impl Ferramenta {
    /// A ficha numa linha, com os campos na ordem em que a OpenAI os documenta: o zylos
    /// manda o JSON em ordem alfabética, que não é a do treino.
    fn ficha(&self) -> Result<String, ErroServidor> {
        if self.tipo.as_deref().is_some_and(|t| t != "function") {
            return Err(ruim(format!("tipo {:?}", self.tipo)));
        }
        let f = &self.function;
        let nome = serde_json::to_string(&f.name).map_err(ruim)?;
        let mut ficha = format!("{{\"type\": \"function\", \"function\": {{\"name\": {nome}");
        for (campo, valor) in [
            ("description", &f.description),
            ("parameters", &f.parameters),
            ("strict", &f.strict),
        ] {
            if let Some(v) = valor {
                ficha.push_str(&format!(", \"{campo}\": {}", json_do_python(v)?));
            }
        }
        ficha.push_str("}}");
        Ok(ficha)
    }
}

/// Uma chamada de ferramenta do histórico.
#[derive(Debug, Clone, Deserialize)]
pub struct Chamada {
    /// Nome que liga a chamada ao resultado.
    #[serde(default)]
    pub id: Option<String>,
    function: FuncaoChamada,
}

#[derive(Debug, Clone, Deserialize)]
struct FuncaoChamada {
    name: String,
    #[serde(default)]
    arguments: Option<Box<RawValue>>,
}

/// Objeto JSON com as chaves na ordem em que vieram.
struct Pares(Vec<(String, Box<RawValue>)>);

impl<'de> Deserialize<'de> for Pares {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Mapa;
        impl<'de> Visitor<'de> for Mapa {
            type Value = Pares;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("um objeto com os argumentos")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut mapa: A) -> Result<Pares, A::Error> {
                let mut pares = Vec::new();
                while let Some(par) = mapa.next_entry()? {
                    pares.push(par);
                }
                Ok(Pares(pares))
            }
        }
        d.deserialize_map(Mapa)
    }
}

impl Chamada {
    /// Os argumentos vêm como texto com JSON dentro (OpenAI) ou direto como objeto.
    fn argumentos(&self) -> Result<Vec<(String, Box<RawValue>)>, ErroServidor> {
        let Some(cru) = &self.function.arguments else {
            return Ok(Vec::new());
        };
        let de_texto = serde_json::from_str::<String>(cru.get()).ok();
        let texto = de_texto.as_deref().unwrap_or(cru.get()).trim();
        if texto.is_empty() || texto == "null" {
            return Ok(Vec::new());
        }
        let pares: Pares = serde_json::from_str(texto)
            .map_err(|e| ruim(format!("argumentos de {}: {e}", self.function.name)))?;
        Ok(pares.0)
    }
}

/// Escreve a lista de ferramentas que vai na primeira mensagem de sistema.
pub fn escrever_lista(ferramentas: &[Ferramenta], por: Por<'_>) -> Result<(), ErroServidor> {
    por(
        "# Tools\n\nYou may call one or more functions to assist with the user query.\n\n\
         You are provided with function signatures within <tools></tools> XML tags:\n<tools>\n",
        true,
    )?;
    for f in ferramentas {
        por(&f.ficha()?, false)?;
        por("\n", true)?;
    }
    por(
        "</tools>\n\nIf you choose to call a function, use exactly this format:\n",
        true,
    )?;
    por("<tool_call>\n", true)?;
    por(
        "<function={function-name}>\n<parameter={parameter-name}>\n{parameter-value}\n\
         </parameter>\n</function>\n",
        false,
    )?;
    por(FECHA, true)
}

/// Escreve uma chamada do histórico. O miolo é um pedaço só: dividido, as palavras sairiam
/// cortadas em lugares que o modelo nunca viu.
pub fn escrever_chamada(chamada: &Chamada, por: Por<'_>) -> Result<(), ErroServidor> {
    let mut miolo = format!("<function={}>\n", chamada.function.name);
    for (chave, valor) in chamada.argumentos()? {
        let texto = match serde_json::from_str::<String>(valor.get()) {
            Ok(s) => s,
            Err(_) => json_do_python(&valor)?,
        };
        miolo.push_str(&format!("<parameter={chave}>\n{texto}{FIM_PARAMETRO}\n"));
    }
    miolo.push_str("</function>\n");
    por("<tool_call>\n", true)?;
    por(&miolo, false)?;
    por(FECHA, true)
}

/// O que o pedido diz sobre usar ferramentas (`tool_choice`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Escolha {
    /// O modelo decide.
    Auto,
    /// Não usar ferramenta nesta resposta.
    Nenhuma,
    /// Chamar alguma.
    Obrigatoria,
    /// Chamar esta.
    Uma(String),
}

impl Escolha {
    /// Lê o `tool_choice` da OpenAI.
    pub fn ler(valor: Option<&Value>, ferramentas: &[Ferramenta]) -> Result<Self, ErroServidor> {
        let Some(valor) = valor.filter(|v| !v.is_null()) else {
            return Ok(Self::Auto);
        };
        match valor.as_str() {
            Some("auto") => return Ok(Self::Auto),
            Some("none") => return Ok(Self::Nenhuma),
            Some("required") if !ferramentas.is_empty() => return Ok(Self::Obrigatoria),
            _ => {}
        }
        valor["function"]["name"]
            .as_str()
            .filter(|n| ferramentas.iter().any(|f| f.function.name == *n))
            .map(|n| Self::Uma(n.into()))
            .ok_or_else(|| ruim(format!("tool_choice {valor} não serve")))
    }

    /// O começo da chamada que o motor escreve no lugar do modelo, depois do `<tool_call>`.
    pub fn comeco(&self) -> Option<String> {
        match self {
            Self::Auto | Self::Nenhuma => None,
            Self::Obrigatoria => Some("<function=".into()),
            Self::Uma(nome) => Some(format!("<function={nome}>\n")),
        }
    }
}

/// Lê o que o modelo escreveu entre `<tool_call>` e `</tool_call>`: o nome e os
/// argumentos, com os tipos do esquema. Nada se o formato estiver quebrado.
pub fn ler_chamada(miolo: &str, ferramentas: &[Ferramenta]) -> Option<(String, Value)> {
    let miolo = miolo.replace("\r\n", "\n");
    let dentro = miolo.strip_prefix("\n<function=")?;
    let (nome, corpo) = dentro.split_once(">\n")?;
    let nome = nome.trim();
    if nome.is_empty() || nome.contains('\n') {
        return None;
    }
    let mut resto = corpo.strip_suffix("</function>\n")?.trim_start();
    let esquema: Value = ferramentas
        .iter()
        .find(|f| f.function.name == nome)
        .and_then(|f| f.function.parameters.as_ref())
        .and_then(|p| serde_json::from_str(p.get()).ok())
        .unwrap_or_default();
    let mut argumentos = Map::new();
    while !resto.is_empty() {
        let (chave, depois) = resto.strip_prefix("<parameter=")?.split_once(">\n")?;
        let (valor, depois) = depois.split_once(FIM_PARAMETRO)?;
        let tipo = tipo_do_esquema(&esquema["properties"][chave]);
        argumentos.insert(chave.into(), com_tipo(valor, tipo));
        resto = depois.trim_start();
    }
    Some((nome.into(), Value::Object(argumentos)))
}

/// O tipo que o esquema pede, sem contar o nulo.
fn tipo_do_esquema(esquema: &Value) -> Option<&str> {
    match &esquema["type"] {
        Value::String(t) => return Some(t),
        Value::Array(tipos) => {
            return tipos
                .iter()
                .filter_map(Value::as_str)
                .find(|t| *t != "null");
        }
        _ => {}
    }
    for uniao in ["anyOf", "oneOf"] {
        if let Some(opcoes) = esquema[uniao].as_array() {
            return opcoes
                .iter()
                .filter_map(tipo_do_esquema)
                .find(|t| *t != "null");
        }
    }
    let so_textos = |e: &Vec<Value>| !e.is_empty() && e.iter().all(Value::is_string);
    if esquema.get("properties").is_some() {
        Some("object")
    } else if esquema.get("items").is_some() {
        Some("array")
    } else if esquema["enum"].as_array().is_some_and(so_textos) {
        Some("string")
    } else {
        None
    }
}

/// O valor com o tipo pedido; o que não bate com ele fica como texto, e quem recebe a
/// chamada explica o erro ao modelo.
fn com_tipo(texto: &str, tipo: Option<&str>) -> Value {
    let como_texto = || Value::String(texto.into());
    if tipo == Some("string") {
        return como_texto();
    }
    let Ok(valor) = serde_json::from_str::<Value>(texto) else {
        return como_texto();
    };
    let serve = match tipo {
        Some("integer") => match valor.as_f64() {
            // 3.0 é o inteiro 3; acima de 2^53 o f64 já não guarda o número certo.
            Some(n) if valor.is_f64() && n.fract() == 0.0 && n.abs() < 9e15 => {
                return Value::from(n as i64);
            }
            _ => valor.is_i64() || valor.is_u64(),
        },
        Some("number") => valor.is_number(),
        Some("boolean") => valor.is_boolean(),
        Some("object") => valor.is_object(),
        Some("array") => valor.is_array(),
        Some("null") => valor.is_null(),
        _ => true,
    };
    if serve {
        valor
    } else {
        como_texto()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    /// Junta os pedaços, com o texto comum entre `⟦` e `⟧`.
    fn montar(f: impl FnOnce(Por<'_>) -> Result<(), ErroServidor>) -> Result<String, ErroServidor> {
        let mut texto = String::new();
        f(&mut |t, controle| {
            if controle {
                texto.push_str(t);
            } else {
                texto.push_str(&format!("⟦{t}⟧"));
            }
            Ok(())
        })?;
        Ok(texto)
    }

    fn chamada(argumentos: &str) -> Chamada {
        let json = format!(r#"{{"id":"a","function":{{"arguments":{argumentos},"name":"f"}}}}"#);
        serde_json::from_str(&json).unwrap()
    }

    fn lista() -> Vec<Ferramenta> {
        serde_json::from_str(
            r#"[{"function":{"description":"L\u00ea \"x\", j\u00e1: sim","name":"f","parameters":
            {"type":"object","properties":{"cep":{"type":"string"},"n":{"type":["null","integer"]},
            "l":{"items":{}},"modo":{"enum":["1","2"]},"livre":{},"b":{"anyOf":[{"type":"null"},
            {"type":"boolean"}]}},"required":["cep"]}},"type":"function"}]"#,
        )
        .unwrap()
    }

    #[test]
    fn lista_igual_a_do_formato_oficial() {
        let texto = montar(|por| escrever_lista(&lista(), por)).unwrap();
        assert_eq!(
            texto,
            "# Tools\n\nYou may call one or more functions to assist with the user query.\n\n\
             You are provided with function signatures within <tools></tools> XML tags:\n<tools>\n\
             ⟦{\"type\": \"function\", \"function\": {\"name\": \"f\", \"description\": \
             \"Lê \\\"x\\\", já: sim\", \"parameters\": {\"type\": \"object\", \"properties\": \
             {\"cep\": {\"type\": \"string\"}, \"n\": {\"type\": [\"null\", \"integer\"]}, \
             \"l\": {\"items\": {}}, \"modo\": {\"enum\": [\"1\", \"2\"]}, \"livre\": {}, \
             \"b\": {\"anyOf\": [{\"type\": \"null\"}, {\"type\": \"boolean\"}]}}, \
             \"required\": [\"cep\"]}}}⟧\n\
             </tools>\n\nIf you choose to call a function, use exactly this format:\n\
             <tool_call>\n⟦<function={function-name}>\n<parameter={parameter-name}>\n\
             {parameter-value}\n</parameter>\n</function>\n⟧</tool_call>"
        );
    }

    #[test]
    fn chamada_do_historico_guarda_a_ordem() {
        let certo = "<tool_call>\n⟦<function=f>\n<parameter=z>\n</tool_call>\n</parameter>\n\
                     <parameter=a>\n{\"k\": [1, 2.50]}\n</parameter>\n</function>\n⟧</tool_call>";
        for argumentos in [
            r#"{"z":"</tool_call>","a":{"k":[1,2.50]}}"#,
            r#""{\"z\":\"</tool_call>\",\"a\":{\"k\":[1,2.50]}}""#,
        ] {
            let c = chamada(argumentos);
            assert_eq!(montar(|por| escrever_chamada(&c, por)).unwrap(), certo);
        }
        for vazio in ["null", r#""""#, "{}", r#""{}""#] {
            let c = chamada(vazio);
            assert_eq!(
                montar(|por| escrever_chamada(&c, por)).unwrap(),
                "<tool_call>\n⟦<function=f>\n</function>\n⟧</tool_call>"
            );
        }
        for ruim in ["3", "[1]", r#""nao e json""#] {
            assert!(montar(|por| escrever_chamada(&chamada(ruim), por)).is_err());
        }
    }

    #[test]
    fn valores_saem_com_o_tipo_do_esquema() {
        let miolo = "\n<function=f>\n<parameter=cep>\n75001\n</parameter>\n<parameter=n>\n3.0\n\
                     </parameter>\n<parameter=l>\n[1]\n</parameter>\n<parameter=modo>\n1\n\
                     </parameter>\n<parameter=livre>\ntrue\n</parameter>\n<parameter=b>\ntalvez\n\
                     </parameter>\n</function>\n";
        let certo = json!({"cep":"75001","n":3,"l":[1],"modo":"1","livre":true,"b":"talvez"});
        for texto in [miolo.to_string(), miolo.replace('\n', "\r\n")] {
            assert_eq!(
                ler_chamada(&texto, &lista()),
                Some(("f".into(), certo.clone()))
            );
        }
    }

    #[test]
    fn valor_pode_ter_linhas_e_marcas_no_meio() {
        let valor = "a\n\n  <parameter=x>\n</function>\n";
        let miolo =
            format!("\n<function=g>\n<parameter=t>\n{valor}\n</parameter>\n<parameter=v>\n\n</parameter>\n</function>\n");
        let (nome, argumentos) = ler_chamada(&miolo, &[]).unwrap();
        assert_eq!(nome, "g");
        assert_eq!(argumentos, json!({"t": valor, "v": ""}));
    }

    #[test]
    fn chamada_quebrada_nao_vira_chamada() {
        for miolo in [
            "",
            "\n{\"name\": \"f\"}\n",
            "\n<function=>\n</function>\n",
            "\n<function=f>\n<parameter=a>\n1\n</function>\n",
            "\n<function=f>\nsolto\n</function>\n",
            "\n<function=f>\n<parameter=a>\n1\n</parameter>\n",
        ] {
            assert_eq!(ler_chamada(miolo, &[]), None, "{miolo:?}");
        }
    }

    #[test]
    fn escolha_da_openai() {
        let f = lista();
        let ler = |v: Value| Escolha::ler(Some(&v), &f).ok();
        assert_eq!(Escolha::ler(None, &[]).unwrap(), Escolha::Auto);
        assert_eq!(ler(Value::Null), Some(Escolha::Auto));
        assert_eq!(ler(json!("none")), Some(Escolha::Nenhuma));
        assert_eq!(ler(json!("required")), Some(Escolha::Obrigatoria));
        let uma = |n: &str| json!({"type":"function","function":{"name":n}});
        assert_eq!(ler(uma("f")), Some(Escolha::Uma("f".into())));
        assert_eq!(ler(uma("outra")), None);
        assert_eq!(ler(json!("talvez")), None);
        assert!(Escolha::ler(Some(&json!("required")), &[]).is_err());
    }
}
