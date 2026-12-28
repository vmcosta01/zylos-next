//! Ambientes do código por conversa (34.23): liga, varre e encerra.

use std::time::Duration;

use zylos_sandbox::ambientes::{Ambientes, Opcoes};

/// Liga os ambientes por conversa (34.23) na pasta de dados do zylos.
pub fn preparar() {
    let base = zylos_pensar::casa_zylos(&crate::bots_api::ambiente).join("ambientes");
    let Some(opcoes) = Opcoes::do_ambiente(base, &crate::bots_api::ambiente) else {
        return;
    };
    if let Err(e) = Ambientes::ligar(opcoes) {
        tracing::warn!("ambientes por conversa desligados: {e}");
    }
}

/// Tarefa de fundo: limpa as sobras uma vez e varre os ambientes a cada 30 s.
pub fn vigiar() {
    let Some(ambientes) = Ambientes::ligados() else {
        return;
    };
    tokio::task::spawn(async move {
        let sobras = ambientes.limpar_sobras().await;
        if sobras > 0 {
            tracing::info!("ambientes: {sobras} sobras limpas");
        }
        let mut intervalo = tokio::time::interval(Duration::from_secs(30));
        intervalo.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            intervalo.tick().await;
            ambientes.varrer().await;
        }
    });
}

/// Encerra os ambientes com prazo de 5 s.
pub async fn encerrar() {
    let Some(ambientes) = Ambientes::ligados() else {
        return;
    };
    if tokio::time::timeout(Duration::from_secs(5), ambientes.encerrar())
        .await
        .is_err()
    {
        tracing::warn!("ambientes: encerramento passou de 5 s");
    }
}
