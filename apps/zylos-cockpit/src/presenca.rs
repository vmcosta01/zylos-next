//! Presença (F56.10): enquanto a aba está visível e com foco, o cockpit avisa o gateway a cada
//! 30 s, e avisa na hora quando deixa de estar. Com a pessoa aqui, o gateway segura os avisos
//! do Telegram; quando ela sai, eles vão de uma vez (≤ 10 s: 5 s daqui + 5 s do gateway).

/// De quanto em quanto tempo a aba é olhada.
pub const OLHAR_MS: u32 = 5_000;
/// Presente sem mudança: repete o sinal neste intervalo (o gateway esquece após 90 s).
pub const REPETIR_MS: f64 = 30_000.0;

/// Manda quando o estado mudou, ou quando presente e o último sinal já tem 30 s.
pub fn deve_mandar(presente: bool, ultimo: Option<(bool, f64)>, agora_ms: f64) -> bool {
    ultimo.is_none_or(|(antes, quando)| {
        antes != presente || (presente && agora_ms - quando >= REPETIR_MS)
    })
}

/// Liga o laço (uma vez, ao montar o app).
#[cfg(target_arch = "wasm32")]
pub fn ligar() {
    use std::{cell::Cell, rc::Rc};
    // Só anota o sinal que o gateway recebeu: um "saí" que falhou vai de novo em 5 s.
    let ultimo: Rc<Cell<Option<(bool, f64)>>> = Rc::default();
    gloo_timers::callback::Interval::new(OLHAR_MS, move || {
        let presente = web_sys::window()
            .and_then(|w| w.document())
            .is_some_and(|d| !d.hidden() && d.has_focus().unwrap_or(false));
        let agora = js_sys::Date::now();
        if !deve_mandar(presente, ultimo.get(), agora) {
            return;
        }
        let ultimo = ultimo.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let corpo = serde_json::json!({ "presente": presente });
            let r =
                crate::gateway_http::post_json::<_, serde_json::Value>("/api/v1/presenca", &corpo)
                    .await;
            if r.is_ok() {
                ultimo.set(Some((presente, agora)));
            }
        });
    })
    .forget();
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn manda_ao_mudar_e_repete_so_presente() {
        assert!(deve_mandar(true, None, 0.0));
        assert!(!deve_mandar(true, Some((true, 0.0)), 5_000.0));
        assert!(deve_mandar(true, Some((true, 0.0)), 30_000.0));
        // Saiu: manda na hora; ausente parado não repete.
        assert!(deve_mandar(false, Some((true, 25_000.0)), 30_000.0));
        assert!(!deve_mandar(false, Some((false, 0.0)), 600_000.0));
    }
}
