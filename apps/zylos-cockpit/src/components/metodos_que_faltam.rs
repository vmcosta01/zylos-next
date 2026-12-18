//! Métodos de protocolo que o zylos ainda não atende (F59.11).
//!
//! Lê `GET /api/v1/protocolos/metodos-que-faltam`: o que um servidor MCP, um agente ACP ou um
//! agente A2A pediu e o zylos respondeu "método não encontrado" (a sessão seguiu). Mostrado no
//! painel de integrações; vazio, não aparece.

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;

/// Um método pedido e não atendido.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MetodoQueFalta {
    pub protocolo: String,
    pub metodo: String,
    pub vezes: u64,
}

#[derive(Debug, Deserialize)]
struct Resposta {
    metodos: Vec<MetodoQueFalta>,
}

/// Linha do painel: `MCP · sampling/createMessage · 3×`.
pub fn linha(m: &MetodoQueFalta) -> String {
    format!(
        "{} · {} · {}×",
        m.protocolo.to_uppercase(),
        m.metodo,
        m.vezes
    )
}

async fn buscar() -> Result<Vec<MetodoQueFalta>, String> {
    use gloo_net::http::Request;
    let url = crate::gateway_http::api_url("/api/v1/protocolos/metodos-que-faltam")?;
    let r = crate::auth::authed(Request::get(&url))
        .send()
        .await
        .map_err(|e| format!("{e:?}"))?;
    if !r.ok() {
        return Err(format!("HTTP {}", r.status()));
    }
    r.json::<Resposta>()
        .await
        .map(|r| r.metodos)
        .map_err(|e| format!("{e:?}"))
}

/// Lista dos métodos que faltam; sem nenhum (ou sem permissão), não mostra nada.
#[component]
pub fn MetodosQueFaltam() -> impl IntoView {
    let lista = RwSignal::new(Vec::<MetodoQueFalta>::new());
    Effect::new(move |_| {
        spawn_local(async move {
            if let Ok(v) = buscar().await {
                lista.set(v);
            }
        });
    });
    move || {
        let v = lista.get();
        (!v.is_empty()).then(|| {
            view! {
                <section class="metodos-que-faltam">
                    <h3>{crate::t!("Pedidos que o zylos ainda não atende", "Requests zylos does not handle yet")}</h3>
                    <p class="panel-subtitle">
                        {crate::t!(
                            "Outro programa (MCP, ACP ou A2A) pediu e recebeu \"método não encontrado\"; a conversa seguiu.",
                            "Another program (MCP, ACP or A2A) asked and got \"method not found\"; the session went on."
                        )}
                    </p>
                    <ul>
                        {v.iter().map(|m| view! { <li>{linha(m)}</li> }).collect_view()}
                    </ul>
                </section>
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_a_resposta_do_gateway_e_monta_a_linha() {
        let r: Resposta = serde_json::from_str(
            r#"{"metodos":[{"protocolo":"mcp","metodo":"sampling/createMessage","vezes":3}]}"#,
        )
        .unwrap();
        assert_eq!(linha(&r.metodos[0]), "MCP · sampling/createMessage · 3×");
    }
}
