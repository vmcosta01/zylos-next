//! Política de aprovação: hash de equivalência, níveis de decisão e o resultado
//! tri-estado de uma ação já executada.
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

/// O que um nível de política diz sobre um pedido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Veredito {
    Aprovar,
    Negar(String),
    /// Leva para uma pessoa decidir.
    Perguntar,
}

/// Um nível de política: devolve `None` para deixar o próximo nível decidir.
pub trait RegraDeNivel: Send + Sync {
    fn nivel(&self) -> Nivel;
    fn avaliar(&self, pedido: &crate::ApprovalRequest) -> Option<Veredito>;
}

/// Passa o pedido pelos níveis em ordem de prioridade; o primeiro que decidir vence.
/// Sem decisão, o pedido vai para uma pessoa no nível [`Nivel::Padrao`].
pub fn decidir(
    pedido: &crate::ApprovalRequest,
    regras: &[Box<dyn RegraDeNivel>],
) -> (Veredito, Nivel) {
    let mut ordenadas: Vec<&Box<dyn RegraDeNivel>> = regras.iter().collect();
    ordenadas.sort_by_key(|r| r.nivel());
    for r in ordenadas {
        if let Some(v) = r.avaliar(pedido) {
            return (v, r.nivel());
        }
    }
    (Veredito::Perguntar, Nivel::Padrao)
}

/// Resultado de uma ação depois de executada. "Desconhecido" existe porque um
/// timeout ou um 5xx não diz se o efeito aconteceu: não dá para repetir às cegas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Resultado {
    Sucesso,
    Falha,
    Desconhecido,
}

/// Resultado de uma resposta HTTP: 2xx sucesso, 4xx falha, o resto desconhecido.
pub fn resultado_http(status: u16) -> Resultado {
    match status {
        200..=299 => Resultado::Sucesso,
        400..=499 => Resultado::Falha,
        _ => Resultado::Desconhecido,
    }
}

/// Erros estruturais (esquema inválido, ferramenta inexistente) não adianta repetir.
pub fn erro_permanente(erro: &str) -> bool {
    let e = erro.to_lowercase();
    [
        "schema_validation",
        "catalogue_entry_unknown",
        "tool_not_found",
        "headless_tool_suspension",
        "invalid_schema",
    ]
    .iter()
    .any(|p| e.contains(p))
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

    struct Fixa(Nivel, Option<Veredito>);
    impl RegraDeNivel for Fixa {
        fn nivel(&self) -> Nivel {
            self.0
        }
        fn avaliar(&self, _: &crate::ApprovalRequest) -> Option<Veredito> {
            self.1.clone()
        }
    }

    fn pedido() -> crate::ApprovalRequest {
        serde_json::from_value(json!({
            "id": "1", "bot_id": "b", "tool_name": "t", "action_category": "low_risk",
            "summary": "s", "arguments_json": "{}", "status": "pending", "decision": null,
            "refuse_reason": null, "created_at": "x", "decided_at": null, "expires_at": null,
            "receipt_json": null, "tenant": null, "dono": null, "execucao_id": null,
            "passo": null, "hash_equivalencia": null, "motivos_json": null, "nivel": null,
            "canal_origem": null
        }))
        .unwrap()
    }

    #[test]
    fn seguranca_vence_regra_pessoal_mesmo_fora_de_ordem() {
        let regras: Vec<Box<dyn RegraDeNivel>> = vec![
            Box::new(Fixa(Nivel::RegraPessoal, Some(Veredito::Aprovar))),
            Box::new(Fixa(
                Nivel::Seguranca,
                Some(Veredito::Negar("limite".into())),
            )),
        ];
        assert_eq!(
            decidir(&pedido(), &regras),
            (Veredito::Negar("limite".into()), Nivel::Seguranca)
        );
    }

    #[test]
    fn sem_regra_vai_para_uma_pessoa() {
        let regras: Vec<Box<dyn RegraDeNivel>> = vec![Box::new(Fixa(Nivel::RegraEquipe, None))];
        assert_eq!(
            decidir(&pedido(), &regras),
            (Veredito::Perguntar, Nivel::Padrao)
        );
    }

    #[test]
    fn resultado_tri_estado() {
        assert_eq!(resultado_http(201), Resultado::Sucesso);
        assert_eq!(resultado_http(404), Resultado::Falha);
        assert_eq!(resultado_http(503), Resultado::Desconhecido);
        assert!(erro_permanente("Schema_Validation failed"));
        assert!(!erro_permanente("timeout"));
    }
}
