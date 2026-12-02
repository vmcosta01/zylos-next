//! Ferramentas que não dependem de nada externo.

mod humano;
mod internas;
mod matematica;
mod relogio;

use std::sync::Arc;

pub use humano::{pedido_humano, Perguntar, CONTROLE, LOGIN, PEDIDOS, PERGUNTA, SEGREDO};
pub use internas::{interna, Interna, DELEGAR, PLANO_ATUALIZAR, PLANO_ESCREVER};
pub use matematica::{avaliar, Calculadora};
pub use relogio::Relogio;

use crate::Ferramenta;

/// Todas as embutidas, prontas para registrar.
pub fn todas() -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(Relogio::default()),
        Arc::new(Calculadora::default()),
        Arc::new(Perguntar::default()),
        Arc::new(Perguntar::segredo()),
        Arc::new(Perguntar::login()),
        Arc::new(Perguntar::controle()),
        Arc::new(Interna::plano_escrever()),
        Arc::new(Interna::plano_atualizar()),
        Arc::new(Interna::delegar()),
    ]
}
