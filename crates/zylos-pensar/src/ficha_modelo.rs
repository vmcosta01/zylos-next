//! F39.15: a ficha de limites de cada modelo, embutida no programa: o primeiro pedido já sai
//! com o campo e os tetos certos, sem rede. Conferida na documentação dos provedores em
//! 2026-12-25 (platform.claude.com, developers.openai.com, api-docs.deepseek.com).

use crate::provedores::Provedor;

/// O que a documentação do provedor diz do modelo, em tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FichaModelo {
    pub janela: u32,
    pub saida_maxima: u32,
    pub campo_saida: CampoSaida,
    /// Com ferramentas, o raciocínio do turno anterior tem de voltar no pedido.
    pub devolver_raciocinio: bool,
}

/// O campo do pedido que leva o teto da resposta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CampoSaida {
    MaxTokens,
    MaxCompletionTokens,
}

impl CampoSaida {
    pub fn nome(self) -> &'static str {
        match self {
            CampoSaida::MaxTokens => "max_tokens",
            CampoSaida::MaxCompletionTokens => "max_completion_tokens",
        }
    }
}

const CLAUDE: FichaModelo = FichaModelo {
    janela: 1_000_000,
    saida_maxima: 128_000,
    campo_saida: CampoSaida::MaxTokens,
    devolver_raciocinio: false,
};

const GPT: FichaModelo = FichaModelo {
    janela: 1_050_000,
    saida_maxima: 128_000,
    campo_saida: CampoSaida::MaxCompletionTokens,
    devolver_raciocinio: false,
};

const DEEPSEEK: FichaModelo = FichaModelo {
    janela: 1_000_000,
    saida_maxima: 384_000,
    campo_saida: CampoSaida::MaxTokens,
    devolver_raciocinio: true,
};

/// Endereço do provedor, modelo e ficha.
const FICHAS: &[(&str, &str, FichaModelo)] = &[
    ("api.anthropic.com", "claude-fable-5-2", CLAUDE),
    ("api.anthropic.com", "claude-opus-5-6", CLAUDE),
    ("api.anthropic.com", "claude-sonnet-5-6", CLAUDE),
    ("api.anthropic.com", "claude-haiku-5-5", CLAUDE),
    ("api.openai.com", "gpt-6.3-astra", GPT),
    ("api.openai.com", "gpt-6.2-sol", GPT),
    ("api.openai.com", "gpt-6.1-terra", GPT),
    ("api.openai.com", "gpt-6-luna", GPT),
    ("api.openai.com", "gpt-5.4", GPT),
    ("api.deepseek.com", "deepseek-flash", DEEPSEEK),
    ("api.deepseek.com", "deepseek-v4-pro", DEEPSEEK),
];

/// `nome` é `base`, sozinho ou com a data da versão no fim (`-2026-03-05`, `-20260305`)?
fn casa_com_data(nome: &str, base: &str) -> bool {
    nome.strip_prefix(base).is_some_and(|resto| {
        resto.is_empty()
            || (resto.starts_with('-')
                && resto.bytes().all(|b| b.is_ascii_digit() || b == b'-')
                && resto.bytes().filter(u8::is_ascii_digit).count() == 8)
    })
}

/// A ficha do modelo servido pelo próprio dono. Intermediário (OpenRouter, GhostCLI, vLLM)
/// tem limites dele, mesmo com o nome igual: fica sem ficha.
pub fn do_provedor(p: &Provedor, modelo: &str) -> Option<FichaModelo> {
    let endereco = url::Url::parse(&p.endereco).ok()?;
    let host = endereco.host_str()?;
    let modelo = modelo.to_ascii_lowercase();
    FICHAS
        .iter()
        .find(|(dono, base, _)| *dono == host && casa_com_data(&modelo, base))
        .map(|(_, _, ficha)| *ficha)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::provedores::Lingua;

    fn ficha(host: &str, modelo: &str) -> Option<FichaModelo> {
        let endereco = format!("https://{host}/v1");
        do_provedor(
            &Provedor::novo("p", Lingua::OpenaiChat, &endereco, None),
            modelo,
        )
    }

    #[test]
    fn a_data_da_versao_casa_e_outro_sufixo_nao() {
        assert_eq!(ficha("api.openai.com", "gpt-5.4-2026-03-05"), Some(GPT));
        assert_eq!(ficha("api.openai.com", "gpt-5.4-1"), None);
        assert_eq!(ficha("api.openai.com", "gpt-5.4-mini"), None);
    }

    #[test]
    fn intermediario_com_o_mesmo_nome_fica_sem_ficha() {
        assert_eq!(ficha("openrouter.ai", "gpt-5.4"), None);
        assert_eq!(ficha("localhost:8000", "deepseek-flash"), None);
    }

    #[test]
    fn os_provedores_de_fabrica_tem_ficha() {
        let fabrica = crate::provedores::de_fabrica();
        for (nome, modelo) in [
            ("openai-api", "gpt-6-luna"),
            ("anthropic", "claude-opus-5-6"),
        ] {
            let p = fabrica.iter().find(|p| p.nome == nome).unwrap();
            assert!(do_provedor(p, modelo).is_some(), "{nome}");
        }
    }
}
