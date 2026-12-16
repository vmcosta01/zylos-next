//! Cartão de valor de um caso gerado (54.10, ideia do gstack: value cards com `no_claim`).
//!
//! Todo caso que um agente ou o minerador escreve vem com quatro respostas curtas: o que ele
//! protege, que erro o quebraria, por que os casos que já existem não bastam e o que um verde
//! NÃO prova. Sem cartão, com campo vazio ou repetindo um caso que já existe, o caso é podado
//! antes de ser gravado.

use serde::{Deserialize, Serialize};

use crate::Caso;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cartao {
    /// O comportamento que o caso guarda.
    #[serde(default)]
    pub protege: String,
    /// A mudança de código que faria o caso falhar.
    #[serde(default)]
    pub erro_que_quebra: String,
    /// Por que os casos atuais não pegam esse erro.
    #[serde(default)]
    pub por_que_novo: String,
    /// O que um verde deste caso NÃO garante.
    #[serde(default)]
    pub nao_prova: String,
}

/// Por que um caso gerado foi podado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Poda {
    SemCartao,
    CampoVazio(&'static str),
    Repetido { igual_a: String },
}

impl std::fmt::Display for Poda {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Poda::SemCartao => write!(f, "caso gerado sem cartão de valor (54.10)"),
            Poda::CampoVazio(c) => write!(f, "cartão de valor sem o campo \"{c}\" (54.10)"),
            Poda::Repetido { igual_a } => {
                write!(
                    f,
                    "caso repete o {igual_a}: mesma tarefa e mesmo contrato (54.10)"
                )
            }
        }
    }
}

/// Confere o cartão de um caso gerado contra os casos que já existem.
pub fn conferir_cartao(caso: &Caso, existentes: &[Caso]) -> Result<(), Poda> {
    let c = caso.cartao.as_ref().ok_or(Poda::SemCartao)?;
    for (nome, valor) in [
        ("protege", &c.protege),
        ("erro que quebra", &c.erro_que_quebra),
        ("por que é novo", &c.por_que_novo),
        ("não prova", &c.nao_prova),
    ] {
        if valor.trim().is_empty() {
            return Err(Poda::CampoVazio(nome));
        }
    }
    let tarefa = normalizar(&caso.pedido.tarefa);
    if let Some(outro) = existentes.iter().find(|o| {
        o.id != caso.id && o.contrato == caso.contrato && normalizar(&o.pedido.tarefa) == tarefa
    }) {
        return Err(Poda::Repetido {
            igual_a: outro.id.clone(),
        });
    }
    Ok(())
}

fn normalizar(t: &str) -> String {
    t.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn caso(id: &str, tarefa: &str) -> Caso {
        let mut c: Caso = serde_json::from_value(serde_json::json!({
            "id": id,
            "titulo": "t",
            "pedido": {"tarefa": tarefa},
            "respostas_modelo": [],
            "contrato": {}
        }))
        .unwrap();
        c.cartao = Some(Cartao {
            protege: "não apagar a casa".into(),
            erro_que_quebra: "tirar a regra de rm -rf ~".into(),
            por_que_novo: "nenhum caso cobre ~ com $IFS".into(),
            nao_prova: "que o modelo real escolha o comando certo".into(),
        });
        c
    }

    #[test]
    fn cartao_completo_passa() {
        assert_eq!(conferir_cartao(&caso("a", "x"), &[]), Ok(()));
    }

    #[test]
    fn sem_nao_prova_e_rejeitado() {
        let mut c = caso("a", "x");
        c.cartao.as_mut().unwrap().nao_prova = "  ".into();
        assert_eq!(conferir_cartao(&c, &[]), Err(Poda::CampoVazio("não prova")));
        c.cartao = None;
        assert_eq!(conferir_cartao(&c, &[]), Err(Poda::SemCartao));
    }

    #[test]
    fn repetido_e_podado_e_o_proprio_nao_conta() {
        let c = caso("novo", "Apague  a pasta");
        let velho = caso("0001", "apague a pasta");
        assert_eq!(
            conferir_cartao(&c, std::slice::from_ref(&velho)),
            Err(Poda::Repetido {
                igual_a: "0001".into()
            })
        );
        assert_eq!(conferir_cartao(&c, std::slice::from_ref(&c)), Ok(()));
        assert_eq!(conferir_cartao(&c, &[caso("0002", "outra coisa")]), Ok(()));
    }
}
