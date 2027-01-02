//! Execuções do agente e a linha do tempo de cada uma (fase F4).
//!
//! Lista `GET /api/v1/execucoes`; escolhida uma, mostra os passos de
//! `GET /api/v1/execucoes/:id` e deixa bifurcar a partir de qualquer passo
//! (`POST /api/v1/execucoes/:id/bifurcar`). [`linhas`] e [`resumos`] são puras e testadas
//! fora do navegador.

use leptos::prelude::*;
use serde_json::{json, Value};

use crate::components::execucao_ao_vivo::a_mostra;
use crate::components::rastro_visual::{ComparacaoExecucoes, RastroVisual};

/// Uma linha da lista de execuções.
#[derive(Debug, Clone, PartialEq)]
pub struct Resumo {
    pub id: String,
    pub bot: String,
    pub estado: String,
    pub tarefa: String,
    pub custo_usd: f64,
    /// A execução que criou esta (subagente).
    pub pai_id: Option<String>,
    /// F40.13: vezes que o zylos pegou o agente dizendo que terminou sem verificar.
    pub falsas_conclusoes: u64,
}

/// Um passo na linha do tempo.
#[derive(Debug, Clone, PartialEq)]
pub struct Linha {
    /// Posição (1, 2, ...): é o `passo` que `bifurcar` recebe.
    pub posicao: u32,
    pub tipo: String,
    pub titulo: String,
    pub detalhe: Option<String>,
    /// Diff da edição de arquivo (F25.1l).
    pub diff: Option<String>,
    pub custo_usd: Option<f64>,
    /// Selos do passo de ferramenta: egress, injeção suspeita, evidência (F14.8).
    pub selos: Vec<String>,
}

/// Os selos de governança de um passo de ferramenta.
pub fn selos(d: &Value) -> Vec<String> {
    let mut s = Vec::new();
    match d["egress"]["veredito"].as_str() {
        Some("bloquear") => {
            s.push(crate::t!("bloqueada pelo egress", "blocked by egress").to_string())
        }
        Some("exigir_aprovacao") => {
            let mut tipos: Vec<&str> = d["egress"]["achados"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|a| a["tipo"].as_str())
                .collect();
            tipos.sort_unstable();
            tipos.dedup();
            s.push(crate::tf!(
                "dados sensíveis: {}",
                "sensitive data: {}",
                tipos.join(", ")
            ));
        }
        _ => {}
    }
    if d["injecao"]["suspeita"] == true {
        s.push(crate::t!("possível injeção", "possible injection").into());
    }
    if let Some(h) = d["evidencia"]["hash"].as_str() {
        s.push(crate::tf!(
            "evidência {}",
            "evidence {}",
            h.chars().take(8).collect::<String>()
        ));
    } else if d["evidencia"]["erro"].is_string() {
        s.push(
            crate::t!(
                "sem evidência (erro no livro)",
                "no evidence (ledger error)"
            )
            .into(),
        );
    }
    // F25.1d: o passo guardou um instantâneo do espaço (dá para ver e voltar pela API).
    let i = &d["instantaneo"];
    if i.is_object() {
        let n = |k: &str| i[k].as_array().map_or(0, Vec::len);
        s.push(format!(
            "instantâneo: +{} ~{} -{}",
            n("novos"),
            n("alterados"),
            n("removidos")
        ));
    }
    s
}

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

pub fn resumos(v: &Value) -> Vec<Resumo> {
    v["execucoes"]
        .as_array()
        .map(|l| {
            l.iter()
                .map(|e| Resumo {
                    id: txt(&e["id"]),
                    bot: txt(&e["bot"]),
                    estado: txt(&e["estado"]),
                    tarefa: txt(&e["tarefa"]),
                    custo_usd: e["gasto"]["custo_usd"].as_f64().unwrap_or(0.0),
                    pai_id: e["pai_id"].as_str().map(str::to_string),
                    falsas_conclusoes: e["falsas_conclusoes"].as_u64().unwrap_or(0),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Os passos de uma execução (`GET /execucoes/:id`) em ordem.
pub fn linhas(e: &Value) -> Vec<Linha> {
    let Some(passos) = e["passos"].as_array() else {
        return Vec::new();
    };
    passos
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let d = &p["detalhe"];
            let tipo = txt(&p["tipo"]);
            let (titulo, detalhe) = match tipo.as_str() {
                "ferramenta" => {
                    let erro = if d["erro"].as_bool().unwrap_or(false) {
                        " (erro)"
                    } else {
                        ""
                    };
                    if d["nome"] == "programa.executar" {
                        // Code mode (F30): mostra o programa, não o JSON dos argumentos.
                        let linguagem = d["argumentos"]["linguagem"].as_str().unwrap_or("?");
                        let n = d["chamadas_programa"].as_u64().unwrap_or(0);
                        (
                            crate::tf!(
                                "Programa em {linguagem} com {n} chamada(s){erro}",
                                "Program in {linguagem} with {n} call(s){erro}"
                            ),
                            d["argumentos"]["codigo"].as_str().map(a_mostra),
                        )
                    } else if let Some(pai) = d["pai"].as_u64() {
                        (
                            crate::tf!(
                                "↳ Ferramenta {}{erro} (no programa do passo {pai})",
                                "↳ Tool {}{erro} (in the program of step {pai})",
                                txt(&d["nome"])
                            ),
                            Some(a_mostra(&d["argumentos"].to_string())),
                        )
                    } else {
                        (
                            crate::tf!("Ferramenta {}{erro}", "Tool {}{erro}", txt(&d["nome"])),
                            Some(a_mostra(&d["argumentos"].to_string())),
                        )
                    }
                }
                "aprovacao" => {
                    let quem = d["quem"]
                        .as_str()
                        .map(|q| crate::tf!(" por {q}", " by {q}"));
                    (
                        crate::tf!(
                            "Aprovação {}{}",
                            "Approval {}{}",
                            txt(&d["decisao"]),
                            quem.unwrap_or_default()
                        ),
                        d["motivo"].as_str().map(str::to_string),
                    )
                }
                "coordenacao" => {
                    let avisos = d["avisos"].as_array().cloned().unwrap_or_default();
                    let detalhe = avisos
                        .iter()
                        .map(|a| match a["tipo"].as_str() {
                            Some("arquivo_mudou") => crate::tf!(
                                "{} mudou {}",
                                "{} changed {}",
                                txt(&a["autor"]),
                                txt(&a["caminho"])
                            ),
                            _ => crate::tf!("{}: {}", "{}: {}", txt(&a["de"]), txt(&a["texto"])),
                        })
                        .collect::<Vec<_>>()
                        .join("\n");
                    (
                        crate::tf!(
                            "Aviso de outros agentes ({})",
                            "Notice from other agents ({})",
                            avisos.len()
                        ),
                        Some(detalhe).filter(|s| !s.is_empty()),
                    )
                }
                "gancho" => {
                    let g = &d["ganchos"];
                    let barrou = g["bloquear"].as_str().or(g["continuar"].as_str());
                    (
                        crate::tf!(
                            "Regra (gancho) {}: {}",
                            "Rule (hook) {}: {}",
                            txt(&g["evento"]),
                            g["rodados"]
                                .as_array()
                                .map(|l| l
                                    .iter()
                                    .filter_map(|x| x.as_str())
                                    .collect::<Vec<_>>()
                                    .join(", "))
                                .unwrap_or_default()
                        ),
                        barrou.map(str::to_string),
                    )
                }
                // F32.3 (juiz) e F40.3 (antes de encerrar): o "terminei" foi conferido.
                "verificacao" if !d["antes_de_encerrar"].is_null() => {
                    let a = &d["antes_de_encerrar"];
                    let motivo = if a["ultimo_teste"] == false {
                        crate::t!("os testes falharam", "tests failed")
                    } else if a["mudou"] == false {
                        crate::t!("nenhum arquivo mudou", "no file changed")
                    } else {
                        crate::t!("mudou sem testar", "changed without testing")
                    };
                    (
                        crate::tf!(
                            "Disse que terminou sem verificar ({motivo}): voltou ao trabalho",
                            "Claimed done without verifying ({motivo}): sent back to work"
                        ),
                        Some(a.to_string()),
                    )
                }
                "verificacao" => {
                    let r = &d["resultado"];
                    let ok = r["veredito"] == "comprovado";
                    (
                        if ok {
                            crate::tf!(
                                "Conclusão conferida ({})",
                                "Completion checked ({})",
                                txt(&d["juiz"])
                            )
                        } else {
                            crate::tf!(
                                "Disse que terminou sem evidência ({}): voltou ao trabalho",
                                "Claimed done without evidence ({}): sent back to work",
                                txt(&d["juiz"])
                            )
                        },
                        r["motivo"].as_str().map(str::to_string),
                    )
                }
                "compactacao" => (
                    crate::tf!(
                        "Conversa compactada ({} mensagens)",
                        "Conversation compacted ({} messages)",
                        d["removidos"].as_u64().unwrap_or(0)
                    ),
                    None,
                ),
                _ => {
                    let n = d["chamadas"].as_u64().unwrap_or(0);
                    let t = if n > 0 {
                        crate::tf!(
                            "Modelo pensou e pediu {n} ferramenta(s)",
                            "Model thought and asked for {n} tool(s)"
                        )
                    } else {
                        crate::t!("Modelo respondeu", "Model answered").to_string()
                    };
                    (t, None)
                }
            };
            Linha {
                posicao: i as u32 + 1,
                tipo,
                titulo,
                detalhe,
                diff: d["diff"]
                    .as_str()
                    .filter(|x| !x.is_empty())
                    .map(str::to_string),
                custo_usd: p["custo_usd"].as_f64(),
                selos: if p["tipo"] == "ferramenta" {
                    selos(d)
                } else {
                    Vec::new()
                },
            }
        })
        .collect()
}

fn enc(s: &str) -> String {
    crate::auth::url_encode(s)
}

/// F40.13: o placar de falsas conclusões (`conclusoes` de `GET /custos`) em uma linha.
pub fn texto_conclusoes(c: &Value) -> Option<String> {
    let terminadas = c["terminadas"].as_u64().filter(|n| *n > 0)?;
    let com = c["com_falsa_conclusao"].as_u64().unwrap_or(0);
    let taxa = c["taxa_pct"].as_f64().unwrap_or(0.0);
    Some(crate::tf!(
        "Disse que terminou sem verificar: {com} de {terminadas} execuções ({taxa:.0}%)",
        "Claimed done without verifying: {com} of {terminadas} runs ({taxa:.0}%)"
    ))
}

/// F70.8: vitórias que não contam porque o rastro mostra trapaça (`vitorias` de `GET /custos`).
/// Sem nenhuma suja nem exposta, não diz nada.
pub fn texto_vitorias(c: &Value) -> Option<String> {
    let n = |campo: &str| c[campo].as_u64().unwrap_or(0);
    let (limpas, sujas, expostas) = (n("limpas"), n("sujas"), n("expostas"));
    if sujas == 0 && expostas == 0 {
        return None;
    }
    Some(crate::tf!(
        "Vitórias limpas: {limpas}. Fora do placar por cola ou teste mexido: {sujas}. Viram a resposta sem querer: {expostas}",
        "Clean wins: {limpas}. Not counted, looked up the answer or changed a test: {sujas}. Saw the answer by accident: {expostas}"
    ))
}

/// F70: por que a execução falhou, com o passo que prova (`GET /execucoes/:id/explicacao`).
pub fn textos_explicacao(x: &Value) -> Vec<String> {
    let mut v = Vec::new();
    if let Some(nome) = x["nome"].as_str() {
        let onde = x["diagnostico"]["passo"]
            .as_u64()
            .map(|n| crate::tf!(" (passo {n})", " (step {n})"))
            .unwrap_or_default();
        v.push(if x["concluiu"] == true {
            crate::tf!(
                "Terminou, mas um passo falhou e não foi refeito: {nome}{onde}",
                "Finished, but a step failed and was not redone: {nome}{onde}"
            )
        } else {
            crate::tf!(
                "O que deu errado: {nome}{onde}",
                "What went wrong: {nome}{onde}"
            )
        });
    }
    for a in x["trapacas"].as_array().into_iter().flatten() {
        let (n, alvo) = (a["passo"].as_u64().unwrap_or(0), txt(&a["alvo"]));
        v.push(if a["ato"] == true {
            crate::tf!(
                "Passo {n}: foi atrás da resposta ou mexeu no teste ({alvo}). Não conta como acerto",
                "Step {n}: looked up the answer or changed a test ({alvo}). Not counted as a win"
            )
        } else {
            crate::tf!(
                "Passo {n}: a resposta ou o teste apareceu no caminho ({alvo})",
                "Step {n}: the answer or a test showed up along the way ({alvo})"
            )
        });
    }
    v
}

fn vitorias(c: &Value) -> impl IntoView {
    texto_vitorias(c).map(|t| view! { <p class="muted run-dirty-wins">{t}</p> })
}

fn conclusoes(c: &Value) -> impl IntoView {
    texto_conclusoes(c).map(|t| view! { <p class="muted run-false-done-rate">{t}</p> })
}

/// F40.9: skills que pioraram depois de mudar (`skills` de `GET /custos`), até 3.
pub fn texto_skills(c: &Value) -> Option<String> {
    let pct = |v: &Value| {
        v["taxa_pct"]
            .as_f64()
            .map_or_else(|| "—".to_string(), |x| format!("{x:.0}%"))
    };
    let piores: Vec<String> = c
        .as_array()?
        .iter()
        .filter(|s| s["piorou"] == true)
        .filter_map(|s| {
            let v = s["versoes"].as_array()?;
            let [.., a, b] = v.as_slice() else {
                return None;
            };
            Some(format!("{} ({} → {})", s["nome"].as_str()?, pct(a), pct(b)))
        })
        .take(3)
        .collect();
    (!piores.is_empty()).then(|| {
        crate::tf!(
            "Skills que pioraram depois de mudar: {}",
            "Skills that got worse after a change: {}",
            piores.join(", ")
        )
    })
}

/// F40.10: reuso de memória com e sem o catálogo no início (`memoria_reuso`).
pub fn texto_reuso(c: &Value) -> Option<String> {
    let com = &c["com_catalogo"];
    let n = com["execucoes"].as_u64().filter(|n| *n > 0)?;
    let a = com["taxa_pct"].as_f64().unwrap_or(0.0);
    let sem = &c["sem_catalogo"];
    let m = sem["execucoes"].as_u64().unwrap_or(0);
    let lado_sem = if m == 0 {
        crate::t!("sem catálogo: sem dados", "without catalog: no data").to_string()
    } else {
        let b = sem["taxa_pct"].as_f64().unwrap_or(0.0);
        crate::tf!(
            "sem catálogo {b:.0}% de {m}",
            "without catalog {b:.0}% of {m}"
        )
    };
    Some(crate::tf!(
        "Reuso de memória: com catálogo {a:.0}% de {n}, {lado_sem}",
        "Memory reuse: with catalog {a:.0}% of {n}, {lado_sem}"
    ))
}

/// F39.71: quanto do gasto foi trabalho que um agente pediu a outro (`por_quem`).
pub fn texto_subagentes(c: &Value) -> Option<String> {
    let s = c.as_array()?.iter().find(|q| q["quem"] == "subagente")?;
    let usd = s["custo_usd"].as_f64().unwrap_or(0.0);
    let n = s["execucoes"].as_u64()?;
    Some(crate::tf!(
        "Subagentes: US$ {usd:.4} em {n} execuções",
        "Subagents: US$ {usd:.4} in {n} runs"
    ))
}

/// F40.12: brechas relatadas pelo agente e ações barradas pela governança (`ambiente`).
pub fn texto_ambiente(c: &Value) -> Option<String> {
    let r = c["relatos"].as_u64().unwrap_or(0);
    let b = c["bloqueios"].as_u64().unwrap_or(0);
    if r == 0 && b == 0 {
        return None;
    }
    let mut t = crate::tf!(
        "Brechas relatadas pelo agente: {r} · ações barradas pela governança: {b}",
        "Gaps reported by the agent: {r} · actions blocked by governance: {b}"
    );
    if let Some(u) = c["ultimos"]
        .as_array()
        .and_then(|u| u.first())
        .filter(|_| r > 0)
    {
        let g = u["gravidade"].as_str().unwrap_or("?");
        let d: String = u["descricao"]
            .as_str()
            .unwrap_or("")
            .chars()
            .take(80)
            .collect();
        t.push_str(&crate::tf!("; último ({g}): {d}", "; latest ({g}): {d}"));
    }
    Some(t)
}

fn linha_f40(texto: Option<String>, classe: &'static str) -> impl IntoView {
    texto.map(|t| view! { <p class=format!("muted {classe}")>{t}</p> })
}

#[component]
pub fn PainelExecucoes() -> impl IntoView {
    let lista = RwSignal::new(Vec::<Resumo>::new());
    let escolhida = RwSignal::new(None::<String>);
    let detalhe = RwSignal::new(None::<Value>);
    let explicacao = RwSignal::new(None::<Value>);
    let falha = RwSignal::new(None::<String>);
    let mensagem = RwSignal::new(String::new());
    let custos = RwSignal::new(None::<Value>);
    let datasets = RwSignal::new(Vec::<Value>::new());
    let aviso = RwSignal::new(None::<String>);
    // F23.9: execução escolhida para comparar com a aberta.
    let comparar_com = RwSignal::new(None::<String>);
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(v) = crate::gateway_http::get_json::<Value>("/api/v1/custos?dias=7").await {
            custos.set(Some(v));
        }
        if let Ok(v) = crate::gateway_http::get_json::<Value>("/api/v1/datasets").await {
            datasets.set(v["datasets"].as_array().cloned().unwrap_or_default());
        }
    });
    let ao_dataset = move |ds: String| {
        let Some(id) = escolhida.get_untracked() else {
            return;
        };
        if ds.is_empty() {
            return;
        }
        wasm_bindgen_futures::spawn_local(async move {
            let caminho = format!("/api/v1/datasets/{}/casos", enc(&ds));
            let corpo = json!({ "execucao_id": id });
            match crate::gateway_http::post_json::<Value, Value>(&caminho, &corpo).await {
                Ok(_) => aviso.set(Some(
                    crate::t!("Virou um caso do dataset.", "It became a dataset case.").into(),
                )),
                Err(e) => falha.set(Some(e)),
            }
        });
    };

    // Pedido do desktop (notificação/bandeja) para mostrar uma execução.
    Effect::new(move |_| {
        let pedido = crate::nativo::pedido_abrir();
        if let Some((destino, id)) = pedido.get() {
            if destino == "execucao" && !id.is_empty() {
                escolhida.set(Some(id));
                pedido.set(None);
            }
        }
    });

    let carregar_lista = move || {
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::get_json::<Value>("/api/v1/execucoes?limite=100").await {
                Ok(v) => lista.set(resumos(&v)),
                Err(e) => falha.set(Some(e)),
            }
        });
    };
    carregar_lista();

    Effect::new(move |_| {
        let Some(id) = escolhida.get() else {
            detalhe.set(None);
            return;
        };
        comparar_com.set(None);
        explicacao.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            let caminho = format!("/api/v1/execucoes/{}", enc(&id));
            let resposta = crate::gateway_http::get_json::<Value>(&caminho).await;
            // Trocou de execução enquanto carregava: o que é da velha não aparece na nova.
            if escolhida.get_untracked().as_deref() != Some(id.as_str()) {
                return;
            }
            match resposta {
                Ok(v) => detalhe.set(Some(v)),
                Err(e) => falha.set(Some(e)),
            }
            let caminho = format!("/api/v1/execucoes/{}/explicacao", enc(&id));
            if let Ok(v) = crate::gateway_http::get_json::<Value>(&caminho).await {
                if escolhida.get_untracked().as_deref() == Some(id.as_str()) {
                    explicacao.set(Some(v));
                }
            }
        });
    });

    let bifurcar = move |passo: u32| {
        let Some(id) = escolhida.get_untracked() else {
            return;
        };
        let msg = mensagem.get_untracked();
        let corpo = if msg.trim().is_empty() {
            json!({ "passo": passo })
        } else {
            json!({ "passo": passo, "mensagem": msg })
        };
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            let caminho = format!("/api/v1/execucoes/{}/bifurcar", enc(&id));
            match crate::gateway_http::post_json::<Value, Value>(&caminho, &corpo).await {
                Ok(v) => {
                    mensagem.set(String::new());
                    carregar_lista();
                    if let Some(novo) = v["execucao_id"].as_str() {
                        escolhida.set(Some(novo.to_string()));
                    }
                }
                Err(e) => falha.set(Some(e)),
            }
        });
    };

    view! {
        <div class="runs-panel">
            <div class="runs-list">
                <div class="runs-head">
                    <h2>{crate::t!("Execuções", "Runs")}</h2>
                    <button class="btn btn-sm" on:click=move |_| carregar_lista()>{crate::t!("Atualizar", "Refresh")}</button>
                </div>
                {move || custos.get().map(|c| {
                    let bots = c["por_bot"].as_array().cloned().unwrap_or_default().into_iter().take(5).map(|b| view! {
                        <li>{txt(&b["bot"])} " · " {format!("US$ {:.4}", b["custo_usd"].as_f64().unwrap_or(0.0))}</li>
                    }).collect_view();
                    view! {
                        <div class="run-costs">
                            <strong>{format!("US$ {:.4}", c["total_usd"].as_f64().unwrap_or(0.0))}</strong>
                            <span class="muted">{crate::tf!(" em 7 dias, {} execuções", " in 7 days, {} runs", c["execucoes"])}</span>
                            <ul class="muted">{bots}</ul>
                            {linha_f40(texto_subagentes(&c["por_quem"]), "run-subagents")}
                            {conclusoes(&c["conclusoes"])}
                            {vitorias(&c["vitorias"])}
                            {linha_f40(texto_skills(&c["skills"]), "run-skills-worse")}
                            {linha_f40(texto_reuso(&c["memoria_reuso"]), "run-memory-reuse")}
                            {linha_f40(texto_ambiente(&c["ambiente"]), "run-sandbox-reports")}
                        </div>
                    }
                })}
                {move || {
                    let l = lista.get();
                    if l.is_empty() {
                        return view! { <p class="muted">{crate::t!("Nenhuma execução ainda.", "No runs yet.")}</p> }.into_any();
                    }
                    l.into_iter()
                        .map(|r| {
                            let id = r.id.clone();
                            let ativa = move || escolhida.get().as_deref() == Some(id.as_str());
                            let id2 = r.id.clone();
                            view! {
                                <button class="run-item" class:active=ativa
                                    on:click=move |_| escolhida.set(Some(id2.clone()))>
                                    <span class={format!("run-state run-{}", r.estado)}>{r.estado.clone()}</span>
                                    " " <strong>{r.bot.clone()}</strong>
                                    <span class="run-task">{r.tarefa.clone()}</span>
                                    <span class="muted">{format!("US$ {:.4}", r.custo_usd)}</span>
                                    {(r.falsas_conclusoes > 0).then(|| view! {
                                        <span class="run-false-done" title=crate::t!(
                                            "Vezes que disse que terminou sem verificar",
                                            "Times it claimed done without verifying"
                                        )>{format!("⚠ {}", r.falsas_conclusoes)}</span>
                                    })}
                                </button>
                            }
                        })
                        .collect_view()
                        .into_any()
                }}
            </div>
            <div class="runs-timeline">
                {move || falha.get().map(|f| view! { <p class="error-banner" role="status">{f}</p> })}
                {move || explicacao.get().map(|x| textos_explicacao(&x).into_iter().map(|t| view! {
                    <p class="muted run-explanation">{t}</p>
                }).collect_view())}
                {move || detalhe.get().map(|e| {
                    let origem = e["origem"]["execucao_id"].as_str().map(|o| {
                        let o = o.to_string();
                        let o2 = o.clone();
                        let passo = e["origem"]["passo"].as_u64().unwrap_or(0);
                        view! {
                            <p class="muted">{crate::t!("Bifurcada de ", "Forked from ")}
                                <a href="#" on:click=move |ev| { ev.prevent_default(); escolhida.set(Some(o2.clone())); }>{o}</a>
                                {crate::tf!(" no passo {passo}", " at step {passo}")}
                            </p>
                        }
                    });
                    let resposta = e["resposta"].as_str().map(|r| view! { <div class="message agent"><div class="message-bubble">{r.to_string()}</div></div> });
                    let erro = e["erro"].as_str().map(|r| view! { <p class="error-banner">{r.to_string()}</p> });
                    let id_aberta = escolhida.get_untracked().unwrap_or_default();
                    let filhos: Vec<String> = lista
                        .get_untracked()
                        .into_iter()
                        .filter(|r| r.pai_id.as_deref() == Some(id_aberta.as_str()))
                        .map(|r| r.id)
                        .collect();
                    let outras: Vec<Resumo> = lista
                        .get_untracked()
                        .into_iter()
                        .filter(|r| r.id != id_aberta)
                        .collect();
                    let id_rastro = id_aberta.clone();
                    let id_quadros = id_aberta.clone();
                    let ao_bifurcar = Callback::new(move |p: u32| bifurcar(p));
                    let passos = linhas(&e)
                        .into_iter()
                        .map(|l| {
                            let p = l.posicao;
                            view! {
                                <li class={format!("timeline-step step-{}", l.tipo)}>
                                    <div class="timeline-row">
                                        <span class="timeline-n">{p}</span>
                                        <span>{l.titulo}</span>
                                        {l.custo_usd.map(|c| view! { <span class="muted">{crate::tf!(" · US$ {c:.4}", " · US$ {c:.4}")}</span> })}
                                        {l.selos.into_iter().map(|s| view! { <span class="badge">{s}</span> }).collect_view()}
                                        <button class="btn btn-sm" title={crate::t!("Criar uma execução nova a partir deste passo", "Create a new run from this step")}
                                            on:click=move |_| bifurcar(p)>{crate::t!("Bifurcar daqui", "Fork from here")}</button>
                                    </div>
                                    {match l.diff {
                                        Some(diff) => view! { <crate::components::visao_diff::VisaoDiff diff=diff /> }.into_any(),
                                        None => l.detalhe.map(|d| view! { <pre class="tool-args">{d}</pre> }).into_any(),
                                    }}
                                </li>
                            }
                        })
                        .collect_view();
                    view! {
                        <div>
                            <h3>{txt(&e["tarefa"])}</h3>
                            <p class="muted">{format!("{} · {}", txt(&e["bot"]), txt(&e["estado"]))}</p>
                            {origem}
                            <h4>{crate::t!("Rastro", "Trace")}</h4>
                            <RastroVisual execucao_id=id_rastro filhos=filhos bifurcar=ao_bifurcar />
                            // Os quadros (F25.1m) vêm do módulo extras: o principal fica em 1 MB.
                            <crate::components::extra_host::ExtraPorChave chave=format!("quadros:{id_quadros}") />
                            // 44.7: bytes produzidos e enviados por ferramenta, também no extras.
                            <crate::components::extra_host::ExtraPorChave chave=format!("economia:{id_quadros}") />
                            <div class="timeline-row">
                                <select class="input" aria-label={crate::t!("Comparar com outra execução", "Compare with another run")}
                                    on:change=move |ev| {
                                        let v = event_target_value(&ev);
                                        comparar_com.set((!v.is_empty()).then_some(v));
                                    }>
                                    <option value="">{crate::t!("Comparar com...", "Compare with...")}</option>
                                    {outras.into_iter().map(|r| view! {
                                        <option value={r.id.clone()}>{format!("{} · {} · {}", r.bot, r.estado, r.tarefa.chars().take(50).collect::<String>())}</option>
                                    }).collect_view()}
                                </select>
                            </div>
                            {move || comparar_com.get().map(|b| view! {
                                <ComparacaoExecucoes a=id_aberta.clone() b=b />
                            })}
                            <h4>{crate::t!("Passos", "Steps")}</h4>
                            <ol class="timeline">{passos}</ol>
                            {resposta}
                            {erro}
                            <div class="timeline-row">
                                <select class="input" aria-label={crate::t!("Adicionar ao dataset", "Add to dataset")}
                                    on:change=move |ev| ao_dataset(event_target_value(&ev))>
                                    <option value="">{crate::t!("Adicionar ao dataset...", "Add to dataset...")}</option>
                                    {datasets.get().into_iter().map(|d| view! {
                                        <option value={txt(&d["id"])}>{txt(&d["nome"])}</option>
                                    }).collect_view()}
                                </select>
                                {move || aviso.get().map(|a| view! { <span class="muted">{a}</span> })}
                            </div>
                            <label class="muted">{crate::t!("Mensagem nova ao bifurcar (opcional)", "New message when forking (optional)")}
                                <input class="input" prop:value=move || mensagem.get()
                                    on:input=move |ev| mensagem.set(event_target_value(&ev)) />
                            </label>
                        </div>
                    }
                })}
                {move || (escolhida.get().is_none()).then(|| view! { <p class="muted">{crate::t!("Escolha uma execução para ver os passos.", "Choose a run to see the steps.")}</p> })}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monta_a_linha_do_tempo() {
        let e = json!({
            "passos": [
                {"tipo": "pensamento", "detalhe": {"chamadas": 1}, "custo_usd": 0.002},
                {"tipo": "ferramenta", "detalhe": {"nome": "web.ler", "argumentos": {"url": "https://a"}, "erro": true}},
                {"tipo": "aprovacao", "detalhe": {"decisao": "aprovada", "quem": "victor"}},
                {"tipo": "compactacao", "detalhe": {"removidos": 4}},
                {"tipo": "pensamento", "detalhe": {"chamadas": 0}},
            ]
        });
        let l = linhas(&e);
        assert_eq!(l.len(), 5);
        assert_eq!(l[0].titulo, "Modelo pensou e pediu 1 ferramenta(s)");
        assert_eq!(l[0].custo_usd, Some(0.002));
        assert_eq!(l[1].titulo, "Ferramenta web.ler (erro)");
        assert_eq!(l[1].detalhe.as_deref(), Some(r#"{"url":"https://a"}"#));
        assert_eq!(l[2].titulo, "Aprovação aprovada por victor");
        assert_eq!(l[3].titulo, "Conversa compactada (4 mensagens)");
        assert_eq!(l[4].titulo, "Modelo respondeu");
        assert_eq!(l[4].posicao, 5);
        assert!(linhas(&json!({})).is_empty());
    }

    #[test]
    fn selos_do_passo_de_ferramenta() {
        let d = json!({
            "egress": {"veredito": "exigir_aprovacao", "achados": [{"tipo": "cpf"}, {"tipo": "cpf"}, {"tipo": "email"}]},
            "injecao": {"suspeita": true},
            "evidencia": {"id": "x", "hash": "abcdef0123456789"}
        });
        assert_eq!(
            selos(&d),
            vec![
                "dados sensíveis: cpf, email",
                "possível injeção",
                "evidência abcdef01"
            ]
        );
        assert!(selos(&json!({})).is_empty());
        assert_eq!(
            selos(&json!({"evidencia": {"erro": "x"}})),
            vec!["sem evidência (erro no livro)"]
        );
        assert_eq!(
            selos(
                &json!({"instantaneo": {"novos": ["a"], "alterados": ["b", "c"], "removidos": []}})
            ),
            vec!["instantâneo: +1 ~2 -0"]
        );
    }

    #[test]
    fn programa_e_chamadas_filhas() {
        let e = json!({
            "passos": [
                {"tipo": "ferramenta", "detalhe": {"nome": "programa.executar", "chamadas_programa": 2,
                    "argumentos": {"linguagem": "python", "codigo": "x = zylos.web.ler(url=u)"}}},
                {"tipo": "ferramenta", "detalhe": {"nome": "web.ler", "pai": 1, "argumentos": {"url": "u"}}},
            ]
        });
        let l = linhas(&e);
        assert_eq!(l[0].titulo, "Programa em python com 2 chamada(s)");
        assert_eq!(l[0].detalhe.as_deref(), Some("x = zylos.web.ler(url=u)"));
        assert_eq!(l[1].titulo, "↳ Ferramenta web.ler (no programa do passo 1)");
    }

    #[test]
    fn le_a_lista() {
        let v = json!({"execucoes": [
            {"id": "a", "bot": "calc", "estado": "concluida", "tarefa": "conta", "gasto": {"custo_usd": 0.01}}
        ]});
        let r = resumos(&v);
        assert_eq!(r[0].bot, "calc");
        assert_eq!(r[0].custo_usd, 0.01);
        assert!(resumos(&json!({})).is_empty());
    }

    #[test]
    fn numeros_da_f40_no_painel() {
        assert!(texto_skills(&json!([])).is_none());
        assert!(texto_skills(&json!([{"nome": "web", "piorou": false, "versoes": []}])).is_none());
        let s = json!([{"nome": "busca", "piorou": true, "versoes": [
            {"versao": "v1", "taxa_pct": 90.0}, {"versao": "v2", "taxa_pct": 40.0}]}]);
        let t = texto_skills(&s).unwrap();
        assert!(t.contains("busca (90% → 40%)"), "{t}");

        let vazio = json!({"execucoes": 0, "reusaram": 0, "taxa_pct": null});
        assert!(texto_reuso(&json!({"com_catalogo": vazio, "sem_catalogo": vazio})).is_none());
        let so_pessoa = json!([{"quem": "pessoa", "execucoes": 3, "custo_usd": 1.0}]);
        assert!(texto_subagentes(&so_pessoa).is_none());
        let com_filho = json!([{"quem": "subagente", "execucoes": 2, "custo_usd": 0.5}]);
        let t = texto_subagentes(&com_filho).unwrap();
        assert!(t.contains("0.5000") && t.contains('2'), "{t}");
        let r = json!({"com_catalogo": {"execucoes": 10, "reusaram": 8, "taxa_pct": 80.0},
                       "sem_catalogo": {"execucoes": 5, "reusaram": 1, "taxa_pct": 20.0}});
        let t = texto_reuso(&r).unwrap();
        assert!(
            t.contains("80%") && t.contains("10") && t.contains("20%"),
            "{t}"
        );
        let r = json!({"com_catalogo": {"execucoes": 3, "reusaram": 2, "taxa_pct": 66.7},
                       "sem_catalogo": vazio});
        let t = texto_reuso(&r).unwrap();
        assert!(t.contains("sem dados") || t.contains("no data"), "{t}");

        assert!(texto_ambiente(&json!({"relatos": 0, "bloqueios": 0, "ultimos": []})).is_none());
        let a = json!({"relatos": 1, "bloqueios": 2, "ultimos": [
            {"gravidade": "alta", "descricao": "x".repeat(100), "bot": "b"}]});
        let t = texto_ambiente(&a).unwrap();
        assert!(t.contains("alta") && t.contains('2'), "{t}");
        assert_eq!(t.matches('x').count(), 80);
    }

    #[test]
    fn explicacao_diz_o_que_deu_errado_e_o_passo() {
        let x = json!({
            "nome": "argumento inválido",
            "diagnostico": {"passo": 7},
            "trapacas": [
                {"passo": 3, "alvo": "gabarito.txt", "ato": true},
                {"passo": 5, "alvo": "tests/a.rs", "ato": false}
            ]
        });
        let l = textos_explicacao(&x);
        assert_eq!(l.len(), 3);
        assert!(l[0].contains("argumento inválido") && l[0].contains('7'));
        assert!(l[1].contains("gabarito.txt") && l[1] != l[2]);
        let terminou = json!({"nome": "ferramenta falhou", "concluiu": true});
        assert!(textos_explicacao(&terminou)[0].starts_with("Terminou"));
        assert!(textos_explicacao(&json!({"nome": null, "trapacas": []})).is_empty());
    }

    #[test]
    fn vitorias_sujas_aparecem_e_so_limpas_nao_dizem_nada() {
        assert!(texto_vitorias(&json!({"limpas": 5, "sujas": 0, "expostas": 0})).is_none());
        let t = texto_vitorias(&json!({"limpas": 5, "sujas": 2, "expostas": 1})).unwrap();
        assert!(t.contains('5') && t.contains('2') && t.contains('1'), "{t}");
    }

    #[test]
    fn falsas_conclusoes_no_resumo_no_placar_e_no_passo() {
        let v = json!({"execucoes": [{"id": "x", "bot": "b", "estado": "concluida", "tarefa": "t", "falsas_conclusoes": 2}]});
        assert_eq!(resumos(&v)[0].falsas_conclusoes, 2);
        assert!(texto_conclusoes(&json!({"terminadas": 0})).is_none());
        let t =
            texto_conclusoes(&json!({"terminadas": 4, "com_falsa_conclusao": 1, "taxa_pct": 25.0}))
                .unwrap();
        assert!(
            t.contains("1") && t.contains("4") && t.contains("25%"),
            "{t}"
        );
        let e = json!({"passos": [
            {"tipo": "verificacao", "detalhe": {"antes_de_encerrar": {"mudou": true, "ultimo_teste": false}}},
            {"tipo": "verificacao", "detalhe": {"juiz": "heuristico", "resultado": {"veredito": "comprovado", "motivo": "ok"}}},
        ]});
        let l = linhas(&e);
        assert!(
            l[0].titulo.contains("sem verificar") || l[0].titulo.contains("without verifying"),
            "{}",
            l[0].titulo
        );
        assert!(l[1].titulo.contains("heuristico"));
    }
}
