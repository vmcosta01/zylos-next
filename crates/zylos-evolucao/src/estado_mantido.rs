//! F71 — Medidas de um caso de edição num artefato intermediário: preservação exata, churn, contaminação e consistência entre artefatos.
//!
//! Mede o harness, não o acerto de um modelo: compara `antes` e `depois` de
//! uma edição e verifica se o que não deveria mudar ficou intacto, se o
//! ramo editado não vazou para os irmãos e se os artefatos continuam
//! citando os mesmos trechos.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use crate::erro::{ErroEvolucao, Resultado};

/// Artefatos de um caso: nome -> conteúdo.
pub type Artefatos = BTreeMap<String, String>;

/// Um caso de edição: estado antes e depois, o artefato editado de
/// propósito, as dependências, as marcas do ramo editado e as citações
/// que os dois artefatos têm de manter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CasoEdicao {
    /// Identificador do caso.
    pub id: String,
    /// Artefatos antes da edição.
    pub antes: Artefatos,
    /// Artefatos depois da edição.
    pub depois: Artefatos,
    /// Artefato editado de propósito.
    pub editado: String,
    /// Nome -> de quem depende.
    pub depende_de: BTreeMap<String, Vec<String>>,
    /// Marcas do ramo editado que não podem aparecer fora dele.
    pub marcas: Vec<String>,
    /// (artefato, artefato, trecho que os dois têm de citar).
    pub citacoes: Vec<(String, String, String)>,
}

/// As quatro medidas de um caso, todas em 0..=1.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Medidas {
    /// Fração dos artefatos de fora do ramo idênticos byte a byte.
    pub preserva: f64,
    /// Linhas mudadas fora do ramo, sobre as linhas de antes e de depois.
    pub churn: f64,
    /// Fração dos artefatos de fora que ganharam uma marca nova.
    pub contaminacao: f64,
    /// Fração das citações mantidas nos dois artefatos.
    pub consistencia: f64,
}

/// O editado e todos os descendentes, seguindo `depende_de` ao contrário.
/// Tolera ciclos: cada nome entra uma única vez.
pub fn afetados(c: &CasoEdicao) -> BTreeSet<String> {
    let mut resultado: BTreeSet<String> = BTreeSet::new();
    let mut pilha: Vec<String> = vec![c.editado.clone()];
    while let Some(nome) = pilha.pop() {
        if !resultado.insert(nome.clone()) {
            continue;
        }
        for (dependente, dependencias) in &c.depende_de {
            if dependencias.iter().any(|d| d == &nome) {
                pilha.push(dependente.clone());
            }
        }
    }
    resultado
}

/// Mede um caso: preservação, churn, contaminação e consistência.
pub fn medir(c: &CasoEdicao) -> Medidas {
    let ramo = afetados(c);
    let chaves: BTreeSet<&String> = c.antes.keys().chain(c.depois.keys()).collect();
    let fora: Vec<&String> = chaves
        .into_iter()
        .filter(|nome| !ramo.contains(*nome))
        .collect();
    Medidas {
        preserva: medir_preserva(c, &fora),
        churn: medir_churn(c, &fora),
        contaminacao: medir_contaminacao(c, &fora),
        consistencia: medir_consistencia(c),
    }
}

fn medir_preserva(c: &CasoEdicao, fora: &[&String]) -> f64 {
    if fora.is_empty() {
        return 1.0;
    }
    let iguais = fora
        .iter()
        .filter(|nome| c.antes.get(nome.as_str()) == c.depois.get(nome.as_str()))
        .count();
    iguais as f64 / fora.len() as f64
}

fn medir_churn(c: &CasoEdicao, fora: &[&String]) -> f64 {
    let mut mudadas: u64 = 0;
    let mut total: u64 = 0;
    for nome in fora {
        let antes = c.antes.get(nome.as_str()).map_or("", |t| t.as_str());
        let depois = c.depois.get(nome.as_str()).map_or("", |t| t.as_str());
        let (removidas, acrescentadas) = linhas_mudadas(antes, depois);
        mudadas += removidas + acrescentadas;
        total += (antes.lines().count() + depois.lines().count()) as u64;
    }
    if total == 0 {
        return 0.0;
    }
    mudadas as f64 / total as f64
}

/// (removidas, acrescentadas) entre dois textos, como multiconjunto de
/// linhas: o que sobra de um lado é o que mudou.
fn linhas_mudadas(antes: &str, depois: &str) -> (u64, u64) {
    let mut contagem: HashMap<&str, i64> = HashMap::new();
    for linha in antes.lines() {
        *contagem.entry(linha).or_insert(0) += 1;
    }
    for linha in depois.lines() {
        *contagem.entry(linha).or_insert(0) -= 1;
    }
    let mut removidas: u64 = 0;
    let mut acrescentadas: u64 = 0;
    for saldo in contagem.values() {
        if *saldo > 0 {
            removidas += *saldo as u64;
        } else if *saldo < 0 {
            acrescentadas += (-*saldo) as u64;
        }
    }
    (removidas, acrescentadas)
}

fn medir_contaminacao(c: &CasoEdicao, fora: &[&String]) -> f64 {
    if fora.is_empty() {
        return 0.0;
    }
    let contaminados = fora
        .iter()
        .filter(|nome| {
            let antes = c.antes.get(nome.as_str()).map_or("", |t| t.as_str());
            let depois = c.depois.get(nome.as_str()).map_or("", |t| t.as_str());
            c.marcas.iter().any(|marca| {
                !marca.is_empty()
                    && !antes.contains(marca.as_str())
                    && depois.contains(marca.as_str())
            })
        })
        .count();
    contaminados as f64 / fora.len() as f64
}

fn medir_consistencia(c: &CasoEdicao) -> f64 {
    if c.citacoes.is_empty() {
        return 1.0;
    }
    let mantidas = c
        .citacoes
        .iter()
        .filter(|(a, b, trecho)| {
            c.depois.get(a).is_some_and(|t| t.contains(trecho.as_str()))
                && c.depois.get(b).is_some_and(|t| t.contains(trecho.as_str()))
        })
        .count();
    mantidas as f64 / c.citacoes.len() as f64
}

/// Resumo de vários casos: quantos e a média simples das medidas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resumo {
    /// Quantidade de casos resumidos.
    pub casos: usize,
    /// Média simples das medidas, ou `None` sem casos.
    pub media: Option<Medidas>,
}

/// Resume os casos com a média simples de cada medida.
pub fn resumir(casos: &[CasoEdicao]) -> Resumo {
    if casos.is_empty() {
        return Resumo {
            casos: 0,
            media: None,
        };
    }
    let mut soma = Medidas {
        preserva: 0.0,
        churn: 0.0,
        contaminacao: 0.0,
        consistencia: 0.0,
    };
    for caso in casos {
        let m = medir(caso);
        soma.preserva += m.preserva;
        soma.churn += m.churn;
        soma.contaminacao += m.contaminacao;
        soma.consistencia += m.consistencia;
    }
    let n = casos.len() as f64;
    Resumo {
        casos: casos.len(),
        media: Some(Medidas {
            preserva: soma.preserva / n,
            churn: soma.churn / n,
            contaminacao: soma.contaminacao / n,
            consistencia: soma.consistencia / n,
        }),
    }
}

fn caminho_resumo(pasta: &Path) -> PathBuf {
    pasta.join("estado-mantido.json")
}

/// Guarda o último resumo, que o painel do cockpit mostra.
pub fn guardar_resumo(pasta: &Path, r: &Resumo) -> Resultado<()> {
    let texto = serde_json::to_string_pretty(r).map_err(|e| ErroEvolucao::json(pasta, e))?;
    std::fs::create_dir_all(pasta).map_err(|e| ErroEvolucao::io(pasta, e))?;
    std::fs::write(caminho_resumo(pasta), texto).map_err(|e| ErroEvolucao::io(pasta, e))
}

/// O último resumo guardado; sem arquivo, ou com ele estragado, `None`.
pub fn ultimo_resumo(pasta: &Path) -> Option<Resumo> {
    let texto = std::fs::read_to_string(caminho_resumo(pasta)).ok()?;
    serde_json::from_str(&texto).ok()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn resumo_guardado_volta_igual() {
        let pasta = std::env::temp_dir().join(format!("zylos-mantido-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&pasta);
        assert_eq!(ultimo_resumo(&pasta), None);
        let r = resumir(&[caso_isolado()]);
        guardar_resumo(&pasta, &r).unwrap();
        assert_eq!(ultimo_resumo(&pasta), Some(r));
        let _ = std::fs::remove_dir_all(&pasta);
    }

    fn artefatos(pares: &[(&str, &str)]) -> Artefatos {
        pares
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    fn caso_isolado() -> CasoEdicao {
        CasoEdicao {
            id: "isolado".to_string(),
            antes: artefatos(&[
                ("a", "linha um\nlinha dois\n"),
                ("b", "linha um\nlinha dois\n"),
                ("c", "linha um\nlinha dois\n"),
            ]),
            depois: artefatos(&[
                ("a", "linha um\nlinha dois\n"),
                ("b", "linha um\nlinha dois\n"),
                ("c", "linha um\nlinha dois\n"),
            ]),
            editado: "a".to_string(),
            depende_de: BTreeMap::from([("b".to_string(), vec!["a".to_string()])]),
            marcas: vec!["NOVA".to_string()],
            citacoes: vec![("a".to_string(), "b".to_string(), "linha um".to_string())],
        }
    }

    #[test]
    fn criado_fora_do_ramo_conta_na_preservacao() {
        let mut caso = caso_isolado();
        caso.depois
            .insert("novo".to_string(), "linha um\n".to_string());
        caso.depois
            .insert("a".to_string(), "linha um\nlinha nova\n".to_string());
        let m = medir(&caso);
        assert_eq!(m.preserva, 0.5);
        assert!(m.churn > 0.0);
    }

    #[test]
    fn isolamento_certo() {
        let m = medir(&caso_isolado());
        assert_eq!(m.preserva, 1.0);
        assert_eq!(m.churn, 0.0);
        assert_eq!(m.contaminacao, 0.0);
        assert_eq!(m.consistencia, 1.0);
    }

    #[test]
    fn quebra_de_isolamento() {
        let mut c = caso_isolado();
        c.depois
            .insert("c".to_string(), "linha um\nlinha dois\nNOVA\n".to_string());
        let m = medir(&c);
        assert!(m.preserva < 1.0);
        assert!(m.contaminacao > 0.0);
        assert_eq!(m.preserva, 0.0);
        assert_eq!(m.contaminacao, 1.0);
    }

    #[test]
    fn descendente_mudado_nao_conta_contra() {
        let mut c = caso_isolado();
        c.depois.insert("b".to_string(), "mudou tudo\n".to_string());
        let m = medir(&c);
        assert_eq!(m.preserva, 1.0);
        assert_eq!(m.churn, 0.0);
        assert_eq!(m.contaminacao, 0.0);
    }

    #[test]
    fn afetados_toleram_ciclo() {
        let mut c = caso_isolado();
        c.depende_de.insert("a".to_string(), vec!["b".to_string()]);
        let esperado: BTreeSet<String> = ["a".to_string(), "b".to_string()].into_iter().collect();
        assert_eq!(afetados(&c), esperado);
    }

    #[test]
    fn churn_conta_linhas_mudadas() {
        let mut c = caso_isolado();
        c.depois
            .insert("c".to_string(), "linha um\nlinha tres\n".to_string());
        let m = medir(&c);
        assert_eq!(m.preserva, 0.0);
        assert_eq!(m.churn, 0.5);
    }

    #[test]
    fn artefato_sumido_nao_preservado() {
        let mut c = caso_isolado();
        c.depois.remove("c");
        let m = medir(&c);
        assert_eq!(m.preserva, 0.0);
        assert_eq!(m.churn, 1.0);
    }

    #[test]
    fn sem_fora_do_ramo_preserva_um() {
        let mut c = caso_isolado();
        c.depende_de.insert("c".to_string(), vec!["a".to_string()]);
        let m = medir(&c);
        assert_eq!(m.preserva, 1.0);
        assert_eq!(m.churn, 0.0);
        assert_eq!(m.contaminacao, 0.0);
    }

    #[test]
    fn consistencia_exige_os_dois() {
        let mut c = caso_isolado();
        c.depois
            .insert("b".to_string(), "sem citacao\n".to_string());
        let m = medir(&c);
        assert_eq!(m.consistencia, 0.0);
    }

    #[test]
    fn resumir_sem_casos() {
        let r = resumir(&[]);
        assert_eq!(r.casos, 0);
        assert_eq!(r.media, None);
    }

    #[test]
    fn resumir_media_simples() {
        let mut quebrado = caso_isolado();
        quebrado
            .depois
            .insert("c".to_string(), "linha um\nlinha dois\nNOVA\n".to_string());
        let r = resumir(&[caso_isolado(), quebrado]);
        assert_eq!(r.casos, 2);
        let media = r.media.expect("media presente");
        assert_eq!(media.preserva, 0.5);
        assert_eq!(media.contaminacao, 0.5);
        assert_eq!(media.consistencia, 1.0);
    }
}
