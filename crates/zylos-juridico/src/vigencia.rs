//! Vigência na data dos fatos (F66.7): a redação que veio depois deles, a norma que ainda não
//! existia e o texto que só foi revogado mais tarde. Quem usa é [`mod@crate::verificar`].

use std::sync::LazyLock;

use regex::{Captures, Regex};

fn regex(padrao: &str) -> Option<Regex> {
    Regex::new(padrao).ok()
}

/// Um trecho entre parênteses, com até um nível de parênteses dentro.
static NOTA: LazyLock<Option<Regex>> = LazyLock::new(|| regex(r"\(((?:[^()]|\([^()]*\))*)\)"));
static PARENTESES: LazyLock<Option<Regex>> = LazyLock::new(|| regex(r"\([^()]*\)"));
/// "(Redação dada pela Lei nº 13.467, de 2017)" e "(Artigo acrescido pela Lei nº 13.467, de
/// 13/7/2017, publicada no DOU de 14/7/2017, em vigor 120 dias após a publicação)".
static REDACAO: LazyLock<Option<Regex>> = LazyLock::new(|| {
    regex(
        r"(?i)\b(?:reda[çc][ãa]o\s+dada|inclu[íi]d[oa]s?(?:\s+dada)?|acrescid[oa]s?|acrescentad[oa]s?|renumerad[oa]s?)\s+pel[ao]\b",
    )
});
static REVOGACAO: LazyLock<Option<Regex>> =
    LazyLock::new(|| regex(r"(?i)\brevogad[oa]s?\s+pel[ao]\b|\bvig[êe]ncia\s+encerrada\b"));
/// O ano, sem confundir com ele o número da lei: "Lei nº 2004, de 1953" e "Emenda nº 02/1994".
static ANO: LazyLock<Option<Regex>> = LazyLock::new(|| {
    regex(r"(?i)\bn[.º°˚o]+\s*[\d.]+(?:/(1[89]\d{2}|20\d{2})\b)?|\b(1[89]\d{2}|20\d{2})\b")
});
/// O que muda um texto que já existia, ao contrário da parte incluída.
static REESCRITA: LazyLock<Option<Regex>> =
    LazyLock::new(|| regex(r"(?i)\breda[çc][ãa]o\s+dada\s+pel[ao]\b"));
/// "publicada no DOU de 10/12/2012, em vigor 6 meses após a publicação".
static VACANCIA: LazyLock<Option<Regex>> = LazyLock::new(|| {
    regex(
        r"(?i)DOU\s+de\s+(\d{1,2})º?/(\d{1,2})/(\d{4}),\s+em\s+vigor\s+[^\d/]*(\d{1,3})\s+(dia|m[êe]s|ano)",
    )
});

/// A lei de processo vale para o ato processual, não para a data dos fatos (CPC, art. 14; CPP,
/// art. 2º).
const PROCESSUAIS: &[&str] = &["codigo-processo-civil", "codigo-processo-penal", "cppm"];

/// O ano em que a norma começou a valer, quando não é o da publicação ou o acervo não o traz.
const INICIO: &[(&str, i32)] = &[
    ("abuso-autoridade", 2020),
    ("cdc", 1991),
    ("clt", 1943),
    ("codigo-civil", 2003),
    ("codigo-penal", 1942),
    ("codigo-penal-militar", 1970),
    ("codigo-tributario", 1967),
    ("constituicao-federal", 1988),
    ("eca", 1990),
    ("estatuto-idoso", 2004),
    ("estatuto-pcd", 2016),
    ("falencias", 2005),
    ("lei-drogas", 2006),
    ("lei-inquilinato", 1991),
    ("lgpd", 2020),
    ("licitacoes", 2021),
    ("marco-civil", 2014),
    ("maria-da-penha", 2006),
];

fn casa(padrao: &LazyLock<Option<Regex>>, texto: &str) -> bool {
    padrao.as_ref().is_some_and(|r| r.is_match(texto))
}

/// As notas do texto, sem o que está entre parênteses dentro delas: o endereço de um link traz
/// outros anos.
fn notas(texto: &str) -> Vec<String> {
    let achadas = NOTA.iter().flat_map(|r| r.captures_iter(texto));
    achadas
        .map(|c| match PARENTESES.as_ref() {
            Some(r) => r.replace_all(&c[1], "").into_owned(),
            None => c[1].to_string(),
        })
        .collect()
}

/// O último ano da nota, que é o da mudança mais recente, já contada a espera para entrar em vigor.
fn ano_da_nota(nota: &str) -> Option<i32> {
    let escritos = ANO.iter().flat_map(|r| r.captures_iter(nota));
    let escritos = escritos.filter_map(|c| c.get(1).or(c.get(2))?.as_str().parse().ok());
    let esperas = VACANCIA.iter().flat_map(|r| r.captures_iter(nota));
    escritos
        .chain(esperas.filter_map(|c| ano_do_vigor(&c)))
        .max()
}

fn ano_do_vigor(c: &Captures) -> Option<i32> {
    let numero = |i: usize| c[i].parse::<i32>().ok();
    let (dia, mes, ano, prazo) = (numero(1)?, numero(2)?, numero(3)?, numero(4)?);
    let dias = match c[5].to_lowercase().as_str() {
        "dia" => prazo,
        "ano" => prazo * 365,
        _ => prazo * 30,
    };
    Some(ano + ((mes - 1) * 30 + dia + dias) / 365)
}

fn anos_de_redacao<'a>(notas: impl Iterator<Item = &'a String>) -> Option<i32> {
    notas
        .filter(|n| casa(&REDACAO, n) && !casa(&REVOGACAO, n))
        .filter_map(|n| ano_da_nota(n))
        .max()
}

/// O ano mais recente entre as notas de redação do texto, se houver.
pub fn ano_da_redacao(texto: &str) -> Option<i32> {
    anos_de_redacao(notas(texto).iter())
}

/// O ano das notas que valem para o artigo inteiro e ficam no fim dele, longe da parte citada.
fn ano_do_artigo(artigo: &str) -> Option<i32> {
    anos_de_redacao(notas(artigo).iter().filter(|n| n.starts_with("Artigo ")))
}

/// O ano de quem cita só o artigo ou o caput: o inciso ou o parágrafo incluído depois não muda o
/// que já estava escrito, mas o reescrito muda. Espera uma parte por linha; a primeira é o caput, com a
/// nota que vier na linha de baixo.
fn ano_sem_as_inclusoes(linhas: &str) -> Option<i32> {
    let mut linhas = linhas.lines().filter(|l| !l.trim().is_empty()).peekable();
    let mut caput = notas(linhas.next()?);
    while let Some(nota) = linhas.next_if(|l| l.trim_start_matches([' ', '*']).starts_with('(')) {
        caput.extend(notas(nota));
    }
    let resto: Vec<String> = linhas.flat_map(notas).collect();
    let reescritas = resto.iter().filter(|n| casa(&REESCRITA, n));
    anos_de_redacao(caput.iter().chain(reescritas))
}

/// O ano da revogação. Com notas de anos diferentes, não se sabe de qual parte é cada uma.
fn ano_da_revogacao(texto: &str) -> Option<i32> {
    let notas = notas(texto);
    let mut anos = notas
        .iter()
        .filter(|n| casa(&REVOGACAO, n))
        .filter_map(|n| ano_da_nota(n));
    let primeiro = anos.next()?;
    anos.all(|ano| ano == primeiro).then_some(primeiro)
}

/// A norma é julgada pela data dos fatos, e não pela do ato processual.
pub(crate) fn segue_os_fatos(norma_id: &str) -> bool {
    !PROCESSUAIS.contains(&norma_id)
}

/// O ano em que a norma começou a valer, das que estão na tabela.
pub(crate) fn inicio_da_norma(norma_id: &str) -> Option<i32> {
    INICIO
        .iter()
        .find(|(id, _)| *id == norma_id)
        .map(|(_, ano)| *ano)
}

/// Motivo do ⏳ quando a norma ainda não existia.
pub(crate) fn norma_posterior(inicio: i32, ano_fatos: i32) -> Option<String> {
    depois_dos_fatos(
        inicio,
        ano_fatos,
        &format!("a norma citada não valia antes de {inicio}"),
        "a lei que valia",
    )
}

/// Motivo do ⏳ quando a redação da parte citada, ou a do artigo inteiro, é posterior ao ano dos
/// fatos.
pub fn fora_da_vigencia(citado: &str, artigo: &str, ano_fatos: i32) -> Option<String> {
    let ano = ano_da_redacao(citado).max(ano_do_artigo(artigo))?;
    redacao_depois_dos_fatos(ano, ano_fatos)
}

/// O mesmo, para quem cita o artigo sem dizer a parte, ou só o caput.
pub(crate) fn artigo_fora_da_vigencia(
    linhas: &str,
    artigo: &str,
    ano_fatos: i32,
) -> Option<String> {
    let ano = ano_sem_as_inclusoes(linhas).max(ano_do_artigo(artigo))?;
    redacao_depois_dos_fatos(ano, ano_fatos)
}

fn redacao_depois_dos_fatos(ano: i32, ano_fatos: i32) -> Option<String> {
    depois_dos_fatos(
        ano,
        ano_fatos,
        &format!("o texto citado tem redação de {ano} (nota no texto)"),
        "a redação que valia",
    )
}

/// Motivo do ⏳ quando o texto sem vigor hoje pode ter valido na época.
pub(crate) fn revogado_depois(texto: &str, ano_fatos: i32) -> Option<String> {
    let ano = ano_da_revogacao(texto)?;
    depois_dos_fatos(
        ano,
        ano_fatos,
        &format!("o texto citado foi revogado em {ano}, e podia valer na época"),
        "o texto que valia",
    )
}

/// No mesmo ano não dá para saber: as notas do acervo só trazem o ano.
fn depois_dos_fatos(ano: i32, ano_fatos: i32, o_que: &str, conferir: &str) -> Option<String> {
    match ano.cmp(&ano_fatos) {
        std::cmp::Ordering::Greater => Some(format!(
            "{o_que}; os fatos são de {ano_fatos}: confira {conferir} na data dos fatos"
        )),
        std::cmp::Ordering::Equal => Some(format!(
            "{o_que}, e os fatos são do mesmo ano: confira {conferir} no dia"
        )),
        std::cmp::Ordering::Less => None,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_o_ano_de_cada_formato_de_nota() {
        for (nota, ano) in [
            ("(Redação dada pela Lei nº 13.467, de 2017)", 2017),
            (
                "[(Incluído pela Lei nº 14.181, de 2021).](L14181.htm#art1)",
                2021,
            ),
            ("(Redação dada pela Emenda Constitucional nº 02/1994)", 1994),
            ("(Acrescido pela Lei nº 1, de 26 de janeiro de 1999.)", 1999),
            (
                "(Incluído dada pela Emenda constitucional nº 45, de 2004)",
                2004,
            ),
            ("(Redação dada pela Lei nº 2004, de 1953)", 1953),
            (
                "(Redação dada pela [Lei nº 13.467, de 2017](_Ato2015-2018/2017/L13467.htm))",
                2017,
            ),
            (
                "*(Parágrafo acrescido pela Lei nº 9.601, de 21/1/1998,* *com redação dada pela \
                 Medida Provisória nº 1.108, de 25/3/2022, convertida na Lei nº 14.442, de \
                 2/9/2022)*",
                2022,
            ),
            (
                "(“Caput” do artigo com redação dada pela Lei nº 13.467, de 13/7/2017, publicada \
                 no DOU de 14/7/2017, em vigor 120 dias após a publicação)",
                2017,
            ),
            (
                "(Inciso com redação dada pela Lei nº 12.741, de 8/12/2012, publicada no DOU de \
                 10/12/2012, em vigor 6 meses após a publicação)",
                2013,
            ),
        ] {
            assert_eq!(ano_da_redacao(nota), Some(ano), "{nota}");
            assert_eq!(ano_da_revogacao(nota), None, "{nota}");
        }
        for (nota, ano) in [
            (
                "(Revogado pela Emenda Constitucional n˚ 15, de 26 de janeiro de 1999.)",
                1999,
            ),
            (
                "(Revogado pela EC nº 101, de 10/09/2015 – DO-e-ALE. nº 149, de 10/09/2015)",
                2015,
            ),
            ("(Revogados pela Lei nº 13.467, de 13/7/2017)", 2017),
            (
                "(Inciso acrescido pela Lei nº 9.601, de 21/1/1998, e revogado pela Lei nº \
                 13.467, de 13/7/2017)",
                2017,
            ),
        ] {
            assert_eq!(ano_da_revogacao(nota), Some(ano), "{nota}");
            assert_eq!(ano_da_redacao(nota), None, "{nota}");
        }
        for texto in [
            "Vale desde 1990, como no original.",
            "os bens (incluídos os havidos até 1990) entram na partilha",
        ] {
            assert_eq!(ano_da_redacao(texto), None, "{texto}");
        }
    }

    #[test]
    fn a_nota_do_artigo_inteiro_vale_para_a_parte_citada() {
        let artigo = "Art. 59-A. É facultado. Parágrafo único. A remuneração. (Artigo acrescido \
                      pela Lei nº 13.467, de 13/7/2017)";
        let caput = "Art. 59-A. É facultado.";
        assert!(fora_da_vigencia(caput, artigo, 2015).is_some());
        assert_eq!(fora_da_vigencia(caput, artigo, 2019), None);
        let so_o_paragrafo = artigo.replace("(Artigo", "(Parágrafo");
        assert_eq!(fora_da_vigencia(caput, &so_o_paragrafo, 2015), None);
    }

    #[test]
    fn com_varias_notas() {
        let redacoes = "(Redação dada pela Lei nº 1, de 2001) (Incluído pela Lei nº 2, de 2017)";
        assert_eq!(ano_da_redacao(redacoes), Some(2017));
        let revogacoes = "(Revogado pela Lei nº 1, de 2001) (Revogado pela Lei nº 2, de 2017)";
        assert_eq!(ano_da_revogacao(revogacoes), None);
    }

    #[test]
    fn a_inclusao_de_uma_parte_nao_muda_o_caput() {
        let nota = "(Incluído pela Lei nº 13.467, de 2017)";
        assert_eq!(
            ano_sem_as_inclusoes(&format!("Vale.\nI - um; {nota}")),
            None
        );
        for incluido in [
            format!("Vale. {nota}\nI - um;"),
            format!("Vale.\n\n*{nota}*\nI - um;"),
        ] {
            assert_eq!(ano_sem_as_inclusoes(&incluido), Some(2017), "{incluido}");
        }
        assert_eq!(
            ano_sem_as_inclusoes("Vale.\nI - um; (Redação dada pela Lei nº 13.467, de 2017)"),
            Some(2017)
        );
    }

    #[test]
    fn depois_no_mesmo_ano_e_antes() {
        let redacao = "(Redação dada pela Lei nº 13.467, de 2017)";
        let revogacao = "(Revogado pela Lei nº 13.467, de 2017)";
        for motivo in [
            |a| fora_da_vigencia("(Redação dada pela Lei nº 13.467, de 2017)", "", a),
            |a| revogado_depois("(Revogado pela Lei nº 13.467, de 2017)", a),
            |a| norma_posterior(2017, a),
        ] {
            assert!(motivo(2016).is_some_and(|m| m.contains("os fatos são de 2016")));
            assert!(motivo(2017).is_some_and(|m| m.contains("mesmo ano")));
            assert_eq!(motivo(2018), None);
        }
        assert_eq!(fora_da_vigencia(revogacao, revogacao, 2016), None);
        assert_eq!(revogado_depois(redacao, 2016), None);
    }
}
