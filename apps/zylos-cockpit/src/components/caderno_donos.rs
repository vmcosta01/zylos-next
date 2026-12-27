//! De qual cliente é um texto (F89.15), quando um número dele pode ser de outra pessoa.

use leptos::prelude::*;
use serde_json::{json, Value};
use wasm_bindgen_futures::spawn_local;

use super::caderno_panel::{itens, txt, Editor, BASE};
use crate::gateway_http as http;

/// As perguntas em aberto. Sem nenhuma, não aparece nada.
#[component]
pub fn DeQuemE(ed: Editor) -> impl IntoView {
    let duvidas = RwSignal::new(Vec::<Value>::new());
    let ocupado = RwSignal::new(false);
    let url = format!("{BASE}/donos");
    let carregar = {
        let url = url.clone();
        move || {
            let url = url.clone();
            async move {
                match http::get_json_detalhado::<Value>(&url).await {
                    Ok(v) => drop(duvidas.try_set(itens(&v["duvidas"]))),
                    Err(e) => ed.aviso.set(Some(e)),
                }
            }
        }
    };
    spawn_local(carregar());
    let dizer = Callback::new(move |(fonte, cliente): (String, Value)| {
        ocupado.set(true);
        let (url, carregar) = (url.clone(), carregar.clone());
        spawn_local(async move {
            let corpo = json!({ "fonte": fonte, "cliente": cliente });
            let r = http::post_json_detalhado::<_, Value>(&url, &corpo).await;
            if ocupado.try_set(false).is_none() {
                return;
            }
            if let Err(e) = r {
                ed.aviso.set(Some(e));
            }
            carregar().await;
        });
    });

    let pergunta = move |d: Value| {
        let (fonte, titulo) = (txt(&d["fonte"]), txt(&d["titulo"]));
        let botao = |nome: String, cliente: Value| {
            let rotulo = format!("{titulo}: {nome}");
            let fonte = fonte.clone();
            view! {
                <button class="btn btn-sm" aria-label=rotulo disabled=move || ocupado.get()
                    on:click=move |_| dizer.run((fonte.clone(), cliente.clone()))>{nome}</button>
            }
        };
        let candidatos = itens(&d["candidatos"]);
        view! {
            <div class="caderno-duvida" data-teste="cerebro-dono">
                <p>{titulo.clone()}</p>
                <div class="caderno-botoes">
                    {candidatos.into_iter().map(|c| botao(txt(&c), c)).collect_view()}
                    {botao(crate::t!("De nenhum cliente", "Not a client's").into(), Value::Null)}
                </div>
            </div>
        }
    };

    move || {
        let lista = duvidas.get();
        (!lista.is_empty()).then(|| {
            view! {
                <h3>{crate::t!("De qual cliente é?", "Whose is it?")}</h3>
                <p class="muted">{crate::t!(
                    "Estes textos não dizem o nome do cliente e têm um CPF, CNPJ, e-mail ou processo que está nas páginas dele, mas que pode ser de outra pessoa. O zylos só escreve sobre eles depois da sua resposta.",
                    "These texts do not name the client. They have an ID, email or case number found in that client's pages, but it may belong to someone else. zylos only writes about them after you answer."
                )}</p>
                {lista.into_iter().map(pergunta).collect_view()}
            }
        })
    }
}
