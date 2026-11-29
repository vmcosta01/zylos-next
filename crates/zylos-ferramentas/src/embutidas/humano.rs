//! `humano.perguntar`: o agente faz uma pergunta ao operador e espera a resposta.
//!
//! Quem trata a chamada é o laço do agente (pausa a execução em `aguardando_resposta` e usa
//! a resposta como resultado). Chamada fora de uma execução, só devolve erro.

use async_trait::async_trait;
use serde_json::{json, Value};

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Nome da ferramenta que pausa a execução até uma pessoa responder.
pub const PERGUNTA: &str = "humano.perguntar";

pub struct Perguntar {
    perfil: Perfil,
}

impl Default for Perguntar {
    fn default() -> Self {
        Perguntar {
            perfil: Perfil::novo(
                PERGUNTA,
                "Faz uma pergunta à pessoa que acompanha a execução e espera a resposta. Use só quando faltar uma informação ou decisão que você não consegue obter sozinho.",
                json!({
                    "type": "object",
                    "properties": {
                        "pergunta": {"type": "string", "minLength": 1, "maxLength": 2000},
                        "opcoes": {"type": "array", "items": {"type": "string", "maxLength": 200}, "maxItems": 6},
                        "campos": {
                            "type": "array",
                            "maxItems": 20,
                            "description": "Para pedir vários dados de uma vez: a tela mostra um formulário e a resposta chega como JSON {nome: valor}.",
                            "items": {
                                "type": "object",
                                "properties": {
                                    "nome": {"type": "string", "pattern": "^[a-z_][a-z0-9_]{0,40}$"},
                                    "rotulo": {"type": "string", "maxLength": 200},
                                    "tipo": {"type": "string", "enum": ["texto", "numero", "escolha", "booleano", "data", "longo"]},
                                    "opcoes": {"type": "array", "items": {"type": "string", "maxLength": 200}, "maxItems": 30},
                                    "obrigatorio": {"type": "boolean"}
                                },
                                "required": ["nome"],
                                "additionalProperties": false
                            }
                        }
                    },
                    "required": ["pergunta"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }
}

#[async_trait]
impl Ferramenta for Perguntar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, _: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        Err(ErroFerramenta::falhou(
            "humano.perguntar só funciona dentro de uma execução do agente",
        ))
    }
}
