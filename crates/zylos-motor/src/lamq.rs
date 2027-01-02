//! Leitor dos especialistas do formato "qwen4-packed-1" do LookAtMyQuant
//! (projeto ShinMegamiBoson/lookatmyquant, licença MIT).
//!
//! Formato e decodificação portados de ShinMegamiBoson/lookatmyquant
//! (MIT License, Copyright (c) 2026 Shin Megami Boson).
//!
//! O arquivo de camada é um safetensors comum: 8 bytes u64 LE com o
//! tamanho N do cabeçalho JSON, depois o JSON, depois os dados; os
//! `data_offsets` são relativos ao fim do cabeçalho. Os especialistas
//! usam trellis rtrK (K = 2, 3 ou 4 bits por peso), com rotação de
//! entrada por FWHT com sinais e rotação de saída opcional.

use std::collections::HashMap;
use std::fmt;
use std::fs::File;
use std::io;
use std::path::Path;
use std::sync::Arc;

use memmap2::Mmap;
use serde::Deserialize;

/// Erros do leitor do formato qwen4-packed-1.
#[derive(Debug)]
pub enum ErroLamq {
    Io(io::Error),
    Cabecalho(String),
    TensorAusente(String),
    TensorInvalido(String),
    FormatoNaoSuportado(u8),
    RotacaoSaidaNaoSuportada,
    EidsDivergentes,
    TamanhoInvalido(String),
    FormatoInvalido(String),
}

impl fmt::Display for ErroLamq {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroLamq::Io(e) => write!(f, "erro de E/S: {e}"),
            ErroLamq::Cabecalho(m) => write!(f, "cabeçalho inválido: {m}"),
            ErroLamq::TensorAusente(n) => write!(f, "tensor ausente: {n}"),
            ErroLamq::TensorInvalido(m) => write!(f, "tensor inválido: {m}"),
            ErroLamq::FormatoNaoSuportado(id) => {
                write!(f, "formato não suportado: {id}")
            }
            ErroLamq::RotacaoSaidaNaoSuportada => {
                write!(f, "rotação de saída ainda não suportada")
            }
            ErroLamq::EidsDivergentes => write!(f, "eids divergem dos slots"),
            ErroLamq::TamanhoInvalido(m) => write!(f, "tamanho inválido: {m}"),
            ErroLamq::FormatoInvalido(m) => write!(f, "formato inválido: {m}"),
        }
    }
}

impl std::error::Error for ErroLamq {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ErroLamq::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for ErroLamq {
    fn from(e: io::Error) -> Self {
        ErroLamq::Io(e)
    }
}

/// Trellis rtrK: K bits por peso, estado de 12 bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trellis {
    Rtr2,
    Rtr3,
    Rtr4,
}

impl Trellis {
    /// Bits por peso.
    pub fn bits(self) -> usize {
        match self {
            Trellis::Rtr2 => 2,
            Trellis::Rtr3 => 3,
            Trellis::Rtr4 => 4,
        }
    }

    /// Id do formato: 1 = rtr2, 2 = rtr3, 3 = rtr4.
    pub fn de_id(id: u8) -> Option<Self> {
        match id {
            1 => Some(Trellis::Rtr2),
            2 => Some(Trellis::Rtr3),
            3 => Some(Trellis::Rtr4),
            _ => None,
        }
    }

    /// Nome do formato, como aparece no nome dos tensores.
    pub fn nome(self) -> &'static str {
        match self {
            Trellis::Rtr2 => "rtr2",
            Trellis::Rtr3 => "rtr3",
            Trellis::Rtr4 => "rtr4",
        }
    }

    /// Palavras u32 por linha de `n` colunas (erro se `n * K` não for múltiplo de 32).
    pub fn palavras_por_linha(self, n: usize) -> Result<usize, ErroLamq> {
        palavras_por_linha_de(self, n)
    }
}

/// Palavras u32 por linha de `n` colunas para um trellis.
fn palavras_por_linha_de(t: Trellis, n: usize) -> Result<usize, ErroLamq> {
    let total = n
        .checked_mul(t.bits())
        .ok_or_else(|| ErroLamq::TamanhoInvalido("n * bits estoura usize".to_string()))?;
    if total % 32 != 0 {
        return Err(ErroLamq::TamanhoInvalido(format!(
            "n * K = {total} não é múltiplo de 32"
        )));
    }
    Ok(total / 32)
}

/// Tabelas de lookup F32 [4096] do arquivo `luts.safetensors`.
pub struct Tabelas {
    rtr2: Arc<[f32; 4096]>,
    rtr3: Arc<[f32; 4096]>,
    rtr4: Arc<[f32; 4096]>,
}

impl Tabelas {
    /// Tabela compartilhada (para guardar junto de uma matriz).
    pub fn compartilhada(&self, t: Trellis) -> Arc<[f32; 4096]> {
        match t {
            Trellis::Rtr2 => Arc::clone(&self.rtr2),
            Trellis::Rtr3 => Arc::clone(&self.rtr3),
            Trellis::Rtr4 => Arc::clone(&self.rtr4),
        }
    }

    /// Abre `luts.safetensors` e carrega as tabelas rtr2, rtr3 e rtr4.
    pub fn abrir(caminho: &Path) -> Result<Self, ErroLamq> {
        let mapa = abrir_mapa(caminho)?;
        let cab = ler_cabecalho(&mapa)?;
        let rtr2 = ler_f32(&mapa, &cab, "rtr2")?;
        let rtr3 = ler_f32(&mapa, &cab, "rtr3")?;
        let rtr4 = ler_f32(&mapa, &cab, "rtr4")?;
        Ok(Tabelas {
            rtr2: Arc::new(rtr2.try_into().map_err(|_| {
                ErroLamq::TamanhoInvalido("rtr2 deve ter 4096 elementos".to_string())
            })?),
            rtr3: Arc::new(rtr3.try_into().map_err(|_| {
                ErroLamq::TamanhoInvalido("rtr3 deve ter 4096 elementos".to_string())
            })?),
            rtr4: Arc::new(rtr4.try_into().map_err(|_| {
                ErroLamq::TamanhoInvalido("rtr4 deve ter 4096 elementos".to_string())
            })?),
        })
    }

    /// Tabela de lookup do trellis pedido.
    pub fn de(&self, t: Trellis) -> &[f32; 4096] {
        match t {
            Trellis::Rtr2 => &self.rtr2,
            Trellis::Rtr3 => &self.rtr3,
            Trellis::Rtr4 => &self.rtr4,
        }
    }
}

/// Mapeia um arquivo só para leitura.
#[allow(unsafe_code, reason = "mapear arquivo é unsafe em qualquer biblioteca")]
fn abrir_mapa(caminho: &Path) -> Result<Mmap, ErroLamq> {
    let arquivo = File::open(caminho)?;
    // SAFETY: os arquivos do modelo são só lidos; se outro processo os truncar durante o uso,
    // o mapeamento pode falhar, como em todo leitor de pesos do motor.
    Ok(unsafe { Mmap::map(&arquivo)? })
}

/// Converte um f16 (bits u16) para f32, incluindo subnormais, inf e nan.
fn f16_para_f32(bits: u16) -> f32 {
    let negativo = bits & 0x8000 != 0;
    let expoente = u32::from((bits >> 10) & 0x1f);
    let fracao = u32::from(bits & 0x3ff);
    let valor = match expoente {
        // Zero ou subnormal: fracao * 2^-24.
        0 => fracao as f32 * (1.0 / 16_777_216.0),
        31 if fracao == 0 => f32::INFINITY,
        31 => f32::NAN,
        _ => f32::from_bits(((expoente + 112) << 23) | (fracao << 13)),
    };
    if negativo {
        -valor
    } else {
        valor
    }
}

/// Estado de 12 bits da coluna `j` de uma linha de `n` colunas.
fn estado_da_coluna(t: Trellis, palavras: &[u32], n: usize, j: usize) -> u16 {
    let k = t.bits();
    let b = (n - 1 - j) * k;
    let palavra = b / 32;
    let desloc = b % 32;
    let mut janela: u64 = palavras.get(palavra).copied().unwrap_or(0) as u64;
    if desloc + 12 > 32 {
        janela |= (palavras.get(palavra + 1).copied().unwrap_or(0) as u64) << 32;
    }
    ((janela >> desloc) & 0xfff) as u16
}

/// Decodifica uma linha de trellis para `saida` (n = saida.len()).
/// Cada peso é `lut[estado] * escala`.
pub fn decodificar_linha(
    t: Trellis,
    palavras: &[u32],
    escala: f32,
    lut: &[f32; 4096],
    saida: &mut [f32],
) {
    let n = saida.len();
    for (j, s) in saida.iter_mut().enumerate() {
        *s = lut[estado_da_coluna(t, palavras, n, j) as usize] * escala;
    }
}

/// Soma `lut[estado] * x[j]` sobre a linha, sem montar a linha inteira.
/// Anda da última coluna para a primeira mantendo uma janela de bits.
pub fn produto_linha(t: Trellis, palavras: &[u32], lut: &[f32; 4096], x: &[f32]) -> f32 {
    let x_estados: Vec<f32> = x.iter().rev().copied().collect();
    produto_estados(t, palavras, lut, &x_estados)
}

/// Soma `lut[estado_i] * x_estados[i]`, com os estados na ordem dos bits (o `i`-ésimo estado é o
/// da coluna n-1-i). Usa AVX2 quando o processador tem.
fn produto_estados(t: Trellis, palavras: &[u32], lut: &[f32; 4096], x_estados: &[f32]) -> f32 {
    #[cfg(target_arch = "x86_64")]
    if simd::disponivel() {
        return match t {
            Trellis::Rtr2 => simd::produto::<2>(palavras, lut, x_estados),
            Trellis::Rtr3 => simd::produto::<3>(palavras, lut, x_estados),
            Trellis::Rtr4 => simd::produto::<4>(palavras, lut, x_estados),
        };
    }
    match t {
        Trellis::Rtr2 => estados_escalar::<2>(palavras, lut, x_estados, 0),
        Trellis::Rtr3 => estados_escalar::<3>(palavras, lut, x_estados, 0),
        Trellis::Rtr4 => estados_escalar::<4>(palavras, lut, x_estados, 0),
    }
}

/// Estado `i` (começa no bit `i*K`, zeros depois da última palavra).
#[inline(always)]
fn estado_k<const K: usize>(palavras: &[u32], i: usize) -> usize {
    let b = i * K;
    let w = b >> 5;
    let palavra = |w: usize| u64::from(palavras.get(w).copied().unwrap_or(0));
    let janela = palavra(w) | (palavra(w + 1) << 32);
    ((janela >> (b & 31)) & 0xfff) as usize
}

/// Versão escalar a partir do estado `de`.
fn estados_escalar<const K: usize>(
    palavras: &[u32],
    lut: &[f32; 4096],
    x_estados: &[f32],
    de: usize,
) -> f32 {
    let mut acc = [0.0f32; 4];
    for (i, &xi) in x_estados.iter().enumerate().skip(de) {
        acc[i & 3] += lut[estado_k::<K>(palavras, i)] * xi;
    }
    (acc[0] + acc[1]) + (acc[2] + acc[3])
}

#[cfg(target_arch = "x86_64")]
#[allow(
    unsafe_code,
    reason = "intrínsecos AVX2, chamados só depois de detectar o recurso"
)]
mod simd {
    use std::arch::x86_64::*;
    use std::sync::OnceLock;

    pub(super) fn disponivel() -> bool {
        static TEM: OnceLock<bool> = OnceLock::new();
        *TEM.get_or_init(|| is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma"))
    }

    /// Oito estados por vez: dois blocos de 4 lidos de uma janela de 64 bits, índices com
    /// deslocamento variável e busca na tabela com gather.
    pub(super) fn produto<const K: usize>(palavras: &[u32], lut: &[f32; 4096], x: &[f32]) -> f32 {
        // SAFETY: `disponivel()` confirmou AVX2 e FMA antes desta chamada.
        unsafe { produto_avx2::<K>(palavras, lut, x) }
    }

    #[target_feature(enable = "avx2,fma")]
    unsafe fn produto_avx2<const K: usize>(palavras: &[u32], lut: &[f32; 4096], x: &[f32]) -> f32 {
        let k = K as i32;
        let desloc = _mm256_setr_epi32(0, k, 2 * k, 3 * k, 0, k, 2 * k, 3 * k);
        let mascara = _mm256_set1_epi32(0xfff);
        let mut acc0 = _mm256_setzero_ps();
        let mut acc1 = _mm256_setzero_ps();
        let grupos = x.len() / 8;
        let mut g = 0;
        while g < grupos {
            let b = g * 8 * K;
            let w = b >> 5;
            // A janela de 64 bits precisa de 7K+12 bits válidos; as duas palavras seguintes
            // precisam existir (no fim da linha, a versão escalar completa com zeros).
            if w + 1 >= palavras.len() {
                break;
            }
            let janela = (u64::from(palavras[w]) | (u64::from(palavras[w + 1]) << 32)) >> (b & 31);
            let baixo = janela as u32 as i32;
            let alto = (janela >> (4 * K)) as u32 as i32;
            let v = _mm256_setr_epi32(baixo, baixo, baixo, baixo, alto, alto, alto, alto);
            let idx = _mm256_and_si256(_mm256_srlv_epi32(v, desloc), mascara);
            // SAFETY: os índices têm 12 bits (< 4096 = tamanho da tabela).
            let pesos = unsafe { _mm256_i32gather_ps::<4>(lut.as_ptr(), idx) };
            // SAFETY: g*8+8 <= x.len() porque g < x.len()/8.
            let xs = unsafe { _mm256_loadu_ps(x.as_ptr().add(g * 8)) };
            if g & 1 == 0 {
                acc0 = _mm256_fmadd_ps(pesos, xs, acc0);
            } else {
                acc1 = _mm256_fmadd_ps(pesos, xs, acc1);
            }
            g += 1;
        }
        let acc = _mm256_add_ps(acc0, acc1);
        let mut partes = [0.0f32; 8];
        // SAFETY: `partes` tem 8 f32.
        unsafe { _mm256_storeu_ps(partes.as_mut_ptr(), acc) };
        let soma: f32 = partes.iter().sum();
        soma + super::estados_escalar::<K>(palavras, lut, x, g * 8)
    }
}

/// Rotação de entrada em lugar: `x = FWHT(s ⊙ x) / sqrt(n)`.
/// FWHT de Sylvester sem normalização no laço (passo h = 1, 2, 4, ...).
pub fn rodar(x: &mut [f32], sinais: &[f32]) {
    let n = x.len();
    assert!(n.is_power_of_two(), "rodar: {n} não é potência de 2");
    assert_eq!(
        sinais.len(),
        n,
        "rodar: sinais e vetor de tamanhos diferentes"
    );
    for i in 0..n {
        x[i] *= sinais[i];
    }
    let mut h = 1usize;
    while h < n {
        let mut base = 0usize;
        while base < n {
            for off in 0..h {
                let a = base + off;
                let b = a + h;
                let va = x[a];
                let vb = x[b];
                x[a] = va + vb;
                x[b] = va - vb;
            }
            base += 2 * h;
        }
        h <<= 1;
    }
    let inv = 1.0 / (n as f32).sqrt();
    for v in x.iter_mut() {
        *v *= inv;
    }
}

/// Matriz de trellis: códigos empacotados e escalas por linha.
pub struct MatrizTrellis {
    pub formato: Trellis,
    pub linhas: usize,
    pub colunas: usize,
    pub palavras: Vec<u32>,
    pub escalas: Vec<f32>,
}

impl MatrizTrellis {
    /// Aplica a matriz: `y[r] = escala[r] * Σ_j lut[estado(r, j)] * x[j]`.
    pub fn aplicar(&self, lut: &[f32; 4096], x: &[f32], y: &mut [f32]) {
        debug_assert_eq!(self.linhas, y.len());
        debug_assert_eq!(self.colunas, x.len());
        let palavras_por_linha = self.palavras.len() / self.linhas.max(1);
        // O estado `i` da linha é o da coluna n-1-i: invertemos x uma vez por matriz.
        let x_estados: Vec<f32> = x.iter().rev().copied().collect();
        let linhas = self.palavras.chunks_exact(palavras_por_linha.max(1));
        for ((saida, escala), palavras) in y.iter_mut().zip(&self.escalas).zip(linhas) {
            *saida = escala * produto_estados(self.formato, palavras, lut, &x_estados);
        }
    }
}

/// Especialista decodificado: gu (2I linhas) e dn (H linhas).
pub struct EspecialistaLamq {
    pub gu: MatrizTrellis,
    pub dn: MatrizTrellis,
    pub sinais_dn: Vec<f32>,
}

impl EspecialistaLamq {
    /// Passos 2 a 5: gu com entrada já rodada, silu(g) * u, rotação dn
    /// e dn. `xr` é a entrada já rodada com os sinais gu da camada.
    pub fn aplicar(&self, tabelas: &Tabelas, xr: &[f32], y: &mut [f32]) {
        let i = self.gu.linhas / 2;
        let mut gu = vec![0.0f32; self.gu.linhas];
        self.gu.aplicar(tabelas.de(self.gu.formato), xr, &mut gu);
        let mut h = vec![0.0f32; i];
        for r in 0..i {
            let g = gu[r];
            let u = gu[i + r];
            h[r] = (g / (1.0 + (-g).exp())) * u;
        }
        rodar(&mut h, &self.sinais_dn);
        self.dn.aplicar(tabelas.de(self.dn.formato), &h, y);
    }
}

// ---------- leitura do safetensors ----------

#[derive(Debug, Deserialize)]
struct EntradaCabecalho {
    dtype: String,
    shape: Vec<usize>,
    data_offsets: [usize; 2],
}

type Cabecalho = HashMap<String, EntradaCabecalho>;

fn ler_cabecalho(mapa: &Mmap) -> Result<Cabecalho, ErroLamq> {
    if mapa.len() < 8 {
        return Err(ErroLamq::Cabecalho("arquivo menor que 8 bytes".to_string()));
    }
    let n = u64::from_le_bytes(mapa[0..8].try_into().unwrap()) as usize;
    let fim = 8usize
        .checked_add(n)
        .ok_or_else(|| ErroLamq::Cabecalho("cabeçalho estoura o arquivo".to_string()))?;
    if fim > mapa.len() {
        return Err(ErroLamq::Cabecalho(
            "cabeçalho estoura o arquivo".to_string(),
        ));
    }
    let bruto: HashMap<String, serde_json::Value> = serde_json::from_slice(&mapa[8..fim])
        .map_err(|e| ErroLamq::Cabecalho(format!("JSON inválido: {e}")))?;
    let mut cab = Cabecalho::new();
    for (nome, valor) in bruto {
        if nome == "__metadata__" {
            continue;
        }
        let mut entrada: EntradaCabecalho = serde_json::from_value(valor)
            .map_err(|e| ErroLamq::Cabecalho(format!("{nome}: {e}")))?;
        // Os offsets do safetensors são relativos ao fim do cabeçalho: guardamos absolutos.
        for o in &mut entrada.data_offsets {
            *o = o
                .checked_add(fim)
                .ok_or_else(|| ErroLamq::Cabecalho(format!("{nome}: offset estoura")))?;
        }
        cab.insert(nome, entrada);
    }
    Ok(cab)
}

fn fatia<'a>(mapa: &'a Mmap, cab: &Cabecalho, nome: &str) -> Result<&'a [u8], ErroLamq> {
    let entrada = cab
        .get(nome)
        .ok_or_else(|| ErroLamq::TensorAusente(nome.to_string()))?;
    let [ini, fim] = entrada.data_offsets;
    if ini > fim || fim > mapa.len() {
        return Err(ErroLamq::TensorInvalido(format!(
            "{nome}: offsets {ini}..{fim} fora do arquivo de {} bytes",
            mapa.len()
        )));
    }
    Ok(&mapa[ini..fim])
}

fn ler_u8(mapa: &Mmap, cab: &Cabecalho, nome: &str) -> Result<Vec<u8>, ErroLamq> {
    ler_bytes(mapa, cab, nome, "U8")
}

fn ler_bytes(mapa: &Mmap, cab: &Cabecalho, nome: &str, dtype: &str) -> Result<Vec<u8>, ErroLamq> {
    let entrada = cab
        .get(nome)
        .ok_or_else(|| ErroLamq::TensorAusente(nome.to_string()))?;
    if entrada.dtype != dtype {
        return Err(ErroLamq::TensorInvalido(format!(
            "{nome}: dtype esperado {dtype}, encontrado {}",
            entrada.dtype
        )));
    }
    let bytes = fatia(mapa, cab, nome)?;
    let esperado: usize = entrada
        .shape
        .iter()
        .try_fold(1usize, |a, &d| a.checked_mul(d))
        .ok_or_else(|| ErroLamq::TensorInvalido(format!("{nome}: shape estoura usize")))?;
    if bytes.len() != esperado {
        return Err(ErroLamq::TensorInvalido(format!(
            "{nome}: {} bytes para {esperado} elementos",
            bytes.len()
        )));
    }
    Ok(bytes.to_vec())
}

fn ler_i8(mapa: &Mmap, cab: &Cabecalho, nome: &str) -> Result<Vec<i8>, ErroLamq> {
    let bytes = ler_bytes(mapa, cab, nome, "I8")?;
    Ok(bytes.iter().map(|&b| b as i8).collect())
}

fn ler_i32(mapa: &Mmap, cab: &Cabecalho, nome: &str) -> Result<Vec<i32>, ErroLamq> {
    let entrada = cab
        .get(nome)
        .ok_or_else(|| ErroLamq::TensorAusente(nome.to_string()))?;
    if entrada.dtype != "I32" {
        return Err(ErroLamq::TensorInvalido(format!(
            "{nome}: dtype esperado I32, encontrado {}",
            entrada.dtype
        )));
    }
    let bytes = fatia(mapa, cab, nome)?;
    let esperado: usize = entrada
        .shape
        .iter()
        .try_fold(1usize, |a, &d| a.checked_mul(d))
        .ok_or_else(|| ErroLamq::TensorInvalido(format!("{nome}: shape estoura usize")))?;
    if bytes.len() != esperado * 4 {
        return Err(ErroLamq::TensorInvalido(format!(
            "{nome}: {} bytes para {esperado} elementos I32",
            bytes.len()
        )));
    }
    Ok(bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| i32::from_le_bytes(*c))
        .collect())
}

fn ler_f32(mapa: &Mmap, cab: &Cabecalho, nome: &str) -> Result<Vec<f32>, ErroLamq> {
    let entrada = cab
        .get(nome)
        .ok_or_else(|| ErroLamq::TensorAusente(nome.to_string()))?;
    if entrada.dtype != "F32" {
        return Err(ErroLamq::TensorInvalido(format!(
            "{nome}: dtype esperado F32, encontrado {}",
            entrada.dtype
        )));
    }
    let bytes = fatia(mapa, cab, nome)?;
    let esperado: usize = entrada
        .shape
        .iter()
        .try_fold(1usize, |a, &d| a.checked_mul(d))
        .ok_or_else(|| ErroLamq::TensorInvalido(format!("{nome}: shape estoura usize")))?;
    if bytes.len() != esperado * 4 {
        return Err(ErroLamq::TensorInvalido(format!(
            "{nome}: {} bytes para {esperado} elementos F32",
            bytes.len()
        )));
    }
    Ok(bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| f32::from_le_bytes(*c))
        .collect())
}

/// Camada de especialistas do formato qwen4-packed-1.
pub struct CamadaLamq {
    mapa: Mmap,
    cabecalho: Cabecalho,
    sinais_gu: Vec<f32>,
    quantos: usize,
    /// Formato e slot de cada especialista, lados gu e dn (lidos uma vez ao abrir).
    fmt_gu: Vec<u8>,
    fmt_dn: Vec<u8>,
    slot_gu: Vec<i32>,
    slot_dn: Vec<i32>,
}

impl CamadaLamq {
    /// Abre o arquivo da camada e lê os sinais gu comuns.
    pub fn abrir(caminho: &Path) -> Result<Self, ErroLamq> {
        let mapa = abrir_mapa(caminho)?;
        let cabecalho = ler_cabecalho(&mapa)?;
        let sinais = ler_i8(&mapa, &cabecalho, "exp.gu.s_in")?;
        let sinais_gu: Vec<f32> = sinais.iter().map(|&s| s as f32).collect();
        let fmt_gu = ler_u8(&mapa, &cabecalho, "exp.gu.fmt")?;
        let fmt_dn = ler_u8(&mapa, &cabecalho, "exp.dn.fmt")?;
        let slot_gu = ler_i32(&mapa, &cabecalho, "exp.gu.slot")?;
        let slot_dn = ler_i32(&mapa, &cabecalho, "exp.dn.slot")?;
        let quantos = fmt_gu.len();
        if [fmt_dn.len(), slot_gu.len(), slot_dn.len()] != [quantos; 3] {
            return Err(ErroLamq::TensorInvalido(
                "exp.*.fmt e exp.*.slot com tamanhos diferentes".to_string(),
            ));
        }
        if !sinais_gu.len().is_power_of_two() {
            return Err(ErroLamq::TensorInvalido(format!(
                "exp.gu.s_in com {} sinais (precisa ser potência de 2)",
                sinais_gu.len()
            )));
        }
        Ok(CamadaLamq {
            mapa,
            cabecalho,
            sinais_gu,
            quantos,
            fmt_gu,
            fmt_dn,
            slot_gu,
            slot_dn,
        })
    }

    /// Número de especialistas da camada.
    pub fn quantos(&self) -> usize {
        self.quantos
    }

    /// Passo 1: roda a entrada com os sinais gu da camada.
    pub fn rodar_entrada(&self, x: &[f32]) -> Vec<f32> {
        let mut copia = x.to_vec();
        rodar(&mut copia, &self.sinais_gu);
        copia
    }

    /// Decodifica o especialista `e`, copiando só os seus bytes.
    pub fn especialista(&self, e: usize) -> Result<EspecialistaLamq, ErroLamq> {
        if e >= self.quantos {
            return Err(ErroLamq::TensorInvalido(format!(
                "especialista {e} fora de 0..{}",
                self.quantos
            )));
        }
        let fmt_gu = self.fmt_gu[e];
        let fmt_dn = self.fmt_dn[e];
        let formato_gu = Trellis::de_id(fmt_gu).ok_or(ErroLamq::FormatoNaoSuportado(fmt_gu))?;
        let formato_dn = Trellis::de_id(fmt_dn).ok_or(ErroLamq::FormatoNaoSuportado(fmt_dn))?;
        let slot_gu = self.slot_gu[e];
        let slot_dn = self.slot_dn[e];
        if slot_gu < 0 || slot_dn < 0 {
            return Err(ErroLamq::TensorInvalido(format!(
                "slot negativo para o especialista {e}"
            )));
        }
        let slot_gu = slot_gu as usize;
        let slot_dn = slot_dn as usize;
        // Rotação de saída ligada?
        for t in [Trellis::Rtr2, Trellis::Rtr3, Trellis::Rtr4] {
            let nome = format!("exp.gu.{}.s_out_bits", t.nome());
            if self.cabecalho.contains_key(&nome) {
                return Err(ErroLamq::RotacaoSaidaNaoSuportada);
            }
            let nome = format!("exp.dn.{}.s_out_bits", t.nome());
            if self.cabecalho.contains_key(&nome) {
                return Err(ErroLamq::RotacaoSaidaNaoSuportada);
            }
        }
        let gu = self.ler_matriz("gu", formato_gu, slot_gu, e)?;
        let dn = self.ler_matriz("dn", formato_dn, slot_dn, e)?;
        let sinais_dn = self.ler_sinais_dn(formato_dn, slot_dn)?;
        // As formas têm de casar: gu = [2I, H], dn = [H, I], sinais de H e de I, I potência de 2.
        let i = gu.linhas / 2;
        if gu.linhas % 2 != 0
            || gu.colunas != self.sinais_gu.len()
            || dn.linhas != gu.colunas
            || dn.colunas != i
            || sinais_dn.len() != i
            || !i.is_power_of_two()
        {
            return Err(ErroLamq::TensorInvalido(format!(
                "especialista {e}: formas gu {}x{}, dn {}x{}, {} sinais dn",
                gu.linhas,
                gu.colunas,
                dn.linhas,
                dn.colunas,
                sinais_dn.len()
            )));
        }
        Ok(EspecialistaLamq { gu, dn, sinais_dn })
    }

    fn ler_matriz(
        &self,
        lado: &str,
        formato: Trellis,
        slot: usize,
        e: usize,
    ) -> Result<MatrizTrellis, ErroLamq> {
        let nome = formato.nome();
        let codes_nome = format!("exp.{lado}.{nome}.codes");
        let escalas_nome = format!("exp.{lado}.{nome}.scales");
        let eids_nome = format!("exp.{lado}.{nome}.eids");
        let entrada = self
            .cabecalho
            .get(&codes_nome)
            .ok_or_else(|| ErroLamq::TensorAusente(codes_nome.clone()))?;
        if entrada.dtype != "I32" {
            return Err(ErroLamq::TensorInvalido(format!(
                "{codes_nome}: dtype esperado I32, encontrado {}",
                entrada.dtype
            )));
        }
        if entrada.shape.len() != 3 {
            return Err(ErroLamq::TensorInvalido(format!(
                "{codes_nome}: shape esperado [n_fmt, linhas, palavras]"
            )));
        }
        let n_fmt = entrada.shape[0];
        let linhas = entrada.shape[1];
        let palavras_por_linha = entrada.shape[2];
        let colunas = palavras_por_linha * 32 / formato.bits();
        let esperado = palavras_por_linha_de(formato, colunas)?;
        if palavras_por_linha != esperado {
            return Err(ErroLamq::TensorInvalido(format!(
                "{codes_nome}: palavras {palavras_por_linha} != esperado {esperado}"
            )));
        }
        if slot >= n_fmt {
            return Err(ErroLamq::TensorInvalido(format!(
                "slot {slot} fora de 0..{n_fmt} em {codes_nome}"
            )));
        }
        let eids = ler_i32(&self.mapa, &self.cabecalho, &eids_nome)?;
        if eids.get(slot).copied() != Some(e as i32) {
            return Err(ErroLamq::EidsDivergentes);
        }
        let bytes_escalas = fatia(&self.mapa, &self.cabecalho, &escalas_nome)?;
        let entrada_escalas = &self.cabecalho[&escalas_nome];
        if entrada_escalas.dtype != "F16"
            || Some(bytes_escalas.len()) != n_fmt.checked_mul(linhas).and_then(|v| v.checked_mul(2))
        {
            return Err(ErroLamq::TensorInvalido(format!(
                "{escalas_nome}: esperado F16 [{n_fmt}, {linhas}]"
            )));
        }
        let escalas: Vec<f32> = bytes_escalas[slot * linhas * 2..(slot + 1) * linhas * 2]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| f16_para_f32(u16::from_le_bytes(*c)))
            .collect();
        let bytes = fatia(&self.mapa, &self.cabecalho, &codes_nome)?;
        let por_slot = linhas
            .checked_mul(palavras_por_linha)
            .and_then(|v| v.checked_mul(4))
            .ok_or_else(|| ErroLamq::TensorInvalido(format!("{codes_nome}: forma estoura")))?;
        if Some(bytes.len()) != n_fmt.checked_mul(por_slot) {
            return Err(ErroLamq::TensorInvalido(format!(
                "{codes_nome}: {} bytes para a forma do cabeçalho",
                bytes.len()
            )));
        }
        let inicio = slot * linhas * palavras_por_linha * 4;
        let fim = inicio + linhas * palavras_por_linha * 4;
        if fim > bytes.len() {
            return Err(ErroLamq::TensorInvalido(format!(
                "{codes_nome}: bloco do slot {slot} fora do tensor"
            )));
        }
        let palavras: Vec<u32> = bytes[inicio..fim]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| u32::from_le_bytes(*c))
            .collect();
        Ok(MatrizTrellis {
            formato,
            linhas,
            colunas,
            palavras,
            escalas,
        })
    }

    fn ler_sinais_dn(&self, formato: Trellis, slot: usize) -> Result<Vec<f32>, ErroLamq> {
        let nome = format!("exp.dn.{}.s_in_bits", formato.nome());
        let entrada = self
            .cabecalho
            .get(&nome)
            .ok_or_else(|| ErroLamq::TensorAusente(nome.clone()))?;
        if entrada.dtype != "U8" {
            return Err(ErroLamq::TensorInvalido(format!(
                "{nome}: dtype esperado U8, encontrado {}",
                entrada.dtype
            )));
        }
        let bytes = fatia(&self.mapa, &self.cabecalho, &nome)?;
        let esperado = entrada
            .shape
            .iter()
            .try_fold(1usize, |a, &d| a.checked_mul(d))
            .ok_or_else(|| ErroLamq::TensorInvalido(format!("{nome}: shape estoura usize")))?;
        if bytes.len() != esperado {
            return Err(ErroLamq::TensorInvalido(format!(
                "{nome}: {} bytes para {esperado} elementos",
                bytes.len()
            )));
        }
        // shape esperado: [n_fmt, I/8]. O I é o número de colunas
        // da matriz dn (H) dividido por 8? Não: s_in_bits tem I/8
        // bytes por especialista, onde I é a dimensão de entrada do dn
        // (o tamanho de h). Derivamos I do tamanho do bloco.
        let n_fmt = entrada.shape[0];
        let por_especialista = entrada.shape.get(1).copied().unwrap_or(0);
        if por_especialista == 0 || slot >= n_fmt {
            return Err(ErroLamq::TensorInvalido(format!(
                "{nome}: shape {entrada:?} inválido para slot {slot}"
            )));
        }
        let inicio = slot * por_especialista;
        let fim = inicio + por_especialista;
        if fim > bytes.len() {
            return Err(ErroLamq::TensorInvalido(format!(
                "{nome}: bloco do slot {slot} fora do tensor"
            )));
        }
        let mut sinais = Vec::with_capacity(por_especialista * 8);
        for &byte in &bytes[inicio..fim] {
            for bit in 0..8 {
                sinais.push(if (byte >> bit) & 1 == 1 { 1.0 } else { -1.0 });
            }
        }
        Ok(sinais)
    }
}

// ---------- ligação com o motor ----------

/// Projeção em trellis com a rotação de entrada embutida: `y = W (FWHT(s ⊙ x)/√n)`, que é a
/// matriz original `W_orig = FWHT_linhas(W) ⊙ s` aplicada a `x`. Usada pelo `Linear` do motor.
#[derive(Clone, Debug)]
pub struct LinearTrellis {
    matriz: Arc<MatrizTrellis>,
    /// Primeira linha da matriz que esta projeção usa (porta e cima dividem a mesma gu).
    primeira: usize,
    linhas: usize,
    sinais: Arc<Vec<f32>>,
    lut: Arc<[f32; 4096]>,
}

impl std::fmt::Debug for MatrizTrellis {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "MatrizTrellis({} {}x{})",
            self.formato.nome(),
            self.linhas,
            self.colunas
        )
    }
}

impl LinearTrellis {
    /// Linhas `primeira..primeira+linhas` de `matriz`, com entrada rodada por `sinais`.
    pub fn novo(
        matriz: Arc<MatrizTrellis>,
        primeira: usize,
        linhas: usize,
        sinais: Arc<Vec<f32>>,
        lut: Arc<[f32; 4096]>,
    ) -> Result<Self, ErroLamq> {
        if primeira + linhas > matriz.linhas || sinais.len() != matriz.colunas {
            return Err(ErroLamq::TamanhoInvalido(format!(
                "linhas {primeira}+{linhas} de {}, {} sinais para {} colunas",
                matriz.linhas,
                sinais.len(),
                matriz.colunas
            )));
        }
        Ok(Self {
            matriz,
            primeira,
            linhas,
            sinais,
            lut,
        })
    }

    /// Dimensão de saída.
    pub fn linhas(&self) -> usize {
        self.linhas
    }

    /// Dimensão de entrada.
    pub fn colunas(&self) -> usize {
        self.matriz.colunas
    }

    fn palavras_da_linha(&self, r: usize) -> &[u32] {
        let por_linha = self.matriz.palavras.len() / self.matriz.linhas.max(1);
        let i = self.primeira + r;
        &self.matriz.palavras[i * por_linha..(i + 1) * por_linha]
    }

    /// Linha `r` da matriz original, em `f32`.
    pub fn linha(&self, r: usize) -> Vec<f32> {
        let mut q = vec![0.0f32; self.colunas()];
        let escala = self.matriz.escalas[self.primeira + r];
        decodificar_linha(
            self.matriz.formato,
            self.palavras_da_linha(r),
            escala,
            &self.lut,
            &mut q,
        );
        // W_orig[r] = FWHT(q)/√n ⊙ s: `rodar` com sinais +1 faz a FWHT normalizada.
        let uns = vec![1.0; q.len()];
        rodar(&mut q, &uns);
        q.iter_mut()
            .zip(self.sinais.iter())
            .for_each(|(v, s)| *v *= s);
        q
    }

    /// `W_orig x` para as linhas `faixa` (relativas a esta projeção), um vetor por entrada.
    pub fn matmat_linhas(&self, xs: &[&[f32]], faixa: std::ops::Range<usize>) -> Vec<Vec<f32>> {
        xs.iter()
            .map(|x| {
                let mut xr = x.to_vec();
                rodar(&mut xr, &self.sinais);
                let x_estados: Vec<f32> = xr.iter().rev().copied().collect();
                faixa
                    .clone()
                    .map(|r| {
                        self.matriz.escalas[self.primeira + r]
                            * produto_estados(
                                self.matriz.formato,
                                self.palavras_da_linha(r),
                                &self.lut,
                                &x_estados,
                            )
                    })
                    .collect()
            })
            .collect()
    }
}

/// Fonte de especialistas do motor que lê uma camada do LookAtMyQuant: cada pedido decodifica
/// o especialista do arquivo mapeado (só cópia dos bytes dele) e devolve porta, cima e baixo
/// como [`LinearTrellis`]. Serve para medir a qualidade dos pesos deles no nosso motor.
pub struct FonteLamq {
    camada: CamadaLamq,
    tabelas: Arc<Tabelas>,
}

impl std::fmt::Debug for FonteLamq {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "FonteLamq({} especialistas)", self.camada.quantos())
    }
}

impl FonteLamq {
    /// Abre `pasta/layer_XX_packed.safetensors` da camada `camada`.
    pub fn abrir(pasta: &Path, camada: usize, tabelas: Arc<Tabelas>) -> Result<Self, ErroLamq> {
        let caminho = pasta.join(format!("layer_{camada:02}_packed.safetensors"));
        Ok(Self {
            camada: CamadaLamq::abrir(&caminho)?,
            tabelas,
        })
    }

    /// Porta, cima e baixo do especialista `e`, na base original.
    pub fn lineares(&self, e: usize) -> Result<[LinearTrellis; 3], ErroLamq> {
        let esp = self.camada.especialista(e)?;
        let i = esp.gu.linhas / 2;
        let sinais_gu = Arc::new(self.camada.sinais_gu.clone());
        let lut_gu = self.tabelas.compartilhada(esp.gu.formato);
        let lut_dn = self.tabelas.compartilhada(esp.dn.formato);
        let gu = Arc::new(esp.gu);
        let dn_linhas = esp.dn.linhas;
        let porta = LinearTrellis::novo(
            Arc::clone(&gu),
            0,
            i,
            Arc::clone(&sinais_gu),
            Arc::clone(&lut_gu),
        )?;
        let cima = LinearTrellis::novo(gu, i, i, sinais_gu, lut_gu)?;
        let baixo = LinearTrellis::novo(
            Arc::new(esp.dn),
            0,
            dn_linhas,
            Arc::new(esp.sinais_dn),
            lut_dn,
        )?;
        Ok([porta, cima, baixo])
    }
}

impl crate::moe::FonteEspecialistas for FonteLamq {
    fn quantos(&self) -> usize {
        self.camada.quantos()
    }

    fn especialista(
        &self,
        i: usize,
    ) -> Result<Arc<crate::moe::EspecialistaQ4k>, crate::passada::ErroPassada> {
        let falha = |e: ErroLamq| crate::passada::ErroPassada::Formato(e.to_string());
        let [porta, cima, baixo] = self.lineares(i).map_err(falha)?;
        use crate::linear::Linear;
        let esp = crate::moe::EspecialistaQ4k::de_lineares(
            Linear::Trellis(porta),
            Linear::Trellis(cima),
            Linear::Trellis(baixo),
        )?;
        Ok(Arc::new(esp))
    }
}

/// Mistura de fontes: os especialistas de `quentes` vêm da fonte do motor (GGUF) e os outros
/// do LookAtMyQuant. Serve para medir a qualidade de guardar só os frios a ~2,4 bits.
pub struct FonteMista {
    gguf: Arc<dyn crate::moe::FonteEspecialistas>,
    lamq: FonteLamq,
    quentes: Vec<bool>,
}

impl std::fmt::Debug for FonteMista {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let n = self.quentes.iter().filter(|&&q| q).count();
        write!(f, "FonteMista({n} quentes do GGUF)")
    }
}

impl FonteMista {
    /// `quentes`: índices que continuam na fonte do GGUF. Erro se as fontes tiverem tamanhos
    /// diferentes ou um índice não existir.
    pub fn nova(
        gguf: Arc<dyn crate::moe::FonteEspecialistas>,
        lamq: FonteLamq,
        quentes: &[usize],
    ) -> Result<Self, ErroLamq> {
        use crate::moe::FonteEspecialistas;
        let n = gguf.quantos();
        if lamq.quantos() != n || quentes.iter().any(|&i| i >= n) {
            return Err(ErroLamq::TamanhoInvalido(format!(
                "fontes com {n} e {} especialistas, quentes até {:?}",
                lamq.quantos(),
                quentes.iter().max()
            )));
        }
        let mut marcas = vec![false; n];
        quentes.iter().for_each(|&i| marcas[i] = true);
        Ok(Self {
            gguf,
            lamq,
            quentes: marcas,
        })
    }

    fn so_quentes(&self, indices: &[usize]) -> Vec<usize> {
        indices
            .iter()
            .copied()
            .filter(|&i| self.quentes.get(i) == Some(&true))
            .collect()
    }
}

impl crate::moe::FonteEspecialistas for FonteMista {
    fn quantos(&self) -> usize {
        self.quentes.len()
    }

    fn especialista(
        &self,
        i: usize,
    ) -> Result<Arc<crate::moe::EspecialistaQ4k>, crate::passada::ErroPassada> {
        if self.quentes.get(i) == Some(&true) {
            self.gguf.especialista(i)
        } else {
            self.lamq.especialista(i)
        }
    }

    fn adiantar(&self, indices: &[usize]) {
        self.gguf.adiantar(&self.so_quentes(indices));
    }

    fn aquecer(&self, indices: &[usize]) {
        self.gguf.aquecer(&self.so_quentes(indices));
    }

    fn pronto(&self, i: usize) -> bool {
        self.quentes.get(i) != Some(&true) || self.gguf.pronto(i)
    }

    fn contar_usos(&self, indices: &[usize]) {
        self.gguf.contar_usos(&self.so_quentes(indices));
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::path::PathBuf;

    /// Gerador xorshift32 para os testes.
    struct XorShift(u32);

    impl XorShift {
        fn proximo(&mut self) -> u32 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            self.0 = x;
            x
        }

        fn bits(&mut self) -> u32 {
            self.proximo()
        }
    }

    /// Empacota uma linha de trellis a partir de uma sequência de
    /// bits: o estado da coluna j é a janela de 12 bits começando em
    /// (n-1-j)*K. Gera os estados a partir de bits aleatórios para
    /// respeitar a sobreposição de 12-K bits entre vizinhos.
    fn empacotar(t: Trellis, bits: &[u32], n: usize) -> Vec<u32> {
        let k = t.bits();
        let palavras = palavras_por_linha_de(t, n).unwrap();
        let mut saida = vec![0u32; palavras];
        // bits[i] é o bit i da linha (palavra 0 nos bits baixos).
        // O estado da coluna j lê os bits [(n-1-j)*K, +12).
        for j in 0..n {
            let inicio = (n - 1 - j) * k;
            let mut estado: u32 = 0;
            for b in 0..12 {
                let pos = inicio + b;
                if pos < bits.len() {
                    estado |= (bits[pos] & 1) << b;
                }
            }
            // Escreve o estado nos bits [inicio, inicio+12).
            for b in 0..12 {
                let pos = inicio + b;
                if pos < bits.len() && (estado >> b) & 1 == 1 {
                    saida[pos / 32] |= 1 << (pos % 32);
                }
            }
        }
        saida
    }

    #[test]
    fn estados_rtr2_16_colunas() {
        let t = Trellis::Rtr2;
        let n = 16usize;
        let mut rng = XorShift(0x1234_5678);
        let bits: Vec<u32> = (0..n * t.bits()).map(|_| rng.bits() & 1).collect();
        let palavras = empacotar(t, &bits, n);
        let mut lut = [0f32; 4096];
        for (i, v) in lut.iter_mut().enumerate() {
            *v = i as f32;
        }
        let mut saida = vec![0.0f32; n];
        decodificar_linha(t, &palavras, 1.0, &lut, &mut saida);
        for (j, &obtido) in saida.iter().enumerate() {
            let inicio = (n - 1 - j) * t.bits();
            let mut esperado: u32 = 0;
            for b in 0..12 {
                if inicio + b < bits.len() && bits[inicio + b] == 1 {
                    esperado |= 1 << b;
                }
            }
            assert_eq!(obtido, esperado as f32, "coluna {j}");
        }
    }

    #[test]
    fn produto_linha_confere_com_decodificar() {
        for t in [Trellis::Rtr2, Trellis::Rtr3, Trellis::Rtr4] {
            for n in [64usize, 2048] {
                let mut rng = XorShift(0x9e37_79b9 ^ (n as u32) ^ (t.bits() as u32));
                let bits: Vec<u32> = (0..n * t.bits()).map(|_| rng.bits() & 1).collect();
                let palavras = empacotar(t, &bits, n);
                let mut lut = [0f32; 4096];
                for (i, v) in lut.iter_mut().enumerate() {
                    *v = (((i * 2654435761usize) >> 8) % 2001) as f32 - 1000.0;
                }
                let x: Vec<f32> = (0..n)
                    .map(|j| ((j as f32) * 0.37).sin() * 0.5 + 0.25)
                    .collect();
                let mut linha = vec![0.0f32; n];
                decodificar_linha(t, &palavras, 1.0, &lut, &mut linha);
                let esperado: f32 = linha.iter().zip(&x).map(|(a, b)| a * b).sum();
                let obtido = produto_linha(t, &palavras, &lut, &x);
                // A ordem da soma muda: tolerância relativa à soma dos módulos.
                let escala: f32 = linha.iter().zip(&x).map(|(a, b)| (a * b).abs()).sum();
                let tol = 1e-5f32 * escala.max(1.0);
                assert!(
                    (obtido - esperado).abs() <= tol,
                    "{t:?} n={n}: obtido {obtido} esperado {esperado}"
                );
            }
        }
    }

    #[test]
    fn rodar_e0_e_involutivo() {
        let n = 64usize;
        let mut x = vec![0.0f32; n];
        x[0] = 1.0;
        let sinais = vec![1.0f32; n];
        rodar(&mut x, &sinais);
        let inv = 1.0 / (n as f32).sqrt();
        for (i, v) in x.iter().enumerate() {
            assert!((v - inv).abs() < 1e-6, "posição {i}: {v} != {inv}");
        }
        // Rodar duas vezes com sinais +1 volta ao original.
        let mut y = vec![0.0f32; n];
        y[3] = 1.5;
        y[10] = -2.0;
        let original = y.clone();
        rodar(&mut y, &sinais);
        rodar(&mut y, &sinais);
        for (i, (a, b)) in y.iter().zip(&original).enumerate() {
            assert!((a - b).abs() < 1e-5, "posição {i}: {a} != {b}");
        }
    }

    #[test]
    fn f16_valores() {
        assert_eq!(f16_para_f32(0x3c00), 1.0);
        assert_eq!(f16_para_f32(0xc000), -2.0);
        assert_eq!(f16_para_f32(0x7bff), 65504.0);
        assert_eq!(f16_para_f32(0x0001), 2f32.powi(-24));
        assert_eq!(f16_para_f32(0x7c00), f32::INFINITY);
        assert_eq!(f16_para_f32(0xfc00), f32::NEG_INFINITY);
        assert!(f16_para_f32(0x7e00).is_nan());
    }

    #[test]
    fn pesos_reais() {
        let Ok(dir) = std::env::var("ZYLOS_LAMQ_DIR") else {
            return;
        };
        let dir = PathBuf::from(dir);
        let camada = CamadaLamq::abrir(&dir.join("layer_00_packed.safetensors")).unwrap();
        let tabelas = Tabelas::abrir(&dir.join("luts.safetensors")).unwrap();
        let x: Vec<f32> = (0..2048).map(|j| (0.37 * j as f32 + 0.1).sin()).collect();
        let xr = camada.rodar_entrada(&x);
        assert!((xr[0] - 0.988201).abs() < 1e-4, "xr[0] = {}", xr[0]);
        assert!((xr[1] + 0.754094).abs() < 1e-4, "xr[1] = {}", xr[1]);
        let casos: [(usize, [f32; 4], f32, f32); 2] = [
            (
                0,
                [0.0706056, 0.103784, -0.224337, -0.0541229],
                20.2134,
                11.6021,
            ),
            (
                200,
                [0.254556, -0.207574, 0.333925, 0.158795],
                -0.296342,
                12.5003,
            ),
        ];
        for (e, esperado, soma_esperada, norma_esperada) in casos {
            let esp = camada.especialista(e).unwrap();
            let mut y = vec![0.0f32; 2048];
            esp.aplicar(&tabelas, &xr, &mut y);
            for (i, &v) in esperado.iter().enumerate() {
                assert!(
                    (y[i] - v).abs() < 1e-4,
                    "e={e} y[{i}] = {} esperado {v}",
                    y[i]
                );
            }
            let soma: f32 = y.iter().sum();
            assert!(
                (soma - soma_esperada).abs() < 1e-3,
                "e={e} soma {soma} != {soma_esperada}"
            );
            let norma = y.iter().map(|v| v * v).sum::<f32>().sqrt();
            assert!(
                (norma - norma_esperada).abs() <= 1e-3 * norma_esperada,
                "e={e} norma {norma} != {norma_esperada}"
            );
        }
    }

    #[test]
    fn fonte_do_motor_da_o_mesmo_especialista() {
        use crate::moe::FonteEspecialistas;
        let Some(pasta) = std::env::var_os("ZYLOS_LAMQ_DIR") else {
            return;
        };
        let pasta = std::path::PathBuf::from(pasta);
        let tabelas = Arc::new(Tabelas::abrir(&pasta.join("luts.safetensors")).unwrap());
        let fonte = FonteLamq::abrir(&pasta, 0, tabelas).unwrap();
        let x: Vec<f32> = (0..2048).map(|j| (0.37 * j as f32 + 0.1).sin()).collect();
        let y = fonte.especialista(0).unwrap().aplicar(&x).unwrap();
        for (obtido, esperado) in y
            .iter()
            .zip([0.0706056f32, 0.103784, -0.224337, -0.0541229])
        {
            assert!((obtido - esperado).abs() < 1e-4, "{obtido} vs {esperado}");
        }
        // A linha em f32 (base original) dá o mesmo produto que a conta em trellis.
        let [porta, _, _] = fonte.lineares(0).unwrap();
        let linha = porta.linha(5);
        let direto: f32 = linha.iter().zip(&x).map(|(w, v)| w * v).sum();
        let trellis = porta.matmat_linhas(&[&x], 5..6)[0][0];
        assert!(
            (direto - trellis).abs() < 1e-4 * direto.abs().max(1.0),
            "{direto} vs {trellis}"
        );
    }
}
