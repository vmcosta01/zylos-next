//! Os 5 exemplos oficiais do LangGraph (ReAct, reflexão, plano-e-execução, supervisor e humano
//! no meio) no `zylos-grafo`, contra o `modelo_falso` (F25.1c). Cada exemplo zera o contador do
//! provedor, roda e lê os tokens de entrada; o lado LangGraph é
//! `docs/benchmarks/scripts/grafos_langgraph.py`, com os mesmos papéis e a mesma pergunta.
//!
//! A diferença de tokens vem do que cada lado manda ao modelo: aqui cada nó escreve só os
//! campos que importam e o prompt de cada nó cita só o que ele precisa (`{critica}`,
//! `{passo}`, `{feitos}`); nos tutoriais do LangGraph os nós passam a lista inteira de
//! mensagens adiante.
//!
//! `cargo run --release -p zylos-e2e --example bench_grafo -- http://127.0.0.1:8766/v1`

use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};
use zylos_agente::Cerebro;
use zylos_grafo::prontos::{do_usuario, react, ultima_resposta};
use zylos_grafo::{nof, GuardiaoNaMemoria, Opcoes, Passo, Redutor, Situacao, FIM};
use zylos_pensar::conversa::Mensagem;

type C = Arc<dyn Cerebro>;

fn cerebro(base: &str, pasta: &std::path::Path) -> anyhow::Result<C> {
    std::fs::write(
        pasta.join("provedores.toml"),
        format!("[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{base}\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"),
    )?;
    std::fs::write(pasta.join(".env"), "FALSA_KEY=sk-falsa\n")?;
    let b = pasta.join("bots").join("grafo");
    std::fs::create_dir_all(&b)?;
    std::fs::write(b.join("bot.toml"), "provedor = \"falso\"\nmodelo = \"m\"\n")?;
    std::fs::write(b.join("ALMA.md"), "Você responde.")?;
    std::fs::write(b.join("ALMA.md"), "Você ajuda.")?;
    let cfg = zylos_pensar::Config {
        pasta_bots: pasta.join("bots"),
        arquivo_chaves: pasta.join(".env"),
        provedores_extra: Some(pasta.join("provedores.toml")),
        tempo_limite: Duration::from_secs(30),
    };
    let pronto = zylos_pensar::preparar(&cfg, &|_| None, "grafo")?;
    Ok(Arc::new(zylos_agente::CerebroProvedor::novo(
        reqwest::Client::new(),
        &pronto,
    )))
}

/// Uma chamada sem ferramentas: o texto da resposta.
async fn chamar(c: &C, sistema: &str, prompt: String) -> Result<String, String> {
    c.pensar(sistema, &[Mensagem::usuario(prompt)], &[])
        .await
        .map(|r| r.texto())
        .map_err(|e| zylos_pensar::erro_do_provedor(e).to_string())
}

fn mem() -> Arc<GuardiaoNaMemoria> {
    Arc::new(GuardiaoNaMemoria::default())
}

async fn contagem(cli: &reqwest::Client, base: &str, rota: &str) -> anyhow::Result<Value> {
    let url = format!("{}/{rota}", base.trim_end_matches("/v1"));
    Ok(if rota == "reset" {
        cli.post(url).send().await?.json().await?
    } else {
        cli.get(url).send().await?.json().await?
    })
}

fn calculadora() -> Arc<zylos_ferramentas::Registro> {
    Arc::new(zylos_ferramentas::Registro::com_embutidas().filtrar(|n| n == "matematica.calcular"))
}

async fn exemplo(c: &C, nome: &str) -> Result<Value, String> {
    match nome {
        "react" => {
            let g = react(c.clone(), calculadora(), "Você calcula.", mem())?;
            let r = g
                .invocar("t", do_usuario("Quanto é 17*23?"), Opcoes::default())
                .await?;
            Ok(json!(ultima_resposta(&r.estado)))
        }
        "humano" => {
            let g = zylos_grafo::prontos::com_campos_de_conversa(zylos_grafo::Grafo::novo())
                .no(
                    "modelo",
                    Arc::new(
                        zylos_grafo::prontos::NoModelo::novo(c.clone(), "Você calcula.")
                            .com_ferramentas(calculadora().definicoes()),
                    ),
                )
                .no(
                    "ferramentas",
                    Arc::new(zylos_grafo::prontos::NoFerramentas {
                        registro: calculadora(),
                    }),
                )
                .entrada("modelo")
                .aresta_condicional("modelo", zylos_grafo::prontos::rota_ferramentas)
                .aresta("ferramentas", "modelo")
                .interromper_antes("ferramentas")
                .compilar(mem())?;
            let r = g
                .invocar("t", do_usuario("Quanto é 17*23?"), Opcoes::default())
                .await?;
            if !matches!(r.situacao, Situacao::Interrompido { .. }) {
                return Err("não parou antes da ferramenta".into());
            }
            let r = g.retomar("t", None, Opcoes::default()).await?;
            Ok(json!(ultima_resposta(&r.estado)))
        }
        "reflexao" => {
            let (c1, c2) = (c.clone(), c.clone());
            let g = zylos_grafo::Grafo::novo()
                .no_fn(
                    "escrever",
                    nof!(|e, _c| {
                        let c = c1.clone();
                        let p = format!(
                            "Escreva um parágrafo sobre grafos. Crítica anterior: {}",
                            e["critica"].as_str().unwrap_or("nenhuma")
                        );
                        async move {
                            let t = chamar(&c, "[papel:redator] Você escreve.", p).await?;
                            Ok(json!({ "texto": t }).into())
                        }
                    }),
                )
                .no_fn(
                    "criticar",
                    nof!(|e, _c| {
                        let c = c2.clone();
                        let p = e["texto"].as_str().unwrap_or("").to_string();
                        async move {
                            let t = chamar(&c, "[papel:critico] Você critica.", p).await?;
                            Ok(json!({ "critica": t }).into())
                        }
                    }),
                )
                .entrada("escrever")
                .aresta("escrever", "criticar")
                .aresta_condicional("criticar", |e: &Value| {
                    if e["critica"].as_str().unwrap_or("").contains("APROVADO") {
                        vec![FIM.into()]
                    } else {
                        vec!["escrever".into()]
                    }
                })
                .compilar(mem())?;
            let r = g.invocar("t", json!({}), Opcoes::default()).await?;
            Ok(r.estado["texto"].clone())
        }
        "plano" => {
            let (c1, c2, c3) = (c.clone(), c.clone(), c.clone());
            let g = zylos_grafo::Grafo::novo()
                .campo("feitos", Redutor::Acrescentar)
                .no_fn(
                    "planejar",
                    nof!(|_e, _c| {
                        let c = c1.clone();
                        async move {
                            let t = chamar(
                                &c,
                                "[papel:planejador] Você planeja.",
                                "Planeje: um resumo da média de vendas".into(),
                            )
                            .await?;
                            let passos: Vec<&str> = t.lines().collect();
                            Ok(json!({ "plano": passos }).into())
                        }
                    }),
                )
                .no_fn(
                    "executar",
                    nof!(|e, _c| {
                        let c = c2.clone();
                        let plano: Vec<String> =
                            serde_json::from_value(e["plano"].clone()).unwrap_or_default();
                        async move {
                            let Some((passo, resto)) = plano.split_first() else {
                                return Ok(Value::Null.into());
                            };
                            let t = chamar(
                                &c,
                                "[papel:executor] Você executa.",
                                format!("Passo: {passo}"),
                            )
                            .await?;
                            Ok(json!({ "plano": resto, "feitos": [t] }).into())
                        }
                    }),
                )
                .no_fn(
                    "resumir",
                    nof!(|e, _c| {
                        let c = c3.clone();
                        let feitos: Vec<String> =
                            serde_json::from_value(e["feitos"].clone()).unwrap_or_default();
                        async move {
                            let t = chamar(&c, "[papel:resumidor] Você resume.", feitos.join("\n"))
                                .await?;
                            Ok(json!({ "resposta": t }).into())
                        }
                    }),
                )
                .entrada("planejar")
                .aresta("planejar", "executar")
                .aresta_condicional("executar", |e: &Value| {
                    if e["plano"].as_array().is_some_and(|p| !p.is_empty()) {
                        vec!["executar".into()]
                    } else {
                        vec!["resumir".into()]
                    }
                })
                .aresta("resumir", FIM)
                .compilar(mem())?;
            let r = g.invocar("t", json!({}), Opcoes::default()).await?;
            Ok(json!({"feitos": r.estado["feitos"], "resposta": r.estado["resposta"]}))
        }
        "supervisor" => {
            let (cs, cp, ce) = (c.clone(), c.clone(), c.clone());
            let trabalhador = |c: C, papel: &'static str| {
                nof!(|_e, _c| {
                    let c = c.clone();
                    async move {
                        let t = chamar(
                            &c,
                            &format!("[papel:{papel}] Você é o {papel}."),
                            "Tarefa: relatório curto sobre grafos".into(),
                        )
                        .await?;
                        Ok(json!({ "feitos": [t] }).into())
                    }
                })
            };
            let g = zylos_grafo::Grafo::novo()
                .campo("feitos", Redutor::Acrescentar)
                .no_fn(
                    "supervisor",
                    nof!(|e, _c| {
                        let c = cs.clone();
                        let feitos = e["feitos"].to_string();
                        async move {
                            let t = chamar(
                                &c,
                                "[papel:supervisor] Você escolhe: pesquisador, escritor ou FIM.",
                                format!("Feito até agora: {feitos}"),
                            )
                            .await?;
                            let para = if t.trim() == "FIM" {
                                FIM.to_string()
                            } else {
                                t
                            };
                            Ok(Passo::ir(json!({}), [para]))
                        }
                    }),
                )
                .no_fn("pesquisador", trabalhador(cp, "pesquisador"))
                .no_fn("escritor", trabalhador(ce, "escritor"))
                .entrada("supervisor")
                .aresta_condicional("supervisor", |_| vec![])
                .aresta("pesquisador", "supervisor")
                .aresta("escritor", "supervisor")
                .compilar(mem())?;
            let r = g.invocar("t", json!({}), Opcoes::default()).await?;
            Ok(r.estado["feitos"].clone())
        }
        _ => Err(format!("exemplo {nome}?")),
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let base = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "http://127.0.0.1:8766/v1".into());
    let d = tempfile::tempdir()?;
    let c = cerebro(&base, d.path())?;
    let cli = reqwest::Client::new();
    let mut saida = serde_json::Map::new();
    for nome in ["react", "reflexao", "plano", "supervisor", "humano"] {
        contagem(&cli, &base, "reset").await?;
        let resultado = exemplo(&c, nome)
            .await
            .map_err(|e| anyhow::anyhow!("{nome}: {e}"))?;
        let n = contagem(&cli, &base, "stats").await?;
        saida.insert(
            nome.into(),
            json!({"tokens": n["tokens_entrada_estimados"], "pedidos": n["pedidos"], "resultado": resultado}),
        );
    }
    println!("{}", serde_json::to_string_pretty(&Value::Object(saida))?);
    Ok(())
}
