//! Voz (F64.6): marcas de texto de máquina que não cabem num ato judicial: abertura com
//! saudação, transição vazia, palavra-clichê, hedging e excesso de conectivos. Determinístico.
//! O que está entre aspas é citação de outra pessoa e fica de fora.
//!
//! Só a saudação de assistente e o clichê em inglês seguram o ato ([`Voz::de_maquina`]). O resto
//! também aparece em decisão escrita por gente (46 de 70, no teste do 286), e por isso só avisa.

use std::sync::OnceLock;

use regex::Regex;
use serde::Serialize;

/// Um achado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Achado {
    /// preambulo, filler, slop, hedge ou transicao-excesso.
    pub tipo: &'static str,
    pub trecho: String,
}

/// O resultado: `pontos` 0 = limpo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Voz {
    pub pontos: u32,
    pub achados: Vec<Achado>,
}

impl Voz {
    /// As marcas que pessoa nenhuma deixa num ato.
    pub fn de_maquina(&self) -> impl Iterator<Item = &Achado> {
        let certas = ["preambulo", "slop", "indisponivel"];
        self.achados
            .iter()
            .filter(move |a| certas.contains(&a.tipo))
    }
}

struct Padroes {
    preambulo: Regex,
    filler: Vec<Regex>,
    slop: Regex,
    hedge: Regex,
    transicao: Regex,
    relato_em_sintese: Regex,
    aspas: Vec<Regex>,
}

fn padroes() -> Option<&'static Padroes> {
    static P: OnceLock<Option<Padroes>> = OnceLock::new();
    P.get_or_init(|| {
        let r = |s: &str| Regex::new(s).ok();
        Some(Padroes {
            preambulo: r(r"(?i)^\s*(?:ótima?\s+pergunta|excelente\s+pergunta|claro!?|com\s+certeza|certamente|vou\s+(?:te\s+)?(?:ajudar|explicar|mostrar)|aqui\s+está|deixa?\s+eu|great\s+question|certainly|sure[,!]|of\s+course|let\s+me|i'?ll\s+help|i'?d\s+be\s+happy)")?,
            filler: [
                r"(?i)\bimportante\s+(?:notar|ressaltar|destacar|mencionar|lembrar)\b",
                r"(?i)\bvale\s+(?:a\s+pena\s+)?(?:notar|ressaltar|destacar|mencionar|lembrar)\b",
                r"(?i)\bcabe\s+(?:notar|ressaltar|destacar|mencionar)\b",
                r"(?i)\bem\s+(?:conclus[ãa]o|resumo|s[íi]ntese)\b",
                r"(?i)(?:^|[.;:,]|\n)\s*(?:de\s+modo\s+geral|no\s+geral|em\s+geral|de\s+maneira\s+geral)\b",
                r"(?i)\bit'?s\s+(?:important|worth)\s+(?:to\s+note|noting|mentioning)\b",
                r"(?i)\bin\s+(?:conclusion|summary)\b",
                r"(?i)\b(?:overall|needless\s+to\s+say|at\s+the\s+end\s+of\s+the\s+day)\b",
            ]
            .iter()
            .map(|s| r(s))
            .collect::<Option<_>>()?,
            slop: r(r"(?i)\b(?:delve|tapestry|seamless(?:ly)?|effortless(?:ly)?|underscore[sd]?|a\s+testament\s+to|navigate\s+the\s+complexit|in\s+the\s+realm\s+of|it'?s\s+worth\s+noting|multifacet|pivotal|robust\s+solution|unleash|blazing|lightning[-\s]?fast|turnkey|holistic|best-in-class|cutting-edge|next-gen(?:eration)?|world-class|myriad|plethora|leverage|utilize|empower)\b")?,
            hedge: r(r"(?i)\b(?:pode\s+ser\s+que|talvez|de\s+certa\s+forma|de\s+alguma\s+forma|de\s+algum\s+modo|arguably|somewhat|it\s+could\s+be\s+argued|generally\s+speaking|kind\s+of|sort\s+of|it(?:'?s|\s+is)\s+important\s+to\s+note|you\s+m(?:ay|ight)\s+want\s+to)\b")?,
            transicao: r(r"(?i)\b(?:furthermore|moreover|additionally|além\s+disso|ademais|outrossim)\b")?,
            // "Sustenta, em síntese, que..." é relato da peça, não transição vazia.
            relato_em_sintese: r(r"(?i)\b(?:sustent\w+|alegand\w+|aduzind\w+|afirmand\w+|argu\w+|narrand\w+|requerend\w+|defendend\w+)[^.]{0,40}\bem\s+s[íi]ntese\b")?,
            aspas: [r#""[^"]{0,2000}""#, r"«[^»]{0,2000}»", r"“[^”]{0,2000}”"]
                .iter()
                .map(|s| r(s))
                .collect::<Option<_>>()?,
        })
    })
    .as_ref()
}

const FORMULAS: &[&str] = &[
    "in verbis",
    "data venia",
    "ex positis",
    "termos em que pede deferimento",
    "nestes termos",
    "requer a vossa excelência",
    "senão vejamos",
    "a saber",
    "ipsis litteris",
];

/// Troca por espaços (mesmo número de bytes) cada fórmula de `FORMULAS` e cada intervalo
/// numérico ("12–18", "1º–5º"), sem diferenciar caixa.
fn apagar_isencoes(s: &str) -> String {
    let mut out = s.to_string();
    for f in FORMULAS {
        if let Ok(re) = regex::Regex::new(&format!("(?i){}", regex::escape(f))) {
            out = re
                .replace_all(&out, |c: &regex::Captures| " ".repeat(c[0].len()))
                .into_owned();
        }
    }
    if let Ok(re) = regex::Regex::new(r"(?i)\d+[º°ª]?\s*[–—-]\s*\d+") {
        out = re
            .replace_all(&out, |c: &regex::Captures| " ".repeat(c[0].len()))
            .into_owned();
    }
    out
}

/// Avalia o texto. Pesos: preâmbulo 3, clichê 2, excesso de conectivos 2, transição vazia e
/// hedging 1 cada.
pub fn avaliar(texto: &str) -> Voz {
    avaliar_com(texto, &[])
}

/// Como `avaliar`, mas os valores de `ignorar` (ex.: o número do próprio processo) nunca contam
/// como âncora repetida.
pub fn avaliar_com(texto: &str, ignorar: &[&str]) -> Voz {
    let Some(p) = padroes() else {
        // Sem os padrões não dá para dizer que está limpo.
        return Voz {
            pontos: 1,
            achados: vec![Achado {
                tipo: "indisponivel",
                trecho: String::new(),
            }],
        };
    };
    let mut s = texto.to_string();
    for re in &p.aspas {
        s = re
            .replace_all(&s, |c: &regex::Captures| " ".repeat(c[0].len()))
            .into_owned();
    }
    let baixo = s.to_lowercase();
    let mut achados = Vec::new();
    for f in FORMULAS {
        let n = baixo.matches(*f).count();
        if n >= 3 {
            achados.push(Achado {
                tipo: "formula-repetida",
                trecho: format!("{f} {n}×"),
            });
        }
    }
    s = apagar_isencoes(&s);
    let mut achado = |tipo, m: regex::Match| {
        achados.push(Achado {
            tipo,
            trecho: m.as_str().trim().to_string(),
        })
    };
    if let Some(m) = p.preambulo.find(&s) {
        achado("preambulo", m);
    }
    for re in &p.filler {
        // Isento só o "em síntese" que está dentro de um relato ("sustenta, em síntese,
        // que..."); outro relato no texto não isenta este. O primeiro não isento conta.
        let isento = |m: &regex::Match| {
            m.as_str().to_lowercase().contains("em s")
                && p.relato_em_sintese
                    .find_iter(&s)
                    .any(|r| r.start() <= m.start() && m.end() <= r.end())
        };
        if let Some(m) = re.find_iter(&s).find(|m| !isento(m)) {
            achado("filler", m);
        }
    }
    if let Some(m) = p.slop.find(&s) {
        achado("slop", m);
    }
    if let Some(m) = p.hedge.find(&s) {
        achado("hedge", m);
    }
    // Anti-estilo: travessão como conector, retórica inflada e citação genérica.
    const ANTI_ESTILO: [&str; 4] = [
        r"(?i)\p{L}\s*[—–]\s*\p{L}",
        r"(?i)cumpre esclarecer que|insta salientar|urge ressaltar|mister se faz",
        r"(?i)a doutrina (?:majoritária )?entende|a jurisprudência é pacífica|matéria pacificada|todos os tribunais",
        r"(?i)\bà (?:partir|vossa excelência|ele|ela)\b",
    ];
    for fonte in ANTI_ESTILO {
        if let Ok(re) = regex::Regex::new(fonte) {
            for m in re.find_iter(&s) {
                achado("anti-estilo", m);
            }
        }
    }
    // Âncora repetida: o mesmo valor concreto reaparecendo é muleta de redação.
    if let Ok(re) = regex::Regex::new(
        r"(?i)R\$\s?\d{1,3}(?:\.\d{3})*,\d{2}|\b\d{2}/\d{2}/\d{4}\b|\bart\.\s*\d+",
    ) {
        let mut contagem: std::collections::BTreeMap<String, usize> =
            std::collections::BTreeMap::new();
        for m in re.find_iter(&s) {
            // Sem caixa: "Art. 12" e "art. 12" são a mesma âncora.
            let v = m.as_str().trim().to_lowercase();
            if ignorar.iter().any(|i| i.trim().to_lowercase() == v) {
                continue;
            }
            *contagem.entry(v).or_insert(0) += 1;
        }
        for (v, n) in contagem {
            if n >= 6 {
                achados.push(Achado {
                    tipo: "ancora-repetida",
                    trecho: format!("{v} {n}×"),
                });
            }
        }
    }
    let conectivos = p.transicao.find_iter(&s).count();
    if conectivos >= 3 {
        achados.push(Achado {
            tipo: "transicao-excesso",
            trecho: format!("{conectivos}×"),
        });
    }
    let pontos = achados
        .iter()
        .map(|a| match a.tipo {
            "preambulo" => 3,
            "slop" | "transicao-excesso" => 2,
            _ => 1,
        })
        .sum();
    Voz { pontos, achados }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tipos(t: &str) -> Vec<&'static str> {
        avaliar(t).achados.into_iter().map(|a| a.tipo).collect()
    }

    #[test]
    fn ancora_repetida() {
        let seis = "R$ 1.234,56\n".repeat(6);
        let cinco = "R$ 1.234,56\n".repeat(5);
        let tem = |t: &str| {
            super::avaliar(t)
                .achados
                .iter()
                .any(|a| a.tipo == "ancora-repetida")
        };
        assert!(tem(&seis));
        assert!(!tem(&cinco));
        assert!(!super::avaliar_com(&seis, &["R$ 1.234,56"])
            .achados
            .iter()
            .any(|a| a.tipo == "ancora-repetida"));
    }

    #[test]
    fn texto_limpo() {
        let v = avaliar("Julgo procedente o pedido. Condeno a ré ao pagamento de R$ 1.000,00.");
        assert_eq!(v.pontos, 0);
    }

    #[test]
    fn anti_estilo() {
        let tem = |t: &str| avaliar(t).achados.iter().any(|a| a.tipo == "anti-estilo");
        assert!(tem("Cumpre esclarecer que o prazo venceu."));
        assert!(tem("O réu — citado — não veio."));
        assert!(!tem("Veja fls. 12–18."));
        assert!(!tem("A partir de hoje."));
        assert!(tem("Requer à Vossa Excelência."));
    }

    #[test]
    fn acha_as_marcas() {
        assert_eq!(tipos("Claro! Vou explicar o caso."), ["preambulo"]);
        assert_eq!(
            tipos("É importante ressaltar que o prazo venceu."),
            ["filler"]
        );
        assert_eq!(tipos("Talvez o autor tenha razão."), ["hedge"]);
        assert_eq!(
            tipos("Além disso, a prova. Ademais, o laudo. Outrossim, a perícia."),
            ["transicao-excesso"]
        );
        assert_eq!(avaliar("Claro! Talvez.").pontos, 4);
    }

    #[test]
    fn citacao_e_relato_ficam_de_fora() {
        assert!(tipos("A testemunha disse: \"talvez eu tenha visto\".").is_empty());
        assert!(tipos("O autor sustenta, em síntese, que não houve entrega.").is_empty());
        assert_eq!(tipos("Em síntese, o pedido procede."), ["filler"]);
        assert_eq!(
            tipos("O autor sustenta, em síntese, que X.\nEm síntese, o pedido procede."),
            ["filler"]
        );
    }
}

/// Normaliza para comparação: minúsculas e sem acentos (á à â ã é ê í ó ô õ ú ç).
fn normaliza(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars().flat_map(char::to_lowercase) {
        out.push(match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            outro => outro,
        });
    }
    out
}

const ATRIBUICOES: [&str; 10] = [
    "alega",
    "alegou",
    "afirma",
    "afirmou",
    "sustenta",
    "sustentou",
    "aduz",
    "aduziu",
    "narra",
    "narrou",
];
/// Radicais: pegam "alegou", "alegando", "alegação".
const VIZINHOS: [&str; 10] = [
    "aleg",
    "afirm",
    "sustent",
    "aduz",
    "narr",
    "argument",
    "defend",
    "segundo",
    "conforme",
    "de acordo com",
];
const JANELA: usize = 60;
const PALAVRAS: usize = 6;

fn eh_atribuicao(vizinho: &str) -> bool {
    VIZINHOS.iter().any(|v| vizinho.contains(v))
}

fn conteudo_da_frase(frase_norm: &str) -> Option<&str> {
    ATRIBUICOES.iter().find_map(|v| {
        frase_norm
            .split_once(&format!("{v} que "))
            .map(|(_, resto)| resto.trim())
            .filter(|c| !c.is_empty())
    })
}

/// Achados do tipo "atribuicao": a alegação da fonte virou fato na peça.
pub fn perda_de_atribuicao(fonte: &str, peca: &str) -> Vec<Achado> {
    // Espaços colapsados: a chave é montada com um espaço só entre as palavras.
    let peca_norm = normaliza(peca)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let peca_chars: Vec<char> = peca_norm.chars().collect();
    let mut achados: Vec<Achado> = Vec::new();
    for bruta in fonte.split(['.', '!', '?', ';', '\n']) {
        let frase = bruta.trim();
        if frase.is_empty() {
            continue;
        }
        let frase_norm = normaliza(frase);
        let Some(conteudo) = conteudo_da_frase(&frase_norm) else {
            continue;
        };
        let chave: String = conteudo
            .split_whitespace()
            .take(PALAVRAS)
            .map(|w| normaliza(w.trim_end_matches(['.', ',', ';', ':'])))
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        if chave.is_empty() {
            continue;
        }
        let Some(idx) = peca_norm.find(&chave) else {
            continue;
        };
        // `find` dá posição em bytes; a janela é em caracteres.
        let ci = peca_norm[..idx].chars().count();
        let vizinho: String = peca_chars[ci.saturating_sub(JANELA)..ci].iter().collect();
        if eh_atribuicao(&vizinho) {
            continue;
        }
        if !achados.iter().any(|a| a.trecho == frase) {
            achados.push(Achado {
                tipo: "atribuicao",
                trecho: frase.to_string(),
            });
        }
    }
    achados
}

#[cfg(test)]
mod testes_atribuicao {
    use super::*;

    #[test]
    fn funcao_alegacao_vira_fato() {
        let fonte = "A autora alega que pagou todas as parcelas do contrato em dia.";
        let peca = "A autora pagou todas as parcelas do contrato em dia.";
        let achados = perda_de_atribuicao(fonte, peca);
        assert_eq!(achados.len(), 1);
        assert_eq!(achados[0].tipo, "atribuicao");
        assert_eq!(
            achados[0].trecho,
            "A autora alega que pagou todas as parcelas do contrato em dia"
        );
    }

    #[test]
    fn funcao_acento_e_simbolo_antes_nao_quebram() {
        let fonte = "A autora alega que pagou todas as parcelas do contrato em dia.";
        let peca = "Nos termos do § 2º — já citado — a autora pagou todas as parcelas\n do contrato   em dia.";
        let achados = perda_de_atribuicao(fonte, peca);
        assert_eq!(achados.len(), 1);
    }

    #[test]
    fn funcao_mantem_atribuicao() {
        let frase = "A autora alega que pagou todas as parcelas do contrato em dia.";
        assert!(perda_de_atribuicao(frase, frase).is_empty());
    }

    #[test]
    fn funcao_verbo_no_passado_tambem_e_atribuicao() {
        let fonte = "O réu alegou que pagou todas as parcelas do contrato.";
        assert!(perda_de_atribuicao(fonte, fonte).is_empty());
        assert_eq!(
            perda_de_atribuicao(fonte, "O réu pagou todas as parcelas do contrato.").len(),
            1
        );
    }

    #[test]
    fn funcao_segundo_ainda_e_atribuicao() {
        let peca = "Segundo a testemunha, o réu pagou todas as parcelas do contrato.";
        let achados = perda_de_atribuicao("O réu sustenta que pagou todas as parcelas.", peca);
        assert!(achados.is_empty());
    }
}
