//! Analytics Panel — dashboard de analytics do Zylos (Fase 11.10, T11.10.2–T11.10.7).
//!
//! Consome `/api/v1/analytics/*` do gateway (crate `zylos-analytics`):
//! - **Filtros** (T11.10.3): período (24h/7d/30d/90d), granularidade
//!   (hora/dia/semana/mês), agente, skill e status (sucesso/falha).
//! - **Gráficos** (T11.10.2): linha (volume e taxa de sucesso), barras
//!   (sucesso por skill), heatmap (dia × hora), pizza (volume por agente) e
//!   tabela (detalhe por skill). Todos SVG puro — ver `super::analytics_charts`.
//! - **Export** (T11.10.4): CSV dos dados visíveis e PDF dos relatórios preset.
//! - **Auto-melhoria** (T11.10.5): recomendações do feedback loop.
//! - **Relatórios preset** (T11.10.7): links JSON/CSV/PDF.
//!
//! Estados: Loading / Empty / Success / Error (padrão dos painéis do cockpit).
//!
//! ## Related Documents
//! - Implementation Plan: [IMPLEMENTATION_PLAN_FASE11_MEGA.md](../../../../docs/IMPLEMENTATION_PLAN_FASE11_MEGA.md) §11.10
//! - API: `apps/zylos-gateway/src/analytics_api.rs`

use super::analytics_charts::{BarChart, DataTable, HeatCell, Heatmap, LineChart, PieChart};
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;

/// URL absoluta de `path` (começa com `/analytics/...`) sob `/api/v1` do gateway.
fn api(path: &str) -> Result<String, String> {
    crate::gateway_http::api_url(&format!("/api/v1{path}"))
}

/// Bucket temporal / estatística agregada (espelha `zylos_analytics::Bucket`).
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
pub struct Stats {
    /// Início do bucket (epoch s).
    #[serde(default)]
    pub start: i64,
    /// Execuções.
    pub count: u64,
    /// Sucessos.
    #[serde(default)]
    pub success: u64,
    /// Taxa de sucesso 0..1.
    pub success_rate: f64,
    /// Latência média.
    pub avg_latency_ms: f64,
    /// Latência máxima.
    #[serde(default)]
    pub max_latency_ms: u64,
    /// Custo.
    #[serde(default)]
    pub cost_usd: f64,
}

/// Agregado por chave.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Group {
    /// Agente ou skill.
    pub key: String,
    /// Estatísticas.
    pub stats: Stats,
}

/// Recomendação do feedback loop.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Recommendation {
    /// Skill.
    pub skill: String,
    /// Tipo (`evolve_skill`, ...).
    pub kind: String,
    /// Severidade.
    pub severity: String,
    /// Taxa de sucesso na janela.
    pub success_rate: f64,
    /// Amostras.
    pub samples: u64,
    /// Motivo.
    pub rationale: String,
    /// Ação sugerida.
    pub suggested_action: String,
}

#[derive(Deserialize)]
struct SummaryResp {
    summary: Stats,
}
#[derive(Deserialize)]
struct SeriesData {
    series: Vec<Stats>,
}
#[derive(Deserialize)]
struct SeriesResp {
    data: SeriesData,
}
#[derive(Deserialize)]
struct BreakdownResp {
    groups: Vec<Group>,
}
#[derive(Deserialize)]
struct HeatResp {
    cells: Vec<HeatCell>,
}
#[derive(Deserialize)]
struct DimsResp {
    agents: Vec<String>,
    skills: Vec<String>,
}
#[derive(Deserialize)]
struct RecsResp {
    recommendations: Vec<Recommendation>,
}
#[derive(Deserialize, Clone)]
struct PresetInfo {
    id: String,
    title: String,
}
#[derive(Deserialize)]
struct PresetsResp {
    reports: Vec<PresetInfo>,
}

/// Dados de um carregamento completo do dashboard.
#[derive(Debug, Clone, PartialEq, Default)]
struct DashData {
    summary: Stats,
    series: Vec<Stats>,
    by_skill: Vec<Group>,
    by_agent: Vec<Group>,
    heat: Vec<HeatCell>,
}

#[derive(Debug, Clone, PartialEq)]
enum LoadState {
    Loading,
    Empty,
    Success(Box<DashData>),
    Error(String),
}

/// Estado dos filtros (T11.10.3).
#[derive(Debug, Clone, PartialEq)]
pub struct FilterState {
    /// Período em dias.
    pub days: i64,
    /// `hourly|daily|weekly|monthly`.
    pub granularity: String,
    /// Agente ("" = todos).
    pub agent: String,
    /// Skill ("" = todas).
    pub skill: String,
    /// "" | "true" | "false".
    pub success: String,
}

impl Default for FilterState {
    fn default() -> Self {
        Self {
            days: 7,
            granularity: "daily".into(),
            agent: String::new(),
            skill: String::new(),
            success: String::new(),
        }
    }
}

fn enc(s: &str) -> String {
    js_sys::encode_uri_component(s)
        .as_string()
        .unwrap_or_default()
}

impl FilterState {
    /// Query string do filtro (sem `?`), relativa a `now` (epoch s).
    pub fn query(&self, now: i64) -> String {
        let mut q = vec![format!("since={}", now - self.days * 86_400)];
        if !self.agent.is_empty() {
            q.push(format!("agents={}", enc(&self.agent)));
        }
        if !self.skill.is_empty() {
            q.push(format!("skills={}", enc(&self.skill)));
        }
        if !self.success.is_empty() {
            q.push(format!("success={}", self.success));
        }
        q.join("&")
    }
}

fn now_secs() -> i64 {
    (js_sys::Date::now() / 1000.0) as i64
}

async fn get_json<T: for<'de> Deserialize<'de>>(path: &str) -> Result<T, String> {
    let resp = crate::auth::authed(gloo_net::http::Request::get(&api(path)?))
        .send()
        .await
        .map_err(|e| format!("{e:?}"))?;
    if !resp.ok() {
        return Err(format!("HTTP {} em {path}", resp.status()));
    }
    resp.json::<T>().await.map_err(|e| format!("{e:?}"))
}

async fn load_dashboard(f: FilterState) -> Result<DashData, String> {
    let q = f.query(now_secs());
    let summary: SummaryResp = get_json(&format!("/analytics/summary?{q}")).await?;
    let series: SeriesResp = get_json(&format!(
        "/analytics/timeseries?{q}&granularity={}",
        f.granularity
    ))
    .await?;
    let by_skill: BreakdownResp = get_json(&format!("/analytics/breakdown?{q}&by=skill")).await?;
    let by_agent: BreakdownResp = get_json(&format!("/analytics/breakdown?{q}&by=agent")).await?;
    let heat: HeatResp = get_json(&format!("/analytics/heatmap?{q}")).await?;
    Ok(DashData {
        summary: summary.summary,
        series: series.data.series,
        by_skill: by_skill.groups,
        by_agent: by_agent.groups,
        heat: heat.cells,
    })
}

/// Rótulo do eixo X conforme granularidade (UTC).
fn bucket_label(ts: i64, granularity: &str) -> String {
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ts as f64 * 1000.0));
    let (mo, day, h) = (d.get_utc_month() + 1, d.get_utc_date(), d.get_utc_hours());
    match granularity {
        "hourly" => format!("{day:02}/{mo:02} {h:02}h"),
        "monthly" => format!("{mo:02}/{}", d.get_utc_full_year()),
        _ => format!("{day:02}/{mo:02}"),
    }
}

fn pct(r: f64) -> String {
    format!("{:.1}%", r * 100.0)
}

/// Painel principal do Analytics Dashboard.
#[component]
pub fn AnalyticsPanel() -> impl IntoView {
    let (filters, set_filters) = signal(FilterState::default());
    let (state, set_state) = signal(LoadState::Loading);
    let (agents, set_agents) = signal(Vec::<String>::new());
    let (skills, set_skills) = signal(Vec::<String>::new());
    let (recs, set_recs) = signal(Vec::<Recommendation>::new());
    let (presets, set_presets) = signal(Vec::<PresetInfo>::new());

    // dimensões, recomendações e presets: uma vez
    spawn_local(async move {
        if let Ok(d) = get_json::<DimsResp>("/analytics/dimensions").await {
            set_agents.set(d.agents);
            set_skills.set(d.skills);
        }
        if let Ok(r) = get_json::<RecsResp>("/analytics/recommendations").await {
            set_recs.set(r.recommendations);
        }
        if let Ok(p) = get_json::<PresetsResp>("/analytics/reports").await {
            set_presets.set(p.reports);
        }
    });

    // recarrega a cada mudança de filtro
    Effect::new(move |_| {
        let f = filters.get();
        set_state.set(LoadState::Loading);
        spawn_local(async move {
            let next = match load_dashboard(f).await {
                Ok(d) if d.summary.count == 0 => LoadState::Empty,
                Ok(d) => LoadState::Success(Box::new(d)),
                Err(e) => LoadState::Error(e),
            };
            set_state.set(next);
        });
    });

    let csv_href = move |kind: &str| {
        let f = filters.get();
        format!(
            "{}/analytics/export?kind={kind}&format=csv&granularity={}&{}",
            api("").unwrap_or_default(),
            f.granularity,
            f.query(now_secs())
        )
    };

    // O CSV vem pelo fetch com token: um link comum não leva o `Authorization` e o gateway
    // do desktop (token do processo) ou com login recusaria.
    let erro_csv = RwSignal::new(None::<String>);
    let baixar_csv = move |kind: &'static str| {
        let url = csv_href(kind);
        spawn_local(async move {
            let nome = format!("analytics-{kind}.csv");
            let r = crate::gateway_http::baixar(&url, &nome, "exportar o CSV", |st, acao| {
                crate::tf!(
                    "Não deu para {acao} (HTTP {st}).",
                    "Could not {acao} (HTTP {st})."
                )
            })
            .await;
            erro_csv.set(r.err());
        });
    };

    let body = move || {
        match state.get() {
        LoadState::Loading => {
            view! { <div class="an-state an-loading">{crate::t!("Carregando analytics…", "Loading analytics…")}</div> }.into_any()
        }
        LoadState::Empty => view! {
            <div class="an-state an-empty">{crate::t!("Nenhum evento no período/filtro selecionado.", "No events in the selected period/filter.")}</div>
        }
        .into_any(),
        LoadState::Error(e) => view! {
            <div class="an-state an-error">{crate::t!("Erro ao carregar analytics: ", "Error loading analytics: ")} {e}</div>
        }
        .into_any(),
        LoadState::Success(d) => {
            let g = filters.get_untracked().granularity;
            let labels: Vec<String> = d.series.iter().map(|b| bucket_label(b.start, &g)).collect();
            let counts: Vec<f64> = d.series.iter().map(|b| b.count as f64).collect();
            let rates: Vec<f64> = d.series.iter().map(|b| b.success_rate * 100.0).collect();
            let skill_bars: Vec<(String, f64)> = d
                .by_skill
                .iter()
                .map(|s| (s.key.clone(), s.stats.success_rate * 100.0))
                .collect();
            let agent_pie: Vec<(String, f64)> = d
                .by_agent
                .iter()
                .map(|a| (a.key.clone(), a.stats.count as f64))
                .collect();
            let table_rows: Vec<Vec<String>> = d
                .by_skill
                .iter()
                .map(|s| {
                    vec![
                        s.key.clone(),
                        s.stats.count.to_string(),
                        pct(s.stats.success_rate),
                        format!("{:.0} ms", s.stats.avg_latency_ms),
                        format!("{} ms", s.stats.max_latency_ms),
                        format!("{:.2}", s.stats.cost_usd),
                    ]
                })
                .collect();
            let s = d.summary.clone();
            view! {
                <div class="an-kpis">
                    <div class="an-kpi"><span>{crate::t!("Execuções", "Runs")}</span><strong>{s.count.to_string()}</strong></div>
                    <div class="an-kpi"><span>{crate::t!("Sucesso", "Success")}</span><strong>{pct(s.success_rate)}</strong></div>
                    <div class="an-kpi"><span>{crate::t!("Latência média", "Average latency")}</span><strong>{format!("{:.0} ms", s.avg_latency_ms)}</strong></div>
                    <div class="an-kpi"><span>{crate::t!("Custo", "Cost")}</span><strong>{crate::tf!("US$ {:.2}", "US$ {:.2}", s.cost_usd)}</strong></div>
                </div>
                <div class="an-grid-charts">
                    <LineChart title={crate::t!("Execuções por período", "Runs per period")} labels=labels.clone() values=counts />
                    <LineChart title={crate::t!("Taxa de sucesso (%)", "Success rate (%)")} labels=labels values=rates unit="%"
                        max=100.0 color="var(--color-status-success)" />
                    <BarChart title={crate::t!("Sucesso por skill (%)", "Success per skill (%)")} items=skill_bars unit="%" max=100.0
                        warn_below=70.0 />
                    <PieChart title={crate::t!("Volume por agente", "Volume per agent")} items=agent_pie />
                    <Heatmap title={crate::t!("Atividade: dia da semana × hora (UTC)", "Activity: weekday × hour (UTC)")} cells=d.heat.clone() />
                    <DataTable title={crate::t!("Detalhe por skill", "Detail per skill")}
                        columns=["Skill", "Execuções", "Sucesso", "Lat. média", "Lat. máx", "Custo USD"]
                            .map(String::from).to_vec()
                        rows=table_rows />
                </div>
            }
            .into_any()
        }
    }
    };

    let select_opts = |items: Vec<String>, current: String| {
        items
            .into_iter()
            .map(|i| {
                let sel = i == current;
                view! { <option value=i.clone() selected=sel>{i.clone()}</option> }
            })
            .collect_view()
    };

    view! {
        <section class="analytics-panel" aria-label={crate::t!("Painel de análises", "Analytics Dashboard")}>
            <header class="an-header">
                <h2>{crate::t!("Análises", "Analytics")}</h2>
                <p class="an-filter-desc">
                    {move || {
                        let f = filters.get();
                        crate::tf!("Últimos {} dias · {} · agente: {} · skill: {}", "Last {} days · {} · agent: {} · skill: {}",
                            f.days,
                            f.granularity,
                            if f.agent.is_empty() { "todos".to_string() } else { f.agent.clone() },
                            if f.skill.is_empty() { "todas".to_string() } else { f.skill.clone() },
                        )
                    }}
                </p>
            </header>

            // F47.7 e F47.2: o resumo do período e o mapa do que automatizar.
            // Vêm do módulo de extras: no principal passavam o limite de 1 MB gzip.
            <super::extra_host::ExtraPorChave chave="meu-mes" />

            <form class="an-filters" on:submit=|ev| ev.prevent_default()>
                <label>{crate::t!("Período", "Period")}
                    <select on:change=move |ev| {
                        let v = event_target_value(&ev).parse().unwrap_or(7);
                        set_filters.update(|f| f.days = v);
                    }>
                        <option value="1">"24 h"</option>
                        <option value="7" selected=true>{crate::t!("7 dias", "7 days")}</option>
                        <option value="30">{crate::t!("30 dias", "30 days")}</option>
                        <option value="90">{crate::t!("90 dias", "90 days")}</option>
                    </select>
                </label>
                <label>{crate::t!("Granularidade", "Granularity")}
                    <select on:change=move |ev| {
                        let v = event_target_value(&ev);
                        set_filters.update(|f| f.granularity = v);
                    }>
                        <option value="hourly">{crate::t!("Hora", "Hour")}</option>
                        <option value="daily" selected=true>{crate::t!("Dia", "Day")}</option>
                        <option value="weekly">{crate::t!("Semana", "Week")}</option>
                        <option value="monthly">{crate::t!("Mês", "Month")}</option>
                    </select>
                </label>
                <label>{crate::t!("Agente", "Agent")}
                    <select on:change=move |ev| {
                        let v = event_target_value(&ev);
                        set_filters.update(|f| f.agent = v);
                    }>
                        <option value="">{crate::t!("Todos", "All")}</option>
                        {move || select_opts(agents.get(), filters.get_untracked().agent)}
                    </select>
                </label>
                <label>"Skill"
                    <select on:change=move |ev| {
                        let v = event_target_value(&ev);
                        set_filters.update(|f| f.skill = v);
                    }>
                        <option value="">{crate::t!("Todas", "All")}</option>
                        {move || select_opts(skills.get(), filters.get_untracked().skill)}
                    </select>
                </label>
                <label>"Status"
                    <select on:change=move |ev| {
                        let v = event_target_value(&ev);
                        set_filters.update(|f| f.success = v);
                    }>
                        <option value="">{crate::t!("Todos", "All")}</option>
                        <option value="true">{crate::t!("Sucesso", "Success")}</option>
                        <option value="false">{crate::t!("Falha", "Failure")}</option>
                    </select>
                </label>
                <div class="an-export">
                    <button type="button" class="btn" on:click=move |_| baixar_csv("timeseries")>{crate::t!("CSV série", "Series CSV")}</button>
                    <button type="button" class="btn" on:click=move |_| baixar_csv("breakdown")>{crate::t!("CSV por skill", "Per-skill CSV")}</button>
                    <button type="button" class="btn" on:click=move |_| baixar_csv("events")>{crate::t!("CSV eventos", "Events CSV")}</button>
                    {move || erro_csv.get().map(|e| view! { <span class="an-erro" role="alert">{e}</span> })}
                </div>
            </form>

            <div class="an-body">{body}</div>

            <section class="an-recs" aria-label={crate::t!("Recomendações de auto-melhoria", "Self-improvement recommendations")}>
                <h3>{crate::t!("Auto-melhoria: recomendações", "Self-improvement: recommendations")}</h3>
                {move || {
                    let r = recs.get();
                    if r.is_empty() {
                        view! { <p class="an-state">{crate::t!("Nenhuma skill abaixo dos limiares.", "No skill below the thresholds.")}</p> }.into_any()
                    } else {
                        r.into_iter()
                            .map(|x| {
                                let cls = format!("an-rec an-sev-{}", x.severity);
                                view! {
                                    <article class=cls>
                                        <strong>{x.skill.clone()}</strong>
                                        " · " {x.kind.clone()} " · " {x.severity.clone()}
                                        {crate::t!(" · sucesso ", " · success ")} {pct(x.success_rate)}
                                        " (" {x.samples.to_string()} {crate::t!(" amostras)", " samples)")}
                                        <p>{x.rationale.clone()}</p>
                                        <p class="an-action">{x.suggested_action.clone()}</p>
                                    </article>
                                }
                            })
                            .collect_view()
                            .into_any()
                    }
                }}
            </section>

            <section class="an-presets" aria-label={crate::t!("Relatórios preset", "Preset reports")}>
                <h3>{crate::t!("Relatórios preset", "Preset reports")}</h3>
                <ul>
                    {move || {
                        presets
                            .get()
                            .into_iter()
                            .map(|p| {
                                let base = format!("{}/analytics/reports/{}", api("").unwrap_or_default(), p.id);
                                view! {
                                    <li>
                                        {p.title.clone()} " — "
                                        <a href=format!("{base}?format=pdf") download="">"PDF"</a> " · "
                                        <a href=format!("{base}?format=csv") download="">"CSV"</a> " · "
                                        <a href=format!("{base}?format=json") target="_blank">"JSON"</a>
                                    </li>
                                }
                            })
                            .collect_view()
                    }}
                </ul>
            </section>
        </section>
    }
}
