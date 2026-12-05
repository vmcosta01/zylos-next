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
    pub on_success: Option<String>,
    #[serde(default)]
    pub on_failure: Option<String>,
}

/// Pré-condição ou validação.
#[derive(Debug, Clone, Deserialize)]
pub struct Verificacao {
    pub check: String,
    pub command: String,
}

/// Passo de desfazer.
#[derive(Debug, Clone, Deserialize)]
pub struct Desfazer {
    pub id: String,
    pub action: String,
    pub command: String,
}
