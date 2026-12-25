//! Caminho de chamadas entre símbolos do grafo (F85.10).

use std::collections::{hash_map::Entry, HashMap, VecDeque};

use serde::Serialize;

use crate::{ArestaEvidencia, Confianca, GrafoCodigo, TipoAresta};

/// Um passo: `de` chama `para`, no arquivo e na linha.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Passo {
    /// Quem chama.
    pub de: usize,
    /// Quem é chamado.
    pub para: usize,
    /// Arquivo do uso.
    pub arquivo: String,
    /// Linha do uso, começando em 1.
    pub linha: usize,
    /// Linha do texto, aparada.
    pub trecho: String,
    /// Confiança da resolução.
    pub confianca: Confianca,
}

/// O caminho mais curto de chamadas de um dos símbolos `de` até um dos `ate`.
///
/// Primeiro só com ligações firmes (confiança diferente de baixa), mesmo que fique mais
/// longo; sem caminho assim, com todas. Empate decide pela ordem das arestas no grafo.
pub fn caminho(g: &GrafoCodigo, de: &[usize], ate: &[usize]) -> Option<Vec<Passo>> {
    let mut vizinhos: HashMap<usize, Vec<&ArestaEvidencia>> = HashMap::new();
    for a in g.arestas.iter().filter(|a| a.tipo == TipoAresta::Chama) {
        vizinhos.entry(a.de).or_default().push(a);
    }
    buscar(&vizinhos, de, ate, true).or_else(|| buscar(&vizinhos, de, ate, false))
}

fn buscar(
    vizinhos: &HashMap<usize, Vec<&ArestaEvidencia>>,
    de: &[usize],
    ate: &[usize],
    so_firmes: bool,
) -> Option<Vec<Passo>> {
    let mut fila: VecDeque<usize> = de.iter().copied().collect();
    // Por qual ligação se chegou em cada símbolo (`None` na partida).
    let mut veio: HashMap<usize, Option<Passo>> = de.iter().map(|&id| (id, None)).collect();
    while let Some(atual) = fila.pop_front() {
        for a in vizinhos.get(&atual).into_iter().flatten() {
            if so_firmes && a.confianca == Confianca::Baixa {
                continue;
            }
            for &para in &a.para {
                let passo = Passo {
                    de: a.de,
                    para,
                    arquivo: a.arquivo.clone(),
                    linha: a.linha,
                    trecho: a.trecho.clone(),
                    confianca: a.confianca,
                };
                if ate.contains(&para) {
                    let mut passos = vec![passo];
                    while let Some(Some(p)) = passos.last().and_then(|p| veio.get(&p.de)) {
                        passos.push(p.clone());
                    }
                    passos.reverse();
                    return Some(passos);
                }
                if let Entry::Vacant(v) = veio.entry(para) {
                    v.insert(Some(passo));
                    fila.push_back(para);
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod testes {
    use super::*;

    fn grafo(textos: &[(&str, &str)]) -> GrafoCodigo {
        GrafoCodigo::de_textos(
            &textos
                .iter()
                .map(|(a, t)| (a.to_string(), t.to_string()))
                .collect::<Vec<_>>(),
        )
    }

    fn id(g: &GrafoCodigo, nome: &str) -> usize {
        g.buscar(nome)
            .into_iter()
            .find(|s| s.nome == nome)
            .map(|s| s.id)
            .expect("símbolo de teste")
    }

    #[test]
    fn o_mais_curto_ganha_do_mais_longo() {
        let g = grafo(&[(
            "a.rs",
            "fn base() {}\nfn meio() { base(); }\nfn topo() { meio(); base(); }\n",
        )]);
        let c = caminho(&g, &[id(&g, "topo")], &[id(&g, "base")]).unwrap();
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].de, id(&g, "topo"));
        assert_eq!(c[0].para, id(&g, "base"));
    }

    #[test]
    fn sem_caminho_da_none() {
        let g = grafo(&[("a.rs", "fn base() {}\nfn outra() {}\n")]);
        assert_eq!(caminho(&g, &[id(&g, "outra")], &[id(&g, "base")]), None);
    }

    #[test]
    fn o_firme_mais_longo_ganha_do_duvidoso_mais_curto() {
        // `topo` chama `base` direto, mas com nome repetido (confiança baixa);
        // o caminho firme passa por `meio`.
        let g = grafo(&[
            (
                "a.rs",
                "fn base() {}\nfn meio() { base(); }\nfn topo() { meio(); }\n",
            ),
            ("b.rs", "fn base() {}\n"),
            ("c.rs", "fn topo() { base(); }\n"),
        ]);
        let c = caminho(&g, &[id(&g, "topo")], &[id(&g, "base")]).unwrap();
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].de, id(&g, "topo"));
        assert_eq!(c[0].para, id(&g, "meio"));
        assert_eq!(c[1].de, id(&g, "meio"));
        assert_eq!(c[1].para, id(&g, "base"));
    }
}
