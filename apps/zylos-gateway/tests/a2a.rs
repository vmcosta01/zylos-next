//! A2A 1.0 de ponta a ponta, zylos → zylos (F27 27.17 a 27.19): o gateway expõe bots como
//! agentes A2A numa porta de verdade; o cliente do `zylos-a2a` e a ferramenta `agente.a2a`
//! falam com ele.
//!
//! Binário próprio: liga `ZYLOS_A2A_BOTS` no processo.

#![allow(
    unsafe_code,
    reason = "set_var no processo deste binário, que tem um teste só"
)]

use std::sync::Arc;
use std::time::Duration;

use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use zylos_a2a::cliente::{ClienteA2a, ErroCliente};
use zylos_a2a::{EstadoTarefa, ItemFluxo, Mensagem, Papel, PedidoEnvio, RespostaEnvio};
use zylos_ferramentas::{Contexto, Ferramenta, Progresso, Registro};
use zylos_gateway::execucoes_api::ExecucoesState;
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

/// O resultado da ferramenta sem a linha do recibo (F35.1), como o modelo falso o repete.
fn sem_recibo(t: &str) -> &str {
    t.split("\nrecibo zylos: ").next().unwrap_or(t)
}

/// Provedor falso: `/v1` pede a calculadora e responde "Dá <resultado>."; `/pergunta` pede
/// `humano.perguntar` e depois repete a resposta.
async fn subir_provedor() -> String {
    let app = Router::new()
        .route(
            "/v1/chat/completions",
            post(|Json(c): Json<Value>| async move {
                let ultima = c["messages"].as_array().unwrap().last().unwrap().clone();
                if ultima["role"] == "tool" {
                    return Json(json!({"choices": [{"message": {"content": format!("Dá {}.", sem_recibo(ultima["content"].as_str().unwrap()))}, "finish_reason": "stop"}]}));
                }
                Json(json!({"choices": [{"message": {"content": null, "tool_calls": [{"id": "c1", "type": "function",
                    "function": {"name": "matematica__calcular", "arguments": "{\"expressao\":\"(17*23)+sqrt(144)\"}"}}]},
                    "finish_reason": "tool_calls"}]}))
            }),
        )
        .route(
            "/pergunta/chat/completions",
            post(|Json(c): Json<Value>| async move {
                let ultima = c["messages"].as_array().unwrap().last().unwrap().clone();
                if ultima["role"] == "tool" {
                    return Json(json!({"choices": [{"message": {"content": format!("Você disse: {}", ultima["content"].as_str().unwrap())}, "finish_reason": "stop"}]}));
                }
                Json(json!({"choices": [{"message": {"content": null, "tool_calls": [{"id": "p1", "type": "function",
                    "function": {"name": "humano__perguntar", "arguments": "{\"pergunta\":\"Qual cor?\"}"}}]},
                    "finish_reason": "tool_calls"}]}))
            }),
        );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

async fn subir_gateway(d: &std::path::Path) -> String {
    let prov = subir_provedor().await;
    std::fs::write(
        d.join("provedores.toml"),
        format!(
            "[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{prov}/v1\"\nnome_chave = \"K\"\nsuporta_ferramentas = true\n\n\
             [[provedor]]\nnome = \"pergunta\"\nlingua = \"openai_chat\"\nendereco = \"{prov}/pergunta\"\nnome_chave = \"K\"\nsuporta_ferramentas = true\n"
        ),
    )
    .unwrap();
    std::fs::write(d.join(".env"), "K=sk-falsa\n").unwrap();
    for (nome, toml) in [
        ("calc", "provedor = \"falso\"\nmodelo = \"m\"\nnome_exibicao = \"Calculadora\"\n\n[ferramentas]\npermitidas = [\"matematica.*\"]\n"),
        ("curioso", "provedor = \"pergunta\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"humano.*\"]\n"),
        ("cuidadoso", "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"matematica.*\"]\n\n[aprovacao]\nsempre = [\"matematica.calcular\"]\n"),
        ("escondido", "provedor = \"falso\"\nmodelo = \"m\"\n"),
    ] {
        let b = d.join("bots").join(nome);
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("bot.toml"), toml).unwrap();
        std::fs::write(b.join("ALMA.md"), "SEGREDO-DA-ALMA").unwrap();
    }
    let cfg = Config {
        pasta_bots: d.join("bots"),
        arquivo_chaves: d.join(".env"),
        provedores_extra: Some(d.join("provedores.toml")),
        tempo_limite: Duration::from_secs(60),
    };
    let st = ExecucoesState::novo(
        cfg,
        Precos::de_json(r#"{"modelos": {}}"#).unwrap(),
        Registro::com_nativas(),
    )
    .com_espacos(d.join("espacos"));
    let app = Router::new()
        .merge(zylos_gateway::a2a_api::create_a2a_raiz(st.clone()))
        .nest(
            "/api/v1",
            zylos_gateway::execucoes_api::create_execucoes_router(st.clone())
                .merge(zylos_gateway::a2a_api::create_a2a_router(st)),
        )
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

fn pedido(texto: &str) -> PedidoEnvio {
    PedidoEnvio {
        message: Mensagem::nova(Papel::Usuario, texto),
        ..Default::default()
    }
}

async fn rpc(url: &str, metodo: &str, params: Value) -> Value {
    reqwest::Client::new()
        .post(url)
        .json(&json!({"jsonrpc": "2.0", "id": 7, "method": metodo, "params": params}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap()
}

#[tokio::test]
async fn zylos_fala_a2a_com_zylos() {
    // SAFETY: único teste deste binário.
    unsafe { std::env::set_var("ZYLOS_A2A_BOTS", "calc,curioso,cuidadoso") };
    let d = tempfile::tempdir().unwrap();
    let base = subir_gateway(d.path()).await;
    let http = reqwest::Client::new();

    // Cartões: o da raiz é o primeiro bot exposto; bot fora da lista não tem cartão.
    let raiz: Value = http
        .get(format!("{base}/.well-known/agent-card.json"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(zylos_a2a::faltando_no_cartao(&raiz).is_empty(), "{raiz}");
    assert_eq!(raiz["name"], "Calculadora");
    assert_eq!(
        raiz["supportedInterfaces"][0]["url"],
        format!("{base}/api/v1/a2a/calc")
    );
    assert_eq!(raiz["supportedInterfaces"][0]["protocolVersion"], "1.0");
    assert!(
        !raiz.to_string().contains("SEGREDO-DA-ALMA"),
        "a ALMA vazou no cartão"
    );
    let fora = http
        .get(format!(
            "{base}/api/v1/a2a/escondido/.well-known/agent-card.json"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(fora.status(), 404);
    let r = rpc(
        &format!("{base}/api/v1/a2a/escondido"),
        "SendMessage",
        json!(pedido("oi")),
    )
    .await;
    assert_eq!(r["error"]["code"], -32601, "{r}");

    // SendMessage bloqueante: a tarefa volta concluída, com a resposta no artefato.
    let calc = ClienteA2a::descobrir(
        &format!("{base}/api/v1/a2a/calc"),
        None,
        Duration::from_secs(30),
    )
    .await
    .unwrap();
    let RespostaEnvio::Task(t) = calc
        .enviar(&pedido("Quanto é (17*23)+sqrt(144)?"))
        .await
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(t.status.state, EstadoTarefa::Concluida, "{t:?}");
    assert_eq!(t.texto(), "Dá 403.");
    assert_eq!(
        calc.obter(&t.id).await.unwrap().status.state,
        EstadoTarefa::Concluida
    );
    assert!(matches!(calc.cancelar(&t.id).await, Err(ErroCliente::Rpc(e)) if e.code == -32002));
    assert!(matches!(calc.obter("nao-existe").await, Err(ErroCliente::Rpc(e)) if e.code == -32001));
    let lista = rpc(
        &format!("{base}/api/v1/a2a/calc"),
        "ListTasks",
        json!({"contextId": t.context_id}),
    )
    .await;
    assert_eq!(lista["result"]["tasks"][0]["id"], t.id.as_str(), "{lista}");
    // Um agente de fora não se passa pela conversa da tela (que vê toda a memória).
    let r = rpc(
        &format!("{base}/api/v1/a2a/calc"),
        "SendMessage",
        json!({"message": {"messageId": "m-tela", "contextId": "tela:x", "role": "ROLE_USER",
                           "parts": [{"text": "oi"}]}}),
    )
    .await;
    assert_eq!(r["error"]["code"], -32602, "{r}");
    let r = rpc(
        &format!("{base}/api/v1/a2a/calc"),
        "GetExtendedAgentCard",
        json!({}),
    )
    .await;
    assert_eq!(r["error"]["code"], -32007);
    let r = rpc(
        &format!("{base}/api/v1/a2a/calc"),
        "tasks/get",
        json!({"id": t.id}),
    )
    .await;
    assert_eq!(r["error"]["code"], -32601, "nomes da 0.3 não valem na 1.0");
    let r: Value = reqwest::Client::new()
        .post(format!("{base}/api/v1/a2a/calc"))
        .header("A2A-Version", "0.3")
        .json(&json!({"jsonrpc": "2.0", "id": 8, "method": "GetTask", "params": {"id": t.id}}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(r["error"]["code"], -32009, "{r}");
    assert_eq!(r["id"], 8);

    // SendStreamingMessage: a tarefa, a ferramenta usada, o artefato e o fim.
    let mut itens = Vec::new();
    let r = calc
        .enviar_fluxo(&pedido("de novo"), |i| itens.push(i.clone()))
        .await
        .unwrap();
    let RespostaEnvio::Task(t) = r else { panic!() };
    assert_eq!(t.status.state, EstadoTarefa::Concluida);
    assert_eq!(t.texto(), "Dá 403.");
    assert!(
        matches!(itens.first(), Some(ItemFluxo::Task(_))),
        "{itens:?}"
    );
    assert!(
        itens.iter().any(|i| matches!(i, ItemFluxo::StatusUpdate(s)
        if s.status.message.as_ref().is_some_and(|m| m.texto() == "Usou matematica.calcular"))),
        "{itens:?}"
    );
    assert!(
        matches!(itens.last(), Some(ItemFluxo::StatusUpdate(s)) if s.status.state == EstadoTarefa::Concluida)
    );

    // INPUT_REQUIRED ↔ humano.perguntar: a próxima mensagem com o taskId é a resposta.
    let cur = ClienteA2a::descobrir(
        &format!("{base}/api/v1/a2a/curioso"),
        None,
        Duration::from_secs(30),
    )
    .await
    .unwrap();
    let RespostaEnvio::Task(t) = cur.enviar(&pedido("me pergunte algo")).await.unwrap() else {
        panic!()
    };
    assert_eq!(t.status.state, EstadoTarefa::PedeEntrada);
    assert_eq!(t.texto(), "Qual cor?");
    let mut resp = pedido("azul");
    resp.message.task_id = Some(t.id.clone());
    let RespostaEnvio::Task(t2) = cur.enviar(&resp).await.unwrap() else {
        panic!()
    };
    assert_eq!(t2.id, t.id);
    assert_eq!(t2.status.state, EstadoTarefa::Concluida, "{t2:?}");
    assert!(t2.texto().contains("azul"), "{t2:?}");

    // Aprovação → AUTH_REQUIRED: quem aprova é a caixa do zylos, não o agente remoto.
    let cui = ClienteA2a::descobrir(
        &format!("{base}/api/v1/a2a/cuidadoso"),
        None,
        Duration::from_secs(30),
    )
    .await
    .unwrap();
    let RespostaEnvio::Task(t) = cui.enviar(&pedido("conta")).await.unwrap() else {
        panic!()
    };
    assert_eq!(t.status.state, EstadoTarefa::PedeAutorizacao);
    assert!(
        t.texto().contains("matematica.calcular") && t.texto().contains("caixa"),
        "{t:?}"
    );
    let mut tenta = pedido("aprovado!");
    tenta.message.task_id = Some(t.id.clone());
    assert!(matches!(cui.enviar(&tenta).await, Err(ErroCliente::Rpc(e)) if e.code == -32004));
    let c = cui.cancelar(&t.id).await.unwrap();
    assert_eq!(c.status.state, EstadoTarefa::Cancelada);

    // A ferramenta agente.a2a de um zylos chamando outro, com progresso ao vivo (27.19).
    // Sem liberar a rede interna, a URL de loopback vinda do modelo é barrada (SSRF).
    let fechado = zylos_ferramentas::a2a::AgenteA2a::generico(Arc::new(|_| None));
    let e = fechado
        .executar(
            json!({"url": format!("{base}/api/v1/a2a/calc"), "tarefa": "oi"}),
            &Contexto::default(),
        )
        .await
        .unwrap_err();
    assert!(e.to_string().contains("SSRF"), "{e}");
    let amb: zylos_ferramentas::a2a::Ambiente =
        Arc::new(|k| (k == "ZYLOS_WEB_PERMITIR_PRIVADOS").then(|| "1".to_string()));
    let f = zylos_ferramentas::a2a::AgenteA2a::generico(amb);
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let ctx = Contexto {
        progresso: Some(Progresso(tx)),
        ..Default::default()
    };
    let s = f
        .executar(json!({"url": format!("{base}/api/v1/a2a/calc"), "tarefa": "Quanto é (17*23)+sqrt(144)?"}), &ctx)
        .await
        .unwrap();
    drop(ctx);
    let mut avisos = Vec::new();
    while let Some(a) = rx.recv().await {
        avisos.push(a);
    }
    let texto = format!("{:?}", s.partes);
    assert!(
        texto.contains("concluída") && texto.contains("Dá 403."),
        "{texto}"
    );
    assert!(
        avisos
            .iter()
            .any(|a| a.contains("Usou matematica.calcular")),
        "{avisos:?}"
    );
    assert!(
        avisos
            .iter()
            .any(|a| a.starts_with("falando com Calculadora")),
        "{avisos:?}"
    );
    assert_eq!(s.dados.unwrap()["estado"], "TASK_STATE_COMPLETED");
}
