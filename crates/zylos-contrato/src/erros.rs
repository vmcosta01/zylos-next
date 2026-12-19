//! F60.12: erros iguais em todo lugar.
//!
//! A mesma falha devolve o mesmo código no HTTP do gateway, no MCP e no CLI, diz se dá para
//! tentar de novo e leva a versão deste contrato. Os campos que vão no corpo JSON (HTTP) e em
//! `error.data` (MCP) são [`CAMPO_CODIGO`], [`CAMPO_TENTAR`] e [`CAMPO_VERSAO`].

/// Versão do contrato de erros. Sobe quando um código muda de sentido ou sai.
pub const VERSAO: u32 = 1;

pub const CAMPO_CODIGO: &str = "codigo";
pub const CAMPO_TENTAR: &str = "tentar_de_novo";
pub const CAMPO_VERSAO: &str = "versao_contrato";

/// Cabeçalhos HTTP com o mesmo conteúdo (para corpo que não é JSON).
pub const CABECALHO_CODIGO: &str = "x-zylos-erro";
pub const CABECALHO_TENTAR: &str = "x-zylos-tentar-de-novo";
pub const CABECALHO_VERSAO: &str = "x-zylos-contrato-erros";

/// Os códigos fixos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codigo {
    PedidoInvalido,
    NaoAutenticado,
    SemPermissao,
    NaoEncontrado,
    Conflito,
    MuitoGrande,
    LimiteDeUso,
    Interno,
    Indisponivel,
    TempoEsgotado,
}

impl Codigo {
    pub const TODOS: [Codigo; 10] = [
        Codigo::PedidoInvalido,
        Codigo::NaoAutenticado,
        Codigo::SemPermissao,
        Codigo::NaoEncontrado,
        Codigo::Conflito,
        Codigo::MuitoGrande,
        Codigo::LimiteDeUso,
        Codigo::Interno,
        Codigo::Indisponivel,
        Codigo::TempoEsgotado,
    ];

    /// O nome fixo que vai no corpo e no cabeçalho.
    pub fn nome(self) -> &'static str {
        match self {
            Codigo::PedidoInvalido => "pedido_invalido",
            Codigo::NaoAutenticado => "nao_autenticado",
            Codigo::SemPermissao => "sem_permissao",
            Codigo::NaoEncontrado => "nao_encontrado",
            Codigo::Conflito => "conflito",
            Codigo::MuitoGrande => "muito_grande",
            Codigo::LimiteDeUso => "limite_de_uso",
            Codigo::Interno => "interno",
            Codigo::Indisponivel => "indisponivel",
            Codigo::TempoEsgotado => "tempo_esgotado",
        }
    }

    pub fn do_nome(nome: &str) -> Option<Codigo> {
        Codigo::TODOS.into_iter().find(|c| c.nome() == nome)
    }

    /// Repetir o mesmo pedido mais tarde pode dar certo (limite, serviço fora, demora).
    pub fn tentar_de_novo(self) -> bool {
        matches!(
            self,
            Codigo::LimiteDeUso | Codigo::Indisponivel | Codigo::TempoEsgotado
        )
    }

    /// O código de uma resposta HTTP de erro.
    pub fn do_status_http(status: u16) -> Codigo {
        match status {
            401 => Codigo::NaoAutenticado,
            403 => Codigo::SemPermissao,
            404 | 405 | 410 => Codigo::NaoEncontrado,
            409 | 412 => Codigo::Conflito,
            413 => Codigo::MuitoGrande,
            429 => Codigo::LimiteDeUso,
            408 | 504 => Codigo::TempoEsgotado,
            502 | 503 => Codigo::Indisponivel,
            400..=499 => Codigo::PedidoInvalido,
            _ => Codigo::Interno,
        }
    }

    /// O código de um erro JSON-RPC do MCP.
    pub fn do_erro_mcp(codigo: i64) -> Codigo {
        match codigo {
            -32700 | -32600 | -32602 => Codigo::PedidoInvalido,
            -32601 | -32002 => Codigo::NaoEncontrado,
            _ => Codigo::Interno,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nomes_sao_unicos_e_voltam() {
        for c in Codigo::TODOS {
            assert_eq!(Codigo::do_nome(c.nome()), Some(c));
        }
        assert_eq!(Codigo::do_nome("outro"), None);
    }

    #[test]
    fn mesma_falha_mesmo_codigo_no_http_e_no_mcp() {
        assert_eq!(Codigo::do_status_http(422), Codigo::PedidoInvalido);
        assert_eq!(Codigo::do_erro_mcp(-32602), Codigo::PedidoInvalido);
        assert_eq!(Codigo::do_status_http(404), Codigo::NaoEncontrado);
        assert_eq!(Codigo::do_erro_mcp(-32601), Codigo::NaoEncontrado);
        assert_eq!(Codigo::do_status_http(500), Codigo::Interno);
        assert_eq!(Codigo::do_erro_mcp(-32603), Codigo::Interno);
        assert!(Codigo::do_status_http(429).tentar_de_novo());
        assert!(Codigo::do_status_http(503).tentar_de_novo());
        assert!(!Codigo::do_status_http(403).tentar_de_novo());
    }
}
