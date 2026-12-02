//! Conversa com ferramentas: mensagens, chamadas de ferramenta e resultados, nas
//! duas línguas (OpenAI chat e Anthropic messages).
//!
//! `perguntar` (uma pergunta, uma resposta) continua existindo; isto é a base do
//! laço de agente (`zylos-agente`). Este módulo só traduz e fala com o provedor:
//! não decide nada, não executa ferramenta nenhuma.
//!
//! Nomes de ferramenta: por dentro o zylos usa pontos (`web.ler`); os provedores só
//! aceitam `[a-zA-Z0-9_-]`, então no fio o ponto vira `__` ([`nome_no_fio`]).

use std::time::Duration;

use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::chaves::Segredo;
use crate::linguas::{
    cliente_da_ficha, cortar, erro_de_rede_com, por_chave, sem_chave, ErroProvedor,
    MAX_TOKENS_ANTHROPIC, VERSAO_ANTHROPIC,
};
use crate::provedores::{Lingua, Provedor};

/// Um pedaço de conteúdo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Parte {
    Texto { texto: String },
    Imagem { mime: String, base64: String },
}

impl Parte {
    pub fn texto(t: impl Into<String>) -> Self {
        Parte::Texto { texto: t.into() }
    }
}

/// O modelo pediu para usar uma ferramenta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChamadaFerramenta {
    /// Id dado pelo provedor; o resultado volta com ele.
    pub id: String,
    /// Nome interno (com pontos).
    pub nome: String,
    pub argumentos: Value,
}

/// Uma mensagem da conversa, independente do provedor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "papel", rename_all = "snake_case")]
pub enum Mensagem {
    Usuario {
        partes: Vec<Parte>,
    },
    Assistente {
        partes: Vec<Parte>,
        chamadas: Vec<ChamadaFerramenta>,
    },
    ResultadoFerramenta {
        id_chamada: String,
        partes: Vec<Parte>,
        erro: bool,
    },
}

impl Mensagem {
    pub fn usuario(t: impl Into<String>) -> Self {
        Mensagem::Usuario {
            partes: vec![Parte::texto(t)],
        }
    }
}

/// O que o modelo pode usar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DefinicaoFerramenta {
    /// Nome interno, com pontos (`web.ler`).
    pub nome: String,
    pub descricao: String,
    /// JSON Schema dos argumentos (um `object`).
    pub esquema: Value,
}

/// Se e como o modelo deve usar ferramentas.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EscolhaFerramenta {
    #[default]
    Auto,
    Nenhuma,
    Obrigatoria,
    Especifica(String),
}

/// Por que o modelo parou.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MotivoParada {
    Fim,
    Ferramenta,
    LimiteTokens,
    Recusa,
    Outro,
}

/// Tokens informados pelo provedor numa resposta.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsoConversa {
    pub entrada: u64,
    pub saida: u64,
    /// Lidos do cache de prompt (cobrados mais barato).
    pub cache_lido: u64,
    /// Escritos no cache de prompt.
    pub cache_escrito: u64,
    /// O cache vem fora de `entrada` (Anthropic) em vez de dentro (OpenAI).
    #[serde(default)]
    pub cache_fora_da_entrada: bool,
}

impl UsoConversa {
    /// Todos os tokens de entrada que o modelo leu, com ou sem cache.
    pub fn entrada_total(&self) -> u64 {
        if self.cache_fora_da_entrada {
            self.entrada + self.cache_lido + self.cache_escrito
        } else {
            self.entrada
        }
    }
}

/// A resposta de uma volta da conversa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RespostaConversa {
    pub partes: Vec<Parte>,
    pub chamadas: Vec<ChamadaFerramenta>,
    pub motivo_parada: MotivoParada,
    pub uso: Option<UsoConversa>,
}

impl RespostaConversa {
    /// Todo o texto da resposta, junto.
    pub fn texto(&self) -> String {
        self.partes
            .iter()
            .filter_map(|p| match p {
                Parte::Texto { texto } => Some(texto.as_str()),
                Parte::Imagem { .. } => None,
            })
            .collect::<Vec<_>>()
            .join("")
    }
}

/// Um pedido de conversa.
pub struct PedidoConversa<'a> {
    pub provedor: &'a Provedor,
    pub modelo: &'a str,
    pub chave: &'a Segredo,
    /// Instruções de sistema (a `ALMA.md` do bot). Vazio = sem sistema.
    pub sistema: &'a str,
    pub mensagens: &'a [Mensagem],
    pub ferramentas: &'a [DefinicaoFerramenta],
    pub escolha: EscolhaFerramenta,
    /// `None` = padrão do provedor (na Anthropic, que exige o campo, [`MAX_TOKENS_ANTHROPIC`]).
    pub max_tokens: Option<u32>,
    pub temperatura: Option<f32>,
    pub tempo_limite: Duration,
}

/// Nome de ferramenta como vai ao provedor: `web.ler` → `web__ler`.
pub fn nome_no_fio(nome: &str) -> String {
    nome.replace('.', "__")
}

/// Volta do fio para o nome interno: `web__ler` → `web.ler`.
pub fn nome_de_dentro(nome: &str) -> String {
    nome.replace("__", ".")
}

/// Nome interno válido: letras, números, `_`, `-` e pontos que separam partes não vazias,
/// sem `__` (que é o ponto no fio), até 64 caracteres no fio.
pub fn nome_ferramenta_valido(nome: &str) -> bool {
    !nome.is_empty()
        && nome_no_fio(nome).len() <= 64
        && !nome.contains("__")
        && nome.split('.').all(|p| {
            !p.is_empty()
                && p.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        })
}

fn texto_das_partes(partes: &[Parte]) -> String {
    partes
        .iter()
        .map(|p| match p {
            Parte::Texto { texto } => texto.as_str(),
            Parte::Imagem { .. } => "[imagem]",
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn partes_openai(partes: &[Parte]) -> Value {
    if partes.iter().all(|p| matches!(p, Parte::Texto { .. })) {
        return json!(texto_das_partes(partes));
    }
    Value::Array(
        partes
            .iter()
            .map(|p| match p {
                Parte::Texto { texto } => json!({"type": "text", "text": texto}),
                Parte::Imagem { mime, base64 } => json!({
                    "type": "image_url",
                    "image_url": {"url": format!("data:{mime};base64,{base64}")}
                }),
            })
            .collect(),
    )
}

fn partes_anthropic(partes: &[Parte]) -> Vec<Value> {
    partes
        .iter()
        .map(|p| match p {
            Parte::Texto { texto } => json!({"type": "text", "text": texto}),
            Parte::Imagem { mime, base64 } => json!({
                "type": "image",
                "source": {"type": "base64", "media_type": mime, "data": base64}
            }),
        })
        .collect()
}

fn corpo_openai(p: &PedidoConversa<'_>) -> Value {
    let mut msgs = Vec::new();
    if !p.sistema.trim().is_empty() {
        msgs.push(json!({"role": "system", "content": p.sistema}));
    }
    for m in p.mensagens {
        match m {
            Mensagem::Usuario { partes } => {
                msgs.push(json!({"role": "user", "content": partes_openai(partes)}))
            }
            Mensagem::Assistente { partes, chamadas } => {
                let mut a = json!({"role": "assistant"});
                let t = texto_das_partes(partes);
                // Com chamadas e sem texto, `content` pode faltar: `null` só gasta tokens (F25.2).
                if !t.is_empty() {
                    a["content"] = json!(t);
                } else if chamadas.is_empty() {
                    a["content"] = Value::Null;
                }
                if !chamadas.is_empty() {
                    a["tool_calls"] = Value::Array(
                        chamadas
                            .iter()
                            .map(|c| {
                                json!({
                                    "id": c.id,
                                    "type": "function",
                                    "function": {
                                        "name": nome_no_fio(&c.nome),
                                        "arguments": c.argumentos.to_string(),
                                    }
                                })
                            })
                            .collect(),
                    );
                }
                msgs.push(a);
            }
            Mensagem::ResultadoFerramenta {
                id_chamada,
                partes,
                erro,
            } => {
                let mut t = texto_das_partes(partes);
                if *erro {
                    t = format!("ERRO: {t}");
                }
                msgs.push(json!({"role": "tool", "tool_call_id": id_chamada, "content": t}));
            }
        }
    }
    let mut corpo = json!({"model": p.modelo, "messages": msgs});
    if !p.ferramentas.is_empty() {
        corpo["tools"] = Value::Array(
            p.ferramentas
                .iter()
                .map(|f| {
                    json!({"type": "function", "function": {
                        "name": nome_no_fio(&f.nome),
                        "description": f.descricao,
                        "parameters": f.esquema,
                    }})
                })
                .collect(),
        );
        // `auto` é o padrão da OpenAI: não mandar economiza tokens (F25.2).
        let escolha = match &p.escolha {
            EscolhaFerramenta::Auto => Value::Null,
            EscolhaFerramenta::Nenhuma => json!("none"),
            EscolhaFerramenta::Obrigatoria => json!("required"),
            EscolhaFerramenta::Especifica(n) => {
                json!({"type": "function", "function": {"name": nome_no_fio(n)}})
            }
        };
        if !escolha.is_null() {
            corpo["tool_choice"] = escolha;
        }
    }
    if let Some(m) = p.max_tokens {
        corpo["max_tokens"] = json!(m);
    }
    if let Some(t) = p.temperatura {
        corpo["temperature"] = json!(t);
    }
    corpo
}

fn corpo_anthropic(p: &PedidoConversa<'_>) -> Value {
    // A Anthropic quer papéis alternados: resultados de ferramenta vão como blocos
    // `tool_result` numa mensagem `user`, e mensagens `user` seguidas se juntam.
    let mut msgs: Vec<Value> = Vec::new();
    let mut empurrar = |papel: &str, blocos: Vec<Value>| {
        if let Some(ult) = msgs.last_mut() {
            if ult["role"] == papel {
                if let Some(arr) = ult["content"].as_array_mut() {
                    arr.extend(blocos);
                    return;
                }
            }
        }
        msgs.push(json!({"role": papel, "content": blocos}));
    };
    for m in p.mensagens {
        match m {
            Mensagem::Usuario { partes } => empurrar("user", partes_anthropic(partes)),
            Mensagem::Assistente { partes, chamadas } => {
                let mut blocos: Vec<Value> = partes_anthropic(partes)
                    .into_iter()
                    .filter(|b| b["type"] != "text" || b["text"].as_str() != Some(""))
                    .collect();
                for c in chamadas {
                    let input = if c.argumentos.is_object() {
                        c.argumentos.clone()
                    } else {
                        json!({})
                    };
                    blocos.push(json!({
                        "type": "tool_use", "id": c.id, "name": nome_no_fio(&c.nome), "input": input
                    }));
                }
                empurrar("assistant", blocos);
            }
            Mensagem::ResultadoFerramenta {
                id_chamada,
                partes,
                erro,
            } => empurrar(
                "user",
                vec![json!({
                    "type": "tool_result",
                    "tool_use_id": id_chamada,
                    "content": partes_anthropic(partes),
                    "is_error": erro,
                })],
            ),
        }
    }
    let mut corpo = json!({
        "model": p.modelo,
        "max_tokens": p.max_tokens.unwrap_or(MAX_TOKENS_ANTHROPIC),
        "messages": msgs,
    });
    if !p.sistema.trim().is_empty() {
        // Sistema em bloco, marcado para o cache de prompt: repete em toda volta do laço.
        corpo["system"] = json!([{
            "type": "text", "text": p.sistema, "cache_control": {"type": "ephemeral"}
        }]);
    }
    if !p.ferramentas.is_empty() {
        let n = p.ferramentas.len();
        corpo["tools"] = Value::Array(
            p.ferramentas
                .iter()
                .enumerate()
                .map(|(i, f)| {
                    let mut t = json!({
                        "name": nome_no_fio(&f.nome),
                        "description": f.descricao,
                        "input_schema": f.esquema,
                    });
                    if i + 1 == n {
                        // A última ferramenta marca o fim do prefixo que vai para o cache.
                        t["cache_control"] = json!({"type": "ephemeral"});
                    }
                    t
                })
                .collect(),
        );
        corpo["tool_choice"] = match &p.escolha {
            EscolhaFerramenta::Auto => json!({"type": "auto"}),
            EscolhaFerramenta::Nenhuma => json!({"type": "none"}),
            EscolhaFerramenta::Obrigatoria => json!({"type": "any"}),
            EscolhaFerramenta::Especifica(n) => json!({"type": "tool", "name": nome_no_fio(n)}),
        };
    }
    if let Some(t) = p.temperatura {
        corpo["temperature"] = json!(t);
    }
    corpo
}

/// Monta caminho, cabeçalhos e corpo (separado para os testes).
pub fn montar_conversa(p: &PedidoConversa<'_>) -> Result<(String, HeaderMap, Value), ErroProvedor> {
    let mut cab = HeaderMap::new();
    cab.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    por_chave(&mut cab, p.provedor.lingua, p.chave)?;
    match p.provedor.lingua {
        Lingua::OpenaiChat => Ok((
            format!("{}/chat/completions", p.provedor.endereco),
            cab,
            corpo_openai(p),
        )),
        Lingua::AnthropicMessages => {
            cab.insert(
                "anthropic-version",
                HeaderValue::from_static(VERSAO_ANTHROPIC),
            );
            Ok((
                format!("{}/messages", p.provedor.endereco),
                cab,
                corpo_anthropic(p),
            ))
        }
    }
}

fn estranha(motivo: impl Into<String>) -> ErroProvedor {
    ErroProvedor::RespostaEstranha {
        motivo: motivo.into(),
    }
}

fn numero(v: &Value) -> u64 {
    v.as_u64().filter(|n| *n <= 1_000_000_000).unwrap_or(0)
}

/// Lê a resposta de cada língua.
pub fn extrair_conversa(lingua: Lingua, v: &Value) -> Result<RespostaConversa, ErroProvedor> {
    match lingua {
        Lingua::OpenaiChat => {
            let escolha = &v["choices"][0];
            let msg = &escolha["message"];
            if !msg.is_object() {
                return Err(estranha("a resposta não tem choices[0].message"));
            }
            let mut partes = Vec::new();
            if let Some(t) = msg["content"].as_str() {
                if !t.is_empty() {
                    partes.push(Parte::texto(t));
                }
            }
            let mut chamadas = Vec::new();
            if let Some(arr) = msg["tool_calls"].as_array() {
                for c in arr {
                    let id = c["id"]
                        .as_str()
                        .ok_or_else(|| estranha("tool_call sem id"))?;
                    let nome = c["function"]["name"]
                        .as_str()
                        .ok_or_else(|| estranha("tool_call sem nome"))?;
                    let bruto = c["function"]["arguments"].as_str().unwrap_or("{}");
                    let argumentos = if bruto.trim().is_empty() {
                        json!({})
                    } else {
                        // Argumento que não é JSON vai como está: o agente devolve o erro ao modelo.
                        serde_json::from_str(bruto)
                            .unwrap_or_else(|_| json!({"_argumentos_invalidos": bruto}))
                    };
                    chamadas.push(ChamadaFerramenta {
                        id: id.to_string(),
                        nome: nome_de_dentro(nome),
                        argumentos,
                    });
                }
            }
            let motivo_parada = match escolha["finish_reason"].as_str() {
                Some("stop") => MotivoParada::Fim,
                Some("tool_calls") | Some("function_call") => MotivoParada::Ferramenta,
                Some("length") => MotivoParada::LimiteTokens,
                Some("content_filter") => MotivoParada::Recusa,
                _ if !chamadas.is_empty() => MotivoParada::Ferramenta,
                None => MotivoParada::Fim,
                Some(_) => MotivoParada::Outro,
            };
            let u = &v["usage"];
            let uso = u.is_object().then(|| UsoConversa {
                entrada: numero(&u["prompt_tokens"]),
                saida: numero(&u["completion_tokens"]),
                cache_lido: numero(&u["prompt_tokens_details"]["cached_tokens"]),
                cache_escrito: 0,
                cache_fora_da_entrada: false,
            });
            Ok(RespostaConversa {
                partes,
                chamadas,
                motivo_parada,
                uso,
            })
        }
        Lingua::AnthropicMessages => {
            let blocos = v["content"]
                .as_array()
                .ok_or_else(|| estranha("a resposta não tem content"))?;
            let mut partes = Vec::new();
            let mut chamadas = Vec::new();
            for b in blocos {
                match b["type"].as_str() {
                    Some("text") => {
                        if let Some(t) = b["text"].as_str() {
                            if !t.is_empty() {
                                partes.push(Parte::texto(t));
                            }
                        }
                    }
                    Some("tool_use") => {
                        let id = b["id"]
                            .as_str()
                            .ok_or_else(|| estranha("tool_use sem id"))?;
                        let nome = b["name"]
                            .as_str()
                            .ok_or_else(|| estranha("tool_use sem nome"))?;
                        chamadas.push(ChamadaFerramenta {
                            id: id.to_string(),
                            nome: nome_de_dentro(nome),
                            argumentos: b["input"].clone(),
                        });
                    }
                    _ => {} // thinking, etc.: não entram na conversa
                }
            }
            let motivo_parada = match v["stop_reason"].as_str() {
                Some("end_turn") | Some("stop_sequence") => MotivoParada::Fim,
                Some("tool_use") => MotivoParada::Ferramenta,
                Some("max_tokens") => MotivoParada::LimiteTokens,
                Some("refusal") => MotivoParada::Recusa,
                _ if !chamadas.is_empty() => MotivoParada::Ferramenta,
                None => MotivoParada::Fim,
                Some(_) => MotivoParada::Outro,
            };
            let u = &v["usage"];
            let uso = u.is_object().then(|| UsoConversa {
                entrada: numero(&u["input_tokens"]),
                saida: numero(&u["output_tokens"]),
                cache_lido: numero(&u["cache_read_input_tokens"]),
                cache_escrito: numero(&u["cache_creation_input_tokens"]),
                cache_fora_da_entrada: true,
            });
            Ok(RespostaConversa {
                partes,
                chamadas,
                motivo_parada,
                uso,
            })
        }
    }
}

/// Uma volta da conversa com o provedor.
pub async fn conversar(
    cliente: &reqwest::Client,
    p: PedidoConversa<'_>,
) -> Result<RespostaConversa, ErroProvedor> {
    let (url, cab, corpo) = montar_conversa(&p)?;
    let cliente = cliente_da_ficha(cliente, p.provedor).await?;
    let resp = cliente
        .post(&url)
        .headers(cab)
        .timeout(p.tempo_limite)
        .json(&corpo)
        .send()
        .await
        .map_err(|e| erro_de_rede_com(e, p.chave, p.tempo_limite))?;
    let status = resp.status();
    let texto = resp
        .text()
        .await
        .map_err(|e| erro_de_rede_com(e, p.chave, p.tempo_limite))?;
    if !status.is_success() {
        return Err(ErroProvedor::Recusou {
            status: status.as_u16(),
            trecho: cortar(&sem_chave(&texto, p.chave)),
        });
    }
    // A chave nunca sai: tirada do texto antes de qualquer leitura.
    let limpo = sem_chave(&texto, p.chave);
    let v: Value =
        serde_json::from_str(&limpo).map_err(|_| estranha("a resposta do provedor não é JSON"))?;
    extrair_conversa(p.provedor.lingua, &v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chaves::tests_segredo;

    fn prov(lingua: Lingua) -> Provedor {
        Provedor::novo("x", lingua, "https://exemplo.invalid/v1", Some("K"))
    }

    fn conversa() -> Vec<Mensagem> {
        vec![
            Mensagem::usuario("quanto é 2+2?"),
            Mensagem::Assistente {
                partes: vec![Parte::texto("vou calcular")],
                chamadas: vec![ChamadaFerramenta {
                    id: "c1".into(),
                    nome: "matematica.calcular".into(),
                    argumentos: json!({"expressao": "2+2"}),
                }],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "c1".into(),
                partes: vec![Parte::texto("4")],
                erro: false,
            },
        ]
    }

    fn ferramentas() -> Vec<DefinicaoFerramenta> {
        vec![DefinicaoFerramenta {
            nome: "matematica.calcular".into(),
            descricao: "calcula".into(),
            esquema: json!({"type": "object", "properties": {"expressao": {"type": "string"}}}),
        }]
    }

    fn pedido<'a>(
        p: &'a Provedor,
        c: &'a Segredo,
        m: &'a [Mensagem],
        f: &'a [DefinicaoFerramenta],
    ) -> PedidoConversa<'a> {
        PedidoConversa {
            provedor: p,
            modelo: "m",
            chave: c,
            sistema: "seja breve",
            mensagens: m,
            ferramentas: f,
            escolha: EscolhaFerramenta::Auto,
            max_tokens: None,
            temperatura: None,
            tempo_limite: Duration::from_secs(5),
        }
    }

    #[test]
    fn nomes_no_fio_vao_e_voltam() {
        assert_eq!(nome_no_fio("web.ler"), "web__ler");
        assert_eq!(nome_de_dentro("web__ler"), "web.ler");
        assert!(nome_ferramenta_valido("web.ler"));
        assert!(nome_ferramenta_valido("mcp.github.create-issue"));
        for ruim in ["", "web..ler", ".x", "x.", "a__b", "a b", "a/b"] {
            assert!(!nome_ferramenta_valido(ruim), "{ruim:?}");
        }
        assert!(!nome_ferramenta_valido(&"a".repeat(65)));
    }

    #[test]
    fn openai_monta_ferramentas_chamadas_e_resultados() {
        let p = prov(Lingua::OpenaiChat);
        let c = tests_segredo("sk-x");
        let m = conversa();
        let f = ferramentas();
        let (url, cab, corpo) = montar_conversa(&pedido(&p, &c, &m, &f)).unwrap();
        assert_eq!(url, "https://exemplo.invalid/v1/chat/completions");
        assert!(cab.get("authorization").unwrap().is_sensitive());
        let msgs = corpo["messages"].as_array().unwrap();
        assert_eq!(msgs[0]["role"], "system");
        assert_eq!(msgs[1]["content"], "quanto é 2+2?");
        assert_eq!(
            msgs[2]["tool_calls"][0]["function"]["name"],
            "matematica__calcular"
        );
        assert_eq!(
            msgs[2]["tool_calls"][0]["function"]["arguments"],
            r#"{"expressao":"2+2"}"#
        );
        assert_eq!(msgs[3]["role"], "tool");
        assert_eq!(msgs[3]["tool_call_id"], "c1");
        assert_eq!(
            corpo["tools"][0]["function"]["name"],
            "matematica__calcular"
        );
        assert!(
            corpo.get("tool_choice").is_none(),
            "auto é o padrão e não vai"
        );
        assert!(corpo.get("max_tokens").is_none());
    }

    #[test]
    fn anthropic_monta_blocos_alternados_e_cache() {
        let p = prov(Lingua::AnthropicMessages);
        let c = tests_segredo("sk-x");
        let mut m = conversa();
        // dois resultados seguidos + uma pergunta: tudo numa só mensagem user
        m.push(Mensagem::ResultadoFerramenta {
            id_chamada: "c2".into(),
            partes: vec![Parte::texto("falhou")],
            erro: true,
        });
        let f = ferramentas();
        let (url, cab, corpo) = montar_conversa(&pedido(&p, &c, &m, &f)).unwrap();
        assert_eq!(url, "https://exemplo.invalid/v1/messages");
        assert!(cab.get("x-api-key").unwrap().is_sensitive());
        assert_eq!(corpo["max_tokens"], MAX_TOKENS_ANTHROPIC);
        assert_eq!(corpo["system"][0]["cache_control"]["type"], "ephemeral");
        let msgs = corpo["messages"].as_array().unwrap();
        assert_eq!(msgs.len(), 3);
        assert_eq!(msgs[1]["content"][1]["type"], "tool_use");
        assert_eq!(msgs[1]["content"][1]["name"], "matematica__calcular");
        assert_eq!(msgs[1]["content"][1]["input"]["expressao"], "2+2");
        assert_eq!(msgs[2]["role"], "user");
        assert_eq!(msgs[2]["content"].as_array().unwrap().len(), 2);
        assert_eq!(msgs[2]["content"][1]["is_error"], true);
        assert_eq!(corpo["tools"][0]["input_schema"]["type"], "object");
        assert_eq!(corpo["tools"][0]["cache_control"]["type"], "ephemeral");
        assert_eq!(corpo["tool_choice"]["type"], "auto");
    }

    #[test]
    fn escolhas_de_ferramenta_nas_duas_linguas() {
        let c = tests_segredo("k");
        let m = vec![Mensagem::usuario("oi")];
        let f = ferramentas();
        for (lingua, esc, esperado) in [
            (
                Lingua::OpenaiChat,
                EscolhaFerramenta::Obrigatoria,
                json!("required"),
            ),
            (
                Lingua::OpenaiChat,
                EscolhaFerramenta::Nenhuma,
                json!("none"),
            ),
            (
                Lingua::OpenaiChat,
                EscolhaFerramenta::Especifica("matematica.calcular".into()),
                json!({"type":"function","function":{"name":"matematica__calcular"}}),
            ),
            (
                Lingua::AnthropicMessages,
                EscolhaFerramenta::Obrigatoria,
                json!({"type":"any"}),
            ),
            (
                Lingua::AnthropicMessages,
                EscolhaFerramenta::Especifica("matematica.calcular".into()),
                json!({"type":"tool","name":"matematica__calcular"}),
            ),
        ] {
            let p = prov(lingua);
            let mut ped = pedido(&p, &c, &m, &f);
            ped.escolha = esc;
            let (_, _, corpo) = montar_conversa(&ped).unwrap();
            assert_eq!(corpo["tool_choice"], esperado);
        }
    }

    #[test]
    fn openai_extrai_chamadas_e_uso() {
        let v = json!({
            "choices": [{"finish_reason": "tool_calls", "message": {"role": "assistant", "content": null,
                "tool_calls": [
                    {"id": "call_1", "type": "function", "function": {"name": "web__ler", "arguments": "{\"url\":\"https://a\"}"}},
                    {"id": "call_2", "type": "function", "function": {"name": "x", "arguments": "nao json"}}
                ]}}],
            "usage": {"prompt_tokens": 10, "completion_tokens": 5, "prompt_tokens_details": {"cached_tokens": 3}}
        });
        let r = extrair_conversa(Lingua::OpenaiChat, &v).unwrap();
        assert_eq!(r.motivo_parada, MotivoParada::Ferramenta);
        assert!(r.partes.is_empty());
        assert_eq!(r.chamadas[0].nome, "web.ler");
        assert_eq!(r.chamadas[0].argumentos["url"], "https://a");
        assert_eq!(
            r.chamadas[1].argumentos["_argumentos_invalidos"],
            "nao json"
        );
        let u = r.uso.unwrap();
        assert_eq!((u.entrada, u.saida, u.cache_lido), (10, 5, 3));
    }

    #[test]
    fn anthropic_extrai_texto_chamadas_e_cache() {
        let v = json!({
            "content": [
                {"type": "thinking", "thinking": "..."},
                {"type": "text", "text": "vou ler"},
                {"type": "tool_use", "id": "toolu_1", "name": "web__ler", "input": {"url": "https://a"}}
            ],
            "stop_reason": "tool_use",
            "usage": {"input_tokens": 20, "output_tokens": 7, "cache_read_input_tokens": 100, "cache_creation_input_tokens": 50}
        });
        let r = extrair_conversa(Lingua::AnthropicMessages, &v).unwrap();
        assert_eq!(r.texto(), "vou ler");
        assert_eq!(r.chamadas.len(), 1);
        assert_eq!(r.chamadas[0].nome, "web.ler");
        assert_eq!(r.motivo_parada, MotivoParada::Ferramenta);
        let u = r.uso.unwrap();
        assert_eq!((u.cache_lido, u.cache_escrito), (100, 50));
    }

    #[test]
    fn motivos_de_parada() {
        let fim = extrair_conversa(
            Lingua::OpenaiChat,
            &json!({"choices":[{"finish_reason":"length","message":{"content":"a"}}]}),
        )
        .unwrap();
        assert_eq!(fim.motivo_parada, MotivoParada::LimiteTokens);
        let rec = extrair_conversa(
            Lingua::AnthropicMessages,
            &json!({"content":[],"stop_reason":"refusal"}),
        )
        .unwrap();
        assert_eq!(rec.motivo_parada, MotivoParada::Recusa);
        assert!(extrair_conversa(Lingua::OpenaiChat, &json!({"x":1})).is_err());
        assert!(extrair_conversa(Lingua::AnthropicMessages, &json!({"x":1})).is_err());
    }

    #[test]
    fn mensagens_serializam_e_voltam() {
        let m = conversa();
        let s = serde_json::to_string(&m).unwrap();
        let de: Vec<Mensagem> = serde_json::from_str(&s).unwrap();
        assert_eq!(de, m);
    }
}
