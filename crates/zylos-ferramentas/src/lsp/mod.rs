//! Inteligência de código (37.18): cliente LSP próprio que conversa por stdio com servidores
//! de linguagem (rust-analyzer, pyright, typescript-language-server, gopls). O agente vê os
//! erros logo depois de editar e tem "ir para definição" e "quem usa isto".

pub mod cliente;
pub mod ferramentas;
pub mod posicao;
mod quadro;
pub mod servidores;

pub use cliente::{ClienteLsp, Diagnostico, Severidade};
pub use ferramentas::{anexar_nota, nota_pos_edicao, todas};
pub use servidores::{cliente_para, raiz_projeto, servidor_para, Servidor};
