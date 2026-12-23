//! As rotinas jurídicas que usam rede e disco (F64.2, F66.3, F78.1) e as ferramentas que os bots
//! chamam na conversa (F82.7). A lógica está em `zylos_juridico`; o `zylos` de linha de comando e
//! os bots usam as mesmas funções daqui.

pub mod djen;
pub mod jurisprudencia;
pub mod pdf;
pub mod processo;

/// O que uma consulta devolve: o texto para mostrar e o código de saída do comando.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resultado {
    pub texto: String,
    pub codigo: i32,
    /// O tribunal marca o processo como sigiloso: o texto não vai para um modelo.
    pub sigiloso: bool,
}

impl Resultado {
    fn novo(texto: String, codigo: i32) -> Self {
        Self {
            texto,
            codigo,
            sigiloso: false,
        }
    }
}
