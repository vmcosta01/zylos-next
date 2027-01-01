//! Chamadas HTTP ao gateway com `Authorization: Bearer` (via [`crate::auth`]) e URL
//! resolvida por [`crate::gateway_config::gateway_base`] + [`crate::gateway_config::join_url`].
//!
//! Erros saem como texto curto (`HTTP 404`, `gateway não configurado`, ...) — passe por
//! [`crate::ui_error::user_message`] antes de mostrar ao usuário. Quem decide pelo código
//! (409 = já existe, 403 = sem permissão...) usa as variantes `*_http`, que devolvem
//! `ErroHttp` com o status: nunca compare o texto da mensagem.

use gloo_net::http::{Request, RequestBuilder, Response};
use serde::{de::DeserializeOwned, Serialize};

/// Mensagem quando o cockpit não sabe onde está o gateway.
pub const NO_GATEWAY: &str = "gateway não configurado";

/// Erro de uma chamada ao gateway: `status` é o código HTTP quando o gateway respondeu
/// (`None` = sem gateway configurado, falha de rede ou JSON inválido).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErroHttp {
    pub status: Option<u16>,
    pub texto: String,
}

impl ErroHttp {
    fn sem_status(texto: impl Into<String>) -> Self {
        ErroHttp {
            status: None,
            texto: texto.into(),
        }
    }
}

impl std::fmt::Display for ErroHttp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.texto)
    }
}

impl From<ErroHttp> for String {
    fn from(e: ErroHttp) -> String {
        e.texto
    }
}

/// URL absoluta para `path` (`/api/v1/...`) ou erro se o gateway não está configurado.
pub fn api_url(path: &str) -> Result<String, String> {
    let base = crate::gateway_config::gateway_base().ok_or_else(|| NO_GATEWAY.to_string())?;
    Ok(crate::gateway_config::join_url(&base, path))
}

/// Texto de erro com o `title` e o `detail` do problem+json do gateway, ou com o `error`, quando o
/// corpo tem; senão `HTTP n`. Serve às telas que mostram o motivo à pessoa (assistente, preferências).
pub fn texto_do_problema(status: u16, corpo: &str) -> String {
    let v: serde_json::Value = serde_json::from_str(corpo).unwrap_or_default();
    let titulo = v
        .get("title")
        .and_then(|t| t.as_str())
        .filter(|t| !t.is_empty());
    // Rotas antigas respondem `error` ou `erro` em vez do problem+json.
    let detalhe = ["detail", "erro", "error"]
        .into_iter()
        .filter_map(|k| v.get(k).and_then(|t| t.as_str()))
        .find(|t| !t.is_empty());
    match (titulo, detalhe) {
        (Some(t), Some(d)) => format!("{t}: {d}"),
        (Some(t), None) => t.to_string(),
        (None, Some(d)) => d.to_string(),
        (None, None) => match v.get("error").and_then(|t| t.as_str()) {
            Some(e) if !e.is_empty() => e.to_string(),
            _ => format!("HTTP {status}"),
        },
    }
}

/// O texto de erro das telas que não pedem o motivo: o da recusa (4xx) vem junto assim mesmo,
/// porque sem ele a pessoa só veria "HTTP 409". Falta de login e falha do servidor seguem só com
/// o código, que vira frase em [`crate::ui_error::user_message`].
fn texto_da_recusa(status: u16, corpo: &str) -> String {
    let motivo = texto_do_problema(status, corpo);
    let legivel = crate::ui_error::user_message(&motivo) != crate::ui_error::GENERIC_MSG;
    let recusa = (400..500).contains(&status) && !crate::auth::is_auth_denied(status);
    if recusa && legivel {
        motivo
    } else {
        format!("HTTP {status}")
    }
}

/// O valor de uma resposta sem corpo: `null` (serve para `serde_json::Value`, `Option<_>` e `()`).
fn sem_corpo<T: DeserializeOwned>() -> Result<T, String> {
    serde_json::from_value(serde_json::Value::Null)
        .map_err(|_| "a resposta veio sem corpo, mas esperava-se um valor".to_string())
}

fn url_http(path: &str) -> Result<String, ErroHttp> {
    api_url(path).map_err(ErroHttp::sem_status)
}

fn rede(e: gloo_net::Error) -> ErroHttp {
    // O detalhe técnico vai para o console; a tela mostra a frase clara.
    ErroHttp::sem_status(crate::ui_error::report("gateway", &format!("{e:?}")))
}

#[derive(Clone, Copy)]
enum Metodo {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

fn corpo_json<B: Serialize>(body: &B) -> Result<Option<String>, ErroHttp> {
    serde_json::to_string(body)
        .map(Some)
        .map_err(|e| ErroHttp::sem_status(e.to_string()))
}

/// Envia o pedido, com o token.
async fn mandar(metodo: Metodo, path: &str, corpo: Option<String>) -> Result<Response, ErroHttp> {
    let url = url_http(path)?;
    let req: RequestBuilder = match metodo {
        Metodo::Get => Request::get(&url),
        Metodo::Post => Request::post(&url),
        Metodo::Put => Request::put(&url),
        Metodo::Patch => Request::patch(&url),
        Metodo::Delete => Request::delete(&url),
    };
    let req = crate::auth::authed(req);
    match corpo {
        Some(c) => {
            req.header("Content-Type", "application/json")
                .body(c)
                .map_err(rede)?
                .send()
                .await
        }
        None => req.send().await,
    }
    .map_err(rede)
}

/// Envia o pedido (com o token) e confere o status. Não é genérico de propósito: as
/// variantes por tipo só acrescentam a leitura do JSON ([`ler`]), o que mantém o wasm pequeno.
/// `detalhado` põe no texto do erro o motivo que o gateway deu ([`texto_do_problema`]).
async fn enviar(
    metodo: Metodo,
    path: &str,
    corpo: Option<String>,
    detalhado: bool,
) -> Result<Response, ErroHttp> {
    let resp = mandar(metodo, path, corpo).await?;
    if !resp.ok() {
        let status = resp.status();
        let corpo = resp.text().await.unwrap_or_default();
        let texto = if detalhado {
            texto_do_problema(status, &corpo)
        } else {
            texto_da_recusa(status, &corpo)
        };
        return Err(ErroHttp {
            status: Some(status),
            texto,
        });
    }
    Ok(resp)
}

async fn ler<T: DeserializeOwned>(resp: Response) -> Result<T, ErroHttp> {
    // 204/205 não têm corpo (o DELETE do gateway responde assim): sucesso, não erro de JSON.
    if matches!(resp.status(), 204 | 205) {
        return sem_corpo().map_err(ErroHttp::sem_status);
    }
    resp.json::<T>().await.map_err(rede)
}

/// `GET path` → JSON, com o status no erro ([`ErroHttp`]).
pub async fn get_json_http<T: DeserializeOwned>(path: &str) -> Result<T, ErroHttp> {
    ler(enviar(Metodo::Get, path, None, false).await?).await
}

/// `POST path` com corpo JSON → JSON, com o status no erro ([`ErroHttp`]).
pub async fn post_json_http<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, ErroHttp> {
    ler(enviar(Metodo::Post, path, corpo_json(body)?, false).await?).await
}

/// `DELETE path` sem corpo → JSON (204 vira `null`), com o status no erro ([`ErroHttp`]).
pub async fn delete_http<T: DeserializeOwned>(path: &str) -> Result<T, ErroHttp> {
    ler(enviar(Metodo::Delete, path, None, false).await?).await
}

/// Como [`get_json_http`], mas o texto do erro traz o motivo que o gateway deu
/// ([`texto_do_problema`]).
pub async fn get_json_detalhado_http<T: DeserializeOwned>(path: &str) -> Result<T, ErroHttp> {
    ler(enviar(Metodo::Get, path, None, true).await?).await
}

/// Como [`post_json_http`], mas o texto do erro traz o motivo que o gateway deu
/// ([`texto_do_problema`]).
pub async fn post_json_detalhado_http<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, ErroHttp> {
    ler(enviar(Metodo::Post, path, corpo_json(body)?, true).await?).await
}

/// Como [`get_json`], mas o erro traz o motivo que o gateway deu ([`texto_do_problema`]).
pub async fn get_json_detalhado<T: DeserializeOwned>(path: &str) -> Result<T, String> {
    Ok(get_json_detalhado_http(path).await?)
}

/// Como [`post_json`], mas o erro traz o motivo que o gateway deu ([`texto_do_problema`]).
pub async fn post_json_detalhado<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, String> {
    Ok(post_json_detalhado_http(path, body).await?)
}

/// Como [`put_json`], mas o erro traz o motivo que o gateway deu ([`texto_do_problema`]).
pub async fn put_json_detalhado<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, String> {
    Ok(ler(enviar(Metodo::Put, path, corpo_json(body)?, true).await?).await?)
}

/// `PUT path`; o 409 não é erro, é a segunda resposta possível, e vem em `Err`.
pub async fn put_json_ou_conflito<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<Result<T, T>, ErroHttp> {
    let resp = mandar(Metodo::Put, path, corpo_json(body)?).await?;
    match resp.status() {
        409 => Ok(Err(resp.json().await.map_err(rede)?)),
        200..=299 => ler(resp).await.map(Ok),
        status => Err(ErroHttp {
            status: Some(status),
            texto: texto_do_problema(status, &resp.text().await.unwrap_or_default()),
        }),
    }
}

/// `GET path` → JSON.
pub async fn get_json<T: DeserializeOwned>(path: &str) -> Result<T, String> {
    Ok(get_json_http(path).await?)
}

/// `POST path` com corpo JSON → JSON.
pub async fn post_json<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, String> {
    Ok(post_json_http(path, body).await?)
}

/// `POST path` com um arquivo cru no corpo → JSON; o erro traz o motivo que o gateway deu.
pub async fn enviar_bytes<T: DeserializeOwned>(
    path: &str,
    bytes: js_sys::Uint8Array,
) -> Result<T, String> {
    let resp = crate::auth::authed(Request::post(&api_url(path)?))
        .header("Content-Type", "application/octet-stream")
        .body(bytes)
        .map_err(|e| format!("{e:?}"))?
        .send()
        .await
        .map_err(|e| format!("{e:?}"))?;
    if !resp.ok() {
        let status = resp.status();
        return Err(texto_do_problema(
            status,
            &resp.text().await.unwrap_or_default(),
        ));
    }
    Ok(ler(resp).await?)
}

/// `POST path` com o arquivo no corpo → JSON, com o motivo no erro.
pub async fn post_arquivo<T: DeserializeOwned>(
    path: &str,
    arquivo: &web_sys::File,
) -> Result<T, String> {
    let resp = crate::auth::authed(Request::post(&url_http(path)?))
        .body(arquivo.clone())
        .map_err(rede)?
        .send()
        .await
        .map_err(rede)?;
    if !resp.ok() {
        let texto = resp.text().await.unwrap_or_default();
        return Err(texto_do_problema(resp.status(), &texto));
    }
    Ok(ler(resp).await?)
}

/// `PUT path` com corpo JSON → JSON.
pub async fn put_json<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, String> {
    Ok(ler(enviar(Metodo::Put, path, corpo_json(body)?, false).await?).await?)
}

/// `PATCH path` com corpo JSON → JSON.
pub async fn patch_json<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, String> {
    Ok(ler(enviar(Metodo::Patch, path, corpo_json(body)?, false).await?).await?)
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
    Ok(ler(enviar(Metodo::Delete, path, corpo_json(body)?, false).await?).await?)
}

/// Como [`delete_json`], mas o erro traz o motivo que o gateway deu ([`texto_do_problema`]).
pub async fn delete_json_detalhado<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, String> {
    Ok(ler(enviar(Metodo::Delete, path, corpo_json(body)?, true).await?).await?)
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

    #[test]
    fn recusa_mostra_o_motivo_do_gateway() {
        use super::texto_da_recusa as t;
        let corpo = r#"{"title":"Não deu","detail":"a tarefa 2 espera outras terminarem"}"#;
        assert_eq!(
            t(409, corpo),
            "Não deu: a tarefa 2 espera outras terminarem"
        );
        for status in [401, 403, 500] {
            assert_eq!(t(status, corpo), format!("HTTP {status}"));
        }
        assert_eq!(t(404, ""), "HTTP 404");
        assert_eq!(t(422, r#"{"error":"JsValue(TypeError)"}"#), "HTTP 422");
    }
}
