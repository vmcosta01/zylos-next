//! No lugar do `getrandom` 0.4 (ver `../wasm-bindgen`): no wasm ele sorteia pelo navegador, que
//! aqui não existe. Quem usa é a cifra de .zip com senha; sem sorteio, ela falha em vez de sair
//! fraca.

#[derive(Debug, Clone, Copy)]
pub struct Error;

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("sem sorteio dentro do sandbox")
    }
}

impl std::error::Error for Error {}

impl From<Error> for std::io::Error {
    fn from(e: Error) -> Self {
        std::io::Error::other(e)
    }
}

// peça solta: quem chama são as peças da storytold, que não estão neste repositório
pub fn fill(_: &mut [u8]) -> Result<(), Error> {
    Err(Error)
}

// peça solta: quem chama são as peças da storytold, que não estão neste repositório
pub fn u64() -> Result<u64, Error> {
    Err(Error)
}
