//! Processos em segundo plano no chat (F37.14): o que os bots deixaram rodando (testes longos),
//! com a última linha e um botão para parar. Sem processos, não mostra nada.

use leptos::prelude::*;
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Fim {
    #[serde(default)]
    pub codigo: Option<i32>,
    pub como: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Processo {
    pub id: String,
    pub execucao: String,
    pub comando: String,
    pub rodando: bool,
    #[serde(default)]
    pub linhas: u64,
    #[serde(default)]
    pub fim: Option<Fim>,
    #[serde(default)]
    pub ultimas: Vec<String>,
}

/// Estado em uma frase.
pub fn rotulo(p: &Processo) -> String {
    match &p.fim {
        None => crate::t!("rodando", "running").to_string(),
        Some(f) => match f.como.as_str() {
            "terminou" if f.codigo == Some(0) => crate::t!("terminou bem", "finished ok").into(),
            "terminou" => crate::tf!(
                "terminou com código {}",
                "exited with code {}",
                f.codigo.map_or("?".to_string(), |c| c.to_string())
            ),
            "tempo" => crate::t!("parado no tempo-limite", "stopped at time limit").into(),
            "parado" => crate::t!("parado", "stopped").into(),
            _ => crate::t!("erro", "error").into(),
        },
    }
}

async fn carregar() -> Option<Vec<Processo>> {
    let url = crate::gateway_http::api_url("/api/v1/fundo").ok()?;
    let resp = crate::auth::authed(gloo_net::http::Request::get(&url))
        .send()
        .await
        .ok()?;
    if !resp.ok() {
        return None;
    }
    let v: serde_json::Value = resp.json().await.ok()?;
    serde_json::from_value(v["processos"].clone()).ok()
}

async fn parar(execucao: &str, id: &str) {
    let Ok(url) = crate::gateway_http::api_url(&format!(
        "/api/v1/fundo/{}/{}/parar",
        crate::auth::url_encode(execucao),
        crate::auth::url_encode(id)
    )) else {
        return;
    };
    if let Ok(req) = crate::auth::authed(gloo_net::http::Request::post(&url))
        .header("Content-Type", "application/json")
        .body("{}")
    {
        let _ = req.send().await;
    }
}

/// Cartões dos processos em segundo plano. Atualiza a cada 3 s; os que terminaram somem
/// quando o gateway deixa de listá-los.
#[component]
pub fn ProcessosFundo() -> impl IntoView {
    let processos = RwSignal::new(Vec::<Processo>::new());
    let recarregar = move || {
        spawn_local(async move {
            if let Some(v) = carregar().await {
                // Só os que rodam e os que acabaram há pouco (os 3 mais novos).
                let mut rodando: Vec<Processo> = v.iter().filter(|p| p.rodando).cloned().collect();
                let feitos: Vec<Processo> =
                    v.into_iter().filter(|p| !p.rodando).rev().take(3).collect();
                rodando.extend(feitos);
                processos.set(rodando);
            }
        });
    };
    recarregar();
    super::vivo::repetir(std::time::Duration::from_secs(3), move || async move {
        recarregar()
    });

    view! {
        <div class="chat-processos-fundo" aria-live="polite">
            <For
                each=move || processos.get()
                key=|p| format!("{}/{}/{}", p.execucao, p.id, p.rodando)
                children=move |p| {
                    let ex = p.execucao.clone();
                    let id = p.id.clone();
                    let ultima = p.ultimas.last().cloned().unwrap_or_default();
                    let estado = rotulo(&p);
                    view! {
                        <section class="computer-mini" aria-label=crate::tf!("Processo {}", "Process {}", p.id)>
                            <header class="computer-mini-head">
                                <i class=if p.rodando { "ph ph-arrows-clockwise" } else { "ph ph-file-text" } aria-hidden="true"></i>
                                <strong>{format!("{} · {}", p.id, p.comando)}</strong>
                                <span class="computer-mini-state">{format!("{estado} · {} linhas", p.linhas)}</span>
                                {p.rodando.then(|| view! {
                                    <button class="cta-secondary" on:click=move |_| {
                                        let (ex, id) = (ex.clone(), id.clone());
                                        spawn_local(async move {
                                            parar(&ex, &id).await;
                                            recarregar();
                                        });
                                    }>
                                        <i class="ph ph-square" aria-hidden="true"></i>
                                        {crate::t!("Parar", "Stop")}
                                    </button>
                                })}
                            </header>
                            {(!ultima.is_empty()).then(|| view! {
                                <pre class="processo-ultima">{ultima}</pre>
                            })}
                        </section>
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
    fn rotulos() {
        let mut p = Processo {
            id: "p1".into(),
            execucao: "e".into(),
            comando: "cargo test".into(),
            rodando: true,
            linhas: 3,
            fim: None,
            ultimas: vec![],
        };
        assert_eq!(rotulo(&p), "rodando");
        p.fim = Some(Fim {
            codigo: Some(1),
            como: "terminou".into(),
        });
        assert_eq!(rotulo(&p), "terminou com código 1");
        p.fim = Some(Fim {
            codigo: None,
            como: "tempo".into(),
        });
        assert_eq!(rotulo(&p), "parado no tempo-limite");
    }
}
