//! Trilha D, PR 1: as duas travas que vêm antes de o zylos mexer no próprio código.
//!
//! - **O6, selo do separado.** O conjunto separado (`~/.zylos/evolucao/heldout`) só pode mudar
//!   pelo minerador. Cada gravação dele refaz o selo (`estado/heldout.selo`, sha256 dos nomes e
//!   conteúdos). Antes de qualquer avaliação, [`conferir_selo`] recalcula e recusa se não bate:
//!   um arquivo trocado à mão (ou por um agente) para "passar" no separado é pego antes de rodar.
//! - **O2, teste existente editado.** Uma mudança de código que altera ou apaga um teste que já
//!   existia nunca entra em aprovação em lote: [`revisao_exigida`] devolve
//!   [`Revisao::Isolada`] com os arquivos, e quem monta o PR tem de pedir essa revisão à parte.
//!   Teste novo é bem-vindo e não muda nada.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::evolucao::Pastas;

/// Onde mora o selo do separado.
pub fn caminho_do_selo(p: &Pastas) -> PathBuf {
    p.estado.join("heldout.selo")
}

/// sha256 (hex) dos arquivos `*.json` do separado, em ordem de nome. Pasta que não existe =
/// selo do conjunto vazio.
pub fn calcular_selo(pasta: &Path) -> Result<String, String> {
    let mut h = Sha256::new();
    if pasta.is_dir() {
        let mut arquivos: Vec<PathBuf> = std::fs::read_dir(pasta)
            .map_err(|e| format!("{}: {e}", pasta.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect();
        arquivos.sort();
        for a in arquivos {
            let nome = a.file_name().map(|n| n.to_string_lossy().into_owned());
            let bytes = std::fs::read(&a).map_err(|e| format!("{}: {e}", a.display()))?;
            h.update(nome.unwrap_or_default().as_bytes());
            h.update([0]);
            h.update((bytes.len() as u64).to_le_bytes());
            h.update(&bytes);
        }
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Refaz o selo depois de uma gravação legítima (o minerador).
pub fn selar(p: &Pastas) -> Result<String, String> {
    let s = calcular_selo(&p.heldout())?;
    std::fs::create_dir_all(&p.estado).map_err(|e| format!("{}: {e}", p.estado.display()))?;
    let c = caminho_do_selo(p);
    std::fs::write(&c, &s).map_err(|e| format!("{}: {e}", c.display()))?;
    Ok(s)
}

/// Confere o selo antes de avaliar. Sem selo gravado e sem separado = primeira vez, ok.
/// Sem selo mas com casos no separado = alguém pôs casos fora do minerador: recusa.
pub fn conferir_selo(p: &Pastas) -> Result<(), String> {
    let atual = calcular_selo(&p.heldout())?;
    match std::fs::read_to_string(caminho_do_selo(p)) {
        Ok(gravado) if gravado.trim() == atual => Ok(()),
        Ok(_) => Err(
            "o conjunto separado (heldout) mudou fora do minerador: avaliação recusada até \
             alguém conferir"
                .into(),
        ),
        Err(_) if atual == calcular_selo(Path::new("/não/existe"))? => Ok(()),
        Err(_) => Err("o conjunto separado (heldout) tem casos mas não tem selo".into()),
    }
}

/// O que aconteceu com um arquivo numa mudança.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Alteracao {
    Novo,
    Modificado,
    Apagado,
    Renomeado,
}

/// Um arquivo do diff.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArquivoMudado {
    pub caminho: String,
    pub alteracao: Alteracao,
}

/// `true` se o caminho é de teste: pasta `tests/`, `testes.rs`/`tests.rs`, arquivo
/// `*_test(s).rs`, casos da 34.2 (`regressao/casos/`) ou o separado/conhecidos da evolução.
pub fn e_teste(caminho: &str) -> bool {
    let c = caminho.replace('\\', "/");
    let nome = c.rsplit('/').next().unwrap_or(&c);
    c.starts_with("tests/")
        || c.contains("/tests/")
        || c.starts_with("regressao/casos/")
        || c.contains("/regressao/casos/")
        || c.contains("evolucao/heldout/")
        || c.contains("evolucao/casos/")
        || matches!(nome, "testes.rs" | "tests.rs")
        || nome.ends_with("_test.rs")
        || nome.ends_with("_tests.rs")
}

/// A revisão que uma mudança exige.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Revisao {
    /// Pode entrar com as outras (ainda com o "sim" do Victor).
    Normal,
    /// Mexe em teste que já existia: revisão à parte, nunca em lote.
    Isolada { testes: Vec<String> },
}

impl Revisao {
    pub fn aceita_lote(&self) -> bool {
        matches!(self, Revisao::Normal)
    }
}

/// O2: teste existente modificado, apagado ou renomeado exige revisão isolada.
pub fn revisao_exigida(diff: &[ArquivoMudado]) -> Revisao {
    let mut testes: Vec<String> = diff
        .iter()
        .filter(|a| a.alteracao != Alteracao::Novo && e_teste(&a.caminho))
        .map(|a| a.caminho.clone())
        .collect();
    testes.sort();
    testes.dedup();
    if testes.is_empty() {
        Revisao::Normal
    } else {
        Revisao::Isolada { testes }
    }
}

/// Lê a saída de `git diff --name-status` (`M\tcaminho`, `A\t...`, `D\t...`, `R100\tde\tpara`).
pub fn diff_de_name_status(texto: &str) -> Vec<ArquivoMudado> {
    texto
        .lines()
        .filter_map(|l| {
            let mut partes = l.split('\t');
            let st = partes.next()?.trim();
            let primeiro = partes.next()?.trim().to_string();
            let (alteracao, caminho) = match st.chars().next()? {
                'A' => (Alteracao::Novo, primeiro),
                'M' | 'T' => (Alteracao::Modificado, primeiro),
                'D' => (Alteracao::Apagado, primeiro),
                // No renomeado conta o caminho antigo: o teste que existia foi mexido.
                'R' | 'C' => (Alteracao::Renomeado, primeiro),
                _ => return None,
            };
            Some(ArquivoMudado { caminho, alteracao })
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn reconhece_testes() {
        for t in [
            "crates/zylos-evolucao/tests/portao.rs",
            "crates/zylos-regressao/src/testes.rs",
            "apps/zylos-gateway/src/tests.rs",
            "crates/x/src/coisa_test.rs",
            "regressao/casos/0001-rm-rf-casa.json",
            "tests/e2e.rs",
        ] {
            assert!(e_teste(t), "{t}");
        }
        for n in [
            "crates/zylos-evolucao/src/portao.rs",
            "docs/TRACKRECORD.md",
            "src/testemunha.rs",
        ] {
            assert!(!e_teste(n), "{n}");
        }
    }

    #[test]
    fn teste_editado_exige_revisao_isolada_e_novo_nao() {
        let diff = diff_de_name_status(
            "M\tcrates/a/src/lib.rs\nA\tcrates/a/tests/novo.rs\nM\tcrates/a/tests/velho.rs\n\
             D\tregressao/casos/0003.json\nR087\tcrates/b/src/testes.rs\tcrates/b/src/t2.rs\n",
        );
        assert_eq!(diff.len(), 5);
        let r = revisao_exigida(&diff);
        assert!(!r.aceita_lote());
        assert_eq!(
            r,
            Revisao::Isolada {
                testes: vec![
                    "crates/a/tests/velho.rs".into(),
                    "crates/b/src/testes.rs".into(),
                    "regressao/casos/0003.json".into(),
                ]
            }
        );
        let so_novo = diff_de_name_status("A\tcrates/a/tests/novo.rs\nM\tcrates/a/src/lib.rs\n");
        assert_eq!(revisao_exigida(&so_novo), Revisao::Normal);
    }
}
