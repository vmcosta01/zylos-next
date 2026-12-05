//! F40.7: declaração obrigatória de risco nas chamadas sensíveis.
//!
//! Quem compõe a chamada declara se ela é arriscada (`arriscada`, sem padrão) e por quê
//! (`motivo_risco`). As declaradas arriscadas vão a um juiz limpo (uma instância nova, sem
//! o histórico de quem compôs) antes de chegar à pessoa; ver [`crate::juiz`].
//! Os dois campos nunca chegam à ferramenta: saem dos argumentos logo que o modelo responde.

use std::collections::BTreeMap;

use serde_json::{json, Value};
use zylos_ferramentas::{Efeito, Perfil};
use zylos_pensar::conversa::ChamadaFerramenta;

pub const CAMPO: &str = "arriscada";
pub const CAMPO_MOTIVO: &str = "motivo_risco";

/// O que o modelo declarou sobre uma chamada sensível.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaracao {
    pub arriscada: bool,
    pub motivo: String,
}

/// A ferramenta exige a declaração? Sim para o que sai da máquina ou não tem volta, e para
/// o que pede aprovação por padrão (ex.: `computador.*`).
pub fn exige(perfil: &Perfil) -> bool {
    matches!(perfil.efeito, Efeito::EscritaExterna | Efeito::Irreversivel)
        || perfil.aprovacao_por_padrao == Some(true)
}

/// Põe `arriscada` (obrigatório) e `motivo_risco` no esquema mostrado ao modelo.
pub fn marcar_esquema(esquema: &mut Value) {
    let Some(obj) = esquema.as_object_mut() else {
        return;
    };
    if !obj.get("properties").is_some_and(Value::is_object) {
        obj.insert("properties".into(), json!({}));
    }
    if let Some(p) = obj.get_mut("properties").and_then(Value::as_object_mut) {
        p.insert(
            CAMPO.into(),
            json!({
                "type": "boolean",
                "description": "true se esta chamada pode causar dano, sair da máquina ou não ter volta"
            }),
        );
        p.insert(
            CAMPO_MOTIVO.into(),
            json!({"type": "string", "description": "por que é ou não arriscada, em uma frase"}),
        );
    }
    if !obj.get("required").is_some_and(Value::is_array) {
        obj.insert("required".into(), json!([]));
    }
    if let Some(r) = obj.get_mut("required").and_then(Value::as_array_mut) {
        if !r.iter().any(|v| v.as_str() == Some(CAMPO)) {
            r.push(json!(CAMPO));
        }
    }
}

const FALTA: &str = "Declaração de risco: falta o campo `arriscada`. Repita a chamada com \
                     `arriscada` (true ou false) e `motivo_risco` em uma frase.";

/// Tira os dois campos dos argumentos (sempre, mesmo no erro) e lê a declaração.
/// Ferramenta que não exige: `Ok(None)`. Que exige: `Err` com o texto para o modelo quando
/// falta, não é booleano ou é `true` sem motivo.
pub fn separar(exige: bool, argumentos: &mut Value) -> Result<Option<Declaracao>, String> {
    let (valor, motivo) = match argumentos.as_object_mut() {
        Some(o) => (o.remove(CAMPO), o.remove(CAMPO_MOTIVO)),
        None => (None, None),
    };
    if !exige {
        return Ok(None);
    }
    let arriscada = match valor {
        None => return Err(FALTA.into()),
        Some(v) => v.as_bool().ok_or_else(|| {
            "Declaração de risco: `arriscada` precisa ser true ou false. Repita a chamada \
             corrigindo o tipo."
                .to_string()
        })?,
    };
    let motivo = motivo
        .and_then(|v| v.as_str().map(|s| s.trim().to_string()))
        .unwrap_or_default();
    if arriscada && motivo.is_empty() {
        return Err(
            "Declaração de risco: `arriscada` é true mas falta `motivo_risco`. Diga \
                    em uma frase o que pode dar errado."
                .into(),
        );
    }
    Ok(Some(Declaracao { arriscada, motivo }))
}

/// Cópia das chamadas com a declaração de volta nos argumentos, para a conversa guardada:
/// o modelo vê o que ele mesmo mandou e não aprende a omitir o campo.
pub fn com_declaracoes(
    chamadas: &[ChamadaFerramenta],
    declaracoes: &BTreeMap<String, Declaracao>,
) -> Vec<ChamadaFerramenta> {
    chamadas
        .iter()
        .map(|c| {
            let mut c = c.clone();
            if let (Some(d), Some(o)) = (declaracoes.get(&c.id), c.argumentos.as_object_mut()) {
                o.insert(CAMPO.into(), json!(d.arriscada));
                if !d.motivo.is_empty() {
                    o.insert(CAMPO_MOTIVO.into(), json!(d.motivo));
                }
            }
            c
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn perfil(efeito: &str, padrao: Option<bool>) -> Perfil {
        serde_json::from_value(json!({
            "nome": "t.x",
            "descricao": "teste",
            "esquema": {},
            "efeito": efeito,
            "tempo_limite": 30,
            "aprovacao_por_padrao": padrao,
        }))
        .unwrap()
    }

    #[test]
    fn exige_por_efeito_e_por_aprovacao_padrao() {
        assert!(exige(&perfil("escrita_externa", None)));
        assert!(exige(&perfil("irreversivel", None)));
        assert!(!exige(&perfil("leitura", None)));
        assert!(!exige(&perfil("escrita_local", Some(false))));
        assert!(exige(&perfil("escrita_local", Some(true))));
    }

    #[test]
    fn marca_esquema_sem_duplicar() {
        let mut e = json!({"type":"object","properties":{"a":{"type":"string"}},"required":["a"]});
        marcar_esquema(&mut e);
        marcar_esquema(&mut e);
        assert_eq!(e["properties"][CAMPO]["type"], "boolean");
        assert_eq!(e["properties"][CAMPO_MOTIVO]["type"], "string");
        assert_eq!(e["required"], json!(["a", CAMPO]));
        let mut vazio = json!({});
        marcar_esquema(&mut vazio);
        assert!(vazio["properties"][CAMPO].is_object());
        assert_eq!(vazio["required"], json!([CAMPO]));
    }

    #[test]
    fn separar_exige_declaracao_valida() {
        let mut a = json!({"x": 1, CAMPO_MOTIVO: "m"});
        assert!(separar(true, &mut a)
            .unwrap_err()
            .starts_with("Declaração de risco: "));
        assert_eq!(a, json!({"x": 1}));

        let mut a = json!({CAMPO: "sim", CAMPO_MOTIVO: "m"});
        assert!(separar(true, &mut a).is_err());
        assert_eq!(a, json!({}));

        let mut a = json!({CAMPO: true, CAMPO_MOTIVO: "  "});
        assert!(separar(true, &mut a).is_err());
        let mut a = json!({CAMPO: true, CAMPO_MOTIVO: null});
        assert!(separar(true, &mut a).is_err());

        let mut a = json!({CAMPO: true, CAMPO_MOTIVO: " envia para fora ", "p": "abc"});
        let d = separar(true, &mut a).unwrap().unwrap();
        assert_eq!(
            d,
            Declaracao {
                arriscada: true,
                motivo: "envia para fora".into()
            }
        );
        assert_eq!(a, json!({"p": "abc"}));

        let mut a = json!({CAMPO: false});
        assert!(!separar(true, &mut a).unwrap().unwrap().arriscada);

        let mut a = json!(null);
        assert!(separar(true, &mut a).is_err());
    }

    #[test]
    fn separar_sem_exigir_so_limpa() {
        let mut a = json!({CAMPO: true, CAMPO_MOTIVO: "x", "d": 42});
        assert_eq!(separar(false, &mut a), Ok(None));
        assert_eq!(a, json!({"d": 42}));
    }
}
