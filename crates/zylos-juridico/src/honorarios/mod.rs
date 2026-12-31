//! Honorários, horas e faturas do escritório (F85.9).
//!
//! - [`contas`]: dinheiro em centavos e tempo em minutos, sempre inteiros.
//! - [`livro`]: o banco local de contratos, horas, faturas e pagamentos. O índice único do banco
//!   impede cobrar a mesma hora duas vezes, e os gatilhos impedem mudar fatura fechada.

pub mod contas;
pub mod cronometro;
pub mod custas;
pub mod livro;
pub mod regras;

pub use contas::ErroHonorarios;
pub use cronometro::Cronometro;
pub use custas::Custa;
pub use livro::*;
pub use regras::{Janela, Regras, Teto};
