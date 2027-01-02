//! O cliente que não sai deste computador (F110.4).

use leptos::prelude::*;
use serde_json::{json, Value};
use wasm_bindgen_futures::spawn_local;

use super::caderno_panel::{itens, txt, Editor, BASE};
use crate::gateway_http as http;

/// A caixa de marcar do cliente escolhido. Sem cliente, ou com um que não tem nota, não aparece.
#[component]
pub fn SoNesteComputador(
    ed: Editor,
    cliente: RwSignal<String>,
    clientes: RwSignal<Vec<String>>,
    reservados: RwSignal<Vec<String>>,
) -> impl IntoView {
    let ocupado = RwSignal::new(false);
    let marcado = move || cliente.with(|c| reservados.with(|r| r.contains(c)));
    let existe =
        Memo::new(move |_| marcado() || cliente.with(|c| clientes.with(|t| t.contains(c))));
    let mudar = move |_| {
        ocupado.set(true);
        let corpo = json!({"cliente": cliente.get_untracked(), "reservado": !untrack(marcado)});
        spawn_local(async move {
            let url = format!("{BASE}/clientes/reservar");
            let r = http::post_json_detalhado::<_, Value>(&url, &corpo).await;
            if ocupado.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(v) => reservados.set(itens(&v["reservados"]).iter().map(txt).collect()),
                Err(e) => {
                    // A caixa volta ao que está gravado.
                    reservados.notify();
                    ed.aviso.set(Some(e));
                }
            }
        });
    };
    move || {
        existe.get().then(|| {
            view! {
                <label>
                    <input type="checkbox" data-teste="cliente-reservado" prop:checked=marcado
                        disabled=move || ocupado.get() on:change=mudar />
                    " " {crate::t!("Só neste computador", "This computer only")}
                </label>
                <p class="muted">{crate::t!(
                    "Nenhuma IA de fora recebe textos que citem este cliente pelo nome, apelido, CPF, CNPJ, e-mail ou processo das notas dele. Só um modelo que roda aqui responde; sem ele, o bot avisa que não pode. Uma imagem ou um texto sem nada disso não é reconhecido. Buscas na internet e envios que você pedir continuam.",
                    "No outside AI gets text that names this client or has a nickname, ID, email or case number from their notes. Only a model running here answers; without one, the bot says it cannot. An image or text with none of these is not recognized. Web searches and messages you ask for still go out."
                )}</p>
            }
        })
    }
}
