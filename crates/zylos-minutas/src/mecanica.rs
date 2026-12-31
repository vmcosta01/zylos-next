//! Defeitos de contrato que se acham sem modelo (F83.4): referência a cláusula que não existe,
//! número que não bate com o extenso, anexo que falta, lacuna por preencher e número repetido.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use zylos_word::vista::Linha;

static REFERENCIA: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:cl[áa]usulas?|subcl[áa]usulas?|itens|item)\s+(\d+(?:\.\d+)*(?:(?:\s*,\s*|\s+e\s+|\s+ou\s+|\s+a\s+)\d+(?:\.\d+)*)*)([^.;\n]{0,40})").ok()
});
/// O que vem depois da referência e a manda para outro documento.
static DE_FORA: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)^[ªº°,]?\s*(?:d[oae]s?|n[oa]s?)\s+(?:(?:presente\s+)?anexo|acordo|lei|contrato\s+(?:social|principal|original)|conven[çc][ãa]o|edital|proposta|regulamento|estatuto|termo|c[óo]digo)").ok()
});
static NUMERO: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\d+(?:\.\d+)*").ok());
/// Número digitado no começo da linha: "15.", "15.1 ", "Cláusula 15ª".
static NUMERO_NO_COMECO: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)^\s*(?:cl[áa]usula\s+)?(\d+(?:\.\d+)*)(?:[ªº°.)\s–:-]|$)").ok()
});
static COM_EXTENSO: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(\d[\d.,]*)\s*(%?)\s*\(([^()]{2,120})\)").ok());
static ANEXO: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"\b(?:Anexo|ANEXO)\s+([IVX]+|\d+|[A-Z])\b").ok());
static LACUNA: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)_{3,}|\[\s*(?:\.{3}|…|●|•|preencher[^\]]*|falta[^\]]*|inserir[^\]]*)\s*\]|\bxx/xx\b|\bx{3,}\b|R\$\s*x+\b").ok()
});

/// Uma frase por defeito achado, com o número da cláusula quando há.
pub fn conferir(linhas: &[Linha]) -> Vec<String> {
    let numeros: Vec<Option<String>> = linhas.iter().map(numero_da_linha).collect();
    let existem: HashSet<&str> = numeros.iter().flatten().map(String::as_str).collect();
    let mut achados = Vec::new();
    for (linha, numero) in linhas.iter().zip(&numeros) {
        let onde = onde(linha, numero.as_deref());
        referencias(&linha.texto, &existem, &onde, &mut achados);
        extensos(&linha.texto, &onde, &mut achados);
        if !assinatura(&linha.texto) {
            for m in casos(&LACUNA, &linha.texto) {
                achados.push(format!("{onde}: ficou por preencher {:?}", &m[0]));
            }
        }
    }
    repetidos(&numeros, &mut achados);
    anexos(linhas, &numeros, &mut achados);
    let mut vistos = HashSet::new();
    achados.retain(|a| vistos.insert(a.clone()));
    achados
}

fn casos<'t>(
    padrao: &'static LazyLock<Option<Regex>>,
    texto: &'t str,
) -> impl Iterator<Item = regex::Captures<'t>> {
    padrao.iter().flat_map(move |r| r.captures_iter(texto))
}

fn onde(linha: &Linha, numero: Option<&str>) -> String {
    match numero {
        Some(n) => format!("cláusula {n}"),
        None => format!("no trecho {:?}", comeco(&linha.texto)),
    }
}

fn comeco(texto: &str) -> String {
    texto.chars().take(40).collect()
}

/// Linha de assinatura tem um traço comprido, vazio de propósito.
fn assinatura(texto: &str) -> bool {
    texto.contains("__________") || !texto.chars().any(char::is_alphabetic)
}

/// Só os algarismos e pontos do número: "Cláusula 3ª" vira "3".
pub(crate) fn numero_da_linha(linha: &Linha) -> Option<String> {
    let automatico = linha.numero.as_deref().and_then(|n| {
        let achado = casos(&NUMERO, n).next()?;
        Some(achado[0].to_string())
    });
    automatico.or_else(|| {
        let achado = casos(&NUMERO_NO_COMECO, &linha.texto).next()?;
        Some(achado[1].to_string())
    })
}

fn referencias(texto: &str, existem: &HashSet<&str>, onde: &str, achados: &mut Vec<String>) {
    // Contrato sem cláusula numerada em algarismos: não há com o que comparar.
    if existem.is_empty() {
        return;
    }
    for m in casos(&REFERENCIA, texto) {
        let de_fora = casos(&DE_FORA, &m[2]).next().is_some();
        if de_fora {
            continue;
        }
        for n in casos(&NUMERO, &m[1]) {
            if !existem.contains(&n[0]) {
                achados.push(format!("{onde}: cita a cláusula {}, que não existe", &n[0]));
            }
        }
    }
}

fn extensos(texto: &str, onde: &str, achados: &mut Vec<String>) {
    for m in casos(&COM_EXTENSO, texto) {
        // "60% (trezentos mil reais)" diz outra coisa entre parênteses, não o extenso.
        if (&m[2] == "%") != m[3].contains("por cento") {
            continue;
        }
        let (Some(numero), Some(escrito)) = (inteiro(&m[1]), por_extenso(&m[3])) else {
            continue;
        };
        if numero != escrito {
            achados.push(format!(
                "{onde}: o número {} não bate com o extenso {:?}",
                &m[1], &m[3]
            ));
        }
    }
}

/// O número sem pontos de milhar nem centavos zerados. Com decimal de verdade, `None`.
fn inteiro(numero: &str) -> Option<u64> {
    let numero = numero.trim_end_matches(['.', ',']);
    let numero = numero.strip_suffix(",00").unwrap_or(numero);
    if numero.contains(',') {
        return None;
    }
    numero.replace('.', "").parse().ok()
}

/// "doze mil e quinhentos reais" → 12500. Palavra que não é número nem unidade dá `None`.
fn por_extenso(texto: &str) -> Option<u64> {
    let minusculo = texto.to_lowercase();
    let mut palavras = minusculo.split_whitespace().peekable();
    let (mut total, mut grupo, mut achou) = (0u64, 0u64, false);
    while let Some(p) = palavras.next() {
        let p = p.trim_matches([',', '.', ';']);
        match p {
            "e" | "de" | "dias" | "dia" | "meses" | "mês" | "anos" | "ano" | "horas" | "vezes"
            | "parcelas" | "reais" | "real" | "úteis" | "corridos" | "dólares" | "euros"
            | "americanos" => {}
            "por" => {
                palavras.next_if(|p| p.starts_with("cento"));
            }
            "mil" => {
                total += grupo.max(1) * 1_000;
                grupo = 0;
                achou = true;
            }
            "milhão" | "milhões" => {
                total += grupo.max(1) * 1_000_000;
                grupo = 0;
                achou = true;
            }
            p => {
                grupo += valor_da_palavra(p)?;
                achou = true;
            }
        }
    }
    achou.then_some(total + grupo)
}

fn valor_da_palavra(palavra: &str) -> Option<u64> {
    Some(match palavra {
        "zero" => 0,
        "um" | "uma" => 1,
        "dois" | "duas" => 2,
        "três" | "tres" => 3,
        "quatro" => 4,
        "cinco" => 5,
        "seis" => 6,
        "sete" => 7,
        "oito" => 8,
        "nove" => 9,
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
        "cem" | "cento" => 100,
        "duzentos" | "duzentas" => 200,
        "trezentos" | "trezentas" => 300,
        "quatrocentos" | "quatrocentas" => 400,
        "quinhentos" | "quinhentas" => 500,
        "seiscentos" | "seiscentas" => 600,
        "setecentos" | "setecentas" => 700,
        "oitocentos" | "oitocentas" => 800,
        "novecentos" | "novecentas" => 900,
        _ => return None,
    })
}

/// Só números compostos ("5.2"): "1." pode recomeçar num anexo.
fn repetidos(numeros: &[Option<String>], achados: &mut Vec<String>) {
    let mut vistos = HashSet::new();
    for n in numeros.iter().flatten().filter(|n| n.contains('.')) {
        if !vistos.insert(n) {
            achados.push(format!("há mais de uma cláusula com o número {n}"));
        }
    }
}

/// Cada anexo que falta sai uma vez, no primeiro lugar que o cita.
fn anexos(linhas: &[Linha], numeros: &[Option<String>], achados: &mut Vec<String>) {
    let mut vistos: HashSet<String> = linhas
        .iter()
        .filter_map(|l| {
            let m = casos(&ANEXO, &l.texto).next()?;
            let no_comeco = m.get(0)?.start() == 0;
            no_comeco.then(|| m[1].to_string())
        })
        .collect();
    for (linha, numero) in linhas.iter().zip(numeros) {
        for m in casos(&ANEXO, &linha.texto) {
            if vistos.insert(m[1].to_string()) {
                achados.push(format!(
                    "{}: o Anexo {} é citado, mas não está no arquivo",
                    onde(linha, numero.as_deref()),
                    &m[1]
                ));
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn contrato(linhas: &[&str]) -> Vec<Linha> {
        linhas
            .iter()
            .map(|t| Linha {
                numero: None,
                texto: t.to_string(),
            })
            .collect()
    }

    #[test]
    fn acha_cada_tipo_de_defeito() {
        let achados = conferir(&contrato(&[
            "1. DO OBJETO",
            "1.1 O serviço está no Anexo II e segue as cláusulas 1.1 e 9.9.",
            "2. DO PREÇO",
            "2.1 O preço é de US$ 20.000,00 (doze mil dólares), pagos em 30 (trinta) dias.",
            "2.1 O sinal é de R$ [PREENCHER: valor], conforme o Anexo II.",
        ]));
        assert_eq!(
            achados,
            [
                "cláusula 1.1: cita a cláusula 9.9, que não existe",
                "cláusula 2.1: o número 20.000,00 não bate com o extenso \"doze mil dólares\"",
                "cláusula 2.1: ficou por preencher \"[PREENCHER: valor]\"",
                "há mais de uma cláusula com o número 2.1",
                "cláusula 1.1: o Anexo II é citado, mas não está no arquivo",
            ]
        );
    }

    #[test]
    fn contrato_certo_nao_tem_achado() {
        let achados = conferir(&contrato(&[
            "CLÁUSULA 1ª – DO PREÇO",
            "1.1. R$ 1.250.300,00 (um milhão, duzentos e cinquenta mil e trezentos reais), com multa \
             de 2% (dois por cento) e juros de 0,5% (meio por cento) ao mês, conforme o Anexo I.",
            "1.2. Vale a cláusula 7.4 do acordo de sócios e o item 1.1.",
            "ANEXO I",
            "1.3. A sócia tem 60% (trezentos mil reais) do capital.",
            "1.4. Pela CONTRATADA: _______________________",
        ]));
        assert_eq!(achados, [] as [&str; 0]);
    }

    #[test]
    fn le_numeros_por_extenso() {
        for (texto, valor) in [
            ("cento e vinte dias", 120),
            ("mil e quinhentos reais", 1_500),
            ("doze mil", 12_000),
            ("dois milhões e cem mil reais", 2_100_000),
            ("dez por cento", 10),
        ] {
            assert_eq!(por_extenso(texto), Some(valor), "{texto}");
        }
        assert_eq!(por_extenso("prazo máximo"), None);
        assert_eq!(por_extenso("dias"), None);
    }
}
