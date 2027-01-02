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

pub mod conversa_voz;
pub mod erros;
pub mod robo;
pub mod voz;

/// Projetos.
pub mod projetos {
    /// O nome (id) de um projeto a partir do título que a pessoa digitou: minúsculas, sem os
    /// acentos do português, e o resto vira um só `-`; até 40 caracteres. Vazio quando o
    /// título não tem letra nem número.
    ///
    /// # Examples
    ///
    /// ```
    /// use zylos_contrato::projetos::nome_de_projeto;
    /// assert_eq!(nome_de_projeto("AÇÃO de Cobrança (2026)"), "acao-de-cobranca-2026");
    /// assert_eq!(nome_de_projeto("!!!"), "");
    /// ```
    pub fn nome_de_projeto(titulo: &str) -> String {
        const MAX: usize = 40;
        let mut nome = String::new();
        for c in titulo.to_lowercase().chars() {
            let c = match c {
                'á' | 'à' | 'â' | 'ã' => 'a',
                'é' | 'ê' => 'e',
                'í' => 'i',
                'ó' | 'ô' | 'õ' => 'o',
                'ú' | 'ü' => 'u',
                'ç' => 'c',
                _ => c,
            };
            if c.is_ascii_alphanumeric() {
                nome.push(c);
            } else if !nome.is_empty() && !nome.ends_with('-') {
                nome.push('-');
            }
        }
        nome.truncate(MAX);
        nome.trim_end_matches('-').to_string()
    }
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
    /// Quantas mensagens o gateway aceita num pedido.
    pub const MAX_TURNOS: usize = 100;
    /// Caracteres por mensagem.
    pub const MAX_TEXTO: usize = 40_000;
    /// Caracteres somando todas as mensagens.
    pub const MAX_TOTAL: usize = 400_000;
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

        /// Aprovaram reiniciar o gateway (F100.4): quem supervisiona sobe de novo, como numa queda.
        pub const REINICIO: i32 = 6;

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
        /// assert_eq!(classificar(Some(6)), Fim::Queda);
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

        /// O arquivo em que o serviço anuncia o gateway: `gateway.json` na pasta de
        /// [`DADOS`], senão em `<casa>/.zylos`. Quem escreve (serviço) e quem lê (linha de
        /// comando) usam esta regra; o aplicativo tem uma cópia em `config.rs`.
        ///
        /// ```
        /// use zylos_contrato::gateway::env::arquivo_anuncio;
        /// let casa = std::path::Path::new("casa");
        /// let da_casa = Some(casa.join(".zylos").join("gateway.json"));
        /// assert_eq!(arquivo_anuncio(None, Some(casa.into())), da_casa);
        /// assert_eq!(arquivo_anuncio(Some(" ".into()), Some(casa.into())), da_casa);
        /// assert_eq!(
        ///     arquivo_anuncio(Some("dados".into()), Some(casa.into())),
        ///     Some(std::path::Path::new("dados").join("gateway.json"))
        /// );
        /// assert_eq!(arquivo_anuncio(None, None), None);
        /// ```
        pub fn arquivo_anuncio(
            dados: Option<std::ffi::OsString>,
            casa: Option<std::path::PathBuf>,
        ) -> Option<std::path::PathBuf> {
            dados
                .filter(|d| !d.to_string_lossy().trim().is_empty())
                .map(std::path::PathBuf::from)
                .or_else(|| casa.map(|c| c.join(".zylos")))
                .map(|d| d.join("gateway.json"))
        }
        /// `1` quando quem subiu o gateway sobe outro se ele cair (serviço e aplicativo).
        pub const SUPERVISIONADO: &str = "ZYLOS_SUPERVISIONADO";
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

/// F49.12: estimativa de custo por hora de reunião, igual no gateway e no cockpit.
///
/// A conta é por hora com a sala do jeito que está agora: quantas pessoas, se a mídia passa
/// pelo servidor (SFU), se a gravação e o agente que transcreve estão ligados.
pub mod sala_custo {
    /// Vídeo mais áudio que cada pessoa manda, em Mbit/s (720p moderado + Opus).
    pub const MBPS_POR_PESSOA: f64 = 1.24;

    /// Preços em dólar (configuráveis no gateway).
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Precos {
        /// Saída de dados do servidor, por GB.
        pub banda_gb: f64,
        /// Transcrição, por minuto de áudio.
        pub transcricao_min: f64,
        /// GPU própria ligada para transcrever, por hora (0 quando é um provedor).
        pub gpu_hora: f64,
        /// Guardar gravação, por GB por mês.
        pub armazenamento_gb_mes: f64,
        /// Cada ata escrita pelo modelo.
        pub ata: f64,
    }

    impl Default for Precos {
        fn default() -> Self {
            Self {
                banda_gb: 0.09,
                transcricao_min: 0.006,
                gpu_hora: 0.0,
                armazenamento_gb_mes: 0.023,
                ata: 0.01,
            }
        }
    }

    /// Como a sala está.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Situacao {
        /// Pessoas na chamada.
        pub pessoas: u32,
        /// A mídia passa pelo servidor (SFU). Sem ele (P2P) o servidor não paga banda.
        pub sfu: bool,
        /// Gravação ligada.
        pub gravando: bool,
        /// Agente ouvindo e transcrevendo.
        pub agente: bool,
    }

    /// Custo estimado de uma hora.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Estimativa {
        /// GB que saem do servidor por hora.
        pub banda_gb: f64,
        /// Dólares de banda.
        pub usd_banda: f64,
        /// Dólares de transcrição (provedor ou GPU).
        pub usd_transcricao: f64,
        /// GB gravados por hora.
        pub gravacao_gb: f64,
        /// Dólares para guardar a gravação de uma hora por um mês.
        pub usd_gravacao_mes: f64,
        /// Dólares da ata.
        pub usd_ata: f64,
        /// Soma (banda, transcrição, um mês de gravação e a ata).
        pub usd_total: f64,
    }

    fn gb_por_hora(mbps: f64) -> f64 {
        mbps * 3600.0 / 8.0 / 1000.0
    }

    /// Estima uma hora de reunião.
    ///
    /// # Examples
    ///
    /// ```
    /// use zylos_contrato::sala_custo::{estimar, Precos, Situacao};
    /// let e = estimar(&Precos::default(), Situacao { pessoas: 2, sfu: true, gravando: false, agente: false });
    /// assert!(e.usd_banda > 0.0 && e.usd_transcricao == 0.0);
    /// ```
    pub fn estimar(p: &Precos, s: Situacao) -> Estimativa {
        let n = f64::from(s.pessoas);
        // No SFU cada pessoa recebe as outras n-1 do servidor.
        let banda_gb = if s.sfu && s.pessoas > 1 {
            gb_por_hora(n * (n - 1.0) * MBPS_POR_PESSOA)
        } else {
            0.0
        };
        let usd_banda = banda_gb * p.banda_gb;
        let usd_transcricao = if s.agente {
            60.0 * p.transcricao_min + p.gpu_hora
        } else {
            0.0
        };
        let gravacao_gb = if s.gravando {
            gb_por_hora(n * MBPS_POR_PESSOA)
        } else {
            0.0
        };
        let usd_gravacao_mes = gravacao_gb * p.armazenamento_gb_mes;
        let usd_ata = if s.agente { p.ata } else { 0.0 };
        Estimativa {
            banda_gb,
            usd_banda,
            usd_transcricao,
            gravacao_gb,
            usd_gravacao_mes,
            usd_ata,
            usd_total: usd_banda + usd_transcricao + usd_gravacao_mes + usd_ata,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn quatro_pessoas_no_sfu_com_agente_e_gravacao() {
            let e = estimar(
                &Precos::default(),
                Situacao {
                    pessoas: 4,
                    sfu: true,
                    gravando: true,
                    agente: true,
                },
            );
            // 4 × 3 × 1,24 Mbit/s por uma hora = 6,696 GB.
            assert!((e.banda_gb - 6.696).abs() < 1e-9);
            assert!((e.usd_transcricao - 0.36).abs() < 1e-9);
            assert!((e.gravacao_gb - 2.232).abs() < 1e-9);
            // 6,696 × 0,09 + 0,36 + 2,232 × 0,023 + 0,01.
            assert!((e.usd_total - 1.023976).abs() < 1e-9, "{}", e.usd_total);
        }

        #[test]
        fn p2p_e_sozinho_nao_pagam_banda() {
            let p = Precos::default();
            let s = Situacao {
                pessoas: 5,
                sfu: false,
                gravando: false,
                agente: false,
            };
            assert_eq!(estimar(&p, s).usd_total, 0.0);
            let s = Situacao {
                pessoas: 1,
                sfu: true,
                ..s
            };
            assert_eq!(estimar(&p, s).banda_gb, 0.0);
        }
    }
}
