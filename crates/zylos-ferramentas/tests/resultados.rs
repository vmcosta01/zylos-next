//! 93.11: Search Console, Analytics e Google Ads simulados. Os números do relatório são os do
//! serviço, e nada além de leitura sai daqui.

use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::{Json, Router};
use serde_json::{json, Value};
use zylos_ferramentas::http::OpcoesHttp;
use zylos_ferramentas::mcp_oauth::{self, Tokens};
use zylos_ferramentas::resultados::{ferramenta, Enderecos, LOGIN};
use zylos_ferramentas::{Contexto, Ferramenta};

type Pedidos = Arc<Mutex<Vec<(String, String, Value)>>>;

/// O login guardado é um só no processo.
static VEZ: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn google(
    State(pedidos): State<Pedidos>,
    uri: Uri,
    h: HeaderMap,
    corpo: Bytes,
) -> (StatusCode, Json<Value>) {
    let caminho = uri.path().to_string();
    if caminho == "/token" {
        return (
            StatusCode::OK,
            Json(json!({"access_token": "novo", "expires_in": 3600})),
        );
    }
    if h["authorization"] != "Bearer novo" {
        return (StatusCode::UNAUTHORIZED, Json(json!({})));
    }
    let v: Value = serde_json::from_slice(&corpo).unwrap_or(Value::Null);
    let gerente = h
        .get("login-customer-id")
        .map_or("", |g| g.to_str().unwrap());
    pedidos
        .lock()
        .unwrap()
        .push((caminho.clone(), gerente.into(), v.clone()));
    let sem_acesso = |reason: Value, extra: Value| {
        let mut d = json!({"reason": reason, "metadata": {
            "activationUrl": "https://console.developers.google.com/apis/api/x/overview?project=1"
        }});
        d["errors"] = extra;
        json!({"error": {"code": 403, "message": "negado", "details": [d]}})
    };
    let metricas = |i: &str, c: &str| json!({"impressions": i, "clicks": c, "costMicros": "12345678", "conversions": 1.5});
    let r = match caminho.as_str() {
        "/webmasters/v3/sites" => {
            json!({"siteEntry": [{"siteUrl": "sc-domain:exemplo.com", "permissionLevel": "siteOwner"}]})
        }
        "/webmasters/v3/sites/sc-domain%3Aexemplo.com/searchAnalytics/query" => {
            if v["dimensions"] == json!([]) {
                json!({"rows": [{"clicks": 120.0, "impressions": 4000.0, "ctr": 0.03, "position": 8.25}]})
            } else {
                assert_eq!(v["dimensions"], json!(["query"]));
                json!({"rows": [
                    {"keys": ["advogado | vitória"], "clicks": 50.0, "impressions": 900.0, "ctr": 0.0556, "position": 3.1},
                    {"keys": ["inventário"], "clicks": 20.0, "impressions": 700.0, "ctr": 0.0286, "position": 5.0}
                ]})
            }
        }
        "/v1beta/properties/77:runReport" => {
            let m = |n: [&str; 4]| n.map(|x| json!({"value": x}));
            json!({
                "rows": [{"dimensionValues": [{"value": "/contato"}], "metricValues": m(["7", "9", "15", "2"])}],
                "totals": [{"metricValues": m(["310", "402", "990", "12"])}]
            })
        }
        "/v26/customers/1234567890/googleAds:searchStream" => {
            let q = v["query"].as_str().unwrap();
            if q.contains("FROM customer ") {
                json!([{"results": [{"metrics": metricas("1000", "80"), "customer": {"currencyCode": "BRL"}}]}])
            } else {
                assert!(
                    q.contains("campaign.name") && q.contains("FROM keyword_view"),
                    "{q}"
                );
                json!([
                    {"results": [{"campaign": {"name": "Família"}, "metrics": metricas("600", "50"),
                        "adGroupCriterion": {"keyword": {"text": "divórcio"}}}]},
                    {"results": [{"campaign": {"name": "Cível"}, "metrics": metricas("400", "30"),
                        "adGroupCriterion": {"keyword": {"text": "contrato"}}}]}
                ])
            }
        }
        "/v26/customers/1/googleAds:searchStream" => {
            let e = json!([{"errorCode": {"authorizationError": "CLOUD_PROJECT_NOT_APPROVED_FOR_PRODUCTION"}}]);
            return (
                StatusCode::FORBIDDEN,
                Json(json!([sem_acesso(Value::Null, e)])),
            );
        }
        "/v1beta/accountSummaries" => {
            return (
                StatusCode::FORBIDDEN,
                Json(sem_acesso(json!("SERVICE_DISABLED"), Value::Null)),
            )
        }
        _ => panic!("pedido inesperado: {caminho}"),
    };
    (StatusCode::OK, Json(r))
}

struct Cena {
    f: Arc<dyn Ferramenta>,
    pedidos: Pedidos,
    _pasta: tempfile::TempDir,
    _vez: tokio::sync::MutexGuard<'static, ()>,
}

/// Com o login vencido: o primeiro pedido renova sozinho.
async fn cena() -> Cena {
    let vez = VEZ.lock().await;
    let pasta = tempfile::tempdir().unwrap();
    std::env::set_var("ZYLOS_MCP_OAUTH_DIR", pasta.path());
    let pedidos = Pedidos::default();
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", l.local_addr().unwrap());
    let app = Router::new().fallback(google).with_state(pedidos.clone());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    let tokens = Tokens {
        access_token: "velho".into(),
        refresh_token: Some("r".into()),
        expira_em: None,
        token_endpoint: format!("{base}/token"),
        client_id: "c".into(),
        client_secret: None,
        recurso: String::new(),
        escopo: None,
    };
    mcp_oauth::gravar(LOGIN, &tokens).unwrap();
    let f = ferramenta(Enderecos {
        busca: base.clone(),
        contas_do_site: base.clone(),
        site: base.clone(),
        anuncios: base,
        rede: OpcoesHttp {
            permitir_privados: true,
            ..Default::default()
        },
    });
    Cena {
        f,
        pedidos,
        _pasta: pasta,
        _vez: vez,
    }
}

impl Cena {
    async fn dados(&self, a: Value) -> Value {
        let s = self.f.executar(a, &Contexto::default()).await.unwrap();
        s.dados.unwrap()
    }

    async fn erro(&self, a: Value) -> String {
        let e = self.f.executar(a, &Contexto::default()).await;
        e.unwrap_err().to_string()
    }
}

#[tokio::test]
async fn os_numeros_sao_os_do_servico() {
    let c = cena().await;
    let contas = c.dados(json!({"servico": "busca"})).await;
    assert_eq!(contas["contas"], json!(["sc-domain:exemplo.com"]));

    let periodo = |mut a: Value| {
        a["de"] = json!("2026-12-01");
        a["ate"] = json!("2026-12-28");
        a
    };
    let d = c
        .dados(periodo(json!({
            "servico": "busca", "conta": "sc-domain:exemplo.com", "por": ["busca"], "limite": 1
        })))
        .await;
    assert_eq!(d["totais"]["cliques"], 120.0, "não é a soma das linhas");
    assert_eq!(d["linhas"].as_array().unwrap().len(), 1);
    assert_eq!(d["cortada"], true);

    let d = c
        .dados(periodo(
            json!({"servico": "site", "conta": "77", "por": ["pagina"]}),
        ))
        .await;
    assert_eq!(d["totais"]["usuarios"], 310);
    assert_eq!(d["linhas"], json!([["/contato", 7, 9, 15, 2]]));

    let d = c
        .dados(periodo(json!({
            "servico": "anuncios", "conta": "987-654-3210/123-456-7890", "por": ["campanha", "palavra"]
        })))
        .await;
    assert_eq!(
        d["totais"],
        json!({"impressoes": 1000, "cliques": 80, "custo": 12.345678, "conversoes": 1.5, "moeda": "BRL"})
    );
    assert_eq!(
        d["linhas"][1],
        json!(["Cível", "contrato", 400, 30, 12.345678, 1.5])
    );

    let pedidos = c.pedidos.lock().unwrap();
    let anuncios: Vec<_> = pedidos.iter().filter(|p| p.0.contains("/v26/")).collect();
    assert_eq!(anuncios.len(), 2);
    for (caminho, gerente, corpo) in anuncios {
        assert!(caminho.ends_with(":searchStream"));
        assert_eq!(gerente, "9876543210");
        assert!(corpo["query"].as_str().unwrap().starts_with("SELECT "));
    }
}

#[tokio::test]
async fn acesso_nao_liberado_diz_o_que_pedir() {
    let c = cena().await;
    let e = c.erro(json!({"servico": "anuncios", "conta": "1"})).await;
    assert!(
        e.contains("nível Explorer") && e.contains("ads-apis"),
        "{e}"
    );
    let e = c.erro(json!({"servico": "site"})).await;
    assert!(
        e.contains("falta ligar esta API") && e.contains("project=1"),
        "{e}"
    );

    mcp_oauth::apagar(LOGIN).unwrap();
    let e = c.erro(json!({"servico": "site"})).await;
    assert!(e.contains("tela Integrações"), "{e}");
}

#[tokio::test]
async fn pergunta_errada_nem_sai_do_computador() {
    let c = cena().await;
    for a in [
        json!({"servico": "site", "conta": "77", "por": ["palavra"]}),
        json!({"servico": "busca", "conta": "x", "de": "2026-12-02", "ate": "2026-12-01"}),
        json!({"servico": "busca", "conta": "x", "de": "ontem"}),
        json!({"servico": "anuncios", "conta": "1/campaigns:mutate"}),
        json!({"servico": "site", "conta": "77/../x"}),
    ] {
        c.erro(a).await;
    }
    assert!(c.pedidos.lock().unwrap().is_empty());
}
