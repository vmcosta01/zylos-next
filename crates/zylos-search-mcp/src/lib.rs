//! Parallel search MCP server with fan-out, result merging, and deduplication.
//!
//! Provides a pluggable search engine that queries multiple providers concurrently,
//! merges results by score, and deduplicates by URL.

#![forbid(unsafe_code)]

pub mod engine;
pub mod error;
pub mod provider;
pub mod reais;

pub use engine::{SearchEngine, SearchEngineConfig, SearchResponse};
pub use error::{Result, SearchError};
#[cfg(any(test, feature = "simulado"))]
pub use provider::{FailingProvider, MockProvider};
pub use provider::{SearchMeta, SearchProvider, SearchResult};
