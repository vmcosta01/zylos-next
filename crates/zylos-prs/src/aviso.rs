//! Aviso que a fila manda para fora (Telegram, cockpit), com ou sem pedido de sim.

/// Um aviso é só texto ou um pedido de "pode entrar?" preso a um PR e a um commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aviso {
    pub texto: String,
    /// `(número do PR, sha do commit)` quando o aviso pede o sim do Victor.
    pub pedir_sim: Option<(u64, String)>,
}

impl Aviso {
    /// Aviso simples, sem botões.
    pub fn texto(t: impl Into<String>) -> Self {
        Self {
            texto: t.into(),
            pedir_sim: None,
        }
    }

    /// Aviso que pede o sim para o PR `numero` no commit `sha`.
    pub fn sim(t: impl Into<String>, numero: u64, sha: impl Into<String>) -> Self {
        Self {
            texto: t.into(),
            pedir_sim: Some((numero, sha.into())),
        }
    }
}
