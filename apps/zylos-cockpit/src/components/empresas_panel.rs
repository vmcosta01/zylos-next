//! Empresa de agentes (fase F9): organograma, quadro de tarefas, orçamento do mês,
//! metas para o chefe planejar, pulso e catálogo de personas.
//!
//! Fala com `/api/v1/empresas` e `/api/v1/personas`. [`colunas`] e [`uso_orcamento`]
//! são puras e testadas fora do navegador.

use leptos::prelude::*;
use serde_json::{json, Value};

/// As colunas do quadro, na ordem em que aparecem.
pub const COLUNAS: [(&str, &str); 6] = [
    ("aberta", "A fazer"),
    ("fazendo", "Fazendo"),
    ("aguardando", "Aprovação"),
    ("feita", "Feitas"),
    ("falhou", "Falharam"),
    ("recusada", "Recusadas"),
];

/// As tarefas separadas por situação, na ordem de [`COLUNAS`].
pub fn colunas(tarefas: &[Value]) -> Vec<(&'static str, &'static str, Vec<Value>)> {
    COLUNAS
        .iter()
        .map(|(s, nome)| {
            let v = tarefas
                .iter()
                .filter(|t| t["situacao"] == *s)
                .cloned()
                .collect();
            (*s, *nome, v)
        })
        .collect()
}

/// (porcentagem usada de 0 a 100, texto) do orçamento do mês.
pub fn uso_orcamento(gasto: f64, orcamento: Option<f64>) -> (f64, String) {
    match orcamento {
        Some(o) if o > 0.0 => {
            let p = (gasto / o * 100.0).clamp(0.0, 100.0);
            (
                p,
                crate::tf!(
                    "US$ {gasto:.4} de US$ {o:.2} no mês ({p:.0}%)",
                    "US$ {gasto:.4} of US$ {o:.2} this month ({p:.0}%)"
                ),
            )
        }
        _ => (
            0.0,
            crate::tf!(
                "US$ {gasto:.4} no mês, sem limite",
                "US$ {gasto:.4} this month, no limit"
            ),
        ),
    }
}

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

/// Um cargo e os subordinados, em lista aninhada.
fn arvore(v: &Value) -> AnyView {
    if v.is_null() {
        return ().into_any();
    }
    let filhos = v["filhos"].as_array().cloned().unwrap_or_default();
    view! {
        <li>
            <span class="org-cargo"><strong>{txt(&v["titulo"])}</strong> " " <span class="muted">{format!("({})", txt(&v["bot"]))}</span></span>
            {(!filhos.is_empty()).then(|| view! { <ul>{filhos.iter().map(arvore).collect_view()}</ul> })}
        </li>
    }
    .into_any()
}

const EXEMPLO: &str = "nome = \"redacao\"\nmissao = \"Publicar um post técnico por semana\"\norcamento_mensal_usd = 10.0\n\n[[cargos]]\nid = \"editor\"\ntitulo = \"Editor-chefe\"\nbot = \"editor\"\n\n[[cargos]]\nid = \"redator\"\ntitulo = \"Redator\"\nbot = \"redator\"\nchefe = \"editor\"\n";

/// A falha que veio numa resposta 200: a tarefa trabalhada, ou as do pulso, que terminaram em
/// `falhou`. O pedido deu certo, mas o trabalho não.
fn falha_na_resposta(v: &Value) -> Option<String> {
    let varias = v["trabalhadas"].as_array().map(Vec::as_slice);
    let falhas: Vec<&Value> = varias
        .unwrap_or(std::slice::from_ref(v))
        .iter()
        .filter(|t| t["situacao"] == "falhou")
        .collect();
    let t = falhas.first()?;
    let id = &t["id"];
    let motivo = crate::ui_error::user_message(t["erro"].as_str().unwrap_or_default());
    // O erro do provedor costuma trazer JSON, que a frase não mostra; o cartão mostra inteiro.
    let mut frase = if motivo == crate::ui_error::GENERIC_MSG {
        crate::tf!(
            "A tarefa #{id} falhou. O motivo está no cartão dela.",
            "Task #{id} failed. The reason is on its card."
        )
    } else {
        crate::tf!(
            "A tarefa #{id} falhou: {motivo}",
            "Task #{id} failed: {motivo}"
        )
    };
    let resto = falhas.len() - 1;
    if resto > 0 {
        frase.push_str(&crate::tf!(
            " Outras que falharam: {resto}.",
            " Others that failed: {resto}."
        ));
    }
    Some(frase)
}

#[component]
pub fn PainelEmpresas() -> impl IntoView {
    let lista = RwSignal::new(Vec::<Value>::new());
    let aberta = RwSignal::new(None::<String>);
    let quadro = RwSignal::new(None::<Value>);
    let personas = RwSignal::new(Vec::<Value>::new());
    let falha = RwSignal::new(None::<String>);
    let aviso = RwSignal::new(None::<String>);
    let meta = RwSignal::new(String::new());
    let nova_toml = RwSignal::new(EXEMPLO.to_string());
    let ocupado = RwSignal::new(false);
    let provedor = RwSignal::new("anthropic".to_string());
    let modelo = RwSignal::new(String::new());
    let relatorio = RwSignal::new(None::<String>);

    let msg = |e: String| crate::ui_error::user_message(&e);

    let carregar = move || {
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::get_json::<Value>("/api/v1/empresas").await {
                Ok(v) => lista.set(v["empresas"].as_array().cloned().unwrap_or_default()),
                Err(e) => falha.set(Some(msg(e))),
            }
            if let Ok(v) = crate::gateway_http::get_json::<Value>("/api/v1/personas").await {
                personas.set(v["personas"].as_array().cloned().unwrap_or_default());
            }
        });
    };
    carregar();

    let abrir = move |nome: String| {
        wasm_bindgen_futures::spawn_local(async move {
            let c = format!("/api/v1/empresas/{}/quadro", crate::auth::url_encode(&nome));
            match crate::gateway_http::get_json::<Value>(&c).await {
                Ok(v) => {
                    aberta.set(Some(nome));
                    quadro.set(Some(v));
                }
                Err(e) => falha.set(Some(msg(e))),
            }
        });
    };

    let atualizar = move || {
        if let Some(n) = aberta.get_untracked() {
            abrir(n);
        }
        carregar();
    };

    // Ações que mudam o quadro: mostram "ocupado" e recarregam no fim.
    let acao = move |caminho: String, corpo: Value, ok: &'static str| {
        ocupado.set(true);
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::post_json::<Value, Value>(&caminho, &corpo).await {
                Ok(v) => match falha_na_resposta(&v) {
                    Some(f) => {
                        aviso.set(None);
                        falha.set(Some(f));
                    }
                    None => aviso.set(Some(ok.into())),
                },
                Err(e) => {
                    aviso.set(None);
                    falha.set(Some(msg(e)));
                }
            }
            ocupado.set(false);
            atualizar();
        });
    };

    let caminho = move |resto: &str| {
        aberta
            .get_untracked()
            .map(|n| format!("/api/v1/empresas/{}{resto}", crate::auth::url_encode(&n)))
    };

    let criar = move |_| {
        let t = nova_toml.get_untracked();
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::post_json::<Value, Value>(
                "/api/v1/empresas",
                &json!({"toml": t}),
            )
            .await
            {
                Ok(v) => {
                    let faltam = v["bots_faltando"]
                        .as_array()
                        .map(|a| a.iter().map(txt).collect::<Vec<_>>())
                        .unwrap_or_default();
                    aviso.set(Some(if faltam.is_empty() {
                        crate::t!("Projeto criado.", "Project created.").into()
                    } else {
                        crate::tf!("Projeto criado. Faltam os bots: {} (instale do catálogo abaixo).", "Project created. Missing bots: {} (install them from the catalog below).",
                            faltam.join(", ")
                        )
                    }));
                    falha.set(None);
                    carregar();
                    abrir(txt(&v["nome"]));
                }
                Err(e) => falha.set(Some(crate::tf!("{}: confira o TOML (um cargo sem chefe, chefes que existem, ids a-z).", "{}: check the TOML (one role without a manager, managers that exist, ids a-z).",
                    msg(e)
                ))),
            }
        });
    };

    view! {
        <div class="runs-panel">
            <div class="runs-list">
                <header class="pagina-cabeca">
                    <div>
                        <h1>{crate::t!("Projetos", "Projects")}</h1>
                        <p>{crate::t!("Cada projeto tem um coordenador, cargos, orçamento e um quadro de tarefas.", "Each project has a coordinator, roles, a budget and a task board.")}</p>
                    </div>
                    <button class="btn btn-sm" on:click=move |_| atualizar()>{crate::t!("Atualizar", "Refresh")}</button>
                </header>
                {move || lista.get().into_iter().map(|e| {
                    let nome = txt(&e["nome"]);
                    let (_, uso) = uso_orcamento(e["gasto_no_mes"].as_f64().unwrap_or(0.0), e["orcamento_mensal_usd"].as_f64());
                    view! {
                        <button class="run-item" on:click=move |_| abrir(nome.clone())>
                            <strong>{super::projetos_panel::titulo_do_projeto(&e)}</strong>
                            <span class="muted">{crate::tf!("{} cargos · {uso}", "{} roles · {uso}", e["cargos"])}</span>
                        </button>
                    }
                }).collect_view()}
                <details>
                    <summary>{crate::t!("Novo projeto (TOML)", "New project (TOML)")}</summary>
                    <textarea class="input mono" rows="12" aria-label="empresa.toml"
                        prop:value=move || nova_toml.get() on:input=move |ev| nova_toml.set(event_target_value(&ev)) />
                    <button class="btn btn-sm btn-primary" on:click=criar>{crate::t!("Criar", "Create")}</button>
                </details>
                <h2 class="secao-titulo">{crate::t!("Personas prontas", "Ready-made personas")}</h2>
                <div class="timeline-row">
                    <input class="input input-sm" aria-label={crate::t!("Provedor", "Provider")} title={crate::t!("Provedor dos bots instalados", "Provider of the installed bots")}
                        prop:value=move || provedor.get() on:input=move |ev| provedor.set(event_target_value(&ev)) />
                    <input class="input" placeholder={crate::t!("Modelo", "Model")} aria-label={crate::t!("Modelo", "Model")}
                        prop:value=move || modelo.get() on:input=move |ev| modelo.set(event_target_value(&ev)) />
                </div>
                {move || personas.get().into_iter().map(|p| {
                    let id = txt(&p["id"]);
                    let id2 = id.clone();
                    view! {
                        <div class="run-item">
                            <strong>{txt(&p["titulo"])}</strong>
                            <span class="muted">{txt(&p["resumo"])}</span>
                            <button class="btn btn-sm" on:click=move |_| {
                                let c = format!("/api/v1/personas/{}/instalar", crate::auth::url_encode(&id));
                                let corpo = json!({"provedor": provedor.get_untracked(), "modelo": modelo.get_untracked()});
                                acao(c, corpo, crate::t!("Bot instalado em ~/.zylos/bots.", "Bot installed in ~/.zylos/bots."));
                            }>{crate::t!("Instalar como bot", "Install as bot")}</button>
                            {
                                let id = id2.clone();
                                move || aberta.get().is_some().then(|| {
                                    let id = id.clone();
                                    view! {
                                        <button class="btn btn-sm btn-primary" title={crate::t!("Cria o bot (se faltar) e o cargo no projeto aberto", "Creates the bot (if missing) and the role in the open project")}
                                            on:click=move |_| {
                                                // Sem modelo, o bot segue o modelo padrão da instalação.
                                                let m = modelo.get_untracked();
                                                let prov = if m.trim().is_empty() { "padrao".to_string() } else { provedor.get_untracked() };
                                                if let Some(c) = caminho("/contratar") {
                                                    acao(c, json!({"persona": id.clone(), "provedor": prov, "modelo": m}), crate::t!("Contratada.", "Hired."));
                                                }
                                            }>{crate::t!("Contratar", "Hire")}</button>
                                    }
                                })
                            }
                        </div>
                    }
                }).collect_view()}
            </div>
            <div class="runs-timeline">
                {move || falha.get().map(|f| view! { <p class="error-banner" role="status">{f}</p> })}
                {move || aviso.get().map(|f| view! { <p class="muted" role="status">{f}</p> })}
                {move || quadro.get().map(|q| {
                    let (pct, uso) = uso_orcamento(q["gastos"]["total"].as_f64().unwrap_or(0.0), q["orcamento_mensal_usd"].as_f64());
                    let tarefas = q["tarefas"].as_array().cloned().unwrap_or_default();
                    let cols = colunas(&tarefas).into_iter().map(|(s, nome, ts)| {
                        let cartoes = ts.into_iter().map(|t| {
                            let id = t["id"].as_u64().unwrap_or(0);
                            let aberta_ou_falhou = s == "aberta" || s == "falhou";
                            view! {
                                <div class="kanban-cartao">
                                    <strong>{format!("#{id} {}", txt(&t["titulo"]))}</strong>
                                    <span class="muted">{crate::tf!("{} · US$ {:.4}", "{} · US$ {:.4}", txt(&t["cargo"]), t["custo_usd"].as_f64().unwrap_or(0.0))}</span>
                                    {t["erro"].as_str().map(|e| view! { <span class="error-text">{e.to_string()}</span> })}
                                    {t["resultado"].as_str().map(|r| view! {
                                        <details><summary>{crate::t!("Resultado", "Result")}</summary><pre class="tool-result">{r.to_string()}</pre></details>
                                    })}
                                    {aberta_ou_falhou.then(|| view! {
                                        <button class="btn btn-sm" prop:disabled=move || ocupado.get() on:click=move |_| {
                                            if let Some(c) = caminho(&format!("/tarefas/{id}/trabalhar")) { acao(c, json!({}), crate::t!("Tarefa trabalhada.", "Task done.")); }
                                        }>{crate::t!("Trabalhar", "Work")}</button>
                                    })}
                                    {(s == "aguardando").then(|| view! {
                                        <div class="timeline-row">
                                            <button class="btn btn-sm btn-primary" on:click=move |_| {
                                                if let Some(c) = caminho(&format!("/tarefas/{id}/decidir")) { acao(c, json!({"aprovar": true}), crate::t!("Aprovada.", "Approved.")); }
                                            }>{crate::t!("Aprovar", "Approve")}</button>
                                            <button class="btn btn-sm" on:click=move |_| {
                                                if let Some(c) = caminho(&format!("/tarefas/{id}/decidir")) { acao(c, json!({"aprovar": false}), crate::t!("Recusada.", "Rejected.")); }
                                            }>{crate::t!("Recusar", "Reject")}</button>
                                        </div>
                                    })}
                                </div>
                            }
                        }).collect_view();
                        view! { <div class="kanban-coluna"><h4>{nome}</h4>{cartoes}</div> }
                    }).collect_view();
                    view! {
                        <div>
                            <h2>{txt(&q["empresa"])}</h2>
                            <div class="orcamento" title=uso.clone()>
                                <div class="orcamento-barra" style=format!("width: {pct:.0}%")></div>
                            </div>
                            <p class="muted">{uso}</p>
                            <ul class="org-arvore">{arvore(&q["organograma"])}</ul>
                            <div class="timeline-row">
                                <input class="input" placeholder={crate::t!("Meta (o chefe quebra em tarefas)", "Goal (the manager splits it into tasks)")} aria-label={crate::t!("Meta", "Goal")}
                                    prop:value=move || meta.get() on:input=move |ev| meta.set(event_target_value(&ev)) />
                                <button class="btn btn-primary" prop:disabled=move || ocupado.get() on:click=move |_| {
                                    if let Some(c) = caminho("/metas") {
                                        acao(c, json!({"texto": meta.get_untracked()}), crate::t!("O chefe planejou as tarefas.", "The manager planned the tasks."));
                                        meta.set(String::new());
                                    }
                                }>{crate::t!("Dar a meta", "Give the goal")}</button>
                                <button class="btn" prop:disabled=move || ocupado.get() on:click=move |_| {
                                    if let Some(c) = caminho("/pulso") { acao(c, json!({"ate_acabar": true}), crate::t!("Pulso terminado.", "Pulse finished.")); }
                                }>{crate::t!("Pulso", "Pulse")}</button>
                                <button class="btn" on:click=move |_| {
                                    if let Some(c) = caminho("/relatorio") {
                                        wasm_bindgen_futures::spawn_local(async move {
                                            match crate::gateway_http::get_json::<Value>(&c).await {
                                                Ok(v) => relatorio.set(Some(txt(&v["markdown"]))),
                                                Err(e) => falha.set(Some(msg(e))),
                                            }
                                        });
                                    }
                                }>{crate::t!("Relatório da semana", "Weekly report")}</button>
                            </div>
                            {move || relatorio.get().map(|r| view! {
                                <details open=true><summary>{crate::t!("Relatório da semana", "Weekly report")}</summary><pre class="tool-result">{r}</pre></details>
                            })}
                            {move || ocupado.get().then(|| view! { <p class="muted">{crate::t!("Trabalhando…", "Working…")}</p> })}
                            <div class="kanban">{cols}</div>
                        </div>
                    }
                })}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colunas_e_orcamento() {
        let t = vec![
            json!({"id": 1, "situacao": "aberta"}),
            json!({"id": 2, "situacao": "feita"}),
            json!({"id": 3, "situacao": "aberta"}),
        ];
        let c = colunas(&t);
        assert_eq!(c.len(), 6);
        assert_eq!(c[0].2.len(), 2);
        assert_eq!(c[3].2.len(), 1);
        let (p, s) = uso_orcamento(2.5, Some(10.0));
        assert_eq!(p, 25.0);
        assert!(s.contains("25%"), "{s}");
        assert_eq!(uso_orcamento(20.0, Some(10.0)).0, 100.0);
        assert!(uso_orcamento(1.0, None).1.contains("sem limite"));
    }

    #[test]
    fn tarefa_que_falhou_nao_vira_sucesso() {
        let falhou = json!({"id": 2, "situacao": "falhou", "erro": "o bot redator não existe"});
        let feita = json!({"id": 1, "situacao": "feita"});
        assert_eq!(
            falha_na_resposta(&falhou).as_deref(),
            Some("A tarefa #2 falhou: o bot redator não existe")
        );
        assert_eq!(falha_na_resposta(&feita), None);
        let do_provedor = json!({"id": 3, "situacao": "falhou",
            "erro": r#"o provedor recusou (HTTP 400): {"error":{"message":"x"}}"#});
        assert_eq!(
            falha_na_resposta(&do_provedor).as_deref(),
            Some("A tarefa #3 falhou. O motivo está no cartão dela.")
        );
        let pulso = json!({"trabalhadas": [feita, falhou, falhou]});
        let f = falha_na_resposta(&pulso).unwrap_or_default();
        assert!(
            f.contains("#2") && f.ends_with("Outras que falharam: 1."),
            "{f}"
        );
        assert_eq!(falha_na_resposta(&json!({"trabalhadas": []})), None);
    }
}
