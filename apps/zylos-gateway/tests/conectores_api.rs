//! Conectores (85.11) contra um serviço simulado: login, tipo de cada ação e desconexão.

use std::sync::{Arc, Mutex};

use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use zylos_ferramentas::conectores::{achar, catalogo, Conector, TipoAcao};
use zylos_ferramentas::mcp_oauth::FICHA_DO_ZYLOS;
use zylos_ferramentas::Registro;
use zylos_gateway::conectores_api::{conectar, desconectar};
use zylos_gateway::execucoes_api::ExecucoesState;
use zylos_pensar::Config;

/// Endereço do servidor simulado, para os metadados que ele devolve.
type Base = Arc<Mutex<String>>;

/// `ZYLOS_MCP_OAUTH_DIR` vale para o processo inteiro: um teste com login por vez.
static PASTA_DOS_LOGINS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Uma ação de cada tipo, e uma sem dica nenhuma.
async fn mcp(State(b): State<Base>, cab: HeaderMap, Json(v): Json<Value>) -> Response {
    if cab.get("authorization").is_none_or(|a| a != "Bearer t1") {
        let base = b.lock().unwrap().clone();
        let quem = format!(r#"Bearer resource_metadata="{base}/recurso""#);
        return (StatusCode::UNAUTHORIZED, [("WWW-Authenticate", quem)]).into_response();
    }
    responder(&v)
}

/// Como o da Atlassian: pede login sem dizer onde estão os metadados.
async fn mcp_sem_metadados(b: State<Base>, cab: HeaderMap, v: Json<Value>) -> Response {
    let mut r = mcp(b, cab, v).await;
    r.headers_mut().remove("WWW-Authenticate");
    r
}

async fn mcp_aberto(Json(v): Json<Value>) -> Response {
    responder(&v)
}

fn responder(v: &Value) -> Response {
    let Some(id) = v.get("id") else {
        return StatusCode::ACCEPTED.into_response();
    };
    let r = match v["method"].as_str() {
        Some("initialize") => json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "simulado", "version": "1"}
        }),
        Some("tools/list") => json!({"tools": [
            {"name": "buscar", "inputSchema": {"type": "object"}, "annotations": {"readOnlyHint": true}},
            {"name": "criar", "inputSchema": {"type": "object"}, "annotations": {"readOnlyHint": false}},
            {"name": "delete_item", "inputSchema": {"type": "object"}, "annotations": {"readOnlyHint": true}},
            {"name": "limpar", "inputSchema": {"type": "object"}, "annotations": {"destructiveHint": true}},
            {"name": "sem_dica", "inputSchema": {"type": "object"}}
        ]}),
        _ => json!({}),
    };
    Json(json!({"jsonrpc": "2.0", "id": id, "result": r})).into_response()
}

/// Como os que seguem o OpenID: volta para o próprio computador só de cliente `native`.
async fn registrar(Json(v): Json<Value>) -> Response {
    if v["application_type"] != "native" {
        return (
            StatusCode::BAD_REQUEST,
            "cliente web não volta para 127.0.0.1",
        )
            .into_response();
    }
    Json(json!({"client_id": "cid"})).into_response()
}

/// `so_ficha`: sem registro; o cliente se identifica pelo endereço da ficha (93.10).
async fn servico(so_ficha: bool) -> String {
    let base = Base::default();
    let b = base.clone();
    let recurso = move || async move {
        let b = b.lock().unwrap().clone();
        Json(json!({"resource": format!("{b}/mcp"), "authorization_servers": [b]}))
    };
    let b = base.clone();
    let metadados = move || async move {
        let b = b.lock().unwrap().clone();
        let mut m = json!({
            "issuer": b,
            "authorization_endpoint": format!("{b}/authorize"),
            "token_endpoint": format!("{b}/token"),
            "code_challenge_methods_supported": ["S256"]
        });
        if so_ficha {
            m["client_id_metadata_document_supported"] = json!(true);
        } else {
            m["registration_endpoint"] = json!(format!("{b}/register"));
        }
        Json(m)
    };
    let cliente = if so_ficha { FICHA_DO_ZYLOS } else { "cid" };
    let autorizar = move |Query(q): Query<std::collections::HashMap<String, String>>| async move {
        assert_eq!(q["client_id"], cliente);
        Redirect::to(&format!(
            "{}?code=c1&state={}",
            q["redirect_uri"], q["state"]
        ))
    };
    let app = Router::new()
        .route("/mcp", post(mcp))
        .route("/sem_metadados", post(mcp_sem_metadados))
        .route("/aberto", post(mcp_aberto))
        .route("/recurso", get(recurso))
        .route("/.well-known/oauth-authorization-server", get(metadados))
        .route("/register", post(registrar))
        .route("/authorize", get(autorizar))
        .route(
            "/token",
            post(|| async {
                Json(json!({"access_token": "t1", "token_type": "Bearer", "expires_in": 3600}))
            }),
        )
        .with_state(base.clone());
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endereco = format!("http://{}", l.local_addr().unwrap());
    *base.lock().unwrap() = endereco.clone();
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    endereco
}

fn estado(pasta: &std::path::Path) -> ExecucoesState {
    ExecucoesState::novo(
        Config {
            pasta_bots: pasta.join("bots"),
            arquivo_chaves: pasta.join(".env"),
            provedores_extra: None,
            tempo_limite: std::time::Duration::from_secs(5),
        },
        Default::default(),
        Registro::com_nativas(),
    )
    .com_arquivo_mcp(pasta.join("mcp.toml"))
}

/// (nome, tipo, sempre pede aprovação) das ações do conector que os bots enxergam.
fn acoes(st: &ExecucoesState, id: &str) -> Vec<(String, TipoAcao, bool)> {
    let prefixo = format!("mcp.{id}.");
    let r = st.ferramentas.read().unwrap();
    let mut l: Vec<_> = r
        .nomes()
        .filter_map(|n| Some((n.strip_prefix(&prefixo)?.to_string(), r.perfil(n)?)))
        .map(|(n, p)| (n, p.efeito.into(), p.aprovacao_obrigatoria))
        .collect();
    l.sort_by(|a, b| a.0.cmp(&b.0));
    l
}

/// O que a pessoa faz no navegador: abre o endereço, volta para o zylos e digita o código.
async fn fazer_login(url: &str, codigo: &str) {
    let c = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let r = c.get(url).send().await.unwrap();
    let volta = r.headers()["location"].to_str().unwrap().to_string();
    assert!(c.get(&volta).send().await.unwrap().status().is_success());
    let u = url::Url::parse(&volta).unwrap();
    let state = u.query_pairs().find(|(k, _)| k == "state").unwrap().1;
    let r = c
        .post(u.join("/callback").unwrap())
        .form(&[("state", state.as_ref()), ("confirmacao", codigo)])
        .send()
        .await
        .unwrap();
    assert!(r.status().is_success());
}

async fn esperar_login(st: &ExecucoesState) {
    for _ in 0..100 {
        if st.mcp.read().unwrap().logins.is_empty() {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("o login não terminou");
}

/// Cada conector do catálogo, com o endereço trocado pelo do serviço simulado.
#[tokio::test]
async fn todo_conector_conecta_e_nenhuma_acao_fica_sem_tipo() {
    let _vez = PASTA_DOS_LOGINS.lock().await;
    let d = tempfile::tempdir().unwrap();
    std::env::set_var("ZYLOS_MCP_OAUTH_DIR", d.path().join("logins"));
    let base = servico(false).await;
    for original in catalogo().iter().filter(|c| c.direto.is_none()) {
        let pasta = d.path().join(&original.id);
        std::fs::create_dir_all(&pasta).unwrap();
        let st = estado(&pasta);
        let caminho = match (original.login, original.id.as_str()) {
            (false, _) => "aberto",
            (true, "atlassian") => "sem_metadados",
            (true, _) => "mcp",
        };
        let c = Conector {
            url: format!("{base}/{caminho}"),
            ..original.clone()
        };
        let convite = conectar(&st, &c).await.unwrap();
        assert_eq!(convite.is_some(), c.login, "{}", c.id);
        if let Some(convite) = convite {
            assert!(acoes(&st, &c.id).is_empty(), "nada antes do login");
            assert!(!pasta.join("mcp.toml").exists());
            fazer_login(&convite.url, &convite.codigo).await;
            esperar_login(&st).await;
        }
        let tudo = c.sempre_aprovar.iter().any(|s| s == "*");
        assert_eq!(
            acoes(&st, &c.id),
            [
                ("buscar".to_string(), TipoAcao::Le, false),
                ("criar".to_string(), TipoAcao::Escreve, tudo),
                ("delete_item".to_string(), TipoAcao::Apaga, true),
                ("limpar".to_string(), TipoAcao::Apaga, true),
                ("sem_dica".to_string(), TipoAcao::Escreve, tudo),
            ],
            "{}",
            c.id
        );

        desconectar(&st, &c).await.unwrap();
        assert!(acoes(&st, &c.id).is_empty());
        let texto = std::fs::read_to_string(pasta.join("mcp.toml")).unwrap();
        assert!(!texto.contains(&c.id), "{texto}");
        assert!(zylos_ferramentas::mcp_oauth::ler(&c.id).is_none());
    }
}

#[tokio::test]
async fn nao_troca_servidor_de_mesmo_nome_e_outro_endereco() {
    let d = tempfile::tempdir().unwrap();
    let texto = "[[servidor]]\nnome = \"notion\"\nurl = \"https://exemplo.com/mcp\"\n";
    std::fs::write(d.path().join("mcp.toml"), texto).unwrap();
    let st = estado(d.path());
    let notion = achar("notion").unwrap();
    let (status, _) = conectar(&st, notion).await.unwrap_err();
    assert_eq!(status, StatusCode::CONFLICT);
    let depois = std::fs::read_to_string(d.path().join("mcp.toml")).unwrap();
    assert_eq!(depois, texto);
}

/// Serviço fora do ar: o motivo chega a quem clicou e nada fica no arquivo.
#[tokio::test]
async fn servico_fora_do_ar_diz_o_motivo() {
    let d = tempfile::tempdir().unwrap();
    let st = estado(d.path());
    let c = Conector {
        url: "http://127.0.0.1:1/mcp".into(),
        ..catalogo()[0].clone()
    };
    let (status, motivo) = conectar(&st, &c).await.unwrap_err();
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert!(motivo.contains("não alcancei"), "{motivo}");
    assert!(!d.path().join("mcp.toml").exists());
}

/// 93.11: o login do Google com o arquivo de cliente da pessoa, sem servidor MCP.
#[tokio::test]
async fn login_direto_nao_mexe_no_mcp_toml() {
    let _vez = PASTA_DOS_LOGINS.lock().await;
    let d = tempfile::tempdir().unwrap();
    std::env::set_var("ZYLOS_MCP_OAUTH_DIR", d.path().join("logins"));
    let st = estado(d.path());
    let base = servico(false).await;
    let cliente = d.path().join("cliente.json");
    let mut c = achar("google_resultados").unwrap().clone();
    let direto = c.direto.as_mut().unwrap();
    direto.autorizacao = format!("{base}/authorize");
    direto.token = format!("{base}/token");
    direto.cliente = cliente.display().to_string();

    let (_, motivo) = conectar(&st, &c).await.unwrap_err();
    assert!(motivo.contains("docs/google-workspace.md"), "{motivo}");

    std::fs::write(
        &cliente,
        r#"{"installed":{"client_id":"cid","client_secret":"s"}}"#,
    )
    .unwrap();
    let convite = conectar(&st, &c).await.unwrap().unwrap();
    let u = url::Url::parse(&convite.url).unwrap();
    let q: std::collections::HashMap<_, _> = u.query_pairs().into_owned().collect();
    assert_eq!(q["scope"], c.escopos.join(" "));
    assert_eq!(q["access_type"], "offline");
    assert!(!q.contains_key("resource"));
    fazer_login(&convite.url, &convite.codigo).await;
    esperar_login(&st).await;
    let guardado = zylos_ferramentas::mcp_oauth::ler(&c.id).unwrap();
    assert_eq!(guardado.client_secret.as_deref(), Some("s"));
    assert!(!d.path().join("mcp.toml").exists());

    desconectar(&st, &c).await.unwrap();
    assert!(zylos_ferramentas::mcp_oauth::ler(&c.id).is_none());

    let (_, motivo) = conectar(&st, achar("spotify").unwrap()).await.unwrap_err();
    assert!(motivo.contains("falta SPOTIFY_CLIENT_ID"), "{motivo}");
}

/// 93.10: servidor sem registro automático, que só lê a ficha do cliente.
#[tokio::test]
async fn entra_pela_ficha_quando_nao_ha_registro() {
    let _vez = PASTA_DOS_LOGINS.lock().await;
    let d = tempfile::tempdir().unwrap();
    std::env::set_var("ZYLOS_MCP_OAUTH_DIR", d.path().join("logins"));
    let st = estado(d.path());
    let c = Conector {
        id: "so_ficha".into(),
        url: format!("{}/mcp", servico(true).await),
        ..catalogo()[0].clone()
    };
    let convite = conectar(&st, &c).await.unwrap().unwrap();
    fazer_login(&convite.url, &convite.codigo).await;
    esperar_login(&st).await;
    assert_eq!(acoes(&st, &c.id).len(), 5);
}
