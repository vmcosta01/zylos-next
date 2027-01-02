//! Quantas palavras o rascunho deve propor, pelo tempo que as passadas levam nesta
//! máquina (108.1).
//!
//! O acerto é medido de graça, na sombra: a proposta é comparada com as palavras que o
//! texto de fato seguiu, mesmo quando o motor não a conferiu. Só o tempo precisa de
//! tentativas de verdade, e cada tamanho é tentado poucas vezes.

use std::collections::VecDeque;
use std::time::Duration;

/// Sem amostra de um tamanho maior, cada palavra a mais custa esta fração da passada comum.
const PALPITE: f64 = 0.4;
/// O rascunho só entra se render este tanto mais que a passada comum.
const MARGEM: f64 = 1.05;
/// Depois de tantas passadas comuns, os tempos do rascunho são medidos de novo: uma
/// amostra ruim não vale para sempre.
const REAPRENDER: usize = 512;
/// Amostras de tempo guardadas por tamanho.
const AMOSTRAS: usize = 9;
/// Sombras encerradas guardadas.
const SOMBRAS: usize = 8;
/// Com menos sombras que isto, ainda não há o que decidir.
const SOMBRAS_MINIMAS: usize = 4;

/// Uma proposta acompanhada sem ser conferida pelo motor.
#[derive(Debug, Clone)]
struct Sombra {
    restantes: VecDeque<u32>,
    propostas: usize,
    certas: usize,
}

/// Mede o tempo das passadas e o acerto das propostas, e escolhe o tamanho do rascunho.
#[derive(Debug, Clone)]
pub struct Medidor {
    /// Segundos das últimas rodadas; o índice é o número de propostas (0: passada comum).
    tempos: Vec<VecDeque<f64>>,
    /// Passadas comuns desde a última vez que os tempos do rascunho foram esquecidos.
    comuns: usize,
    sombra: Option<Sombra>,
    /// Propostas e certas das últimas sombras encerradas.
    acertos: VecDeque<(usize, usize)>,
}

impl Medidor {
    /// Medidor para rascunhos de até `maximo` palavras (pelo menos 1).
    pub fn novo(maximo: usize) -> Self {
        Self {
            tempos: vec![VecDeque::new(); maximo.max(1) + 1],
            comuns: 0,
            sombra: None,
            acertos: VecDeque::new(),
        }
    }

    /// Parte de medidas em que o rascunho sempre compensa.
    #[cfg(test)]
    pub(crate) fn que_compensa(maximo: usize) -> Self {
        let mut m = Self::novo(maximo);
        m.tempos[0] = vec![1000.0; AMOSTRAS].into();
        m.acertos = vec![(maximo, maximo); SOMBRAS].into();
        m
    }

    fn maximo(&self) -> usize {
        self.tempos.len() - 1
    }

    /// Conversa nova: o acerto recomeça; os tempos são da máquina e ficam.
    pub fn comecar(&mut self) {
        self.sombra = None;
        self.acertos.clear();
    }

    /// Anota quanto levou uma rodada com `propostas` propostas.
    pub fn anotar_tempo(&mut self, propostas: usize, tempo: Duration) {
        let Some(amostras) = self.tempos.get_mut(propostas) else {
            return;
        };
        guardar(amostras, tempo.as_secs_f64(), AMOSTRAS);
        if propostas == 0 {
            self.comuns += 1;
            if self.comuns == REAPRENDER {
                self.comuns = 0;
                self.tempos[1..].iter_mut().for_each(VecDeque::clear);
            }
        }
    }

    /// O texto seguiu com `palavra`.
    pub fn seguir(&mut self, palavra: u32) {
        let Some(mut sombra) = self.sombra.take() else {
            return;
        };
        if sombra.restantes.pop_front() == Some(palavra) {
            sombra.certas += 1;
            if !sombra.restantes.is_empty() {
                self.sombra = Some(sombra);
                return;
            }
        }
        let fim = (sombra.propostas, sombra.certas);
        guardar(&mut self.acertos, fim, SOMBRAS);
    }

    /// Se falta uma proposta para acompanhar.
    pub fn precisa_de_sombra(&self) -> bool {
        self.sombra.is_none()
    }

    /// Passa a acompanhar `propostas`.
    pub fn abrir_sombra(&mut self, propostas: &[u32]) {
        let restantes: VecDeque<u32> = propostas.iter().take(self.maximo()).copied().collect();
        if !restantes.is_empty() {
            self.sombra = Some(Sombra {
                propostas: restantes.len(),
                restantes,
                certas: 0,
            });
        }
    }

    /// Das `disponiveis`, quantas propostas conferir agora; zero quando não compensa.
    pub fn quantas(&self, disponiveis: usize) -> usize {
        let Some(comum) = self.tempo(0).filter(|&t| t > 0.0) else {
            return 0;
        };
        if self.acertos.len() < SOMBRAS_MINIMAS {
            return 0;
        }
        let (mut melhor, mut ritmo) = (0, MARGEM / comum);
        let mut esperadas = 1.0;
        for k in 1..=disponiveis.min(self.maximo()) {
            esperadas += self.sobrevive(k);
            let Some(tempo) = self.tempo(k).filter(|&t| t > 0.0) else {
                continue;
            };
            if esperadas / tempo > ritmo {
                (melhor, ritmo) = (k, esperadas / tempo);
            }
        }
        melhor
    }

    /// Entre as sombras com pelo menos `i` propostas, a fração que acertou as `i` primeiras.
    fn sobrevive(&self, i: usize) -> f64 {
        let com_i = self.acertos.iter().filter(|(propostas, _)| *propostas >= i);
        let (total, certas) = com_i.fold((0usize, 0usize), |(total, certas), &(_, c)| {
            (total + 1, certas + usize::from(c >= i))
        });
        certas as f64 / total.max(1) as f64
    }

    /// Tempo esperado de uma rodada com `k` propostas: a mediana das medidas ou, sem
    /// nenhuma, a reta entre os tamanhos medidos mais próximos.
    fn tempo(&self, k: usize) -> Option<f64> {
        let medido = |k: usize| mediana(&self.tempos[k]);
        if let Some(t) = medido(k) {
            return Some(t);
        }
        let comum = medido(0)?;
        let (a, ta) = (0..k).rev().find_map(|j| Some((j, medido(j)?)))?;
        let acima = (k + 1..=self.maximo()).find_map(|j| Some((j, medido(j)?)));
        let por_palavra = match acima {
            Some((b, tb)) => (tb - ta) / (b - a) as f64,
            None => PALPITE * comum,
        };
        Some(ta + por_palavra * (k - a) as f64)
    }
}

/// Põe `valor` no fim e deixa só os últimos `limite`.
pub(crate) fn guardar<T>(fila: &mut VecDeque<T>, valor: T, limite: usize) {
    fila.push_back(valor);
    if fila.len() > limite {
        fila.pop_front();
    }
}

fn mediana(amostras: &VecDeque<f64>) -> Option<f64> {
    let mut valores: Vec<f64> = amostras.iter().copied().collect();
    valores.sort_by(f64::total_cmp);
    valores.get(valores.len() / 2).copied()
}

#[cfg(test)]
mod testes {
    use super::*;

    const MS: fn(u64) -> Duration = Duration::from_millis;

    /// Uma sombra de `propostas` palavras com as `certas` primeiras certas.
    fn sombra(m: &mut Medidor, propostas: u32, certas: u32) {
        m.abrir_sombra(&(0..propostas).collect::<Vec<_>>());
        for i in 0..certas {
            m.seguir(i);
        }
        if certas < propostas {
            m.seguir(u32::MAX);
        }
        assert!(m.precisa_de_sombra());
    }

    fn com_sombras(propostas: u32, certas: u32) -> Medidor {
        let mut m = Medidor::novo(4);
        m.anotar_tempo(0, MS(100));
        (0..8).for_each(|_| sombra(&mut m, propostas, certas));
        m
    }

    #[test]
    fn sem_medida_nao_propoe() {
        let mut m = Medidor::novo(4);
        (0..8).for_each(|_| sombra(&mut m, 4, 4));
        assert_eq!(m.quantas(4), 0, "sem o tempo da passada comum");
        m.anotar_tempo(0, MS(100));
        assert_eq!(m.quantas(4), 4);
        assert_eq!(m.quantas(2), 2);
        m.comecar();
        assert_eq!(m.quantas(4), 0, "conversa nova não sabe o acerto");
    }

    #[test]
    fn quem_erra_nao_propoe_nunca() {
        assert_eq!(com_sombras(4, 0).quantas(4), 0);
    }

    #[test]
    fn para_no_tamanho_que_o_texto_acerta() {
        // Acerta sempre 2: a terceira só custaria.
        assert_eq!(com_sombras(4, 2).quantas(4), 2);
    }

    #[test]
    fn passada_cara_desliga_ate_medir_de_novo() {
        let mut m = com_sombras(1, 1);
        assert_eq!(m.quantas(4), 1);
        // Duas palavras em 2,2 passadas: nem acertando sempre compensa.
        m.anotar_tempo(1, MS(220));
        assert_eq!(m.quantas(1), 0);
        (1..REAPRENDER).for_each(|_| m.anotar_tempo(0, MS(100)));
        assert_eq!(m.quantas(1), 1);
    }

    #[test]
    fn ganho_pequeno_nao_paga_o_risco() {
        // Duas palavras em 1,94 passada: 3% de ganho, abaixo da margem de 5%.
        let mut m = com_sombras(1, 1);
        m.anotar_tempo(1, MS(194));
        assert_eq!(m.quantas(1), 0);
    }

    #[test]
    fn tamanho_sem_medida_sai_da_reta_entre_os_medidos() {
        let mut m = com_sombras(4, 4);
        m.anotar_tempo(4, MS(300));
        assert!((m.tempo(2).unwrap() - 0.2).abs() < 1e-9);
        m.anotar_tempo(9, MS(1));
        assert_eq!(m.tempos.len(), 5);
    }
}
