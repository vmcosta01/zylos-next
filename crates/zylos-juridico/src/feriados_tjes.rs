//! Lê as páginas públicas do TJES: os feriados do ano e a lista de atos normativos. Sem rede:
//! recebe o HTML. Página diferente do esperado é erro, nunca calendário pela metade.

use crate::calendario_tribunal::{Dia, Tipo};
use crate::normas::sem_acento;
use chrono::{Datelike, NaiveDate, Weekday};
use regex::Regex;

/// Um ano sério tem muito mais que isto; menos quer dizer que a página mudou.
const MINIMO_POR_ANO: usize = 8;

fn re(padrao: &str) -> Result<Regex, String> {
    Regex::new(padrao).map_err(|e| e.to_string())
}

/// O texto sem as tags, com os espaços e as entidades comuns resolvidos.
pub(crate) fn limpa(html: &str) -> String {
    let mut texto = String::new();
    let mut na_tag = false;
    for c in html.chars() {
        match c {
            '<' => {
                na_tag = true;
                texto.push(' ');
            }
            '>' => na_tag = false,
            '|' => texto.push(' '),
            c if !na_tag => texto.push(c),
            _ => {}
        }
    }
    for (de, para) in [
        ("&nbsp;", " "),
        ("&#160;", " "),
        ("&#8211;", "–"),
        ("&#8217;", "’"),
        ("&quot;", "\""),
        ("&amp;", "&"),
    ] {
        texto = texto.replace(de, para);
    }
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn mes(nome: &str) -> Result<u32, String> {
    let nome = sem_acento(nome);
    crate::prazo_escrito::mes(&nome).ok_or_else(|| format!("mês desconhecido: {nome}"))
}

/// A data, conferida com o dia da semana que a página escreve ao lado.
fn data(ano: i32, mes: u32, dia: &str, semana: &str) -> Result<NaiveDate, String> {
    let erro = || format!("{dia}/{mes}/{ano} ({semana}) não existe ou não bate com a semana");
    let d = dia
        .parse()
        .ok()
        .and_then(|dia| NaiveDate::from_ymd_opt(ano, mes, dia))
        .ok_or_else(erro)?;
    let certo = match d.weekday() {
        Weekday::Mon => "seg",
        Weekday::Tue => "ter",
        Weekday::Wed => "qua",
        Weekday::Thu => "qui",
        Weekday::Fri => "sex",
        Weekday::Sat => "sab",
        Weekday::Sun => "dom",
    };
    if sem_acento(semana).trim() == certo {
        Ok(d)
    } else {
        Err(erro())
    }
}

/// Os dias de um item da lista; o recesso fica de fora, porque o calendário já o trata.
fn dias_do_item(ano: i32, mes: u32, item: &str, fonte: &str) -> Result<Vec<Dia>, String> {
    let partes = re(r#"(?s)class="dia"[^>]*>(.*?)</span>.*?class="desc"[^>]*>(.*)"#)?;
    let etiqueta = re(r#"(?s)<span[^>]*class="et[ "][^>]*>(.*?)</span>"#)?;
    let periodo = re(r"^(\d{1,2})[ºo°]?(?: a (\d{1,2})[ºo°]?)?$")?;
    let ilegivel = || format!("item ilegível em {mes}/{ano}: {}", limpa(item));
    let c = partes.captures(item).ok_or_else(ilegivel)?;
    let (dia, desc) = (&c[1], &c[2]);
    let sem_etiqueta = limpa(&etiqueta.replace_all(desc, " "));
    let motivo = if sem_etiqueta.is_empty() {
        limpa(desc)
    } else {
        sem_etiqueta
    };
    if motivo.is_empty() {
        return Err(ilegivel());
    }
    if motivo.starts_with("Recesso") {
        return Ok(Vec::new());
    }
    // O dia da semana vem num <small>; só o recesso, já descartado, aparece sem ele.
    let (dia, semana) = dia.split_once("<small>").ok_or_else(ilegivel)?;
    let (dia, semana) = (limpa(dia), limpa(semana));
    let p = periodo.captures(&dia).ok_or_else(ilegivel)?;
    let (de, ate) = semana.split_once(" a ").unwrap_or((&semana, &semana));
    let ini = data(ano, mes, &p[1], de)?;
    let fim = data(ano, mes, p.get(2).map_or(&p[1], |f| f.as_str()), ate)?;
    if fim < ini {
        return Err(ilegivel());
    }
    Ok(ini
        .iter_days()
        .take_while(|d| *d <= fim)
        .map(|data| Dia {
            data,
            tipo: if desc.contains("et pf") {
                Tipo::Facultativo
            } else {
                Tipo::Feriado
            },
            alcance: if desc.contains("et vix") {
                "vitoria".into()
            } else {
                "todos".into()
            },
            motivo: motivo.clone(),
            fonte: fonte.to_string(),
        })
        .collect())
}

/// Os feriados e pontos facultativos da página "Feriados do ano".
pub fn ler_pagina(html: &str) -> Result<Vec<Dia>, String> {
    let secao = re(r#"(?s)<section[^>]*data-ano="(\d{4})"[^>]*>(.*?)</section>"#)?;
    let ato = re(r#"(?s)class="fonte"[^>]*>[^<]*?(\d{1,4}/\d{4})"#)?;
    let por_mes = re(r"(?s)<h3[^>]*>(.*?)</h3>\s*<ul[^>]*>(.*?)</ul>")?;
    let item = re(r"(?s)<li[^>]*>(.*?)</li>")?;
    let mut saida = Vec::new();
    for s in secao.captures_iter(html) {
        let ano: i32 = s[1].parse().map_err(|_| "ano ilegível".to_string())?;
        let numero = ato
            .captures(&s[2])
            .ok_or_else(|| format!("{ano}: a página não diz o ato"))?;
        let fonte = format!("Ato Normativo TJES {}", &numero[1]);
        let mut dias = Vec::new();
        for m in por_mes.captures_iter(&s[2]) {
            let mes = mes(&limpa(&m[1]))?;
            for i in item.captures_iter(&m[2]) {
                dias.extend(dias_do_item(ano, mes, &i[1], &fonte)?);
            }
        }
        if dias.len() < MINIMO_POR_ANO {
            return Err(format!("{ano}: só achei {} dias", dias.len()));
        }
        saida.extend(dias);
    }
    if saida.is_empty() {
        return Err("a página não tem a lista de feriados que eu conheço".into());
    }
    Ok(saida)
}

/// Um ato normativo da lista do ano.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ato {
    pub numero: u32,
    pub titulo: String,
    pub url: String,
}

/// Os atos cujo título fala em suspender ou prorrogar prazo.
pub fn atos_de_prazo(html: &str) -> Vec<Ato> {
    let Ok(link) = re(r#"(?s)<a[^>]*href="(https://www\.tjes\.jus\.br/[^"]*)"[^>]*>(.*?)</a>"#)
    else {
        return Vec::new();
    };
    link.captures_iter(html)
        .filter_map(|c| {
            let titulo = limpa(&c[2]);
            let numero = titulo.split_whitespace().next()?.parse().ok()?;
            let t = sem_acento(&titulo);
            (t.contains("prazo") && (t.contains("suspen") || t.contains("prorrog"))).then(|| Ato {
                numero,
                titulo,
                url: limpa(&c[1]),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pagina() -> String {
        let li = |dia: &str, semana: &str, desc: &str| {
            format!("<li><span class=\"dia\">{dia}<small>{semana}</small></span>\n<span class=\"desc\">{desc}</span></li>")
        };
        let pf = r#"<span class="et pf">Ponto facultativo</span>"#;
        let meses = [
            (
                "Janeiro",
                vec![li("1º a 6", "qui a ter", "Recesso forense")],
            ),
            ("Fevereiro", vec![li("16 a 18", "seg a qua", "Carnaval")]),
            (
                "Abril",
                vec![
                    li("13", "seg", "Nossa Senhora da Penha"),
                    li("20", "seg", pf),
                ],
            ),
            (
                "Junho",
                vec![li(
                    "4",
                    "qui",
                    &format!("Corpus Christi (onde a lei)<br />{pf}"),
                )],
            ),
            (
                "Setembro",
                vec![
                    li("7", "seg", "Independência"),
                    li(
                        "8",
                        "ter",
                        r#"Nossa Senhora da Vitória <span class="et vix">Só em Vitória</span>"#,
                    ),
                ],
            ),
            // Assim mesmo na página de 2026: sem o dia da semana.
            ("Dezembro", vec!["<li><span class=\"dia\">20 a 31</span><span class=\"desc\">Recesso forense (sem expediente nos dias 24 e 31)</span></li>".to_string()]),
        ];
        let corpo: String = meses
            .iter()
            .map(|(m, l)| {
                format!(
                    "<div class=\"mes\"><h3>{m}</h3>\n<ul>{}</ul></div>",
                    l.join("\n")
                )
            })
            .collect();
        format!("<section class=\"vigente\" data-ano=\"2026\"><p class=\"fonte\">Ato Normativo nº 176/2026, publicado no e-Diário em 30/09/2026</p><p class=\"legenda\"><span><span class=\"et pf\">Ponto facultativo</span>dia não trabalhado</span></p>{corpo}</section>")
    }

    #[test]
    fn pagina_completa() {
        let dias = ler_pagina(&pagina()).unwrap();
        assert_eq!(dias.len(), 8);
        let de = |s: &str| dias.iter().find(|d| d.data.to_string() == s).unwrap();
        assert_eq!(de("2026-02-17").motivo, "Carnaval");
        assert_eq!(de("2026-04-13").fonte, "Ato Normativo TJES 176/2026");
        assert_eq!(de("2026-04-20").motivo, "Ponto facultativo");
        let corpus = de("2026-06-04");
        assert_eq!(
            (corpus.tipo, corpus.motivo.as_str()),
            (Tipo::Facultativo, "Corpus Christi (onde a lei)")
        );
        assert_eq!(de("2026-09-08").alcance, "vitoria");
        assert_eq!(de("2026-09-07").alcance, "todos");
    }

    #[test]
    fn pagina_estranha_e_erro() {
        let trocada = pagina().replace("13<small>seg", "14<small>seg");
        assert!(ler_pagina(&trocada).unwrap_err().contains("semana"));
        assert!(ler_pagina(&pagina().replace("Abril", "Abrio")).is_err());
        assert!(ler_pagina("<p>em manutenção</p>").is_err());
    }

    #[test]
    fn atos_que_mexem_em_prazo() {
        let html = r#"<p style="text-align: justify;"><a href="https://www.tjes.jus.br/ato-normativo-no-210-2026-disp-16-11-2026/">210 &#8211; Suspende a contagem dos prazos processuais em 12 e 13/11/2026 &#8211; Disp. 16/11/2026</a></p>
<p><a href="https://www.tjes.jus.br/ato-normativo-no-124-2026-disp-16-07-2026/">124 -Ficam prorrogados os prazos processuais que venceram no dia 08 de julho de 2026</a></p>
<p><a href="https://www.tjes.jus.br/ato-normativo-no-231-2026/">231 – Dispõe sobre a relação de feriados</a></p>"#;
        let atos = atos_de_prazo(html);
        let numeros: Vec<u32> = atos.iter().map(|a| a.numero).collect();
        assert_eq!(numeros, [210, 124]);
        assert!(atos[0].titulo.ends_with("– Disp. 16/11/2026"));
    }
}
