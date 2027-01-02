//! O ditado transcrito pelo próprio zylos (F97): o som do microfone vai ao gateway em pedaços e
//! volta em texto enquanto a pessoa fala. Sem o modelo baixado ([`Falta::SemMotor`]), quem chama
//! usa o reconhecimento do navegador.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use base64::Engine;
use gloo_timers::future::TimeoutFuture;
use serde::Deserialize;
use serde_json::json;
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{
    AudioContext, AudioContextOptions, AudioProcessingEvent, MediaStream, MediaStreamConstraints,
    MediaStreamTrack, ScriptProcessorNode,
};

use super::ditado::juntar;
use crate::gateway_http::{post_json_detalhado, post_json_detalhado_http};

const TAXA: f32 = 16_000.0;
/// Um quarto de segundo por entrega do navegador.
const QUADRO: u32 = 4096;
/// Maior pedaço num pedido (8 s); o gateway aceita 10.
const MAX_PEDACO: usize = 16_000 * 8;
const INTERVALO_MS: u32 = 250;
/// Na conversa, um vigésimo de segundo por entrega: a voz do bot tem de baixar na hora.
const QUADRO_CONVERSA: u32 = 1024;
const INTERVALO_CONVERSA_MS: u32 = 80;

/// Por que o ditado do zylos não começou.
#[derive(Debug, PartialEq, Eq)]
pub enum Falta {
    /// O modelo não foi baixado, ou o gateway é de antes do ditado.
    SemMotor,
    Outro(String),
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Aviso {
    Final { texto: String, duvidoso: bool },
    Provisorio { texto: String },
    Fim,
    Voz { falando: bool },
    Erro { mensagem: String },
}

#[derive(Deserialize)]
struct Resposta {
    avisos: Vec<Aviso>,
}

#[derive(Deserialize)]
struct Aberta {
    id: String,
}

/// Tudo o que foi dito desde que o microfone abriu.
#[derive(Default)]
struct Falado {
    finais: String,
    provisorio: String,
}

impl Falado {
    fn aplicar(&mut self, aviso: Aviso) -> Result<(), String> {
        match aviso {
            Aviso::Final { texto, duvidoso } => {
                self.finais = juntar(&self.finais, &texto);
                if duvidoso {
                    self.finais.push_str(" «?revisar»");
                }
                self.provisorio.clear();
            }
            Aviso::Provisorio { texto } => self.provisorio = texto,
            Aviso::Voz { .. } | Aviso::Fim => {}
            Aviso::Erro { mensagem } => return Err(mensagem),
        }
        Ok(())
    }

    fn texto(&self) -> String {
        juntar(&self.finais, &self.provisorio)
    }
}

/// O microfone aberto; soltar fecha.
struct Microfone {
    fluxo: MediaStream,
    contexto: AudioContext,
    no: ScriptProcessorNode,
    _ao_som: Closure<dyn FnMut(AudioProcessingEvent)>,
}

impl Drop for Microfone {
    fn drop(&mut self) {
        self.no.set_onaudioprocess(None);
        soltar(&self.fluxo);
        let _ = self.contexto.close();
    }
}

fn soltar(fluxo: &MediaStream) {
    for faixa in fluxo.get_tracks().iter() {
        if let Ok(f) = faixa.dyn_into::<MediaStreamTrack>() {
            f.stop();
        }
    }
}

fn sem_microfone(_: JsValue) -> Falta {
    Falta::Outro(
        crate::t!(
            "não consegui abrir o microfone; confira a permissão",
            "could not open the microphone; check the permission"
        )
        .into(),
    )
}

impl Microfone {
    async fn abrir(som: Rc<RefCell<Vec<i16>>>, quadro: u32) -> Result<Self, Falta> {
        let pedido = MediaStreamConstraints::new();
        // O cancelador de eco do navegador tira do som a voz do próprio bot.
        let audio = js_sys::Object::new();
        for o_que in ["echoCancellation", "noiseSuppression", "autoGainControl"] {
            let _ = js_sys::Reflect::set(&audio, &o_que.into(), &JsValue::TRUE);
        }
        pedido.set_audio(&audio);
        let promessa = web_sys::window()
            .ok_or(JsValue::NULL)
            .and_then(|w| w.navigator().media_devices())
            .and_then(|d| d.get_user_media_with_constraints(&pedido))
            .map_err(sem_microfone)?;
        let fluxo: MediaStream = JsFuture::from(promessa)
            .await
            .map_err(sem_microfone)?
            .unchecked_into();
        Self::ligar(&fluxo, som, quadro).map_err(|e| {
            soltar(&fluxo);
            sem_microfone(e)
        })
    }

    fn ligar(
        fluxo: &MediaStream,
        som: Rc<RefCell<Vec<i16>>>,
        quadro: u32,
    ) -> Result<Self, JsValue> {
        // O navegador converte o som para a taxa que o modelo espera.
        let opcoes = AudioContextOptions::new();
        opcoes.set_sample_rate(TAXA);
        let contexto = AudioContext::new_with_context_options(&opcoes)?;
        let fonte = contexto.create_media_stream_source(fluxo)?;
        // O AudioWorklet, mais novo, exigiria um arquivo JavaScript à parte.
        let no = contexto
            .create_script_processor_with_buffer_size_and_number_of_input_channels_and_number_of_output_channels(quadro, 1, 1)?;
        let ao_som =
            Closure::<dyn FnMut(AudioProcessingEvent)>::new(move |ev: AudioProcessingEvent| {
                let quadro = ev
                    .input_buffer()
                    .and_then(|b| b.get_channel_data(0))
                    .unwrap_or_default();
                som.borrow_mut()
                    .extend(quadro.iter().copied().map(para_i16));
            });
        no.set_onaudioprocess(Some(ao_som.as_ref().unchecked_ref()));
        fonte.connect_with_audio_node(&no)?;
        // Sem chegar à saída, o Chromium não chama o nó; a saída dele é silêncio.
        no.connect_with_audio_node(&contexto.destination())?;
        let _ = contexto.resume();
        Ok(Self {
            fluxo: fluxo.clone(),
            contexto,
            no,
            _ao_som: ao_som,
        })
    }
}

fn para_i16(a: f32) -> i16 {
    (a.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16
}

fn em_base64(pcm: &[i16]) -> String {
    let bytes: Vec<u8> = pcm.iter().flat_map(|a| a.to_le_bytes()).collect();
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

struct Escuta {
    id: String,
    som: Rc<RefCell<Vec<i16>>>,
    microfone: RefCell<Option<Microfone>>,
    /// A tela não quer mais o texto.
    descartada: Cell<bool>,
}

/// Um ditado em andamento. Soltar fecha o microfone e joga fora o que ainda não chegou.
pub struct Ouvido(Rc<Escuta>);

impl Ouvido {
    /// Abre a escuta e o microfone. `ao_texto` recebe tudo o que foi dito até ali; `ao_parar`
    /// vem uma vez, depois do último texto, com o erro se houve.
    pub async fn abrir(
        ao_texto: impl Fn(&str) + 'static,
        ao_parar: impl Fn(Option<String>) + 'static,
    ) -> Result<Self, Falta> {
        let mut falado = Falado::default();
        Self::abrir_como(&json!({}), QUADRO, INTERVALO_MS, ao_parar, move |avisos| {
            let aplicado = avisos.into_iter().try_for_each(|a| falado.aplicar(a));
            ao_texto(&falado.texto());
            aplicado
        })
        .await
    }

    /// Abre a escuta de uma conversa por voz (F102): os avisos chegam um a um e mais depressa,
    /// com [`Aviso::Voz`] quando a pessoa começa e para de falar.
    pub async fn conversar(
        mut ao_aviso: impl FnMut(Aviso) + 'static,
        ao_parar: impl Fn(Option<String>) + 'static,
    ) -> Result<Self, Falta> {
        let corpo = json!({ "conversa": true });
        Self::abrir_como(
            &corpo,
            QUADRO_CONVERSA,
            INTERVALO_CONVERSA_MS,
            ao_parar,
            move |avisos| {
                avisos.into_iter().try_for_each(|a| match a {
                    Aviso::Erro { mensagem } => Err(mensagem),
                    a => {
                        ao_aviso(a);
                        Ok(())
                    }
                })
            },
        )
        .await
    }

    /// O microfone aberto, para o desenho das barras não abrir outro.
    pub fn fluxo(&self) -> Option<MediaStream> {
        self.0.microfone.borrow().as_ref().map(|m| m.fluxo.clone())
    }

    async fn abrir_como(
        corpo: &serde_json::Value,
        quadro: u32,
        intervalo: u32,
        ao_parar: impl Fn(Option<String>) + 'static,
        ao_avisos: impl FnMut(Vec<Aviso>) -> Result<(), String> + 'static,
    ) -> Result<Self, Falta> {
        let aberta: Aberta = post_json_detalhado_http("/api/v1/ouvir", corpo)
            .await
            .map_err(|e| match e.status {
                Some(503 | 404) => Falta::SemMotor,
                _ => Falta::Outro(e.into()),
            })?;
        let som = Rc::new(RefCell::new(Vec::new()));
        // Microfone negado: a escuta aberta vence sozinha no gateway.
        let microfone = Microfone::abrir(som.clone(), quadro).await?;
        let escuta = Rc::new(Escuta {
            id: aberta.id,
            som,
            microfone: RefCell::new(Some(microfone)),
            descartada: Cell::new(false),
        });
        let dela = escuta.clone();
        spawn_local(async move {
            let fim = levar_e_trazer(&dela, intervalo, ao_avisos).await;
            dela.microfone.take();
            if !dela.descartada.get() {
                ao_parar(fim.err());
            }
        });
        Ok(Self(escuta))
    }

    /// Fecha o microfone; o resto do texto ainda chega.
    pub fn parar(&self) {
        self.0.microfone.take();
    }
}

impl Drop for Ouvido {
    fn drop(&mut self) {
        self.0.descartada.set(true);
        self.parar();
    }
}

/// Um pedido por vez, até o microfone fechar e o som acabar.
async fn levar_e_trazer(
    escuta: &Escuta,
    intervalo: u32,
    mut ao_avisos: impl FnMut(Vec<Aviso>) -> Result<(), String>,
) -> Result<(), String> {
    let caminho = format!("/api/v1/ouvir/{}", escuta.id);
    loop {
        let fechado = escuta.microfone.borrow().is_none();
        let (pedaco, sobrou) = {
            let mut som = escuta.som.borrow_mut();
            let n = som.len().min(MAX_PEDACO);
            let pedaco: Vec<i16> = som.drain(..n).collect();
            (pedaco, !som.is_empty())
        };
        let fim = fechado && !sobrou;
        let pedido = json!({ "audio": em_base64(&pedaco), "fim": fim });
        let resposta: Resposta = post_json_detalhado(&caminho, &pedido).await?;
        let avisos = resposta.avisos;
        if !avisos.is_empty() && !escuta.descartada.get() {
            ao_avisos(avisos)?;
        }
        if fim {
            return Ok(());
        }
        if !fechado && !sobrou {
            TimeoutFuture::new(intervalo).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_final_substitui_o_provisorio() {
        let mut f = Falado::default();
        let mut diz = |json: &str| {
            let aviso = serde_json::from_str(json).expect("aviso do gateway");
            f.aplicar(aviso).map(|()| f.texto())
        };
        assert_eq!(
            diz(r#"{"tipo":"provisorio","texto":"bom"}"#),
            Ok("bom".into())
        );
        assert_eq!(
            diz(r#"{"tipo":"final","texto":"Bom dia.","duvidoso":false}"#),
            Ok("Bom dia.".into())
        );
        assert_eq!(
            diz(r#"{"tipo":"final","texto":"São R$ 50.","duvidoso":true}"#),
            Ok("Bom dia. São R$ 50. «?revisar»".into())
        );
        assert_eq!(
            diz(r#"{"tipo":"provisorio","texto":"tudo"}"#),
            Ok("Bom dia. São R$ 50. «?revisar» tudo".into())
        );
        assert_eq!(
            diz(r#"{"tipo":"erro","mensagem":"parou"}"#),
            Err("parou".into())
        );
    }

    #[test]
    fn som_vira_pcm_em_base64() {
        assert_eq!([2.0, -2.0, 0.0].map(para_i16), [32767, -32767, 0]);
        assert_eq!(em_base64(&[1, -1]), "AQD//w==");
    }
}
