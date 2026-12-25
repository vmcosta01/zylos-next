//! 36.9 — checkpoint e retomada do laço de evolução.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::erro::Resultado;
use crate::portao::{Laco, Placar};

/// Checkpoint do laço para retomada entre execuções.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Checkpoint {
    /// Identificador do laço (nome de arquivo).
    pub id: String,
    /// Estado do laço no momento do checkpoint.
    pub laco: Laco,
    /// Hash do heldout usado; muda ⇒ checkpoint inválido.
    pub heldout_hash: String,
    /// Semente em hex, se houver.
    pub semente_hex: Option<String>,
    /// Placar base corrente, se já calculado.
    pub placar_base: Option<Placar>,
    /// Momento da última gravação.
    pub atualizado: chrono::DateTime<chrono::Utc>,
}

/// Pasta padrão de checkpoints: `<casa>/evolucao/laco`.
pub fn pasta_padrao(casa_zylos: &Path) -> PathBuf {
    casa_zylos.join("evolucao").join("laco")
}

/// Sanitiza o id para uso como nome de arquivo.
fn saneado(id: &str) -> String {
    id.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn caminho(pasta: &Path, id: &str) -> PathBuf {
    pasta.join(format!("{}.json", saneado(id)))
}

/// Grava o checkpoint atomicamente em `<pasta>/<id>.json`.
pub fn salvar(pasta: &Path, cp: &Checkpoint) -> Resultado<()> {
    crate::arquivo::gravar_json(&caminho(pasta, &cp.id), cp)
}

/// Carrega o checkpoint se existir e o heldout bater; hash diferente apaga e devolve `None`.
pub fn retomar(pasta: &Path, id: &str, heldout_hash_atual: &str) -> Resultado<Option<Checkpoint>> {
    let arq = caminho(pasta, id);
    match crate::arquivo::ler_json::<Checkpoint>(&arq)? {
        None => Ok(None),
        Some(cp) => {
            if cp.heldout_hash == heldout_hash_atual {
                Ok(Some(cp))
            } else {
                // Recomeça do zero: invalida e apaga.
                encerrar(pasta, id)?;
                Ok(None)
            }
        }
    }
}

/// Lista os checkpoints da pasta, ordenados por id (ignora `.json.tmp`).
pub fn listar(pasta: &Path) -> Resultado<Vec<Checkpoint>> {
    let mut cps = Vec::new();
    if !pasta.exists() {
        return Ok(cps);
    }
    for entrada in std::fs::read_dir(pasta).map_err(|e| crate::erro::ErroEvolucao::io(pasta, e))? {
        let entrada = entrada.map_err(|e| crate::erro::ErroEvolucao::io(pasta, e))?;
        let cam = entrada.path();
        if cam.extension().and_then(|e| e.to_str()) != Some("json") {
            continue; // ignora .json.tmp e outros
        }
        if let Some(cp) = crate::arquivo::ler_json::<Checkpoint>(&cam)? {
            cps.push(cp);
        }
    }
    cps.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(cps)
}

/// Apaga o checkpoint; ausente não é erro.
pub fn encerrar(pasta: &Path, id: &str) -> Resultado<()> {
    let arq = caminho(pasta, id);
    match std::fs::remove_file(&arq) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(crate::erro::ErroEvolucao::io(&arq, e)),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::BTreeSet;

    fn laco_exemplo() -> Laco {
        Laco {
            rodada: 4,
            sem_ganho: 2,
            recusados: BTreeSet::from(["r1".to_string(), "r2".to_string(), "r3".to_string()]),
            auditoria: vec!["- recusado r1".into(), "- recusado r2".into()],
            vazio: None,
        }
    }

    fn checkpoint(id: &str, hash: &str) -> Checkpoint {
        Checkpoint {
            id: id.into(),
            laco: laco_exemplo(),
            heldout_hash: hash.into(),
            semente_hex: Some("ab12".into()),
            placar_base: None,
            atualizado: chrono::Utc::now(),
        }
    }

    #[test]
    fn salvar_cair_e_retomar_preserva_estado() {
        let dir = tempfile::tempdir().unwrap();
        let pasta = dir.path();
        let cp = checkpoint("laco-1", "hash-abc");
        salvar(pasta, &cp).unwrap();

        // "cai": drop de tudo que estava em memória
        drop(cp);

        let de_volta = retomar(pasta, "laco-1", "hash-abc")
            .unwrap()
            .expect("checkpoint deve existir");
        assert_eq!(de_volta.laco.rodada, 4);
        assert_eq!(
            de_volta.laco.recusados,
            BTreeSet::from(["r1".to_string(), "r2".to_string(), "r3".to_string()])
        );
        assert_eq!(de_volta.placar_base, None);
        assert_eq!(de_volta.semente_hex, Some("ab12".into()));
    }

    #[test]
    fn hash_diferente_invalida_e_apaga() {
        let dir = tempfile::tempdir().unwrap();
        let pasta = dir.path();
        salvar(pasta, &checkpoint("laco-2", "hash-velho")).unwrap();

        let r = retomar(pasta, "laco-2", "hash-novo").unwrap();
        assert!(r.is_none(), "hash diferente recomeça do zero");
        assert!(
            !caminho(pasta, "laco-2").exists(),
            "arquivo inválido deve ser apagado"
        );
    }

    #[test]
    fn listar_acha_dois_lacos_ordenados() {
        let dir = tempfile::tempdir().unwrap();
        let pasta = dir.path();
        salvar(pasta, &checkpoint("ze", "h")).unwrap();
        salvar(pasta, &checkpoint("alpha", "h")).unwrap();
        // arquivo temporário deve ser ignorado
        std::fs::write(pasta.join("beta.json.tmp"), b"lixo").unwrap();

        let cps = listar(pasta).unwrap();
        assert_eq!(cps.len(), 2);
        assert_eq!(cps[0].id, "alpha");
        assert_eq!(cps[1].id, "ze");
    }
}
