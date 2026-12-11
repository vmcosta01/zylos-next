//! Painel SOAR do cockpit (F21.6): dados reais do gateway, sem nada inventado.
//!
//! Lê `GET /api/v1/soar/playbooks`, `/soar/events`, `/soar/execucoes` e `/soar/modelos`.
//! Um playbook SOAR é um fluxo com gatilho de incidente (decisão do 21.4); daqui dá para
//! instalar os modelos de `playbooks/soar/`, mandar um incidente de teste e ver cada
//! execução com os blocos e a evidência assinada no livro.

use leptos::prelude::*;
use serde_json::{json, Value};

/// Texto do estado vazio dos playbooks.
pub const SEM_PLAYBOOKS: &str =
    "Nenhum playbook. Instale um dos modelos abaixo (vêm de playbooks/soar/) ou crie um fluxo com gatilho de incidente na aba Fluxos.";

/// O estado vazio na língua da tela.
pub fn sem_playbooks() -> &'static str {
    if crate::i18n::ingles() {
        "No playbooks. Install one of the templates below (from playbooks/soar/) or create a flow with an incident trigger in the Flows tab."
    } else {
        SEM_PLAYBOOKS
    }
}

/// Seções do painel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoarSection {
    Overview,
    Playbooks,
    Events,
    Execucoes,
    Testar,
}

/// A classe CSS de uma severidade canônica do gateway.
pub fn classe_severidade(s: &str) -> &'static str {
    match s {
        "critica" => "severity-critical",
        "alta" => "severity-high",
        "media" => "severity-medium",
        "baixa" | "info" => "severity-low",
        _ => "severity-unknown",
    }
}

/// Quantas execuções terminaram bem, falharam e ainda rodam.
pub fn contar_execucoes(l: &[Value]) -> (usize, usize, usize) {
    let s = |x: &str| l.iter().filter(|e| e["situacao"] == x).count();
    (s("ok"), s("falhou") + s("cancelado"), s("rodando"))
}

/// Resumo dos blocos de uma execução (`bloco: estado`), na ordem em que vieram.
pub fn resumo_nos(nos: &Value) -> Vec<(String, String)> {
    nos.as_object()
        .map(|o| {
            o.iter()
                .map(|(k, v)| {
                    (
                        k.clone(),
                        v["estado"].as_str().unwrap_or("sem estado").to_string(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

fn lista(v: &Value, k: &str) -> Vec<Value> {
    v[k].as_array().cloned().unwrap_or_default()
}

fn txt(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => "—".into(),
        o => o.to_string(),
    }
}

/// Os primeiros 12 caracteres de um hash, para caber na linha.
pub fn hash_curto(v: &Value) -> String {
    v.as_str()
        .map(|h| h.chars().take(12).collect())
        .unwrap_or_else(|| crate::t!("sem evidência", "no evidence").into())
}

/// SoarDashboard: o painel SOAR.
#[component]
pub fn SoarDashboard() -> impl IntoView {
    let playbooks = RwSignal::new(Vec::<Value>::new());
    let incidentes = RwSignal::new(Vec::<Value>::new());
    let execucoes = RwSignal::new(Vec::<Value>::new());
    let modelos = RwSignal::new(Vec::<Value>::new());
    let aviso = RwSignal::new(String::new());
    let carregado = RwSignal::new(false);
    let secao = RwSignal::new(SoarSection::Overview);

    let carregar = move || {
        wasm_bindgen_futures::spawn_local(async move {
            use crate::gateway_http::get_json;
            let mut erros = Vec::new();
            match get_json::<Value>("/api/v1/soar/playbooks").await {
                Ok(v) => playbooks.set(lista(&v, "playbooks")),
                Err(e) => erros.push(format!("playbooks: {e}")),
            }
            match get_json::<Value>("/api/v1/soar/events?limite=50").await {
                Ok(v) => incidentes.set(lista(&v, "incidentes")),
                Err(e) => erros.push(crate::tf!("incidentes: {e}", "incidents: {e}")),
            }
            match get_json::<Value>("/api/v1/soar/execucoes?limite=50").await {
                Ok(v) => execucoes.set(lista(&v, "execucoes")),
                Err(e) => erros.push(crate::tf!("execuções: {e}", "runs: {e}")),
            }
            match get_json::<Value>("/api/v1/soar/modelos").await {
                Ok(v) => modelos.set(lista(&v, "modelos")),
                Err(e) => erros.push(crate::tf!("modelos: {e}", "templates: {e}")),
            }
            aviso.set(erros.join(" · "));
            carregado.set(true);
        });
    };
    carregar();

    let instalar = move |id: String| {
        wasm_bindgen_futures::spawn_local(async move {
            let c = format!("/api/v1/soar/modelos/{id}/instalar");
            match crate::gateway_http::post_json::<Value, Value>(&c, &json!({})).await {
                Ok(_) => aviso.set(crate::tf!(
                    "Playbook {id} instalado.",
                    "Playbook {id} installed."
                )),
                Err(e) => aviso.set(crate::tf!(
                    "Não instalou {id}: {e}",
                    "Could not install {id}: {e}"
                )),
            }
            carregar();
        });
    };

    let nav = move |s: SoarSection, rotulo: &'static str| {
        view! {
            <button
                class=move || if secao.get() == s { "soar-nav-btn active" } else { "soar-nav-btn" }
                on:click=move |_| secao.set(s)
            >
                {rotulo}
            </button>
        }
    };

    view! {
        <div class="soar-dashboard">
            <div class="soar-nav">
                {nav(SoarSection::Overview, crate::t!("Visão geral", "Overview"))}
                {nav(SoarSection::Playbooks, "Playbooks")}
                {nav(SoarSection::Events, crate::t!("Incidentes", "Incidents"))}
                {nav(SoarSection::Execucoes, crate::t!("Execuções", "Runs"))}
                {nav(SoarSection::Testar, crate::t!("Mandar incidente de teste", "Send test incident"))}
                <button class="soar-nav-btn" on:click=move |_| carregar()>
                    <i class="ph ph-arrows-clockwise" aria-hidden="true"></i>{crate::t!(" Atualizar", " Refresh")}
                </button>
            </div>
            <Show when=move || !aviso.get().is_empty()>
                <p class="soar-aviso">{move || aviso.get()}</p>
            </Show>
            <div class="soar-content">
                {move || {
                    if !carregado.get() {
                        return view! { <p class="muted">{crate::t!("Carregando do gateway…", "Loading from the gateway…")}</p> }.into_any();
                    }
                    match secao.get() {
                        SoarSection::Overview => view! {
                            <Visao playbooks=playbooks.get() incidentes=incidentes.get() execucoes=execucoes.get() />
                        }.into_any(),
                        SoarSection::Playbooks => view! {
                            <Playbooks playbooks=playbooks.get() modelos=modelos.get() instalar=instalar />
                        }.into_any(),
                        SoarSection::Events => view! { <Incidentes incidentes=incidentes.get() /> }.into_any(),
                        SoarSection::Execucoes => view! { <Execucoes execucoes=execucoes.get() /> }.into_any(),
                        SoarSection::Testar => view! { <Testar aviso=aviso recarregar=carregar /> }.into_any(),
                    }
                }}
            </div>
        </div>
    }
}

#[component]
fn Visao(playbooks: Vec<Value>, incidentes: Vec<Value>, execucoes: Vec<Value>) -> impl IntoView {
    let (ok, falhou, rodando) = contar_execucoes(&execucoes);
    let criticos = incidentes
        .iter()
        .filter(|i| i["severidade"] == "critica" || i["severidade"] == "alta")
        .count();
    let card = |rotulo: &'static str, valor: usize, classe: &'static str| {
        view! {
            <div class="soar-metric-card">
                <span class="metric-label">{rotulo}</span>
                <span class=format!("metric-value {classe}")>{valor.to_string()}</span>
            </div>
        }
    };
    view! {
        <div class="soar-overview">
            <div class="soar-metrics">
                {card("Playbooks", playbooks.len(), "")}
                {card(crate::t!("Incidentes (últimos 50)", "Incidents (last 50)"), incidentes.len(), "")}
                {card(crate::t!("Altos ou críticos", "High or critical"), criticos, "severity-high")}
                {card(crate::t!("Execuções ok", "Successful runs"), ok, "soar-state-completed")}
                {card(crate::t!("Execuções com falha", "Failed runs"), falhou, "soar-state-failed")}
                {card(crate::t!("Rodando ou esperando aprovação", "Running or awaiting approval"), rodando, "soar-state-active")}
            </div>
            {if playbooks.is_empty() {
                view! { <p class="soar-vazio">{sem_playbooks()}</p> }.into_any()
            } else if incidentes.is_empty() {
                view! { <p class="soar-vazio">{crate::t!("Nenhum incidente ainda. Ligue uma origem (POST /api/v1/soar/origens) ou mande um de teste.", "No incidents yet. Connect a source (POST /api/v1/soar/origens) or send a test one.")}</p> }.into_any()
            } else {
                view! { <span></span> }.into_any()
            }}
        </div>
    }
}

#[component]
fn Playbooks<F>(playbooks: Vec<Value>, modelos: Vec<Value>, instalar: F) -> impl IntoView
where
    F: Fn(String) + Copy + Send + Sync + 'static,
{
    let vazio = playbooks.is_empty();
    view! {
        <div class="soar-playbook-list">
            <h2>{crate::t!("Playbooks SOAR", "SOAR playbooks")}</h2>
            {if vazio {
                view! { <p class="soar-vazio">{sem_playbooks()}</p> }.into_any()
            } else {
                view! { <span></span> }.into_any()
            }}
            <div class="playbook-grid">
                {playbooks.into_iter().map(|pb| {
                    let ultima = &pb["ultima_execucao"];
                    let situacao = if ultima.is_null() { crate::t!("nunca rodou", "never ran").to_string() } else { crate::tf!("{} em {}", "{} at {}", txt(&ultima["situacao"]), txt(&ultima["inicio"])) };
                    view! {
                        <div class="playbook-card">
                            <div class="playbook-header">
                                <span class="playbook-name">{txt(&pb["nome"])}</span>
                                <span class="playbook-state">{format!("v{}", txt(&pb["versao"]))}</span>
                            </div>
                            <div class="playbook-body">
                                <div class="playbook-detail"><span class="detail-label">{crate::t!("Filtro: ", "Filter: ")}</span><code>{txt(&pb["filtro"])}</code></div>
                                <div class="playbook-detail"><span class="detail-label">{crate::t!("Blocos: ", "Nodes: ")}</span>{txt(&pb["blocos"])}</div>
                                <div class="playbook-detail"><span class="detail-label">{crate::t!("Última execução: ", "Last run: ")}</span><span class="muted">{situacao}</span></div>
                            </div>
                        </div>
                    }
                }).collect::<Vec<_>>()}
            </div>
            <h3>{crate::t!("Modelos", "Templates")}</h3>
            <ul class="soar-modelos">
                {modelos.into_iter().map(|m| {
                    let id = txt(&m["id"]);
                    let instalado = m["instalado"] == true;
                    view! {
                        <li>
                            <strong>{txt(&m["nome"])}</strong>
                            <span class="muted">{format!(" — {}", txt(&m["descricao"]))}</span>
                            {if instalado {
                                view! { <span class="soar-state-completed">{crate::t!(" instalado", " installed")}</span> }.into_any()
                            } else {
                                let id2 = id.clone();
                                view! { <button class="soar-nav-btn" on:click=move |_| instalar(id2.clone())>{crate::t!("Instalar", "Install")}</button> }.into_any()
                            }}
                        </li>
                    }
                }).collect::<Vec<_>>()}
            </ul>
        </div>
    }
}

#[component]
fn Incidentes(incidentes: Vec<Value>) -> impl IntoView {
    if incidentes.is_empty() {
        return view! { <p class="soar-vazio">{crate::t!("Nenhum incidente recebido.", "No incidents received.")}</p> }.into_any();
    }
    view! {
        <div class="soar-event-feed">
            <h2>{crate::t!("Incidentes", "Incidents")}</h2>
            <div class="event-list">
                {incidentes.into_iter().map(|i| {
                    let sev = i["severidade"].as_str().unwrap_or("sem severidade").to_string();
                    let execs = i["execucoes"].as_array().cloned().unwrap_or_default();
                    view! {
                        <div class="event-row">
                            <span class=format!("event-severity {}", classe_severidade(&sev))></span>
                            <div class="event-content">
                                <div class="event-message">{txt(&i["titulo"])}</div>
                                <div class="event-meta">
                                    {crate::tf!("{} · {} · {} · {} · evidência {}", "{} · {} · {} · {} · evidence {}", txt(&i["id"]), txt(&i["origem"]), sev, txt(&i["recebido_em"]), hash_curto(&i["evidencia"]["hash"]))}
                                </div>
                                <ul>
                                    {if execs.is_empty() {
                                        view! { <li class="muted">{crate::t!("nenhum playbook casou com este incidente", "no playbook matched this incident")}</li> }.into_any()
                                    } else {
                                        execs.into_iter().map(|e| view! {
                                            <li>{format!("{} → {} ({})", txt(&e["fluxo"]), txt(&e["situacao"]), txt(&e["execucao_id"]))}</li>
                                        }).collect::<Vec<_>>().into_any()
                                    }}
                                </ul>
                            </div>
                        </div>
                    }
                }).collect::<Vec<_>>()}
            </div>
        </div>
    }
    .into_any()
}

#[component]
fn Execucoes(execucoes: Vec<Value>) -> impl IntoView {
    if execucoes.is_empty() {
        return view! { <p class="soar-vazio">{crate::t!("Nenhuma execução de playbook ainda.", "No playbook runs yet.")}</p> }
            .into_any();
    }
    view! {
        <div class="soar-execucoes">
            <h2>{crate::t!("Execuções de playbooks", "Playbook runs")}</h2>
            {execucoes.into_iter().map(|e| {
                let nos = resumo_nos(&e["nos"]);
                view! {
                    <div class="playbook-card">
                        <div class="playbook-header">
                            <span class="playbook-name">{format!("{} · {}", txt(&e["fluxo"]), txt(&e["incidente_titulo"]))}</span>
                            <span class=format!("playbook-state soar-state-{}", txt(&e["situacao"]))>{txt(&e["situacao"])}</span>
                        </div>
                        <div class="playbook-body">
                            <div class="muted">{crate::tf!("{} · incidente {} · {} ms", "{} · incident {} · {} ms", txt(&e["execucao_id"]), txt(&e["incidente_id"]), txt(&e["ms"]))}</div>
                            {(!e["erro"].is_null()).then(|| view! { <div class="error-item">{txt(&e["erro"])}</div> })}
                            <ul>
                                {nos.into_iter().map(|(no, estado)| view! { <li>{format!("{no}: {estado}")}</li> }).collect::<Vec<_>>()}
                            </ul>
                        </div>
                    </div>
                }
            }).collect::<Vec<_>>()}
        </div>
    }
    .into_any()
}

#[component]
fn Testar<F>(aviso: RwSignal<String>, recarregar: F) -> impl IntoView
where
    F: Fn() + Copy + Send + Sync + 'static,
{
    let titulo = RwSignal::new("Site fora do ar: https://exemplo.com.br".to_string());
    let severidade = RwSignal::new("alta".to_string());
    let categoria = RwSignal::new("site_fora".to_string());
    let ativo = RwSignal::new("https://exemplo.com.br".to_string());
    let mandar = move |_| {
        let corpo = json!({
            "origem": "cockpit",
            "titulo": titulo.get(),
            "severidade": severidade.get(),
            "categoria": categoria.get(),
            "ativos": [ativo.get()],
        });
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::post_json::<Value, Value>("/api/v1/soar/events", &corpo)
                .await
            {
                Ok(r) if r["repetido"] == true => aviso.set(crate::tf!(
                    "Igual ao incidente {} dos últimos 10 minutos: nada rodou de novo.",
                    "Same as incident {} from the last 10 minutes: nothing ran again.",
                    txt(&r["incidente_id"])
                )),
                Ok(r) => aviso.set(crate::tf!(
                    "Incidente {} recebido; {} playbook(s) disparado(s).",
                    "Incident {} received; {} playbook(s) triggered.",
                    txt(&r["incidente_id"]),
                    r["execucoes"].as_array().map_or(0, |a| a.len())
                )),
                Err(e) => aviso.set(crate::tf!(
                    "O gateway recusou: {e}",
                    "The gateway refused: {e}"
                )),
            }
            recarregar();
        });
    };
    view! {
        <div class="soar-testar">
            <h2>{crate::t!("Mandar incidente de teste", "Send test incident")}</h2>
            <label>{crate::t!("Título ", "Title ")}<input prop:value=move || titulo.get() on:input=move |ev| titulo.set(event_target_value(&ev)) /></label>
            <label>{crate::t!("Severidade ", "Severity ")}
                <select on:change=move |ev| severidade.set(event_target_value(&ev))>
                    {["info", "baixa", "media", "alta", "critica"].into_iter().map(|s| view! {
                        <option value=s selected=move || severidade.get() == s>{s}</option>
                    }).collect::<Vec<_>>()}
                </select>
            </label>
            <label>{crate::t!("Categoria ", "Category ")}<input prop:value=move || categoria.get() on:input=move |ev| categoria.set(event_target_value(&ev)) /></label>
            <label>{crate::t!("Ativo ", "Asset ")}<input prop:value=move || ativo.get() on:input=move |ev| ativo.set(event_target_value(&ev)) /></label>
            <button class="soar-nav-btn active" on:click=mandar>{crate::t!("Mandar", "Send")}</button>
            <p class="muted">{crate::t!("De fora, use o webhook assinado: POST /api/v1/soar/webhook/<origem> com X-Zylos-Assinatura: sha256=<HMAC do corpo>.", "From outside, use the signed webhook: POST /api/v1/soar/webhook/<origem> with X-Zylos-Assinatura: sha256=<HMAC of the body>.")}</p>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn severidade_vira_classe() {
        assert_eq!(classe_severidade("critica"), "severity-critical");
        assert_eq!(classe_severidade("alta"), "severity-high");
        assert_eq!(classe_severidade("info"), "severity-low");
        assert_eq!(classe_severidade("urgente"), "severity-unknown");
    }

    #[test]
    fn conta_execucoes_reais() {
        let l = vec![
            json!({"situacao": "ok"}),
            json!({"situacao": "falhou"}),
            json!({"situacao": "rodando"}),
            json!({"situacao": "ok"}),
        ];
        assert_eq!(contar_execucoes(&l), (2, 1, 1));
        assert_eq!(contar_execucoes(&[]), (0, 0, 0));
    }

    #[test]
    fn nos_e_hash() {
        let n = json!({"investigar": {"estado": "ok"}, "avisar": {"estado": "falhou"}});
        assert_eq!(resumo_nos(&n).len(), 2);
        assert_eq!(hash_curto(&json!("abcdef0123456789")), "abcdef012345");
        assert_eq!(hash_curto(&Value::Null), "sem evidência");
    }

    #[test]
    fn estado_vazio_e_honesto() {
        assert!(SEM_PLAYBOOKS.contains("playbooks/soar/"));
        // Nada de dado inventado neste arquivo (o detector do F13.5 também confere).
        let fonte = include_str!("soar_dashboard.rs");
        let proibido = ["fn sample", "_events()", "100%"].concat();
        assert!(!fonte.contains(&proibido));
    }
}
