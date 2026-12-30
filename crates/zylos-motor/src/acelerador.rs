//! Interface da placa de vídeo do motor (tarefa 9).
//!
//! O motor fala com a placa só por estes dois traços. A primeira
//! implementação é a CUDA (`placa_cuda`, atrás do recurso `cuda`); o Vulkan
//! entra depois como outra implementação, sem mudar o resto do motor
//! (escolha do Victor em 29/12: "CUDA agora e Vulkan depois").
//!
//! A placa recebe a matriz como está no GGUF (os mesmos bytes quantizados) e
//! faz o produto matriz-vetor lá. O resultado não é bit a bit igual ao da CPU
//! (a ordem das somas muda), por isso o gabarito continua na CPU.

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use crate::blocos::{MatrizBlocos, TipoBloco};

/// Erro do caminho da placa. Qualquer erro faz o motor voltar para a CPU.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroPlaca {
    /// Não há placa, driver ou biblioteca.
    Indisponivel(String),
    /// A placa não sabe multiplicar este tipo de bloco.
    Tipo(TipoBloco),
    /// Erro devolvido pelo driver.
    Driver(String),
    /// Vetor de entrada com tamanho errado.
    Entrada {
        /// Colunas da matriz.
        esperado: usize,
        /// Tamanho recebido.
        recebido: usize,
    },
}

impl fmt::Display for ErroPlaca {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Indisponivel(e) => write!(f, "placa indisponível: {e}"),
            Self::Tipo(t) => write!(f, "a placa não multiplica {t:?}"),
            Self::Driver(e) => write!(f, "driver da placa: {e}"),
            Self::Entrada { esperado, recebido } => {
                write!(
                    f,
                    "entrada com {recebido} valores; a matriz tem {esperado} colunas"
                )
            }
        }
    }
}

impl std::error::Error for ErroPlaca {}

/// Uma placa de vídeo aberta.
pub trait Placa: Send + Sync {
    /// Nome para o registro (modelo da placa e caminho usado).
    fn nome(&self) -> String;
    /// Memória da placa em bytes: (livre, total).
    fn memoria(&self) -> Result<(usize, usize), ErroPlaca>;
    /// `true` quando a placa multiplica matrizes deste tipo.
    fn suporta(&self, tipo: TipoBloco) -> bool;
    /// Copia a matriz para a placa.
    fn subir(&self, m: &MatrizBlocos) -> Result<Arc<dyn MatrizNaPlaca>, ErroPlaca>;
}

/// Matriz guardada na placa.
pub trait MatrizNaPlaca: Send + Sync {
    /// Linhas (saídas).
    fn linhas(&self) -> usize;
    /// Colunas (entradas).
    fn colunas(&self) -> usize;
    /// Bytes ocupados na placa.
    fn bytes(&self) -> usize;
    /// `y = W·x`, calculado na placa.
    fn matvec(&self, x: &[f32]) -> Result<Vec<f32>, ErroPlaca>;
    /// `W·x` para vários `x` de uma vez. A placa deve subir e descer tudo
    /// numa ida só (uma espera por lote, não uma por vetor); o padrão chama
    /// [`Self::matvec`] para cada um.
    fn matmat(&self, xs: &[&[f32]]) -> Result<Vec<Vec<f32>>, ErroPlaca> {
        xs.iter().map(|x| self.matvec(x)).collect()
    }
}

/// Tipos que a primeira versão da placa multiplica: os do QUASAR Q4_K_M.
pub const TIPOS_DA_PLACA: [TipoBloco; 7] = [
    TipoBloco::Q8_0,
    TipoBloco::Q4K,
    TipoBloco::Q5K,
    TipoBloco::Q6K,
    TipoBloco::Iq4Xs,
    TipoBloco::Bf16,
    TipoBloco::F32,
];

// ---------------------------------------------------------------------------
// Registro: quais matrizes do modelo estão na placa.
// ---------------------------------------------------------------------------

/// Regras para escolher o que sobe para a placa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plano {
    /// Memória da placa que nunca é usada (folga para o driver, o vídeo do
    /// Windows e outros programas). O conselho fixou 512 MB.
    pub folga_bytes: usize,
    /// Matrizes menores que isto ficam na CPU: o vaivém da entrada e da
    /// saída custa mais que a conta (medido no PC em 29/12: BF16 de 64
    /// linhas levou 0,04 ms na placa contra 0,01 ms na CPU).
    pub minimo_bytes: usize,
    /// Teto de pesos na placa, além da folga (o que for menor vale).
    /// `usize::MAX`: sem teto.
    pub maximo_bytes: usize,
}

impl Default for Plano {
    fn default() -> Self {
        Self {
            folga_bytes: 512 << 20,
            minimo_bytes: 2 << 20,
            maximo_bytes: usize::MAX,
        }
    }
}

/// Resumo do que está na placa.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ocupacao {
    /// Matrizes na placa.
    pub matrizes: usize,
    /// Bytes de pesos na placa.
    pub bytes: usize,
    /// Matrizes oferecidas que ficaram na CPU (pequenas, tipo sem conta na
    /// placa ou sem memória).
    pub recusadas: usize,
}

struct Registro {
    placa: Arc<dyn Placa>,
    plano: Plano,
    /// Memória que ainda pode ser usada (já sem a folga).
    restante: usize,
    matrizes: std::collections::HashMap<u64, Arc<dyn MatrizNaPlaca>>,
    ocupacao: Ocupacao,
}

static REGISTRO: std::sync::RwLock<Option<Registro>> = std::sync::RwLock::new(None);

fn ler_registro() -> std::sync::RwLockReadGuard<'static, Option<Registro>> {
    REGISTRO
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn escrever_registro() -> std::sync::RwLockWriteGuard<'static, Option<Registro>> {
    REGISTRO
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Passa a usar `placa` para as matrizes oferecidas depois. Troca a placa
/// anterior, se houver, e esquece as matrizes dela.
pub fn instalar(placa: Arc<dyn Placa>, plano: Plano) -> Result<(), ErroPlaca> {
    let (livre, _) = placa.memoria()?;
    *escrever_registro() = Some(Registro {
        placa,
        plano,
        restante: livre
            .saturating_sub(plano.folga_bytes)
            .min(plano.maximo_bytes),
        matrizes: std::collections::HashMap::new(),
        ocupacao: Ocupacao::default(),
    });
    Ok(())
}

/// Deixa de usar a placa: as matrizes dela são soltas e tudo volta à CPU.
pub fn desinstalar() {
    *escrever_registro() = None;
}

/// O que está na placa agora (`None` sem placa).
pub fn ocupacao() -> Option<Ocupacao> {
    ler_registro().as_ref().map(|r| r.ocupacao)
}

/// Oferece uma matriz que vive enquanto o modelo viver. Sobe para a placa se
/// o tipo tem conta lá, se ela não é pequena e se cabe na memória restante.
/// Devolve `true` quando subiu. Erro do driver: a matriz fica na CPU.
pub fn oferecer(m: &MatrizBlocos) -> bool {
    let mut guarda = escrever_registro();
    let Some(r) = guarda.as_mut() else {
        return false;
    };
    if r.matrizes.contains_key(&m.id()) {
        return true;
    }
    let cabe = m.bytes() >= r.plano.minimo_bytes && m.bytes() <= r.restante;
    if !cabe || !r.placa.suporta(m.tipo()) {
        r.ocupacao.recusadas += 1;
        return false;
    }
    match r.placa.subir(m) {
        Ok(na_placa) => {
            r.restante -= m.bytes();
            r.ocupacao.matrizes += 1;
            r.ocupacao.bytes += m.bytes();
            r.matrizes.insert(m.id(), na_placa);
            true
        }
        Err(_) => {
            r.ocupacao.recusadas += 1;
            false
        }
    }
}

/// `true` quando `m` está na placa (o chamador não precisa dividir a conta
/// entre núcleos: a placa faz tudo de uma vez).
pub fn na_placa(m: &MatrizBlocos) -> bool {
    ler_registro()
        .as_ref()
        .is_some_and(|r| r.matrizes.contains_key(&m.id()))
}

/// Produto de `m` por cada `x` na placa, quando `m` está lá. `None`: o
/// chamador segue na CPU. Um erro do driver também devolve `None` (a CPU
/// refaz a conta), para que uma falha da placa nunca derrube a resposta.
pub(crate) fn tentar(m: &MatrizBlocos, xs: &[&[f32]]) -> Option<Vec<Vec<f32>>> {
    let na_placa = {
        let guarda = ler_registro();
        Arc::clone(guarda.as_ref()?.matrizes.get(&m.id())?)
    };
    let inicio = std::time::Instant::now();
    let saida = na_placa.matmat(xs).ok();
    let nanos = u64::try_from(inicio.elapsed().as_nanos()).unwrap_or(u64::MAX);
    CHAMADAS.fetch_add(1, Ordering::Relaxed);
    NANOS.fetch_add(nanos, Ordering::Relaxed);
    saida
}

static CHAMADAS: AtomicU64 = AtomicU64::new(0);
static NANOS: AtomicU64 = AtomicU64::new(0);

/// Contas feitas na placa desde o início do processo: quantas idas e voltas
/// (cada uma termina numa espera pela placa) e o tempo total delas, em
/// nanossegundos, contando subida, conta e descida.
pub fn contagem() -> (u64, u64) {
    (
        CHAMADAS.load(Ordering::Relaxed),
        NANOS.load(Ordering::Relaxed),
    )
}

// O teste do registro fica em tests/acelerador.rs, num binário à parte: o
// registro vale para o processo inteiro e mudaria os outros testes do crate.
