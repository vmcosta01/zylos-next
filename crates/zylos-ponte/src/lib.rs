//! Ponte para programas sem API (F73): do "tenho autorização?" até operações prontas para usar,
//! sem chutar. Método do bridge-anything (MIT) e ideias do REA (MIT), reescritos em Rust.
//!
//! A ordem é obrigatória: autorizar ([`autorizacao`]) → achar o dado ([`varredor`]) → provar cada
//! tabela com a estrutura, o comando no código do programa ([`codigo`]), o que uma ação muda
//! ([`foto`]) e a tela → mapa ([`mapa`]) → contrato e operações ([`contrato`], [`fonte`]).

pub mod anonimo;
pub mod autorizacao;
pub mod codigo;
pub mod conexoes;
pub mod contrato;
pub mod copia_teste;
pub mod entrega;
pub mod escada;
pub mod ferramentas;
pub mod fonte;
pub mod foto;
pub mod gravacao;
pub mod mapa;
pub mod oficina;
pub mod pasta;
pub mod registro;
pub mod uso;
pub mod varredor;
