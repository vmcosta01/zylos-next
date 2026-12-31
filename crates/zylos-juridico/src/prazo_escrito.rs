//! Os prazos que o juiz escreveu no teor da intimação (F82.1): dias, horas ou data certa, em
//! algarismo ou por extenso. Lógica pura, sem modelo.

use crate::normas::sem_acento;
use chrono::NaiveDate;
use regex::{Captures, Regex};
use std::sync::OnceLock;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Em que o prazo é contado.
pub enum Unidade {
    DiasUteis,
    DiasCorridos,
    Horas,
    Ate(NaiveDate),
}
#[derive(Debug, Clone, PartialEq, Eq)]
/// Um prazo escrito no teor; `frase` é o índice em [`frases`].
pub struct Escrito {
    pub quantidade: u32,
    pub unidade: Unidade,
    pub trecho: String,
    pub frase: usize,
    /// O juiz escreveu "úteis": vale em qualquer ramo.
    pub uteis: bool,
    /// A quem o prazo foi dado, quando é ente público ou auxiliar do juízo, e não a parte.
    pub terceiro: Option<String>,
    /// A parte a quem a ordem foi dada, como está no teor ("executado").
    pub parte: Option<String>,
    /// "Após, intime-se o credor em 5 dias": só corre depois de outro ato.
    pub depois: bool,
    /// A frase parece relatório: conta, com ressalva.
    pub relato: bool,
}
static HTML: OnceLock<Option<Regex>> = OnceLock::new();
fn html() -> Option<&'static Regex> {
    HTML.get_or_init(|| Regex::new(r"<[^>]*>").ok()).as_ref()
}
/// O teor sem marcação, em minúsculas, sem acento e com um espaço só.
pub fn limpar(texto: &str) -> String {
    let mut s = texto.replace("&nbsp;", " ");
    if let Some(re) = html() {
        s = re.replace_all(&s, " ").into_owned();
    }
    // "Cite(m)-se", com ou sem espaço, é "cite-se".
    static PLURAL: OnceLock<Option<Regex>> = OnceLock::new();
    if let Some(re) = PLURAL.get_or_init(|| Regex::new(r"(?i)\s?\(\s?m\s?\)\s?-\s?se\b").ok()) {
        s = re.replace_all(&s, "-se").into_owned();
    }
    let mut out = String::with_capacity(s.len());
    let mut espaco = false;
    for c in sem_acento(&s).chars() {
        if c.is_whitespace() {
            espaco = true;
        } else {
            if espaco && !out.is_empty() {
                out.push(' ');
            }
            out.push(c);
            espaco = false;
        }
    }
    out
}
fn eh_abrev(palavra: &str) -> bool {
    matches!(
        palavra,
        "art"
            | "arts"
            | "n"
            | "no"
            | "nº"
            | "inc"
            | "al"
            | "dr"
            | "dra"
            | "fl"
            | "fls"
            | "sr"
            | "sra"
            | "exmo"
            | "exma"
            | "p"
            | "cf"
            | "c"
            | "v"
            | "id"
            | "par"
    )
}
/// Guarda a frase; a que começa com "prazo" completa a anterior.
fn guardar(out: &mut Vec<String>, frase: &str) {
    let f = frase.trim();
    if f.is_empty() {
        return;
    }
    match out.last_mut() {
        Some(u) if f.starts_with("prazo") => {
            u.push_str(". ");
            u.push_str(f);
        }
        _ => out.push(f.to_owned()),
    }
}
/// As frases do teor limpo. Não corta em abreviação nem antes de número ("art. 523").
pub fn frases(limpo: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut acc = String::new();
    let mut chars = limpo.chars().peekable();
    while let Some(c) = chars.next() {
        if matches!(c, '.' | ';') && chars.peek() == Some(&' ') {
            let numero = chars.clone().nth(1).is_some_and(|p| p.is_ascii_digit());
            let palavra = acc.rsplit([' ', '(']).next().unwrap_or_default();
            if !numero && !(c == '.' && eh_abrev(palavra)) {
                guardar(&mut out, &acc);
                acc.clear();
                continue;
            }
        }
        acc.push(c);
    }
    guardar(&mut out, &acc);
    out
}
fn unidade_extenso(s: &str) -> Option<u32> {
    Some(match s {
        "um" | "uma" => 1,
        "dois" | "duas" => 2,
        "tres" => 3,
        "quatro" => 4,
        "cinco" => 5,
        "seis" => 6,
        "sete" => 7,
        "oito" => 8,
        "nove" => 9,
        _ => return None,
    })
}
/// O número por extenso, de 1 a 99 ("quinze", "quarenta e oito").
pub(crate) fn extenso(s: &str) -> Option<u32> {
    let s = s.trim();
    if let Some((dezena, unidade)) = s.split_once(" e ") {
        let d = extenso(dezena).filter(|d| *d >= 20 && d % 10 == 0)?;
        return Some(d + unidade_extenso(unidade)?);
    }
    Some(match s {
        "dez" => 10,
        "onze" => 11,
        "doze" => 12,
        "treze" => 13,
        "quatorze" | "catorze" => 14,
        "quinze" => 15,
        "dezesseis" => 16,
        "dezessete" => 17,
        "dezoito" => 18,
        "dezenove" => 19,
        "vinte" => 20,
        "trinta" => 30,
        "quarenta" => 40,
        "cinquenta" => 50,
        "sessenta" => 60,
        "setenta" => 70,
        "oitenta" => 80,
        "noventa" => 90,
        outro => return unidade_extenso(outro),
    })
}
/// O pedaço de regex que casa o que [`extenso`] lê.
pub(crate) const EXTENSO: &str = "(?:(?:(?:vinte|trinta|quarenta|cinquenta|sessenta|setenta|oitenta|noventa)(?: e (?:uma|um|dois|duas|tres|quatro|cinco|seis|sete|oito|nove))?)|dezesseis|dezessete|dezoito|dezenove|dez|onze|doze|treze|quatorze|catorze|quinze|uma|um|dois|duas|tres|quatro|cinco|seis|sete|oito|nove)";
/// Os últimos `n` caracteres.
pub(crate) fn fim_de(s: &str, n: usize) -> &str {
    match s.char_indices().rev().nth(n.saturating_sub(1)) {
        Some((i, _)) => s.get(i..).unwrap_or_default(),
        None => s,
    }
}
/// O prazo é o do próprio edital ("por edital, com prazo de 20 dias"), e não o da ordem que
/// ele leva ("por edital para, no prazo de 15 dias, pagar").
fn prazo_do_edital(antes: &str) -> bool {
    fim_de(antes, 80)
        .rsplit_once("edital")
        .is_some_and(|(_, meio)| {
            ![
                "para, ", "para que", "pagar", "pague", "contest", "manifest", "apresent", "cumpr",
            ]
            .iter()
            .any(|p| meio.contains(p))
        })
}
/// "Prisão civil do executado pelo prazo de 30 dias": entre a prisão e o número só há palavras de
/// duração. Qualquer outra palavra ("sob pena de prisão, deve quitar em 3 dias") pode ser ordem.
fn tempo_de_prisao(antes: &str) -> bool {
    const DURACAO: &[&str] = &[
        "civil",
        "do",
        "da",
        "de",
        "o",
        "a",
        "e",
        "em",
        "por",
        "pelo",
        "pela",
        "no",
        "prazo",
        "periodo",
        "tempo",
        "regime",
        "fechado",
        "semiaberto",
        "aberto",
        "inicial",
        "executado",
        "devedor",
        "alimentante",
        "reu",
        "requerido",
        "maximo",
        "minimo",
        "total",
        "simples",
    ];
    ["prisao", "detencao", "reclusao"]
        .iter()
        .filter_map(|p| antes.rsplit_once(p))
        .any(|(_, meio)| {
            meio.split(|c: char| !c.is_alphanumeric())
                .filter(|p| !p.is_empty())
                .all(|p| DURACAO.contains(&p))
        })
}
/// Os tempos de prisão do teor, que não viram prazo, para avisar que ficaram de fora.
pub(crate) fn tempos_de_prisao(limpo: &str) -> Vec<String> {
    let Some(prazo) = regex_prazo() else {
        return Vec::new();
    };
    frases(limpo)
        .into_iter()
        .filter(|f| {
            prazo
                .find_iter(f)
                .any(|m| tempo_de_prisao(f.get(..m.start()).unwrap_or_default()))
        })
        .collect()
}
/// O que vem antes mostra que não é prazo para a parte (suspensão, edital, multa, pena).
fn outro_assunto(antes: &str) -> bool {
    let perto = fim_de(antes, 60);
    ["suspen", "sobrest", "arquiv", "aguard", "validade"]
        .iter()
        .any(|p| perto.contains(p))
        || prazo_do_edital(antes)
        || tempo_de_prisao(antes)
        || ["multa ", "limitada ", "limitado "]
            .iter()
            .any(|p| antes.ends_with(p))
}
/// Os prazos escritos no teor já limpo, na ordem do texto (as datas certas por último em cada
/// frase). Algarismo e extenso que divergem viram dois prazos.
pub fn achar(limpo: &str) -> Vec<Escrito> {
    let mut saida: Vec<Escrito> = Vec::new();
    let mut por = |e: Escrito| {
        if !saida.iter().any(|x| {
            (x.quantidade, x.unidade, x.frase, &x.terceiro)
                == (e.quantidade, e.unidade, e.frase, &e.terceiro)
        }) {
            saida.push(e);
        }
    };
    let (Some(prazo), Some(data)) = (regex_prazo(), regex_data()) else {
        return Vec::new();
    };
    let todas = frases(limpo);
    for (i, frase) in todas.iter().enumerate() {
        for cap in prazo.captures_iter(frase) {
            let Some(m) = cap.get(0) else { continue };
            let modo = cap.name("mod").map_or("", |x| x.as_str());
            let antes = frase.get(..m.start()).unwrap_or_default();
            if modo == "-multa" || outro_assunto(antes) {
                continue;
            }
            let unidade = if cap.name("u").is_some_and(|u| u.as_str().starts_with('h')) {
                Unidade::Horas
            } else if matches!(modo, " corridos" | " continuos") {
                Unidade::DiasCorridos
            } else {
                Unidade::DiasUteis
            };
            let algarismo = cap
                .name("n1")
                .or(cap.name("n2"))
                .and_then(|x| x.as_str().parse().ok());
            let palavra = cap
                .name("x1")
                .or(cap.name("x2"))
                .and_then(|x| extenso(x.as_str()));
            for q in [algarismo, palavra].into_iter().flatten() {
                por(Escrito {
                    quantidade: q,
                    unidade,
                    trecho: m.as_str().trim().to_owned(),
                    frase: i,
                    uteis: modo == " uteis",
                    terceiro: dirigido_a_terceiro(antes),
                    parte: parte_da_ordem(antes),
                    depois: so_depois(antes),
                    relato: relato(frase) == Relato::Talvez || ja_dado(antes),
                });
            }
        }
        for cap in data.captures_iter(frase) {
            if let (Some(d), Some(m)) = (data_de(&cap), cap.get(0)) {
                let antes = frase.get(..m.start()).unwrap_or_default();
                por(Escrito {
                    quantidade: 0,
                    unidade: Unidade::Ate(d),
                    trecho: m.as_str().trim().to_owned(),
                    frase: i,
                    uteis: false,
                    terceiro: dirigido_a_terceiro(antes),
                    parte: parte_da_ordem(antes),
                    depois: false,
                    relato: relato(frase) == Relato::Talvez || ja_dado(antes),
                });
            }
        }
    }
    herdar_condicao(&todas, &mut saida);
    saida
}
/// "Pague em 15 dias. Não havendo pagamento, anote-se. Ao credor em 5 dias.": a condição está na
/// frase anterior, e a do credor continua o que ela disse. Só vale quando o ato esperado também
/// tem prazo no texto; sem ele, "decorrido o prazo" conta o que já passou.
fn herdar_condicao(frases: &[String], saida: &mut [Escrito]) {
    static CONDICAO: OnceLock<Option<Regex>> = OnceLock::new();
    static CONTINUA: OnceLock<Option<Regex>> = OnceLock::new();
    let (Some(condicao), Some(continua)) = (
        CONDICAO
            .get_or_init(|| Regex::new(r"^(?:nao (?:havendo|efetuado|realizado|ocorrendo|sendo) (?:o |a )?(?:pag|manifest|cumpr|respost|deposit)|decorrido|transcorrido|findo)").ok())
            .as_ref(),
        CONTINUA
            .get_or_init(|| Regex::new(r"^(?:vista )?(?:ao|a parte|a) (?:credor|exequente|autor|requerente)").ok())
            .as_ref(),
    ) else {
        return;
    };
    let com_prazo: Vec<usize> = saida
        .iter()
        .filter(|e| !e.relato)
        .map(|e| e.frase)
        .collect();
    for e in saida.iter_mut() {
        let anterior = e.frase.checked_sub(1).and_then(|i| frases.get(i));
        let herda = anterior.is_some_and(|f| condicao.is_match(f))
            && frases.get(e.frase).is_some_and(|f| continua.is_match(f))
            && com_prazo.iter().any(|f| f + 1 < e.frase);
        e.depois |= herda && !matches!(e.unidade, Unidade::Ate(_));
    }
}
/// A data dos grupos 1 a 6 de [`DATA`].
fn data_de(cap: &Captures<'_>) -> Option<NaiveDate> {
    let n = |k: usize| cap.get(k).and_then(|x| x.as_str().parse::<u32>().ok());
    let mes = n(2).or_else(|| cap.get(5).and_then(|x| mes(x.as_str())))?;
    let ano = i32::try_from(n(3).or(n(6))?).ok()?;
    NaiveDate::from_ymd_opt(ano, mes, n(1).or(n(4))?)
}
/// Quem recebeu a última ordem antes do prazo, se for ente público ou auxiliar do juízo. Na
/// dúvida (a parte também aparece entre a ordem e o prazo), `None`: o prazo é tratado como seu.
fn dirigido_a_terceiro(antes: &str) -> Option<String> {
    entrega_do_laudo(antes).or_else(|| ordem_a_terceiro(antes))
}
/// "O perito entregará o laudo em 30 dias": prazo do perito, dito sem ordem. Entre a entrega e o
/// número só cabem estas palavras; qualquer outra pode ser ordem para a parte falar do laudo.
fn entrega_do_laudo(antes: &str) -> Option<String> {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"\b(?:perit[oa](?: judicial| nomead[oa])? (?:devera |tera de |ira )?(?:entreg|apresent|junt|conclu|elabor)[a-z]*|(?:entrega|apresentacao|juntada|conclusao) d[oe] laudo|laudo (?:pericial )?(?:sera |devera ser )(?:entregue|apresentado|juntado|concluido))(?: (?:aos autos|em juizo|o|seu|do|laudo|pericial|no|na))*,? *$").ok()
    })
    .as_ref()
    .is_some_and(|r| r.is_match(antes))
    .then(|| "perito".to_owned())
}
fn ordem_a_terceiro(antes: &str) -> Option<String> {
    static R: OnceLock<Option<(Regex, Regex, Regex)>> = OnceLock::new();
    let (ordem, ente, parte) = R
        .get_or_init(|| {
            Some((
                Regex::new(r"\b(?:intim(?:e-se|em-se|ar|o)|notifi(?:que|quem)-se|notificar|oficie-se|requisite-se|determin(?:o|ar|ando)|cumpra(?:-se)?|cit(?:e-se|em-se|ar))\b").ok()?,
                Regex::new(r"^,? ?(?:pessoalmente )?(?:que )?(?:(?:a|ao|aos|o|os|as) )?(?:parte )?(?:(?:requerid|executad|demandad|impetrad)[oa] )?(municipio|estado|uniao|fazenda publica|inss|autarquia|ente publico|orgao|secretaria|autoridade|departamento|prefeitura|procuradoria|detran|perit[oa]|cartorio|ministerio publico|delegad[oa]|delegacia)\b(?: (?:reu|re|requerid[oa]|executad[oa]|demandad[oa]|impetrad[oa])\b)?").ok()?,
                Regex::new(r"\b(?:partes?|autor(?:a|es)?|reus?|res?|requer(?:entes?|id[oa]s?)|exequentes?|executad[oa]s?|demandad[oa]s?|impetrantes?|embargantes?|embargad[oa]s?|apelad[oa]s?|agravad[oa]s?|recorrid[oa]s?|advogad[oa]s?|patron[oa]s?|defesa|defensoria|interessad[oa]s?)\b").ok()?,
            ))
        })
        .as_ref()?;
    let mut fim = None;
    for m in ordem.find_iter(antes) {
        // "Intime-se o Município para que cumpra": o verbo continua a ordem anterior.
        let continua = m.as_str() == "cumpra"
            && fim.is_some_and(|f| antes.get(f..m.start()).is_some_and(|t| t.contains(" que")));
        if !continua {
            fim = Some(m.end());
        }
    }
    let resto = antes.get(fim?..)?;
    let cap = ente.captures(resto)?;
    let depois = resto.get(cap.get(0)?.end()..)?;
    (!parte.is_match(depois)).then(|| cap.get(1).map(|m| m.as_str().to_owned()))?
}
/// A primeira parte citada depois da última ordem que vem antes do prazo.
pub(crate) fn parte_da_ordem(antes: &str) -> Option<String> {
    static R: OnceLock<Option<(Regex, Regex)>> = OnceLock::new();
    let (ordem, parte) = R
        .get_or_init(|| {
            Some((
                Regex::new(r"\b(?:intim(?:e|em|ar|o|ad[oa]s?)|cit(?:e|em|ar|ad[oa]s?)|manifestem?|digam?|pague|comprove|apresentem?|cumpra|notifique|determino)\b").ok()?,
                Regex::new(r"\b(ambas as partes|as partes|autor(?:a|es)?|reus?|re|requer(?:entes?|id[oa]s?)|exequentes?|executad[oa]s?|credor(?:a|es)?|devedor(?:a|es)?|demandad[oa]s?|impetrantes?|impetrad[oa]s?|embargantes?|embargad[oa]s?|apelantes?|apelad[oa]s?|agravantes?|agravad[oa]s?|recorrentes?|recorrid[oa]s?|inventariante)\b").ok()?,
            ))
        })
        .as_ref()?;
    let fim = ordem.find_iter(antes).last().map(|m| m.end())?;
    let cap = parte.captures(antes.get(fim..)?)?;
    cap.get(1).map(|m| m.as_str().to_owned())
}
/// A ordem só vale depois de outro ato ("após,", "decorrido o prazo,", "em seguida").
fn so_depois(antes: &str) -> bool {
    [
        "apos, ",
        "apos o ",
        "apos a ",
        "decorrido",
        "em seguida",
        "na sequencia",
        "findo ",
        "com a resposta",
        "com o deposito",
        "efetuado o",
        "nao havendo",
        "nao efetuado",
    ]
    .iter()
    .any(|p| antes.starts_with(p) || antes.contains(&format!(" {p}")))
        || se_vier_resposta(antes)
}
/// "Foi fixado prazo de 10 dias, mas agora intime-se para pagar em 5": o primeiro prazo é antigo,
/// embora a frase também mande.
fn ja_dado(antes: &str) -> bool {
    static R: OnceLock<Option<(Regex, Regex)>> = OnceLock::new();
    R.get_or_init(|| {
        Some((
            Regex::new(r"^.*\b(?:foi|foram|havia sido|haviam sido|tinha sido)(?: \w+)? (?:fixad|dad|concedid|assinad|assinalad|deferid|estabelecid|intimad)[oa]s?\b([^.;]*)$").ok()?,
            Regex::new(r"\b(?:intim(?:e|em|o)|cit(?:e|em)|cumpr(?:a|am)|manifest(?:e|em)|pagu(?:e|em)|junt(?:e|em)|apresent(?:e|em)|comprov(?:e|em)|diga|digam|determino|concedo|defiro|fixo|assino|assinalo|dev(?:e|em|era|erao))\b").ok()?,
        ))
    })
    .as_ref()
    .is_some_and(|(dado, ordem)| {
        dado.captures(antes)
            .and_then(|c| c.get(1))
            .is_some_and(|depois| !ordem.is_match(depois.as_str()))
    })
}
/// "Havendo interposição de recurso, intime-se": o ato de que o prazo depende é só uma hipótese.
pub(crate) fn se_vier_resposta(f: &str) -> bool {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"\b(?:havendo|caso haja|caso seja|se houver|se for|sobrevindo|na hipotese de|em caso de|eventual)\b[^.;,]{0,40}\b(?:recursos?|apelacao|embargos|agravo|contestacao|impugnacao)\b").ok()
    })
    .as_ref()
    .is_some_and(|r| r.is_match(f))
}
/// O quanto uma frase sem ordem parece contar o que houve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Relato {
    Nao,
    /// Um prazo escrito nela ainda pode ser de agora: conta, com ressalva.
    Talvez,
    /// Lei em tese ou passado claro: não conta.
    Certo,
}
/// Se a frase conta o que houve ou explica a lei, sem mandar nada agora.
pub(crate) fn relato(f: &str) -> Relato {
    const CERTO: &[&str] = &[
        " preve ",
        " preveem ",
        " dispoe ",
        " dispoem ",
        " estabelece ",
        " estabelecem ",
        "a teor do art",
        "segundo o art",
        "consoante o art",
        "foi determinad",
        "foi proferid",
        "despacho determinando",
        "decisao determinando",
        "despacho que determin",
        "decisao que determin",
        "transcorreu o prazo",
        "decorreu o prazo",
        "deixou transcorrer",
        "deixaram transcorrer",
        "deixou decorrer",
        "deixaram decorrer",
    ];
    const TALVEZ: &[&str] = &[
        "foi deferid",
        "foi concedid",
        "foi dado",
        "foi fixad",
        "foi assinad",
        "foi assinalad",
        "despacho anterior",
        "decisao anterior",
        "afirma que",
        "deixou de ",
        "deixaram de ",
        "quedou",
        "transcorreu",
        "decorreu",
        "alega que",
        "sustenta que",
        "aduz que",
        "requereu",
        "narra que",
    ];
    let lei = ["art. ", "artigo "]
        .iter()
        .any(|p| f.starts_with(p) || f.starts_with(&format!("o {p}")));
    // "Foi intimado para juntar em 7 dias e deixou de fazê-lo": a intimação é antiga.
    let descumprida = ["foi intimad", "foram intimad"].iter().any(|p| {
        f.split_once(p).is_some_and(|(_, depois)| {
            ["deixou de ", "deixaram de ", "quedou"]
                .iter()
                .any(|q| depois.contains(q))
        })
    });
    if manda(f) {
        Relato::Nao
    } else if lei || descumprida || CERTO.iter().any(|p| f.contains(p)) {
        Relato::Certo
    } else if TALVEZ.iter().any(|p| f.contains(p)) {
        Relato::Talvez
    } else {
        Relato::Nao
    }
}
/// Verbo de ordem no presente, que o relatório e a citação da lei não usam.
fn manda(f: &str) -> bool {
    const ORDEM: &[&str] = &[
        // A frase que começa com "prazo" foi juntada à anterior por [`guardar`].
        ". prazo",
        "especifique",
        "concede ",
        "traga",
        "deposite",
        "indique",
        "devera",
        "deverao",
        "devendo",
        "deve ",
        "intime-se",
        "intimem-se",
        "intimo ",
        "cite-se",
        "citem-se",
        "manifeste",
        "diga ",
        "digam ",
        "concedo",
        "defiro",
        "indefiro",
        "determino",
        "fixo ",
        "assino ",
        "assinalo",
        "faculto",
        "fica intimad",
        "ficam intimad",
        "fica a parte",
        "ficam as partes",
        "fica citad",
        "cumpra-se",
        "comprove ",
        "apresente",
        "junte ",
        "juntem ",
        "emende",
        "promova",
        "recolha",
        "providencie",
        "esclareca",
        "requeira",
        "notifique",
        "oficie",
        "pague ",
        "proceda",
        "regularize",
        "informe",
        "julgo ",
        "de-se vista",
        "vista a",
        "vista ao",
        "intimacao d",
    ];
    // "Decorrido o prazo, ao exequente para requerer em 5 dias": ordem sem verbo.
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    let sem_verbo = R.get_or_init(|| {
        Regex::new(r"\b(?:ao|aos|a|as) (?:parte |partes)?(?:autor|re\b|reu|requer|exequente|executad|credor|devedor|embarg|apel|agrav|recorr|inventariante)?[a-z]* ?para\b").ok()
    });
    ORDEM.iter().any(|p| f.contains(p)) || sem_verbo.as_ref().is_some_and(|r| r.is_match(f))
}
/// Uma audiência que o teor marca.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Audiencia {
    pub data: NaiveDate,
    /// "14:30".
    pub hora: Option<String>,
    pub trecho: String,
}
/// As audiências marcadas no teor já limpo, com a hora quando houver.
pub fn audiencias(limpo: &str) -> Vec<Audiencia> {
    let mut saida: Vec<Audiencia> = Vec::new();
    let Some(regras) = regex_audiencia() else {
        return saida;
    };
    for frase in frases(limpo).iter().filter(|f| f.contains("audiencia")) {
        for cap in regras.iter().flat_map(|re| re.captures_iter(frase)) {
            let (Some(data), Some(m)) = (data_de(&cap), cap.get(0)) else {
                continue;
            };
            let hora = cap.get(7).and_then(|h| {
                let h: u32 = h.as_str().parse().ok().filter(|h| *h < 24)?;
                Some(format!(
                    "{h:02}:{}",
                    cap.get(8).map_or("00", |x| x.as_str())
                ))
            });
            match saida.iter_mut().find(|a| a.data == data) {
                Some(a) if a.hora.is_none() || a.hora == hora || hora.is_none() => {
                    a.hora = a.hora.take().or(hora);
                }
                _ => saida.push(Audiencia {
                    data,
                    hora,
                    trecho: m.as_str().trim().to_owned(),
                }),
            }
        }
    }
    saida
}
/// A audiência antes da data, depois dela ou remarcada na mesma frase.
fn regex_audiencia() -> Option<&'static [Regex; 3]> {
    static R: OnceLock<Option<[Regex; 3]>> = OnceLock::new();
    R.get_or_init(|| {
        let quando = format!(r"\b{DATA}(?:[^;\d]{{0,25}}\b(\d{{1,2}})(?: ?horas|h|:)(\d{{2}})?)?");
        Some([
            Regex::new(&format!(r"audiencia[^;]{{0,120}}?{quando}")).ok()?,
            Regex::new(&format!(r"{quando}[^;]{{0,60}}?audiencia")).ok()?,
            Regex::new(&format!(
                r"(?:redesign|remarc|adi)[^;]{{0,60}}?para[^;]{{0,30}}?{quando}"
            ))
            .ok()?,
        ])
    })
    .as_ref()
}
pub(crate) fn mes(nome: &str) -> Option<u32> {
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
    MESES
        .iter()
        .position(|m| *m == nome)
        .and_then(|p| u32::try_from(p + 1).ok())
}
fn regex_prazo() -> Option<&'static Regex> {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    R.get_or_init(|| {
Regex::new(&format!(
r"(?:\bprazo\b[^0-9.;]{{0,25}}?|\bem ate |\bem |\bdentro de |\bdentro em |\bno maximo |\bpor |\b(?:concedo|defiro|assino|assinalo|fixo|faculto|mais) )(?:(?P<n1>\d{{1,3}})(?: ?\((?P<x1>{EXTENSO})\))?|\b(?P<x2>{EXTENSO})(?: ?\((?P<n2>\d{{1,3}})\))?) ?(?P<u>dias?|horas?|h)\b(?P<mod> uteis| corridos| continuos|-multa)?"
))
.ok()
})
.as_ref()
}
/// Uma data em algarismos (grupos 1 a 3) ou com o mês por extenso (4 a 6).
const DATA: &str = r"(?:(\d{1,2})[/.](\d{1,2})[/.](\d{4})|(\d{1,2})º? de ([a-z]+) de (\d{4}))";
fn regex_data() -> Option<&'static Regex> {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    R.get_or_init(|| Regex::new(&format!(r"\bate (?:o dia )?{DATA}")).ok())
        .as_ref()
}
/// O marco de onde o prazo corre, quando o teor diz que não é a publicação.
pub fn outro_comeco(limpo: &str) -> Option<String> {
    const COMUNS: &[&str] = &[
        "intimacao",
        "publicacao",
        "disponibilizacao",
        "ciencia",
        "presente",
        "desta",
        "deste",
        "data da publicacao",
        "data da intimacao",
    ];
    let re = regex_comeco()?;
    frases(limpo)
        .iter()
        .filter(|f| !achar(f).is_empty())
        .find_map(|f| {
            re.captures_iter(f)
                .filter_map(|c| c.get(1).map(|x| x.as_str().trim()))
                .find(|x| !COMUNS.iter().any(|p| x.starts_with(p)))
                .map(str::to_owned)
        })
}
fn regex_comeco() -> Option<&'static Regex> {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?:contad[oa]s?|a contar|a partir) d[aeo] ([^.;]{1,40})").ok())
        .as_ref()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_e_de_terceiro_quando_a_ultima_ordem_e_dele() {
        let t = |s: &str| dirigido_a_terceiro(s);
        assert_eq!(t("intime-se o municipio para, "), Some("municipio".into()));
        assert_eq!(
            t("intime-se a parte requerida estado reu para cumprir, "),
            Some("estado".into())
        );
        for seu in [
            "intime-se o autor para falar sobre a peticao do municipio, ",
            "intime-se o estado para cumprir em 48 horas e intime-se o autor para, ",
            "intime-se o municipio em 48 horas e a parte autora ",
            "intime-se o estado em 48 horas e, apos, intime-se a re para, ",
            "manifeste-se o autor, ",
        ] {
            assert_eq!(t(seu), None, "{seu}");
        }
    }

    #[test]
    fn audiencia_com_data_e_hora() {
        for (teor, dia, hora) in [
            ("Designo audiência de conciliação para o dia 10/03/2026, às 14h30.", 10, Some("14:30")),
            ("Fica designado o dia 11 de março de 2026, às 9 horas, para a realização da audiência.", 11, Some("09:00")),
            ("Audiência de instrução em 12.03.2026.", 12, None),
            ("A audiência fica redesignada para 13/03/2026 às 08:15.", 13, Some("08:15")),
        ] {
            let a = audiencias(&limpar(teor));
            assert_eq!(a.len(), 1, "{teor}");
            assert_eq!(Some(a[0].data), NaiveDate::from_ymd_opt(2026, 3, dia), "{teor}");
            assert_eq!(a[0].hora.as_deref(), hora, "{teor}");
        }
        assert!(audiencias("manifeste-se ate o dia 10/03/2026.").is_empty());
        let duas = audiencias(&limpar(
            "A audiência do dia 10/03/2026 fica redesignada para o dia 20/03/2026, às 15h.",
        ));
        assert_eq!(duas.len(), 2);
    }
}
