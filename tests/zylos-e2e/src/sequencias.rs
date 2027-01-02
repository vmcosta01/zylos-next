//! Tarefas em sequência no mesmo projeto (104.5), em `docs/benchmarks/sequencias`. Cada tarefa
//! parte do que o bot deixou na anterior, e os testes de todos os passos rodam de novo. Ideia do
//! SWE-Chain: um passo resolvido que quebra o de antes não é avanço.
//!
//! Cada pasta tem os quatro pedidos (`sequencia.json`), os testes de cada passo, que o bot nunca
//! vê, e uma solução que passa em todos.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result};
use serde::Deserialize;

use crate::bugs::copiar;

/// Código do bot que trava conta como teste que falhou.
const TEMPO_DO_TESTE: Duration = Duration::from_secs(20);

#[derive(Debug, Deserialize)]
pub struct Sequencia {
    /// O arquivo que os testes importam.
    pub modulo: String,
    pub pedidos: Vec<String>,
    #[serde(skip)]
    pub nome: String,
    #[serde(skip)]
    pasta: PathBuf,
}

/// O que um passo mudou.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Placar {
    /// Testes do passo que passam, e quantos são.
    pub resolvidos: usize,
    pub do_passo: usize,
    /// Testes de passos anteriores que passavam: os que falham agora e os que seguem passando.
    pub quebrados: usize,
    pub preservados: usize,
}

/// Se cada teste (`teste_1.Teste1.test_x`) passa.
pub type Resultados = BTreeMap<String, bool>;

pub fn contar(antes: &Resultados, agora: &Resultados) -> Placar {
    let mut p = Placar::default();
    for (teste, passa) in agora {
        match (antes.get(teste), passa) {
            (None, _) => {
                p.do_passo += 1;
                p.resolvidos += usize::from(*passa);
            }
            (Some(true), false) => p.quebrados += 1,
            (Some(true), true) => p.preservados += 1,
            (Some(false), _) => {}
        }
    }
    p
}

/// As sequências, por ordem de nome.
pub fn carregar() -> Result<Vec<Sequencia>> {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/benchmarks/sequencias");
    let mut v = Vec::new();
    for item in std::fs::read_dir(raiz)? {
        let pasta = item?.path();
        if pasta.is_dir() {
            let texto = std::fs::read_to_string(pasta.join("sequencia.json"))?;
            let mut s: Sequencia = serde_json::from_str(&texto)?;
            s.nome = pasta
                .file_name()
                .context("pasta sem nome")?
                .to_string_lossy()
                .into_owned();
            s.pasta = pasta;
            v.push(s);
        }
    }
    v.sort_by(|a, b| a.nome.cmp(&b.nome));
    Ok(v)
}

impl Sequencia {
    /// Roda os testes dos passos 1 a `ate` numa cópia de `projeto`, um por vez.
    pub async fn testar(&self, python: &str, projeto: &Path, ate: usize) -> Result<Resultados> {
        let copia = tempfile::tempdir()?;
        copiar(projeto, copia.path());
        let mut testes = Vec::new();
        for n in 1..=ate {
            let arquivo = format!("teste_{n}.py");
            let texto = std::fs::read_to_string(self.pasta.join(&arquivo))?;
            std::fs::write(copia.path().join(&arquivo), &texto)?;
            let nomes = texto
                .lines()
                .filter_map(|l| l.trim().strip_prefix("def test_")?.split('(').next());
            testes.extend(nomes.map(|t| format!("teste_{n}.Teste{n}.test_{t}")));
        }
        let mut r = Resultados::new();
        for teste in testes {
            let saida = tokio::process::Command::new(python)
                .current_dir(copia.path())
                .args(["-B", "-m", "unittest", &teste])
                .kill_on_drop(true)
                .output();
            let passou = match tokio::time::timeout(TEMPO_DO_TESTE, saida).await {
                Ok(s) => s?.status.success(),
                Err(_) => false,
            };
            r.insert(teste, passou);
        }
        Ok(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_solucao_passa_em_tudo_e_o_projeto_vazio_em_nada() {
        let Some(python) = crate::bugs::python() else {
            eprintln!("sem Python 3.9+: pulado");
            return;
        };
        let todas = carregar().unwrap();
        assert_eq!(todas.len(), 5);
        for s in todas {
            assert_eq!(s.pedidos.len(), 4, "{}", s.nome);
            let projeto = tempfile::tempdir().unwrap();
            let vazio = s.testar(python, projeto.path(), 1).await.unwrap();
            assert!(vazio.len() >= 3 && vazio.values().all(|p| !p), "{}", s.nome);
            std::fs::copy(s.pasta.join("solucao.py"), projeto.path().join(&s.modulo)).unwrap();
            let r = s.testar(python, projeto.path(), 4).await.unwrap();
            assert!(r.len() >= 12 && r.values().all(|p| *p), "{}: {r:?}", s.nome);
        }
    }

    #[test]
    fn conta_resolvidos_quebrados_e_preservados() {
        let r = |v: &[(&str, bool)]| v.iter().map(|(n, p)| ((*n).to_string(), *p)).collect();
        let antes = r(&[("a", true), ("b", true), ("c", false), ("d", false)]);
        let agora = r(&[
            ("a", true),
            ("b", false),
            ("c", true),
            ("d", false),
            ("e", true),
            ("f", false),
        ]);
        let p = contar(&antes, &agora);
        assert_eq!((p.resolvidos, p.do_passo), (1, 2));
        // O que já falhava não conta como quebrado, nem como preservado quando volta.
        assert_eq!((p.quebrados, p.preservados), (1, 1));
    }
}
