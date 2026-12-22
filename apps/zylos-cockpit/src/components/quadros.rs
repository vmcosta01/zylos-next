//! Visor quadro a quadro de uma execução (F25.1m), estilo rerun.
//!
//! Lê `GET /api/v1/execucoes/:id/quadros`: as capturas que as ferramentas devolveram (tela do
//! navegador, do computador, do celular) e as métricas de cada passo. Mostra um quadro por vez
//! (botões, barra deslizante e as setas do teclado), e embaixo a linha do tempo com os passos
//! no mesmo eixo: a altura da barra é o total de tokens do passo e a linha vertical marca o
//! instante do quadro. Clicar num passo pula para o quadro mais perto dele.
//!
//! [`ler`], [`quadro_no_tempo`], [`barras`] e [`tempo`] são puras e testadas fora do navegador.

use std::collections::HashMap;

use leptos::prelude::*;
use serde_json::Value;

/// Uma captura.
#[derive(Debug, Clone, PartialEq)]
pub struct Quadro {
    pub passo: u32,
    pub ferramenta: String,
    pub t_ms: i64,
    pub arquivo: String,
    pub erro: bool,
}

/// Um passo, para a linha do tempo.
#[derive(Debug, Clone, PartialEq)]
pub struct Metrica {
    pub passo: u32,
    pub tipo: String,
    pub rotulo: String,
    pub t_ms: i64,
    pub duracao_ms: i64,
    pub tokens: u64,
}

/// A resposta da API em quadros, métricas e duração total.
pub fn ler(v: &Value) -> (Vec<Quadro>, Vec<Metrica>, i64) {
    let u = |x: &Value| x.as_u64().unwrap_or(0);
    let quadros = v["quadros"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|q| {
            Some(Quadro {
                passo: q["passo"].as_u64()? as u32,
                ferramenta: q["ferramenta"].as_str().unwrap_or_default().to_string(),
                t_ms: q["t_ms"].as_i64().unwrap_or(0),
                arquivo: q["arquivo"].as_str()?.to_string(),
                erro: q["erro"].as_bool().unwrap_or(false),
            })
        })
        .collect();
    let metricas = v["metricas"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| {
            let tipo = m["tipo"].as_str().unwrap_or_default().to_string();
            Some(Metrica {
                passo: m["passo"].as_u64()? as u32,
                rotulo: m["ferramenta"]
                    .as_str()
                    .map(str::to_string)
                    .unwrap_or_else(|| tipo.clone()),
                tipo,
                t_ms: m["t_ms"].as_i64().unwrap_or(0),
                duracao_ms: m["duracao_ms"].as_i64().unwrap_or(0),
                tokens: u(&m["tokens_entrada"]) + u(&m["tokens_saida"]),
            })
        })
        .collect::<Vec<_>>();
    let total = v["duracao_ms"].as_i64().unwrap_or_else(|| {
        metricas
            .iter()
            .map(|m: &Metrica| m.t_ms + m.duracao_ms)
            .max()
            .unwrap_or(0)
    });
    (quadros, metricas, total)
}

/// O quadro a mostrar num instante: o último que já existia; antes do primeiro, o primeiro.
pub fn quadro_no_tempo(quadros: &[Quadro], t_ms: i64) -> usize {
    quadros.iter().rposition(|q| q.t_ms <= t_ms).unwrap_or(0)
}

/// Barras da linha do tempo em porcentagem: (esquerda, largura, altura). A altura é o total
/// de tokens do passo relativo ao maior; passos sem tokens ficam com uma faixa baixa.
pub fn barras(metricas: &[Metrica], total_ms: i64) -> Vec<(f64, f64, f64)> {
    let total = total_ms.max(1) as f64;
    let maior = metricas.iter().map(|m| m.tokens).max().unwrap_or(0).max(1) as f64;
    metricas
        .iter()
        .map(|m| {
            let esq = (m.t_ms as f64 / total * 100.0).clamp(0.0, 100.0);
            let larg = (m.duracao_ms as f64 / total * 100.0).clamp(0.4, 100.0 - esq);
            let alt = if m.tokens == 0 {
                12.0
            } else {
                (m.tokens as f64 / maior * 100.0).max(12.0)
            };
            (esq, larg.max(0.0), alt)
        })
        .collect()
}

/// `+1,5 s` ou `+1 min 05 s`.
pub fn tempo(ms: i64) -> String {
    let ms = ms.max(0);
    if ms < 60_000 {
        format!("+{},{} s", ms / 1000, (ms % 1000) / 100)
    } else {
        format!("+{} min {:02} s", ms / 60_000, (ms % 60_000) / 1000)
    }
}

fn enc(s: &str) -> String {
    crate::auth::url_encode(s)
}

/// Baixa a imagem com o token e devolve um `blob:` para o `<img>`.
async fn url_da_imagem(caminho: String) -> Result<String, String> {
    let url = crate::gateway_http::api_url(&caminho)?;
    let resp = crate::auth::authed(gloo_net::http::Request::get(&url))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("HTTP {}", resp.status()));
    }
    let bytes = resp.binary().await.map_err(|e| e.to_string())?;
    let array = js_sys::Uint8Array::from(bytes.as_slice());
    let opcoes = web_sys::BlobPropertyBag::new();
    opcoes.set_type(
        resp.headers()
            .get("content-type")
            .as_deref()
            .unwrap_or("image/png"),
    );
    let blob =
        web_sys::Blob::new_with_u8_array_sequence_and_options(&js_sys::Array::of1(&array), &opcoes)
            .map_err(|_| "blob".to_string())?;
    web_sys::Url::create_object_url_with_blob(&blob).map_err(|_| "url".to_string())
}

/// O visor. Sem capturas na execução, não mostra nada.
#[component]
pub fn Quadros(execucao_id: String) -> impl IntoView {
    let dados = RwSignal::new(None::<(Vec<Quadro>, Vec<Metrica>, i64)>);
    let atual = RwSignal::new(0usize);
    let imagens = RwSignal::new(HashMap::<usize, Result<String, String>>::new());
    let id = execucao_id.clone();
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(v) = crate::gateway_http::get_json::<Value>(&format!(
            "/api/v1/execucoes/{}/quadros",
            enc(&id)
        ))
        .await
        {
            dados.set(Some(ler(&v)));
        }
    });
    // Busca o quadro atual e o próximo (para o "Próximo" ser instantâneo).
    let id2 = execucao_id.clone();
    Effect::new(move |_| {
        let i = atual.get();
        let Some((qs, _, _)) = dados.get() else {
            return;
        };
        for k in [i, i + 1] {
            let Some(q) = qs.get(k) else { continue };
            if imagens.with_untracked(|m| m.contains_key(&k)) {
                continue;
            }
            imagens.update(|m| {
                m.insert(k, Err(String::new()));
            });
            let caminho = format!(
                "/api/v1/execucoes/{}/quadros/{}",
                enc(&id2),
                enc(&q.arquivo)
            );
            wasm_bindgen_futures::spawn_local(async move {
                let r = url_da_imagem(caminho).await;
                imagens.update(|m| {
                    m.insert(k, r);
                });
            });
        }
    });
    let total = move || dados.with(|d| d.as_ref().map(|d| d.0.len()).unwrap_or(0));
    let ir = move |i: usize| {
        let n = total();
        if n > 0 {
            atual.set(i.min(n - 1));
        }
    };
    view! {
        {move || {
            let Some((qs, ms, dur)) = dados.get() else { return ().into_any() };
            if qs.is_empty() {
                return ().into_any();
            }
            let n = qs.len();
            let pos = barras(&ms, dur);
            let qs2 = qs.clone();
            let qs3 = qs.clone();
            view! {
                <section class="quadros" aria-label={crate::t!("Capturas da execução", "Run captures")}
                    tabindex="0"
                    on:keydown=move |ev| {
                        let i = atual.get_untracked();
                        match ev.key().as_str() {
                            "ArrowRight" | "ArrowDown" => { ev.prevent_default(); ir(i + 1) }
                            "ArrowLeft" | "ArrowUp" => { ev.prevent_default(); ir(i.saturating_sub(1)) }
                            "Home" => { ev.prevent_default(); ir(0) }
                            "End" => { ev.prevent_default(); ir(usize::MAX) }
                            _ => {}
                        }
                    }>
                    <h4>{crate::tf!("Capturas ({})", "Captures ({})", n)}</h4>
                    <div class="quadros-controles">
                        <button class="btn btn-sm" on:click=move |_| ir(0)
                            disabled=move || atual.get() == 0
                            title={crate::t!("Primeiro quadro", "First frame")}>"⏮"</button>
                        <button class="btn btn-sm" on:click=move |_| ir(atual.get_untracked().saturating_sub(1))
                            disabled=move || atual.get() == 0>{crate::t!("◀ Anterior", "◀ Previous")}</button>
                        <input type="range" class="quadros-barra" min="0" max={(n - 1).to_string()}
                            aria-label={crate::t!("Quadro", "Frame")}
                            prop:value=move || atual.get().to_string()
                            on:input=move |ev| ir(event_target_value(&ev).parse().unwrap_or(0)) />
                        <button class="btn btn-sm" on:click=move |_| ir(atual.get_untracked() + 1)
                            disabled=move || atual.get() + 1 >= n>{crate::t!("Próximo ▶", "Next ▶")}</button>
                        <button class="btn btn-sm" on:click=move |_| ir(usize::MAX)
                            disabled=move || atual.get() + 1 >= n
                            title={crate::t!("Último quadro", "Last frame")}>"⏭"</button>
                    </div>
                    {move || {
                        let i = atual.get();
                        qs2.get(i).cloned().map(|q| view! {
                            <p class="muted quadros-legenda" aria-live="polite">
                                {crate::tf!("Quadro {} de {} · passo {} · {} · {}", "Frame {} of {} · step {} · {} · {}",
                                    i + 1, n, q.passo, q.ferramenta, tempo(q.t_ms))}
                                {q.erro.then(|| view! { <span class="badge erro">{crate::t!("erro", "error")}</span> })}
                            </p>
                        })
                    }}
                    <div class="quadros-imagem">
                        {move || {
                            let i = atual.get();
                            match imagens.with(|m| m.get(&i).cloned()) {
                                Some(Ok(u)) => view! { <img src=u alt={crate::tf!("Quadro {}", "Frame {}", i + 1)} /> }.into_any(),
                                Some(Err(e)) if !e.is_empty() => view! { <p class="erro" role="alert">{e}</p> }.into_any(),
                                _ => view! { <p class="muted" aria-busy="true">{crate::t!("Carregando o quadro...", "Loading the frame...")}</p> }.into_any(),
                            }
                        }}
                    </div>
                    <div class="quadros-tempo" role="list" aria-label={crate::t!("Passos no tempo", "Steps over time")}>
                        {ms.into_iter().zip(pos).map(|(m, (esq, larg, alt))| {
                            let alvo = quadro_no_tempo(&qs3, m.t_ms + m.duracao_ms);
                            let titulo = format!("{} {} · {} · {} tokens", crate::t!("passo", "step"), m.passo, m.rotulo, m.tokens);
                            view! {
                                <button role="listitem" class=format!("quadros-passo quadros-{}", m.tipo)
                                    style=format!("left: {esq:.2}%; width: {larg:.2}%; height: {alt:.0}%")
                                    title=titulo.clone() aria-label=titulo
                                    on:click=move |_| ir(alvo)></button>
                            }
                        }).collect_view()}
                        {
                            let qs4 = qs.clone();
                            move || {
                                let t = qs4.get(atual.get()).map(|q| q.t_ms).unwrap_or(0);
                                let x = (t as f64 / dur.max(1) as f64 * 100.0).clamp(0.0, 100.0);
                                view! { <span class="quadros-cursor" style=format!("left: {x:.2}%") aria-hidden="true"></span> }
                            }
                        }
                    </div>
                    <p class="muted quadros-dica">{crate::t!("Setas do teclado: quadro anterior e próximo. A altura de cada passo é o total de tokens.", "Arrow keys: previous and next frame. Each step's height is its total tokens.")}</p>
                </section>
            }.into_any()
        }}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn exemplo() -> Value {
        let mut quadros = Vec::new();
        let mut metricas = Vec::new();
        for k in 0..20u32 {
            metricas.push(json!({"passo": 2 * k + 1, "tipo": "pensamento", "t_ms": k * 1000, "duracao_ms": 400, "tokens_entrada": 100 + k * 10, "tokens_saida": 20}));
            metricas.push(json!({"passo": 2 * k + 2, "tipo": "ferramenta", "ferramenta": "navegador.captura", "t_ms": k * 1000 + 400, "duracao_ms": 600}));
            quadros.push(json!({"indice": k, "passo": 2 * k + 2, "ferramenta": "navegador.captura", "t_ms": k * 1000 + 1000, "arquivo": format!("{:05}-1.png", 2 * k + 2)}));
        }
        json!({"duracao_ms": 20_000, "quadros": quadros, "metricas": metricas})
    }

    #[test]
    fn le_os_20_quadros_e_as_metricas() {
        let (q, m, d) = ler(&exemplo());
        assert_eq!((q.len(), m.len(), d), (20, 40, 20_000));
        assert_eq!(q[0].arquivo, "00002-1.png");
        assert_eq!(m[0].tokens, 120);
        assert_eq!(m[1].rotulo, "navegador.captura");
        assert_eq!(m[0].rotulo, "pensamento");
        assert_eq!(ler(&json!({})).0.len(), 0);
    }

    #[test]
    fn quadro_do_instante_e_navegacao() {
        let (q, m, _) = ler(&exemplo());
        assert_eq!(quadro_no_tempo(&q, 0), 0, "antes do primeiro: o primeiro");
        assert_eq!(quadro_no_tempo(&q, 1000), 0);
        assert_eq!(quadro_no_tempo(&q, 1999), 0);
        assert_eq!(quadro_no_tempo(&q, 2000), 1);
        assert_eq!(quadro_no_tempo(&q, 99_000), 19);
        // Clicar no fim de cada passo de ferramenta leva ao quadro dele.
        for (k, x) in m.iter().filter(|x| x.tipo == "ferramenta").enumerate() {
            assert_eq!(quadro_no_tempo(&q, x.t_ms + x.duracao_ms), k);
        }
    }

    #[test]
    fn barras_cabem_e_altura_segue_tokens() {
        let (_, m, d) = ler(&exemplo());
        let b = barras(&m, d);
        assert_eq!(b.len(), 40);
        for (esq, larg, alt) in &b {
            assert!(esq + larg <= 100.0 + 1e-9 && *larg >= 0.0);
            assert!((12.0..=100.0).contains(alt));
        }
        assert_eq!(b[38].2, 100.0, "o maior pensamento ocupa a altura toda");
        assert_eq!(b[1].2, 12.0, "ferramenta sem tokens fica baixa");
        assert!((b[2].0 - 5.0).abs() < 1e-9);
        assert!(barras(&[], 0).is_empty());
    }

    #[test]
    fn tempos_legiveis() {
        assert_eq!(tempo(1500), "+1,5 s");
        assert_eq!(tempo(65_000), "+1 min 05 s");
        assert_eq!(tempo(-5), "+0,0 s");
    }
}
