#![forbid(unsafe_code)]

use std::fmt;
use std::io::{self, Read, Seek, SeekFrom};

/// Valor de metadado do GGUF.
#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    U8(u8),
    I8(i8),
    U16(u16),
    I16(i16),
    U32(u32),
    I32(i32),
    F32(f32),
    Bool(bool),
    Texto(String),
    Lista(Vec<Valor>),
    U64(u64),
    I64(i64),
    F64(f64),
}

impl Valor {
    /// Converte para `u64` quando o valor é inteiro sem sinal ou inteiro
    /// com sinal não negativo.
    pub fn como_u64(&self) -> Option<u64> {
        match self {
            Valor::U8(v) => Some(u64::from(*v)),
            Valor::I8(v) => u64::try_from(*v).ok(),
            Valor::U16(v) => Some(u64::from(*v)),
            Valor::I16(v) => u64::try_from(*v).ok(),
            Valor::U32(v) => Some(u64::from(*v)),
            Valor::I32(v) => u64::try_from(*v).ok(),
            Valor::U64(v) => Some(*v),
            Valor::I64(v) => u64::try_from(*v).ok(),
            _ => None,
        }
    }

    /// Converte para `f64` quando o valor é numérico.
    pub fn como_f64(&self) -> Option<f64> {
        match self {
            Valor::U8(v) => Some(f64::from(*v)),
            Valor::I8(v) => Some(f64::from(*v)),
            Valor::U16(v) => Some(f64::from(*v)),
            Valor::I16(v) => Some(f64::from(*v)),
            Valor::U32(v) => Some(f64::from(*v)),
            Valor::I32(v) => Some(f64::from(*v)),
            Valor::F32(v) => Some(f64::from(*v)),
            Valor::U64(v) => Some(*v as f64),
            Valor::I64(v) => Some(*v as f64),
            Valor::F64(v) => Some(*v),
            _ => None,
        }
    }

    /// Retorna o texto quando o valor é `Texto`.
    pub fn como_texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(t) => Some(t),
            _ => None,
        }
    }
}

/// Erros de leitura do GGUF.
#[derive(Debug)]
pub enum ErroGguf {
    Io(io::Error),
    Magic,
    Versao(u32),
    Formato(String),
}

impl fmt::Display for ErroGguf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroGguf::Io(e) => write!(f, "erro de io: {e}"),
            ErroGguf::Magic => write!(f, "magic inválido"),
            ErroGguf::Versao(v) => write!(f, "versão não suportada: {v}"),
            ErroGguf::Formato(m) => write!(f, "formato inválido: {m}"),
        }
    }
}

impl std::error::Error for ErroGguf {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ErroGguf::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for ErroGguf {
    fn from(e: io::Error) -> Self {
        ErroGguf::Io(e)
    }
}

/// Informações de um tensor do GGUF.
#[derive(Debug, Clone, PartialEq)]
pub struct InfoTensor {
    pub nome: String,
    pub dims: Vec<u64>,
    pub tipo: u32,
    pub posicao: u64,
    pub bytes: u64,
}

/// Bytes ocupados por `elementos` elementos do tipo ggml `tipo`.
/// Retorna `None` se o tipo é desconhecido ou os elementos não são
/// múltiplos do tamanho do bloco.
pub fn bytes_do_tipo(tipo: u32, elementos: u64) -> Option<u64> {
    match tipo {
        0 => Some(elementos.checked_mul(4)?),
        1 | 30 => Some(elementos.checked_mul(2)?),
        2 => bloco(elementos, 32, 18),
        3 => bloco(elementos, 32, 20),
        6 => bloco(elementos, 32, 22),
        7 => bloco(elementos, 32, 24),
        8 => bloco(elementos, 32, 34),
        10 => bloco(elementos, 256, 84),
        11 => bloco(elementos, 256, 110),
        12 => bloco(elementos, 256, 144),
        13 => bloco(elementos, 256, 176),
        14 => bloco(elementos, 256, 210),
        15 => bloco(elementos, 256, 292),
        _ => None,
    }
}

fn bloco(elementos: u64, tamanho_bloco: u64, bytes_bloco: u64) -> Option<u64> {
    if !elementos.is_multiple_of(tamanho_bloco) {
        return None;
    }
    (elementos / tamanho_bloco).checked_mul(bytes_bloco)
}

/// Arquivo GGUF lido (cabeçalho, metadados e infos dos tensores).
#[derive(Debug, Clone, PartialEq)]
pub struct Gguf {
    pub versao: u32,
    pub metadados: Vec<(String, Valor)>,
    pub tensores: Vec<InfoTensor>,
    pub inicio_dados: u64,
}

const MAGIC: u32 = 0x4655_4747;
const TAM_MAX_STRING: u64 = 1 << 20;
const MAX_ITENS_LISTA: u64 = 1 << 24;
const MAX_TENSORES: u64 = 1 << 20;
const MAX_METADADOS: u64 = 1 << 20;
const MAX_DIMS: u32 = 4;

impl Gguf {
    /// Lê o cabeçalho, os metadados e as infos dos tensores.
    pub fn ler<R: Read + Seek>(r: &mut R) -> Result<Gguf, ErroGguf> {
        let magic = ler_u32(r)?;
        if magic != MAGIC {
            return Err(ErroGguf::Magic);
        }
        let versao = ler_u32(r)?;
        if versao != 2 && versao != 3 {
            return Err(ErroGguf::Versao(versao));
        }
        let n_tensores = ler_u64(r)?;
        if n_tensores > MAX_TENSORES {
            return Err(ErroGguf::Formato(format!(
                "n_tensores {n_tensores} acima do limite"
            )));
        }
        let n_metadados = ler_u64(r)?;
        if n_metadados > MAX_METADADOS {
            return Err(ErroGguf::Formato(format!(
                "n_metadados {n_metadados} acima do limite"
            )));
        }

        let mut metadados = Vec::new();
        for _ in 0..n_metadados {
            let chave = ler_string(r)?;
            let tipo = ler_u32(r)?;
            let valor = ler_valor(r, tipo)?;
            metadados.push((chave, valor));
        }

        let mut brutos = Vec::new();
        for _ in 0..n_tensores {
            let nome = ler_string(r)?;
            let n_dims = ler_u32(r)?;
            if n_dims > MAX_DIMS {
                return Err(ErroGguf::Formato(format!(
                    "n_dims {n_dims} acima do limite"
                )));
            }
            let mut dims = Vec::with_capacity(n_dims as usize);
            for _ in 0..n_dims {
                dims.push(ler_u64(r)?);
            }
            let tipo = ler_u32(r)?;
            let offset = ler_u64(r)?;

            let elementos: u64 = dims
                .iter()
                .try_fold(1u64, |acc, &d| acc.checked_mul(d))
                .ok_or_else(|| ErroGguf::Formato("produto de dims estoura u64".into()))?;
            let bytes = bytes_do_tipo(tipo, elementos).ok_or_else(|| {
                ErroGguf::Formato(format!(
                    "tipo {tipo} inválido ou dims não múltiplas do bloco"
                ))
            })?;
            brutos.push((nome, dims, tipo, offset, bytes));
        }

        let fim_infos = r.stream_position()?;
        let alinhamento = metadados
            .iter()
            .find(|(c, _)| c == "general.alignment")
            .and_then(|(_, v)| v.como_u64())
            .filter(|&a| a > 0)
            .unwrap_or(32);
        let inicio_dados = alinhar(fim_infos, alinhamento);
        let tamanho_arquivo = r.seek(SeekFrom::End(0))?;
        let mut tensores = Vec::with_capacity(brutos.len());
        for (nome, dims, tipo, offset, bytes) in brutos {
            let posicao = inicio_dados
                .checked_add(offset)
                .ok_or_else(|| ErroGguf::Formato(format!("offset de {nome} estoura u64")))?;
            if posicao
                .checked_add(bytes)
                .is_none_or(|fim| fim > tamanho_arquivo)
            {
                return Err(ErroGguf::Formato(format!(
                    "tensor {nome} passa do fim do arquivo"
                )));
            }
            tensores.push(InfoTensor {
                nome,
                dims,
                tipo,
                posicao,
                bytes,
            });
        }
        Ok(Gguf {
            versao,
            metadados,
            tensores,
            inicio_dados,
        })
    }

    /// Busca um metadado pela chave.
    pub fn metadado(&self, chave: &str) -> Option<&Valor> {
        self.metadados
            .iter()
            .find(|(c, _)| c == chave)
            .map(|(_, v)| v)
    }

    /// Busca um tensor pelo nome.
    pub fn tensor(&self, nome: &str) -> Option<&InfoTensor> {
        self.tensores.iter().find(|t| t.nome == nome)
    }

    /// Lê apenas os bytes do tensor `nome`.
    pub fn ler_tensor<R: Read + Seek>(&self, r: &mut R, nome: &str) -> Result<Vec<u8>, ErroGguf> {
        let info = self
            .tensor(nome)
            .ok_or_else(|| ErroGguf::Formato(format!("tensor {nome} não encontrado")))?;
        r.seek(SeekFrom::Start(info.posicao))?;
        let mut buf = vec![0u8; info.bytes as usize];
        r.read_exact(&mut buf)?;
        Ok(buf)
    }
}

fn alinhar(pos: u64, alinhamento: u64) -> u64 {
    let resto = pos % alinhamento;
    if resto == 0 {
        pos
    } else {
        pos + (alinhamento - resto)
    }
}

fn ler_u32<R: Read + Seek>(r: &mut R) -> Result<u32, ErroGguf> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b)?;
    Ok(u32::from_le_bytes(b))
}

fn ler_u64<R: Read + Seek>(r: &mut R) -> Result<u64, ErroGguf> {
    let mut b = [0u8; 8];
    r.read_exact(&mut b)?;
    Ok(u64::from_le_bytes(b))
}

fn ler_string<R: Read + Seek>(r: &mut R) -> Result<String, ErroGguf> {
    let tamanho = ler_u64(r)?;
    if tamanho > TAM_MAX_STRING {
        return Err(ErroGguf::Formato(format!(
            "string de {tamanho} bytes acima do limite"
        )));
    }
    let mut buf = vec![0u8; tamanho as usize];
    r.read_exact(&mut buf)?;
    String::from_utf8(buf).map_err(|e| ErroGguf::Formato(format!("string não é UTF-8: {e}")))
}

fn ler_valor<R: Read + Seek>(r: &mut R, tipo: u32) -> Result<Valor, ErroGguf> {
    match tipo {
        0 => Ok(Valor::U8(ler_u32(r)? as u8)),
        1 => Ok(Valor::I8(ler_u32(r)? as i8)),
        2 => Ok(Valor::U16(ler_u32(r)? as u16)),
        3 => Ok(Valor::I16(ler_u32(r)? as i16)),
        4 => Ok(Valor::U32(ler_u32(r)?)),
        5 => Ok(Valor::I32(ler_u32(r)? as i32)),
        6 => Ok(Valor::F32(f32::from_bits(ler_u32(r)?))),
        7 => Ok(Valor::Bool(ler_u32(r)? != 0)),
        8 => Ok(Valor::Texto(ler_string(r)?)),
        9 => {
            let tipo_item = ler_u32(r)?;
            let n = ler_u64(r)?;
            if n > MAX_ITENS_LISTA {
                return Err(ErroGguf::Formato(format!(
                    "lista de {n} itens acima do limite"
                )));
            }
            let mut itens = Vec::with_capacity(n as usize);
            for _ in 0..n {
                itens.push(ler_valor(r, tipo_item)?);
            }
            Ok(Valor::Lista(itens))
        }
        10 => Ok(Valor::U64(ler_u64(r)?)),
        11 => Ok(Valor::I64(ler_u64(r)? as i64)),
        12 => Ok(Valor::F64(f64::from_bits(ler_u64(r)?))),
        _ => Err(ErroGguf::Formato(format!(
            "tipo de metadado desconhecido: {tipo}"
        ))),
    }
}
