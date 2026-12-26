//! Um valor que só vive na memória do processo: não sobrevive a um reinício.
//!
//! O que se perde: tudo, quando o processo morre. O que fica no disco é só o que o
//! `#[serde(skip)]` deixa passar, e o campo volta ao padrão ao ser lido de volta.
//!
//! Quando usar: quando dá para refazer o valor depois da queda, ou quando ele não vale
//! depois dela. Se o valor não pode ser refeito, ele não é `NaoDuravel`: é estado de
//! verdade, e vai para o disco.
//!
//! Quem refaz as prévias: [`Agente::refazer_previas`](crate::Agente::refazer_previas),
//! chamado pelo gateway quando religa uma execução que espera aprovação.
//!
//! O tipo não tem `Serialize` nem `Deserialize` de propósito: num tipo que vai para o
//! disco, o campo só compila com `#[serde(skip)]`.
//!
//! ```rust,compile_fail
//! use serde::{Deserialize, Serialize};
//! use zylos_agente::NaoDuravel;
//!
//! #[derive(Serialize, Deserialize)]
//! struct Rascunho {
//!     texto: NaoDuravel<String>,
//! }
//!
//! fn main() {
//!     let r = Rascunho { texto: NaoDuravel::novo(String::new()) };
//!     let _ = serde_json::to_string(&r);
//! }
//! ```

use std::ops::{Deref, DerefMut};

/// Um valor que só vive na memória do processo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NaoDuravel<T>(T);

impl<T> NaoDuravel<T> {
    pub fn novo(valor: T) -> Self {
        Self(valor)
    }
}

impl<T> Deref for NaoDuravel<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> DerefMut for NaoDuravel<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

#[cfg(test)]
mod testes {
    use super::NaoDuravel;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
    struct Rascunho {
        #[serde(skip)]
        texto: NaoDuravel<String>,
    }

    #[test]
    fn escrita_e_leitura_deixam_o_campo_fora() {
        let rascunho = Rascunho {
            texto: NaoDuravel::novo("rascunho".to_string()),
        };
        let json = serde_json::to_string(&rascunho).unwrap();
        assert_eq!(json, "{}");
        let lido: Rascunho = serde_json::from_str(&json).unwrap();
        assert_eq!(lido.texto, NaoDuravel::default());
    }
}
