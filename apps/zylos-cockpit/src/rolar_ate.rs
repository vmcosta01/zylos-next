//! Leva a tela até um elemento e o destaca por um instante (79.9: a mensagem achada na busca).

/// Espera o elemento de `id` aparecer na tela (até 3 s), rola até ele e o destaca por 2 s.
pub fn rolar_ate(id: String) {
    #[cfg(target_arch = "wasm32")]
    wasm_bindgen_futures::spawn_local(async move {
        use std::time::Duration;
        for _ in 0..30 {
            let achado = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.get_element_by_id(&id));
            if let Some(el) = achado {
                el.scroll_into_view();
                let _ = el.class_list().add_1("msg-achada");
                gloo_timers::future::sleep(Duration::from_secs(2)).await;
                let _ = el.class_list().remove_1("msg-achada");
                return;
            }
            gloo_timers::future::sleep(Duration::from_millis(100)).await;
        }
    });
    #[cfg(not(target_arch = "wasm32"))]
    let _ = id;
}
