//! Ferramentas que não dependem de nada externo.

mod humano;
mod internas;
mod matematica;
mod relogio;

use std::sync::Arc;

pub use humano::{
    opcoes_do_cartao, pedido_humano, pergunta_em_texto, resposta_para_o_bot, rotulos,
    segue_sem_esperar, Perguntar, CONTROLE, DECIDA, LOGIN, PEDIDOS, PERGUNTA, SEGREDO,
};
pub use internas::{
    interna, Interna, CONTEXTO_BUSCAR, CONTEXTO_RECUPERAR, CONTEXTO_RECUPERAR_FAIXA, DELEGAR,
    PLANO_APRESENTAR, PLANO_ATUALIZAR, PLANO_ESCREVER, PLANO_TAREFA,
};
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
        Arc::new(Interna::plano_apresentar()),
        Arc::new(Interna::contexto_recuperar_faixa()),
        Arc::new(Interna::delegar()),
        Arc::new(Interna::contexto_recuperar()),
        Arc::new(Interna::contexto_buscar()),
    ]
}
