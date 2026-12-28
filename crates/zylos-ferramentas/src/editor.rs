//! Ponte do editor (27.23 e 27.24): o que o gateway e o `zylos-cli acp` dizem um ao outro
//! quando a conversa vem de um editor de código.
//!
//! O bot roda no gateway, mas o arquivo aberto, o terminal e os servidores MCP estão no
//! editor. O `zylos-cli acp` anuncia o que o editor oferece ([`Anuncio`]), busca os pedidos
//! por HTTP e devolve cada [`Resposta`]. A aprovação, o egress e o rastro acontecem antes, no
//! gateway, como em qualquer ferramenta.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{ErroFerramenta, Saida};

/// Começo do nome de todo servidor MCP vindo do editor (`mcp.editor_<nome>.<ferramenta>`).
pub const PREFIXO_MCP: &str = "editor_";

/// O que o editor de uma sessão oferece.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Anuncio {
    /// Nome do editor, para as mensagens.
    #[serde(default)]
    pub editor: String,
    /// Sistema da máquina do editor (`std::env::consts::OS`).
    #[serde(default)]
    pub sistema: String,
    /// Pasta aberta no editor.
    #[serde(default)]
    pub pasta: String,
    /// O editor roda na máquina do gateway: `pasta` é uma pasta que o gateway também vê.
    #[serde(default)]
    pub mesma_maquina: bool,
    /// Lê e grava arquivos pelo editor.
    #[serde(default)]
    pub arquivos: bool,
    /// Roda comandos no terminal do editor.
    #[serde(default)]
    pub terminal: bool,
    /// Servidores MCP que o editor passou e que conectaram.
    #[serde(default)]
    pub mcp: Vec<FerramentaMcp>,
}

/// Uma ferramenta de um servidor MCP do editor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FerramentaMcp {
    /// Nome completo (`mcp.editor_<servidor>.<ferramenta>`).
    pub nome: String,
    pub descricao: String,
    pub esquema: Value,
}

/// Um recado do gateway para o lado do editor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Pedido {
    /// Rode a ferramenta e responda com o mesmo `id`.
    Chamar {
        id: String,
        ferramenta: String,
        argumentos: Value,
    },
    /// Ninguém espera mais a resposta do pedido `id`: pare o que estiver rodando.
    Cancelar { id: String },
}

/// O resultado de um [`Pedido::Chamar`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resposta {
    pub id: String,
    #[serde(flatten)]
    pub resultado: Resultado,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Resultado {
    Feito {
        saida: Saida,
        /// [`Saida::completa`], que não é serializada junto da saída.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        completa: Option<String>,
    },
    Erro(ErroFerramenta),
}

impl From<Result<Saida, ErroFerramenta>> for Resultado {
    fn from(r: Result<Saida, ErroFerramenta>) -> Self {
        match r {
            Ok(mut saida) => Resultado::Feito {
                completa: saida.completa.take(),
                saida,
            },
            Err(e) => Resultado::Erro(e),
        }
    }
}

impl From<Resultado> for Result<Saida, ErroFerramenta> {
    fn from(r: Resultado) -> Self {
        match r {
            Resultado::Feito { saida, completa } => Ok(Saida { completa, ..saida }),
            Resultado::Erro(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_resposta_atravessa_o_http_com_a_saida_inteira() {
        let saida = Saida::texto("curta").com_completa("a saída inteira");
        let r = Resposta {
            id: "p1".into(),
            resultado: Ok(saida.clone()).into(),
        };
        let volta: Resposta = serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
        assert_eq!(volta.id, "p1");
        assert_eq!(Result::from(volta.resultado), Ok(saida));
    }

    #[test]
    fn o_erro_continua_do_mesmo_tipo() {
        let r = Resposta {
            id: "p2".into(),
            resultado: Err(ErroFerramenta::Negada("não".into())).into(),
        };
        let v = serde_json::to_value(&r).unwrap();
        assert_eq!(v["erro"], json!({"tipo": "negada", "detalhe": "não"}));
        let volta: Resposta = serde_json::from_value(v).unwrap();
        assert_eq!(
            Result::from(volta.resultado),
            Err(ErroFerramenta::Negada("não".into()))
        );
    }
}
