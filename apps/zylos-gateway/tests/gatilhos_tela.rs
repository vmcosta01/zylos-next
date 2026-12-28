//! F34.12: a tela edita os gatilhos (`PUT` e `DELETE /api/v1/gatilhos`) e o GitHub só dispara
//! com a assinatura certa (`POST /api/v1/gatilhos/github`).

mod gatilhos_comum;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use gatilhos_comum::{mandar, montar, pedir};
use serde_json::{json, Value};

const ROTA: &str = "/api/v1/gatilhos";

fn do_github(assinatura: Option<&str>, entrega: &str, corpo: &str) -> Request<Body> {
    let mut r = Request::post(format!("{ROTA}/github"))
        .header("x-github-event", "issues")
        .header("x-github-delivery", entrega);
    if let Some(a) = assinatura {
        r = r.header("x-hub-signature-256", a);
    }
    r.body(Body::from(corpo.to_string())).unwrap()
}

#[tokio::test]
async fn a_tela_edita_e_o_github_dispara_assinado() {
    let d = tempfile::tempdir().unwrap();
    let (app, _st, pedidos) = montar(d.path()).await;
    let pasta = d.path().join("projeto");
    let arquivo = pasta.join(".zylos/gatilhos.toml");
    std::fs::write(&arquivo, "# minhas regras\n").unwrap();
    let gatilho = json!({
        "id": "triagem", "quando": {"github": "issues.opened"}, "bot": "forte",
        "prompt": "Leia a issue: {titulo}", "ligado": true,
    });
    let salvar = |pasta: Value, versao: &Value, antigo: Value, g: &Value| json!({"pasta": pasta, "versao": versao, "antigo": antigo, "gatilho": g});

    let (_, v) = pedir(&app, "GET", ROTA, Value::Null).await;
    let vazia = v["projetos"][0]["versao"].clone();
    let corpo = salvar(json!(pasta), &vazia, Value::Null, &gatilho);
    let (s, v) = pedir(&app, "PUT", ROTA, corpo.clone()).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let versao = v["versao"].clone();

    let (s, v) = pedir(&app, "GET", ROTA, Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let projeto = &v["projetos"][0];
    assert_eq!(projeto["versao"], versao);
    assert_eq!(projeto["gatilhos"][0]["id"], "triagem");
    assert_eq!(projeto["gatilhos"][0]["ultimo"], Value::Null);
    let segredo = v["github"]["segredo"].as_str().unwrap().to_string();
    assert!(!v["webhook"].as_str().unwrap().contains(&segredo));

    // O arquivo mudou desde que a tela leu; nome repetido; pasta que não é da pessoa.
    let (s, _) = pedir(&app, "PUT", ROTA, corpo).await;
    assert_eq!(s, StatusCode::CONFLICT);
    let corpo = salvar(json!(pasta), &versao, Value::Null, &gatilho);
    let (s, v) = pedir(&app, "PUT", ROTA, corpo).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    let corpo = salvar(json!(d.path()), &json!(""), Value::Null, &gatilho);
    let (s, _) = pedir(&app, "PUT", ROTA, corpo).await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    let evento = json!({"action": "opened", "issue": {"title": "Tela azul"}}).to_string();
    let assinatura = zylos_gateway::soar_api::assinar(&segredo, evento.as_bytes());
    let outra = zylos_gateway::soar_api::assinar("outro segredo", evento.as_bytes());
    for ruim in [None, Some("sha256=errada"), Some(outra.as_str())] {
        let (s, _) = mandar(&app, do_github(ruim, "e1", &evento)).await;
        assert_eq!(s, StatusCode::UNAUTHORIZED, "{ruim:?}");
    }
    let trocado = evento.replace("azul", "verde");
    let (s, _) = mandar(&app, do_github(Some(&assinatura), "e1", &trocado)).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);

    let (s, v) = mandar(&app, do_github(Some(&assinatura), "e1", &evento)).await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    assert_eq!(v["disparos"].as_array().unwrap().len(), 1, "{v}");
    pedidos.esperar("Tela azul").await;
    let (s, v) = mandar(&app, do_github(Some(&assinatura), "e1", &evento)).await;
    assert_eq!((s, &v["repetido"]), (StatusCode::OK, &json!(true)));
    assert_eq!(pedidos.com("Tela verde"), 0);

    // Trocar o nome edita no lugar; o comentário da pessoa continua no arquivo.
    let mut renomeado = gatilho.clone();
    renomeado["id"] = json!("issues");
    let corpo = salvar(json!(pasta), &versao, json!("triagem"), &renomeado);
    let (s, v) = pedir(&app, "PUT", ROTA, corpo).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let corpo = json!({"pasta": pasta, "versao": v["versao"], "id": "issues"});
    let (s, v) = pedir(&app, "DELETE", ROTA, corpo).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (_, v) = pedir(&app, "GET", ROTA, Value::Null).await;
    assert_eq!(v["projetos"][0]["gatilhos"], json!([]), "{v}");
    let texto = std::fs::read_to_string(&arquivo).unwrap();
    assert!(texto.contains("# minhas regras"), "{texto}");
}
