//! Espera pelo provedor (34.10): quando ele está fora do ar ou sem cota, a execução não
//! morre; fica parada, sem gastar o próprio tempo, e continua quando ele volta.

use std::time::Duration;

use zylos_pensar::espera::{classificar, sem_saldo, TipoRecusa};
use zylos_pensar::linguas::ErroProvedor;

/// Quantas vezes o teto cresce quando a recusa é por excesso de pedidos.
const TETO_DO_EXCESSO: u32 = 4;

/// Quanto uma execução espera pelo provedor antes de falhar.
#[derive(Debug, Clone, Copy)]
pub struct Paciencia {
    /// Total por episódio quando o provedor não diz a hora de volta (sobrecarga, rede).
    pub sobrecarga: Duration,
    /// Total por episódio quando ele diz (cota com hora de reset).
    pub cota: Duration,
    /// A primeira espera; as seguintes dobram.
    pub primeira: Duration,
    /// A maior espera entre duas tentativas sem hora marcada. Com excesso de pedidos é
    /// `TETO_DO_EXCESSO` vezes isto: insistir é o que o mantém.
    pub teto: Duration,
}

impl Default for Paciencia {
    fn default() -> Self {
        Paciencia {
            sobrecarga: Duration::from_secs(30 * 60),
            cota: Duration::from_secs(6 * 60 * 60),
            primeira: Duration::from_secs(5),
            teto: Duration::from_secs(30),
        }
    }
}

/// A próxima espera de uma execução.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Espera {
    pub quanto: Duration,
    /// Até quando, a contar de agora, a pessoa pode ter de esperar.
    pub limite: Duration,
    pub motivo: &'static str,
}

impl Paciencia {
    /// `ZYLOS_PACIENCIA_PROVEDOR_S` (`0` desliga tudo) e `ZYLOS_PACIENCIA_COTA_S`.
    pub fn do_ambiente(ler: &dyn Fn(&str) -> Option<String>) -> Option<Paciencia> {
        let segundos = |nome: &str| ler(nome)?.trim().parse().ok().map(Duration::from_secs);
        let padrao = Paciencia::default();
        let sobrecarga = segundos("ZYLOS_PACIENCIA_PROVEDOR_S").unwrap_or(padrao.sobrecarga);
        (!sobrecarga.is_zero()).then(|| Paciencia {
            sobrecarga,
            cota: segundos("ZYLOS_PACIENCIA_COTA_S").unwrap_or(padrao.cota),
            ..padrao
        })
    }

    /// Quanto esperar depois deste erro. `None` é veto terminal: esperar não resolve, ou a
    /// paciência do episódio acabou. `local`: o modelo roda nesta máquina e, desligado, não
    /// volta sozinho.
    pub fn proxima(
        &self,
        e: &ErroProvedor,
        local: bool,
        ja_esperou: Duration,
        vez: u32,
    ) -> Option<Espera> {
        let (motivo, hora) = match e {
            ErroProvedor::Recusou {
                status,
                trecho,
                espera_s,
                repetir,
            } => {
                if *repetir == Some(false) || sem_saldo(*status, trecho) {
                    return None;
                }
                let motivo = match classificar(*status, trecho) {
                    TipoRecusa::CotaEsgotada if espera_s.is_some() => "cota_esgotada",
                    TipoRecusa::LimiteDeTaxa => "limite_de_taxa",
                    TipoRecusa::Sobrecarga => "sobrecarga",
                    // Quem está na frente do provedor não chegou até ele.
                    TipoRecusa::Outra if matches!(status, 502 | 504 | 520..=523) => "sobrecarga",
                    _ => return None,
                };
                (motivo, espera_s.map(Duration::from_secs))
            }
            ErroProvedor::Rede { .. } if !local => ("rede", None),
            _ => return None,
        };
        let teto = if motivo == "limite_de_taxa" {
            self.teto.saturating_mul(TETO_DO_EXCESSO)
        } else {
            self.teto
        };
        // "Volte em 2 s" repetido não é hora de volta (323): vira só o mínimo da espera, que
        // continua crescendo e desiste no mesmo prazo de quem não diz hora nenhuma.
        if let Some(hora) = hora.filter(|h| *h > teto) {
            return (hora <= self.cota.saturating_sub(ja_esperou)).then_some(Espera {
                quanto: hora,
                limite: hora,
                motivo,
            });
        }
        let falta = self.sobrecarga.saturating_sub(ja_esperou);
        if falta.is_zero() {
            return None;
        }
        let dobro = self.primeira.saturating_mul(2u32.saturating_pow(vez));
        Some(Espera {
            quanto: dobro.min(teto).max(hora.unwrap_or_default()).min(falta),
            limite: falta,
            motivo,
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn recusou(status: u16, trecho: &str, espera_s: Option<u64>) -> ErroProvedor {
        ErroProvedor::Recusou {
            status,
            trecho: trecho.into(),
            espera_s,
            repetir: None,
        }
    }

    fn proxima(e: &ErroProvedor, ja: u64, vez: u32) -> Option<Espera> {
        Paciencia::default().proxima(e, false, Duration::from_secs(ja), vez)
    }

    #[test]
    fn sobrecarga_dobra_ate_o_teto_e_desiste_no_limite() {
        let e = recusou(529, "", None);
        for (vez, s) in [(0, 5), (1, 10), (2, 20), (3, 30), (40, 30)] {
            assert_eq!(proxima(&e, 0, vez).unwrap().quanto, Duration::from_secs(s));
        }
        // Por excesso de pedidos, a espera cresce mais (253).
        let e429 = recusou(429, "", None);
        for (vez, s) in [(3, 40), (4, 80), (5, 120), (40, 120)] {
            let q = proxima(&e429, 0, vez).unwrap().quanto;
            assert_eq!(q, Duration::from_secs(s));
        }
        let fim = proxima(&e, 1790, 9).unwrap();
        assert_eq!((fim.quanto.as_secs(), fim.limite.as_secs()), (10, 10));
        assert_eq!(proxima(&e, 1800, 9), None);
    }

    #[test]
    fn veto_quando_esperar_nao_resolve() {
        for e in [
            recusou(401, "", None),
            recusou(500, "", None),
            recusou(429, "insufficient_quota", None),
            recusou(429, "insufficient_quota", Some(60)),
            recusou(429, "usage limit", None),
            ErroProvedor::Recusou {
                status: 529,
                trecho: String::new(),
                espera_s: None,
                repetir: Some(false),
            },
        ] {
            assert_eq!(proxima(&e, 0, 0), None, "{e:?}");
        }
    }

    #[test]
    fn cota_com_hora_espera_a_hora_se_couber() {
        let uma = proxima(&recusou(429, "usage limit", Some(3600)), 0, 0).unwrap();
        assert_eq!((uma.quanto.as_secs(), uma.limite.as_secs()), (3600, 3600));
        let sete = recusou(429, "usage limit", Some(7 * 3600));
        assert_eq!(proxima(&sete, 0, 0), None);
    }

    /// Defeito 323: com "volte em 2 s" a cada recusa, a espera não crescia e o aviso dizia que a
    /// pessoa esperaria até o próprio minuto.
    #[test]
    fn hora_curta_repetida_nao_impede_a_espera_de_crescer() {
        let e = recusou(503, "", Some(2));
        for (vez, s) in [(0, 5), (1, 10), (2, 20), (3, 30), (40, 30)] {
            let p = proxima(&e, 0, vez).unwrap();
            assert_eq!((p.quanto.as_secs(), p.limite.as_secs()), (s, 1800));
        }
        assert_eq!(proxima(&e, 1800, 9), None);
        // O provedor pediu mais do que a vez daria: vale o pedido dele.
        let e = recusou(503, "", Some(25));
        assert_eq!(proxima(&e, 0, 0).unwrap().quanto.as_secs(), 25);
    }

    #[test]
    fn ambiente_troca_e_desliga() {
        let com = |v: &'static str| {
            Paciencia::do_ambiente(&move |k| {
                (k == "ZYLOS_PACIENCIA_PROVEDOR_S").then(|| v.to_string())
            })
        };
        assert!(com("0").is_none());
        assert_eq!(com("60").unwrap().sobrecarga, Duration::from_secs(60));
        assert_eq!(com("x").unwrap().sobrecarga, Duration::from_secs(1800));
    }
}
