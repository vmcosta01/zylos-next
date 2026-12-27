//! Política de aprovação: hash de equivalência e níveis de decisão.
//!
//! Veio do antigo `zylos-hitl` (F15.2) e substitui também o `approval_hash` do
//! `zylos-task-durability` (F15.9): só existe um hash de equivalência no zylos.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;

/// Profundidade máxima da normalização (evita JSON patológico).
const PROFUNDIDADE_MAX: usize = 6;

/// Campos que mudam a cada chamada e não fazem dois pedidos serem diferentes.
const CAMPOS_VOLATEIS: &[&str] = &["snapshot_id", "ref", "tool_call_id", "signal"];

/// Hash de equivalência de uma ação: pedidos com o mesmo hash são "a mesma coisa"
/// e podem ser decididos juntos ou cobertos pela mesma regra.
///
/// Cobre `[quem, bot, ferramenta, efeito, escopo, alvo, argumentos]`. Antes de
/// calcular, tira os campos voláteis e ordena as chaves dos objetos, então a
/// ordem dos campos não muda o resultado. SHA-256 em hexadecimal (64 caracteres).
pub fn hash_equivalencia(
    quem: &str,
    bot_id: &str,
    ferramenta: &str,
    efeito: &str,
    escopo: &str,
    alvo: &serde_json::Value,
    argumentos: &serde_json::Value,
) -> String {
    let mut h = Sha256::new();
    for parte in [quem, bot_id, ferramenta, efeito, escopo] {
        h.update(parte.as_bytes());
        h.update(b"|");
    }
    h.update(estavel(alvo, 0).as_bytes());
    h.update(b"|");
    h.update(estavel(argumentos, 0).as_bytes());
    hex::encode(h.finalize())
}

/// Hash de um pedido a partir do que o store já tem (bot, ferramenta, categoria e
/// argumentos em JSON). Argumentos que não são JSON válido entram como texto.
pub fn hash_do_pedido(
    bot_id: &str,
    ferramenta: &str,
    categoria: &str,
    argumentos_json: &str,
) -> String {
    let args = serde_json::from_str(argumentos_json)
        .unwrap_or_else(|_| serde_json::Value::String(argumentos_json.to_string()));
    hash_equivalencia(
        "",
        bot_id,
        ferramenta,
        categoria,
        "",
        &serde_json::Value::Null,
        &args,
    )
}

fn estavel(v: &serde_json::Value, profundidade: usize) -> String {
    if profundidade >= PROFUNDIDADE_MAX {
        return serde_json::to_string(v).unwrap_or_default();
    }
    match v {
        serde_json::Value::Object(m) => {
            let mut itens: Vec<(String, String)> = m
                .iter()
                .filter(|(k, _)| !CAMPOS_VOLATEIS.contains(&k.as_str()))
                .map(|(k, v)| (k.clone(), estavel(v, profundidade + 1)))
                .collect();
            itens.sort_by(|a, b| a.0.cmp(&b.0));
            let dentro: Vec<String> = itens.into_iter().map(|(k, v)| format!("{k}:{v}")).collect();
            format!("{{{}}}", dentro.join(","))
        }
        serde_json::Value::Array(a) => {
            let itens: Vec<String> = a.iter().map(|v| estavel(v, profundidade + 1)).collect();
            format!("[{}]", itens.join(","))
        }
        outro => serde_json::to_string(outro).unwrap_or_default(),
    }
}

/// Nível da política que decidiu (ou abriu) o pedido. A ordem é a de prioridade:
/// segurança vence regra de equipe, que vence regra pessoal, e assim por diante.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Nivel {
    /// Limites de segurança que nada passa por cima.
    Seguranca,
    /// Regras da equipe ou do tenant.
    RegraEquipe,
    /// Regras da própria pessoa ("sempre permitir").
    RegraPessoal,
    /// Revisão automática (heurística ou modelo).
    RevisaoAutomatica,
    /// Nenhuma regra decidiu: vai para uma pessoa.
    Padrao,
}

impl Nivel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Seguranca => "seguranca",
            Self::RegraEquipe => "regra_equipe",
            Self::RegraPessoal => "regra_pessoal",
            Self::RevisaoAutomatica => "revisao_automatica",
            Self::Padrao => "padrao",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "seguranca" => Some(Self::Seguranca),
            "regra_equipe" => Some(Self::RegraEquipe),
            "regra_pessoal" => Some(Self::RegraPessoal),
            "revisao_automatica" => Some(Self::RevisaoAutomatica),
            "padrao" => Some(Self::Padrao),
            _ => None,
        }
    }
}

impl fmt::Display for Nivel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn hash_ignora_ordem_e_campos_volateis() {
        let a = hash_equivalencia(
            "u",
            "b",
            "t",
            "e",
            "s",
            &json!(null),
            &json!({"x": 1, "y": {"b": 2, "a": 1}, "tool_call_id": "1"}),
        );
        let b = hash_equivalencia(
            "u",
            "b",
            "t",
            "e",
            "s",
            &json!(null),
            &json!({"y": {"a": 1, "b": 2}, "x": 1, "tool_call_id": "2"}),
        );
        assert_eq!(a, b);
        assert_eq!(a.len(), 64);
        let c = hash_equivalencia("u", "b", "t", "e", "s", &json!(null), &json!({"x": 2}));
        assert_ne!(a, c);
    }

    #[test]
    fn hash_do_pedido_aceita_argumento_que_nao_e_json() {
        assert_eq!(
            hash_do_pedido("b", "t", "c", "{\"a\":1}"),
            hash_do_pedido("b", "t", "c", "{ \"a\": 1 }")
        );
        assert_eq!(hash_do_pedido("b", "t", "c", "texto").len(), 64);
    }
}
