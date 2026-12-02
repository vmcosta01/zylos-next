//! SANDBOX_ISOLATION: WASM snapshot/resume, Docker per-agent, executores de código.
//!
//! F24: anti-detecção de navegador, loja de perfis, compartilhamento de tela e digitação de
//! credencial (simulados e sem uso) foram para `arquivo/modulos/zylos-sandbox/`.
//!
//! This crate provides isolated execution environments for agent code with:
//! - **WASM Sandbox**: Memory-isolated execution via wasmtime with snapshot/resume
//! - **Docker Isolation**: Per-agent container lifecycle management (Phase 4.2)
//! - **Executores de código** (F17): Docker, Podman, WASM (Python/JS) e WSL2 atrás de um
//!   trait único ([`executor::Executor`]) e de uma escada ([`executor::Escada`])
//! - **OCR Sidecar**: VLM-based document parsing via dots.mocr (Phase 4.4)

pub mod docker_sandbox;
pub mod executor;
pub mod executor_conteiner;
pub mod executor_wasm;
pub mod executor_wsl;
pub mod testes;
pub mod wasm_sandbox;

pub use wasm_sandbox::{
    ExecutionResult, GlobalValue, InputFingerprint, NetworkPolicy, SandboxConfig, SandboxError,
    SandboxId, SandboxSnapshot, SnapshotMetadata, WasmSandbox,
};
