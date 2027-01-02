//! `POST /api/v1/bots/:nome/perguntar` contra um provedor falso nesta máquina.

use std::time::Duration;

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_gateway::bots_api::create_bots_router_with_precos;
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

const CHAVE: &str = "sk-falsa-gateway-42";

async fn subir_falso() -> String {
    let app = Router::new()
        .route(
            "/v1/chat/completions",
            post(|Json(c): Json<Value>| async move {
                let sys = c["messages"][0]["content"]
                    .as_str()
                    .unwrap_or("")
                    .to_string();
                Json(json!({
                    "choices": [{"message": {"content": format!("[{sys}] ok")}}],
                    "usage": {"prompt_tokens": 10, "completion_tokens": 5, "total_tokens": 15}
                }))
            }),
        )
        .route(
            "/v1/models",
            axum::routing::get(|| async { Json(json!({"data": [{"id": "m-2"}, {"id": "m-1"}]})) }),
        )
        .route(
            "/recusa/chat/completions",
            post(|| async { (StatusCode::UNAUTHORIZED, format!("bad key {CHAVE}")) }),
        )
        .route(
            "/lento/chat/completions",
            post(|| async {
                tokio::time::sleep(Duration::from_secs(5)).await;
                Json(json!({}))
            }),
        );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

async fn roteador() -> (tempfile::TempDir, Router) {
    roteador_com_bus(None).await
}

async fn roteador_com_bus(bus: Option<zylos_live_comm::EventBus>) -> (tempfile::TempDir, Router) {
    roteador_completo(bus, Precos::default()).await
}

async fn roteador_completo(
    bus: Option<zylos_live_comm::EventBus>,
    precos: Precos,
) -> (tempfile::TempDir, Router) {
    let end = subir_falso().await;
    let d = tempfile::tempdir().unwrap();
    let ficha = |nome: &str, caminho: &str, chave: &str| {
        format!("[[provedor]]\nnome = \"{nome}\"\nlingua = \"openai_chat\"\nendereco = \"{end}/{caminho}\"\nnome_chave = \"{chave}\"\nsuporta_ferramentas = true\n")
    };
    std::fs::write(
        d.path().join("provedores.toml"),
        [
            ficha("falso", "v1", "FALSA_KEY"),
            ficha("recusa", "recusa", "FALSA_KEY"),
            ficha("lento", "lento", "FALSA_KEY"),
            ficha("sem", "v1", "SEM_KEY"),
        ]
        .join("\n"),
    )
    .unwrap();
    std::fs::write(d.path().join(".env"), format!("FALSA_KEY={CHAVE}\n")).unwrap();
    for (nome, prov, modelo) in [
        ("vigia", "falso", Some("m")),
        ("recusado", "recusa", Some("m")),
        ("lerdo", "lento", Some("m")),
        ("sem-chave", "sem", Some("m")),
        ("sem-modelo", "falso", None),
    ] {
        let b = d.path().join("bots").join(nome);
        std::fs::create_dir_all(&b).unwrap();
        let m = modelo
            .map(|m| format!("modelo = \"{m}\"\n"))
            .unwrap_or_default();
        let m = if nome == "vigia" {
            format!("{m}nome_exibicao = \"Vigia da Noite\"\n")
        } else {
            m
        };
        std::fs::write(b.join("bot.toml"), format!("provedor = \"{prov}\"\n{m}")).unwrap();
        std::fs::write(b.join("ALMA.md"), format!("Sou o {nome}")).unwrap();
    }
    let cfg = Config {
        pasta_bots: d.path().join("bots"),
        arquivo_chaves: d.path().join(".env"),
        provedores_extra: Some(d.path().join("provedores.toml")),
        tempo_limite: Duration::from_secs(1),
    };
    (
        d,
        Router::new()
            .nest("/api/v1", create_bots_router_with_precos(cfg, bus, precos))
            .layer(axum::middleware::from_fn(
                zylos_gateway::identidade::modo_local,
            )),
    )
}

async fn perguntar(app: &Router, nome: &str, corpo: &str) -> (StatusCode, String, Value) {
    let req = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/bots/{nome}/perguntar"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(corpo.to_string()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let st = resp.status();
    let tipo = resp
        .headers()
        .get(header::CONTENT_TYPE)
        .map(|v| v.to_str().unwrap().to_string())
        .unwrap_or_default();
    let bytes = axum::body::to_bytes(resp.into_body(), 1 << 20)
        .await
        .unwrap();
    let txt = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(!txt.contains(CHAVE), "a chave vazou na resposta: {txt}");
    (
        st,
        tipo,
        serde_json::from_str(&txt).unwrap_or(json!({"cru": txt})),
    )
}

async fn pegar(app: &Router, uri: &str) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(Method::GET)
        .uri(uri)
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let st = resp.status();
    let bytes = axum::body::to_bytes(resp.into_body(), 1 << 20)
        .await
        .unwrap();
    let txt = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(!txt.contains(CHAVE), "a chave vazou: {txt}");
    (st, serde_json::from_str(&txt).unwrap())
}

/// C13: a persona nova fica em prova até o terceiro 👍; bot sem a marca nunca aparece assim.
#[tokio::test]
async fn persona_nova_fica_em_prova_ate_tres_aprovacoes() {
    use zylos_gateway::correcoes_chat::NovaAvaliacao;
    use zylos_gateway::{identidade::Identidade, prova, threads_api::ThreadsStore};
    let (d, app) = roteador().await;
    let threads = ThreadsStore::open(":memory:").unwrap();
    let app = app.layer(axum::Extension(threads.clone()));
    prova::comecar(&d.path().join("bots"), "vigia");
    let eu = Identidade::local();
    let conversa = threads.create(&eu, "Prazos", "vigia").unwrap().id;
    for falta in (0..=3u32).rev() {
        let (_, v) = pegar(&app, "/api/v1/bots").await;
        for b in v["bots"].as_array().unwrap() {
            let esperado = if b["nome"] == "vigia" && falta > 0 {
                json!({"aprovacoes": 3 - falta, "faltam": falta})
            } else {
                Value::Null
            };
            assert_eq!(b["em_prova"], esperado, "{b}");
        }
        let n = 3 - falta as usize;
        threads
            .add_message(&eu, &conversa, "user", "e agora?")
            .unwrap();
        threads
            .add_message(&eu, &conversa, "assistant", "assim")
            .unwrap();
        let nova = NovaAvaliacao {
            posicao: 2 * n + 1,
            resposta: "assim".into(),
            gostou: Some(true),
            corrigida: None,
        };
        threads.avaliar(&eu, &conversa, &nova).unwrap();
    }
}

#[tokio::test]
async fn lista_bots_sem_alma() {
    let (_d, app) = roteador().await;
    let (st, v) = pegar(&app, "/api/v1/bots").await;
    assert_eq!(st, StatusCode::OK);
    let lista = v["bots"].as_array().unwrap();
    let nomes: Vec<_> = lista.iter().map(|b| b["nome"].as_str().unwrap()).collect();
    assert_eq!(
        nomes,
        ["lerdo", "recusado", "sem-chave", "sem-modelo", "vigia"]
    );
    let vigia = lista.iter().find(|b| b["nome"] == "vigia").unwrap();
    assert_eq!(vigia["provedor"], "falso");
    assert_eq!(vigia["modelo"], "m");
    assert_eq!(vigia["problema"], Value::Null);
    assert_eq!(vigia["nome_exibicao"], "Vigia da Noite");
    let lerdo = lista.iter().find(|b| b["nome"] == "lerdo").unwrap();
    assert_eq!(lerdo["nome_exibicao"], Value::Null);
    assert!(
        !v.to_string().contains("Sou o"),
        "a ALMA.md não pode sair na lista"
    );
}

/// F49.20: cada bot da lista tem um robô só dele, que o dono troca e pode devolver.
#[tokio::test]
async fn cada_bot_tem_um_robo_que_pode_ser_trocado() {
    let (_d, app) = roteador().await;
    let robos = || async {
        let (_, v) = pegar(&app, "/api/v1/bots").await;
        let l = v["bots"].as_array().unwrap().clone();
        l.into_iter().map(|b| b["robo"].clone()).collect::<Vec<_>>()
    };
    let antes = robos().await;
    let unicos: std::collections::HashSet<_> = antes.iter().map(Value::to_string).collect();
    assert_eq!(unicos.len(), antes.len(), "{antes:?}");

    let meu = json!({ "forma": "gota", "cor": "azul" });
    let url = "/api/v1/bots/vigia/robo";
    let (st, v) = trocar(&app, url, meu.clone()).await;
    assert_eq!((st, &v["robo"]), (StatusCode::OK, &meu));
    assert_eq!(robos().await.last(), Some(&meu));

    for (url, corpo, espera) in [
        (
            url,
            json!({ "forma": "gota" }),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            url,
            json!({ "forma": "dragao", "cor": "azul" }),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        ("/api/v1/bots/nao-existe/robo", meu, StatusCode::NOT_FOUND),
    ] {
        assert_eq!(trocar(&app, url, corpo).await.0, espera, "{url}");
    }

    assert_eq!(trocar(&app, url, json!({})).await.0, StatusCode::OK);
    assert_eq!(robos().await, antes);
}

#[tokio::test]
async fn cada_bot_tem_uma_voz_que_pode_ser_trocada() {
    let (_d, app) = roteador().await;
    let voz = || async {
        let (_, v) = pegar(&app, "/api/v1/bots").await;
        v["bots"].as_array().unwrap().last().unwrap()["voz"].clone()
    };
    assert_eq!(voz().await, "faber");
    for (bot, id, espera) in [
        ("vigia", "grace", StatusCode::OK),
        ("vigia", "ninguem", StatusCode::UNPROCESSABLE_ENTITY),
        ("nao-existe", "grace", StatusCode::NOT_FOUND),
    ] {
        let url = format!("/api/v1/bots/{bot}/voz");
        let (st, _) = trocar(&app, &url, json!({ "voz": id })).await;
        assert_eq!(st, espera, "{bot} {id}");
    }
    assert_eq!(voz().await, "grace");
}

#[tokio::test]
async fn estado_do_bot_acompanha_a_pergunta_em_andamento() {
    let (_d, app) = roteador().await;
    let estado = |v: &Value, nome: &str| {
        v["bots"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["nome"] == nome)
            .unwrap()["estado"]
            .clone()
    };
    let (_, v) = pegar(&app, "/api/v1/bots").await;
    assert_eq!(estado(&v, "lerdo"), "ocioso");

    // O provedor "lento" demora 5 s e o tempo limite é 1 s: dá uma janela para ver o estado.
    let app2 = app.clone();
    let em_andamento =
        tokio::spawn(async move { perguntar(&app2, "lerdo", r#"{"pergunta":"oi"}"#).await });
    let mut visto = false;
    for _ in 0..40 {
        let (_, v) = pegar(&app, "/api/v1/bots").await;
        if estado(&v, "lerdo") == "trabalhando" {
            assert_eq!(estado(&v, "vigia"), "ocioso", "só o bot que pensa trabalha");
            visto = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(visto, "o bot lerdo nunca apareceu como trabalhando");

    em_andamento.await.unwrap();
    let (_, v) = pegar(&app, "/api/v1/bots").await;
    assert_eq!(
        estado(&v, "lerdo"),
        "ocioso",
        "terminou (com erro): volta a ocioso"
    );
}

#[tokio::test]
async fn lista_provedores_e_modelos() {
    let (_d, app) = roteador().await;
    let (st, v) = pegar(&app, "/api/v1/provedores").await;
    assert_eq!(st, StatusCode::OK);
    let lista = v["provedores"].as_array().unwrap();
    let achar = |n: &str| lista.iter().find(|p| p["nome"] == n).unwrap().clone();
    assert_eq!(achar("falso")["chave_pronta"], true);
    assert_eq!(achar("sem")["chave_pronta"], false);
    assert!(achar("sem")["problema_da_chave"]
        .as_str()
        .unwrap()
        .contains("SEM_KEY"));
    assert_eq!(achar("anthropic")["lingua"], "anthropic_messages");

    let (st, v) = pegar(&app, "/api/v1/provedores/falso/modelos").await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["modelos"], json!(["m-1", "m-2"]));
    let (st, v) = pegar(&app, "/api/v1/provedores/nao-ha/modelos").await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    assert_eq!(v["type"], "https://zylos.dev/errors/provedor-inexistente");
    let (st, _) = pegar(&app, "/api/v1/provedores/sem/modelos").await;
    assert_eq!(st, StatusCode::FAILED_DEPENDENCY);
}

#[tokio::test]
async fn responde_200_com_personalidade() {
    let (_d, app) = roteador().await;
    let (st, _, v) = perguntar(&app, "vigia", r#"{"pergunta":"oi"}"#).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["resposta"], "[Sou o vigia] ok");
    assert_eq!(v["bot"], "vigia");
    assert_eq!(v["provedor"], "falso");
    assert_eq!(v["modelo"], "m");
    assert!(v["duracao_ms"].is_u64());
}

#[tokio::test]
async fn cada_erro_tem_seu_status_em_problem_json() {
    let (_d, app) = roteador().await;
    let casos = [
        (
            "ninguem",
            r#"{"pergunta":"oi"}"#,
            StatusCode::NOT_FOUND,
            "bot-inexistente",
        ),
        (
            "vigia",
            r#"{"pergunta":"  "}"#,
            StatusCode::UNPROCESSABLE_ENTITY,
            "pergunta-invalida",
        ),
        (
            "sem-modelo",
            r#"{"pergunta":"oi"}"#,
            StatusCode::UNPROCESSABLE_ENTITY,
            "bot-sem-modelo",
        ),
        (
            "sem-chave",
            r#"{"pergunta":"oi"}"#,
            StatusCode::FAILED_DEPENDENCY,
            "chave-faltando",
        ),
        (
            "recusado",
            r#"{"pergunta":"oi"}"#,
            StatusCode::BAD_GATEWAY,
            "provedor-recusou",
        ),
        (
            "lerdo",
            r#"{"pergunta":"oi"}"#,
            StatusCode::GATEWAY_TIMEOUT,
            "tempo-esgotado",
        ),
    ];
    for (nome, corpo, esperado, tipo) in casos {
        let (st, ct, v) = perguntar(&app, nome, corpo).await;
        assert_eq!(st, esperado, "{nome}: {v}");
        assert_eq!(ct, "application/problem+json", "{nome}");
        assert_eq!(
            v["type"],
            format!("https://zylos.dev/errors/{tipo}"),
            "{nome}"
        );
        assert_eq!(v["status"], esperado.as_u16(), "{nome}");
    }
    let (_, _, v) = perguntar(&app, "sem-chave", r#"{"pergunta":"oi"}"#).await;
    assert!(
        v["detail"].as_str().unwrap().contains("SEM_KEY"),
        "o detalhe cita o nome da chave: {v}"
    );
    let (_, _, v) = perguntar(&app, "recusado", r#"{"pergunta":"oi"}"#).await;
    assert!(v["detail"].as_str().unwrap().contains("bad key ***"), "{v}");
}

#[tokio::test]
async fn falha_do_provedor_avisa_o_cockpit_e_erro_de_entrada_nao() {
    use futures_util::StreamExt;
    use zylos_live_comm::{EventBus, ZylosEvent};

    let bus = EventBus::new(16, None);
    let mut rx = bus.subscribe_legacy();
    let (_d, app) = roteador_com_bus(Some(bus)).await;

    // Bot que não existe: erro do usuário, nenhum aviso.
    let (st, _, _) = perguntar(&app, "fantasma", r#"{"pergunta":"oi"}"#).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    // Provedor recusou a chave: falha do agente, vira AgentStateChanged.
    let (st, _, _) = perguntar(&app, "recusado", r#"{"pergunta":"oi"}"#).await;
    assert_eq!(st, StatusCode::BAD_GATEWAY);

    // Primeiro `running` (a pergunta começou), depois o `error`; nunca `idle` depois de falha.
    let env = tokio::time::timeout(Duration::from_secs(2), rx.next())
        .await
        .expect("running não chegou")
        .unwrap()
        .unwrap();
    match env.payload {
        ZylosEvent::AgentStateChanged(a) => {
            assert_eq!(a.agent_id, "recusado");
            assert_eq!(a.new_state, "running");
        }
        outro => panic!("evento inesperado: {outro:?}"),
    }
    let env = tokio::time::timeout(Duration::from_secs(2), rx.next())
        .await
        .expect("aviso não chegou")
        .unwrap()
        .unwrap();
    match env.payload {
        ZylosEvent::AgentStateChanged(a) => {
            assert_eq!(a.agent_id, "recusado");
            assert_eq!(a.new_state, "error");
            let motivo = a.reason.unwrap();
            assert_eq!(motivo, "O provedor recusou");
            assert!(!motivo.contains(CHAVE), "a chave vazou no aviso");
        }
        outro => panic!("evento inesperado: {outro:?}"),
    }
    // Nada mais: o bot inexistente não publicou nada e a falha não vira `idle`.
    assert!(tokio::time::timeout(Duration::from_millis(300), rx.next())
        .await
        .is_err());
}

#[tokio::test]
async fn pergunta_respondida_publica_running_e_depois_idle() {
    use futures_util::StreamExt;
    use zylos_live_comm::{EventBus, ZylosEvent};

    let bus = EventBus::new(16, None);
    let mut rx = bus.subscribe_legacy();
    let (_d, app) = roteador_com_bus(Some(bus)).await;

    let (st, _, _) = perguntar(&app, "vigia", r#"{"pergunta":"oi"}"#).await;
    assert_eq!(st, StatusCode::OK);

    let mut estados = Vec::new();
    for _ in 0..2 {
        let env = tokio::time::timeout(Duration::from_secs(2), rx.next())
            .await
            .expect("evento não chegou")
            .unwrap()
            .unwrap();
        match env.payload {
            ZylosEvent::AgentStateChanged(a) => {
                assert_eq!(a.agent_id, "vigia");
                estados.push((a.previous_state, a.new_state));
            }
            outro => panic!("evento inesperado: {outro:?}"),
        }
    }
    assert_eq!(
        estados,
        [
            ("idle".to_string(), "running".to_string()),
            ("running".to_string(), "idle".to_string())
        ]
    );
}

#[tokio::test]
async fn frota_conta_perguntas_falhas_e_latencia_de_verdade() {
    let (_d, app) = roteador().await;
    let (_, v) = pegar(&app, "/api/v1/fleet/metrics").await;
    let achar = |v: &Value, n: &str| {
        v["bots"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["bot_id"] == n)
            .cloned()
    };
    // Antes de qualquer pergunta: contadores em zero e taxa/latência nulas (não 0%).
    let vigia = achar(&v, "vigia").unwrap();
    assert_eq!(vigia["total_actions"], 0);
    assert_eq!(vigia["success_rate_pct"], Value::Null);
    assert_eq!(vigia["avg_response_ms"], Value::Null);
    assert!(v["since"].as_str().unwrap().contains('T'));

    perguntar(&app, "vigia", r#"{"pergunta":"oi"}"#).await;
    perguntar(&app, "vigia", r#"{"pergunta":"oi de novo"}"#).await;
    let (st, _, _) = perguntar(&app, "recusado", r#"{"pergunta":"oi"}"#).await;
    assert_eq!(st, StatusCode::BAD_GATEWAY);
    // Erro de quem pediu (bot inexistente, pergunta vazia) não conta contra nenhum bot.
    perguntar(&app, "fantasma", r#"{"pergunta":"oi"}"#).await;
    perguntar(&app, "vigia", r#"{"pergunta":""}"#).await;

    let (_, v) = pegar(&app, "/api/v1/fleet/metrics").await;
    let vigia = achar(&v, "vigia").unwrap();
    assert_eq!(vigia["total_actions"], 2);
    assert_eq!(vigia["failed_actions"], 0);
    assert_eq!(vigia["success_rate_pct"], 100.0);
    assert!(vigia["avg_response_ms"].is_u64());
    let recusado = achar(&v, "recusado").unwrap();
    assert_eq!(recusado["total_actions"], 1);
    assert_eq!(recusado["failed_actions"], 1);
    assert_eq!(recusado["success_rate_pct"], 0.0);
    assert!(achar(&v, "fantasma").is_none());
    // Tokens: só o que o provedor informou. 2 respostas de 15 = 30; quem não respondeu: null.
    assert_eq!(vigia["total_tokens"], 30);
    assert_eq!(recusado["total_tokens"], Value::Null);
    let lerdo = achar(&v, "lerdo").unwrap();
    assert_eq!(lerdo["total_tokens"], Value::Null);
    // Sem tabela de preços não há custo: null (e cobertura 0), nunca 0 dólares.
    assert_eq!(vigia["cost_usd"], Value::Null);
    assert_eq!(vigia["cost_covered_actions"], 0);
}

fn custo_de(v: &Value, bot: &str) -> (Value, Value) {
    let b = v["bots"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["bot_id"] == bot)
        .unwrap();
    (b["cost_usd"].clone(), b["cost_covered_actions"].clone())
}

#[tokio::test]
async fn frota_calcula_custo_so_com_preco_do_operador() {
    // O provedor falso responde 10 tokens de entrada e 5 de saída. A US$3/M e US$15/M cada
    // resposta custa (10*3 + 5*15)/1e6 = 0,000105; duas = 0,00021.
    let precos = Precos::de_json(
        r#"{"modelos":{"falso/m":{"entrada_por_milhao_usd":3.0,"saida_por_milhao_usd":15.0}}}"#,
    )
    .unwrap();
    let (_d, app) = roteador_completo(None, precos).await;
    perguntar(&app, "vigia", r#"{"pergunta":"oi"}"#).await;
    perguntar(&app, "vigia", r#"{"pergunta":"oi de novo"}"#).await;
    // Bot que falha não custa nada.
    perguntar(&app, "recusado", r#"{"pergunta":"oi"}"#).await;
    let (_, v) = pegar(&app, "/api/v1/fleet/metrics").await;
    let (custo, cobertura) = custo_de(&v, "vigia");
    assert!((custo.as_f64().unwrap() - 0.00021).abs() < 1e-12, "{custo}");
    assert_eq!(cobertura, 2);
    assert_eq!(custo_de(&v, "recusado"), (Value::Null, json!(0)));
}

#[tokio::test]
async fn modelo_fora_da_tabela_nao_tem_custo() {
    // A tabela só conhece outro modelo: o vigia ("falso"/"m") fica sem custo, não com 0.
    let precos = Precos::de_json(
        r#"{"modelos":{"outro":{"entrada_por_milhao_usd":3.0,"saida_por_milhao_usd":15.0}}}"#,
    )
    .unwrap();
    let (_d, app) = roteador_completo(None, precos).await;
    perguntar(&app, "vigia", r#"{"pergunta":"oi"}"#).await;
    let (_, v) = pegar(&app, "/api/v1/fleet/metrics").await;
    assert_eq!(custo_de(&v, "vigia"), (Value::Null, json!(0)));
    // Os tokens continuam contados.
    let vigia = v["bots"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["bot_id"] == "vigia")
        .unwrap();
    assert_eq!(vigia["total_tokens"], 15);
}

async fn postar(app: &Router, uri: &str, corpo: Value) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(corpo.to_string()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let st = resp.status();
    let bytes = axum::body::to_bytes(resp.into_body(), 1 << 20)
        .await
        .unwrap();
    (st, serde_json::from_slice(&bytes).unwrap_or(json!(null)))
}

/// F28.1, 28.2, 28.5: o assistente grava uma ficha da rede interna sem chave, a lista mostra o
/// aviso de tráfego sem criptografia, ficha sem `rede_interna` é recusada e a chave em si
/// nunca entra (campo desconhecido).
#[tokio::test]
async fn assistente_grava_ficha_local_sem_chave() {
    let (d, app) = roteador().await;
    let (st, v) = postar(
        &app,
        "/api/v1/provedores",
        json!({"nome": "ollama-sala", "lingua": "openai_chat",
               "endereco": "http://192.168.0.10:11434/v1", "rede_interna": true,
               "modelo_padrao": "llama3.2"}),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    assert!(v["aviso"].as_str().unwrap().contains("sem criptografia"));
    let txt = std::fs::read_to_string(d.path().join("provedores.toml")).unwrap();
    assert!(
        txt.contains("ollama-sala") && txt.contains("nome = \"falso\""),
        "{txt}"
    );

    let (_, v) = pegar(&app, "/api/v1/provedores").await;
    let lista = v["provedores"].as_array().unwrap();
    let sala = lista.iter().find(|p| p["nome"] == "ollama-sala").unwrap();
    assert_eq!(sala["chave_pronta"], true);
    assert_eq!(sala["nome_chave"], Value::Null);
    assert_eq!(sala["rede_interna"], true);
    assert_eq!(sala["suporta_ferramentas"], "auto");
    let ollama = lista.iter().find(|p| p["nome"] == "ollama").unwrap();
    assert_eq!(ollama["endereco"], "http://localhost:11434/v1");
    assert_eq!(ollama["aviso"], Value::Null);

    let (st, v) = postar(
        &app,
        "/api/v1/provedores",
        json!({"nome": "sem-opt-in", "lingua": "openai_chat",
               "endereco": "http://192.168.0.11:11434/v1"}),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert!(v["detail"].as_str().unwrap().contains("rede_interna"));
    let (st, _) = postar(
        &app,
        "/api/v1/provedores",
        json!({"nome": "x", "lingua": "openai_chat", "endereco": "https://a", "chave": "sk-1"}),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    let (st, _) = postar(
        &app,
        "/api/v1/provedores",
        json!({"nome": "ollama-sala", "lingua": "openai_chat", "endereco": "https://a"}),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "nome repetido");

    let (st, v) = pegar(&app, "/api/v1/provedores/descobrir").await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["rede"], false);
    assert!(v["achados"].is_array());
}

async fn trocar(app: &Router, uri: &str, corpo: Value) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(Method::PUT)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(corpo.to_string()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let st = resp.status();
    let bytes = axum::body::to_bytes(resp.into_body(), 1 << 20)
        .await
        .unwrap();
    (st, serde_json::from_slice(&bytes).unwrap_or(json!(null)))
}

/// 19.C2: o modelo padrão global. Um bot com `provedor = "padrao"` pergunta pelo padrão;
/// sem padrão o erro diz onde escolher; provedor inexistente é recusado.
#[tokio::test]
async fn modelo_padrao_global_pela_api() {
    let (d, app) = roteador().await;
    let b = d.path().join("bots").join("geral");
    std::fs::create_dir_all(&b).unwrap();
    std::fs::write(b.join("bot.toml"), "provedor = \"padrao\"\n").unwrap();
    std::fs::write(b.join("ALMA.md"), "Sou o geral").unwrap();

    let (st, v) = pegar(&app, "/api/v1/provedores/padrao").await;
    assert_eq!((st, v["padrao"].clone()), (StatusCode::OK, Value::Null));
    let (st, v) = postar(
        &app,
        "/api/v1/bots/geral/perguntar",
        json!({"pergunta": "oi"}),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert!(
        v["type"].as_str().unwrap().ends_with("sem-modelo-padrao"),
        "{v}"
    );

    let (st, v) = trocar(
        &app,
        "/api/v1/provedores/padrao",
        json!({"padrao": "falso/m-global"}),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["padrao"], "falso/m-global");
    // F47.4: a primeira escolha não tem de quem se despedir.
    assert!(v.get("despedida").is_none(), "{v}");
    let (_, v) = pegar(&app, "/api/v1/provedores/padrao").await;
    assert_eq!(v["padrao"], "falso/m-global");
    assert_eq!(
        (v["provedor"].clone(), v["modelo"].clone()),
        (json!("falso"), json!("m-global"))
    );

    // A forma em objeto (o cockpit usa esta); misturar as duas formas é recusado.
    let (st, v) = trocar(
        &app,
        "/api/v1/provedores/padrao",
        json!({"provedor": "falso", "modelo": null}),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(
        (v["padrao"].clone(), v["modelo"].clone()),
        (json!("falso"), Value::Null)
    );
    // F47.4: trocar de um modelo para outro sugere a carta do antigo, escrita por ele.
    assert_eq!(
        v["despedida"],
        json!({"de": "falso/m-global", "para": "falso", "tarefa": "/despedida falso"})
    );
    for errado in [
        json!({"padrao": "falso", "provedor": "falso"}),
        json!({"modelo": "m"}),
    ] {
        let (st, v) = trocar(&app, "/api/v1/provedores/padrao", errado).await;
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    }
    let (st, v) = trocar(
        &app,
        "/api/v1/provedores/padrao",
        json!({"provedor": "falso", "modelo": "m-global"}),
    )
    .await;
    assert_eq!(
        (st, v["padrao"].clone()),
        (StatusCode::OK, json!("falso/m-global")),
        "{v}"
    );
    let (st, v) = postar(
        &app,
        "/api/v1/bots/geral/perguntar",
        json!({"pergunta": "oi"}),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(
        (v["provedor"].clone(), v["modelo"].clone()),
        (json!("falso"), json!("m-global"))
    );

    let (st, v) = trocar(
        &app,
        "/api/v1/provedores/padrao",
        json!({"padrao": "nao-existe/m"}),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    let (st, v) = trocar(&app, "/api/v1/provedores/padrao", json!({"chave": "x"})).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    let (_, v) = pegar(&app, "/api/v1/provedores/padrao").await;
    assert_eq!(v["padrao"], "falso/m-global", "recusa não muda nada");

    let (st, v) = trocar(&app, "/api/v1/provedores/padrao", json!({"padrao": null})).await;
    assert_eq!((st, v["padrao"].clone()), (StatusCode::OK, Value::Null));
}

/// O roteador visto por alguém de um tenant (por fora do `modo_local`, que então não age).
fn como(app: &Router, tenant: &str, papel: &str) -> Router {
    let i = zylos_gateway::identidade::Identidade {
        tenant: tenant.into(),
        dono: format!("{tenant}:x"),
        papeis: vec![zylos_gateway::identidade::Papel::do_texto(papel).unwrap()],
    };
    app.clone().layer(axum::middleware::from_fn(
        move |mut req: axum::extract::Request, next: axum::middleware::Next| {
            let i = i.clone();
            async move {
                req.extensions_mut().insert(i);
                next.run(req).await
            }
        },
    ))
}

#[tokio::test]
async fn frota_e_por_tenant_e_provedores_sao_da_instalacao() {
    let (_d, local) = roteador().await;
    let acme = como(&local, "acme", "admin");
    let leitor = como(&local, "acme", "leitor");

    // A pergunta direta usa as chaves da instalação: outro tenant usa /executar (F16, auditoria).
    let (st, _, _) = perguntar(&acme, "vigia", r#"{"pergunta":"oi"}"#).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _, _) = perguntar(&leitor, "vigia", r#"{"pergunta":"oi"}"#).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _, _) = perguntar(&local, "vigia", r#"{"pergunta":"oi"}"#).await;
    assert_eq!(st, StatusCode::OK);
    let total = |v: &Value| {
        v["bots"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["bot_id"] == "vigia")
            .unwrap()["total_actions"]
            .clone()
    };
    let (_, v) = pegar(&local, "/api/v1/fleet/metrics").await;
    assert_eq!(total(&v), 1);
    let (_, v) = pegar(&acme, "/api/v1/fleet/metrics").await;
    assert_eq!(total(&v), 0, "a pergunta do local não conta na acme");

    // Todo tenant vê os bots; só quem administra a instalação mexe nos provedores.
    let (st, v) = pegar(&leitor, "/api/v1/bots").await;
    assert_eq!(st, StatusCode::OK);
    assert!(!v["bots"].as_array().unwrap().is_empty());
    let (st, _) = pegar(&acme, "/api/v1/provedores/descobrir").await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = trocar(
        &acme,
        "/api/v1/provedores/padrao",
        json!({"padrao": "falso/m"}),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let ficha = json!({"nome": "x", "lingua": "openai_chat", "endereco": "http://127.0.0.1:1/v1"});
    let (st, _) = postar(&acme, "/api/v1/provedores", ficha).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = trocar(
        &local,
        "/api/v1/provedores/padrao",
        json!({"padrao": "falso/m"}),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
}

/// 63.3: a prova de vida só diz "viva" quando o modelo repete a palavra-senha; recusa não vaza a chave.
#[tokio::test]
async fn provar_bot_so_diz_viva_com_eco_e_nao_vaza_chave() {
    let (_d, app) = roteador().await;
    let (st, v) = postar(&app, "/api/v1/bots/vigia/provar", json!({})).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["viva"], true, "{v}");
    assert_eq!(v["provedor"], "falso");
    assert_eq!(v["modelo"], "m");

    let (st, v) = postar(&app, "/api/v1/bots/recusado/provar", json!({})).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["viva"], false, "{v}");
    assert!(v["detalhe"].as_str().unwrap().contains("401"), "{v}");
    assert!(
        !v.to_string().contains(CHAVE),
        "a chave vazou na prova: {v}"
    );

    let (st, _) = postar(&app, "/api/v1/bots/nao-existe/provar", json!({})).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}
