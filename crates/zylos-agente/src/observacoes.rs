//! Observações antigas em cabeça + cauda (F40.4).
//!
//! Resultados de ferramenta com `turnos` ou mais respostas do modelo depois deles ficam só com
//! o começo e o fim, com uma marca no meio dizendo quanto saiu. A cauda importa porque saída
//! de teste e de compilação traz o erro no fim. O corte é por caractere, nunca no meio de um
//! caractere UTF-8. Diferente da poda do F35.8, que só age quando o contexto passa de 50% e
//! guarda só o começo, esta regra vale pela idade da observação.

use zylos_pensar::conversa::{Mensagem, Parte};

/// Marca no meio do texto compactado.
pub const MARCA: &str = "caracteres do meio tirados (observação antiga)";
/// Caracteres do começo que ficam.
pub const CABECA: usize = 400;
/// Caracteres do fim que ficam.
pub const CAUDA: usize = 400;
/// Só compacta texto maior que isso (em caracteres).
pub const ACIMA_DE: usize = 1_200;

/// Começo + `[... n MARCA ...]` + fim. Texto com até `cabeca + cauda + 100` caracteres volta
/// igual (a marca não compensaria).
pub fn cabeca_cauda(texto: &str, cabeca: usize, cauda: usize) -> String {
    let chars: Vec<char> = texto.chars().collect();
    let n = chars.len();
    if n <= cabeca.saturating_add(cauda).saturating_add(100) {
        return texto.to_string();
    }
    let inicio: String = chars[..cabeca].iter().collect();
    let fim: String = chars[n - cauda..].iter().collect();
    format!("{inicio}\n[... {} {MARCA} ...]\n{fim}", n - cabeca - cauda)
}

fn candidato(texto: &str, pular: &[&str]) -> bool {
    texto.chars().count() > ACIMA_DE
        && !texto.contains(MARCA)
        && !pular.iter().any(|p| texto.starts_with(p))
}

/// Troca por cabeça + cauda o texto dos resultados de ferramenta com `turnos` ou mais
/// mensagens do assistente depois deles e com uma única parte de texto maior que
/// [`ACIMA_DE`]. Pula o que já tem [`MARCA`] ou começa com um prefixo de `pular` (marcas de
/// outras compactações). Devolve quantos trocou; `turnos == 0` não faz nada.
pub fn compactar_antigas(mensagens: &mut [Mensagem], turnos: usize, pular: &[&str]) -> usize {
    if turnos == 0 {
        return 0;
    }
    let mut depois = 0usize;
    let mut trocas = 0;
    // De trás para a frente: `depois` = respostas do assistente após a mensagem atual.
    for m in mensagens.iter_mut().rev() {
        match m {
            Mensagem::Assistente { .. } => depois += 1,
            Mensagem::ResultadoFerramenta { partes, .. } if depois >= turnos => {
                if let [Parte::Texto { texto }] = partes.as_mut_slice() {
                    if candidato(texto, pular) {
                        *texto = cabeca_cauda(texto, CABECA, CAUDA);
                        trocas += 1;
                    }
                }
            }
            _ => {}
        }
    }
    trocas
}

#[cfg(test)]
mod testes {
    use super::*;

    fn longo(meio: usize) -> String {
        format!(
            "{}{}{}",
            "a".repeat(CABECA),
            "c".repeat(meio),
            "b".repeat(CAUDA)
        )
    }

    fn resultado(partes: Vec<Parte>) -> Mensagem {
        Mensagem::ResultadoFerramenta {
            id_chamada: "c1".into(),
            partes,
            erro: true,
        }
    }

    fn assistente() -> Mensagem {
        Mensagem::Assistente {
            partes: vec![Parte::texto("ok")],
            chamadas: vec![],
        }
    }

    fn texto(m: &Mensagem) -> &str {
        match m {
            Mensagem::ResultadoFerramenta { partes, .. } => match partes.as_slice() {
                [Parte::Texto { texto }, ..] => texto,
                _ => "",
            },
            _ => "",
        }
    }

    #[test]
    fn curto_fica_igual() {
        let t = "x".repeat(CABECA + CAUDA + 100);
        assert_eq!(cabeca_cauda(&t, CABECA, CAUDA), t);
    }

    #[test]
    fn longo_mantem_comeco_e_fim_e_conta_o_meio() {
        let r = cabeca_cauda(&longo(500), CABECA, CAUDA);
        assert!(r.starts_with(&"a".repeat(CABECA)));
        assert!(r.ends_with(&"b".repeat(CAUDA)));
        assert!(r.contains(&format!("\n[... 500 {MARCA} ...]\n")));
        assert!(!r.contains("cc"));
    }

    #[test]
    fn acento_e_emoji_nao_quebram() {
        let t = format!(
            "{}{}{}",
            "é".repeat(CABECA),
            "ç".repeat(500),
            "🦀".repeat(CAUDA)
        );
        let r = cabeca_cauda(&t, CABECA, CAUDA);
        assert!(r.starts_with(&"é".repeat(CABECA)));
        assert!(r.ends_with(&"🦀".repeat(CAUDA)));
        assert!(r.contains("500"));
    }

    #[test]
    fn so_troca_com_turnos_suficientes_depois() {
        let mut m = vec![
            resultado(vec![Parte::texto(longo(500))]),
            assistente(),
            resultado(vec![Parte::texto(longo(500))]),
            assistente(),
            resultado(vec![Parte::texto(longo(500))]),
        ];
        assert_eq!(compactar_antigas(&mut m, 2, &[]), 1);
        assert!(texto(&m[0]).contains(MARCA));
        assert!(!texto(&m[2]).contains(MARCA));
        assert!(!texto(&m[4]).contains(MARCA));
        // De novo não troca o que já tem a marca.
        assert_eq!(compactar_antigas(&mut m, 1, &[]), 1);
        assert!(texto(&m[2]).contains(MARCA));
        assert_eq!(compactar_antigas(&mut m, 1, &[]), 0);
    }

    #[test]
    fn duas_partes_imagem_e_prefixo_ficam() {
        let img = Parte::Imagem {
            mime: "image/png".into(),
            base64: "AAAA".into(),
        };
        let mut m = vec![
            resultado(vec![Parte::texto(longo(500)), Parte::texto("extra")]),
            resultado(vec![img]),
            resultado(vec![Parte::texto(format!("[resumo] {}", longo(500)))]),
            resultado(vec![Parte::texto("curto")]),
            assistente(),
            assistente(),
        ];
        assert_eq!(compactar_antigas(&mut m, 1, &["[resumo]"]), 0);
    }

    #[test]
    fn turnos_zero_nao_faz_nada() {
        let mut m = vec![resultado(vec![Parte::texto(longo(500))]), assistente()];
        assert_eq!(compactar_antigas(&mut m, 0, &[]), 0);
        assert!(!texto(&m[0]).contains(MARCA));
    }
}
