//! 63.20 — Varredura reversa do grafo de código.
//!
//! O grafo é um índice: quem o guarda e reusa pode estar apontando para arquivos que não
//! existem mais. A varredura reversa parte do índice (e não do disco): para cada arquivo
//! indexado, confere se ele ainda existe no grafo de agora; os que sumiram são comparados
//! com os arquivos novos pelo conjunto de símbolos, para dizer "provavelmente virou X".
//! Só acusa: nunca apaga nem reescreve o índice.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Serialize;

use crate::{ErroGrafo, GrafoCodigo, OpcoesGrafo, TipoSimbolo};

/// Fração mínima de símbolos em comum para chamar de "mudou de nome".
pub const PARECIDO: f64 = 0.6;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "achado", rename_all = "snake_case")]
pub enum Achado {
    /// O arquivo indexado não existe mais e nada novo se parece com ele.
    Sumiu { arquivo: String },
    /// Sumiu, e um arquivo novo tem quase os mesmos símbolos.
    MudouDeNome {
        de: String,
        para: String,
        semelhanca: f64,
    },
}

/// Símbolos de verdade de cada arquivo (módulos ficam de fora: o sintético do arquivo leva o nome dele).
fn simbolos_por_arquivo(g: &GrafoCodigo) -> BTreeMap<&str, BTreeSet<&str>> {
    let mut m: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for s in &g.simbolos {
        let e = m.entry(s.arquivo.as_str()).or_default();
        if s.tipo != TipoSimbolo::Modulo {
            e.insert(s.nome.as_str());
        }
    }
    m
}

fn jaccard(a: &BTreeSet<&str>, b: &BTreeSet<&str>) -> f64 {
    let uniao = a.union(b).count();
    if uniao == 0 {
        return 0.0;
    }
    a.intersection(b).count() as f64 / uniao as f64
}

/// Compara o índice guardado com o grafo de agora.
pub fn comparar(indice: &GrafoCodigo, atual: &GrafoCodigo) -> Vec<Achado> {
    let antes = simbolos_por_arquivo(indice);
    let agora = simbolos_por_arquivo(atual);
    let novos: Vec<(&str, &BTreeSet<&str>)> = agora
        .iter()
        .filter(|(a, _)| !antes.contains_key(*a))
        .map(|(a, s)| (*a, s))
        .collect();
    let sumidos: Vec<(&str, &BTreeSet<&str>)> = antes
        .iter()
        .filter(|(a, _)| !agora.contains_key(*a))
        .map(|(a, s)| (*a, s))
        .collect();
    // Emparelha do par mais parecido para o menos: um sumido não rouba o novo que é
    // mais parecido com outro sumido. Empate decide pelo nome, para a ordem ser estável.
    let mut pares: Vec<(f64, &str, &str)> = sumidos
        .iter()
        .flat_map(|(de, s)| {
            novos
                .iter()
                .map(move |(para, n)| (jaccard(s, n), *de, *para))
        })
        .filter(|(j, _, _)| *j >= PARECIDO)
        .collect();
    pares.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(b.1)).then(a.2.cmp(b.2)));
    let mut destino: BTreeMap<&str, (&str, f64)> = BTreeMap::new();
    let mut usados = BTreeSet::new();
    for (j, de, para) in pares {
        if !destino.contains_key(de) && usados.insert(para) {
            destino.insert(de, (para, j));
        }
    }
    sumidos
        .iter()
        .map(|(de, _)| match destino.get(de) {
            Some((para, semelhanca)) => Achado::MudouDeNome {
                de: de.to_string(),
                para: para.to_string(),
                semelhanca: *semelhanca,
            },
            None => Achado::Sumiu {
                arquivo: de.to_string(),
            },
        })
        .collect()
}

/// Reconstrói o grafo de `raiz` e compara com o índice guardado.
pub fn varredura_reversa(
    indice: &GrafoCodigo,
    raiz: &Path,
    opcoes: &OpcoesGrafo,
) -> Result<Vec<Achado>, ErroGrafo> {
    let atual = GrafoCodigo::construir(raiz, opcoes)?;
    Ok(comparar(indice, &atual))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn g(arqs: &[(&str, &str)]) -> GrafoCodigo {
        let v: Vec<(String, String)> = arqs
            .iter()
            .map(|(a, t)| (a.to_string(), t.to_string()))
            .collect();
        GrafoCodigo::de_textos(&v)
    }

    #[test]
    fn acusa_sumido_e_renomeado_sem_confundir() {
        let antes = g(&[
            ("src/a.rs", "fn um() {}\nfn dois() {}\nfn tres() {}\n"),
            ("src/b.rs", "fn quatro() {}\n"),
            ("src/c.rs", "fn cinco() {}\n"),
        ]);
        let depois = g(&[
            (
                "src/novo_a.rs",
                "fn um() {}\nfn dois() {}\nfn tres() {}\nfn extra() {}\n",
            ),
            ("src/c.rs", "fn cinco() {}\n"),
            ("src/outro.rs", "fn nada_a_ver() {}\n"),
        ]);
        let mut a = comparar(&antes, &depois);
        a.sort_by_key(|x| format!("{x:?}"));
        assert_eq!(a.len(), 2, "{a:?}");
        assert!(
            matches!(&a[0], Achado::MudouDeNome { de, para, .. } if de == "src/a.rs" && para == "src/novo_a.rs")
        );
        assert_eq!(
            a[1],
            Achado::Sumiu {
                arquivo: "src/b.rs".into()
            }
        );
        assert!(comparar(&depois, &depois).is_empty());
    }

    #[test]
    fn o_mais_parecido_leva_o_arquivo_novo() {
        let antes = g(&[
            ("src/a.rs", "fn um() {}\nfn dois() {}\nfn tres() {}\n"),
            (
                "src/b.rs",
                "fn um() {}\nfn dois() {}\nfn tres() {}\nfn quatro() {}\n",
            ),
        ]);
        let depois = g(&[(
            "src/novo.rs",
            "fn um() {}\nfn dois() {}\nfn tres() {}\nfn quatro() {}\n",
        )]);
        let a = comparar(&antes, &depois);
        assert_eq!(
            a[0],
            Achado::Sumiu {
                arquivo: "src/a.rs".into()
            },
            "{a:?}"
        );
        assert!(
            matches!(&a[1], Achado::MudouDeNome { de, para, .. } if de == "src/b.rs" && para == "src/novo.rs"),
            "{a:?}"
        );
    }

    #[test]
    fn varredura_no_disco() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("x.rs"), "fn x() {}\n").unwrap();
        let op = OpcoesGrafo::default();
        let indice = GrafoCodigo::construir(d.path(), &op).unwrap();
        assert!(varredura_reversa(&indice, d.path(), &op)
            .unwrap()
            .is_empty());
        std::fs::remove_file(d.path().join("x.rs")).unwrap();
        let a = varredura_reversa(&indice, d.path(), &op).unwrap();
        assert!(
            matches!(&a[..], [Achado::Sumiu { arquivo }] if arquivo.ends_with("x.rs")),
            "{a:?}"
        );
    }
}
