//! Planilhas guardadas numa pasta, com versões.
//!
//! `<pasta>/<nome>.xlsx` é a versão atual; antes de cada gravação a anterior vai para
//! `<pasta>/.versoes/<nome>/<n>.xlsx`. Desfazer põe a última de volta (e a apaga), então uma
//! escrita do agente, por maior que seja, sai de uma vez. Guarda no máximo 50 versões.

use std::path::{Path, PathBuf};

use crate::{Erro, Planilha};

const MAX_VERSOES: usize = 50;

pub struct Loja {
    pasta: PathBuf,
}

/// Nome de arquivo seguro: letras, dígitos, `-` e `_` (o resto vira `-`), até 64, em
/// minúsculas (no Windows `Orc.xlsx` e `orc.xlsx` são o mesmo arquivo).
pub fn nome_seguro(nome: &str) -> Result<String, Erro> {
    let s: String = nome
        .trim()
        .to_lowercase()
        .trim_end_matches(".xlsx")
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .take(64)
        .collect();
    let s = s.trim_matches('-').to_string();
    if s.is_empty() {
        return Err(Erro::Motor("nome de planilha vazio".into()));
    }
    Ok(s)
}

impl Loja {
    pub fn nova(pasta: impl Into<PathBuf>) -> Self {
        Loja {
            pasta: pasta.into(),
        }
    }

    pub fn caminho(&self, nome: &str) -> Result<PathBuf, Erro> {
        Ok(self.pasta.join(format!("{}.xlsx", nome_seguro(nome)?)))
    }

    fn pasta_versoes(&self, nome: &str) -> Result<PathBuf, Erro> {
        Ok(self.pasta.join(".versoes").join(nome_seguro(nome)?))
    }

    pub fn existe(&self, nome: &str) -> bool {
        self.caminho(nome).is_ok_and(|c| c.is_file())
    }

    pub fn abrir(&self, nome: &str) -> Result<Planilha, Erro> {
        let c = self.caminho(nome)?;
        Planilha::de_xlsx(&std::fs::read(&c)?, &nome_seguro(nome)?)
    }

    /// Números das versões guardadas, em ordem.
    pub fn versoes(&self, nome: &str) -> Result<Vec<u32>, Erro> {
        let p = self.pasta_versoes(nome)?;
        let mut v: Vec<u32> = match std::fs::read_dir(&p) {
            Ok(it) => it
                .filter_map(|e| e.ok())
                .filter_map(|e| e.file_name().to_str()?.strip_suffix(".xlsx")?.parse().ok())
                .collect(),
            Err(_) => Vec::new(),
        };
        v.sort_unstable();
        Ok(v)
    }

    /// Grava; a versão atual (se houver) vira uma versão guardada antes.
    pub fn guardar(&self, nome: &str, p: &Planilha) -> Result<(), Erro> {
        let c = self.caminho(nome)?;
        std::fs::create_dir_all(&self.pasta)?;
        let bytes = p.para_xlsx()?;
        if c.is_file() {
            let pv = self.pasta_versoes(nome)?;
            std::fs::create_dir_all(&pv)?;
            let v = self.versoes(nome)?;
            let prox = v.last().map_or(1, |n| n + 1);
            std::fs::copy(&c, pv.join(format!("{prox}.xlsx")))?;
            for velha in v.iter().take((v.len() + 1).saturating_sub(MAX_VERSOES)) {
                let _ = std::fs::remove_file(pv.join(format!("{velha}.xlsx")));
            }
        }
        escrever_inteiro(&c, &bytes)
    }

    /// Volta para a última versão guardada. `false` se não há o que desfazer.
    pub fn desfazer(&self, nome: &str) -> Result<bool, Erro> {
        let Some(n) = self.versoes(nome)?.last().copied() else {
            return Ok(false);
        };
        let v = self.pasta_versoes(nome)?.join(format!("{n}.xlsx"));
        escrever_inteiro(&self.caminho(nome)?, &std::fs::read(&v)?)?;
        std::fs::remove_file(v)?;
        Ok(true)
    }

    /// Volta para uma versão escolhida (a atual vira versão, então dá para desfazer a volta).
    pub fn voltar(&self, nome: &str, versao: u32) -> Result<(), Erro> {
        let v = self.pasta_versoes(nome)?.join(format!("{versao}.xlsx"));
        let p = Planilha::de_xlsx(&std::fs::read(&v)?, &nome_seguro(nome)?)?;
        self.guardar(nome, &p)
    }
}

/// Grava em temporário e troca, para não deixar meio arquivo.
fn escrever_inteiro(c: &Path, bytes: &[u8]) -> Result<(), Erro> {
    let tmp = c.with_extension("xlsx.tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, c)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valor(l: &Loja, ref_: &str) -> String {
        l.abrir("orc").unwrap().ler(ref_, 1).unwrap().celulas[0][0]
            .valor
            .clone()
    }

    #[test]
    fn desfazer_tira_a_escrita_inteira() {
        let d = tempfile::tempdir().unwrap();
        let l = Loja::nova(d.path().join("planilhas"));
        let mut p = Planilha::nova("orc").unwrap();
        p.escrever(&[("A1".into(), "1".into())]).unwrap();
        l.guardar("orc", &p).unwrap();
        // "Escrita do agente": várias células de uma vez.
        let mut p = l.abrir("orc").unwrap();
        p.escrever(&[
            ("A1".into(), "5".into()),
            ("A2".into(), "=A1*2".into()),
            ("B1".into(), "x".into()),
        ])
        .unwrap();
        l.guardar("orc", &p).unwrap();
        assert_eq!(valor(&l, "A2"), "10");
        assert_eq!(l.versoes("orc").unwrap(), [1]);
        assert!(l.desfazer("orc").unwrap());
        assert_eq!(
            (valor(&l, "A1"), valor(&l, "A2"), valor(&l, "B1")),
            ("1".into(), "".into(), "".into())
        );
        assert!(!l.desfazer("orc").unwrap());
        l.guardar("orc", &p).unwrap();
        assert_eq!(l.versoes("orc").unwrap(), [1]);
        l.voltar("orc", 1).unwrap();
        assert_eq!(valor(&l, "A1"), "1");
    }

    #[test]
    fn nomes_seguros_e_limite_de_versoes() {
        assert_eq!(
            nome_seguro("../Orçamento 2027.XLSX").unwrap(),
            "orçamento-2027"
        );
        assert!(nome_seguro("///").is_err());
        let d = tempfile::tempdir().unwrap();
        let l = Loja::nova(d.path());
        let p = Planilha::nova("x").unwrap();
        for _ in 0..(MAX_VERSOES + 5) {
            l.guardar("x", &p).unwrap();
        }
        let v = l.versoes("x").unwrap();
        assert_eq!(v.len(), MAX_VERSOES);
        assert_eq!(*v.last().unwrap() as usize, MAX_VERSOES + 4);
    }
}
