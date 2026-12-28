//! Anotação rápida e caixa de entrada do Caderno (F89.12).

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use serde_json::{json, Value};
use wasm_bindgen_futures::spawn_local;

use super::caderno_panel::{data_hora, itens, txt, url, Editor, BASE};
use crate::anotar::{self, Anotacao};
use crate::gateway_http as http;
use crate::nativo::no_celular;

/// O limite do gateway.
const MAX_TEXTO: &str = "20000";

fn motivo(duvida: &str) -> &'static str {
    match duvida {
        "varios" => crate::t!("Cita mais de um lugar.", "It names more than one place."),
        "nome_parecido" => crate::t!(
            "O nome é parecido com um que já existe, mas não igual.",
            "The name is close to an existing one, but not the same."
        ),
        _ => crate::t!(
            "Não cita cliente nem página.",
            "It names no client and no page."
        ),
    }
}

/// O botão de um lugar: o nome e o que mandar ao gateway.
fn botao_do_lugar(lugar: &Value) -> (String, Value) {
    let (titulo, cliente) = (txt(&lugar["titulo"]), txt(&lugar["cliente"]));
    let nome = if cliente.is_empty() {
        titulo
    } else {
        format!("{titulo} ({cliente})")
    };
    match lugar["pagina"].as_str() {
        Some(id) => (nome, json!({ "pagina": id })),
        None => (nome, json!({ "cliente": cliente })),
    }
}

/// `ao_mudar`: alguma página mudou.
#[component]
pub(super) fn Anotar(ed: Editor, ao_mudar: Callback<()>) -> impl IntoView {
    let texto = RwSignal::new(String::new());
    let resposta = RwSignal::new(None::<String>);
    let no_aparelho = RwSignal::new(anotar::no_aparelho());
    let de_outro_pc = RwSignal::new(anotar::de_outro_pc());
    let caixa = RwSignal::new(Vec::<Value>::new());
    let decidindo = RwSignal::new(false);

    // Sem conexão a lista que já está na tela continua.
    let reler = move || {
        no_aparelho.set(anotar::no_aparelho());
        de_outro_pc.set(anotar::de_outro_pc());
        // A porta do celular só deixa anotar: a caixa se resolve no PC.
        if no_celular() {
            return;
        }
        spawn_local(async move {
            if let Ok(v) = http::get_json::<Value>(&format!("{BASE}/caixa")).await {
                caixa.try_set(itens(&v));
            }
        });
    };
    reler();
    let ouvir = window_event_listener_untyped(anotar::EVENTO, move |_| {
        reler();
        ao_mudar.run(());
    });
    on_cleanup(move || ouvir.remove());

    let ao_anotar = move |ev: SubmitEvent| {
        ev.prevent_default();
        let escrito = texto.get_untracked().trim().to_string();
        if escrito.is_empty() {
            return;
        }
        if !anotar::guardar(&escrito) {
            resposta.set(Some(
                crate::t!(
                    "O navegador não deixou guardar. O texto continua aqui: copie antes de fechar.",
                    "The browser refused to save it. The text is still here: copy it before closing."
                )
                .into(),
            ));
            return;
        }
        texto.set(String::new());
        no_aparelho.set(anotar::no_aparelho());
        spawn_local(async move {
            let (feitas, erro) = anotar::enviar().await;
            let frase = match (feitas.last(), erro) {
                (_, Some(e)) if e.status.is_some_and(|s| (400..500).contains(&s)) => crate::tf!(
                    "Guardado neste aparelho. O zylos não aceitou: {}",
                    "Saved on this device. zylos refused it: {}",
                    e.texto
                ),
                (_, Some(_)) => crate::t!(
                    "Guardado neste aparelho. Vai para o caderno sozinho quando o zylos responder.",
                    "Saved on this device. It goes to the notebook by itself when zylos answers."
                )
                .to_string(),
                (Some(feita), None) => txt(&feita["frase"]),
                // O reenvio do app chegou antes.
                (None, None) => crate::t!("Anotado.", "Noted.").to_string(),
            };
            resposta.try_set(Some(frase));
        });
    };

    let decidir = move |chave: String, escolha: Value| {
        decidindo.set(true);
        spawn_local(async move {
            let caminho = format!("{BASE}/caixa/{}", url(&chave));
            let r = http::post_json_detalhado::<_, Value>(&caminho, &escolha).await;
            // A tela pode ter fechado enquanto a resposta vinha.
            if decidindo.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(pagina) => {
                    ao_mudar.run(());
                    let titulo = txt(&pagina["titulo"]);
                    resposta.try_set(
                        (!titulo.is_empty())
                            .then(|| crate::tf!("Anotado em «{}».", "Noted in “{}”.", titulo)),
                    );
                }
                Err(e) => ed.aviso.set(Some(e)),
            }
            reler();
        });
    };

    let esperando = move |a: Anotacao| {
        view! {
            <li class="caderno-recado" data-teste="caixa-no-aparelho">
                <span>{a.texto}</span>
                <span class="muted">{crate::t!("Só neste aparelho, esperando o zylos responder", "Only on this device, waiting for zylos to answer")}</span>
            </li>
        }
    };
    let do_outro = move |a: Anotacao| {
        let (texto, chave) = (a.texto.clone(), a.chave.clone());
        view! {
            <li class="caderno-recado" data-teste="caixa-outro-pc">
                <span>{texto}</span>
                <span class="muted">{crate::t!("Escrita para outro PC", "Written for another PC")}</span>
                <div class="caderno-botoes">
                    <button class="btn btn-sm" on:click=move |_| {
                        if anotar::trazer(a.clone()) {
                            spawn_local(async move {
                                anotar::enviar().await;
                                reler();
                            });
                        }
                        reler();
                    }>{crate::t!("Mandar para este PC", "Send to this PC")}</button>
                    <button class="btn btn-sm" on:click=move |_| {
                        anotar::apagar(&chave);
                        reler();
                    }>{crate::t!("Apagar", "Delete")}</button>
                </div>
            </li>
        }
    };
    let na_caixa = move |r: Value| {
        let chave = StoredValue::new(txt(&r["chave"]));
        let botao = move |(nome, escolha): (String, Value)| {
            view! {
                <button class="btn btn-sm" prop:disabled=move || decidindo.get()
                    on:click=move |_| decidir(chave.get_value(), escolha.clone())>{nome}</button>
            }
        };
        let lugares = itens(&r["opcoes"]);
        view! {
            <li class="caderno-recado" data-teste="caixa-recado">
                <span>{txt(&r["texto"])}</span>
                <span class="muted">{data_hora(&txt(&r["quando"]))} " · " {motivo(&txt(&r["duvida"]))}</span>
                <div class="caderno-botoes">
                    {lugares.iter().map(botao_do_lugar).map(botao).collect_view()}
                    {botao((crate::t!("Virar nota nova", "Make a new note").into(), json!({ "nova": true })))}
                    {botao((crate::t!("Apagar", "Delete").into(), json!({ "descartar": true })))}
                </div>
            </li>
        }
    };

    view! {
        <form class="caderno-anotar" on:submit=ao_anotar>
            <label class="muted">{crate::t!("Anotação rápida: escreva e o zylos acha a página", "Quick note: write it and zylos finds the page")}
                <textarea class="input" rows="2" maxlength=MAX_TEXTO data-teste="anotar-texto"
                    placeholder={crate::t!("Cite o cliente, se for de um", "Name the client, if it is about one")}
                    prop:value=move || texto.get() on:input=move |ev| texto.set(event_target_value(&ev))></textarea>
            </label>
            <button class="btn btn-sm" type="submit" data-teste="anotar-guardar"
                prop:disabled=move || texto.with(|t| t.trim().is_empty())>{crate::t!("Anotar", "Note it")}</button>
            <p class="muted" role="status" data-teste="anotar-resposta">{move || resposta.get()}</p>
        </form>
        {move || (no_aparelho.with(|l| !l.is_empty()) || de_outro_pc.with(|l| !l.is_empty()) || caixa.with(|l| !l.is_empty())).then(|| view! {
            <section data-teste="caixa">
                <h3>{crate::t!("Caixa de entrada: falta escolher a página", "Inbox: pick a page")}</h3>
                <ul class="caderno-recados">
                    {no_aparelho.get().into_iter().map(esperando).collect_view()}
                    {de_outro_pc.get().into_iter().map(do_outro).collect_view()}
                    {caixa.get().into_iter().map(na_caixa).collect_view()}
                </ul>
            </section>
        })}
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_botao_manda_a_pagina_ou_o_cliente() {
        let pagina = json!({ "pagina": "p1", "cliente": "Alfa", "titulo": "Contrato" });
        assert_eq!(
            botao_do_lugar(&pagina),
            ("Contrato (Alfa)".into(), json!({ "pagina": "p1" }))
        );
        let cliente = json!({ "pagina": null, "cliente": "Alfa", "titulo": "Recados" });
        assert_eq!(
            botao_do_lugar(&cliente),
            ("Recados (Alfa)".into(), json!({ "cliente": "Alfa" }))
        );
        let geral = json!({ "pagina": "p2", "cliente": null, "titulo": "Reembolso" });
        assert_eq!(botao_do_lugar(&geral).0, "Reembolso");
    }
}
