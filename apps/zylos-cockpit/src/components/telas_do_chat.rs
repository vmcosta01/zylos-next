//! O lugar das telas ao vivo na conversa (F85.8).
//!
//! Aqui, no módulo principal, só se separa a cerca ```openui do resto da resposta e se guarda um
//! elemento da página para cada tela. O leitor e o desenho (`tela_viva`) vêm do módulo extras,
//! carregado quando aparece a primeira tela: no principal eles passavam o limite de 1 MB.
//!
//! Os dois módulos não dividem memória. O programa vai em atributos do elemento, com um aviso a
//! cada mudança, e a mensagem de um botão volta num evento do mesmo elemento.

use std::any::Any;
use std::collections::HashMap;

use leptos::html::Div;
use leptos::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use zylos_telas::texto::{pedacos, Pedaco};

use super::extra_host::ExtraPorChave;

/// A chave do painel no módulo extras.
pub const CHAVE: &str = "tela-viva";
/// Aviso, no elemento da tela, de que o texto dela mudou.
pub const MUDOU: &str = "zylos-tela-mudou";
/// A tela manda `detail` ao bot, como se a pessoa tivesse digitado.
pub const FALAR: &str = "zylos-tela-falar";

type Chave = (Option<String>, usize, usize);

/// As telas abertas, pela conversa, pela mensagem e pela ordem nela. Somem junto com o chat.
#[derive(Clone, Copy)]
pub struct Telas {
    abertas: StoredValue<HashMap<Chave, Aberta>, LocalStorage>,
    /// Dono das telas no Leptos: o chat. Sem isto seria o pedaço da conversa que as desenhou,
    /// e elas seriam desmontadas a cada mensagem nova.
    dono: StoredValue<Owner>,
}

impl Default for Telas {
    fn default() -> Self {
        Self {
            abertas: StoredValue::new_local(HashMap::new()),
            dono: StoredValue::new(Owner::new()),
        }
    }
}

/// De que mensagem é a tela, e com quem ela fala.
#[derive(Clone)]
pub struct Lugar {
    pub telas: Telas,
    pub conversa: Option<String>,
    pub mensagem: usize,
    pub bot: String,
    /// Manda uma mensagem da pessoa para o bot, como se ela tivesse digitado.
    pub falar: Callback<String>,
}

/// Uma tela aberta: o elemento dela fica o mesmo quando a conversa é desenhada de novo, e com
/// ele o que a pessoa preencheu.
struct Aberta {
    lugar: web_sys::HtmlElement,
    programa: String,
    terminou: bool,
    bot: String,
    /// Soltar isto desmonta a tela no módulo extras.
    _montada: Box<dyn Any>,
    _ouvinte: Closure<dyn FnMut(web_sys::CustomEvent)>,
}

/// A resposta do bot com as telas no lugar das cercas; `prosa` desenha o resto.
pub fn partes_da_resposta(
    texto: &str,
    terminou: bool,
    lugar: &Lugar,
    prosa: impl Fn(&str) -> AnyView,
) -> AnyView {
    let partes = pedacos(texto)
        .into_iter()
        .enumerate()
        .map(|(n, p)| match p {
            Pedaco::Prosa(t) => prosa(&t),
            Pedaco::Tela(programa, fechada) => {
                match lugar.abrir(n, programa, fechada || terminou) {
                    Some(tela) => encaixe(tela),
                    None => ().into_any(),
                }
            }
        });
    partes.collect_view().into_any()
}

/// O foco puxaria a rolagem até o campo, longe da mensagem que acabou de chegar.
fn focar_sem_rolar(campo: &web_sys::HtmlElement) {
    let opcoes = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&opcoes, &"preventScroll".into(), &true.into());
    let focar = js_sys::Reflect::get(campo, &"focus".into());
    if let Some(focar) = focar
        .ok()
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
    {
        let _ = focar.call1(campo, &opcoes);
    }
}

/// Põe o elemento guardado dentro do pedaço da conversa que acabou de ser desenhado. Mudar de
/// lugar tira o foco do campo em que a pessoa digita, e a tecla seguinte se perderia: ele volta.
fn encaixe(tela: web_sys::HtmlElement) -> AnyView {
    let aqui = NodeRef::<Div>::new();
    let com_foco = document()
        .active_element()
        .filter(|a| tela.contains(Some(a)))
        .and_then(|a| a.dyn_into::<web_sys::HtmlElement>().ok());
    let tela = StoredValue::new_local((tela, com_foco));
    aqui.on_load(move |el| {
        tela.with_value(|(t, com_foco)| {
            let _ = el.append_child(t);
            if let Some(campo) = com_foco {
                focar_sem_rolar(campo);
            }
        });
    });
    view! { <div node_ref=aqui></div> }.into_any()
}

impl Lugar {
    /// A tela `n` da mensagem, já com este texto. O mesmo texto de novo não mexe em nada.
    fn abrir(&self, n: usize, programa: String, terminou: bool) -> Option<web_sys::HtmlElement> {
        let chave = (self.conversa.clone(), self.mensagem, n);
        self.telas.abertas.try_update_value(|telas| {
            // Outro programa no mesmo lugar (trocou o bot ou a versão) é outra tela.
            let continua = telas
                .get(&chave)
                .is_some_and(|a| a.bot == self.bot && programa.starts_with(&a.programa));
            if !continua {
                let nova = self
                    .telas
                    .dono
                    .try_with_value(|d| d.with(|| Aberta::nova(&self.bot, self.falar)))??;
                telas.insert(chave.clone(), nova);
            }
            let tela = telas.get_mut(&chave)?;
            tela.escrever(programa, terminou);
            Some(tela.lugar.clone())
        })?
    }
}

impl Aberta {
    fn nova(bot: &str, falar: Callback<String>) -> Option<Self> {
        let lugar: web_sys::HtmlElement = document().create_element("div").ok()?.dyn_into().ok()?;
        let ouvinte = Closure::new(move |ev: web_sys::CustomEvent| {
            if let Some(mensagem) = ev.detail().as_string() {
                falar.run(mensagem);
            }
        });
        let ouvir = lugar.add_event_listener_with_callback(FALAR, ouvinte.as_ref().unchecked_ref());
        ouvir.ok()?;
        let _ = lugar.set_attribute("data-bot", bot);
        let montada = leptos::mount::mount_to(lugar.clone(), || {
            view! { <ExtraPorChave chave=CHAVE /> }
        });
        Some(Self {
            lugar,
            programa: String::new(),
            terminou: false,
            bot: bot.to_string(),
            _montada: Box::new(montada),
            _ouvinte: ouvinte,
        })
    }

    fn escrever(&mut self, programa: String, terminou: bool) {
        if self.programa == programa && self.terminou == terminou {
            return;
        }
        let _ = self.lugar.set_attribute("data-programa", &programa);
        let _ = self
            .lugar
            .set_attribute("data-terminou", if terminou { "sim" } else { "" });
        (self.programa, self.terminou) = (programa, terminou);
        if let Ok(aviso) = web_sys::Event::new(MUDOU) {
            let _ = self.lugar.dispatch_event(&aviso);
        }
    }
}
