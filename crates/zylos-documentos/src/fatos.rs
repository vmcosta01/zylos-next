//! F45.13: uma casa por fato. Frase de 8+ palavras repetida igual em arquivos diferentes
//! vira aviso: deixe em um lugar e ponha um link nos outros.

use std::collections::BTreeMap;
use std::path::Path;

use crate::catalogo::arquivos_md;
use crate::links::e_stub;

const MIN_PALAVRAS: usize = 8;

/// Uma frase que aparece igual em 2+ arquivos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Duplicado {
    /// A frase como está no primeiro lugar.
    pub trecho: String,
    /// (arquivo relativo, linha começando em 1), em ordem.
    pub lugares: Vec<(String, usize)>,
}

impl Duplicado {
    /// `arquivo:linha` de cada lugar, separados por vírgula.
    pub fn lugares_texto(&self) -> String {
        let lugares: Vec<String> = self
            .lugares
            .iter()
            .map(|(a, l)| format!("{a}:{l}"))
            .collect();
        lugares.join(", ")
    }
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

/// A frase normalizada (minúsculas, sem acento, espaços simples), se for um fato que conta.
fn chave(linha: &str) -> Option<String> {
    let linha = linha.trim();
    if linha.starts_with('#') {
        return None;
    }
    // Marcador de lista ou citação não faz parte do fato.
    let linha = linha.trim_start_matches(['-', '*', '>', ' ']);
    let normal: String = linha.to_lowercase().chars().map(sem_acento).collect();
    // Pontuação não muda o fato ("mês." e "mês" são a mesma frase).
    let palavras: Vec<&str> = normal
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect();
    (palavras.len() >= MIN_PALAVRAS).then(|| palavras.join(" "))
}

/// (linha, frase original, chave) das linhas de texto fora de blocos de código.
fn frases(md: &str) -> Vec<(usize, String, String)> {
    let mut dentro_do_codigo = false;
    let mut v = Vec::new();
    for (i, linha) in md.lines().enumerate() {
        let t = linha.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            dentro_do_codigo = !dentro_do_codigo;
            continue;
        }
        if dentro_do_codigo {
            continue;
        }
        if let Some(c) = chave(linha) {
            v.push((i + 1, linha.trim().to_string(), c));
        }
    }
    v
}

/// As frases repetidas em arquivos diferentes (fora `_index.md` e notas `status: stub`).
pub fn fatos(raiz: &Path) -> Vec<Duplicado> {
    let mut por_chave: BTreeMap<String, Duplicado> = BTreeMap::new();
    for rel in arquivos_md(raiz) {
        if rel.rsplit('/').next() == Some("_index.md") {
            continue;
        }
        let Ok(md) = std::fs::read_to_string(raiz.join(&rel)) else {
            continue;
        };
        if e_stub(&md) {
            continue;
        }
        for (linha, original, c) in frases(&md) {
            let d = por_chave.entry(c).or_insert_with(|| Duplicado {
                trecho: original,
                lugares: Vec::new(),
            });
            d.lugares.push((rel.clone(), linha));
        }
    }
    por_chave
        .into_values()
        .filter(|d| {
            let primeiro = &d.lugares[0].0;
            d.lugares.iter().any(|(arquivo, _)| arquivo != primeiro)
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    const FATO: &str = "O prazo de entrega do relatório mensal é o dia cinco de cada mês.";

    #[test]
    fn fato_copiado_aparece_com_os_dois_lugares() -> std::io::Result<()> {
        let d = tempfile::tempdir()?;
        std::fs::write(d.path().join("a.md"), format!("# A\n\n{FATO}\n"))?;
        std::fs::write(
            d.path().join("b.md"),
            "- o PRAZO de entrega do relatorio mensal é o dia cinco, de cada mês\n",
        )?;
        assert_eq!(
            fatos(d.path()),
            vec![Duplicado {
                trecho: FATO.to_string(),
                lugares: vec![("a.md".into(), 3), ("b.md".into(), 1)],
            }]
        );
        Ok(())
    }

    #[test]
    fn frase_curta_mesmo_arquivo_codigo_e_stub_nao_contam() -> std::io::Result<()> {
        let d = tempfile::tempdir()?;
        std::fs::write(
            d.path().join("a.md"),
            format!("frase curta repetida\n{FATO}\n{FATO}\n```\n{FATO}\n```\n"),
        )?;
        std::fs::write(d.path().join("b.md"), "frase curta repetida\n")?;
        std::fs::write(
            d.path().join("c.md"),
            format!("---\nstatus: stub\n---\n{FATO}\n"),
        )?;
        std::fs::write(d.path().join("_index.md"), format!("{FATO}\n"))?;
        assert_eq!(fatos(d.path()), vec![]);
        Ok(())
    }
}
