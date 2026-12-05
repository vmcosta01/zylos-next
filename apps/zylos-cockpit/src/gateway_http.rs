//! Chamadas HTTP ao gateway com `Authorization: Bearer` (via [`crate::auth`]) e URL
//! resolvida por [`crate::gateway_config::gateway_base`] + [`crate::gateway_config::join_url`].
//!
//! Erros saem como texto curto (`HTTP 404`, `gateway não configurado`, ...) — passe por
//! [`crate::ui_error::user_message`] antes de mostrar ao usuário.

use gloo_net::http::{Request, RequestBuilder, Response};
use serde::{de::DeserializeOwned, Serialize};

/// Mensagem quando o cockpit não sabe onde está o gateway.
pub const NO_GATEWAY: &str = "gateway não configurado";

/// URL absoluta para `path` (`/api/v1/...`) ou erro se o gateway não está configurado.
pub fn api_url(path: &str) -> Result<String, String> {
    let base = crate::gateway_config::gateway_base().ok_or_else(|| NO_GATEWAY.to_string())?;
    Ok(crate::gateway_config::join_url(&base, path))
}

async fn finish<T: DeserializeOwned>(resp: Response) -> Result<T, String> {
    if !resp.ok() {
        return Err(format!("HTTP {}", resp.status()));
    }
    // 204/205 não têm corpo (o DELETE do gateway responde assim): sucesso, não erro de JSON.
    if matches!(resp.status(), 204 | 205) {
        return sem_corpo();
    }
    resp.json::<T>().await.map_err(|e| format!("{e:?}"))
}

/// Texto de erro com o `title` e o `detail` do problem+json do gateway, quando o corpo tem;
/// senão `HTTP n`. Serve às telas que mostram o motivo à pessoa (assistente, preferências).
pub fn texto_do_problema(status: u16, corpo: &str) -> String {
    let v: serde_json::Value = serde_json::from_str(corpo).unwrap_or_default();
    let titulo = v
        .get("title")
        .and_then(|t| t.as_str())
        .filter(|t| !t.is_empty());
    let detalhe = v
        .get("detail")
        .and_then(|t| t.as_str())
        .filter(|t| !t.is_empty());
    match (titulo, detalhe) {
        (Some(t), Some(d)) => format!("{t}: {d}"),
        (Some(t), None) => t.to_string(),
        (None, Some(d)) => d.to_string(),
        (None, None) => format!("HTTP {status}"),
    }
}

async fn finish_detalhado<T: DeserializeOwned>(resp: Response) -> Result<T, String> {
    if !resp.ok() {
        let status = resp.status();
        let corpo = resp.text().await.unwrap_or_default();
        return Err(texto_do_problema(status, &corpo));
    }
    if matches!(resp.status(), 204 | 205) {
        return sem_corpo();
    }
    resp.json::<T>().await.map_err(|e| format!("{e:?}"))
}

/// Como [`get_json`], mas o erro traz o motivo que o gateway deu ([`texto_do_problema`]).
pub async fn get_json_detalhado<T: DeserializeOwned>(path: &str) -> Result<T, String> {
    let resp = crate::auth::authed(Request::get(&api_url(path)?))
        .send()
        .await
        .map_err(|e| format!("{e:?}"))?;
    finish_detalhado(resp).await
}

/// Como [`post_json`], mas o erro traz o motivo que o gateway deu ([`texto_do_problema`]).
pub async fn post_json_detalhado<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, String> {
    let resp = crate::auth::authed(Request::post(&api_url(path)?))
        .header("Content-Type", "application/json")
        .body(serde_json::to_string(body).map_err(|e| e.to_string())?)
        .map_err(|e| format!("{e:?}"))?
        .send()
        .await
        .map_err(|e| format!("{e:?}"))?;
    finish_detalhado(resp).await
}

/// Como [`put_json`], mas o erro traz o motivo que o gateway deu ([`texto_do_problema`]).
pub async fn put_json_detalhado<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, String> {
    let resp = crate::auth::authed(Request::put(&api_url(path)?))
        .header("Content-Type", "application/json")
        .body(serde_json::to_string(body).map_err(|e| e.to_string())?)
        .map_err(|e| format!("{e:?}"))?
        .send()
        .await
        .map_err(|e| format!("{e:?}"))?;
    finish_detalhado(resp).await
}

/// O valor de uma resposta sem corpo: `null` (serve para `serde_json::Value`, `Option<_>` e `()`).
fn sem_corpo<T: DeserializeOwned>() -> Result<T, String> {
    serde_json::from_value(serde_json::Value::Null)
        .map_err(|_| "a resposta veio sem corpo, mas esperava-se um valor".to_string())
}

async fn send_json<B: Serialize, T: DeserializeOwned>(
    req: RequestBuilder,
    body: &B,
) -> Result<T, String> {
    let resp = crate::auth::authed(req)
        .header("Content-Type", "application/json")
        .body(serde_json::to_string(body).map_err(|e| e.to_string())?)
        .map_err(|e| format!("{e:?}"))?
        .send()
        .await
        .map_err(|e| format!("{e:?}"))?;
    finish(resp).await
}

/// `GET path` → JSON.
pub async fn get_json<T: DeserializeOwned>(path: &str) -> Result<T, String> {
    let resp = crate::auth::authed(Request::get(&api_url(path)?))
        .send()
        .await
        .map_err(|e| format!("{e:?}"))?;
    finish(resp).await
}

/// `POST path` com corpo JSON → JSON.
pub async fn post_json<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, String> {
    send_json(Request::post(&api_url(path)?), body).await
}

/// `PUT path` com corpo JSON → JSON.
pub async fn put_json<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, String> {
    send_json(Request::put(&api_url(path)?), body).await
}

/// `PATCH path` com corpo JSON → JSON.
pub async fn patch_json<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, String> {
    send_json(Request::patch(&api_url(path)?), body).await
}

/// `GET path` → texto (ex.: o TOML de um fluxo exportado).
pub async fn get_text(path: &str) -> Result<String, String> {
    let resp = crate::auth::authed(Request::get(&api_url(path)?))
        .send()
        .await
        .map_err(|e| format!("{e:?}"))?;
    if !resp.ok() {
        return Err(format!("HTTP {}", resp.status()));
    }
    resp.text().await.map_err(|e| format!("{e:?}"))
}

/// `DELETE path` com corpo JSON → JSON.
pub async fn delete_json<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, String> {
    send_json(Request::delete(&api_url(path)?), body).await
}

/// Baixa `url` com o token (um `<a href>` simples não leva o `Authorization`) e entrega o
/// conteúdo ao navegador como download de `nome`. `erro` monta a mensagem de status ruim.
pub async fn baixar(
    url: &str,
    nome: &str,
    acao: &str,
    erro: fn(u16, &str) -> String,
) -> Result<(), String> {
    use wasm_bindgen::JsCast;
    let resp = crate::auth::authed(gloo_net::http::Request::get(url))
        .send()
        .await
        .map_err(|e| {
            crate::tf!(
                "Sem conexão com o gateway: {e}",
                "No connection to the gateway: {e}"
            )
        })?;
    if !resp.ok() {
        return Err(erro(resp.status(), acao));
    }
    let bytes = resp.binary().await.map_err(|e| {
        crate::tf!(
            "Falha ao ler o arquivo: {e}",
            "Failed to read the file: {e}"
        )
    })?;
    let array = js_sys::Uint8Array::from(bytes.as_slice());
    let parts = js_sys::Array::of1(&array);
    let blob = web_sys::Blob::new_with_u8_array_sequence(&parts).map_err(|_| {
        crate::t!(
            "Não foi possível montar o arquivo.",
            "Could not build the file."
        )
        .to_string()
    })?;
    let obj = web_sys::Url::create_object_url_with_blob(&blob).map_err(|_| {
        crate::t!(
            "Não foi possível montar o arquivo.",
            "Could not build the file."
        )
        .to_string()
    })?;
    let doc = web_sys::window()
        .and_then(|w| w.document())
        .ok_or("Sem documento.")?;
    let a: web_sys::HtmlAnchorElement = doc
        .create_element("a")
        .map_err(|_| crate::t!("Sem documento.", "No document.").to_string())?
        .dyn_into()
        .map_err(|_| crate::t!("Sem documento.", "No document.").to_string())?;
    a.set_href(&obj);
    a.set_download(nome);
    a.click();
    let _ = web_sys::Url::revoke_object_url(&obj);
    Ok(())
}

#[cfg(test)]
mod testes_sem_corpo {
    use super::sem_corpo;

    #[test]
    fn resposta_sem_corpo_e_sucesso_para_value_option_e_unit() {
        assert_eq!(
            sem_corpo::<serde_json::Value>(),
            Ok(serde_json::Value::Null)
        );
        assert_eq!(sem_corpo::<Option<u32>>(), Ok(None));
        assert_eq!(sem_corpo::<()>(), Ok(()));
        // Um tipo que exige campos não existe sem corpo: erro claro, não pânico.
        assert!(sem_corpo::<Vec<u32>>().is_err());
    }

    #[test]
    fn problema_vira_texto_legivel() {
        use super::texto_do_problema as t;
        assert_eq!(
            t(
                424,
                r#"{"title":"Chave de API faltando","detail":"falta OPENAI_API_KEY"}"#
            ),
            "Chave de API faltando: falta OPENAI_API_KEY"
        );
        assert_eq!(
            t(404, r#"{"title":"Provedor não existe"}"#),
            "Provedor não existe"
        );
        assert_eq!(t(502, "<html>"), "HTTP 502");
        assert_eq!(t(500, ""), "HTTP 500");
    }
}
