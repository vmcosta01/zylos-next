//! A página vazia em que o cockpit mostra um artefato instalado como app (F47.9, 159).
//!
//! Um `iframe` com `srcdoc` herda a política de conteúdo de quem o cria, e a do app de mesa
//! proíbe script embutido. Esta página tem endereço e política próprios: recebe o HTML do
//! artefato de quem a emoldura, por `postMessage`, e o escreve em si mesma. Roda isolada
//! (origem opaca), sem rede. Não traz dado nenhum, por isso responde sem login: o `iframe`
//! não tem como mandar o token.

use axum::{http::header, response::IntoResponse, routing::get, Router};

pub const CAMINHO: &str = "/moldura-de-app";

/// A política de [`crate::projetos_api`] para artefatos, mais quem pode emoldurar: o app de
/// mesa (`tauri`) e o cockpit nesta máquina.
const POLITICA: &str = "sandbox allow-scripts; default-src 'none'; \
     script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:; font-src data:; \
     media-src data:; connect-src 'none'; form-action 'none'; base-uri 'none'; \
     frame-ancestors tauri: http://tauri.localhost https://tauri.localhost \
     http://localhost:* http://127.0.0.1:*";

const PAGINA: &str = r#"<!doctype html>
<meta charset="utf-8">
<title>zylos</title>
<script>
addEventListener("message", function receber(ev) {
  if (ev.source !== parent || !ev.data || typeof ev.data.pagina !== "string") return;
  removeEventListener("message", receber);
  document.open();
  document.write(ev.data.pagina);
  document.close();
});
parent.postMessage({ moldura: "pronta" }, "*");
</script>
"#;

pub fn rotas() -> Router {
    Router::new().route(CAMINHO, get(get_moldura))
}

async fn get_moldura() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CONTENT_SECURITY_POLICY, POLITICA),
        ],
        PAGINA,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;

    /// 159: responde sem token, com a própria política, e a camada de segurança não a troca.
    #[tokio::test]
    async fn moldura_responde_sem_login_com_politica_propria() {
        let token = crate::token_processo::TokenProcesso::novo(Some(&"t".repeat(32)));
        let r = rotas()
            .layer(axum::middleware::from_fn_with_state(
                token,
                crate::token_processo::exigir_token_processo,
            ))
            .layer(axum::middleware::from_fn(
                crate::security_headers::security_headers,
            ))
            .oneshot(Request::get(CAMINHO).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::OK);
        let politica = r.headers()["content-security-policy"].to_str().unwrap();
        for parte in [
            "sandbox allow-scripts;",
            "script-src 'unsafe-inline';",
            "connect-src 'none';",
            "frame-ancestors tauri: http://tauri.localhost",
        ] {
            assert!(politica.contains(parte), "falta {parte}: {politica}");
        }
    }
}
