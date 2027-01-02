//! F109.1: percebe que o modelo travou repetindo o mesmo trecho dentro de uma resposta.
//!
//! O laço do agente já via a mesma *chamada* repetida, mas não o texto: um modelo preso
//! escrevia até o limite de saída (32 mil tokens, em alguns) antes de alguém notar. Aqui o
//! [`Vigia`] acompanha o stream e avisa quando o fim do texto são [`VEZES`] cópias seguidas do
//! mesmo trecho. Só olha texto e raciocínio: argumento de ferramenta pode ser um arquivo
//! repetitivo de propósito, então a primeira chamada desliga a conferência.

use serde_json::Value;

/// Cópias seguidas do trecho para contar como travada.
const VEZES: usize = 4;
/// Quantos caracteres as cópias somam, no mínimo.
const MINIMO: usize = 600;
/// O mínimo quando o trecho é curto ou não tem letra nem algarismo (tracejado, tabela vazia).
const MINIMO_CURTO: usize = 3000;
/// O maior trecho procurado.
const TRECHO_MAX: usize = 1500;
/// De quantos em quantos caracteres novos o fim é conferido.
const A_CADA: usize = 200;
/// Quanto do fim do texto entra na conta.
const JANELA: usize = VEZES * TRECHO_MAX;
/// O `finish_reason` que o zylos põe no lugar do fim que não chegou.
pub(crate) const MOTIVO: &str = "zylos_repetindo";
/// `0` desliga a parada.
const VAR: &str = "ZYLOS_PENSAR_PARAR_REPETICAO";

pub(crate) fn ligada() -> bool {
    std::env::var(VAR).map_or(true, |v| v.trim() != "0")
}

/// O menor trecho que se repete até o fim da `cauda`, se ela está travada.
fn repete(cauda: &[char]) -> Option<usize> {
    let cauda = &cauda[cauda.len().saturating_sub(JANELA)..];
    let n = cauda.len();
    if n < MINIMO {
        return None;
    }
    // Invertida, a repetição do fim vira repetição do começo, e a função Z diz em O(n) até
    // onde o texto é igual a ele mesmo deslocado de `p`.
    let rev: Vec<char> = cauda.iter().rev().copied().collect();
    let mut z = vec![0usize; n];
    let (mut l, mut r) = (0, 0);
    for i in 1..n {
        if i < r {
            z[i] = (r - i).min(z[i - l]);
        }
        while i + z[i] < n && rev[z[i]] == rev[i + z[i]] {
            z[i] += 1;
        }
        if i + z[i] > r {
            (l, r) = (i, i + z[i]);
        }
    }
    // O menor serve: os múltiplos dele repetem também, e escapariam do mínimo dos curtos.
    let p = (1..=TRECHO_MAX.min(n - 1)).find(|&p| p + z[p] >= MINIMO.max(VEZES * p))?;
    let curto = p < 8 || !rev[..p].iter().any(|c| c.is_alphanumeric());
    (!curto || p + z[p] >= MINIMO_CURTO).then_some(p)
}

/// O fim de um texto pronto está travado?
pub(crate) fn texto_travado(texto: &str) -> bool {
    repete(&texto.chars().collect::<Vec<_>>()).is_some()
}

#[derive(Default)]
struct Cauda {
    letras: Vec<char>,
    novas: usize,
}

impl Cauda {
    fn juntar(&mut self, texto: &str) -> bool {
        let antes = self.letras.len();
        self.letras.extend(texto.chars());
        self.novas += self.letras.len() - antes;
        if self.letras.len() > 2 * JANELA {
            self.letras.drain(..self.letras.len() - JANELA);
        }
        if self.novas < A_CADA {
            return false;
        }
        self.novas = 0;
        repete(&self.letras).is_some()
    }
}

/// Acompanha os bytes de um stream do `/chat/completions`.
#[derive(Default)]
pub(crate) struct Vigia {
    resto: Vec<u8>,
    texto: Cauda,
    raciocinio: Cauda,
    chamou: bool,
}

impl Vigia {
    /// Recebe o próximo pedaço, cortado em qualquer lugar. `true`: a resposta travou.
    pub(crate) fn pedaco(&mut self, bytes: &[u8]) -> bool {
        if self.chamou {
            return false;
        }
        self.resto.extend_from_slice(bytes);
        let Some(fim) = self.resto.iter().rposition(|b| *b == b'\n') else {
            return false;
        };
        let linhas: Vec<u8> = self.resto.drain(..=fim).collect();
        let mut travou = false;
        for linha in linhas.split(|b| *b == b'\n') {
            let Some(dado) = linha.strip_prefix(b"data:") else {
                continue;
            };
            // `[DONE]` e linha que não é JSON ficam para quem junta a resposta.
            let Ok(v) = serde_json::from_slice::<Value>(dado) else {
                continue;
            };
            for c in v["choices"].as_array().into_iter().flatten() {
                if c["index"].as_u64().unwrap_or(0) != 0 {
                    continue;
                }
                let d = &c["delta"];
                if d["tool_calls"].as_array().is_some_and(|t| !t.is_empty()) {
                    self.chamou = true;
                    return false;
                }
                if let Some(t) = d["content"].as_str() {
                    travou |= self.texto.juntar(t);
                }
                if let Some(t) = d["reasoning_content"]
                    .as_str()
                    .or_else(|| d["reasoning"].as_str())
                {
                    travou |= self.raciocinio.juntar(t);
                }
                // O modelo acabou sozinho: não há o que interromper.
                if c["finish_reason"].is_string() {
                    return false;
                }
            }
        }
        travou
    }
}

/// Fecha o stream interrompido: tira a linha pela metade e põe o fim que não chegou.
pub(crate) fn fechar(stream: &mut String) {
    stream.truncate(stream.rfind('\n').map_or(0, |i| i + 1));
    stream.push_str(&format!(
        "\ndata: {{\"choices\":[{{\"index\":0,\"delta\":{{}},\"finish_reason\":\"{MOTIVO}\"}}]}}\n\ndata: [DONE]\n\n"
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const FRASE: &str = "Vou conferir a função mais uma vez, com atenção. ";

    fn variado(linhas: usize) -> String {
        (0..linhas)
            .map(|i| format!("item {i} vale {}\n", i * 37))
            .collect()
    }

    fn evento(delta: Value) -> String {
        format!(
            "data: {}\n\n",
            json!({"choices": [{"index": 0, "delta": delta}]})
        )
    }

    #[test]
    fn frase_repetida_trava_e_texto_normal_nao() {
        assert!(texto_travado(&format!(
            "{}{}",
            variado(50),
            FRASE.repeat(20)
        )));
        assert!(!texto_travado(&variado(2000)));
        // Repetiu no meio e voltou ao normal.
        assert!(!texto_travado(&format!(
            "{}{}",
            FRASE.repeat(20),
            variado(50)
        )));
        // A última cópia pela metade continua sendo repetição.
        assert!(texto_travado(&format!("{}Vou conf", FRASE.repeat(20))));
    }

    #[test]
    fn tres_copias_nao_bastam() {
        let trecho: String = variado(25).chars().take(300).collect();
        assert!(!texto_travado(&trecho.repeat(3)));
        assert!(texto_travado(&trecho.repeat(4)));
    }

    #[test]
    fn traco_tabela_vazia_e_zeros_tem_folga() {
        for t in ["-", "|   ", "0,", "| --- | --- |\n"] {
            let n = t.chars().count();
            assert!(!texto_travado(&t.repeat(1500 / n)), "{t:?}");
            assert!(texto_travado(&t.repeat(3200 / n)), "{t:?}");
        }
    }

    #[test]
    fn vigia_le_pedacos_cortados_em_qualquer_lugar() {
        for campo in ["content", "reasoning_content", "reasoning"] {
            let corpo = evento(json!({"role": "assistant", "reasoning_content": null}))
                + &evento(json!({campo: FRASE})).repeat(40);
            let mut v = Vigia::default();
            let parou = corpo.as_bytes().chunks(7).position(|p| v.pedaco(p));
            let lido = parou.expect(campo) * 7;
            assert!(lido < corpo.len() / 2, "{campo}: {lido} de {}", corpo.len());
        }
    }

    #[test]
    fn pedaco_enorme_de_uma_vez_nao_derruba() {
        let mut v = Vigia::default();
        assert!(!v.pedaco(evento(json!({"content": variado(5000)})).as_bytes()));
        assert!(v.pedaco(evento(json!({"content": FRASE.repeat(1000)})).as_bytes()));
    }

    #[test]
    fn chamada_de_ferramenta_desliga() {
        let mut v = Vigia::default();
        let chamada = json!({"tool_calls": [{"index": 0, "function": {"arguments": "{"}}]});
        assert!(!v.pedaco(evento(chamada).as_bytes()));
        assert!(!v.pedaco(evento(json!({"content": FRASE.repeat(40)})).as_bytes()));
    }

    #[test]
    fn resposta_que_ja_acabou_nao_e_interrompida() {
        let fim = "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n";
        let corpo = evento(json!({"content": FRASE.repeat(40)})) + fim;
        assert!(!Vigia::default().pedaco(corpo.as_bytes()));
    }

    #[test]
    fn stream_fechado_vira_resposta_inteira() {
        let mut s = evento(json!({"content": "oi"})) + "data: {\"choices\":[{\"ind";
        fechar(&mut s);
        let v = crate::sse::juntar_sse_openai(&s).unwrap();
        assert_eq!(v["choices"][0]["message"]["content"], "oi");
        assert_eq!(v["choices"][0]["finish_reason"], MOTIVO);
    }
}
