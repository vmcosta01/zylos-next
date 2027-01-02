//! VoicePanel — voz real no navegador.
//!
//! Com o modelo de fala do zylos baixado, a conversa é a de [`super::conversa_ao_vivo`]: o som
//! não sai do computador e a pessoa pode falar por cima do bot. O resto deste arquivo é o
//! caminho de reserva, com o reconhecimento do navegador:
//!
//! - Microfone: `navigator.mediaDevices.getUserMedia({audio: true})`
//! - Waveform: `AudioContext` + `AnalyserNode` (barras a partir do espectro real)
//! - Transcrição: `SpeechRecognition` / `webkitSpeechRecognition` (via `js_sys::Reflect`,
//!   a API não é estável no `web-sys`)
//! - Resposta: opcionalmente envia a transcrição para `POST /api/v1/bots/:nome/perguntar`
//!   e lê a resposta com a voz do zylos (`POST /api/v1/voz/falar`) ou, sem ela, com o
//!   `speechSynthesis` do navegador
//!
//! Sem suporte a reconhecimento de voz, o painel mostra
//! [`UNSUPPORTED_MSG`] e não inicia nada.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::{Deserialize, Serialize};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};

use super::conversa_ao_vivo::{Conversa, Tela};
use super::execucao_ao_vivo::{AoVivo, PainelAoVivo};
use super::ouvir::Falta;
use crate::ui_error::user_message;

/// Mensagem quando o navegador não tem SpeechRecognition.
pub const UNSUPPORTED_MSG: &str = "Seu navegador não suporta reconhecimento de voz";

/// Número de barras do waveform.
pub const BAR_COUNT: usize = 24;

/// Estado da sessão de voz
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VoicePhase {
    Idle,
    Listening,
    Processing,
    Speaking,
    Error,
}

impl VoicePhase {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Idle => crate::t!("Aguardando", "Waiting"),
            Self::Listening => crate::t!("Ouvindo...", "Listening..."),
            Self::Processing => crate::t!("Processando...", "Processing..."),
            Self::Speaking => crate::t!("Falando...", "Speaking..."),
            Self::Error => crate::t!("Erro", "Error"),
        }
    }

    pub fn css_class(&self) -> &'static str {
        match self {
            Self::Idle => "voice-phase-idle",
            Self::Listening => "voice-phase-listening",
            Self::Processing => "voice-phase-processing",
            Self::Speaking => "voice-phase-speaking",
            Self::Error => "voice-phase-error",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Self::Idle => "🎙️",
            Self::Listening => "👂",
            Self::Processing => "⏳",
            Self::Speaking => "🔊",
            Self::Error => "⚠️",
        }
    }
}

/// Velocidade de reprodução de voz
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceSpeed {
    Slow,   // 0.75x
    Normal, // 1.0x
    Fast,   // 1.5x
}

impl VoiceSpeed {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Slow => "0.75x",
            Self::Normal => "1.0x",
            Self::Fast => "1.5x",
        }
    }

    /// Valor para `SpeechSynthesisUtterance.rate`.
    pub fn rate(&self) -> f32 {
        match self {
            Self::Slow => 0.75,
            Self::Normal => 1.0,
            Self::Fast => 1.5,
        }
    }

    pub fn next(&self) -> Self {
        match self {
            Self::Slow => Self::Normal,
            Self::Normal => Self::Fast,
            Self::Fast => Self::Slow,
        }
    }
}

/// Reduz o espectro (`getByteFrequencyData`) a `n` barras (média de cada faixa).
pub fn bars_from_spectrum(spectrum: &[u8], n: usize) -> Vec<u8> {
    if n == 0 || spectrum.is_empty() {
        return vec![0; n];
    }
    let chunk = spectrum.len().div_ceil(n);
    (0..n)
        .map(|i| {
            let s =
                &spectrum[(i * chunk).min(spectrum.len())..((i + 1) * chunk).min(spectrum.len())];
            if s.is_empty() {
                0
            } else {
                (s.iter().map(|&v| v as u32).sum::<u32>() / s.len() as u32) as u8
            }
        })
        .collect()
}

#[derive(Deserialize)]
struct BotAnswer {
    resposta: String,
}

pub(crate) fn get_prop(target: &JsValue, key: &str) -> JsValue {
    js_sys::Reflect::get(target, &JsValue::from_str(key)).unwrap_or(JsValue::UNDEFINED)
}

/// Construtor `SpeechRecognition`/`webkitSpeechRecognition`, se existir.
pub(crate) fn recognition_ctor() -> Option<js_sys::Function> {
    let w: JsValue = web_sys::window()?.into();
    ["SpeechRecognition", "webkitSpeechRecognition"]
        .iter()
        .map(|k| get_prop(&w, k))
        .find(|v| v.is_function())
        .map(|v| v.unchecked_into())
}

/// Texto acumulado de um `SpeechRecognitionEvent`.
pub(crate) fn transcript_of(event: &JsValue) -> String {
    let results = get_prop(event, "results");
    let len = get_prop(&results, "length").as_f64().unwrap_or(0.0) as u32;
    let mut out = String::new();
    for i in 0..len {
        let alt = js_sys::Reflect::get_u32(&results, i)
            .and_then(|r| js_sys::Reflect::get_u32(&r, 0))
            .unwrap_or(JsValue::UNDEFINED);
        if let Some(t) = get_prop(&alt, "transcript").as_string() {
            out.push_str(&t);
        }
    }
    out.trim().to_string()
}

fn parar_faixas(fluxo: &web_sys::MediaStream) {
    for f in fluxo.get_tracks().iter() {
        if let Ok(f) = f.dyn_into::<web_sys::MediaStreamTrack>() {
            f.stop();
        }
    }
}

/// Recursos de uma escuta em andamento (liberados em [`VoiceSession::stop`]).
#[derive(Default)]
struct VoiceSession {
    recognition: Option<JsValue>,
    stream: Option<web_sys::MediaStream>,
    audio: Option<web_sys::AudioContext>,
    running: Rc<Cell<bool>>,
    callbacks: Vec<Closure<dyn FnMut(JsValue)>>,
}

impl VoiceSession {
    fn stop(&mut self) {
        self.running.set(false);
        if let Some(r) = self.recognition.take() {
            if let Ok(f) = get_prop(&r, "abort").dyn_into::<js_sys::Function>() {
                let _ = f.call0(&r);
            }
        }
        if let Some(s) = self.stream.take() {
            parar_faixas(&s);
        }
        if let Some(a) = self.audio.take() {
            let _ = a.close();
        }
        self.callbacks.clear();
    }
}

pub(crate) fn speak(text: &str, rate: f32) -> Result<web_sys::SpeechSynthesisUtterance, String> {
    let synth = web_sys::window()
        .ok_or("sem window")?
        .speech_synthesis()
        .map_err(|_| {
            crate::t!(
                "speechSynthesis indisponível",
                "speechSynthesis unavailable"
            )
            .to_string()
        })?;
    let u = web_sys::SpeechSynthesisUtterance::new_with_text(text)
        .map_err(|_| crate::t!("falha ao criar fala", "failed to create speech").to_string())?;
    u.set_lang("pt-BR");
    u.set_rate(rate);
    synth.cancel();
    synth.speak(&u);
    Ok(u)
}

/// O `data:` de um áudio em base64: `UklG` é o "RIFF" do começo de um wav.
pub(crate) fn endereco_do_audio(base64: &str) -> String {
    let tipo = if base64.starts_with("UklG") {
        "wav"
    } else {
        "mpeg"
    };
    format!("data:audio/{tipo};base64,{base64}")
}

/// Tamanho a partir do qual uma parte da fala termina na próxima frase.
const PARTE_DA_FALA: usize = 200;

/// Corta a resposta em partes curtas, no fim de frase ou, numa frase enorme, num espaço: a
/// primeira começa a tocar enquanto a próxima é feita.
fn partes_da_fala(texto: &str) -> Vec<String> {
    let mut partes = Vec::new();
    let mut parte = String::new();
    let mut n = 0;
    let mut anterior = ' ';
    for c in texto.chars() {
        parte.push(c);
        n += 1;
        let fim_de_frase = c == '\n' || (c == ' ' && matches!(anterior, '.' | '!' | '?'));
        if (n >= PARTE_DA_FALA && fim_de_frase) || (n >= 3 * PARTE_DA_FALA && c == ' ') {
            partes.push(std::mem::take(&mut parte));
            n = 0;
        }
        anterior = c;
    }
    partes.push(parte);
    partes.retain(|p| p.contains(char::is_alphanumeric));
    partes
}

#[derive(Deserialize)]
struct AudioDaVoz {
    audio: String,
}

/// Quem fala: a voz de um bot, ou uma voz pelo id (F49.21).
#[derive(Clone, Copy)]
pub(crate) enum Quem<'a> {
    Bot(&'a str),
    Voz(&'a str),
}

pub(crate) async fn pedir_audio(
    texto: &str,
    quem: Quem<'_>,
) -> Result<web_sys::HtmlMediaElement, String> {
    let corpo = match quem {
        Quem::Bot(b) => serde_json::json!({ "texto": texto, "bot": b }),
        Quem::Voz(v) => serde_json::json!({ "texto": texto, "voz": v }),
    };
    let r: AudioDaVoz =
        crate::gateway_http::post_json_detalhado("/api/v1/voz/falar", &corpo).await?;
    let el = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.create_element("audio").ok())
        .and_then(|e| e.dyn_into::<web_sys::HtmlMediaElement>().ok())
        .ok_or("sem áudio")?;
    el.set_src(&endereco_do_audio(&r.audio));
    Ok(el)
}

thread_local! {
    /// O áudio que toca agora e o número da fala: ao cancelar, o número muda e a fala antiga para.
    static TOCANDO: RefCell<Option<web_sys::HtmlMediaElement>> = const { RefCell::new(None) };
    static FALA: Cell<u32> = const { Cell::new(0) };
}

/// Toca uma frase curta com a voz `voz`, no lugar do que estiver tocando.
pub(crate) async fn tocar_amostra(voz: &str, texto: &str) -> Result<(), String> {
    cancel_speech();
    falar_com_a_voz_do_zylos(texto, Quem::Voz(voz), 1.0, || {}).await
}

/// Lê o texto com a voz do zylos. `Err` só antes de a fala começar: aí vale a voz do navegador.
async fn falar_com_a_voz_do_zylos(
    texto: &str,
    quem: Quem<'_>,
    velocidade: f32,
    comecou: impl Fn(),
) -> Result<(), String> {
    use wasm_bindgen_futures::JsFuture;
    let esta = FALA.with(Cell::get);
    let atual = || FALA.with(Cell::get) == esta;
    let partes = partes_da_fala(texto);
    let Some(primeira) = partes.first() else {
        return Ok(());
    };
    let mut audio = pedir_audio(primeira, quem).await?;
    for i in 0..partes.len() {
        if !atual() {
            return Ok(());
        }
        audio.set_playback_rate(velocidade as f64);
        // `pause` vem no cancelamento e também logo antes do fim.
        let fim = js_sys::Promise::new(&mut |pronto, _| {
            audio.set_onpause(Some(&pronto));
            audio.set_onended(Some(&pronto));
            audio.set_onerror(Some(&pronto));
        });
        let tocou = match audio.play() {
            Ok(p) => JsFuture::from(p).await.is_ok(),
            Err(_) => false,
        };
        if !atual() {
            let _ = audio.pause();
            return Ok(());
        }
        if !tocou {
            return if i == 0 {
                Err("o áudio não tocou".into())
            } else {
                Ok(())
            };
        }
        TOCANDO.with(|t| *t.borrow_mut() = Some(audio.clone()));
        if i == 0 {
            comecou();
        }
        let proximo = match partes.get(i + 1) {
            Some(p) => Some(pedir_audio(p, quem).await),
            None => None,
        };
        let _ = JsFuture::from(fim).await;
        match proximo {
            Some(Ok(a)) => audio = a,
            Some(Err(e)) => {
                web_sys::console::warn_1(&format!("voz: {e}").into());
                return Ok(());
            }
            None => {}
        }
    }
    Ok(())
}

pub(crate) fn cancel_speech() {
    FALA.with(|f| f.set(f.get().wrapping_add(1)));
    if let Some(a) = TOCANDO.with(|t| t.borrow_mut().take()) {
        let _ = a.pause();
    }
    if let Some(s) = web_sys::window().and_then(|w| w.speech_synthesis().ok()) {
        s.cancel();
    }
}

async fn abrir_microfone(window: &web_sys::Window) -> Result<web_sys::MediaStream, String> {
    let devices = window.navigator().media_devices().map_err(|_| {
        crate::t!(
            "microfone indisponível neste navegador",
            "microphone unavailable in this browser"
        )
        .to_string()
    })?;
    let constraints = web_sys::MediaStreamConstraints::new();
    constraints.set_audio(&JsValue::TRUE);
    let promise = devices
        .get_user_media_with_constraints(&constraints)
        .map_err(|_| crate::t!("microfone indisponível", "microphone unavailable").to_string())?;
    wasm_bindgen_futures::JsFuture::from(promise)
        .await
        .map_err(|_| {
            crate::t!(
                "permissão de microfone negada",
                "microphone permission denied"
            )
            .to_string()
        })
        .map(JsCast::unchecked_into)
}

/// Liga o analisador e anima `bars` até `running` virar `false`. Sem `aberto`, abre o microfone.
async fn start_waveform(
    session: Rc<RefCell<VoiceSession>>,
    bars: RwSignal<Vec<u8>>,
    aberto: Option<web_sys::MediaStream>,
) -> Result<(), String> {
    let window = web_sys::window().ok_or("sem window")?;
    let meu = aberto.is_none();
    let stream = match aberto {
        Some(s) => s,
        None => abrir_microfone(&window).await?,
    };
    let audio = web_sys::AudioContext::new().map_err(|_| {
        crate::t!("AudioContext indisponível", "AudioContext unavailable").to_string()
    })?;
    let source = audio.create_media_stream_source(&stream).map_err(|_| {
        crate::t!("falha ao ler o microfone", "failed to read the microphone").to_string()
    })?;
    let analyser = audio.create_analyser().map_err(|_| {
        crate::t!("AnalyserNode indisponível", "AnalyserNode unavailable").to_string()
    })?;
    analyser.set_fft_size(256);
    source.connect_with_audio_node(&analyser).map_err(|_| {
        crate::t!(
            "falha ao conectar o analisador",
            "failed to connect the analyser"
        )
        .to_string()
    })?;

    let running = {
        let mut s = session.borrow_mut();
        if !s.running.get() {
            // Parado enquanto pedia permissão: libera já.
            if meu {
                parar_faixas(&stream);
            }
            let _ = audio.close();
            return Ok(());
        }
        s.stream = meu.then_some(stream);
        s.audio = Some(audio);
        s.running.clone()
    };

    let mut buf = vec![0u8; analyser.frequency_bin_count() as usize];
    #[allow(
        clippy::type_complexity,
        reason = "o tipo do callback recursivo do analisador é complexo por natureza"
    )]
    let frame: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
    let frame2 = frame.clone();
    *frame2.borrow_mut() = Some(Closure::new(move || {
        if !running.get() {
            bars.set(vec![0; BAR_COUNT]);
            frame.borrow_mut().take();
            return;
        }
        analyser.get_byte_frequency_data(&mut buf);
        bars.set(bars_from_spectrum(&buf, BAR_COUNT));
        if let (Some(w), Some(cb)) = (web_sys::window(), frame.borrow().as_ref()) {
            let _ = w.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }));
    if let Some(cb) = frame2.borrow().as_ref() {
        let _ = window.request_animation_frame(cb.as_ref().unchecked_ref());
    }
    Ok(())
}

#[component]
pub fn VoicePanel() -> impl IntoView {
    let phase = RwSignal::new(VoicePhase::Idle);
    let muted = RwSignal::new(false);
    let speed = RwSignal::new(VoiceSpeed::Normal);
    let transcript = RwSignal::new(String::new());
    let answer = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let bot = RwSignal::new(String::new());
    let bars = RwSignal::new(vec![0u8; BAR_COUNT]);
    let session: Rc<RefCell<VoiceSession>> = Rc::default();
    let session = StoredValue::new_local(session);
    // Mantém a utterance viva até terminar (o navegador pode coletá-la antes do `onend`).
    let utterance = StoredValue::new_local(
        None::<(
            web_sys::SpeechSynthesisUtterance,
            Closure<dyn FnMut(JsValue)>,
        )>,
    );

    // A conversa pelo modelo de fala do zylos, com o microfone sempre aberto.
    let conversa = StoredValue::new_local(None::<Conversa>);
    let conversando = RwSignal::new(false);
    let abrindo = RwSignal::new(false);
    // A cada parada muda: uma conversa que termina de abrir depois disso é solta.
    let vez = StoredValue::new(0u32);
    let execucao = RwSignal::new(None::<AoVivo>);
    let pelo_navegador = RwSignal::new(false);

    let stop_all = move || {
        vez.update_value(|v| *v += 1);
        conversa.set_value(None);
        conversando.set(false);
        session.with_value(|s| s.borrow_mut().stop());
        cancel_speech();
    };
    on_cleanup(stop_all);

    let fail = move |e: String| {
        session.with_value(|s| s.borrow_mut().stop());
        error.set(Some(user_message(&e)));
        phase.set(VoicePhase::Error);
    };

    let respond = move |text: String| {
        let name = bot.get_untracked().trim().to_string();
        if text.is_empty() || name.is_empty() {
            phase.set(VoicePhase::Idle);
            return;
        }
        phase.set(VoicePhase::Processing);
        let esta = FALA.with(Cell::get);
        spawn_local(async move {
            let path = format!("/api/v1/bots/{}/perguntar", crate::auth::url_encode(&name));
            let body = serde_json::json!({ "pergunta": text });
            match crate::gateway_http::post_json::<_, BotAnswer>(&path, &body).await {
                Ok(r) => {
                    answer.set(r.resposta.clone());
                    if muted.get_untracked() || phase.get_untracked() != VoicePhase::Processing {
                        phase.set(VoicePhase::Idle);
                        return;
                    }
                    let velocidade = speed.get_untracked().rate();
                    let falou =
                        falar_com_a_voz_do_zylos(&r.resposta, Quem::Bot(&name), velocidade, || {
                            phase.set(VoicePhase::Speaking)
                        })
                        .await;
                    match falou {
                        // Parada ou trocada no meio, a fase já é de outra fala.
                        Ok(()) => {
                            if FALA.with(Cell::get) == esta
                                && phase.get_untracked() != VoicePhase::Listening
                            {
                                phase.set(VoicePhase::Idle);
                            }
                            return;
                        }
                        Err(e) => {
                            web_sys::console::info_1(&format!("voz do zylos: {e}").into());
                            if phase.get_untracked() != VoicePhase::Processing {
                                return;
                            }
                        }
                    }
                    match speak(&r.resposta, velocidade) {
                        Ok(u) => {
                            phase.set(VoicePhase::Speaking);
                            let on_end = Closure::<dyn FnMut(JsValue)>::new(move |_| {
                                if phase.get_untracked() == VoicePhase::Speaking {
                                    phase.set(VoicePhase::Idle);
                                }
                            });
                            u.set_onend(Some(on_end.as_ref().unchecked_ref()));
                            utterance.set_value(Some((u, on_end)));
                        }
                        Err(e) => fail(e),
                    }
                }
                Err(e) => fail(e),
            }
        });
    };

    let pelo_reconhecimento_do_navegador = move || {
        let Some(ctor) = recognition_ctor() else {
            error.set(Some(UNSUPPORTED_MSG.to_string()));
            return;
        };
        stop_all();
        error.set(None);
        transcript.set(String::new());
        answer.set(String::new());
        let rec = match js_sys::Reflect::construct(&ctor, &js_sys::Array::new()) {
            Ok(r) => r,
            Err(_) => return fail(UNSUPPORTED_MSG.to_string()),
        };
        let set = |k: &str, v: JsValue| {
            let _ = js_sys::Reflect::set(&rec, &JsValue::from_str(k), &v);
        };
        set("lang", JsValue::from_str("pt-BR"));
        set("interimResults", JsValue::TRUE);
        set("continuous", JsValue::FALSE);

        let on_result = Closure::<dyn FnMut(JsValue)>::new(move |ev: JsValue| {
            transcript.set(transcript_of(&ev));
        });
        let on_error = Closure::<dyn FnMut(JsValue)>::new(move |ev: JsValue| {
            let code = get_prop(&ev, "error").as_string().unwrap_or_default();
            if code != "aborted" && code != "no-speech" {
                fail(crate::tf!(
                    "reconhecimento de voz: {code}",
                    "voice recognition: {code}"
                ));
            }
        });
        let on_end = Closure::<dyn FnMut(JsValue)>::new(move |_| {
            session.with_value(|s| s.borrow_mut().stop());
            if phase.get_untracked() == VoicePhase::Listening {
                respond(transcript.get_untracked());
            }
        });
        set("onresult", on_result.as_ref().clone());
        set("onerror", on_error.as_ref().clone());
        set("onend", on_end.as_ref().clone());

        if let Ok(f) = get_prop(&rec, "start").dyn_into::<js_sys::Function>() {
            if f.call0(&rec).is_err() {
                return fail(
                    crate::t!(
                        "não foi possível iniciar o reconhecimento",
                        "could not start recognition"
                    )
                    .into(),
                );
            }
        }
        let shared = session.get_value();
        {
            let mut s = shared.borrow_mut();
            s.running = Rc::new(Cell::new(true));
            s.recognition = Some(rec);
            s.callbacks = vec![on_result, on_error, on_end];
        }
        phase.set(VoicePhase::Listening);
        spawn_local(async move {
            if let Err(e) = start_waveform(shared, bars, None).await {
                web_sys::console::warn_1(&format!("voz: waveform: {e}").into());
                error.set(Some(user_message(&e)));
            }
        });
    };

    let start_listening = move || {
        if abrindo.get_untracked() {
            return;
        }
        stop_all();
        // As regras de parar e corrigir são em português.
        if crate::i18n::ingles() {
            return pelo_reconhecimento_do_navegador();
        }
        error.set(None);
        transcript.set(String::new());
        answer.set(String::new());
        execucao.set(None);
        pelo_navegador.set(false);
        abrindo.set(true);
        let esta = vez.get_value();
        let tela = Tela {
            fase: phase,
            transcricao: transcript,
            resposta: answer,
            erro: error,
            mudo: muted,
            velocidade: speed,
            execucao,
        };
        spawn_local(async move {
            let aberta = Conversa::abrir(tela, bot.get_untracked().trim().to_string()).await;
            if abrindo.try_set(false).is_some() || vez.try_get_value() != Some(esta) {
                return;
            }
            match aberta {
                Ok(c) => {
                    let fluxo = c.fluxo();
                    conversa.set_value(Some(c));
                    conversando.set(true);
                    let shared = session.get_value();
                    shared.borrow_mut().running = Rc::new(Cell::new(true));
                    if let Err(e) = start_waveform(shared, bars, fluxo).await {
                        web_sys::console::warn_1(&format!("voz: waveform: {e}").into());
                    }
                }
                Err(Falta::SemMotor) => {
                    pelo_navegador.set(true);
                    pelo_reconhecimento_do_navegador();
                }
                Err(Falta::Outro(e)) => fail(e),
            }
        });
    };

    let interrupt = move || {
        stop_all();
        phase.set(VoicePhase::Idle);
    };

    view! {
        <div class="voice-panel">
            <div class="voice-panel-header">
                <h3 class="voice-panel-title"><i class="ph ph-microphone" aria-hidden="true"></i>{crate::t!(" Painel de Voz", " Voice panel")}</h3>
            </div>

            {move || pelo_navegador.get().then(|| view! {
                <div class="voice-unsupported" role="status">{crate::t!(
                    "O modelo de fala do zylos não está baixado. Quem escuta agora é o navegador, e o som pode sair deste computador. Para falar por cima do bot, baixe o modelo com `zylos fala baixar`.",
                    "The zylos speech model is not downloaded. The browser is listening now, and the audio may leave this computer. To talk over the bot, download the model with `zylos fala baixar`."
                )}</div>
            })}
            {move || conversando.get().then(|| view! {
                <p class="voice-dica">{crate::t!(
                    "Pode falar por cima: “para” cala, “na verdade, é o outro” corrige e “cancela isso” encerra o trabalho.",
                    "You can talk over the bot."
                )}</p>
            })}
            {move || error.get().map(|e| view! { <div class="voice-error" role="alert">{e}</div> })}

            <div class=move || format!("voice-waveform {}", phase.get().css_class())>
                {move || bars.get().into_iter().map(|v| {
                    let h = 4 + (v as u32 * 60 / 255);
                    view! { <div class="waveform-bar" style=format!("height:{h}px")></div> }
                }).collect_view()}
            </div>

            <div class="voice-phase-indicator">
                <span class="voice-phase-icon">{move || phase.get().icon()}</span>
                <span class="voice-phase-label">{move || phase.get().label()}</span>
            </div>

            <label class="voice-bot">
                {crate::t!("Bot (opcional): ", "Bot (optional): ")}
                <input
                    type="text"
                    placeholder={crate::t!("nome do bot para responder", "bot name to answer")}
                    prop:value=move || bot.get()
                    on:input=move |ev| bot.set(event_target_value(&ev))
                />
            </label>

            <div class="voice-transcript">
                {move || {
                    let t = transcript.get();
                    if t.is_empty() {
                        view! { <span class="voice-transcript-empty">{crate::t!("Nenhuma transcrição ainda.", "No transcription yet.")}</span> }.into_any()
                    } else {
                        view! { <span class="voice-transcript-text">{t}</span> }.into_any()
                    }
                }}
            </div>
            <PainelAoVivo estado=execucao />
            {move || {
                let a = answer.get();
                (!a.is_empty()).then(|| view! { <div class="voice-answer">{a}</div> })
            }}

            <div class="voice-controls">
                <button
                    class="voice-btn voice-btn-primary"
                    on:click=move |_| start_listening()
                    disabled=move || abrindo.get() || conversando.get() || matches!(phase.get(), VoicePhase::Listening | VoicePhase::Processing)
                    title={crate::t!("Iniciar escuta", "Start listening")}
                >
                    <i class="ph ph-microphone" aria-hidden="true"></i>{crate::t!(" Ouvir", " Listen")}
                </button>
                <button
                    class="voice-btn voice-btn-danger"
                    on:click=move |_| interrupt()
                    disabled=move || !conversando.get() && matches!(phase.get(), VoicePhase::Idle | VoicePhase::Error)
                    title={crate::t!("Interromper", "Interrupt")}
                >
                    {crate::t!("⏹ Parar", "⏹ Stop")}
                </button>
                <button
                    class="voice-btn"
                    on:click=move |_| {
                        muted.update(|m| *m = !*m);
                        if muted.get_untracked() {
                            cancel_speech();
                        }
                    }
                    title={crate::t!("Mudo", "Mute")}
                >
                    {move || if muted.get() { {crate::t!("Ativar som", "Unmute")} } else { {crate::t!("Mudo", "Mute")} }}
                </button>
                <button class="voice-btn" on:click=move |_| speed.update(|s| *s = s.next()) title={crate::t!("Velocidade", "Speed")}>
                    {move || speed.get().label().to_string()}
                </button>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bars_from_spectrum_averages() {
        let spec: Vec<u8> = (0..8).map(|i| i * 10).collect();
        assert_eq!(bars_from_spectrum(&spec, 4), vec![5, 25, 45, 65]);
        assert_eq!(bars_from_spectrum(&[], 3), vec![0, 0, 0]);
        assert_eq!(bars_from_spectrum(&[255; 5], 8).len(), 8);
    }

    #[test]
    fn fala_em_partes_sem_perder_texto() {
        let texto = "Uma frase curta. ".repeat(40) + &"palavra ".repeat(200);
        let partes = partes_da_fala(&texto);
        assert_eq!(partes.concat(), texto);
        assert!(partes.len() > 3);
        assert!(partes
            .iter()
            .all(|p| p.chars().count() <= 3 * PARTE_DA_FALA + 10));
        assert!(partes[0].ends_with("curta. "));
        assert_eq!(partes_da_fala("oi"), ["oi"]);
        assert!(partes_da_fala(" ... ").is_empty());
    }

    #[test]
    fn tipo_do_audio() {
        assert!(endereco_do_audio("UklGRg==").starts_with("data:audio/wav;"));
        assert!(endereco_do_audio("SUQz").starts_with("data:audio/mpeg;"));
    }

    #[test]
    fn test_speed_rate_cycle() {
        assert_eq!(VoiceSpeed::Normal.rate(), 1.0);
        assert_eq!(VoiceSpeed::Fast.next(), VoiceSpeed::Slow);
        assert_eq!(VoiceSpeed::Slow.rate(), 0.75);
    }

    #[test]
    fn test_phase_labels() {
        assert_eq!(VoicePhase::Listening.label(), "Ouvindo...");
        assert_eq!(VoicePhase::Error.css_class(), "voice-phase-error");
    }
}
