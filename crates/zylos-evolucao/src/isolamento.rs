//! 36.3 — Isolamento do laço de evolução: tripwire de gabarito e
//! lista de permissão de variáveis de ambiente.

use std::collections::BTreeMap;

/// Marcadores que indicam vazamento de gabarito/critério de veredito no texto.
pub const MARCADORES_VEREDITO: &[&str] = &[
    "pass_rate",
    "test_pass_rate",
    "veredito do juiz",
    "verdict:",
    "\"passou\": true",
    "rubrica",
    "rubric",
    "gabarito",
    "expected_output",
    "saida_esperada",
    "grader",
];

/// Variáveis de ambiente permitidas dentro do laço; todo o resto é descartado.
pub const AMBIENTE_PERMITIDO: &[&str] = &[
    "PATH",
    "HOME",
    "USERPROFILE",
    "SystemRoot",
    "windir",
    "TEMP",
    "TMP",
    "TMPDIR",
    "LANG",
    "LC_ALL",
    "TZ",
    "COMSPEC",
    "PATHEXT",
    "SystemDrive",
];

/// Recusa o texto se qualquer marcador aparecer (comparação sem caixa).
pub fn tripwire_gabarito(texto: &str, marcadores: &[&str]) -> Result<(), String> {
    let baixo = texto.to_lowercase();
    for m in marcadores {
        if baixo.contains(&m.to_lowercase()) {
            return Err(format!(
                "texto contém marcador de veredito/gabarito proibido: {m}"
            ));
        }
    }
    Ok(())
}

/// Mantém apenas as variáveis da lista de permissão (caixa ignorada).
pub fn limpar_ambiente<I, K, V>(vars: I) -> BTreeMap<String, String>
where
    I: IntoIterator<Item = (K, V)>,
    K: Into<String>,
    V: Into<String>,
{
    let mut saida = BTreeMap::new();
    for (k, v) in vars {
        let chave = k.into();
        let valor = v.into();
        let permitida = AMBIENTE_PERMITIDO
            .iter()
            .any(|p| p.eq_ignore_ascii_case(&chave));
        if permitida {
            // guarda sob o nome canônico da lista (mesma caixa ignorada)
            let canonico = AMBIENTE_PERMITIDO
                .iter()
                .find(|p| p.eq_ignore_ascii_case(&chave))
                .map(|p| (*p).to_string())
                .unwrap_or(chave.clone());
            saida.insert(canonico, valor);
        }
    }
    saida
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn recusa_pass_rate() {
        let r = tripwire_gabarito("melhoria proposta; pass_rate: 0.9", MARCADORES_VEREDITO);
        assert!(r.is_err());
        let msg = r.unwrap_err();
        assert!(msg.contains("pass_rate"), "mensagem: {msg}");
    }

    #[test]
    fn recusa_test_pass_rate() {
        let r = tripwire_gabarito("veja o test_pass_rate do pacote", MARCADORES_VEREDITO);
        assert!(r.is_err());
    }

    #[test]
    fn texto_limpo_passa() {
        let r = tripwire_gabarito(
            "refatora o módulo de cache e corrige o caminho de leitura.",
            MARCADORES_VEREDITO,
        );
        assert!(r.is_ok());
    }

    #[test]
    fn limpeza_mantem_so_permitidas() {
        let vars = [
            ("PATH", "/usr/bin"),
            ("HOME", "/home/dev"),
            ("ANTHROPIC_API_KEY", "sk-ant-xyz"),
            ("OPENAI_API_KEY", "sk-oai-xyz"),
            ("ZYLOS_AUTH_SECRET", "segredo"),
            ("GHOSTCLI_API_KEY", "outra-chave"),
        ]
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect::<Vec<_>>();

        let limpo = limpar_ambiente(vars);
        assert!(limpo.contains_key("PATH"));
        assert!(limpo.contains_key("HOME"));
        assert!(!limpo.contains_key("ANTHROPIC_API_KEY"));
        assert!(!limpo.contains_key("OPENAI_API_KEY"));
        assert!(!limpo.contains_key("ZYLOS_AUTH_SECRET"));
        assert!(!limpo.contains_key("GHOSTCLI_API_KEY"));
    }

    #[test]
    fn windows_compara_sem_caixa() {
        let vars = vec![("path".to_string(), "C:\\Windows".to_string())];
        let limpo = limpar_ambiente(vars);
        assert!(limpo.contains_key("PATH"));
    }
}
