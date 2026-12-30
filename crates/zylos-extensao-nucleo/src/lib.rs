//! Regras puras da extensão do zylos para Chrome e Edge.
//!
//! Este crate não fala com rede, arquivo ou navegador: só decide
//! mensagens, rotas, citações e identidade. Por isso compila também
//! em `wasm32-unknown-unknown`.

pub mod acao;
pub mod citacao;
pub mod cookies;
pub mod identidade;
pub mod mensagem;
pub mod pagina;
pub mod rotas;
pub mod sites;
