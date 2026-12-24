//! CI que fica na fila sem começar (79.2): o prazo, o cancelamento e o aviso.

use crate::modelo::{Check, EstadoCheck};
use chrono::{DateTime, Duration};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Um CI parado na fila, guardado por chave `"{sha}:{execucao}"` (ou `"{sha}:sem-checks"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parado {
    /// Quando o prazo começou (RFC 3339).
    pub desde: String,
    /// Ids dos checks na fila, em ordem.
    pub esperando: Vec<u64>,
    /// Se a fila já cancelou a execução por prazo.
    pub cancelada: bool,
}

/// O que fazer com um grupo de checks na fila.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Passo {
    Esperar,
    Cancelar { execucao: u64, nome: String },
    Avisar { nome: String },
}

/// Chave de um CI parado: `"{sha}:{execucao}"`, ou `"{sha}:sem-checks"` sem execução.
pub fn chave(sha: &str, execucao: Option<u64>) -> String {
    match execucao {
        Some(e) => format!("{sha}:{e}"),
        None => format!("{sha}:sem-checks"),
    }
}

/// Agrupa os checks por execução: só as que têm pelo menos um `NaFila` e nenhum `Rodando`.
/// Devolve `(execucao, nome do primeiro na fila, ids dos checks na fila)`. Lista vazia vira
/// um grupo `(None, "nenhum check apareceu", vec![])`. Checks sem execução não entram.
pub fn grupos(checks: &[Check]) -> Vec<(Option<u64>, String, Vec<u64>)> {
    if checks.is_empty() {
        return vec![(None, "nenhum check apareceu".to_string(), vec![])];
    }
    let mut v: Vec<(Option<u64>, String, Vec<u64>)> = Vec::new();
    for c in checks {
        let Some(execucao) = c.execucao else {
            continue;
        };
        let pos = v.iter().position(|(e, _, _)| *e == Some(execucao));
        match pos {
            Some(i) => {
                if c.estado == EstadoCheck::NaFila {
                    v[i].2.push(c.id);
                }
            }
            None => {
                if c.estado == EstadoCheck::NaFila {
                    v.push((Some(execucao), c.nome.clone(), vec![c.id]));
                }
            }
        }
    }
    v.retain(|(_, _, ids)| !ids.is_empty());
    // Uma execução com algum job rodando não é CI que não começou.
    v.retain(|(e, _, _)| {
        !checks
            .iter()
            .any(|c| c.execucao == *e && c.estado == EstadoCheck::Rodando)
    });
    v
}

/// Decide o passo de um grupo, guardando o estado em `p`. `grupo` é `(execucao, nome, ids)`.
/// `prazo_min` 0 desliga: sempre `Esperar`, sem gravar.
pub fn passo(
    p: &mut BTreeMap<String, Parado>,
    sha: &str,
    grupo: &(Option<u64>, String, Vec<u64>),
    agora: &str,
    prazo_min: u32,
    ja_repetida: bool,
) -> Passo {
    if prazo_min == 0 {
        return Passo::Esperar;
    }
    let (execucao, nome, ids) = grupo;
    let chave = chave(sha, *execucao);
    let guardado = p.get(&chave).cloned();
    let mut parado = match guardado {
        Some(g) if g.esperando == *ids => g,
        _ => {
            // Primeira vez ou lista diferente: houve progresso, o prazo recomeça.
            Parado {
                desde: agora.to_string(),
                esperando: ids.clone(),
                cancelada: false,
            }
        }
    };
    let Ok(agora_dt) = DateTime::parse_from_rfc3339(agora) else {
        p.insert(chave, parado);
        return Passo::Esperar;
    };
    let Ok(desde_dt) = DateTime::parse_from_rfc3339(&parado.desde) else {
        parado.desde = agora.to_string();
        p.insert(chave, parado);
        return Passo::Esperar;
    };
    let prazo = Duration::minutes(prazo_min as i64);
    if agora_dt < desde_dt + prazo {
        p.insert(chave, parado);
        return Passo::Esperar;
    }
    match execucao {
        Some(e) if !parado.cancelada && !ja_repetida => {
            parado.cancelada = true;
            p.insert(chave, parado);
            Passo::Cancelar {
                execucao: *e,
                nome: nome.clone(),
            }
        }
        Some(_) if parado.cancelada => {
            // Já cancelada, mas ainda na fila: o GitHub demora. Espera outro prazo inteiro.
            if agora_dt < desde_dt + prazo * 2 {
                p.insert(chave, parado);
                Passo::Esperar
            } else {
                p.insert(chave, parado);
                Passo::Avisar { nome: nome.clone() }
            }
        }
        _ => {
            p.insert(chave, parado);
            Passo::Avisar { nome: nome.clone() }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(id: u64, nome: &str, estado: EstadoCheck, execucao: Option<u64>) -> Check {
        Check {
            id,
            nome: nome.into(),
            estado,
            execucao,
        }
    }

    fn grupo(execucao: Option<u64>, nome: &str, ids: Vec<u64>) -> (Option<u64>, String, Vec<u64>) {
        (execucao, nome.to_string(), ids)
    }

    #[test]
    fn chave_com_e_sem_execucao() {
        assert_eq!(chave("abc", Some(7)), "abc:7");
        assert_eq!(chave("abc", None), "abc:sem-checks");
    }

    #[test]
    fn grupos_vazio_e_sem_execucao() {
        assert_eq!(
            grupos(&[]),
            vec![(None, "nenhum check apareceu".to_string(), vec![])]
        );
        assert!(grupos(&[check(1, "Testes", EstadoCheck::NaFila, None)]).is_empty());
    }

    #[test]
    fn grupos_so_na_fila_e_sem_rodando() {
        let checks = vec![
            check(1, "Testes", EstadoCheck::NaFila, Some(10)),
            check(2, "Lint", EstadoCheck::NaFila, Some(10)),
            check(3, "Testes", EstadoCheck::Rodando, Some(20)),
            check(4, "Lint", EstadoCheck::NaFila, Some(20)),
        ];
        assert_eq!(
            grupos(&checks),
            vec![(Some(10), "Testes".to_string(), vec![1, 2])]
        );
    }

    #[test]
    fn progresso_reinicia_o_prazo() {
        let mut p = BTreeMap::new();
        let g1 = grupo(Some(10), "Testes", vec![1]);
        assert_eq!(
            passo(&mut p, "sha", &g1, "2026-12-12T03:00:00Z", 120, false),
            Passo::Esperar
        );
        // 05:01: vencido, cancela.
        assert_eq!(
            passo(&mut p, "sha", &g1, "2026-12-12T05:01:00Z", 120, false),
            Passo::Cancelar {
                execucao: 10,
                nome: "Testes".into()
            }
        );
        // Ids novos: progresso, o prazo recomeça.
        let g2 = grupo(Some(10), "Testes", vec![2]);
        assert_eq!(
            passo(&mut p, "sha", &g2, "2026-12-12T05:06:00Z", 120, true),
            Passo::Esperar
        );
        // 07:11: vencido de novo, mas já repetida: avisa.
        assert_eq!(
            passo(&mut p, "sha", &g2, "2026-12-12T07:11:00Z", 120, true),
            Passo::Avisar {
                nome: "Testes".into()
            }
        );
    }

    #[test]
    fn ci_falso_que_nunca_inicia() {
        let mut p = BTreeMap::new();
        let g = grupo(Some(10), "Testes", vec![1]);
        assert_eq!(
            passo(&mut p, "sha", &g, "2026-12-12T03:00:00Z", 120, false),
            Passo::Esperar
        );
        assert_eq!(
            passo(&mut p, "sha", &g, "2026-12-12T05:01:00Z", 120, false),
            Passo::Cancelar {
                execucao: 10,
                nome: "Testes".into()
            }
        );
        // Ainda na fila depois de cancelar: espera outro prazo inteiro.
        assert_eq!(
            passo(&mut p, "sha", &g, "2026-12-12T05:06:00Z", 120, false),
            Passo::Esperar
        );
        // Repetida com ids novos: o prazo recomeça.
        let g2 = grupo(Some(10), "Testes", vec![2]);
        assert_eq!(
            passo(&mut p, "sha", &g2, "2026-12-12T05:10:00Z", 120, true),
            Passo::Esperar
        );
        assert_eq!(
            passo(&mut p, "sha", &g2, "2026-12-12T07:11:00Z", 120, true),
            Passo::Avisar {
                nome: "Testes".into()
            }
        );
        // Nunca cancela de novo.
        assert_eq!(
            passo(&mut p, "sha", &g2, "2026-12-12T09:30:00Z", 120, true),
            Passo::Avisar {
                nome: "Testes".into()
            }
        );
    }

    #[test]
    fn execucao_com_job_rodando_nao_entra() {
        let checks = vec![
            check(1, "Testes", EstadoCheck::NaFila, Some(10)),
            check(2, "Lint", EstadoCheck::Rodando, Some(10)),
        ];
        assert!(grupos(&checks).is_empty());
    }

    #[test]
    fn prazo_zero_desliga() {
        let mut p = BTreeMap::new();
        let g = grupo(Some(10), "Testes", vec![1]);
        assert_eq!(
            passo(&mut p, "sha", &g, "2026-12-12T03:00:00Z", 0, false),
            Passo::Esperar
        );
        assert!(p.is_empty());
    }

    #[test]
    fn data_ilegivel_recomeca_o_prazo() {
        let mut p = BTreeMap::new();
        let g = grupo(Some(10), "Testes", vec![1]);
        assert_eq!(
            passo(&mut p, "sha", &g, "não é data", 120, false),
            Passo::Esperar
        );
        assert_eq!(p["sha:10"].desde, "não é data");
    }
}
