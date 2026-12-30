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
