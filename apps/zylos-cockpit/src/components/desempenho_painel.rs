//! Seção "Memória e velocidade" das Preferências (F34.13): quanto o zylos ocupa agora, a meta
//! de cada número e o botão que mede de novo, para a conta poder ser repetida.
//!
//! Mora no módulo extras (`bin/extras.rs`): o módulo principal tem limite de tamanho.

use std::time::Duration;

use leptos::prelude::*;
use serde_json::{json, Value};
use wasm_bindgen::JsCast;

use crate::gateway_http::{get_json_detalhado, post_json_detalhado, put_json_detalhado};

const PERIODO: Duration = Duration::from_secs(10);
/// Quantas letras o teste de velocidade digita.
const TECLAS: usize = 30;

/// Mediana e o valor que 95% das medidas não passam, em ms.
fn resumo(mut ms: Vec<f64>) -> Option<(f64, f64)> {
    ms.sort_by(f64::total_cmp);
    let ultimo = ms.len().checked_sub(1)?;
    let p95 = (ms.len() * 95).div_ceil(100) - 1;
    Some((ms[ms.len() / 2], ms[p95.min(ultimo)]))
}

fn mb(bytes: &Value) -> String {
    match bytes.as_f64() {
        Some(b) => format!("{:.1} MB", b / 1024.0 / 1024.0),
        None => crate::t!("não medido neste sistema", "not measured on this system").into(),
    }
}

fn agora_ms() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map_or(0.0, |p| p.now())
}

/// Volta quando o navegador for desenhar o próximo quadro.
async fn proximo_quadro() {
    let promessa = js_sys::Promise::new(&mut |pronto, _| {
        if let Some(w) = web_sys::window() {
            let _ = w.request_animation_frame(&pronto);
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promessa).await;
}

/// Digita [`TECLAS`] letras no campo de teste, como a pessoa faria, e mede de cada tecla até a
/// letra estar na tela (dois quadros: o que desenha e o que confirma).
async fn medir_teclas(campo: &web_sys::HtmlInputElement) -> Option<(f64, f64)> {
    let init = web_sys::EventInit::new();
    init.set_bubbles(true);
    let mut medidas = Vec::with_capacity(TECLAS);
    for n in 1..=TECLAS {
        let evento = web_sys::Event::new_with_event_init_dict("input", &init).ok()?;
        let inicio = agora_ms();
        campo.set_value(&"a".repeat(n));
        campo.dispatch_event(&evento).ok()?;
        proximo_quadro().await;
        proximo_quadro().await;
        medidas.push(agora_ms() - inicio);
    }
    resumo(medidas)
}

/// As três metas, como a pessoa digita.
#[derive(Clone, Default)]
struct Metas {
    ocioso_min: String,
    sessao_mb: String,
    primeira_tecla_ms: String,
}

impl Metas {
    fn de(m: &Value) -> Self {
        let n = |campo: &str, divisor: u64| (m[campo].as_u64().unwrap_or(0) / divisor).to_string();
        Metas {
            ocioso_min: n("ocioso_s", 60),
            sessao_mb: n("sessao_bytes", 1024 * 1024),
            primeira_tecla_ms: n("primeira_tecla_ms", 1),
        }
    }

    fn corpo(&self) -> Result<Value, String> {
        let n = |v: &str| {
            v.trim().parse::<u64>().map_err(|_| {
                crate::t!(
                    "Use só números inteiros nas metas.",
                    "Use whole numbers in the targets."
                )
                .to_string()
            })
        };
        Ok(json!({
            "ocioso_min": n(&self.ocioso_min)?,
            "sessao_mb": n(&self.sessao_mb)?,
            "primeira_tecla_ms": n(&self.primeira_tecla_ms)?,
        }))
    }
}

#[derive(Clone, Copy)]
struct Tela {
    dados: RwSignal<Option<Value>>,
    erro: RwSignal<Option<String>>,
    aviso: RwSignal<Option<String>>,
    metas: RwSignal<Metas>,
}

impl Tela {
    async fn carregar(self) {
        match get_json_detalhado::<Value>("/api/v1/desempenho").await {
            Ok(v) => {
                // As metas só entram na abertura: a pessoa pode estar digitando.
                if self.dados.with_untracked(Option::is_none) {
                    self.metas.set(Metas::de(&v["metas"]));
                }
                self.dados.set(Some(v));
            }
            Err(e) => self.erro.set(Some(e)),
        }
    }

    /// Mostra o que deu e atualiza os números.
    async fn depois(self, r: Result<String, String>) {
        self.aviso.set(r.as_ref().ok().cloned());
        self.erro.set(r.err());
        self.carregar().await;
    }

    fn liberar(self) {
        leptos::task::spawn_local(async move {
            let r = post_json_detalhado::<_, Value>("/api/v1/desempenho/varrer", &json!({})).await;
            let r = r.map(|v| {
                let n = v["hibernadas"].as_array().map_or(0, Vec::len);
                crate::tf!("Páginas paradas fechadas: {}.", "Idle pages closed: {}.", n)
            });
            self.depois(r).await;
        });
    }

    fn salvar(self) {
        let corpo = match self.metas.get_untracked().corpo() {
            Ok(c) => c,
            Err(e) => return self.erro.set(Some(e)),
        };
        leptos::task::spawn_local(async move {
            let r = put_json_detalhado::<_, Value>("/api/v1/desempenho/metas", &corpo).await;
            let r = r.map(|_| crate::t!("Metas salvas.", "Targets saved.").to_string());
            self.depois(r).await;
        });
    }
}

#[component]
pub fn ConfigDesempenho() -> impl IntoView {
    let tela = Tela {
        dados: RwSignal::new(None),
        erro: RwSignal::new(None),
        aviso: RwSignal::new(None),
        metas: RwSignal::new(Metas::default()),
    };
    leptos::task::spawn_local(tela.carregar());
    super::vivo::repetir(PERIODO, move || tela.carregar());
    let pode_mudar = Memo::new(move |_| {
        tela.dados
            .with(|d| d.as_ref().is_some_and(|d| d["pode_mudar"] == true))
    });

    view! {
        <div data-teste="config-desempenho" style="display:flex;flex-direction:column;gap:10px">
            {move || tela.erro.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}
            {move || tela.aviso.get().map(|a| view! { <p class="success-banner" role="status">{a}</p> })}
            {move || tela.dados.get().map(|d| memoria(&d))}
            <button class="btn btn-sm" style="align-self:flex-start" data-teste="desempenho-liberar"
                on:click=move |_| tela.liberar()>
                {crate::t!("Fechar agora as páginas paradas", "Close idle pages now")}
            </button>
            <TesteDeTecla tela />
            {move || pode_mudar.get().then(|| formulario(tela))}
        </div>
    }
}

fn memoria(d: &Value) -> impl IntoView {
    let abertas = d["sessoes"]
        .as_u64()
        .unwrap_or(0)
        .saturating_sub(d["hibernadas"].as_u64().unwrap_or(0));
    let linhas = [
        (
            crate::t!("Memória do zylos agora", "zylos memory now"),
            mb(&d["rss"]),
        ),
        (
            crate::t!(
                "Páginas abertas no navegador dos bots",
                "Pages open in the bots' browser"
            ),
            abertas.to_string(),
        ),
        (
            crate::t!("Estimativa por página aberta", "Estimate per open page"),
            mb(&d["bytes_por_sessao"]),
        ),
        (
            crate::t!("Meta por página", "Target per page"),
            mb(&d["metas"]["sessao_bytes"]),
        ),
    ];
    view! {
        <dl data-teste="desempenho-memoria" style="display:grid;grid-template-columns:auto 1fr;gap:4px 16px;margin:0">
            {linhas.into_iter().map(|(nome, valor)| view! {
                <dt>{nome}</dt><dd style="margin:0">{valor}</dd>
            }).collect_view()}
        </dl>
        {veredito(d["dentro_da_meta"] == true)}
    }
}

fn veredito(dentro: bool) -> impl IntoView {
    if dentro {
        view! { <span class="badge ok" style="align-self:flex-start;margin:0">{crate::t!("Dentro da meta", "Within the target")}</span> }
            .into_any()
    } else {
        view! { <span class="badge warn" style="align-self:flex-start;margin:0">{crate::t!("Fora da meta", "Outside the target")}</span> }
            .into_any()
    }
}

#[component]
fn TesteDeTecla(tela: Tela) -> impl IntoView {
    let campo = NodeRef::<leptos::html::Input>::new();
    let escrito = RwSignal::new(String::new());
    let medindo = RwSignal::new(false);
    let resultado = RwSignal::new(None::<(f64, f64)>);
    let medir = move |_| {
        let Some(el) = campo.get_untracked() else {
            return;
        };
        medindo.set(true);
        leptos::task::spawn_local(async move {
            resultado.set(medir_teclas(el.unchecked_ref()).await);
            escrito.set(String::new());
            medindo.set(false);
        });
    };
    let meta = move || {
        tela.dados.with(|d| {
            d.as_ref()
                .and_then(|d| d["metas"]["primeira_tecla_ms"].as_f64())
                .unwrap_or(100.0)
        })
    };
    view! {
        <div style="display:flex;flex-direction:column;gap:6px">
            <strong>{crate::t!("Velocidade ao digitar", "Typing speed")}</strong>
            <span>{crate::tf!(
                "O teste digita {} letras aqui e mede quanto cada uma leva para aparecer.",
                "The test types {} letters here and measures how long each takes to show up.",
                TECLAS
            )}</span>
            <div style="display:flex;gap:8px;align-items:center">
                <input node_ref=campo readonly tabindex="-1"
                    aria-label=crate::t!("Campo do teste", "Test field")
                    prop:value=move || escrito.get()
                    on:input=move |ev| escrito.set(event_target_value(&ev)) />
                <button class="btn btn-sm" data-teste="desempenho-medir" disabled=move || medindo.get() on:click=medir>
                    {move || if medindo.get() { crate::t!("Medindo…", "Measuring…") } else { crate::t!("Medir", "Measure") }}
                </button>
            </div>
            {move || resultado.get().map(|(mediana, p95)| view! {
                <span role="status" data-teste="desempenho-tecla">{crate::tf!(
                    "Normal: {:.0} ms. Nas mais lentas: {:.0} ms. Meta: {:.0} ms.",
                    "Typical: {:.0} ms. Slowest ones: {:.0} ms. Target: {:.0} ms.",
                    mediana, p95, meta()
                )}</span>
                {veredito(p95 <= meta())}
            })}
        </div>
    }
}

fn formulario(tela: Tela) -> impl IntoView {
    let campo = move |rotulo: &'static str,
                      teste: &'static str,
                      qual: fn(&mut Metas) -> &mut String| {
        view! {
            <label style="display:flex;flex-direction:column;align-items:stretch;gap:2px;max-width:520px">
                {rotulo}
                <input type="number" min="1" data-teste=teste
                    prop:value=move || qual(&mut tela.metas.get()).clone()
                    on:input=move |ev| tela.metas.update(|m| *qual(m) = event_target_value(&ev)) />
            </label>
        }
    };
    view! {
        <form style="display:flex;flex-direction:column;gap:8px" on:submit=move |ev| {
            ev.prevent_default();
            tela.salvar();
        }>
            <strong>{crate::t!("Metas", "Targets")}</strong>
            {campo(
                crate::t!("Fechar a página parada depois de quantos minutos", "Close an idle page after how many minutes"),
                "meta-ocioso", |m| &mut m.ocioso_min,
            )}
            {campo(
                crate::t!("Memória por página aberta (MB)", "Memory per open page (MB)"),
                "meta-memoria", |m| &mut m.sessao_mb,
            )}
            {campo(
                crate::t!("Tempo até a letra aparecer (milissegundos)", "Time until the letter shows up (milliseconds)"),
                "meta-tecla", |m| &mut m.primeira_tecla_ms,
            )}
            <button class="btn btn-sm btn-primary" type="submit" style="align-self:flex-start" data-teste="desempenho-salvar">
                {crate::t!("Salvar metas", "Save targets")}
            </button>
        </form>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resumo_separa_o_normal_do_lento() {
        assert_eq!(resumo(vec![]), None);
        assert_eq!(resumo(vec![7.0]), Some((7.0, 7.0)));
        let ms: Vec<f64> = (1..=30).rev().map(f64::from).collect();
        assert_eq!(resumo(ms), Some((16.0, 29.0)));
    }

    #[test]
    fn metas_vao_e_voltam_nas_unidades_da_tela() {
        let m = Metas::de(
            &json!({"ocioso_s": 1800, "sessao_bytes": 15 * 1024 * 1024, "primeira_tecla_ms": 100}),
        );
        assert_eq!(
            m.corpo().unwrap(),
            json!({"ocioso_min": 30, "sessao_mb": 15, "primeira_tecla_ms": 100})
        );
        assert!(Metas::default().corpo().is_err());
    }

    #[test]
    fn memoria_sem_medida_nao_vira_zero() {
        assert_eq!(mb(&json!(15 * 1024 * 1024)), "15.0 MB");
        assert_eq!(mb(&Value::Null), "não medido neste sistema");
    }
}
