//! Registry Machine-Readable — Task 5.1.1
//!
//! Descoberta de skills via `index.json`, com consulta por nome ou texto.
//!
//! - Digest SHA-256 do conteúdo e conferência dos arquivos `SKILL.md`
//! - Contagem de uso, sucesso e tempo por skill

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use thiserror::Error;
use tracing::{debug, info, warn};

/// Erros do registry de skills
#[derive(Error, Debug)]
/// Enumeração RegistryError.
pub enum RegistryError {
    #[error("index.json não encontrado em {0}")]
    // Variante IndexNotFound.
    IndexNotFound(PathBuf),

    #[error("falha ao ler index.json: {0}")]
    // Variante IoError.
    IoError(#[from] std::io::Error),

    #[error("index.json malformado: {0}")]
    // Variante ParseError.
    ParseError(#[from] serde_json::Error),

    #[error("skill '{0}' não encontrada no registry")]
    // Variante SkillNotFound.
    SkillNotFound(String),

    #[error("integrity check falhou para skill '{name}': digest esperado {expected}, encontrado {actual}")]
    /// Variante IntegrityMismatch.
    IntegrityMismatch {
        name: String,
        expected: String,
        actual: String,
    },
}

/// Result type alias para operações do registry
pub type RegistryResult<T> = Result<T, RegistryError>;

/// Métricas de uso de uma skill
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
/// Estrutura UsageStats.
pub struct UsageStats {
    /// Timestamp do último uso (unix epoch millis)
    #[serde(default)]
    /// Campo last used.
    pub last_used: u64,

    /// Contador total de usos
    #[serde(default)]
    /// Campo use count.
    pub use_count: u64,

    /// Taxa de sucesso (0.0 a 1.0)
    #[serde(default)]
    /// Campo success rate.
    pub success_rate: f64,

    /// Latência média em ms
    #[serde(default)]
    /// Campo avg latency ms.
    pub avg_latency_ms: f64,

    /// Contador interno de sucessos (para calcular success_rate)
    #[serde(default, skip_serializing)]
    /// Campo success count.
    pub success_count: u64,

    /// Contador interno de falhas
    #[serde(default, skip_serializing)]
    /// Campo failure count.
    pub failure_count: u64,
}

impl Default for UsageStats {
    fn default() -> Self {
        // Variante Self.
        Self {
            last_used: 0,
            use_count: 0,
            success_rate: 1.0,
            avg_latency_ms: 0.0,
            success_count: 0,
            failure_count: 0,
        }
    }
}

impl UsageStats {
    /// Registra um uso da skill
    pub fn record_usage(&mut self, success: bool, latency_ms: f64) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        self.last_used = now;
        self.use_count += 1;

        if success {
            self.success_count += 1;
        } else {
            self.failure_count += 1;
        }

        let total = self.success_count + self.failure_count;
        if total > 0 {
            self.success_rate = self.success_count as f64 / total as f64;
        }

        // Exponential moving average para latência
        if self.use_count == 1 {
            self.avg_latency_ms = latency_ms;
        } else {
            let alpha = 0.3;
            self.avg_latency_ms = alpha * latency_ms + (1.0 - alpha) * self.avg_latency_ms;
        }
    }
}

/// Metadata de uma skill no index.json
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
/// Estrutura SkillEntry.
pub struct SkillEntry {
    /// Nome único da skill (kebab-case)
    pub name: String,

    /// Descrição curta (max 200 chars)
    pub description: String,

    /// Versão semver da skill
    pub version: String,

    /// Caminho relativo ao SKILL.md
    pub path: String,

    /// Categoria opcional para grouping
    #[serde(default)]
    /// Campo category.
    pub category: Option<String>,

    /// Tags para busca e filtering
    #[serde(default)]
    /// Campo tags.
    pub tags: Vec<String>,

    /// Trigger phrases para semantic discovery
    #[serde(default)]
    /// Campo trigger phrases.
    pub trigger_phrases: Vec<String>,

    /// Dependências de outras skills (nomes)
    #[serde(default)]
    /// Campo depends on.
    pub depends_on: Vec<String>,

    /// Se a skill está ativa (pruning = false quando deprecated)
    #[serde(default = "default_active")]
    /// Campo active.
    pub active: bool,

    /// Content-addressable digest (SHA-256 hex do conteúdo SKILL.md)
    #[serde(default)]
    /// Campo digest.
    pub digest: String,

    /// Métricas de uso
    #[serde(default)]
    /// Campo usage.
    pub usage: UsageStats,
}

fn default_active() -> bool {
    true
}

/// Estrutura raiz do index.json
#[derive(Debug, Clone, Serialize, Deserialize)]
/// Estrutura SkillsIndex.
pub struct SkillsIndex {
    /// Versão do formato do index
    pub version: String,

    /// Timestamp da última geração (ISO 8601)
    #[serde(default)]
    /// Campo generated at.
    pub generated_at: Option<String>,

    /// Total de skills registradas
    #[serde(default)]
    /// Campo total skills.
    pub total_skills: usize,

    /// Entradas de skills
    pub skills: Vec<SkillEntry>,
}

/// Registry de skills com cache e descoberta automática
#[derive(Debug)]
/// Estrutura SkillRegistry.
pub struct SkillRegistry {
    entries: HashMap<String, SkillEntry>,

    base_path: PathBuf,

    load_time_ms: f64,

    dry_run: bool,
}

impl SkillRegistry {
    /// Carrega o registry a partir de um diretório contendo index.json
    pub fn load(base_path: &Path) -> RegistryResult<Self> {
        let start = Instant::now();
        let index_path = base_path.join("index.json");

        if !index_path.exists() {
            return Err(RegistryError::IndexNotFound(index_path));
        }

        let content = std::fs::read_to_string(&index_path)?;
        let index: SkillsIndex = serde_json::from_str(&content)?;

        let mut entries = HashMap::with_capacity(index.skills.len());
        for entry in index.skills {
            if entry.active {
                entries.insert(entry.name.clone(), entry);
            } else {
                debug!("Skill '{}' ignorada (active=false)", entry.name);
            }
        }

        let load_time_ms = start.elapsed().as_secs_f64() * 1000.0;
        info!(
            "Registry carregado: {} skills ativas em {:.2}ms",
            entries.len(),
            load_time_ms
        );

        // Variante Ok.
        Ok(Self {
            entries,
            base_path: base_path.to_path_buf(),
            load_time_ms,
            dry_run: false,
        })
    }

    /// Cria um registry vazio (para testing ou construção manual)
    pub fn empty(base_path: &Path) -> Self {
        // Variante Self.
        Self {
            entries: HashMap::new(),
            base_path: base_path.to_path_buf(),
            load_time_ms: 0.0,
            dry_run: false,
        }
    }

    /// Habilita modo dry-run (operações não modificam estado)
    #[cfg(test)]
    pub fn set_dry_run(&mut self, dry_run: bool) {
        self.dry_run = dry_run;
    }

    /// Computa o digest SHA-256 de um conteúdo
    pub fn compute_digest(content: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(content);
        hex::encode(hasher.finalize())
    }

    /// Adiciona uma skill ao registry, computando digest se não fornecido
    pub fn add(&mut self, mut entry: SkillEntry) {
        if entry.digest.is_empty() {
            let skill_path = self.base_path.join(&entry.path);
            if let Ok(content) = std::fs::read(&skill_path) {
                entry.digest = Self::compute_digest(&content);
            }
        }
        self.entries.insert(entry.name.clone(), entry);
    }

    /// Adiciona uma skill com conteúdo explícito para digest
    pub fn add_with_content(&mut self, mut entry: SkillEntry, content: &[u8]) {
        entry.digest = Self::compute_digest(content);
        self.entries.insert(entry.name.clone(), entry);
    }

    /// Busca uma skill por nome exato
    pub fn get(&self, name: &str) -> RegistryResult<&SkillEntry> {
        self.entries
            .get(name)
            .ok_or_else(|| RegistryError::SkillNotFound(name.to_string()))
    }

    /// Busca uma skill mutável por nome exato
    pub fn get_mut(&mut self, name: &str) -> RegistryResult<&mut SkillEntry> {
        self.entries
            .get_mut(name)
            .ok_or_else(|| RegistryError::SkillNotFound(name.to_string()))
    }

    /// Lista todas as skills ativas
    pub fn list_all(&self) -> Vec<&SkillEntry> {
        self.entries.values().collect()
    }

    /// Busca por texto em nome/descrição
    pub fn search(&self, query: &str) -> Vec<&SkillEntry> {
        let lower = query.to_lowercase();
        self.entries
            .values()
            .filter(|e| {
                e.name.to_lowercase().contains(&lower)
                    || e.description.to_lowercase().contains(&lower)
                    || e.tags.iter().any(|t| t.to_lowercase().contains(&lower))
            })
            .collect()
    }

    /// Registra uso de uma skill
    pub fn record_usage(
        &mut self,
        name: &str,
        success: bool,
        latency_ms: f64,
    ) -> RegistryResult<()> {
        if self.dry_run {
            return Ok(());
        }
        let entry = self
            .entries
            .get_mut(name)
            .ok_or_else(|| RegistryError::SkillNotFound(name.to_string()))?;
        entry.usage.record_usage(success, latency_ms);
        // Variante Ok.
        Ok(())
    }

    /// Verifica integridade dos SKILL.md files comparando digests.
    // peça solta: o teste do `cargo xtask skills` confere o índice com ela.
    pub fn verify_integrity(&self) -> Vec<RegistryError> {
        let mut mismatches = Vec::new();

        for (name, entry) in &self.entries {
            if entry.digest.is_empty() {
                continue;
            }

            let skill_path = self.base_path.join(&entry.path);
            match std::fs::read(&skill_path) {
                // Variante Ok.
                Ok(content) => {
                    let actual = Self::compute_digest(&content);
                    if actual != entry.digest {
                        mismatches.push(RegistryError::IntegrityMismatch {
                            name: name.clone(),
                            expected: entry.digest.clone(),
                            actual,
                        });
                    }
                }
                // Variante Err.
                Err(e) => {
                    warn!("Não foi possível ler '{}': {}", skill_path.display(), e);
                }
            }
        }

        mismatches
    }

    /// Retorna o tempo de carregamento em ms
    pub fn load_time_ms(&self) -> f64 {
        self.load_time_ms
    }

    /// Retorna o número de skills ativas
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Verifica se o registry está vazio
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Retorna o caminho base
    pub fn base_path(&self) -> &Path {
        &self.base_path
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn make_entry(name: &str) -> SkillEntry {
        // Variante SkillEntry.
        SkillEntry {
            name: name.to_string(),
            description: format!("{} skill", name),
            version: "1.0.0".to_string(),
            path: format!("{}.md", name),
            category: None,
            tags: vec![],
            trigger_phrases: vec![],
            depends_on: vec![],
            active: true,
            digest: String::new(),
            usage: UsageStats::default(),
        }
    }

    fn test_registry() -> SkillRegistry {
        let dir = std::env::temp_dir().join("zylos-skills-test");
        fs::create_dir_all(&dir).unwrap();
        SkillRegistry::empty(&dir)
    }

    #[test]
    fn test_compute_digest_deterministic() {
        let content = b"# My Skill\nSome content here";
        let d1 = SkillRegistry::compute_digest(content);
        let d2 = SkillRegistry::compute_digest(content);
        assert_eq!(d1, d2);
        assert_eq!(d1.len(), 64); // SHA-256 hex = 64 chars
    }

    #[test]
    fn test_compute_digest_different_content() {
        let d1 = SkillRegistry::compute_digest(b"content A");
        let d2 = SkillRegistry::compute_digest(b"content B");
        assert_ne!(d1, d2);
    }

    #[test]
    fn test_add_with_content_sets_digest() {
        let mut reg = test_registry();
        let entry = make_entry("test-skill");
        let content = b"# Test Skill Content";
        reg.add_with_content(entry, content);
        let e = reg.get("test-skill").unwrap();
        assert_eq!(e.digest, SkillRegistry::compute_digest(content));
    }

    #[test]
    fn test_usage_stats_record() {
        let mut stats = UsageStats::default();
        stats.record_usage(true, 100.0);
        assert_eq!(stats.use_count, 1);
        assert_eq!(stats.success_count, 1);
        assert_eq!(stats.failure_count, 0);
        assert!((stats.success_rate - 1.0).abs() < f64::EPSILON);
        assert!((stats.avg_latency_ms - 100.0).abs() < f64::EPSILON);

        stats.record_usage(false, 200.0);
        assert_eq!(stats.use_count, 2);
        assert_eq!(stats.success_count, 1);
        assert_eq!(stats.failure_count, 1);
        assert!((stats.success_rate - 0.5).abs() < f64::EPSILON);
        // EMA: 0.3 * 200 + 0.7 * 100 = 60 + 70 = 130
        assert!((stats.avg_latency_ms - 130.0).abs() < 1.0);
    }

    #[test]
    fn test_verify_integrity_match() {
        let dir = std::env::temp_dir().join("zylos-integrity-test");
        fs::create_dir_all(&dir).unwrap();
        let content = b"# Integrity Test Skill";
        fs::write(dir.join("integrity.md"), content).unwrap();

        let mut reg = SkillRegistry::empty(&dir);
        let mut e = make_entry("integrity");
        e.path = "integrity.md".to_string();
        reg.add_with_content(e, content);

        let mismatches = reg.verify_integrity();
        assert!(mismatches.is_empty());

        // Cleanup
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_verify_integrity_mismatch() {
        let dir = std::env::temp_dir().join("zylos-integrity-mismatch");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("changed.md"), b"original content").unwrap();

        let mut reg = SkillRegistry::empty(&dir);
        let mut e = make_entry("changed");
        e.path = "changed.md".to_string();
        // Set digest to something different
        e.digest = SkillRegistry::compute_digest(b"different content");
        reg.add(e);

        let mismatches = reg.verify_integrity();
        assert_eq!(mismatches.len(), 1);
        match &mismatches[0] {
            RegistryError::IntegrityMismatch { name, .. } => {
                assert_eq!(name, "changed");
            }
            other => panic!("Expected IntegrityMismatch, got {:?}", other),
        }

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_record_usage_dry_run() {
        let mut reg = test_registry();
        reg.add_with_content(make_entry("dry"), b"c");
        reg.set_dry_run(true);
        reg.record_usage("dry", true, 50.0).unwrap();
        let e = reg.get("dry").unwrap();
        assert_eq!(e.usage.use_count, 0); // not recorded in dry run
    }
}
