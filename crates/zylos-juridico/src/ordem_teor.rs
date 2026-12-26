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

/// Palavras de crime no órgão ou na classe.
const CRIME: &[&str] = &["penal", "criminal", "crime", "violencia domestica"];
/// Classes que são sempre penais.
const CLASSE_PENAL: &[&str] = &[
    "habeas corpus",
    "inquerito policial",
    "ato infracional",
    "socioeducativa",
    "infancia",
    "flagrante",
    "prisao preventiva",
    "prisao temporaria",
    "liberdade provisoria",
    "termo circunstanciado",
    "execucao da pena",
    "medidas protetivas",
];
fn tem_crime(s: &str) -> bool {
    tem(s, CRIME) && !s.contains("nao criminal")
}
/// Classe civil: decide antes do órgão.
fn classe_civil(c: &str) -> bool {
    tem(
        c,
        &[
            "civel",
            "fazenda publica",
            "procedimento comum",
            "cumprimento de sentenca",
            "execucao fiscal",
            "titulo extrajudicial",
            "monitoria",
            "alimentos",
            "divorcio",
            "inventario",
            "usucapiao",
            "despejo",
            "embargos de terceiro",
        ],
    )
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
    // A classe decide primeiro.
    if tem(&c, CLASSE_PENAL) || tem_crime(&c) {
        return Regime::Penal;
    }
    // O órgão que também julga matéria civil não diz qual é o caso ([`pode_ser_penal`]).
    if tem_crime(&o) && !classe_civil(&c) && !tem(&o, &["civel", "fazenda publica"]) {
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
/// Órgão com palavra de crime e classe nem civil nem penal.
pub fn pode_ser_penal(orgao: &str, classe: &str) -> bool {
    let o = sem_acento(orgao);
    let c = sem_acento(classe);
    tem_crime(&o) && !classe_civil(&c) && !tem(&c, CLASSE_PENAL) && !tem_crime(&c)
}
/// O teor fala em processo criminal e a classe não diz que ele é civil ("OUTROS" em vara única).
pub fn teor_penal(limpo: &str, classe: &str) -> bool {
    const SINAIS: &[&str] = &[
        "reu preso",
        "re presa",
        "reus presos",
        "acusado",
        "acusada",
        "resposta a acusacao",
        "recebo a denuncia",
        "recebimento da denuncia",
        "acao penal",
        "codigo penal",
        "processo penal",
        "prisao preventiva",
        "prisao em flagrante",
        "maria da penha",
        "medida protetiva",
        "medidas protetivas",
    ];
    !classe_civil(&sem_acento(classe)) && tem(limpo, SINAIS)
}

/// O que o teor pede e os prazos da lei. As frases vêm de [`crate::prazo_escrito::frases`].
pub fn ordem(frases: &[String], classe: &str) -> Ordem {
    // A lista de anexos do PJe traz nomes de peças que ninguém pediu.
    let sem_anexos: Vec<String> = frases
        .iter()
        .map(
            |f| match f.split_once("documentos associados ao processo") {
                Some((antes, _)) => antes.to_owned(),
                None => f.clone(),
            },
        )
        .collect();
    let frases = sem_anexos.as_slice();
    let pedida = respostas(frases)
        .or_else(|| pagar_e_emendar(frases, &sem_acento(classe)))
        .or_else(|| manifestacoes(frases));
    let pedida = com_perito(pedida, frases);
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

/// Junta ao que foi pedido o prazo que a nomeação do perito abre.
fn com_perito(pedida: Option<Ordem>, frases: &[String]) -> Option<Ordem> {
    let Some(i) = acha(frases, nomeia_perito) else {
        return pedida;
    };
    const ARTIGO: &str = "art. 465, § 1º, do CPC";
    let l = legal(
        "impugnar o perito, indicar assistente e quesitos",
        15,
        ARTIGO,
    );
    let Some(mut o) = pedida else {
        return Some(uma(l, i));
    };
    if !o.legais.iter().any(|x| x.artigo == ARTIGO) {
        o.legais.push(l);
    }
    Some(o)
}

/// O teor é de sentença ou acórdão, e não só o julgamento de embargos.
pub(crate) fn e_final(fr: &[String]) -> bool {
    decisao(fr).is_some_and(|(o, final_)| final_ && !o.legais.is_empty())
}

/// A frase manda citar alguém ou é a própria citação.
pub(crate) fn manda_citar(f: &str) -> bool {
    palavra(f, &["cite", "citem", "citar", "cito"])
        || tem(
            f,
            &[
                "fica citad",
                "ficam citad",
                "citacao do",
                "citacao da ",
                "citacao das ",
            ],
        )
}

/// Julga o caso, como sentença.
fn sentencia(f: &str) -> bool {
    (palavra(f, &["julgo"]) && tem(f, &["procedente", "extint"]))
        || tem(
            f,
            &[
                "extingo o",
                "declaro extint",
                "resolvo o merito",
                "homologo por sentenca",
            ],
        )
}

/// Só o acórdão tem isto depois da sentença que ele relata.
fn julga_recurso(f: &str) -> bool {
    palavra(f, &["voto", "acordam", "decidem"])
        || tem(
            f,
            &[
                "nego provimento",
                "dou provimento",
                "dou parcial provimento",
                "negar provimento",
                "dar provimento",
                "dar parcial provimento",
                "negar-lhe provimento",
                "dar-lhe provimento",
                "manter a sentenca",
                "mantida a sentenca",
                "reformar a sentenca",
                "reformada a sentenca",
            ],
        )
}

/// Decide pedido de urgência.
fn decide_urgencia(f: &str) -> bool {
    palavra(f, &["indefiro", "defiro", "concedo", "nego", "revogo"])
        && tem(f, &["tutela", "liminar"])
}

/// A frase trata de responder a um recurso.
pub(crate) fn responde_recurso(f: &str) -> bool {
    contrarrazoes(f)
        || (tem(f, &["recurso", "apelacao", "embargos"])
            && tem(f, &["contrari", "recorrid", "apelad", "embargad"]))
}

/// O recurso é só uma hipótese. "Interposto" e "opostos" sozinhos são de recurso que já existe.
pub(crate) fn se_vier_recurso(f: &str) -> bool {
    tem(
        f,
        &[
            "havendo",
            "caso haja",
            "caso seja",
            "se houver",
            "eventual",
            "em caso de",
            "na hipotese de",
            "sobrevindo",
        ],
    )
}

/// O juiz nomeou perito: as partes têm 15 dias para impugnar, indicar assistente e dar quesitos.
fn nomeia_perito(f: &str) -> bool {
    (palavra(f, &["nomeio"]) && palavra(f, &["perito", "perita"]))
        || tem(
            f,
            &[
                "designo perit",
                "designo o perit",
                "designo a perit",
                "designo como perit",
            ],
        )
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
        let mut o = Ordem {
            peca: Some("pagamento"),
            frase: Some(i),
            ..Ordem::default()
        };
        if classe.contains("titulo extrajudicial") {
            o.legais = vec![
                legal("pagamento", 3, "art. 829 do CPC"),
                legal("embargos à execução", 15, "art. 915 do CPC"),
            ];
        } else if classe.contains("monitoria") {
            o.peca = Some("pagamento ou embargos à monitória");
            o.legais = vec![legal(
                "pagamento ou embargos à monitória",
                15,
                "arts. 701 e 702 do CPC",
            )];
        } else if !classe.contains("execucao fiscal")
            && (classe.contains("cumprimento de sentenca")
                || fr
                    .iter()
                    .any(|f| tem(f, &["523", "cumprimento de sentenca"])))
        {
            o.peca = Some("pagamento voluntário");
            o.legais = vec![legal("pagamento voluntário", 15, "art. 523 do CPC")];
            o.nota = Some("a impugnação tem mais 15 dias úteis depois que acaba o prazo de pagar (art. 525 do CPC)");
        }
        return Some(o);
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
        tem(f, &["manifestar", "manifeste", "manifestem"])
            || (f.contains("manifestacao") && tem(f, &["para", "apresente", "intime"]))
    }) {
        let l = residual("manifestação");
        return Some(uma(l, i));
    }
    if let Some(i) = acha(fr, |f| {
        f.contains("intim")
            && tem(
                f,
                &[
                    "para juntar",
                    "para que junte",
                    "para apresentar",
                    "para que apresente",
                    "para trazer",
                    "para comprovar",
                    "para que comprove",
                ],
            )
    }) {
        return Some(uma(residual("cumprir o que o juiz pediu"), i));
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
    // Sentença, decisão de urgência e ordem de citar copiam ementas ("ACÓRDÃO DO TRIBUNAL", "por
    // unanimidade"). Se a ordem vem depois, o acórdão é o copiado; no próprio, o relato vem antes.
    let copiado = |i: usize| {
        let cabecalho = i == 0 && fr.first().is_some_and(|f| f.starts_with("acordao"));
        let depois = fr.get(i..).unwrap_or_default();
        let sentenca = depois
            .iter()
            .rposition(|f| sentencia(f))
            .is_some_and(|j| !depois.iter().skip(j).any(|f| julga_recurso(f)));
        !cabecalho
            && (sentenca
                || depois
                    .iter()
                    .any(|f| decide_urgencia(f) || palavra(f, &["cite", "citem"])))
    };
    let base = if let Some(i) = acha(fr, |f| {
        f.starts_with("acordao") || tem(f, &["acordam", "por unanimidade", "por maioria"])
    })
    .filter(|i| !copiado(*i))
    {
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
    } else if let Some(i) = acha(fr, sentencia) {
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
            decide_urgencia(f)
// Só negar ou revogar a gratuidade admite agravo (art. 1.015, V).
|| (palavra(f, &["indefiro", "nego", "revogo"]) && tem(f, &["gratuidade", "justica gratuita"]))
        })
        .map(|i| {
            (
                recursos(
                    "recurso contra a decisão",
                    legal(
                        "agravo de instrumento",
                        15,
                        "arts. 1.015 e 1.003, § 5º, do CPC",
                    ),
                    i,
                ),
                false,
            )
        })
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

#[cfg(test)]
mod tests_regime {
    use super::*;
    #[test]
    fn juizado_fazenda() {
        assert_eq!(
            regime(
                "",
                "Juizado Especial Criminal e Fazenda Pública",
                "Procedimento do Juizado Especial da Fazenda Pública"
            ),
            Regime::Juizado
        );
    }
    #[test]
    fn vara_criminal_sem_classe() {
        assert_eq!(regime("", "Vara Criminal", ""), Regime::Penal);
    }
    #[test]
    fn vara_criminal_classe_civil() {
        assert_eq!(
            regime("", "Vara Criminal", "Cumprimento de Sentença"),
            Regime::Comum
        );
    }
    #[test]
    fn mandado_de_seguranca_segue_o_orgao() {
        // Pode ser contra ato de juiz criminal: a classe não decide.
        assert_eq!(
            regime("", "Vara Criminal", "Mandado de Segurança"),
            Regime::Penal
        );
    }
    #[test]
    fn plantao_flagrante() {
        assert_eq!(
            regime("", "Plantão", "Auto de Prisão em Flagrante"),
            Regime::Penal
        );
    }
    #[test]
    fn vara_criminal_fazenda() {
        assert_ne!(
            regime("", "Vara Criminal e Fazenda Pública", ""),
            Regime::Penal
        );
        assert!(pode_ser_penal("Vara Criminal e Fazenda Pública", ""));
    }
}
