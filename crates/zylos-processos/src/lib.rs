//! Processos filhos do zylos: encerrar um comando encerra tudo o que ele abriu.
//!
//! Fica numa crate só dela para quem abre programas (cliente ACP, agentes externos, sandbox) não
//! precisar do `zylos-sandbox` inteiro.

pub mod arvore;
pub mod console;
pub mod ninhada;
pub mod saida;
