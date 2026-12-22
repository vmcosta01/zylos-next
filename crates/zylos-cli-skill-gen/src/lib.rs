//! Skill gerada a partir do `--help` de qualquer CLI instalada (item 34.8, F33 trilha B).
//!
//! 1. [`parser`]: roda `--help` (ou `-h`, ou `help`) do binário e de cada subcomando, sem
//!    executar nada além de pedidos de ajuda, e monta a árvore [`CliTree`] por heurística de
//!    texto (funciona com clap, cobra, argparse, getopt, git, npm, ffmpeg).
//! 2. [`emitter`]: escreve o `SKILL.md` (frontmatter YAML + corpo em Markdown) e os casos de
//!    verificação. Quando a CLI tem saída JSON (`--json`, `--format json`, `-o json`), a skill
//!    manda usar.
//! 3. [`verifier`]: roda cada caso numa pasta temporária vazia, com ambiente limpo e tempo
//!    limite, e só registra a skill se todos passarem.
//!
//! Ideia do CLI-Anything (HKUDS, Apache-2.0); o código é nosso e não chama Python.

#![forbid(unsafe_code)]

pub mod emitter;
pub mod parser;
pub mod verifier;

pub use emitter::{emit_skill, registrar, GeneratedSkill, TestCase};
pub use parser::{parse_help, parse_help_text, CliTree, Opt};
pub use verifier::{verify_skill, TestResult};

#[derive(Debug, thiserror::Error)]
pub enum ErroCli {
    #[error("`{0}` não foi encontrado no PATH")]
    NaoEncontrado(String),
    #[error("`{0}` não mostrou ajuda com --help, -h nem help")]
    SemAjuda(String),
    #[error("nome de binário inválido: {0}")]
    NomeInvalido(String),
    #[error("falha de E/S: {0}")]
    Io(#[from] std::io::Error),
    #[error("a skill não passou na verificação: {0}")]
    Verificacao(String),
}

pub type Res<T> = Result<T, ErroCli>;
