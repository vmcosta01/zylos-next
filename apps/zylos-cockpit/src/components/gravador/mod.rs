//! Gravar uma tarefa na tela e fazer dela um guia com prints (65.17). Só no app do computador:
//! no navegador não aparece nada.

pub mod aberta;
pub mod dados;
pub mod editor;

use leptos::prelude::*;
use serde_json::json;
use wasm_bindgen_futures::spawn_local;

use self::aberta::GravacaoAberta;
use self::dados::{relogio, Estado, Item};
use crate::nativo::invocar;

/// O que dizer enquanto o app trabalha; `None` para o que acaba num instante.
fn o_que_faz(trabalho: &str) -> Option<&'static str> {
    Some(match trabalho {
        "montar" => crate::t!(
            "Montando o guia. Pode levar alguns minutos.",
            "Building the guide. It may take a few minutes."
        ),
        "conferir" => crate::t!(
            "Procurando dados sigilosos nos prints.",
            "Looking for private data in the screenshots."
        ),
        "cortar" => crate::t!("Cortando o vídeo.", "Trimming the video."),
        "documento" => crate::t!("Fazendo o documento.", "Making the document."),
        _ => return None,
    })
}

async fn reler_estado(estado: RwSignal<Estado>) {
    if let Ok(novo) = invocar::<Estado>("gravacao_estado", json!({})).await {
        // Só avisa a tela quando algo mudou.
        if estado.try_with_untracked(|e| *e != novo) == Some(true) {
            let _ = estado.try_set(novo);
        }
    }
}

#[component]
pub fn GravadorDeTela() -> impl IntoView {
    if !crate::nativo::no_desktop() {
        return ().into_any();
    }
    let estado = RwSignal::new(Estado::default());
    let lista = RwSignal::new(Vec::<Item>::new());
    let aberta = RwSignal::new(None::<String>);
    let erro = RwSignal::new(None::<String>);
    let ocupado = RwSignal::new(false);
    let microfones = RwSignal::new(Vec::<String>::new());
    let microfone = RwSignal::new(String::new());
    let nome = RwSignal::new(String::new());
    let fase = Memo::new(move |_| estado.with(|e| e.fase.clone()));
    let gravando =
        Memo::new(move |_| matches!(fase.get().as_str(), "gravando" | "pausada" | "fechando"));

    let reler_lista = move || {
        spawn_local(async move {
            if let Ok(itens) = invocar("gravacoes", json!({})).await {
                let _ = lista.try_set(itens);
            }
        });
    };
    // Relê a lista sempre que algo termina, e abre a gravação que acabou de ser feita.
    Effect::new(move |antes: Option<Option<String>>| {
        let agora = gravando
            .get()
            .then(|| estado.with_untracked(|e| e.nome.clone()))
            .flatten();
        if fase.get() == "parada" {
            reler_lista();
            if let Some(feita) = antes.flatten() {
                aberta.set(Some(feita));
            }
        }
        agora
    });
    spawn_local(async move {
        if let Ok(achados) = invocar::<Vec<String>>("gravacao_microfones", json!({})).await {
            let _ = microfone.try_set(achados.first().cloned().unwrap_or_default());
            let _ = microfones.try_set(achados);
        }
    });
    spawn_local(async move {
        // Acaba quando a tela fecha: o sinal deixa de existir.
        loop {
            reler_estado(estado).await;
            let Some(parada) = estado.try_with_untracked(|e| e.fase == "parada") else {
                break;
            };
            gloo_timers::future::TimeoutFuture::new(if parada { 3_000 } else { 1_000 }).await;
        }
    });

    let comecar = move |_| {
        ocupado.set(true);
        erro.set(None);
        let microfone = Some(microfone.get_untracked()).filter(|m| !m.is_empty());
        let pedido = json!({ "nome": nome.get_untracked(), "microfone": microfone });
        spawn_local(async move {
            match invocar::<Option<String>>("gravacao_comecar", pedido).await {
                Ok(Some(_)) => {
                    let _ = nome.try_set(String::new());
                    reler_estado(estado).await;
                }
                Ok(None) => {}
                Err(e) => {
                    let _ = erro.try_set(Some(e));
                }
            }
            let _ = ocupado.try_set(false);
        });
    };
    let ordem = move |ordem: &'static str| {
        spawn_local(async move {
            if let Err(e) = invocar::<()>("gravacao_ordem", json!({ "ordem": ordem })).await {
                let _ = erro.try_set(Some(e));
            }
            reler_estado(estado).await;
        });
    };
    let apagar = move |nome: String| {
        ocupado.set(true);
        erro.set(None);
        spawn_local(async move {
            match invocar::<bool>("gravacao_apagar", json!({ "nome": nome })).await {
                Ok(true) => {
                    if aberta.try_get_untracked().flatten() == Some(nome) {
                        let _ = aberta.try_set(None);
                    }
                    reler_lista();
                }
                Ok(false) => {}
                Err(e) => {
                    let _ = erro.try_set(Some(e));
                }
            }
            let _ = ocupado.try_set(false);
        });
    };

    let formulario = move || {
        view! {
            <div class="gravador-linha">
                <label class="gravador-campo">
                    {crate::t!("Nome da tarefa", "Task name")}
                    <input class="input" type="text" prop:value=move || nome.get()
                        placeholder=crate::t!("Emitir uma nota", "Issue an invoice")
                        on:input=move |ev| nome.set(event_target_value(&ev)) />
                </label>
                <label class="gravador-campo">
                    {crate::t!("Microfone", "Microphone")}
                    <select class="input" on:change=move |ev| microfone.set(event_target_value(&ev))>
                        {move || microfones.get().into_iter().map(|m| view! {
                            <option value=m.clone()>{m.clone()}</option>
                        }).collect_view()}
                        <option value="">{crate::t!("Sem voz", "No voice")}</option>
                    </select>
                </label>
                <button type="button" class="btn btn-primary"
                    disabled=move || ocupado.get() || fase.get() != "parada"
                    on:click=comecar>
                    {crate::t!("Gravar", "Record")}
                </button>
            </div>
        }
    };
    let ao_vivo = move || {
        let pausada = move || fase.get() == "pausada";
        let fechando = move || fase.get() == "fechando";
        view! {
            <div class="gravador-linha">
                <p class="gravador-tempo">{move || relogio(estado.with(|e| e.segundos) * 1000)}</p>
                <button type="button" class="btn" disabled=fechando
                    on:click=move |_| ordem(if fase.get_untracked() == "pausada" { "continuar" } else { "pausar" })>
                    {move || if pausada() { crate::t!("Continuar", "Resume") } else { crate::t!("Pausar", "Pause") }}
                </button>
                <button type="button" class="btn btn-primary" disabled=fechando
                    on:click=move |_| ordem("parar")>
                    {crate::t!("Terminar", "Finish")}
                </button>
            </div>
            <p role="status">
                {move || match fase.get().as_str() {
                    "pausada" => crate::t!("Pausado: nada está sendo gravado.", "Paused: nothing is being recorded."),
                    "fechando" => crate::t!("Fechando o vídeo.", "Closing the video."),
                    _ => crate::t!("Gravando a tela.", "Recording the screen."),
                }}
            </p>
            <p class="muted">
                {crate::t!(
                    "Com outra janela na frente: Ctrl+Shift+F9 pausa e continua, Ctrl+Shift+F10 termina.",
                    "With another window in front: Ctrl+Shift+F9 pauses and resumes, Ctrl+Shift+F10 finishes."
                )}
            </p>
        }
    };

    view! {
        <section class="gravador" data-teste="gravador">
            <h2>{crate::t!("Guia a partir de uma gravação", "Guide from a recording")}</h2>
            <p class="muted">
                {crate::t!(
                    "Faça a tarefa uma vez, explicando em voz alta. O zylos grava a tela e monta um passo a passo com prints para outra pessoa seguir. Tudo fica neste computador.",
                    "Do the task once, explaining out loud. zylos records the screen and builds a step-by-step guide with screenshots for someone else to follow. Everything stays on this computer."
                )}
            </p>
            {move || erro.get().or_else(|| estado.with(|e| e.erro.clone())).map(|e| view! {
                <p class="error-banner" role="alert">{e}</p>
            })}
            {move || if gravando.get() { ao_vivo().into_any() } else { formulario().into_any() }}
            {move || estado.with(|e| e.trabalho.as_deref().and_then(o_que_faz)).map(|texto| view! {
                <div class="gravador-linha">
                    <p role="status">{texto}</p>
                    <button type="button" class="btn btn-sm" on:click=move |_| ordem("parar")>
                        {crate::t!("Cancelar", "Cancel")}
                    </button>
                </div>
            })}
            <ul class="gravador-lista">
                <For each=move || lista.get() key=|item| item.nome.clone() let:item>
                    {
                        let nome = StoredValue::new(item.nome);
                        let esta = move || aberta.get().as_deref() == Some(nome.get_value().as_str());
                        view! {
                            <li class="gravador-linha">
                                <button type="button" class="btn btn-sm" aria-expanded=move || esta().to_string()
                                    on:click=move |_| aberta.set((!esta()).then(|| nome.get_value()))>
                                    {nome.get_value()}
                                </button>
                                <button type="button" class="btn btn-sm"
                                    aria-label=crate::tf!("Apagar {}", "Delete {}", nome.get_value())
                                    disabled=move || ocupado.get() || fase.get() != "parada"
                                    on:click=move |_| apagar(nome.get_value())>
                                    {crate::t!("Apagar", "Delete")}
                                </button>
                            </li>
                        }
                    }
                </For>
            </ul>
            {move || aberta.get().map(|nome| view! { <GravacaoAberta nome estado /> })}
        </section>
    }
    .into_any()
}
