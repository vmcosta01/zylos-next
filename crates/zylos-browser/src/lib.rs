//! Anti-detect browser context manager with WebMCP compliance for Zylos agents.
//!
//! Provides per-agent browser isolation with deterministic fingerprinting,
//! persistent permission inbox, and WebMCP spec-compliant tool registration.

pub mod cdp;
pub mod context;
pub mod error;
pub mod fingerprint;
/// SIMULADO: não abre página nenhuma (inventa título e tempo de carga).
/// Só existe em testes ou com a feature `simulado`; o navegador real chega na fase F2.
#[cfg(any(test, feature = "simulado"))]
pub mod headless;
pub mod webmcp;
pub mod webmcp_eval;

pub use context::{BrowserContext, BrowserContextConfig, InboxEntry, PermissionDecision};
pub use error::{BrowserError, Result};
pub use fingerprint::BrowserFingerprint;
#[cfg(any(test, feature = "simulado"))]
pub use headless::{HeadlessBrowser, HeadlessConfig, NavigationResult, PageState};
pub use webmcp::{McpToolRegistration, WebMcpCompliance};
pub use webmcp_eval::{
    CheckSeverity, ComplianceCheckResult, ComplianceReport, SecurePolyfill, WebMcpEvaluator,
};
