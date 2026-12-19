//! F60.12: toda resposta de erro do gateway leva o código fixo do contrato
//! ([`zylos_contrato::erros`]), se dá para tentar de novo e a versão do contrato.
//!
//! Corpo JSON objeto ganha os campos (sem trocar os que o handler já pôs; JSON-RPC do MCP já os
//! leva em `error.data`); qualquer outro corpo
//! fica igual e só ganha os cabeçalhos. Corpo sem tamanho conhecido ou grande demais não é lido.

use axum::body::{to_bytes, Body};
use axum::extract::Request;
use axum::http::{header, HeaderValue};
use axum::middleware::Next;
use axum::response::Response;
use serde_json::Value;
use zylos_contrato::erros::{self, Codigo};

/// Corpo de erro maior que isto passa sem os campos (só cabeçalhos).
const MAX_CORPO: usize = 256 * 1024;

pub async fn marcar_erro(req: Request, next: Next) -> Response {
    let resp = next.run(req).await;
    let status = resp.status();
    if !(status.is_client_error() || status.is_server_error()) {
        return resp;
    }
    let (mut partes, corpo) = resp.into_parts();
    let codigo = partes
        .headers
        .get(erros::CABECALHO_CODIGO)
        .and_then(|v| v.to_str().ok())
        .and_then(Codigo::do_nome)
        .unwrap_or_else(|| Codigo::do_status_http(status.as_u16()));
    let h = &mut partes.headers;
    h.insert(
        erros::CABECALHO_CODIGO,
        HeaderValue::from_static(codigo.nome()),
    );
    h.insert(
        erros::CABECALHO_TENTAR,
        HeaderValue::from_static(if codigo.tentar_de_novo() {
            "sim"
        } else {
            "nao"
        }),
    );
    h.insert(erros::CABECALHO_VERSAO, HeaderValue::from(erros::VERSAO));

    let json = h
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("application/json"));
    let pequeno = axum::body::HttpBody::size_hint(&corpo)
        .upper()
        .is_some_and(|n| n <= MAX_CORPO as u64);
    if !(json && pequeno) {
        return Response::from_parts(partes, corpo);
    }
    let Ok(bytes) = to_bytes(corpo, MAX_CORPO).await else {
        // O corpo quebrou no meio: sai ao menos o código do contrato.
        let minimo = serde_json::json!({
            (erros::CAMPO_CODIGO): codigo.nome(),
            (erros::CAMPO_TENTAR): codigo.tentar_de_novo(),
            (erros::CAMPO_VERSAO): erros::VERSAO,
        });
        partes.headers.remove(header::CONTENT_LENGTH);
        return Response::from_parts(partes, Body::from(minimo.to_string()));
    };
    // Resposta JSON-RPC (MCP) já leva o código em `error.data`.
    let Ok(Value::Object(mut o)) = serde_json::from_slice::<Value>(&bytes) else {
        return Response::from_parts(partes, Body::from(bytes));
    };
    if o.contains_key("jsonrpc") {
        return Response::from_parts(partes, Body::from(bytes));
    }
    o.entry(erros::CAMPO_CODIGO)
        .or_insert_with(|| codigo.nome().into());
    o.entry(erros::CAMPO_TENTAR)
        .or_insert_with(|| codigo.tentar_de_novo().into());
    o.entry(erros::CAMPO_VERSAO)
        .or_insert_with(|| erros::VERSAO.into());
    let novo = serde_json::to_vec(&o).unwrap_or_else(|_| bytes.to_vec());
    partes
        .headers
        .insert(header::CONTENT_LENGTH, HeaderValue::from(novo.len()));
    Response::from_parts(partes, Body::from(novo))
}

#[cfg(test)]
mod testes {
    use super::*;
    use axum::http::StatusCode;
    use axum::response::IntoResponse;
    use axum::routing::get;
    use axum::{Json, Router};
    use tower::ServiceExt;

    async fn pedir(rota: &str) -> Response {
        let app = Router::new()
            .route(
                "/json",
                get(|| async {
                    (
                        StatusCode::NOT_FOUND,
                        Json(serde_json::json!({"error": "sumiu"})),
                    )
                }),
            )
            .route(
                "/texto",
                get(|| async { (StatusCode::TOO_MANY_REQUESTS, "devagar").into_response() }),
            )
            .route(
                "/proprio",
                get(|| async {
                    (
                        StatusCode::BAD_REQUEST,
                        Json(serde_json::json!({"error": "x", "codigo": "conflito"})),
                    )
                }),
            )
            .route("/ok", get(|| async { Json(serde_json::json!({"a": 1})) }))
            .layer(axum::middleware::from_fn(marcar_erro));
        app.oneshot(Request::get(rota).body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    async fn corpo(r: Response) -> Vec<u8> {
        to_bytes(r.into_body(), MAX_CORPO).await.unwrap().to_vec()
    }

    #[tokio::test]
    async fn erro_json_ganha_codigo_tentar_e_versao() {
        let r = pedir("/json").await;
        assert_eq!(r.headers()[erros::CABECALHO_CODIGO], "nao_encontrado");
        let v: Value = serde_json::from_slice(&corpo(r).await).unwrap();
        assert_eq!(v["error"], "sumiu");
        assert_eq!(v["codigo"], "nao_encontrado");
        assert_eq!(v["tentar_de_novo"], false);
        assert_eq!(v["versao_contrato"], erros::VERSAO);
    }

    #[tokio::test]
    async fn texto_fica_igual_e_ganha_cabecalhos() {
        let r = pedir("/texto").await;
        assert_eq!(r.headers()[erros::CABECALHO_CODIGO], "limite_de_uso");
        assert_eq!(r.headers()[erros::CABECALHO_TENTAR], "sim");
        assert_eq!(corpo(r).await, b"devagar");
    }

    #[tokio::test]
    async fn codigo_do_handler_vence_e_sucesso_passa_intacto() {
        let v: Value = serde_json::from_slice(&corpo(pedir("/proprio").await).await).unwrap();
        assert_eq!(v["codigo"], "conflito");
        let r = pedir("/ok").await;
        assert!(r.headers().get(erros::CABECALHO_CODIGO).is_none());
        assert_eq!(corpo(r).await, br#"{"a":1}"#);
    }
}
