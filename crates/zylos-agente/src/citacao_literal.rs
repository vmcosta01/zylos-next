//! F45.6: citação literal conferida contra a fonte guardada. Uma citação na resposta final é
//! um trecho entre aspas (3 palavras ou mais) seguido, em até 20 caracteres, de um recibo
//! `r-xxxxxxxx`; ela precisa estar palavra por palavra, na mesma ordem, no resultado da
//! ferramenta daquele recibo. Cortes (`...` ou `…`) valem, mas não podem pular uma negação.

/// Palavras que um corte não pode pular.
const NEGACOES: [&str; 6] = ["nao", "nunca", "jamais", "nem", "sem", "ninguem"];

/// Quanto texto pode haver entre o fim da citação e o recibo.
const ATE_O_RECIBO: usize = 20;

/// Por que a citação não confere com a fonte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Falha {
    NaoEncontrada,
    CorteTiraNegacao(String),
}

fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        outro => outro,
    }
}

/// Minúsculas, sem acento, separadas em tudo que não é letra nem dígito.
pub fn palavras(t: &str) -> Vec<String> {
    let normalizado: String = t.to_lowercase().chars().map(sem_acento).collect();
    normalizado
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

/// Onde `pedaco` aparece inteiro e contíguo em `fonte`, a partir de `desde`.
fn achar(fonte: &[String], pedaco: &[String], desde: usize) -> Option<usize> {
    if pedaco.is_empty() || desde > fonte.len() {
        return None;
    }
    fonte[desde..]
        .windows(pedaco.len())
        .position(|janela| janela == pedaco)
        .map(|i| desde + i)
}

/// A citação está na fonte, com os pedaços entre cortes em ordem e sem cortar uma negação.
///
/// A saída de ferramenta que é JSON chega com os escapes à vista (`O prazo\nvence`): a fonte é
/// lida também sem um e sem dois níveis de escape (JSON em JSON). Basta a citação estar numa das
/// leituras, mas a negação cortada em qualquer uma acusa (`\nnão` esconde o "não" na crua).
pub fn conferir(fonte: &str, citacao: &str) -> Result<(), Falha> {
    let mut fonte = std::borrow::Cow::Borrowed(fonte);
    let mut achou = false;
    for _ in 0..3 {
        match conferir_em(&fonte, citacao) {
            Err(Falha::NaoEncontrada) => {}
            Err(e) => return Err(e),
            Ok(()) => achou = true,
        }
        if !fonte.contains('\\') {
            break;
        }
        fonte = sem_escapes(&fonte).into();
    }
    achou.then_some(()).ok_or(Falha::NaoEncontrada)
}

/// `texto` com os escapes de JSON trocados pelo que representam; escape desconhecido fica.
fn sem_escapes(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut resto = texto;
    while let Some(i) = resto.find('\\') {
        saida.push_str(&resto[..i]);
        resto = &resto[i..];
        let (c, lidos) = match resto.as_bytes().get(1) {
            Some(b'n') => ('\n', 2),
            Some(b'r') => ('\r', 2),
            Some(b't') => ('\t', 2),
            Some(b'"') => ('"', 2),
            Some(b'/') => ('/', 2),
            Some(b'\\') => ('\\', 2),
            Some(b'u') => escape_unicode(resto).unwrap_or(('\\', 1)),
            _ => ('\\', 1),
        };
        saida.push(c);
        resto = &resto[lidos..];
    }
    saida + resto
}

/// O caractere do `\uXXXX` (ou do par substituto) no começo de `texto` e quantos bytes ele ocupa.
fn escape_unicode(texto: &str) -> Option<(char, usize)> {
    let unidade = |de: usize| {
        let hex = texto.get(de..)?.strip_prefix("\\u")?.get(..4)?;
        u16::from_str_radix(hex, 16).ok()
    };
    let primeira = unidade(0)?;
    if let Some(c) = char::from_u32(primeira.into()) {
        return Some((c, 6));
    }
    let c = char::decode_utf16([primeira, unidade(6)?]).next()?.ok()?;
    Some((c, 12))
}

fn conferir_em(fonte: &str, citacao: &str) -> Result<(), Falha> {
    let fonte = palavras(fonte);
    let pedacos: Vec<Vec<String>> = citacao
        .replace('…', "...")
        .split("...")
        .map(palavras)
        .filter(|p| !p.is_empty())
        .collect();
    if pedacos.is_empty() {
        return Err(Falha::NaoEncontrada);
    }
    let mut fim_anterior: Option<usize> = None;
    for pedaco in &pedacos {
        let inicio =
            achar(&fonte, pedaco, fim_anterior.unwrap_or(0)).ok_or(Falha::NaoEncontrada)?;
        if let Some(fim) = fim_anterior {
            let cortado = &fonte[fim..inicio];
            if let Some(negacao) = cortado.iter().find(|p| NEGACOES.contains(&p.as_str())) {
                return Err(Falha::CorteTiraNegacao(negacao.clone()));
            }
        }
        fim_anterior = Some(inicio + pedaco.len());
    }
    Ok(())
}

/// O primeiro recibo `r-` + 8 hex no começo de `texto` (até [`ATE_O_RECIBO`] caracteres).
fn recibo_logo_depois(texto: &str) -> Option<String> {
    let perto: String = texto
        .chars()
        .take(ATE_O_RECIBO + 11)
        .collect::<String>()
        .to_lowercase();
    for (inicio, _) in perto.match_indices("r-") {
        let antes = &perto[..inicio];
        if antes.chars().count() > ATE_O_RECIBO {
            return None;
        }
        let colado_antes = antes.chars().last().is_some_and(char::is_alphanumeric);
        let Some(recibo) = perto.get(inicio..inicio + 10) else {
            continue;
        };
        let colado_depois = perto[inicio + 10..]
            .chars()
            .next()
            .is_some_and(char::is_alphanumeric);
        let hex_ok = recibo[2..].chars().all(|c| c.is_ascii_hexdigit());
        if hex_ok && !colado_antes && !colado_depois {
            return Some(recibo.to_string());
        }
    }
    None
}

/// Pares (texto citado, recibo curto em minúsculas) da resposta.
pub fn citacoes_com_recibo(resposta: &str) -> Vec<(String, String)> {
    let mut pares = Vec::new();
    let mut resto = resposta;
    while let Some(abre) = resto.find(['"', '“']) {
        let Some(aspa) = resto[abre..].chars().next() else {
            break;
        };
        let fecha = if aspa == '“' { '”' } else { '"' };
        let depois_da_aspa = &resto[abre + aspa.len_utf8()..];
        let Some(fim) = depois_da_aspa.find(fecha) else {
            break;
        };
        let citado = &depois_da_aspa[..fim];
        resto = &depois_da_aspa[fim + fecha.len_utf8()..];
        if palavras(citado).len() < 3 {
            continue;
        }
        if let Some(recibo) = recibo_logo_depois(resto) {
            pares.push((citado.to_string(), recibo));
        }
    }
    pares
}

#[cfg(test)]
mod testes {
    use super::*;

    const FONTE: &str =
        "O contrato não vence em março; o prazo vence em abril, segundo a cláusula.";

    #[test]
    fn citacao_vale_com_os_escapes_de_json_na_fonte() {
        let fonte = r#"{"saida":"O prazo\nvence em abril, \u00e0s 10h. \ud83d\ude00 Fim"}"#;
        assert!(conferir(fonte, "O prazo vence em abril, às 10h.").is_ok());
        // JSON dentro de JSON: dois níveis.
        let dentro = serde_json::to_string(fonte).unwrap();
        assert!(conferir(&dentro, "O prazo vence em abril").is_ok());
        assert_eq!(
            conferir(fonte, "O prazo vence em maio"),
            Err(Falha::NaoEncontrada)
        );
        // A negação cortada continua acusada depois de decodificar.
        assert!(matches!(
            conferir(r"O prazo\nnão vence em abril", "O prazo ... vence em abril"),
            Err(Falha::CorteTiraNegacao(_))
        ));
        assert_eq!(
            sem_escapes(r"\ud83d\ude00 \ud83d \q \u00"),
            "😀 \\ud83d \\q \\u00"
        );
    }

    #[test]
    fn citacao_certa_e_com_acento_diferente_passam() {
        assert_eq!(conferir(FONTE, "o prazo vence em abril"), Ok(()));
        assert_eq!(conferir(FONTE, "SEGUNDO A CLAUSULA"), Ok(()));
    }

    #[test]
    fn inventada_e_fora_de_ordem_falham() {
        assert_eq!(
            conferir(FONTE, "o prazo vence em maio"),
            Err(Falha::NaoEncontrada)
        );
        assert_eq!(
            conferir(FONTE, "o prazo vence ... o contrato"),
            Err(Falha::NaoEncontrada)
        );
    }

    #[test]
    fn corte_nao_pode_pular_negacao() {
        assert_eq!(
            conferir(FONTE, "o contrato … vence em março"),
            Err(Falha::CorteTiraNegacao("nao".into()))
        );
        assert_eq!(conferir(FONTE, "o prazo ... em abril"), Ok(()));
    }

    #[test]
    fn acha_citacoes_seguidas_de_recibo() {
        let resposta = "Diz \"o prazo vence em abril\" [r-1A2B3C4D]; e “segundo a cláusula” (r-deadbeef). \
                        Curta \"só duas\" [r-11111111]; longe \"tem três palavras\" e muito texto depois r-22222222; \"colado no fim dela\" bar-33333333; \"outro recibo depois do falso\" ver r-azul [r-44444444]; \"recibo comprido demais aqui\" r-5555555566.";
        assert_eq!(
            citacoes_com_recibo(resposta),
            vec![
                (
                    "o prazo vence em abril".to_string(),
                    "r-1a2b3c4d".to_string()
                ),
                ("segundo a cláusula".to_string(), "r-deadbeef".to_string()),
                (
                    "outro recibo depois do falso".to_string(),
                    "r-44444444".to_string()
                ),
            ]
        );
    }
}
