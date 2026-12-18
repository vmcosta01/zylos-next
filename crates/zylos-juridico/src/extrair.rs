//! Acha as citações de um texto, sem modelo.
//!
//! - **A**: "art. 186 do Código Civil", "arts. 186, 187 e 927 do CC" (a lista vira 3 citações).
//! - **B**: "CDC, art. 6º".
//! - **C**: súmulas ("Súmula Vinculante 13", "Súmula 385 do STJ").
//! - **D**: menções genéricas sem artigo ("princípio da dignidade", "Código Civil" solto).
//!
//! Além disso, um contador largo e independente ([`mencoes_nao_classificadas`]) procura tudo
//! que tem cara de citação; o que ele acha e o extrator não cobriu não foi conferido, e o
//! relatório diz isso em vez de calar.

use std::sync::OnceLock;

use regex::Regex;
use serde::Serialize;

/// O tipo de citação.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Tipo {
    /// Artigo de uma norma (padrões A e B).
    Artigo,
    /// Súmula (padrão C).
    Sumula,
    /// Menção sem artigo específico (padrão D): sempre ⚠️.
    Generica,
}

/// Uma citação achada no texto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Citacao {
    /// O trecho como está no texto (até 120 caracteres).
    pub texto: String,
    pub tipo: Tipo,
    /// Artigo: o nome da norma como está no texto. Súmula: o tribunal (STF, STJ, TST) ou vazio.
    pub norma: Option<String>,
    /// Artigo: o número como está no texto. Súmula: o número.
    pub artigo: Option<String>,
    /// Súmula vinculante.
    pub vinculante: bool,
    /// Posição no texto, em bytes.
    pub inicio: usize,
    pub fim: usize,
}

const LEI_POR_EXTENSO: &str = r"Lei(?:\s+Complementar)?\s+d[aeo]s?\s+[A-ZÀ-Ú][A-Za-zÀ-ú]{2,}(?:\s+(?:d[aeo]s?|e|as|aos?)?\s*[A-ZÀ-Ú]?[A-Za-zÀ-ú]{2,}){0,5}";

const NORMA_RESTO: &str = r"|Lei(?:\s+Complementar)?\s+(?:Maria\s+da\s+Penha|de\s+Drogas|de\s+Execu[çc][ãa]o\s+Penal|do\s+Inquilinato|de\s+Licita[çc][õo]es|de\s+Improbidade|n?[.ºo°]?\s*[\d.]+(?:/\d{2,4})?)|C[óo]digo(?:\s+[A-Za-zÀ-ú]{2,}){1,4}|Constitui[çc][ãa]o(?:[ \t]+do[ \t]+Estado[ \t]+d[oea]s?(?:[ \t]+[A-Za-zÀ-ú]{2,}){1,4}|[ \t]+Federal|[ \t]+Estadual|[ \t]+da[ \t]+Rep[úu]blica(?:[ \t]+Federativa[ \t]+do[ \t]+Brasil)?|[ \t]+d[oea]s?(?:[ \t]+[A-Za-zÀ-ú]{2,}){1,4})?|Resolu[çc][ãa]o(?:\s+Normativa)?(?:\s+[A-ZÀ-Ú][A-Za-zÀ-ú]*){1,3}\s*n?[.ºo°]?\s*\d[\d.]*(?:/\d{2,4})?|Lei\s+Org[âa]nica\s+do\s+Distrito\s+Federal|Estatuto(?:\s+[A-Za-zÀ-ú]{2,}){1,4}|Consolida[çc][ãa]o\s+das\s+Leis\s+do\s+Trabalho|Marco\s+Civil(?:\s+da\s+Internet)?|CF(?:/88)?|CC|CPPM|CPM|CPC|CPP|CP|CTN|CLT|CDC|LGPD|LINDB|ECA|LOAS|LRF|LAI|LEP|LC\s*[\d.]+)";

const NUM: &str = r"\d+(?:\.\d+)?(?:[ºo°])?(?:-[A-Za-z])?";

/// A janela entre o número e a norma ("art. 5º, X, da CF") não atravessa ")", ":" nem quebra
/// de linha, para não colar um artigo numa norma de outra frase.
const JANELA: &str = r"(?:,[^.;:)\r\n]{0,60}?)??";

const NUM_EXTENSO: &str = r"(?:primeir|segund|terceir|quart|quint|sext|setim|s[ée]tim|oitav|non|decim|d[ée]cim)[oa]s?|um|dois|tr[êe]s|quatro|cinco|seis|sete|oito|nove|dez|onze|doze|treze|catorze|quatorze|quinze|dezesseis|dezessete|dezoito|dezenove|vinte|trinta|quarenta|cinquenta|cem|cento";

struct Padroes {
    a: Regex,
    b: Regex,
    sumula: Regex,
    principios: Regex,
    codigos: Regex,
    larga: Regex,
    separa_lista: Regex,
}

fn padroes() -> Option<&'static Padroes> {
    static P: OnceLock<Option<Padroes>> = OnceLock::new();
    P.get_or_init(|| {
        let norma = format!("(?:{LEI_POR_EXTENSO}{NORMA_RESTO}");
        let lista = format!(r"{NUM}(?:\s*,\s*{NUM})*(?:\s*e\s*{NUM})?");
        Some(Padroes {
            a: Regex::new(&format!(
                r"(?i)\bart(?:igo)?s?\.?\s*({lista})\s*{JANELA}\s*,?\s+d?[aeo]s?\s+({norma})"
            ))
            .ok()?,
            b: Regex::new(&format!(r"(?i)\b({norma})\s*,\s*art(?:igo)?s?\.?\s*({lista})")).ok()?,
            sumula: Regex::new(
                r"(?i)\bS[úu]mula\s+(Vinculante\s+)?n?[.ºo°]?\s*(\d+)(?:\s+d[oe]\s+(STF|STJ|TST|Supremo\s+Tribunal\s+Federal|Superior\s+Tribunal\s+de\s+Justi[çc]a|Tribunal\s+Superior\s+do\s+Trabalho))?",
            )
            .ok()?,
            principios: Regex::new(
                r"(?i)\bprinc[ií]pio\s+(?:da\s+)?(?:dignidade|legalidade|isonomia|contradit[oó]rio|ampla\s+defesa|devido\s+processo\s+legal|proporcionalidade|razoabilidade|boa[- ]f[eé]\s+objetiva|veda[cç][aã]o\s+ao\s+enriquecimento\s+il[ií]cito)\b",
            )
            .ok()?,
            codigos: Regex::new(
                r"(?i)\b(?:Lei\s+Maior|Constitui[cç][aã]o\s+Federal|C[oó]digo\s+(?:Civil|Penal|Processo\s+Civil|Processo\s+Penal|Defesa\s+do\s+Consumidor|Trabalho|Tr[aâ]nsito|Eleitoral|[AÁ]guas|Minas|Comercial|Aeron[aá]utica))\b",
            )
            .ok()?,
            larga: Regex::new(&format!(
                r"(?i)\b(?:art(?:igo)?s?\.?\s*(?:\d+|(?:{NUM_EXTENSO})\b)|S[úu]mula\s+(?:Vinculante\s+)?n?[.ºo°]?\s*(?:\d+|(?:{NUM_EXTENSO})\b))"
            ))
            .ok()?,
            separa_lista: Regex::new(r"\s*,\s*|\s+e\s+").ok()?,
        })
    })
    .as_ref()
}

/// Os primeiros `n` caracteres (sem cortar no meio de um caractere).
pub(crate) fn primeiros(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn sobrepoe(ini: usize, fim: usize, spans: &[(usize, usize)]) -> bool {
    spans.iter().any(|&(a, b)| ini < b && a < fim)
}

fn sigla_do_tribunal(bruto: &str) -> String {
    let liso = crate::normas::sem_acento(bruto)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    match liso.as_str() {
        "supremo tribunal federal" => "STF".into(),
        "superior tribunal de justica" => "STJ".into(),
        "tribunal superior do trabalho" => "TST".into(),
        _ => bruto.trim().to_uppercase(),
    }
}

/// As citações do texto, na ordem em que aparecem.
pub fn extrair_citacoes(texto: &str) -> Vec<Citacao> {
    let Some(p) = padroes() else {
        return Vec::new();
    };
    let mut cits = Vec::new();
    let mut spans_a = Vec::new();
    let artigo = |m: &regex::Match, norma: &str, n: &str| Citacao {
        texto: primeiros(m.as_str(), 120),
        tipo: Tipo::Artigo,
        norma: Some(norma.trim().to_string()),
        artigo: Some(n.to_string()),
        vinculante: false,
        inicio: m.start(),
        fim: m.end(),
    };
    for c in p.a.captures_iter(texto) {
        let (Some(todo), Some(lista), Some(norma)) = (c.get(0), c.get(1), c.get(2)) else {
            continue;
        };
        spans_a.push((todo.start(), todo.end()));
        for n in p
            .separa_lista
            .split(lista.as_str())
            .filter(|n| !n.is_empty())
        {
            cits.push(artigo(&todo, norma.as_str(), n.trim()));
        }
    }
    for c in p.b.captures_iter(texto) {
        let (Some(todo), Some(norma), Some(lista)) = (c.get(0), c.get(1), c.get(2)) else {
            continue;
        };
        // A mesma citação lida pelos dois lados ("... do CPC, art. 335") conta uma vez.
        if sobrepoe(todo.start(), todo.end(), &spans_a) {
            continue;
        }
        for n in p
            .separa_lista
            .split(lista.as_str())
            .filter(|n| !n.is_empty())
        {
            cits.push(artigo(&todo, norma.as_str(), n.trim()));
        }
    }
    for c in p.sumula.captures_iter(texto) {
        let (Some(todo), Some(num)) = (c.get(0), c.get(2)) else {
            continue;
        };
        cits.push(Citacao {
            texto: primeiros(todo.as_str(), 120),
            tipo: Tipo::Sumula,
            norma: Some(
                c.get(3)
                    .map(|t| sigla_do_tribunal(t.as_str()))
                    .unwrap_or_default(),
            ),
            artigo: Some(num.as_str().to_string()),
            vinculante: c.get(1).is_some(),
            inicio: todo.start(),
            fim: todo.end(),
        });
    }
    for re in [&p.principios, &p.codigos] {
        for m in re.find_iter(texto) {
            if sobrepoe(m.start(), m.end(), &spans_a) {
                continue;
            }
            cits.push(Citacao {
                texto: primeiros(m.as_str(), 120),
                tipo: Tipo::Generica,
                norma: None,
                artigo: None,
                vinculante: false,
                inicio: m.start(),
                fim: m.end(),
            });
        }
    }
    cits.sort_by_key(|c| c.inicio);
    cits
}

/// Menções com cara de citação ("art. 5", "artigo quinto", "Súmula 7") que nenhuma citação
/// cobre: o verificador não as leu. Devolve o trecho de cada uma (até 90 caracteres).
pub fn mencoes_nao_classificadas(texto: &str, citacoes: &[Citacao]) -> Vec<String> {
    let Some(p) = padroes() else {
        return Vec::new();
    };
    p.larga
        .find_iter(texto)
        .filter(|m| {
            !citacoes
                .iter()
                .any(|c| m.start() >= c.inicio && m.start() < c.fim)
        })
        .map(|m| {
            primeiros(&texto[m.start()..], 90)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn artigos(t: &str) -> Vec<(String, String)> {
        extrair_citacoes(t)
            .into_iter()
            .filter(|c| c.tipo == Tipo::Artigo)
            .map(|c| (c.norma.unwrap_or_default(), c.artigo.unwrap_or_default()))
            .collect()
    }

    #[test]
    fn padroes_compilam() {
        assert!(padroes().is_some());
    }

    #[test]
    fn lista_vira_uma_citacao_por_artigo() {
        let a = artigos("Nos termos dos arts. 186, 187 e 927 do Código Civil, procede.");
        let nums: Vec<&str> = a.iter().map(|(_, n)| n.as_str()).collect();
        assert_eq!(nums, ["186", "187", "927"]);
        assert!(a.iter().all(|(norma, _)| norma.starts_with("Código Civil")));
    }

    #[test]
    fn norma_antes_do_artigo() {
        assert_eq!(
            artigos("Conforme CDC, art. 6º, há direito."),
            [("CDC".into(), "6º".into())]
        );
    }

    #[test]
    fn janela_com_inciso() {
        assert_eq!(
            artigos("o art. 5º, X, da CF garante"),
            [("CF".into(), "5º".into())]
        );
    }

    #[test]
    fn parentese_corta_a_janela() {
        let a = artigos("Nos termos do art. 370, § 1º) e depois, da CF, nada.");
        assert!(a.iter().all(|(norma, _)| norma != "CF"), "{a:?}");
    }

    #[test]
    fn sumulas() {
        let c = extrair_citacoes("Aplica-se a Súmula Vinculante 13 e a Súmula 385 do STJ.");
        let s: Vec<_> = c.iter().filter(|c| c.tipo == Tipo::Sumula).collect();
        assert_eq!(s.len(), 2);
        assert!(s[0].vinculante);
        assert_eq!(s[0].artigo.as_deref(), Some("13"));
        assert_eq!(s[1].norma.as_deref(), Some("STJ"));
        assert_eq!(s[1].artigo.as_deref(), Some("385"));
        let t = extrair_citacoes("Súmula 1 do Superior Tribunal de Justiça");
        assert_eq!(t[0].norma.as_deref(), Some("STJ"));
    }

    #[test]
    fn mencao_generica() {
        let c = extrair_citacoes("O princípio da dignidade foi violado.");
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].tipo, Tipo::Generica);
    }

    #[test]
    fn orfa_por_extenso_e_contada() {
        let t = "conforme o artigo quinto da Carta, defiro.";
        let o = mencoes_nao_classificadas(t, &extrair_citacoes(t));
        assert_eq!(o.len(), 1);
        assert!(o[0].starts_with("artigo quinto"), "{o:?}");
        let t = "Nos termos do art. 186 do Código Civil, procede.";
        assert!(mencoes_nao_classificadas(t, &extrair_citacoes(t)).is_empty());
    }
}
