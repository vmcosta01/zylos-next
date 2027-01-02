//! # zylos-ensaio: ensaiar o bot antes de confiar (F115)
//!
//! O bot recebe um pedido e ferramentas com o nome das de verdade, que só mexem num mundo de
//! mentira: arquivos, e-mail, agenda e formulários em memória. A nota sai do que mudou nesse
//! mundo, inclusive do que ninguém pediu para mudar, e não do que o bot disse.
//!
//! - [`tipos`]: o mundo, o caso e a conferência.
//! - [`palco`]: as ferramentas de mentira, em lista fechada.
//! - [`nota`]: compara o mundo de antes com o de depois.
//! - [`prova`]: recusa o caso que não serve de prova (115.1).
//! - [`rodar`](mod@rodar): roda o caso com um modelo (115.2) e, se o caso pede, com
//!   outro no papel da pessoa (115.5).
//!
//! Ideias do agent-learning-kit, da Future AGI (Apache-2.0), reescritas em Rust.

#![forbid(unsafe_code)]

pub mod nota;
pub mod palco;
mod pessoa;
pub mod prova;
pub mod rodar;
pub mod tipos;

pub use nota::o_que_pede;
pub use palco::definicoes;
pub use prova::{provar, Problema};
pub use rodar::{rodar, Ensaio, ErroEnsaio, Fim, Limites};
pub use tipos::{CasoEnsaio, Conferencia, Mundo, Pessoa, Veredito};
