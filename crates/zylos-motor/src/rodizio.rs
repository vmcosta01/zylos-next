//! Rodízio dos especialistas que moram na placa (108.3).
//!
//! A placa começa com os mais usados no perfil, mas cada assunto usa outros: num texto novo,
//! os do perfil acertaram 37% das escolhas. Aqui, a cada [`PASSO`] palavras, os que ficaram
//! sem uso dão lugar aos mais usados há pouco, e no mesmo teste o acerto foi a 65%.
//! A resposta é a mesma conta; muda quem a faz, a CPU ou a placa.

use crate::perfil::Perfil;
use crate::tronco::ModeloMotor;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Palavras entre uma escolha e outra.
const PASSO: usize = 32;

/// Depois de tantas palavras, um uso vale metade.
const MEIA_VIDA: f32 = 128.0;

/// Quantas palavras de uso o perfil vale no começo.
const PESO_DO_PERFIL: f32 = 64.0;

static TROCAS: AtomicU64 = AtomicU64::new(0);

/// Quantos especialistas já foram trocados na placa desde que o motor abriu.
pub fn trocas() -> u64 {
    TROCAS.load(Relaxed)
}

/// Uso recente de cada especialista de cada camada.
#[derive(Debug)]
pub struct Rodizio {
    pub(crate) notas: Vec<Vec<f32>>,
    palavras: usize,
}

impl Rodizio {
    /// Começa com o uso do `perfil`, como se ele fosse de poucas palavras atrás.
    pub fn novo(modelo: &ModeloMotor, perfil: &Perfil) -> Self {
        let notas = (0u16..)
            .zip(&modelo.camadas)
            .map(|(c, camada)| {
                let moe = &camada.moe;
                let usos = perfil.contagens(c, moe.fonte().quantos());
                let peso = PESO_DO_PERFIL * moe.escolhidos_por_palavra() as f32;
                notas_do_perfil(&usos, peso)
            })
            .collect();
        Self { notas, palavras: 0 }
    }

    /// O modelo leu ou escreveu mais `palavras`; a cada [`PASSO`], troca o que compensa.
    /// Só entre duas passadas.
    pub fn andar(&mut self, modelo: &ModeloMotor, palavras: usize) {
        self.palavras += palavras;
        if self.palavras < PASSO {
            return;
        }
        let decaimento = 0.5f32.powf(self.palavras as f32 / MEIA_VIDA);
        self.palavras = 0;
        for (camada, notas) in modelo.camadas.iter().zip(&mut self.notas) {
            TROCAS.fetch_add(camada.moe.revezar(notas, decaimento) as u64, Relaxed);
        }
    }
}

/// As contagens na mesma proporção, somando `peso`.
fn notas_do_perfil(usos: &[u64], peso: f32) -> Vec<f32> {
    let total = usos.iter().sum::<u64>().max(1) as f32;
    usos.iter().map(|&n| n as f32 / total * peso).collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_perfil_vale_poucas_palavras_qualquer_que_seja_o_tamanho_dele() {
        assert_eq!(notas_do_perfil(&[1, 3, 0], 8.0), vec![2.0, 6.0, 0.0]);
        assert_eq!(
            notas_do_perfil(&[1_000, 3_000, 0], 8.0),
            vec![2.0, 6.0, 0.0]
        );
        assert_eq!(notas_do_perfil(&[0, 0], 8.0), vec![0.0, 0.0]);
    }
}
