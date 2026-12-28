//! SANDBOX_ISOLATION: WASM snapshot/resume, Docker per-agent, executores de código.
//!
//! F24: anti-detecção de navegador, loja de perfis, compartilhamento de tela e digitação de
//! credencial (simulados e sem uso) foram para `arquivo/modulos/zylos-sandbox/`.
//!
//! This crate provides isolated execution environments for agent code with:
//! - **WASM Sandbox**: Memory-isolated execution via wasmtime with snapshot/resume
//! - **Docker Isolation**: Per-agent container lifecycle management (Phase 4.2)
//! - **Executores de código** (F17): Docker, Podman, WASM (Python/JS) e WSL2 atrás de um
//!   trait único ([`executor::Executor`]) e de uma escada ([`executor::Escada`]); o
//!   executor `nativo` (F17.10 a 17.12) isola o Python/Node instalados com as travas do
//!   próprio sistema (AppContainer, Landlock + seccomp, Seatbelt)
//! - **OCR Sidecar**: VLM-based document parsing via dots.mocr (Phase 4.4)

#![deny(clippy::undocumented_unsafe_blocks)]

pub mod acordado;
pub mod ambientes;
pub use zylos_processos::arvore;
pub mod canario;
pub mod cliente;
pub mod docker_sandbox;
pub mod executor;
pub mod executor_conteiner;
pub mod executor_nativo;
pub mod executor_wasm;
pub mod executor_wsl;
pub mod niveis;
pub mod niveis_docker;
pub mod pesados;
pub mod plugin_skill;
pub mod programa;
pub mod recursos;
pub mod saida;
pub mod sandboxes;
pub mod segredos;
pub mod servico;
pub mod testes;
pub mod wasm_sandbox;

pub use wasm_sandbox::{
    ExecutionResult, GlobalValue, InputFingerprint, NetworkPolicy, SandboxConfig, SandboxError,
    SandboxId, SandboxSnapshot, SnapshotMetadata, WasmSandbox,
};
