//! 96.4: um comando só de leitura roda sem aprovação, e a trava de senhas olha o nome do
//! arquivo. Um atalho com nome comum pode levar a um arquivo de senha: aqui se confere no
//! disco aonde cada caminho leva de verdade.

use std::path::{Path, PathBuf};

use zylos_risco_comando::{caminho_sensivel, Leitura};

/// Quantos itens de uma pasta são conferidos quando o comando usa curinga.
const TETO_DA_PASTA: usize = 2000;

/// Algum caminho do comando leva, por atalho, a um arquivo ou pasta de senhas? Na dúvida, sim:
/// a pessoa só passa a ser perguntada.
pub fn segue_para_senha(leitura: &Leitura, pasta: Option<&Path>) -> bool {
    let casa = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    segue_com(leitura, pasta, casa.as_deref())
}

fn segue_com(leitura: &Leitura, pasta: Option<&Path>, casa: Option<&Path>) -> bool {
    let pasta = pasta.unwrap_or(Path::new("."));
    leitura
        .palavras
        .iter()
        .filter(|p| !p.starts_with('-') && !p.is_empty())
        .any(|p| palavra_segue(p, pasta, casa))
}

fn palavra_segue(palavra: &str, pasta: &Path, casa: Option<&Path>) -> bool {
    let Some(caminho) = caminho_real(palavra, pasta, casa) else {
        return true;
    };
    let curinga = |t: &str| t.contains(['*', '?', '[', '{']);
    if !curinga(palavra) {
        return leva_a_senha(&caminho);
    }
    let nome = palavra.rsplit('/').next().unwrap_or_default();
    let Some(mae) = caminho.parent() else {
        return inicio_existe(&caminho, &curinga);
    };
    if curinga(palavra.strip_suffix(nome).unwrap_or_default()) {
        return inicio_existe(&caminho, &curinga);
    }
    if leva_a_senha(mae) {
        return true;
    }
    // Só os itens que começam como o curinga manda (`le*` não alcança `docs`).
    let comeco = nome
        .split(['*', '?', '[', '{'])
        .next()
        .unwrap_or_default()
        .to_lowercase();
    let itens = match std::fs::read_dir(mae) {
        Ok(i) => i,
        Err(e) => return !inofensivo(&e),
    };
    for (n, item) in itens.enumerate() {
        if n >= TETO_DA_PASTA {
            return true;
        }
        let Ok(item) = item else { return true };
        if item
            .file_name()
            .to_string_lossy()
            .to_lowercase()
            .starts_with(&comeco)
            && item.file_type().map_or(true, |t| t.is_symlink())
            && leva_a_senha(&item.path())
        {
            return true;
        }
    }
    false
}

/// Resolve o caminho que a palavra aponta, já na pasta certa. `None` quando a
/// palavra é `~` e não há casa conhecida: na dúvida, conta como senha.
fn caminho_real(palavra: &str, pasta: &Path, casa: Option<&Path>) -> Option<PathBuf> {
    if let Some(resto) = palavra.strip_prefix("/work") {
        // No contêiner, `/work` é a pasta de trabalho.
        if !resto.is_empty() && !resto.starts_with('/') {
            return Some(PathBuf::from(palavra));
        }
        return Some(pasta.join(resto.trim_start_matches('/')));
    }
    if palavra == "~" || palavra.starts_with("~/") {
        return casa.map(|casa| casa.join(palavra[1..].trim_start_matches('/')));
    }
    Some(pasta.join(palavra))
}

/// Curinga numa pasta do meio: só importa se o começo do caminho existe.
fn inicio_existe(caminho: &Path, curinga: &impl Fn(&str) -> bool) -> bool {
    let inicio: PathBuf = caminho
        .components()
        .take_while(|c| !curinga(&c.as_os_str().to_string_lossy()))
        .collect();
    inicio.is_dir()
}

/// O destino real é de senha. O que não existe não é lido, e o comando falha sozinho.
fn leva_a_senha(caminho: &Path) -> bool {
    match std::fs::canonicalize(caminho) {
        Ok(real) => caminho_sensivel(&real.to_string_lossy()),
        Err(e) => !inofensivo(&e),
    }
}

/// Erro de quem não aponta para arquivo nenhum: não existe, não é pasta ou nem é um caminho
/// (o padrão de um `grep`).
fn inofensivo(e: &std::io::Error) -> bool {
    use std::io::ErrorKind::*;
    matches!(
        e.kind(),
        NotFound | NotADirectory | InvalidInput | InvalidFilename
    )
}

#[cfg(all(test, unix))]
mod testes {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn atalho_para_senha_pede_aprovacao() {
        let d = tempfile::tempdir().unwrap();
        let (casa, pasta) = (d.path().join("casa"), d.path().join("projeto"));
        std::fs::create_dir_all(casa.join(".ssh")).unwrap();
        std::fs::create_dir_all(pasta.join("limpa")).unwrap();
        std::fs::create_dir_all(pasta.join("suja")).unwrap();
        std::fs::write(casa.join(".ssh/config"), "x").unwrap();
        std::fs::write(pasta.join("nota.txt"), "x").unwrap();
        std::fs::write(pasta.join("limpa/a.txt"), "x").unwrap();
        symlink(casa.join(".ssh"), pasta.join("docs")).unwrap();
        symlink(casa.join(".ssh/config"), pasta.join("suja/leia.txt")).unwrap();
        symlink(pasta.join("nota.txt"), pasta.join("limpa/b.txt")).unwrap();
        symlink(pasta.join("sumiu"), pasta.join("limpa/c.txt")).unwrap();
        let casos = [
            ("cat docs/config", true),
            ("cat /work/docs/config", true),
            ("ls docs", true),
            ("cat suja/leia.txt", true),
            ("cat suja/*.txt", true),
            ("cat */leia.txt", true),
            ("grep --file=suja/leia.txt x nota.txt", true),
            ("cat ~/atalho", true),
            ("cat nota.txt", false),
            ("cat /work/nota.txt", false),
            ("cat limpa/*.txt", false),
            ("grep -rn 'a.*b' limpa", false),
            ("cat nao_existe.txt", false),
            ("git status", false),
            ("ls", false),
        ];
        symlink(casa.join(".ssh/config"), casa.join("atalho")).unwrap();
        for (comando, esperado) in casos {
            let l = zylos_risco_comando::somente_leitura(comando).expect(comando);
            assert_eq!(
                segue_com(&l, Some(&pasta), Some(&casa)),
                esperado,
                "{comando}"
            );
        }
    }
}
