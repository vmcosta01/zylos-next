//! 63.2 — Freio de gasto pelas janelas de cota do provedor.
//!
//! O [`crate::orcamento::OrcamentoDiario`] conta dólares que nós estimamos; o provedor conta
//! a cota dele em janelas próprias (5 h, semana, mês). Este módulo decide se a evolução pode
//! gastar olhando essas janelas: bloqueia pela **pior** janela (uso ≥ limiar ou estado
//! diferente de "ok") e trata "não consegui medir" como estado próprio, que também bloqueia
//! e não se confunde com "gastei demais".

use serde::{Deserialize, Serialize};

/// Uma janela de cota como o provedor informou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Janela {
    /// Nome legível ("5h", "semana", "mes").
    pub nome: String,
    /// Fração usada (0.0 a 1.0). `None` = o provedor não informou o uso desta janela.
    pub usado_fracao: Option<f64>,
    /// Estado que o provedor declarou ("ok", "limitado", ...).
    pub estado: String,
}

/// Decisão do freio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Freio {
    /// Todas as janelas abaixo do limiar e em "ok".
    Livre,
    /// A pior janela passou do limiar ou não está "ok".
    PorJanela { nome: String, fracao: Option<f64> },
    /// Não deu para medir a cota: bloqueia, mas não é "gastei demais".
    NaoMedido { motivo: String },
}

impl Freio {
    pub fn livre(&self) -> bool {
        matches!(self, Freio::Livre)
    }
}

/// Quem sabe ler a cota de um provedor.
pub trait MedidorCota {
    fn medir(&self) -> Result<Vec<Janela>, String>;
}

/// Limiar padrão: a partir de 90% de uso numa janela, para.
pub const LIMIAR_PADRAO: f64 = 0.9;

/// Decide o freio a partir da medida. Erro, lista vazia ou janela sem uso informado viram
/// [`Freio::NaoMedido`]; janela fora de "ok" ou com uso ≥ `limiar` vira [`Freio::PorJanela`]
/// (a pior delas).
pub fn decidir(medida: Result<Vec<Janela>, String>, limiar: f64) -> Freio {
    let janelas = match medida {
        Err(motivo) => return Freio::NaoMedido { motivo },
        Ok(j) if j.is_empty() => {
            return Freio::NaoMedido {
                motivo: "o provedor não informou nenhuma janela".into(),
            }
        }
        Ok(j) => j,
    };
    let limiar = if limiar.is_finite() { limiar } else { 0.0 };
    let mut pior: Option<(&Janela, f64)> = None;
    for j in &janelas {
        let fracao = match j.usado_fracao {
            Some(f) if f.is_finite() => f,
            _ => {
                return Freio::NaoMedido {
                    motivo: format!("a janela {} veio sem uso medido", j.nome),
                }
            }
        };
        // Estado fora de "ok" pesa como janela cheia.
        let peso = if j.estado.trim().eq_ignore_ascii_case("ok") {
            fracao
        } else {
            f64::INFINITY
        };
        if pior.is_none_or(|(_, p)| peso > p) {
            pior = Some((j, peso));
        }
    }
    match pior {
        Some((j, peso)) if peso >= limiar => Freio::PorJanela {
            nome: j.nome.clone(),
            fracao: j.usado_fracao,
        },
        _ => Freio::Livre,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn j(nome: &str, f: Option<f64>, estado: &str) -> Janela {
        Janela {
            nome: nome.into(),
            usado_fracao: f,
            estado: estado.into(),
        }
    }

    #[test]
    fn todas_abaixo_do_limiar_e_ok_libera() {
        let f = decidir(
            Ok(vec![j("5h", Some(0.2), "ok"), j("semana", Some(0.5), "ok")]),
            0.9,
        );
        assert_eq!(f, Freio::Livre);
    }

    #[test]
    fn a_pior_janela_manda() {
        let f = decidir(
            Ok(vec![
                j("5h", Some(0.3), "ok"),
                j("semana", Some(0.95), "ok"),
                j("mes", Some(0.91), "ok"),
            ]),
            0.9,
        );
        assert_eq!(
            f,
            Freio::PorJanela {
                nome: "semana".into(),
                fracao: Some(0.95)
            }
        );
    }

    #[test]
    fn estado_diferente_de_ok_bloqueia_mesmo_com_uso_baixo() {
        let f = decidir(Ok(vec![j("5h", Some(0.1), "limitado")]), 0.9);
        assert!(matches!(f, Freio::PorJanela { ref nome, .. } if nome == "5h"));
    }

    #[test]
    fn nao_medir_bloqueia_como_estado_proprio() {
        for medida in [
            Err("timeout".to_string()),
            Ok(vec![]),
            Ok(vec![j("5h", Some(0.1), "ok"), j("mes", None, "ok")]),
            Ok(vec![j("5h", Some(f64::NAN), "ok")]),
        ] {
            let f = decidir(medida, 0.9);
            assert!(matches!(f, Freio::NaoMedido { .. }), "{f:?}");
            assert!(!f.livre());
        }
    }
}
