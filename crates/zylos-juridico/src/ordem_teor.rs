//! O que uma intimação pede e o prazo da lei para isso (F82.1). As regras são fixas e, na
//! dúvida, não nomeiam peça nenhuma.

use crate::normas::sem_acento;
use crate::prazo_escrito::fim_de;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// O prazo da lei para uma peça. `residual`: a regra geral de 5 dias, que cede ao prazo do juiz.
pub struct PrazoLegal {
    pub peca: &'static str,
    pub dias: u32,
    pub artigo: &'static str,
    pub residual: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
/// O que a intimação pede; `frase` é onde está.
pub struct Ordem {
    pub peca: Option<&'static str>,
    pub legais: Vec<PrazoLegal>,
    pub frase: Option<usize>,
    pub nota: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Quem não é `Comum` não segue os prazos do CPC.
pub enum Regime {
    Comum,
    Juizado,
    Trabalhista,
    Eleitoral,
    Penal,
}

fn legal(peca: &'static str, dias: u32, artigo: &'static str) -> PrazoLegal {
    PrazoLegal {
        peca,
        dias,
        artigo,
        residual: false,
    }
}

fn residual(peca: &'static str) -> PrazoLegal {
    PrazoLegal {
        peca,
        dias: 5,
        artigo: "art. 218, § 3º, do CPC",
        residual: true,
    }
}

fn uma(l: PrazoLegal, frase: usize) -> Ordem {
    Ordem {
        peca: Some(l.peca),
        legais: vec![l],
        frase: Some(frase),
        nota: None,
    }
}

fn tem(f: &str, ps: &[&str]) -> bool {
    ps.iter().any(|p| f.contains(p))
}

fn acha(fr: &[String], p: impl Fn(&str) -> bool) -> Option<usize> {
    fr.iter().position(|s| p(s))
}

/// O ramo do processo, pelo tribunal, pela classe e pelo órgão.
pub fn regime(tribunal: &str, orgao: &str, classe: &str) -> Regime {
    let t = sem_acento(tribunal);
    let o = sem_acento(orgao);
    let c = sem_acento(classe);
    if t.starts_with("trt") || t.starts_with("tst") {
        return Regime::Trabalhista;
    }
    if t.starts_with("tre") || t == "tse" {
        return Regime::Eleitoral;
    }
    // "Vara Cível e Criminal" não diz a matéria: aí só a classe decide.
    let crime = |s: &str| {
        tem(s, &["penal", "criminal", "crime", "violencia domestica"])
            && !s.contains("nao criminal")
    };
    if crime(&c)
        || tem(
            &c,
            &[
                "habeas corpus",
                "inquerito policial",
                "ato infracional",
                "socioeducativa",
                "infancia",
            ],
        )
        || (crime(&o) && !o.contains("civel"))
    {
        return Regime::Penal;
    }
    if o.contains("juizado")
        || c.contains("juizado")
        || o.contains("turma recursal")
        || c.contains("turma recursal")
    {
        return Regime::Juizado;
    }
    Regime::Comum
}

/// O que o teor pede e os prazos da lei. As frases vêm de [`crate::prazo_escrito::frases`].
pub fn ordem(frases: &[String], classe: &str) -> Ordem {
    let pedida = respostas(frases)
        .or_else(|| pagar_e_emendar(frases, &sem_acento(classe)))
        .or_else(|| manifestacoes(frases));
    match (pedida, decisao(frases)) {
        (Some(mut o), Some((d, final_))) => {
            // Sentença e acórdão abrem prazo de recurso mesmo com outra ordem no texto. Tutela
            // decidida, só quando a ordem é genérica: "defiro a tutela, cite-se" é contestação.
            if final_ || o.legais.iter().any(|l| l.residual) {
                o.legais.extend(d.legais);
                o.nota = o.nota.or(d.nota);
            }
            o
        }
        (Some(o), None) => o,
        (None, Some((d, _))) => d,
        (None, None) => Ordem::default(),
    }
}

/// Respostas a ato da outra parte: embargos de declaração, recurso, contestação e inicial.
fn respostas(fr: &[String]) -> Option<Ordem> {
    let ha_embargos = fr.iter().any(|f| {
        tem(f, &["embargos de declaracao", "embargos declaratorios"])
            || (f.contains("embargos") && tem(f, &["infringente", "modificativo"]))
    });
    if ha_embargos && !fr.iter().any(|f| julga_embargos(f)) {
        if let Some(frase) = acha(fr, |f| {
            tem(
                f,
                &[
                    "manifest",
                    "contrarrazoes",
                    "contra-razoes",
                    "resposta",
                    "responder",
                ],
            )
        }) {
            return Some(uma(
                legal(
                    "resposta aos embargos de declaração",
                    5,
                    "art. 1.023, § 2º, do CPC",
                ),
                frase,
            ));
        }
    }
    if let Some(frase) = acha(fr, contrarrazoes) {
        return Some(uma(
            legal(
                "contrarrazões",
                15,
                "arts. 1.010, § 1º, e 1.003, § 5º, do CPC",
            ),
            frase,
        ));
    }
    if let Some(frase) = acha(fr, replica) {
        return Some(uma(legal("réplica", 15, "arts. 350 e 351 do CPC"), frase));
    }
    if let Some(frase) = acha(fr, contestar) {
        let mut o = uma(legal("contestação", 15, "art. 335 do CPC"), frase);
        o.nota = Some("o começo do prazo de contestação pode ser outro: audiência de conciliação ou juntada da citação (arts. 231 e 335 do CPC)");
        return Some(o);
    }
    None
}

/// Pede contrarrazões ("com as contrarrazões, subam os autos" não pede).
fn contrarrazoes(f: &str) -> bool {
    ["contrarrazo", "contra-razoes", "contraminut"]
        .iter()
        .any(|p| {
            f.match_indices(p).any(|(i, _)| {
                let antes = fim_de(f.get(..i).unwrap_or_default(), 25);
                !tem(
                    antes,
                    &[
                        "com as",
                        "com ou sem",
                        "apos as",
                        "juntadas",
                        "apresentadas",
                        "decorrido",
                    ],
                )
            })
        })
}

fn replica(f: &str) -> bool {
    palavra(f, &["replica"])
        || tem(
            f,
            &[
                "impugnar a contestacao",
                "impugnacao a contestacao",
                "sobre a contestacao",
                "acerca da contestacao",
            ],
        )
}

fn contestar(f: &str) -> bool {
    const VERBOS: &[&str] = &[
        "apresentar",
        "oferecer",
        "ofertar",
        "apresente",
        "ofereca",
        "oferte",
    ];
    tem(f, &["para contestar", "querendo, contestar"])
        || (f.contains("cite-se") && f.contains("contest"))
        || ["contestacao", "defesa"].iter().any(|p| {
            f.match_indices(p)
                .any(|(i, _)| tem(fim_de(f.get(..i).unwrap_or_default(), 26), VERBOS))
        })
}

/// Alguma das palavras, inteira.
fn palavra(f: &str, ps: &[&str]) -> bool {
    f.split(|c: char| !c.is_alphanumeric())
        .any(|p| ps.contains(&p))
}

/// Pagar, impugnar o cumprimento e emendar a inicial. `classe` sem acento.
fn pagar_e_emendar(fr: &[String], classe: &str) -> Option<Ordem> {
    // Pagar.
    if let Some(i) = acha(fr, |f| {
        tem(
            f,
            &[
                "para pagar",
                "pague",
                "efetue o pagamento",
                "efetuar o pagamento",
                "promova o pagamento",
                "pagamento voluntario",
                "pagamento do debito",
                "pagar o debito",
            ],
        ) && !tem(f, &["custas", "preparo", "taxa"])
    }) {
        if classe.contains("execucao fiscal") {
            return Some(Ordem {
                peca: Some("pagamento"),
                legais: Vec::new(),
                frase: Some(i),
                nota: None,
            });
        }
        if classe.contains("titulo extrajudicial") {
            return Some(Ordem {
                peca: Some("pagamento"),
                legais: vec![
                    legal("pagamento", 3, "art. 829 do CPC"),
                    legal("embargos à execução", 15, "art. 915 do CPC"),
                ],
                frase: Some(i),
                nota: None,
            });
        }
        if classe.contains("monitoria") {
            return Some(Ordem {
                peca: Some("pagamento ou embargos à monitória"),
                legais: vec![legal(
                    "pagamento ou embargos à monitória",
                    15,
                    "arts. 701 e 702 do CPC",
                )],
                frase: Some(i),
                nota: None,
            });
        }
        if acha(fr, |f| tem(f, &["523", "cumprimento de sentenca"])).is_some()
            || classe.contains("cumprimento de sentenca")
        {
            return Some(Ordem { peca: Some("pagamento voluntário"), legais: vec![legal("pagamento voluntário", 15, "art. 523 do CPC")], frase: Some(i), nota: Some("a impugnação tem mais 15 dias úteis depois que acaba o prazo de pagar (art. 525 do CPC)") });
        }
        return Some(Ordem {
            peca: Some("pagamento"),
            legais: Vec::new(),
            frase: Some(i),
            nota: None,
        });
    }
    // Impugnar o cumprimento
    if let Some(i) = acha(fr, |f| {
        (tem(f, &["impugnacao ao cumprimento", "impugnar o cumprimento"])
            || (tem(f, &["apresentar impugnacao", "oferecer impugnacao"])
                && (fr
                    .iter()
                    .any(|g| tem(g, &["525", "cumprimento de sentenca"]))
                    || classe.contains("cumprimento de sentenca"))))
            && !tem(f, &["sobre a impugnacao"])
    }) {
        return Some(uma(
            legal(
                "impugnação ao cumprimento de sentença",
                15,
                "art. 525 do CPC",
            ),
            i,
        ));
    }
    // Emendar
    if let Some(i) = acha(fr, |f| {
        f.contains("emend") && f.contains("inicial") && !tem(f, &["emendada", "recebo a emenda"])
    }) {
        return Some(uma(legal("emenda à inicial", 15, "art. 321 do CPC"), i));
    }
    None
}
/// Manifestações, das mais específicas para a genérica.
fn manifestacoes(fr: &[String]) -> Option<Ordem> {
    if let Some(i) = acha(fr, |f| {
        (f.contains("manifest") || f.contains("impugn")) && f.contains("laudo")
    }) {
        let l = legal("manifestação sobre o laudo", 15, "art. 477, § 1º, do CPC");
        return Some(uma(l, i));
    }
    if let Some(i) = acha(fr, |f| f.contains("manifest") && f.contains("document")) {
        let l = legal(
            "manifestação sobre documentos",
            15,
            "art. 437, § 1º, do CPC",
        );
        return Some(uma(l, i));
    }
    if let Some(i) = acha(fr, |f| {
        f.contains("quesitos")
            && (f.contains("apresent") || f.contains("indic") || f.contains("formul"))
    }) {
        let l = legal(
            "quesitos e assistente técnico",
            15,
            "art. 465, § 1º, do CPC",
        );
        return Some(uma(l, i));
    }
    if let Some(i) = acha(fr, |f| {
        tem(
            f,
            &[
                "especificar provas",
                "especifiquem provas",
                "especificar as provas",
                "especifiquem as provas",
                "especificacao de provas",
                "provas que pretendem produzir",
            ],
        )
    }) {
        let l = residual("especificação de provas");
        return Some(uma(l, i));
    }
    if let Some(i) = acha(fr, |f| {
        if f.contains("manifestar") || f.contains("manifeste") || f.contains("manifestem") {
            true
        } else if f.contains("manifestacao") {
            f.contains("para") || f.contains("apresente") || f.contains("intime")
        } else {
            false
        }
    }) {
        let l = residual("manifestação");
        return Some(uma(l, i));
    }
    None
}

/// A frase decide embargos de declaração (não é "opostos embargos").
fn julga_embargos(f: &str) -> bool {
    tem(f, &["embargos de declaracao", "embargos declaratorios"])
        && tem(
            f,
            &[
                "rejeit",
                "acolh",
                "conheco",
                "conhecidos",
                "conhecer",
                "provimento",
                "desprov",
            ],
        )
}

/// O recurso que a decisão abre. O segundo valor diz se ela é sentença ou acórdão.
fn decisao(fr: &[String]) -> Option<(Ordem, bool)> {
    let recursos = |peca: &'static str, recurso: PrazoLegal, frase: usize| Ordem {
        peca: Some(peca),
        legais: vec![
            legal("embargos de declaração", 5, "art. 1.023 do CPC"),
            recurso,
        ],
        frase: Some(frase),
        nota: None,
    };
    let base = if let Some(i) = acha(fr, |f| {
        tem(
            f,
            &[
                "acordao",
                "acordam os",
                "turma, por unanimidade",
                "camara, por unanimidade",
            ],
        )
    }) {
        Some((
            recursos(
                "recurso contra acórdão",
                legal(
                    "recurso especial ou extraordinário",
                    15,
                    "art. 1.003, § 5º, do CPC",
                ),
                i,
            ),
            true,
        ))
    } else if let Some(i) = acha(fr, |f| {
        tem(
            f,
            &[
                "julgo procedente",
                "julgo improcedente",
                "julgo parcialmente procedente",
                "julgo extint",
                "resolvo o merito",
            ],
        )
    }) {
        Some((
            recursos(
                "recurso contra a sentença",
                legal("apelação", 15, "art. 1.003, § 5º, do CPC"),
                i,
            ),
            true,
        ))
    } else {
        acha(fr, |f| {
(palavra(f, &["indefiro", "defiro", "concedo", "nego", "revogo"]) && tem(f, &["tutela", "liminar"]))
// Só negar ou revogar a gratuidade admite agravo (art. 1.015, V).
|| (palavra(f, &["indefiro", "nego", "revogo"]) && tem(f, &["gratuidade", "justica gratuita"]))
})
.map(|i| (recursos("recurso contra a decisão", legal("agravo de instrumento", 15, "arts. 1.015 e 1.003, § 5º, do CPC"), i), false))
    };
    let Some(i) = acha(fr, julga_embargos) else {
        return base;
    };
    let (mut o, _) = base.unwrap_or_else(|| {
        (
            Ordem {
                frase: Some(i),
                ..Ordem::default()
            },
            true,
        )
    });
    o.nota = Some("decisão que julgou embargos de declaração: o prazo do recurso contra a decisão embargada recomeça do zero (art. 1.026 do CPC); veja qual era a decisão");
    Some((o, true))
}
