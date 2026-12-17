//! Vigência da redação citada: o texto do acervo traz notas como "(Redação dada pela Lei nº 13.467, de 2017)".
//! Se a redação é posterior aos fatos, a citação pode estar usando um texto que não valia na época.

const P: &str = r"(?i)\((?:reda[çc][ãa]o\s+dada|inclu[íi]d[oa]|acrescid[oa]|acrescentad[oa]|renumerad[oa])\b[^()]*?\b(1[89]\d{2}|20\d{2})\s*\)";

static RE: std::sync::OnceLock<Option<regex::Regex>> = std::sync::OnceLock::new();

fn re() -> Option<&'static regex::Regex> {
    RE.get_or_init(|| regex::Regex::new(P).ok()).as_ref()
}

/// O ano mais recente entre as notas de redação do texto, se houver.
pub fn ano_da_redacao(texto: &str) -> Option<i32> {
    re()?
        .captures_iter(texto)
        .filter_map(|c| c.get(1).and_then(|m| m.as_str().parse::<i32>().ok()))
        .max()
}

/// Motivo do ⏳ quando a redação é posterior ao ano dos fatos.
pub fn fora_da_vigencia(texto: &str, ano_fatos: i32) -> Option<String> {
    let a = ano_da_redacao(texto)?;
    (a > ano_fatos).then(|| format!("a redação citada é de {a} (nota no texto) e os fatos são de {ano_fatos}: confira a redação que valia na data dos fatos"))
}

#[cfg(test)]
mod testes {
    use super::*;

    const T2017: &str = "Art. 1o... (Redação dada pela Lei nº 13.467, de 2017).";

    #[test]
    fn nota_de_redacao() {
        assert_eq!(
            ano_da_redacao("(Redação dada pela Lei nº 13.467, de 2017)"),
            Some(2017)
        );
    }

    #[test]
    fn duas_notas_pega_a_mais_recente() {
        let t = "(Redação dada pela Lei nº 10.406, de 2001)... (Redação dada pela Lei nº 13.467, de 2017)";
        assert_eq!(ano_da_redacao(t), Some(2017));
    }

    #[test]
    fn sem_nota_da_redacao() {
        assert_eq!(
            ano_da_redacao("Art. 1o permanece como estava no texto original."),
            None
        );
    }

    #[test]
    fn vigencia_e_emenda() {
        assert!(fora_da_vigencia(T2017, 2016).is_some());
        assert_eq!(fora_da_vigencia(T2017, 2017), None);
        assert_eq!(
            ano_da_redacao("(Incluído pela Emenda Constitucional nº 45, de 2004)"),
            Some(2004)
        );
    }
}
