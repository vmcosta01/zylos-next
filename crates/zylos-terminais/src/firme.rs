//! Estado firme: o estado bruto da cauda pisca; só vira o mostrado com
//! confirmações seguidas ou com o teto de tempo. O relógio entra por parâmetro.

use crate::estado::Estado;
use std::time::{Duration, Instant};

/// Observações seguidas do mesmo estado para trocar o mostrado.
pub const CONFIRMACOES: u32 = 3;
/// Tempo máximo que um candidato espera antes de virar o mostrado.
pub const TETO: Duration = Duration::from_millis(700);
/// Depois disso sem ninguém olhar, o mostrado não vale mais: a próxima observação manda. A
/// tela só pede a lista quando a pessoa abre ou atualiza; sem isso ela veria o estado velho.
pub const VALIDADE: Duration = Duration::from_secs(5);

/// Estado mostrado, com o candidato que ainda não confirmou.
pub struct Firme {
    mostrado: Estado,
    candidato: Option<(Estado, u32, Instant)>,
    ultima: Option<Instant>,
}

impl Firme {
    /// Começa mostrando o estado dado.
    pub fn novo(e: Estado) -> Self {
        Self {
            mostrado: e,
            candidato: None,
            ultima: None,
        }
    }

    /// Observa um estado visto e devolve o mostrado depois da observação.
    pub fn observar(&mut self, visto: Estado, agora: Instant) -> Estado {
        let velho = self
            .ultima
            .replace(agora)
            .is_none_or(|u| agora.saturating_duration_since(u) >= VALIDADE);
        if visto == Estado::Terminou || self.mostrado == Estado::Terminou {
            self.mostrado = Estado::Terminou;
            self.candidato = None;
            return self.mostrado;
        }
        if velho
            || visto == self.mostrado
            || (self.mostrado == Estado::EsperandoVoce && visto == Estado::Trabalhando)
        {
            self.mostrado = visto;
            self.candidato = None;
            return self.mostrado;
        }
        match &mut self.candidato {
            Some((estado, n, primeiro)) if *estado == visto => {
                *n += 1;
                if *n >= CONFIRMACOES || agora.saturating_duration_since(*primeiro) >= TETO {
                    self.mostrado = visto;
                    self.candidato = None;
                }
            }
            _ => {
                self.candidato = Some((visto, 1, agora));
            }
        }
        self.mostrado
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::time::Duration;

    fn base() -> Instant {
        Instant::now()
    }

    /// Já observado em `e` no instante `t`.
    fn firme(e: Estado, t: Instant) -> Firme {
        let mut f = Firme::novo(e);
        f.observar(e, t);
        f
    }

    #[test]
    fn sem_olhar_ha_tempo_vale_o_que_se_ve() {
        let t = base();
        let mut f = Firme::novo(Estado::Ocioso);
        assert_eq!(f.observar(Estado::EsperandoVoce, t), Estado::EsperandoVoce);
        assert_eq!(f.observar(Estado::Ocioso, t + VALIDADE), Estado::Ocioso);
    }

    #[test]
    fn piscada_unica_nao_muda() {
        let t = base();
        let mut f = firme(Estado::Trabalhando, t);
        assert_eq!(f.observar(Estado::Ocioso, t), Estado::Trabalhando);
        assert_eq!(f.observar(Estado::Trabalhando, t), Estado::Trabalhando);
    }

    #[test]
    fn tres_seguidas_mudam() {
        let t = base();
        let mut f = firme(Estado::Trabalhando, t);
        assert_eq!(f.observar(Estado::Ocioso, t), Estado::Trabalhando);
        assert_eq!(
            f.observar(Estado::Ocioso, t + Duration::from_millis(100)),
            Estado::Trabalhando
        );
        assert_eq!(
            f.observar(Estado::Ocioso, t + Duration::from_millis(200)),
            Estado::Ocioso
        );
    }

    #[test]
    fn teto_de_700ms_muda_com_duas() {
        let t = base();
        let mut f = firme(Estado::Trabalhando, t);
        assert_eq!(f.observar(Estado::Ocioso, t), Estado::Trabalhando);
        assert_eq!(
            f.observar(Estado::Ocioso, t + Duration::from_millis(700)),
            Estado::Ocioso
        );
    }

    #[test]
    fn terminou_na_hora_e_nao_volta() {
        let t = base();
        let mut f = firme(Estado::Trabalhando, t);
        assert_eq!(f.observar(Estado::Terminou, t), Estado::Terminou);
        assert_eq!(
            f.observar(Estado::Trabalhando, t + Duration::from_millis(100)),
            Estado::Terminou
        );
    }

    #[test]
    fn esperando_para_trabalhando_na_hora() {
        let t = base();
        let mut f = firme(Estado::EsperandoVoce, t);
        assert_eq!(f.observar(Estado::Trabalhando, t), Estado::Trabalhando);
    }
}
