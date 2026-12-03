//! Chave de idempotência da chamada em andamento (F32.4).
//!
//! O laço do agente calcula uma chave estável para cada chamada com efeito externo
//! (execução + id da chamada + ferramenta + argumentos) e roda a ferramenta dentro de
//! [`com_chave`]. A ferramenta que fala com um destino capaz de deduplicar (cabeçalho
//! `Idempotency-Key`, `_meta` do MCP) lê a chave com [`chave_atual`] e a repassa. Depois de
//! uma queda, a mesma chamada volta com a mesma chave, e o destino não repete o efeito.
//!
//! É um valor da tarefa (task-local), não um campo do [`crate::Contexto`]: ferramentas que não
//! ligam para isso não mudam nada.

use std::future::Future;

tokio::task_local! {
    static CHAVE: String;
}

/// Roda `f` com `chave` disponível em [`chave_atual`].
pub async fn com_chave<F: Future>(chave: String, f: F) -> F::Output {
    CHAVE.scope(chave, f).await
}

/// A chave da chamada em andamento, se o laço definiu uma.
pub fn chave_atual() -> Option<String> {
    CHAVE.try_with(|c| c.clone()).ok()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[tokio::test]
    async fn chave_so_existe_dentro_do_escopo() {
        assert_eq!(chave_atual(), None);
        let dentro = com_chave("k1".into(), async { chave_atual() }).await;
        assert_eq!(dentro.as_deref(), Some("k1"));
        assert_eq!(chave_atual(), None);
    }
}
