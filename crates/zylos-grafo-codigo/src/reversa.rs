//! 63.20 — Varredura reversa do grafo de código.
//!
//! O grafo é um índice: quem o guarda e reusa pode estar apontando para arquivos que não
//! existem mais. A varredura reversa parte do índice (e não do disco): para cada arquivo
//! indexado, confere se ele ainda existe no grafo de agora; os que sumiram são comparados
//! com os arquivos novos pelo conjunto de símbolos, para dizer "provavelmente virou X".
//! Só acusa: nunca apaga nem reescreve o índice.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};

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

/// O índice que se guarda entre leituras: os símbolos de cada arquivo (é tudo o que a
/// comparação usa; o grafo inteiro com arestas seria muito maior).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Retrato {
    /// Quem leu o código ([`crate::versao_do_leitor`]).
    #[serde(default)]
    pub leitor: String,
    pub arquivos: BTreeMap<String, BTreeSet<String>>,
}

impl Retrato {
    pub fn de(g: &GrafoCodigo) -> Self {
        Retrato {
            leitor: crate::versao_do_leitor().to_string(),
            arquivos: simbolos_por_arquivo(g)
                .into_iter()
                .map(|(a, s)| (a.to_string(), s.into_iter().map(str::to_string).collect()))
                .collect(),
        }
    }

    /// Lê o retrato guardado; sem arquivo = `None`, ilegível = erro (não vira "tudo sumiu").
    pub fn ler(caminho: &Path) -> Result<Option<Self>, String> {
        match std::fs::read(caminho) {
            Ok(b) => serde_json::from_slice(&b)
                .map(Some)
                .map_err(|e| format!("retrato do grafo ilegível: {e}")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }

    /// Grava (temporário + troca, para quem lê nunca pegar meio arquivo).
    pub fn gravar(&self, caminho: &Path) -> Result<(), String> {
        if let Some(d) = caminho.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        // Único por chamada: duas leituras ao mesmo tempo (mesmo processo) não dividem o temporário.
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let tmp = caminho.with_extension(format!("json.{}.{n}.tmp", std::process::id()));
        std::fs::write(&tmp, serde_json::to_vec(self).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, caminho).map_err(|e| e.to_string())
    }
}

/// Compara o índice guardado com o grafo de agora.
pub fn comparar(indice: &GrafoCodigo, atual: &GrafoCodigo) -> Vec<Achado> {
    comparar_retrato(&Retrato::de(indice), atual)
}

/// Compara um [`Retrato`] guardado com o grafo de agora.
pub fn comparar_retrato(indice: &Retrato, atual: &GrafoCodigo) -> Vec<Achado> {
    comparar_retratos(indice, &Retrato::de(atual))
}

/// Compara dois [`Retrato`]s: o guardado e o de agora.
pub fn comparar_retratos(indice: &Retrato, atual: &Retrato) -> Vec<Achado> {
    // Leitor novo acha símbolos que o antigo não achava: isso não é mudança no código.
    if indice.leitor != atual.leitor {
        return Vec::new();
    }
    let antes: BTreeMap<&str, BTreeSet<&str>> = indice
        .arquivos
        .iter()
        .map(|(a, s)| (a.as_str(), s.iter().map(String::as_str).collect()))
        .collect();
    let agora: BTreeMap<&str, BTreeSet<&str>> = atual
        .arquivos
        .iter()
        .map(|(a, s)| (a.as_str(), s.iter().map(String::as_str).collect()))
        .collect();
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

    #[test]
    fn retrato_gravado_compara_igual_ao_grafo() {
        let antes = g(&[
            ("src/a.rs", "fn um() {}\nfn dois() {}\n"),
            ("src/b.rs", "fn tres() {}\n"),
        ]);
        let depois = g(&[("src/novo.rs", "fn um() {}\nfn dois() {}\n")]);
        let d = tempfile::tempdir().unwrap();
        let c = d.path().join("r/retrato.json");
        assert_eq!(Retrato::ler(&c).unwrap(), None);
        Retrato::de(&antes).gravar(&c).unwrap();
        let lido = Retrato::ler(&c).unwrap().unwrap();
        assert_eq!(comparar_retrato(&lido, &depois), comparar(&antes, &depois));
        std::fs::write(&c, "{").unwrap();
        assert!(Retrato::ler(&c).is_err());
    }
}
