//! O grafo em JSON: reflexão com dois "bots", humano no meio, subgrafo e erros.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_grafo::declarativo::{bots, montar, Especificacao, Executor};
use zylos_grafo::{Contexto, GuardiaoNaMemoria, Opcoes, Situacao};

#[derive(Default)]
struct Falso {
    vistos: Mutex<Vec<(String, String)>>,
}

#[async_trait]
impl Executor for Falso {
    async fn modelo(
        &self,
        bot: &str,
        _sistema: &str,
        prompt: &str,
        _ctx: &Contexto,
    ) -> Result<(String, u64, u64), String> {
        let mut v = self.vistos.lock().unwrap();
        v.push((bot.into(), prompt.into()));
        let n = v.iter().filter(|(b, _)| b == bot).count();
        let r = match bot {
            "redator" => format!("rascunho {n}"),
            "critico" if n >= 2 => "APROVADO".into(),
            "critico" => "mais curto".into(),
            _ => return Err(format!("bot {bot} não existe")),
        };
        Ok((r, prompt.len() as u64 / 4, 3))
    }

    async fn bot(&self, bot: &str, tarefa: &str, _ctx: &Contexto) -> Result<String, String> {
        Ok(format!("{bot} fez: {tarefa}"))
    }
}

fn spec(v: Value) -> Especificacao {
    serde_json::from_value(v).unwrap()
}

#[tokio::test]
async fn reflexao_e_humano_em_json() {
    let s = spec(json!({
        "campos": {"rascunhos": "acrescentar"},
        "nos": {
            "escrever": {"tipo": "modelo", "bot": "redator", "prompt": "Tema {tema}. Crítica: {critica}", "saida": "texto"},
            "guardar": {"tipo": "definir", "valores": {"rascunhos": "{texto}"}},
            "criticar": {"tipo": "modelo", "bot": "critico", "prompt": "Critique: {texto}", "saida": "critica"},
            "aprovar": {"tipo": "humano", "pergunta": "Publicar {texto}?", "campo": "ok"},
            "publicar": {"tipo": "bot", "bot": "publicador", "tarefa": "publique {texto}", "saida": "publicado"}
        },
        "entrada": "escrever",
        "arestas": [
            {"de": "escrever", "para": "guardar"},
            {"de": "guardar", "para": "criticar"},
            {"de": "criticar", "se": [{"campo": "critica", "contem": "APROVADO", "para": "aprovar"}], "senao": "escrever"},
            {"de": "aprovar", "se": [{"campo": "ok", "igual": "sim", "para": "publicar"}], "senao": "fim"},
            {"de": "publicar", "para": "fim"}
        ]
    }));
    assert_eq!(bots(&s), vec!["critico", "publicador", "redator"]);
    let exec = Arc::new(Falso::default());
    let g = montar(&s, exec.clone(), Arc::new(GuardiaoNaMemoria::default())).unwrap();
    let r = g
        .invocar(
            "t",
            json!({"tema": "grafos", "critica": ""}),
            Opcoes::default(),
        )
        .await
        .unwrap();
    match &r.situacao {
        Situacao::Interrompido { pergunta, .. } => {
            assert_eq!(pergunta, &json!("Publicar rascunho 2?"))
        }
        outra => panic!("{outra:?}"),
    }
    assert_eq!(r.estado["rascunhos"], json!(["rascunho 1", "rascunho 2"]));
    let r = g
        .retomar("t", Some(json!("sim")), Opcoes::default())
        .await
        .unwrap();
    assert_eq!(r.situacao, Situacao::Concluido);
    assert_eq!(r.estado["publicado"], "publicador fez: publique rascunho 2");
    assert!(r.estado["tokens_entrada"].as_u64().unwrap() > 0);
    assert_eq!(r.estado["tokens_saida"], 12);
    // O redator viu a crítica na segunda volta.
    let v = exec.vistos.lock().unwrap();
    assert_eq!(v[2].1, "Tema grafos. Crítica: mais curto");
}

#[tokio::test]
async fn subgrafo_paralelo_e_erros() {
    let s = spec(json!({
        "campos": {"feitos": "acrescentar"},
        "nos": {
            "a": {"tipo": "definir", "valores": {"feitos": "a"}},
            "b": {"tipo": "definir", "valores": {"feitos": "b"}},
            "sub": {"tipo": "subgrafo", "grafo": {
                "campos": {"feitos": "acrescentar"},
                "nos": {"x": {"tipo": "definir", "valores": {"feitos": "x de {n}"}}},
                "entrada": "x", "arestas": [{"de": "x", "para": "fim"}]}},
            "inicio": {"tipo": "definir", "valores": {"n": 7}}
        },
        "entrada": "inicio",
        "arestas": [
            {"de": "inicio", "para": ["a", "b"]},
            {"de": "a", "para": "sub"}, {"de": "b", "para": "sub"},
            {"de": "sub", "para": "fim"}
        ]
    }));
    let g = montar(
        &s,
        Arc::new(Falso::default()),
        Arc::new(GuardiaoNaMemoria::default()),
    )
    .unwrap();
    let r = g.invocar("p", json!({}), Opcoes::default()).await.unwrap();
    let f = r.estado["feitos"].as_array().unwrap();
    assert!(f.contains(&json!("a")) && f.contains(&json!("b")), "{f:?}");
    assert!(f.contains(&json!("x de 7")), "{f:?}");

    let ruim = spec(json!({
        "nos": {"a": {"tipo": "definir", "valores": {}}},
        "entrada": "a",
        "arestas": [{"de": "a", "se": [{"campo": "x", "para": "nada"}], "senao": "fim"}]
    }));
    let e = montar(
        &ruim,
        Arc::new(Falso::default()),
        Arc::new(GuardiaoNaMemoria::default()),
    )
    .err()
    .unwrap();
    assert!(e.contains("nada não é um nó"), "{e}");
    assert!(serde_json::from_value::<Especificacao>(json!({
        "nos": {"a": {"tipo": "foguete"}}, "entrada": "a"
    }))
    .is_err());
}
