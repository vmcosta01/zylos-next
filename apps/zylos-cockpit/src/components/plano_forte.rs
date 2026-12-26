//! Plano feito por um bot forte e executado por um barato (F34.22), em quatro passos.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::Value;

use crate::gateway_http::{get_json_detalhado, post_json_detalhado};

/// Tela do plano feito por um modelo forte e executado por um barato (F34.22).
/// O gateway não guarda estado: a árvore, a rodada e o plano ficam aqui,
/// como `serde_json::Value`, e voltam sem mexer.
#[component]
pub fn PlanoForte() -> impl IntoView {
    let bots = RwSignal::new(Vec::<crate::components::chat_panel::BotEntry>::new());
    let objetivo = RwSignal::new(String::new());
    let contexto = RwSignal::new(String::new());
    let bot_forte = RwSignal::new(String::new());
    let bot_barato = RwSignal::new(String::new());
    let arvore = RwSignal::new(None::<Value>);
    let rodada = RwSignal::new(None::<Value>);
    let texto_rodada = RwSignal::new(String::new());
    let resposta = RwSignal::new(String::new());
    let plano = RwSignal::new(None::<Value>);
    let problemas = RwSignal::new(Vec::<String>::new());
    let markdown = RwSignal::new(String::new());
    let resultado = RwSignal::new(None::<Resultado>);
    let previsao = RwSignal::new(None::<Previsao>);
    let erro = RwSignal::new(None::<String>);
    let ocupado = RwSignal::new(false);

    // Fechar a tela no meio do pedido derruba os sinais: depois do `await`, só `try_`.
    leptos::task::spawn_local(async move {
        match crate::components::chat_panel::fetch_bots().await {
            Ok(lista) => {
                bots.try_set(lista);
            }
            Err(e) => {
                erro.try_set(Some(e));
            }
        }
    });

    // Com a árvore toda decidida, o bot forte escreve o plano.
    let pedir_plano = move |pedido: Pedido, decidida: Value| async move {
        let corpo = serde_json::json!({
            "bot_forte": pedido.bot_forte,
            "objetivo": pedido.objetivo,
            "contexto": pedido.contexto,
            "arvore": decidida,
        });
        match post_json_detalhado::<_, Value>("/api/v1/planos/plano", &corpo).await {
            Ok(p) => {
                problemas.try_set(ler_lista(p.get("problemas")));
                markdown.try_set(texto_de(&p, "markdown"));
                plano.try_set(preenchido(&p, "plano"));
            }
            Err(e) => {
                erro.try_set(Some(e));
            }
        }
    };
    // A volta da árvore: mostra a próxima rodada ou, sem mais perguntas, pede o plano.
    let seguir = move |pedido: Pedido, volta: Value| async move {
        let proxima = preenchido(&volta, "rodada");
        let decidida = proxima.is_none();
        let nova = preenchido(&volta, "arvore").unwrap_or_default();
        arvore.try_set(Some(nova.clone()));
        rodada.try_set(proxima);
        texto_rodada.try_set(texto_de(&volta, "texto"));
        resposta.try_set(String::new());
        if decidida {
            pedir_plano(pedido, nova).await;
        }
    };
    let pedido = move || Pedido {
        bot_forte: bot_forte.get_untracked(),
        objetivo: objetivo.get_untracked().trim().to_string(),
        contexto: contexto.get_untracked().trim().to_string(),
    };

    // Passo 1: monta a árvore e a primeira rodada de perguntas.
    let comecar = move |_| {
        let p = pedido();
        if p.objetivo.is_empty() || p.bot_forte.is_empty() {
            let m = crate::t!(
                "Diga o objetivo e escolha o bot forte.",
                "Say the goal and choose the strong bot."
            );
            return erro.set(Some(m.to_string()));
        }
        ocupado.set(true);
        erro.set(None);
        rodada.set(None);
        plano.set(None);
        previsao.set(None);
        resultado.set(None);
        leptos::task::spawn_local(async move {
            let corpo = serde_json::json!({
                "bot_forte": p.bot_forte,
                "objetivo": p.objetivo,
                "contexto": p.contexto,
            });
            match post_json_detalhado::<_, Value>("/api/v1/planos/arvore", &corpo).await {
                Ok(volta) => seguir(p, volta).await,
                Err(e) => {
                    erro.try_set(Some(e));
                }
            }
            ocupado.try_set(false);
        });
    };

    // Passo 2: aplica as respostas e avança a rodada.
    let responder = move |_| {
        let (Some(a), Some(r)) = (arvore.get_untracked(), rodada.get_untracked()) else {
            return;
        };
        let p = pedido();
        let corpo = serde_json::json!({
            "arvore": a,
            "rodada": r,
            "texto": resposta.get_untracked(),
        });
        ocupado.set(true);
        erro.set(None);
        leptos::task::spawn_local(async move {
            match post_json_detalhado::<_, Value>("/api/v1/planos/responder", &corpo).await {
                Ok(volta) => {
                    let erros = ler_lista(volta.get("erros"));
                    seguir(p, volta).await;
                    if !erros.is_empty() {
                        erro.try_set(Some(erros.join("; ")));
                    }
                }
                Err(e) => {
                    erro.try_set(Some(e));
                }
            }
            ocupado.try_set(false);
        });
    };

    // Passo 3: antes de executar, mostra quanto o bot que executa costuma levar.
    let ver_previsao = move |_| {
        let bot = bot_barato.get_untracked();
        let tarefa = objetivo.get_untracked();
        if bot.is_empty() || tarefa.trim().is_empty() {
            return;
        }
        ocupado.set(true);
        erro.set(None);
        leptos::task::spawn_local(async move {
            let caminho = format!(
                "/api/v1/execucoes/previsao?bot={}&tarefa={}",
                crate::auth::url_encode(&bot),
                crate::auth::url_encode(&tarefa)
            );
            match get_json_detalhado::<Previsao>(&caminho).await {
                Ok(p) => {
                    previsao.try_set(Some(p));
                }
                Err(e) => {
                    erro.try_set(Some(e));
                }
            }
            ocupado.try_set(false);
        });
    };

    // Passo 4: executa o plano pelo bot barato e revisa com o bot forte.
    let executar = move |_| {
        let (algum_plano, bot_b, bot_f) = (
            plano.get_untracked(),
            bot_barato.get_untracked(),
            bot_forte.get_untracked(),
        );
        let Some(p) = algum_plano else { return };
        if bot_b.is_empty() || bot_f.is_empty() || bot_b == bot_f {
            erro.set(Some(
                crate::t!(
                    "O bot que executa tem de ser diferente do bot forte.",
                    "The executing bot must differ from the strong bot."
                )
                .to_string(),
            ));
            return;
        }
        ocupado.set(true);
        erro.set(None);
        leptos::task::spawn_local(async move {
            let corpo = serde_json::json!({
                "bot_barato": bot_b,
                "bot_forte": bot_f,
                "plano": p,
            });
            match post_json_detalhado::<_, Value>("/api/v1/planos/executar", &corpo).await {
                Ok(r) => {
                    resultado.try_set(Some(Resultado {
                        aprovado: r.get("aprovado").and_then(Value::as_bool).unwrap_or(false),
                        faltas: ler_lista(r.get("faltas")),
                        relato: texto_de(&r, "relato"),
                        custo_usd: r.get("custo_usd").and_then(Value::as_f64).unwrap_or(0.0),
                    }));
                }
                Err(e) => {
                    erro.try_set(Some(e));
                }
            }
            ocupado.try_set(false);
        });
    };

    // Começar de novo: limpa tudo e volta ao passo 1.
    let recomecar = move |_| {
        objetivo.set(String::new());
        contexto.set(String::new());
        bot_forte.set(String::new());
        bot_barato.set(String::new());
        arvore.set(None);
        rodada.set(None);
        texto_rodada.set(String::new());
        resposta.set(String::new());
        plano.set(None);
        problemas.set(Vec::new());
        markdown.set(String::new());
        resultado.set(None);
        previsao.set(None);
        erro.set(None);
    };

    view! {
        <section class="pref-secao pref-corpo" data-teste="plano-forte">
            <h2>{crate::t!("Planejar com um bot forte, executar com um barato", "Plan with a strong bot, run with a cheap one")}</h2>
            <p class="muted">
                {crate::t!(
                    "Um bot forte faz o plano e um bot barato o executa. Você só responde as perguntas.",
                    "A strong bot makes the plan and a cheap bot runs it. You just answer the questions."
                )}
            </p>
            {move || erro.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}

            // Passo 1: objetivo, contexto e os dois bots.
            <div class="pref-corpo" data-teste="passo-1">
                <label>
                    {crate::t!("Objetivo", "Goal")}
                    <input class="input" data-teste="objetivo" prop:value=move || objetivo.get()
                        on:input=move |ev| objetivo.set(event_target_value(&ev)) />
                </label>
                <label>
                    {crate::t!("Contexto (opcional)", "Context (optional)")}
                    <input class="input" data-teste="contexto" prop:value=move || contexto.get()
                        on:input=move |ev| contexto.set(event_target_value(&ev)) />
                </label>
                <label>
                    {crate::t!("Bot forte", "Strong bot")}
                    <select class="input" data-teste="bot-forte" prop:value=move || bot_forte.get()
                        on:change=move |ev| bot_forte.set(event_target_value(&ev))>
                        <option value="">{crate::t!("Escolha…", "Choose…")}</option>
                        {move || bots.get().into_iter().map(|b| {
                            let nome = b.name.clone();
                            view! { <option value={nome.clone()}>{b.display_name}</option> }
                        }).collect::<Vec<_>>()}
                    </select>
                </label>
                <label>
                    {crate::t!("Bot que executa", "Executing bot")}
                    <select class="input" data-teste="bot-barato" prop:value=move || bot_barato.get()
                        on:change=move |ev| bot_barato.set(event_target_value(&ev))>
                        <option value="">{crate::t!("Escolha…", "Choose…")}</option>
                        {move || bots.get().into_iter().map(|b| {
                            let nome = b.name.clone();
                            view! { <option value={nome.clone()}>{b.display_name}</option> }
                        }).collect::<Vec<_>>()}
                    </select>
                </label>
                <button class="btn" data-teste="comecar" on:click=comecar disabled=move || ocupado.get()>
                    {crate::t!("Começar", "Start")}
                </button>
            </div>

            {move || ocupado.get().then(|| view! {
                <p class="muted" role="status">{crate::t!("Trabalhando… pode levar alguns minutos.", "Working… it may take a few minutes.")}</p>
            })}

            // Passo 2: rodadas de perguntas.
            {move || (rodada.get().is_some()).then(|| view! {
                <div class="pref-corpo" data-teste="passo-2">
                    <p>{crate::t!("Responda as perguntas. Escreva \"sim\" para aceitar as recomendações.", "Answer the questions. Write \"sim\" to accept the recommendations.")}</p>
                    <p data-teste="texto-rodada" style="white-space:pre-wrap">{move || texto_rodada.get()}</p>
                    <textarea class="input" data-teste="resposta" rows="4" prop:value=move || resposta.get()
                        on:input=move |ev| resposta.set(event_target_value(&ev)) />
                    <button class="btn" data-teste="responder" on:click=responder disabled=move || ocupado.get() || resposta.with(|r| r.trim().is_empty())>
                        {crate::t!("Responder", "Answer")}
                    </button>
                </div>
            })}

            // Passo 3: o plano em Markdown, com os problemas, se houver.
            {move || plano.get().map(|_| view! {
                <div class="pref-corpo" data-teste="passo-3">
                    <h3>{crate::t!("O plano", "The plan")}</h3>
                    <pre data-teste="plano-markdown" style="white-space:pre-wrap">{move || markdown.get()}</pre>
                    {move || (!problemas.get().is_empty()).then(|| view! {
                        <p class="error-banner" role="alert" data-teste="problemas">
                            {crate::t!("Problemas achados: ", "Problems found: ")}
                            {move || problemas.get().join("; ")}
                        </p>
                    })}
                    <button class="btn" data-teste="ver-previsao" on:click=ver_previsao disabled=move || ocupado.get()>
                        {crate::t!("Ver quanto costuma levar", "See how long it usually takes")}
                    </button>
                    {move || previsao.get().map(|p| view! {
                        <p data-teste="previsao">{p.frase}</p>
                    })}
                    <button class="btn" data-teste="executar" on:click=executar disabled=move || ocupado.get() || problemas.with(|p| !p.is_empty())>
                        {crate::t!("Executar", "Run")}
                    </button>
                </div>
            })}

            // Passo 4: resultado.
            {move || resultado.get().map(|r| view! {
                <div class="pref-corpo" data-teste="passo-4">
                    <p data-teste="aprovado">
                        {if r.aprovado {
                            crate::t!("Aprovado", "Approved")
                        } else {
                            crate::t!("Não aprovado", "Not approved")
                        }}
                    </p>
                    {(!r.faltas.is_empty()).then(|| view! {
                        <p data-teste="faltas">{r.faltas.join("; ")}</p>
                    })}
                    <p data-teste="relato" style="white-space:pre-wrap">{r.relato}</p>
                    <p data-teste="custo">{crate::tf!("Custo: ${:.4}", "Cost: ${:.4}", r.custo_usd)}</p>
                </div>
            })}

            <button class="btn btn-sm" data-teste="recomecar" on:click=recomecar disabled=move || ocupado.get()>
                {crate::t!("Começar de novo", "Start over")}
            </button>
        </section>
    }
}

#[derive(Clone, Deserialize)]
struct Previsao {
    #[serde(default)]
    frase: String,
}

#[derive(Clone)]
struct Resultado {
    aprovado: bool,
    faltas: Vec<String>,
    relato: String,
    custo_usd: f64,
}

/// O que a pessoa pediu no passo 1, levado inteiro pelas chamadas seguintes.
struct Pedido {
    bot_forte: String,
    objetivo: String,
    contexto: String,
}

/// O campo, se veio e não é `null`.
fn preenchido(v: &Value, campo: &str) -> Option<Value> {
    v.get(campo).filter(|x| !x.is_null()).cloned()
}

fn texto_de(v: &Value, campo: &str) -> String {
    v.get(campo)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

/// Lê uma lista de textos de um `Value` (campo ausente ou não-lista vira vazio).
fn ler_lista(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn ler_lista_lê_textos_e_ignora_o_resto() {
        let v = json!(["um", 2, "dois"]);
        assert_eq!(
            ler_lista(Some(&v)),
            vec!["um".to_string(), "dois".to_string()]
        );
    }

    #[test]
    fn ler_lista_sem_campo_vira_vazio() {
        assert!(ler_lista(None).is_empty());
        assert!(ler_lista(Some(&json!("não é lista"))).is_empty());
    }

    #[test]
    fn rodada_nula_quer_dizer_que_acabaram_as_perguntas() {
        assert_eq!(preenchido(&json!({"rodada": null}), "rodada"), None);
        assert_eq!(preenchido(&json!({"rodada": 1}), "rodada"), Some(json!(1)));
    }
}
