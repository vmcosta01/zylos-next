//! F71 — Edição mínima de uma página: aplica uma lista de patches em JSON sobre o texto atual, sem reescrever a página inteira.

use serde::{Deserialize, Serialize};

/// Um patch de edição mínima sobre uma página.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Patch {
    /// Acrescenta texto ao fim da página.
    Append { texto: String },
    /// Substitui uma ocorrência exata e única do alvo pelo texto.
    Replace { alvo: String, texto: String },
    /// Insere texto logo depois de uma ocorrência exata e única do alvo.
    InsertAfter { alvo: String, texto: String },
}

/// Erros de aplicação de patches.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroPatch {
    /// A lista de patches está vazia.
    #[error("lista de patches vazia")]
    Vazio,
    /// O alvo do patch é vazio.
    #[error("patch {indice} tem alvo vazio")]
    SemAlvo { indice: usize },
    /// O alvo não aparece na página.
    #[error("patch {indice}: alvo ausente: \"{alvo}\"")]
    AlvoAusente { indice: usize, alvo: String },
    /// O alvo aparece mais de uma vez na página.
    #[error("patch {indice}: alvo repetido {vezes} vezes: \"{alvo}\"")]
    AlvoRepetido {
        indice: usize,
        vezes: usize,
        alvo: String,
    },
    /// Nenhum patch alterou o texto.
    #[error("nenhum patch alterou a página")]
    NadaMuda,
}

/// Corta o texto em no máximo `limite` caracteres, sem quebrar a linha.
fn cortar(texto: &str, limite: usize) -> String {
    let mut resultado = String::new();
    for (pos, caractere) in texto.chars().enumerate() {
        if pos >= limite {
            break;
        }
        if caractere == '\n' || caractere == '\r' {
            resultado.push(' ');
        } else {
            resultado.push(caractere);
        }
    }
    resultado
}

/// Começo e fim da única ocorrência exata do alvo.
fn achar(pagina: &str, alvo: &str, indice: usize) -> Result<(usize, usize), ErroPatch> {
    if alvo.is_empty() {
        return Err(ErroPatch::SemAlvo { indice });
    }
    let Some(inicio) = pagina.find(alvo) else {
        return Err(ErroPatch::AlvoAusente {
            indice,
            alvo: cortar(alvo, 80),
        });
    };
    match pagina.matches(alvo).count() {
        1 => Ok((inicio, inicio + alvo.len())),
        vezes => Err(ErroPatch::AlvoRepetido {
            indice,
            vezes,
            alvo: cortar(alvo, 80),
        }),
    }
}

/// Aplica os patches em sequência sobre uma cópia da página.
///
/// Tudo ou nada: se algum patch falhar, a página original permanece intacta.
/// O alvo de cada patch é procurado no texto já editado pelos patches anteriores.
pub fn aplicar(pagina: &str, patches: &[Patch]) -> Result<String, ErroPatch> {
    if patches.is_empty() {
        return Err(ErroPatch::Vazio);
    }
    let mut atual = pagina.to_string();
    for (pos, patch) in patches.iter().enumerate() {
        let indice = pos + 1;
        match patch {
            Patch::Append { texto } if texto.is_empty() => {}
            Patch::Append { texto } => {
                if !atual.is_empty() && !atual.ends_with('\n') {
                    atual.push('\n');
                }
                atual.push_str(texto);
            }
            Patch::Replace { alvo, texto } => {
                let (inicio, fim) = achar(&atual, alvo, indice)?;
                atual.replace_range(inicio..fim, texto);
            }
            Patch::InsertAfter { alvo, texto } => {
                let (_, fim) = achar(&atual, alvo, indice)?;
                atual.insert_str(fim, texto);
            }
        }
    }
    if atual == pagina {
        return Err(ErroPatch::NadaMuda);
    }
    Ok(atual)
}

/// Resume os patches, uma linha por patch, para a pessoa revisar.
pub fn resumo(patches: &[Patch]) -> String {
    let mut linhas = Vec::with_capacity(patches.len());
    for patch in patches {
        match patch {
            Patch::Append { texto } => {
                linhas.push(format!("append: \"{}\"", cortar(texto, 80)));
            }
            Patch::Replace { alvo, texto } => {
                linhas.push(format!(
                    "replace: \"{}\" -> \"{}\"",
                    cortar(alvo, 80),
                    cortar(texto, 80)
                ));
            }
            Patch::InsertAfter { alvo, texto } => {
                linhas.push(format!(
                    "insert_after: \"{}\" -> \"{}\"",
                    cortar(alvo, 80),
                    cortar(texto, 80)
                ));
            }
        }
    }
    linhas.join("\n")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn append_em_pagina_sem_quebra() {
        let pagina = "linha um";
        let patches = vec![Patch::Append {
            texto: "linha dois".to_string(),
        }];
        assert_eq!(
            aplicar(pagina, &patches),
            Ok("linha um\nlinha dois".to_string())
        );
    }

    #[test]
    fn append_em_pagina_vazia_sem_quebra() {
        let patches = vec![Patch::Append {
            texto: "primeira".to_string(),
        }];
        assert_eq!(aplicar("", &patches), Ok("primeira".to_string()));
    }

    #[test]
    fn append_em_pagina_com_quebra_nao_duplica() {
        let pagina = "linha um\n";
        let patches = vec![Patch::Append {
            texto: "linha dois".to_string(),
        }];
        assert_eq!(
            aplicar(pagina, &patches),
            Ok("linha um\nlinha dois".to_string())
        );
    }

    #[test]
    fn replace_substitui_alvo_unico() {
        let pagina = "o gato dorme";
        let patches = vec![Patch::Replace {
            alvo: "gato".to_string(),
            texto: "cachorro".to_string(),
        }];
        assert_eq!(
            aplicar(pagina, &patches),
            Ok("o cachorro dorme".to_string())
        );
    }

    #[test]
    fn insert_after_insere_depois_do_alvo() {
        let pagina = "inicio fim";
        let patches = vec![Patch::InsertAfter {
            alvo: "inicio".to_string(),
            texto: " meio".to_string(),
        }];
        assert_eq!(aplicar(pagina, &patches), Ok("inicio meio fim".to_string()));
    }

    #[test]
    fn patches_em_sequencia_veem_edicao_anterior() {
        let pagina = "a";
        let patches = vec![
            Patch::Replace {
                alvo: "a".to_string(),
                texto: "b".to_string(),
            },
            Patch::Replace {
                alvo: "b".to_string(),
                texto: "c".to_string(),
            },
        ];
        assert_eq!(aplicar(pagina, &patches), Ok("c".to_string()));
    }

    #[test]
    fn lista_vazia_e_erro() {
        assert_eq!(aplicar("pagina", &[]), Err(ErroPatch::Vazio));
    }

    #[test]
    fn alvo_vazio_e_erro_com_indice() {
        let patches = vec![Patch::Replace {
            alvo: String::new(),
            texto: "x".to_string(),
        }];
        assert_eq!(
            aplicar("pagina", &patches),
            Err(ErroPatch::SemAlvo { indice: 1 })
        );
    }

    #[test]
    fn alvo_ausente_e_erro_com_indice() {
        let patches = vec![
            Patch::Append {
                texto: "extra".to_string(),
            },
            Patch::Replace {
                alvo: "inexistente".to_string(),
                texto: "x".to_string(),
            },
        ];
        assert_eq!(
            aplicar("pagina", &patches),
            Err(ErroPatch::AlvoAusente {
                indice: 2,
                alvo: "inexistente".to_string(),
            })
        );
    }

    #[test]
    fn alvo_repetido_e_erro_com_contagem() {
        let pagina = "um um um";
        let patches = vec![Patch::Replace {
            alvo: "um".to_string(),
            texto: "dois".to_string(),
        }];
        assert_eq!(
            aplicar(pagina, &patches),
            Err(ErroPatch::AlvoRepetido {
                indice: 1,
                vezes: 3,
                alvo: "um".into(),
            })
        );
    }

    #[test]
    fn replace_rejeita_diferenca_de_espaco() {
        let pagina = "o gato dorme";
        let patches = vec![Patch::Replace {
            alvo: "o  gato".to_string(),
            texto: "x".to_string(),
        }];
        assert_eq!(
            aplicar(pagina, &patches),
            Err(ErroPatch::AlvoAusente {
                indice: 1,
                alvo: "o  gato".to_string(),
            })
        );
    }

    #[test]
    fn insert_after_rejeita_diferenca_de_maiuscula() {
        let pagina = "Inicio fim";
        let patches = vec![Patch::InsertAfter {
            alvo: "inicio".to_string(),
            texto: " x".to_string(),
        }];
        assert_eq!(
            aplicar(pagina, &patches),
            Err(ErroPatch::AlvoAusente {
                indice: 1,
                alvo: "inicio".to_string(),
            })
        );
    }

    #[test]
    fn replace_com_mesmo_texto_e_nada_muda() {
        let pagina = "o gato dorme";
        let patches = vec![Patch::Replace {
            alvo: "gato".to_string(),
            texto: "gato".to_string(),
        }];
        assert_eq!(aplicar(pagina, &patches), Err(ErroPatch::NadaMuda));
    }

    #[test]
    fn append_vazio_e_nada_muda() {
        let pagina = "pagina";
        let patches = vec![Patch::Append {
            texto: String::new(),
        }];
        assert_eq!(aplicar(pagina, &patches), Err(ErroPatch::NadaMuda));
    }

    #[test]
    fn erro_deixa_pagina_original_intacta() {
        let pagina = "o gato dorme".to_string();
        let patches = vec![
            Patch::Replace {
                alvo: "gato".to_string(),
                texto: "cachorro".to_string(),
            },
            Patch::Replace {
                alvo: "inexistente".to_string(),
                texto: "x".to_string(),
            },
        ];
        assert!(aplicar(&pagina, &patches).is_err());
        assert_eq!(pagina, "o gato dorme");
    }

    #[test]
    fn json_insert_after_e_lido() {
        let json = r#"{"op":"insert_after","alvo":"a","texto":"b"}"#;
        let patch: Patch = serde_json::from_str(json).unwrap();
        assert_eq!(
            patch,
            Patch::InsertAfter {
                alvo: "a".to_string(),
                texto: "b".to_string(),
            }
        );
    }

    #[test]
    fn json_replace_e_serializado() {
        let patch = Patch::Replace {
            alvo: "a".to_string(),
            texto: "b".to_string(),
        };
        let json = serde_json::to_string(&patch).unwrap();
        assert_eq!(json, r#"{"op":"replace","alvo":"a","texto":"b"}"#);
    }

    #[test]
    fn resumo_corta_em_80_e_sem_quebra() {
        let longo = "x".repeat(90);
        let patches = vec![
            Patch::Append {
                texto: "novo\ntexto".to_string(),
            },
            Patch::Replace {
                alvo: longo.clone(),
                texto: "curto".to_string(),
            },
        ];
        let esperado = format!(
            "append: \"novo texto\"\nreplace: \"{}\" -> \"curto\"",
            "x".repeat(80)
        );
        assert_eq!(resumo(&patches), esperado);
    }

    #[test]
    fn resumo_append_e_insert_after() {
        let patches = vec![
            Patch::Append {
                texto: "fim".to_string(),
            },
            Patch::InsertAfter {
                alvo: "a".to_string(),
                texto: "b".to_string(),
            },
        ];
        assert_eq!(
            resumo(&patches),
            "append: \"fim\"\ninsert_after: \"a\" -> \"b\""
        );
    }
}
