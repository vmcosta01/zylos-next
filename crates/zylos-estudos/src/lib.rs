//! Estudo de repositório que diz quanto leu (90.4).
//!
//! Quem conta o que foi lido é o programa: o modelo pede trechos, o [`Rastro`] anota os bytes
//! entregues e [`palavra`] decide se o estudo é "analisado" ou só "triagem". Tudo aqui é leitura
//! de arquivo; nada do repositório estudado é executado.

mod arquivo;
mod mapa;
mod rastro;
mod veredito;

pub use arquivo::{validar_id, Assunto, Estudo, Estudos, Fase};
pub use mapa::mapear;
pub use rastro::{cobertura, Rastro};
pub use veredito::{conferir_trecho, palavra, MINIMO_LIDO_PCT};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArquivoDeCodigo {
    /// Relativo à raiz, com `/`.
    pub caminho: String,
    pub bytes: u64,
    pub parte: String,
    /// Falso para arquivo grande demais ou que não é texto: conta como não lido.
    pub legivel: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mapa {
    pub arquivos: Vec<ArquivoDeCodigo>,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoberturaDaParte {
    pub parte: String,
    pub arquivos: usize,
    pub arquivos_inteiros: usize,
    pub bytes: u64,
    pub bytes_lidos: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trecho {
    pub arquivo: String,
    /// A partir de 1.
    pub linha: usize,
    pub texto: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decisao {
    Descartar,
    Garimpar,
    AnalisarAFundo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Palavra {
    Analisado,
    Triagem,
}
