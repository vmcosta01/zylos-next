//! Entrega de código por `git bundle` verificado (F46.8).
//!
//! O subagente (ou outro processo) exporta um pacote com `base..cabeca` e um marcador JSON
//! com o caminho, o SHA-256 do arquivo, a base e a cabeça. O pai só importa depois de conferir
//! o SHA-256, o marcador, a validade do bundle (`git bundle verify`, com `transfer.fsckObjects`
//! ligado no fetch), que o que chegou resolve exatamente a cabeça do marcador, e que o ramo
//! local atual é avanço rápido (é a base ou ancestral da cabeça). A ref local muda com
//! `update-ref` com valor antigo, sem checkout.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::worktree::{git, nome_seguro};

/// Pacote exportado e o marcador que o descreve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pacote {
    /// Arquivo do bundle.
    pub caminho: PathBuf,
    /// SHA-256 do arquivo do bundle, em hexadecimal.
    pub sha256: String,
    /// Commit base (exclusivo) do intervalo exportado.
    pub base: String,
    /// Commit de cabeça (inclusivo) do intervalo exportado.
    pub cabeca: String,
}

/// Por que a importação foi recusada.
#[derive(Debug, thiserror::Error)]
pub enum ErroPacote {
    #[error("o sha256 do pacote não bate")]
    ShaDiferente,
    #[error("o marcador do pacote não bate")]
    MarcadorDiferente,
    #[error("pacote inválido: {0}")]
    BundleInvalido(String),
    #[error("o ramo local não é avanço rápido da cabeça")]
    NaoEAvancoRapido,
    #[error("git: {0}")]
    Git(String),
}

/// Onde a exportação põe a ref temporária que o bundle leva.
const REF_EXPORTAR: &str = "refs/zylos/exportar";

/// SHA-256 de um arquivo, em hexadecimal.
fn sha_do_arquivo(p: &Path) -> Result<String, String> {
    let bytes = std::fs::read(p).map_err(|e| format!("não leu {}: {e}", p.display()))?;
    let mut h = Sha256::new();
    h.update(&bytes);
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Caminho do marcador que acompanha o bundle.
fn marcador_de(pacote: &Path) -> PathBuf {
    PathBuf::from(format!("{}.marcador.json", pacote.to_string_lossy()))
}

/// Exporta `base..cabeca` para `destino`, verifica o bundle e grava o marcador.
pub fn exportar(repo: &Path, base: &str, cabeca: &str, destino: &Path) -> Result<Pacote, String> {
    let b = git(repo, &["rev-parse", "--verify", base])?;
    let c = git(repo, &["rev-parse", "--verify", cabeca])?;
    if git(repo, &["merge-base", "--is-ancestor", &b, &c]).is_err() {
        return Err("a base não é ancestral da cabeça".into());
    }
    let destino_str = destino.to_string_lossy().replace('\\', "/");
    // `git bundle` só leva refs: uma ref temporária aponta para a cabeça durante a exportação.
    // O nome é único: duas exportações da mesma cabeça não apagam a ref uma da outra.
    let temp = format!("{REF_EXPORTAR}/{}", uuid::Uuid::new_v4().simple());
    git(repo, &["update-ref", &temp, &c])?;
    let criado = git(
        repo,
        &["bundle", "create", &destino_str, &format!("^{b}"), &temp],
    )
    .and_then(|_| git(repo, &["bundle", "verify", &destino_str]));
    let _ = git(repo, &["update-ref", "-d", &temp]);
    criado?;
    let pacote = Pacote {
        caminho: destino.to_path_buf(),
        sha256: sha_do_arquivo(destino)?,
        base: b,
        cabeca: c,
    };
    let marcador = serde_json::to_string(&pacote).map_err(|e| format!("marcador: {e}"))?;
    if let Err(e) = std::fs::write(marcador_de(destino), marcador) {
        let _ = std::fs::remove_file(destino);
        return Err(format!("não gravou o marcador: {e}"));
    }
    Ok(pacote)
}

/// Confere o pacote e busca a cabeça dele para a ref `destino`, apagando a ref se algo falhar.
/// Devolve o marcador conferido. Com `base_esperada`, a base do marcador tem de ser igual a ela.
pub(crate) fn buscar(
    repo: &Path,
    pacote: &Path,
    sha256_esperado: &str,
    base_esperada: Option<&str>,
    destino: &str,
) -> Result<Pacote, ErroPacote> {
    // 1. O arquivo que chegou é o mesmo que foi exportado.
    let sha = sha_do_arquivo(pacote).map_err(ErroPacote::BundleInvalido)?;
    if sha != sha256_esperado {
        return Err(ErroPacote::ShaDiferente);
    }
    // 2. O marcador descreve este arquivo.
    let texto = std::fs::read_to_string(marcador_de(pacote))
        .map_err(|e| ErroPacote::BundleInvalido(format!("não leu o marcador: {e}")))?;
    let m: Pacote = serde_json::from_str(&texto)
        .map_err(|e| ErroPacote::BundleInvalido(format!("marcador quebrado: {e}")))?;
    if m.sha256 != sha {
        return Err(ErroPacote::MarcadorDiferente);
    }
    if let Some(base) = base_esperada {
        if m.base != base {
            return Err(ErroPacote::MarcadorDiferente);
        }
    }
    // 3. O bundle é válido para este repositório (pré-requisitos presentes) e a cabeça do
    // marcador é uma das que ele contém.
    let pacote_str = pacote.to_string_lossy().replace('\\', "/");
    git(repo, &["bundle", "verify", &pacote_str]).map_err(ErroPacote::BundleInvalido)?;
    let cabecas =
        git(repo, &["bundle", "list-heads", &pacote_str]).map_err(ErroPacote::BundleInvalido)?;
    let Some(ref_no_pacote) = cabecas.lines().find_map(|l| {
        let (sha, nome) = l.split_once(' ')?;
        (sha == m.cabeca).then(|| nome.trim().to_string())
    }) else {
        return Err(if cabecas.trim().is_empty() {
            ErroPacote::BundleInvalido("o pacote não traz nenhuma ref".into())
        } else {
            ErroPacote::MarcadorDiferente
        });
    };
    // 4. Busca para a ref `destino`; o git do `worktree` já liga `transfer.fsckObjects`.
    let _ = git(repo, &["update-ref", "-d", destino]);
    let resultado = git(
        repo,
        &[
            "fetch",
            "-q",
            "--no-tags",
            &pacote_str,
            &format!("{ref_no_pacote}:{destino}"),
        ],
    )
    .map_err(ErroPacote::Git)
    .and_then(|_| {
        // 5. O que chegou resolve exatamente a cabeça do marcador.
        let chegou = git(
            repo,
            &["rev-parse", "--verify", &format!("{destino}^{{commit}}")],
        )
        .map_err(ErroPacote::Git)?;
        if chegou != m.cabeca {
            return Err(ErroPacote::MarcadorDiferente);
        }
        // 6. A base do marcador é ancestral do que chegou.
        if git(repo, &["merge-base", "--is-ancestor", &m.base, &chegou]).is_err() {
            return Err(ErroPacote::MarcadorDiferente);
        }
        Ok(())
    });
    if resultado.is_err() {
        let _ = git(repo, &["update-ref", "-d", destino]);
    }
    resultado?;
    Ok(m)
}

/// Importa o bundle `pacote` no `repo`, avançando `ramo` sem checkout. Antes de qualquer
/// mudança de ref, confere o SHA-256 do arquivo, o marcador, o bundle e o avanço rápido.
pub fn importar(
    repo: &Path,
    pacote: &Path,
    sha256_esperado: &str,
    ramo: &str,
) -> Result<String, ErroPacote> {
    // 0. O nome do ramo é um nome de ramo de verdade (vai para refs/heads/ e para o merge).
    if ramo.starts_with('-') || git(repo, &["check-ref-format", "--branch", ramo]).is_err() {
        return Err(ErroPacote::Git(format!("nome de ramo inválido: `{ramo}`")));
    }
    zylos_repo_armadilha::exigir_seguro(repo).map_err(ErroPacote::Git)?;
    // Passos 1 a 6: o pacote conferido fica numa ref temporária, que some em qualquer saída.
    let temp = format!("refs/zylos/pacote/{}", nome_seguro(ramo));
    let m = buscar(repo, pacote, sha256_esperado, None, &temp)?;
    let resultado = (|| {
        // 7. O ramo local atual é a base ou ancestral da cabeça: só avanço rápido.
        let antigo = git(
            repo,
            &["rev-parse", "--verify", &format!("refs/heads/{ramo}")],
        )
        .map_err(ErroPacote::Git)?;
        if git(repo, &["merge-base", "--is-ancestor", &antigo, &m.cabeca]).is_err() {
            return Err(ErroPacote::NaoEAvancoRapido);
        }
        // 8. Só agora a ref local muda. Ramo que não está aberto: `update-ref` com o valor antigo,
        // sem checkout. Ramo aberto na pasta: `merge --ff-only`, que também traz os arquivos e
        // recusa se mudança local fosse sobrescrita.
        let aberto = git(repo, &["symbolic-ref", "-q", "HEAD"]).ok();
        let mudou = if aberto.as_deref() == Some(format!("refs/heads/{ramo}").as_str()) {
            git(repo, &["merge", "--ff-only", "-q", &m.cabeca])
        } else {
            git(
                repo,
                &[
                    "update-ref",
                    &format!("refs/heads/{ramo}"),
                    &m.cabeca,
                    &antigo,
                ],
            )
        };
        mudou.map_err(ErroPacote::Git)?;
        Ok(m.cabeca.clone())
    })();
    let _ = git(repo, &["update-ref", "-d", &temp]);
    resultado
}

#[cfg(test)]
mod testes {
    use super::*;

    fn git_t(d: &Path, args: &[&str]) -> String {
        git(d, args).unwrap()
    }

    /// Repo com 2 commits: devolve (pasta, base, cabeca).
    fn repo() -> (tempfile::TempDir, String, String) {
        let d = tempfile::tempdir().unwrap();
        git(d.path(), &["init", "-q"]).unwrap();
        git(d.path(), &["symbolic-ref", "HEAD", "refs/heads/principal"]).unwrap();
        std::fs::write(d.path().join("a.txt"), "um\n").unwrap();
        git(d.path(), &["add", "-A"]).unwrap();
        git(d.path(), &["commit", "-q", "-m", "um"]).unwrap();
        let base = git_t(d.path(), &["rev-parse", "HEAD"]);
        std::fs::write(d.path().join("a.txt"), "dois\n").unwrap();
        git(d.path(), &["add", "-A"]).unwrap();
        git(d.path(), &["commit", "-q", "-m", "dois"]).unwrap();
        let cabeca = git_t(d.path(), &["rev-parse", "HEAD"]);
        (d, base, cabeca)
    }

    /// Clone do repo já parado na base, com o ramo `principal`.
    fn clonar(raiz: &Path, base: &str) -> tempfile::TempDir {
        let c = tempfile::tempdir().unwrap();
        git(
            raiz,
            &[
                "clone",
                "-q",
                &raiz.to_string_lossy().replace('\\', "/"),
                &c.path().to_string_lossy().replace('\\', "/"),
            ],
        )
        .unwrap();
        git(c.path(), &["checkout", "-q", "-B", "principal", base]).unwrap();
        c
    }

    #[test]
    fn exporta_e_importa_avancando_o_ramo() {
        let (d, base, cabeca) = repo();
        let fora = tempfile::tempdir().unwrap();
        let p = fora.path().join("p.bundle");
        let pacote = exportar(d.path(), &base, &cabeca, &p).unwrap();
        assert_eq!(pacote.base, base);
        assert_eq!(pacote.cabeca, cabeca);
        let c = clonar(d.path(), &base);
        let f = importar(c.path(), &p, &pacote.sha256, "principal").unwrap();
        assert_eq!(f, cabeca);
        assert_eq!(
            git_t(c.path(), &["rev-parse", "refs/heads/principal"]),
            cabeca
        );
        // Ramo aberto avança por fast-forward: pasta limpa, já com o arquivo novo.
        assert_eq!(git_t(c.path(), &["status", "--porcelain"]), "");
        assert_eq!(
            std::fs::read_to_string(c.path().join("a.txt"))
                .unwrap()
                .trim(),
            "dois"
        );
        assert_eq!(git_t(c.path(), &["for-each-ref", "refs/zylos/pacote"]), "");
    }

    #[test]
    fn byte_trocado_da_sha_diferente() {
        let (d, base, cabeca) = repo();
        let fora = tempfile::tempdir().unwrap();
        let p = fora.path().join("p.bundle");
        let pacote = exportar(d.path(), &base, &cabeca, &p).unwrap();
        let mut bytes = std::fs::read(&p).unwrap();
        let i = bytes.len() / 2;
        bytes[i] = bytes[i].wrapping_add(1);
        std::fs::write(&p, &bytes).unwrap();
        assert!(matches!(
            importar(d.path(), &p, &pacote.sha256, "principal").unwrap_err(),
            ErroPacote::ShaDiferente
        ));
    }

    #[test]
    fn clone_divergente_da_nao_e_avanco_rapido() {
        let (d, base, cabeca) = repo();
        let fora = tempfile::tempdir().unwrap();
        let p = fora.path().join("p.bundle");
        let pacote = exportar(d.path(), &base, &cabeca, &p).unwrap();
        let c = clonar(d.path(), &base);
        std::fs::write(c.path().join("a.txt"), "divergente\n").unwrap();
        git(c.path(), &["add", "-A"]).unwrap();
        git(c.path(), &["commit", "-q", "-m", "divergente"]).unwrap();
        assert!(matches!(
            importar(c.path(), &p, &pacote.sha256, "principal").unwrap_err(),
            ErroPacote::NaoEAvancoRapido
        ));
        // Nada mudou: o ramo continua divergente e a ref temporária sumiu.
        assert_eq!(git_t(c.path(), &["for-each-ref", "refs/zylos/pacote"]), "");
    }

    #[test]
    fn buscar_com_base_esperada_diferente_recusa_e_apaga_a_ref() {
        let (d, base, cabeca) = repo();
        let fora = tempfile::tempdir().unwrap();
        let p = fora.path().join("p.bundle");
        let pacote = exportar(d.path(), &base, &cabeca, &p).unwrap();
        let destino = "refs/zylos/pacote/teste";
        assert!(matches!(
            buscar(d.path(), &p, &pacote.sha256, Some(&cabeca), destino).unwrap_err(),
            ErroPacote::MarcadorDiferente
        ));
        assert_eq!(git_t(d.path(), &["for-each-ref", destino]), "");
    }

    #[test]
    fn marcador_com_cabeca_trocada_da_marcador_diferente() {
        let (d, base, cabeca) = repo();
        let fora = tempfile::tempdir().unwrap();
        let p = fora.path().join("p.bundle");
        let pacote = exportar(d.path(), &base, &cabeca, &p).unwrap();
        let m = marcador_de(&p);
        let texto = std::fs::read_to_string(&m).unwrap();
        std::fs::write(&m, texto.replace(&cabeca, &base)).unwrap();
        assert!(matches!(
            importar(d.path(), &p, &pacote.sha256, "principal").unwrap_err(),
            ErroPacote::MarcadorDiferente
        ));
    }
}
