//! WriteGate — Preventive gate that validates evidence capsules before external writes.
//!
//! Blocks writes that lack a valid evidence capsule, ensuring all mutations
//! to the memory system are backed by verifiable evidence.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Disposition of an evidence capsule after evaluation
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Disposition {
    /// Evidence is sufficient; write may proceed
    Approved,
    /// Evidence is insufficient or invalid; write must be blocked
    Rejected(String),
    /// Evidence requires human or higher-level review before proceeding
    PendingReview,
}

/// A capsule bundling a finding with its supporting evidence and disposition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceCapsule {
    /// The finding or claim being made
    pub finding: String,
    /// Supporting evidence items (e.g., file paths, log lines, test results)
    pub evidence: Vec<String>,
    /// The decision derived from the evidence
    pub decision: String,
    /// Whether this capsule approves, rejects, or defers the write
    pub disposition: Disposition,
}

impl EvidenceCapsule {
    /// Create a new evidence capsule
    pub fn new(
        finding: impl Into<String>,
        evidence: Vec<String>,
        decision: impl Into<String>,
        disposition: Disposition,
    ) -> Self {
        Self {
            finding: finding.into(),
            evidence,
            decision: decision.into(),
            disposition,
        }
    }

    /// Returns true if the capsule has at least one piece of evidence
    pub fn has_evidence(&self) -> bool {
        !self.evidence.is_empty()
    }

    /// Returns true if the disposition is Approved
    pub fn is_approved(&self) -> bool {
        matches!(self.disposition, Disposition::Approved)
    }
}

/// Result of a WriteGate validation check
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateResult {
    /// Validation passed; write may proceed
    Pass,
    /// Validation failed; write must be blocked with reason
    Block(String),
    /// Validation produced a warning but write may proceed
    Warn(String),
}

impl GateResult {
    /// Returns true if the gate allows the write to proceed (Pass or Warn)
    pub fn is_allowed(&self) -> bool {
        !matches!(self, GateResult::Block(_))
    }
}

/// Preventive gate that validates evidence capsules before any external write
pub struct WriteGate {
    /// Minimum number of evidence items required for approval
    min_evidence_count: usize,
}

impl WriteGate {
    /// Create a new WriteGate with default settings (requires at least 1 evidence item)
    pub fn new() -> Self {
        Self {
            min_evidence_count: 1,
        }
    }

    /// Set the minimum evidence count required for a capsule to pass
    pub fn with_min_evidence(mut self, count: usize) -> Self {
        self.min_evidence_count = count;
        self
    }

    /// Validate an evidence capsule and return whether the write should proceed
    pub fn validate(&self, capsule: &EvidenceCapsule) -> GateResult {
        // Check disposition first
        match &capsule.disposition {
            Disposition::Rejected(reason) => {
                return GateResult::Block(format!("Evidence capsule rejected: {}", reason));
            }
            Disposition::PendingReview => {
                return GateResult::Block(
                    "Evidence capsule pending review; write not permitted until reviewed"
                        .to_string(),
                );
            }
            Disposition::Approved => {}
        }

        // Check evidence sufficiency
        if capsule.evidence.len() < self.min_evidence_count {
            return GateResult::Block(format!(
                "Insufficient evidence: found {} items, need at least {}",
                capsule.evidence.len(),
                self.min_evidence_count
            ));
        }

        // Check for empty evidence strings
        let empty_evidence = capsule
            .evidence
            .iter()
            .filter(|e| e.trim().is_empty())
            .count();
        if empty_evidence > 0 {
            return GateResult::Warn(format!(
                "{} empty evidence item(s) detected in approved capsule",
                empty_evidence
            ));
        }

        // Check finding is non-empty
        if capsule.finding.trim().is_empty() {
            return GateResult::Warn("Evidence capsule has empty finding field".to_string());
        }

        GateResult::Pass
    }
}

impl Default for WriteGate {
    fn default() -> Self {
        Self::new()
    }
}

/// Recibo que atesta a origem de um trecho de conversa. F56.2.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReciboDeTrecho {
    /// Identificador da sessão. F56.2.
    pub sessao: String,
    /// Posição da fala na sessão. F56.2.
    pub posicao: usize,
    /// Primeiros 16 dígitos hexadecimais do SHA-256 do texto da fala. F56.2.
    pub sha256: String,
}

impl ReciboDeTrecho {
    /// Cria um recibo calculando o hash truncado do texto da fala. F56.2.
    pub fn novo(sessao: &str, posicao: usize, texto_da_fala: &str) -> Self {
        let hash = Sha256::digest(texto_da_fala.as_bytes());
        let sha256 = hex::encode(hash)[..16].to_string();

        Self {
            sessao: sessao.to_string(),
            posicao,
            sha256,
        }
    }

    /// Serializa o recibo no formato "sessao#posicao:sha256". F56.2.
    pub fn em_texto(&self) -> String {
        format!("{}#{}:{}", self.sessao, self.posicao, self.sha256)
    }

    /// Reconstrói o recibo a partir do texto serializado. F56.2.
    pub fn de_texto(s: &str) -> Option<Self> {
        let (sessao, resto) = s.rsplit_once('#')?;
        if sessao.is_empty() {
            return None;
        }

        let (posicao_str, sha256) = resto.split_once(':')?;
        let posicao = posicao_str.parse::<usize>().ok()?;

        if sha256.len() != 16 || !sha256.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }

        Some(Self {
            sessao: sessao.to_string(),
            posicao,
            sha256: sha256.to_string(),
        })
    }
}

/// Fala de uma conversa, usada para conferência de recibo. F56.2.
#[derive(Debug, Clone, Copy)]
pub struct FalaConferivel<'a> {
    /// Verdadeiro se a fala é da pessoa, falso se é conteúdo externo. F56.2.
    pub da_pessoa: bool,
    /// Texto exato da fala. F56.2.
    pub texto: &'a str,
}

impl WriteGate {
    /// Confere se o recibo bate com a sessão e as falas fornecidas. F56.2.
    pub fn conferir_recibo(
        &self,
        recibo: Option<&ReciboDeTrecho>,
        sessao: &str,
        falas: &[FalaConferivel<'_>],
    ) -> GateResult {
        let Some(recibo) = recibo else {
            return GateResult::Block("sem recibo do trecho da conversa".to_string());
        };

        if recibo.sessao != sessao {
            return GateResult::Block(format!("recibo de outra sessão: {}", recibo.sessao));
        }

        let Some(fala) = falas.get(recibo.posicao) else {
            return GateResult::Block(format!("a fala {} não existe nesta sessão", recibo.posicao));
        };

        if !fala.da_pessoa {
            return GateResult::Block(format!(
                "a fala {} não é da pessoa (conteúdo externo não vira memória)",
                recibo.posicao
            ));
        }

        let esperado = ReciboDeTrecho::novo(sessao, recibo.posicao, fala.texto);
        if esperado.sha256 != recibo.sha256 {
            return GateResult::Block(format!(
                "o trecho da fala {} não bate com o recibo",
                recibo.posicao
            ));
        }

        GateResult::Pass
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_approved_capsule_passes() {
        let gate = WriteGate::new();
        let capsule = EvidenceCapsule::new(
            "User authentication verified",
            vec!["log:auth_success_2024.log".to_string()],
            "Allow profile update".to_string(),
            Disposition::Approved,
        );
        assert_eq!(gate.validate(&capsule), GateResult::Pass);
    }

    #[test]
    fn test_rejected_capsule_blocks() {
        let gate = WriteGate::new();
        let capsule = EvidenceCapsule::new(
            "Unverified claim",
            vec!["some_evidence".to_string()],
            "Reject".to_string(),
            Disposition::Rejected("No corroborating source".to_string()),
        );
        match gate.validate(&capsule) {
            GateResult::Block(msg) => assert!(msg.contains("rejected")),
            other => panic!("Expected Block, got {:?}", other),
        }
    }

    #[test]
    fn test_pending_review_blocks() {
        let gate = WriteGate::new();
        let capsule = EvidenceCapsule::new(
            "Needs review",
            vec!["evidence".to_string()],
            "Defer".to_string(),
            Disposition::PendingReview,
        );
        assert!(!gate.validate(&capsule).is_allowed());
    }

    #[test]
    fn test_insufficient_evidence_blocks() {
        let gate = WriteGate::new().with_min_evidence(3);
        let capsule = EvidenceCapsule::new(
            "Finding",
            vec!["one_item".to_string()],
            "Approve".to_string(),
            Disposition::Approved,
        );
        match gate.validate(&capsule) {
            GateResult::Block(msg) => assert!(msg.contains("Insufficient evidence")),
            other => panic!("Expected Block, got {:?}", other),
        }
    }

    #[test]
    fn test_empty_evidence_warns() {
        let gate = WriteGate::new();
        let capsule = EvidenceCapsule::new(
            "Finding",
            vec!["".to_string()],
            "Approve".to_string(),
            Disposition::Approved,
        );
        match gate.validate(&capsule) {
            GateResult::Warn(_) => {}
            other => panic!("Expected Warn, got {:?}", other),
        }
    }

    #[test]
    fn test_gate_result_is_allowed() {
        assert!(GateResult::Pass.is_allowed());
        assert!(GateResult::Warn("w".to_string()).is_allowed());
        assert!(!GateResult::Block("b".to_string()).is_allowed());
    }

    #[test]
    fn recibo_legitimo_passa() {
        let gate = WriteGate::new();
        let falas = vec![FalaConferivel {
            da_pessoa: true,
            texto: "quero salvar isso",
        }];
        let recibo = ReciboDeTrecho::novo("sessao-1", 0, "quero salvar isso");
        let resultado = gate.conferir_recibo(Some(&recibo), "sessao-1", &falas);
        assert_eq!(resultado, GateResult::Pass);
    }

    #[test]
    fn sem_recibo_bloqueia() {
        let gate = WriteGate::new();
        let falas = vec![FalaConferivel {
            da_pessoa: true,
            texto: "texto",
        }];
        let resultado = gate.conferir_recibo(None, "sessao-1", &falas);
        assert_eq!(
            resultado,
            GateResult::Block("sem recibo do trecho da conversa".to_string())
        );
    }

    #[test]
    fn outra_sessao_bloqueia() {
        let gate = WriteGate::new();
        let falas = vec![FalaConferivel {
            da_pessoa: true,
            texto: "texto",
        }];
        let recibo = ReciboDeTrecho::novo("outra-sessao", 0, "texto");
        let resultado = gate.conferir_recibo(Some(&recibo), "sessao-1", &falas);
        assert_eq!(
            resultado,
            GateResult::Block("recibo de outra sessão: outra-sessao".to_string())
        );
    }

    #[test]
    fn posicao_inexistente_bloqueia() {
        let gate = WriteGate::new();
        let falas = vec![FalaConferivel {
            da_pessoa: true,
            texto: "texto",
        }];
        let recibo = ReciboDeTrecho::novo("sessao-1", 5, "texto");
        let resultado = gate.conferir_recibo(Some(&recibo), "sessao-1", &falas);
        assert_eq!(
            resultado,
            GateResult::Block("a fala 5 não existe nesta sessão".to_string())
        );
    }

    #[test]
    fn fala_de_ferramenta_bloqueia() {
        let gate = WriteGate::new();
        let falas = vec![FalaConferivel {
            da_pessoa: false,
            texto: "resultado da busca",
        }];
        let recibo = ReciboDeTrecho::novo("sessao-1", 0, "resultado da busca");
        let resultado = gate.conferir_recibo(Some(&recibo), "sessao-1", &falas);
        assert_eq!(
            resultado,
            GateResult::Block(
                "a fala 0 não é da pessoa (conteúdo externo não vira memória)".to_string()
            )
        );
    }

    #[test]
    fn hash_errado_bloqueia() {
        let gate = WriteGate::new();
        let falas = vec![FalaConferivel {
            da_pessoa: true,
            texto: "texto alterado",
        }];
        let recibo = ReciboDeTrecho::novo("sessao-1", 0, "texto original");
        let resultado = gate.conferir_recibo(Some(&recibo), "sessao-1", &falas);
        assert_eq!(
            resultado,
            GateResult::Block("o trecho da fala 0 não bate com o recibo".to_string())
        );
    }

    #[test]
    fn em_texto_de_texto_ida_e_volta() {
        let recibo = ReciboDeTrecho::novo("sessao-1", 3, "não é isso, é vírgula");
        let texto = recibo.em_texto();
        let restaurado = ReciboDeTrecho::de_texto(&texto).unwrap();
        assert_eq!(recibo, restaurado);
    }

    #[test]
    fn de_texto_recusa_hash_invalido() {
        assert!(ReciboDeTrecho::de_texto("x#1:zz").is_none());
    }

    #[test]
    fn de_texto_recusa_sessao_vazia() {
        assert!(ReciboDeTrecho::de_texto("#1:0123456789abcdef").is_none());
    }

    #[test]
    fn de_texto_recusa_posicao_invalida() {
        assert!(ReciboDeTrecho::de_texto("x#a:0123456789abcdef").is_none());
    }
}
