//! Sites aprendidos (F34.6): cada pessoa lista e esquece só os seus, e a lista não mostra
//! cabeçalho nem resposta guardada.

use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::identidade::{Identidade, Papel};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;
use zylos_rastreador::aprender::{Aprendida, Guardadas};
use zylos_rastreador::dono_de;

/// O roteador visto por uma pessoa.
fn como(app: &Router, tenant: &str, dono: &str, papel: &str) -> Router {
    let i = Identidade {
        tenant: tenant.into(),
        dono: dono.into(),
        papeis: vec![Papel::do_texto(papel).unwrap()],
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

async fn pedir(app: &Router, m: Method, caminho: &str) -> (StatusCode, Value) {
    let r = Request::builder()
        .method(m)
        .uri(format!("/api/v1/crawl/aprendidos{caminho}"))
        .body(Body::empty())
        .unwrap();
    let r = app.clone().oneshot(r).await.unwrap();
    let s = r.status();
    let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
    (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
}

#[tokio::test]
async fn cada_pessoa_ve_e_esquece_so_os_seus() {
    let d = tempfile::tempdir().unwrap();
    // Único teste deste executável: ninguém mais lê a variável ao mesmo tempo.
    std::env::set_var("ZYLOS_DADOS", d.path());
    let aprendida: Aprendida = serde_json::from_value(json!({
        "descricao": "preço de um produto",
        "receita": {"url": "https://loja.exemplo/busca?q={{termo}}"},
        "exemplos": [{"termo": "caneta"}, {"termo": "caderno"}],
        "operacao": {
            "nome": "loja", "site": "loja.exemplo", "versao": 1, "nivel_minimo": "http",
            "base": {"metodo": "GET", "url": "https://loja.exemplo/api?q=caneta",
                "cabecalhos": [["x-chave", "valor-guardado"]], "corpo": null},
            "slots": [{"caminho": "url.query.q", "valor": {"tipo": "param", "nome": "termo"}}]
        },
        "tipo": "json", "modelo": {"itens": []}, "quando": "2026-12-26T00:00:00Z"
    }))
    .unwrap();
    Guardadas::nova(d.path().join("sites-aprendidos"))
        .gravar(&dono_de(Some("t1"), Some("ana")), "loja", &aprendida)
        .unwrap();

    let cfg = Config {
        pasta_bots: d.path().join("bots"),
        arquivo_chaves: d.path().join(".env"),
        provedores_extra: None,
        tempo_limite: Duration::from_secs(5),
    };
    let precos = Precos::de_json("{\"modelos\":{}}").unwrap();
    let st = ExecucoesState::novo(cfg, precos, Registro::novo());
    let app = Router::new().nest("/api/v1", create_execucoes_router(st));
    let ana = como(&app, "t1", "ana", "operator");

    let (s, v) = pedir(&ana, Method::GET, "").await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let l = &v["aprendidos"][0];
    assert_eq!(
        (
            &l["nome"],
            &l["site"],
            &l["parametros"],
            &l["sem_navegador"]
        ),
        (
            &json!("loja"),
            &json!("loja.exemplo"),
            &json!(["termo"]),
            &json!(true)
        )
    );
    assert!(!v.to_string().contains("valor-guardado"), "{v}");

    // Outra pessoa, e o mesmo nome em outro espaço, não veem nem apagam.
    for (t, dono) in [("t1", "beto"), ("t2", "ana")] {
        let outro = como(&app, t, dono, "operator");
        let (_, v) = pedir(&outro, Method::GET, "").await;
        assert_eq!(v["aprendidos"], json!([]));
        let (s, _) = pedir(&outro, Method::DELETE, "/loja").await;
        assert_eq!(s, StatusCode::NOT_FOUND);
    }
    let so_olha = como(&app, "t1", "ana", "viewer");
    let (s, _) = pedir(&so_olha, Method::DELETE, "/loja").await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    let (s, _) = pedir(&ana, Method::DELETE, "/loja").await;
    assert_eq!(s, StatusCode::OK);
    let (_, v) = pedir(&ana, Method::GET, "").await;
    assert_eq!(v["aprendidos"], json!([]));
}
