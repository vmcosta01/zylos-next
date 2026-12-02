//! Consultas periódicas que param quando o painel sai da tela (F23.5).
//!
//! Antes, painéis como Sentinela, Subagentes e Topologia criavam um laço `loop { sleep; fetch }`
//! sem fim: depois de trocar de aba o laço seguia consultando o gateway (e escrevendo em sinais
//! já descartados). [`Vivo`] marca o fim da vida do componente; [`repetir`] usa isso.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// Fica `false` quando o componente que o criou é desmontado.
#[derive(Clone)]
pub struct Vivo(Arc<AtomicBool>);

impl Vivo {
    /// Cria a marca e registra a limpeza no dono reativo atual.
    pub fn agora() -> Self {
        let v = Self(Arc::new(AtomicBool::new(true)));
        let fim = v.0.clone();
        leptos::prelude::on_cleanup(move || fim.store(false, Ordering::Relaxed));
        v
    }

    /// Uma marca solta (testes fora do navegador).
    pub fn solto() -> Self {
        Self(Arc::new(AtomicBool::new(true)))
    }

    pub fn esta(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    pub fn encerrar(&self) {
        self.0.store(false, Ordering::Relaxed);
    }
}

/// Roda `f` a cada `periodo` enquanto o componente estiver montado (a primeira vez depois de
/// esperar o período; quem quiser já na abertura chama `f` antes).
pub fn repetir<F, Fut>(periodo: Duration, f: F)
where
    F: Fn() -> Fut + 'static,
    Fut: std::future::Future<Output = ()> + 'static,
{
    let vivo = Vivo::agora();
    wasm_bindgen_futures::spawn_local(async move {
        loop {
            gloo_timers::future::sleep(periodo).await;
            if !vivo.esta() {
                break;
            }
            f().await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encerra() {
        let v = Vivo::solto();
        let c = v.clone();
        assert!(c.esta());
        v.encerrar();
        assert!(!c.esta());
    }
}
