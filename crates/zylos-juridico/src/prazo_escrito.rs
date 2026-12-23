//! Os prazos que o juiz escreveu no teor da intimação (F82.1): dias, horas ou data certa, em
//! algarismo ou por extenso. Lógica pura, sem modelo.

use crate::normas::sem_acento;
use chrono::NaiveDate;
use regex::Regex;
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
            u.push(' ');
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
const EXTENSO: &str = "(?:(?:(?:vinte|trinta|quarenta|cinquenta|sessenta|setenta|oitenta|noventa)(?: e (?:uma|um|dois|duas|tres|quatro|cinco|seis|sete|oito|nove))?)|dezesseis|dezessete|dezoito|dezenove|dez|onze|doze|treze|quatorze|catorze|quinze|uma|um|dois|duas|tres|quatro|cinco|seis|sete|oito|nove)";
/// Os últimos `n` caracteres.
pub(crate) fn fim_de(s: &str, n: usize) -> &str {
    match s.char_indices().rev().nth(n.saturating_sub(1)) {
        Some((i, _)) => s.get(i..).unwrap_or_default(),
        None => s,
    }
}
/// O que vem antes mostra que não é prazo para a parte (suspensão, edital, multa, pena).
fn outro_assunto(antes: &str) -> bool {
    let perto = fim_de(antes, 60);
    ["suspen", "sobrest", "arquiv", "aguard", "validade"]
        .iter()
        .any(|p| perto.contains(p))
        || fim_de(antes, 30).contains("edital")
        || ["multa ", "limitada ", "limitado ", "prisao ", "detencao "]
            .iter()
            .any(|p| antes.ends_with(p))
}
/// Os prazos escritos no teor já limpo, na ordem do texto (as datas certas por último em cada
/// frase). Algarismo e extenso que divergem viram dois prazos.
pub fn achar(limpo: &str) -> Vec<Escrito> {
    let mut saida: Vec<Escrito> = Vec::new();
    let mut por = |quantidade: u32, unidade: Unidade, trecho: &str, frase: usize| {
        if !saida
            .iter()
            .any(|e| (e.quantidade, e.unidade, e.frase) == (quantidade, unidade, frase))
        {
            saida.push(Escrito {
                quantidade,
                unidade,
                trecho: trecho.trim().to_owned(),
                frase,
            });
        }
    };
    let (Some(prazo), Some(data)) = (regex_prazo(), regex_data()) else {
        return Vec::new();
    };
    for (i, frase) in frases(limpo).iter().enumerate() {
        for cap in prazo.captures_iter(frase) {
            let Some(m) = cap.get(0) else { continue };
            let modo = cap.name("mod").map_or("", |x| x.as_str());
            if modo == "-multa" || outro_assunto(frase.get(..m.start()).unwrap_or_default()) {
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
                por(q, unidade, m.as_str(), i);
            }
        }
        for cap in data.captures_iter(frase) {
            let n = |k: usize| cap.get(k).and_then(|x| x.as_str().parse::<u32>().ok());
            let mes = n(2).or_else(|| cap.get(5).and_then(|x| mes(x.as_str())));
            let (Some(dia), Some(mes), Some(ano)) = (n(1).or(n(4)), mes, n(3).or(n(6))) else {
                continue;
            };
            let ano = i32::try_from(ano).unwrap_or_default();
            if let (Some(d), Some(m)) = (NaiveDate::from_ymd_opt(ano, mes, dia), cap.get(0)) {
                por(0, Unidade::Ate(d), m.as_str(), i);
            }
        }
    }
    saida
}
fn mes(nome: &str) -> Option<u32> {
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
fn regex_data() -> Option<&'static Regex> {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    R.get_or_init(|| {
Regex::new(r"\bate (?:o dia )?(?:(\d{1,2})[/.](\d{1,2})[/.](\d{4})|(\d{1,2})º? de ([a-z]+) de (\d{4}))").ok()
})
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
