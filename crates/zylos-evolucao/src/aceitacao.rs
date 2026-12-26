//! Portão determinístico antes de uma mudança automática ser gravada: confiança,
//! repetição e parecença com o que já está vigente.

use sha2::{Digest, Sha256};

use crate::agregacao::significativas;

/// Confiança mínima para aplicar sem revisão.
pub const PISO_CONFIANCA: f64 = 0.85;
/// Semelhança mínima (Jaccard) para considerar conflito.
pub const PISO_SEMELHANCA: f64 = 0.5;

/// Uma linha nova candidata a entrar no conhecimento.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidato<'a> {
    pub texto: &'a str,
    pub confianca: Option<f64>,
}

/// Uma linha já gravada, com o identificador do arquivo de origem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vigente {
    pub id: String,
    pub texto: String,
}

/// Resultado do portão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Veredito {
    Aceitar,
    Repetida {
        id: String,
    },
    Revisar {
        motivo: String,
        conflito: Option<String>,
    },
}

/// Normaliza para comparação: minúsculas, espaços juntos, pontuação das pontas fora.
fn normalizar(texto: &str) -> String {
    texto
        .to_lowercase()
        .trim_matches(|c: char| c.is_whitespace() || c.is_ascii_punctuation())
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Impressão SHA-256 do texto normalizado.
pub fn impressao(texto: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(normalizar(texto).as_bytes());
    hex::encode(hasher.finalize())
}

/// Semelhança Jaccard das palavras significativas. Sem palavra significativa, 0.
pub fn semelhanca(a: &str, b: &str) -> f64 {
    let sa = significativas(a);
    let sb = significativas(b);
    if sa.is_empty() || sb.is_empty() {
        return 0.0;
    }
    let comuns = sa.intersection(&sb).count();
    comuns as f64 / sa.union(&sb).count() as f64
}

/// Avalia um candidato contra os vigentes, na ordem: confiança, repetição, parecença.
pub fn avaliar(c: &Candidato, vigentes: &[Vigente]) -> Veredito {
    if let Some(conf) = c.confianca {
        if !conf.is_finite() || conf < PISO_CONFIANCA {
            return Veredito::Revisar {
                motivo: format!("confiança {conf} abaixo do piso {PISO_CONFIANCA}"),
                conflito: None,
            };
        }
    }
    let imp = impressao(c.texto);
    for v in vigentes {
        if impressao(&v.texto) == imp {
            return Veredito::Repetida { id: v.id.clone() };
        }
    }
    let mut melhor: Option<(f64, &Vigente)> = None;
    for v in vigentes {
        let s = semelhanca(c.texto, &v.texto);
        if s >= PISO_SEMELHANCA && melhor.map(|(m, _)| s > m).unwrap_or(true) {
            melhor = Some((s, v));
        }
    }
    if let Some((_, v)) = melhor {
        return Veredito::Revisar {
            motivo: format!("parecida com a linha vigente de {}", v.id),
            conflito: Some(v.id.clone()),
        };
    }
    Veredito::Aceitar
}

#[cfg(test)]
mod testes {
    use super::*;
    use proptest::prelude::*;

    fn vigente(id: &str, texto: &str) -> Vigente {
        Vigente {
            id: id.to_string(),
            texto: texto.to_string(),
        }
    }

    #[test]
    fn confianca_baixa_revisa() {
        let c = Candidato {
            texto: "sempre use o cache local",
            confianca: Some(0.5),
        };
        assert!(matches!(avaliar(&c, &[]), Veredito::Revisar { .. }));
    }

    #[test]
    fn confianca_nao_finita_revisa() {
        let c = Candidato {
            texto: "sempre use o cache local",
            confianca: Some(f64::NAN),
        };
        assert!(matches!(avaliar(&c, &[]), Veredito::Revisar { .. }));
    }

    #[test]
    fn confianca_ausente_nao_reprova() {
        let c = Candidato {
            texto: "sempre use o cache local",
            confianca: None,
        };
        assert_eq!(avaliar(&c, &[]), Veredito::Aceitar);
    }

    #[test]
    fn repetida_com_normalizacao() {
        let v = vigente("memoria/a.md", "Sempre use o cache local.");
        let c = Candidato {
            texto: "  sempre   use o cache local  ",
            confianca: None,
        };
        assert_eq!(
            avaliar(&c, &[v]),
            Veredito::Repetida {
                id: "memoria/a.md".to_string()
            }
        );
    }

    #[test]
    fn negacao_vai_para_revisao() {
        let v = vigente("memoria/a.md", "sempre use o cache local");
        let c = Candidato {
            texto: "nunca use o cache local",
            confianca: None,
        };
        match avaliar(&c, &[v]) {
            Veredito::Revisar { conflito, .. } => {
                assert_eq!(conflito, Some("memoria/a.md".to_string()));
            }
            outro => panic!("esperava Revisar, veio {outro:?}"),
        }
    }

    #[test]
    fn sem_palavra_significativa_tem_semelhanca_zero() {
        assert_eq!(semelhanca("a b c", "d e f"), 0.0);
    }

    proptest! {
        #[test]
        fn confianca_baixa_nunca_aceita(conf in 0.0f64..PISO_CONFIANCA, texto in "[a-z ]{1,40}") {
            let c = Candidato { texto: &texto, confianca: Some(conf) };
            prop_assert_ne!(avaliar(&c, &[]), Veredito::Aceitar);
        }

        #[test]
        fn semelhanca_simetrica_e_limitada(a in "[a-z ]{1,40}", b in "[a-z ]{1,40}") {
            let ab = semelhanca(&a, &b);
            let ba = semelhanca(&b, &a);
            prop_assert_eq!(ab, ba);
            prop_assert!((0.0..=1.0).contains(&ab));
        }

        #[test]
        fn parecida_nunca_aceita(
            texto in "[a-z ]{1,40}",
            vigente_texto in "[a-z ]{1,40}",
        ) {
            let parecida = semelhanca(&texto, &vigente_texto) >= PISO_SEMELHANCA;
            let c = Candidato { texto: &texto, confianca: None };
            let v = avaliar(&c, &[vigente("memoria/a.md", &vigente_texto)]);
            prop_assert!(!parecida || v != Veredito::Aceitar);
        }
    }
}
