//! F95 95.3: abre no celular o vídeo H.264 da tela do PC, pelo WebCodecs da WebView.
//! O `web-sys` só traz essa API com uma chave de compilação instável, daí a declaração à mão.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use js_sys::{Object, Reflect};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

/// H.264 Main 4.0: o que o PC manda numa tela de 1920x1080.
const CODEC_DA_PERGUNTA: &str = "avc1.4d0028";
/// Quadros na fila do celular antes de segurar o PC.
const NA_FILA: u32 = 2;

#[wasm_bindgen]
extern "C" {
    type VideoDecoder;

    #[wasm_bindgen(constructor, catch)]
    fn new(partes: &Object) -> Result<VideoDecoder, JsValue>;
    #[wasm_bindgen(static_method_of = VideoDecoder, js_name = isConfigSupported, catch)]
    fn is_config_supported(config: &Object) -> Result<js_sys::Promise, JsValue>;
    #[wasm_bindgen(method, catch)]
    fn configure(this: &VideoDecoder, config: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, catch)]
    fn decode(this: &VideoDecoder, pedaco: &EncodedVideoChunk) -> Result<(), JsValue>;
    #[wasm_bindgen(method, catch)]
    fn close(this: &VideoDecoder) -> Result<(), JsValue>;
    #[wasm_bindgen(method, getter, js_name = decodeQueueSize)]
    fn na_fila(this: &VideoDecoder) -> u32;

    type EncodedVideoChunk;

    #[wasm_bindgen(constructor, catch)]
    fn new(partes: &Object) -> Result<EncodedVideoChunk, JsValue>;
}

fn objeto(campos: &[(&str, JsValue)]) -> Object {
    let o = Object::new();
    for (nome, valor) in campos {
        // Só falha em objeto congelado, e este acabou de nascer.
        let _ = Reflect::set(&o, &(*nome).into(), valor);
    }
    o
}

fn config(codec: &str) -> Object {
    objeto(&[("codec", codec.into()), ("optimizeForLatency", true.into())])
}

/// O celular sabe abrir o vídeo?
pub async fn sabe_abrir() -> bool {
    let tem = Reflect::has(&js_sys::global(), &"VideoDecoder".into()).unwrap_or(false);
    if !tem {
        return false;
    }
    let Ok(pergunta) = VideoDecoder::is_config_supported(&config(CODEC_DA_PERGUNTA)) else {
        return false;
    };
    JsFuture::from(pergunta)
        .await
        .and_then(|r| Reflect::get(&r, &"supported".into()))
        .is_ok_and(|v| v.is_truthy())
}

/// Desenha no canvas cada quadro que o celular abre.
pub struct Filme {
    decodificador: VideoDecoder,
    codec: String,
    estragou: Rc<Cell<bool>>,
    _ao_abrir: Closure<dyn Fn(JsValue)>,
    _ao_falhar: Closure<dyn Fn(JsValue)>,
}

impl Filme {
    pub fn novo(tela: web_sys::HtmlCanvasElement) -> Result<Self, JsValue> {
        let estragou = Rc::new(Cell::new(false));
        let ao_abrir = Closure::<dyn Fn(JsValue)>::new(move |quadro: JsValue| {
            let _ = pintar(&tela, &quadro);
        });
        let marca = estragou.clone();
        let ao_falhar = Closure::<dyn Fn(JsValue)>::new(move |_| marca.set(true));
        let decodificador = VideoDecoder::new(&objeto(&[
            ("output", ao_abrir.as_ref().clone()),
            ("error", ao_falhar.as_ref().clone()),
        ]))?;
        Ok(Self {
            decodificador,
            codec: String::new(),
            estragou,
            _ao_abrir: ao_abrir,
            _ao_falhar: ao_falhar,
        })
    }

    /// Entrega um quadro. Volta quando a fila tem lugar, e é isso que regula o ritmo do PC: esperar
    /// o desenho travaria nos celulares que seguram um ou dois quadros lá dentro.
    pub async fn mostrar(&mut self, numero: u32, chave: bool, h264: &[u8]) -> Result<(), JsValue> {
        if let Some(codec) = zylos_tela::video::codec(h264).filter(|c| *c != self.codec) {
            self.decodificador.configure(&config(&codec))?;
            self.codec = codec;
        }
        let pedaco = EncodedVideoChunk::new(&objeto(&[
            ("type", if chave { "key" } else { "delta" }.into()),
            ("timestamp", f64::from(numero).into()),
            ("data", js_sys::Uint8Array::from(h264).into()),
        ]))?;
        self.decodificador.decode(&pedaco)?;
        for _ in 0..100 {
            if self.estragou.get() {
                return Err("o celular não abriu o vídeo".into());
            }
            if self.decodificador.na_fila() <= NA_FILA {
                return Ok(());
            }
            gloo_timers::future::sleep(Duration::from_millis(10)).await;
        }
        Err("o celular parou de abrir o vídeo".into())
    }
}

impl Drop for Filme {
    fn drop(&mut self) {
        // Já fechado por um erro: não há o que fazer.
        let _ = self.decodificador.close();
    }
}

fn pintar(tela: &web_sys::HtmlCanvasElement, quadro: &JsValue) -> Result<(), JsValue> {
    let lado = |nome: &str| {
        let v = Reflect::get(quadro, &nome.into())?.as_f64();
        Ok::<_, JsValue>(v.unwrap_or(0.0) as u32)
    };
    let feito = (|| {
        let (l, a) = (lado("displayWidth")?, lado("displayHeight")?);
        if (tela.width(), tela.height()) != (l, a) {
            tela.set_width(l);
            tela.set_height(a);
        }
        let pincel: web_sys::CanvasRenderingContext2d =
            tela.get_context("2d")?.ok_or(JsValue::NULL)?.dyn_into()?;
        // O `drawImage` aceita um VideoFrame, mas o `web-sys` estável não tem essa versão.
        let desenhar: js_sys::Function = Reflect::get(&pincel, &"drawImage".into())?.dyn_into()?;
        desenhar.call3(&pincel, quadro, &0.into(), &0.into())
    })();
    // Sempre fecha: quadro aberto segura memória da placa e trava o decodificador.
    let fechar: js_sys::Function = Reflect::get(quadro, &"close".into())?.dyn_into()?;
    fechar.call0(quadro)?;
    feito.map(drop)
}
