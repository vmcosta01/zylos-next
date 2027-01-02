//! Régua das medições (63.14) e conjunto de teste escondido (63.21).
//!
//! **63.14.** Uma nota só se compara com outra medida com a mesma régua: o mesmo código que
//! avalia (hash), o mesmo motor (juiz) e o mesmo tamanho de amostra. Se qualquer um mudou, a
//! comparação é "incomparável", nunca "piorou" nem "melhorou".
//!
//! **63.21.** Os casos de avaliação se dividem em públicos e privados (tag [`TAG_PRIVADO`]).
//! O [`Selo`] guarda o hash dos dois grupos e do formato; se algum mudou, [`Selo::conferir`]
//! acusa, porque mexer no conjunto que mede é o jeito mais barato de "melhorar". Os casos
//! privados nunca aparecem em relatório: só a contagem e a média.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::eval::EvalTestCase;

/// Tag que marca um caso como privado.
pub const TAG_PRIVADO: &str = "privado";

/// Versão do formato do caso de teste. Muda quando `EvalTestCase` muda de forma.
pub const FORMATO_CASO: &str =
    "eval-test-case/1:id,skill_name,input,expected_output,context,criteria_override,tags";

/// Com que régua uma nota foi medida.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Regua {
    /// Hash do que avalia (critérios, pesos, instruções do juiz).
    pub hash_avaliador: String,
    /// Quem deu a nota (provedor/modelo do juiz).
    pub motor: String,
    /// Quantos casos entraram na nota.
    pub amostra: usize,
}

/// Resultado de pôr duas réguas lado a lado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Comparacao {
    Comparavel,
    Incomparavel(String),
}

impl Regua {
    /// Régua a partir do conteúdo que avalia (qualquer coisa serializável).
    pub fn de<T: Serialize>(avaliador: &T, motor: &str, amostra: usize) -> Regua {
        let bruto = serde_json::to_vec(avaliador).unwrap_or_default();
        Regua {
            hash_avaliador: hex::encode(Sha256::digest(&bruto)),
            motor: motor.to_string(),
            amostra,
        }
    }

    /// As duas notas podem ser comparadas? Sem régua dos dois lados (relatórios antigos)
    /// fica como antes; régua de um lado só já é incomparável.
    pub fn comparar(atual: Option<&Regua>, base: Option<&Regua>) -> Comparacao {
        let (a, b) = match (atual, base) {
            (None, None) => return Comparacao::Comparavel,
            (Some(_), None) | (None, Some(_)) => {
                return Comparacao::Incomparavel("só uma das medições tem régua".into())
            }
            (Some(a), Some(b)) => (a, b),
        };
        let mut motivos = Vec::new();
        if a.hash_avaliador != b.hash_avaliador {
            motivos.push("mudou o que avalia (casos, instruções do juiz ou amostras)");
        }
        if a.motor != b.motor {
            motivos.push("o motor (juiz) mudou");
        }
        if a.amostra != b.amostra {
            motivos.push("o tamanho da amostra mudou");
        }
        if motivos.is_empty() {
            Comparacao::Comparavel
        } else {
            Comparacao::Incomparavel(motivos.join("; "))
        }
    }
}

/// O caso é privado?
pub fn privado(tags: &[String]) -> bool {
    tags.iter().any(|t| t == TAG_PRIVADO)
}

/// Hash de uma lista de casos, independente da ordem.
fn hash_casos(casos: &[&EvalTestCase]) -> String {
    let mut linhas: Vec<String> = casos
        .iter()
        .map(|c| serde_json::to_string(c).unwrap_or_default())
        .collect();
    linhas.sort();
    hex::encode(Sha256::digest(linhas.join("\n").as_bytes()))
}

/// Hash dos casos públicos, dos privados e do formato, guardado junto com as notas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Selo {
    pub hash_publicos: String,
    pub hash_privados: String,
    pub hash_formato: String,
    pub publicos: usize,
    pub privados: usize,
}

impl Selo {
    /// Sela o conjunto como está agora.
    pub fn selar(casos: &[EvalTestCase]) -> Selo {
        let (prv, pubs): (Vec<&EvalTestCase>, Vec<&EvalTestCase>) =
            casos.iter().partition(|c| privado(&c.tags));
        Selo {
            hash_publicos: hash_casos(&pubs),
            hash_privados: hash_casos(&prv),
            hash_formato: hex::encode(Sha256::digest(FORMATO_CASO.as_bytes())),
            publicos: pubs.len(),
            privados: prv.len(),
        }
    }

    /// O conjunto de agora é o mesmo que foi selado? A lista diz o que mudou (sem mostrar
    /// nenhum caso privado).
    pub fn conferir(&self, casos: &[EvalTestCase]) -> Result<(), Vec<String>> {
        let agora = Selo::selar(casos);
        let mut mudou = Vec::new();
        if agora.hash_formato != self.hash_formato {
            mudou.push("o formato dos casos mudou".to_string());
        }
        if agora.hash_publicos != self.hash_publicos {
            mudou.push(format!(
                "os casos públicos mudaram ({} → {})",
                self.publicos, agora.publicos
            ));
        }
        if agora.hash_privados != self.hash_privados {
            mudou.push(format!(
                "os casos privados mudaram ({} → {})",
                self.privados, agora.privados
            ));
        }
        if mudou.is_empty() {
            Ok(())
        } else {
            Err(mudou)
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn caso(id: &str, privado: bool) -> EvalTestCase {
        EvalTestCase {
            id: id.into(),
            skill_name: "s".into(),
            input: format!("entrada {id}"),
            expected_output: None,
            context: Default::default(),
            criteria_override: vec![],
            tags: if privado {
                vec![TAG_PRIVADO.into()]
            } else {
                vec![]
            },
        }
    }

    #[test]
    fn regua_diferente_e_incomparavel() {
        let a = Regua::de(&"criterios v1", "juiz-a", 20);
        assert_eq!(
            Regua::comparar(Some(&a), Some(&a.clone())),
            Comparacao::Comparavel
        );
        for b in [
            Regua::de(&"criterios v2", "juiz-a", 20),
            Regua::de(&"criterios v1", "juiz-b", 20),
            Regua::de(&"criterios v1", "juiz-a", 19),
        ] {
            assert!(matches!(
                Regua::comparar(Some(&a), Some(&b)),
                Comparacao::Incomparavel(_)
            ));
        }
        assert!(matches!(
            Regua::comparar(Some(&a), None),
            Comparacao::Incomparavel(_)
        ));
        assert_eq!(Regua::comparar(None, None), Comparacao::Comparavel);
    }

    #[test]
    fn selo_acusa_mudanca_em_publico_ou_privado_e_nao_mostra_o_privado() {
        let casos = vec![caso("p1", false), caso("p2", false), caso("x1", true)];
        let selo = Selo::selar(&casos);
        assert_eq!((selo.publicos, selo.privados), (2, 1));
        let mut ordem = casos.clone();
        ordem.reverse();
        assert_eq!(selo.conferir(&ordem), Ok(()), "a ordem não importa");

        let mut mexido = casos.clone();
        mexido[2].input = "entrada mais fácil".into();
        let e = selo.conferir(&mexido).unwrap_err();
        assert_eq!(e.len(), 1);
        assert!(e[0].contains("privados"), "{e:?}");
        assert!(
            !e[0].contains("fácil") && !e[0].contains("x1"),
            "não mostra o caso"
        );

        let menos = casos[..2].to_vec();
        assert!(selo.conferir(&menos).unwrap_err()[0].contains("1 → 0"));
    }
}
