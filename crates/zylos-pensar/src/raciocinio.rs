//! Nível de raciocínio (F37.24): quanto o modelo pensa antes de responder, de baixo a máximo,
//! traduzido para o que cada provedor entende.
//!
//! - **Anthropic, modelos novos** (4.6 em diante, família 5, Fable): `thinking: {type:
//!   "adaptive", display: "summarized"}` mais `output_config: {effort}`. Nesses modelos o
//!   orçamento fixo (`budget_tokens`) e a temperatura dão erro 400, então somem do pedido.
//! - **Anthropic, modelos antigos** (Haiku 4.5, Sonnet/Opus 4.5 e anteriores): `thinking:
//!   {type: "enabled", budget_tokens}` com `max_tokens` acima do orçamento.
//! - **OpenAI e compatíveis** (OpenRouter, DeepSeek, vLLM, Ollama, GhostCLI):
//!   `reasoning_effort` (`low`, `medium`, `high`). O raciocínio que volta em
//!   `reasoning_content`, `reasoning` ou entre `<think>` e `</think>` no começo do texto vira
//!   uma parte [`Parte::Raciocinio`](crate::conversa::Parte::Raciocinio).
//!
//! Sem nível escolhido (`None`), o pedido sai como sempre saiu: o padrão do provedor.

use serde::{Deserialize, Serialize};

/// De baixo a máximo. A ordem importa (`Baixo < Maximo`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NivelRaciocinio {
    /// Responde rápido, pensa pouco. Bom para conversa e tarefas simples.
    #[serde(alias = "low")]
    Baixo,
    #[serde(alias = "medium", alias = "médio")]
    Medio,
    #[serde(alias = "high")]
    Alto,
    /// Entre alto e máximo (o `xhigh` da Anthropic).
    #[serde(alias = "xhigh", alias = "muito-alto")]
    MuitoAlto,
    /// Pensa o quanto precisar. Mais caro e mais lento.
    #[serde(alias = "max", alias = "máximo")]
    Maximo,
}

impl NivelRaciocinio {
    pub const TODOS: [NivelRaciocinio; 5] = [
        NivelRaciocinio::Baixo,
        NivelRaciocinio::Medio,
        NivelRaciocinio::Alto,
        NivelRaciocinio::MuitoAlto,
        NivelRaciocinio::Maximo,
    ];

    /// Aceita o nome em português (com ou sem acento) ou o do provedor.
    pub fn de_texto(t: &str) -> Option<Self> {
        let t = t.trim().to_lowercase().replace([' ', '-'], "_");
        Some(match t.as_str() {
            "baixo" | "low" | "minimo" | "mínimo" | "minimal" => Self::Baixo,
            "medio" | "médio" | "medium" => Self::Medio,
            "alto" | "high" => Self::Alto,
            "muito_alto" | "xhigh" | "extra" => Self::MuitoAlto,
            "maximo" | "máximo" | "max" => Self::Maximo,
            _ => return None,
        })
    }

    /// Nome curto como vai no JSON e nos comandos (`muito_alto`).
    pub fn chave(self) -> &'static str {
        match self {
            Self::Baixo => "baixo",
            Self::Medio => "medio",
            Self::Alto => "alto",
            Self::MuitoAlto => "muito_alto",
            Self::Maximo => "maximo",
        }
    }

    /// Nome para a tela.
    pub fn rotulo(self) -> &'static str {
        match self {
            Self::Baixo => "baixo",
            Self::Medio => "médio",
            Self::Alto => "alto",
            Self::MuitoAlto => "muito alto",
            Self::Maximo => "máximo",
        }
    }

    /// `output_config.effort` da Anthropic. Os modelos 4.6 não têm `xhigh`: vira `max`.
    pub fn esforco_anthropic(self, modelo: &str) -> &'static str {
        match self {
            Self::Baixo => "low",
            Self::Medio => "medium",
            Self::Alto => "high",
            Self::MuitoAlto if sem_xhigh(modelo) => "max",
            Self::MuitoAlto => "xhigh",
            Self::Maximo => "max",
        }
    }

    /// Orçamento de pensamento (tokens) dos modelos Anthropic antigos. Mínimo da API: 1024.
    pub fn orcamento_anthropic(self) -> u32 {
        match self {
            Self::Baixo => 2_048,
            Self::Medio => 8_000,
            Self::Alto => 16_000,
            Self::MuitoAlto => 20_000,
            Self::Maximo => 27_000,
        }
    }

    /// `reasoning_effort` da OpenAI e compatíveis. Só há três degraus garantidos em todos.
    pub fn esforco_openai(self) -> &'static str {
        match self {
            Self::Baixo => "low",
            Self::Medio => "medium",
            Self::Alto | Self::MuitoAlto | Self::Maximo => "high",
        }
    }
}

/// O jeito de pedir raciocínio a um modelo da Anthropic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JeitoAnthropic {
    /// `thinking: {type: "adaptive"}` + `output_config.effort` (4.6 em diante).
    Adaptativo,
    /// `thinking: {type: "enabled", budget_tokens}` (Haiku 4.5 e anteriores).
    Orcamento,
}

/// Modelos Anthropic que só entendem o orçamento fixo. Nome Claude desconhecido = adaptativo
/// (os modelos novos usam esse jeito). Nome que não é Claude (outro modelo servido no
/// protocolo da Anthropic) = `None`: não se sabe se ele pensa, então o pedido sai sem.
pub fn jeito_anthropic(modelo: &str) -> Option<JeitoAnthropic> {
    let m = modelo.to_lowercase();
    // `claude-gpt-6.3-astra` (GhostCLI) é da OpenAI, apesar do prefixo.
    if !m.contains("claude") || m.contains("gpt") {
        return None;
    }
    let antigos = [
        "claude-3",
        "claude-haiku-4-5",
        "claude-sonnet-4-5",
        "claude-opus-4-5",
        "claude-opus-4-1",
        "claude-opus-4-0",
        "claude-sonnet-4-0",
        "claude-opus-4-2",
        "claude-sonnet-4-2",
    ];
    let base = m.rsplit('/').next().unwrap_or(&m);
    if antigos.iter().any(|a| base.starts_with(a))
        || base == "claude-opus-4"
        || base == "claude-sonnet-4"
    {
        Some(JeitoAnthropic::Orcamento)
    } else {
        Some(JeitoAnthropic::Adaptativo)
    }
}

fn sem_xhigh(modelo: &str) -> bool {
    let m = modelo.to_lowercase();
    m.contains("opus-4-6") || m.contains("sonnet-4-6")
}

/// Separa um `<think>…</think>` no começo do texto (Qwen, DeepSeek R1 e outros servidos sem
/// separar o raciocínio). Devolve (raciocínio, resto). Sem a marca, (None, texto inteiro).
pub fn separar_think(texto: &str) -> (Option<String>, String) {
    let t = texto.trim_start();
    let Some(depois) = t.strip_prefix("<think>") else {
        return separar_so_fechamento(texto).unwrap_or_else(|| (None, texto.to_string()));
    };
    match depois.find("</think>") {
        Some(fim) => {
            let pensado = depois[..fim].trim().to_string();
            let resto = depois[fim + "</think>".len()..].trim_start().to_string();
            ((!pensado.is_empty()).then_some(pensado), resto)
        }
        // Cortado no meio do pensamento (limite de tokens): tudo é raciocínio.
        None => {
            let pensado = depois.trim().to_string();
            ((!pensado.is_empty()).then_some(pensado), String::new())
        }
    }
}

/// Alguns servidores tiram o `<think>` de abertura e deixam só o `</think>`: o que vem antes
/// dele é raciocínio. Só vale quando não há `<think>` nenhum no texto.
fn separar_so_fechamento(texto: &str) -> Option<(Option<String>, String)> {
    if texto.contains("<think>") {
        return None;
    }
    let fim = texto.find("</think>")?;
    let pensado = texto[..fim].trim().to_string();
    let resto = texto[fim + "</think>".len()..].trim_start().to_string();
    Some(((!pensado.is_empty()).then_some(pensado), resto))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_nomes_em_portugues_e_do_provedor() {
        assert_eq!(
            NivelRaciocinio::de_texto("Máximo"),
            Some(NivelRaciocinio::Maximo)
        );
        assert_eq!(
            NivelRaciocinio::de_texto("muito alto"),
            Some(NivelRaciocinio::MuitoAlto)
        );
        assert_eq!(
            NivelRaciocinio::de_texto("xhigh"),
            Some(NivelRaciocinio::MuitoAlto)
        );
        assert_eq!(
            NivelRaciocinio::de_texto("médio"),
            Some(NivelRaciocinio::Medio)
        );
        assert_eq!(NivelRaciocinio::de_texto("enorme"), None);
        for n in NivelRaciocinio::TODOS {
            assert_eq!(NivelRaciocinio::de_texto(n.chave()), Some(n));
            let j = serde_json::to_value(n).unwrap();
            assert_eq!(j, n.chave());
        }
        let n: NivelRaciocinio = serde_json::from_str("\"high\"").unwrap();
        assert_eq!(n, NivelRaciocinio::Alto);
    }

    #[test]
    fn traduz_por_modelo() {
        use JeitoAnthropic::*;
        assert_eq!(jeito_anthropic("claude-opus-5-5"), Some(Adaptativo));
        assert_eq!(jeito_anthropic("claude-fable-5-2"), Some(Adaptativo));
        assert_eq!(jeito_anthropic("claude-sonnet-4-6"), Some(Adaptativo));
        assert_eq!(jeito_anthropic("claude-haiku-4-5"), Some(Orcamento));
        assert_eq!(
            jeito_anthropic("claude-sonnet-4-5-20250929"),
            Some(Orcamento)
        );
        assert_eq!(
            jeito_anthropic("anthropic/claude-3-7-sonnet"),
            Some(Orcamento)
        );
        assert_eq!(jeito_anthropic("minimax-m3"), None);
        assert_eq!(jeito_anthropic("claude-gpt-6.3-astra"), None);
        assert!(NivelRaciocinio::Maximo.orcamento_anthropic() + 4_096 <= 32_000);
        assert_eq!(
            NivelRaciocinio::MuitoAlto.esforco_anthropic("claude-opus-5-5"),
            "xhigh"
        );
        assert_eq!(
            NivelRaciocinio::MuitoAlto.esforco_anthropic("claude-opus-4-6"),
            "max"
        );
        assert_eq!(NivelRaciocinio::Maximo.esforco_openai(), "high");
        assert!(NivelRaciocinio::Baixo.orcamento_anthropic() >= 1024);
        assert!(NivelRaciocinio::Baixo < NivelRaciocinio::Maximo);
    }

    #[test]
    fn separa_think_do_texto() {
        let (r, t) = separar_think("<think>somo 2 e 2</think>\n\nÉ 4.");
        assert_eq!(r.as_deref(), Some("somo 2 e 2"));
        assert_eq!(t, "É 4.");
        let (r, t) = separar_think("sem marca <think>x</think>");
        assert_eq!(r, None);
        assert_eq!(t, "sem marca <think>x</think>");
        let (r, t) = separar_think("<think>cortado no meio");
        assert_eq!(r.as_deref(), Some("cortado no meio"));
        assert_eq!(t, "");
        let (r, t) = separar_think("pensei aqui</think>\nresposta");
        assert_eq!(r.as_deref(), Some("pensei aqui"));
        assert_eq!(t, "resposta");
        let (r, t) = separar_think("<think></think>oi");
        assert_eq!(r, None);
        assert_eq!(t, "oi");
    }
}
