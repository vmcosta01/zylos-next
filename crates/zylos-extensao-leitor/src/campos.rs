//! Preencher, escolher e marcar. O que vale é o que ficou no campo depois de a página reagir.

use std::cell::Cell;
use std::rc::Rc;

use js_sys::{Function, Promise, Reflect};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    Document, Element, Event, EventInit, EventTarget, HtmlElement, HtmlInputElement,
    HtmlOptionElement, HtmlSelectElement, HtmlTextAreaElement, Window,
};
use zylos_extensao_nucleo::acao::releitura;

use crate::controles::destino_do_formulario;

pub(crate) const OUTRO_TIPO: &str = "o controle mudou de tipo";

/// Tempo para a página reagir antes de conferir.
const REACAO: i32 = 400;

const SEM_BARREIRA: &str = "não deu para barrar o envio do formulário";

/// Enquanto existe, a página não envia formulário. `form.submit()` não avisa com `submit`, só com
/// `navigate`. As outras saídas passam: a página que perdeu a sessão leva a pessoa à entrada.
pub(crate) struct Barreira {
    alvos: Vec<(EventTarget, &'static str)>,
    ouvinte: Closure<dyn FnMut(Event)>,
    pegou: Rc<Cell<bool>>,
}

impl Barreira {
    pub(crate) fn erguer(janela: &Window) -> Result<Self, String> {
        let pegou = Rc::new(Cell::new(false));
        let marca = Rc::clone(&pegou);
        let documento = janela.document().ok_or(SEM_BARREIRA)?;
        let ouvinte = Closure::<dyn FnMut(Event)>::new(move |evento: Event| {
            if evento.type_() == "navigate" && !leva_formulario(&evento, &documento) {
                return;
            }
            evento.prevent_default();
            evento.stop_immediate_propagation();
            marca.set(true);
        });
        let navegacao = Reflect::get(janela, &"navigation".into())
            .ok()
            .and_then(|n| n.dyn_into::<EventTarget>().ok())
            .ok_or(SEM_BARREIRA)?;
        let barreira = Self {
            alvos: vec![(janela.clone().into(), "submit"), (navegacao, "navigate")],
            ouvinte,
            pegou,
        };
        for (alvo, tipo) in &barreira.alvos {
            alvo.add_event_listener_with_callback_and_bool(tipo, barreira.funcao(), true)
                .map_err(|_| SEM_BARREIRA)?;
        }
        Ok(barreira)
    }

    fn funcao(&self) -> &Function {
        self.ouvinte.as_ref().unchecked_ref()
    }

    pub(crate) fn pegou(&self) -> bool {
        self.pegou.get()
    }
}

impl Drop for Barreira {
    fn drop(&mut self) {
        for (alvo, tipo) in &self.alvos {
            let _ = alvo.remove_event_listener_with_callback_and_bool(tipo, self.funcao(), true);
        }
    }
}

/// A saída leva um formulário? No `post` o navegador conta. No `get` não: só dá para comparar o
/// endereço com o dos formulários da página.
fn leva_formulario(evento: &Event, documento: &Document) -> bool {
    let ler = |de: &JsValue, nome: &str| Reflect::get(de, &nome.into()).unwrap_or_default();
    if ler(evento, "formData").is_truthy() {
        return true;
    }
    let destino = ler(evento, "destination");
    if ler(&destino, "sameDocument").is_truthy() {
        return false;
    }
    let url = ler(&destino, "url").as_string().unwrap_or_default();
    let Some((endereco, _)) = url.split_once('?') else {
        return false;
    };
    let formularios = documento.forms();
    (0..formularios.length())
        .filter_map(|n| formularios.item(n))
        .filter(|f| {
            f.get_attribute("method")
                .is_none_or(|m| !m.eq_ignore_ascii_case("post"))
        })
        .any(|f| sem_consulta(&destino_do_formulario(&f)) == endereco)
}

fn sem_consulta(url: &str) -> &str {
    url.split(['?', '#']).next().unwrap_or_default()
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

/// Escreve e devolve o valor que o campo tem de mostrar.
pub(crate) fn preencher(elemento: &Element, pedido: &str) -> Result<String, String> {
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
    Ok(valor)
}

pub(crate) fn conferir_texto(elemento: &Element, valor: &str) -> Result<String, String> {
    let entrada = elemento.dyn_ref::<HtmlInputElement>();
    let area = elemento.dyn_ref::<HtmlTextAreaElement>();
    let lido = entrada
        .map(HtmlInputElement::value)
        .or_else(|| area.map(HtmlTextAreaElement::value))
        .unwrap_or_default();
    releitura(valor, &lido)?;
    Ok(lido)
}

pub(crate) fn escolher(elemento: &Element, pedido: &str) -> Result<(), String> {
    let lista = elemento.dyn_ref::<HtmlSelectElement>().ok_or(OUTRO_TIPO)?;
    if lista.multiple() {
        // Pôr uma opção tiraria as outras que a pessoa já marcou.
        return Err("esta lista aceita várias opções; escolha você".to_string());
    }
    let mut iguais =
        (0..lista.length()).filter(|i| opcao(lista, *i).as_deref() == Some(pedido.trim()));
    let indice = iguais.next().ok_or("a opção não existe mais")? as i32;
    if iguais.next().is_some() {
        return Err("há duas opções com este texto".to_string());
    }
    focar(lista, true);
    lista.set_selected_index(indice);
    avisar(lista);
    focar(lista, false);
    Ok(())
}

pub(crate) fn conferir_escolha(elemento: &Element, pedido: &str) -> Result<String, String> {
    let lista = elemento.dyn_ref::<HtmlSelectElement>().ok_or(OUTRO_TIPO)?;
    let escolhida = u32::try_from(lista.selected_index()).ok();
    escolhida
        .and_then(|i| opcao(lista, i))
        .filter(|texto| texto == pedido.trim())
        .ok_or_else(|| "a lista ficou com outra opção".to_string())
}

fn opcao(lista: &HtmlSelectElement, indice: u32) -> Option<String> {
    let opcao = lista.item(indice)?.dyn_into::<HtmlOptionElement>().ok()?;
    let apagada = opcao.matches(":disabled").unwrap_or(true);
    (!apagada).then(|| opcao.text().trim().to_string())
}

pub(crate) fn marcar(elemento: &Element, marcado: bool) -> Result<(), String> {
    let caixa = elemento.dyn_ref::<HtmlInputElement>().ok_or(OUTRO_TIPO)?;
    if caixa.checked() != marcado {
        caixa.click();
    }
    Ok(())
}

pub(crate) fn conferir_marca(elemento: &Element, marcado: bool) -> Result<String, String> {
    let caixa = elemento.dyn_ref::<HtmlInputElement>().ok_or(OUTRO_TIPO)?;
    if caixa.checked() != marcado {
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
