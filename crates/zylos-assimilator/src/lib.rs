//! Assimilador do zylos (F33, trilha B; item 34.4 da F34).
//!
//! Converte uma skill, CLI ou script de fora em código Rust nativo **sem confiar no porte**:
//!
//! 1. [`entrada`]: inspeciona o código de fora, fixa o SHA-256 do conteúdo (mudou = novo
//!    consentimento) e bloqueia dependências com aviso `MAL-*` (item 32.9).
//! 2. [`record`](mod@record): roda o original com entradas dadas e geradas ([`fuzz`]) e grava o que cada
//!    chamada devolve, o erro que lança e os efeitos que causa (HTTP e e-mail, capturados por
//!    dublês locais em [`effects`]). Os casos de fuzz ficam num arquivo separado (`heldout`)
//!    que quem porta nunca vê.
//! 3. [`diff`](mod@diff): reexecuta tudo contra o porte ([`porte::Porte`]) e lista cada diferença.
//! 4. [`gate`](mod@gate): a definição de pronto. 100% dos casos gravados e dos casos de fuzz batem, o
//!    porte não chama processo nem lê a gravação, e a gravação está íntegra.
//! 5. [`selftest`](mod@selftest): planta 5 portes errados e confere que o portão recusa todos. Se algum
//!    passa, a gravação é fraca demais para confiar no portão.
//! 6. [`rules`]: regras persistentes por skill (`RULES.md`) e diferenças aceitas com motivo
//!    (`known-diffs.jsonl`); `drift` diz se o original mudou desde a gravação.
//!
//! Inspirado no `rust-anything` (MIT/Apache-2.0), reescrito para o contrato do zylos: o porte
//! final é um plugin `wasm32-wasip2` carregado pelo wasmtime do `zylos-sandbox` e só entra no
//! núcleo por PR aprovado pelo Victor (decisão de 02/12/2026).

#![forbid(unsafe_code)]

pub mod diff;
pub mod effects;
pub mod entrada;
pub mod forca;
pub mod fuzz;
pub mod gate;
pub mod inventario;
pub mod original;
pub mod porte;
#[cfg(feature = "wasm")]
pub mod porte_wasm;
pub mod record;
pub mod rules;
pub mod selftest;
pub mod valor;

pub use diff::{diff, Conjunto, Mismatch};
pub use effects::{Efeito, HttpResponseRule, SinkHttp, SinkSmtp};
pub use forca::{Comportamento, Evidencia, Livro, NivelProva, Status};
pub use gate::{gate, Check, GateOpts, GateResult};
pub use original::{ComandoOriginal, Original, OriginalEmProcesso};
pub use porte::{Ambiente, Porte, Violacao};
pub use record::{record, Case, OpcoesGravacao, Recording, Resultado};
pub use rules::{KnownDiff, Regras};
pub use selftest::{selftest, selftest_padrao, Plant};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ErroAssimilador {
    #[error("falha de E/S: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON inválido: {0}")]
    Json(#[from] serde_json::Error),
    #[error("o original não rodou: {0}")]
    Original(String),
    #[error("gravação inválida: {0}")]
    Gravacao(String),
    #[error("entrada recusada: {0}")]
    Entrada(String),
}

pub type Res<T> = std::result::Result<T, ErroAssimilador>;
