//! 84.8: tudo o que a pessoa avaliou ou corrigiu no chat, com o botão de apagar.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::{json, Value};
use wasm_bindgen_futures::spawn_local;

use super::avaliar_resposta::Avaliacao;
use crate::gateway_http::{delete_json, get_json};
use crate::ui_error;

#[derive(Deserialize)]
struct Lista {
    avaliacoes: Vec<Avaliacao>,
}

/// "3 respostas · 1 👍 · 2 👎 · 2 corrigidas · 1 fora do ensino".
fn resumo(lista: &[Avaliacao]) -> String {
    let quantas = |f: fn(&Avaliacao) -> bool| lista.iter().filter(|a| f(a)).count();
    crate::tf!(
        "Respostas: {} · 👍 {} · 👎 {} · corrigidas: {} · fora do ensino: {}",
        "Answers: {} · 👍 {} · 👎 {} · corrected: {} · kept out of teaching: {}",
        lista.len(),
        quantas(|a| a.gostou == Some(true)),
        quantas(|a| a.gostou == Some(false)),
        quantas(|a| a.corrigida.is_some()),
        quantas(|a| a.nao_aprender)
    )
}

#[component]
pub fn CorrecoesLista() -> impl IntoView {
    let lista = RwSignal::new(None::<Vec<Avaliacao>>);
    let erro = RwSignal::new(None::<String>);
    // Apagar pede um segundo clique no mesmo item.
    let confirmando = RwSignal::new(None::<String>);

    let carregar = move || {
        spawn_local(async move {
            match get_json::<Lista>("/api/v1/correcoes").await {
                Ok(l) => {
                    erro.set(None);
                    lista.set(Some(l.avaliacoes));
                }
                Err(e) => erro.set(Some(ui_error::report("correcoes", &e))),
            }
        });
    };
    carregar();

    let apagar = move |id: String| {
        if confirmando.get_untracked().as_ref() != Some(&id) {
            confirmando.set(Some(id));
            return;
        }
        confirmando.set(None);
        spawn_local(async move {
            let caminho = format!("/api/v1/correcoes/{}", crate::auth::url_encode(&id));
            match delete_json::<Value, Value>(&caminho, &json!({})).await {
                Ok(_) => carregar(),
                Err(e) => erro.set(Some(ui_error::report("apagar-correcao", &e))),
            }
        });
    };

    view! {
        <div class="runs-head">
            <h2>{crate::t!("Suas correções no chat", "Your corrections in the chat")}</h2>
            <button class="btn btn-sm" on:click=move |_| carregar()>{crate::t!("Atualizar", "Refresh")}</button>
        </div>
        <p class="muted">{crate::t!(
            "Ficam só neste computador. Nada vai para treino sem você mandar.",
            "They stay only on this computer. Nothing goes to training unless you say so."
        )}</p>
        {move || erro.get().map(|e| view! { <p role="alert">{e}</p> })}
        {move || lista.get().map(|l| {
            if l.is_empty() {
                return view! { <p class="muted">{crate::t!(
                    "Nenhuma ainda. Use 👍, 👎 ou Corrigir embaixo das respostas no chat.",
                    "None yet. Use 👍, 👎 or Correct under the answers in the chat."
                )}</p> }.into_any();
            }
            let itens = l.iter().cloned().map(|a| {
                let id = StoredValue::new(a.id);
                let nota = match a.gostou {
                    Some(true) => "👍 ",
                    Some(false) => "👎 ",
                    None => "",
                };
                let dia: String = a.criada_em.chars().take(10).collect();
                view! {
                    <details class="correcao-item">
                        <summary>{format!("{nota}{}", a.pergunta)}</summary>
                        <p class="muted">
                            {format!("{} · {dia}", a.conversa)}
                            {a.nao_aprender.then(|| crate::t!(" · fora do ensino", " · kept out of teaching"))}
                        </p>
                        <strong>{crate::t!("Resposta do bot", "Bot's answer")}</strong>
                        <p class="correcao-texto">{a.resposta}</p>
                        {a.corrigida.map(|c| view! {
                            <strong>{crate::t!("Sua correção", "Your correction")}</strong>
                            <p class="correcao-texto">{c}</p>
                        })}
                        <button class="btn btn-sm" on:click=move |_| apagar(id.get_value())>
                            {move || if confirmando.with(|c| id.with_value(|i| c.as_ref() == Some(i))) {
                                crate::t!("Clique de novo para apagar", "Click again to delete")
                            } else {
                                crate::t!("Apagar", "Delete")
                            }}
                        </button>
                    </details>
                }
            }).collect_view();
            view! { <p class="muted">{resumo(&l)}</p> {itens} }.into_any()
        })}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resumo_conta_cada_tipo() {
        let a = |gostou, corrigida: Option<&str>, nao_aprender| Avaliacao {
            id: String::new(),
            conversa: String::new(),
            posicao: 1,
            pergunta: String::new(),
            resposta: String::new(),
            gostou,
            corrigida: corrigida.map(str::to_string),
            nao_aprender,
            criada_em: String::new(),
        };
        let lista = [
            a(Some(true), None, false),
            a(Some(false), Some("x"), true),
            a(None, Some("y"), false),
        ];
        let numeros: Vec<String> = resumo(&lista)
            .split(|c: char| !c.is_ascii_digit())
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .collect();
        assert_eq!(numeros, ["3", "1", "1", "2", "1"]);
    }
}
