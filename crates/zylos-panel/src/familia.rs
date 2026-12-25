//! Família de modelo (63.5): duas rotas do mesmo modelo, ou dois modelos do mesmo dono,
//! não são duas opiniões independentes. Painel e revisão de PR comparam por família.

/// Família de um modelo, pelo id (`claude-sonnet-5-5` → `anthropic`, `z-ai/glm-5.3[1m]` →
/// `glm`). Id desconhecido devolve o próprio id sem prefixo de dono, em minúsculas.
pub fn familia_do_modelo(id: &str) -> String {
    let mut nome = id;
    if let Some(p) = nome.find('[') {
        nome = &nome[..p];
    }
    if let Some(p) = nome.rfind('/') {
        nome = &nome[p + 1..];
    }
    let nome = nome.trim().to_lowercase();
    let partes: Vec<&str> = nome.split(['-', '_', '.', ' ']).collect();
    let contem = |s: &str| partes.iter().any(|x| x.starts_with(s));
    let parte_comeca = |p: &str| partes.iter().any(|x| x.starts_with(p));
    // A família da Anthropic fica por último: a GhostCLI põe "claude-" na frente de modelo de
    // outro dono (`claude-gpt-6.3-astra`).
    let familia = if contem("gpt")
        || contem("astra")
        || partes
            .iter()
            .any(|x| ["o1", "o3", "o4"].iter().any(|o| x == o))
    {
        "openai"
    } else if contem("glm") {
        "glm"
    } else if contem("mimo") {
        "mimo"
    } else if contem("deepseek") {
        "deepseek"
    } else if contem("qwen") {
        "qwen"
    } else if partes.iter().any(|x| {
        x.strip_prefix("hy")
            .is_some_and(|r| r.chars().next().is_some_and(|c| c.is_ascii_digit()))
    }) {
        "hunyuan"
    } else if parte_comeca("gemini") {
        "google"
    } else if parte_comeca("llama") {
        "meta"
    } else if parte_comeca("mistral") {
        "mistral"
    } else if ["claude", "fable", "opus", "sonnet", "haiku"]
        .iter()
        .any(|s| contem(s))
    {
        "anthropic"
    } else {
        return nome;
    };
    familia.to_string()
}

/// O modelo sem a rota e sem o sufixo de janela: `openrouter/anthropic/claude-opus-5-5[1m]`
/// e `claude-opus-5-5` são o mesmo modelo.
pub fn modelo_normalizado(id: &str) -> String {
    let mut nome = id;
    if let Some(p) = nome.find('[') {
        nome = &nome[..p];
    }
    if let Some(p) = nome.rfind('/') {
        nome = &nome[p + 1..];
    }
    nome.trim().to_lowercase().replace([' ', '-', '_', '.'], "")
}

/// Famílias que `familia_do_modelo` reconhece pelo nome.
pub const CONHECIDAS: &[&str] = &[
    "anthropic",
    "openai",
    "glm",
    "mimo",
    "deepseek",
    "qwen",
    "hunyuan",
    "google",
    "meta",
    "mistral",
];

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn familias() {
        for (id, f) in [
            ("z-ai/glm-5.3[1m]", "glm"),
            ("XiaomiMiMo/MiMo-V2.6-Pro[1m]", "mimo"),
            ("deepseek-ai/DeepSeek-V4.1-Flash-1017", "deepseek"),
            ("tencent/Hy4-preview", "hunyuan"),
            ("gpt-6-astra", "openai"),
            ("o3-mini", "openai"),
            ("claude-gpt-6.3-astra", "openai"),
            ("claude-fable-5.2[1m]", "anthropic"),
            ("modelo-x", "modelo-x"),
            ("Dono/Modelo-Y[1m]", "modelo-y"),
            ("hyper-1", "hyper-1"),
            ("foo-o3bar", "foo-o3bar"),
        ] {
            assert_eq!(familia_do_modelo(id), f, "{id}");
        }
    }

    #[test]
    fn rotas_do_mesmo_modelo_sao_o_mesmo_modelo() {
        assert_eq!(
            modelo_normalizado("openrouter/anthropic/claude-opus-5-5[1m]"),
            modelo_normalizado("Claude-Opus-5-5")
        );
        assert_eq!(familia_do_modelo("openrouter/openai/gpt-6-astra"), "openai");
    }
}
