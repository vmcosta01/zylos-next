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

#[derive(Debug)]
pub struct Armario {
    caminho: PathBuf,
    manifesto: Manifesto,
    conferidas: HashSet<(u16, u16)>,
}

fn caminho_tmp(caminho: &Path) -> PathBuf {
    let mut nome = caminho.as_os_str().to_owned();
    // Processo + contador: duas gravações no mesmo processo não dividem o provisório.
    static CONTADOR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = CONTADOR.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    nome.push(format!(".tmp-{}-{n}", std::process::id()));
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
    /// O manifesto conferido na abertura.
    pub fn manifesto(&self) -> &Manifesto {
        &self.manifesto
    }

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

// peça solta: armário de especialistas (68.4 e 81.8), ainda não ligado ao servidor, que lê o GGUF direto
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

// peça solta: armário de especialistas (68.4 e 81.8), ainda não ligado ao servidor, que lê o GGUF direto
pub fn limpar_sobras(destino: &Path) -> io::Result<usize> {
    let Some(pai) = destino.parent() else {
        return Ok(0);
    };
    // Provisórios do binário e do manifesto (ver `caminho_tmp`).
    let prefixos: Vec<String> = [destino.to_path_buf(), caminho_manifesto(destino)]
        .iter()
        .filter_map(|c| {
            c.file_name()
                .and_then(|n| n.to_str())
                .map(|n| format!("{n}.tmp-"))
        })
        .collect();
    let mut removidos = 0;
    for entrada in fs::read_dir(pai)? {
        let entrada = entrada?;
        let nome = entrada.file_name();
        let Some(nome) = nome.to_str() else {
            continue;
        };
        if prefixos.iter().any(|p| nome.starts_with(p.as_str())) {
            fs::remove_file(entrada.path())?;
            removidos += 1;
        }
    }
    Ok(removidos)
}

#[cfg(test)]
mod testes {
    #![allow(clippy::unwrap_used, clippy::expect_used, reason = "teste")]
    use super::*;
    use std::fs::OpenOptions;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static CONTADOR: AtomicUsize = AtomicUsize::new(0);

    /// Cria um diretório temporário único (pid + contador) e devolve o
    /// caminho do binário dentro dele. O chamador apaga o diretório no fim.
    fn diretorio_temporario() -> (PathBuf, PathBuf) {
        let n = CONTADOR.fetch_add(1, Ordering::SeqCst);
        let base =
            std::env::temp_dir().join(format!("zylos-armario-teste-{}-{}", std::process::id(), n));
        fs::create_dir_all(&base).unwrap();
        let destino = base.join("armario.bin");
        (base, destino)
    }

    /// Dados determinísticos de tamanho `tamanho`, variando com a camada
    /// e o especialista para que partes diferentes nunca sejam iguais.
    fn dados(camada: u16, especialista: u16, tamanho: usize) -> Vec<u8> {
        (0..tamanho)
            .map(|i| {
                (i as u8)
                    .wrapping_add(camada as u8)
                    .wrapping_mul(31)
                    .wrapping_add(especialista as u8)
            })
            .collect()
    }

    /// Grava 3 camadas × 4 especialistas com tamanhos variados, incluindo
    /// partes menores que 8 KB e maiores que 8 KB (e uma bem maior que
    /// 2 × 4 KB, para exercitar o caminho de bordas separadas).
    fn gravar_matriz(destino: &Path) -> Vec<(u16, u16, Vec<u8>)> {
        let mut blocos: Vec<(u16, u16, Vec<u8>)> = Vec::new();
        for camada in 0..3u16 {
            for especialista in 0..4u16 {
                // Tamanhos: 1, 100, 4096, 8192, 8193, 16384, 20000, 30000,
                // 40000, 50000, 60000, 70000 — cobrem < 8 KB, = 8 KB,
                // > 8 KB e > 2 × 4 KB.
                let tamanho = match (camada, especialista) {
                    (0, 0) => 1,
                    (0, 1) => 100,
                    (0, 2) => 4096,
                    (0, 3) => 8192,
                    (1, 0) => 8193,
                    (1, 1) => 16384,
                    (1, 2) => 20000,
                    (1, 3) => 30000,
                    (2, 0) => 40000,
                    (2, 1) => 50000,
                    (2, 2) => 60000,
                    (2, 3) => 70000,
                    _ => unreachable!(),
                };
                blocos.push((camada, especialista, dados(camada, especialista, tamanho)));
            }
        }
        gravar(destino, "teste", blocos.iter().cloned(), 4096).unwrap();
        blocos
    }

    /// Inverte um byte na posição `pos` do arquivo.
    fn corromper(destino: &Path, pos: u64) {
        let mut f = OpenOptions::new()
            .read(true)
            .write(true)
            .open(destino)
            .unwrap();
        f.seek(SeekFrom::Start(pos)).unwrap();
        let mut b = [0u8; 1];
        f.read_exact(&mut b).unwrap();
        b[0] ^= 0xFF;
        f.seek(SeekFrom::Start(pos)).unwrap();
        f.write_all(&b).unwrap();
        f.sync_all().unwrap();
    }

    #[test]
    fn grava_e_lei_todas_as_partes() {
        let (base, destino) = diretorio_temporario();
        let esperado = gravar_matriz(&destino);

        let mut armario = abrir(&destino).unwrap();
        for (camada, especialista, dados) in &esperado {
            let lidos = armario.ler(*camada, *especialista).unwrap();
            assert_eq!(
                &lidos, dados,
                "camada {camada}, especialista {especialista}"
            );
        }
        // Segunda leitura: exercita o caminho de parte já conferida.
        for (camada, especialista, dados) in &esperado {
            assert_eq!(&armario.ler(*camada, *especialista).unwrap(), dados);
        }
        // Parte inexistente.
        assert!(matches!(
            armario.ler(9, 9),
            Err(ErroArmario::NaoExiste {
                camada: 9,
                especialista: 9
            })
        ));

        fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn byte_corrompido_no_meio_da_parte_grande_da_hash() {
        let (base, destino) = diretorio_temporario();
        let esperado = gravar_matriz(&destino);

        // Parte (2, 3) tem 70000 bytes: o meio está longe das bordas de 4 KB.
        let parte = esperado
            .iter()
            .find(|(c, e, _)| *c == 2 && *e == 3)
            .unwrap();
        let posicao = parte.2.len() as u64 / 2;
        // A posição absoluta no arquivo é a soma dos tamanhos anteriores
        // (com alinhamento de 4096). Recalcula a partir do manifesto.
        let manifesto: Manifesto =
            serde_json::from_str(&fs::read_to_string(caminho_manifesto(&destino)).unwrap())
                .unwrap();
        let p = manifesto
            .partes
            .iter()
            .find(|p| p.camada == 2 && p.especialista == 3)
            .unwrap();
        corromper(&destino, p.posicao + posicao);

        // `abrir` só olha as bordas: deve passar.
        let mut armario = abrir(&destino).unwrap();
        // `ler` confere o hash completo: deve falhar com Hash.
        assert!(matches!(
            armario.ler(2, 3),
            Err(ErroArmario::Hash {
                camada: 2,
                especialista: 3
            })
        ));

        fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn byte_corrompido_na_borda_da_borda() {
        let (base, destino) = diretorio_temporario();
        gravar_matriz(&destino);

        // Corrompe o primeiro byte da parte (0, 0) (tamanho 1: a borda é
        // o próprio byte).
        let manifesto: Manifesto =
            serde_json::from_str(&fs::read_to_string(caminho_manifesto(&destino)).unwrap())
                .unwrap();
        let p = manifesto
            .partes
            .iter()
            .find(|p| p.camada == 0 && p.especialista == 0)
            .unwrap();
        corromper(&destino, p.posicao);

        assert!(matches!(
            abrir(&destino),
            Err(ErroArmario::Borda {
                camada: 0,
                especialista: 0
            })
        ));

        fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn byte_corrompido_na_borda_final_da_borda() {
        let (base, destino) = diretorio_temporario();
        gravar_matriz(&destino);

        // Corrompe o último byte da parte grande (2, 3): está na borda
        // final, então `abrir` também deve falhar com Borda.
        let manifesto: Manifesto =
            serde_json::from_str(&fs::read_to_string(caminho_manifesto(&destino)).unwrap())
                .unwrap();
        let p = manifesto
            .partes
            .iter()
            .find(|p| p.camada == 2 && p.especialista == 3)
            .unwrap();
        corromper(&destino, p.posicao + p.tamanho - 1);

        assert!(matches!(
            abrir(&destino),
            Err(ErroArmario::Borda {
                camada: 2,
                especialista: 3
            })
        ));

        fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn interrupcao_so_provisorio_destino_novo() {
        let (base, destino) = diretorio_temporario();
        // Simula interrupção antes do primeiro rename: só o provisório do
        // binário existe, sem destino nem manifesto.
        fs::write(caminho_tmp(&destino), b"binario incompleto").unwrap();

        // `abrir` falha limpo (sem manifesto) e não cria o destino.
        assert!(abrir(&destino).is_err());
        assert!(!destino.exists());

        fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn interrupcao_so_provisorio_destino_antigo_continua() {
        let (base, destino) = diretorio_temporario();
        let esperado = gravar_matriz(&destino);

        // Simula interrupção durante uma regravagem: o provisório novo
        // existe, mas o destino e o manifesto antigos estão intactos.
        fs::write(caminho_tmp(&destino), b"binario novo incompleto").unwrap();

        let mut armario = abrir(&destino).unwrap();
        for (camada, especialista, dados) in &esperado {
            assert_eq!(&armario.ler(*camada, *especialista).unwrap(), dados);
        }

        fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn binario_novo_com_manifesto_antigo_da_tamanho_ou_manifesto() {
        let (base, destino) = diretorio_temporario();
        gravar_matriz(&destino);

        // Simula interrupção entre os dois renames: o binário novo já foi
        // renomeado, mas o manifesto ainda é o antigo. Grava um binário
        // de tamanho diferente (e sem relação com o manifesto).
        fs::write(&destino, vec![7u8; 12345]).unwrap();

        match abrir(&destino) {
            Err(ErroArmario::Tamanho) | Err(ErroArmario::Manifesto(_)) => {}
            outro => panic!("esperava Tamanho ou Manifesto, veio {outro:?}"),
        }

        fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn limpar_sobras_apaga_provisorios() {
        let (base, destino) = diretorio_temporario();
        gravar_matriz(&destino);

        // Cria provisórios do binário e do manifesto, como se a gravação
        // tivesse sido interrompida.
        fs::write(caminho_tmp(&destino), b"sobra").unwrap();
        fs::write(caminho_tmp(&caminho_manifesto(&destino)), b"sobra").unwrap();

        let removidos = limpar_sobras(&destino).unwrap();
        assert_eq!(removidos, 2);
        assert!(!caminho_tmp(&destino).exists());
        assert!(!caminho_tmp(&caminho_manifesto(&destino)).exists());
        // O destino e o manifesto continuam intactos e legíveis.
        assert!(abrir(&destino).is_ok());

        fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn conferir_tudo_passa_no_bom_e_falha_no_corrompido() {
        let (base, destino) = diretorio_temporario();
        gravar_matriz(&destino);

        conferir_tudo(&destino).unwrap();

        // Corrompe o meio de uma parte grande: `abrir` passa, mas
        // `conferir_tudo` confere o hash de cada parte e deve falhar.
        let manifesto: Manifesto =
            serde_json::from_str(&fs::read_to_string(caminho_manifesto(&destino)).unwrap())
                .unwrap();
        let p = manifesto
            .partes
            .iter()
            .find(|p| p.camada == 2 && p.especialista == 3)
            .unwrap();
        corromper(&destino, p.posicao + p.tamanho / 2);

        assert!(conferir_tudo(&destino).is_err());

        fs::remove_dir_all(&base).unwrap();
    }
}
