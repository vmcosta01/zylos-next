//! Prova do segundo cérebro (F89.1).
//!
//! A verdade fica em `evals/cerebro/`; [`base`] carrega e confere, [`nota`] mede qualquer
//! buscador ou respondedor contra ela, sem rede; [`hoje`] traz as buscas de antes da F89 e
//! [`unica`], a busca única.

pub mod base;
pub mod hoje;
pub mod nota;
pub mod unica;
