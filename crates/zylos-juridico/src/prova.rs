//! Prova da leitura de documentos (F64.4), sem modelo e sem placa de vídeo.
//!
//! - [`normaliza`] tira o ruído benigno de OCR (acento, caixa, espaço, ponto de milhar) e deixa a
//!   divergência real (inclusive decimal × inteiro: "10.00" não vira "1000").
//! - [`tokens_criticos`] guarda o que muda o sentido: números, romanos em contexto legal
//!   ("inciso IV"), números por extenso e negações.
//! - [`verifica_recortes`]: duas leituras do mesmo trecho têm de ser IGUAIS depois de
//!   normalizadas. Igualdade, não semelhança: um limiar deixaria passar "maior" → "menor".
//! - [`cruza_camada_visual`]: o que se vê × a camada de texto do PDF, sem depender da ordem.
//!   O alerta veta o verde; o silêncio não concede verde.
//! - [`forense_revisao`]: sinais nos bytes do PDF (assinatura, revisões depois da assinatura).
//!   Nunca diz "íntegro" nem "fraude": bytes não validam criptografia.

use std::collections::HashSet;
use std::sync::OnceLock;

use regex::Regex;
use serde::Serialize;

use crate::normas::sem_acento;

/// Abaixo disto de sobreposição de palavras, a camada e a leitura são conteúdos diferentes.
pub const SOBREPOSICAO_MIN: f64 = 0.85;

const NUMERO_EXTENSO: &[&str] = &[
    "um",
    "uma",
    "dois",
    "duas",
    "tres",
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
    "milhao",
    "milhoes",
    "bilhao",
    "bilhoes",
    "centavos",
];
const NEGACAO: &[&str] = &[
    "nao", "nunca", "jamais", "sem", "nenhum", "nenhuma", "nem", "nada",
];

struct Padroes {
    criticos: Regex,
}

fn padroes() -> Option<&'static Padroes> {
    static P: OnceLock<Option<Padroes>> = OnceLock::new();
    P.get_or_init(|| {
        let contexto = r"clausulas?|incisos?|artigos?|art|paragrafos?|titulos?|capitulos?|livros?|alineas?|item|itens|anexos?|tabelas?|leis?|sumulas?|inc";
        let mut palavras: Vec<&str> = NUMERO_EXTENSO.iter().chain(NEGACAO).copied().collect();
        palavras.sort_by_key(|p| std::cmp::Reverse(p.len()));
        Some(Padroes {
            // Sobre o texto já sem acento e em minúsculas: o romano é casado em minúsculas.
            criticos: Regex::new(&format!(
                r"(?P<num>\d+)|(?:\b(?:{contexto})|§)\.?\s*(?P<rom>[ivxlcdm]+)\b|\b(?P<pal>{})\b",
                palavras.join("|")
            ))
            .ok()?,
        })
    })
    .as_ref()
}

/// Tira o ponto ou espaço de milhar só antes de um grupo de exatamente 3 dígitos.
fn sem_milhar(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    for (i, &ch) in c.iter().enumerate() {
        let separador = matches!(ch, '.' | ' ')
            && i > 0
            && c[i - 1].is_ascii_digit()
            && c.get(i + 1..i + 4)
                .is_some_and(|g| g.iter().all(char::is_ascii_digit))
            && !c.get(i + 4).is_some_and(char::is_ascii_digit);
        if !separador {
            out.push(ch);
        }
    }
    out
}

/// Sem acento, minúsculo, sem milhar e sem espaço fora de número (o espaço entre dígitos fica).
pub fn normaliza(s: &str) -> String {
    let s = sem_milhar(&sem_acento(s));
    let c: Vec<char> = s.chars().collect();
    c.iter()
        .enumerate()
        .filter(|&(i, ch)| {
            !ch.is_whitespace()
                || (i > 0
                    && c[i - 1].is_ascii_digit()
                    && c.get(i + 1).is_some_and(char::is_ascii_digit))
        })
        .map(|(_, ch)| *ch)
        .collect()
}

/// As palavras do texto, como conjunto (a ordem não importa).
pub fn palavras(s: &str) -> HashSet<String> {
    sem_acento(s)
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

/// Os tokens que mudam o sentido, na ordem em que aparecem.
pub fn tokens_criticos(s: &str) -> Vec<String> {
    let Some(p) = padroes() else {
        return Vec::new();
    };
    let t = sem_milhar(&sem_acento(s));
    p.criticos
        .captures_iter(&t)
        .filter_map(|c| {
            c.name("rom")
                .or_else(|| c.name("num"))
                .or_else(|| c.name("pal"))
                .map(|m| m.as_str().to_string())
        })
        .collect()
}

/// Um trecho conferido contra a sua releitura.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Trecho {
    pub extraido: String,
    pub releitura: String,
    pub ok: bool,
    pub motivo: Option<&'static str>,
}

/// Confere cada trecho com a releitura do mesmo recorte. `ok` só com os dois iguais depois de
/// normalizados e não vazios.
pub fn verifica_recortes(extraidos: &[String], releituras: &[String]) -> Vec<Trecho> {
    (0..extraidos.len().max(releituras.len()))
        .map(|i| {
            let e = extraidos.get(i).cloned().unwrap_or_default();
            let r = releituras.get(i).cloned().unwrap_or_default();
            let (ne, nr) = (normaliza(&e), normaliza(&r));
            let motivo = if ne.is_empty() || nr.is_empty() {
                Some("trecho sem conteúdo: não é prova")
            } else if ne != nr {
                Some("as leituras divergem: [VERIFICAR]")
            } else {
                None
            };
            Trecho {
                extraido: e,
                releitura: r,
                ok: motivo.is_none(),
                motivo,
            }
        })
        .collect()
}

/// A camada de texto do PDF contra a leitura visual.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Cruzamento {
    /// Sem camada de texto não há o que cruzar.
    pub aplicavel: bool,
    pub alerta: bool,
    pub sobreposicao: Option<f64>,
    pub criticos_batem: Option<bool>,
    pub mensagem: Option<&'static str>,
}

/// Alerta quando os tokens críticos divergem ou as palavras se sobrepõem pouco (texto oculto ou
/// trocado). Não depende da ordem: PDF em duas colunas tem as mesmas palavras em outra ordem.
pub fn cruza_camada_visual(camada: &str, visual: &str) -> Cruzamento {
    if camada.trim().is_empty() {
        return Cruzamento {
            aplicavel: false,
            alerta: false,
            sobreposicao: None,
            criticos_batem: None,
            mensagem: None,
        };
    }
    let mut a = tokens_criticos(camada);
    let mut b = tokens_criticos(visual);
    a.sort();
    b.sort();
    let criticos_batem = a == b;
    let (pc, pv) = (palavras(camada), palavras(visual));
    let uniao = pc.union(&pv).count();
    let jac = if uniao == 0 {
        1.0
    } else {
        pc.intersection(&pv).count() as f64 / uniao as f64
    };
    let alerta = !criticos_batem || jac < SOBREPOSICAO_MIN;
    let mensagem = match (alerta, criticos_batem) {
        (false, _) => None,
        (true, false) => {
            Some("ALERTA: valor, artigo ou negação diverge entre o que se vê e o texto embaixo")
        }
        (true, true) => Some("ALERTA: o que se vê diverge do texto embaixo (texto oculto?)"),
    };
    Cruzamento {
        aplicavel: true,
        alerta,
        sobreposicao: Some((jac * 1000.0).round() / 1000.0),
        criticos_batem: Some(criticos_batem),
        mensagem,
    }
}

/// Sinais de revisão de um PDF assinado, lidos dos bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Revisao {
    pub tem_assinatura: bool,
    /// Quantos `%%EOF` além do primeiro.
    pub revisoes_incrementais: usize,
    /// Há bytes depois do trecho assinado pela 1ª assinatura.
    pub conteudo_apos_1a_assinatura: bool,
    /// Chaves que executam algo ao abrir (`/JavaScript`, `/OpenAction`, `/Launch`...).
    pub acoes_perigosas: Vec<&'static str>,
    pub alerta: bool,
    /// Sempre com \[VERIFICAR\] quando há assinatura: bytes não validam a criptografia.
    pub veredito: String,
}

fn conta(bytes: &[u8], agulha: &[u8]) -> usize {
    bytes.windows(agulha.len()).filter(|w| *w == agulha).count()
}

fn primeiro_byterange(bytes: &[u8]) -> Option<[u64; 4]> {
    let i = bytes.windows(10).position(|w| w == b"/ByteRange")?;
    let resto = String::from_utf8_lossy(bytes.get(i + 10..(i + 120).min(bytes.len()))?);
    let dentro = resto.trim_start().strip_prefix('[')?;
    let nums: Vec<u64> = dentro
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .take(4)
        .filter_map(|s| s.parse().ok())
        .collect();
    nums.try_into().ok()
}

/// Lê os sinais nos bytes. Nunca afirma integridade (edição do mesmo tamanho é invisível sem a
/// criptografia) nem fraude certa (conteúdo depois da assinatura pode ser outra assinatura).
pub fn forense_revisao(bytes: &[u8]) -> Revisao {
    let tem_assinatura = conta(bytes, b"/ByteRange") > 0;
    let revisoes_incrementais = conta(bytes, b"%%EOF").saturating_sub(1);
    let conteudo_apos_1a_assinatura = primeiro_byterange(bytes)
        .is_some_and(|[_, _, c, d]| bytes.len() as u64 > c.saturating_add(d).saturating_add(32));
    let acoes_perigosas: Vec<&'static str> = [
        "/JavaScript",
        "/JS",
        "/OpenAction",
        "/Launch",
        "/EmbeddedFile",
    ]
    .into_iter()
    .filter(|k| conta(bytes, k.as_bytes()) > 0)
    .collect();
    let veredito = if !tem_assinatura {
        "sem assinatura digital: a forense de revisão não se aplica".to_string()
    } else if conteudo_apos_1a_assinatura {
        "[VERIFICAR] há revisão DEPOIS da 1ª assinatura: pode ser outra assinatura legítima ou \
         edição posterior. Valide a criptografia de cada assinatura."
            .to_string()
    } else {
        "[VERIFICAR] nada acrescentado depois da 1ª assinatura, o que NÃO prova integridade. \
         Valide a assinatura."
            .to_string()
    };
    Revisao {
        tem_assinatura,
        revisoes_incrementais,
        conteudo_apos_1a_assinatura,
        alerta: conteudo_apos_1a_assinatura || !acoes_perigosas.is_empty(),
        acoes_perigosas,
        veredito,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normaliza_tira_ruido_e_guarda_o_conteudo() {
        assert_eq!(normaliza("R$ 1.000,00"), normaliza("r$1000,00"));
        assert_eq!(normaliza("Cláusula  Quarta"), normaliza("clausula quarta"));
        assert_ne!(normaliza("10.00"), normaliza("1000"));
        assert_ne!(normaliza("maior de idade"), normaliza("menor de idade"));
        // Espaço entre dígitos fica: "12 3" não vira "123".
        assert_ne!(normaliza("12 3"), normaliza("123"));
    }

    #[test]
    fn tokens_criticos_pegam_numero_romano_extenso_e_negacao() {
        assert_eq!(
            tokens_criticos("Art. 5º, inciso IV: não cabe; R$ 1.000 e dois mil"),
            ["5", "iv", "nao", "1000", "dois", "mil"]
        );
        // Romano sem contexto legal não conta ("IV Congresso" é nome).
        assert!(tokens_criticos("o IV Congresso").is_empty());
    }

    #[test]
    fn recortes_exigem_igualdade() {
        let e = vec![
            "Valor: R$ 1.000,00".to_string(),
            "maior de idade".into(),
            String::new(),
        ];
        let r = vec![
            "valor: r$ 1000,00".to_string(),
            "menor de idade".into(),
            "x".into(),
        ];
        let t = verifica_recortes(&e, &r);
        assert!(t[0].ok);
        assert!(!t[1].ok);
        assert_eq!(t[2].motivo, Some("trecho sem conteúdo: não é prova"));
        // Releitura que falta conta como vazia.
        assert!(!verifica_recortes(&e, &r[..1])[1].ok);
    }

    #[test]
    fn camada_contra_visual() {
        let camada = "O réu pagará R$ 500 em dez dias, conforme a cláusula IV.";
        let reordenado = "conforme a cláusula IV. O réu pagará R$ 500 em dez dias,";
        assert!(!cruza_camada_visual(camada, reordenado).alerta);
        let trocado = "O réu pagará R$ 900 em dez dias, conforme a cláusula IV.";
        let c = cruza_camada_visual(camada, trocado);
        assert!(c.alerta);
        assert_eq!(c.criticos_batem, Some(false));
        assert!(!cruza_camada_visual("", "qualquer").aplicavel);
    }

    #[test]
    fn forense_de_bytes() {
        let sem = b"%PDF-1.7 ... %%EOF";
        let r = forense_revisao(sem);
        assert!(!r.tem_assinatura && !r.alerta);
        let mut assinado = b"%PDF-1.7 /ByteRange [0 10 20 10] ".to_vec();
        assinado.resize(30, b' ');
        assinado.extend_from_slice(b"%%EOF");
        let r = forense_revisao(&assinado);
        assert!(r.tem_assinatura && !r.conteudo_apos_1a_assinatura);
        assert!(r.veredito.starts_with("[VERIFICAR]"));
        assinado.extend_from_slice(&[b'x'; 100]);
        assinado.extend_from_slice(b"/OpenAction %%EOF");
        let r = forense_revisao(&assinado);
        assert!(r.conteudo_apos_1a_assinatura && r.alerta);
        assert_eq!(r.revisoes_incrementais, 1);
        assert_eq!(r.acoes_perigosas, ["/OpenAction"]);
    }
}
