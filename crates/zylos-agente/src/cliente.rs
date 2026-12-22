//! O cliente AG-UI como parte da execução (F25.1j, CopilotKit): ferramentas que o cliente
//! executa e o estado compartilhado nos dois sentidos.
//!
//! - **Ferramentas do cliente** (`tools` do `RunAgentInput`, as `useCopilotAction` do
//!   CopilotKit): o modelo as vê junto com as do bot. Quando chama uma, a execução termina
//!   com `TOOL_CALL_START/ARGS/END` e `RUN_FINISHED`; o cliente roda a ferramenta e manda o
//!   resultado no próximo pedido, como mensagem `tool`.
//! - **Estado compartilhado** (`state`, o `useCoAgent`): vai no `STATE_SNAPSHOT` do começo, o
//!   modelo o lê no prompt de sistema e o muda com [`ESTADO_ATUALIZAR`]; cada mudança sai num
//!   `STATE_DELTA`.

use serde_json::{json, Map, Value};
use zylos_pensar::conversa::DefinicaoFerramenta;

use crate::Execucao;

/// A ferramenta com que o modelo muda o estado compartilhado.
pub const ESTADO_ATUALIZAR: &str = "estado.atualizar";

/// Máximo de chaves numa atualização do estado compartilhado.
const MAX_CHAVES: usize = 50;

/// Tamanho máximo, em bytes, das mudanças serializadas.
const MAX_BYTES: usize = 64 * 1024;

/// Chaves do estado que são do zylos (o `STATE_SNAPSHOT` as preenche): o cliente não as
/// escreve e o modelo também não.
pub const CHAVES_DO_ZYLOS: &[&str] = &[
    "bot",
    "estado",
    "passo",
    "gasto",
    "pendentes",
    "plano",
    "pai_id",
];

/// A chamada é de uma ferramenta do cliente?
pub fn e_do_cliente(e: &Execucao, nome: &str) -> bool {
    e.ferramentas_cliente.iter().any(|d| d.nome == nome)
}

/// O que o modelo vê além das ferramentas do bot nesta execução.
pub fn definicoes(e: &Execucao) -> Vec<DefinicaoFerramenta> {
    let mut v: Vec<DefinicaoFerramenta> = e
        .ferramentas_cliente
        .iter()
        .map(|d| {
            if crate::economia::ligada() {
                crate::economia::compactar(d)
            } else {
                d.clone()
            }
        })
        .collect();
    if e.estado_cliente.is_some() {
        v.push(DefinicaoFerramenta {
            nome: ESTADO_ATUALIZAR.into(),
            descricao: "Muda chaves do estado compartilhado com a tela do usuário.".into(),
            esquema: json!({
                "type": "object",
                "properties": {"mudancas": {"type": "object"}},
                "required": ["mudancas"],
            }),
        });
    }
    v
}

/// Aplica `{"mudancas": {...}}` ao estado compartilhado e devolve o que mudou.
pub fn atualizar(e: &mut Execucao, args: &Value) -> Result<Map<String, Value>, String> {
    let Some(m) = args["mudancas"].as_object() else {
        return Err("mudancas precisa ser um objeto".into());
    };
    if m.len() > MAX_CHAVES {
        return Err(format!(
            "a atualização tem {} chaves; o limite é {MAX_CHAVES}",
            m.len()
        ));
    }
    let tamanho = serde_json::to_vec(m).map(|v| v.len()).unwrap_or(usize::MAX);
    if tamanho > MAX_BYTES {
        return Err(format!(
            "as mudanças têm {tamanho} bytes; o limite é {MAX_BYTES}"
        ));
    }
    for k in m.keys() {
        if k.is_empty()
            || k.starts_with("__")
            || !k
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            return Err(format!(
                "chave inválida: {k:?} (use só letras, números, _ e -, sem começar por __)"
            ));
        }
    }
    if let Some(k) = m.keys().find(|k| CHAVES_DO_ZYLOS.contains(&k.as_str())) {
        return Err(format!("a chave {k} é do zylos e não pode ser mudada"));
    }
    let estado = e.estado_cliente.get_or_insert_with(|| json!({}));
    if !estado.is_object() {
        *estado = json!({});
    }
    let alvo = estado.as_object_mut().expect("objeto");
    for (k, v) in m {
        alvo.insert(k.clone(), v.clone());
    }
    Ok(m.clone())
}

/// O estado do cliente sem as chaves do zylos (que o cliente pode ter devolvido do snapshot).
pub fn limpar(estado: Value) -> Option<Value> {
    match estado {
        Value::Object(mut m) => {
            for k in CHAVES_DO_ZYLOS {
                m.remove(*k);
            }
            Some(Value::Object(m))
        }
        _ => None,
    }
}

/// Nota para o prompt de sistema com o estado compartilhado e o contexto do cliente.
pub fn nota_de_sistema(estado: Option<&Value>, contexto: &[(String, String)]) -> Option<String> {
    let mut t = String::new();
    for (descricao, valor) in contexto {
        t.push_str(&format!("\n\nContexto da tela ({descricao}): {valor}"));
    }
    if let Some(s) = estado {
        t.push_str(&format!(
            "\n\nEstado compartilhado com a tela: {s}\nPara mudar, use {ESTADO_ATUALIZAR}."
        ));
    }
    (!t.is_empty()).then_some(t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PedidoExecucao;

    fn execucao() -> Execucao {
        Execucao::nova(PedidoExecucao {
            bot: "b".into(),
            sistema: String::new(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        })
    }

    #[test]
    fn atualizar_muda_so_as_chaves_do_cliente() {
        let mut e = execucao();
        e.estado_cliente = Some(json!({"tema": "claro", "itens": [1]}));
        let m = atualizar(&mut e, &json!({"mudancas": {"tema": "escuro"}})).unwrap();
        assert_eq!(m["tema"], "escuro");
        assert_eq!(e.estado_cliente.as_ref().unwrap()["itens"], json!([1]));
        assert!(atualizar(&mut e, &json!({"mudancas": {"gasto": 0}})).is_err());
        assert!(atualizar(&mut e, &json!({"mudancas": 3})).is_err());
    }

    #[test]
    fn definicoes_trazem_as_do_cliente_e_a_do_estado() {
        let mut e = execucao();
        assert!(definicoes(&e).is_empty());
        e.ferramentas_cliente = vec![DefinicaoFerramenta {
            nome: "mudarCor".into(),
            descricao: "Muda a cor do fundo. Use quando pedirem.".into(),
            esquema: json!({"type": "object", "properties": {"cor": {"type": "string"}}}),
        }];
        e.estado_cliente = Some(json!({}));
        let d = definicoes(&e);
        assert_eq!(d.len(), 2);
        assert!(e_do_cliente(&e, "mudarCor"));
        assert!(!e_do_cliente(&e, ESTADO_ATUALIZAR));
    }

    #[test]
    fn limpar_tira_as_chaves_do_zylos() {
        let s = limpar(json!({"tema": 1, "gasto": {}, "plano": []})).unwrap();
        assert_eq!(s, json!({"tema": 1}));
        assert!(limpar(json!(3)).is_none());
    }

    #[test]
    fn atualizar_valida_limites_e_nao_aplica_quando_recusa() {
        let mut e = execucao();
        let original = Some(json!({"original": true}));
        let cheio = |n: usize| {
            let mut m = Map::new();
            for i in 0..n {
                m.insert(format!("k{i}"), json!(i));
            }
            json!({"mudancas": m})
        };
        e.estado_cliente = original.clone();
        assert!(atualizar(&mut e, &cheio(50)).is_ok());
        e.estado_cliente = original.clone();
        for ruim in [
            cheio(51),
            json!({"mudancas": {"a.b": 1}}),
            json!({"mudancas": {"__proto__": 1}}),
            json!({"mudancas": {"": 1}}),
            json!({"mudancas": {"grande": "x".repeat(70_000)}}),
        ] {
            assert!(atualizar(&mut e, &ruim).is_err(), "{ruim}");
            assert_eq!(e.estado_cliente, original);
        }
    }
}
