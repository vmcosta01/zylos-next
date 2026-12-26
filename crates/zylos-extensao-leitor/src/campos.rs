//! Preencher, escolher e marcar. O que vale é o que ficou no campo depois de a página reagir.

use std::cell::Cell;
use std::rc::Rc;

use js_sys::Promise;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    Element, Event, EventInit, HtmlElement, HtmlInputElement, HtmlOptionElement, HtmlSelectElement,
    HtmlTextAreaElement, Window,
};
use zylos_extensao_nucleo::acao::releitura;

/// Tempo para a página reagir antes de conferir.
const REACAO: i32 = 400;

/// Enquanto existe, nenhum evento `submit` da página passa.
pub(crate) struct Barreira {
    janela: Window,
    ouvinte: Closure<dyn FnMut(Event)>,
    pegou: Rc<Cell<bool>>,
}

impl Barreira {
    pub(crate) fn erguer(janela: &Window) -> Result<Self, String> {
        let pegou = Rc::new(Cell::new(false));
        let marca = Rc::clone(&pegou);
        let ouvinte = Closure::<dyn FnMut(Event)>::new(move |evento: Event| {
            evento.prevent_default();
            evento.stop_immediate_propagation();
            marca.set(true);
        });
        janela
            .add_event_listener_with_callback_and_bool(
                "submit",
                ouvinte.as_ref().unchecked_ref(),
                true,
            )
            .map_err(|_| "não deu para barrar o envio do formulário")?;
        Ok(Self {
            janela: janela.clone(),
            ouvinte,
            pegou,
        })
    }

    pub(crate) fn pegou(&self) -> bool {
        self.pegou.get()
    }
}

impl Drop for Barreira {
    fn drop(&mut self) {
        let _ = self.janela.remove_event_listener_with_callback_and_bool(
            "submit",
            self.ouvinte.as_ref().unchecked_ref(),
            true,
        );
    }
}

/// Dá tempo de a página reagir.
pub(crate) async fn esperar(janela: &Window) {
    let promessa = Promise::new(&mut |pronto, _| {
        let _ = janela.set_timeout_with_callback_and_timeout_and_arguments_0(&pronto, REACAO);
    });
    let _ = JsFuture::from(promessa).await;
}

/// Conta à página que o campo mudou.
pub(crate) fn avisar(elemento: &Element) {
    for tipo in ["input", "change"] {
        let opcoes = EventInit::new();
        opcoes.set_bubbles(true);
        if let Ok(evento) = Event::new_with_event_init_dict(tipo, &opcoes) {
            let _ = elemento.dispatch_event(&evento);
        }
    }
}

/// Escreve e devolve o que ficou no campo.
pub(crate) async fn preencher(
    janela: &Window,
    elemento: &Element,
    pedido: &str,
) -> Result<String, String> {
    let entrada = elemento.dyn_ref::<HtmlInputElement>();
    let area = elemento.dyn_ref::<HtmlTextAreaElement>();
    let valor = match entrada {
        Some(campo) if campo.type_() == "date" => data_iso(pedido).ok_or("data inválida")?,
        _ => pedido.to_string(),
    };
    focar(elemento, true);
    match (entrada, area) {
        (Some(campo), _) => campo.set_value(&valor),
        (_, Some(area)) => area.set_value(&valor),
        _ => return Err("não é campo de texto".to_string()),
    }
    avisar(elemento);
    focar(elemento, false);
    esperar(janela).await;
    if !elemento.is_connected() {
        return Err("a página trocou o campo".to_string());
    }
    let lido = entrada
        .map(HtmlInputElement::value)
        .or_else(|| area.map(HtmlTextAreaElement::value))
        .unwrap_or_default();
    releitura(&valor, &lido)?;
    Ok(lido)
}

pub(crate) async fn escolher(
    janela: &Window,
    lista: &HtmlSelectElement,
    pedido: &str,
) -> Result<String, String> {
    let texto = |i: u32| {
        let opcao = lista.item(i)?.dyn_into::<HtmlOptionElement>().ok()?;
        Some(opcao.text().trim().to_string())
    };
    let mut iguais = (0..lista.length()).filter(|i| texto(*i).as_deref() == Some(pedido.trim()));
    let indice = iguais.next().ok_or("a opção não existe mais")? as i32;
    if iguais.next().is_some() {
        return Err("há duas opções com este texto".to_string());
    }
    focar(lista, true);
    lista.set_selected_index(indice);
    avisar(lista);
    focar(lista, false);
    esperar(janela).await;
    if !lista.is_connected() || lista.selected_index() != indice {
        return Err("a lista ficou com outra opção".to_string());
    }
    Ok(pedido.trim().to_string())
}

pub(crate) async fn marcar(
    janela: &Window,
    caixa: &HtmlInputElement,
    marcado: bool,
) -> Result<String, String> {
    if caixa.checked() != marcado {
        caixa.click();
        esperar(janela).await;
    }
    if !caixa.is_connected() || caixa.checked() != marcado {
        return Err("a caixa voltou ao que era".to_string());
    }
    Ok(if marcado { "marcada" } else { "desmarcada" }.to_string())
}

fn focar(elemento: &Element, foco: bool) {
    if let Some(elemento) = elemento.dyn_ref::<HtmlElement>() {
        let _ = if foco {
            elemento.focus()
        } else {
            elemento.blur()
        };
    }
}

/// "25/12/2026" vira "2026-12-25"; o que já está assim fica.
fn data_iso(pedido: &str) -> Option<String> {
    let pedido = pedido.trim();
    let numeros = |partes: &[&str], tamanhos: [usize; 3]| {
        partes.len() == 3
            && partes
                .iter()
                .zip(tamanhos)
                .all(|(p, n)| p.len() == n && p.bytes().all(|b| b.is_ascii_digit()))
    };
    if numeros(&pedido.split('-').collect::<Vec<_>>(), [4, 2, 2]) {
        return Some(pedido.to_string());
    }
    let partes: Vec<&str> = pedido.split('/').collect();
    match partes.as_slice() {
        [dia, mes, ano] if numeros(&partes, [2, 2, 4]) => Some(format!("{ano}-{mes}-{dia}")),
        _ => None,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn data_vira_a_do_campo() {
        assert_eq!(data_iso("25/12/2026").as_deref(), Some("2026-12-25"));
        assert_eq!(data_iso(" 2026-12-25 ").as_deref(), Some("2026-12-25"));
        for ruim in ["25/12", "5/1/26", "aa/bb/cccc", "", "25-12-2026"] {
            assert_eq!(data_iso(ruim), None, "{ruim}");
        }
    }
}
