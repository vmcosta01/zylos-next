//! Navegador real via Chrome DevTools Protocol ([`cdp`]) e conformidade WebMCP.
//!
//! F24: o navegador "headless" simulado, a impressão digital determinística e o contexto por
//! agente (que ninguém usava) foram para `arquivo/modulos/zylos-browser/`. Perfil persistente
//! (login e cookies) é `cdp::OpcoesNavegador::perfil`.

#![forbid(unsafe_code)]

pub mod cdp;
pub mod conector;
pub mod conferir_digitado;
pub mod error;
pub mod gravador;
pub mod janela;
pub mod leve;
pub mod rede;
pub mod snapshot;
pub mod webmcp;
pub mod webmcp_eval;

pub use error::{BrowserError, Result};
pub use webmcp::{McpToolRegistration, WebMcpCompliance};
pub use webmcp_eval::{
    CheckSeverity, ComplianceCheckResult, ComplianceReport, SecurePolyfill, WebMcpEvaluator,
};
