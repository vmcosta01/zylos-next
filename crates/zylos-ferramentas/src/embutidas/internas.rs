//! Ferramentas que o laço do agente trata por dentro: o plano da execução e a delegação a
//! subagentes. Aqui ficam só o nome, a descrição e o esquema; chamadas fora de uma execução
//! devolvem erro.

use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

pub const PLANO_ESCREVER: &str = "plano.escrever";
pub const PLANO_ATUALIZAR: &str = "plano.atualizar";
pub const DELEGAR: &str = "agente.delegar";
/// Modo plano (37.4): o agente mostra o plano e espera a pessoa aprovar antes de mexer.
pub const PLANO_APRESENTAR: &str = "plano.apresentar";

/// O laço do agente trata esta ferramenta por dentro?
pub fn interna(nome: &str) -> bool {
    matches!(
        nome,
        PLANO_ESCREVER | PLANO_ATUALIZAR | PLANO_APRESENTAR | DELEGAR
    )
}

pub struct Interna {
    perfil: Perfil,
}

const ESTADOS: [&str; 4] = ["pendente", "fazendo", "feito", "cancelado"];

impl Interna {
    pub fn plano_escrever() -> Self {
        Interna {
            perfil: Perfil::novo(
                PLANO_ESCREVER,
                "Escreve (ou reescreve) o plano da tarefa: uma lista curta de passos. Use no começo de tarefas com várias etapas e mantenha atualizado com plano.atualizar.",
                json!({
                    "type": "object",
                    "properties": {
                        "itens": {
                            "type": "array", "minItems": 1, "maxItems": 30,
                            "items": {
                                "type": "object",
                                "properties": {
                                    "id": {"type": "string", "maxLength": 40},
                                    "descricao": {"type": "string", "minLength": 1, "maxLength": 500},
                                    "estado": {"enum": ESTADOS}
                                },
                                "required": ["descricao"],
                                "additionalProperties": false
                            }
                        }
                    },
                    "required": ["itens"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }

    pub fn plano_atualizar() -> Self {
        Interna {
            perfil: Perfil::novo(
                PLANO_ATUALIZAR,
                "Muda o estado de um item do plano (pendente, fazendo, feito, cancelado) e, se quiser, a descrição.",
                json!({
                    "type": "object",
                    "properties": {
                        "id": {"type": "string", "minLength": 1, "maxLength": 40},
                        "estado": {"enum": ESTADOS},
                        "descricao": {"type": "string", "minLength": 1, "maxLength": 500}
                    },
                    "required": ["id", "estado"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }

    pub fn plano_apresentar() -> Self {
        Interna {
            perfil: Perfil::novo(
                PLANO_APRESENTAR,
                "Só no modo plano: mostra o plano à pessoa e espera ela aprovar. Escreva antes os passos com plano.escrever; aqui vai um resumo curto, em português simples, do que vai mudar e por quê. Aprovado, você sai do modo plano e pode executar; recusado, você recebe o motivo e ajusta o plano.",
                json!({
                    "type": "object",
                    "properties": {
                        "resumo": {"type": "string", "minLength": 1, "maxLength": 8000}
                    },
                    "required": ["resumo"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }

    pub fn delegar() -> Self {
        Interna {
            perfil: Perfil::novo(
                DELEGAR,
                "Passa uma parte do trabalho a um subagente, que começa com a conversa limpa e devolve só o resultado final. Escreva a tarefa completa, com todo o contexto que ele precisa. Várias delegações na mesma resposta rodam em paralelo. `perfil` é o nome do bot que faz o papel (pesquisador, revisor...); sem ele, uma cópia de você mesmo.",
                json!({
                    "type": "object",
                    "properties": {
                        "tarefa": {"type": "string", "minLength": 1, "maxLength": 20000},
                        "perfil": {"type": "string", "maxLength": 64},
                        "max_passos": {"type": "integer", "minimum": 1, "maximum": 100}
                    },
                    "required": ["tarefa"],
                    "additionalProperties": false
                }),
                // Para o pai é só leitura: o que o subagente fizer passa pelas regras dele.
                Efeito::Leitura,
            )
            .com_tempo_limite(Duration::from_secs(3600)),
        }
    }
}

#[async_trait]
impl Ferramenta for Interna {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, _: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        Err(ErroFerramenta::falhou(format!(
            "{} só funciona dentro de uma execução do agente",
            self.perfil.nome
        )))
    }
}
