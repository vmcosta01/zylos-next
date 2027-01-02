//! As respostas que usaram um texto da nota que depois mudou (F110.5).

use leptos::prelude::*;
use serde_json::Value;
use wasm_bindgen_futures::spawn_local;

use super::caderno_panel::{data_hora, itens, txt, Editor, BASE};
use crate::gateway_http as http;

/// A lista da nota aberta. Sem nenhuma resposta, não aparece nada.
#[component]
pub fn RespostasAntigas(ed: Editor) -> impl IntoView {
    let respostas = RwSignal::new(Vec::<Value>::new());
    let versao = Memo::new(move |_| (txt(&ed.campo("id")), ed.campo("versao")));
    Effect::new(move |_| {
        let pedida = versao.get();
        let id = pedida.0.clone();
        respostas.set(Vec::new());
        if id.is_empty() {
            return;
        }
        spawn_local(async move {
            let url = format!("{BASE}/paginas/{id}/respostas-antigas");
            // É um aviso a mais: sem ele, a nota segue igual.
            let Ok(v) = http::get_json_detalhado::<Value>(&url).await else {
                return;
            };
            if versao
                .try_get_untracked()
                .is_some_and(|atual| atual == pedida)
            {
                respostas.set(itens(&v["respostas"]));
            }
        });
    });

    let linha = |m: Value| {
        let agora = match m["agora"].as_str() {
            Some(a) => crate::tf!("Agora: {}", "Now: {}", a),
            None => crate::t!("Isto saiu da nota.", "This was removed from the note.").to_string(),
        };
        view! {
            <p>{crate::tf!("A resposta disse: {}", "The answer said: {}", txt(&m["frase"]))}</p>
            <p class="muted">{crate::tf!("Na nota estava: {}", "The note said: {}", txt(&m["antes"]))}</p>
            <p class="muted">{agora}</p>
        }
    };
    let resposta = move |r: Value| {
        let conversa = txt(&r["conversa_id"]);
        let abrir = (!conversa.is_empty()).then(|| {
            view! {
                <button class="btn btn-sm" type="button"
                    on:click=move |_| crate::nativo::pedir_abertura("sessao", &conversa)>
                    {crate::t!("Abrir a conversa", "Open the conversation")}
                </button>
            }
        });
        view! {
            <li data-teste="resposta-antiga">
                <strong>{txt(&r["pergunta"])}</strong>
                <span class="muted">{format!(" · {} · {} ", txt(&r["bot"]), data_hora(&txt(&r["em"])))}</span>
                {itens(&r["mudou"]).into_iter().map(linha).collect_view()}
                {abrir}
            </li>
        }
    };
    move || {
        let lista = respostas.get();
        (!lista.is_empty()).then(|| {
            view! {
                <div class="alert" role="status" data-teste="respostas-antigas">
                    <p>{crate::t!(
                        "Você corrigiu esta nota, e estas respostas usaram o texto de antes. Confira onde cada uma foi usada.",
                        "You corrected this note, and these answers used the earlier text. Check where each one was used."
                    )}</p>
                    <ul style="list-style:none;margin:0;padding:0">{lista.into_iter().map(resposta).collect_view()}</ul>
                </div>
            }
        })
    }
}
