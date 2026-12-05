//! Vigia de CI: separa a falha passageira (rede, fila cancelada, runner perdido), que é rodada
//! de novo uma vez, da falha real, que vai para o investigador de CI vermelho (34.5).

use crate::modelo::{Check, EstadoCheck};
use serde::{Deserialize, Serialize};

/// Como o vigia entende uma falha.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "tipo", content = "motivo")]
pub enum Falha {
    /// Vale rodar de novo (uma vez).
    Passageira(String),
    /// Erro de verdade no código ou nos testes.
    Real(String),
}

/// Trechos de log que indicam problema de infraestrutura, não de código.
const PASSAGEIRA: &[(&str, &str)] = &[
    (
        "could not resolve host",
        "rede: nome do servidor não resolveu",
    ),
    ("connection reset", "rede: conexão caiu"),
    ("connection refused", "rede: conexão recusada"),
    ("etimedout", "rede: tempo esgotado"),
    ("operation timed out", "rede: tempo esgotado"),
    ("502 bad gateway", "servidor remoto fora (502)"),
    ("503 service unavailable", "servidor remoto fora (503)"),
    ("504 gateway", "servidor remoto fora (504)"),
    ("api rate limit exceeded", "limite de chamadas do GitHub"),
    ("secondary rate limit", "limite de chamadas do GitHub"),
    (
        "received a shutdown signal",
        "o runner foi desligado no meio",
    ),
    (
        "lost communication with the server",
        "o runner perdeu contato",
    ),
    ("the operation was canceled", "execução cancelada"),
    ("failed to download", "download falhou"),
    ("spurious network error", "rede: erro passageiro do cargo"),
    ("no space left on device", "disco do runner cheio"),
];

/// Trechos que mostram erro real (ganham dos passageiros).
const REAL: &[(&str, &str)] = &[
    ("error[e", "erro de compilação"),
    ("error: could not compile", "erro de compilação"),
    ("test result: failed", "teste falhou"),
    ("panicked at", "teste entrou em pânico"),
    ("assertion `left == right` failed", "asserção falhou"),
    ("warning: unused", "aviso tratado como erro"),
    ("clippy::", "clippy reclamou"),
    ("diff in ", "formatação (cargo fmt)"),
];

/// Classifica a falha de um check a partir do estado e do log (se houver).
pub fn classificar(check: &Check, log: Option<&str>) -> Falha {
    let log_min = log.map(|l| l.to_lowercase()).unwrap_or_default();
    if let Some((_, m)) = REAL.iter().find(|(p, _)| log_min.contains(p)) {
        return Falha::Real((*m).to_string());
    }
    match check.estado {
        EstadoCheck::Cancelado => {
            return Falha::Passageira("cancelado (fila de CI ou execução mais nova)".into())
        }
        EstadoCheck::TempoEsgotado => return Falha::Passageira("tempo esgotado no runner".into()),
        _ => {}
    }
    if let Some((_, m)) = PASSAGEIRA.iter().find(|(p, _)| log_min.contains(p)) {
        return Falha::Passageira((*m).to_string());
    }
    if log.is_none() {
        return Falha::Real("falhou sem log disponível".into());
    }
    Falha::Real("falha sem padrão conhecido".into())
}

/// O que fazer com um check vermelho.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Acao {
    /// Rodar de novo os jobs que falharam desta execução.
    RodarDeNovo { execucao: u64, motivo: String },
    /// Mandar para o investigador (34.5) e avisar o autor.
    Investigar { motivo: String },
}

/// Decide a ação. `ja_rodou_de_novo` diz se este check (mesmo nome, mesmo commit) já foi
/// rodado de novo uma vez: a segunda falha passageira passa a contar como real.
pub fn acao(check: &Check, falha: &Falha, ja_rodou_de_novo: bool) -> Acao {
    match (falha, check.execucao) {
        (Falha::Passageira(m), Some(execucao)) if !ja_rodou_de_novo => Acao::RodarDeNovo {
            execucao,
            motivo: m.clone(),
        },
        (Falha::Passageira(m), _) => Acao::Investigar {
            motivo: format!("{m} (repetiu depois de rodar de novo ou não dá para rodar de novo)"),
        },
        (Falha::Real(m), _) => Acao::Investigar { motivo: m.clone() },
    }
}

/// Chave estável para lembrar que um check já foi rodado de novo.
pub fn chave_rerun(sha: &str, check: &Check) -> String {
    format!("{sha}:{}", check.nome)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ck(estado: EstadoCheck) -> Check {
        Check {
            id: 7,
            nome: "Testes".into(),
            estado,
            execucao: Some(99),
        }
    }

    #[test]
    fn cancelado_e_rede_sao_passageiros() {
        assert!(matches!(
            classificar(&ck(EstadoCheck::Cancelado), None),
            Falha::Passageira(_)
        ));
        assert!(matches!(
            classificar(
                &ck(EstadoCheck::Vermelho),
                Some("fatal: unable to access: Could not resolve host: github.com")
            ),
            Falha::Passageira(_)
        ));
    }

    #[test]
    fn erro_de_compilacao_e_real_mesmo_com_rede_no_log() {
        let log = "warning: spurious network error\nerror[E0308]: mismatched types";
        assert_eq!(
            classificar(&ck(EstadoCheck::Vermelho), Some(log)),
            Falha::Real("erro de compilação".into())
        );
    }

    #[test]
    fn roda_de_novo_so_uma_vez() {
        let c = ck(EstadoCheck::Cancelado);
        let f = classificar(&c, None);
        assert!(matches!(
            acao(&c, &f, false),
            Acao::RodarDeNovo { execucao: 99, .. }
        ));
        assert!(matches!(acao(&c, &f, true), Acao::Investigar { .. }));
    }

    #[test]
    fn sem_execucao_nao_tem_como_rodar_de_novo() {
        let mut c = ck(EstadoCheck::Cancelado);
        c.execucao = None;
        let f = classificar(&c, None);
        assert!(matches!(acao(&c, &f, false), Acao::Investigar { .. }));
    }
}
