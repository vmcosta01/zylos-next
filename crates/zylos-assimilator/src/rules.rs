//! Regras persistentes do porte de uma skill.
//!
//! - `RULES.md`: correções em texto que todo porte futuro desta skill precisa respeitar (vão no
//!   pedido a quem porta). Acrescentar é idempotente: a mesma regra não entra duas vezes.
//! - `known-diffs.jsonl`: diferenças aceitas de propósito, cada uma com motivo (por exemplo,
//!   mensagem de erro que cita o caminho do arquivo). O portão ignora só o que estiver aqui.
//! - `audit.jsonl`: uma linha por rodada do portão.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::diff::Mismatch;
use crate::Res;

pub const ARQ_REGRAS: &str = "RULES.md";
pub const ARQ_CONHECIDAS: &str = "known-diffs.jsonl";
pub const ARQ_AUDITORIA: &str = "audit.jsonl";

/// Uma diferença aceita. `caso` e `campo` aceitam `*`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KnownDiff {
    pub caso: String,
    pub campo: String,
    pub motivo: String,
}

impl KnownDiff {
    pub fn cobre(&self, m: &Mismatch) -> bool {
        (self.caso == "*" || self.caso == m.caso) && (self.campo == "*" || self.campo == m.campo)
    }
}

pub struct Regras {
    pasta: PathBuf,
    skill: String,
    regras: Vec<String>,
    conhecidas: Vec<KnownDiff>,
}

fn normalizar(t: &str) -> String {
    t.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

impl Regras {
    /// Lê o que já existe na pasta da skill (ou começa vazio).
    pub fn carregar(pasta: &Path, skill: &str) -> Res<Regras> {
        let mut regras = Vec::new();
        let r = pasta.join(ARQ_REGRAS);
        if r.exists() {
            for l in std::fs::read_to_string(r)?.lines() {
                if let Some(t) = l.strip_prefix("- ") {
                    regras.push(t.trim().to_string());
                }
            }
        }
        let mut conhecidas = Vec::new();
        let k = pasta.join(ARQ_CONHECIDAS);
        if k.exists() {
            for l in std::fs::read_to_string(k)?.lines() {
                if !l.trim().is_empty() {
                    conhecidas.push(serde_json::from_str(l)?);
                }
            }
        }
        Ok(Regras {
            pasta: pasta.to_path_buf(),
            skill: skill.into(),
            regras,
            conhecidas,
        })
    }

    pub fn regras(&self) -> &[String] {
        &self.regras
    }

    pub fn conhecidas(&self) -> &[KnownDiff] {
        &self.conhecidas
    }

    /// Acrescenta uma regra. Devolve `false` se ela já existia.
    pub fn adicionar(&mut self, texto: &str) -> Res<bool> {
        let t = texto.trim();
        if t.is_empty() || self.regras.iter().any(|r| normalizar(r) == normalizar(t)) {
            return Ok(false);
        }
        self.regras.push(t.to_string());
        std::fs::create_dir_all(&self.pasta)?;
        let mut s = format!(
            "# Regras do porte de `{}`\n\nTodo porte desta skill precisa respeitar estas regras.\n\n",
            self.skill
        );
        for r in &self.regras {
            s.push_str(&format!("- {r}\n"));
        }
        std::fs::write(self.pasta.join(ARQ_REGRAS), s)?;
        Ok(true)
    }

    /// Aceita uma diferença com motivo. Sem motivo, recusa.
    pub fn aceitar_diferenca(&mut self, d: KnownDiff) -> Res<bool> {
        if d.motivo.trim().is_empty() {
            return Err(crate::ErroAssimilador::Gravacao(
                "toda diferença aceita precisa de motivo".into(),
            ));
        }
        if self.conhecidas.contains(&d) {
            return Ok(false);
        }
        std::fs::create_dir_all(&self.pasta)?;
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.pasta.join(ARQ_CONHECIDAS))?;
        writeln!(f, "{}", serde_json::to_string(&d)?)?;
        self.conhecidas.push(d);
        Ok(true)
    }
}

/// Acrescenta uma linha JSON em `audit.jsonl`.
pub fn auditar(pasta: &Path, linha: &serde_json::Value) -> Res<()> {
    std::fs::create_dir_all(pasta)?;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(pasta.join(ARQ_AUDITORIA))?;
    writeln!(f, "{}", serde_json::to_string(linha)?)?;
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn test_rules_persistem_entre_sessoes() {
        let dir = tempfile::tempdir().unwrap();
        {
            let mut r = Regras::carregar(dir.path(), "soma").unwrap();
            assert!(r.adicionar("Use i64, nunca f32").unwrap());
            assert!(!r.adicionar("  use I64,   nunca f32 ").unwrap());
            assert!(r
                .aceitar_diferenca(KnownDiff {
                    caso: "c002".into(),
                    campo: "resultado".into(),
                    motivo: "mensagem cita o caminho temporário".into(),
                })
                .unwrap());
            assert!(r
                .aceitar_diferenca(KnownDiff {
                    caso: "*".into(),
                    campo: "*".into(),
                    motivo: " ".into(),
                })
                .is_err());
        }
        let r = Regras::carregar(dir.path(), "soma").unwrap();
        assert_eq!(r.regras(), ["Use i64, nunca f32"]);
        assert_eq!(r.conhecidas().len(), 1);
        assert!(std::fs::read_to_string(dir.path().join(ARQ_REGRAS))
            .unwrap()
            .contains("soma"));
    }
}
