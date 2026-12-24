//! F71.35, F71.37, F71.38: identidade de execução de cada nó do DAG, estado do nó em três classes e reuso da saída quando nada mudou.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::{Arc, Mutex};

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

/// Estado de um nó: contexto imutável da invocação, artefatos de upstream imutáveis e artefato local mutável.
pub struct EstadoNo {
    contexto: Arc<Value>,
    upstream: BTreeMap<String, Arc<Value>>,
    local: Value,
}

impl EstadoNo {
    /// Cria um estado com o contexto e o upstream dados, sem artefato local.
    pub fn novo(contexto: Arc<Value>, upstream: BTreeMap<String, Arc<Value>>) -> Self {
        Self {
            contexto,
            upstream,
            local: Value::Null,
        }
    }

    /// Retorna o contexto imutável da invocação.
    pub fn contexto(&self) -> &Value {
        &self.contexto
    }

    /// Retorna o artefato de upstream com o identificador dado, se existir.
    pub fn upstream(&self, id: &str) -> Option<&Arc<Value>> {
        self.upstream.get(id)
    }

    /// Retorna o artefato local mutável.
    pub fn local(&self) -> &Value {
        &self.local
    }

    /// Grava o artefato local mutável.
    pub fn gravar_local(&mut self, v: Value) {
        self.local = v;
    }

    /// Cria um estado com o novo contexto, o mesmo upstream e o local zerado.
    pub fn com_contexto(&self, novo: Arc<Value>) -> Self {
        Self {
            contexto: novo,
            upstream: self.upstream.clone(),
            local: Value::Null,
        }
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

/// Informa se o subsistema pode reutilizar a saída de uma execução anterior.
pub fn reusavel(subsystem: &str) -> bool {
    matches!(
        subsystem,
        "agente" | "ferramenta" | "memory" | "skills" | "verification"
    )
}

/// Calcula os descendentes dos nós que mudaram, incluindo os próprios nós mudados.
pub fn descendentes(
    arestas: &[(String, Vec<String>)],
    mudou: &BTreeSet<String>,
) -> BTreeSet<String> {
    let mut resultado: BTreeSet<String> = BTreeSet::new();
    let mut fila: VecDeque<String> = VecDeque::new();
    for id in mudou {
        if resultado.insert(id.clone()) {
            fila.push_back(id.clone());
        }
    }
    while let Some(atual) = fila.pop_front() {
        for (id, dependencias) in arestas {
            if dependencias.iter().any(|d| d == &atual) && resultado.insert(id.clone()) {
                fila.push_back(id.clone());
            }
        }
    }
    resultado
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
    fn trocar_contexto_preserva_upstream_e_zera_local() {
        let contexto = Arc::new(json!({"tenant": "t1"}));
        let upstream = Arc::new(json!({"dado": 42}));
        let mut mapa = BTreeMap::new();
        mapa.insert("fonte".to_string(), upstream.clone());
        let mut estado = EstadoNo::novo(contexto, mapa);
        estado.gravar_local(json!({"rascunho": true}));
        let novo = Arc::new(json!({"tenant": "t2"}));
        let trocado = estado.com_contexto(novo);
        assert!(Arc::ptr_eq(
            trocado.upstream("fonte").unwrap_or(&Arc::new(Value::Null)),
            &upstream
        ));
        assert_eq!(trocado.local(), &Value::Null);
        assert_eq!(trocado.contexto(), &json!({"tenant": "t2"}));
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
    fn descendentes_de_losango() {
        let arestas = vec![
            ("b".to_string(), vec!["a".to_string()]),
            ("c".to_string(), vec!["a".to_string()]),
            ("d".to_string(), vec!["b".to_string(), "c".to_string()]),
        ];
        let mudou: BTreeSet<String> = ["c".to_string()].into_iter().collect();
        let esperado: BTreeSet<String> = ["c".to_string(), "d".to_string()].into_iter().collect();
        assert_eq!(descendentes(&arestas, &mudou), esperado);
    }

    #[test]
    fn descendentes_toleram_ciclo() {
        let arestas = vec![
            ("b".to_string(), vec!["a".to_string()]),
            ("a".to_string(), vec!["b".to_string()]),
        ];
        let mudou: BTreeSet<String> = ["a".to_string()].into_iter().collect();
        let esperado: BTreeSet<String> = ["a".to_string(), "b".to_string()].into_iter().collect();
        assert_eq!(descendentes(&arestas, &mudou), esperado);
    }

    #[test]
    fn reusavel_apenas_subsistemas_listados() {
        assert!(reusavel("agente"));
        assert!(reusavel("ferramenta"));
        assert!(reusavel("memory"));
        assert!(reusavel("skills"));
        assert!(reusavel("verification"));
        assert!(!reusavel("humano"));
        assert!(!reusavel("condicao"));
        assert!(!reusavel("soar"));
        assert!(!reusavel("live-comm"));
        assert!(!reusavel("laco"));
        assert!(!reusavel("portao"));
        assert!(!reusavel("desconhecido"));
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
}
