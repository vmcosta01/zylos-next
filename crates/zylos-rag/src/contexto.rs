//! O texto que o modelo recebe de uma busca nos documentos. Fica aqui, e não na ferramenta,
//! para a avaliação medir exatamente o que é enviado (F39.26).

use crate::enxugar::{enxugar, Juiz, Pesos};
use crate::Achado;

/// Tamanho máximo do texto enviado, em bytes.
pub const MAX_ENVIADO: usize = 8000;

/// Quanto do tamanho fica quando se pede o texto enxugado sem dizer quanto (F39.27).
pub const FRACAO_PADRAO: f64 = 0.45;

/// Texto montado para o modelo: blocos numerados, com aviso do que ficou de fora.
pub struct Enviado {
    pub texto: String,
    /// Achados que não couberam.
    pub fora: usize,
    /// Fração que ficou depois de enxugar; `None` = não enxugou.
    pub fator: Option<f64>,
}

/// Monta os blocos `[n] onde`, seguidos do texto, na ordem, até o primeiro que não cabe. O
/// primeiro sempre entra, cortado se for preciso. Texto vazio pula o achado, sem mudar o
/// número dos outros: a citação aponta para o número.
pub fn montar(achados: &[Achado], textos: &[String], max_bytes: usize) -> Enviado {
    let mut texto = String::new();
    let mut fora = 0;
    for (i, (x, t)) in achados.iter().zip(textos).enumerate() {
        if t.trim().is_empty() {
            continue;
        }
        let bloco = format!("[{}] {}\n{}\n\n", i + 1, onde(x), t.trim_end());
        if texto.is_empty() {
            texto = cortar(bloco, max_bytes);
        } else if fora > 0 || texto.len() + bloco.len() > max_bytes {
            fora += 1;
        } else {
            texto.push_str(&bloco);
        }
    }
    if fora > 0 {
        texto.push_str(&format!(
            "(mais {fora} trechos não couberam; peça com limite menor ou consulta mais precisa)"
        ));
    }
    Enviado {
        texto: texto.trim_end().to_string(),
        fora,
        fator: None,
    }
}

/// Corta em até `max` bytes, sem partir um caractere, e marca o corte com `…`.
fn cortar(mut t: String, max: usize) -> String {
    if t.len() > max {
        let mut fim = max.saturating_sub('…'.len_utf8());
        while !t.is_char_boundary(fim) {
            fim -= 1;
        }
        t.truncate(fim);
        t.push('…');
    }
    t
}

/// O texto para o modelo; com `fracao`, só as frases que respondem à consulta. Se enxugar
/// falhar, segue com o texto inteiro.
pub async fn para_o_modelo(
    consulta: &str,
    achados: &[Achado],
    max_bytes: usize,
    fracao: Option<f64>,
    juiz: Juiz<'_>,
) -> Enviado {
    let textos: Vec<String> = achados.iter().map(|x| x.texto.clone()).collect();
    if let Some(f) = fracao {
        match enxugar(consulta, &textos, f, juiz, Pesos::default()).await {
            Ok(e) => {
                return Enviado {
                    fator: Some(e.fator()),
                    ..montar(achados, &e.textos, max_bytes)
                }
            }
            Err(erro) => tracing::warn!(%erro, "não enxuguei; vai o texto inteiro"),
        }
    }
    montar(achados, &textos, max_bytes)
}

/// `manual.pdf › Garantia · p. 3`.
pub fn onde(x: &Achado) -> String {
    let mut s = x.documento.clone();
    if !x.secao.is_empty() {
        s.push_str(&format!(" › {}", x.secao));
    }
    if let Some(p) = x.pagina {
        s.push_str(&format!(" · p. {p}"));
    }
    if let Some(m) = x.modalidade.rotulo() {
        s.push_str(&format!(" · {m}"));
    }
    s
}

/// `ZYLOS_RAG_ENXUGAR`: `1` ou `sim` usa [`FRACAO_PADRAO`]; um número entre 0,1 e 0,9 diz quanto
/// do tamanho fica. Sem ela, o texto vai inteiro.
pub fn fracao_do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Option<f64> {
    let valor = ambiente("ZYLOS_RAG_ENXUGAR")?;
    match valor.trim() {
        "1" | "sim" => Some(FRACAO_PADRAO),
        v => v.parse().ok().filter(|f| (0.1..=0.9).contains(f)),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn achado(texto: &str) -> Achado {
        Achado {
            documento: "manual.pdf".to_string(),
            origem: String::new(),
            secao: String::new(),
            posicao: 0,
            pagina: None,
            modalidade: Default::default(),
            texto: texto.to_string(),
            nota: 1.0,
            por_palavras: None,
            por_significado: None,
            similaridade: None,
            nota_reordenador: None,
        }
    }

    #[test]
    fn avisa_o_que_nao_coube() {
        let achados = vec![achado("primeiro"), achado("segundo"), achado("terceiro")];
        let textos: Vec<String> = achados.iter().map(|x| x.texto.clone()).collect();
        let enviado = montar(&achados, &textos, 30);
        assert_eq!(enviado.fora, 2);
        assert!(enviado.texto.contains(
            "(mais 2 trechos não couberam; peça com limite menor ou consulta mais precisa)"
        ));
    }

    #[test]
    fn texto_vazio_some_e_a_numeracao_continua() {
        let achados = vec![achado(""), achado("segundo")];
        let textos: Vec<String> = achados.iter().map(|x| x.texto.clone()).collect();
        let enviado = montar(&achados, &textos, 1000);
        assert_eq!(enviado.fora, 0);
        assert!(enviado.texto.contains("[2] manual.pdf\nsegundo"));
        assert!(!enviado.texto.contains("[1]"));
    }
}
