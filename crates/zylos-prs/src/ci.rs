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
    /// A máquina do CI falhou (comando sumido, disco cheio, limite de chamadas): não é culpa
    /// do código e não adianta investigar o PR.
    Ambiente(String),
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
];

/// Trechos de falha da máquina do CI (54.13: separar ambiente de código).
const AMBIENTE: &[(&str, &str)] = &[
    ("exit code 127", "comando não encontrado (127)"),
    ("command not found", "comando não encontrado"),
    ("no space left on device", "disco do runner cheio"),
    ("429 too many requests", "limite de chamadas (429)"),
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
    if let Some((_, m)) = AMBIENTE.iter().find(|(p, _)| log_min.contains(p)) {
        return Falha::Ambiente((*m).to_string());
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
    /// Avisar que a máquina do CI falhou; o autor não é culpado.
    Ambiente { motivo: String },
}

/// Decide a ação. `ja_rodou_de_novo` diz se este check (mesmo nome, mesmo commit) já foi
/// rodado de novo uma vez: a segunda falha passageira passa a contar como real.
pub fn acao(check: &Check, falha: &Falha, ja_rodou_de_novo: bool) -> Acao {
    match (falha, check.execucao) {
        (Falha::Ambiente(m), _) => Acao::Ambiente { motivo: m.clone() },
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

/// Quantos testes o log diz que rodaram: soma `test result: ... N passed; M failed` (libtest)
/// e `Summary [...] N tests run` (nextest). `None` quando o log não tem esses marcadores.
pub fn testes_rodados(log: &str) -> Option<u64> {
    let mut total = None;
    for linha in log.lines() {
        let l = linha.to_lowercase();
        let n = if let Some(resto) = l.split("test result:").nth(1) {
            // "ok. 3 passed; 0 failed" ou "FAILED. 2 passed; 1 failed": o "failed" que conta
            // é o que vem depois do "passed".
            resto.find(" passed").and_then(|p| {
                Some(numero_antes(resto, " passed")? + numero_antes(&resto[p..], " failed")?)
            })
        } else if l.contains("summary") {
            numero_antes(&l, " tests run").or_else(|| numero_antes(&l, " test run"))
        } else {
            None
        };
        if let Some(n) = n {
            total = Some(total.unwrap_or(0) + n);
        }
    }
    total
}

/// O número logo antes de `marca` (ex.: "3" em "ok. 3 passed").
fn numero_antes(texto: &str, marca: &str) -> Option<u64> {
    let antes = &texto[..texto.find(marca)?];
    antes.split_whitespace().last()?.parse().ok()
}

/// ZERO-RUN: o job "passou" sem rodar nenhum teste. Conta como falha (54.13).
pub fn zero_run(log: &str) -> bool {
    testes_rodados(log) == Some(0)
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

    #[test]
    fn conta_testes_e_acha_zero_run() {
        let zero = "test result: ok. 0 passed; 0 failed; 0 ignored\ntest result: ok. 0 passed; 0 failed; 2 filtered out";
        assert_eq!(testes_rodados(zero), Some(0));
        assert!(zero_run(zero));
        let tres = "running 3 tests\ntest result: ok. 3 passed; 0 failed; 1 ignored";
        assert_eq!(testes_rodados(tres), Some(3));
        let falhou = "test result: FAILED. 2 passed; 1 failed; 0 ignored";
        assert_eq!(testes_rodados(falhou), Some(3));
        assert_eq!(
            testes_rodados("     Summary [   1.2s] 5 tests run: 5 passed"),
            Some(5)
        );
        assert_eq!(testes_rodados("Compiling zylos v1.0"), None);
        assert!(!zero_run("Compiling zylos v1.0"));
    }

    #[test]
    fn ambiente_nao_culpa_o_codigo_mas_erro_real_ganha() {
        let c = ck(EstadoCheck::Vermelho);
        for (log, m) in [
            (
                "Process completed with exit code 127.",
                "comando não encontrado (127)",
            ),
            ("bash: cargo: command not found", "comando não encontrado"),
            (
                "No space left on device (os error 28)",
                "disco do runner cheio",
            ),
            ("HTTP 429 Too Many Requests", "limite de chamadas (429)"),
        ] {
            let f = classificar(&c, Some(log));
            assert_eq!(f, Falha::Ambiente(m.into()));
            assert_eq!(acao(&c, &f, false), Acao::Ambiente { motivo: m.into() });
        }
        assert!(matches!(
            classificar(&c, Some("command not found\nerror[E0308]: x")),
            Falha::Real(_)
        ));
    }
}
