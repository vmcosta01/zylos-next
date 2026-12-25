//! F71.35, F71.37, F71.38: identidade de execução de cada nó do DAG, estado do nó em três classes e reuso da saída quando nada mudou.
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, VecDeque};
use std::sync::Mutex;

use crate::orchestrate_api::DagNode;

/// Identidade de execução de um nó: 64 caracteres hexadecimais do SHA-256.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
pub struct Identidade(pub String);

/// Serializa um valor JSON com as chaves de objeto ordenadas em todos os níveis.
pub fn canonico(v: &Value) -> String {
    match v {
        Value::Object(mapa) => {
            let ordenado: BTreeMap<_, _> = mapa.iter().collect();
            let partes: Vec<String> = ordenado
                .into_iter()
                .map(|(k, v)| format!("{}:{}", Value::from(k.as_str()), canonico(v)))
                .collect();
            format!("{{{}}}", partes.join(","))
        }
        Value::Array(itens) => {
            let partes: Vec<String> = itens.iter().map(canonico).collect();
            format!("[{}]", partes.join(","))
        }
        simples => simples.to_string(),
    }
}

/// Calcula a identidade de um nó a partir do spec, das entradas, do contexto e dos predecessores.
pub fn identidade(
    subsystem: &str,
    action: &str,
    spec: &Value,
    entradas: &Value,
    contexto: &Value,
    predecessores: &[(&str, &Identidade)],
) -> Identidade {
    let mut pais: Vec<(&str, &str)> = predecessores
        .iter()
        .map(|(id, k)| (*id, k.0.as_str()))
        .collect();
    pais.sort_unstable();
    // Um só JSON: as aspas separam os campos, então "a"+"bc" nunca vira "ab"+"c".
    let tudo = serde_json::json!([subsystem, action, spec, entradas, contexto, pais]);
    let resumo = Sha256::digest(canonico(&tudo).as_bytes());
    Identidade(resumo.iter().map(|b| format!("{b:02x}")).collect())
}

/// O estado de um nó em três classes: o pedido desta invocação e os artefatos de quem veio
/// antes, que não mudam mais, e o artefato local, que este nó produz.
pub struct EstadoNo {
    contexto: Value,
    upstream: Map<String, Value>,
    local: Value,
}

impl EstadoNo {
    /// Um nó que ainda não produziu nada.
    pub fn novo(contexto: Value, upstream: Map<String, Value>) -> Self {
        Self {
            contexto,
            upstream,
            local: Value::Null,
        }
    }

    /// O pedido desta invocação, já preenchido.
    pub fn contexto(&self) -> &Value {
        &self.contexto
    }

    /// Os artefatos de quem veio antes, por nó.
    pub fn upstream(&self) -> &Map<String, Value> {
        &self.upstream
    }

    /// Guarda o que este nó produziu.
    pub fn gravar_local(&mut self, v: Value) {
        self.local = v;
    }

    /// O que este nó produziu.
    pub fn local(self) -> Value {
        self.local
    }

    /// A identidade do nó `n` neste estado, encadeada com a dos nós de que ele depende. O
    /// artefato local não entra: ele é o resultado, não a entrada.
    /// `executor` é o retrato de quem roda o nó, quando não é o próprio gateway.
    pub fn identidade(
        &self,
        n: &DagNode,
        executor: Option<&str>,
        pais: &[(&str, &Identidade)],
    ) -> Identidade {
        let spec = serde_json::json!({"payload": n.payload, "ramo": n.ramo, "executor": executor});
        let entradas = Value::Object(self.upstream.clone());
        identidade(
            &n.subsystem,
            &n.action,
            &spec,
            &entradas,
            &self.contexto,
            pais,
        )
    }
}

/// Número máximo de saídas guardadas.
pub const MAX_SAIDAS: usize = 512;

/// Tamanho máximo de uma saída guardada, em bytes.
pub const MAX_BYTES_SAIDA: usize = 256 * 1024;

/// De quem é a saída e de qual execução de nó.
type ChaveSaida = (String, Identidade);

/// Armazém de saídas reutilizáveis, por tenant e identidade; a mais velha sai primeiro.
#[derive(Default)]
pub struct Saidas(Mutex<(VecDeque<ChaveSaida>, BTreeMap<ChaveSaida, Value>)>);

impl Saidas {
    /// Busca a saída guardada para o tenant e a identidade dados.
    pub fn pegar(&self, tenant: &str, k: &Identidade) -> Option<Value> {
        let t = self.0.lock().unwrap_or_else(|e| e.into_inner());
        t.1.get(&(tenant.to_string(), k.clone())).cloned()
    }

    /// Guarda a saída, ignorando as maiores que o limite.
    pub fn guardar(&self, tenant: &str, k: &Identidade, v: &Value) {
        if v.to_string().len() > MAX_BYTES_SAIDA {
            return;
        }
        let chave = (tenant.to_string(), k.clone());
        let mut t = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let (ordem, mapa) = &mut *t;
        if mapa.insert(chave.clone(), v.clone()).is_none() {
            ordem.push_back(chave);
        }
        if ordem.len() > MAX_SAIDAS {
            if let Some(velha) = ordem.pop_front() {
                mapa.remove(&velha);
            }
        }
    }

    /// Quantas saídas estão guardadas.
    pub fn quantas(&self) -> usize {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).1.len()
    }
}

/// Se a saída do subsistema pode ser reaproveitada: ele não age fora do fluxo nem depende de
/// estado que muda sozinho.
pub fn reusavel(subsystem: &str) -> bool {
    matches!(subsystem, "agente" | "memory" | "verification")
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    fn valor(texto: &str) -> Value {
        serde_json::from_str(texto).unwrap_or(Value::Null)
    }

    #[test]
    fn mesmo_no_e_entradas_dao_mesma_identidade() {
        let spec = json!({"acao": "ler"});
        let entradas = json!({"x": 1});
        let contexto = json!({"tenant": "t1"});
        let a = identidade("agente", "ler", &spec, &entradas, &contexto, &[]);
        let b = identidade("agente", "ler", &spec, &entradas, &contexto, &[]);
        assert_eq!(a, b);
        assert_eq!(a.0.len(), 64);
    }

    #[test]
    fn muda_entrada_muda_identidade() {
        let spec = json!({"acao": "ler"});
        let contexto = json!({"tenant": "t1"});
        let a = identidade("agente", "ler", &spec, &json!({"x": 1}), &contexto, &[]);
        let b = identidade("agente", "ler", &spec, &json!({"x": 2}), &contexto, &[]);
        assert_ne!(a, b);
    }

    #[test]
    fn ordem_das_chaves_nao_muda_identidade() {
        let contexto = json!({"tenant": "t1"});
        let a = identidade(
            "agente",
            "ler",
            &valor(r#"{"b": 2, "a": 1}"#),
            &json!({"x": 1}),
            &contexto,
            &[],
        );
        let b = identidade(
            "agente",
            "ler",
            &valor(r#"{"a": 1, "b": 2}"#),
            &json!({"x": 1}),
            &contexto,
            &[],
        );
        assert_eq!(a, b);
    }

    #[test]
    fn muda_avô_muda_neto() {
        let contexto = json!({"tenant": "t1"});
        let avo1 = identidade(
            "agente",
            "ler",
            &json!({"v": 1}),
            &json!({}),
            &contexto,
            &[],
        );
        let avo2 = identidade(
            "agente",
            "ler",
            &json!({"v": 2}),
            &json!({}),
            &contexto,
            &[],
        );
        let pai1 = identidade(
            "agente",
            "ler",
            &json!({}),
            &json!({}),
            &contexto,
            &[("avo", &avo1)],
        );
        let pai2 = identidade(
            "agente",
            "ler",
            &json!({}),
            &json!({}),
            &contexto,
            &[("avo", &avo2)],
        );
        let neto1 = identidade(
            "agente",
            "ler",
            &json!({}),
            &json!({}),
            &contexto,
            &[("pai", &pai1)],
        );
        let neto2 = identidade(
            "agente",
            "ler",
            &json!({}),
            &json!({}),
            &contexto,
            &[("pai", &pai2)],
        );
        assert_ne!(pai1, pai2);
        assert_ne!(neto1, neto2);
    }

    #[test]
    fn colisao_de_concatenacao_nao_ambigua() {
        let contexto = json!({"tenant": "t1"});
        let a = identidade(
            "agente",
            "ler",
            &json!({"ab": "c"}),
            &json!({}),
            &contexto,
            &[],
        );
        let b = identidade(
            "agente",
            "ler",
            &json!({"a": "bc"}),
            &json!({}),
            &contexto,
            &[],
        );
        assert_ne!(a, b);
    }

    #[test]
    fn outro_tenant_nao_enxerga_saida() {
        let saidas = Saidas::default();
        let k = Identidade("abc".to_string());
        saidas.guardar("t1", &k, &json!({"resultado": 1}));
        assert_eq!(saidas.pegar("t1", &k), Some(json!({"resultado": 1})));
        assert_eq!(saidas.pegar("t2", &k), None);
    }

    #[test]
    fn canonico_ordena_chaves_em_todos_os_niveis() {
        let v = valor(r#"{"z": {"b": 2, "a": 1}, "a": 1}"#);
        assert_eq!(canonico(&v), r#"{"a":1,"z":{"a":1,"b":2}}"#);
    }

    #[test]
    fn guardar_ignora_saida_maior_que_limite() {
        let saidas = Saidas::default();
        let k = Identidade("grande".to_string());
        let grande = json!({"dado": "x".repeat(MAX_BYTES_SAIDA)});
        saidas.guardar("t1", &k, &grande);
        assert_eq!(saidas.quantas(), 0);
    }

    #[test]
    fn saidas_despeja_a_mais_antiga_ao_passar_do_maximo() {
        let saidas = Saidas::default();
        for i in 0..=MAX_SAIDAS {
            saidas.guardar("t1", &Identidade(i.to_string()), &json!(i));
        }
        assert_eq!(saidas.quantas(), MAX_SAIDAS);
        assert_eq!(saidas.pegar("t1", &Identidade("0".to_string())), None);
        assert_eq!(
            saidas.pegar("t1", &Identidade(MAX_SAIDAS.to_string())),
            Some(json!(MAX_SAIDAS))
        );
    }

    #[test]
    fn mudar_o_pedido_so_muda_o_artefato_local() {
        let n = DagNode {
            id: "sintese".into(),
            subsystem: "agente".into(),
            action: "redator".into(),
            payload: json!({}),
            depends_on: vec!["busca".into()],
            ramo: None,
        };
        let upstream = json!({"busca": {"texto": "achado"}});
        let upstream = upstream.as_object().unwrap();
        let com = |pedido: &str, saida: &str| {
            let mut e = EstadoNo::novo(json!({"tarefa": pedido}), upstream.clone());
            let antes = e.identidade(&n, Some("bot a"), &[]);
            e.gravar_local(json!(saida));
            assert_eq!(e.identidade(&n, Some("bot a"), &[]), antes);
            // Mudou o bot que roda o nó: outra identidade.
            assert_ne!(e.identidade(&n, Some("bot b"), &[]), antes);
            assert_eq!(e.upstream(), upstream);
            (antes, e.local())
        };
        let (k1, s1) = com("curta", "um");
        let (k2, s2) = com("longa", "dois");
        assert_ne!(k1, k2);
        assert_eq!((s1, s2), (json!("um"), json!("dois")));
    }
}
