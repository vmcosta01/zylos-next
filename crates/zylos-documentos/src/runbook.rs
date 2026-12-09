//! Formato do runbook YAML que o SOAR executa, só com o que o portão precisa conferir.
//!
//! É uma cópia mínima do `RunbookSpec` que morava em `zylos-soar` (arquivado no F20, 20.5):
//! os mesmos campos obrigatórios, para que um runbook que passa aqui também carregue no SOAR.
//! Campos opcionais que o portão não usa ficam de fora (o serde ignora campos a mais).

use serde::Deserialize;

/// Runbook lido do YAML.
#[derive(Debug, Clone, Deserialize)]
pub struct RunbookSpec {
    pub metadata: Metadados,
    #[serde(default)]
    pub preconditions: Vec<Verificacao>,
    #[serde(default)]
    pub steps: Vec<Passo>,
    #[serde(default)]
    pub validation: Vec<Verificacao>,
    #[serde(default)]
    pub rollback: Vec<Desfazer>,
}

/// Cabeçalho do runbook.
#[derive(Debug, Clone, Deserialize)]
pub struct Metadados {
    pub name: String,
    pub version: String,
    pub trigger: String,
}

/// Um passo do runbook.
#[derive(Debug, Clone, Deserialize)]
pub struct Passo {
    pub id: String,
    pub action: String,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub timeout_seconds: Option<u32>,
    #[serde(default)]
    pub retry: Option<Repetir>,
    #[serde(default)]
    pub on_success: Option<String>,
    #[serde(default)]
    pub on_failure: Option<String>,
    #[serde(default)]
    pub human_approval_required: bool,
}

/// Quantas vezes repetir um passo que falhou.
#[derive(Debug, Clone, Deserialize)]
pub struct Repetir {
    pub max_attempts: u32,
    #[serde(default)]
    pub delay_seconds: u32,
}

/// Pré-condição ou validação.
#[derive(Debug, Clone, Deserialize)]
pub struct Verificacao {
    pub check: String,
    pub command: String,
    #[serde(default)]
    pub expected: Option<String>,
}

/// Passo de desfazer.
#[derive(Debug, Clone, Deserialize)]
pub struct Desfazer {
    pub id: String,
    pub action: String,
    pub command: String,
}
