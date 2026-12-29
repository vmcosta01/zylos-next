//! Cache de prompt de verdade (F37.7).
//!
//! A Anthropic aceita até 4 marcas `cache_control` por corpo: sistema, última
//! ferramenta, penúltima mensagem e última mensagem. Aqui ficam as funções
//! puras que montam a marca, ajustam o corpo pronto e calculam a taxa de
//! acerto para o relatório de custo. Sem rede.

use serde_json::{json, Value};

/// Cabeçalho `anthropic-beta` que libera a validade de 1h.
pub const BETA_TTL_LONGO: &str = "extended-cache-ttl-2025-04-11";

/// Tempo de vida da marca de cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ttl {
    CincoMinutos,
    UmaHora,
}

/// Configuração do cache, lida do ambiente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigCache {
    pub ligado: bool,
    pub ttl: Ttl,
}

impl Default for ConfigCache {
    fn default() -> Self {
        Self {
            ligado: true,
            ttl: Ttl::CincoMinutos,
        }
    }
}

impl ConfigCache {
    /// Lê `ZYLOS_CACHE` (`desligado` desliga tudo) e `ZYLOS_CACHE_TTL`
    /// (`5m` padrão, `1h`). Valores inválidos caem no padrão com um aviso.
    pub fn do_ambiente(get: &dyn Fn(&str) -> Option<String>) -> Self {
        let mut cfg = Self::default();

        if let Some(v) = get("ZYLOS_CACHE") {
            match v.trim().to_ascii_lowercase().as_str() {
                "desligado" | "off" | "0" => cfg.ligado = false,
                "ligado" | "on" | "1" => {}
                outro => {
                    eprintln!("ZYLOS_CACHE inválido ({outro:?}), usando padrão (ligado)");
                }
            }
        }

        if let Some(v) = get("ZYLOS_CACHE_TTL") {
            match v.trim().to_ascii_lowercase().as_str() {
                "5m" | "5min" => cfg.ttl = Ttl::CincoMinutos,
                "1h" => cfg.ttl = Ttl::UmaHora,
                outro => {
                    eprintln!("ZYLOS_CACHE_TTL inválido ({outro:?}), usando padrão (5m)");
                }
            }
        }

        cfg
    }
}

/// O objeto `cache_control` para a config; só inclui `"ttl"` quando for 1h
/// (o padrão de 5 minutos não precisa do campo).
pub fn controle(c: ConfigCache) -> Value {
    match c.ttl {
        Ttl::CincoMinutos => json!({"type": "ephemeral"}),
        Ttl::UmaHora => json!({"type": "ephemeral", "ttl": "1h"}),
    }
}

/// Conta quantas marcas `cache_control` existem no corpo inteiro.
pub fn contar_marcas(corpo: &Value) -> usize {
    match corpo {
        Value::Object(map) => {
            usize::from(map.contains_key("cache_control"))
                + map
                    .iter()
                    .filter(|(k, _)| k.as_str() != "cache_control")
                    .map(|(_, v)| contar_marcas(v))
                    .sum::<usize>()
        }
        Value::Array(itens) => itens.iter().map(contar_marcas).sum(),
        _ => 0,
    }
}

/// Põe (ou troca) a marca num objeto de bloco. Não conta de novo se já tinha.
fn marcar_bloco(bloco: &mut Value, marca: &Value) {
    if let Some(obj) = bloco.as_object_mut() {
        if obj.get("cache_control").is_none() {
            obj.insert("cache_control".into(), marca.clone());
        }
    }
}

/// Marca o último bloco marcável da última mensagem. Blocos de raciocínio
/// (`thinking`/`redacted_thinking`) não aceitam marca: pula para o bloco
/// anterior da mesma mensagem; se não houver, não marca nada.
fn marcar_ultima_mensagem(corpo: &mut Value, marca: &Value) -> bool {
    let msgs = match corpo.get_mut("messages").and_then(|m| m.as_array_mut()) {
        Some(m) if !m.is_empty() => m,
        _ => return false,
    };
    let ultima = match msgs.last_mut().and_then(|m| m.as_object_mut()) {
        Some(m) => m,
        None => return false,
    };
    // content pode ser string ou lista de blocos.
    match ultima.get_mut("content") {
        Some(Value::String(texto)) => {
            // Converte para a forma em blocos para poder marcar.
            let mut blocos = vec![json!({"type": "text", "text": texto.clone()})];
            marcar_bloco(&mut blocos[0], marca);
            ultima.insert("content".into(), Value::Array(blocos));
            true
        }
        Some(Value::Array(blocos)) => {
            // Procura de trás para frente o último bloco que não seja raciocínio.
            for b in blocos.iter_mut().rev() {
                let tipo = b.get("type").and_then(|t| t.as_str()).unwrap_or("");
                if tipo != "thinking" && tipo != "redacted_thinking" {
                    marcar_bloco(b, marca);
                    return true;
                }
            }
            false
        }
        _ => false,
    }
}

/// Ajusta um corpo pronto da Anthropic:
/// - troca as marcas existentes pela de `controle(c)` (aplica o ttl);
/// - marca o último bloco de conteúdo da última mensagem (respeitando o
///   máximo de 4 marcas no corpo inteiro);
/// - desligado: remove todas as marcas.
pub fn ajustar_anthropic(corpo: &mut Value, c: ConfigCache) {
    let marca = controle(c);

    if !c.ligado {
        // Remove todas as marcas, em qualquer profundidade.
        remover_marcas(corpo);
        return;
    }

    // 1) Aplica o ttl nas marcas já existentes.
    aplicar_ttl(corpo, &marca);

    // 2) Marca o fim da conversa, se ainda houver cota.
    if contar_marcas(corpo) < 4 {
        marcar_ultima_mensagem(corpo, &marca);
    }
}

/// Remove `cache_control` de todos os objetos na árvore.
fn remover_marcas(v: &mut Value) {
    match v {
        Value::Object(map) => {
            map.remove("cache_control");
            for (_, filho) in map.iter_mut() {
                remover_marcas(filho);
            }
        }
        Value::Array(itens) => {
            for item in itens.iter_mut() {
                remover_marcas(item);
            }
        }
        _ => {}
    }
}

/// Substitui o valor de `cache_control` existente pela marca da config.
fn aplicar_ttl(v: &mut Value, marca: &Value) {
    match v {
        Value::Object(map) => {
            if map.contains_key("cache_control") {
                map.insert("cache_control".into(), marca.clone());
            }
            for (_, filho) in map.iter_mut() {
                aplicar_ttl(filho, marca);
            }
        }
        Value::Array(itens) => {
            for item in itens.iter_mut() {
                aplicar_ttl(item, marca);
            }
        }
        _ => {}
    }
}

/// Deixa a chave só com [A-Za-z0-9_-] e no máximo 64 caracteres.
fn sanitizar(chave: &str) -> String {
    let limpo: String = chave
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
                ch
            } else {
                '-'
            }
        })
        .collect();
    limpo.chars().take(64).collect()
}

/// OpenAI e compatíveis: põe `"prompt_cache_key"` estável por execução,
/// ajudando o roteamento do cache. Desligado: remove o campo.
pub fn ajustar_openai(corpo: &mut Value, chave: &str, c: ConfigCache) {
    if let Some(obj) = corpo.as_object_mut() {
        if c.ligado {
            obj.insert("prompt_cache_key".into(), json!(sanitizar(chave)));
        } else {
            obj.remove("prompt_cache_key");
        }
    }
}

/// Fração da entrada que veio do cache: lido / (entrada + lido + escrito).
/// `None` quando o total é zero (nada a medir).
pub fn taxa_acerto(entrada: u64, cache_lido: u64, cache_escrito: u64) -> Option<f64> {
    let total = entrada
        .checked_add(cache_lido)?
        .checked_add(cache_escrito)?;
    if total == 0 {
        return None;
    }
    Some(cache_lido as f64 / total as f64)
}

// peça solta: o teste `cache_estavel` do agente confere que a parte fixa do pedido não varia
/// Pedaços de um texto que mudam de um início para outro e quebram o cache de prompt
/// quando estão na parte fixa (sistema, lista de ferramentas): datas, horas, caminhos de
/// pasta de usuário, UUIDs e números hexadecimais longos (F57.11). Devolve cada achado.
pub fn valores_variaveis(texto: &str) -> Vec<String> {
    static PADROES: std::sync::OnceLock<Vec<regex::Regex>> = std::sync::OnceLock::new();
    let padroes = PADROES.get_or_init(|| {
        [
            r"\b\d{4}-\d{2}-\d{2}(?:[T ]\d{2}:\d{2})?",
            r"\b\d{1,2}/\d{1,2}/\d{4}\b",
            r"\b\d{1,2}:\d{2}:\d{2}\b",
            r"(?i)\b[a-z]:\\users\\[^\\\s]+",
            r"(?:/home|/Users)/[A-Za-z0-9._-]+",
            r"(?i)\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b",
            r"\b[0-9a-f]{24,}\b",
        ]
        .iter()
        .filter_map(|p| regex::Regex::new(p).ok())
        .collect()
    });
    padroes
        .iter()
        .flat_map(|r| r.find_iter(texto).map(|m| m.as_str().to_string()))
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn acha_o_que_muda_entre_inicios() {
        let achados = valores_variaveis(
            "Hoje é 2026-12-12 14:03. Pasta C:\\Users\\ana\\proj e /home/bia/x; \
             id 3f2b1c4d-1111-2222-3333-444455556666; sha 0123456789abcdef0123456789; às 10:11:12",
        );
        assert_eq!(
            achados,
            [
                "2026-12-12 14:03",
                "10:11:12",
                "C:\\Users\\ana",
                "/home/bia",
                "3f2b1c4d-1111-2222-3333-444455556666",
                "0123456789abcdef0123456789",
            ]
        );
        // Versões, portas e números comuns não contam.
        assert!(valores_variaveis("zylos 1.0.0, porta 3000, limite 4096, 12/2026").is_empty());
    }

    fn corpo_exemplo(content: Value) -> Value {
        json!({
            "model": "claude",
            "system": [{"type": "text", "text": "sys", "cache_control": {"type": "ephemeral"}}],
            "tools": [
                {"name": "a", "input_schema": {}},
                {"name": "b", "input_schema": {}, "cache_control": {"type": "ephemeral"}}
            ],
            "messages": [
                {"role": "user", "content": content}
            ]
        })
    }

    #[test]
    fn ttl_do_ambiente() {
        let padrao = |_: &str| None;
        assert_eq!(ConfigCache::do_ambiente(&padrao), ConfigCache::default());

        let cinco = |k: &str| (k == "ZYLOS_CACHE_TTL").then(|| "5m".into());
        assert_eq!(ConfigCache::do_ambiente(&cinco).ttl, Ttl::CincoMinutos);

        let uma = |k: &str| (k == "ZYLOS_CACHE_TTL").then(|| "1h".into());
        assert_eq!(ConfigCache::do_ambiente(&uma).ttl, Ttl::UmaHora);

        let lixo = |k: &str| (k == "ZYLOS_CACHE_TTL").then(|| "2x".into());
        assert_eq!(ConfigCache::do_ambiente(&lixo).ttl, Ttl::CincoMinutos);

        let desligado = |k: &str| {
            if k == "ZYLOS_CACHE" {
                Some("desligado".into())
            } else {
                None
            }
        };
        assert!(!ConfigCache::do_ambiente(&desligado).ligado);
    }

    #[test]
    fn controle_inclui_ttl_somente_para_uma_hora() {
        assert_eq!(
            controle(ConfigCache::default()),
            json!({"type": "ephemeral"})
        );
        assert_eq!(
            controle(ConfigCache {
                ligado: true,
                ttl: Ttl::UmaHora
            }),
            json!({"type": "ephemeral", "ttl": "1h"})
        );
    }

    #[test]
    fn marca_ultima_mensagem_string() {
        let mut corpo = corpo_exemplo(json!("olá"));
        ajustar_anthropic(&mut corpo, ConfigCache::default());
        let blocos = corpo["messages"][0]["content"].as_array().unwrap();
        assert_eq!(blocos.len(), 1);
        assert_eq!(blocos[0]["type"], "text");
        assert_eq!(blocos[0]["cache_control"], json!({"type": "ephemeral"}));
        assert_eq!(contar_marcas(&corpo), 3);
    }

    #[test]
    fn marca_ultima_mensagem_lista() {
        let mut corpo = corpo_exemplo(json!([
            {"type": "text", "text": "a"},
            {"type": "text", "text": "b"}
        ]));
        ajustar_anthropic(&mut corpo, ConfigCache::default());
        let blocos = corpo["messages"][0]["content"].as_array().unwrap();
        assert!(blocos[0].get("cache_control").is_none());
        assert!(blocos[1].get("cache_control").is_some());
    }

    #[test]
    fn pula_thinking() {
        let mut corpo = corpo_exemplo(json!([
            {"type": "text", "text": "a"},
            {"type": "thinking", "thinking": "hm"},
            {"type": "redacted_thinking", "data": "x"}
        ]));
        ajustar_anthropic(&mut corpo, ConfigCache::default());
        let blocos = corpo["messages"][0]["content"].as_array().unwrap();
        assert!(blocos[0].get("cache_control").is_some());
        assert!(blocos[1].get("cache_control").is_none());
        assert!(blocos[2].get("cache_control").is_none());
    }

    #[test]
    fn so_thinking_nao_marca() {
        let mut corpo = corpo_exemplo(json!([
            {"type": "thinking", "thinking": "hm"}
        ]));
        ajustar_anthropic(&mut corpo, ConfigCache::default());
        let blocos = corpo["messages"][0]["content"].as_array().unwrap();
        assert!(blocos[0].get("cache_control").is_none());
    }

    #[test]
    fn nao_passa_de_quatro_marcas() {
        let mut corpo = corpo_exemplo(json!("olá"));
        // Já existem 2 (sistema + ferramenta); enche até 4 em outras partes.
        corpo["messages"].as_array_mut().unwrap().push(json!({
            "role": "user",
            "content": [
                {"type": "text", "text": "um", "cache_control": {"type": "ephemeral"}},
                {"type": "text", "text": "dois", "cache_control": {"type": "ephemeral"}}
            ]
        }));
        ajustar_anthropic(&mut corpo, ConfigCache::default());
        assert!(contar_marcas(&corpo) <= 4);
    }

    #[test]
    fn aplica_ttl_nas_marcas_existentes() {
        let mut corpo = corpo_exemplo(json!("olá"));
        ajustar_anthropic(
            &mut corpo,
            ConfigCache {
                ligado: true,
                ttl: Ttl::UmaHora,
            },
        );
        let marca = json!({"type": "ephemeral", "ttl": "1h"});
        assert_eq!(corpo["system"][0]["cache_control"], marca);
        assert_eq!(corpo["tools"][1]["cache_control"], marca);
        let blocos = corpo["messages"][0]["content"].as_array().unwrap();
        assert_eq!(blocos[0]["cache_control"], marca);
    }

    #[test]
    fn desligado_remove_todas_as_marcas() {
        let mut corpo = corpo_exemplo(json!("olá"));
        ajustar_anthropic(&mut corpo, ConfigCache::default());
        ajustar_anthropic(
            &mut corpo,
            ConfigCache {
                ligado: false,
                ttl: Ttl::UmaHora,
            },
        );
        assert_eq!(contar_marcas(&corpo), 0);
        // O conteúdo continua lá, só sem marca.
        assert_eq!(corpo["system"][0]["text"], "sys");
    }

    #[test]
    fn openai_sanitiza_chave() {
        let mut corpo = json!({"model": "gpt"});
        ajustar_openai(&mut corpo, "exec 01/02: id!", ConfigCache::default());
        assert_eq!(corpo["prompt_cache_key"], "exec-01-02--id-");
    }

    #[test]
    fn openai_chave_longa_corta_em_64() {
        let mut corpo = json!({});
        let chave = "a".repeat(100);
        ajustar_openai(&mut corpo, &chave, ConfigCache::default());
        assert_eq!(corpo["prompt_cache_key"].as_str().unwrap().len(), 64);
    }

    #[test]
    fn openai_desligado_remove() {
        let mut corpo = json!({"prompt_cache_key": "x"});
        ajustar_openai(
            &mut corpo,
            "y",
            ConfigCache {
                ligado: false,
                ttl: Ttl::CincoMinutos,
            },
        );
        assert!(corpo.get("prompt_cache_key").is_none());
    }

    #[test]
    fn taxa_de_acerto() {
        assert!(taxa_acerto(0, 0, 0).is_none());
        assert_eq!(taxa_acerto(100, 50, 50), Some(0.25));
        assert_eq!(taxa_acerto(0, 100, 0), Some(1.0));
    }

    #[test]
    fn contar_marcas_varredura() {
        let mut corpo = corpo_exemplo(json!("olá"));
        assert_eq!(contar_marcas(&corpo), 2);
        ajustar_anthropic(&mut corpo, ConfigCache::default());
        assert_eq!(contar_marcas(&corpo), 3);
    }
}
