//! A fila de frases que o bot fala na conversa por voz (F102): uma atrás da outra, com a próxima
//! já sendo feita, e calando no meio da palavra quando a pessoa pede.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use js_sys::Promise;
use leptos::task::spawn_local;
use wasm_bindgen_futures::JsFuture;
use web_sys::{HtmlMediaElement, SpeechSynthesisUtterance};

use super::voice_panel::{cancel_speech, pedir_audio, speak, Quem};

/// Por quanto tempo uma frase terminada ainda pode voltar como eco.
const ECO_MS: f64 = 4_000.0;

#[derive(Clone)]
enum Som {
    Zylos(HtmlMediaElement),
    /// Guardada aqui porque o navegador pode jogá-la fora antes do fim.
    Navegador(#[allow(dead_code, reason = "só mantém a fala viva")] SpeechSynthesisUtterance),
}

struct Estado {
    bot: String,
    fila: RefCell<VecDeque<String>>,
    /// Muda a cada `calar`: a tarefa antiga percebe e sai sem tocar.
    geracao: Cell<u32>,
    trabalhando: Cell<bool>,
    tocando: RefCell<Option<Som>>,
    /// O que começou a falar e quando terminou (`None`: ainda não).
    ditas: RefCell<VecDeque<(String, Option<f64>)>>,
    volume: Cell<f64>,
    velocidade: Cell<f32>,
}

#[derive(Clone)]
pub struct Boca(Rc<Estado>);

impl Boca {
    pub fn nova(bot: String) -> Self {
        Self(Rc::new(Estado {
            bot,
            fila: RefCell::default(),
            geracao: Cell::new(0),
            trabalhando: Cell::new(false),
            tocando: RefCell::default(),
            ditas: RefCell::default(),
            volume: Cell::new(1.0),
            velocidade: Cell::new(1.0),
        }))
    }

    /// Põe a frase no fim da fila.
    pub fn dizer(&self, frase: String) {
        self.0.fila.borrow_mut().push_back(frase);
        if !self.0.trabalhando.replace(true) {
            let (e, geracao) = (self.0.clone(), self.0.geracao.get());
            spawn_local(async move {
                e.falar_a_fila(geracao).await;
                if e.geracao.get() == geracao {
                    e.trabalhando.set(false);
                }
            });
        }
    }

    /// Para no meio da palavra e esquece o que faltava.
    pub fn calar(&self) {
        self.0.geracao.set(self.0.geracao.get().wrapping_add(1));
        self.0.trabalhando.set(false);
        self.0.fila.borrow_mut().clear();
        match self.0.tocando.take() {
            Some(Som::Zylos(audio)) => {
                let _ = audio.pause();
            }
            Some(Som::Navegador(_)) => cancel_speech(),
            None => {}
        }
        self.0.terminou_a_frase();
    }

    pub fn volume(&self, v: f64) {
        self.0.volume.set(v);
        self.0.ajustar();
    }

    pub fn velocidade(&self, v: f32) {
        if self.0.velocidade.replace(v) != v {
            self.0.ajustar();
        }
    }

    /// A voz está saindo agora.
    pub fn tocando(&self) -> bool {
        self.0.tocando.borrow().is_some()
    }

    /// A frase atual e as que acabaram há pouco, para reconhecer o próprio eco.
    pub fn dito(&self) -> String {
        let agora = js_sys::Date::now();
        let mut ditas = self.0.ditas.borrow_mut();
        ditas.retain(|(_, fim)| fim.is_none_or(|f| agora - f < ECO_MS));
        let frases: Vec<&str> = ditas.iter().map(|(f, _)| f.as_str()).collect();
        frases.join(" ")
    }
}

impl Estado {
    /// A voz do navegador não muda de volume no meio da frase.
    fn ajustar(&self) {
        if let Some(Som::Zylos(audio)) = self.tocando.borrow().as_ref() {
            audio.set_volume(self.volume.get());
            audio.set_playback_rate(f64::from(self.velocidade.get()));
        }
    }

    fn terminou_a_frase(&self) {
        if let Some((_, fim)) = self.ditas.borrow_mut().back_mut() {
            fim.get_or_insert_with(js_sys::Date::now);
        }
    }

    async fn proximo(&self) -> Option<(String, Result<HtmlMediaElement, String>)> {
        let frase = self.fila.borrow_mut().pop_front()?;
        let audio = pedir_audio(&frase, Quem::Bot(&self.bot)).await;
        Some((frase, audio))
    }

    async fn falar_a_fila(&self, geracao: u32) {
        let atual = || self.geracao.get() == geracao;
        let mut pronta = None;
        loop {
            let proxima = match pronta.take() {
                Some(p) => Some(p),
                None => self.proximo().await,
            };
            let Some((frase, audio)) = proxima.filter(|_| atual()) else {
                return;
            };
            let Some(fim) = self.tocar(&frase, audio).await.filter(|_| atual()) else {
                if atual() {
                    continue;
                }
                return;
            };
            pronta = self.proximo().await;
            let _ = JsFuture::from(fim).await;
            if !atual() {
                return;
            }
            self.tocando.take();
            self.terminou_a_frase();
        }
    }

    /// Começa a tocar e volta a promessa do fim; `None` se nenhuma das vozes saiu.
    async fn tocar(&self, frase: &str, audio: Result<HtmlMediaElement, String>) -> Option<Promise> {
        let geracao = self.geracao.get();
        if let Ok(audio) = audio {
            // `pause` vem no cancelamento e também logo antes do fim.
            let fim = Promise::new(&mut |pronto, _| {
                audio.set_onpause(Some(&pronto));
                audio.set_onended(Some(&pronto));
                audio.set_onerror(Some(&pronto));
            });
            self.comecar(frase, Som::Zylos(audio.clone()));
            self.ajustar();
            let tocou = match audio.play() {
                Ok(p) => JsFuture::from(p).await.is_ok(),
                Err(_) => false,
            };
            if tocou || self.geracao.get() != geracao {
                return Some(fim);
            }
            self.tocando.take();
        }
        let fala = speak(frase, self.velocidade.get()).ok()?;
        let fim = Promise::new(&mut |pronto, _| {
            fala.set_onend(Some(&pronto));
            fala.set_onerror(Some(&pronto));
        });
        self.comecar(frase, Som::Navegador(fala));
        Some(fim)
    }

    fn comecar(&self, frase: &str, som: Som) {
        *self.tocando.borrow_mut() = Some(som);
        self.ditas.borrow_mut().push_back((frase.to_string(), None));
    }
}
