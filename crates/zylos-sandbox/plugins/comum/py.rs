//! Semântica do CPython 3.13 que os portes do assimilador precisam reproduzir (texto, tipos,
//! conversões, arredondamento e formatação), compartilhada pelos plugins `qwen-mm-*`
//! (F39.109). Cada plugin inclui este arquivo com `#[path = "../../comum/py.rs"] mod py;`.
//! Rascunho por DeepSeek-V4.1 via GhostCLI; conferido contra o Python por testes de vetores.
#![allow(dead_code, reason = "módulo incluído por vários plugins, cada um usa uma parte")]

use serde_json::Value;

/// Exceção do Python: nome da classe e `str(exc)`.
#[derive(Debug, Clone, PartialEq)]
pub struct PyErr {
    pub tipo: String,
    pub mensagem: String,
}

pub fn err(tipo: &str, msg: impl Into<String>) -> PyErr {
    PyErr {
        tipo: tipo.into(),
        mensagem: msg.into(),
    }
}

include!("py_texto.rs");
include!("py_num.rs");
