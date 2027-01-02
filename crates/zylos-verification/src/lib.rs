//! zylos-verification — VERIFICATION_PROOF system for Zylos-Next v6
//!
//! Provides:
//! - [`Ground`]: Certainty levels (Observado, Confirmado, Crido)
//! - [`Proof`]: Verifiable claims with evidence chains
//! - [`Guardrail`]: Sub-millisecond false-success detection
//! - \[`Judge`\] / [`AdversarialPanel`]: Multi-judge deliberation (Sprint 3.2)
//! - \[`TreeOfThoughts`\]: BFS/DFS reasoning exploration (Sprint 3.3)

#![forbid(unsafe_code)]

pub mod citacao;
pub mod confronto;
pub mod goal_contract;
pub mod ground;
pub mod guardrail;
pub mod judge;
pub mod proof;
pub mod sentido;
pub mod valor;

pub use goal_contract::{
    ArtifactSpec, ContractError, ContractId, ContractVersion, Criterion, EvidenceCapsule, Expr,
    GoalContract, RetryPolicy, ValidationResult, VerifySpec,
};
pub use ground::Ground;
pub use guardrail::{Guardrail, GuardrailResult};
pub use judge::{AdversarialPanel, JudgeId, PanelConfig, PanelResult, Verdict};
pub use proof::{Evidence, Proof, ProofId};
