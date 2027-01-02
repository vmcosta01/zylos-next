//! As perguntas que a pessoa respondeu e a busca deixou de achar (F110.6).

use leptos::prelude::*;
use serde_json::{json, Value};
use wasm_bindgen_futures::spawn_local;

use super::caderno_panel::{itens, txt, Editor, BASE};
use crate::gateway_http as http;

fn explicar(f: &Value) -> String {
    let titulo = txt(&f["titulo"]);
    match f["motivo"].as_str().unwrap_or_default() {
        "pagina_sumiu" => crate::tf!(
            "A nota que respondia, “{}”, foi apagada.",
            "The note with the answer, “{}”, was deleted.",
            titulo
        ),
        "pagina_mudou" => crate::tf!(
            "A nota “{}” mudou e não fala mais disso.",
            "The note “{}” changed and no longer covers this.",
            titulo
        ),
        _ => crate::tf!(
            "A resposta continua na nota “{}”, mas a busca traz outros textos antes dela.",
            "The answer is still in the note “{}”, but the search brings other texts first.",
            titulo
        ),
    }
}

/// O aviso no alto do caderno. Sem nada perdido, não aparece.
#[component]
pub fn PerguntasPerdidas(ed: Editor) -> impl IntoView {
    let falhas = RwSignal::new(Vec::<Value>::new());
    let carregar = move || async move {
        // É um aviso a mais: sem ele, o caderno segue igual.
        if let Ok(v) = http::get_json_detalhado::<Value>(&format!("{BASE}/perguntas")).await {
            let _ = falhas.try_set(itens(&v["falhas"]));
        }
    };
    spawn_local(carregar());
    let parar = move |id: String| {
        spawn_local(async move {
            let caminho = format!("{BASE}/perguntas/{id}");
            let r = http::delete_json_detalhado::<_, Value>(&caminho, &json!({})).await;
            if let Err(e) = r {
                ed.aviso.set(Some(e));
            }
            carregar().await;
        });
    };
    let linha = move |f: Value| {
        let (id, pagina, pergunta) = (txt(&f["id"]), txt(&f["pagina"]), txt(&f["pergunta"]));
        let abrir = (f["motivo"] != "pagina_sumiu").then(|| {
            view! {
                <button class="btn btn-sm" type="button"
                    on:click=move |_| spawn_local(ed.abrir(pagina.clone()))>
                    {crate::t!("Abrir a nota", "Open the note")}
                </button>
            }
        });
        let rotulo = crate::tf!("Não perguntar mais: {}", "Stop asking: {}", pergunta);
        view! {
            <li data-teste="pergunta-perdida">
                <strong>{pergunta}</strong>
                <p class="muted">{explicar(&f)}</p>
                <div class="caderno-botoes">
                    {abrir}
                    <button class="btn btn-sm" type="button" aria-label=rotulo
                        on:click=move |_| parar(id.clone())>
                        {crate::t!("Não perguntar mais", "Stop asking")}
                    </button>
                </div>
            </li>
        }
    };
    move || {
        let lista = falhas.get();
        (!lista.is_empty()).then(|| {
            view! {
                <div class="alert" role="status" data-teste="perguntas-perdidas">
                    <p>{crate::t!(
                        "Você já respondeu estas perguntas, e o zylos deixou de achar a resposta:",
                        "You already answered these questions, and zylos can no longer find the answer:"
                    )}</p>
                    <ul style="list-style:none;margin:0;padding:0">{lista.into_iter().map(linha).collect_view()}</ul>
                </div>
            }
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cada_motivo_tem_a_sua_frase() {
        for (motivo, pedaco) in [
            ("pagina_sumiu", "apagada"),
            ("pagina_mudou", "mudou"),
            ("outros_na_frente", "outros textos"),
        ] {
            let frase = explicar(&json!({"titulo": "Sala", "motivo": motivo}));
            assert!(frase.contains(pedaco) && frase.contains("Sala"), "{frase}");
        }
    }
}
