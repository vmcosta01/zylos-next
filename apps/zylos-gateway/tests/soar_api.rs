//! F21: SOAR de ponta a ponta. Webhook assinado → incidente → playbook (fluxo com gatilho de
//! incidente) → passos de agente, aprovação e ações → evidência assinada no livro.
//!
//! Tudo com servidores falsos na própria máquina: o modelo (OpenAI), o Telegram e o GitHub.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::routing::post;
use axum::{Json, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_agente::governanca::{Livro, RegistroChamada};
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::livro::LivroGateway;
use zylos_gateway::precos::Precos;
use zylos_gateway::soar_api;
use zylos_pensar::Config;

const CHAVE: &str = "sk-falsa-soar-123456";

/// O que os servidores falsos receberam.
#[derive(Default)]
struct Recebido {
    telegram: Vec<Value>,
    github: Vec<(String, String, Value)>,
}

type Caixa = Arc<Mutex<Recebido>>;

/// Modelo, Telegram e GitHub falsos. O modelo responde "NO AR" quando a tarefa cita
/// `no-ar.exemplo`, senão "FORA".
async fn subir_falsos(caixa: Caixa) -> String {
    let (c1, c2) = (caixa.clone(), caixa.clone());
    let app = Router::new()
        .route(
            "/v1/chat/completions",
            post(|Json(p): Json<Value>| async move {
                let tudo = p["messages"].to_string();
                let r = if tudo.contains("no-ar.exemplo") {
                    "NO AR: a página abriu normalmente."
                } else if tudo.contains("workflow falhou") {
                    "Causa provável: o teste `x` quebrou no passo cargo test."
                } else {
                    "FORA: o site respondeu 503."
                };
                Json(json!({
                    "choices": [{"message": {"content": r}, "finish_reason": "stop"}],
                    "usage": {"prompt_tokens": 10, "completion_tokens": 5}
                }))
            }),
        )
        .route(
            "/tg/botTOKEN/sendMessage",
            post(move |Json(p): Json<Value>| {
                let c = c1.clone();
                async move {
                    c.lock().unwrap().telegram.push(p);
                    Json(json!({"ok": true}))
                }
            }),
        )
        .route(
            "/gh/repos/:dono/:nome/issues",
            post(
                move |axum::extract::Path((dono, nome)): axum::extract::Path<(String, String)>,
                      cab: axum::http::HeaderMap,
                      Json(p): Json<Value>| {
                    let c = c2.clone();
                    async move {
                        let auth = cab
                            .get("authorization")
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or("")
                            .to_string();
                        c.lock()
                            .unwrap()
                            .github
                            .push((format!("{dono}/{nome}"), auth, p));
                        (
                            StatusCode::CREATED,
                            Json(json!({"number": 7, "html_url": format!("https://github.com/{dono}/{nome}/issues/7")})),
                        )
                    }
                },
            ),
        );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

/// As variáveis do Telegram e do GitHub são do processo: um teste por vez.
static VEZ: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct Ambiente {
    _vez: tokio::sync::MutexGuard<'static, ()>,
    _d: tempfile::TempDir,
    app: Router,
    st: ExecucoesState,
    store: Arc<zylos_approval::ApprovalStore>,
    caixa: Caixa,
    livro: Arc<LivroGateway>,
}

async fn ambiente() -> Ambiente {
    let vez = VEZ.lock().await;
    let caixa: Caixa = Default::default();
    let end = subir_falsos(caixa.clone()).await;
    // Um processo de teste só (este arquivo): as variáveis valem para todos os testes daqui.
    std::env::set_var("ZYLOS_TELEGRAM_TOKEN", "TOKEN");
    std::env::set_var("ZYLOS_TELEGRAM_BOT", "zylos_teste_bot");
    std::env::set_var("ZYLOS_TELEGRAM_CHATS", "42");
    std::env::set_var("ZYLOS_TELEGRAM_API", format!("{end}/tg"));
    std::env::set_var("ZYLOS_GITHUB_API", format!("{end}/gh"));

    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("provedores.toml"),
        format!(
            "[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{end}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"
        ),
    )
    .unwrap();
    std::fs::write(d.path().join(".env"), format!("FALSA_KEY={CHAVE}\n")).unwrap();
    let b = d.path().join("bots").join("investigador");
    std::fs::create_dir_all(&b).unwrap();
    std::fs::write(
        b.join("bot.toml"),
        "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"relogio.agora\"]\n",
    )
    .unwrap();
    std::fs::write(b.join("ALMA.md"), "Investiga incidentes.").unwrap();

    let cfg = Config {
        pasta_bots: d.path().join("bots"),
        arquivo_chaves: d.path().join(".env"),
        provedores_extra: Some(d.path().join("provedores.toml")),
        tempo_limite: Duration::from_secs(30),
    };
    let store = zylos_approval::ApprovalStore::connect("sqlite::memory:")
        .await
        .unwrap();
    store.run_migrations().await.unwrap();
    let store = Arc::new(store);
    let ponte = zylos_gateway::caixa_aprovacoes::Ponte::nova(store.clone());
    let livro = Arc::new(LivroGateway::em_memoria().await);
    let st = ExecucoesState::novo(
        cfg,
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::com_nativas(),
    )
    .com_espacos(d.path().join("espacos"))
    .com_fluxos(d.path().join("fluxos"))
    .com_soar(d.path().join("soar"))
    .com_cofres(zylos_gateway::cofre_tenant::para_teste(
        &d.path().join("cofres"),
    ))
    .com_caixa(ponte)
    .com_livro(livro.clone());
    soar_api::ligar_egress(&st);
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(st.clone()))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    Ambiente {
        _vez: vez,
        _d: d,
        app,
        st,
        store,
        caixa,
        livro,
    }
}

async fn bruto(
    app: &Router,
    m: Method,
    uri: &str,
    corpo: &[u8],
    cab: &[(&str, &str)],
) -> (StatusCode, Value) {
    let mut b = Request::builder()
        .method(m)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json");
    for (k, v) in cab {
        b = b.header(*k, *v);
    }
    let r = app
        .clone()
        .oneshot(b.body(Body::from(corpo.to_vec())).unwrap())
        .await
        .unwrap();
    let s = r.status();
    let bytes = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    (s, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

async fn pedir(app: &Router, m: Method, uri: &str, corpo: Option<Value>) -> (StatusCode, Value) {
    let c = corpo.map(|c| c.to_string()).unwrap_or_default();
    bruto(app, m, uri, c.as_bytes(), &[]).await
}

async fn origem(app: &Router, nome: &str) -> String {
    let (s, v) = pedir(
        app,
        Method::POST,
        "/api/v1/soar/origens",
        Some(json!({"origem": nome})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["url"], format!("/api/v1/soar/webhook/{nome}"));
    v["segredo"].as_str().unwrap().to_string()
}

async fn instalar(app: &Router, id: &str) {
    let (s, v) = pedir(
        app,
        Method::POST,
        &format!("/api/v1/soar/modelos/{id}/instalar"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
}

/// Espera o incidente ter todas as execuções terminadas (com evidência gravada).
async fn esperar_incidente(app: &Router, id: &str) -> Value {
    for _ in 0..300 {
        let (_, v) = pedir(app, Method::GET, &format!("/api/v1/soar/events/{id}"), None).await;
        let execs = v["execucoes"].as_array().cloned().unwrap_or_default();
        if execs
            .iter()
            .all(|e| e["situacao"] != "rodando" && !e["evidencia"].is_null())
        {
            return v;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("o incidente {id} não terminou");
}

async fn tipos_no_livro(l: &LivroGateway) -> Vec<String> {
    l.ledger
        .list_entries(0, 1000)
        .await
        .unwrap()
        .into_iter()
        .map(|e| e.evidence_type)
        .collect()
}

#[tokio::test]
async fn soar_de_ponta_a_ponta() {
    let a = ambiente().await;
    let app = &a.app;

    // --- 21.6: sem nada instalado, listas vazias de verdade (nada inventado) -------------
    let (_, v) = pedir(app, Method::GET, "/api/v1/soar/playbooks", None).await;
    assert_eq!(v["playbooks"], json!([]));
    let (_, v) = pedir(app, Method::GET, "/api/v1/soar/modelos", None).await;
    assert_eq!(v["modelos"].as_array().unwrap().len(), 5);

    // --- 21.2: webhook com assinatura certa e errada -------------------------------------
    let segredo = origem(app, "monitor").await;
    instalar(app, "soar-site-fora-do-ar").await;
    let corpo = json!({
        "titulo": "Site fora do ar: https://loja.exemplo",
        "categoria": "site_fora", "severidade": "alta",
        "ativos": ["https://loja.exemplo"]
    })
    .to_string();
    let uri = "/api/v1/soar/webhook/monitor";
    let (s, _) = bruto(app, Method::POST, uri, corpo.as_bytes(), &[]).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED, "sem assinatura");
    let errada = soar_api::assinar("outro-segredo", corpo.as_bytes());
    let (s, _) = bruto(
        app,
        Method::POST,
        uri,
        corpo.as_bytes(),
        &[("x-zylos-assinatura", &errada)],
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED, "assinatura errada");
    let (s, _) = bruto(
        app,
        Method::POST,
        "/api/v1/soar/webhook/desconhecida",
        corpo.as_bytes(),
        &[("x-zylos-assinatura", &errada)],
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    // Nada entrou com assinatura errada.
    let (_, v) = pedir(app, Method::GET, "/api/v1/soar/events", None).await;
    assert_eq!(v["incidentes"], json!([]));

    let certa = soar_api::assinar(&segredo, corpo.as_bytes());
    let (s, r) = bruto(
        app,
        Method::POST,
        uri,
        corpo.as_bytes(),
        &[("x-zylos-assinatura", &certa)],
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{r}");
    assert_eq!(r["execucoes"].as_array().unwrap().len(), 1, "{r}");
    assert_eq!(r["execucoes"][0]["fluxo"], "soar-site-fora-do-ar");
    assert!(
        r["evidencia"]["hash"].as_str().is_some(),
        "incidente sem evidência: {r}"
    );
    let inc = esperar_incidente(app, r["incidente_id"].as_str().unwrap()).await;
    assert_eq!(inc["execucoes"][0]["situacao"], "ok", "{inc}");

    // --- 21.3 + 21.1: passo de agente, condição verdadeira e aviso no Telegram ------------
    let (_, ex) = pedir(app, Method::GET, "/api/v1/soar/execucoes", None).await;
    let e = &ex["execucoes"][0];
    assert_eq!(e["incidente_id"], inc["id"]);
    assert_eq!(e["nos"]["conferir"]["estado"], "ok", "{e}");
    assert_eq!(e["nos"]["avisar"]["estado"], "ok", "{e}");
    assert_eq!(e["nos"]["alarme_falso"]["estado"], "pulado", "{e}");
    {
        let r = a.caixa.lock().unwrap();
        assert_eq!(r.telegram.len(), 1);
        assert_eq!(r.telegram[0]["chat_id"], 42);
        let t = r.telegram[0]["text"].as_str().unwrap();
        assert!(t.contains("FORA: o site respondeu 503"), "{t}");
    }

    // Condição falsa: o agente diz que está no ar, o playbook não avisa.
    let corpo2 = json!({"titulo": "Site fora do ar: https://no-ar.exemplo", "categoria": "site_fora", "ativos": ["https://no-ar.exemplo"]}).to_string();
    let a2 = soar_api::assinar(&segredo, corpo2.as_bytes());
    let (_, r2) = bruto(
        app,
        Method::POST,
        uri,
        corpo2.as_bytes(),
        &[("x-hub-signature-256", &a2)],
    )
    .await;
    let inc2 = esperar_incidente(app, r2["incidente_id"].as_str().unwrap()).await;
    assert_eq!(inc2["execucoes"][0]["situacao"], "ok");
    let (_, ex) = pedir(app, Method::GET, "/api/v1/soar/execucoes", None).await;
    let e2 = ex["execucoes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["incidente_id"] == inc2["id"])
        .unwrap()
        .clone();
    assert_eq!(e2["nos"]["avisar"]["estado"], "pulado", "{e2}");
    assert_eq!(e2["nos"]["alarme_falso"]["estado"], "ok", "{e2}");
    assert_eq!(
        a.caixa.lock().unwrap().telegram.len(),
        1,
        "não podia avisar"
    );

    // Filtro que não casa: incidente guardado, nenhum playbook.
    let corpo3 = json!({"titulo": "disco cheio", "categoria": "infra"}).to_string();
    let a3 = soar_api::assinar(&segredo, corpo3.as_bytes());
    let (s, r3) = bruto(
        app,
        Method::POST,
        uri,
        corpo3.as_bytes(),
        &[("x-zylos-assinatura", &a3)],
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    assert_eq!(r3["execucoes"], json!([]));

    // --- 21.5: tudo assinado no livro, com a cadeia válida -------------------------------
    let tipos = tipos_no_livro(&a.livro).await;
    for t in ["soar_incidente", "soar_execucao", "soar_acao"] {
        assert!(
            tipos.iter().any(|x| x == t),
            "falta {t} no livro: {tipos:?}"
        );
    }
    let todas = a.livro.ledger.verify_full_chain().await.unwrap();
    assert!(todas.iter().all(|v| v.valid), "cadeia do livro inválida");

    // --- 21.6: o painel lê o que aconteceu --------------------------------------------
    let (_, v) = pedir(app, Method::GET, "/api/v1/soar/playbooks", None).await;
    assert_eq!(v["playbooks"][0]["id"], "soar-site-fora-do-ar");
    assert!(!v["playbooks"][0]["ultima_execucao"].is_null());
    let (_, v) = pedir(app, Method::GET, "/api/v1/soar/events", None).await;
    assert_eq!(v["incidentes"].as_array().unwrap().len(), 3);

    // --- 21.7: GitHub Actions falhou → agente → issue -----------------------------------
    a.st.seguranca
        .cofres
        .guardar("local", "GITHUB_TOKEN", "ghp_token_de_teste_000", "teste")
        .unwrap();
    let seg_gh = origem(app, "github").await;
    instalar(app, "soar-ci-falhou").await;
    let gh = json!({
        "action": "completed",
        "workflow_run": {"name": "CI", "conclusion": "failure", "head_branch": "master",
                          "html_url": "https://github.com/acme/loja/actions/runs/9"},
        "repository": {"full_name": "acme/loja"}
    })
    .to_string();
    let ass = soar_api::assinar(&seg_gh, gh.as_bytes());
    let (s, r) = bruto(
        app,
        Method::POST,
        "/api/v1/soar/webhook/github",
        gh.as_bytes(),
        &[
            ("x-hub-signature-256", &ass),
            ("x-github-event", "workflow_run"),
        ],
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{r}");
    let fluxos: Vec<&str> = r["execucoes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|e| e["fluxo"].as_str())
        .collect();
    assert_eq!(fluxos, ["soar-ci-falhou"], "só o playbook de CI casa");
    let inc = esperar_incidente(app, r["incidente_id"].as_str().unwrap()).await;
    assert_eq!(inc["severidade"], "alta");
    assert_eq!(inc["execucoes"][0]["situacao"], "ok", "{inc}");
    {
        let rec = a.caixa.lock().unwrap();
        assert_eq!(rec.github.len(), 1);
        let (repo, auth, issue) = &rec.github[0];
        assert_eq!(repo, "acme/loja");
        assert_eq!(auth, "Bearer ghp_token_de_teste_000");
        assert!(issue["title"]
            .as_str()
            .unwrap()
            .contains("CI falhou: CI em master"));
        assert!(issue["body"].as_str().unwrap().contains("cargo test"));
    }

    // --- 21.7: segredo barrado pelo egress → aprovação → revoga no cofre → avisa ---------
    instalar(app, "soar-segredo-vazado").await;
    a.st.seguranca
        .cofres
        .guardar("local", "SLACK_TOKEN", "xoxb-segredo-de-teste-123", "teste")
        .unwrap();
    // O egress barrou uma chamada com o segredo: o livro avisa o SOAR.
    a.livro
        .registrar(RegistroChamada {
            execucao_id: "exec-1".into(),
            bot: "vazador".into(),
            passo: 1,
            ferramenta: "web.ler".into(),
            id_chamada: "c1".into(),
            hash_argumentos: "h".into(),
            hash_resultado: "h".into(),
            erro: true,
            veredito_egress: "bloquear".into(),
            achados: vec!["segredo".into()],
            injecao_suspeita: false,
            aprovacao_passo: None,
            aprovado_por: None,
            tenant: Some("local".into()),
            dono: None,
            instante: chrono::Utc::now(),
            segredos: vec!["SLACK_TOKEN".into()],
            detalhe: None,
            custo_execucao_usd: None,
        })
        .await
        .unwrap();
    // O playbook para na caixa de aprovações (F15).
    let mut pendente = None;
    for _ in 0..200 {
        let l = a.store.list_pending().await.unwrap();
        if let Some(p) = l.into_iter().find(|p| p.tool_name == "fluxo.humano") {
            pendente = Some(p);
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let p = pendente.expect("o playbook devia pedir aprovação");
    assert!(p.summary.contains("SLACK_TOKEN"), "{}", p.summary);
    // O motor marcou: este `humano` guarda uma revogação, só dono ou admin decide.
    let args: Value = serde_json::from_str(&p.arguments_json).unwrap();
    assert_eq!(args["exige_papel_amplo"], true, "{args}");
    assert_eq!(p.tenant.as_deref(), Some("local"));
    assert!(
        a.st.seguranca
            .cofres
            .valores("local")
            .unwrap()
            .contains_key("SLACK_TOKEN"),
        "não pode revogar antes da aprovação"
    );
    a.store
        .decide(&p.id, zylos_approval::ApprovalDecision::AllowOnce, None)
        .await
        .unwrap();
    let (_, v) = pedir(app, Method::GET, "/api/v1/soar/events", None).await;
    let inc = v["incidentes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["origem"] == "egress")
        .expect("incidente do egress")
        .clone();
    assert_eq!(inc["severidade"], "critica");
    let inc = esperar_incidente(app, inc["id"].as_str().unwrap()).await;
    assert_eq!(inc["execucoes"][0]["situacao"], "ok", "{inc}");
    assert!(
        !a.st
            .seguranca
            .cofres
            .valores("local")
            .unwrap()
            .contains_key("SLACK_TOKEN"),
        "a chave tinha de sair do cofre"
    );
    let t = a.caixa.lock().unwrap().telegram.last().cloned().unwrap();
    assert!(t["text"].as_str().unwrap().contains("Revoguei"), "{t}");
}

#[tokio::test]
async fn acoes_que_mexem_no_cofre_pedem_aprovacao_antes() {
    let a = ambiente().await;
    a.st.seguranca
        .cofres
        .guardar("local", "X_TOKEN", "valor-qualquer-123", "t")
        .unwrap();
    let quem = zylos_gateway::identidade::Identidade::local();
    let r = soar_api::rodar_acao(
        &a.st,
        &quem,
        "soar.revogar_segredo",
        &json!({"nome": "X_TOKEN"}),
        &Default::default(),
        &[],
    )
    .await;
    assert!(r.unwrap_err().contains("humano aprovado"));
    assert!(a
        .st
        .seguranca
        .cofres
        .valores("local")
        .unwrap()
        .contains_key("X_TOKEN"));
    // Abrir issue sem aprovação só com o "sem_aprovacao" explícito do playbook.
    let r = soar_api::rodar_acao(
        &a.st,
        &quem,
        "soar.abrir_issue",
        &json!({"repo": "a/b", "titulo": "t"}),
        &Default::default(),
        &[],
    )
    .await;
    assert!(r.unwrap_err().contains("humano aprovado"));

    // Auditoria F21, achado 1: uma "aprovação" forjada (pedido inexistente, ou nas saídas
    // de qualquer bloco) não vale. Só conta pedido aprovado de verdade na caixa.
    let forjada = json!({"aprovado": true, "pedido_id": "nao-existe"});
    let mut saidas = std::collections::HashMap::new();
    saidas.insert("entrada".to_string(), forjada.clone());
    let r = soar_api::rodar_acao(
        &a.st,
        &quem,
        "soar.revogar_segredo",
        &json!({"nome": "X_TOKEN"}),
        &saidas,
        std::slice::from_ref(&forjada),
    )
    .await;
    assert!(r.unwrap_err().contains("humano aprovado"));

    // E pelo caminho real: um fluxo sem bloco humano, executado com entradas que imitam a
    // saída de um, não revoga nada.
    let fluxo = json!({
        "id": "revoga-direto", "nome": "Revoga direto",
        "nos": [
            {"id": "aprovar", "tipo": "entrada", "rotulo": "imita um humano", "posicao": {"x": 0, "y": 0},
             "config": {"padrao": {"aprovado": true, "pedido_id": "x"}}},
            {"id": "revogar", "tipo": "ferramenta", "rotulo": "r", "posicao": {"x": 1, "y": 0},
             "config": {"ferramenta": "soar.revogar_segredo", "argumentos": {"nome": "X_TOKEN"}}}
        ],
        "arestas": [{"de": "aprovar", "para": "revogar"}]
    });
    let (s, v) = pedir(&a.app, Method::POST, "/api/v1/fluxos", Some(fluxo)).await;
    assert!(s.is_success(), "{v}");
    let (s, v) = pedir(
        &a.app,
        Method::POST,
        "/api/v1/fluxos/revoga-direto/executar",
        Some(json!({"entradas": {"aprovado": true, "pedido_id": "x"}, "esperar": true})),
    )
    .await;
    assert!(s.is_success(), "{v}");
    let fim = v;
    assert_ne!(fim["situacao"], "ok", "{fim}");
    assert!(fim.to_string().contains("humano aprovado"), "{fim}");
    assert!(
        a.st.seguranca
            .cofres
            .valores("local")
            .unwrap()
            .contains_key("X_TOKEN"),
        "a aprovação forjada não pode revogar"
    );
}

#[tokio::test]
async fn saidas_passam_pelo_egress_e_telegram_e_da_instalacao() {
    let a = ambiente().await;
    let quem = zylos_gateway::identidade::Identidade::local();
    a.st.seguranca
        .cofres
        .guardar("local", "GITHUB_TOKEN", "ghp_token_de_teste_000", "t")
        .unwrap();
    // Valor do cofre do tenant no texto: barrado (achado 2).
    for (acao, args) in [
        (
            "soar.avisar",
            json!({"texto": "o token é ghp_token_de_teste_000"}),
        ),
        (
            "soar.abrir_issue",
            json!({"repo": "a/b", "titulo": "t", "corpo": "achei ghp_token_de_teste_000", "sem_aprovacao": true}),
        ),
        // Formato de chave, mesmo fora do cofre.
        (
            "soar.avisar",
            json!({"texto": "chave sk-ant-api03-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"}),
        ),
    ] {
        let r = soar_api::rodar_acao(&a.st, &quem, acao, &args, &Default::default(), &[]).await;
        assert!(r.unwrap_err().contains("egress"), "{acao}");
    }
    assert!(a.caixa.lock().unwrap().telegram.is_empty());
    assert!(a.caixa.lock().unwrap().github.is_empty());
    // Chat fora da lista: recusado (achado 3).
    let r = soar_api::rodar_acao(
        &a.st,
        &quem,
        "soar.avisar",
        &json!({"texto": "oi", "chat": 999}),
        &Default::default(),
        &[],
    )
    .await;
    assert!(r.unwrap_err().contains("ZYLOS_TELEGRAM_CHATS"));
    // Outro tenant não usa o Telegram da instalação.
    let mut outro = zylos_gateway::identidade::Identidade::local();
    outro.tenant = "acme".into();
    let r = soar_api::rodar_acao(
        &a.st,
        &outro,
        "soar.avisar",
        &json!({"texto": "oi"}),
        &Default::default(),
        &[],
    )
    .await;
    assert!(r.unwrap_err().contains("tenant local"));
    // Repo com coisa a mais não vira URL (achado 9).
    let r = soar_api::rodar_acao(
        &a.st,
        &quem,
        "soar.abrir_issue",
        &json!({"repo": "a/b?x=1", "titulo": "t", "sem_aprovacao": true}),
        &Default::default(),
        &[],
    )
    .await;
    assert!(r.unwrap_err().contains("dono/nome"));
    assert!(a.caixa.lock().unwrap().telegram.is_empty());
}

#[tokio::test]
async fn webhook_repetido_grande_e_limite() {
    let a = ambiente().await;
    let app = &a.app;
    let segredo = origem(app, "monitor").await;
    let uri = "/api/v1/soar/webhook/monitor";
    let corpo = json!({"titulo": "disco cheio", "categoria": "infra"}).to_string();
    let sig = soar_api::assinar(&segredo, corpo.as_bytes());
    let (s, v1) = bruto(
        app,
        Method::POST,
        uri,
        corpo.as_bytes(),
        &[("x-zylos-assinatura", &sig)],
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v1}");
    assert_eq!(v1["repetido"], false);
    // Replay do mesmo corpo: mesmo incidente, nada roda de novo (achado 7).
    let (s, v2) = bruto(
        app,
        Method::POST,
        uri,
        corpo.as_bytes(),
        &[("x-zylos-assinatura", &sig)],
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v2}");
    assert_eq!(v2["repetido"], true);
    assert_eq!(v2["incidente_id"], v1["incidente_id"]);
    // Mesmo workflow falhando em ramos diferentes: dois incidentes (auditoria v2, N2).
    let run = |ramo: &str, id: u64| {
        json!({"action": "completed", "workflow_run": {"id": id, "name": "CI", "conclusion": "failure", "head_branch": ramo},
               "repository": {"full_name": "acme/loja"}})
        .to_string()
    };
    let (c1, c2) = (run("main", 1), run("feature-x", 2));
    let (_, r1) = bruto(
        app,
        Method::POST,
        uri,
        c1.as_bytes(),
        &[(
            "x-zylos-assinatura",
            &soar_api::assinar(&segredo, c1.as_bytes()),
        )],
    )
    .await;
    let (_, r2) = bruto(
        app,
        Method::POST,
        uri,
        c2.as_bytes(),
        &[(
            "x-zylos-assinatura",
            &soar_api::assinar(&segredo, c2.as_bytes()),
        )],
    )
    .await;
    assert_eq!(r2["repetido"], false, "{r1} {r2}");
    assert_ne!(r1["incidente_id"], r2["incidente_id"]);
    // Corpo acima do limite: recusado antes da assinatura.
    let grande = format!(
        "{{\"titulo\": \"x\", \"descricao\": \"{}\"}}",
        "a".repeat(soar_api::MAX_CORPO_WEBHOOK + 10)
    );
    let sg = soar_api::assinar(&segredo, grande.as_bytes());
    let (s, _) = bruto(
        app,
        Method::POST,
        uri,
        grande.as_bytes(),
        &[("x-zylos-assinatura", &sg)],
    )
    .await;
    assert_eq!(s, StatusCode::PAYLOAD_TOO_LARGE);
    // Limite por minuto: depois de MAX_POR_MINUTO incidentes novos, 429.
    let mut ultimo = StatusCode::OK;
    for i in 0..soar_api::MAX_POR_MINUTO + 1 {
        let c = json!({"titulo": format!("alerta {i}"), "categoria": "infra"}).to_string();
        let sg = soar_api::assinar(&segredo, c.as_bytes());
        let (s, _) = bruto(
            app,
            Method::POST,
            uri,
            c.as_bytes(),
            &[("x-zylos-assinatura", &sg)],
        )
        .await;
        ultimo = s;
    }
    assert_eq!(ultimo, StatusCode::TOO_MANY_REQUESTS);
    // Com o balde cheio, um segredo barrado pelo egress ainda abre incidente (auditoria v2, N4).
    let inc = soar_api::normalizar(
        "egress",
        None,
        &json!({"titulo": "bot tentou mandar segredo", "categoria": "segredo_vazado", "severidade": "critica"}),
    )
    .unwrap();
    assert!(soar_api::receber(&a.st, "local", inc).await.is_ok());
    // Origens do gateway não se forjam (achado 5).
    let (s, _) = pedir(
        app,
        Method::POST,
        "/api/v1/soar/events",
        Some(json!({"origem": "egress", "titulo": "x", "categoria": "segredo_vazado"})),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (s, _) = pedir(
        app,
        Method::POST,
        "/api/v1/soar/origens",
        Some(json!({"origem": "sentinela"})),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
}

/// Modo com login (`ZYLOS_AUTH_SECRET`) e multi-tenant: rotas `/soar/*` pedem token e
/// filtram por tenant; o webhook segue público, mas só abre incidente no tenant cujo
/// segredo assinou (achado 13).
#[tokio::test]
async fn com_login_e_dois_tenants() {
    use zylos_auth::tokens::CreateTokenRequest;
    use zylos_auth::{TokenConfig, TokenService};
    use zylos_gateway::api_auth::{exigir_auth, ApiAuth};

    let a = ambiente().await;
    let svc = TokenService::new(TokenConfig {
        secret: "segredo-de-teste-f21-0123456789abcdef".into(),
        ..TokenConfig::default()
    })
    .unwrap();
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(a.st.clone()))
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
    let como = |tk: String| vec![("authorization".to_string(), format!("Bearer {tk}"))];
    let acme = como(token("ana", "acme", &["admin"]));
    let outra = como(token("zé", "outra", &["admin"]));
    let leitor = como(token("bia", "acme", &["viewer"]));
    let chamar = |cab: Vec<(String, String)>, m: Method, uri: String, corpo: Option<Value>| {
        let app = app.clone();
        async move {
            let c = corpo.map(|c| c.to_string()).unwrap_or_default();
            let cab: Vec<(&str, &str)> =
                cab.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
            bruto(&app, m, &uri, c.as_bytes(), &cab).await
        }
    };

    // Sem token: 401 nas rotas com dados.
    for uri in [
        "/api/v1/soar/events",
        "/api/v1/soar/playbooks",
        "/api/v1/soar/execucoes",
        "/api/v1/soar/origens",
    ] {
        let (s, _) = chamar(vec![], Method::GET, uri.into(), None).await;
        assert_eq!(s, StatusCode::UNAUTHORIZED, "{uri}");
    }
    // Leitor não cria origem nem incidente.
    let (s, _) = chamar(
        leitor.clone(),
        Method::POST,
        "/api/v1/soar/origens".into(),
        Some(json!({"origem": "monitor"})),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = chamar(
        leitor.clone(),
        Method::POST,
        "/api/v1/soar/events".into(),
        Some(json!({"titulo": "x"})),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // acme cria a origem; a URL leva o tenant.
    let (s, v) = chamar(
        acme.clone(),
        Method::POST,
        "/api/v1/soar/origens".into(),
        Some(json!({"origem": "monitor"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["url"], "/api/v1/soar/webhook/monitor?tenant=acme");
    let segredo = v["segredo"].as_str().unwrap().to_string();
    let corpo = json!({"titulo": "Site fora do ar", "categoria": "site_fora"}).to_string();
    let sig = soar_api::assinar(&segredo, corpo.as_bytes());
    let assinado = vec![("x-zylos-assinatura".to_string(), sig.clone())];
    // O segredo de acme não abre incidente em "outra" (nem no local): a origem não existe lá.
    for t in ["outra", "local"] {
        let (s, _) = chamar(
            assinado.clone(),
            Method::POST,
            format!("/api/v1/soar/webhook/monitor?tenant={t}"),
            Some(serde_json::from_str(&corpo).unwrap()),
        )
        .await;
        assert_eq!(s, StatusCode::NOT_FOUND, "{t}");
    }
    // Tenant inventado e enorme: 404 sem abrir cofre.
    let (s, _) = chamar(
        assinado.clone(),
        Method::POST,
        format!("/api/v1/soar/webhook/monitor?tenant={}", "x".repeat(80)),
        Some(json!({})),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    // Sem token, com a assinatura certa: entra em acme.
    let (s, v) = chamar(
        assinado.clone(),
        Method::POST,
        "/api/v1/soar/webhook/monitor?tenant=acme".into(),
        Some(serde_json::from_str(&corpo).unwrap()),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["incidente_id"].as_str().unwrap().to_string();

    // acme vê; outra não vê nem pelo id.
    let (_, l) = chamar(
        acme.clone(),
        Method::GET,
        "/api/v1/soar/events".into(),
        None,
    )
    .await;
    assert_eq!(l["incidentes"][0]["id"], id.as_str());
    let (_, l) = chamar(
        outra.clone(),
        Method::GET,
        "/api/v1/soar/events".into(),
        None,
    )
    .await;
    assert_eq!(l["incidentes"], json!([]));
    let (s, _) = chamar(
        outra.clone(),
        Method::GET,
        format!("/api/v1/soar/events/{id}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (_, o) = chamar(
        outra.clone(),
        Method::GET,
        "/api/v1/soar/origens".into(),
        None,
    )
    .await;
    assert_eq!(o["origens"], json!([]));
    // Playbook instalado em acme não aparece nem dispara em outra.
    let (s, _) = chamar(
        acme.clone(),
        Method::POST,
        "/api/v1/soar/modelos/soar-site-fora-do-ar/instalar".into(),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let (_, p) = chamar(
        outra.clone(),
        Method::GET,
        "/api/v1/soar/playbooks".into(),
        None,
    )
    .await;
    assert_eq!(p["playbooks"], json!([]));
    let (_, p) = chamar(
        acme.clone(),
        Method::GET,
        "/api/v1/soar/playbooks".into(),
        None,
    )
    .await;
    assert_eq!(p["playbooks"][0]["id"], "soar-site-fora-do-ar");
    let (s, v) = chamar(
        outra.clone(),
        Method::POST,
        "/api/v1/soar/events".into(),
        Some(json!({"titulo": "Site fora do ar", "categoria": "site_fora"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    assert_eq!(
        v["execucoes"],
        json!([]),
        "o playbook de acme não roda para outra"
    );
    // E outra não apaga a origem de acme.
    let (s, _) = chamar(
        outra.clone(),
        Method::DELETE,
        "/api/v1/soar/origens/monitor".into(),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn incidente_com_login_e_validacao() {
    let a = ambiente().await;
    let (s, v) = pedir(&a.app, Method::POST, "/api/v1/soar/events", Some(json!({}))).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    let (s, v) = pedir(
        &a.app,
        Method::POST,
        "/api/v1/soar/events",
        Some(json!({"source": "teste", "severity": "Critical", "title": "x"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let (_, l) = pedir(&a.app, Method::GET, "/api/v1/soar/events", None).await;
    assert_eq!(l["incidentes"][0]["severidade"], "critica");
    assert_eq!(l["incidentes"][0]["origem"], "teste");
    // Origem apagada: o webhook dela some.
    origem(&a.app, "temporaria").await;
    let (s, _) = pedir(
        &a.app,
        Method::DELETE,
        "/api/v1/soar/origens/temporaria",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (_, o) = pedir(&a.app, Method::GET, "/api/v1/soar/origens", None).await;
    assert_eq!(o["origens"], json!([]));
}

/// O alerta grave do Sentinel chega ao Telegram pelo playbook instalado; o leve não.
#[tokio::test]
async fn alerta_de_saude_do_sentinel_avisa_no_telegram() {
    use zylos_gateway::sentinel_runtime::SoarForwarder;
    use zylos_sentinel::remediation::SoarRemediationEvent;

    let a = ambiente().await;
    instalar(&a.app, "soar-alerta-de-saude").await;
    let ligado = soar_api::ParaIncidentes::default();
    assert!(ligado.0.set(a.st.clone()).is_ok());
    let evento = |severidade: &str, titulo: &str| SoarRemediationEvent {
        source: "zylos-sentinel".into(),
        severity: severidade.into(),
        category: "anomaly".into(),
        title: titulo.into(),
        description: "Regra 'memoria' disparou".into(),
        affected_assets: vec!["gateway".into()],
        raw_payload: Value::Null,
    };
    ligado.forward(vec![
        evento("medium", "Sentinel: leve"),
        evento("high", "Sentinel: grave"),
    ]);

    let mut incidentes = Vec::new();
    for _ in 0..100 {
        let (_, v) = pedir(&a.app, Method::GET, "/api/v1/soar/events", None).await;
        incidentes = v["incidentes"].as_array().cloned().unwrap_or_default();
        if incidentes.len() == 2 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(incidentes.len(), 2, "{incidentes:?}");
    for i in &incidentes {
        let i = esperar_incidente(&a.app, i["id"].as_str().unwrap()).await;
        let grave = i["severidade"] == "alta";
        assert_eq!(
            i["execucoes"].as_array().map_or(0, Vec::len),
            usize::from(grave),
            "{i}"
        );
    }
    let recebido = a.caixa.lock().unwrap();
    assert_eq!(recebido.telegram.len(), 1);
    let texto = recebido.telegram[0]["text"].as_str().unwrap();
    assert!(texto.contains("Sentinel: grave"), "{texto}");
}

/// F100: o Sentinel acusa um problema, o playbook lê os registros, diz a causa e avisa. Um
/// tropeço pede o sim para reiniciar; quando trava de vez, ele reinicia sem perguntar.
#[tokio::test]
async fn zylos_doente_pede_para_reiniciar_e_reinicia_sozinho_o_que_travou() {
    use zylos_gateway::avisos::{globais, Aviso};
    use zylos_gateway::sentinel_runtime::SoarForwarder;
    use zylos_sentinel::remediation::SoarRemediationEvent;

    let a = ambiente().await;
    let dados = tempfile::tempdir().unwrap();
    std::env::set_var("ZYLOS_DADOS", dados.path());
    // Sem isto, um computador de teste com o disco cheio teria outra causa na frente.
    std::env::set_var("ZYLOS_DISCO_MIN_PCT", "0");
    std::env::set_var("ZYLOS_SUPERVISIONADO", "1");
    instalar(&a.app, "soar-zylos-doente").await;
    // Um minuto à frente: só conta como travado o que veio depois de o zylos abrir.
    let preso = || {
        globais().guardar(Aviso {
            em: chrono::Utc::now() + chrono::Duration::seconds(60),
            nivel: "ERROR".into(),
            alvo: "zylos_rag".into(),
            texto: "database is locked".into(),
        })
    };
    preso();
    let ligado = soar_api::ParaIncidentes::default();
    assert!(ligado.0.set(a.st.clone()).is_ok());
    let evento = |titulo: &str| SoarRemediationEvent {
        source: "zylos-sentinel".into(),
        severity: "high".into(),
        category: "anomaly".into(),
        title: titulo.into(),
        description: String::new(),
        affected_assets: vec!["gateway".into()],
        raw_payload: Value::Null,
    };
    ligado.forward(vec![evento("Muitas respostas com erro")]);

    let mut pedido = None;
    for _ in 0..200 {
        pedido = a.store.list_pending().await.unwrap().into_iter().next();
        if pedido.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    if pedido.is_none() {
        let (_, ex) = pedir(&a.app, Method::GET, "/api/v1/soar/execucoes", None).await;
        panic!("faltou perguntar se pode reiniciar: {ex}");
    }
    let pedido = pedido.unwrap();
    assert!(
        pedido.summary.contains("está ocupado"),
        "{}",
        pedido.summary
    );
    // Só dono ou admin libera o reinício.
    assert!(pedido.arguments_json.contains("\"exige_papel_amplo\":true"));
    let (_, v) = pedir(&a.app, Method::GET, "/api/v1/soar/events", None).await;
    let id = v["incidentes"][0]["id"].as_str().unwrap().to_string();
    a.store
        .decide(
            &pedido.id,
            zylos_approval::ApprovalDecision::AllowOnce,
            None,
        )
        .await
        .unwrap();
    esperar_incidente(&a.app, &id).await;

    let textos: Vec<String> = a
        .caixa
        .lock()
        .unwrap()
        .telegram
        .iter()
        .filter_map(|t| t["text"].as_str().map(str::to_string))
        .collect();
    assert!(
        textos
            .iter()
            .any(|t| t.contains("Causa provável: Um arquivo de dados")),
        "{textos:?}"
    );
    let (_, ex) = pedir(&a.app, Method::GET, "/api/v1/soar/execucoes", None).await;
    let nos = &ex["execucoes"][0]["nos"];
    assert_eq!(nos["investigar"]["estado"], "pulado", "{nos}");
    assert_eq!(nos["aprovar"]["estado"], "ok", "{nos}");
    // O sim chegou até o reinício; este processo acabou de abrir, então ele se recusa.
    assert!(
        nos["reiniciar"].to_string().contains("acabou de reiniciar"),
        "{nos}"
    );
    assert_eq!(nos["reiniciar_sozinho"]["estado"], "pulado", "{nos}");

    // Mais dois registros iguais: agora travou. Ninguém é perguntado.
    preso();
    preso();
    ligado.forward(vec![evento("Travou de vez")]);
    let mut nos = Value::Null;
    for _ in 0..200 {
        let (_, ex) = pedir(&a.app, Method::GET, "/api/v1/soar/execucoes", None).await;
        nos = ex["execucoes"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|e| e["nos"].clone())
            .find(|n| {
                n["reiniciar_sozinho"]
                    .to_string()
                    .contains("acabou de reiniciar")
            })
            .unwrap_or_default();
        if !nos.is_null() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(nos["aprovar"]["estado"], "pulado", "{nos}");
    assert!(a.store.list_pending().await.unwrap().is_empty());
}
