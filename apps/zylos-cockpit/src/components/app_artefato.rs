//! Moldura de um artefato instalado como app (F47.9).
//!
//! No desktop, a janela `app-<id>` abre o cockpit com `?app=<id>`, que monta só esta moldura.
//! Ela busca a página do artefato no gateway (com a autenticação do cockpit) e mostra num
//! `iframe` com `sandbox="allow-scripts"` e a mesma política de conteúdo do gateway: a página
//! não alcança cookies, gateway, rede nem o IPC do Tauri. O `iframe` abre a moldura vazia do
//! gateway (`/moldura-de-app`), que avisa quando está pronta e recebe o HTML por `postMessage`;
//! com `srcdoc` ele herdaria a política do app de mesa, que proíbe os scripts da página (159).
//! Só com gateway em outra máquina, que o app não emoldura, continua o `srcdoc`. O único caminho para pedir algo ao
//! desktop é `postMessage({zylos: "notificar", titulo, texto})`; a moldura só aceita mensagens
//! do próprio `iframe`, repassa ao desktop e, quando o app ainda não tem a permissão, pergunta
//! à pessoa (Permitir/Negar). A resposta volta à página como `{zylos: "resposta", resultado}`.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::{json, Value};

/// Política da página dentro da moldura (a do gateway sem `sandbox`, que vai no `iframe`).
pub const CSP_PAGINA: &str = "default-src 'none'; script-src 'unsafe-inline'; \
     style-src 'unsafe-inline'; img-src data:; font-src data:; media-src data:; \
     connect-src 'none'; form-action 'none'; base-uri 'none'";

/// Id do app em `?app=<id>` (só letras minúsculas, dígitos e `-`, como o desktop gera).
pub fn id_da_busca(busca: &str) -> Option<String> {
    busca
        .trim_start_matches('?')
        .split('&')
        .find_map(|p| p.strip_prefix("app="))
        .filter(|id| {
            !id.is_empty()
                && id.len() <= 60
                && id
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        })
        .map(str::to_string)
}

/// `Some(id)` quando esta página é a janela de um app no desktop.
pub fn no_app() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        if !crate::nativo::no_desktop() {
            return None;
        }
        web_sys::window()
            .and_then(|w| w.location().search().ok())
            .and_then(|s| id_da_busca(&s))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

/// Endereço da moldura vazia, quando o gateway está nesta máquina (o que o `frame-src` do app
/// de mesa aceita).
pub fn moldura_do_gateway(base: &str) -> Option<String> {
    ["http://127.0.0.1:", "http://localhost:"]
        .iter()
        .any(|p| base.starts_with(p))
        .then(|| crate::gateway_config::join_url(base, "/moldura-de-app"))
}

/// Põe a política como `<meta>` logo no começo do documento (depois do `<!doctype>`, se houver),
/// antes de qualquer script da página.
pub fn pagina_isolada(html: &str) -> String {
    let meta = format!("<meta http-equiv=\"Content-Security-Policy\" content=\"{CSP_PAGINA}\">");
    let inicio = html.trim_start();
    if inicio
        .get(..9)
        .is_some_and(|p| p.eq_ignore_ascii_case("<!doctype"))
    {
        if let Some(fim) = inicio.find('>') {
            return format!("{}{meta}{}", &inicio[..=fim], &inicio[fim + 1..]);
        }
    }
    format!("{meta}{html}")
}

/// Só objetos com o campo `zylos` (texto) viram pedido; o resto da página é ignorado.
pub fn pedido_da_mensagem(v: &Value) -> Option<Value> {
    v.get("zylos")
        .and_then(Value::as_str)
        .filter(|z| *z != "resposta")?;
    Some(v.clone())
}

#[derive(Debug, Clone, Deserialize)]
struct MeuApp {
    projeto: String,
    slug: String,
    titulo: String,
}

#[component]
pub fn AppArtefato() -> impl IntoView {
    let pagina = RwSignal::new(None::<String>);
    let titulo = RwSignal::new(String::new());
    let falha = RwSignal::new(None::<String>);
    // Pedido parado esperando a pessoa responder Permitir/Negar.
    let pendente = RwSignal::new(None::<Value>);
    let moldura = NodeRef::<leptos::html::Iframe>::new();
    let endereco = crate::gateway_config::gateway_base().and_then(|b| moldura_do_gateway(&b));
    let com_srcdoc = endereco.is_none();
    // Quantas vezes a moldura vazia avisou que está pronta (de novo se a página recarregar).
    let prontas = RwSignal::new(0u32);

    wasm_bindgen_futures::spawn_local(async move {
        let app: MeuApp = match crate::nativo::invocar("meu_app_artefato", json!({})).await {
            Ok(a) => a,
            Err(e) => return falha.set(Some(e)),
        };
        titulo.set(app.titulo.clone());
        let caminho = format!(
            "/api/v1/projetos/{}/artefatos/{}",
            crate::auth::url_encode(&app.projeto),
            crate::auth::url_encode(&app.slug)
        );
        match crate::gateway_http::get_text(&caminho).await {
            Ok(html) => pagina.set(Some(pagina_isolada(&html))),
            Err(e) => falha.set(Some(crate::ui_error::user_message(&e))),
        }
    });

    let mandar = move |msg: Value| {
        #[cfg(target_arch = "wasm32")]
        if let Some(w) = moldura.get_untracked().and_then(|f| f.content_window()) {
            if let Ok(v) = js_sys::JSON::parse(&msg.to_string()) {
                let _ = w.post_message(&v, "*");
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (moldura, msg);
    };
    let responder_pagina =
        move |resultado: &str| mandar(json!({"zylos": "resposta", "resultado": resultado}));

    Effect::new(move |_| {
        if let (Some(html), 1..) = (pagina.get(), prontas.get()) {
            mandar(json!({ "pagina": html }));
        }
    });

    let enviar = move |pedido: Value| {
        wasm_bindgen_futures::spawn_local(async move {
            let r: Result<String, String> =
                crate::nativo::invocar("pedido_app_artefato", json!({"pedido": pedido.clone()}))
                    .await;
            match r.as_deref() {
                Ok("perguntar") => pendente.set(Some(pedido)),
                Ok(x) => responder_pagina(x),
                Err(e) => responder_pagina(&format!("erro: {e}")),
            }
        });
    };

    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::{closure::Closure, JsCast};
        let ouvir =
            Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |ev: web_sys::MessageEvent| {
                // Só a página do próprio iframe fala com a moldura.
                let Some(f) = moldura.get_untracked() else {
                    return;
                };
                let (Some(origem), Some(fonte)) = (f.content_window(), ev.source()) else {
                    return;
                };
                if !js_sys::Object::is(&origem, &fonte) {
                    return;
                }
                let texto = js_sys::JSON::stringify(&ev.data())
                    .ok()
                    .and_then(|s| s.as_string())
                    .unwrap_or_default();
                if texto.len() > 4096 {
                    return responder_pagina("grande demais");
                }
                if texto == r#"{"moldura":"pronta"}"# {
                    return prontas.update(|n| *n += 1);
                }
                // Um pedido por vez: enquanto a pessoa não responde, os outros voltam "ocupado".
                if pendente.get_untracked().is_some() {
                    return responder_pagina("ocupado");
                }
                let Ok(v) = serde_json::from_str::<Value>(&texto) else {
                    return;
                };
                if let Some(p) = pedido_da_mensagem(&v) {
                    enviar(p);
                }
            });
        if let Some(w) = web_sys::window() {
            let _ = w.add_event_listener_with_callback("message", ouvir.as_ref().unchecked_ref());
        }
        // A moldura vive o tempo da janela inteira.
        ouvir.forget();
    }

    let decidir = move |permitir: bool| {
        let Some(pedido) = pendente.get_untracked() else {
            return;
        };
        pendente.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            let r: Result<(), String> = crate::nativo::invocar(
                "responder_permissao_app",
                json!({"permissao": "notificacoes", "permitir": permitir}),
            )
            .await;
            match (r, permitir) {
                (Err(e), _) => falha.set(Some(e)),
                (Ok(()), true) => enviar(pedido),
                (Ok(()), false) => responder_pagina("bloqueado"),
            }
        });
    };

    view! {
        <div class="app-artefato">
            {move || pendente.get().map(|_| view! {
                <div class="app-artefato-permissao" role="alertdialog">
                    <span>{move || crate::tf!(
                        "{} quer mostrar notificações no computador.",
                        "{} wants to show notifications on this computer.",
                        titulo.get()
                    )}</span>
                    <button class="btn btn-sm" on:click=move |_| decidir(true)>{crate::t!("Permitir", "Allow")}</button>
                    <button class="btn btn-sm" on:click=move |_| decidir(false)>{crate::t!("Negar", "Deny")}</button>
                </div>
            })}
            {move || falha.get().map(|e| view! { <p class="error-text">{e}</p> })}
            <iframe
                node_ref=moldura
                title=move || titulo.get()
                sandbox="allow-scripts"
                referrerpolicy="no-referrer"
                src=endereco
                srcdoc=move || com_srcdoc.then(|| pagina.get().unwrap_or_default())
                style="border:0;width:100%;height:100vh"
            ></iframe>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_so_com_caracteres_do_desktop() {
        assert_eq!(id_da_busca("?app=proj-graf"), Some("proj-graf".into()));
        assert_eq!(id_da_busca("?x=1&app=a1"), Some("a1".into()));
        assert_eq!(id_da_busca("?app="), None);
        assert_eq!(id_da_busca("?app=../x"), None);
        assert_eq!(id_da_busca("?rapida=1"), None);
    }

    #[test]
    fn moldura_so_de_gateway_desta_maquina() {
        assert_eq!(
            moldura_do_gateway("http://127.0.0.1:3917/").as_deref(),
            Some("http://127.0.0.1:3917/moldura-de-app")
        );
        assert!(moldura_do_gateway("https://gw.exemplo.dev").is_none());
        assert!(moldura_do_gateway("http://localhost.exemplo.dev").is_none());
    }

    #[test]
    fn politica_entra_antes_dos_scripts() {
        let p = pagina_isolada("<!DOCTYPE html><html><script>x</script>");
        assert!(p.starts_with("<!DOCTYPE html><meta http-equiv=\"Content-Security-Policy\""));
        assert!(p.find("connect-src 'none'").unwrap() < p.find("<script>").unwrap());
        assert!(pagina_isolada("<p>oi</p>").starts_with("<meta "));
        // Começo com caractere de vários bytes não pode quebrar o corte.
        assert!(pagina_isolada("çãõé<p>").starts_with("<meta "));
    }

    #[test]
    fn so_pedidos_zylos_passam() {
        assert!(pedido_da_mensagem(&json!({"zylos": "notificar", "titulo": "t"})).is_some());
        assert!(pedido_da_mensagem(&json!({"zylos": "resposta"})).is_none());
        assert!(pedido_da_mensagem(&json!({"tipo": "x"})).is_none());
        assert!(pedido_da_mensagem(&json!("texto")).is_none());
    }
}
