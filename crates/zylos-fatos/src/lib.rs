//! Fatos que o bot guarda sobre o mundo e sobre a pessoa, sempre com tempo e origem.
//!
//! - [`grafo`] (F39.62): triplos bitemporais em SQLite; responde "o que era verdade em tal
//!   momento" e fecha sozinho os fatos ligados a um arquivo que mudou de commit.
//! - [`perfil`] (F39.16): fatos estáveis da pessoa (preferências, fuso, idioma), cada um
//!   apontando para a execução e o passo que o geraram; o curador só adiciona, atualiza ou
//!   descarta.

pub mod grafo;
pub mod perfil;
