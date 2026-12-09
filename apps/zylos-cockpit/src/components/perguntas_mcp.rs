//! Perguntas que os servidores MCP fazem à pessoa no meio de uma chamada (F37.16), em
//! cartões no chat: a mensagem do servidor, o formulário dos campos pedidos e os botões
//! Recusar e Agora não. Também os pedidos de aprovação dos `.zylos/mcp.toml` de
//! repositório. Sem nada pendente, não mostra nada.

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

/// Pedido de aprovação de um `.zylos/mcp.toml` de repositório.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ProjetoMcp {
    pub pasta: String,
    pub hash: String,
    #[serde(default)]
    pub mudou: bool,
    #[serde(default)]
    pub servidores: Vec<String>,
}

async fn carregar_projetos() -> Option<Vec<ProjetoMcp>> {
    let url = crate::gateway_http::api_url("/api/v1/mcp/projetos").ok()?;
    let resp = crate::auth::authed(gloo_net::http::Request::get(&url))
        .send()
        .await
        .ok()?;
    if !resp.ok() {
        return None;
    }
    let v: Value = resp.json().await.ok()?;
    serde_json::from_value(v["projetos"].clone()).ok()
}

/// Cartões dos repositórios que querem ligar servidores MCP: mostra cada comando e pede
/// a aprovação (só admin consegue aprovar; o gateway confere).
#[component]
pub fn ProjetosMcp() -> impl IntoView {
    let projetos = RwSignal::new(Vec::<ProjetoMcp>::new());
    let erros = RwSignal::new(std::collections::BTreeMap::<String, String>::new());
    let enviando = RwSignal::new(std::collections::BTreeSet::<String>::new());
    let recarregar = move || {
        spawn_local(async move {
            if let Some(v) = carregar_projetos().await {
                projetos.set(v);
            }
        });
    };
    recarregar();
    super::vivo::repetir(std::time::Duration::from_secs(5), move || async move {
        recarregar()
    });
    let decidir = move |p: ProjetoMcp, aprovar: bool| {
        if enviando.with_untracked(|e| e.contains(&p.pasta)) {
            return;
        }
        enviando.update(|e| {
            e.insert(p.pasta.clone());
        });
        spawn_local(async move {
            let corpo = json!({"pasta": p.pasta, "hash": p.hash, "aprovar": aprovar});
            let r: Result<Value, String> =
                crate::gateway_http::post_json_detalhado("/api/v1/mcp/projetos/decidir", &corpo)
                    .await;
            enviando.update(|e| {
                e.remove(&p.pasta);
            });
            match r {
                Ok(_) => projetos.update(|v| v.retain(|x| x.pasta != p.pasta)),
                Err(e) => erros.update(|m| {
                    m.insert(p.pasta.clone(), e);
                }),
            }
        });
    };
    view! {
        <div class="chat-projetos-mcp" aria-live="polite">
            <For
                each=move || projetos.get()
                key=|p| format!("{}/{}", p.pasta, p.hash)
                children=move |p| {
                    let (p1, p2) = (p.clone(), p.clone());
                    let pasta = p.pasta.clone();
                    let pasta2 = p.pasta.clone();
                    let ocupado = Signal::derive(move || enviando.with(|e| e.contains(&pasta2)));
                    view! {
                        <div class="card pergunta-mcp" role="region" aria-label=crate::t!("Servidores MCP do repositório", "Repository MCP servers")>
                            <header class="computer-mini-head">
                                <i class="ph ph-shield-warning" aria-hidden="true"></i>
                                <strong>{if p.mudou {
                                    crate::t!("O .zylos/mcp.toml deste repositório mudou", "This repository's .zylos/mcp.toml changed")
                                } else {
                                    crate::t!("Este repositório quer ligar servidores MCP", "This repository wants to start MCP servers")
                                }}</strong>
                            </header>
                            <p class="muted">{p.pasta.clone()}</p>
                            <p>{crate::t!("Aprovar roda estes comandos no seu computador:", "Approving runs these commands on your computer:")}</p>
                            <ul>
                                {p.servidores.iter().map(|l| view! { <li><code>{l.clone()}</code></li> }).collect_view()}
                            </ul>
                            <div class="pergunta-mcp-acoes">
                                <button class="btn btn-primary" disabled=ocupado on:click=move |_| decidir(p1.clone(), true)>
                                    {crate::t!("Aprovar", "Approve")}
                                </button>
                                <button class="cta-secondary" disabled=ocupado on:click=move |_| decidir(p2.clone(), false)>
                                    {crate::t!("Recusar", "Refuse")}
                                </button>
                            </div>
                            {move || erros.with(|m| m.get(&pasta).cloned()).map(|e| view! {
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
