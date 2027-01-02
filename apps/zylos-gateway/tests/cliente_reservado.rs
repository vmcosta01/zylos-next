//! F110.4 e F110.5 com modelos falsos: um de fora e um desta máquina.
//!
//! O de fora está em `http://127.1`, jeito curto de escrever 127.0.0.1 que a trava não aceita como
//! desta máquina: para ela é um provedor da internet. Os dois guardam tudo o que recebem.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::extract::State;
use axum::http::{header, Method, Request};
use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_agente::duravel::Banco;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;
use zylos_rag::Embeddings;

const CLIENTE: &str = "Quíxara Têxtil";
const CONVERSA: &str = "tela:7b0c1f0e-3d52-4c1a-9a55-0d6f6f1f2a10";

type Recebidos = Arc<Mutex<Vec<String>>>;

/// O primeiro arquivo foi copiado, o segundo não.
fn prova_do_juiz(texto: &str) -> Option<Value> {
    let passo_2 = texto
        .contains("copias/b.txt")
        .then(|| texto.find("[passo 2"))??;
    let criterio = |id: &str, status: &str, passo: u32, texto: &str| {
        let hash = texto.split_once(" | hash ")?.1.split(" | ").next()?;
        let citacoes = [json!({"passo": passo, "hash": hash})];
        Some(json!({"criterio": id, "status": status, "motivo": "visto", "citacoes": citacoes}))
    };
    Some(json!([
        criterio("primeiro", "apoiado", 1, texto)?,
        criterio("segundo", "refutado", 2, &texto[passo_2..])?,
    ]))
}

/// Busca no caderno quando a pergunta pede, e responde citando o que achou.
fn responder(c: &Value) -> Value {
    let msgs = c["messages"].as_array().unwrap();
    let ultima = msgs.last().unwrap();
    let dito = ultima["content"].to_string();
    if !c["tools"].is_array() {
        let mut texto = json!({"comprovado": true, "estado": "cumprida", "motivo": "ok"});
        // A execução inventada com que o zylos testa o juiz antes de usar.
        if let Some(v) = prova_do_juiz(ultima["content"].as_str().unwrap_or_default()) {
            texto["criterios"] = v;
        }
        return json!({"role": "assistant", "content": texto.to_string()});
    }
    if ultima["role"] == "user" && dito.contains("procure") {
        let cliente = dito.contains("Quíxara").then_some(CLIENTE);
        let pergunta = if dito.contains("contato") {
            "contato da sala"
        } else {
            "aluguel da sala"
        };
        let mut argumentos = json!({ "pergunta": pergunta });
        if let Some(cliente) = cliente {
            argumentos["cliente"] = cliente.into();
        }
        // O nome como o zylos o ofereceu.
        let nome = c["tools"].as_array().unwrap().iter().find_map(|t| {
            let n = t["function"]["name"].as_str()?;
            n.ends_with("buscar").then_some(n)
        });
        return json!({"role": "assistant", "content": null, "tool_calls": [{
            "id": "c1", "type": "function",
            "function": {"name": nome.unwrap_or_else(|| panic!("{}", c["tools"])), "arguments": argumentos.to_string()}
        }]});
    }
    if dito.contains("telefone") {
        return json!({"role": "assistant", "content": "Não encontrei esse telefone."});
    }
    let marca = dito
        .split('[')
        .filter_map(|p| p.split_once(']'))
        .map(|(m, _)| m);
    let marca = marca
        .into_iter()
        .find(|m| m.starts_with("c-") && m.len() == 8);
    let texto = match marca {
        Some(m)
            if msgs.iter().any(|x| {
                x["role"] == "user" && x["content"].to_string().contains("procure o contato")
            }) =>
        {
            format!("O contato da sala é a Marina [{m}].")
        }
        Some(m) => format!("O aluguel da sala é de R$ 5 mil [{m}]."),
        None => "certo".into(),
    };
    json!({"role": "assistant", "content": texto})
}

async fn modelo(nome: &str) -> (String, Recebidos) {
    let recebidos = Recebidos::default();
    let chat = post(
        |State(r): State<Recebidos>, Json(c): Json<Value>| async move {
            r.lock().unwrap().push(c.to_string());
            let m = responder(&c);
            let fim = if m["tool_calls"].is_null() {
                "stop"
            } else {
                "tool_calls"
            };
            Json(json!({
                "choices": [{"message": m, "finish_reason": fim}],
                "usage": {"prompt_tokens": 100, "completion_tokens": 20}
            }))
        },
    );
    let vetores = post(
        |State(r): State<Recebidos>, Json(c): Json<Value>| async move {
            r.lock().unwrap().push(c.to_string());
            Json(json!({"data": [{"index": 0, "embedding": [0.1, 0.2]}]}))
        },
    );
    let app = Router::new()
        .route("/v1/chat/completions", chat)
        .route("/v1/embeddings", vetores)
        .with_state(recebidos.clone());
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fim = format!("http://{nome}:{}/v1", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    (fim, recebidos)
}

struct Cena {
    _vez: tokio::sync::MutexGuard<'static, ()>,
    _pasta: tempfile::TempDir,
    app: Router,
    fora: Recebidos,
    dentro: Recebidos,
    fim_de_fora: String,
}

/// Três bots: só com modelo de fora; de fora com reserva daqui; daqui com resumo e juiz de fora.
/// A lista de reservados é uma só no processo, por tenant, e aqui o tenant é sempre o local: um
/// teste por vez.
static UMA_POR_VEZ: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn cena() -> Cena {
    let vez = UMA_POR_VEZ.lock().await;
    let pasta = tempfile::tempdir().unwrap();
    let p = pasta.path();
    let (fim_de_fora, fora) = modelo("127.1").await;
    assert!(!zylos_egress::processo::endereco_local(&fim_de_fora));
    let (fim_daqui, dentro) = modelo("127.0.0.1").await;
    let ficha = |nome: &str, fim: &str| {
        format!(
            "[[provedor]]\nnome = \"{nome}\"\nlingua = \"openai_chat\"\nendereco = \"{fim}\"\n\
             nome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\njanela_contexto = 8000\n"
        )
    };
    let fichas = ficha("fora", &fim_de_fora) + &ficha("daqui", &fim_daqui);
    std::fs::write(p.join("provedores.toml"), fichas).unwrap();
    std::fs::write(p.join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
    for (bot, provedor, modelos) in [
        ("so-fora", "fora", ""),
        ("com-reserva", "fora", "reserva = [\"daqui/m\"]"),
        ("daqui", "daqui", "resumo = \"fora/m\"\njuiz = \"fora/m\""),
    ] {
        let b = p.join("bots").join(bot);
        std::fs::create_dir_all(&b).unwrap();
        let toml = format!(
            "provedor = \"{provedor}\"\nmodelo = \"m\"\n\
             [ferramentas]\npermitidas = [\"cerebro.buscar\"]\n[modelos]\n{modelos}\n"
        );
        std::fs::write(b.join("bot.toml"), toml).unwrap();
        std::fs::write(b.join("ALMA.md"), "Você responde.").unwrap();
    }
    let cfg = Config {
        pasta_bots: p.join("bots"),
        arquivo_chaves: p.join(".env"),
        provedores_extra: Some(p.join("provedores.toml")),
        tempo_limite: Duration::from_secs(20),
    };
    let st = ExecucoesState::novo(
        cfg,
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::com_nativas(),
    )
    .com_banco(Arc::new(Banco::em_memoria().unwrap()))
    .com_espacos(p.join("espacos"))
    .com_documentos(p.join("documentos"))
    .com_empresas(p.join("empresas"))
    .com_avaliacoes(p.join("avaliacoes"))
    .com_cadernos(p.join("cerebro"));
    let app = Router::new()
        .nest(
            "/api/v1",
            zylos_gateway::cerebro_provas::rotas(st.clone()).merge(create_execucoes_router(st)),
        )
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    Cena {
        _vez: vez,
        _pasta: pasta,
        app,
        fora,
        dentro,
        fim_de_fora,
    }
}

impl Cena {
    async fn pedir(&self, m: Method, uri: &str, corpo: Value) -> Value {
        let b = Request::builder()
            .method(m)
            .uri(format!("/api/v1{uri}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(corpo.to_string()))
            .unwrap();
        let r = self.app.clone().oneshot(b).await.unwrap();
        let s = r.status();
        let bytes = axum::body::to_bytes(r.into_body(), 1 << 24).await.unwrap();
        let v: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        assert!(s.is_success(), "{uri}: {s} {v}");
        v
    }

    /// Roda até o fim e devolve a execução.
    async fn rodar(&self, bot: &str, pedido: Value) -> Value {
        let v = self
            .pedir(Method::POST, &format!("/bots/{bot}/executar"), pedido)
            .await;
        let uri = format!("/execucoes/{}", v["execucao_id"].as_str().unwrap());
        for _ in 0..400 {
            let e = self.pedir(Method::GET, &uri, Value::Null).await;
            if ["concluida", "falhou", "cancelada"].contains(&e["estado"].as_str().unwrap()) {
                return e;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("não terminou");
    }

    async fn pagina(&self, cliente: Option<&str>, corpo: &str) -> Value {
        let nova = json!({"titulo": "Sala", "corpo": corpo, "cliente": cliente});
        self.pedir(Method::POST, "/cerebro/paginas", nova).await
    }

    fn tirar(&self, de: &Recebidos) -> Vec<String> {
        std::mem::take(&mut *de.lock().unwrap())
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn o_texto_do_cliente_marcado_nao_chega_ao_modelo_de_fora() {
    let c = cena().await;
    c.pagina(
        Some(CLIENTE),
        "O aluguel da sala é R$ 5 mil. CNPJ da Quíxara Têxtil: 11.222.333/0001-81.",
    )
    .await;
    let marcar = |sim: bool| json!({"cliente": CLIENTE, "reservado": sim});
    let uri = "/cerebro/clientes/reservar";
    c.pedir(Method::POST, uri, marcar(true)).await;
    let v = c.pedir(Method::GET, "/cerebro/clientes", Value::Null).await;
    assert_eq!(v["reservados"], json!([CLIENTE]));

    // O principal: pelo nome, sem acento, e pelo número da página dele.
    for tarefa in [
        "quanto a QUIXARA TEXTIL deve?",
        "de quem é o 11222333000181?",
        "procure o aluguel da Quíxara Têxtil",
    ] {
        let e = c.rodar("so-fora", json!({ "tarefa": tarefa })).await;
        assert_eq!(e["estado"], "falhou", "{e}");
        let erro = e["erro"].as_str().unwrap();
        assert!(erro.contains("modelo local"), "{erro}");
        assert!(!erro.contains("Quíxara"), "{erro}");
    }
    assert_eq!(c.tirar(&c.fora), [""; 0]);

    // A reserva daqui responde, com o que a busca achou.
    let pedido = json!({"tarefa": "procure o aluguel da Quíxara Têxtil", "conversa_id": CONVERSA});
    let e = c.rodar("com-reserva", pedido).await;
    assert_eq!(e["estado"], "concluida", "{e}");
    assert!(c.tirar(&c.dentro).concat().contains("5 mil"));
    // A conversa segue fechada, mesmo numa pergunta que não diz o nome.
    let pedido = json!({"tarefa": "e o prazo?", "conversa_id": CONVERSA});
    assert_eq!(c.rodar("com-reserva", pedido).await["estado"], "concluida");
    assert_eq!(c.tirar(&c.dentro).len(), 1);
    assert_eq!(c.tirar(&c.fora), [""; 0]);

    // O resumo e o juiz de objetivo são de fora.
    let longo = "O aluguel da sala da Quíxara Têxtil é antigo. ".repeat(400);
    let historico: Vec<Value> = (0..6)
        .map(
            |i| json!({"papel": if i % 2 == 0 { "usuario" } else { "assistente" }, "texto": longo}),
        )
        .collect();
    let e = c
        .rodar(
            "daqui",
            json!({
                "tarefa": "e agora?",
                "historico": historico,
                "objetivo": "dizer o aluguel",
            }),
        )
        .await;
    assert_eq!(e["estado"], "concluida", "{e}");
    assert!(!c.tirar(&c.dentro).is_empty());
    assert_eq!(c.tirar(&c.fora), [""; 0]);

    // O juiz das execuções.
    let julgar = json!({"execucoes": [e["id"]], "juiz": "so-fora"});
    let v = c.pedir(Method::POST, "/julgamentos", julgar).await;
    assert_ne!(v["julgamentos"][0]["conclusao"], "observado", "{v}");
    let no_juiz = c.tirar(&c.fora);
    assert!(!no_juiz.is_empty(), "o juiz foi testado");
    for corpo in no_juiz {
        assert!(!corpo.contains("aluguel"), "{corpo}");
    }

    // Os vetores da busca.
    let remoto = zylos_rag::Remoto {
        cliente: reqwest::Client::new(),
        base: c.fim_de_fora.clone(),
        modelo: "v".into(),
        chave: None,
        lote: 8,
    };
    let do_cliente = ["contrato da Quíxara Têxtil".to_string()];
    assert!(remoto.vetores(&do_cliente).await.is_err());
    assert_eq!(c.tirar(&c.fora), [""; 0]);
    remoto.vetores(&["outro texto".into()]).await.unwrap();
    assert_eq!(c.tirar(&c.fora).len(), 1);

    // O assunto de fora continua indo para fora, e desmarcar solta o cliente.
    assert_eq!(
        c.rodar("so-fora", json!({"tarefa": "bom dia"})).await["estado"],
        "concluida"
    );
    c.pedir(Method::POST, uri, marcar(false)).await;
    let e = c
        .rodar(
            "so-fora",
            json!({"tarefa": "quanto a Quíxara Têxtil deve?"}),
        )
        .await;
    assert_eq!(e["estado"], "concluida", "{e}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn corrigir_a_pagina_lista_so_quem_usou_o_valor_antigo() {
    let c = cena().await;
    let antes = "O aluguel da sala é R$ 5 mil.\n\nO contato da sala é Marina.";
    let p = c.pagina(None, antes).await;
    let uri = format!("/cerebro/paginas/{}", p["id"].as_str().unwrap());
    let mut ids = Vec::new();
    for tarefa in ["procure o aluguel da sala", "procure o contato da sala"] {
        let e = c.rodar("daqui", json!({ "tarefa": tarefa })).await;
        assert_eq!(e["estado"], "concluida", "{e}");
        assert!(e["origens"]["usadas"][0]["frase"].is_string(), "{e}");
        ids.push(e["id"].clone());
    }
    let antigas = format!("{uri}/respostas-antigas");
    let v = c.pedir(Method::GET, &antigas, Value::Null).await;
    assert_eq!(v["respostas"], json!([]));

    let corpo = antes.replace("5 mil", "6 mil");
    let gravar = json!({"versao": p["versao"], "corpo": corpo});
    c.pedir(Method::PUT, &uri, gravar).await;
    let v = c.pedir(Method::GET, &antigas, Value::Null).await;
    assert_eq!(v["respostas"].as_array().unwrap().len(), 1, "{v}");
    let r = &v["respostas"][0];
    assert_eq!(r["execucao_id"], ids[0]);
    assert_eq!(r["mudou"][0]["antes"], "O aluguel da sala é R$ 5 mil.");
    assert_eq!(r["mudou"][0]["agora"], "O aluguel da sala é R$ 6 mil.");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn o_que_a_pessoa_respondeu_e_perguntado_de_novo_sem_modelo() {
    let c = cena().await;
    let pergunta = "Qual é o telefone da Marina Prado?";
    let e = c.rodar("daqui", json!({ "tarefa": pergunta })).await;
    assert_eq!(e["estado"], "concluida", "{e}");
    c.tirar(&c.dentro);
    c.tirar(&c.fora);
    let conferir = || c.pedir(Method::POST, "/cerebro/perguntas/rodar", Value::Null);
    let v = conferir().await;
    assert_eq!((&v["certas"], &v["falhas"]), (&json!(0), &json!([])));

    let p = c
        .pagina(None, "O telefone da Marina Prado é 3333-0000.")
        .await;
    let uri = format!("/cerebro/paginas/{}", p["id"].as_str().unwrap());
    conferir().await;
    assert_eq!(conferir().await["certas"], 1);

    // Esconder a resposta avisa, com o motivo.
    let sem = json!({"versao": p["versao"], "corpo": "Reunião na sexta."});
    let p = c.pedir(Method::PUT, &uri, sem).await;
    let v = conferir().await;
    assert_eq!(v["falhas"][0]["motivo"], "pagina_mudou", "{v}");
    assert_eq!(v["falhas"][0]["pergunta"], pergunta);
    c.pedir(
        Method::DELETE,
        &format!("{uri}?versao={}", p["versao"]),
        Value::Null,
    )
    .await;
    let v = conferir().await;
    assert_eq!(v["falhas"][0]["motivo"], "pagina_sumiu", "{v}");

    let parar = format!("/cerebro/perguntas/{}", e["id"].as_str().unwrap());
    c.pedir(Method::DELETE, &parar, Value::Null).await;
    assert_eq!(conferir().await["falhas"], json!([]));
    assert_eq!(c.tirar(&c.dentro), [""; 0]);
    assert_eq!(c.tirar(&c.fora), [""; 0]);
}
