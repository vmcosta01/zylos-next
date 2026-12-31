//! zylos-live-comm — AG-UI streaming, EventBus, Cockpit API, Hermes Bridge
//!
//! Part of Zylos-Next v6.0 — Fase 3 (LIVE_COMM_SYSTEM)

#![forbid(unsafe_code)]

/// F49.11: o agente da reunião responde quando chamado pelo nome.
pub mod agente_sala;
pub mod agui;
/// Módulo approval.
pub mod approval;
/// Eventos e streaming AG-UI para comunicação em tempo real.
pub mod ata;
/// Módulo cache.
pub mod cache;
/// Módulo cockpit.
pub mod cockpit;
pub mod controle;
/// Tipos e estruturas de erros para live-comm.
pub mod error;
/// Módulo event bus.
pub mod event_bus;
/// Módulo event filter.
pub mod event_filter;
/// Módulo event persistence.
pub mod event_persistence;
/// Módulo event types.
pub mod event_types;
/// Módulo hermes bridge.
pub mod hermes_bridge;
/// Módulo outcome.
pub mod outcome;
/// F49.9: reuniões marcadas (agenda, lembretes, agentes acordados com a pauta).
pub mod reunioes;
/// Rotas HTTP e endpoints da API live-comm.
pub mod routes;
/// F49.3: convites fortes e DTLS-SRTP obrigatório da sala de reunião.
pub mod sala;
/// F49.4: sala de espera e sinalização da sala de reunião.
pub mod salas;
/// Módulo security.
pub mod security;
/// Módulo skills api.
pub mod skills_api;
/// Módulo triage.
pub mod triage;
/// Módulo ws.
pub mod ws;

pub use agui::AgUiEvent;
pub use error::LiveCommError;
pub use event_bus::EventBus;
pub use event_types::{CustomEvent, ZylosEvent};
