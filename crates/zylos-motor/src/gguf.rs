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
        // Tipos IQ e ternários (tamanhos de bloco do ggml).
        16 => bloco(elementos, 256, 66),
        17 => bloco(elementos, 256, 74),
        18 => bloco(elementos, 256, 98),
        19 => bloco(elementos, 256, 50),
        20 => bloco(elementos, 32, 18),
        21 => bloco(elementos, 256, 110),
        22 => bloco(elementos, 256, 82),
        23 => bloco(elementos, 256, 136),
        29 => bloco(elementos, 256, 56),
        34 => bloco(elementos, 256, 54),
        35 => bloco(elementos, 256, 66),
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
/// Profundidade máxima de listas dentro de listas.
const MAX_PROFUNDIDADE: u32 = 4;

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
            let valor = ler_valor(r, tipo, 0)?;
            metadados.push((chave, valor));
        }

        let mut brutos = Vec::new();
        for _ in 0..n_tensores {
            let nome = ler_string(r)?;
            let n_dims = ler_u32(r)?;
            if n_dims == 0 || n_dims > MAX_DIMS {
                return Err(ErroGguf::Formato(format!("n_dims {n_dims} fora de 1 a 4")));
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
            .unwrap_or(32);
        if alinhamento == 0 || !alinhamento.is_power_of_two() {
            return Err(ErroGguf::Formato(format!(
                "general.alignment {alinhamento} não é potência de 2"
            )));
        }
        let inicio_dados = alinhar(fim_infos, alinhamento)
            .ok_or_else(|| ErroGguf::Formato("alinhamento estoura u64".into()))?;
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
        let tamanho_arquivo = r.seek(SeekFrom::End(0))?;
        if info
            .posicao
            .checked_add(info.bytes)
            .is_none_or(|fim| fim > tamanho_arquivo)
        {
            return Err(ErroGguf::Formato(format!(
                "tensor {nome} passa do fim do arquivo"
            )));
        }
        let tamanho = usize::try_from(info.bytes)
            .map_err(|_| ErroGguf::Formato(format!("tensor {nome} grande demais")))?;
        r.seek(SeekFrom::Start(info.posicao))?;
        let mut buf = vec![0u8; tamanho];
        r.read_exact(&mut buf)?;
        Ok(buf)
    }
}

fn alinhar(pos: u64, alinhamento: u64) -> Option<u64> {
    let resto = pos % alinhamento;
    if resto == 0 {
        Some(pos)
    } else {
        pos.checked_add(alinhamento - resto)
    }
}

fn ler_bytes<const N: usize, R: Read + Seek>(r: &mut R) -> Result<[u8; N], ErroGguf> {
    let mut b = [0u8; N];
    r.read_exact(&mut b)?;
    Ok(b)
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

fn ler_valor<R: Read + Seek>(r: &mut R, tipo: u32, profundidade: u32) -> Result<Valor, ErroGguf> {
    if profundidade > MAX_PROFUNDIDADE {
        return Err(ErroGguf::Formato("listas aninhadas demais".into()));
    }
    match tipo {
        // Tamanhos do GGUF: u8/i8/bool ocupam 1 byte, u16/i16 ocupam 2.
        0 => Ok(Valor::U8(ler_bytes::<1, _>(r)?[0])),
        1 => Ok(Valor::I8(i8::from_le_bytes(ler_bytes::<1, _>(r)?))),
        2 => Ok(Valor::U16(u16::from_le_bytes(ler_bytes::<2, _>(r)?))),
        3 => Ok(Valor::I16(i16::from_le_bytes(ler_bytes::<2, _>(r)?))),
        4 => Ok(Valor::U32(ler_u32(r)?)),
        5 => Ok(Valor::I32(ler_u32(r)? as i32)),
        6 => Ok(Valor::F32(f32::from_bits(ler_u32(r)?))),
        7 => match ler_bytes::<1, _>(r)?[0] {
            0 => Ok(Valor::Bool(false)),
            1 => Ok(Valor::Bool(true)),
            b => Err(ErroGguf::Formato(format!("bool com valor {b}"))),
        },
        8 => Ok(Valor::Texto(ler_string(r)?)),
        9 => {
            let tipo_item = ler_u32(r)?;
            let n = ler_u64(r)?;
            if tipo_item > 12 {
                return Err(ErroGguf::Formato(format!(
                    "tipo de item {tipo_item} desconhecido"
                )));
            }
            if n > MAX_ITENS_LISTA {
                return Err(ErroGguf::Formato(format!(
                    "lista de {n} itens acima do limite"
                )));
            }
            let mut itens = Vec::with_capacity(n as usize);
            for _ in 0..n {
                itens.push(ler_valor(r, tipo_item, profundidade + 1)?);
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

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};

    // Contador para gerar nomes de arquivos temporários únicos.
    static CONTADOR: AtomicU64 = AtomicU64::new(0);

    // Tipos de metadado do GGUF (mesma numeração do leitor).
    const T_U32: u32 = 4;
    const T_TEXTO: u32 = 8;

    // Tipos de tensor (mesma numeração do leitor).
    const T_F32: u32 = 0;
    const T_Q8_0: u32 = 8;
    const T_Q4_K: u32 = 12;

    /// Escreve um `u32` em little-endian.
    fn w_u32(buf: &mut Vec<u8>, v: u32) {
        buf.extend_from_slice(&v.to_le_bytes());
    }

    /// Escreve um `u64` em little-endian.
    fn w_u64(buf: &mut Vec<u8>, v: u64) {
        buf.extend_from_slice(&v.to_le_bytes());
    }

    /// Escreve uma string GGUF: `u64` com o tamanho seguido dos bytes UTF-8.
    fn w_string(buf: &mut Vec<u8>, s: &str) {
        w_u64(buf, s.len() as u64);
        buf.extend_from_slice(s.as_bytes());
    }

    /// Escreve um metadado de tipo `tipo` com a chave `chave`.
    fn w_metadado(buf: &mut Vec<u8>, chave: &str, tipo: u32, escrever: impl FnOnce(&mut Vec<u8>)) {
        w_string(buf, chave);
        w_u32(buf, tipo);
        escrever(buf);
    }

    /// Escreve a info de um tensor: nome, `n_dims`, dims, tipo e offset.
    fn w_info_tensor(buf: &mut Vec<u8>, nome: &str, dims: &[u64], tipo: u32, offset: u64) {
        w_string(buf, nome);
        w_u32(buf, dims.len() as u32);
        for &d in dims {
            w_u64(buf, d);
        }
        w_u32(buf, tipo);
        w_u64(buf, offset);
    }

    fn montar_gguf() -> Vec<u8> {
        let mut buf: Vec<u8> = Vec::new();
        w_u32(&mut buf, MAGIC);
        w_u32(&mut buf, 3);
        w_u64(&mut buf, 2);
        w_u64(&mut buf, 2);
        w_metadado(&mut buf, "general.alignment", T_U32, |b| w_u32(b, 32));
        w_metadado(&mut buf, "general.name", T_TEXTO, |b| {
            w_string(b, "modelo de teste")
        });
        w_info_tensor(&mut buf, "peso", &[4, 8], T_F32, 0);
        w_info_tensor(&mut buf, "q8", &[64], T_Q8_0, 128);
        let resto = buf.len() % 32;
        if resto != 0 {
            buf.resize(buf.len() + (32 - resto), 0);
        }
        // Dados F32: 32 valores 0.0..=31.0.
        for i in 0..32u32 {
            buf.extend_from_slice(&(i as f32).to_le_bytes());
        }
        // Dados Q8_0: 68 bytes com padrão reconhecível.
        for i in 0..68u32 {
            buf.push((i % 251) as u8);
        }
        buf
    }

    /// Cria um arquivo temporário com `conteudo` e devolve o caminho.
    fn escrever_temp(conteudo: &[u8]) -> std::path::PathBuf {
        let n = CONTADOR.fetch_add(1, Ordering::Relaxed);
        let caminho =
            std::env::temp_dir().join(format!("zylos_gguf_{}_{}.bin", std::process::id(), n));
        let mut arq = std::fs::File::create(&caminho).unwrap();
        arq.write_all(conteudo).unwrap();
        caminho
    }

    /// Lê o arquivo `caminho` com `Gguf::ler` e devolve o resultado.
    fn ler_arquivo(caminho: &std::path::Path) -> Result<Gguf, ErroGguf> {
        let mut arq = std::fs::File::open(caminho).unwrap();
        Gguf::ler(&mut arq)
    }

    #[test]
    fn le_nomes_dims_tipos_posicoes_e_bytes() {
        let bytes = montar_gguf();
        let caminho = escrever_temp(&bytes);
        let gguf = ler_arquivo(&caminho).unwrap();

        assert_eq!(gguf.versao, 3);
        assert_eq!(gguf.metadado("general.alignment"), Some(&Valor::U32(32)));
        assert_eq!(
            gguf.metadado("general.name"),
            Some(&Valor::Texto("modelo de teste".to_string()))
        );
        assert_eq!(gguf.metadado("inexistente"), None);

        let peso = gguf.tensor("peso").unwrap();
        assert_eq!(peso.nome, "peso");
        assert_eq!(peso.dims, vec![4, 8]);
        assert_eq!(peso.tipo, T_F32);
        assert_eq!(peso.bytes, 128);
        assert_eq!(peso.posicao, gguf.inicio_dados);

        let q8 = gguf.tensor("q8").unwrap();
        assert_eq!(q8.nome, "q8");
        assert_eq!(q8.dims, vec![64]);
        assert_eq!(q8.tipo, T_Q8_0);
        assert_eq!(q8.bytes, 68);
        assert_eq!(q8.posicao, gguf.inicio_dados + 128);

        assert_eq!(gguf.tensor("inexistente"), None);

        std::fs::remove_file(&caminho).unwrap();
    }

    #[test]
    fn ler_tensor_devolve_os_bytes_certos() {
        let bytes = montar_gguf();
        let caminho = escrever_temp(&bytes);
        let gguf = ler_arquivo(&caminho).unwrap();

        let mut arq = std::fs::File::open(&caminho).unwrap();
        let peso = gguf.ler_tensor(&mut arq, "peso").unwrap();
        assert_eq!(peso.len(), 128);
        for (i, chunk) in peso.as_chunks::<4>().0.iter().enumerate() {
            let v = f32::from_le_bytes(*chunk);
            assert_eq!(v, i as f32);
        }

        let q8 = gguf.ler_tensor(&mut arq, "q8").unwrap();
        assert_eq!(q8.len(), 68);
        for (i, &b) in q8.iter().enumerate() {
            assert_eq!(b, (i % 251) as u8);
        }

        assert!(matches!(
            gguf.ler_tensor(&mut arq, "inexistente"),
            Err(ErroGguf::Formato(_))
        ));

        std::fs::remove_file(&caminho).unwrap();
    }

    #[test]
    fn tipos_pequenos_ocupam_1_e_2_bytes() {
        let mut buf = Vec::new();
        w_u32(&mut buf, MAGIC);
        w_u32(&mut buf, 3);
        w_u64(&mut buf, 0);
        w_u64(&mut buf, 4);
        w_metadado(&mut buf, "a.bool", 7, |b| b.push(1));
        w_metadado(&mut buf, "a.u8", 0, |b| b.push(200));
        w_metadado(&mut buf, "a.i16", 3, |b| {
            b.extend_from_slice(&(-5i16).to_le_bytes())
        });
        w_metadado(&mut buf, "a.fim", 8, |b| w_string(b, "ok"));
        let gguf = Gguf::ler(&mut std::io::Cursor::new(&buf)).unwrap();
        assert_eq!(gguf.metadado("a.bool"), Some(&Valor::Bool(true)));
        assert_eq!(gguf.metadado("a.u8"), Some(&Valor::U8(200)));
        assert_eq!(gguf.metadado("a.i16"), Some(&Valor::I16(-5)));
        assert_eq!(gguf.metadado("a.fim"), Some(&Valor::Texto("ok".into())));
    }

    #[test]
    fn magic_errado_da_erro_magic() {
        let mut bytes = montar_gguf();
        bytes[0] = 0x00;
        let caminho = escrever_temp(&bytes);
        let erro = ler_arquivo(&caminho).unwrap_err();
        assert!(matches!(erro, ErroGguf::Magic));
        std::fs::remove_file(&caminho).unwrap();
    }

    #[test]
    fn versao_1_da_erro_versao() {
        let mut bytes = montar_gguf();
        bytes[4..8].copy_from_slice(&1u32.to_le_bytes());
        let caminho = escrever_temp(&bytes);
        let erro = ler_arquivo(&caminho).unwrap_err();
        assert!(matches!(erro, ErroGguf::Versao(1)));
        std::fs::remove_file(&caminho).unwrap();
    }

    #[test]
    fn truncar_em_10_pontos_da_erro_sem_panico() {
        let bytes = montar_gguf();
        // 10 pontos: dentro do cabeçalho, metadados, infos e dados.
        let pontos = [1usize, 4, 8, 12, 20, 40, 80, 120, 200, bytes.len() - 1];
        for &p in &pontos {
            let caminho = escrever_temp(&bytes[..p]);
            let resultado = ler_arquivo(&caminho);
            assert!(
                resultado.is_err(),
                "truncamento em {p} deveria dar Err, deu Ok"
            );
            std::fs::remove_file(&caminho).unwrap();
        }
    }

    #[test]
    fn bytes_do_tipo_q4k_e_nao_multiplos() {
        // Q4_K: 256 elementos -> 144 bytes.
        assert_eq!(bytes_do_tipo(T_Q4_K, 256), Some(144));
        assert_eq!(bytes_do_tipo(T_Q4_K, 512), Some(288));
        // Elementos não múltiplos do bloco -> None.
        assert_eq!(bytes_do_tipo(T_Q4_K, 255), None);
        assert_eq!(bytes_do_tipo(T_Q4_K, 257), None);
        assert_eq!(bytes_do_tipo(T_Q8_0, 63), None);
        assert_eq!(bytes_do_tipo(T_Q8_0, 65), None);
        // F32: qualquer quantidade.
        assert_eq!(bytes_do_tipo(T_F32, 32), Some(128));
        // Tipo desconhecido -> None.
        assert_eq!(bytes_do_tipo(99, 256), None);
    }
}
