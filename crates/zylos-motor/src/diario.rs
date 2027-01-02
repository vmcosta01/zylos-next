//! Diário da resposta em andamento (104.4).
//!
//! O motor anota cada palavra escolhida antes de escrever a seguinte. Se ele for encerrado no
//! meio, o mesmo pedido, feito de novo, acha as palavras anotadas: elas são lidas junto com a
//! pergunta e a resposta segue dali, com o mesmo texto que teria sem a queda. A resposta que
//! termina apaga o próprio diário.
//!
//! Só pedidos com dono têm diário, e o de um dono nunca serve a outro: o nome do arquivo sai do
//! dono, do modelo e de tudo o que muda a resposta. Como as conversas do SSD (`conversas`), o
//! diário guarda o texto sem cifra, na mesma pasta fechada.
//!
//! As anotações não são forçadas ao disco a cada palavra: sobrevivem ao fim do processo; numa
//! falta de luz, podem faltar as últimas, e a conta de cada uma descarta o que ficou estragado.

use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use crate::foto::sha256_hex;

/// Depois disto, ninguém mais volta para buscar a resposta.
const VALIDADE: Duration = Duration::from_secs(24 * 60 * 60);
/// Bytes de cada palavra: o id e a conta dele.
const ANOTACAO: usize = 8;

/// A pasta dos diários de um modelo.
#[derive(Debug, Clone)]
pub struct Diario {
    pasta: PathBuf,
    modelo: String,
    /// Diários que um pedido está usando agora.
    em_uso: Arc<Mutex<HashSet<PathBuf>>>,
}

/// O diário de uma resposta.
pub(crate) struct Registro {
    arquivo: File,
    caminho: PathBuf,
    escritas: u32,
    em_uso: Arc<Mutex<HashSet<PathBuf>>>,
}

/// A conta muda com a posição: uma palavra fora do lugar, ou um bloco zerado, não passa.
fn conta(posicao: u32, id: u32) -> u32 {
    (id ^ 0x5a59_4c53)
        .wrapping_add(posicao)
        .wrapping_mul(0x9e37_79b1)
}

/// As palavras boas do começo do arquivo.
fn ler(bytes: &[u8]) -> Vec<u32> {
    let numero = |b: &[u8]| b.iter().rev().fold(0, |n, &x| (n << 8) | u32::from(x));
    (0..)
        .zip(bytes.as_chunks::<ANOTACAO>().0)
        .map(|(i, a)| (i, numero(&a[..4]), numero(&a[4..])))
        .take_while(|&(i, id, soma)| conta(i, id) == soma)
        .map(|(_, id, _)| id)
        .collect()
}

impl Diario {
    /// Abre (criando, se preciso) a pasta e apaga os diários vencidos.
    pub fn abrir(pasta: &Path, modelo: String) -> io::Result<Self> {
        fs::create_dir_all(pasta)?;
        for item in fs::read_dir(pasta)?.flatten() {
            let idade = item.metadata()?.modified()?.elapsed().unwrap_or_default();
            if nosso(&item.path()) && idade > VALIDADE {
                fs::remove_file(item.path())?;
            }
        }
        Ok(Self {
            pasta: pasta.to_path_buf(),
            modelo,
            em_uso: Arc::default(),
        })
    }

    /// O diário do pedido e as palavras que uma queda deixou nele. `pedido` é tudo o que muda
    /// a resposta. `None` se outro pedido igual está sendo respondido agora.
    pub(crate) fn comecar(
        &self,
        dono: &str,
        pedido: &[u8],
    ) -> io::Result<Option<(Registro, Vec<u32>)>> {
        let mut chave = self.modelo.clone().into_bytes();
        chave.push(0);
        chave.extend(pedido);
        let nome = format!(
            "{}-{}.diario",
            sha256_hex(dono.as_bytes()),
            sha256_hex(&chave)
        );
        let caminho = self.pasta.join(nome);
        let mut em_uso = self.em_uso.lock().unwrap_or_else(PoisonError::into_inner);
        if em_uso.contains(&caminho) {
            return Ok(None);
        }
        let palavras = match fs::read(&caminho) {
            Ok(bytes) => ler(&bytes),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(e),
        };
        // Sem `append`: no Windows, um arquivo aberto assim não pode ser encurtado.
        let mut arquivo = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(false)
            .open(&caminho)?;
        // O que a queda estragou sai, para a próxima palavra ficar no lugar certo.
        arquivo.set_len((palavras.len() * ANOTACAO) as u64)?;
        arquivo.seek(SeekFrom::End(0))?;
        em_uso.insert(caminho.clone());
        let registro = Registro {
            arquivo,
            caminho,
            escritas: palavras.len() as u32,
            em_uso: self.em_uso.clone(),
        };
        Ok(Some((registro, palavras)))
    }

    /// Apaga os diários de um dono.
    pub(crate) fn esquecer(&self, dono: &str) -> io::Result<()> {
        let dele = sha256_hex(dono.as_bytes());
        for item in fs::read_dir(&self.pasta)?.flatten() {
            if nosso(&item.path()) && item.file_name().to_string_lossy().starts_with(&dele) {
                fs::remove_file(item.path())?;
            }
        }
        Ok(())
    }
}

fn nosso(caminho: &Path) -> bool {
    caminho.extension().is_some_and(|e| e == "diario")
}

impl Registro {
    pub(crate) fn anotar(&mut self, id: u32) -> io::Result<()> {
        let mut a = [0; ANOTACAO];
        a[..4].copy_from_slice(&id.to_le_bytes());
        a[4..].copy_from_slice(&conta(self.escritas, id).to_le_bytes());
        self.arquivo.write_all(&a)?;
        self.escritas += 1;
        Ok(())
    }

    /// A resposta terminou: não há o que continuar.
    pub(crate) fn apagar(self) {
        // Se não der para apagar agora, ele sai ao vencer.
        let _ = fs::remove_file(&self.caminho);
    }
}

impl Drop for Registro {
    fn drop(&mut self) {
        let mut em_uso = self.em_uso.lock().unwrap_or_else(PoisonError::into_inner);
        em_uso.remove(&self.caminho);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn palavras(d: &Diario, dono: &str, pedido: &[u8]) -> Vec<u32> {
        d.comecar(dono, pedido).unwrap().unwrap().1
    }

    #[test]
    fn a_queda_deixa_as_palavras_e_so_para_o_mesmo_pedido() {
        let pasta = tempfile::tempdir().unwrap();
        let d = Diario::abrir(pasta.path(), "m".into()).unwrap();
        let (mut r, antes) = d.comecar("ana", b"oi").unwrap().unwrap();
        assert!(antes.is_empty());
        for id in [7, 0, 300_000] {
            r.anotar(id).unwrap();
        }
        // Enquanto uma resposta usa o diário, outra igual não entra nele.
        assert!(d.comecar("ana", b"oi").unwrap().is_none());
        drop(r);

        let d = Diario::abrir(pasta.path(), "m".into()).unwrap();
        assert!(palavras(&d, "bia", b"oi").is_empty());
        assert!(palavras(&d, "ana", b"ola").is_empty());
        let outro = Diario::abrir(pasta.path(), "m2".into()).unwrap();
        assert!(palavras(&outro, "ana", b"oi").is_empty());
        let (mut r, antes) = d.comecar("ana", b"oi").unwrap().unwrap();
        assert_eq!(antes, [7, 0, 300_000]);
        r.anotar(9).unwrap();
        drop(r);
        assert_eq!(palavras(&d, "ana", b"oi"), [7, 0, 300_000, 9]);

        d.comecar("ana", b"oi").unwrap().unwrap().0.apagar();
        assert!(palavras(&d, "ana", b"oi").is_empty());
    }

    #[test]
    fn o_fim_estragado_sai_e_a_escrita_segue_no_lugar() {
        let pasta = tempfile::tempdir().unwrap();
        let d = Diario::abrir(pasta.path(), "m".into()).unwrap();
        let (mut r, _) = d.comecar("ana", b"oi").unwrap().unwrap();
        r.anotar(7).unwrap();
        r.anotar(8).unwrap();
        // Uma anotação fora do lugar, e os blocos zerados que uma falta de luz deixa.
        let primeira = fs::read(&r.caminho).unwrap()[..ANOTACAO].to_vec();
        r.arquivo.write_all(&primeira).unwrap();
        r.arquivo.write_all(&[0; 19]).unwrap();
        drop(r);
        let (mut r, antes) = d.comecar("ana", b"oi").unwrap().unwrap();
        assert_eq!(antes, [7, 8]);
        r.anotar(9).unwrap();
        drop(r);
        assert_eq!(palavras(&d, "ana", b"oi"), [7, 8, 9]);
    }

    #[test]
    fn esquecer_apaga_so_os_do_dono() {
        let pasta = tempfile::tempdir().unwrap();
        let d = Diario::abrir(pasta.path(), "m".into()).unwrap();
        for dono in ["ana", "bia"] {
            d.comecar(dono, b"oi")
                .unwrap()
                .unwrap()
                .0
                .anotar(1)
                .unwrap();
        }
        d.esquecer("ana").unwrap();
        assert!(palavras(&d, "ana", b"oi").is_empty());
        assert_eq!(palavras(&d, "bia", b"oi"), [1]);
    }

    #[test]
    fn o_vencido_sai_ao_abrir() {
        let pasta = tempfile::tempdir().unwrap();
        let d = Diario::abrir(pasta.path(), "m".into()).unwrap();
        let (mut r, _) = d.comecar("ana", b"oi").unwrap().unwrap();
        r.anotar(1).unwrap();
        let velho = std::time::SystemTime::now() - 2 * VALIDADE;
        r.arquivo.set_modified(velho).unwrap();
        drop(r);
        let d = Diario::abrir(pasta.path(), "m".into()).unwrap();
        assert!(palavras(&d, "ana", b"oi").is_empty());
    }
}
