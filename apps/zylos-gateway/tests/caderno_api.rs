//! `/api/v1/cerebro`: criar, listar, editar, versões, ligações e anexos.

use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use base64::Engine;
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

fn app(d: &std::path::Path) -> Router {
    let cfg = Config {
        pasta_bots: d.join("bots"),
        arquivo_chaves: d.join(".env"),
        provedores_extra: None,
        tempo_limite: Duration::from_secs(5),
    };
    let st = ExecucoesState::novo(
        cfg,
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::novo(),
    )
    .com_espacos(d.join("espacos"))
    .com_rastreios(d.join("rastreios"), true)
    .com_cadernos(d.join("cerebro"));
    Router::new()
        .nest("/api/v1", create_execucoes_router(st))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ))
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

#[tokio::test]
async fn cria_lista_e_procura_sem_acento() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let base = "/api/v1/cerebro/paginas";
    let (s, v) = pedir(
        &app,
        Method::POST,
        base,
        Some(json!({"titulo": "Férias e folgas", "corpo": "Cada pessoa tem 30 dias de férias por ano."})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["titulo"], "Férias e folgas");
    assert_eq!(v["tipo"], "nota");
    let id = v["id"].as_str().unwrap().to_string();
    let (s, v) = pedir(
        &app,
        Method::POST,
        base,
        Some(json!({"titulo": "Reembolso", "corpo": "Despesas de viagem são reembolsadas."})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, v) = pedir(&app, Method::GET, &format!("{base}?q=ferias"), None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["total"], 1);
    assert_eq!(v["paginas"][0]["id"], id);
    assert!(v["paginas"][0].get("corpo").is_none());
    assert!(v["paginas"][0]["trecho"]
        .as_str()
        .unwrap()
        .contains("30 dias"));
    let (s, v) = pedir(&app, Method::GET, &format!("{base}?q=FERIAS"), None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["total"], 1);
    let (s, v) = pedir(&app, Method::GET, &format!("{base}?q=ferias%20ano"), None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["total"], 1);
    let (s, v) = pedir(
        &app,
        Method::GET,
        &format!("{base}?q=ferias%20reembolso"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["total"], 0);
}

#[tokio::test]
async fn edita_e_ve_versoes_e_volta() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let base = "/api/v1/cerebro/paginas";
    let (s, v) = pedir(
        &app,
        Method::POST,
        base,
        Some(json!({"titulo": "Manual", "corpo": "versão um"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let id = v["id"].as_str().unwrap().to_string();
    let versao = v["versao"].as_i64().unwrap();
    let (s, v) = pedir(
        &app,
        Method::PUT,
        &format!("{base}/{id}"),
        Some(json!({"versao": versao, "corpo": "versão dois"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["corpo"], "versão dois");
    assert_eq!(v["versao"], versao + 1);
    let (s, v) = pedir(&app, Method::GET, &format!("{base}/{id}/versoes"), None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["versoes"].as_array().unwrap().len(), 2);
    assert_eq!(v["versoes"][0]["versao"], versao + 1);
    assert_eq!(v["versoes"][1]["versao"], versao);
    assert!(v["versoes"][0].get("texto").is_none());
    let (s, v) = pedir(
        &app,
        Method::GET,
        &format!("{base}/{id}/versoes/{versao}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert!(v["texto"].as_str().unwrap().contains("versão um"));
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("{base}/{id}/voltar"),
        Some(json!({"versao": versao + 1, "para": versao})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["corpo"], "versão um");
    assert_eq!(v["versao"], versao + 2);
}

#[tokio::test]
async fn duas_gravacoes_com_a_mesma_versao_guardam_as_duas() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let base = "/api/v1/cerebro/paginas";
    let (s, v) = pedir(
        &app,
        Method::POST,
        base,
        Some(json!({"titulo": "Conflito", "corpo": "original"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let id = v["id"].as_str().unwrap().to_string();
    let versao = v["versao"].as_i64().unwrap();
    let (s, v) = pedir(
        &app,
        Method::PUT,
        &format!("{base}/{id}"),
        Some(json!({"versao": versao, "corpo": "primeira"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s, v) = pedir(
        &app,
        Method::PUT,
        &format!("{base}/{id}"),
        Some(json!({"versao": versao, "corpo": "segunda"})),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{v}");
    assert_eq!(v["motivo"], "pagina-mudou");
    assert_eq!(v["atual"]["corpo"], "primeira");
    assert_eq!(v["guardada"]["titulo"], "Conflito (outra versão)");
    assert_eq!(v["guardada"]["corpo"], "segunda");
    let guardada = v["guardada"]["id"].as_str().unwrap().to_string();
    let (s, v) = pedir(&app, Method::GET, &format!("{base}/{guardada}"), None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["pagina"]["corpo"], "segunda");
    let (s, v) = pedir(
        &app,
        Method::PUT,
        &format!("{base}/{id}"),
        Some(json!({"versao": versao, "corpo": "primeira"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["corpo"], "primeira");
}

#[tokio::test]
async fn ligacao_sugerida_e_quem_aponta() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let base = "/api/v1/cerebro/paginas";
    let (s, v) = pedir(
        &app,
        Method::POST,
        base,
        Some(json!({"titulo": "Alvo", "corpo": "o alvo"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let alvo = v["id"].as_str().unwrap().to_string();
    let (s, v) = pedir(
        &app,
        Method::POST,
        base,
        Some(json!({"titulo": "Origem", "corpo": "veja [[Alvo]]"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let origem = v["id"].as_str().unwrap().to_string();
    let (s, v) = pedir(&app, Method::GET, &format!("{base}/{alvo}"), None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["apontam"].as_array().unwrap().len(), 1);
    assert_eq!(v["apontam"][0]["id"], origem);
    assert_eq!(v["apontam"][0]["titulo"], "Origem");
    let (_, v) = pedir(&app, Method::GET, &format!("{base}/{origem}"), None).await;
    assert_eq!(v["cita"], json!([{"id": alvo, "titulo": "Alvo"}]));
    let (s, v) = pedir(&app, Method::GET, "/api/v1/cerebro/sugestoes?q=Alv", None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["sugestoes"].as_array().unwrap().len(), 1);
    assert_eq!(v["sugestoes"][0]["id"], alvo);
    assert_eq!(v["sugestoes"][0]["titulo"], "Alvo");
    assert!(v["sugestoes"][0]["ligacao"]
        .as_str()
        .unwrap()
        .contains("Alvo"));
}

#[tokio::test]
async fn apaga_e_restaura() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let base = "/api/v1/cerebro/paginas";
    let (s, v) = pedir(
        &app,
        Method::POST,
        base,
        Some(json!({"titulo": "Temporária", "corpo": "vai e volta"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let id = v["id"].as_str().unwrap().to_string();
    let versao = v["versao"].as_i64().unwrap();
    let (s, _) = pedir(
        &app,
        Method::DELETE,
        &format!("{base}/{id}?versao={versao}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = pedir(&app, Method::GET, &format!("{base}/{id}"), None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, v) = pedir(&app, Method::POST, &format!("{base}/{id}/restaurar"), None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["titulo"], "Temporária");
    assert_eq!(v["corpo"], "vai e volta");
}

#[tokio::test]
async fn nota_de_cliente_fica_fora_da_lista_geral_e_da_sugestao() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let base = "/api/v1/cerebro/paginas";
    let (s, v) = pedir(
        &app,
        Method::POST,
        base,
        Some(json!({"titulo": "Geral", "corpo": "para todos"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, v) = pedir(
        &app,
        Method::POST,
        base,
        Some(json!({"titulo": "Privada", "corpo": "só do cliente", "cliente": "acme"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let privada = v["id"].as_str().unwrap().to_string();
    let (s, v) = pedir(&app, Method::GET, base, None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["total"], 1);
    assert_eq!(v["paginas"][0]["titulo"], "Geral");
    let (s, v) = pedir(&app, Method::GET, &format!("{base}?cliente=acme"), None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["total"], 2);
    let (s, v) = pedir(
        &app,
        Method::GET,
        "/api/v1/cerebro/sugestoes?q=Privada",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["sugestoes"].as_array().unwrap().len(), 0);
    let (s, v) = pedir(
        &app,
        Method::GET,
        "/api/v1/cerebro/sugestoes?q=Privada&cliente=acme",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["sugestoes"].as_array().unwrap().len(), 1);
    assert_eq!(v["sugestoes"][0]["id"], privada);
}

#[tokio::test]
async fn anexo_de_imagem_volta_igual_e_html_volta_como_download() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let png: Vec<u8> = vec![137, 80, 78, 71, 13, 10, 26, 10, 1, 2, 3];
    let b64 = base64::engine::general_purpose::STANDARD.encode(&png);
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/cerebro/anexos",
        Some(json!({"nome": "foto.png", "base64": b64})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let caminho = v["caminho"].as_str().unwrap().to_string();
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(format!("/api/v1/cerebro/anexos?caminho={caminho}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    assert_eq!(r.headers()["content-type"], "image/png");
    assert_eq!(r.headers()["x-content-type-options"], "nosniff");
    let bytes = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    assert_eq!(&bytes[..], &png[..]);
    let html = "<h1>Oi</h1>";
    let b64 = base64::engine::general_purpose::STANDARD.encode(html.as_bytes());
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/cerebro/anexos",
        Some(json!({"nome": "pagina.html", "base64": b64})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let caminho = v["caminho"].as_str().unwrap().to_string();
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(format!("/api/v1/cerebro/anexos?caminho={caminho}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    assert_eq!(r.headers()["content-type"], "application/octet-stream");
    assert_eq!(r.headers()["x-content-type-options"], "nosniff");
    assert!(r.headers()["content-disposition"]
        .to_str()
        .unwrap()
        .starts_with("attachment"));
    let bytes = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    assert_eq!(&bytes[..], html.as_bytes());
}

#[tokio::test]
async fn erros_404_422_e_409() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let base = "/api/v1/cerebro/paginas";
    let (s, v) = pedir(&app, Method::GET, &format!("{base}/inexistente"), None).await;
    assert_eq!(s, StatusCode::NOT_FOUND, "{v}");
    assert_eq!(v["type"], "https://zylos.dev/errors/pagina-inexistente");
    let (s, v) = pedir(
        &app,
        Method::POST,
        base,
        Some(json!({"titulo": "Sem corpo"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let id = v["id"].as_str().unwrap().to_string();
    let versao = v["versao"].as_i64().unwrap();
    let (s, v) = pedir(
        &app,
        Method::PUT,
        &format!("{base}/{id}"),
        Some(json!({"versao": versao + 9, "corpo": "x"})),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{v}");
    assert_eq!(v["motivo"], "pagina-mudou");
    let (s, v) = pedir(
        &app,
        Method::POST,
        base,
        Some(json!({"corpo": "sem título"})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
}

/// A resposta do conflito pode se perder: mandar o mesmo texto de novo não cria outra cópia.
#[tokio::test]
async fn conflito_repetido_guarda_uma_copia_so() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let base = "/api/v1/cerebro/paginas";
    let nota = json!({"titulo": "Ata", "corpo": "a"});
    let (_, v) = pedir(&app, Method::POST, base, Some(nota)).await;
    let uri = format!("{base}/{}", v["id"].as_str().unwrap());
    pedir(
        &app,
        Method::PUT,
        &uri,
        Some(json!({"versao": 1, "corpo": "b"})),
    )
    .await;
    for _ in 0..2 {
        let (s, _) = pedir(
            &app,
            Method::PUT,
            &uri,
            Some(json!({"versao": 1, "corpo": "c"})),
        )
        .await;
        assert_eq!(s, StatusCode::CONFLICT);
    }
    let (_, v) = pedir(&app, Method::GET, base, None).await;
    assert_eq!(v["total"], 2, "{v}");
}

#[tokio::test]
async fn caderno_recusado_nao_deixa_nota_para_tras() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let base = "/api/v1/cerebro/paginas";
    let nota = json!({"titulo": "Ata", "caderno": "???"});
    let (s, v) = pedir(&app, Method::POST, base, Some(nota)).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    let (_, v) = pedir(&app, Method::GET, base, None).await;
    assert_eq!(v["total"], 0, "{v}");
}

#[tokio::test]
async fn fixada_vem_primeiro_e_a_etiqueta_filtra() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let base = "/api/v1/cerebro/paginas";
    let (_, v) = pedir(&app, Method::POST, base, Some(json!({"titulo": "Velha"}))).await;
    let id = v["id"].as_str().unwrap().to_string();
    pedir(&app, Method::POST, base, Some(json!({"titulo": "Nova"}))).await;
    let marcas = json!({"versao": 1, "etiquetas": ["Prazo"], "fixada": true});
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("{base}/{id}/marcar"),
        Some(marcas),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (_, v) = pedir(&app, Method::GET, &format!("{base}?limite=1"), None).await;
    assert_eq!(
        (&v["total"], &v["paginas"][0]["titulo"]),
        (&json!(2), &json!("Velha"))
    );
    let (_, v) = pedir(&app, Method::GET, &format!("{base}?etiqueta=prazo"), None).await;
    assert_eq!(v["total"], 1, "{v}");
}

#[tokio::test]
async fn lista_os_clientes() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    for nota in [
        json!({"titulo": "Solta"}),
        json!({"titulo": "Ata", "cliente": "beta"}),
        json!({"titulo": "Ata", "cliente": "acme"}),
    ] {
        pedir(&app, Method::POST, "/api/v1/cerebro/paginas", Some(nota)).await;
    }
    let (_, v) = pedir(&app, Method::GET, "/api/v1/cerebro/clientes", None).await;
    assert_eq!(v, json!({"clientes": ["acme", "beta"]}));
}

#[tokio::test]
async fn junta_desfaz_separa_e_mostra_o_mapa() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let base = "/api/v1/cerebro/paginas";
    let pasta = d.path().join("cerebro/geral");
    std::fs::create_dir_all(&pasta).unwrap();
    let fato = |t: &str| format!("- 2026-01-02 · {t} · [fonte](origem:doc-1)\n");
    let texto = format!(
        "---\nid: obra\ntipo: assunto\ntitulo: Obra\n---\n## Fatos\n\n{}{}",
        fato("a"),
        fato("b")
    );
    std::fs::write(pasta.join("Obra.md"), texto).unwrap();
    let nota = json!({"titulo": "Reforma", "corpo": "Ver [[Obra]]."});
    let (_, nota) = pedir(&app, Method::POST, base, Some(nota)).await;
    let nota = nota["id"].as_str().unwrap();

    let (s, mapa) = pedir(&app, Method::GET, "/api/v1/cerebro/mapa", None).await;
    assert_eq!(s, StatusCode::OK, "{mapa}");
    assert_eq!(mapa["pontos"].as_array().unwrap().len(), 2);
    assert_eq!(mapa["ligacoes"].as_array().unwrap().len(), 1);
    let (s, _) = pedir(&app, Method::GET, "/api/v1/cerebro/mapa?centro=nada", None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    let separar = json!({"versao": 1, "fatos": [1], "titulo": "Prazo"});
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("{base}/obra/separar"),
        Some(separar),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["nova"]["titulo"], "Prazo");
    assert!(!v["pagina"]["corpo"].as_str().unwrap().contains("· b ·"));

    let juntar = json!({"versao": 2, "outra": nota, "versao_outra": 1});
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("{base}/obra/juntar"),
        Some(juntar.clone()),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert!(v["pagina"]["corpo"]
        .as_str()
        .unwrap()
        .contains("Ver [[Obra]]."));
    let mut desfazer = v["desfazer"].clone();
    desfazer["versao"] = v["pagina"]["versao"].clone();
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("{base}/obra/desjuntar"),
        Some(desfazer),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert!(!v["pagina"]["corpo"].as_str().unwrap().contains("Ver"));
    let (s, _) = pedir(&app, Method::GET, &format!("{base}/{nota}"), None).await;
    assert_eq!(s, StatusCode::OK);
    // A página mudou desde a leitura: nada acontece.
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("{base}/obra/juntar"),
        Some(juntar),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
}

/// F89.12: o recado que cita a página entra nela; o que não cita fica na caixa até a pessoa decidir.
#[tokio::test]
async fn anotar_acha_a_pagina_ou_guarda_na_caixa() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let base = "/api/v1/cerebro";
    let (s, pagina) = pedir(
        &app,
        Method::POST,
        &format!("{base}/paginas"),
        Some(
            json!({"titulo": "Contrato de aluguel", "corpo": "Vence em março.", "cliente": "Alfa"}),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{pagina}");

    let anotar = format!("{base}/anotar");
    let recado = json!({"chave": "c1", "texto": "Alfa: contrato de aluguel vai ser renovado"});
    let (s, v) = pedir(&app, Method::POST, &anotar, Some(recado.clone())).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["estado"], "guardado", "{v}");
    assert!(v["frase"].as_str().unwrap().contains("Contrato de aluguel"));
    let (_, v) = pedir(&app, Method::POST, &anotar, Some(recado)).await;
    assert_eq!(v["estado"], "repetido", "{v}");
    let id = pagina["id"].as_str().unwrap();
    let (_, v) = pedir(&app, Method::GET, &format!("{base}/paginas/{id}"), None).await;
    let corpo = v["pagina"]["corpo"].as_str().unwrap();
    assert!(corpo.starts_with("Vence em março."), "{corpo}");
    assert_eq!(corpo.matches("renovado").count(), 1, "{corpo}");

    let (_, v) = pedir(
        &app,
        Method::POST,
        &anotar,
        Some(json!({"chave": "c2", "texto": "comprar café"})),
    )
    .await;
    assert_eq!(v["estado"], "na_caixa", "{v}");
    let caixa = format!("{base}/caixa");
    let (_, v) = pedir(&app, Method::GET, &caixa, None).await;
    assert_eq!(v.as_array().unwrap().len(), 1, "{v}");
    let decidir = format!("{caixa}/c2");
    let (s, _) = pedir(
        &app,
        Method::POST,
        &decidir,
        Some(json!({"nova": true, "descartar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, v) = pedir(&app, Method::POST, &decidir, Some(json!({"nova": true}))).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert!(v["corpo"].as_str().unwrap().contains("comprar café"), "{v}");
    let (_, v) = pedir(&app, Method::GET, &caixa, None).await;
    assert_eq!(v, json!([]));
}

/// F89.12: no chat, "anota isso" responde na hora, sem execução e sem modelo.
#[tokio::test]
async fn anota_isso_no_chat_nao_chama_o_bot() {
    let d = tempfile::tempdir().unwrap();
    let bot = d.path().join("bots/calc");
    std::fs::create_dir_all(&bot).unwrap();
    std::fs::write(
        bot.join("bot.toml"),
        "provedor = \"nenhum\"\nmodelo = \"m\"\n",
    )
    .unwrap();
    std::fs::write(bot.join("ALMA.md"), "Você calcula.").unwrap();
    let app = app(d.path());
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({"tarefa": "anota aí: o alvará saiu", "anotar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert!(v["resposta"].as_str().unwrap().contains("caixa de entrada"));
    assert!(v["execucao_id"].is_null(), "{v}");
    let (_, v) = pedir(&app, Method::GET, "/api/v1/cerebro/caixa", None).await;
    assert_eq!(v[0]["texto"], "o alvará saiu");
}
