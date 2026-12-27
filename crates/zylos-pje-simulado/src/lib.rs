//! PJe de mentira, só para testes (F86.7). Sobe em 127.0.0.1, imita as telas de juntar petição,
//! falha de propósito conforme o cenário e registra tudo o que recebeu, para o teste provar o que
//! o zylos fez e o que não fez. Nunca fala com um tribunal.
//!
//! Os rótulos vêm dos manuais públicos do PJe; os ids são aproximados, e a tela do TJES só é
//! conferida no primeiro uso real.

pub mod cenario;
pub mod estado;
mod paginas;
mod recibo;
mod rotas;
mod servidor;

pub use servidor::PjeSimulado;

/// Processo inventado, com dígito verificador certo.
pub const PROCESSO: &str = "0001234-09.2024.8.08.0024";
/// Outro processo inventado, para o recibo trocado.
pub const OUTRO_PROCESSO: &str = "0005678-85.2024.8.08.0024";
