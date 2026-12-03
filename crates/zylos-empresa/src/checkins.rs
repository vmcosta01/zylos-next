//! Check-ins proativos do coordenador por regra (F35.5).
//!
//! O coordenador de um projeto (F31) não precisa esperar ser chamado: de tempos em tempos ele
//! olha a situação e decide, por esta tabela, se manda um check-in para o dono:
//!
//! | Situação                                         | Decisão                         |
//! |--------------------------------------------------|---------------------------------|
//! | último check-in há menos de 20 h                 | nada (regra que vence todas)    |
//! | falha nova desde o último check-in               | imediato                        |
//! | pedido ao humano esperando há mais de 4 h        | imediato                        |
//! | sem tarefa aberta e sem atividade há 7 dias      | silêncio (projeto dormente)     |
//! | projeto com menos de 3 dias                      | diário                          |
//! | último check-in há 7 dias ou mais (ou nunca)     | semanal                         |
//! | qualquer outro caso                              | nada                            |
//!
//! A função é pura: quem chama (o relógio do coordenador) passa a situação e grava a hora do
//! check-in enviado.

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

/// Intervalo mínimo entre dois check-ins.
pub const INTERVALO_MINIMO_H: i64 = 20;
/// Pedido ao humano parado há mais que isso pede check-in imediato.
pub const PENDENCIA_URGENTE_H: i64 = 4;
/// Sem atividade há tanto tempo e sem tarefa aberta: projeto dormente.
pub const DORMENTE_DIAS: i64 = 7;
/// Primeiros dias do projeto: check-in diário.
pub const PRIMEIROS_DIAS: i64 = 3;
/// Depois: semanal.
pub const SEMANA_DIAS: i64 = 7;

/// O que o coordenador sabe do projeto agora.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Situacao {
    pub criado_em: DateTime<Utc>,
    /// Última mensagem, tarefa ou execução (de pessoa ou agente).
    pub ultima_atividade: DateTime<Utc>,
    pub ultimo_checkin: Option<DateTime<Utc>>,
    /// Execuções que falharam depois do último check-in.
    pub falhas_novas: u32,
    /// Pedido ao humano (aprovação, pergunta, segredo) aberto há mais tempo, se houver.
    pub pendencia_mais_antiga: Option<DateTime<Utc>>,
    pub tarefas_abertas: u32,
}

/// A decisão.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Checkin {
    Nenhum,
    /// Projeto dormente: não incomodar.
    Silencio,
    Diario,
    Semanal,
    Imediato {
        motivo: String,
    },
}

impl Checkin {
    pub fn envia(&self) -> bool {
        matches!(
            self,
            Checkin::Diario | Checkin::Semanal | Checkin::Imediato { .. }
        )
    }
}

/// Aplica a tabela.
pub fn decidir(s: &Situacao, agora: DateTime<Utc>) -> Checkin {
    if let Some(u) = s.ultimo_checkin {
        if agora - u < Duration::hours(INTERVALO_MINIMO_H) {
            return Checkin::Nenhum;
        }
    }
    if s.falhas_novas > 0 {
        return Checkin::Imediato {
            motivo: format!(
                "{} execução(ões) falharam desde o último check-in",
                s.falhas_novas
            ),
        };
    }
    if let Some(p) = s.pendencia_mais_antiga {
        if agora - p >= Duration::hours(PENDENCIA_URGENTE_H) {
            return Checkin::Imediato {
                motivo: format!(
                    "há um pedido esperando por você há {} h",
                    (agora - p).num_hours()
                ),
            };
        }
    }
    if s.tarefas_abertas == 0 && agora - s.ultima_atividade >= Duration::days(DORMENTE_DIAS) {
        return Checkin::Silencio;
    }
    if agora - s.criado_em < Duration::days(PRIMEIROS_DIAS) {
        return Checkin::Diario;
    }
    match s.ultimo_checkin {
        None => Checkin::Semanal,
        Some(u) if agora - u >= Duration::days(SEMANA_DIAS) => Checkin::Semanal,
        _ => Checkin::Nenhum,
    }
}

/// Texto curto do check-in, em linguagem simples.
pub fn texto(projeto: &str, c: &Checkin, s: &Situacao) -> Option<String> {
    let base = format!(
        "{} tarefa(s) aberta(s), {} falha(s) nova(s)",
        s.tarefas_abertas, s.falhas_novas
    );
    match c {
        Checkin::Nenhum | Checkin::Silencio => None,
        Checkin::Diario => Some(format!("Check-in diário do projeto {projeto}: {base}.")),
        Checkin::Semanal => Some(format!("Check-in semanal do projeto {projeto}: {base}.")),
        Checkin::Imediato { motivo } => Some(format!(
            "Projeto {projeto} precisa de você: {motivo}. ({base})"
        )),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn h(horas: i64) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-12-01T00:00:00Z")
            .unwrap()
            .with_timezone(&Utc)
            + Duration::hours(horas)
    }

    fn base() -> Situacao {
        Situacao {
            criado_em: h(0),
            ultima_atividade: h(0),
            ultimo_checkin: None,
            falhas_novas: 0,
            pendencia_mais_antiga: None,
            tarefas_abertas: 2,
        }
    }

    #[test]
    fn os_seis_casos_da_tabela() {
        // 1. Primeiros dias: diário.
        let s = Situacao {
            ultimo_checkin: Some(h(10)),
            ultima_atividade: h(30),
            ..base()
        };
        assert_eq!(decidir(&s, h(34)), Checkin::Diario);
        // 2. Falha nova: imediato, mesmo fora dos primeiros dias.
        let s = Situacao {
            falhas_novas: 2,
            ultimo_checkin: Some(h(200)),
            ..base()
        };
        assert!(matches!(decidir(&s, h(230)), Checkin::Imediato { .. }));
        // 3. Pedido parado há 5 h: imediato.
        let s = Situacao {
            pendencia_mais_antiga: Some(h(225)),
            ultimo_checkin: Some(h(200)),
            ..base()
        };
        assert!(matches!(decidir(&s, h(230)), Checkin::Imediato { .. }));
        // 4. Dormente: silêncio, mesmo há muito sem check-in.
        let s = Situacao {
            tarefas_abertas: 0,
            ultima_atividade: h(100),
            ultimo_checkin: Some(h(100)),
            ..base()
        };
        assert_eq!(decidir(&s, h(100 + 24 * 8)), Checkin::Silencio);
        // 5. Depois dos primeiros dias, uma semana sem check-in: semanal.
        let s = Situacao {
            ultimo_checkin: Some(h(100)),
            ultima_atividade: h(200),
            ..base()
        };
        assert_eq!(decidir(&s, h(100 + 24 * 7)), Checkin::Semanal);
        // 6. Menos de 20 h do último: nada, mesmo com falha.
        let s = Situacao {
            falhas_novas: 5,
            ultimo_checkin: Some(h(220)),
            ..base()
        };
        assert_eq!(decidir(&s, h(230)), Checkin::Nenhum);
    }

    /// Simula 60 dias, hora a hora, com falhas e pedidos aparecendo: nunca dois check-ins
    /// com menos de 20 h entre eles.
    #[test]
    fn nunca_dois_checkins_em_menos_de_20_horas() {
        let mut s = base();
        let mut enviados: Vec<DateTime<Utc>> = Vec::new();
        let mut semente: u64 = 42;
        let mut sorteio = || {
            semente = semente
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (semente >> 33) % 100
        };
        for hora in 0..(24 * 60) {
            let agora = h(hora);
            match sorteio() {
                0..=4 => s.falhas_novas += 1,
                5..=8 => s.pendencia_mais_antiga = s.pendencia_mais_antiga.or(Some(agora)),
                9..=20 => s.ultima_atividade = agora,
                _ => {}
            }
            if hora == 24 * 30 {
                s.tarefas_abertas = 0; // fica dormente por um tempo
            }
            if hora == 24 * 45 {
                s.tarefas_abertas = 3;
            }
            let c = decidir(&s, agora);
            if c.envia() {
                assert!(texto("p", &c, &s).is_some());
                enviados.push(agora);
                s.ultimo_checkin = Some(agora);
                s.falhas_novas = 0;
                s.pendencia_mais_antiga = None;
            }
        }
        assert!(
            enviados.len() > 5,
            "quase nenhum check-in: {}",
            enviados.len()
        );
        for par in enviados.windows(2) {
            assert!(par[1] - par[0] >= Duration::hours(INTERVALO_MINIMO_H));
        }
    }
}
