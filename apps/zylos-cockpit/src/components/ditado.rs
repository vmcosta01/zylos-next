//! Ditado no chat (F37.22): o botão do microfone escreve na caixa de mensagem o que a pessoa
//! fala. Quem transcreve é o próprio zylos (F97, [`super::ouvir`]) ou, sem o modelo dele e com o
//! painel em inglês, o `SpeechRecognition` do navegador, o mesmo do painel de voz. Nada é
//! enviado sozinho: a pessoa confere e manda.

use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::*;
use wasm_bindgen::{closure::Closure, JsCast, JsValue};

use super::ouvir::{Falta, Ouvido};
use super::voice_panel::{get_prop, recognition_ctor, transcript_of};

/// O texto da caixa com o falado novo no lugar do anterior (`antes`, o último trecho que o
/// ditado escreveu). Se a pessoa mexeu na caixa e o trecho não está mais no fim, o falado
/// entra no fim, sem apagar o que ela escreveu.
pub fn trocar_falado(atual: &str, antes: &str, falado: &str) -> String {
    let base = if !antes.is_empty() && atual.trim_end().ends_with(antes) {
        &atual.trim_end()[..atual.trim_end().len() - antes.len()]
    } else {
        atual
    };
    juntar(base, falado)
}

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
    ouvido: Option<Ouvido>,
}

impl Escuta {
    /// Para e solta os avisos da escuta: um `onend` atrasado de uma escuta velha não mexe na
    /// nova.
    fn parar(&mut self) {
        if let Some(r) = self.reconhecimento.take() {
            for k in ["onresult", "onerror", "onend"] {
                let _ = js_sys::Reflect::set(&r, &JsValue::from_str(k), &JsValue::UNDEFINED);
            }
            if let Ok(f) = get_prop(&r, "abort").dyn_into::<js_sys::Function>() {
                let _ = f.call0(&r);
            }
        }
        self.callbacks.clear();
        self.ouvido = None;
    }
}

/// O erro do navegador em palavras.
fn erro_em_palavras(codigo: &str) -> String {
    match codigo {
        "not-allowed" | "service-not-allowed" => crate::t!(
            "o navegador não deu acesso ao microfone",
            "the browser denied microphone access"
        )
        .to_string(),
        "audio-capture" => {
            crate::t!("nenhum microfone encontrado", "no microphone found").to_string()
        }
        "network" => crate::t!(
            "o ditado precisa de internet neste navegador",
            "dictation needs internet in this browser"
        )
        .to_string(),
        _ => crate::tf!("o ditado parou ({codigo})", "dictation stopped ({codigo})"),
    }
}

#[component]
pub fn Ditado(texto: RwSignal<String>, #[prop(into)] desligado: Signal<bool>) -> impl IntoView {
    let ouvindo = RwSignal::new(false);
    // Abrindo o microfone ou esperando o último trecho: o botão não aceita outro toque.
    let ocupado = RwSignal::new(false);
    let erro = RwSignal::new(None::<String>);
    let escuta = StoredValue::new_local(Rc::new(RefCell::new(Escuta::default())));
    on_cleanup(move || {
        let _ = escuta.try_with_value(|e| e.borrow_mut().parar());
    });
    let parar = move || {
        escuta.with_value(|e| e.borrow_mut().parar());
        ouvindo.set(false);
        ocupado.set(false);
    };
    // A caixa desligou (enviando, trocou de bot): o microfone para junto.
    Effect::new(move |_| {
        if desligado.get() && (ouvindo.get_untracked() || ocupado.get_untracked()) {
            parar();
        }
    });
    // O último trecho que o ditado escreveu: o novo resultado troca só ele.
    let escrever = move || {
        let escrito = RefCell::new(String::new());
        move |falado: &str| {
            let antes = escrito.replace(falado.trim().to_string());
            let _ = texto.try_update(|t| *t = trocar_falado(t, &antes, falado));
        }
    };
    let pelo_navegador = move || {
        let Some(ctor) = recognition_ctor() else {
            erro.set(Some(
                crate::t!(
                    "para ditar aqui, baixe o modelo de fala no computador: zylos fala baixar",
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
        let escreve = escrever();
        let ao_resultado = Closure::<dyn FnMut(JsValue)>::new(move |ev: JsValue| {
            escreve(&transcript_of(&ev));
        });
        let ao_erro = Closure::<dyn FnMut(JsValue)>::new(move |ev: JsValue| {
            let codigo = get_prop(&ev, "error").as_string().unwrap_or_default();
            if codigo != "aborted" && codigo != "no-speech" {
                let _ = erro.try_set(Some(erro_em_palavras(&codigo)));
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
        ouvindo.set(true);
    };
    let pelo_zylos = move || async move {
        ocupado.set(true);
        let aberto = Ouvido::abrir(escrever(), move |falha| {
            let _ = erro.try_set(falha);
            let _ = ouvindo.try_set(false);
            let _ = ocupado.try_set(false);
        })
        .await;
        // A tela fechou, ou a caixa desligou, enquanto o microfone abria: ele fecha aqui.
        if ocupado.try_get_untracked() != Some(true) {
            return;
        }
        ocupado.set(false);
        match aberto {
            Ok(o) => {
                escuta.with_value(|e| e.borrow_mut().ouvido = Some(o));
                ouvindo.set(true);
            }
            Err(Falta::SemMotor) => pelo_navegador(),
            Err(Falta::Outro(motivo)) => erro.set(Some(motivo)),
        }
    };
    let alternar = move |_| {
        if ocupado.get_untracked() {
            return;
        }
        if ouvindo.get_untracked() {
            let do_zylos = escuta.with_value(|e| {
                let e = e.borrow();
                e.ouvido.as_ref().map(Ouvido::parar).is_some()
            });
            if do_zylos {
                // O aviso do fim solta o botão, com o último trecho já na caixa.
                ouvindo.set(false);
                ocupado.set(true);
            } else {
                parar();
            }
            return;
        }
        erro.set(None);
        // O modelo do zylos aqui é o de português.
        if crate::i18n::ingles() {
            pelo_navegador();
        } else {
            leptos::task::spawn_local(pelo_zylos());
        }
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
            type="button"
            on:click=alternar
            aria-busy=move || ocupado.get().to_string()
            disabled=move || desligado.get()
        >
            <i class="ph ph-microphone" aria-hidden="true"></i>
        </button>
        <span class="chat-ditado-erro" role="status" aria-live="polite">
            {move || erro.get().unwrap_or_default()}
        </span>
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
        // O resultado novo troca o trecho anterior do ditado.
        assert_eq!(trocar_falado("Oi bom", "bom", "bom dia"), "Oi bom dia");
        // A pessoa editou no meio: o falado vai para o fim sem apagar nada.
        assert_eq!(
            trocar_falado("Oi, editei", "bom", "bom dia"),
            "Oi, editei bom dia"
        );
        assert_eq!(trocar_falado("", "", "olá"), "olá");
    }
}
