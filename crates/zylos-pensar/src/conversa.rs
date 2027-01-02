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
use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};

use crate::chaves::Segredo;
use crate::linguas::{
    cliente_da_ficha, erro_de_rede_com, por_chave, sem_chave, ErroProvedor, MAX_TOKENS_ANTHROPIC,
    VERSAO_ANTHROPIC,
};
use crate::provedores::{Lingua, Provedor};
use crate::raciocinio::{jeito_anthropic, separar_think, JeitoAnthropic};

/// Quem escreveu um raciocínio e em qual campo do JSON ele veio. Só volta para o mesmo
/// provedor e modelo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrigemRaciocinio {
    pub provedor: String,
    pub modelo: String,
    pub campo: String,
}

/// Um pedaço de conteúdo.
///
/// Sem `Eq`: a variante [`Parte::Bloco`] guarda um `serde_json::Value`, e `Value` não
/// é `Eq` (tem `f64` dentro). Quem dependia de `Eq` em `Parte` passa a `PartialEq`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Parte {
    Texto {
        texto: String,
    },
    Imagem {
        mime: String,
        base64: String,
    },
    /// O raciocínio do modelo antes da resposta (F37.24). Não é texto da resposta: o chat
    /// mostra dobrado. `assinatura` (Anthropic) e `cifrado` (`redacted_thinking`) voltam ao
    /// provedor como vieram, que exige isso no meio de um uso de ferramenta.
    Raciocinio {
        texto: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        assinatura: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cifrado: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        origem: Option<OrigemRaciocinio>,
    },
    /// Bloco da resposta que o zylos não conhece (tipo novo da API, ferramenta do
    /// servidor etc.). Volta ao provedor Anthropic com o mesmo conteúdo (a ordem das chaves pode mudar, o que a API ignora); não é texto
    /// da resposta nem vai para provedores OpenAI.
    Bloco {
        bruto: Value,
    },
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
    /// O texto ficou repetindo o mesmo trecho (F109.1); o zylos parou de ler.
    TextoRepetido,
    Recusa,
    Outro,
}

/// Tokens informados pelo provedor numa resposta.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsoConversa {
    /// Tokens de entrada que NÃO vieram do cache. O formato OpenAI conta os do cache dentro
    /// de `prompt_tokens`; o leitor tira a parte do cache para valer o mesmo que no Anthropic.
    pub entrada: u64,
    pub saida: u64,
    /// Lidos do cache de prompt (cobrados mais barato).
    pub cache_lido: u64,
    /// Escritos no cache de prompt.
    pub cache_escrito: u64,
    /// A resposta saiu no modo rápido ou de prioridade (F37.25), que custa mais.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rapido: bool,
}

impl UsoConversa {
    /// Todos os tokens de entrada que o modelo leu, com ou sem cache.
    pub fn entrada_total(&self) -> u64 {
        self.entrada + self.cache_lido + self.cache_escrito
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
                Parte::Imagem { .. } | Parte::Raciocinio { .. } | Parte::Bloco { .. } => None,
            })
            .collect::<Vec<_>>()
            .join("")
    }

    /// O raciocínio visível da resposta (vazio quando o provedor não mostra).
    pub fn raciocinio(&self) -> String {
        self.partes
            .iter()
            .filter_map(|p| match p {
                Parte::Raciocinio { texto, .. } if !texto.trim().is_empty() => Some(texto.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n\n")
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
    /// Quanto o modelo pensa (F37.24). `None` = padrão do provedor.
    pub raciocinio: Option<crate::raciocinio::NivelRaciocinio>,
    /// Devolve o raciocínio guardado de volta ao provedor, no campo em que veio.
    pub devolver_raciocinio: bool,
    /// Modo rápido ou de prioridade (F37.25), quando o provedor oferece ([`aceita_rapido`]).
    /// Custa mais por token.
    pub rapido: bool,
}

/// O provedor e o modelo têm modo rápido/prioridade que o zylos sabe pedir (F37.25):
/// a Anthropic (`speed: "fast"`, nos Claude que oferecem) e a OpenAI
/// (`service_tier: "priority"`). Compatíveis ficam de fora: campo novo pode ser recusado.
pub fn aceita_rapido(provedor: &str, modelo: &str) -> bool {
    let m = modelo.to_ascii_lowercase();
    match provedor {
        "anthropic" => ["claude-opus-5-5", "claude-fable-5-2", "claude-mythos-5-2"]
            .iter()
            .any(|p| m.starts_with(p)),
        "openai" => {
            m.starts_with("gpt-")
                || ["o1", "o3", "o4"].iter().any(|p| {
                    m.strip_prefix(p)
                        .is_some_and(|r| r.is_empty() || r.starts_with('-'))
                })
        }
        _ => false,
    }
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
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto.as_str()),
            Parte::Imagem { .. } => Some("[imagem]"),
            Parte::Raciocinio { .. } => None,
            // Bloco desconhecido não é texto: não entra na conversa em texto.
            Parte::Bloco { .. } => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn partes_openai(partes: &[Parte]) -> Value {
    if !partes.iter().any(|p| matches!(p, Parte::Imagem { .. })) {
        return json!(texto_das_partes(partes));
    }
    Value::Array(
        partes
            .iter()
            .filter_map(|p| match p {
                Parte::Texto { texto } => Some(json!({"type": "text", "text": texto})),
                Parte::Imagem { mime, base64 } => Some(json!({
                    "type": "image_url",
                    "image_url": {"url": format!("data:{mime};base64,{base64}")}
                })),
                // O raciocínio não volta aos provedores OpenAI (alguns recusam o campo).
                Parte::Raciocinio { .. } => None,
                // Nem o bloco que o zylos não conhece: não há tradução para o formato
                // chat de complemento.
                Parte::Bloco { .. } => None,
            })
            .collect(),
    )
}

fn partes_anthropic(partes: &[Parte]) -> Vec<Value> {
    partes
        .iter()
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(json!({"type": "text", "text": texto})),
            Parte::Imagem { mime, base64 } => Some(json!({
                "type": "image",
                "source": {"type": "base64", "media_type": mime, "data": base64}
            })),
            // Desconhecido: volta com o mesmo conteúdo que veio.
            Parte::Bloco { bruto } => Some(bruto.clone()),
            // Volta como veio: a API confere a assinatura e descarta, sem cobrar, o bloco que
            // o modelo atual não lê (outro modelo). Sem assinatura (veio de um provedor
            // OpenAI) não há o que devolver.
            Parte::Raciocinio {
                cifrado: Some(c), ..
            } => Some(json!({"type": "redacted_thinking", "data": c})),
            Parte::Raciocinio {
                texto,
                assinatura: Some(a),
                ..
            } => Some(json!({"type": "thinking", "thinking": texto, "signature": a})),
            Parte::Raciocinio { .. } => None,
        })
        .collect()
}

/// Imagens de resultados de ferramenta à espera de sair numa mensagem `user` (OpenAI).
fn soltar_imagens(msgs: &mut Vec<Value>, pendentes: &mut Vec<Value>) {
    if !pendentes.is_empty() {
        msgs.push(json!({"role": "user", "content": std::mem::take(pendentes)}));
    }
}

fn campo_raciocinio<'a>(
    partes: &'a [Parte],
    provedor: &str,
    modelo: &str,
) -> Option<(&'a str, &'a str)> {
    partes.iter().find_map(|parte| match parte {
        Parte::Raciocinio {
            texto,
            origem: Some(o),
            ..
        } if o.provedor == provedor
            && o.modelo == modelo
            && matches!(o.campo.as_str(), "reasoning_content" | "reasoning") =>
        {
            Some((o.campo.as_str(), texto.as_str()))
        }
        _ => None,
    })
}
pub fn tem_raciocinio_a_devolver(mensagens: &[Mensagem], provedor: &str, modelo: &str) -> bool {
    mensagens.iter().any(|m| match m {
        Mensagem::Assistente { partes, .. } => campo_raciocinio(partes, provedor, modelo).is_some(),
        _ => false,
    })
}

fn corpo_openai(p: &PedidoConversa<'_>) -> Value {
    let ficha = crate::ficha_modelo::do_provedor(p.provedor, p.modelo);
    // A DeepSeek recusa (400) o pedido com ferramentas em que o raciocínio não volta.
    let devolver_raciocinio =
        !p.ferramentas.is_empty() && ficha.is_some_and(|f| f.devolver_raciocinio);
    let mut msgs = Vec::new();
    if !p.sistema.trim().is_empty() {
        msgs.push(json!({"role": "system", "content": p.sistema}));
    }
    // O papel `tool` do Chat Completions só leva texto: as imagens de um resultado (quadros de
    // vídeo, capturas de tela) iam embora como "[imagem]" e o modelo inventava o que havia
    // nelas (aceite com modelo real). Elas saem numa mensagem `user` logo depois da última
    // `tool` da sequência, nunca entre duas `tool`.
    let mut imagens: Vec<Value> = Vec::new();
    for m in p.mensagens {
        if !matches!(m, Mensagem::ResultadoFerramenta { .. }) {
            soltar_imagens(&mut msgs, &mut imagens);
        }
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
                if p.devolver_raciocinio {
                    if let Some((campo, texto)) =
                        campo_raciocinio(partes, &p.provedor.nome, p.modelo)
                    {
                        a[campo] = json!(texto);
                    }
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
                if devolver_raciocinio && a.get("reasoning_content").is_none() {
                    // Só o raciocínio deste provedor e modelo (ou sem origem gravada): o de
                    // outro modelo, depois de uma troca, não volta (origem do #511).
                    let raciocinio: Vec<&str> = partes
                        .iter()
                        .filter_map(|parte| match parte {
                            Parte::Raciocinio { texto, origem, .. }
                                if origem.as_ref().is_none_or(|o| {
                                    o.provedor == p.provedor.nome && o.modelo == p.modelo
                                }) =>
                            {
                                Some(texto.as_str())
                            }
                            _ => None,
                        })
                        .collect();
                    if !raciocinio.is_empty() {
                        a["reasoning_content"] = json!(raciocinio.join("\n"));
                    }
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
                if partes.iter().any(|x| matches!(x, Parte::Imagem { .. })) {
                    imagens.push(json!({
                        "type": "text",
                        "text": format!("Imagens do resultado de {id_chamada}:")
                    }));
                    if let Value::Array(itens) = partes_openai(partes) {
                        imagens.extend(itens.into_iter().filter(|i| i["type"] == "image_url"));
                    }
                }
            }
        }
    }
    soltar_imagens(&mut msgs, &mut imagens);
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
        let (campo, teto) = ficha.map_or(("max_tokens", m), |f| {
            (f.campo_saida.nome(), f.saida_maxima)
        });
        corpo[campo] = json!(m.min(teto));
    }
    match p.raciocinio {
        // Os modelos de raciocínio da OpenAI recusam temperatura: com nível, ela sai.
        Some(n) => corpo["reasoning_effort"] = json!(n.esforco_openai()),
        None => {
            if let Some(t) = p.temperatura {
                corpo["temperature"] = json!(t);
            }
        }
    }
    if p.rapido && aceita_rapido(&p.provedor.nome, p.modelo) {
        corpo["service_tier"] = json!("priority");
    }
    // F37.7: só a OpenAI aceita `prompt_cache_key` (compatíveis podem recusar campo novo).
    if p.provedor.nome == "openai" {
        let chave = format!(
            "zylos-{:016x}",
            fnv1a(&format!("{}\n{}", p.modelo, p.sistema))
        );
        crate::cache::ajustar_openai(&mut corpo, &chave, config_cache());
    }
    corpo
}

/// A config do cache de prompt (F37.7), lida do ambiente.
fn config_cache() -> crate::cache::ConfigCache {
    crate::cache::ConfigCache::do_ambiente(&|k| std::env::var(k).ok())
}

/// Hash curto e estável (FNV-1a de 64 bits) para a chave de cache da OpenAI.
fn fnv1a(t: &str) -> u64 {
    t.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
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
                // Só raciocínio sem assinatura (veio de um provedor OpenAI) não deixa nada:
                // mensagem vazia a Anthropic recusa.
                if !blocos.is_empty() {
                    empurrar("assistant", blocos);
                }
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
    // A Anthropic recusa raciocínio com ferramenta obrigatória (sondagem, saída estruturada):
    // nessas chamadas o nível fica de fora.
    let forcada = matches!(
        p.escolha,
        EscolhaFerramenta::Obrigatoria | EscolhaFerramenta::Especifica(_)
    ) && !p.ferramentas.is_empty();
    // Modelo que não é Claude no protocolo da Anthropic: não se sabe se pensa, sai sem nível.
    let pedido_raciocinio = p
        .raciocinio
        .filter(|_| !forcada)
        .and_then(|n| jeito_anthropic(p.modelo).map(|j| (n, j)));
    match pedido_raciocinio {
        None => {
            if let Some(t) = p.temperatura {
                corpo["temperature"] = json!(t);
            }
        }
        // Com raciocínio, a temperatura sai (os modelos novos recusam; os antigos exigem 1).
        Some((n, jeito)) => match jeito {
            JeitoAnthropic::Adaptativo => {
                corpo["thinking"] = json!({"type": "adaptive", "display": "summarized"});
                corpo["output_config"] = json!({"effort": n.esforco_anthropic(p.modelo)});
                if p.max_tokens.is_none() {
                    corpo["max_tokens"] = json!(MAX_TOKENS_COM_RACIOCINIO);
                }
            }
            JeitoAnthropic::Orcamento => {
                let orcamento = n.orcamento_anthropic();
                corpo["thinking"] = json!({"type": "enabled", "budget_tokens": orcamento});
                let pedido = p.max_tokens.unwrap_or(MAX_TOKENS_ANTHROPIC);
                corpo["max_tokens"] = json!(pedido.max(orcamento + MAX_TOKENS_ANTHROPIC));
            }
        },
    }
    if let (Some(f), Some(m)) = (
        crate::ficha_modelo::do_provedor(p.provedor, p.modelo),
        corpo["max_tokens"].as_u64(),
    ) {
        corpo["max_tokens"] = json!(m.min(u64::from(f.saida_maxima)));
    }
    if p.rapido && aceita_rapido(&p.provedor.nome, p.modelo) {
        corpo["speed"] = json!("fast");
    }
    // F37.7: marca também o fim da conversa e aplica o tempo de vida do cache.
    crate::cache::ajustar_anthropic(&mut corpo, config_cache());
    corpo
}

/// `max_tokens` padrão quando há raciocínio nos modelos novos: o pensamento conta dentro
/// dele, e 4096 cortaria a resposta no meio.
pub const MAX_TOKENS_COM_RACIOCINIO: u32 = 16_000;

/// Monta caminho, cabeçalhos e corpo (separado para os testes).
pub fn montar_conversa(p: &PedidoConversa<'_>) -> Result<(String, HeaderMap, Value), ErroProvedor> {
    let mut cab = HeaderMap::new();
    cab.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    por_chave(&mut cab, p.provedor, p.chave)?;
    match p.provedor.lingua {
        Lingua::AgenteCli | Lingua::AgenteAcp => Err(crate::linguas::nao_http()),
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
            // F37.7: a validade de 1h do cache pede o cabeçalho beta (sem ele, a API recusa).
            let c = config_cache();
            if c.ligado && c.ttl == crate::cache::Ttl::UmaHora {
                cab.insert(
                    "anthropic-beta",
                    HeaderValue::from_static(crate::cache::BETA_TTL_LONGO),
                );
            }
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
        Lingua::AgenteCli | Lingua::AgenteAcp => Err(crate::linguas::nao_http()),
        Lingua::OpenaiChat => {
            let escolha = &v["choices"][0];
            let msg = &escolha["message"];
            if !msg.is_object() {
                return Err(estranha("a resposta não tem choices[0].message"));
            }
            let mut partes = Vec::new();
            // Raciocínio em campo próprio (DeepSeek e vLLM: `reasoning_content`; OpenRouter
            // e Ollama: `reasoning`) ou entre <think> no começo do texto.
            let campo = msg["reasoning_content"]
                .as_str()
                .filter(|r| !r.trim().is_empty())
                .map(|r| ("reasoning_content", r.to_string()))
                .or_else(|| {
                    msg["reasoning"]
                        .as_str()
                        .filter(|r| !r.trim().is_empty())
                        .map(|r| ("reasoning", r.to_string()))
                });
            let (think, texto) = separar_think(msg["content"].as_str().unwrap_or(""));
            if let Some((nome_campo, r)) = campo {
                partes.push(Parte::Raciocinio {
                    texto: r,
                    assinatura: None,
                    cifrado: None,
                    origem: Some(OrigemRaciocinio {
                        provedor: String::new(),
                        modelo: String::new(),
                        campo: nome_campo.into(),
                    }),
                });
            } else if let Some(r) = think {
                partes.push(Parte::Raciocinio {
                    texto: r,
                    assinatura: None,
                    cifrado: None,
                    origem: None,
                });
            }
            if !texto.is_empty() {
                partes.push(Parte::texto(texto));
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
                        // F39.13: JSON quebrado (cerca markdown, vírgula sobrando, corte no meio)
                        // é consertado; o que não tem conserto vai como está e o agente devolve
                        // o erro ao modelo.
                        crate::falhas::reparar_json(bruto).unwrap_or_else(
                            || json!({ crate::falhas::ARGUMENTOS_INVALIDOS: bruto }),
                        )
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
                Some(crate::travada::MOTIVO) => MotivoParada::TextoRepetido,
                _ if !chamadas.is_empty() => MotivoParada::Ferramenta,
                None => MotivoParada::Fim,
                Some(_) => MotivoParada::Outro,
            };
            let u = &v["usage"];
            let uso = u.is_object().then(|| UsoConversa {
                entrada: numero(&u["prompt_tokens"])
                    .saturating_sub(numero(&u["prompt_tokens_details"]["cached_tokens"])),
                saida: numero(&u["completion_tokens"]),
                cache_lido: numero(&u["prompt_tokens_details"]["cached_tokens"]),
                // O formato OpenAI não informa escrita de cache (não cobra à parte).
                cache_escrito: 0,
                rapido: matches!(v["service_tier"].as_str(), Some("priority" | "fast")),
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
                    Some("thinking") => partes.push(Parte::Raciocinio {
                        texto: b["thinking"].as_str().unwrap_or("").to_string(),
                        assinatura: b["signature"].as_str().map(str::to_string),
                        cifrado: None,
                        origem: None,
                    }),
                    Some("redacted_thinking") => partes.push(Parte::Raciocinio {
                        texto: String::new(),
                        assinatura: None,
                        cifrado: b["data"].as_str().map(str::to_string),
                        origem: None,
                    }),
                    // Com chave interna do `serde_json`, o bloco gravado não se releria.
                    Some(tipo) if crate::falhas::tem_chave_interna(b) => {
                        tracing::warn!(tipo, "bloco da Anthropic com chave reservada descartado");
                    }
                    // Tipo que o zylos não conhece (tipo novo da API, ferramenta do
                    // servidor etc.): fica guardado como veio, para voltar igual ao
                    // provedor. Não é texto da resposta.
                    Some(tipo) => {
                        tracing::debug!(tipo, "bloco desconhecido da Anthropic guardado como veio");
                        partes.push(Parte::Bloco { bruto: b.clone() });
                    }
                    // Bloco sem `type` não dá para reconhecer nem para devolver.
                    None => {}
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
                rapido: u["speed"].as_str() == Some("fast"),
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

/// Quantas vezes o prazo normal vale para uma resposta em stream: 10 min com os 2 de fábrica,
/// como nos SDKs oficiais.
const FATOR_STREAM: u32 = 5;

/// O prazo em stream, sem passar de 10 min, a menos que o pedido já peça mais.
fn prazo_em_stream(prazo: Duration) -> Duration {
    prazo
        .saturating_mul(FATOR_STREAM)
        .min(Duration::from_secs(600))
        .max(prazo)
}

/// Uma volta da conversa com o provedor.
pub async fn conversar(
    cliente: &reqwest::Client,
    p: PedidoConversa<'_>,
) -> Result<RespostaConversa, ErroProvedor> {
    let (url, cab, mut corpo) = montar_conversa(&p)?;
    // Stream só onde a ficha diz que aceita: atrás do Cloudflare, resposta sem stream que
    // passa de ~100 s cai com 502 (ver `crate::sse`).
    let em_stream =
        p.provedor.lingua == Lingua::OpenaiChat && p.provedor.suporta_streaming == Some(true);
    if em_stream {
        corpo["stream"] = json!(true);
        corpo["stream_options"] = json!({"include_usage": true});
    }
    // O prazo cobre a resposta inteira. Em stream o servidor segue mandando enquanto escreve, e
    // cortar em 2 min perdia resposta longa ou de serviço lento (F80.9).
    let tempo_limite = if em_stream {
        prazo_em_stream(p.tempo_limite)
    } else {
        p.tempo_limite
    };
    let cliente = cliente_da_ficha(cliente, p.provedor).await?;
    // F54.3: o recibo de saída é gravado antes de o pedido sair; sem recibo, não sai.
    let bytes = serde_json::to_vec(&corpo).map_err(|e| estranha(e.to_string()))?;
    let destino = Destino::de_url(TipoDestino::ProvedorIa, &url);
    let consentimento = Consentimento::Configuracao {
        chave: format!("provedor:{}", p.provedor.nome),
    };
    if let Err(e) = recibo::registrar(&destino, &bytes, consentimento.clone()) {
        return Err(ErroProvedor::Recusou {
            status: 0,
            trecho: format!("saída bloqueada antes do envio: {e:?}"),
            espera_s: None,
            repetir: None,
        });
    }
    // Exatamente os bytes do recibo (o cabeçalho JSON já vem de `montar_conversa`).
    // Um 307/308 dentro da GhostCLI é seguido com recibo novo para o novo destino.
    let mut resp = crate::redirecionamento::enviar(
        &cliente,
        crate::redirecionamento::Envio {
            metodo: reqwest::Method::POST,
            url: &url,
            cab,
            corpo: Some(bytes),
            tempo_limite,
            consentimento,
        },
        |trecho| ErroProvedor::Recusou {
            status: 0,
            trecho,
            espera_s: None,
            repetir: None,
        },
        |e| erro_de_rede_com(e, p.chave, tempo_limite),
    )
    .await?;
    let status = resp.status();
    let espera_s = crate::espera::espera_s(resp.headers());
    // 63.2: a cota que sobrou, para o freio da evolução.
    crate::limites::anotar(&p.provedor.nome, resp.headers());
    let cab_resp = resp.headers().clone();
    let parar_repeticao = crate::travada::ligada();
    let mut vigia = crate::travada::Vigia::default();
    let lido = crate::corpo::ler_resposta_ate(&mut resp, status.is_success(), |pedaco| {
        em_stream && parar_repeticao && vigia.pedaco(pedaco)
    })
    .await;
    let texto = match lido {
        Ok((t, false)) => t,
        Ok((mut t, true)) => {
            // Largar a resposta fecha a ligação, e o provedor para de escrever.
            drop(resp);
            crate::travada::fechar(&mut t);
            t
        }
        Err(crate::corpo::Falha::Rede(e)) => {
            return Err(erro_de_rede_com(e, p.chave, tempo_limite))
        }
        Err(crate::corpo::Falha::Grande(mb)) => return Err(crate::corpo::grande_demais(mb)),
    };
    if !status.is_success() {
        return Err(ErroProvedor::Recusou {
            status: status.as_u16(),
            trecho: crate::falhas::trecho_com_pedido(&texto, p.chave, &cab_resp),
            espera_s: espera_s.or(crate::espera::espera_s_com_texto(
                &cab_resp,
                status.as_u16(),
                &texto,
            )),
            repetir: crate::espera::repetir_dito(&cab_resp),
        });
    }
    // A chave nunca sai: tirada do texto antes de qualquer leitura.
    let limpo = sem_chave(&texto, p.chave);
    // Em stream o corpo é SSE; se o provedor ignorar o pedido e mandar JSON, lê como sempre.
    let v: Value = match serde_json::from_str(&limpo) {
        Ok(v) => v,
        Err(_) if em_stream => {
            let mut v = crate::sse::juntar_sse_openai(&limpo).map_err(estranha)?;
            crate::sse::estimar_uso_se_faltar(&corpo, &mut v);
            v
        }
        Err(_) => return Err(estranha("a resposta do provedor não é JSON")),
    };
    let mut resposta = extrair_conversa(p.provedor.lingua, &v)?;
    // Sem stream não dá para parar antes, mas a resposta que bateu no limite repetindo também
    // não é "continue de onde parou".
    if parar_repeticao
        && resposta.motivo_parada == MotivoParada::LimiteTokens
        && resposta.chamadas.is_empty()
        && resposta.partes.iter().any(|p| match p {
            Parte::Texto { texto } | Parte::Raciocinio { texto, .. } => {
                crate::travada::texto_travado(texto)
            }
            _ => false,
        })
    {
        resposta.motivo_parada = MotivoParada::TextoRepetido;
    }
    carimbar_origem(&mut resposta, &p.provedor.nome, p.modelo);
    Ok(resposta)
}
fn carimbar_origem(resposta: &mut RespostaConversa, provedor: &str, modelo: &str) {
    for parte in &mut resposta.partes {
        if let Parte::Raciocinio {
            origem: Some(origem),
            ..
        } = parte
        {
            origem.provedor = provedor.into();
            origem.modelo = modelo.into();
        }
    }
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
            raciocinio: None,
            rapido: false,
            devolver_raciocinio: false,
        }
    }

    /// F39.15: sem rede, o pedido já sai com o campo, o teto e o raciocínio que o modelo exige.
    #[test]
    fn o_corpo_segue_a_ficha_do_modelo() {
        let chave = tests_segredo("k");
        let msgs = vec![
            Mensagem::usuario("oi"),
            Mensagem::Assistente {
                partes: vec![Parte::Raciocinio {
                    texto: "pensei".into(),
                    assinatura: None,
                    cifrado: None,
                    origem: None,
                }],
                chamadas: vec![],
            },
        ];
        let corpo = |host: &str, modelo: &str, f: &[DefinicaoFerramenta]| {
            let p = Provedor::novo("p", Lingua::OpenaiChat, &format!("https://{host}/v1"), None);
            corpo_openai(&PedidoConversa {
                modelo,
                max_tokens: Some(500_000),
                ..pedido(&p, &chave, &msgs, f)
            })
        };
        let openai = corpo("api.openai.com", "gpt-5.4", &ferramentas());
        assert_eq!(openai["max_completion_tokens"], 128_000);
        assert!(openai.get("max_tokens").is_none());
        let deepseek = corpo("api.deepseek.com", "deepseek-flash", &ferramentas());
        assert_eq!(deepseek["max_tokens"], 384_000);
        assert_eq!(deepseek["messages"][2]["reasoning_content"], "pensei");
        let sem_ferramentas = corpo("api.deepseek.com", "deepseek-flash", &[]);
        assert!(!sem_ferramentas.to_string().contains("reasoning_content"));
        let desconhecido = corpo("exemplo.invalid", "m", &ferramentas());
        assert_eq!(desconhecido["max_tokens"], 500_000);
    }

    /// Junção do lote 75: o raciocínio gravado de outro modelo (troca no meio da conversa)
    /// não volta pela ficha da DeepSeek.
    #[test]
    fn raciocinio_de_outro_modelo_nao_volta_pela_ficha() {
        let chave = tests_segredo("k");
        let msgs = vec![
            Mensagem::usuario("oi"),
            Mensagem::Assistente {
                partes: vec![Parte::Raciocinio {
                    texto: "pensei em outro".into(),
                    assinatura: None,
                    cifrado: None,
                    origem: Some(OrigemRaciocinio {
                        provedor: "outro".into(),
                        modelo: "outro-modelo".into(),
                        campo: "reasoning_content".into(),
                    }),
                }],
                chamadas: vec![],
            },
        ];
        let f = ferramentas();
        let p = Provedor::novo("p", Lingua::OpenaiChat, "https://api.deepseek.com/v1", None);
        let corpo = corpo_openai(&PedidoConversa {
            modelo: "deepseek-flash",
            ..pedido(&p, &chave, &msgs, &f)
        });
        assert!(!corpo.to_string().contains("pensei em outro"), "{corpo}");
    }

    /// Um provedor que leva `demora` para acabar de responder.
    async fn provedor_lento(demora: Duration) -> String {
        let app = axum::Router::new().fallback(move || async move {
            tokio::time::sleep(demora).await;
            json!({"choices": [{"message": {"content": "oi"}, "finish_reason": "stop"}]})
                .to_string()
        });
        let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endereco = ouvinte.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(ouvinte, app).await.unwrap() });
        format!("http://{endereco}/v1")
    }

    #[tokio::test]
    async fn stream_tem_prazo_maior_que_o_pedido_comum() {
        let mut p = prov(Lingua::OpenaiChat);
        p.endereco = provedor_lento(Duration::from_millis(600)).await;
        let (c, m) = (tests_segredo("k"), conversa());
        let cliente = reqwest::Client::new();
        let mut pedir = pedido(&p, &c, &m, &[]);
        pedir.tempo_limite = Duration::from_millis(300);
        let sem_stream = conversar(&cliente, pedir).await;
        assert!(
            matches!(sem_stream, Err(ErroProvedor::TempoEsgotado { .. })),
            "{sem_stream:?}"
        );
        p.suporta_streaming = Some(true);
        let mut pedir = pedido(&p, &c, &m, &[]);
        pedir.tempo_limite = Duration::from_millis(300);
        let r = conversar(&cliente, pedir).await.unwrap();
        assert_eq!(r.texto(), "oi");
    }

    /// F109.1: o provedor repete para sempre; o zylos fecha a ligação e diz por quê.
    #[tokio::test]
    async fn stream_que_repete_e_interrompido() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endereco = ouvinte.local_addr().unwrap();
        let servidor = tokio::spawn(async move {
            let (mut s, _) = ouvinte.accept().await.unwrap();
            let _ = s.read(&mut [0u8; 65536]).await;
            let _ = s
                .write_all(b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\n\r\n")
                .await;
            let pedaco = json!({"choices": [{"index": 0, "delta":
                {"content": "Vou conferir a função mais uma vez, com atenção. "}}]});
            // Só acaba quando quem lê fecha a ligação.
            while s
                .write_all(format!("data: {pedaco}\n\n").as_bytes())
                .await
                .is_ok()
            {}
        });
        let mut p = prov(Lingua::OpenaiChat);
        p.endereco = format!("http://{endereco}/v1");
        p.suporta_streaming = Some(true);
        let (c, m) = (tests_segredo("k"), conversa());
        let mut pedir = pedido(&p, &c, &m, &[]);
        pedir.tempo_limite = Duration::from_secs(20);
        let r = conversar(&reqwest::Client::new(), pedir).await.unwrap();
        assert_eq!(r.motivo_parada, MotivoParada::TextoRepetido);
        assert!(r.texto().starts_with("Vou conferir"));
        assert!(r.uso.unwrap().saida > 0, "o gasto continua contado");
        tokio::time::timeout(Duration::from_secs(10), servidor)
            .await
            .expect("a ligação devia ter sido fechada")
            .unwrap();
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

    /// Aceite com modelo real: os quadros de `video.quadros` saíam como "[imagem]" no papel
    /// `tool` e o modelo inventava as cores. Agora vão numa mensagem `user` depois das `tool`.
    #[test]
    fn openai_imagens_de_resultado_vao_depois_das_tools() {
        let p = prov(Lingua::OpenaiChat);
        let c = tests_segredo("sk-x");
        let chamada = |id: &str| ChamadaFerramenta {
            id: id.into(),
            nome: "video.quadros".into(),
            argumentos: json!({}),
        };
        let m = vec![
            Mensagem::usuario("que cor tem o vídeo?"),
            Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![chamada("c1"), chamada("c2")],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "c1".into(),
                partes: vec![
                    Parte::texto("[00:00:00.000]"),
                    Parte::Imagem {
                        mime: "image/png".into(),
                        base64: "AAAA".into(),
                    },
                ],
                erro: false,
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "c2".into(),
                partes: vec![Parte::texto("sem quadro")],
                erro: false,
            },
            Mensagem::usuario("e então?"),
        ];
        let f = ferramentas();
        let (_, _, corpo) = montar_conversa(&pedido(&p, &c, &m, &f)).unwrap();
        let msgs = corpo["messages"].as_array().unwrap();
        let papeis: Vec<&str> = msgs.iter().filter_map(|x| x["role"].as_str()).collect();
        assert_eq!(
            papeis,
            [
                "system",
                "user",
                "assistant",
                "tool",
                "tool",
                "user",
                "user"
            ]
        );
        assert_eq!(msgs[3]["content"], "[00:00:00.000]\n[imagem]");
        let imagens = msgs[5]["content"].as_array().unwrap();
        assert_eq!(imagens[0]["text"], "Imagens do resultado de c1:");
        assert_eq!(imagens[1]["image_url"]["url"], "data:image/png;base64,AAAA");
        assert_eq!(imagens.len(), 2);
        assert_eq!(msgs[6]["content"], "e então?");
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
        assert_eq!((u.entrada, u.saida, u.cache_lido), (7, 5, 3));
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

    /// F37.25: o modo rápido só sai para a Anthropic e a OpenAI, nos modelos que o têm, e a
    /// resposta diz se ele foi usado.
    #[test]
    fn modo_rapido_so_onde_o_provedor_oferece() {
        assert!(aceita_rapido("anthropic", "claude-opus-5-5"));
        assert!(!aceita_rapido("anthropic", "claude-haiku-5-5"));
        assert!(aceita_rapido("openai", "gpt-5.6"));
        assert!(!aceita_rapido("openrouter", "gpt-5.6"));
        assert!(aceita_rapido("openai", "o3-mini"));
        assert!(!aceita_rapido("openai", "omni-moderation-latest"));
        let c = tests_segredo("k");
        let m = conversa();
        let f = ferramentas();
        let pa = Provedor::novo(
            "anthropic",
            Lingua::AnthropicMessages,
            "https://exemplo.invalid/v1",
            Some("K"),
        );
        let mut ped = pedido(&pa, &c, &m, &f);
        ped.modelo = "claude-opus-5-5";
        ped.rapido = true;
        let (_, _, corpo) = montar_conversa(&ped).unwrap();
        assert_eq!(corpo["speed"], "fast");
        ped.modelo = "claude-haiku-5-5";
        let (_, _, corpo) = montar_conversa(&ped).unwrap();
        assert!(corpo.get("speed").is_none());
        let po = Provedor::novo(
            "openai",
            Lingua::OpenaiChat,
            "https://exemplo.invalid/v1",
            Some("K"),
        );
        let mut ped = pedido(&po, &c, &m, &f);
        ped.modelo = "gpt-5.6";
        ped.rapido = true;
        let (_, _, corpo) = montar_conversa(&ped).unwrap();
        assert_eq!(corpo["service_tier"], "priority");
        let px = prov(Lingua::OpenaiChat);
        let mut ped = pedido(&px, &c, &m, &f);
        ped.rapido = true;
        let (_, _, corpo) = montar_conversa(&ped).unwrap();
        assert!(corpo.get("service_tier").is_none());

        let r = extrair_conversa(
            Lingua::AnthropicMessages,
            &json!({"content": [{"type": "text", "text": "oi"}], "stop_reason": "end_turn",
                   "usage": {"input_tokens": 1, "output_tokens": 2, "speed": "fast"}}),
        )
        .unwrap();
        assert!(r.uso.unwrap().rapido);
        let r = extrair_conversa(
            Lingua::OpenaiChat,
            &json!({"choices": [{"message": {"content": "oi"}, "finish_reason": "stop"}],
                   "service_tier": "default", "usage": {"prompt_tokens": 1, "completion_tokens": 1}}),
        )
        .unwrap();
        assert!(!r.uso.unwrap().rapido);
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

    /// F37.24: o nível vira `thinking` + `effort` nos modelos novos e orçamento nos antigos;
    /// a temperatura sai; na OpenAI vira `reasoning_effort`.
    #[test]
    fn raciocinio_traduzido_por_provedor_e_modelo() {
        use crate::raciocinio::NivelRaciocinio as N;
        let c = tests_segredo("k");
        let m = conversa();
        let f = ferramentas();
        let pa = prov(Lingua::AnthropicMessages);
        let mut ped = pedido(&pa, &c, &m, &f);
        ped.modelo = "claude-opus-5-5";
        ped.temperatura = Some(0.2);
        ped.raciocinio = Some(N::MuitoAlto);
        let (_, _, corpo) = montar_conversa(&ped).unwrap();
        assert_eq!(corpo["thinking"]["type"], "adaptive");
        assert_eq!(corpo["thinking"]["display"], "summarized");
        assert_eq!(corpo["output_config"]["effort"], "xhigh");
        assert_eq!(corpo["max_tokens"], MAX_TOKENS_COM_RACIOCINIO);
        assert!(corpo.get("temperature").is_none());

        ped.modelo = "claude-haiku-4-5";
        ped.raciocinio = Some(N::Baixo);
        let (_, _, corpo) = montar_conversa(&ped).unwrap();
        assert_eq!(corpo["thinking"]["type"], "enabled");
        assert_eq!(corpo["thinking"]["budget_tokens"], 2048);
        assert!(corpo["max_tokens"].as_u64().unwrap() > 2048);
        assert!(corpo.get("output_config").is_none());

        // Sem nível: o pedido de sempre (temperatura volta, sem thinking).
        ped.raciocinio = None;
        let (_, _, corpo) = montar_conversa(&ped).unwrap();
        assert!(corpo.get("thinking").is_none());
        assert_eq!(corpo["max_tokens"], MAX_TOKENS_ANTHROPIC);
        assert!(corpo.get("temperature").is_some());

        let po = prov(Lingua::OpenaiChat);
        let mut ped = pedido(&po, &c, &m, &f);
        ped.raciocinio = Some(N::Maximo);
        let (_, _, corpo) = montar_conversa(&ped).unwrap();
        assert_eq!(corpo["reasoning_effort"], "high");
        ped.raciocinio = None;
        let (_, _, corpo) = montar_conversa(&ped).unwrap();
        assert!(corpo.get("reasoning_effort").is_none());
    }

    /// O bloco que o zylos não conhece não se perde: fica na conversa (no meio, entre
    /// os outros), não é texto da resposta, não vai para a OpenAI e volta à Anthropic
    /// idêntico.
    #[test]
    fn bloco_desconhecido_da_anthropic_volta_como_veio() {
        let bruto =
            json!({"type": "server_tool_use", "id": "s1", "name": "web_search", "input": {}});
        let a = json!({
          "content": [
         {"type": "thinking", "thinking": "vou pesquisar", "signature": "s1"},
         {"type": "server_tool_use", "id": "s1", "name": "web_search", "input": {}},
          {"type": "text", "text": "achei"},
          {"type": "text", "text": ""}
        ],
          "stop_reason": "end_turn"
        });
        let r = extrair_conversa(Lingua::AnthropicMessages, &a).unwrap();
        assert_eq!(r.partes.len(), 3);
        assert!(matches!(&r.partes[0], Parte::Raciocinio { texto,.. } if texto == "vou pesquisar"));
        assert_eq!(
            &r.partes[1],
            &Parte::Bloco {
                bruto: bruto.clone()
            }
        );
        assert!(matches!(&r.partes[2], Parte::Texto { texto } if texto == "achei"));
        // Texto e raciocínio não trazem o bloco.
        assert_eq!(r.texto(), "achei");
        assert_eq!(r.raciocinio(), "vou pesquisar");
        // Anthropic: volta igual.
        let blocos = super::partes_anthropic(&r.partes);
        assert_eq!(blocos.len(), 3);
        assert_eq!(blocos[1], bruto);
        // OpenAI: nem como texto, nem como bloco de complemento.
        let s = super::texto_das_partes(&r.partes);
        assert_eq!(s, "achei");
        assert!(
            !s.contains("server_tool_use") && !s.contains("web_search"),
            "{s}"
        );
    }

    /// Um bloco com chave interna do `serde_json` deixaria a execução gravada sem releitura.
    #[test]
    fn bloco_desconhecido_com_chave_interna_fica_de_fora() {
        let a = json!({
            "content": [
                {"type": "server_tool_use", "id": "s1", "name": "web_search",
                 "input": {"q": "x", "$serde_json::private::RawValue": "{}"}},
                {"type": "text", "text": "achei"}
            ],
            "stop_reason": "end_turn"
        });
        let r = extrair_conversa(Lingua::AnthropicMessages, &a).unwrap();
        assert_eq!(r.partes, vec![Parte::texto("achei")]);
    }

    /// O raciocínio da Anthropic volta com a assinatura (exigido no meio do uso de
    /// ferramenta); o dos provedores OpenAI nunca volta.
    #[test]
    fn raciocinio_volta_assinado_so_para_a_anthropic() {
        let c = tests_segredo("k");
        let m = vec![
            Mensagem::usuario("oi"),
            Mensagem::Assistente {
                partes: vec![
                    Parte::Raciocinio {
                        texto: "penso".into(),
                        assinatura: Some("sig".into()),
                        cifrado: None,
                        origem: None,
                    },
                    Parte::Raciocinio {
                        texto: String::new(),
                        assinatura: None,
                        cifrado: Some("dado".into()),
                        origem: None,
                    },
                    Parte::Raciocinio {
                        texto: "sem assinatura".into(),
                        assinatura: None,
                        cifrado: None,
                        origem: None,
                    },
                    Parte::texto("olá"),
                ],
                chamadas: vec![],
            },
            Mensagem::usuario("e aí?"),
        ];
        let pa = prov(Lingua::AnthropicMessages);
        let (_, _, corpo) = montar_conversa(&pedido(&pa, &c, &m, &[])).unwrap();
        let blocos = corpo["messages"][1]["content"].as_array().unwrap();
        assert_eq!(blocos.len(), 3);
        assert_eq!(
            blocos[0],
            json!({"type": "thinking", "thinking": "penso", "signature": "sig"})
        );
        assert_eq!(
            blocos[1],
            json!({"type": "redacted_thinking", "data": "dado"})
        );
        assert_eq!(blocos[2]["type"], "text");
        let po = prov(Lingua::OpenaiChat);
        let (_, _, corpo) = montar_conversa(&pedido(&po, &c, &m, &[])).unwrap();
        let s = corpo["messages"].to_string();
        assert!(!s.contains("penso") && !s.contains("sem assinatura"), "{s}");
        assert_eq!(corpo["messages"][2]["content"], "olá");
    }

    #[test]
    fn extrai_raciocinio_das_duas_linguas() {
        let a = json!({
            "content": [
                {"type": "thinking", "thinking": "vou somar", "signature": "s1"},
                {"type": "redacted_thinking", "data": "xyz"},
                {"type": "text", "text": "4"}
            ],
            "stop_reason": "end_turn"
        });
        let r = extrair_conversa(Lingua::AnthropicMessages, &a).unwrap();
        assert_eq!(r.texto(), "4");
        assert_eq!(r.raciocinio(), "vou somar");
        assert!(matches!(&r.partes[0], Parte::Raciocinio { assinatura: Some(s), .. } if s == "s1"));
        assert!(matches!(&r.partes[1], Parte::Raciocinio { cifrado: Some(d), .. } if d == "xyz"));

        let o = json!({"choices": [{"message": {"content": "4", "reasoning_content": "2+2"}, "finish_reason": "stop"}]});
        let r = extrair_conversa(Lingua::OpenaiChat, &o).unwrap();
        assert_eq!((r.texto().as_str(), r.raciocinio().as_str()), ("4", "2+2"));
        let o = json!({"choices": [{"message": {"content": "4", "reasoning": "conta"}, "finish_reason": "stop"}]});
        assert_eq!(
            extrair_conversa(Lingua::OpenaiChat, &o)
                .unwrap()
                .raciocinio(),
            "conta"
        );
        let o = json!({"choices": [{"message": {"content": "<think>hmm</think>\n4"}, "finish_reason": "stop"}]});
        let r = extrair_conversa(Lingua::OpenaiChat, &o).unwrap();
        assert_eq!((r.texto().as_str(), r.raciocinio().as_str()), ("4", "hmm"));
        // Partes com raciocínio serializam e voltam iguais (a execução é guardada em disco).
        let s = serde_json::to_string(&r.partes).unwrap();
        let de: Vec<Parte> = serde_json::from_str(&s).unwrap();
        assert_eq!(de, r.partes);
    }

    #[test]
    fn raciocinio_sai_com_ferramenta_obrigatoria() {
        use crate::raciocinio::NivelRaciocinio as N;
        let c = tests_segredo("k");
        let m = conversa();
        let f = ferramentas();
        let pa = prov(Lingua::AnthropicMessages);
        let mut ped = pedido(&pa, &c, &m, &f);
        ped.modelo = "claude-opus-5-5";
        ped.raciocinio = Some(N::Alto);
        ped.escolha = EscolhaFerramenta::Obrigatoria;
        let (_, _, corpo) = montar_conversa(&ped).unwrap();
        assert!(corpo.get("thinking").is_none(), "{corpo}");
        // Assistente só com raciocínio sem assinatura some do pedido (não fica vazio).
        let m = vec![
            Mensagem::usuario("a"),
            Mensagem::Assistente {
                partes: vec![Parte::Raciocinio {
                    texto: "x".into(),
                    assinatura: None,
                    cifrado: None,
                    origem: None,
                }],
                chamadas: vec![],
            },
            Mensagem::usuario("b"),
        ];
        let (_, _, corpo) = montar_conversa(&pedido(&pa, &c, &m, &[])).unwrap();
        let msgs = corpo["messages"].as_array().unwrap();
        assert_eq!(msgs.len(), 1, "{corpo}");
        assert_eq!(msgs[0]["content"].as_array().unwrap().len(), 2);
    }
}
