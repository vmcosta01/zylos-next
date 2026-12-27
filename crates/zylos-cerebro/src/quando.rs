//! F89.14: quando a coisa aconteceu e até quando vale, sem modelo.
//!
//! "Ano passado" vira data contando do dia em que a frase foi escrita. Expressão vaga ("há um
//! tempo") fica sem data, e prazo processual não se calcula aqui: "há 15 dias para recorrer" e
//! dias úteis ficam como estão.

use std::ops::Range;

use chrono::{Datelike as _, Days, Months, NaiveDate, Weekday};

use crate::cofre::dobrar;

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
const NUMEROS: [&str; 12] = [
    "um", "dois", "tres", "quatro", "cinco", "seis", "sete", "oito", "nove", "dez", "onze", "doze",
];
/// Mais que isto não é conta que alguém faça numa frase.
const MAX_QUANTOS: u32 = 200;
/// Palavras entre "vale até" e a data.
const PERTO: usize = 12;

/// Uma data com a precisão que a frase dá.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Quando {
    Dia(NaiveDate),
    PorVolta(NaiveDate),
    /// A segunda-feira dela.
    Semana(NaiveDate),
    /// O primeiro dia dele.
    Mes(NaiveDate),
    Ano(i32),
}

impl std::fmt::Display for Quando {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Dia(d) => write!(f, "{}", d.format("%d/%m/%Y")),
            Self::PorVolta(d) => write!(f, "por volta de {}", d.format("%d/%m/%Y")),
            Self::Semana(d) => write!(f, "semana de {}", d.format("%d/%m/%Y")),
            Self::Mes(d) => write!(f, "{}", d.format("%m/%Y")),
            Self::Ano(a) => write!(f, "{a}"),
        }
    }
}

struct Palavra {
    /// Em minúsculas e sem acento.
    texto: String,
    onde: Range<usize>,
}

/// As palavras e, uma a uma, a pontuação: "ontem. Passado" não vira "ontem passado". Data
/// ("30/06/2026") e dia da semana ("sexta-feira") são uma palavra só.
fn palavras(texto: &str) -> Vec<Palavra> {
    let mut lidas: Vec<Palavra> = Vec::new();
    let mut aberta = false;
    for (i, c) in texto.char_indices() {
        let fim = i + c.len_utf8();
        let junta = c.is_alphanumeric() || (aberta && matches!(c, '/' | '-'));
        match lidas.last_mut() {
            Some(p) if aberta && junta => p.onde.end = fim,
            _ if c.is_whitespace() => {}
            _ => lidas.push(Palavra {
                texto: String::new(),
                onde: i..fim,
            }),
        }
        aberta = junta;
    }
    for p in &mut lidas {
        p.texto = dobrar(&texto[p.onde.clone()]);
    }
    lidas
}

fn numero(palavra: &str) -> Option<u32> {
    let por_extenso = match palavra {
        "uma" => Some(0),
        "duas" => Some(1),
        p => NUMEROS.iter().position(|n| *n == p),
    };
    match por_extenso {
        Some(i) => Some(i as u32 + 1),
        None => palavra.parse().ok().filter(|n| *n <= MAX_QUANTOS),
    }
}

fn mes(palavra: &str) -> Option<u32> {
    let i = MESES.iter().position(|m| *m == palavra)?;
    Some(i as u32 + 1)
}

fn dia_da_semana(palavra: &str) -> Option<Weekday> {
    Some(match palavra.trim_end_matches("-feira") {
        "segunda" => Weekday::Mon,
        "terca" => Weekday::Tue,
        "quarta" => Weekday::Wed,
        "quinta" => Weekday::Thu,
        "sexta" => Weekday::Fri,
        "sabado" => Weekday::Sat,
        "domingo" => Weekday::Sun,
        _ => return None,
    })
}

fn segunda(d: NaiveDate) -> Option<NaiveDate> {
    d.checked_sub_days(Days::new(d.weekday().num_days_from_monday().into()))
}

fn fim_do_mes(ano: i32, mes: u32) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(ano, mes, 1)?
        .checked_add_months(Months::new(1))?
        .pred_opt()
}

/// `n` unidades depois de `base`; antes, com `n` negativo.
fn mover(base: NaiveDate, n: i32, unidade: &str) -> Option<Quando> {
    let quantos = n.unsigned_abs();
    let dias = |quantos: u32| {
        let dias = Days::new(quantos.into());
        if n < 0 {
            base.checked_sub_days(dias)
        } else {
            base.checked_add_days(dias)
        }
    };
    Some(match unidade {
        "dia" | "dias" => Quando::Dia(dias(quantos)?),
        "semana" | "semanas" => Quando::PorVolta(dias(quantos * 7)?),
        "mes" | "meses" => {
            let (primeiro, meses) = (base.with_day(1)?, Months::new(quantos));
            Quando::Mes(if n < 0 {
                primeiro.checked_sub_months(meses)?
            } else {
                primeiro.checked_add_months(meses)?
            })
        }
        "ano" | "anos" => Quando::Ano(base.year() + n),
        _ => return None,
    })
}

/// "Ano passado", "mês que vem", "próxima semana", "deste ano": quantas palavras e quando.
fn periodo(p: &[&str], base: NaiveDate) -> Option<(usize, Quando)> {
    let (n, unidade, quantas) = match *p {
        [u, "passado" | "passada", ..] => (-1, u, 2),
        [u, "retrasado" | "retrasada", ..] => (-2, u, 2),
        [u, "que", "vem", ..] => (1, u, 3),
        ["proximo" | "proxima", u, ..] => (1, u, 2),
        ["este" | "neste" | "deste" | "esta" | "nesta" | "desta", u, ..] => (0, u, 2),
        _ => return None,
    };
    let quando = match unidade {
        "semana" => match mover(base, n, unidade)? {
            Quando::PorVolta(d) => Quando::Semana(segunda(d)?),
            q => q,
        },
        "mes" | "ano" => mover(base, n, unidade)?,
        _ => return None,
    };
    Some((quantas, quando))
}

/// A expressão que começa em `p`: quantas palavras ela tem e quando é. `antes`: a palavra anterior.
fn expressao(antes: &str, p: &[&str], base: NaiveDate) -> Option<(usize, Quando)> {
    // "de março do ano passado", "do dia 15 deste mês": o "do" é opcional.
    let do_periodo = |p: &[&str]| match p {
        ["do", resto @ ..] => periodo(resto, base).map(|(n, q)| (n + 1, q)),
        _ => periodo(p, base),
    };
    let sem_do = |p: &[&str]| do_periodo(p).filter(|_| p[0] == "do" || p[0].starts_with("deste"));
    let dias = |n| mover(base, n, "dias");
    match *p {
        ["hoje", "em", "dia", ..] => None,
        ["ontem", "para" | "pra", ..] => None,
        ["hoje", ..] if !matches!(antes, "ate" | "para") => Some((1, dias(0)?)),
        ["ontem", ..] => Some((1, dias(-1)?)),
        ["anteontem", ..] => Some((1, dias(-2)?)),
        ["depois", "de", "amanha", ..] => Some((3, dias(2)?)),
        ["amanha", ..] => Some((1, dias(1)?)),
        ["ha" | "faz", n, u, ref resto @ ..] if antes != "nao" => {
            let (sobra, quantas) = match resto {
                ["atras", sobra @ ..] => (sobra, 4),
                _ => (resto, 3),
            };
            inteira(sobra)?;
            Some((quantas, mover(base, -(numero(n)? as i32), u)?))
        }
        // "Mais de 3 anos atrás", "2 ou 3 anos atrás".
        [n, u, "atras", ..] if !matches!(antes, "de" | "ou" | "a" | "e" | "uns" | "umas") => {
            Some((3, mover(base, -(numero(n)? as i32), u)?))
        }
        ["daqui", "a", n, u, ref resto @ ..] => {
            inteira(resto)?;
            Some((4, mover(base, numero(n)? as i32, u)?))
        }
        ["ate", "o", "fim" | "final", "do", u @ ("mes" | "ano"), ref resto @ ..]
            if !matches!(
                resto,
                [
                    "passado" | "retrasado" | "que" | "de" | "seguinte" | "letivo" | "fiscal",
                    ..
                ]
            ) =>
        {
            let mes = if u == "ano" { 12 } else { base.month() };
            Some((5, Quando::Dia(fim_do_mes(base.year(), mes)?)))
        }
        ["dia", d, ref resto @ ..] => match sem_do(resto)? {
            (n, Quando::Mes(m)) => Some((n + 2, Quando::Dia(m.with_day(d.parse().ok()?)?))),
            _ => None,
        },
        [d, "de", m, ref resto @ ..] if mes(m).is_some() => match sem_do(resto)? {
            (n, Quando::Ano(a)) => {
                let dia = NaiveDate::from_ymd_opt(a, mes(m)?, d.parse().ok()?)?;
                Some((n + 3, Quando::Dia(dia)))
            }
            _ => None,
        },
        [m, ref resto @ ..] if mes(m).is_some() => match sem_do(resto)? {
            (n, Quando::Ano(a)) => {
                let mes = NaiveDate::from_ymd_opt(a, mes(m)?, 1)?;
                Some((n + 1, Quando::Mes(mes)))
            }
            _ => None,
        },
        [d, "passado" | "passada", ..] if dia_da_semana(d).is_some() => {
            let atras = base.weekday().days_since(dia_da_semana(d)?);
            let atras = if atras == 0 { 7 } else { atras as i32 };
            Some((2, dias(-atras)?))
        }
        _ => periodo(p, base),
    }
}

/// Se a conta ("há 15 dias") acaba antes de `depois`. "Para recorrer", "de prazo", "úteis" e
/// "e 3 meses" dizem que ela é outra coisa.
fn inteira(depois: &[&str]) -> Option<()> {
    let segue = depois.first().is_some_and(|p| {
        matches!(
            *p,
            "para" | "pra" | "de" | "e" | "ou" | "a" | "uteis" | "corridos" | "restantes"
        )
    });
    (!segue).then_some(())
}

/// Onde cada expressão está em `texto`, e quando é.
fn expressoes(texto: &str, escrito_em: NaiveDate) -> Vec<(Range<usize>, Quando)> {
    let palavras = palavras(texto);
    let so_texto: Vec<&str> = palavras.iter().map(|p| p.texto.as_str()).collect();
    let mut achadas = Vec::new();
    let mut i = 0;
    while i < palavras.len() {
        let antes = i.checked_sub(1).map_or("", |a| so_texto[a]);
        let Some((n, quando)) = expressao(antes, &so_texto[i..], escrito_em) else {
            i += 1;
            continue;
        };
        achadas.push((palavras[i].onde.start..palavras[i + n - 1].onde.end, quando));
        i += n;
    }
    achadas
}

/// Se `texto` tem alguma data que depende do dia em que foi escrito.
pub fn depende_do_dia(texto: &str) -> bool {
    !expressoes(texto, NaiveDate::default()).is_empty()
}

/// `fato` com a data calculada ao lado de cada expressão que também está em `trecho`:
/// "assinado no ano passado (= 2025)".
pub(crate) fn anotar(fato: &str, trecho: &str, escrito_em: NaiveDate) -> String {
    // "Em 10/01/2026 ele disse que pagaria amanhã": a conta pode partir da outra data.
    if !dias(trecho).is_empty() {
        return fato.to_string();
    }
    let no_trecho = dobrar(trecho);
    let mut anotado = fato.to_string();
    for (onde, quando) in expressoes(fato, escrito_em).into_iter().rev() {
        let ja_tem = fato[onde.end..].trim_start().starts_with('(');
        if !ja_tem && no_trecho.contains(&dobrar(&fato[onde.clone()])) {
            anotado.insert_str(onde.end, &format!(" (= {quando})"));
        }
    }
    anotado
}

fn ano(palavra: &str) -> Option<i32> {
    let ano = palavra.parse().ok().filter(|a| (1900..2200).contains(a));
    ano.filter(|_| palavra.len() == 4)
}

/// O dia escrito no começo de `p`: "30/06/2026", "2026-06-30" ou "30 de junho de 2026".
fn dia_escrito(p: &[&str]) -> Option<NaiveDate> {
    match *p {
        [d, "de", m, "de", a, ..] if mes(m).is_some() => {
            let dia = d.trim_end_matches(['º', 'o']).parse().ok()?;
            NaiveDate::from_ymd_opt(ano(a)?, mes(m)?, dia)
        }
        [t, ..] => ["%d/%m/%Y", "%Y-%m-%d"]
            .iter()
            .find_map(|f| NaiveDate::parse_from_str(t, f).ok())
            .filter(|d| (1900..2200).contains(&d.year())),
        [] => None,
    }
}

/// O último dia da data no começo de `p`, que também pode ser "junho de 2026", "06/2026" ou
/// "2026".
fn ultimo_dia(p: &[&str]) -> Option<NaiveDate> {
    dia_escrito(p).or_else(|| match *p {
        [m, "de", a, ..] if mes(m).is_some() => fim_do_mes(ano(a)?, mes(m)?),
        [_, "reais" | "mil" | "unidades", ..] => None,
        [t, ..] => match t.split_once('/') {
            Some((m, a)) => fim_do_mes(ano(a)?, mes(m).or_else(|| m.parse().ok())?),
            None => fim_do_mes(ano(t)?, 12),
        },
        [] => None,
    })
}

/// Os dias escritos em `texto`.
pub(crate) fn dias(texto: &str) -> Vec<NaiveDate> {
    let palavras = palavras(texto);
    let p: Vec<&str> = palavras.iter().map(|p| p.texto.as_str()).collect();
    (0..p.len()).filter_map(|i| dia_escrito(&p[i..])).collect()
}

/// O último dia em que `texto` valeu, se ele diz até quando vale e esse dia já passou.
pub fn terminou(texto: &str, hoje: NaiveDate) -> Option<NaiveDate> {
    let palavras = palavras(texto);
    let p: Vec<&str> = palavras.iter().map(|p| p.texto.as_str()).collect();
    // Prorrogado ou renovado: a frase tem mais de uma validade, e não dá para saber qual vale.
    let mudou = |t: &&str| t.starts_with("prorrog") || t.starts_with("renov");
    if p.iter().any(mudou) {
        return None;
    }
    let fim = p.iter().enumerate().find_map(|(i, t)| {
        let depois = &p[i + 1..];
        match *t {
            "expirou" | "expira" | "caducou" => match depois {
                ["em", data @ ..] => ultimo_dia(data),
                _ => None,
            },
            "vale" | "valem" | "valia" | "valiam" | "valeu" | "valido" | "valida" | "validos"
            | "validas" | "validade" | "vigente" | "vigencia" | "vigora" | "vigor" => {
                match depois {
                    [":", data @ ..] if ultimo_dia(data).is_some() => ultimo_dia(data),
                    _ => ate(depois),
                }
            }
            _ => None,
        }
    })?;
    (fim < hoje).then_some(fim)
}

/// A data depois do "até", ou a segunda de "de 01/01/2025 a 31/12/2025", na mesma oração: em
/// "vale 300 mil e está alugado até 30/06/2026", o que acaba é o aluguel.
fn ate(p: &[&str]) -> Option<NaiveDate> {
    let fim = p
        .iter()
        .position(|t| matches!(*t, "." | ";" | "," | "e" | "mas" | "pena"));
    let p = &p[..fim.unwrap_or(p.len()).min(PERTO)];
    p.iter().enumerate().find_map(|(i, t)| match *t {
        "ate" => (i + 1..p.len().min(i + 8)).find_map(|j| ultimo_dia(&p[j..])),
        "a" if i > 0 && ultimo_dia(&p[i - 1..i]).is_some() => ultimo_dia(&p[i + 1..]),
        _ => None,
    })
}

/// A data que o próprio documento traz, na forma "Vitória, 15 de março de 2023", sozinha na
/// linha. `None`: não traz, ou traz mais de uma.
pub fn data_do_documento(texto: &str) -> Option<NaiveDate> {
    let da_linha = |linha: &str| {
        let (lugar, data) = linha.trim().trim_end_matches('.').rsplit_once(", ")?;
        let palavras = palavras(data);
        let p: Vec<&str> = palavras.iter().map(|p| p.texto.as_str()).collect();
        let forma = matches!(p[..], [_, "de", _, "de", _]) && lugar.chars().count() <= 40;
        ultimo_dia(&p).filter(|_| forma)
    };
    let mut datas = texto.lines().filter_map(da_linha);
    let primeira = datas.next()?;
    datas.all(|d| d == primeira).then_some(primeira)
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::Value;

    fn dia(v: &Value) -> NaiveDate {
        v.as_str().unwrap().parse().unwrap()
    }

    #[test]
    fn a_lista_fechada_passa_inteira() {
        let lista: Value =
            serde_json::from_str(include_str!("../../../evals/cerebro/datas.json")).unwrap();
        let mut erros = Vec::new();
        let casos = |nome: &str| lista[nome].as_array().unwrap().clone();
        for c in casos("datas") {
            let (frase, expressao) = (c["frase"].as_str().unwrap(), c["expressao"].as_str());
            let (expressao, data) = (expressao.unwrap(), c["data"].as_str().unwrap());
            let certo = frase.replacen(expressao, &format!("{expressao} (= {data})"), 1);
            let saiu = anotar(frase, frase, dia(&c["escrito_em"]));
            if saiu != certo {
                erros.push(format!("{certo}\n   {saiu}"));
            }
        }
        for c in casos("vagas") {
            let frase = c["frase"].as_str().unwrap();
            let saiu = anotar(frase, frase, dia(&c["escrito_em"]));
            if saiu != frase || depende_do_dia(frase) {
                erros.push(format!("{frase}\n   {saiu}"));
            }
        }
        for c in casos("vencidos") {
            let (fato, certo) = (c["fato"].as_str().unwrap(), c["terminou"].as_str());
            let saiu = terminou(fato, dia(&c["hoje"])).map(|d| d.to_string());
            if saiu.as_deref() != certo {
                erros.push(format!("{fato}: {certo:?}\n   {saiu:?}"));
            }
        }
        assert!(erros.is_empty(), "{}", erros.join("\n"));
    }

    #[test]
    fn so_anota_o_que_esta_no_trecho_e_uma_vez() {
        let d = NaiveDate::from_ymd_opt(2026, 3, 15).unwrap();
        assert_eq!(anotar("Assinou ontem", "Assinou.", d), "Assinou ontem");
        let anotado = anotar("Assinou ontem.", "assinou ONTEM mesmo", d);
        assert_eq!(anotado, "Assinou ontem (= 14/03/2026).");
        assert_eq!(anotar(&anotado, "assinou ontem", d), anotado);
        // Dia que o mês não tem não vira outro.
        assert!(!depende_do_dia("dia 31 do mês"));
        assert_eq!(
            anotar("no dia 31 do mês passado", "no dia 31 do mês passado", d),
            "no dia 31 do mês passado (= 02/2026)"
        );
    }

    #[test]
    fn frase_que_engana_fica_sem_conta() {
        for frase in [
            "Saiu há mais de 3 anos atrás",
            "Saiu 2 ou 3 anos atrás",
            "Fica até o fim do mês de março",
            "Fica até o fim do ano letivo",
            "Restam, segundo ela, há 5 dias restantes",
            "Em 10/01/2026 ele disse que pagaria amanhã",
        ] {
            let d = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
            assert_eq!(anotar(frase, frase, d), frase);
        }
        let hoje = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        for fato in [
            "A casa vale 300 mil e está alugada até 30/06/2026",
            "Não vale a pena esperar até 2025",
            "A regra vale desde 10/05/2025",
        ] {
            assert_eq!(terminou(fato, hoje), None, "{fato}");
        }
    }

    #[test]
    fn o_documento_diz_a_data_dele_so_se_for_uma() {
        let d = NaiveDate::from_ymd_opt(2023, 3, 1);
        let carta = "Prezada,\nassinei em 2 de maio de 2020.\n\nVitória/ES, 1º de março de 2023.\n";
        assert_eq!(data_do_documento(carta), d);
        assert_eq!(
            data_do_documento("assinado, no dia 2 de maio de 2020"),
            None
        );
        let duas = format!("{carta}\nSerra, 3 de abril de 2024");
        assert_eq!(data_do_documento(&duas), None);
    }
}
