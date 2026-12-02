//! SANDBOX_ISOLATION: WASM snapshot/resume, Docker per-agent, browser anti-detect, OCR sidecar.
//!
//! This crate provides isolated execution environments for agent code with:
//! - **WASM Sandbox**: Memory-isolated execution via wasmtime with snapshot/resume
//! - **Docker Isolation**: Per-agent container lifecycle management (Phase 4.2)
//! - **Browser Anti-Detect**: Fingerprint rotation and bot detection evasion (Phase 4.3)
//! - **Executores de código** (F17): Docker, Podman, WASM (Python/JS) e WSL2 atrás de um
//!   trait único ([`executor::Executor`]) e de uma escada ([`executor::Escada`]); o
//!   executor `nativo` (F17.10 a 17.12) isola o Python/Node instalados com as travas do
//!   próprio sistema (AppContainer, Landlock + seccomp, Seatbelt)
//! - **OCR Sidecar**: VLM-based document parsing via dots.mocr (Phase 4.4)

pub mod browser_antidetect;
pub mod browser_profile_store;
pub mod docker_sandbox;
pub mod executor;
pub mod executor_conteiner;
pub mod executor_nativo;
pub mod executor_wasm;
pub mod executor_wsl;
pub mod screen_share;
pub mod secure_input;
pub mod testes;
pub mod wasm_sandbox;

pub use wasm_sandbox::{
    ExecutionResult, GlobalValue, InputFingerprint, NetworkPolicy, SandboxConfig, SandboxError,
    SandboxId, SandboxSnapshot, SnapshotMetadata, WasmSandbox,
};

pub use browser_antidetect::{AntiDetectConfig, BrowserProfile, BrowserSandbox, HeadlessMode};

pub use browser_profile_store::{
    BrowserProfileStore, PersistedProfile, ProfileStoreConfig, ProfileStoreError,
};

pub use secure_input::{
    CredentialVault, GhostTypistError, InputMask, SecureCredential, SecureInputPipeline,
};
