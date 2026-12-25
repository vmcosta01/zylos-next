//! Leitor da linguagem openui 1.0 (F85.8): o agente descreve uma tela em texto curto, uma linha
//! por peça, e ela aparece enquanto o texto chega.
//!
//! - [`texto`] e [`sintaxe`]: do texto ao programa. Linha estragada vira erro só dela.
//! - [`valor`], [`funcoes`] e [`regras`]: contas, funções `@` e validação de formulário.
//! - [`biblioteca`] e [`avaliar`]: as peças permitidas e a tela já com os valores.
//!
//! - [`sessao`]: a tela viva, com o que a pessoa mexeu e o que as ferramentas devolveram.
//! - [`catalogo`]: as peças que o zylos desenha e o guia que o agente lê.
//! - [`so_texto`]: a tela em texto, para canal que não desenha.
//!
//! A linguagem é a do projeto openui (MIT, Copyright (c) 2011-2024 Thesys Inc.); os exemplos
//! oficiais estão em `tests/especificacao/`.

pub mod avaliar;
pub mod biblioteca;
pub mod catalogo;
pub mod edicao;
pub mod funcoes;
pub mod regras;
pub mod sessao;
pub mod sintaxe;
pub mod so_texto;
pub mod texto;
pub mod tipos;
pub mod valor;
