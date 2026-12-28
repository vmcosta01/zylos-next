//! Camada Mixture-of-Experts (MoE) do motor, com pesos quantizados em Q4_K (tarefa 7b).
//!
//! O roteador e o portão compartilhado ficam em f32 (são pequenos); os
//! especialistas são matrizes `MatrizQ4k` e são avaliados com a mesma
//! matemática do gabarito `zylos_gabarito::especialistas::CamadaMoe`.
use crate::passada::{ErroPassada, MatrizQ4k};

/// Especialista SwiGLU com pesos em Q4_K.
///
/// `porta` e `cima` têm forma `interno × dim`; `baixo` tem forma
/// `dim × interno`.
#[derive(Clone, Debug)]
pub struct EspecialistaQ4k {
    porta: MatrizQ4k,
    cima: MatrizQ4k,
    baixo: MatrizQ4k,
}

impl EspecialistaQ4k {
    /// Cria um especialista a partir das três matrizes quantizadas.
    ///
    /// Confere que `porta` e `cima` têm as mesmas linhas (`interno`) e
    /// colunas (`dim`), e que `baixo` tem `dim` linhas e `interno`
    /// colunas; caso contrário, devolve `ErroPassada::Tamanho`.
    pub fn novo(porta: MatrizQ4k, cima: MatrizQ4k, baixo: MatrizQ4k) -> Result<Self, ErroPassada> {
        let interno = porta.linhas();
        let dim = porta.colunas();
        if cima.linhas() != interno || cima.colunas() != dim {
            return Err(ErroPassada::Tamanho {
                esperado: interno * dim,
                recebido: cima.linhas() * cima.colunas(),
            });
        }
        if baixo.linhas() != dim || baixo.colunas() != interno {
            return Err(ErroPassada::Tamanho {
                esperado: dim * interno,
                recebido: baixo.linhas() * baixo.colunas(),
            });
        }
        Ok(Self { porta, cima, baixo })
    }

    /// Avalia o especialista em `x` (de tamanho `dim`).
    ///
    /// Calcula `baixo   (silu(porta x) ⊙ (cima x))`, onde
    /// `silu(v) = v / (1 + e^-v)`.
    pub fn aplicar(&self, x: &[f32]) -> Result<Vec<f32>, ErroPassada> {
        let dim = self.porta.colunas();
        if x.len() != dim {
            return Err(ErroPassada::Tamanho {
                esperado: dim,
                recebido: x.len(),
            });
        }
        let porta = self.porta.matvec(x)?;
        let cima = self.cima.matvec(x)?;
        if porta.len() != cima.len() {
            return Err(ErroPassada::Tamanho {
                esperado: porta.len(),
                recebido: cima.len(),
            });
        }
        let mut ativacao = Vec::with_capacity(porta.len());
        for (p, c) in porta.iter().zip(cima.iter()) {
            let silu = p / (1.0 + (-p).exp());
            ativacao.push(silu * c);
        }
        self.baixo.matvec(&ativacao)
    }
}

/// Camada MoE do motor: roteador e portão em f32, especialistas em Q4_K.
#[derive(Clone, Debug)]
pub struct CamadaMoeQ4k {
    roteador: Vec<f32>,
    especialistas: Vec<EspecialistaQ4k>,
    k: usize,
    compartilhado: EspecialistaQ4k,
    portao: Vec<f32>,
    dim: usize,
}

impl CamadaMoeQ4k {
    /// Cria a camada conferindo todos os tamanhos.
    ///
    /// `roteador` deve ter `especialistas.len() × dim` elementos e `portao`
    /// deve ter `dim` elementos; `k` deve ser maior que zero e não maior
    /// que o número de especialistas.
    pub fn nova(
        roteador: Vec<f32>,
        especialistas: Vec<EspecialistaQ4k>,
        k: usize,
        compartilhado: EspecialistaQ4k,
        portao: Vec<f32>,
        dim: usize,
    ) -> Result<Self, ErroPassada> {
        if especialistas.is_empty() || dim == 0 {
            return Err(ErroPassada::Tamanho {
                esperado: 1,
                recebido: 0,
            });
        }
        if k == 0 || k > especialistas.len() {
            return Err(ErroPassada::Tamanho {
                esperado: especialistas.len(),
                recebido: k,
            });
        }
        let esperado = especialistas.len() * dim;
        if roteador.len() != esperado {
            return Err(ErroPassada::Tamanho {
                esperado,
                recebido: roteador.len(),
            });
        }
        if portao.len() != dim {
            return Err(ErroPassada::Tamanho {
                esperado: dim,
                recebido: portao.len(),
            });
        }
        Ok(Self {
            roteador,
            especialistas,
            k,
            compartilhado,
            portao,
            dim,
        })
    }

    /// Escolhe os `k` especialistas com maior probabilidade do softmax.
    ///
    /// Devolve os pares `(índice, peso)` na ordem de `p` decrescente,
    /// com empates resolvidos pelo menor índice. Os pesos são
    /// `p_i / max(soma dos p escolhidos, 2^-14)`. `x` de tamanho diferente de `dim`
    /// dá erro.
    pub fn escolher(&self, x: &[f32]) -> Result<Vec<(usize, f32)>, ErroPassada> {
        if x.len() != self.dim {
            return Err(ErroPassada::Tamanho {
                esperado: self.dim,
                recebido: x.len(),
            });
        }
        let n = self.especialistas.len();
        let mut logits = Vec::with_capacity(n);
        for i in 0..n {
            let base = i * self.dim;
            let mut soma = 0.0f32;
            for (r, &v) in self.roteador[base..base + self.dim].iter().zip(x.iter()) {
                soma += r * v;
            }
            logits.push(soma);
        }
        let maximo = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let mut probs: Vec<f32> = logits.iter().map(|l| (l - maximo).exp()).collect();
        let soma = probs.iter().sum::<f32>();
        for p in &mut probs {
            *p /= soma;
        }
        let mut ordem: Vec<usize> = (0..n).collect();
        ordem.sort_by(|&a, &b| probs[b].total_cmp(&probs[a]).then_with(|| a.cmp(&b)));
        let escolhidos = &ordem[..self.k];
        let soma_escolhidos: f32 = escolhidos.iter().map(|&i| probs[i]).sum();
        let denominador = soma_escolhidos.max(2f32.powi(-14));
        Ok(escolhidos
            .iter()
            .map(|&i| (i, probs[i] / denominador))
            .collect())
    }

    /// Avalia a camada em `x` (de tamanho `dim`).
    ///
    /// Soma as saídas dos especialistas escolhidos ponderadas pelos
    /// pesos de `escolher`, mais a saída do especialista compartilhado
    /// ponderada por `sigmoid(portao   x)`.
    pub fn aplicar(&self, x: &[f32]) -> Result<Vec<f32>, ErroPassada> {
        if x.len() != self.dim {
            return Err(ErroPassada::Tamanho {
                esperado: self.dim,
                recebido: x.len(),
            });
        }
        let mut saida = vec![0.0f32; self.dim];
        for (indice, peso) in self.escolher(x)? {
            let parcial = self.especialistas[indice].aplicar(x)?;
            for (s, &v) in saida.iter_mut().zip(parcial.iter()) {
                *s += peso * v;
            }
        }
        let mut logit = 0.0f32;
        for (&p, &v) in self.portao.iter().zip(x.iter()) {
            logit += p * v;
        }
        let peso = 1.0 / (1.0 + (-logit).exp());
        let parcial = self.compartilhado.aplicar(x)?;
        for (s, &v) in saida.iter_mut().zip(parcial.iter()) {
            *s += peso * v;
        }
        Ok(saida)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::passada::ida_e_volta_q4k;
    use zylos_gabarito::especialistas::{CamadaMoe, Especialista};

    const DIM: usize = 256;
    const INTERNO: usize = 256;
    const N_ESPECIALISTAS: usize = 8;
    const K: usize = 2;

    /// Gerador linear congruencial determinístico (sem dependência `rand`).
    struct Lcg(u64);

    impl Lcg {
        fn novo(semente: u64) -> Self {
            Self(semente)
        }

        fn proximo(&mut self) -> f32 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let bits = (self.0 >> 33) as u32;
            (bits as f32) / (u32::MAX as f32) * 2.0 - 1.0
        }

        /// Peso uniforme em `[-1, 1] / 16` (escala `1/√256`).
        fn peso(&mut self) -> f32 {
            self.proximo() / 16.0
        }
    }

    fn matriz(lcg: &mut Lcg, linhas: usize, colunas: usize) -> Vec<f32> {
        (0..linhas * colunas).map(|_| lcg.peso()).collect()
    }

    fn especialista(lcg: &mut Lcg) -> Especialista {
        Especialista {
            porta: matriz(lcg, INTERNO, DIM),
            cima: matriz(lcg, INTERNO, DIM),
            baixo: matriz(lcg, DIM, INTERNO),
            interno: INTERNO,
        }
    }

    fn ida_e_volta(m: &mut [f32], colunas: usize) {
        let _ = ida_e_volta_q4k(m, colunas);
    }

    fn montar() -> (CamadaMoe, CamadaMoeQ4k) {
        let mut lcg = Lcg::novo(0x5eed_1234_5678_9abc);
        let mut especialistas = Vec::with_capacity(N_ESPECIALISTAS);
        for _ in 0..N_ESPECIALISTAS {
            especialistas.push(especialista(&mut lcg));
        }
        let mut compartilhado = especialista(&mut lcg);
        let roteador = matriz(&mut lcg, N_ESPECIALISTAS, DIM);
        let portao = matriz(&mut lcg, 1, DIM);
        // Gabarito e motor veem os mesmos pesos, os pesos já de volta dos 4 bits.
        for esp in especialistas
            .iter_mut()
            .chain(std::iter::once(&mut compartilhado))
        {
            ida_e_volta(&mut esp.porta, DIM);
            ida_e_volta(&mut esp.cima, DIM);
            ida_e_volta(&mut esp.baixo, INTERNO);
        }
        let gabarito = CamadaMoe {
            dim: DIM,
            roteador: roteador.clone(),
            especialistas: especialistas.clone(),
            k: K,
            compartilhado: compartilhado.clone(),
            portao_compartilhado: portao.clone(),
        };
        let para_q4k = |esp: &Especialista| {
            EspecialistaQ4k::novo(
                MatrizQ4k::de_f32(&esp.porta, INTERNO, DIM).unwrap(),
                MatrizQ4k::de_f32(&esp.cima, INTERNO, DIM).unwrap(),
                MatrizQ4k::de_f32(&esp.baixo, DIM, INTERNO).unwrap(),
            )
            .unwrap()
        };
        let motor = CamadaMoeQ4k::nova(
            roteador,
            (0..N_ESPECIALISTAS)
                .map(|i| para_q4k(&especialistas[i]))
                .collect(),
            K,
            para_q4k(&compartilhado),
            portao,
            DIM,
        )
        .unwrap();
        (gabarito, motor)
    }

    fn erro_relativo(a: &[f32], b: &[f32]) -> f32 {
        let mut num = 0.0f32;
        let mut den = 0.0f32;
        for (&x, &y) in a.iter().zip(b.iter()) {
            num += (x - y) * (x - y);
            den += y * y;
        }
        num.sqrt() / den.sqrt()
    }

    fn escolher_gabarito(g: &CamadaMoe, x: &[f32]) -> Vec<usize> {
        let mut probs: Vec<(usize, f32)> = (0..g.especialistas.len())
            .map(|i| {
                let logit: f32 = g.roteador[i * g.dim..(i + 1) * g.dim]
                    .iter()
                    .zip(x.iter())
                    .map(|(&r, &v)| r * v)
                    .sum();
                (i, logit)
            })
            .collect();
        let maximo = probs
            .iter()
            .map(|&(_, l)| l)
            .fold(f32::NEG_INFINITY, f32::max);
        for (_, l) in &mut probs {
            *l = (*l - maximo).exp();
        }
        let soma: f32 = probs.iter().map(|&(_, p)| p).sum();
        for (_, p) in &mut probs {
            *p /= soma;
        }
        probs.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        probs[..g.k].iter().map(|&(i, _)| i).collect()
    }

    #[test]
    fn aplicar_e_escolher_batem_com_gabarito() {
        let (gabarito, motor) = montar();
        let mut lcg = Lcg::novo(0xabcd_ef01_2345_6789);
        for _ in 0..5 {
            let x: Vec<f32> = (0..DIM).map(|_| lcg.proximo() / 4.0).collect();
            let esperado = escolher_gabarito(&gabarito, &x);
            let obtido: Vec<usize> = motor
                .escolher(&x)
                .unwrap()
                .iter()
                .map(|&(i, _)| i)
                .collect();
            assert_eq!(obtido, esperado);
            let esperado_saida = gabarito.aplicar(&x);
            let obtido_saida = motor.aplicar(&x).unwrap();
            assert!(
                erro_relativo(&obtido_saida, &esperado_saida) <= 0.01,
                "erro relativo acima de 0.01 (ruído da ativação em 8 bits)"
            );
        }
    }

    #[test]
    fn empate_escolhe_os_menores_indices() {
        let (mut gabarito, motor) = montar();
        gabarito.roteador.fill(0.0);
        let mut motor = motor.clone();
        motor.roteador.fill(0.0);
        let x = vec![0.0f32; DIM];
        assert_eq!(
            motor
                .escolher(&x)
                .unwrap()
                .iter()
                .map(|&(i, _)| i)
                .collect::<Vec<_>>(),
            vec![0, 1]
        );
    }

    #[test]
    fn formas_erradas_dao_erro_sem_panico() {
        let mut lcg = Lcg::novo(42);
        let porta = MatrizQ4k::de_f32(&matriz(&mut lcg, INTERNO, DIM), INTERNO, DIM).unwrap();
        let cima_errada =
            MatrizQ4k::de_f32(&matriz(&mut lcg, INTERNO + 1, DIM), INTERNO + 1, DIM).unwrap();
        let baixo = MatrizQ4k::de_f32(&matriz(&mut lcg, DIM, INTERNO), DIM, INTERNO).unwrap();
        assert!(EspecialistaQ4k::novo(porta, cima_errada, baixo).is_err());

        let (_, motor) = montar();
        assert!(motor.aplicar(&vec![0.0f32; DIM - 1]).is_err());
    }

    #[test]
    fn mutacao_no_compartilhado_aumenta_o_erro() {
        let (gabarito, motor) = montar();
        let mut lcg = Lcg::novo(0x7777_8888_9999_aaaa);
        let x: Vec<f32> = (0..DIM).map(|_| lcg.proximo() / 4.0).collect();
        let esperado = gabarito.aplicar(&x);
        let mut mutada = motor.clone();
        // Soma 0,25 à 1ª linha de pesos de verdade do especialista compartilhado (os mesmos
        // pesos em 4 bits que o gabarito usa) e refaz a matriz do motor.
        let c = &gabarito.compartilhado;
        let mut porta = c.porta.clone();
        for v in &mut porta[..DIM] {
            *v += 0.25;
        }
        mutada.compartilhado = EspecialistaQ4k::novo(
            MatrizQ4k::de_f32(&porta, INTERNO, DIM).unwrap(),
            MatrizQ4k::de_f32(&c.cima, INTERNO, DIM).unwrap(),
            MatrizQ4k::de_f32(&c.baixo, DIM, INTERNO).unwrap(),
        )
        .unwrap();
        let obtido = mutada.aplicar(&x).unwrap();
        let normal = erro_relativo(&motor.aplicar(&x).unwrap(), &esperado);
        let mutado = erro_relativo(&obtido, &esperado);
        assert!(mutado > 3.0 * normal, "normal {normal}, mutado {mutado}");
    }
}
