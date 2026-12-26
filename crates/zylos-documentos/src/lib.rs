//! # zylos-documentos
//!
//! F33 trilha C: o zylos se corrige pelos próprios documentos.
//!
//! - [`indice`] (33.14): todos os documentos do manifesto (`docs/CONCEITOS-DESENVOLVIMENTO-IA.md`)
//!   em 5 famílias, com os pares `.md` ↔ `.runbook.yaml` e os obrigatórios da camada 5.
//! - [`busca`]: o documento operacional certo para um incidente do SOAR.
//! - [`deriva`] (33.16): o auditor de deriva entre documento e código, com catraca.
//! - [`correcao`] (33.15): achar → executar → verificar → corrigir → portão → ensaio → aplicar
//!   → pós-incidente, com o log de decisões assinado da 34.9 ([`metodo`]).
//! - [`doc_pasta`] (F50.12): documentação inicial por pasta com leitores só de leitura; mais de
//!   15 pastas pede confirmação; pasta não lida aparece no relatório com o motivo.

#![forbid(unsafe_code)]

pub mod agente_frio;
pub mod busca;
pub mod catalogo;
pub mod correcao;
pub mod deriva;
pub mod doc_pasta;
pub mod familia;
pub mod fatos;
pub mod indice;
pub mod indice_pasta;
pub mod links;
pub mod metodo;
pub mod pecas;
pub mod portao;
pub mod proibidos;
pub mod publicacao;
pub mod reorganizar;
pub mod runbook;

pub use busca::{sugerir, Incidente, Sugestao};
pub use familia::{Autonomia, Familia, Tipo};
pub use indice::{Documento, Indice};
