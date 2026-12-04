//! Ditado no chat (F37.22): o botão do microfone escreve na caixa de mensagem o que a pessoa
//! fala (`SpeechRecognition` do navegador, o mesmo do painel de voz). Nada é enviado sozinho:
//! a pessoa confere e manda.

use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::*;
use wasm_bindgen::{closure::Closure, JsCast, JsValue};

use super::voice_panel::{get_prop, recognition_ctor, transcript_of};

/// O texto da caixa durante o ditado: o que já estava, mais o que foi falado.
pub fn juntar(base: &str, falado: &str) -> String {
    match (base.trim_end(), falado.trim()) {
        (b, "") => b.to_string(),
        ("", f) => f.to_string(),
        (b, f) => format!("{b} {f}"),
    }
}

#[derive(Default)]
struct Escuta {
    reconhecimento: Option<JsValue>,
    callbacks: Vec<Closure<dyn FnMut(JsValue)>>,
}

impl Escuta {
    fn parar(&mut self) {
        if let Some(r) = self.reconhecimento.take() {
            if let Ok(f) = get_prop(&r, "stop").dyn_into::<js_sys::Function>() {
                let _ = f.call0(&r);
            }
        }
    }
}

#[component]
pub fn Ditado(texto: RwSignal<String>, #[prop(into)] desligado: Signal<bool>) -> impl IntoView {
    let ouvindo = RwSignal::new(false);
    let erro = RwSignal::new(None::<String>);
    let escuta = StoredValue::new_local(Rc::new(RefCell::new(Escuta::default())));
    on_cleanup(move || {
        let _ = escuta.try_with_value(|e| e.borrow_mut().parar());
    });
    let alternar = move |_| {
        if ouvindo.get_untracked() {
            escuta.with_value(|e| e.borrow_mut().parar());
            return;
        }
        let Some(ctor) = recognition_ctor() else {
            erro.set(Some(
                crate::t!(
                    "este navegador não tem ditado",
                    "this browser has no dictation"
                )
                .into(),
            ));
            return;
        };
        let Ok(rec) = js_sys::Reflect::construct(&ctor, &js_sys::Array::new()) else {
            return;
        };
        let set = |k: &str, v: JsValue| {
            let _ = js_sys::Reflect::set(&rec, &JsValue::from_str(k), &v);
        };
        let lingua = if crate::i18n::ingles() {
            "en-US"
        } else {
            "pt-BR"
        };
        set("lang", JsValue::from_str(lingua));
        set("interimResults", JsValue::TRUE);
        set("continuous", JsValue::TRUE);
        let base = texto.get_untracked();
        let ao_resultado = Closure::<dyn FnMut(JsValue)>::new(move |ev: JsValue| {
            let _ = texto.try_set(juntar(&base, &transcript_of(&ev)));
        });
        let ao_erro = Closure::<dyn FnMut(JsValue)>::new(move |ev: JsValue| {
            let codigo = get_prop(&ev, "error").as_string().unwrap_or_default();
            if codigo != "aborted" && codigo != "no-speech" {
                let _ = erro.try_set(Some(crate::tf!("ditado: {codigo}", "dictation: {codigo}")));
            }
        });
        let ao_fim = Closure::<dyn FnMut(JsValue)>::new(move |_| {
            let _ = ouvindo.try_set(false);
        });
        set("onresult", ao_resultado.as_ref().clone());
        set("onerror", ao_erro.as_ref().clone());
        set("onend", ao_fim.as_ref().clone());
        let comecou = get_prop(&rec, "start")
            .dyn_into::<js_sys::Function>()
            .is_ok_and(|f| f.call0(&rec).is_ok());
        if !comecou {
            erro.set(Some(
                crate::t!("o ditado não começou", "dictation did not start").into(),
            ));
            return;
        }
        escuta.with_value(|e| {
            let mut e = e.borrow_mut();
            e.parar();
            e.reconhecimento = Some(rec);
            e.callbacks = vec![ao_resultado, ao_erro, ao_fim];
        });
        erro.set(None);
        ouvindo.set(true);
    };
    view! {
        <button
            class="chat-ditado-btn"
            class:ouvindo=move || ouvindo.get()
            aria-pressed=move || ouvindo.get().to_string()
            aria-label=move || if ouvindo.get() {
                crate::t!("Parar o ditado", "Stop dictation")
            } else {
                crate::t!("Ditar a mensagem", "Dictate the message")
            }
            title=move || erro.get().unwrap_or_default()
            on:click=alternar
            disabled=move || desligado.get()
        >
            <i class="ph ph-microphone" aria-hidden="true"></i>
        </button>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junta_o_falado_ao_que_ja_estava() {
        assert_eq!(juntar("Revise o", "arquivo novo"), "Revise o arquivo novo");
        assert_eq!(juntar("", " oi "), "oi");
        assert_eq!(juntar("já escrito  ", ""), "já escrito");
    }
}
