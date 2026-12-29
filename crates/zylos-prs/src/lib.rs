//! # zylos-prs — o zylos cuida dos próprios PRs (F37, item 37.1)
//!
//! - [`fila`]: lotes testados em cima do master; lote vermelho é dividido ao meio até achar o
//!   PR culpado.
//! - [`conflitos`]: conflito de lista (CHANGELOG, trackrecord) é resolvido sozinho; conflito de
//!   lógica vai para revisão.
//! - [`ci`]: falha passageira roda de novo uma vez; falha real vai para o investigador (34.5).
//! - [`regras`]: merge sem perguntar só dentro de uma regra aprovada pelo Victor, conferindo o
//!   diff de verdade; workflows, cofre, permissões e limites nunca entram sozinhos.
//! - [`seguranca`]: só PRs do zylos ou do Victor, nunca de fork; logs sem segredos.
//! - [`git`]: clone dedicado e worktree da fila; nunca força push.
//! - [`forja`]: GitHub (REST) atrás de um trait.
//! - [`ciclo`]: a rodada completa que o daemon chama.
//! - [`conformidade`]: o PR do bot segue as regras do documento de conceitos, conferido sem modelo.
//! - [`eco`]: PR de bot que afrouxa teste pede o sim (F58.11).
//! - [`revisao`], [`revisor_codigo`] e [`achados`]: revisão de código por dois modelos, às
//!   cegas, com achados por gravidade e evidência; não revisado nunca libera (F58.9/58.13).
//! - [`pedido`] e [`quem_pode`]: a porta do GitHub (F43): texto citado não pede nada e só
//!   quem está na lista do lugar gera tarefa.
//! - [`instrucoes`]: instruções de revisão por pasta (`.zylos/revisao.toml`) e guias
//!   `AGENTS.md`/`CLAUDE.md` das pastas mudadas (48.1).
//! - [`portao`]: portão de gravidade (`--portao`) e saída NDJSON da revisão (48.3).
//! - [`sintaxe`]: regras de sintaxe do repositório (`.zylos/regras-sintaxe.toml`) rodadas nos
//!   `.rs` mudados, fora de teste (48.4).
//! - [`triagem`]: o que cada PR aberto precisa, por prioridade, e o resumo diário (48.5).
//! - [`triagem_autor`] e [`laco`]: o autor tria cada achado (consertar, contestar, escalar,
//!   recusar; nunca rebaixa) e o laço para em 2 rodadas limpas ou pergunta ao Victor (F50.3/50.4).
//! - [`estado`]: o "sim" do Victor (preso ao commit aprovado), reruns, gasto do dia e merges.
//! - [`ci_parado`]: CI que fica na fila sem começar (79.2): prazo, cancelamento e aviso.

#![forbid(unsafe_code)]

pub mod achados;
pub mod arquivo;
pub mod auditavel;
pub mod aviso;
pub mod carimbo;
pub mod ci;
pub mod ci_parado;
pub mod ciclo;
pub mod concessao;
pub mod conflitos;
pub mod conformidade;
pub mod conversa;
pub mod eco;
pub mod estado;
pub mod excecoes;
pub mod exclusoes;
pub mod fila;
pub mod forja;
pub mod git;
pub mod instrucoes;
pub mod issues;
pub mod jornada;
pub mod laco;
pub mod lentes;
pub mod licoes;
pub mod marcador;
pub mod modelo;
pub mod olhar;
pub mod pedido;
pub mod portao;
pub mod prova_do_teste;
pub mod quem_pode;
pub mod regras;
pub mod releitura;
pub mod reproducao;
pub mod revisao;
pub mod revisao_lote;
pub mod revisor;
pub mod revisor_codigo;
pub mod seguranca;
pub mod sintaxe;
pub mod triagem;
pub mod triagem_autor;
pub mod vazamento;

pub use aviso::Aviso;
pub use ciclo::{rodar, Ambiente, Config, Relatorio};
pub use estado::Estado;
pub use modelo::{ArquivoMudado, Origem, Pr, StatusArquivo};
