//! O que o gateway e o cockpit precisam combinar e antes cada um escrevia por conta própria
//! (desembaraço C3). Sem dependências, para o cockpit (wasm) poder usar.
//!
//! As listas que mudam com a configuração do gateway (modos, níveis, limites) não ficam
//! aqui: o cockpit as lê em `GET /api/v1/contrato`.

#![forbid(unsafe_code)]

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

/// Arquivos que a instalação, o daemon e a CLI combinam (F57.4).
pub mod instalacao {
    /// Criado na pasta de dados para pedir ao daemon que termine a resposta em curso e saia.
    pub const MARCADOR_PARAR: &str = "parar-daemon";
    /// Gravado pelo daemon na pasta de dados que ele usa: prova que a pasta é do zylos e
    /// pode ser apagada pelo desinstalador.
    pub const SENTINELA_PASTA: &str = ".zylos-pasta";
}

/// Como subir e falar com o gateway: porta, variáveis de ambiente e rotas que o daemon, a CLI,
/// o app desktop e os crates usam de fora (desembaraço C7). O gateway lê os mesmos nomes.
pub mod gateway {
    /// Porta que o daemon tenta primeiro em 127.0.0.1.
    pub const PORTA_PADRAO: u16 = 3917;

    /// F39.50: códigos de saída do gateway. O daemon só reinicia em [`saida::Fim::Queda`].
    pub mod saida {
        /// Pediram para parar e as conexões terminaram dentro do prazo.
        pub const LIMPA: i32 = 0;
        /// Segundo pedido de parada (Ctrl+C ou SIGTERM de novo) durante a drenagem.
        pub const INTERROMPIDA: i32 = 4;
        /// O prazo de drenagem acabou com conexões ainda abertas.
        pub const PRAZO: i32 = 5;

        /// Como o processo do gateway terminou, visto de quem o supervisiona.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Fim {
            Limpa,
            Interrompida,
            Prazo,
            /// Qualquer outro código, ou morto por sinal sem código.
            Queda,
        }

        /// Classifica o código de saída (`None` = morto por sinal).
        ///
        /// ```
        /// use zylos_contrato::gateway::saida::{classificar, Fim};
        /// assert_eq!(classificar(Some(0)), Fim::Limpa);
        /// assert_eq!(classificar(Some(4)), Fim::Interrompida);
        /// assert_eq!(classificar(Some(5)), Fim::Prazo);
        /// assert_eq!(classificar(Some(1)), Fim::Queda);
        /// assert_eq!(classificar(None), Fim::Queda);
        /// ```
        pub fn classificar(codigo: Option<i32>) -> Fim {
            match codigo {
                Some(LIMPA) => Fim::Limpa,
                Some(INTERROMPIDA) => Fim::Interrompida,
                Some(PRAZO) => Fim::Prazo,
                _ => Fim::Queda,
            }
        }

        impl Fim {
            /// Só a queda pede reinício automático: as outras saídas foram pedidas.
            pub fn reiniciar(self) -> bool {
                self == Fim::Queda
            }
        }
    }

    /// Variáveis de ambiente que o gateway lê ao subir.
    pub mod env {
        /// Endereço de escuta (`127.0.0.1:3917`).
        pub const LISTEN: &str = "ZYLOS_LISTEN";
        /// Pasta de dados.
        pub const DADOS: &str = "ZYLOS_DADOS";
        /// Segundos que o encerramento espera as requisições em andamento.
        pub const SHUTDOWN_TIMEOUT_SECS: &str = "ZYLOS_SHUTDOWN_TIMEOUT_SECS";
    }

    /// Rotas do gateway, todas relativas a [`rotas::PREFIXO`]; o caminho completo sai de
    /// [`rotas::completa`].
    pub mod rotas {
        /// Prefixo de toda a API.
        pub const PREFIXO: &str = "/api/v1";
        /// `GET` (relativa): o gateway está de pé.
        pub const SAUDE: &str = "/health";
        /// `POST` (relativa): encerra o gateway com calma.
        pub const ENCERRAR: &str = "/sistema/encerrar";
        /// `POST` (relativa): grava um backup dos dados.
        pub const BACKUP: &str = "/sistema/backup";
        /// Ganchos (relativa). A defesa do agente recusa comandos que a chamem.
        pub const GANCHOS: &str = "/ganchos";

        /// Caminho completo de uma rota relativa.
        ///
        /// ```
        /// use zylos_contrato::gateway::rotas;
        /// assert_eq!(rotas::completa(rotas::ENCERRAR), "/api/v1/sistema/encerrar");
        /// ```
        pub fn completa(relativa: &str) -> String {
            format!("{PREFIXO}{relativa}")
        }

        /// Captura de tela de uma sessão do computer view.
        pub fn captura_computer_view(sessao: &str) -> String {
            format!("{PREFIXO}/computer-view/sessions/{sessao}/screenshot")
        }
    }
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

    #[test]
    fn rotas_do_gateway_ficam_sob_o_prefixo() {
        use super::gateway::rotas;
        assert_eq!(rotas::completa(rotas::SAUDE), "/api/v1/health");
        assert_eq!(rotas::completa(rotas::GANCHOS), "/api/v1/ganchos");
        assert_eq!(
            rotas::captura_computer_view("s1"),
            "/api/v1/computer-view/sessions/s1/screenshot"
        );
    }
}
