//! Transcrição de fala (F64.7, audiência; F65.17, gravação de tela): a lógica em volta do
//! whisper.cpp, que roda **só no processador e só nesta máquina**. Áudio de audiência pode estar
//! em segredo de justiça, e a gravação de tela mostra o que estiver aberto; por isso não existe
//! aqui caminho para serviço de transcrição na nuvem.
//!
//! - lê a saída completa do `whisper-cli` (`-ojf`): segmentos com tempo e a probabilidade de
//!   cada token;
//! - marca `«?revisar»` o segmento de baixa confiança (média do log da probabilidade abaixo de
//!   -0,9, o mesmo corte do CÓRTEX): a transcrição é rascunho, nunca autoridade;
//! - junta a repetição que o modelo inventa no silêncio (a mesma frase 3 vezes ou mais seguidas);
//! - escreve o texto com o tempo de cada fala (`[mm:ss]`).

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

/// Abaixo disto (média de ln p dos tokens) o segmento é duvidoso.
pub const LIMIAR_LOGPROB: f64 = -0.9;
/// A marca do trecho a revisar.
pub const REVISAR: &str = "«?revisar»";

#[derive(Debug, Clone, Deserialize)]
struct SaidaWhisper {
    #[serde(default)]
    transcription: Vec<SegmentoWhisper>,
}

#[derive(Debug, Clone, Deserialize)]
struct SegmentoWhisper {
    #[serde(default)]
    offsets: Option<Offsets>,
    #[serde(default)]
    text: String,
    #[serde(default)]
    tokens: Vec<TokenWhisper>,
}

#[derive(Debug, Clone, Deserialize)]
struct Offsets {
    from: u64,
    to: u64,
}

#[derive(Debug, Clone, Deserialize)]
struct TokenWhisper {
    #[serde(default)]
    text: String,
    #[serde(default)]
    p: Option<f64>,
}

/// Um trecho transcrito.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Segmento {
    /// Início e fim, em milissegundos.
    pub ini_ms: u64,
    pub fim_ms: u64,
    pub texto: String,
    /// Média de ln p dos tokens de texto; `None` sem tokens.
    pub confianca: Option<f64>,
    pub duvidoso: bool,
    /// O whisper não deu o tempo do trecho: o `[00:00]` seria inventado.
    pub sem_tempo: bool,
    /// Quantas vezes o mesmo texto veio seguido (1 = normal).
    pub repeticoes: usize,
}

/// Lê a saída `-ojf` do whisper-cli.
pub fn ler_whisper(json: &str) -> Result<Vec<Segmento>, serde_json::Error> {
    let s: SaidaWhisper = serde_json::from_str(json)?;
    Ok(s.transcription
        .into_iter()
        .filter_map(|seg| {
            let texto = seg.text.trim().to_string();
            if texto.is_empty() {
                return None;
            }
            // Tokens especiais ("[_BEG_]", "[_TT_150]") não são fala.
            let logs: Vec<f64> = seg
                .tokens
                .iter()
                .filter(|t| !t.text.trim_start().starts_with("[_"))
                .filter_map(|t| t.p)
                .map(|p| p.max(1e-9).ln())
                .collect();
            let confianca =
                (!logs.is_empty()).then(|| logs.iter().sum::<f64>() / logs.len() as f64);
            let sem_tempo = seg.offsets.is_none();
            let (ini_ms, fim_ms) = seg.offsets.map_or((0, 0), |o| (o.from, o.to));
            Some(Segmento {
                ini_ms,
                fim_ms,
                texto,
                // Sem confiança medida, o trecho é duvidoso (ausência de prova não é verde).
                duvidoso: sem_tempo
                    || confianca.is_none_or(|c| !c.is_finite() || c < LIMIAR_LOGPROB),
                sem_tempo,
                confianca,
                repeticoes: 1,
            })
        })
        .collect())
}

/// O mesmo texto, sem contar acento, caixa, espaço e pontuação.
fn igual(a: &str, b: &str) -> bool {
    let so_letras = |s: &str| -> String {
        s.nfd()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    };
    so_letras(a) == so_letras(b)
}

/// Junta 3 ou mais segmentos seguidos com o mesmo texto (a alucinação típica do silêncio):
/// fica um, com o tempo do primeiro ao último, marcado duvidoso. Duas repetições ficam como
/// estão (alguém pode mesmo repetir uma frase).
pub fn juntar_repeticoes(segs: Vec<Segmento>) -> Vec<Segmento> {
    let mut out: Vec<Segmento> = Vec::new();
    let mut i = 0;
    while i < segs.len() {
        let mut j = i + 1;
        while j < segs.len() && igual(&segs[j].texto, &segs[i].texto) {
            j += 1;
        }
        let n = j - i;
        if n >= 3 {
            let mut s = segs[i].clone();
            s.fim_ms = segs[j - 1].fim_ms;
            s.repeticoes = n;
            s.duvidoso = true;
            out.push(s);
        } else {
            out.extend(segs[i..j].iter().cloned());
        }
        i = j;
    }
    out
}

/// `[mm:ss]` (ou `[h:mm:ss]` a partir de uma hora).
pub fn tempo(ms: u64) -> String {
    let s = ms / 1000;
    let (h, m, s) = (s / 3600, (s / 60) % 60, s % 60);
    if h > 0 {
        format!("[{h}:{m:02}:{s:02}]")
    } else {
        format!("[{m:02}:{s:02}]")
    }
}

/// O texto da transcrição: uma fala por linha, com o tempo e a marca de revisão.
pub fn texto(segs: &[Segmento]) -> String {
    let mut out = String::from(
        "Transcrição automática (rascunho, não é autoridade): confira os trechos «?revisar» no \
         áudio.\n\n",
    );
    for s in segs {
        if s.sem_tempo {
            out.push_str("[sem tempo]");
        } else {
            out.push_str(&tempo(s.ini_ms));
        }
        out.push(' ');
        out.push_str(&s.texto);
        if s.repeticoes > 1 {
            out.push_str(&format!(" (repetido {}×)", s.repeticoes));
        }
        if s.duvidoso {
            out.push(' ');
            out.push_str(REVISAR);
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAIDA: &str = r#"{"transcription": [
        {"offsets": {"from": 0, "to": 4000}, "text": " Bom dia, vamos começar a audiência.",
         "tokens": [{"text": "[_BEG_]", "p": 0.1}, {"text": " Bom", "p": 0.95}, {"text": " dia", "p": 0.9}]},
        {"offsets": {"from": 4000, "to": 8000}, "text": " O senhor confirma o valor?",
         "tokens": [{"text": " O", "p": 0.2}, {"text": " senhor", "p": 0.3}]},
        {"offsets": {"from": 8000, "to": 9000}, "text": "  ", "tokens": []},
        {"offsets": {"from": 9000, "to": 9500}, "text": " Sim.", "tokens": []}
    ]}"#;

    #[test]
    fn le_e_marca_a_baixa_confianca() -> Result<(), serde_json::Error> {
        let s = ler_whisper(SAIDA)?;
        assert_eq!(s.len(), 3);
        assert!(!s[0].duvidoso, "{:?}", s[0].confianca);
        assert!(s[1].duvidoso);
        // Sem tokens, sem prova: duvidoso.
        assert!(s[2].duvidoso && s[2].confianca.is_none());
        assert_eq!((s[1].ini_ms, s[1].fim_ms), (4000, 8000));
        Ok(())
    }

    #[test]
    fn junta_so_a_partir_de_tres() {
        let seg = |t: &str, ini| Segmento {
            ini_ms: ini,
            fim_ms: ini + 1000,
            texto: t.into(),
            confianca: Some(-0.1),
            duvidoso: false,
            sem_tempo: false,
            repeticoes: 1,
        };
        let v = juntar_repeticoes(vec![
            seg("Obrigado.", 0),
            seg("obrigado", 1000),
            seg("Obrigado.", 2000),
            seg("Sim.", 3000),
            seg("Sim.", 4000),
        ]);
        assert_eq!(v.len(), 3);
        assert_eq!(
            (v[0].repeticoes, v[0].fim_ms, v[0].duvidoso),
            (3, 3000, true)
        );
        assert_eq!(v[1].texto, "Sim.");
        assert!(!v[1].duvidoso);
    }

    #[test]
    fn texto_com_tempo_e_marca() -> Result<(), serde_json::Error> {
        let t = texto(&ler_whisper(SAIDA)?);
        assert!(t.contains("[00:00] Bom dia, vamos começar a audiência.\n"));
        assert!(t.contains("[00:04] O senhor confirma o valor? «?revisar»\n"));
        assert_eq!(tempo(3_725_000), "[1:02:05]");
        // Sem o tempo do whisper, nada de "[00:00]" inventado.
        let s = ler_whisper(
            r#"{"transcription": [{"text": " Sem tempo.", "tokens": [{"text": " Sem", "p": 0.99}]}]}"#,
        )?;
        assert!(s[0].duvidoso);
        assert!(texto(&s).contains("[sem tempo] Sem tempo. «?revisar»"));
        Ok(())
    }
}
