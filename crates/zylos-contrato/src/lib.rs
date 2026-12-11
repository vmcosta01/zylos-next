//! O que o gateway e o cockpit precisam combinar e antes cada um escrevia por conta própria
//! (desembaraço C3). Sem dependências, para o cockpit (wasm) poder usar.
//!
//! As listas que mudam com a configuração do gateway (modos, níveis, limites) não ficam
//! aqui: o cockpit as lê em `GET /api/v1/contrato`.

/// Sincronização de documentos colaborativos (CRDT, yrs).
pub mod crdt {
    /// Raiz de texto do documento compartilhado.
    pub const TEXT_ROOT: &str = "content";
    /// Tag de `Message::Custom` usada para ping/pong (medir o tempo de ida e volta).
    pub const PING_TAG: u8 = 100;
}

/// Aprovações (HITL).
pub mod aprovacoes {
    /// O risco de um pedido, pela categoria da ação.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Risco {
        Alto,
        Medio,
        Baixo,
    }

    impl Risco {
        /// Categoria (`action_category` do pedido) → risco. Categoria desconhecida é baixo,
        /// como `low_risk`.
        ///
        /// # Examples
        ///
        /// ```
        /// use zylos_contrato::aprovacoes::Risco;
        /// assert_eq!(Risco::da_categoria("payment"), Risco::Alto);
        /// assert!(!Risco::da_categoria("deploy").permite_regra());
        /// ```
        pub fn da_categoria(categoria: &str) -> Self {
            match categoria {
                "deploy" | "payment" | "sign_document" => Risco::Alto,
                "send_message" | "delete_resource" | "read_sensitive" => Risco::Medio,
                _ => Risco::Baixo,
            }
        }

        /// Se o pedido pode virar regra "sempre permitir". Risco alto sempre pergunta
        /// (DESIGN_SYSTEM v2.1, decisão D1).
        pub fn permite_regra(self) -> bool {
            self != Risco::Alto
        }
    }
}

/// O histórico de conversa que o cockpit manda em `executar`.
pub mod historico {
    /// `papel` de uma mensagem da pessoa.
    pub const PAPEL_USUARIO: &str = "usuario";
    /// `papel` de uma resposta do bot.
    pub const PAPEL_ASSISTENTE: &str = "assistente";
}

#[cfg(test)]
mod testes {
    use super::aprovacoes::Risco;

    #[test]
    fn risco_por_categoria() {
        for c in ["deploy", "payment", "sign_document"] {
            assert_eq!(Risco::da_categoria(c), Risco::Alto, "{c}");
            assert!(!Risco::da_categoria(c).permite_regra());
        }
        for c in ["send_message", "delete_resource", "read_sensitive"] {
            assert_eq!(Risco::da_categoria(c), Risco::Medio, "{c}");
        }
        assert_eq!(Risco::da_categoria("low_risk"), Risco::Baixo);
        assert!(Risco::da_categoria("inventada").permite_regra());
    }
}
