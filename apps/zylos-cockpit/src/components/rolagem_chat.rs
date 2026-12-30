//! A parte de navegador da lista do chat (F62.6): quem rola (a própria lista ou a página,
//! conforme a casca), onde a pessoa está e a altura de cada mensagem desenhada. A conta fica
//! em [`crate::lista_virtual`].

use leptos::prelude::*;
use wasm_bindgen::prelude::Closure;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

/// Quem tem a barra de rolagem.
pub(crate) enum Caixa {
    /// A lista rola por dentro (`overflow-y: auto` com conteúdo maior que ela).
    Lista(HtmlElement),
    /// A página inteira rola (casca v2.1).
    Pagina,
}

impl Caixa {
    pub(crate) fn de(lista: &HtmlElement) -> Self {
        let rola = web_sys::window()
            .and_then(|w| w.get_computed_style(lista).ok().flatten())
            .and_then(|s| s.get_property_value("overflow-y").ok())
            .is_some_and(|o| o == "auto" || o == "scroll");
        if rola && lista.scroll_height() > lista.client_height() + 1 {
            Caixa::Lista(lista.clone())
        } else {
            Caixa::Pagina
        }
    }

    /// `(rolagem, visível)`: quanto do topo de `origem` já passou do topo da área visível, e a
    /// altura da área visível.
    pub(crate) fn geometria(&self, origem: &Element) -> (f64, f64) {
        let topo = origem.get_bounding_client_rect().top();
        match self {
            Caixa::Lista(l) => {
                let area = l.get_bounding_client_rect().top();
                (area - topo, f64::from(l.client_height()))
            }
            Caixa::Pagina => {
                let alto = web_sys::window()
                    .and_then(|w| w.inner_height().ok())
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);
                (-topo, alto)
            }
        }
    }

    /// A pessoa está no fim (com a tolerância de [`crate::lista_virtual::TOLERANCIA_FIM`]).
    pub(crate) fn no_fim(&self) -> bool {
        let falta = match self {
            Caixa::Lista(l) => l.scroll_height() - l.scroll_top() - l.client_height(),
            Caixa::Pagina => {
                let Some(w) = web_sys::window() else {
                    return true;
                };
                let total = w
                    .document()
                    .and_then(|d| d.document_element())
                    .map(|e| e.scroll_height())
                    .unwrap_or(0);
                let y = w.scroll_y().unwrap_or(0.0);
                let alto = w
                    .inner_height()
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);
                return f64::from(total) - y - alto <= crate::lista_virtual::TOLERANCIA_FIM;
            }
        };
        f64::from(falta) <= crate::lista_virtual::TOLERANCIA_FIM
    }

    /// Rola `delta` px (positivo desce). Ignora menos de meio pixel.
    pub(crate) fn rolar_por(&self, delta: f64) {
        if delta.abs() < 0.5 {
            return;
        }
        match self {
            Caixa::Lista(l) => l.set_scroll_top(l.scroll_top() + delta.round() as i32),
            Caixa::Pagina => {
                if let Some(w) = web_sys::window() {
                    w.scroll_by_with_x_and_y(0.0, delta);
                }
            }
        }
    }

    pub(crate) fn ao_fim(&self) {
        match self {
            Caixa::Lista(l) => l.set_scroll_top(l.scroll_height()),
            Caixa::Pagina => {
                if let Some(w) = web_sys::window() {
                    let fim = w
                        .document()
                        .and_then(|d| d.document_element())
                        .map(|e| e.scroll_height())
                        .unwrap_or(0);
                    w.scroll_to_with_x_and_y(0.0, f64::from(fim));
                }
            }
        }
    }
}

/// `(índice, altura)` de cada mensagem desenhada (`[data-i]`) dentro de `coluna`.
pub(crate) fn medidas(coluna: &Element) -> Vec<(usize, f64)> {
    let Ok(lista) = coluna.query_selector_all("[data-i]") else {
        return Vec::new();
    };
    (0..lista.length())
        .filter_map(|k| lista.item(k)?.dyn_into::<Element>().ok())
        .filter_map(|el| {
            let i = el.get_attribute("data-i")?.parse().ok()?;
            Some((i, el.get_bounding_client_rect().height()))
        })
        .collect()
}

/// Chama `f` a cada rolagem do elemento. O `on:scroll` do Leptos solta a função ao fechar a tela
/// sem tirar o ouvinte, e a rolagem que já estava na fila do navegador dava erro.
pub fn ao_rolar(alvo: NodeRef<leptos::html::Div>, f: impl Fn() + 'static) {
    let guardado = StoredValue::new_local(None);
    alvo.on_load(move |el| {
        let ouvinte = Closure::<dyn FnMut()>::new(f);
        let _ = el.add_event_listener_with_callback("scroll", ouvinte.as_ref().unchecked_ref());
        guardado.set_value(Some((el, ouvinte)));
    });
    on_cleanup(move || {
        if let Some((el, ouvinte)) = guardado.try_update_value(Option::take).flatten() {
            let ouvinte = ouvinte.as_ref().unchecked_ref();
            let _ = el.remove_event_listener_with_callback("scroll", ouvinte);
        }
    });
}

/// Como [`ao_rolar`], mas entrega o evento (a planilha lê de quem veio a rolagem).
///
/// O navegador só avisa da rolagem no quadro seguinte. Com `on:scroll`, o Leptos solta a função
/// sem tirar o ouvinte, e trocar de aba logo depois de rolar chamava uma função já solta.
pub(crate) fn ouvir_rolagem(
    no: NodeRef<leptos::html::Div>,
    ao_rolar: impl Fn(web_sys::Event) + 'static,
) {
    let funcao = Closure::<dyn Fn(web_sys::Event)>::new(ao_rolar);
    let ouvinte = StoredValue::new_local((funcao, None::<web_sys::HtmlDivElement>));
    Effect::new(move |_| {
        // Pode rodar com o componente já desmontado: aí o `ouvinte` não existe mais, e nada é ligado.
        let Some(el) = no.try_get().flatten() else {
            return;
        };
        ouvinte.try_update_value(|(f, onde)| {
            let f = f.as_ref().unchecked_ref();
            if let Some(antigo) = onde.take() {
                let _ = antigo.remove_event_listener_with_callback("scroll", f);
            }
            let _ = el.add_event_listener_with_callback("scroll", f);
            *onde = Some(el);
        });
    });
    on_cleanup(move || {
        ouvinte.try_update_value(|(f, onde)| {
            if let Some(el) = onde.take() {
                let _ =
                    el.remove_event_listener_with_callback("scroll", f.as_ref().unchecked_ref());
            }
        });
    });
}
