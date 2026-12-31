//! F72.1: linhas JSONL que sobrevivem a uma queda no meio da gravação. A linha cortada vira
//! uma marca `truncada`, e um anexo que ficou incerto para em vez de seguir.
//!
//! Ideia do future-agi/omega (Apache-2.0, commit c076780f), sem código copiado.

use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

/// O que o anexo encontrou no fim do arquivo antes de gravar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Reparo {
    /// Bytes de uma linha cortada que viraram a marca `truncada`.
    pub truncados: u64,
}

#[derive(Debug)]
pub enum ErroAnexo {
    Io(io::Error),
    Json(String),
    /// Não dá para saber se a linha entrou. O próximo anexo relê o disco e resolve.
    Indeterminado {
        caminho: PathBuf,
        causa: String,
    },
}

impl fmt::Display for ErroAnexo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroAnexo::Io(e) => write!(f, "erro de entrada/saída: {e}"),
            ErroAnexo::Json(m) => write!(f, "linha inválida: {m}"),
            ErroAnexo::Indeterminado { caminho, causa } => {
                write!(
                    f,
                    "não dá para saber se a linha entrou em {}: {causa}",
                    caminho.display()
                )
            }
        }
    }
}

impl std::error::Error for ErroAnexo {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ErroAnexo::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for ErroAnexo {
    fn from(e: io::Error) -> Self {
        ErroAnexo::Io(e)
    }
}

/// A linha é a marca de um pedaço cortado?
pub fn e_marca_truncada(linha: &str) -> bool {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(linha) else {
        return false;
    };
    v.get("truncada").and_then(serde_json::Value::as_bool) == Some(true)
        && v.get("bytes").and_then(serde_json::Value::as_u64).is_some()
        && v.get("sha256")
            .and_then(serde_json::Value::as_str)
            .is_some()
}

/// fsync da pasta de `caminho` (só Unix; no Windows não faz nada: o NTFS já registra o rename no diário e o arquivo foi sincronizado).
pub fn sincronizar_pasta(caminho: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        let pasta = caminho
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        File::open(pasta)?.sync_all()
    }
    #[cfg(not(unix))]
    {
        let _ = caminho;
        Ok(())
    }
}

/// Parte que grava, isolada para testar falhas com um falso.
trait Gravador {
    fn write_all(&mut self, buf: &[u8]) -> io::Result<()>;
    fn set_len(&mut self, len: u64) -> io::Result<()>;
    fn sync_data(&mut self) -> io::Result<()>;
}

impl Gravador for File {
    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        Write::write_all(self, buf)
    }
    fn set_len(&mut self, len: u64) -> io::Result<()> {
        File::set_len(self, len)
    }
    fn sync_data(&mut self) -> io::Result<()> {
        File::sync_data(self)
    }
}

/// Grava `dados` no fim e sincroniza. Se falhar, tenta voltar ao tamanho de antes.
fn gravar_com_recupero<G: Gravador>(
    g: &mut G,
    tamanho_antes: u64,
    dados: &[u8],
    caminho: &Path,
) -> Result<(), ErroAnexo> {
    let resultado = g.write_all(dados).and_then(|()| g.sync_data());
    if let Err(e) = resultado {
        return match g.set_len(tamanho_antes).and_then(|()| g.sync_data()) {
            Ok(()) => Err(ErroAnexo::Io(e)),
            Err(e2) => Err(ErroAnexo::Indeterminado {
                caminho: caminho.to_path_buf(),
                causa: format!("falha ao gravar e ao voltar: {e2}"),
            }),
        };
    }
    Ok(())
}

/// Olha a cauda sem ler o arquivo inteiro: procura para trás em blocos de 64 KB.
/// Devolve o tamanho e os bytes depois do último `\n` (vazio se o arquivo termina em `\n`).
fn ler_cauda(arq: &mut File) -> io::Result<(u64, Vec<u8>)> {
    const BLOCO: u64 = 64 * 1024;
    let tamanho = arq.metadata()?.len();
    let mut inicio = tamanho;
    let mut cauda_em = 0;
    while inicio > 0 {
        let fim = inicio;
        inicio = fim.saturating_sub(BLOCO);
        let mut bloco = Vec::new();
        arq.seek(SeekFrom::Start(inicio))?;
        Read::by_ref(arq)
            .take(fim - inicio)
            .read_to_end(&mut bloco)?;
        if let Some(pos) = bloco.iter().rposition(|&b| b == b'\n') {
            cauda_em = inicio + pos as u64 + 1;
            break;
        }
    }
    let mut cauda = Vec::new();
    arq.seek(SeekFrom::Start(cauda_em))?;
    Read::by_ref(arq)
        .take(tamanho - cauda_em)
        .read_to_end(&mut cauda)?;
    Ok((tamanho, cauda))
}

/// O que gravar no lugar da cauda: só o `\n` que faltou (a linha está inteira) ou a marca.
/// Uma queda pode cortar um caractere ao meio, então bytes fora do UTF-8 também viram marca.
fn conserto(caminho: &Path, tamanho: u64, cauda: &[u8]) -> (u64, Vec<u8>, Reparo) {
    if cauda.is_empty() {
        return (tamanho, Vec::new(), Reparo::default());
    }
    if serde_json::from_slice::<serde_json::Value>(cauda).is_ok() {
        return (tamanho, b"\n".to_vec(), Reparo::default());
    }
    let truncados = cauda.len() as u64;
    tracing::warn!(
        "linha cortada no fim de {}: {truncados} bytes viraram marca",
        caminho.display()
    );
    let marca = serde_json::json!({
        "truncada": true,
        "bytes": truncados,
        "sha256": sha256_hex(cauda),
    });
    (
        tamanho - truncados,
        format!("{marca}\n").into_bytes(),
        Reparo { truncados },
    )
}

/// Conserta só a cauda (quem chama segura a própria trava entre processos).
/// Arquivo que não existe não é criado.
pub fn reparar_cauda(caminho: &Path) -> Result<Reparo, ErroAnexo> {
    let mut arq = match OpenOptions::new().read(true).write(true).open(caminho) {
        Ok(a) => a,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Reparo::default()),
        Err(e) => return Err(e.into()),
    };
    let (tamanho, cauda) = ler_cauda(&mut arq)?;
    let (destino, dados, reparo) = conserto(caminho, tamanho, &cauda);
    if !dados.is_empty() {
        arq.set_len(destino)?;
        arq.seek(SeekFrom::Start(destino))?;
        gravar_com_recupero(&mut arq, destino, &dados, caminho)?;
    }
    Ok(reparo)
}

fn sha256_hex(dados: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(dados);
    let mut s = String::with_capacity(64);
    for b in h.finalize() {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// Anexa uma linha JSON já pronta, com a trava do próprio arquivo.
pub fn anexar_linhas(caminho: &Path, linhas: &[String]) -> Result<Reparo, ErroAnexo> {
    for linha in linhas {
        if linha.contains('\n') || linha.contains('\r') {
            return Err(ErroAnexo::Json("linha com quebra de linha".to_string()));
        }
        if serde_json::from_str::<serde_json::Value>(linha).is_err() {
            return Err(ErroAnexo::Json("linha não é JSON".to_string()));
        }
    }
    if let Some(pai) = caminho.parent() {
        if !pai.as_os_str().is_empty() {
            fs::create_dir_all(pai)?;
        }
    }
    let mut arq = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(caminho)?;
    let criado = arq.metadata()?.len() == 0;
    #[cfg(unix)]
    {
        if let Err(e) = arq.lock() {
            if e.kind() != io::ErrorKind::Unsupported {
                return Err(ErroAnexo::Io(e));
            }
        }
    }
    let (tamanho, cauda) = ler_cauda(&mut arq)?;
    let (destino, mut dados, reparo) = conserto(caminho, tamanho, &cauda);
    for linha in linhas {
        dados.extend_from_slice(linha.as_bytes());
        dados.push(b'\n');
    }
    if dados.is_empty() {
        return Ok(reparo);
    }
    arq.set_len(destino)?;
    arq.seek(SeekFrom::Start(destino))?;
    gravar_com_recupero(&mut arq, destino, &dados, caminho)?;
    if criado {
        sincronizar_pasta(caminho)?;
    }
    Ok(reparo)
}

/// Anexa um valor JSON como uma linha.
pub fn anexar_jsonl(caminho: &Path, valor: &serde_json::Value) -> Result<Reparo, ErroAnexo> {
    let linha = serde_json::to_string(valor).map_err(|e| ErroAnexo::Json(e.to_string()))?;
    anexar_linhas(caminho, &[linha])
}
