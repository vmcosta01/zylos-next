//! O que cada mudança entre duas versões mexe (número, prazo, negação, obrigação) e o relatório
//! para gente ler (F83.3).

use crate::comparar::{trechos, Mudanca, Par, Trecho};
use crate::vista::Linha;

const NUMEROS: &[&str] = &[
    "um",
    "uma",
    "dois",
    "duas",
    "três",
    "quatro",
    "cinco",
    "seis",
    "sete",
    "oito",
    "nove",
    "dez",
    "onze",
    "doze",
    "treze",
    "quatorze",
    "catorze",
    "quinze",
    "dezesseis",
    "dezessete",
    "dezoito",
    "dezenove",
    "vinte",
    "trinta",
    "quarenta",
    "cinquenta",
    "sessenta",
    "setenta",
    "oitenta",
    "noventa",
    "cem",
    "cento",
    "duzentos",
    "trezentos",
    "quatrocentos",
    "quinhentos",
    "seiscentos",
    "setecentos",
    "oitocentos",
    "novecentos",
    "mil",
    "milhão",
    "milhões",
    "metade",
    "terço",
    "terços",
    "quarto",
    "quartos",
    "dobro",
    "triplo",
];
const NEGACOES: &[&str] = &[
    "não",
    "nem",
    "nunca",
    "jamais",
    "sem",
    "salvo",
    "exceto",
    "vedado",
    "vedada",
    "proibido",
    "proibida",
    "nenhum",
    "nenhuma",
    "inclusive",
    "somente",
    "apenas",
];
const PRAZOS: &[&str] = &[
    "dia",
    "dias",
    "mês",
    "meses",
    "ano",
    "anos",
    "hora",
    "horas",
    "semana",
    "semanas",
    "úteis",
    "corridos",
    "mensal",
    "anual",
    "semestral",
    "trimestral",
    "imediatamente",
    "indeterminado",
];
const OBRIGACOES: &[&str] = &[
    "deve",
    "devem",
    "deverá",
    "deverão",
    "pode",
    "podem",
    "poderá",
    "poderão",
    "obriga",
    "obrigam",
    "obriga-se",
    "facultado",
    "facultada",
    "faculta",
    "responde",
    "respondem",
    "responderá",
    "responderão",
    "renuncia",
    "renunciam",
];

fn palavras(texto: &str) -> Vec<String> {
    texto
        .split(|c: char| !c.is_alphanumeric() && c != '-')
        .filter(|p| !p.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// O que a troca mexe e merece atenção.
pub fn alertas(de: &str, para: &str) -> Vec<&'static str> {
    let (a, b) = (palavras(de), palavras(para));
    let difere = |lista: &[&str]| {
        let so = |p: &[String]| -> Vec<String> {
            p.iter()
                .filter(|x| lista.contains(&x.as_str()))
                .cloned()
                .collect()
        };
        so(&a) != so(&b)
    };
    let digitos = |t: &str| -> Vec<String> {
        t.split(|c: char| !c.is_ascii_digit())
            .filter(|p| !p.is_empty())
            .map(ToString::to_string)
            .collect()
    };
    let mut saida = Vec::new();
    if digitos(de) != digitos(para) || difere(NUMEROS) || de.contains('%') != para.contains('%') {
        saida.push("número");
    }
    if difere(PRAZOS) {
        saida.push("prazo");
    }
    if difere(NEGACOES) {
        saida.push("negação ou exceção");
    }
    if difere(OBRIGACOES) {
        saida.push("obrigação");
    }
    saida
}

/// O relatório das mudanças, com as que têm alerta primeiro.
pub fn relatorio(mudancas: &[Mudanca]) -> String {
    let mut graves = Vec::new();
    let mut outras = Vec::new();
    let mut numeros = Vec::new();
    for m in mudancas {
        let (texto, avisos) = match m {
            Mudanca::Renumerada(p) => {
                numeros.push(format!("{} → {}", numero(&p.antes), numero(&p.depois)));
                continue;
            }
            Mudanca::Alterada(p) => por_extenso(p, "mudou"),
            Mudanca::Movida(p) => por_extenso(p, "mudou de lugar"),
            Mudanca::Incluida(l) => (format!("INCLUÍDA {l}"), alertas("", &l.texto)),
            Mudanca::Excluida(l) => (format!("EXCLUÍDA {l}"), alertas(&l.texto, "")),
        };
        if avisos.is_empty() {
            outras.push(format!("- {texto}"));
        } else {
            graves.push(format!("- ⚠️ [{}] {texto}", avisos.join(", ")));
        }
    }
    let mut saida = vec![format!(
        "{} mudança(s) de texto, {} com alerta.",
        graves.len() + outras.len(),
        graves.len()
    )];
    saida.extend(graves);
    saida.extend(outras);
    if !numeros.is_empty() {
        saida.push(format!("Mudou só o número: {}.", numeros.join(", ")));
    }
    saida.join("\n")
}

fn numero(l: &Linha) -> &str {
    l.numero.as_deref().unwrap_or("sem número")
}

/// Uma cláusula alterada ou movida, com cada troca, e os alertas dela.
fn por_extenso(p: &Par, verbo: &str) -> (String, Vec<&'static str>) {
    let trechos = trechos(p);
    let mut avisos: Vec<&'static str> = Vec::new();
    for aviso in trechos.iter().flat_map(|t| alertas(&t.de, &t.para)) {
        if !avisos.contains(&aviso) {
            avisos.push(aviso);
        }
    }
    let nome = match &p.depois.numero {
        Some(n) => format!("Cláusula {n}"),
        None => {
            let comeco: String = p.depois.texto.chars().take(60).collect();
            format!("\"{comeco}\"")
        }
    };
    let antes = if p.antes.numero == p.depois.numero {
        String::new()
    } else {
        format!(" (antes {})", numero(&p.antes))
    };
    let trocas: Vec<String> = trechos.iter().map(troca).collect();
    let fim = if trocas.is_empty() {
        ", com o mesmo texto".to_string()
    } else {
        format!(": {}", trocas.join("; "))
    };
    (format!("{nome}{antes} {verbo}{fim}"), avisos)
}

fn troca(t: &Trecho) -> String {
    let (antes, depois) = &t.contexto;
    let meio = match (t.de.as_str(), t.para.as_str()) {
        ("", novo) => format!("[entrou \"{novo}\"]"),
        (velho, "") => format!("[saiu \"{velho}\"]"),
        (velho, novo) => format!("[\"{velho}\" → \"{novo}\"]"),
    };
    // O espaço da ponta foi embora com a palavra trocada.
    let colou = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    let esquerda = if colou(antes.chars().last()) { " " } else { "" };
    let direita = if colou(depois.chars().next()) {
        " "
    } else {
        ""
    };
    format!("…{antes}{esquerda}{meio}{direita}{depois}…")
}
