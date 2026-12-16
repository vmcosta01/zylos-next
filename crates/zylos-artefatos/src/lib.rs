//! F46.10: artefatos locais grandes (modelos baixados, saídas pesadas) gravados com SHA-256 e
//! retomada. Ideia do armazenamento de artefatos do harness do openworker (MIT), na versão enxuta
//! para uso pessoal: sem pedaços de tamanho fixo nem servidor.
//!
//! O arquivo cresce em `<pasta>/<nome>.parcial`. A cada lote gravado (1 MiB por padrão), o
//! manifesto `<nome>.manifesto.json` guarda quantos bytes já estão no disco e o SHA-256 deles.
//! Depois de uma queda, [`Gravador::retomar_ou_criar`] confere o que está no disco contra o
//! manifesto e devolve de onde continuar (o que passou do último lote é descartado e refeito).
//! [`Gravador::concluir`] confere o SHA-256 final e só então dá ao arquivo o nome definitivo.
//!
//! # Examples
//!
//! ```
//! let pasta = tempfile::tempdir().unwrap();
//! let (mut g, desde) = zylos_artefatos::Gravador::retomar_ou_criar(pasta.path(), "m.bin").unwrap();
//! assert_eq!(desde, 0);
//! g.escrever(b"abc").unwrap();
//! let final_ = g.concluir(None).unwrap();
//! assert_eq!(std::fs::read(final_).unwrap(), b"abc");
//! ```

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Bytes entre dois registros do manifesto.
pub const LOTE_PADRAO: u64 = 1024 * 1024;

/// Erro de artefato.
#[derive(Debug, thiserror::Error)]
pub enum ErroArtefato {
    #[error("{0}: {1}")]
    Io(String, #[source] std::io::Error),
    #[error("nome de artefato inválido: `{0}` (só um nome de arquivo, sem pasta)")]
    NomeInvalido(String),
    #[error("SHA-256 do artefato não bate: esperado {esperado}, obtido {obtido}")]
    ShaDiferente { esperado: String, obtido: String },
}

fn io(onde: &Path, e: std::io::Error) -> ErroArtefato {
    ErroArtefato::Io(onde.display().to_string(), e)
}

/// O que o manifesto guarda: quantos bytes do `.parcial` valem e o SHA-256 deles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifesto {
    pub nome: String,
    pub gravado: u64,
    pub sha256_gravado: String,
}

/// Grava um artefato aos poucos, com retomada.
pub struct Gravador {
    nome: String,
    parcial: PathBuf,
    manifesto: PathBuf,
    final_: PathBuf,
    arquivo: File,
    hasher: Sha256,
    gravado: u64,
    desde_registro: u64,
    lote: u64,
}

fn hex(h: Sha256) -> String {
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn nome_valido(nome: &str) -> bool {
    !nome.is_empty()
        && nome != "."
        && nome != ".."
        && !nome.contains(['/', '\\', ':'])
        && !nome.ends_with(['.', ' '])
        && !reservado_no_windows(nome)
        && Path::new(nome).file_name().is_some_and(|f| f == nome)
}

/// `con`, `nul`, `com1`... (com ou sem extensão) abrem um dispositivo no Windows.
fn reservado_no_windows(nome: &str) -> bool {
    let base = nome.split('.').next().unwrap_or("").to_ascii_lowercase();
    matches!(base.as_str(), "con" | "prn" | "aux" | "nul")
        || ((base.starts_with("com") || base.starts_with("lpt"))
            && base.len() == 4
            && base.as_bytes()[3].is_ascii_digit())
}

impl Gravador {
    /// Abre `<pasta>/<nome>.parcial` e continua de onde o manifesto diz, se o disco confere com
    /// ele; senão recomeça do zero. Devolve o gravador e o byte a partir do qual continuar.
    pub fn retomar_ou_criar(pasta: &Path, nome: &str) -> Result<(Self, u64), ErroArtefato> {
        Self::com_lote(pasta, nome, LOTE_PADRAO)
    }

    /// Como [`Gravador::retomar_ou_criar`], com outro tamanho de lote entre registros.
    pub fn com_lote(pasta: &Path, nome: &str, lote: u64) -> Result<(Self, u64), ErroArtefato> {
        if !nome_valido(nome) {
            return Err(ErroArtefato::NomeInvalido(nome.into()));
        }
        std::fs::create_dir_all(pasta).map_err(|e| io(pasta, e))?;
        let parcial = pasta.join(format!("{nome}.parcial"));
        let manifesto = pasta.join(format!("{nome}.manifesto.json"));
        let mut arquivo = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&parcial)
            .map_err(|e| io(&parcial, e))?;
        let lido = std::fs::read(&manifesto)
            .ok()
            .and_then(|b| serde_json::from_slice::<Manifesto>(&b).ok())
            .filter(|m| m.nome == nome);
        // Confere os bytes do disco contra o manifesto; qualquer diferença recomeça do zero.
        let (hasher, gravado) = match lido {
            Some(m) => match conferir(&mut arquivo, &m) {
                Some(h) => (h, m.gravado),
                None => (Sha256::new(), 0),
            },
            None => (Sha256::new(), 0),
        };
        arquivo.set_len(gravado).map_err(|e| io(&parcial, e))?;
        arquivo
            .seek(SeekFrom::Start(gravado))
            .map_err(|e| io(&parcial, e))?;
        let g = Gravador {
            nome: nome.into(),
            final_: pasta.join(nome),
            parcial,
            manifesto,
            arquivo,
            hasher,
            gravado,
            desde_registro: 0,
            lote: lote.max(1),
        };
        Ok((g, gravado))
    }

    /// Bytes já gravados (inclusive os que ainda não entraram no manifesto).
    pub fn gravado(&self) -> u64 {
        self.gravado
    }

    /// Grava mais bytes no fim. A cada lote, sincroniza o disco e registra no manifesto.
    pub fn escrever(&mut self, bytes: &[u8]) -> Result<(), ErroArtefato> {
        self.arquivo
            .write_all(bytes)
            .map_err(|e| io(&self.parcial, e))?;
        self.hasher.update(bytes);
        self.gravado += bytes.len() as u64;
        self.desde_registro += bytes.len() as u64;
        if self.desde_registro >= self.lote {
            self.registrar()?;
        }
        Ok(())
    }

    /// Manifesto só depois de os bytes estarem no disco, e por temporário + rename.
    fn registrar(&mut self) -> Result<(), ErroArtefato> {
        self.arquivo.sync_data().map_err(|e| io(&self.parcial, e))?;
        let m = Manifesto {
            nome: self.nome.clone(),
            gravado: self.gravado,
            sha256_gravado: hex(self.hasher.clone()),
        };
        let corpo = serde_json::to_vec(&m).map_err(|e| io(&self.manifesto, e.into()))?;
        let tmp = self.manifesto.with_extension("json.tmp");
        {
            let mut f = File::create(&tmp).map_err(|e| io(&tmp, e))?;
            f.write_all(&corpo).map_err(|e| io(&tmp, e))?;
            f.sync_data().map_err(|e| io(&tmp, e))?;
        }
        std::fs::rename(&tmp, &self.manifesto).map_err(|e| io(&self.manifesto, e))?;
        self.desde_registro = 0;
        Ok(())
    }

    /// Termina: confere o SHA-256 (se veio um esperado), dá o nome final e apaga o manifesto.
    /// SHA diferente devolve erro e mantém o `.parcial` para conferência.
    pub fn concluir(mut self, sha256_esperado: Option<&str>) -> Result<PathBuf, ErroArtefato> {
        self.arquivo.flush().map_err(|e| io(&self.parcial, e))?;
        self.arquivo.sync_all().map_err(|e| io(&self.parcial, e))?;
        let obtido = hex(self.hasher.clone());
        if let Some(esperado) = sha256_esperado {
            if !esperado.eq_ignore_ascii_case(&obtido) {
                // Guarda o ponto de retomada, mas o erro que importa é o SHA divergente.
                let _ = self.registrar();
                return Err(ErroArtefato::ShaDiferente {
                    esperado: esperado.into(),
                    obtido,
                });
            }
        }
        drop(self.arquivo);
        std::fs::rename(&self.parcial, &self.final_).map_err(|e| io(&self.final_, e))?;
        let _ = std::fs::remove_file(&self.manifesto);
        Ok(self.final_)
    }
}

/// O hasher dos primeiros `m.gravado` bytes, se o arquivo tem pelo menos isso e o SHA-256 bate.
fn conferir(arquivo: &mut File, m: &Manifesto) -> Option<Sha256> {
    if arquivo.metadata().ok()?.len() < m.gravado {
        return None;
    }
    arquivo.seek(SeekFrom::Start(0)).ok()?;
    let mut h = Sha256::new();
    let mut resta = m.gravado;
    let mut buf = vec![0u8; 64 * 1024];
    while resta > 0 {
        let n = (resta as usize).min(buf.len());
        arquivo.read_exact(&mut buf[..n]).ok()?;
        h.update(&buf[..n]);
        resta -= n as u64;
    }
    (hex(h.clone()) == m.sha256_gravado).then_some(h)
}

#[cfg(test)]
mod testes {
    use super::*;

    const LOTE: u64 = 64 * 1024;

    fn dados(n: usize) -> Vec<u8> {
        (0..n).map(|i| (i * 31 % 251) as u8).collect()
    }

    fn sha(b: &[u8]) -> String {
        let mut h = Sha256::new();
        h.update(b);
        hex(h)
    }

    #[test]
    fn cai_na_metade_retoma_do_ultimo_lote_e_o_sha_final_confere() {
        let pasta = tempfile::tempdir().unwrap();
        let tudo = dados(3 * 1024 * 1024 + 123);
        let (mut g, desde) = Gravador::com_lote(pasta.path(), "m.bin", LOTE).unwrap();
        assert_eq!(desde, 0);
        // Grava ~metade em pedaços de 50 KiB e "cai" (drop sem concluir).
        let metade = tudo.len() / 2;
        for p in tudo[..metade].chunks(50 * 1024) {
            g.escrever(p).unwrap();
        }
        drop(g);
        let (mut g, desde) = Gravador::com_lote(pasta.path(), "m.bin", LOTE).unwrap();
        // Retoma de um lote registrado: nunca depois do que foi gravado, no máximo um lote antes.
        assert!(desde as usize <= metade && metade - desde as usize <= LOTE as usize + 50 * 1024);
        assert!(desde > 0);
        for p in tudo[desde as usize..].chunks(70 * 1024) {
            g.escrever(p).unwrap();
        }
        let final_ = g.concluir(Some(&sha(&tudo))).unwrap();
        assert_eq!(std::fs::read(&final_).unwrap(), tudo);
        assert!(!pasta.path().join("m.bin.parcial").exists());
        assert!(!pasta.path().join("m.bin.manifesto.json").exists());
    }

    #[test]
    fn parcial_corrompido_recomeca_do_zero() {
        let pasta = tempfile::tempdir().unwrap();
        let tudo = dados(5 * LOTE as usize);
        let (mut g, _) = Gravador::com_lote(pasta.path(), "c.bin", LOTE).unwrap();
        g.escrever(&tudo[..3 * LOTE as usize]).unwrap();
        drop(g);
        // Um byte trocado no começo do .parcial.
        let parcial = pasta.path().join("c.bin.parcial");
        let mut b = std::fs::read(&parcial).unwrap();
        b[10] ^= 0xff;
        std::fs::write(&parcial, b).unwrap();
        let (mut g, desde) = Gravador::com_lote(pasta.path(), "c.bin", LOTE).unwrap();
        assert_eq!(desde, 0, "o disco não confere com o manifesto");
        g.escrever(&tudo).unwrap();
        assert_eq!(
            std::fs::read(g.concluir(Some(&sha(&tudo))).unwrap()).unwrap(),
            tudo
        );
    }

    #[test]
    fn sha_esperado_errado_mantem_o_parcial() {
        let pasta = tempfile::tempdir().unwrap();
        let (mut g, _) = Gravador::com_lote(pasta.path(), "e.bin", LOTE).unwrap();
        g.escrever(b"conteudo").unwrap();
        let e = g.concluir(Some(&"0".repeat(64))).unwrap_err();
        assert!(matches!(e, ErroArtefato::ShaDiferente { .. }), "{e}");
        assert!(pasta.path().join("e.bin.parcial").exists());
        assert!(!pasta.path().join("e.bin").exists());
        // E dá para retomar e concluir com o SHA certo.
        let (g, desde) = Gravador::com_lote(pasta.path(), "e.bin", LOTE).unwrap();
        assert_eq!(desde, 8);
        g.concluir(Some(&sha(b"conteudo"))).unwrap();
    }

    #[test]
    fn nome_com_pasta_e_recusado() {
        let pasta = tempfile::tempdir().unwrap();
        for ruim in [
            "", "..", "a/b", "../x", "a\\b", "c:x", "con", "NUL.txt", "com1", "x.", "x ",
        ] {
            assert!(
                matches!(
                    Gravador::retomar_ou_criar(pasta.path(), ruim),
                    Err(ErroArtefato::NomeInvalido(_))
                ),
                "{ruim}"
            );
        }
    }
}
