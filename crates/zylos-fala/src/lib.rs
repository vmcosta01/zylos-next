//! Fala para texto nesta máquina, sem internet (F97).
//!
//! O reconhecedor é o TinyASR (`crates/tinyasr`), que roda no processador. É o **rascunho
//! rápido**: a versão final de audiência continua com o whisper (`zylos-gravacao`).
//!
//! - [`Motor`] transcreve um áudio inteiro em trechos com tempo e certeza;
//! - [`AoVivo`] transcreve enquanto a pessoa fala, numa linha de execução própria;
//! - [`valores`] escreve direito os valores em reais, que o modelo costuma errar. Todo valor sai
//!   marcado como duvidoso: o número também pode estar errado.

mod motor;
pub mod valores;

pub use motor::{ler_wav16, para_f32, pcm16, AoVivo, Aviso, Motor, Trecho, ASR, LIMIAR, TAXA, VAD};

/// Por que o zylos não transcreveu.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Erro {
    /// Falta baixar algo; o texto diz o quê.
    #[error("{0}")]
    Falta(String),
    #[error("a transcrição falhou: {0}")]
    Falhou(String),
    #[error("transcrição cancelada")]
    Cancelado,
}
