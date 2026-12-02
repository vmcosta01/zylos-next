//! Pedidos do agente a uma pessoa (F35.3): `humano.perguntar`, `humano.pedir_segredo`,
//! `humano.pedir_login` e `humano.passar_controle`.
//!
//! Quem trata a chamada é o laço do agente (pausa a execução em `aguardando_resposta`, com
//! um pedido tipado em `Execucao::pedido`, e usa a resposta como resultado). Chamada fora de
//! uma execução, só devolve erro. Os outros tipos de pedido (aprovar, acesso ao computador e
//! gasto) nascem das regras de aprovação e de gasto, não de uma ferramenta.

use async_trait::async_trait;
use serde_json::{json, Value};

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Nome da ferramenta que pausa a execução até uma pessoa responder.
pub const PERGUNTA: &str = "humano.perguntar";
/// Pede um segredo (senha, chave, token). O valor vai direto para o cofre, nunca ao modelo.
pub const SEGREDO: &str = "humano.pedir_segredo";
/// Pede que a pessoa faça login num servidor MCP ou site (OAuth) e avise quando terminar.
pub const LOGIN: &str = "humano.pedir_login";
/// Passa o controle (navegador ou computador) para a pessoa e espera ela devolver.
pub const CONTROLE: &str = "humano.passar_controle";

/// Ferramentas que pausam a execução à espera de uma pessoa.
pub const PEDIDOS: [&str; 4] = [PERGUNTA, SEGREDO, LOGIN, CONTROLE];

/// `nome` é uma das ferramentas que pausam à espera de uma pessoa?
pub fn pedido_humano(nome: &str) -> bool {
    PEDIDOS.contains(&nome)
}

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

impl Perguntar {
    /// `humano.pedir_segredo {nome, motivo}`.
    pub fn segredo() -> Self {
        Perguntar {
            perfil: Perfil::novo(
                SEGREDO,
                "Pede à pessoa um segredo (senha, chave de API, token). O valor vai direto para o cofre e você nunca vê; depois as ferramentas que usam esse nome já o recebem. Diga em `motivo` para que serve.",
                json!({
                    "type": "object",
                    "properties": {
                        "nome": {"type": "string", "pattern": "^[A-Z][A-Z0-9_]{0,63}$", "description": "Nome no cofre, em maiúsculas, ex. GITHUB_TOKEN (não pode começar com ZYLOS_)"},
                        "motivo": {"type": "string", "minLength": 1, "maxLength": 500}
                    },
                    "required": ["nome", "motivo"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            )
            .com_envio_para_fora(false),
        }
    }

    /// `humano.pedir_login {servidor, url, motivo}`.
    pub fn login() -> Self {
        Perguntar {
            perfil: Perfil::novo(
                LOGIN,
                "Pede à pessoa para entrar (login) num servidor MCP ou site e avisar quando terminar. Use quando uma ferramenta falhar por falta de login.",
                json!({
                    "type": "object",
                    "properties": {
                        "servidor": {"type": "string", "minLength": 1, "maxLength": 200},
                        "url": {"type": "string", "maxLength": 2000},
                        "motivo": {"type": "string", "minLength": 1, "maxLength": 500}
                    },
                    "required": ["servidor", "motivo"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            )
            .com_envio_para_fora(false),
        }
    }

    /// `humano.passar_controle {onde, motivo}`.
    pub fn controle() -> Self {
        Perguntar {
            perfil: Perfil::novo(
                CONTROLE,
                "Passa o controle do navegador ou do computador para a pessoa (captcha, confirmação no banco, passo que só ela pode fazer) e espera ela devolver.",
                json!({
                    "type": "object",
                    "properties": {
                        "onde": {"type": "string", "enum": ["navegador", "computador", "celular"]},
                        "motivo": {"type": "string", "minLength": 1, "maxLength": 500}
                    },
                    "required": ["onde", "motivo"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            )
            .com_envio_para_fora(false),
        }
    }
}

#[async_trait]
impl Ferramenta for Perguntar {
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
