<!-- modelo: z-ai/glm-5.3[1m] -->
//! Formato do apply_patch do openworker (MIT, harness/runtime/src/coding/patch.rs), F46.4.
//!
//! Este módulo analisa o texto do patch (`analisar`) e o transforma em operações
//! [`Operacao`]. A aplicação dos trechos nos arquivos fica em `aplicar_trechos`,
//! escrito em outra parte.

use thiserror::Error;

/// Um trecho de mudança dentro de um `Update File`.
///
/// `antes` recebe as linhas de contexto e as linhas `-` (na ordem do patch);
/// `depois` recebe as linhas de contexto e as linhas `+` (na ordem do patch).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trecho {
    pub dica: Option<String>,
    pub antes: Vec<String>,
    pub depois: Vec<String>,
    pub fim_do_arquivo: bool,
}

/// Uma operação pedida por um patch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operacao {
    Criar {
        caminho: String,
        conteudo: String,
    },
    Apagar {
        caminho: String,
    },
    Mudar {
        caminho: String,
        mover_para: Option<String>,
        trechos: Vec<Trecho>,
    },
}

impl Operacao {
    pub fn caminho(&self) -> &str {
        match self {
            Operacao::Criar { caminho, .. } => caminho,
            Operacao::Apagar { caminho } => caminho,
            Operacao::Mudar { caminho, .. } => caminho,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[allow(dead_code)]
pub enum ErroPatch {
    #[error("linha {linha}: {motivo}")]
    Formato {
        linha: usize,
        motivo: String,
    },
    #[error("{caminho}: o trecho {numero} não bate com o arquivo{dica}")]
    TrechoNaoAchado {
        caminho: String,
        numero: usize,
        dica: String,
    },
}

/// Estado pendente de um `*** Add File:` ainda sem operação fechada.
type PendenteCriar = (String, Vec<String>);
/// Estado pendente de um `*** Update File:` (caminho, mover_para, trechos, linha do cabeçalho).
type PendenteMudar = (String, Option<String>, Vec<Trecho>, usize);

/// Analisa o texto de um patch e devolve a lista de operações.
pub fn analisar(texto: &str) -> Result<Vec<Operacao>, ErroPatch> {
    let linhas: Vec<&str> = texto.lines().collect();

    // Primeira linha não vazia precisa ser o início do patch.
    let primeira = linhas
        .iter()
        .position(|l| !l.trim().is_empty())
        ok_or_vazio(&linhas)?;
    if linhas[primeira].trim_end() != "*** Begin Patch" {
        return Err(ErroPatch::Formato {
            linha: primeira + 1,
            motivo: "o patch deve começar com *** Begin Patch".to_string(),
        });
    }

    // Última linha não vazia precisa ser o fim do patch.
    let ultima = linhas
        .iter()
        .rposition(|l| !l.trim().is_empty())
        ok_or_vazio(&linhas)?;
    if linhas[ultima].trim_end() != "*** End Patch" {
        return Err(ErroPatch::Formato {
            linha: ultima + 1,
            motivo: "o patch deve terminar com *** End Patch".to_string(),
        });
    }

    let mut ops: Vec<Operacao> = Vec::new();
    let mut criar: Option<PendenteCriar> = None;
    let mut mudar: Option<PendenteMudar> = None;

    for idx in (primeira + 1)..ultima {
        let numero = idx + 1;
        let bruta = linhas[idx];
        let marca = bruta.trim_end();

        // Linha vazia: dentro de um trecho é contexto vazio; fora, é ignorada.
        if marca.is_empty() {
            if let Some((_, _, trechos, _)) = mudar.as_mut() {
                if let Some(t) = trechos.last_mut() {
                    t.antes.push(String::new());
                    t.depois.push(String::new());
                }
            }
            continue;
        }

        // Linhas de marcação (`*** ...`).
        if marca.starts_with("***") {
            finalizar(&mut ops, &mut criar, &mut mudar)?;

            if marca == "*** End of File" {
                match mudar.as_mut() {
                    Some((_, _, trechos, _)) if !trechos.is_empty() => {
                        let n = trechos.len();
                        trechos[n - 1].fim_do_arquivo = true;
                    }
                    _ => {
                        return Err(ErroPatch::Formato {
                            linha: numero,
                            motivo: "*** End of File fora de um trecho".to_string(),
                        });
                    }
                    }
                continue;
            }

            if let Some(resto) = marca.strip_prefix("*** Add File: ") {
                let caminho = validar_caminho(resto, numero)?;
                checar_repetido(&ops, &caminho, numero)?;
                criar = Some((caminho, Vec::new()));
                continue;
            }
            if let Some(resto) = marca.strip_prefix("*** Delete File: ") {
                let caminho = validar_caminho(resto, numero)?;
                checar_repetido(&ops, &caminho, numero)?;
                ops.push(Operacao::Apagar { caminho });
                continue;
            }
            if let Some(resto) = marca.strip_prefix("*** Update File: ") {
                let caminho = validar_caminho(resto, numero)?;
                checar_repetido(&ops, &caminho, numero)?;
                mudar = Some((caminho, None, Vec::new(), numero));
                continue;
            }
            if let Some(resto) = marca.strip_prefix("*** Move to: ") {
                match mudar.as_mut() {
                    None => {
                        return Err(ErroPatch::Formato {
                            linha: numero,
                            motivo: "*** Move to sem um *** Update File antes".to_string(),
                        });
                    }
                    Some((_, mover_para, trechos, _)) if !trechos.is_empty() || mover_para.is_some() => {
                        return Err(ErroPatch::Formato {
                            linha: numero,
                            motivo: "*** Move to deve vir logo depois do *** Update File".to_string(),
                        });
                    }
                    Some((_, mover_para, _, _)) => {
                        *mover_para = Some(validar_caminho(resto, numero)?);
                    }
                }
                continue;
            }
            if marca == "*** Begin Patch" || marca == "*** End Patch" {
                return Err(ErroPatch::Formato {
                    linha: numero,
                    motivo: format!("marcação inesperada: {marca}"),
                });
            }
            return Err(ErroPatch::Formato {
                linha: numero,
                motivo: format!("marcação desconhecida: {marca}"),
            });
        }

        // Linhas de conteúdo de um Add File: todas começam com `+`.
        if let Some((_, conteudo)) = criar.as_mut() {
            match bruta.strip_prefix('+') {
                Some(resto) => conteudo.push(resto.to_string()),
                None => {
                    return Err(ErroPatch::Formato {
                        linha: numero,
                        motivo: "linha de conteúdo de Add File deve começar com '+'".to_string(),
                    });
                }
            }
            continue;
        }

        // Linhas de um Update File.
        if mudar.is_some() {
            if let Some(resto) = marca.strip_prefix("@@") {
                let dica = resto.trim();
                let dica = if dica.is_empty() {
                    None
                } else {
                    Some(dica.to_string())
                };
                if let Some((_, _, trechos, _)) = mudar.as_mut() {
                    trechos.push(Trecho {
                        dica,
                        antes: Vec::new(),
                        depois: Vec::new(),
                        fim_do_arquivo: false,
                    });
                }
                continue;
            }
            let primeiro = bruta.chars().next();
            match primeiro {
                Some(' ') | Some('-') | Some('+') => {
                    if let Some((_, _, trechos, _)) = mudar.as_mut() {
                        // O primeiro trecho pode vir sem a linha `@@`.
                        if trechos.is_empty() {
                            trechos.push(Trecho {
                                dica: None,
                                antes: Vec::new(),
                                depois: Vec::new(),
                                fim_do_arquivo: false,
                            });
                        }
                        let t = trechos.last_mut().expect("trecho recém-criado");
                        let resto = &bruta[1..];
                        match primeiro {
                            Some('+') => t.depois.push(resto.to_string()),
                            Some('-') => {
                                t.antes.push(resto.to_string());
                                t.depois.push(resto.to_string());
                            }
                            _ => {
                                t.antes.push(resto.to_string());
                                t.depois.push(resto.to_string());
                            }
                        }
                    }
                    continue;
                }
                _ => {}
            }
            return Err(ErroPatch::Formato {
                linha: numero,
                motivo: "linha inesperada dentro de um Update File".to_string(),
            });
        }

        return Err(ErroPatch::Formato {
            linha: numero,
            motivo: "linha inesperada fora de uma operação".to_string(),
        });
    }

    finalizar(&mut ops, &mut criar, &mut mudar)?;
    Ok(ops)
}

/// Fecha os estados pendentes e empilha as operações prontas.
fn finalizar(
    ops: &mut Vec<Operacao>,
    criar: &mut Option<PendenteCriar>,
    mudar: &mut Option<PendenteMudar>,
) -> Result<(), ErroPatch> {
    if let Some((caminho, linhas)) = criar.take() {
        ops.push(Operacao::Criar {
            caminho,
            conteudo: format!("{}\n", linhas.join("\n")),
        });
    }
    if let Some((caminho, mover_para, trechos, linha)) = mudar.take() {
        if trechos.is_empty() && mover_para.is_none() {
            return Err(ErroPatch::Formato {
                linha,
                motivo: "Update File sem trechos e sem Move to".to_string(),
            });
        }
        ops.push(Operacao::Mudar {
            caminho,
            mover_para,
            trechos,
        });
    }
    Ok(())
}

/// Recusa cedo caminho vazio, absoluto ou com `..`.
fn validar_caminho(caminho: &str, linha: usize) -> Result<String, ErroPatch> {
    let caminho = caminho.trim();
    if caminho.is_empty() {
        return Err(ErroPatch::Formato {
            linha,
            motivo: "caminho vazio".to_string(),
        });
    }
    let absoluto = caminho.starts_with('/')
        || caminho.starts_with('\\')
        || (caminho.len() >= 2 && caminho.as_bytes()[1] == b':');
    if absoluto {
        return Err(ErroPatch::Formato {
            linha,
            motivo: "caminho absoluto não é permitido".to_string(),
        });
    }
    if caminho.split(['/', '\\']).any(|parte| parte == "..") {
        return Err(ErroPatch::Formato {
            linha,
            motivo: "caminho não pode conter ..".to_string(),
        });
    }
    Ok(caminho.to_string())
}

/// Recusa o mesmo caminho em duas operações.
fn checar_repetido(ops: &[Operacao], caminho: &str, linha: usize) -> Result<(), ErroPatch> {
    if ops.iter().any(|o| o.caminho() == caminho) {
        return Err(ErroPatch::Formato {
            linha,
            motivo: format!("caminho repetido: {caminho}"),
        });
    }
    Ok(())
}

// A posição só é chamada quando já se sabe que a linha não vazia existe.
trait PosicaoOuVazio {
    fn ok_or_vazio(self, linhas: &[&str]) -> Result<usize, ErroPatch>;
}

impl PosicaoOuVazio for Option<usize> {
    fn ok_or_vazio(self, _linhas: &[&str]) -> Result<usize, ErroPatch> {
        self.ok_or(ErroPatch::Formato {
            linha: 1,
            motivo: "patch vazio".to_string(),
        })
    }
}

#[cfg(test)]
mod testes_analise {
    use super::*;

    fn exemplo() -> String {
        [
            "*** Begin Patch",
            "*** Add File: novo/c.txt",
            "+linha 1",
            "+linha 2",
            "*** Delete File: velho.txt",
            "*** Update File: src/a.rs",
            "*** Move to: src/b.rs",
            "@@ fn soma",
            " contexto",
            "-linha tirada",
            "+linha posta",
            " contexto",
            "@@",
            "-outra",
            "+troca",
            "*** End of File",
            "*** End Patch",
        ]
        .join("\n")
    }

    fn erro_formato(resultado: Result<Vec<Operacao>, ErroPatch>) -> (usize, String) {
        match resultado {
            Err(ErroPatch::Formato { linha, motivo }) => (linha, motivo),
            _ => panic!("esperava um erro de formato"),
        }
    }

    #[test]
    fn analisa_o_exemplo() {
        let ops = analisar(&exemplo()).expect("exemplo deve analisar");
        assert_eq!(ops.len(), 3);

        assert_eq!(
            ops[0],
            Operacao::Criar {
                caminho: "novo/c.txt".to_string(),
                conteudo: "linha 1\nlinha 2\n".to_string(),
            }
        );
        assert_eq!(
            ops[1],
            Operacao::Apagar {
                caminho: "velho.txt".to_string(),
            }
        );

        match &ops[2] {
            Operacao::Mudar {
                caminho,
                mover_para,
                trechos,
            } => {
                assert_eq!(caminho, "src/a.rs");
                assert_eq!(mover_para.as_deref(), Some("src/b.rs"));
                assert_eq!(trechos.len(), 2);

                assert_eq!(trechos[0].dica.as_deref(), Some("fn soma"));
                assert_eq!(trechos[0].antes, vec!["contexto", "linha tirada"]);
                assert_eq!(trechos[0].depois, vec!["contexto", "linha posta", "contexto"]);
                assert!(!trechos[0].fim_do_arquivo);

                assert_eq!(trechos[1].dica, None);
                assert_eq!(trechos[1].antes, vec!["outra"]);
                assert_eq!(trechos[1].depois, vec!["troca"]);
                assert!(trechos[1].fim_do_arquivo);
            }
            _ => panic!("esperava uma operação Mudar"),
        }

        assert_eq!(ops[2].caminho(), "src/a.rs");
    }

    #[test]
    sem_begin() {
        let (linha, motivo) = erro_formato(analisar("ola\n*** End Patch"));
        assert_eq!(linha, 1);
        assert!(motivo.contains("Begin Patch"), "motivo: {motivo}");
    }

    #[test]
    fn sem_end() {
        let texto = "*** Begin Patch\n*** Add File: a.txt\n+oi";
        let (linha, motivo) = erro_formato(analisar(texto));
        assert_eq!(linha, 3);
        assert!(motivo.contains("End Patch"), "motivo: {motivo}");
    }

    #[test]
    fn recusa_caminho_com_pontos() {
        let texto = "*** Begin Patch\n*** Add File: ../f.txt\n*** End Patch";
        let (linha, motivo) = erro_formato(analisar(texto));
        assert_eq!(linha, 2);
        assert!(motivo.contains(".."), "motivo: {motivo}");
    }

    #[test]
    fn recusa_caminho_absoluto() {
        let texto = "*** Begin Patch\n*** Delete File: /tmp/a.txt\n*** End Patch";
        let (linha, motivo) = erro_formato(analisar(texto));
        assert_eq!(linha, 2);
        assert!(motivo.contains("absoluto"), "motivo: {motivo}");
    }

    #[test]
    fn recusa_update_vazio() {
        let texto = "*** Begin Patch\n*** Update File: a.txt\n*** End Patch";
        let (linha, motivo) = erro_formato(analisar(texto));
        assert_eq!(linha, 2);
        assert!(motivo.contains("sem trechos"), "motivo: {motivo}");
    }

    #[test]
    fn recusa_caminho_repetido() {
        let texto = "*** Begin Patch\n*** Add File: a.txt\n+x\n*** Add File: a.txt\n*** End Patch";
        let (linha, motivo) = erro_formato(analisar(texto));
        assert_eq!(linha, 4);
        assert!(motivo.contains("repetido"), "motivo: {motivo}");
    }

    #[test]
    fn aceita_fim_de_linha_windows() {
        let texto = exemplo().replace('\n', "\r\n");
        let ops = analisar(&texto).expect("patch com \\r\\n deve analisar");
        assert_eq!(ops.len(), 3);
    }
}

— z-ai/glm-5.3 via GhostCLI · entrada 1443 / saída 11863 tokens
