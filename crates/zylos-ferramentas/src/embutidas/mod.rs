//! Ferramentas que não dependem de nada externo.

mod humano;
mod matematica;
mod relogio;

use std::sync::Arc;

pub use humano::{Perguntar, PERGUNTA};
pub use matematica::{avaliar, Calculadora};
pub use relogio::Relogio;

use crate::Ferramenta;

/// Todas as embutidas, prontas para registrar.
pub fn todas() -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(Relogio::default()),
        Arc::new(Calculadora::default()),
        Arc::new(Perguntar::default()),
    ]
}
