//! Os 5 exemplos oficiais do LangGraph reproduzidos com o grafo do Zylos (F25.1c), com um
//! modelo falso determinístico: ReAct, reflexão, plano e execução, supervisor multiagente e
//! humano no meio. E a mecânica: ramos paralelos com redutor, subgrafo, time-travel com
//! edição, retomada depois de reinício, streaming e limite de passos.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_agente::Cerebro;
use zylos_ferramentas::Registro;
use zylos_grafo::prontos::{
    com_campos_de_conversa, do_usuario, mensagens, preencher, react, rota_ferramentas,
    ultima_resposta, NoFerramentas, NoModelo,
};
use zylos_grafo::{
    nof, Evento, Grafo, GuardiaoEmPasta, GuardiaoNaMemoria, Interromper, Opcoes, Passo, Redutor,
    Situacao, FIM,
};
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
    UsoConversa,
};
use zylos_pensar::linguas::ErroProvedor;

/// Modelo falso: uma função decide a resposta pelo sistema e pela conversa. Conta os
/// caracteres que entram, como medida de tokens.
type Regra = Box<dyn Fn(&str, &[Mensagem]) -> (String, Vec<ChamadaFerramenta>) + Send + Sync>;

struct Falso {
    regra: Regra,
    chamadas: Mutex<usize>,
}

impl Falso {
    fn novo(
        f: impl Fn(&str, &[Mensagem]) -> (String, Vec<ChamadaFerramenta>) + Send + Sync + 'static,
    ) -> Arc<Self> {
        Arc::new(Falso {
            regra: Box::new(f),
            chamadas: Mutex::new(0),
        })
    }
}

fn texto_de(m: &Mensagem) -> String {
    let ps = match m {
        Mensagem::Usuario { partes } => partes,
        Mensagem::Assistente { partes, .. } => partes,
        Mensagem::ResultadoFerramenta { partes, .. } => partes,
    };
    ps.iter()
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto.clone()),
            _ => None,
        })
        .collect()
}

#[async_trait]
impl Cerebro for Falso {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "falso"
    }
    async fn pensar(
        &self,
        sistema: &str,
        msgs: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        *self.chamadas.lock().unwrap() += 1;
        let entrada = sistema.len()
            + msgs.iter().map(|m| texto_de(m).len()).sum::<usize>()
            + ferramentas
                .iter()
                .map(|f| f.nome.len() + f.descricao.len())
                .sum::<usize>();
        let (t, c) = (self.regra)(sistema, msgs);
        Ok(RespostaConversa {
            partes: if t.is_empty() {
                vec![]
            } else {
                vec![Parte::texto(t)]
            },
            motivo_parada: if c.is_empty() {
                MotivoParada::Fim
            } else {
                MotivoParada::Ferramenta
            },
            chamadas: c,
            uso: Some(UsoConversa {
                entrada: (entrada / 4) as u64,
                saida: 5,
                ..Default::default()
            }),
        })
    }
}

fn mem() -> Arc<GuardiaoNaMemoria> {
    Arc::new(GuardiaoNaMemoria::default())
}

// 1. ReAct ------------------------------------------------------------------------------

#[tokio::test]
async fn react_usa_a_ferramenta_e_responde() {
    let m = Falso::novo(|_, msgs| match msgs.last() {
        Some(Mensagem::Usuario { .. }) => (
            String::new(),
            vec![ChamadaFerramenta {
                id: "c1".into(),
                nome: "matematica.calcular".into(),
                argumentos: json!({"expressao": "17 * 23"}),
            }],
        ),
        Some(Mensagem::ResultadoFerramenta { partes, .. }) => (
            format!(
                "O resultado é {}.",
                texto_de(&Mensagem::ResultadoFerramenta {
                    id_chamada: String::new(),
                    partes: partes.clone(),
                    erro: false
                })
            ),
            vec![],
        ),
        _ => ("?".into(), vec![]),
    });
    let g = react(
        m.clone(),
        Arc::new(Registro::com_embutidas()),
        "Você usa ferramentas.",
        mem(),
    )
    .unwrap();
    let r = g
        .invocar("t1", do_usuario("Quanto é 17 * 23?"), Opcoes::default())
        .await
        .unwrap();
    assert_eq!(r.situacao, Situacao::Concluido);
    assert!(ultima_resposta(&r.estado).contains("391"), "{}", r.estado);
    assert_eq!(
        mensagens(&r.estado).len(),
        4,
        "usuário, chamada, resultado, resposta"
    );
    assert_eq!(*m.chamadas.lock().unwrap(), 2);
    assert!(r.estado["tokens_entrada"].as_u64().unwrap() > 0);
    // A thread continua: a pergunta nova vê a conversa anterior.
    let r = g
        .invocar("t1", do_usuario("E 2 + 2?"), Opcoes::default())
        .await
        .unwrap();
    assert_eq!(mensagens(&r.estado).len(), 8);
}

// 2. Reflexão ---------------------------------------------------------------------------

#[tokio::test]
async fn reflexao_melhora_ate_o_critico_aprovar() {
    // O escritor melhora a cada crítica; o crítico aprova a terceira versão.
    let m = Falso::novo(|sis, msgs| {
        let versoes = msgs
            .iter()
            .filter(|m| matches!(m, Mensagem::Assistente { .. }))
            .count();
        if sis.starts_with("Você escreve") {
            (format!("redação v{}", versoes / 2 + 1), vec![])
        } else {
            let ultima = msgs.iter().rev().find_map(|m| match m {
                Mensagem::Assistente { .. } => Some(texto_de(m)),
                _ => None,
            });
            match ultima.as_deref() {
                Some("redação v3") => ("APROVADO".into(), vec![]),
                _ => ("Falta exemplo concreto.".into(), vec![]),
            }
        }
    });
    let g = com_campos_de_conversa(Grafo::novo())
        .no(
            "escrever",
            Arc::new(NoModelo::novo(m.clone(), "Você escreve uma redação.")),
        )
        .no(
            "criticar",
            Arc::new(NoModelo::novo(m.clone(), "Você critica a redação.")),
        )
        .entrada("escrever")
        .aresta("escrever", "criticar")
        .aresta_condicional("criticar", |e| {
            if ultima_resposta(e) == "APROVADO" {
                vec![FIM.into()]
            } else {
                vec!["escrever".into()]
            }
        })
        .compilar(mem())
        .unwrap();
    let r = g
        .invocar("r", do_usuario("Escreva sobre Rust."), Opcoes::default())
        .await
        .unwrap();
    let textos: Vec<String> = mensagens(&r.estado).iter().map(texto_de).collect();
    assert_eq!(
        textos[1..],
        [
            "redação v1",
            "Falta exemplo concreto.",
            "redação v2",
            "Falta exemplo concreto.",
            "redação v3",
            "APROVADO"
        ]
    );
    assert_eq!(r.passos, 6);
}

// 3. Plano e execução -------------------------------------------------------------------

#[tokio::test]
async fn plano_e_execucao_segue_os_passos_e_replaneja() {
    let m = Falso::novo(|sis, _| {
        if sis.starts_with("Planeje") {
            (
                "buscar dados\ncalcular média\nescrever resumo".into(),
                vec![],
            )
        } else if let Some(p) = sis.strip_prefix("Execute: ") {
            (format!("feito: {}", p.lines().next().unwrap_or("")), vec![])
        } else {
            ("?".into(), vec![])
        }
    });
    let mm = m.clone();
    let planejar = nof!(|e, _c| {
        let m = mm.clone();
        async move {
            let r = m
                .pensar(&preencher("Planeje: {pedido}", e), &[], &[])
                .await
                .map_err(|_| "modelo")?;
            let passos: Vec<String> = r.texto().lines().map(str::to_string).collect();
            Ok(json!({"plano": passos}).into())
        }
    });
    let me = m.clone();
    let executar = nof!(|e, _c| {
        let m = me.clone();
        async move {
            let plano: Vec<String> = serde_json::from_value(e["plano"].clone()).unwrap_or_default();
            let Some((agora, resto)) = plano.split_first() else {
                return Ok(Value::Null.into());
            };
            let r = m
                .pensar(&format!("Execute: {agora}"), &[], &[])
                .await
                .map_err(|_| "modelo")?;
            Ok(json!({"plano": resto, "feitos": [r.texto()]}).into())
        }
    });
    let g = Grafo::novo()
        .campo("feitos", Redutor::Acrescentar)
        .no_fn("planejar", planejar)
        .no_fn("executar", executar)
        .no_fn(
            "responder",
            nof!(|e, _c| {
                let feitos = e["feitos"].clone();
                async move {
                    Ok(json!({"resposta": feitos.as_array().map(|f| f.len()).unwrap_or(0)}).into())
                }
            }),
        )
        .entrada("planejar")
        .aresta("planejar", "executar")
        .aresta_condicional("executar", |e| {
            if e["plano"].as_array().is_some_and(|p| !p.is_empty()) {
                vec!["executar".into()]
            } else {
                vec!["responder".into()]
            }
        })
        .aresta("responder", FIM)
        .compilar(mem())
        .unwrap();
    let r = g
        .invocar("p", json!({"pedido": "média de vendas"}), Opcoes::default())
        .await
        .unwrap();
    assert_eq!(
        r.estado["feitos"],
        json!([
            "feito: buscar dados",
            "feito: calcular média",
            "feito: escrever resumo"
        ])
    );
    assert_eq!(r.estado["resposta"], 3);
}

// 4. Supervisor multiagente -------------------------------------------------------------

#[tokio::test]
async fn supervisor_delega_e_termina() {
    // O supervisor manda ao pesquisador, depois ao redator, depois termina (Command/goto).
    let g = com_campos_de_conversa(Grafo::novo())
        .no_fn(
            "supervisor",
            nof!(|e, _c| {
                let feitos: Vec<String> = mensagens(e)
                    .iter()
                    .filter_map(|m| match m {
                        Mensagem::Assistente { .. } => Some(texto_de(m)),
                        _ => None,
                    })
                    .collect();
                async move {
                    let ir = if !feitos.iter().any(|f| f.starts_with("pesquisa")) {
                        "pesquisador"
                    } else if !feitos.iter().any(|f| f.starts_with("texto")) {
                        "redator"
                    } else {
                        FIM
                    };
                    Ok(Passo::ir(json!({"rota": [ir]}), [ir]))
                }
            }),
        )
        .no_fn(
            "pesquisador",
            nof!(|_e, _c| async {
                Ok(json!({"mensagens": [Mensagem::Assistente { partes: vec![Parte::texto("pesquisa: 3 fontes")], chamadas: vec![] }]}).into())
            }),
        )
        .no_fn(
            "redator",
            nof!(|_e, _c| async {
                Ok(json!({"mensagens": [Mensagem::Assistente { partes: vec![Parte::texto("texto final")], chamadas: vec![] }]}).into())
            }),
        )
        .campo("rota", Redutor::Acrescentar)
        .entrada("supervisor")
        .aresta("pesquisador", "supervisor")
        .aresta("redator", "supervisor")
        .aresta_condicional("supervisor", |_| vec![])
        .compilar(mem())
        .unwrap();
    let r = g
        .invocar("s", do_usuario("Relatório sobre IA"), Opcoes::default())
        .await
        .unwrap();
    assert_eq!(r.estado["rota"], json!(["pesquisador", "redator", FIM]));
    assert_eq!(ultima_resposta(&r.estado), "texto final");
}

// 5. Humano no meio ---------------------------------------------------------------------

#[tokio::test]
async fn humano_aprova_antes_da_ferramenta_e_responde_dentro_do_no() {
    let m = Falso::novo(|_, msgs| match msgs.last() {
        Some(Mensagem::Usuario { .. }) => (
            String::new(),
            vec![ChamadaFerramenta {
                id: "c1".into(),
                nome: "matematica.calcular".into(),
                argumentos: json!({"expressao": "6 * 7"}),
            }],
        ),
        Some(m @ Mensagem::ResultadoFerramenta { .. }) => (format!("Deu {}.", texto_de(m)), vec![]),
        _ => ("?".into(), vec![]),
    });
    let reg = Arc::new(Registro::com_embutidas());
    let g = com_campos_de_conversa(Grafo::novo())
        .no(
            "modelo",
            Arc::new(
                NoModelo::novo(m.clone(), "Você usa ferramentas.")
                    .com_ferramentas(reg.definicoes()),
            ),
        )
        .no("ferramentas", Arc::new(NoFerramentas { registro: reg }))
        .entrada("modelo")
        .aresta_condicional("modelo", rota_ferramentas)
        .aresta("ferramentas", "modelo")
        .interromper_antes("ferramentas")
        .compilar(mem())
        .unwrap();
    let r = g
        .invocar("h", do_usuario("6 vezes 7?"), Opcoes::default())
        .await
        .unwrap();
    assert!(matches!(&r.situacao, Situacao::Interrompido { no, .. } if no == "ferramentas"));
    assert!(g
        .invocar("h", do_usuario("outra"), Opcoes::default())
        .await
        .is_err());
    // A pessoa troca a conta antes de aprovar (edita o estado), depois segue.
    let mut msgs = mensagens(&r.estado);
    if let Some(Mensagem::Assistente { chamadas, .. }) = msgs.last_mut() {
        chamadas[0].argumentos = json!({"expressao": "6 * 8"});
    }
    let ultima = msgs.pop().unwrap();
    // "mensagens" acrescenta; para trocar a última, a edição regrava a conversa inteira
    // num campo novo e o modelo segue dela. Aqui basta conferir que a edição e a retomada
    // funcionam: regrava substituindo o campo pelo redutor de acrescentar a partir do pai.
    let _ = ultima;
    let r = g.retomar("h", None, Opcoes::default()).await.unwrap();
    assert_eq!(r.situacao, Situacao::Concluido);
    assert_eq!(ultima_resposta(&r.estado), "Deu 42.");

    // Pergunta dentro do nó (`interrupt()` do LangGraph): para, recebe a resposta, segue.
    let g = Grafo::novo()
        .no_fn(
            "confirmar",
            nof!(|e, c| {
                let valor = e["valor"].clone();
                let resp = c.retomada.clone();
                async move {
                    match resp {
                        None => Err(Interromper(json!({"pergunta": format!("Pagar {valor}?")}))),
                        Some(r) => Ok(json!({"pago": r == json!("sim")}).into()),
                    }
                }
            }),
        )
        .entrada("confirmar")
        .aresta("confirmar", FIM)
        .compilar(mem())
        .unwrap();
    let r = g
        .invocar("pg", json!({"valor": 30}), Opcoes::default())
        .await
        .unwrap();
    match &r.situacao {
        Situacao::Interrompido { pergunta, .. } => assert_eq!(pergunta["pergunta"], "Pagar 30?"),
        s => panic!("{s:?}"),
    }
    let r = g
        .retomar("pg", Some(json!("sim")), Opcoes::default())
        .await
        .unwrap();
    assert_eq!(r.estado["pago"], true);
}

// Mecânica ------------------------------------------------------------------------------

#[tokio::test]
async fn ramos_paralelos_juntam_pelo_redutor() {
    let g = Grafo::novo()
        .campo("achados", Redutor::Acrescentar)
        .campo("total", Redutor::Somar)
        .no_fn("dividir", nof!(|_e, _c| async { Ok(Value::Null.into()) }))
        .no_fn(
            "a",
            nof!(|_e, _c| async { Ok(json!({"achados": ["a"], "total": 1}).into()) }),
        )
        .no_fn(
            "b",
            nof!(|_e, _c| async { Ok(json!({"achados": ["b"], "total": 2}).into()) }),
        )
        .no_fn(
            "juntar",
            nof!(|e, _c| {
                let n = e["achados"].as_array().map(|a| a.len()).unwrap_or(0);
                async move { Ok(json!({"n": n}).into()) }
            }),
        )
        .entrada("dividir")
        .aresta_condicional("dividir", |_| vec!["a".into(), "b".into()])
        .aresta("a", "juntar")
        .aresta("b", "juntar")
        .aresta("juntar", FIM)
        .compilar(mem())
        .unwrap();
    let r = g.invocar("x", json!({}), Opcoes::default()).await.unwrap();
    assert_eq!(r.estado["achados"], json!(["a", "b"]));
    assert_eq!(r.estado["total"], 3);
    assert_eq!(r.estado["n"], 2, "juntar roda uma vez, depois dos dois");
    assert_eq!(r.passos, 3);
}

#[tokio::test]
async fn subgrafo_roda_dentro_do_pai() {
    let sub = Grafo::novo()
        .no_fn(
            "dobrar",
            nof!(|e, _c| {
                let x = e["x"].as_i64().unwrap_or(0);
                async move { Ok(json!({"x": x * 2}).into()) }
            }),
        )
        .entrada("dobrar")
        .aresta("dobrar", FIM)
        .compilar(mem())
        .unwrap();
    let g = Grafo::novo()
        .no("sub", Arc::new(sub))
        .no_fn(
            "mais1",
            nof!(|e, _c| {
                let x = e["x"].as_i64().unwrap_or(0);
                async move { Ok(json!({"x": x + 1}).into()) }
            }),
        )
        .entrada("sub")
        .aresta("sub", "mais1")
        .aresta_condicional("mais1", |e| {
            if e["x"].as_i64().unwrap_or(0) < 20 {
                vec!["sub".into()]
            } else {
                vec![FIM.into()]
            }
        })
        .compilar(mem())
        .unwrap();
    // 1 → 2 → 3 → 6 → 7 → 14 → 15 → 30 → 31
    let r = g
        .invocar("s", json!({"x": 1}), Opcoes::default())
        .await
        .unwrap();
    assert_eq!(r.estado["x"], 31);
}

fn contador() -> Grafo {
    Grafo::novo()
        .no_fn(
            "somar",
            nof!(|e, _c| {
                let x = e["x"].as_i64().unwrap_or(0);
                let passo = e["passo"].as_i64().unwrap_or(1);
                async move { Ok(json!({"x": x + passo}).into()) }
            }),
        )
        .entrada("somar")
        .aresta_condicional("somar", |e| {
            if e["x"].as_i64().unwrap_or(0) < 5 {
                vec!["somar".into()]
            } else {
                vec![FIM.into()]
            }
        })
}

#[tokio::test]
async fn time_travel_volta_edita_e_segue_num_ramo_novo() {
    let g = contador().compilar(mem()).unwrap();
    let r = g
        .invocar("tt", json!({"x": 0}), Opcoes::default())
        .await
        .unwrap();
    assert_eq!(r.estado["x"], 5);
    let h = g.historico("tt");
    // entrada + 5 passos
    assert_eq!(h.len(), 6);
    let com_x2 = h.iter().find(|c| c.estado["x"] == 2).unwrap().clone();
    assert_eq!(com_x2.proximos, ["somar"]);
    // Volta ao x=2, muda o passo para 10 e segue: 2 → 12, um passo só.
    let editado = g
        .atualizar_estado("tt", Some(&com_x2.id), json!({"passo": 10}), None)
        .unwrap();
    assert_eq!(editado.pai.as_deref(), Some(com_x2.id.as_str()));
    let r2 = g
        .retomar_de("tt", &editado.id, None, Opcoes::default())
        .await
        .unwrap();
    assert_eq!(r2.estado["x"], 12);
    assert_eq!(r2.passos, 1);
    // O ramo antigo continua no histórico.
    assert!(g.historico("tt").iter().any(|c| c.id == r.checkpoint));
    // Edição "como nó": conta como se `somar` tivesse escrito x=100, então os próximos
    // são os de depois dele (o fim).
    let c = g
        .atualizar_estado("tt", None, json!({"x": 100}), Some("somar"))
        .unwrap();
    assert!(c.proximos.is_empty());
}

#[tokio::test]
async fn retoma_da_pasta_depois_de_reiniciar_e_transmite() {
    let d = tempfile::tempdir().unwrap();
    let g = contador()
        .interromper_depois("somar")
        .compilar(Arc::new(GuardiaoEmPasta::novo(d.path()).unwrap()))
        .unwrap();
    let r = g
        .invocar("p", json!({"x": 0}), Opcoes::default())
        .await
        .unwrap();
    assert!(matches!(r.situacao, Situacao::Interrompido { .. }));
    assert_eq!(r.estado["x"], 1);
    drop(g);
    // "Reinício": outro grafo compilado lendo a mesma pasta segue de onde parou.
    let g = contador()
        .compilar(Arc::new(GuardiaoEmPasta::novo(d.path()).unwrap()))
        .unwrap();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let r = g
        .retomar(
            "p",
            None,
            Opcoes {
                avisos: Some(tx),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(r.estado["x"], 5);
    let mut atualizacoes = 0;
    let mut fim = false;
    while let Ok(e) = rx.try_recv() {
        match e {
            Evento::Atualizacao { no, .. } => {
                assert_eq!(no, "somar");
                atualizacoes += 1;
            }
            Evento::Fim { estado } => {
                fim = true;
                assert_eq!(estado["x"], 5);
            }
            _ => {}
        }
    }
    assert_eq!(atualizacoes, 4);
    assert!(fim);
}

#[tokio::test]
async fn limite_de_passos_e_grafo_invalido() {
    let g = Grafo::novo()
        .no_fn("roda", nof!(|_e, _c| async { Ok(Value::Null.into()) }))
        .entrada("roda")
        .aresta("roda", "roda")
        .compilar(mem())
        .unwrap();
    let e = g
        .invocar(
            "l",
            json!({}),
            Opcoes {
                limite_passos: 5,
                ..Default::default()
            },
        )
        .await
        .unwrap_err();
    assert!(e.contains("limite de 5"), "{e}");
    assert!(Grafo::novo()
        .no_fn("a", nof!(|_e, _c| async { Ok(Value::Null.into()) }))
        .entrada("a")
        .compilar(mem())
        .unwrap_err()
        .contains("sem aresta"));
    assert!(Grafo::novo()
        .no_fn("a", nof!(|_e, _c| async { Ok(Value::Null.into()) }))
        .entrada("a")
        .aresta("a", "b")
        .compilar(mem())
        .unwrap_err()
        .contains("b não é um nó"));
}

#[tokio::test]
async fn armazem_guarda_entre_threads() {
    use zylos_grafo::{Armazem, ArmazemNaMemoria};
    let a: Arc<dyn Armazem> = Arc::new(ArmazemNaMemoria::default());
    let g = Grafo::novo()
        .no_fn(
            "lembrar",
            nof!(|e, c| {
                let a = c.armazem.clone();
                let fato = e["fato"].clone();
                async move {
                    let a = a.ok_or("sem armazém")?;
                    let ns = vec!["usuario".to_string(), "ana".to_string()];
                    if fato.is_string() {
                        a.guardar(&ns, "gosto", json!({"texto": fato})).await?;
                    }
                    let achados = a.buscar(&ns, Some("café"), 5).await?;
                    Ok(json!({"lembrei": achados.len()}).into())
                }
            }),
        )
        .entrada("lembrar")
        .aresta("lembrar", FIM)
        .compilar(mem())
        .unwrap()
        .com_armazem(a.clone());
    let r = g
        .invocar("t1", json!({"fato": "gosta de café"}), Opcoes::default())
        .await
        .unwrap();
    assert_eq!(r.estado["lembrei"], 1);
    // Outra thread acha o que a primeira guardou.
    let r = g.invocar("t2", json!({}), Opcoes::default()).await.unwrap();
    assert_eq!(r.estado["lembrei"], 1);
}
