//! Datas e valores na prosa (F66.8): extrai da peça valores em dinheiro, datas e quantidades
//! com unidade, e aponta os que não têm apoio nos textos do caso.

/// Um número achado na prosa.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Numero {
    /// "valor", "data" ou "quantidade".
    pub tipo: &'static str,
    pub bruto: String,
    pub canonico: String,
}

/// Dinheiro e porcentagem.
static RE_VALOR: std::sync::OnceLock<Option<regex::Regex>> = std::sync::OnceLock::new();

fn valores(texto: &str) -> Vec<(usize, Numero)> {
    let Some(re) = RE_VALOR
    .get_or_init(|| {
      regex::Regex::new(
        r"(?i)R\$\s?(?:\d{1,3}(?:\.\d{3})+|\d+)(?:,\d{2})?|\b\d+(?:,\d+)?\s?(?:mil|milh(?:ão|ões))\s+(?:de\s+)?reais\b|\b\d+(?:,\d+)?\s?%",
      )
      .ok()
    })
    .as_ref()
 else {
    return Vec::new();
 };
    let mut saida: Vec<(usize, Numero)> = Vec::new();
    for m in re.find_iter(texto) {
        let bruto = m.as_str().to_string();
        let canonico = crate::caso::valor_normalizado(&bruto);
        saida.push((
            m.start(),
            Numero {
                tipo: "valor",
                bruto,
                canonico,
            },
        ));
    }
    saida
}

const MESES: [&str; 12] = [
    "janeiro",
    "fevereiro",
    "marco",
    "abril",
    "maio",
    "junho",
    "julho",
    "agosto",
    "setembro",
    "outubro",
    "novembro",
    "dezembro",
];
const PADRAO: &str =
    r"(?i)\b(\d{1,2})[/.](\d{1,2})[/.](\d{4})\b|\b(\d{1,2})º?\s+de\s+(\p{L}+)\s+de\s+(\d{4})\b";
static RE_DATA: std::sync::OnceLock<Option<regex::Regex>> = std::sync::OnceLock::new();
fn re() -> Option<&'static regex::Regex> {
    RE_DATA
        .get_or_init(|| regex::Regex::new(PADRAO).ok())
        .as_ref()
}
fn datas(texto: &str) -> Vec<(usize, Numero)> {
    let mut out = Vec::new();
    let Some(re) = re() else { return out };
    for c in re.captures_iter(texto) {
        let Some(m) = c.get(0) else { continue };
        let (dia, mes, ano) = if let (Some(d), Some(mo), Some(a)) = (
            c.get(1).and_then(|g| g.as_str().parse::<u32>().ok()),
            c.get(2).and_then(|g| g.as_str().parse::<u32>().ok()),
            c.get(3).and_then(|g| g.as_str().parse::<u32>().ok()),
        ) {
            (d, mo, a)
        } else {
            let Some(d) = c.get(4).and_then(|g| g.as_str().parse::<u32>().ok()) else {
                continue;
            };
            let Some(a) = c.get(6).and_then(|g| g.as_str().parse::<u32>().ok()) else {
                continue;
            };
            let Some(g) = c.get(5) else { continue };
            let nome = g.as_str().to_lowercase().replace('ç', "c");
            let Some(i) = MESES.iter().position(|s| *s == nome) else {
                continue;
            };
            (d, i as u32 + 1, a)
        };
        if !(1..=31).contains(&dia) || !(1..=12).contains(&mes) {
            continue;
        }
        out.push((
            m.start(),
            Numero {
                tipo: "data",
                bruto: m.as_str().to_owned(),
                canonico: format!("{:04}-{:02}-{:02}", ano, mes, dia),
            },
        ));
    }
    out
}

/// Quantidades com unidade da prosa: "30 dias", "1 mês", "30 (trinta) dias".
static QUANT: std::sync::OnceLock<Option<regex::Regex>> = std::sync::OnceLock::new();

fn singular(u: &str) -> &'static str {
    let u = u.to_ascii_lowercase();
    if u.starts_with('d') {
        "dia"
    } else if u.starts_with('m') {
        "mes"
    } else if u.starts_with('a') {
        "ano"
    } else if u.starts_with('p') {
        "parcela"
    } else if u.starts_with('h') {
        "hora"
    } else {
        "semana"
    }
}

fn quantidades(texto: &str) -> Vec<(usize, Numero)> {
    let re = QUANT.get_or_init(|| {
regex::Regex::new(
 r#"(?i)\b(\d+)\s*(?:\(\s*\p{L}+(?:-\p{L}+)?\s*\)\s*)?(dias?|m[eê]s(?:es)?|anos?|parcelas?|horas?|semanas?)\b"#,
  )
 .ok()
});
    let mut out = Vec::new();
    if let Some(re) = re.as_ref() {
        for c in re.captures_iter(texto) {
            let Some(m) = c.get(0) else { continue };
            let unid = c.get(2).map(|u| &texto[u.start()..u.end()]).unwrap_or("");
            out.push((
                m.start(),
                Numero {
                    tipo: "quantidade",
                    canonico: format!("{} {}", &c[1], singular(unid)),
                    bruto: m.as_str().to_string(),
                },
            ));
        }
    }
    out
}

/// Valores, datas e quantidades com unidade da prosa, em ordem, sem sobreposição.
pub fn numeros(texto: &str) -> Vec<Numero> {
    let mut tudo = valores(texto);
    tudo.extend(datas(texto));
    tudo.extend(quantidades(texto));
    tudo.sort_by_key(|(pos, n)| (*pos, std::cmp::Reverse(n.bruto.len())));
    let mut out = Vec::new();
    let mut fim = 0usize;
    for (pos, n) in tudo {
        if pos >= fim {
            fim = pos + n.bruto.len();
            out.push(n);
        }
    }
    out
}

/// Os números da peça sem apoio em nenhum texto do caso (pelo canônico).
/// Nunca reprovam: o que está entre aspas (citação), número de
/// artigo/parágrafo/inciso ("art. 5º", "§ 2º"), "fls. 12", número de
/// lei/súmula/decreto ("Lei nº 8.078/90", "Súmula 7"), número de
/// processo CNJ e anos soltos. Duplicatas saem uma vez.
pub fn sem_apoio(peca: &str, apoios: &[String]) -> Vec<Numero> {
    fn isencoes() -> Option<&'static regex::Regex> {
        static R: std::sync::OnceLock<Option<regex::Regex>> = std::sync::OnceLock::new();
        R.get_or_init(|| {
           regex::Regex::new(
               r#"(?i)"[^"\n]*"|“[^”]*”|\bart(?:igo)?s?\.?\s*\d[\d.]*º?|§+\s*\d+º?|\bfls?\.\s*\d+(?:\s*[–-]\s*\d+)?|\b(?:lei|decreto|súmula|sumula)(?:\s+complementar)?\s*(?:n[º°o.]*\s*)?\d[\d.]*(?:/\d{2,4})?|\b\d{7}-\d{2}\.\d{4}\.\d\.\d{2}\.\d{4}\b"#,
           )
           .ok()
       })
       .as_ref()
    }

    let conhecido: std::collections::HashSet<String> = apoios
        .iter()
        .flat_map(|a| numeros(a))
        .map(|n| n.canonico)
        .collect();

    let texto = match isencoes() {
        Some(r) => r
            .replace_all(peca, |c: &regex::Captures| {
                " ".repeat(c.get(0).map_or(0, |m| m.as_str().len()))
            })
            .into_owned(),
        None => peca.to_string(),
    };

    let mut vistos = std::collections::HashSet::new();
    let mut fora: Vec<Numero> = Vec::new();
    for n in numeros(&texto) {
        if conhecido.contains(&n.canonico) {
            continue;
        }
        if !vistos.insert(n.canonico.clone()) {
            continue;
        }
        fora.push(n);
    }
    fora
}

#[cfg(test)]
mod testes {
    use super::*;

    fn apoios(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn valor_coberto_por_apoio() {
        assert!(sem_apoio("cobra R$ 1.000,00", &apoios(&["1 mil reais"])).is_empty());
    }

    #[test]
    fn data_coberta_por_apoio() {
        assert!(sem_apoio("em 13 de agosto de 2026", &apoios(&["13/08/2026"])).is_empty());
    }

    #[test]
    fn valor_sem_milhar_e_aspa_aberta() {
        let r = sem_apoio("cobra R$ 10000 e diz \"isto\nR$ 7,00", &apoios(&["R$ 100"]));
        let brutos: Vec<&str> = r.iter().map(|n| n.bruto.as_str()).collect();
        assert_eq!(brutos, ["R$ 10000", "R$ 7,00"]);
    }

    #[test]
    fn valor_sem_apoio() {
        let r = sem_apoio("cobra R$ 5.000,00", &[]);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].bruto, "R$ 5.000,00");
    }

    #[test]
    fn isencoes_de_artigo_lei_fls_e_processo() {
        assert!(sem_apoio(
            "art. 1.001, Lei nº 8.078/90, fls. 12 e processo 0000000-00.2026.8.26.0100",
            &[]
        )
        .is_empty());
    }

    #[test]
    fn citacao_ignorada() {
        assert!(sem_apoio("o laudo diz \"R$ 9.999,00\"", &[]).is_empty());
    }

    #[test]
    fn quantidade_coberta_por_apoio() {
        assert!(sem_apoio("prazo de 30 dias", &apoios(&["prazo de 30 (trinta) dias"])).is_empty());
    }
}
