//! 63.4: afirmação contra o trecho citado (lição do CÓRTEX).
//!
//! Muita sobreposição de palavras não basta: todo número da afirmação (prazo, valor, artigo,
//! percentual) tem de estar no trecho. E a afirmação precisa de uma sobreposição mínima de
//! termos com o trecho: um piso para o que foi **extraído** do trecho e outro, menor, para o
//! que foi **inferido** dele.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use regex::Regex;

/// Como a afirmação saiu do trecho.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origem {
    Extraido,
    Inferido,
}

impl Origem {
    /// Fração mínima dos termos da afirmação que tem de estar no trecho.
    pub fn piso(self) -> f64 {
        match self {
            Origem::Extraido => 0.6,
            Origem::Inferido => 0.3,
        }
    }
}

/// Por que a afirmação foi reprovada.
#[derive(Debug, Clone, PartialEq)]
pub enum Reprovacao {
    /// Números da afirmação que não aparecem no trecho.
    NumeroForaDoTrecho(Vec<String>),
    /// Sobreposição de termos abaixo do piso.
    PoucaSobreposicao { fracao: f64, piso: f64 },
}

fn re_numero() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\d+(?:[.,]\d+)*").expect("regex fixa"))
}

/// Os números do texto, sem separador de milhar nem zeros à esquerda (`1.500,00` → `1500,00`;
/// `R$ 1500` e `1.500` viram o mesmo `1500`). `5º` e `5°` viram `5`.
pub fn numeros(texto: &str) -> BTreeSet<String> {
    re_numero()
        .find_iter(texto)
        .map(|m| normalizar_numero(m.as_str()))
        .collect()
}

fn normalizar_numero(n: &str) -> String {
    // Último separador seguido de 1 ou 2 dígitos é decimal; o resto é milhar.
    let (inteiro, decimal) = match n.rfind([',', '.']) {
        Some(i) if n.len() - i - 1 <= 2 => (&n[..i], Some(&n[i + 1..])),
        _ => (n, None),
    };
    let inteiro: String = inteiro.chars().filter(char::is_ascii_digit).collect();
    let inteiro = inteiro.trim_start_matches('0');
    let inteiro = if inteiro.is_empty() { "0" } else { inteiro };
    match decimal.map(|d| d.trim_end_matches('0')) {
        Some(d) if !d.is_empty() => format!("{inteiro},{d}"),
        _ => inteiro.to_string(),
    }
}

fn termos(t: &str) -> BTreeSet<String> {
    t.split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 4 && !w.chars().all(|c| c.is_ascii_digit()))
        .map(str::to_lowercase)
        .collect()
}

/// Confere a afirmação contra o trecho citado.
pub fn conferir(afirmacao: &str, trecho: &str, origem: Origem) -> Result<(), Reprovacao> {
    let no_trecho = numeros(trecho);
    let faltam: Vec<String> = numeros(afirmacao)
        .into_iter()
        .filter(|n| !no_trecho.contains(n))
        .collect();
    if !faltam.is_empty() {
        return Err(Reprovacao::NumeroForaDoTrecho(faltam));
    }
    let da_afirmacao = termos(afirmacao);
    if da_afirmacao.is_empty() {
        return Ok(());
    }
    let do_trecho = termos(trecho);
    let fracao = da_afirmacao
        .iter()
        .filter(|t| do_trecho.contains(*t))
        .count() as f64
        / da_afirmacao.len() as f64;
    let piso = origem.piso();
    if fracao < piso {
        return Err(Reprovacao::PoucaSobreposicao { fracao, piso });
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    const TRECHO: &str = "O prazo para recurso é de 15 dias úteis, contados da intimação, \
                          conforme o art. 1.003, e a multa é de R$ 1.500,00 (2% do valor).";

    #[test]
    fn numero_que_nao_esta_no_trecho_reprova_mesmo_com_muitas_palavras_iguais() {
        let a = "O prazo para recurso é de 30 dias úteis, contados da intimação";
        assert_eq!(
            conferir(a, TRECHO, Origem::Extraido),
            Err(Reprovacao::NumeroForaDoTrecho(vec!["30".into()]))
        );
        let a = "A multa é de R$ 1.500,00, que equivale a 3% do valor";
        assert!(matches!(
            conferir(a, TRECHO, Origem::Inferido),
            Err(Reprovacao::NumeroForaDoTrecho(v)) if v == vec!["3".to_string()]
        ));
    }

    #[test]
    fn numeros_iguais_em_formatos_diferentes_passam() {
        assert_eq!(numeros("R$ 1.500,00"), numeros("1500"));
        assert_eq!(numeros("art. 1003"), numeros("art. 1.003"));
        let a = "Prazo de recurso: 15 dias úteis contados da intimação (art. 1003)";
        assert_eq!(conferir(a, TRECHO, Origem::Extraido), Ok(()));
    }

    #[test]
    fn piso_de_sobreposicao_por_origem() {
        let a = "Cabe recurso dentro do prazo legal contado da intimação pessoal do réu";
        assert!(matches!(
            conferir(a, TRECHO, Origem::Extraido),
            Err(Reprovacao::PoucaSobreposicao { .. })
        ));
        assert_eq!(conferir(a, TRECHO, Origem::Inferido), Ok(()));
        let sem_nada = "O contrato foi assinado ontem pela diretoria";
        assert!(conferir(sem_nada, TRECHO, Origem::Inferido).is_err());
    }
}
