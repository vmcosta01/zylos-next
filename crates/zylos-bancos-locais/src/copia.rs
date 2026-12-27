//! Cópia privada e coerente de um banco em arquivo. O original só é lido.

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::erro::{ClasseErro, ErroBanco, Resultado};

const TENTATIVAS: usize = 3;

/// A cópia some do disco junto com este valor.
#[derive(Debug)]
pub struct Copia {
    principal: PathBuf,
    impressao: String,
    _dir: tempfile::TempDir,
}

impl Copia {
    /// O arquivo principal da cópia; os acompanhantes estão ao lado dele.
    pub fn principal(&self) -> &Path {
        &self.principal
    }

    /// SHA-256 do conjunto copiado: muda quando o banco muda.
    pub fn impressao(&self) -> &str {
        &self.impressao
    }
}

/// Copia `origem` e os `acompanhantes` que existirem, com os mesmos nomes. Depois lê os
/// originais de novo: se mudaram no meio, a cópia pode misturar dois momentos e é refeita.
pub fn copiar(origem: &Path, acompanhantes: &[PathBuf], teto: u64) -> Resultado<Copia> {
    for tentativa in 0..TENTATIVAS {
        if tentativa > 0 {
            std::thread::sleep(Duration::from_millis(200));
        }
        let dir = tempfile::Builder::new().prefix("zylos-banco-").tempdir()?;
        let impressao = percorrer(origem, acompanhantes, teto, Some(dir.path()))?;
        if impressao == impressao_de(origem, acompanhantes, teto)? {
            return Ok(Copia {
                principal: dir.path().join(nome(origem)?),
                impressao,
                _dir: dir,
            });
        }
    }
    Err(ErroBanco::novo(
        ClasseErro::Mudou,
        "o banco mudou durante a cópia",
        "tente de novo com o programa parado",
    ))
}

/// A mesma impressão de [`copiar`], sem copiar.
pub fn impressao_de(origem: &Path, acompanhantes: &[PathBuf], teto: u64) -> Resultado<String> {
    percorrer(origem, acompanhantes, teto, None)
}

/// Lê tudo uma vez, dentro do teto, calculando a impressão e gravando em `destino` se houver.
fn percorrer(
    origem: &Path,
    acompanhantes: &[PathBuf],
    teto: u64,
    destino: Option<&Path>,
) -> Resultado<String> {
    let mut conjunto = Sha256::new();
    let mut resta = teto;
    let arquivos = std::iter::once(origem).chain(acompanhantes.iter().map(PathBuf::as_path));
    for (i, caminho) in arquivos.enumerate() {
        let tipo = match std::fs::symlink_metadata(caminho) {
            Ok(m) => m.file_type(),
            Err(e) if i > 0 && e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e.into()),
        };
        let nome = nome(caminho)?;
        // Um link levaria para fora da pasta autorizada.
        if !tipo.is_file() {
            return Err(ErroBanco::novo(
                ClasseErro::NaoSuportado,
                format!("{nome} não é um arquivo comum"),
                "aponte o arquivo de verdade, sem link",
            ));
        }
        // O programa apaga o acompanhante ao fechar o banco, até entre a conferência e aqui.
        let aberto = match File::open(caminho) {
            Err(e) if i > 0 && e.kind() == io::ErrorKind::NotFound => continue,
            aberto => aberto?,
        };
        let mut entrada = aberto.take(resta.saturating_add(1));
        let mut saida = destino.map(|d| File::create(d.join(&nome))).transpose()?;
        let mut conteudo = Sha256::new();
        let mut bloco = vec![0u8; 256 * 1024];
        let mut tamanho = 0u64;
        loop {
            let n = entrada.read(&mut bloco)?;
            if n == 0 {
                break;
            }
            tamanho += n as u64;
            conteudo.update(&bloco[..n]);
            if let Some(s) = &mut saida {
                s.write_all(&bloco[..n])?;
            }
        }
        resta = resta.checked_sub(tamanho).ok_or_else(|| {
            ErroBanco::novo(
                ClasseErro::NaoSuportado,
                format!("o banco passa do teto de {} MB", teto / (1024 * 1024)),
                "aumente o teto da ponte se houver disco para a cópia",
            )
        })?;
        conjunto.update((nome.len() as u64).to_le_bytes());
        conjunto.update(nome.as_bytes());
        conjunto.update(tamanho.to_le_bytes());
        conjunto.update(conteudo.finalize());
    }
    Ok(hex::encode(conjunto.finalize()))
}

fn nome(caminho: &Path) -> Resultado<String> {
    caminho
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or_else(|| {
            ErroBanco::novo(
                ClasseErro::Selecao,
                "o caminho não aponta um arquivo",
                "aponte o arquivo do banco",
            )
        })
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;

    #[test]
    fn leva_o_que_existe_e_a_impressao_muda_com_o_conjunto() {
        let d = tempfile::tempdir().unwrap();
        let (banco, wal, falta) = (
            d.path().join("b.db"),
            d.path().join("b.db-wal"),
            d.path().join("nao"),
        );
        fs::write(&banco, b"principal").unwrap();
        let sem_wal = impressao_de(&banco, &[wal.clone(), falta.clone()], 100).unwrap();
        fs::write(&wal, b"wal").unwrap();
        let lista = [wal, falta];
        let c = copiar(&banco, &lista, 12).unwrap();
        assert_eq!(fs::read(c.principal()).unwrap(), b"principal");
        assert_eq!(
            fs::read(c.principal().with_file_name("b.db-wal")).unwrap(),
            b"wal"
        );
        assert_eq!(c.impressao(), impressao_de(&banco, &lista, 100).unwrap());
        assert_ne!(c.impressao(), sem_wal);
        // O teto é do conjunto.
        let e = copiar(&banco, &lista, 11).unwrap_err();
        assert_eq!(e.classe, ClasseErro::NaoSuportado);
        let pasta = c.principal().parent().unwrap().to_path_buf();
        drop(c);
        assert!(
            !pasta.exists(),
            "a cópia tem dado de verdade: não pode sobrar"
        );
    }

    #[cfg(unix)]
    #[test]
    fn recusa_link() {
        let d = tempfile::tempdir().unwrap();
        let (banco, wal) = (d.path().join("b.db"), d.path().join("b.db-wal"));
        fs::write(&banco, b"x").unwrap();
        std::os::unix::fs::symlink("/etc/hostname", &wal).unwrap();
        let e = copiar(&banco, &[wal], 1000).unwrap_err();
        assert_eq!(e.classe, ClasseErro::NaoSuportado);
    }
}
