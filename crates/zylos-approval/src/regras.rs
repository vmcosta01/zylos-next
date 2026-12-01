//! Regras lembradas (F15.5): "sempre permitir `github.abrir_pr` para o bot X neste
//! repositório" vira uma regra com escopo, criador e validade, que pode ser revogada.
//!
//! - **Escopo**: um bot ou todos os bots (`bot_id = "*"`).
//! - **Alvo**: um objeto JSON opcional. A regra só cobre pedidos cujos argumentos
//!   contêm todos esses pares (por exemplo `{"repo": "zylos-next"}`).
//! - **Validade**: `expira_em` opcional. Regra vencida não aprova nada.
//! - **Revogação**: marca `revogada_em` e `revogada_por`; a regra fica no histórico.

use serde_json::Value;

/// `bot_id` de uma regra que vale para todos os bots.
pub const TODOS_OS_BOTS: &str = "*";

/// Uma regra a criar.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NovaRegra {
    /// `None` = todos os bots.
    pub bot_id: Option<String>,
    pub tool_name: String,
    pub action_category: String,
    /// Pares que os argumentos precisam ter para a regra valer.
    pub alvo: Option<Value>,
    /// Por quantos dias a regra vale. `None` = até ser revogada.
    pub validade_dias: Option<u32>,
    /// Quem criou (o `sub` do token, ou `user` quando não há login).
    pub criado_por: Option<String>,
}

/// `true` quando todos os pares de `alvo` aparecem em `argumentos` (em qualquer
/// profundidade de objeto, com valores iguais). Alvo vazio ou nulo cobre tudo.
pub fn alvo_cobre(alvo: &Value, argumentos: &Value) -> bool {
    match (alvo, argumentos) {
        (Value::Null, _) => true,
        (Value::Object(a), Value::Object(b)) => a
            .iter()
            .all(|(k, v)| b.get(k).is_some_and(|w| alvo_cobre(v, w))),
        (a, b) => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn alvo_exige_cada_par_e_aceita_campos_a_mais() {
        let alvo = json!({"repo": "zylos-next"});
        assert!(alvo_cobre(
            &alvo,
            &json!({"repo": "zylos-next", "titulo": "x"})
        ));
        assert!(!alvo_cobre(&alvo, &json!({"repo": "outro"})));
        assert!(!alvo_cobre(&alvo, &json!({"titulo": "x"})));
        assert!(alvo_cobre(&Value::Null, &json!({"qualquer": 1})));
        assert!(alvo_cobre(&json!({}), &json!({"qualquer": 1})));
        assert!(alvo_cobre(
            &json!({"destino": {"host": "github.com"}}),
            &json!({"destino": {"host": "github.com", "porta": 443}})
        ));
        assert!(!alvo_cobre(&json!({"repo": "z"}), &json!("texto")));
    }
}
