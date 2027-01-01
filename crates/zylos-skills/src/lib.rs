//! zylos-skills — SKILLS_REGISTRY soberano para Zylos-Next v6
//!
//! Sistema 6 do Master Plan: index.json discovery <100ms,
//! JSON Schema compilado e eval flywheel.

#![forbid(unsafe_code)]

/// Mapa do que automatizar (F47.2).
pub mod automatizar;
/// Módulo contract — SkillContract formal (P,O,A,V,F) (T8.4.1).
pub mod contract;
pub mod despedida;
pub mod entrevista;
pub mod escolha;
pub mod escrita;
/// Módulo eval.
pub mod eval;
/// Módulo evolution — SkillEvolutionGraph com merge/retire/add_validator (T8.4.2).
pub mod evolution;
/// Módulo registry.
pub mod registry;
pub mod regua;
/// Módulo schema.
pub mod schema;

pub use contract::{
    Assertion, AssertionSeverity, ContractError, FitnessMetric, OutputSchema, Predicate,
    SkillContract, ValidatorRef,
};
pub use eval::{
    BenchmarkLatency, BenchmarkResult, CalibrationSuggestion, CriterionDelta, CriterionScore,
    EvalConfig, EvalCriterion, EvalError, EvalExportFormat, EvalFlywheel, EvalMetrics, EvalReport,
    EvalResult, EvalStore, EvalTestCase, GoalContractCriterionRef, LlmProvider, MultiModelResult,
    RegressionReport, TrendDataPoint,
};
pub use registry::{
    PruningPolicy, RegistryError, RegistryMetrics, RegistryResult, SearchResult, SkillEntry,
    SkillRegistry, SkillsIndex, UsageStats,
};
pub use schema::{SchemaError, SchemaResult, SkillValidator, DEFAULT_SKILL_SCHEMA};
