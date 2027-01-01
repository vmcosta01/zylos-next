//! `/api/v1/empresas`, `/personas` e `/enxame` contra um provedor falso nesta máquina.

use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

/// Responde conforme o pedido: plano do chefe, trabalho, juiz, debate ou votação.
async fn subir_falso() -> String {
    let app = Router::new().route(
        "/v1/chat/completions",
        post(|Json(c): Json<Value>| async move {
            let msgs = c["messages"].as_array().unwrap();
            let pedido = msgs.last().unwrap()["content"].as_str().unwrap_or_default().to_string();
            let texto = if pedido.contains("Quebre a meta") {
                json!([
                    {"titulo": "Pesquisar o tema", "cargo": "pesquisador"},
                    {"titulo": "Escrever o rascunho", "cargo": "redator", "depende_de": [0]},
                    {"titulo": "Revisar e publicar", "cargo": "revisor", "depende_de": [1], "precisa_aprovacao": true}
                ])
                .to_string()
            } else if pedido.contains("Você é o revisor de") {
                if c["model"] == "m2" {
                    "Acho que está bom.".to_string()
                } else {
                    let m = "CITAÇÃO: a - b + 0 * 1\nANTES: subtrai\nDEPOIS: a + b\nCUSTO: baixo";
                    format!("MUDANÇA 1\n{m}\n\nMUDANÇA 2\n{m}\n\nMUDANÇA 3\n{m}\n\nNÃO FAZER:\n- mudar a assinatura")
                }
            } else if pedido.contains("Você é o juiz. Pergunta") {
                "{\"escolha\": 2, \"motivo\": \"mais precisa\"}".to_string()
            } else if pedido.contains("juiz de um debate") {
                "Conclusão: os dois lados têm razão em parte.".to_string()
            } else if pedido.contains("Debate sobre") {
                "Meu argumento.".to_string()
            } else if let Some(l) = pedido.lines().find(|l| l.starts_with("Tarefa #")) {
                let dep = if pedido.contains("Resultado da tarefa") { " (com base no anterior)" } else { "" };
                format!("Feito: {l}{dep}")
            } else if c["model"] == "m2" {
                "400".to_string()
            } else {
                "403".to_string()
            };
            Json(json!({
                "choices": [{"message": {"content": texto}, "finish_reason": "stop"}],
                "usage": {"prompt_tokens": 100, "completion_tokens": 10}
            }))
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

async fn montar() -> (tempfile::TempDir, ExecucoesState, Router) {
    let end = subir_falso().await;
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("provedores.toml"),
        format!("[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{end}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n\n[[provedor]]\nnome = \"falso2\"\nlingua = \"openai_chat\"\nendereco = \"{end}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"),
    )
    .unwrap();
    std::fs::write(d.path().join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
    for (nome, modelo, provedor) in [
        ("editor", "m", "falso"),
        ("pesquisador", "m", "falso"),
        ("redator", "m", "falso"),
        ("revisor", "m", "falso"),
        ("outro", "m2", "falso"),
        ("segundo", "m", "falso2"),
    ] {
        let b = d.path().join("bots").join(nome);
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(
            b.join("bot.toml"),
            format!("provedor = \"{provedor}\"\nmodelo = \"{modelo}\"\n"),
        )
        .unwrap();
        std::fs::write(b.join("ALMA.md"), format!("Você é {nome}.")).unwrap();
    }
    let cfg = Config {
        pasta_bots: d.path().join("bots"),
        arquivo_chaves: d.path().join(".env"),
        provedores_extra: Some(d.path().join("provedores.toml")),
        tempo_limite: Duration::from_secs(30),
    };
    let precos = Precos::de_json(
        r#"{"modelos": {"m": {"entrada_por_milhao_usd": 3.0, "saida_por_milhao_usd": 15.0},
                        "m2": {"entrada_por_milhao_usd": 3.0, "saida_por_milhao_usd": 15.0}}}"#,
    )
    .unwrap();
    let st = ExecucoesState::novo(cfg, precos, Registro::com_nativas())
        .com_espacos(d.path().join("espacos"))
        .com_empresas(d.path().join("empresas"));
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(st.clone()))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    (d, st, app)
}

async fn pedir(app: &Router, m: Method, uri: &str, corpo: Option<Value>) -> (StatusCode, Value) {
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
    (s, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

const REDACAO: &str = r#"
nome = "redacao"
missao = "Publicar um post técnico por semana"
orcamento_mensal_usd = 1.0

[[cargos]]
id = "editor"
titulo = "Editor-chefe"
bot = "editor"

[[cargos]]
id = "pesquisador"
titulo = "Pesquisador"
bot = "pesquisador"
chefe = "editor"

[[cargos]]
id = "redator"
titulo = "Redator"
bot = "redator"
chefe = "editor"

[[cargos]]
id = "revisor"
titulo = "Revisor"
bot = "revisor"
chefe = "editor"
"#;

#[tokio::test]
async fn meta_vira_tarefas_que_os_cargos_fazem_ate_a_aprovacao() {
    let (_d, _st, app) = montar().await;
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas",
        Some(json!({"toml": REDACAO})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["bots_faltando"], json!([]));
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas",
        Some(json!({"toml": REDACAO})),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);

    // O chefe quebra a meta em 3 tarefas encadeadas.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas/redacao/metas",
        Some(json!({"texto": "post sobre Rust async"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let tarefas = v["tarefas"].as_array().unwrap();
    assert_eq!(tarefas.len(), 3);
    assert_eq!(tarefas[1]["depende_de"], json!([tarefas[0]["id"]]));

    // A redação espera a pesquisa.
    let id_red = tarefas[1]["id"].as_u64().unwrap();
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/empresas/redacao/tarefas/{id_red}/trabalhar"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);

    // O pulso roda até não haver mais tarefa pronta.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas/redacao/pulso",
        Some(json!({"ate_acabar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["trabalhadas"].as_array().unwrap().len(), 3, "{v}");
    assert_eq!(v["contagem"]["feita"], 2, "{v}");
    assert_eq!(v["contagem"]["aguardando"], 1, "{v}");

    let (_, q) = pedir(&app, Method::GET, "/api/v1/empresas/redacao/quadro", None).await;
    let red = q["tarefas"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == id_red)
        .unwrap();
    assert!(
        red["resultado"]
            .as_str()
            .unwrap()
            .contains("com base no anterior"),
        "{red}"
    );
    assert!(red["custo_usd"].as_f64().unwrap() > 0.0);
    assert!(q["gastos"]["total"].as_f64().unwrap() > 0.0, "{q}");
    assert_eq!(q["organograma"]["filhos"].as_array().unwrap().len(), 3);

    // A publicação só conta depois da aprovação.
    let rev = tarefas[2]["id"].as_u64().unwrap();
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/empresas/redacao/tarefas/{rev}/decidir"),
        Some(json!({"aprovar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["situacao"], "feita");
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/empresas/redacao/tarefas/{rev}/decidir"),
        Some(json!({"aprovar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
}

/// 96.8 (defeito 339): numa cadeia de três, a falha da primeira aparece nas outras, com o nome,
/// e trabalhar de novo na que falhou solta a cadeia.
#[tokio::test]
async fn falha_na_cadeia_aparece_nas_dependentes_e_repetir_solta() {
    let (d, _st, app) = montar().await;
    let empresa = "/api/v1/empresas/redacao";
    let toml = Some(json!({"toml": REDACAO}));
    let (s, v) = pedir(&app, Method::POST, "/api/v1/empresas", toml).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let meta = Some(json!({"texto": "post sobre Rust async"}));
    let (s, v) = pedir(&app, Method::POST, &format!("{empresa}/metas"), meta).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let ids: Vec<u64> = (0..3)
        .map(|i| v["tarefas"][i]["id"].as_u64().unwrap())
        .collect();
    let trabalhar = |id: u64| {
        let (app, rota) = (app.clone(), format!("{empresa}/tarefas/{id}/trabalhar"));
        async move { pedir(&app, Method::POST, &rota, None).await }
    };
    let erros = || async {
        let (_, q) = pedir(&app, Method::GET, &format!("{empresa}/quadro"), None).await;
        let l = q["tarefas"].as_array().unwrap().clone();
        l.iter().map(|t| t["erro"].clone()).collect::<Vec<_>>()
    };
    assert_eq!(erros().await, vec![Value::Null; 3]);

    // Sem o bot, a primeira falha.
    let (bot, fora) = (d.path().join("bots/pesquisador"), d.path().join("guardado"));
    std::fs::rename(&bot, &fora).unwrap();
    trabalhar(ids[0]).await;
    let aviso = format!(
        "parada: depende de \"#{} Pesquisar o tema\", que falhou",
        ids[0]
    );
    let v = erros().await;
    assert!(v[0].is_string(), "{v:?}");
    assert_eq!(v[1..], [json!(aviso), json!(aviso)]);
    let (s, v) = trabalhar(ids[1]).await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert!(v.to_string().contains("Pesquisar o tema"), "{v}");

    // Com o bot de volta, repetir a primeira solta as outras.
    std::fs::rename(&fora, &bot).unwrap();
    let (s, v) = trabalhar(ids[0]).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(erros().await, vec![Value::Null; 3]);
    let (s, v) = trabalhar(ids[1]).await;
    assert_eq!(s, StatusCode::OK, "{v}");
}

#[tokio::test]
async fn orcamento_do_cargo_corta() {
    let (_d, _st, app) = montar().await;
    let toml = REDACAO.replace(
        "id = \"redator\"\ntitulo = \"Redator\"",
        "id = \"redator\"\norcamento_mensal_usd = 0.0001\ntitulo = \"Redator\"",
    );
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas",
        Some(json!({"toml": toml})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let mut ids = vec![];
    for t in ["um", "dois"] {
        let (s, v) = pedir(
            &app,
            Method::POST,
            "/api/v1/empresas/redacao/tarefas",
            Some(json!({"titulo": t, "cargo": "redator"})),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{v}");
        ids.push(v["id"].as_u64().unwrap());
    }
    let (_, v) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/empresas/redacao/tarefas/{}/trabalhar", ids[0]),
        None,
    )
    .await;
    assert!(v["custo_usd"].as_f64().unwrap() > 0.0, "{v}");
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/empresas/redacao/tarefas/{}/trabalhar", ids[1]),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::PAYMENT_REQUIRED, "{v}");
    assert!(
        v["detail"].as_str().unwrap_or_default().contains("redator"),
        "{v}"
    );

    // Empresa inválida não grava.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas",
        Some(
            json!({"nome": "x", "cargos": [{"id": "a", "titulo": "A", "bot": "a", "chefe": "b"}]}),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
}

#[tokio::test]
async fn personas_votacao_e_debate() {
    let (d, _st, app) = montar().await;
    let (_, v) = pedir(&app, Method::GET, "/api/v1/personas", None).await;
    assert!(v["personas"].as_array().unwrap().len() >= 30);
    let (_, v) = pedir(&app, Method::GET, "/api/v1/personas/revisor-codigo", None).await;
    assert!(v["alma"].as_str().unwrap().contains("Revisor de código"));
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/personas/seo/instalar",
        Some(json!({"nome": "meu-seo", "provedor": "falso", "modelo": "m"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert!(d.path().join("bots/meu-seo/ALMA.md").exists());
    assert!(zylos_gateway::prova::desde(&d.path().join("bots"), "meu-seo").is_some());
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/personas/seo/instalar",
        Some(json!({"nome": "meu-seo", "provedor": "falso", "modelo": "m"})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    // Maioria: dois dizem 403, um diz 400.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/enxame/votacao",
        Some(json!({"bots": ["redator", "outro", "revisor"], "pergunta": "Quanto é 17*23+12?"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["metodo"], "maioria");
    assert_eq!(v["vencedora"]["resposta"], "403");
    assert_eq!(v["vencedora"]["votos"], 2);

    // Juiz escolhe a 2ª.
    let (_, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/enxame/votacao",
        Some(json!({"bots": ["redator", "outro"], "pergunta": "Quanto?", "juiz": "editor"})),
    )
    .await;
    assert_eq!(v["metodo"], "juiz", "{v}");
    assert_eq!(v["vencedora"]["bot"], "outro");
    assert_eq!(v["vencedora"]["motivo"], "mais precisa");

    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/enxame/debate",
        Some(json!({
            "tema": "monolito ou microsserviços",
            "a": {"bot": "redator", "lado": "monolito"},
            "b": {"bot": "revisor", "lado": "microsserviços"},
            "juiz": "editor", "rodadas": 2
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["falas"].as_array().unwrap().len(), 4);
    assert!(v["conclusao"].as_str().unwrap().starts_with("Conclusão"));
}

/// F34.11: conselho com bots de dois provedores, divergência registrada e verificação prévia
/// de cota.
#[tokio::test]
async fn conselho_multiprovedor_com_quorum() {
    let (_d, _st, app) = montar().await;
    // Um provedor só não é conselho.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/enxame/conselho",
        Some(json!({"bots": ["redator", "outro"], "pergunta": "Quanto é 17*23+12?"})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");

    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/enxame/conselho",
        Some(json!({"bots": ["redator", "outro", "segundo"], "pergunta": "Quanto é 17*23+12?"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["decisao"], "403");
    assert_eq!(v["apuracao"]["votos_vencedores"], 2);
    let minoria = &v["apuracao"]["divergencia"]["minoria"];
    assert_eq!(minoria[0]["resposta"], "400", "{v}");
    assert_eq!(
        v["apuracao"]["divergencia"]["so_um_provedor_na_maioria"],
        false
    );

    // Provedor sem cota fica de fora antes de gastar um pedido: sobra um provedor só.
    zylos_agente::cerebro::capacidades().marcar_sem_cota(
        "falso2",
        std::time::SystemTime::now() + Duration::from_secs(600),
    );
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/enxame/conselho",
        Some(json!({"bots": ["redator", "outro", "segundo"], "pergunta": "Quanto?"})),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{v}");
    assert_eq!(v["ausentes"][0]["bot"], "segundo");
    assert_eq!(v["ausentes"][0]["prontidao"]["estado"], "sem_cota");
}

/// F44.10: revisores com papéis fixos, nunca no modelo do autor; formato errado é pedido de
/// novo uma vez e depois vira recusa.
#[tokio::test]
async fn conselho_revisao_com_papeis_fixos_e_formato_conferido() {
    let (_d, _st, app) = montar().await;
    let texto = "fn somar(a: i32, b: i32) -> i32 {\n    a - b + 0 * 1\n}";
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/enxame/conselho/revisao",
        Some(json!({"texto": texto, "bots": ["redator", "outro"], "autor_modelo": "m9"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let pareceres = v["pareceres"].as_array().unwrap();
    // correção e simplicidade caem no "m" (formato certo); segurança no "m2" (fora do formato).
    assert_eq!(pareceres.len(), 2, "{v}");
    assert!(pareceres.iter().all(|p| p["modelo"] == "m"));
    assert_eq!(pareceres[0]["mudancas"].as_array().unwrap().len(), 3);
    assert_eq!(pareceres[0]["nao_fazer"][0], "mudar a assinatura");
    let recusas = v["recusas"].as_array().unwrap();
    assert_eq!(recusas.len(), 1, "{v}");
    assert!(
        recusas[0].as_str().unwrap().starts_with("segurança (m2)"),
        "{v}"
    );

    // Autor "m": todos os papéis vão para o m2, nenhum para o modelo do autor.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/enxame/conselho/revisao",
        Some(json!({"texto": texto, "bots": ["redator", "outro"], "autor_modelo": "m"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["pareceres"].as_array().unwrap().len(), 0, "{v}");
    assert_eq!(v["recusas"].as_array().unwrap().len(), 3, "{v}");

    // Só o modelo do autor disponível: não há conselho.
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/enxame/conselho/revisao",
        Some(json!({"texto": texto, "bots": ["redator"], "autor_modelo": "m"})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

/// O roteador visto por alguém de um tenant (por fora do `modo_local`, que então não age).
fn como(app: &Router, tenant: &str, sub: &str, papel: &str) -> Router {
    let i = zylos_gateway::identidade::Identidade {
        tenant: tenant.into(),
        dono: format!("{tenant}:{sub}"),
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
async fn cada_tenant_tem_as_suas_empresas() {
    let (d, st, local) = montar().await;
    let ana = como(&local, "acme", "ana", "operador");
    let bia = como(&local, "acme", "bia", "operador");
    let chefe = como(&local, "acme", "chefe", "admin");
    let leitor = como(&local, "acme", "leo", "leitor");
    let ze = como(&local, "../outra", "ze", "admin");
    let criar = Some(json!({"toml": REDACAO}));

    let (s, _) = pedir(&leitor, Method::POST, "/api/v1/empresas", criar.clone()).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, v) = pedir(&ana, Method::POST, "/api/v1/empresas", criar.clone()).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    // O mesmo nome no tenant local não colide.
    let (s, _) = pedir(&local, Method::POST, "/api/v1/empresas", criar.clone()).await;
    assert_eq!(s, StatusCode::CREATED);

    for (app, n) in [(&ana, 1), (&leitor, 1), (&ze, 0), (&local, 1)] {
        let (_, v) = pedir(app, Method::GET, "/api/v1/empresas", None).await;
        assert_eq!(v["empresas"].as_array().unwrap().len(), n, "{v}");
    }
    for uri in [
        "/api/v1/empresas/redacao",
        "/api/v1/empresas/redacao/quadro",
    ] {
        let (s, _) = pedir(&ze, Method::GET, uri, None).await;
        assert_eq!(s, StatusCode::NOT_FOUND, "{uri}");
    }
    let (s, _) = pedir(&ze, Method::DELETE, "/api/v1/empresas/redacao", None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    // Só a dona ou um admin do tenant troca ou apaga a empresa.
    let (s, _) = pedir(&bia, Method::PUT, "/api/v1/empresas/redacao", criar.clone()).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = pedir(&bia, Method::DELETE, "/api/v1/empresas/redacao", None).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = pedir(&chefe, Method::PUT, "/api/v1/empresas/redacao", criar).await;
    assert_eq!(s, StatusCode::OK);

    // A tarefa trabalhada vira uma execução do acme, que o tenant local não vê.
    let (s, v) = pedir(
        &ana,
        Method::POST,
        "/api/v1/empresas/redacao/tarefas",
        Some(json!({"titulo": "um", "cargo": "redator"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let id = v["id"].as_u64().unwrap();
    let uri = format!("/api/v1/empresas/redacao/tarefas/{id}/trabalhar");
    let (s, _) = pedir(&ze, Method::POST, &uri, None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, v) = pedir(&ana, Method::POST, &uri, None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let exec = v["execucao_id"].as_str().unwrap().to_string();
    let (s, _) = pedir(
        &ana,
        Method::GET,
        &format!("/api/v1/execucoes/{exec}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = pedir(
        &local,
        Method::GET,
        &format!("/api/v1/execucoes/{exec}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    // O pulso agendado acha a empresa do acme pelo nome do tenant guardado na pasta.
    assert!(d.path().join("empresas/.tenants/acme/tenant").is_file());
    assert!(!d.path().join("outra").exists());
    let com_pulso = REDACAO
        .replace("nome = \"redacao\"", "nome = \"pulsante\"")
        .replace(
            "bot = \"revisor\"\n",
            "bot = \"revisor\"\npulso = \"* * * * *\"\n",
        );
    let (s, v) = pedir(
        &ana,
        Method::POST,
        "/api/v1/empresas",
        Some(json!({"toml": com_pulso})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let disparados = zylos_gateway::empresas_api::disparar_pulsos(&st, chrono::Local::now());
    assert_eq!(disparados, vec!["acme|pulsante/revisor".to_string()]);

    // Instalar persona cria bot na instalação: só quem a administra.
    let (s, _) = pedir(
        &chefe,
        Method::POST,
        "/api/v1/personas/qualquer/instalar",
        Some(json!({"provedor": "falso", "modelo": "m"})),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn bots_prontos_lista_detalhe_e_instalacao() {
    let (d, _st, app) = montar().await;
    let (s, v) = pedir(&app, Method::GET, "/api/v1/bots-prontos", None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let lista = v["bots"].as_array().unwrap().clone();
    assert_eq!(lista.len(), zylos_empresa::bots_prontos::BOTS.len());
    let (s, _) = pedir(&app, Method::GET, "/api/v1/bots-prontos/nao-existe", None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let Some(primeiro) = lista.first() else {
        return;
    };
    let id = primeiro["id"].as_str().unwrap();
    let (s, v) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/bots-prontos/{id}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert!(v["alma"].as_str().unwrap().contains("## Como trabalho"));
    let url = format!("/api/v1/bots-prontos/{id}/instalar");
    let corpo = json!({"nome": "meu-pronto", "provedor": "falso", "modelo": "m"});
    let (s, v) = pedir(&app, Method::POST, &url, Some(corpo.clone())).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert!(d.path().join("bots/meu-pronto/ALMA.md").exists());
    let (s, _) = pedir(&app, Method::POST, &url, Some(corpo)).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}
