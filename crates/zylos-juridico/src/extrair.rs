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
    /// Artigo: a citação sem a norma, com o parágrafo, o inciso e a alínea que o texto traz em volta
    /// ("§ 2º do art. 85", "art. 5º, X"). É ela que diz qual parte do artigo conferir.
    pub dispositivo: Option<String>,
    /// Súmula vinculante.
    pub vinculante: bool,
    /// Posição no texto, em bytes.
    pub inicio: usize,
    pub fim: usize,
}

const LEI_POR_EXTENSO: &str = r"Lei(?:\s+Complementar)?\s+d[aeo]s?\s+[A-ZÀ-Ú][A-Za-zÀ-ú]{2,}(?:\s+(?:d[aeo]s?|e|as|aos?)?\s*[A-ZÀ-Ú]?[A-Za-zÀ-ú]{2,}){0,5}";

const NORMA_RESTO: &str = r"|Lei(?:\s+Complementar)?\s+(?:Maria\s+da\s+Penha|de\s+Drogas|de\s+Execu[çc][ãa]o\s+Penal|do\s+Inquilinato|de\s+Licita[çc][õo]es|de\s+Improbidade|n?[.ºo°]?\s*[\d.]+(?:/\d{2,4})?)|C[óo]digo(?:\s+[A-Za-zÀ-ú]{2,}){1,4}|Constitui[çc][ãa]o(?:[ \t]+do[ \t]+Estado[ \t]+d[oea]s?(?:[ \t]+[A-Za-zÀ-ú]{2,}){1,4}|[ \t]+Federal|[ \t]+Estadual|[ \t]+da[ \t]+Rep[úu]blica(?:[ \t]+Federativa[ \t]+do[ \t]+Brasil)?|[ \t]+d[oea]s?(?:[ \t]+[A-Za-zÀ-ú]{2,}){1,4})?|Resolu[çc][ãa]o(?:\s+Normativa)?(?:\s+[A-ZÀ-Ú][A-Za-zÀ-ú]*){1,3}\s*n?[.ºo°]?\s*\d[\d.]*(?:/\d{2,4})?|Lei\s+Org[âa]nica\s+do\s+Distrito\s+Federal|Estatuto(?:\s+[A-Za-zÀ-ú]{2,}){1,4}|Consolida[çc][ãa]o\s+das\s+Leis\s+do\s+Trabalho|Marco\s+Civil(?:\s+da\s+Internet)?|Regulamento(?:\s+[A-Za-zÀ-ú]{2,}){1,4}|Reforma\s+(?:Trabalhista|Tribut[áa]ria|da\s+Previd[êe]ncia)|Pacote\s+Anticrime|(?:Decreto(?:-Lei)?|Dec\.|DL|Medida\s+Provis[óo]ria|MP|Emenda\s+Constitucional|EC)\s+(?:n?[.ºo°]{0,2}\s*)?\d[\d.]*(?:-\d+)?(?:/\d{2,4})?|Carta\s+(?:Magna|Pol[íi]tica|Constitucional|Federal|da\s+Rep[úu]blica)|Magna\s+Carta|Lei\s+Maior|Texto\s+Constitucional|(?-i:C\.F\.)(?:/(?:19)?88)?|CRFB(?:/(?:19)?88)?|CF(?:/(?:19)?88)?|CB/(?:19)?88|CC(?:/\d{2,4})?|CPPM|CPM|N?CPC(?:/\d{2,4})?|CPP|CP|CTN|CLT|CDC|LGPD|LINDB|ECA|LOAS|LRF|LAI|LEP|LC\s*(?:n[.ºo°]{0,2}\s*)?\d[\d.]*(?:/\d{2,4})?)";

/// "Lei nº 8.078, de 11 de setembro de 1990" e "Código Civil de 1916" (o nome já levou o "de").
const DATA: &str = r"(?:(?:,?\s+de\s+\d{1,2}[ºo°]?\s+de\s+\p{L}+)?\s+de)?\s+\d{4}\b";

/// "LRF (LC 101/2000)": o outro nome da mesma norma.
const OUTRO_NOME: &str = r"(?:\s*\([^()\r\n]{1,80}\))??";

/// O que liga a norma ao artigo: "CDC, art. 6º", "CF (art. 226)", "CPC - art. 300", "CC, em seu
/// art. 186".
const LIGA: &str = r"(?:\s*[,(]\s*(?:(?:em\s+)?seus?\s+|nos?\s+)?|[ \t]*[-–—][ \t]*|[ \t]+)";

/// As siglas que nomeiam uma norma sem o "do" na frente: "art. 6º, CPC".
const SIGLA: &str = r"(?:C\.F\.(?:/(?:19)?88)?|(?:(?:CRFB|CF|CB)(?:/(?:19)?88)?|(?:N?CPC|CC)(?:/\d{2,4})?|CPPM|CPM|CPP|CP|CTN|CLT|CDC|LGPD|LINDB|ECA|LOAS|LRF|LAI|LEP)\b)";

const NUM: &str = r"\d+(?:\.\d+)?(?:[ºo°])?(?:-[A-Za-z])?";

/// A janela entre o número e a norma ("art. 5º, X, da CF") não atravessa ")", ":" nem quebra
/// de linha, para não colar um artigo numa norma de outra frase.
const JANELA: &str = r"(?:,[^.;:)\r\n]{0,60}?)??";

/// Parágrafos, incisos e alíneas em sequência, colados na citação: "§ 1º, II, \"a\"".
const PARTE: &str = concat!(
    r"(?:§§\s*\d+\s*[ºo°]?(?:\s*-[A-Z]\b|[A-NP-Z]\b)?(?:(?:\s*,\s*|\s+[ea]\s+)\d+\s*[ºo°]?(?:\s*-[A-Z]\b|[A-NP-Z]\b)?)*",
    r"|§\s*(?:\d+\s*[ºo°]?(?:\s*-[A-Z]\b|[A-NP-Z]\b)?|[úu]nico\b)",
    r"|[Pp]ar[áa]grafos?\s+(?:\d+\s*[ºo°]?(?:\s*-[A-Z]\b|[A-NP-Z]\b)?|\p{L}+)",
    r"|(?:[Ii]ncisos?\s+)?\b[IVXLC]+(?:-[A-Z])?\b|(?:[Ii]nciso|[Ii]tem)\s+[\p{L}\d]+|\b[ivxl]{2,}\b",
    r#"|[Aa]l[íi]neas?\s+["“'‘]?[a-zA-Z]\b["”'’]?\)?|["“'‘][a-zA-Z]["”'’]|\b[a-z]\)|\b[Cc]aput\b)"#,
);

const NUM_EXTENSO: &str = r"(?:primeir|segund|terceir|quart|quint|sext|setim|s[ée]tim|oitav|non|decim|d[ée]cim)[oa]s?|um|dois|tr[êe]s|quatro|cinco|seis|sete|oito|nove|dez|onze|doze|treze|catorze|quatorze|quinze|dezesseis|dezessete|dezoito|dezenove|vinte|trinta|quarenta|cinquenta|cem|cento";

struct Padroes {
    a: Regex,
    b: Regex,
    sumula: Regex,
    principios: Regex,
    codigos: Regex,
    larga: Regex,
    separa_lista: Regex,
    partes_antes: Regex,
    partes_depois: Regex,
    de_outro_artigo: Regex,
    continua: Regex,
    mais_um_artigo: Regex,
    de_outra_norma: Regex,
    norma_no_meio: Regex,
    sigla_depois: Regex,
    sigla_seguida_de_artigo: Regex,
    sigla_em_seguida: Regex,
    artigo_transcrito: Regex,
}

fn padroes() -> Option<&'static Padroes> {
    static P: OnceLock<Option<Padroes>> = OnceLock::new();
    P.get_or_init(|| {
        let norma = format!("(?:{LEI_POR_EXTENSO}{NORMA_RESTO}");
        let lista = format!(r"{NUM}(?:\s*,\s*{NUM})*(?:\s*e\s*{NUM})?");
        let lista_e = lista.replace(r"\s*e\s*", r"\s*[eE]\s*");
        let partes = format!(r"{PARTE}(?:(?:\s*,\s*(?:e\s+)?|\s+(?:e|d[oa])\s+){PARTE})*");
        Some(Padroes {
            a: Regex::new(&format!(
                r"(?i)\bart(?:igo)?s?\.?\s*({lista})\s*({JANELA})\s*,?\s+d[aeo]s?\s+({norma}(?:{DATA})?)"
            ))
            .ok()?,
            b: Regex::new(&format!(r"(?i)\b({norma}(?:{DATA})?){OUTRO_NOME}{LIGA}\bart(?:igo)?s?\.?\s*({lista})")).ok()?,
            sumula: Regex::new(
                r"(?i)\bS[úu]mula\s+(Vinculante\s+)?n?[.ºo°]?\s*(\d{1,3}(?:\.\d{3})+|\d+)(?:\s+d[oe]\s+(STF|STJ|TST|Supremo\s+Tribunal\s+Federal|Superior\s+Tribunal\s+de\s+Justi[çc]a|Tribunal\s+Superior\s+do\s+Trabalho))?",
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
                r"(?i)\b(?:art(?:igo)?s?\.?\s*(?:\d+|(?:{NUM_EXTENSO})\b)|S[úu]mulas?\s+(?:Vinculantes?\s+)?n?[.ºo°]?\s*(?:\d+|(?:{NUM_EXTENSO})\b))"
            ))
            .ok()?,
            separa_lista: Regex::new(r"(?i)\s*,\s*|\s+e\s+").ok()?,
            partes_antes: Regex::new(&format!(r"({partes})\s*,?\s+(d[oa]s?)\s+$")).ok()?,
            partes_depois: Regex::new(&format!(r"^{OUTRO_NOME}\s*,?\s*(?:e\s+)?({partes})")).ok()?,
            de_outro_artigo: Regex::new(r"(?i)^\s*,?\s*d[oa]s?\s+(?:mesm[oa]s?\s+)?art").ok()?,
            continua: Regex::new(&format!(
                r"(?i)^\s*,?\s*e\s+({lista})\s*({JANELA})\s*,?\s+d[oa]s?\s+({norma}(?:{DATA})?)"
            ))
            .ok()?,
            mais_um_artigo: Regex::new(&format!(
                r"(?i)^(?:\s*[,;]\s*(?:e\s+)?|\s+e\s+)art(?:igo)?s?\.?\s*({lista})"
            ))
            .ok()?,
            de_outra_norma: Regex::new(
                r"^\s*,?\s*(?i:d[oa]s?|d(?:aquel|est|ess)[ae]s?)\s+(?:\p{Lu}|(?i:lei|decreto|c[óo]digo|estatuto|regimento|regulamento|resolu[çc][ãa]o|portaria|contrato|edital|mesm|referid|citad)\b)",
            )
            .ok()?,
            sigla_depois: Regex::new(&format!(
                r"\b(?i:art(?:igo)?s?\b\.?)\s*({lista_e})((?:\s*,?\s*{partes})?)\s*,?\s+({SIGLA})"
            ))
            .ok()?,
            sigla_seguida_de_artigo: Regex::new(&format!(r"(?i)^{LIGA}art")).ok()?,
            sigla_em_seguida: Regex::new(&format!(r"^\s*,?\s+{SIGLA}")).ok()?,
            artigo_transcrito: Regex::new(&format!(
                r#"^(?i:art\.?)\s*({NUM})(?:\s*[-–—]|\.|\s)\s*["“]?\p{{Lu}}"#
            ))
            .ok()?,
            norma_no_meio: Regex::new(
                r"\b(?i:d[oa]s?)\s+\p{Lu}[^,;]*(?:,|\s(?i:e))\s+\d[\d.]*[ºo°]?(?:-[A-Z])?\s*$",
            )
            .ok()?,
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

/// A citação sem a norma, para cada artigo da lista. O que vem depois da lista é do último artigo
/// ("arts. 186 e 927, parágrafo único"); o que vem antes não diz de qual é, e a lista fica inteira.
fn dispositivos(
    p: &Padroes,
    texto: &str,
    (inicio, fim): (usize, usize),
    lista: &str,
    dentro: &str,
) -> Vec<(String, String)> {
    // As partes ficam coladas no artigo: basta olhar um pedaço curto do que vem antes.
    let perto = texto[..inicio].char_indices().rev().nth(200);
    let antes = &texto[perto.map_or(0, |(i, _)| i)..inicio];
    let antes = p.partes_antes.captures(antes);
    let depois = p.partes_depois.captures(&texto[fim..]).and_then(|c| {
        let partes = c.get(1)?;
        // "art. 85 do CPC, § 2º do art. 90": o parágrafo é do artigo seguinte.
        let seguinte = &texto[fim + partes.end()..];
        (!p.de_outro_artigo.is_match(seguinte)).then(|| format!(", {}", partes.as_str()))
    });
    let depois = format!("{}{}", dentro.trim_end(), depois.unwrap_or_default());
    let numeros: Vec<&str> = p
        .separa_lista
        .split(lista)
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .collect();
    let ultimo = numeros.len().saturating_sub(1);
    let citado = |(i, n): (usize, &&str)| {
        let cauda = if i == ultimo { depois.as_str() } else { "" };
        let dispositivo = match &antes {
            Some(c) if ultimo > 0 => format!("{} {} arts. {lista}{cauda}", &c[1], &c[2]),
            Some(c) => format!("{} {} art. {n}{cauda}", &c[1], &c[2]),
            None => format!("art. {n}{cauda}"),
        };
        (n.to_string(), dispositivo)
    };
    numeros.iter().enumerate().map(citado).collect()
}

/// Onde terminam o parágrafo, o inciso e a alínea que vêm logo depois da lista.
fn fim_das_partes(p: &Padroes, depois: &str) -> usize {
    let partes = p.partes_depois.captures(depois);
    partes.and_then(|c| c.get(1)).map_or(0, |m| m.end())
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
    let (mut spans_b, mut sem_dono) = (Vec::new(), Vec::new());
    let artigo = |inicio, fim, norma: &str, (n, dispositivo): (String, String)| Citacao {
        texto: primeiros(texto[inicio..fim].trim(), 120),
        tipo: Tipo::Artigo,
        norma: Some(norma.trim().to_string()),
        artigo: Some(n),
        dispositivo: Some(dispositivo),
        vinculante: false,
        inicio,
        fim,
    };
    for c in p.a.captures_iter(texto) {
        let (Some(todo), Some(lista), Some(dentro), Some(norma)) =
            (c.get(0), c.get(1), c.get(2), c.get(3))
        else {
            continue;
        };
        // "arts. 93, IX, da Carta Tal e 832 da CLT": a CLT é do 832, e o 93 fica como não lido.
        if p.norma_no_meio.is_match(dentro.as_str()) {
            continue;
        }
        let (inicio, mut fim) = (todo.start(), todo.end());
        spans_a.push((inicio, fim));
        for d in dispositivos(p, texto, (inicio, fim), lista.as_str(), dentro.as_str()) {
            cits.push(artigo(inicio, fim, norma.as_str(), d));
        }
        // "art. 93, IX, da CF e 832 da CLT": o segundo vem sem "art.".
        while let Some(c) = p.continua.captures(&texto[fim..]) {
            let (Some(todo), Some(lista), Some(dentro), Some(norma)) =
                (c.get(0), c.get(1), c.get(2), c.get(3))
            else {
                break;
            };
            if dentro.as_str().to_lowercase().contains("art") {
                break;
            }
            let trecho = (fim + lista.start(), fim + todo.end());
            for d in dispositivos(p, texto, trecho, lista.as_str(), dentro.as_str()) {
                cits.push(artigo(trecho.0, trecho.1, norma.as_str(), d));
            }
            spans_a.push(trecho);
            fim = trecho.1;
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
        let (mut inicio, mut fim, mut lista) = (todo.start(), todo.end(), lista.as_str());
        loop {
            // "CF (art. 10 do Regimento Interno)": o artigo não é da CF.
            let resto = fim + fim_das_partes(p, &texto[fim..]);
            if p.de_outra_norma.is_match(&texto[resto..]) {
                break;
            }
            // "CLT (art. 10, CPC)": não dá para saber de qual das duas ele é.
            if let Some(sigla) = p.sigla_em_seguida.find(&texto[resto..]) {
                let depois = &texto[resto + sigla.end()..];
                if !p.sigla_seguida_de_artigo.is_match(depois) {
                    sem_dono.push((inicio, fim));
                    break;
                }
            }
            spans_b.push((inicio, fim));
            for d in dispositivos(p, texto, (inicio, fim), lista, "") {
                cits.push(artigo(inicio, fim, norma.as_str(), d));
            }
            // "CF, art. 5º, LV, e art. 93, IX": o segundo é da mesma norma.
            let Some((mais, outra)) = p
                .mais_um_artigo
                .captures(&texto[resto..])
                .and_then(|c| Some((c.get(0)?, c.get(1)?)))
            else {
                break;
            };
            let achado = &texto[resto..resto + mais.end()];
            let separador = achado.to_lowercase().find("art").unwrap_or_default();
            (inicio, fim) = (resto + separador, resto + mais.end());
            lista = outra.as_str();
            if sobrepoe(inicio, fim, &spans_a) {
                break;
            }
        }
    }
    // "art. 487, I, CPC": a norma vem depois, sem o "do".
    for c in p.sigla_depois.captures_iter(texto) {
        let (Some(todo), Some(lista), Some(dentro), Some(norma)) =
            (c.get(0), c.get(1), c.get(2), c.get(3))
        else {
            continue;
        };
        let (inicio, fim) = (todo.start(), todo.end());
        // "art. 10, CPC, art. 300": a sigla pode ser do artigo seguinte.
        let ja_coberta = [&spans_a, &spans_b, &sem_dono]
            .iter()
            .any(|s| sobrepoe(inicio, fim, s));
        if p.sigla_seguida_de_artigo.is_match(&texto[fim..]) || ja_coberta {
            continue;
        }
        spans_a.push((inicio, fim));
        for d in dispositivos(p, texto, (inicio, fim), lista.as_str(), dentro.as_str()) {
            cits.push(artigo(inicio, fim, norma.as_str(), d));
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
            artigo: Some(num.as_str().replace('.', "")),
            dispositivo: None,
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
                dispositivo: None,
                vinculante: false,
                inicio: m.start(),
                fim: m.end(),
            });
        }
    }
    cits.sort_by_key(|c| c.inicio);
    cits
}

/// Se ali começa a cópia de um artigo que o texto também cita com a norma.
fn transcrito(p: &Padroes, texto: &str, inicio: usize, citacoes: &[Citacao]) -> bool {
    let linha = texto[..inicio].rsplit('\n').next().unwrap_or_default();
    let abre = linha.trim_end().ends_with(['"', '“', '‘', '\'']);
    if !abre && linha.contains(char::is_alphanumeric) {
        return false;
    }
    let so_numero = |n: &str| n.replace(['.', 'º', 'o', '°'], "").to_uppercase();
    p.artigo_transcrito
        .captures(&texto[inicio..])
        .is_some_and(|c| {
            let numero = so_numero(&c[1]);
            citacoes.iter().any(|c| {
                c.tipo == Tipo::Artigo
                    && c.artigo.as_deref().map(so_numero).as_ref() == Some(&numero)
            })
        })
}

/// Menções com cara de citação ("art. 5", "artigo quinto", "Súmula 7") que nenhuma citação
/// cobre: o verificador não as leu. Devolve o trecho de cada uma (até 90 caracteres). O artigo
/// transcrito ("Art. 279. É nulo o processo") sai da conta quando o texto também o cita com a
/// norma: aí ele já foi conferido.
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
        .filter(|m| !transcrito(p, texto, m.start(), citacoes))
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

    fn pares(t: &str) -> Vec<(String, String)> {
        extrair_citacoes(t)
            .into_iter()
            .filter(|c| c.tipo == Tipo::Artigo)
            .map(|c| {
                (
                    c.norma.unwrap_or_default(),
                    c.dispositivo.unwrap_or_default(),
                )
            })
            .collect()
    }

    /// 283, 284 e 285: o jeito como as decisões de verdade citam.
    #[test]
    fn citacoes_como_nas_decisoes() {
        for (texto, esperado) in [
            (
                "DAS MULTAS DOS ARTS. 467 E 477 DA CLT",
                vec![("CLT", "art. 467"), ("CLT", "art. 477")],
            ),
            (
                "arts. 93, IX, da Carta Magna e 832 da CLT",
                vec![("Carta Magna", "art. 93, IX"), ("CLT", "art. 832")],
            ),
            (
                "art. 5º, LV, da CF, e 489, § 1º, do CPC, procede",
                vec![("CF", "art. 5º, LV"), ("CPC", "art. 489, § 1º")],
            ),
            (
                "Constituição Federal (art. 226, § 8º) protege",
                vec![("Constituição Federal", "art. 226, § 8º")],
            ),
            (
                "Código Civil, em seu art. 186, e a CLT, no art. 2º",
                vec![("Código Civil", "art. 186"), ("CLT", "art. 2º")],
            ),
            ("CPC - art. 300", vec![("CPC", "art. 300")]),
            ("CPC art. 300", vec![("CPC", "art. 300")]),
            (
                "CF (art. 5º, LV, e art. 93, IX)",
                vec![("CF", "art. 5º, LV"), ("CF", "art. 93, IX")],
            ),
            (
                "CF, art. 5º, e art. 186 do CC",
                vec![("CC", "art. 186"), ("CF", "art. 5º")],
            ),
            ("LRF (LC 101/2000), art. 14", vec![("LRF", "art. 14")]),
        ] {
            let mut achados = pares(texto);
            achados.sort();
            let achados: Vec<_> = achados
                .iter()
                .map(|(n, d)| (n.as_str(), d.as_str()))
                .collect();
            let mut esperado = esperado;
            esperado.sort_unstable();
            assert_eq!(achados, esperado, "{texto}");
            assert!(
                mencoes_nao_classificadas(texto, &extrair_citacoes(texto)).is_empty(),
                "{texto}"
            );
        }
    }

    /// 295: a sigla depois da vírgula, sem "do", e outros nomes do CPC e da Constituição.
    #[test]
    fn a_sigla_vem_depois_sem_o_do() {
        for (texto, norma, dispositivo) in [
            ("cooperação (art. 6º, CPC).", "CPC", "art. 6º"),
            ("extingo, art. 487, I, CPC.", "CPC", "art. 487, I"),
            ("ART. 487, I, CPC/2015", "CPC/2015", "art. 487, I"),
            ("art. 186 CC", "CC", "art. 186"),
            ("art. 300 do NCPC", "NCPC", "art. 300"),
            ("art. 5º, LV, C.F.", "C.F.", "art. 5º, LV"),
            ("art. 5º, LV, da CB/88", "CB/88", "art. 5º, LV"),
            ("art. 5º da CRFB/1988", "CRFB/1988", "art. 5º"),
            (
                "art. 5º, LV, do texto constitucional",
                "texto constitucional",
                "art. 5º, LV",
            ),
            (
                "art. 564, III, \"C\", DO CPP",
                "CPP",
                "art. 564, III, \"C\"",
            ),
        ] {
            assert_eq!(
                pares(texto),
                [(norma.into(), dispositivo.into())],
                "{texto}"
            );
            let id = crate::normas::resolver_alias(norma);
            assert!(id.is_some(), "{norma}");
        }
        assert_eq!(
            pares("arts. 9º e 10, CPC").len(),
            2,
            "a lista inteira é do CPC"
        );
        // A sigla pode ser do artigo seguinte ou de outra norma: fica para a pessoa.
        assert_eq!(
            pares("art. 10, CPC, art. 300"),
            [("CPC".into(), "art. 300".into())]
        );
        assert!(pares("a CLT (art. 10, CPC)").is_empty());
        assert!(pares("art. 10 do Regimento Interno, CPC").is_empty());
        // "c.f." minúsculo é "confira".
        assert!(pares("c.f. art. 10").is_empty());
    }

    #[test]
    fn artigo_transcrito_so_sai_da_conta_se_foi_citado() {
        let lei = "\"Art. 279. É nulo o processo quando o membro não for intimado.\"";
        let orfas = |t: &str| mencoes_nao_classificadas(t, &extrair_citacoes(t)).len();
        assert_eq!(orfas(&format!("Diz o art. 279 do CPC:\n{lei}")), 0);
        assert_eq!(orfas(lei), 1);
        assert_eq!(orfas(&format!("Diz o art. 278 do CPC:\n{lei}")), 1);
        assert_eq!(orfas("O art. 279 do CPC vale. Já o Art. 279. É nulo"), 1);
    }

    /// O artigo de uma norma que não conhecemos não vai para a norma vizinha: fica como não lido.
    #[test]
    fn artigo_de_norma_desconhecida_nao_vira_da_vizinha() {
        for texto in [
            "arts. 93, IX, da Carta Tal e 832 da CLT",
            "CF (art. 10 do Regimento Interno)",
            "CF, art. 10 desta Lei",
            "CÓDIGO CIVIL\nArt. 1º O contrato",
        ] {
            assert!(pares(texto).is_empty(), "{texto}: {:?}", pares(texto));
            assert_eq!(mencoes_nao_classificadas(texto, &[]).len(), 1, "{texto}");
        }
        // O segundo artigo é de outra norma: só o primeiro é da CF.
        let texto = "CF, art. 5º, e art. 10 do Regimento Interno";
        assert_eq!(pares(texto), [("CF".into(), "art. 5º".into())]);
        assert_eq!(
            mencoes_nao_classificadas(texto, &extrair_citacoes(texto)).len(),
            1
        );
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
    fn sumula_com_ponto_de_milhar() {
        for texto in ["Súmula 9.999 do STJ", "Sumula nº 9.999 do STJ."] {
            let c = extrair_citacoes(texto);
            assert_eq!(c[0].artigo.as_deref(), Some("9999"), "{texto}");
            assert_eq!(c[0].norma.as_deref(), Some("STJ"), "{texto}");
        }
        let c = extrair_citacoes("Aplica-se a Súmula 385. 100 pessoas.");
        assert_eq!(c[0].artigo.as_deref(), Some("385"));
        let plural = "as Súmulas 7 e 83 do STJ";
        assert_eq!(
            mencoes_nao_classificadas(plural, &extrair_citacoes(plural)).len(),
            1
        );
    }

    #[test]
    fn a_parte_do_artigo_vem_de_dentro_de_antes_ou_de_depois() {
        for (texto, esperado) in [
            ("o art. 85, § 99, do CPC, fixa", vec!["art. 85, § 99"]),
            (
                "nos termos do § 2º do art. 85 do CPC",
                vec!["§ 2º do art. 85"],
            ),
            (
                "o inciso I do § 3º do art. 85 do CPC",
                vec!["inciso I do § 3º do art. 85"],
            ),
            ("CPC, art. 1.022, IX.", vec!["art. 1.022, IX"]),
            (
                "CF, art. 5º, incisos V e X, e a lei",
                vec!["art. 5º, incisos V e X"],
            ),
            (
                "art. 49 do CDC, parágrafo único, vale",
                vec!["art. 49, parágrafo único"],
            ),
            (
                "arts. 186 e 927, parágrafo único, do CC",
                vec!["art. 186", "art. 927, parágrafo único"],
            ),
            (
                "parágrafo único dos arts. 186 e 927 do CC",
                vec!["parágrafo único dos arts. 186 e 927"; 2],
            ),
            (
                "art. 85 do CPC, § 2º do art. 90 do CPC",
                vec!["art. 85", "§ 2º do art. 90"],
            ),
            ("art. 85, §§ 2º e 3º, do CPC", vec!["art. 85, §§ 2º e 3º"]),
            (
                "CPC, art. 85, §§ 2º, 3º e 99, e 500 reais",
                vec!["art. 85, §§ 2º, 3º e 99"],
            ),
            (
                "o § 1º do art. 10 e o § 2º do art. 85 do CPC",
                vec!["§ 2º do art. 85"],
            ),
            ("CPC, art. 135, § 6ºB, e outros", vec!["art. 135, § 6ºB"]),
            ("CF, art. 5º, xi, vale", vec!["art. 5º, xi"]),
            ("CPC, art. 85, § 4º - A autora alega", vec!["art. 85, § 4º"]),
            (
                "Lei nº 8.078, de 11 de setembro de 1990, art. 18, § 1º",
                vec!["art. 18, § 1º"],
            ),
            ("LRF (LC 101/2000), art. 14-A, V", vec!["art. 14-A, V"]),
            ("LC 123/2006, art. 9, § 8º", vec!["art. 9, § 8º"]),
            (
                "art. 18 do CDC (Lei nº 8.078/1990), § 1º",
                vec!["art. 18, § 1º"],
            ),
            ("DL 3.688/1941, art. 21", vec!["art. 21"]),
            ("MP 2.200-2/2001, art. 10, § 2º", vec!["art. 10, § 2º"]),
            ("CPC, art. 85 § 99", vec!["art. 85, § 99"]),
            (
                "CDC, art. 51, parágrafo primeiro",
                vec!["art. 51, parágrafo primeiro"],
            ),
            ("CDC, art. 6º, e o autor", vec!["art. 6º"]),
        ] {
            let citacoes = extrair_citacoes(texto);
            let lidos: Vec<&str> = citacoes
                .iter()
                .filter_map(|c| c.dispositivo.as_deref())
                .collect();
            assert_eq!(lidos, esperado, "{texto}");
        }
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
