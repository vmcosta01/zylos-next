//! Livro de evidências (F14.8): cada chamada de ferramenta, assinada e encadeada.
//!
//! - `GET /api/v1/evidence/stats` — total, raiz Merkle, chave pública
//! - `GET /api/v1/evidence/entries?execucao=` — entradas (filtro por execução)
//! - `GET /api/v1/evidence/verificar` — confere a cadeia inteira
//! - `GET /api/v1/evidence/exportar` — JSONL para o `zylos-verificar`
//!
//! [`entradas`] e [`resumo_verificacao`] são puras e testadas fora do navegador.

use leptos::prelude::*;
use serde_json::Value;
use wasm_bindgen_futures::spawn_local;

/// Uma linha da lista.
#[derive(Debug, Clone, PartialEq)]
pub struct Entrada {
    pub sequencia: u64,
    pub id: String,
    pub instante: String,
    pub bot: String,
    pub descricao: String,
    pub execucao: String,
    pub hash: String,
    /// "bloqueada pelo egress", "possível injeção", "aprovada por ana"...
    pub selos: Vec<String>,
}

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn curto(h: &str) -> String {
    if h.len() > 16 {
        format!("{}…{}", &h[..8], &h[h.len() - 8..])
    } else {
        h.to_string()
    }
}

pub fn entradas(v: &Value) -> Vec<Entrada> {
    v["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|e| {
            let p = &e["payload"];
            let mut selos = Vec::new();
            match p["veredito_egress"].as_str() {
                Some("bloquear") => {
                    selos.push(crate::t!("bloqueada pelo egress", "blocked by egress").to_string())
                }
                Some("exigir_aprovacao") => {
                    let a: Vec<&str> = p["achados"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .collect();
                    selos.push(crate::tf!(
                        "dados sensíveis: {}",
                        "sensitive data: {}",
                        a.join(", ")
                    ));
                }
                _ => {}
            }
            if p["injecao_suspeita"] == true {
                selos.push(crate::t!("possível injeção", "possible injection").into());
            }
            if let Some(q) = p["aprovado_por"].as_str() {
                selos.push(crate::tf!("aprovada por {q}", "approved by {q}"));
            }
            if p["erro"] == true {
                selos.push("erro".into());
            }
            if e["evidence_type"] == "rotacao_chave" {
                selos.push(crate::t!("troca de chave", "key change").into());
            }
            Entrada {
                sequencia: e["sequence"].as_u64().unwrap_or_default(),
                id: txt(&e["id"]),
                instante: txt(&e["timestamp"]).chars().take(19).collect(),
                bot: txt(&e["actor"]),
                descricao: txt(&e["description"]),
                execucao: txt(&p["execucao_id"]),
                hash: txt(&e["entry_hash"]),
                selos,
            }
        })
        .collect()
}

/// O texto do resultado de `GET /evidence/verificar`.
pub fn resumo_verificacao(v: &Value) -> (bool, String) {
    let total = v["total"].as_u64().unwrap_or(0);
    if v["valida"] == true {
        return (
            true,
            crate::tf!(
                "Cadeia íntegra: {total} entradas conferidas.",
                "Chain intact: {total} entries checked."
            ),
        );
    }
    let ruins: Vec<String> = v["invalidas"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|r| {
            let f: Vec<&str> = r["checks"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|c| c["passed"] == false)
                .filter_map(|c| c["name"].as_str())
                .collect();
            format!(
                "{} ({})",
                curto(r["entry_id"].as_str().unwrap_or("")),
                f.join(", ")
            )
        })
        .collect();
    (
        false,
        crate::tf!(
            "Problema: {} de {total} entradas não conferem: {}",
            "Problem: {} of {total} entries do not match: {}",
            ruins.len(),
            ruins.join("; ")
        ),
    )
}

#[component]
pub fn EvidenceLedgerPanel() -> impl IntoView {
    let stats = RwSignal::new(None::<Value>);
    let lista = RwSignal::new(Vec::<Entrada>::new());
    let filtro = RwSignal::new(String::new());
    let falha = RwSignal::new(None::<String>);
    let carregando = RwSignal::new(true);
    let verificacao = RwSignal::new(None::<(bool, String)>);
    let exportado = RwSignal::new(None::<String>);

    let carregar = move || {
        carregando.set(true);
        let f = filtro.get_untracked();
        spawn_local(async move {
            match crate::gateway_http::get_json::<Value>("/api/v1/evidence/stats").await {
                Ok(s) => stats.set(Some(s)),
                Err(e) => falha.set(Some(e)),
            }
            let mut c = "/api/v1/evidence/entries?limit=200".to_string();
            if !f.trim().is_empty() {
                c.push_str(&format!("&execucao={}", crate::auth::url_encode(f.trim())));
            }
            match crate::gateway_http::get_json::<Value>(&c).await {
                Ok(v) => {
                    lista.set(entradas(&v));
                    falha.set(None);
                }
                Err(e) => falha.set(Some(e)),
            }
            carregando.set(false);
        });
    };
    Effect::new(move |_| carregar());

    let verificar = move |_| {
        verificacao.set(Some((
            true,
            crate::t!("Conferindo...", "Checking...").into(),
        )));
        spawn_local(async move {
            match crate::gateway_http::get_json::<Value>("/api/v1/evidence/verificar").await {
                Ok(v) => verificacao.set(Some(resumo_verificacao(&v))),
                Err(e) => verificacao.set(Some((false, e))),
            }
        });
    };

    let exportar = move |_| {
        spawn_local(async move {
            match crate::gateway_http::get_text("/api/v1/evidence/exportar").await {
                Ok(t) => exportado.set(Some(format!(
                    "data:application/x-ndjson;charset=utf-8,{}",
                    String::from(js_sys::encode_uri_component(&t))
                ))),
                Err(e) => falha.set(Some(e)),
            }
        });
    };

    view! {
        <div class="evidence-ledger-panel">
            <div class="metrics-bar">
                <div class="metric-card">
                    <span class="metric-label">{crate::t!("Entradas", "Entries")}</span>
                    <span class="metric-value">{move || stats.get().map(|s| s["total_entries"].to_string()).unwrap_or_else(|| "—".into())}</span>
                </div>
                <div class="metric-card">
                    <span class="metric-label">{crate::t!("Raiz Merkle", "Merkle root")}</span>
                    <span class="metric-value muted">{move || stats.get().map(|s| curto(s["merkle_root"].as_str().unwrap_or(""))).unwrap_or_default()}</span>
                </div>
                <div class="metric-card">
                    <span class="metric-label">{crate::t!("Chave pública (Ed25519)", "Public key (Ed25519)")}</span>
                    <span class="metric-value muted" title=move || stats.get().map(|s| txt(&s["chave_publica"])).unwrap_or_default()>
                        {move || stats.get().map(|s| curto(s["chave_publica"].as_str().unwrap_or(""))).unwrap_or_default()}
                    </span>
                </div>
            </div>
            <div class="timeline-row">
                <input class="input" placeholder={crate::t!("Filtrar por execução (id)", "Filter by run (id)")} aria-label={crate::t!("Filtrar por execução", "Filter by run")}
                    prop:value=move || filtro.get()
                    on:input=move |ev| filtro.set(event_target_value(&ev))
                    on:keydown=move |ev| if ev.key() == "Enter" { carregar() } />
                <button class="btn btn-sm" on:click=move |_| carregar()>{crate::t!("Filtrar", "Filter")}</button>
                <button class="btn btn-sm" on:click=verificar>{crate::t!("Verificar cadeia", "Verify chain")}</button>
                <button class="btn btn-sm" on:click=exportar>{crate::t!("Exportar JSONL", "Export JSONL")}</button>
                {move || exportado.get().map(|href| view! {
                    <a class="btn btn-sm" href={href} download="evidencias.jsonl">{crate::t!("Baixar", "Download")}</a>
                })}
            </div>
            {move || verificacao.get().map(|(ok, t)| view! {
                <p class={if ok { "success-banner" } else { "error-banner" }} role="status">{t}</p>
            })}
            {move || falha.get().map(|f| view! {
                <p class="error-banner" role="status">{crate::ui_error::report("Erro ao carregar o livro", &f)}</p>
            })}
            {move || {
                if carregando.get() && lista.get().is_empty() {
                    return view! { <div class="skeleton-grid"><div class="skeleton-card pulse"></div></div> }.into_any();
                }
                let l = lista.get();
                if l.is_empty() {
                    return view! {
                        <div class="empty-state">
                            <p>{crate::t!("Nenhuma entrada", "No entries")}</p>
                            <p class="muted">{crate::t!("Cada chamada de ferramenta de um bot vira uma entrada assinada aqui.", "Every tool call from a bot becomes a signed entry here.")}</p>
                        </div>
                    }.into_any();
                }
                view! {
                    <ol class="timeline">
                        {l.into_iter().map(|e| {
                            let ex = e.execucao.clone();
                            view! {
                                <li class="timeline-step step-ferramenta">
                                    <div class="timeline-row">
                                        <span class="timeline-n">{format!("#{}", e.sequencia)}</span>
                                        <span>{e.descricao}</span>
                                        <span class="muted">{format!(" · {} · {}", e.bot, e.instante)}</span>
                                        {e.selos.into_iter().map(|s| view! { <span class="badge">{s}</span> }).collect_view()}
                                    </div>
                                    <div class="muted" title={e.hash.clone()}>
                                        {crate::tf!("hash {} · ", "hash {} · ", curto(&e.hash))}
                                        {(!ex.is_empty()).then(|| {
                                            let ex2 = ex.clone();
                                            view! {
                                                <a href="#" on:click=move |ev| { ev.prevent_default(); filtro.set(ex2.clone()); carregar(); }>
                                                    {crate::tf!("execução {}", "run {}", curto(&ex))}
                                                </a>
                                            }
                                        })}
                                    </div>
                                </li>
                            }
                        }).collect_view()}
                    </ol>
                }.into_any()
            }}
        </div>
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn entradas_com_selos() {
        let v = json!({"entries": [
            {"sequence": 0, "id": "a", "timestamp": "2026-11-29T22:00:01.5Z", "actor": "ana",
             "description": "notas.anotar (passo 2)", "entry_hash": "0123456789abcdef0123456789abcdef",
             "evidence_type": "chamada_ferramenta",
             "payload": {"execucao_id": "ex-1", "veredito_egress": "exigir_aprovacao",
                         "achados": ["cpf"], "aprovado_por": "victor", "injecao_suspeita": true}},
            {"sequence": 1, "id": "b", "evidence_type": "chamada_ferramenta",
             "payload": {"veredito_egress": "bloquear", "erro": true}},
            {"sequence": 2, "id": "c", "evidence_type": "rotacao_chave", "payload": {}}
        ]});
        let e = entradas(&v);
        assert_eq!(e.len(), 3);
        assert_eq!(e[0].instante, "2026-11-29T22:00:01");
        assert_eq!(e[0].execucao, "ex-1");
        assert_eq!(
            e[0].selos,
            vec![
                "dados sensíveis: cpf",
                "possível injeção",
                "aprovada por victor"
            ]
        );
        assert_eq!(e[1].selos, vec!["bloqueada pelo egress", "erro"]);
        assert_eq!(e[2].selos, vec!["troca de chave"]);
    }

    #[test]
    fn resumo_da_verificacao() {
        assert_eq!(
            resumo_verificacao(&json!({"valida": true, "total": 5})),
            (true, "Cadeia íntegra: 5 entradas conferidas.".into())
        );
        let (ok, t) = resumo_verificacao(&json!({"valida": false, "total": 5, "invalidas": [
            {"entry_id": "0123456789abcdef-0000", "checks": [
                {"name": "payload_hash", "passed": false}, {"name": "signature", "passed": true}]}
        ]}));
        assert!(!ok);
        assert!(
            t.contains("1 de 5") && t.contains("payload_hash") && !t.contains("signature"),
            "{t}"
        );
    }
}
