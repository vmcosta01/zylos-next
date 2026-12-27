//! F49.19: o rosto do agente na sala de reunião.
//!
//! Desenho 2D de um robô, feito em cada navegador. A boca abre conforme o volume da voz
//! que a página já toca: uma cópia do mp3 é decodificada, o volume é medido em janelas de
//! 20 ms e, durante a fala, a posição do `<audio>` diz qual janela mostrar. O `<audio>` em
//! si não é tocado por aqui: se a decodificação falhar, a voz sai igual e a boca fica parada.

/// Duração de cada janela de volume, em segundos.
pub const JANELA_S: f64 = 0.02;
/// Volume abaixo do qual o áudio inteiro conta como silêncio.
const SILENCIO: f32 = 0.005;
/// Volume (0 a 1) abaixo do qual a boca fica fechada.
const CHIADO: f32 = 0.08;

/// Volume de 0 a 1 em cada janela do áudio, medido contra a janela mais alta.
pub fn volumes(amostras: &[f32], taxa: f32) -> Vec<f32> {
    if !taxa.is_finite() || taxa <= 0.0 {
        return Vec::new();
    }
    let tamanho = ((JANELA_S * f64::from(taxa)).round() as usize).max(1);
    let rms: Vec<f32> = amostras
        .chunks(tamanho)
        .map(|janela| {
            let soma: f32 = janela.iter().filter(|a| a.is_finite()).map(|a| a * a).sum();
            (soma / janela.len() as f32).sqrt()
        })
        .collect();
    let maior = rms.iter().copied().fold(0.0, f32::max);
    rms.into_iter()
        .map(|v| {
            let relativo = v / maior;
            if maior < SILENCIO || relativo < CHIADO {
                0.0
            } else {
                relativo
            }
        })
        .collect()
}

/// Volume no instante `segundos` da fala (0 fora dela).
pub fn volume_em(volumes: &[f32], segundos: f64) -> f32 {
    if !segundos.is_finite() || segundos < 0.0 {
        return 0.0;
    }
    volumes
        .get((segundos / JANELA_S) as usize)
        .copied()
        .unwrap_or(0.0)
}

/// Um passo da boca em direção ao volume: abre rápido e fecha mais devagar.
pub fn suavizar(atual: f32, alvo: f32) -> f32 {
    if (alvo - atual).abs() < 0.01 {
        return alvo;
    }
    let fator = if alvo > atual { 0.6 } else { 0.3 };
    atual + (alvo - atual) * fator
}

/// Desenho da boca (atributo `d`): sorriso leve em 0, bem aberta em 1.
pub fn boca(abertura: f32) -> String {
    let a = if abertura.is_finite() {
        abertura.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let meia = 20.0 - 4.0 * a;
    let (esq, dir) = (100.0 - meia, 100.0 + meia);
    let cima = 107.0 - 15.0 * a;
    let baixo = 109.0 + 28.0 * a;
    format!("M{esq:.1} 97 Q100 {cima:.1} {dir:.1} 97 Q100 {baixo:.1} {esq:.1} 97 Z")
}

#[cfg(target_arch = "wasm32")]
pub use navegador::{acompanhar, RostoDoAgente};

#[cfg(target_arch = "wasm32")]
mod navegador {
    use std::cell::Cell;

    use base64::Engine as _;
    use gloo_timers::future::TimeoutFuture;
    use leptos::prelude::*;
    use leptos::task::spawn_local;
    use wasm_bindgen::prelude::*;
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{AudioBuffer, HtmlMediaElement, OfflineAudioContext};

    use super::{boca, suavizar, volume_em, volumes};

    /// Espera entre dois desenhos da boca (cerca de 30 por segundo).
    const QUADRO_MS: u32 = 33;
    /// Quadros seguidos com a voz parada antes de desistir (3 s: o navegador barrou o som).
    const QUADROS_PARADA: u32 = 3_000 / QUADRO_MS;

    /// Amostras por segundo da cópia decodificada.
    const TAXA: f32 = 44_100.0;

    thread_local! {
        /// Número da fala atual: uma fala nova encerra o acompanhamento da anterior.
        static VEZ: Cell<u64> = const { Cell::new(0) };
    }

    /// Mexe a boca enquanto `voz` toca o mp3 `base64`.
    pub fn acompanhar(voz: HtmlMediaElement, base64: String, abertura: RwSignal<f32>) {
        let minha = VEZ.with(|v| {
            v.set(v.get() + 1);
            v.get()
        });
        let _ = abertura.try_set(0.0);
        if crate::spring::prefers_reduced_motion() {
            return;
        }
        spawn_local(async move {
            let volumes = match medir(&base64).await {
                Ok(v) => v,
                Err(e) => {
                    web_sys::console::warn_1(&e);
                    return;
                }
            };
            let mut atual = 0.0;
            let mut parada = 0;
            while VEZ.with(Cell::get) == minha {
                parada = if voz.paused() { parada + 1 } else { 0 };
                let fim = voz.ended() || parada > QUADROS_PARADA;
                let alvo = if voz.paused() {
                    0.0
                } else {
                    volume_em(&volumes, voz.current_time())
                };
                let novo = if fim { 0.0 } else { suavizar(atual, alvo) };
                // `try_set` devolve o valor quando a pessoa já saiu da página.
                if novo != atual && abertura.try_set(novo).is_some() {
                    return;
                }
                atual = novo;
                if fim {
                    return;
                }
                TimeoutFuture::new(QUADRO_MS).await;
            }
        });
    }

    /// Decodifica uma cópia do mp3 e mede o volume.
    async fn medir(base64: &str) -> Result<Vec<f32>, JsValue> {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(base64)
            .map_err(|e| JsValue::from(e.to_string()))?;
        // Contexto fora do alto-falante: não disputa o som com a chamada nem com a voz.
        let contexto = OfflineAudioContext::new_with_number_of_channels_and_length_and_sample_rate(
            1, 1, TAXA,
        )?;
        let copia = js_sys::Uint8Array::from(bytes.as_slice()).buffer();
        let lido = JsFuture::from(contexto.decode_audio_data(&copia)?).await?;
        let audio: AudioBuffer = lido.dyn_into()?;
        Ok(volumes(&audio.get_channel_data(0)?, audio.sample_rate()))
    }

    /// O rosto com o nome do agente embaixo, no mesmo formato dos vídeos das pessoas.
    #[component]
    pub fn RostoDoAgente(
        nome: RwSignal<String>,
        abertura: RwSignal<f32>,
        largura: &'static str,
    ) -> impl IntoView {
        let legenda = move || {
            let nome = nome.get();
            if nome.is_empty() {
                crate::t!("Agente", "Agent").to_string()
            } else {
                format!("{nome} {}", crate::t!("(agente)", "(agent)"))
            }
        };
        view! {
            <figure class="sala-rosto" style:width=largura>
                <svg viewBox="0 0 200 150" aria-hidden="true">
                    <rect width="200" height="150" class="sala-rosto-fundo"/>
                    <path d="M100 34 V20" class="sala-rosto-antena"/>
                    <circle cx="100" cy="16" r="6" class="sala-rosto-luz"/>
                    <rect x="44" y="34" width="112" height="98" rx="34" class="sala-rosto-cabeca"/>
                    <g class="sala-rosto-olhos">
                        <ellipse cx="78" cy="74" rx="8" ry="11"/>
                        <ellipse cx="122" cy="74" rx="8" ry="11"/>
                    </g>
                    <ellipse cx="62" cy="95" rx="8" ry="5" class="sala-rosto-bochecha"/>
                    <ellipse cx="138" cy="95" rx="8" ry="5" class="sala-rosto-bochecha"/>
                    <path d=move || boca(abertura.get()) class="sala-rosto-boca"/>
                </svg>
                <figcaption>{legenda}</figcaption>
            </figure>
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silencio_deixa_a_boca_fechada() {
        assert_eq!(volumes(&[0.0; 4800], 48_000.0), vec![0.0; 5]);
        assert_eq!(volumes(&[0.001; 960], 48_000.0), vec![0.0]);
    }

    #[test]
    fn volume_segue_a_voz_no_tempo() {
        // 0,1 s de voz alta, 0,1 s de voz com metade da altura e 0,1 s de silêncio.
        let tom = |altura: f32| (0..4800).map(move |i| if i % 2 == 0 { altura } else { -altura });
        let amostras: Vec<f32> = tom(0.5).chain(tom(0.25)).chain(tom(0.0)).collect();
        let v = volumes(&amostras, 48_000.0);
        assert_eq!(v.len(), 15);
        assert!((volume_em(&v, 0.05) - 1.0).abs() < 1e-3);
        assert!((volume_em(&v, 0.15) - 0.5).abs() < 1e-3);
        assert_eq!(volume_em(&v, 0.25), 0.0);
    }

    #[test]
    fn audio_estranho_nao_quebra() {
        for taxa in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert!(volumes(&[0.5; 100], taxa).is_empty());
        }
        assert!(volumes(&[], 48_000.0).is_empty());
        assert!(volumes(&[f32::NAN, 0.5, 0.5], 100.0)
            .iter()
            .all(|v| v.is_finite()));
        for t in [-1.0, 9.0, f64::NAN, f64::INFINITY] {
            assert_eq!(volume_em(&[0.5, 0.2], t), 0.0);
        }
    }

    #[test]
    fn a_boca_chega_ao_volume_e_volta_a_fechar() {
        for (de, ate) in [(0.0, 1.0), (1.0, 0.0), (0.03, 0.0)] {
            let fim = (0..30).fold(de, |a, _| suavizar(a, ate));
            assert_eq!(fim, ate);
        }
        assert!(suavizar(0.0, 1.0) > 1.0 - suavizar(1.0, 0.0));
    }

    #[test]
    fn a_boca_aberta_e_mais_alta_que_a_fechada() {
        assert_eq!(
            boca(0.0),
            "M80.0 97 Q100 107.0 120.0 97 Q100 109.0 80.0 97 Z"
        );
        assert_eq!(
            boca(1.0),
            "M84.0 97 Q100 92.0 116.0 97 Q100 137.0 84.0 97 Z"
        );
        assert_eq!(boca(f32::NAN), boca(0.0));
        assert_eq!(boca(7.0), boca(1.0));
    }
}
