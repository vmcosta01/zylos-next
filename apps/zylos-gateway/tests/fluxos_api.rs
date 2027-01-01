//! `/api/v1/fluxos`: gravar com versões, executar, webhook, agenda, importar e exportar.

use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

fn estado(d: &std::path::Path) -> ExecucoesState {
    let cfg = Config {
        pasta_bots: d.join("bots"),
        arquivo_chaves: d.join(".env"),
        provedores_extra: None,
        tempo_limite: Duration::from_secs(5),
    };
    ExecucoesState::novo(
        cfg,
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::novo(),
    )
    .com_espacos(d.join("espacos"))
    .com_fluxos(d.join("fluxos"))
}

fn app(st: ExecucoesState) -> Router {
    Router::new()
        .nest("/api/v1", create_execucoes_router(st))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ))
}

async fn bruto(app: &Router, m: Method, uri: &str, corpo: Option<Value>) -> (StatusCode, String) {
    let mut b = Request::builder().method(m).uri(uri);
    let body = match corpo {
        Some(c) => {
            b = b.header("content-type", "application/json");
            Body::from(c.to_string())
        }
        None => Body::empty(),
    };
    let r = app.clone().oneshot(b.body(body).unwrap()).await.unwrap();
    let s = r.status();
    let bytes = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    (s, String::from_utf8_lossy(&bytes).into_owned())
}

async fn pedir(app: &Router, m: Method, uri: &str, corpo: Option<Value>) -> (StatusCode, Value) {
    let (s, t) = bruto(app, m, uri, corpo).await;
    (s, serde_json::from_str(&t).unwrap_or(Value::Null))
}

fn saudacao() -> Value {
    json!({
        "id": "saudacao", "nome": "Saudação",
        "nos": [
            {"id": "inicio", "tipo": "entrada"},
            {"id": "frase", "tipo": "juntar", "config": {"modelo": "Olá, {{entrada.nome}}!"}},
            {"id": "itens", "tipo": "laco", "config": {
                "lista": "{{entrada.lista}}",
                "fazer": {"tipo": "juntar", "config": {"modelo": "{{indice}}:{{item}}"}}
            }},
            {"id": "e_ana", "tipo": "condicao", "config": {"valor": "{{entrada.nome}}", "igual": "Ana"}},
            {"id": "sim", "tipo": "saida", "config": {"valor": "{{frase.texto}}"}},
            {"id": "nao", "tipo": "saida", "config": {"valor": "não é a Ana"}}
        ],
        "arestas": [
            {"de": "inicio", "para": "frase"},
            {"de": "inicio", "para": "itens"},
            {"de": "frase", "para": "e_ana"},
            {"de": "itens", "para": "e_ana"},
            {"de": "e_ana", "para": "sim", "porta": "verdadeiro"},
            {"de": "e_ana", "para": "nao", "porta": "falso"}
        ]
    })
}

#[tokio::test]
async fn grava_versoes_executa_e_exporta() {
    let d = tempfile::tempdir().unwrap();
    let app = app(estado(d.path()));

    let (s, v) = pedir(&app, Method::POST, "/api/v1/fluxos", Some(saudacao())).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["versao"], 1);
    let (s, _) = pedir(&app, Method::POST, "/api/v1/fluxos", Some(saudacao())).await;
    assert_eq!(s, StatusCode::CONFLICT);

    // Fluxo com ciclo não grava.
    let mut ruim = saudacao();
    ruim["arestas"]
        .as_array_mut()
        .unwrap()
        .push(json!({"de": "e_ana", "para": "frase"}));
    let (s, v) = pedir(&app, Method::PUT, "/api/v1/fluxos/saudacao", Some(ruim)).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(!v["problemas"].as_array().unwrap().is_empty(), "{v}");

    let mut novo = saudacao();
    novo["nome"] = json!("Saudação 2");
    let (s, v) = pedir(&app, Method::PUT, "/api/v1/fluxos/saudacao", Some(novo)).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["versao"], 2);
    let (_, v) = pedir(&app, Method::GET, "/api/v1/fluxos/saudacao/versoes", None).await;
    assert_eq!(v["versoes"].as_array().unwrap().len(), 2);
    let (_, v) = pedir(&app, Method::GET, "/api/v1/fluxos/saudacao?versao=1", None).await;
    assert_eq!(v["nome"], "Saudação");
    let (_, v) = pedir(&app, Method::GET, "/api/v1/fluxos", None).await;
    assert_eq!(v["fluxos"][0]["nome"], "Saudação 2");

    // Executa e espera.
    let (s, r) = pedir(
        &app,
        Method::POST,
        "/api/v1/fluxos/saudacao/executar",
        Some(json!({"entradas": {"nome": "Ana", "lista": ["a", "b"]}, "esperar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["situacao"], "ok", "{r}");
    assert_eq!(r["saidas"]["sim"], "Olá, Ana!", "{r}");
    assert!(r["saidas"].get("nao").is_none(), "{r}");
    assert_eq!(r["nos"]["nao"]["estado"], "pulado", "{r}");
    assert_eq!(r["nos"]["frase"]["estado"], "ok", "{r}");
    let itens = r["resultados"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["node_id"] == "itens")
        .unwrap();
    assert!(itens["output"].to_string().contains("0:a"), "{itens}");
    assert!(itens["output"].to_string().contains("1:b"), "{itens}");

    // Outro ramo, em segundo plano.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/fluxos/saudacao/executar",
        Some(json!({"entradas": {"nome": "Bia", "lista": []}})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    let eid = v["execucao_id"].as_str().unwrap().to_string();
    let mut fim = Value::Null;
    for _ in 0..100 {
        let (_, e) = pedir(
            &app,
            Method::GET,
            &format!("/api/v1/fluxos/saudacao/execucoes/{eid}"),
            None,
        )
        .await;
        if e["situacao"] != "rodando" {
            fim = e;
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(fim["saidas"]["nao"], "não é a Ana", "{fim}");
    let (_, l) = pedir(&app, Method::GET, "/api/v1/fluxos/saudacao/execucoes", None).await;
    assert_eq!(l["execucoes"].as_array().unwrap().len(), 2);
    assert_eq!(l["execucoes"][0]["id"], eid.as_str());

    // SSE de uma execução terminada manda o estado e fecha.
    let (s, t) = bruto(
        &app,
        Method::GET,
        &format!("/api/v1/fluxos/saudacao/execucoes/{eid}/eventos"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert!(t.contains("event: estado"), "{t}");

    // Exporta em TOML e importa de volta com outro id.
    let (s, toml) = bruto(&app, Method::GET, "/api/v1/fluxos/saudacao/exportar", None).await;
    assert_eq!(s, StatusCode::OK);
    assert!(toml.contains("[[nos]]"), "{toml}");
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/fluxos/importar",
        Some(json!({"formato": "toml", "conteudo": toml, "id": "copia"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["fluxo"]["versao"], 1);
    assert_eq!(v["fluxo"]["nos"].as_array().unwrap().len(), 6);

    let (s, _) = pedir(&app, Method::DELETE, "/api/v1/fluxos/copia", None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = pedir(&app, Method::GET, "/api/v1/fluxos/copia", None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn webhook_agenda_langflow_e_esquemas() {
    let d = tempfile::tempdir().unwrap();
    let st = estado(d.path());
    let app = app(st.clone());

    let mut f = saudacao();
    f["webhook"] = json!(true);
    f["agenda"] = json!("30 9 * * 1");
    f["entradas_agenda"] = json!({"nome": "Ana", "lista": ["x"]});
    let (s, v) = pedir(&app, Method::POST, "/api/v1/fluxos", Some(f)).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let caminho = v["webhook_caminho"].as_str().unwrap().to_string();

    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/fluxos/saudacao/gatilho/errado",
        Some(json!({})),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, r) = pedir(
        &app,
        Method::POST,
        &format!("{caminho}?esperar=true"),
        Some(json!({"nome": "Ana", "lista": []})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["origem"], "webhook");
    assert_eq!(r["saidas"]["sim"], "Olá, Ana!");

    // Segunda, 9h30: dispara uma vez só no mesmo minuto; 9h31 não.
    use chrono::TimeZone;
    let t = chrono::Utc
        .with_ymd_and_hms(2026, 11, 30, 9, 30, 5)
        .unwrap();
    assert_eq!(
        zylos_gateway::fluxos_api::disparar_agenda(&st, t),
        ["saudacao"]
    );
    let t2 = chrono::Utc
        .with_ymd_and_hms(2026, 11, 30, 9, 30, 40)
        .unwrap();
    assert!(zylos_gateway::fluxos_api::disparar_agenda(&st, t2).is_empty());
    let t3 = chrono::Utc
        .with_ymd_and_hms(2026, 11, 30, 9, 31, 0)
        .unwrap();
    assert!(zylos_gateway::fluxos_api::disparar_agenda(&st, t3).is_empty());
    let mut origens = vec![];
    for _ in 0..100 {
        let (_, l) = pedir(&app, Method::GET, "/api/v1/fluxos/saudacao/execucoes", None).await;
        origens = l["execucoes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["origem"].as_str().unwrap_or("").to_string())
            .collect();
        if origens.contains(&"agenda".to_string()) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(origens.contains(&"agenda".to_string()), "{origens:?}");

    // Langflow: só converte (gravar=false) e avisa o que ficou de fora.
    let lf = json!({"data": {"nodes": [
        {"id": "ChatInput-1", "data": {"type": "ChatInput", "node": {"display_name": "Chat Input"}}},
        {"id": "Esquisito-2", "data": {"type": "Esquisito", "node": {"display_name": "?"}}},
        {"id": "ChatOutput-3", "data": {"type": "ChatOutput", "node": {"display_name": "Chat Output"}}}
    ], "edges": [
        {"source": "ChatInput-1", "target": "ChatOutput-3"}
    ]}, "name": "Do Langflow"});
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/fluxos/importar",
        Some(json!({"conteudo": lf, "id": "lf", "gravar": false})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["gravado"], false);
    assert!(!v["avisos"].as_array().unwrap().is_empty(), "{v}");

    let (_, e) = pedir(&app, Method::GET, "/api/v1/fluxos/esquemas", None).await;
    assert!(e.get("laco").is_some());
    let (_, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/fluxos/validar",
        Some(json!({"id": "x", "nome": "x", "nos": [{"id": "a", "tipo": "agente"}]})),
    )
    .await;
    assert_eq!(v["valido"], false, "{v}");
}

async fn pedir_como(
    app: &Router,
    token: &str,
    m: Method,
    uri: &str,
    corpo: Option<Value>,
) -> (StatusCode, Value) {
    let mut b = Request::builder()
        .method(m)
        .uri(uri)
        .header("authorization", format!("Bearer {token}"));
    let body = match corpo {
        Some(c) => {
            b = b.header("content-type", "application/json");
            Body::from(c.to_string())
        }
        None => Body::empty(),
    };
    let r = app.clone().oneshot(b.body(body).unwrap()).await.unwrap();
    let s = r.status();
    let bytes = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    (s, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

/// F16: cada tenant tem os seus fluxos; o mesmo id pode existir em dois tenants.
#[tokio::test]
async fn cada_tenant_tem_os_seus_fluxos() {
    use zylos_auth::tokens::CreateTokenRequest;
    use zylos_auth::{TokenConfig, TokenService};
    use zylos_gateway::api_auth::{exigir_auth, ApiAuth};

    let d = tempfile::tempdir().unwrap();
    let svc = TokenService::new(TokenConfig {
        secret: "segredo-de-teste-f16-0123456789abcdef".into(),
        ..TokenConfig::default()
    })
    .unwrap();
    let st = estado(d.path());
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(st.clone()))
        .layer(axum::middleware::from_fn_with_state(
            ApiAuth::new(Some(svc.clone())),
            exigir_auth,
        ));
    let token = |user: &str, tenant: &str, papeis: &[&str]| {
        svc.create_token(&CreateTokenRequest {
            user_id: user.into(),
            tenant_id: tenant.into(),
            roles: papeis.iter().map(|r| r.to_string()).collect(),
            name: None,
        })
        .unwrap()
        .access_token
    };
    let ana = token("ana", "acme", &["operador"]);
    let bia = token("bia", "acme", &["operador"]);
    let leitor = token("leo", "acme", &["viewer"]);
    let chefe = token("chefe", "acme", &["admin"]);
    let ze = token("zé", "../outra", &["admin"]);

    let (s, v) = pedir_como(&app, &ana, Method::POST, "/api/v1/fluxos", Some(saudacao())).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, _) = pedir_como(
        &app,
        &leitor,
        Method::POST,
        "/api/v1/fluxos",
        Some(saudacao()),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // Outro tenant: lista vazia e 404 em tudo; e pode criar o mesmo id sem conflito.
    let (_, v) = pedir_como(&app, &ze, Method::GET, "/api/v1/fluxos", None).await;
    assert_eq!(v["fluxos"], json!([]));
    for (m, uri, corpo) in [
        (Method::GET, "/api/v1/fluxos/saudacao", None),
        (Method::GET, "/api/v1/fluxos/saudacao/versoes", None),
        (Method::GET, "/api/v1/fluxos/saudacao/execucoes", None),
        (Method::PUT, "/api/v1/fluxos/saudacao", Some(saudacao())),
        (Method::DELETE, "/api/v1/fluxos/saudacao", None),
        (
            Method::POST,
            "/api/v1/fluxos/saudacao/executar",
            Some(json!({})),
        ),
    ] {
        let (s, v) = pedir_como(&app, &ze, m.clone(), uri, corpo).await;
        assert_eq!(s, StatusCode::NOT_FOUND, "{m} {uri}: {v}");
    }
    let mut dele = saudacao();
    dele["nome"] = json!("Do zé");
    let (s, v) = pedir_como(&app, &ze, Method::POST, "/api/v1/fluxos", Some(dele)).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (_, v) = pedir_como(&app, &ana, Method::GET, "/api/v1/fluxos/saudacao", None).await;
    assert_eq!(v["nome"], "Saudação");
    // O tenant com `../` não saiu da pasta dos fluxos.
    assert!(!d.path().join("outra").exists());

    // Mesmo tenant: o leitor vê mas não executa; outro operador não muda; o admin muda.
    let (s, _) = pedir_como(&app, &leitor, Method::GET, "/api/v1/fluxos/saudacao", None).await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = pedir_como(
        &app,
        &leitor,
        Method::POST,
        "/api/v1/fluxos/saudacao/executar",
        Some(json!({"entradas": {"nome": "Ana", "lista": []}, "esperar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = pedir_como(
        &app,
        &bia,
        Method::PUT,
        "/api/v1/fluxos/saudacao",
        Some(saudacao()),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, v) = pedir_como(
        &app,
        &chefe,
        Method::PUT,
        "/api/v1/fluxos/saudacao",
        Some(saudacao()),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["versao"], 2);

    // A execução da ana fica no tenant dela.
    let (s, v) = pedir_como(
        &app,
        &ana,
        Method::POST,
        "/api/v1/fluxos/saudacao/executar",
        Some(json!({"entradas": {"nome": "Ana", "lista": []}, "esperar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let eid = v["id"].as_str().unwrap().to_string();
    let (s, _) = pedir_como(
        &app,
        &ze,
        Method::GET,
        &format!("/api/v1/fluxos/saudacao/execucoes/{eid}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (_, v) = pedir_como(
        &app,
        &ze,
        Method::GET,
        "/api/v1/fluxos/saudacao/execucoes",
        None,
    )
    .await;
    assert_eq!(v["execucoes"], json!([]));

    // A agenda acha o fluxo do acme e roda no tenant dele, em nome da dona.
    let mut agendado = saudacao();
    agendado["id"] = json!("agendado");
    agendado["agenda"] = json!("* * * * *");
    agendado["entradas_agenda"] = json!({"nome": "Ana", "lista": []});
    let (s, v) = pedir_como(&app, &ana, Method::POST, "/api/v1/fluxos", Some(agendado)).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let disparados = zylos_gateway::fluxos_api::disparar_agenda(&st, chrono::Local::now());
    assert_eq!(disparados, vec!["agendado".to_string()]);
    let mut achou = false;
    for _ in 0..50 {
        let (_, v) = pedir_como(
            &app,
            &ana,
            Method::GET,
            "/api/v1/fluxos/agendado/execucoes",
            None,
        )
        .await;
        if v["execucoes"].as_array().is_some_and(|l| l.len() == 1) {
            assert_eq!(v["execucoes"][0]["origem"], "agenda", "{v}");
            achou = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert!(achou, "a execução da agenda ficou no tenant do acme");
}

/// F25.1b: passo a passo (um nó por vez, com a entrada à vista), o fluxo como API e as
/// ferramentas do registro como blocos.
#[tokio::test]
async fn passo_a_passo_api_e_blocos_de_ferramenta() {
    let d = tempfile::tempdir().unwrap();
    let st = ExecucoesState::novo(
        Config {
            pasta_bots: d.path().join("bots"),
            arquivo_chaves: d.path().join(".env"),
            provedores_extra: None,
            tempo_limite: Duration::from_secs(5),
        },
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::padrao_do_ambiente(&|_| None),
    )
    .com_espacos(d.path().join("espacos"))
    .com_fluxos(d.path().join("fluxos"));
    let app = app(st);
    let (s, v) = pedir(&app, Method::POST, "/api/v1/fluxos", Some(saudacao())).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");

    let (s, r) = pedir(
        &app,
        Method::POST,
        "/api/v1/fluxos/saudacao/executar",
        Some(json!({"entradas": {"nome": "Ana", "lista": ["a"]}, "passo_a_passo": true})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{r}");
    let eid = r["execucao_id"].as_str().unwrap().to_string();
    let ler = |app: Router, eid: String| async move {
        pedir(
            &app,
            Method::GET,
            &format!("/api/v1/fluxos/saudacao/execucoes/{eid}"),
            None,
        )
        .await
        .1
    };
    // Parado no primeiro nó, esperando; nada rodou ainda.
    let mut e = Value::Null;
    for _ in 0..50 {
        e = ler(app.clone(), eid.clone()).await;
        if e["situacao"] == "rodando" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(e["situacao"], "rodando", "{e}");
    assert_eq!(e["passo_a_passo"], true, "{e}");
    // Libera um nó por vez até o fim (6 nós, um pulado não espera).
    let mut vezes = 0;
    loop {
        let e = ler(app.clone(), eid.clone()).await;
        if e["situacao"] != "rodando" {
            assert_eq!(e["situacao"], "ok", "{e}");
            assert_eq!(e["saidas"]["sim"], "Olá, Ana!", "{e}");
            break;
        }
        let (s, v) = pedir(
            &app,
            Method::POST,
            &format!("/api/v1/fluxos/saudacao/execucoes/{eid}/continuar"),
            None,
        )
        .await;
        assert!(
            s == StatusCode::ACCEPTED || s == StatusCode::CONFLICT,
            "{s} {v}"
        );
        vezes += 1;
        assert!(vezes < 40, "não terminou: {e}");
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    assert!(vezes >= 4, "rodou sem esperar: {vezes}");
    // Depois do fim, continuar é 409; numa execução normal também.
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/fluxos/saudacao/execucoes/{eid}/continuar"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);

    // A frase espera com a entrada já preenchida.
    let (_, r) = pedir(
        &app,
        Method::POST,
        "/api/v1/fluxos/saudacao/executar",
        Some(json!({"entradas": {"nome": "Bia", "lista": []}, "passo_a_passo": true})),
    )
    .await;
    let eid = r["execucao_id"].as_str().unwrap().to_string();
    let mut achou = false;
    for _ in 0..60 {
        let e = ler(app.clone(), eid.clone()).await;
        if e["nos"]["frase"]["estado"] == "esperando" {
            assert_eq!(e["nos"]["frase"]["entrada"]["modelo"], "Olá, Bia!", "{e}");
            achou = true;
            break;
        }
        pedir(
            &app,
            Method::POST,
            &format!("/api/v1/fluxos/saudacao/execucoes/{eid}/continuar"),
            None,
        )
        .await;
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    assert!(achou, "a frase nunca esperou");
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/fluxos/saudacao/execucoes/{eid}/cancelar"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    let mut fim = Value::Null;
    for _ in 0..50 {
        fim = ler(app.clone(), eid.clone()).await;
        if fim["situacao"] != "rodando" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(fim["situacao"], "cancelado", "{fim}");

    // O fluxo como API.
    let (s, a) = pedir(&app, Method::GET, "/api/v1/fluxos/saudacao/api", None).await;
    assert_eq!(s, StatusCode::OK, "{a}");
    assert_eq!(a["entradas"][0]["nome"], "inicio", "{a}");
    assert_eq!(a["saidas"], json!(["sim", "nao"]), "{a}");
    assert!(
        a["executar"]["curl"]
            .as_str()
            .unwrap()
            .contains("/fluxos/saudacao/executar"),
        "{a}"
    );
    let (s, h) = bruto(
        &app,
        Method::GET,
        "/api/v1/fluxos/saudacao/api?formato=html",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert!(
        h.contains("<h1>Saudação</h1>") && h.contains("curl -X POST"),
        "{h}"
    );
    let (s, _) = pedir(&app, Method::GET, "/api/v1/fluxos/nao_tem/api", None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    // As ferramentas do registro como blocos prontos.
    let (_, f) = pedir(&app, Method::GET, "/api/v1/fluxos/ferramentas", None).await;
    let l = f["ferramentas"].as_array().unwrap();
    let calc = l
        .iter()
        .find(|x| x["nome"] == "matematica.calcular")
        .unwrap_or_else(|| panic!("{f}"));
    assert_eq!(calc["bloco"]["tipo"], "ferramenta");
    assert_eq!(calc["bloco"]["config"]["ferramenta"], "matematica.calcular");
    assert!(calc["esquema"].is_object());
}

/// F60.11: um fluxo chama outro (entradas e saídas), um derivado preenche o encaixe da base
/// sem copiá-la, chamada em ciclo não grava e a validação explica condição enganosa.
#[tokio::test]
async fn chamar_outro_fluxo_encaixes_e_avisos() {
    let d = tempfile::tempdir().unwrap();
    let app = app(estado(d.path()));
    let (s, v) = pedir(&app, Method::POST, "/api/v1/fluxos", Some(saudacao())).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");

    // Chamar com entrada que o outro fluxo não usa: não grava.
    let pai = |entradas: Value| {
        json!({"id": "pai", "nome": "Pai", "nos": [
            {"id": "comeco", "tipo": "entrada"},
            {"id": "ola", "tipo": "chamar", "config": {"fluxo": "saudacao", "entradas": entradas}},
            {"id": "fim", "tipo": "saida", "config": {"valor": "{{ola.sim}}"}}
        ], "arestas": [{"de": "comeco", "para": "ola"}, {"de": "ola", "para": "fim"}]})
    };
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/fluxos",
        Some(pai(json!({"apelido": "x"}))),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert!(v.to_string().contains("não usa a entrada apelido"), "{v}");

    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/fluxos",
        Some(pai(json!({"nome": "{{entrada.quem}}", "lista": []}))),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, r) = pedir(
        &app,
        Method::POST,
        "/api/v1/fluxos/pai/executar",
        Some(json!({"entradas": {"quem": "Ana"}, "esperar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["situacao"], "ok", "{r}");
    assert_eq!(r["saidas"]["fim"], "Olá, Ana!", "{r}");

    // Ciclo: saudacao passa a chamar pai → recusado ao gravar.
    let mut ciclo = saudacao();
    ciclo["nos"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id": "volta", "tipo": "chamar", "config": {"fluxo": "pai"}}));
    let (s, v) = pedir(&app, Method::PUT, "/api/v1/fluxos/saudacao", Some(ciclo)).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert!(v.to_string().contains("ciclo de chamadas"), "{v}");

    // Base com encaixe: vazio só repassa; o derivado põe um passo nele.
    let base = json!({"id": "base", "nome": "Base", "nos": [
        {"id": "e", "tipo": "entrada"},
        {"id": "aqui", "tipo": "encaixe", "config": {"nome": "meio"}},
        {"id": "s", "tipo": "saida"}
    ], "arestas": [{"de": "e", "para": "aqui"}, {"de": "aqui", "para": "s"}]});
    let (s, v) = pedir(&app, Method::POST, "/api/v1/fluxos", Some(base)).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (_, r) = pedir(
        &app,
        Method::POST,
        "/api/v1/fluxos/base/executar",
        Some(json!({"entradas": {"x": 1}, "esperar": true})),
    )
    .await;
    assert_eq!(r["situacao"], "ok", "{r}");
    let derivado = json!({"id": "meu", "nome": "Meu", "base": "base", "encaixes": {"meio": {
        "nos": [{"id": "carimbo", "tipo": "juntar", "config": {"modelo": "carimbado {{entrada.x}}"}}]
    }}});
    let (s, v) = pedir(&app, Method::POST, "/api/v1/fluxos", Some(derivado)).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (_, r) = pedir(
        &app,
        Method::POST,
        "/api/v1/fluxos/meu/executar",
        Some(json!({"entradas": {"x": 7}, "esperar": true})),
    )
    .await;
    assert_eq!(r["situacao"], "ok", "{r}");
    assert!(r["saidas"]["s"].to_string().contains("carimbado 7"), "{r}");

    // Validar explica a condição sem bloquear.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/fluxos/validar",
        Some(json!({"id": "c", "nome": "c", "nos": [
            {"id": "se", "tipo": "condicao", "config": {"expressao": "!entrada.x == 1"}},
            {"id": "s", "tipo": "saida"}
        ], "arestas": [{"de": "se", "para": "s", "porta": "verdadeiro"}]})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["valido"], true, "{v}");
    assert!(v["avisos"].to_string().contains("!(entrada.x == 1)"), "{v}");
}

/// Um fluxo parado no passo humano: o app, a caixa, a execução e o pedido aberto.
async fn parado_no_passo_humano(
    d: &std::path::Path,
) -> (
    Router,
    std::sync::Arc<zylos_approval::ApprovalStore>,
    String,
    String,
) {
    let store = zylos_approval::ApprovalStore::connect("sqlite::memory:")
        .await
        .unwrap();
    store.run_migrations().await.unwrap();
    let store = std::sync::Arc::new(store);
    let ponte = zylos_gateway::caixa_aprovacoes::Ponte::nova(store.clone());
    let app = app(estado(d).com_caixa(ponte));
    let fluxo = json!({
        "id": "publicar", "nome": "Publicar",
        "nos": [
            {"id": "inicio", "tipo": "entrada"},
            {"id": "aprovar", "tipo": "humano", "config": {"mensagem": "Publicar?"}},
            {"id": "fim", "tipo": "saida", "config": {"valor": "ok"}}
        ],
        "arestas": [{"de": "inicio", "para": "aprovar"}, {"de": "aprovar", "para": "fim"}]
    });
    let (s, v) = pedir(&app, Method::POST, "/api/v1/fluxos", Some(fluxo)).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (_, r) = pedir(
        &app,
        Method::POST,
        "/api/v1/fluxos/publicar/executar",
        Some(json!({})),
    )
    .await;
    let eid = r["execucao_id"].as_str().unwrap().to_string();

    let mut pedido = None;
    for _ in 0..100 {
        pedido = store.list_pending().await.unwrap().pop();
        if pedido.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    let id = pedido.expect("o fluxo não abriu o pedido").id;
    (app, store, eid, id)
}

async fn cancelar(app: &Router, eid: &str) {
    let (s, _) = pedir(
        app,
        Method::POST,
        &format!("/api/v1/fluxos/publicar/execucoes/{eid}/cancelar"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
}

/// A tela que se liga no meio da execução recebe o estado dos blocos que já andaram.
#[tokio::test]
async fn eventos_no_meio_da_execucao_comecam_com_os_blocos_em_dia() {
    let d = tempfile::tempdir().unwrap();
    let (app, _caixa, eid, _) = parado_no_passo_humano(d.path()).await;
    let r = app
        .clone()
        .oneshot(
            Request::get(format!("/api/v1/fluxos/publicar/execucoes/{eid}/eventos"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    cancelar(&app, &eid).await;
    let corpo = tokio::time::timeout(
        Duration::from_secs(20),
        axum::body::to_bytes(r.into_body(), 1 << 20),
    )
    .await
    .expect("os eventos não terminaram")
    .unwrap();
    let corpo = String::from_utf8_lossy(&corpo);
    let primeiro = corpo
        .lines()
        .find_map(|l| l.strip_prefix("data:"))
        .expect("sem evento");
    let v: Value = serde_json::from_str(primeiro.trim()).unwrap();
    assert_eq!(v["situacao"], "rodando", "{v}");
    assert_eq!(v["nos"]["inicio"]["estado"], "ok", "{v}");
    assert!(
        ["rodando", "esperando"].contains(&v["nos"]["aprovar"]["estado"].as_str().unwrap_or("")),
        "{v}"
    );
}

/// Defeito 238: cancelar um fluxo parado num passo humano deixava o pedido aberto na caixa.
#[tokio::test]
async fn cancelar_no_passo_humano_fecha_o_pedido() {
    let d = tempfile::tempdir().unwrap();
    let (app, store, eid, id) = parado_no_passo_humano(d.path()).await;
    cancelar(&app, &eid).await;
    let mut p = store.get(&id).await.unwrap();
    for _ in 0..100 {
        if p.status != "pending" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(30)).await;
        p = store.get(&id).await.unwrap();
    }
    assert_eq!(p.status, "refused");
    assert_eq!(
        p.refuse_reason.as_deref(),
        Some("o fluxo parou antes da resposta")
    );
}
