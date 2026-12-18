//! Servidor que sobe mesmo sem o que precisa (F61.16).
//!
//! Quando o zylos não consegue montar o motor (configuração inválida, banco travado, pasta de
//! dados sem permissão), o cliente MCP não deve ver a conexão cair sem explicação. Este backend
//! responde ao `initialize` normalmente, anuncia uma ferramenta só, [`NOME`], e toda chamada
//! devolve o motivo e o que fazer, como falha legível pelo modelo do cliente.

use async_trait::async_trait;
use serde_json::{json, Value};

use crate::{Backend, Ctx, ErroMcp, Ferramenta, InfoServidor, Resultado};

/// A ferramenta que diz por que o zylos está indisponível.
pub const NOME: &str = "zylos.estado";

/// Backend que só explica o que falta.
#[derive(Debug, Clone)]
pub struct Indisponivel {
    /// O que falhou, numa linha.
    pub motivo: String,
    /// O que a pessoa faz para resolver.
    pub como_resolver: String,
}

impl Indisponivel {
    /// O texto que toda chamada devolve.
    /// Numa linha só: erros de leitura (TOML, SQLite) vêm com quebras e desenhos.
    pub fn mensagem(&self) -> String {
        let linha = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
        format!(
            "O zylos está indisponível: {}. Faça: {}. Depois reinicie o servidor MCP.",
            linha(&self.motivo),
            linha(&self.como_resolver)
        )
    }
}

#[async_trait]
impl Backend for Indisponivel {
    fn info(&self) -> InfoServidor {
        InfoServidor {
            nome: "zylos".into(),
            titulo: Some("zylos (indisponível)".into()),
            versao: env!("CARGO_PKG_VERSION").into(),
            instrucoes: Some(self.mensagem()),
        }
    }

    async fn ferramentas(&self, _ctx: &Ctx) -> Result<Vec<Ferramenta>, ErroMcp> {
        Ok(vec![Ferramenta::nova(
            NOME,
            format!(
                "Diz por que o zylos não subiu e o que fazer. {}",
                self.mensagem()
            ),
            json!({"type": "object", "properties": {}, "additionalProperties": false}),
        )])
    }

    /// Qualquer nome responde com o motivo: o cliente pode ter guardado a lista de antes.
    async fn chamar(&self, _ctx: &Ctx, _nome: &str, _args: Value) -> Result<Resultado, ErroMcp> {
        Ok(Resultado::falha(self.mensagem()))
    }
}
