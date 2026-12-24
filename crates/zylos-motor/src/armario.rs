use std::collections::HashSet;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const VERSAO: u32 = 1;
pub const TAMANHO_BORDA: usize = 4096;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Parte {
    pub camada: u16,
    pub especialista: u16,
    pub posicao: u64,
    pub tamanho: u64,
    pub sha256: String,
    pub sha256_borda: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Manifesto {
    pub versao: u32,
    pub formato: String,
    pub partes: Vec<Parte>,
    pub sha256_arquivo: String,
    pub tamanho_arquivo: u64,
}

#[derive(Debug)]
pub enum ErroArmario {
    Io(io::Error),
    Manifesto(String),
    Versao(u32),
    Tamanho,
    Borda { camada: u16, especialista: u16 },
    Hash { camada: u16, especialista: u16 },
    NaoExiste { camada: u16, especialista: u16 },
}

impl fmt::Display for ErroArmario {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroArmario::Io(e) => write!(f, "erro de E/S: {e}"),
            ErroArmario::Manifesto(m) => write!(f, "manifesto inválido: {m}"),
            ErroArmario::Versao(v) => write!(f, "versão do manifesto não suportada: {v}"),
            ErroArmario::Tamanho => write!(f, "tamanho do binário difere do manifesto"),
            ErroArmario::Borda {
                camada,
                especialista,
            } => {
                write!(
                    f,
                    "borda corrompida na camada {camada}, especialista {especialista}"
                )
            }
            ErroArmario::Hash {
                camada,
                especialista,
            } => {
                write!(
                    f,
                    "hash corrompido na camada {camada}, especialista {especialista}"
                )
            }
            ErroArmario::NaoExiste {
                camada,
                especialista,
            } => {
                write!(
                    f,
                    "parte não encontrada: camada {camada}, especialista {especialista}"
                )
            }
        }
    }
}

impl std::error::Error for ErroArmario {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ErroArmario::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for ErroArmario {
    fn from(e: io::Error) -> Self {
        ErroArmario::Io(e)
    }
}

pub struct Armario {
    caminho: PathBuf,
    manifesto: Manifesto,
    conferidas: HashSet<(u16, u16)>,
}

fn caminho_tmp(caminho: &Path) -> PathBuf {
    let mut nome = caminho.as_os_str().to_owned();
    nome.push(format!(".tmp-{}", std::process::id()));
    PathBuf::from(nome)
}

fn caminho_manifesto(destino: &Path) -> PathBuf {
    let mut nome = destino.as_os_str().to_owned();
    nome.push(".manifesto.json");
    PathBuf::from(nome)
}

fn sha256_hex(dados: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(dados);
    hex(&h.finalize())
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn sha256_borda(dados: &[u8]) -> String {
    let mut h = Sha256::new();
    if dados.len() <= 2 * TAMANHO_BORDA {
        h.update(dados);
    } else {
        h.update(&dados[..TAMANHO_BORDA]);
        h.update(&dados[dados.len() - TAMANHO_BORDA..]);
    }
    hex(&h.finalize())
}

/// Lê a parte inteira se ela tiver até 8 KB; senão, os primeiros e os últimos 4 KB
/// (a mesma entrada que `sha256_borda` espera para partes grandes).
fn ler_bordas(arquivo: &mut File, inicio: u64, tamanho: u64) -> io::Result<Vec<u8>> {
    let borda = TAMANHO_BORDA as u64;
    if tamanho <= 2 * borda {
        let mut dados = vec![0u8; tamanho as usize];
        arquivo.seek(SeekFrom::Start(inicio))?;
        arquivo.read_exact(&mut dados)?;
        return Ok(dados);
    }
    let mut dados = vec![0u8; 2 * TAMANHO_BORDA];
    arquivo.seek(SeekFrom::Start(inicio))?;
    arquivo.read_exact(&mut dados[..TAMANHO_BORDA])?;
    arquivo.seek(SeekFrom::Start(inicio + tamanho - borda))?;
    arquivo.read_exact(&mut dados[TAMANHO_BORDA..])?;
    Ok(dados)
}

fn alinhar(posicao: u64, alinhamento: u64) -> u64 {
    if alinhamento == 0 {
        return posicao;
    }
    posicao.div_ceil(alinhamento) * alinhamento
}

/// Grava o binário e o manifesto de forma segura: escreve em arquivos
/// temporários, faz `sync_all` e só então renomeia. No Windows,
/// `std::fs::rename` substitui o arquivo de destino existente.
pub fn gravar(
    destino: &Path,
    formato: &str,
    blocos: impl IntoIterator<Item = (u16, u16, Vec<u8>)>,
    alinhamento: u64,
) -> io::Result<Manifesto> {
    let tmp_binario = caminho_tmp(destino);
    let mut arquivo = File::create(&tmp_binario)?;
    let mut partes = Vec::new();
    let mut posicao: u64 = 0;

    for (camada, especialista, dados) in blocos {
        let inicio = alinhar(posicao, alinhamento);
        if inicio > posicao {
            arquivo.write_all(&vec![0u8; (inicio - posicao) as usize])?;
        }
        arquivo.write_all(&dados)?;
        partes.push(Parte {
            camada,
            especialista,
            posicao: inicio,
            tamanho: dados.len() as u64,
            sha256: sha256_hex(&dados),
            sha256_borda: sha256_borda(&dados),
        });
        posicao = inicio + dados.len() as u64;
    }
    arquivo.sync_all()?;
    drop(arquivo);

    let tamanho_arquivo = posicao;
    let sha256_arquivo = {
        let mut h = Sha256::new();
        let mut f = File::open(&tmp_binario)?;
        let mut buf = [0u8; 8192];
        loop {
            let lidos = f.read(&mut buf)?;
            if lidos == 0 {
                break;
            }
            h.update(&buf[..lidos]);
        }
        hex(&h.finalize())
    };

    let manifesto = Manifesto {
        versao: VERSAO,
        formato: formato.to_owned(),
        partes,
        sha256_arquivo,
        tamanho_arquivo,
    };

    let tmp_manifesto = caminho_tmp(&caminho_manifesto(destino));
    {
        let mut f = File::create(&tmp_manifesto)?;
        f.write_all(serde_json::to_string_pretty(&manifesto)?.as_bytes())?;
        f.sync_all()?;
    }

    fs::rename(&tmp_binario, destino)?;
    fs::rename(&tmp_manifesto, caminho_manifesto(destino))?;
    Ok(manifesto)
}

pub fn abrir(destino: &Path) -> Result<Armario, ErroArmario> {
    let texto = fs::read_to_string(caminho_manifesto(destino))
        .map_err(|e| ErroArmario::Manifesto(format!("leitura do manifesto: {e}")))?;
    let manifesto: Manifesto = serde_json::from_str(&texto)
        .map_err(|e| ErroArmario::Manifesto(format!("JSON inválido: {e}")))?;
    if manifesto.versao != VERSAO {
        return Err(ErroArmario::Versao(manifesto.versao));
    }
    let tamanho = fs::metadata(destino)?.len();
    if tamanho != manifesto.tamanho_arquivo {
        return Err(ErroArmario::Tamanho);
    }

    let mut arquivo = File::open(destino)?;
    for parte in &manifesto.partes {
        let inicio = parte.posicao;
        let fim = parte.posicao.saturating_add(parte.tamanho);
        if fim > tamanho {
            return Err(ErroArmario::Tamanho);
        }
        // Lê só as bordas (primeiros e últimos 4 KB), sem passar pela parte inteira.
        let dados = ler_bordas(&mut arquivo, inicio, parte.tamanho)?;
        if sha256_borda(&dados) != parte.sha256_borda {
            return Err(ErroArmario::Borda {
                camada: parte.camada,
                especialista: parte.especialista,
            });
        }
    }

    Ok(Armario {
        caminho: destino.to_path_buf(),
        manifesto,
        conferidas: HashSet::new(),
    })
}

impl Armario {
    pub fn ler(&mut self, camada: u16, especialista: u16) -> Result<Vec<u8>, ErroArmario> {
        let Some(parte) = self
            .manifesto
            .partes
            .iter()
            .find(|p| p.camada == camada && p.especialista == especialista)
        else {
            return Err(ErroArmario::NaoExiste {
                camada,
                especialista,
            });
        };
        let mut arquivo = File::open(&self.caminho)?;
        arquivo.seek(SeekFrom::Start(parte.posicao))?;
        let mut dados = Vec::with_capacity(parte.tamanho as usize);
        arquivo.take(parte.tamanho).read_to_end(&mut dados)?;
        if dados.len() as u64 != parte.tamanho {
            return Err(ErroArmario::Tamanho);
        }
        if !self.conferidas.contains(&(camada, especialista)) {
            if sha256_hex(&dados) != parte.sha256 {
                return Err(ErroArmario::Hash {
                    camada,
                    especialista,
                });
            }
            self.conferidas.insert((camada, especialista));
        }
        Ok(dados)
    }
}

pub fn conferir_tudo(destino: &Path) -> Result<(), ErroArmario> {
    let mut armario = abrir(destino)?;
    let mut h = Sha256::new();
    let mut f = File::open(destino)?;
    let mut buf = [0u8; 8192];
    loop {
        let lidos = f.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        h.update(&buf[..lidos]);
    }
    if hex(&h.finalize()) != armario.manifesto.sha256_arquivo {
        return Err(ErroArmario::Tamanho);
    }
    let partes = armario.manifesto.partes.clone();
    for parte in &partes {
        let dados = armario.ler(parte.camada, parte.especialista)?;
        if sha256_hex(&dados) != parte.sha256 {
            return Err(ErroArmario::Hash {
                camada: parte.camada,
                especialista: parte.especialista,
            });
        }
    }
    Ok(())
}

pub fn limpar_sobras(destino: &Path) -> io::Result<usize> {
    let Some(pai) = destino.parent() else {
        return Ok(0);
    };
    let prefixo = destino
        .file_name()
        .and_then(|n| n.to_str())
        .map(|n| format!("{n}.tmp-"))
        .unwrap_or_default();
    let mut removidos = 0;
    for entrada in fs::read_dir(pai)? {
        let entrada = entrada?;
        let nome = entrada.file_name();
        let Some(nome) = nome.to_str() else {
            continue;
        };
        if nome.starts_with(&prefixo) {
            fs::remove_file(entrada.path())?;
            removidos += 1;
        }
    }
    Ok(removidos)
}
