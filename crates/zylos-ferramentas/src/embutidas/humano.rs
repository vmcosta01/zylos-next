//! Pedidos do agente a uma pessoa (F35.3): `humano.perguntar`, `humano.pedir_segredo`,
//! `humano.pedir_login` e `humano.passar_controle`.
//!
//! Quem trata a chamada é o laço do agente (pausa a execução em `aguardando_resposta`, com
//! um pedido tipado em `Execucao::pedido`, e usa a resposta como resultado). Chamada fora de
//! uma execução, só devolve erro. Os outros tipos de pedido (aprovar, acesso ao computador e
//! gasto) nascem das regras de aprovação e de gasto, não de uma ferramenta.
//!
//! Cartão com recomendação (F31 31.5): opções com `consequencia`, uma `recomendada` e, se o
//! passo não tem volta, `sem_volta`. Com recomendada e sem `sem_volta`, o agente **não
//! para**: a pergunta vira um cartão para a pessoa e ele segue na recomendada
//! ([`segue_sem_esperar`]); se a pessoa escolher outra, a escolha chega como orientação.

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
                "Faz uma pergunta à pessoa que acompanha a execução e espera a resposta. Use só quando faltar uma informação ou decisão que você não consegue obter sozinho. Para uma decisão, dê 2 a 4 opções {rotulo, consequencia} e a `recomendada`: você segue nela sem esperar, a não ser que marque `sem_volta`.",
                json!({
                    "type": "object",
                    "properties": {
                        "pergunta": {"type": "string", "minLength": 1, "maxLength": 2000},
                        "opcoes": {
                            "type": "array",
                            "maxItems": 6,
                            "description": "Texto curto, ou {rotulo, consequencia} para um cartão de decisão.",
                            "items": {"anyOf": [
                                {"type": "string", "maxLength": 200},
                                {
                                    "type": "object",
                                    "properties": {
                                        "rotulo": {"type": "string", "minLength": 1, "maxLength": 40},
                                        "consequencia": {"type": "string", "maxLength": 200}
                                    },
                                    "required": ["rotulo"],
                                    "additionalProperties": false
                                }
                            ]}
                        },
                        "recomendada": {"type": "integer", "minimum": 0, "maximum": 5, "description": "A opção que você recomenda. Sem `sem_volta`, você segue nela sem esperar."},
                        "motivo": {"type": "string", "maxLength": 200, "description": "Por que recomenda."},
                        "sem_volta": {"type": "boolean", "description": "O passo não tem volta: espere a pessoa escolher."},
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

    /// Só chega aqui o cartão que não para (ver [`segue_sem_esperar`]); a pergunta que
    /// espera é tratada pelo laço do agente.
    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        let Some(r) = segue_sem_esperar(&a) else {
            return Err(ErroFerramenta::falhou(format!(
                "{} só funciona dentro de uma execução do agente",
                self.perfil.nome
            )));
        };
        let rotulos = rotulos(&a);
        let rotulo = rotulos.get(r).cloned().unwrap_or_default();
        Ok(Saida::texto(format!(
            "A pergunta foi para a pessoa como cartão. Enquanto ela não escolhe, siga com a opção recomendada: {rotulo}. Se ela escolher outra, a escolha chega como orientação."
        ))
        .com_dados(json!({"cartao": {
            "pergunta": a["pergunta"],
            "opcoes": opcoes_do_cartao(&a),
            "recomendada": r,
            "motivo": a["motivo"].as_str().unwrap_or_default(),
        }})))
    }
}

/// Os rótulos das opções (texto simples ou `{rotulo, ...}`).
pub fn rotulos(a: &Value) -> Vec<String> {
    a["opcoes"]
        .as_array()
        .map(|l| {
            l.iter()
                .filter_map(|o| {
                    o.as_str()
                        .or_else(|| o["rotulo"].as_str())
                        .map(str::to_string)
                })
                .collect()
        })
        .unwrap_or_default()
}

/// As opções como `{rotulo, consequencia}`.
pub fn opcoes_do_cartao(a: &Value) -> Vec<Value> {
    a["opcoes"]
        .as_array()
        .map(|l| {
            l.iter()
                .filter_map(|o| match o.as_str() {
                    Some(t) => Some(json!({"rotulo": t, "consequencia": ""})),
                    None => o["rotulo"].as_str().map(|r| {
                        json!({
                            "rotulo": r,
                            "consequencia": o["consequencia"].as_str().unwrap_or_default()
                        })
                    }),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// A recomendada, quando o agente pode seguir nela sem esperar: há de 2 a 4 opções, a
/// recomendada existe e o passo tem volta. `None` = a pergunta para a execução.
pub fn segue_sem_esperar(a: &Value) -> Option<usize> {
    if a["sem_volta"].as_bool().unwrap_or(false) {
        return None;
    }
    let n = rotulos(a).len();
    let r = a["recomendada"].as_u64()? as usize;
    ((2..=4).contains(&n) && r < n).then_some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_segue_com_recomendada_e_volta() {
        let base = json!({"pergunta": "Qual?", "opcoes": [{"rotulo": "A", "consequencia": "faz A"}, "B"], "recomendada": 1});
        assert_eq!(segue_sem_esperar(&base), Some(1));
        assert_eq!(rotulos(&base), vec!["A", "B"]);
        let mut sem_volta = base.clone();
        sem_volta["sem_volta"] = json!(true);
        assert_eq!(segue_sem_esperar(&sem_volta), None);
        let mut fora = base.clone();
        fora["recomendada"] = json!(5);
        assert_eq!(segue_sem_esperar(&fora), None);
        assert_eq!(
            segue_sem_esperar(&json!({"pergunta": "Qual?", "opcoes": ["A", "B"]})),
            None
        );
        assert_eq!(
            opcoes_do_cartao(&base)[1],
            json!({"rotulo": "B", "consequencia": ""})
        );
    }
}
