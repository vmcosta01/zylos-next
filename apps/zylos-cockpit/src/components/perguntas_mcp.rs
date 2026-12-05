//! Perguntas que os servidores MCP fazem à pessoa no meio de uma chamada (F37.16), em
//! cartões no chat: a mensagem do servidor, o formulário dos campos pedidos e os botões
//! Recusar e Agora não. Sem perguntas, não mostra nada.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::{json, Value};
use wasm_bindgen_futures::spawn_local;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Pergunta {
    pub id: String,
    pub servidor: String,
    pub mensagem: String,
    #[serde(default)]
    pub execucao: Option<String>,
    #[serde(default)]
    pub campos: Vec<Value>,
}

/// O corpo do POST. `aceitar` exige um objeto JSON como conteúdo.
pub fn corpo(acao: &str, conteudo: Option<&str>) -> Result<String, String> {
    match acao {
        "aceitar" => {
            let texto = conteudo.ok_or_else(|| {
                crate::t!("faltou a resposta", "the answer is missing").to_string()
            })?;
            let v: Value = serde_json::from_str(texto)
                .map_err(|_| crate::t!("resposta inválida", "invalid answer").to_string())?;
            if !v.is_object() {
                return Err(crate::t!("resposta inválida", "invalid answer").to_string());
            }
            Ok(json!({"acao": "aceitar", "conteudo": v}).to_string())
        }
        "recusar" | "cancelar" => Ok(json!({"acao": acao}).to_string()),
        _ => Err(crate::t!("ação desconhecida", "unknown action").to_string()),
    }
}

async fn carregar() -> Option<Vec<Pergunta>> {
    let url = crate::gateway_http::api_url("/api/v1/mcp/perguntas").ok()?;
    let resp = crate::auth::authed(gloo_net::http::Request::get(&url))
        .send()
        .await
        .ok()?;
    if !resp.ok() {
        return None;
    }
    let v: Value = resp.json().await.ok()?;
    serde_json::from_value(v["perguntas"].clone()).ok()
}

/// Manda a resposta. 404 conta como feito (a pergunta já fechou: venceu ou outro respondeu).
async fn responder(id: &str, acao: &str, conteudo: Option<&str>) -> Result<(), String> {
    let url = crate::gateway_http::api_url(&format!(
        "/api/v1/mcp/perguntas/{}",
        crate::auth::url_encode(id)
    ))?;
    let req = crate::auth::authed(gloo_net::http::Request::post(&url))
        .header("Content-Type", "application/json")
        .body(corpo(acao, conteudo)?)
        .map_err(|e| format!("{e:?}"))?;
    let resp = req.send().await.map_err(|e| format!("{e:?}"))?;
    let status = resp.status();
    if resp.ok() || status == 404 {
        return Ok(());
    }
    let v: Value = resp.json().await.unwrap_or(Value::Null);
    Err(v["erro"]
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| crate::tf!("o gateway respondeu {}", "the gateway answered {}", status)))
}

/// Cartões das perguntas abertas. Atualiza a cada 3 s.
#[component]
pub fn PerguntasMcp() -> impl IntoView {
    let perguntas = RwSignal::new(Vec::<Pergunta>::new());
    let erros = RwSignal::new(std::collections::BTreeMap::<String, String>::new());
    // Respondidas aqui (uma atualização que já estava a caminho não as traz de volta) e as
    // que estão sendo enviadas (sem envio duplo).
    let respondidas = RwSignal::new(std::collections::BTreeSet::<String>::new());
    let enviando = RwSignal::new(std::collections::BTreeSet::<String>::new());
    let recarregar = move || {
        spawn_local(async move {
            if let Some(mut v) = carregar().await {
                respondidas.with_untracked(|r| v.retain(|p| !r.contains(&p.id)));
                erros.update(|m| m.retain(|id, _| v.iter().any(|p| p.id == *id)));
                perguntas.set(v);
            }
        });
    };
    recarregar();
    super::vivo::repetir(std::time::Duration::from_secs(3), move || async move {
        recarregar()
    });
    let enviar = move |id: String, acao: &'static str, conteudo: Option<String>| {
        if enviando.with_untracked(|e| e.contains(&id)) {
            return;
        }
        enviando.update(|e| {
            e.insert(id.clone());
        });
        spawn_local(async move {
            let r = responder(&id, acao, conteudo.as_deref()).await;
            enviando.update(|e| {
                e.remove(&id);
            });
            match r {
                Ok(()) => {
                    respondidas.update(|r| {
                        r.insert(id.clone());
                    });
                    perguntas.update(|v| v.retain(|p| p.id != id));
                    erros.update(|m| {
                        m.remove(&id);
                    });
                }
                Err(e) => erros.update(|m| {
                    m.insert(id, e);
                }),
            }
        });
    };

    view! {
        <div class="chat-perguntas-mcp" aria-live="polite">
            <For
                each=move || perguntas.get()
                key=|p| p.id.clone()
                children=move |p| {
                    let (id1, id2, id3, id4) = (p.id.clone(), p.id.clone(), p.id.clone(), p.id.clone());
                    let id5 = p.id.clone();
                    let ocupado = Signal::derive(move || enviando.with(|e| e.contains(&id5)));
                    let ao_enviar = Callback::new(move |texto: String| enviar(id1.clone(), "aceitar", Some(texto)));
                    view! {
                        <div class="card pergunta-mcp" role="region" aria-label=crate::tf!("Pergunta do servidor {}", "Question from server {}", p.servidor)>
                            <header class="computer-mini-head">
                                <i class="ph ph-question" aria-hidden="true"></i>
                                <strong>{crate::tf!("O servidor MCP {} pergunta", "The MCP server {} asks", p.servidor)}</strong>
                            </header>
                            <p class="pergunta-mcp-msg">{p.mensagem.clone()}</p>
                            <crate::components::interface_gerada::FormularioGerado campos=p.campos.clone() ao_enviar=ao_enviar />
                            <div class="pergunta-mcp-acoes">
                                <button class="cta-secondary" disabled=ocupado on:click=move |_| enviar(id2.clone(), "recusar", None)>
                                    {crate::t!("Recusar", "Refuse")}
                                </button>
                                <button class="cta-secondary" disabled=ocupado on:click=move |_| enviar(id3.clone(), "cancelar", None)>
                                    {crate::t!("Agora não", "Not now")}
                                </button>
                            </div>
                            {move || erros.with(|m| m.get(&id4).cloned()).map(|e| view! {
                                <p class="error-banner" role="alert">{e}</p>
                            })}
                        </div>
                    }
                }
            />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corpo_do_post() {
        let v: Value =
            serde_json::from_str(&corpo("aceitar", Some(r#"{"n":"a"}"#)).unwrap()).unwrap();
        assert_eq!(v, json!({"acao": "aceitar", "conteudo": {"n": "a"}}));
        assert!(corpo("aceitar", None).is_err());
        for ruim in ["\"x\"", "[1]", "42", "null", "{"] {
            assert!(corpo("aceitar", Some(ruim)).is_err(), "{ruim}");
        }
        assert_eq!(corpo("recusar", None).unwrap(), r#"{"acao":"recusar"}"#);
        assert_eq!(corpo("cancelar", None).unwrap(), r#"{"acao":"cancelar"}"#);
        assert!(corpo("outra", None).is_err());
    }
}
