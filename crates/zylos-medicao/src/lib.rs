//! Medição honesta de custo e desempenho.
//!
//! - [`sessao`] e [`recall`] (F39.45): tokens e custo tirados do `usage` que o provedor
//!   devolveu, sessão inteira, braço "puro" contra o zylos; recall por fronteira de palavra.
//! - [`estatistica`] e [`portao`] (F39.46): o portão só aprova com baseline desta mesma
//!   classe de máquina e com amostras estáveis (MAD e IQR dentro do limite).
//! - [`prova`] e [`resultado`] (F98): só é melhora o que se prova em rodadas sorteadas, com o
//!   mesmo resultado do original.

pub mod estatistica;
pub mod portao;
pub mod prova;
pub mod recall;
pub mod resultado;
pub mod sessao;
