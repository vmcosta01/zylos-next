//! Abre um arquivo sem cair em atalho trocado entre a conferência e a leitura.
//!
//! Limite conhecido: só o último pedaço do caminho é protegido; as pastas do
//! meio são conferidas por quem resolve o caminho.
//!
//! Limite conhecido (achado 201): um hard link não é atalho, é o mesmo arquivo com dois nomes, e
//! passa. Quem planta um na pasta do bot já precisa escrever nela e enxergar o arquivo de fora.
//! Recusar arquivo com mais de um nome quebraria pastas comuns: o pnpm e o cargo usam hard link.
//!
//! Ideia do future-agi/omega (Apache-2.0, commit c076780f), sem código copiado.

use std::fs::{File, OpenOptions};
use std::io::{self, Read};
use std::path::Path;

#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
#[cfg(windows)]
use std::os::windows::fs::OpenOptionsExt;

/// Identidade do arquivo, para detectar troca entre a conferência e a leitura.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Identidade {
    #[cfg(unix)]
    Unix(u64, u64),
    #[cfg(not(unix))]
    Outros(
        u64,
        Option<std::time::SystemTime>,
        Option<std::time::SystemTime>,
    ),
}

#[cfg(unix)]
fn identidade_de(md: &std::fs::Metadata) -> Identidade {
    Identidade::Unix(md.dev(), md.ino())
}

#[cfg(not(unix))]
fn identidade_de(md: &std::fs::Metadata) -> Identidade {
    Identidade::Outros(md.len(), md.created().ok(), md.modified().ok())
}

fn erro(kind: io::ErrorKind, msg: &str) -> io::Error {
    io::Error::new(kind, msg.to_string())
}

/// Lê `caminho` recusando atalhos e trocas de arquivo no meio do caminho.
/// `teto` é o tamanho máximo em bytes.
pub fn ler_sem_atalho(caminho: &Path, teto: u64) -> io::Result<Vec<u8>> {
    let md = std::fs::symlink_metadata(caminho)?;
    if md.file_type().is_symlink() {
        return Err(erro(
            io::ErrorKind::PermissionDenied,
            "é um atalho para outro arquivo",
        ));
    }
    if !md.is_file() {
        return Err(erro(io::ErrorKind::InvalidInput, "não é um arquivo comum"));
    }
    if md.len() > teto {
        return Err(erro(
            io::ErrorKind::InvalidData,
            &format!("arquivo de {} bytes passa do limite de {}", md.len(), teto),
        ));
    }
    let antes = identidade_de(&md);
    let mut arq = abrir(caminho)?;
    let md_aberto = arq.metadata()?;
    if identidade_de(&md_aberto) != antes {
        return Err(erro(
            io::ErrorKind::PermissionDenied,
            "o arquivo foi trocado durante a leitura",
        ));
    }
    let mut bytes = Vec::new();
    arq.by_ref().take(teto + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > teto {
        return Err(erro(
            io::ErrorKind::InvalidData,
            &format!(
                "arquivo de {} bytes passa do limite de {}",
                bytes.len(),
                teto
            ),
        ));
    }
    let md_depois = std::fs::symlink_metadata(caminho)?;
    if identidade_de(&md_depois) != antes {
        return Err(erro(
            io::ErrorKind::PermissionDenied,
            "o arquivo foi trocado durante a leitura",
        ));
    }
    Ok(bytes)
}

#[cfg(unix)]
fn abrir(caminho: &Path) -> io::Result<File> {
    let mut op = OpenOptions::new();
    op.read(true);
    // O_NOFOLLOW recusa atalho no último pedaço; O_NONBLOCK evita travar
    // se um dispositivo ou cano aparecer no lugar do arquivo.
    op.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    match op.open(caminho) {
        Err(e) if e.raw_os_error() == Some(libc::ELOOP) => Err(erro(
            io::ErrorKind::PermissionDenied,
            "é um atalho para outro arquivo",
        )),
        outro => outro,
    }
}

#[cfg(windows)]
fn abrir(caminho: &Path) -> io::Result<File> {
    let mut op = OpenOptions::new();
    op.read(true);
    // FILE_FLAG_OPEN_REPARSE_POINT: abre o próprio ponto de reanálise em
    // vez de seguir para o destino; a conferência pelo tipo vem depois.
    op.custom_flags(0x0020_0000);
    let arq = op.open(caminho)?;
    if arq.metadata()?.file_type().is_symlink() {
        return Err(erro(
            io::ErrorKind::PermissionDenied,
            "é um atalho para outro arquivo",
        ));
    }
    Ok(arq)
}

#[cfg(not(any(unix, windows)))]
fn abrir(caminho: &Path) -> io::Result<File> {
    OpenOptions::new().read(true).open(caminho)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;

    fn escrever(caminho: &Path, dados: &[u8]) {
        let mut f = std::fs::File::create(caminho).unwrap();
        f.write_all(dados).unwrap();
    }

    #[test]
    fn le_normal() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("a.txt");
        escrever(&p, b"conteudo");
        assert_eq!(ler_sem_atalho(&p, 100).unwrap(), b"conteudo");
    }

    #[test]
    fn passa_do_teto() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("a.txt");
        escrever(&p, b"12345");
        let e = ler_sem_atalho(&p, 4).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn arquivo_vazio() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("vazio.txt");
        escrever(&p, b"");
        assert_eq!(ler_sem_atalho(&p, 10).unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn atalho_recusado() {
        let d = tempfile::tempdir().unwrap();
        let destino = d.path().join("destino.txt");
        escrever(&destino, b"segredo");
        let link = d.path().join("atalho");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&destino, &link).unwrap();
        #[cfg(windows)]
        if let Err(e) = std::os::windows::fs::symlink_file(&destino, &link) {
            // 1314: o Windows só deixa criar atalho de arquivo com privilégio (o do CI tem).
            assert_eq!(e.raw_os_error(), Some(1314), "{e}");
            eprintln!("sem privilégio para criar atalho; nada a conferir");
            return;
        }
        let e = ler_sem_atalho(&link, 100).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::PermissionDenied);
    }

    #[cfg(unix)]
    #[test]
    fn atalho_quebrado_recusado() {
        let d = tempfile::tempdir().unwrap();
        let link = d.path().join("atalho");
        std::os::unix::fs::symlink(d.path().join("nao-existe"), &link).unwrap();
        let e = ler_sem_atalho(&link, 100).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::PermissionDenied);
    }

    #[cfg(unix)]
    #[test]
    fn pasta_recusada() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("pasta");
        std::fs::create_dir(&p).unwrap();
        let e = ler_sem_atalho(&p, 100).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::InvalidInput);
    }
}
