use crate::operacoes::{matvec, sigmoid, silu, softmax};

/// Especialista SwiGLU: saída = W_baixo · (silu(W_porta · x) ⊙ (W_cima · x)).
/// `porta` e `cima` têm `interno` linhas e `dim` colunas; `baixo` tem `dim`
/// linhas e `interno` colunas (ordem de linhas).
#[derive(Clone, Debug)]
pub struct Especialista {
    pub porta: Vec<f32>,
    pub cima: Vec<f32>,
    pub baixo: Vec<f32>,
    pub interno: usize,
}

impl Especialista {
    /// Aplica o especialista a `x` (dimensão `x.len()`).
    pub fn aplicar(&self, x: &[f32]) -> Vec<f32> {
        let dim = x.len();
        assert_eq!(
            self.porta.len(),
            self.interno * dim,
            "porta deve ser [interno x dim]"
        );
        assert_eq!(
            self.cima.len(),
            self.interno * dim,
            "cima deve ser [interno x dim]"
        );
        assert_eq!(
            self.baixo.len(),
            dim * self.interno,
            "baixo deve ser [dim x interno]"
        );
        let porta = matvec(&self.porta, self.interno, dim, x);
        let cima = matvec(&self.cima, self.interno, dim, x);
        let mut ativado = Vec::with_capacity(self.interno);
        for i in 0..self.interno {
            ativado.push(silu(porta[i]) * cima[i]);
        }
        matvec(&self.baixo, dim, self.interno, &ativado)
    }
}

/// Camada MoE do Qwen4: roteador softmax sobre todos os especialistas,
/// top-k com renormalização e um especialista compartilhado com portão
/// escalar sigmoid.
pub struct CamadaMoe {
    pub dim: usize,
    pub roteador: Vec<f32>,
    pub especialistas: Vec<Especialista>,
    pub k: usize,
    pub compartilhado: Especialista,
    pub portao_compartilhado: Vec<f32>,
}

/// Renormaliza os pesos escolhidos: `p / max(soma(p), 2^-14)`.
fn renormalizar(ps: &[f32]) -> Vec<f32> {
    let soma: f32 = ps.iter().sum();
    let denominador = soma.max(2f32.powi(-14));
    ps.iter().map(|&p| p / denominador).collect()
}

/// Aplica os passos 2-4 do roteador: softmax sobre todos, escolhe os `k`
/// maiores (empate: menor índice primeiro) e renormaliza os pesos.
/// Devolve `(índice, peso)` na ordem de `p` decrescente.
pub fn escolher(logits: &[f32], k: usize) -> Vec<(usize, f32)> {
    let p = softmax(logits);
    let mut indices: Vec<usize> = (0..p.len()).collect();
    indices.sort_by(|&a, &b| {
        // total_cmp: ordem determinística mesmo com NaN.
        p[b].total_cmp(&p[a]).then_with(|| a.cmp(&b))
    });
    let k = k.min(indices.len());
    let escolhidos = &indices[..k];
    let ps: Vec<f32> = escolhidos.iter().map(|&i| p[i]).collect();
    let pesos = renormalizar(&ps);
    escolhidos
        .iter()
        .zip(pesos)
        .map(|(&i, peso)| (i, peso))
        .collect()
}

impl CamadaMoe {
    /// Aplica a camada: soma ponderada dos especialistas do top-k mais o
    /// especialista compartilhado multiplicado pelo portão sigmoid.
    pub fn aplicar(&self, x: &[f32]) -> Vec<f32> {
        assert_eq!(x.len(), self.dim, "x deve ter tamanho dim");
        let logits = matvec(&self.roteador, self.especialistas.len(), self.dim, x);
        let mut saida = vec![0.0f32; self.dim];
        for (indice, peso) in escolher(&logits, self.k) {
            let y = self.especialistas[indice].aplicar(x);
            for (s, &v) in saida.iter_mut().zip(y.iter()) {
                *s += peso * v;
            }
        }
        assert_eq!(
            self.portao_compartilhado.len(),
            x.len(),
            "portão do especialista compartilhado com tamanho errado"
        );
        let portao = sigmoid(
            self.portao_compartilhado
                .iter()
                .zip(x.iter())
                .map(|(&w, &v)| w * v)
                .sum(),
        );
        let y = self.compartilhado.aplicar(x);
        for (s, &v) in saida.iter_mut().zip(y.iter()) {
            *s += portao * v;
        }
        saida
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn empate_escolhe_menor_indice() {
        // Todos os logits iguais: os k menores índices vencem.
        let resultado = escolher(&[0.0, 0.0, 0.0, 0.0], 2);
        assert_eq!(resultado.len(), 2);
        assert_eq!(resultado[0].0, 0);
        assert_eq!(resultado[1].0, 1);
        // Pesos iguais após a renormalização.
        assert!((resultado[0].1 - resultado[1].1).abs() < 1e-7);
    }

    #[test]
    fn pesos_somam_um_quando_soma_grande() {
        let resultado = escolher(&[3.0, 1.0, 0.0, -2.0, 0.5], 3);
        let soma: f32 = resultado.iter().map(|&(_, peso)| peso).sum();
        assert!((soma - 1.0).abs() < 1e-6);
        // Ordem decrescente de p.
        assert_eq!(resultado[0].0, 0);
        assert_eq!(resultado[1].0, 1);
        assert_eq!(resultado[2].0, 4);
    }

    #[test]
    fn renormalizacao_usa_minimo_quando_soma_minúscula() {
        // Soma 2e-6 < 2^-14: cada peso vira p / 2^-14.
        let pesos = renormalizar(&[1e-6, 1e-6]);
        let esperado = 1e-6 / 2f32.powi(-14);
        assert!((pesos[0] - esperado).abs() < 1e-9);
        assert!((pesos[1] - esperado).abs() < 1e-9);
    }

    #[test]
    fn camada_pequena_conferida_a_mão() {
        // dim 4, interno 3, 6 especialistas, k 2.
        // Roteador: especialista 0 tem logit 10, o 1 tem 5, os demais 0.
        // Com x = [1, 0, 0, 0], os logits são as primeiras colunas do roteador.
        let mut roteador = vec![0.0f32; 6 * 4];
        roteador[0] = 10.0; // especialista 0
        roteador[4] = 5.0; // especialista 1

        // Especialista 0: porta = [1,0,0,0], cima = [0,1,0,0], baixo = [1,0,0,0].
        // Com x = [1,0,0,0]: porta·x = 1, cima·x = 0 -> ativação 0 -> saída 0.
        // Especialista 1: porta = [1,0,0,0], cima = [1,0,0,0], baixo = [1,0,0,0].
        // Com x = [1,0,0,0]: silu(1) * 1 -> saída [silu(1), 0, 0, 0].
        let esp0 = Especialista {
            porta: vec![1.0, 0.0, 0.0, 0.0],
            cima: vec![0.0, 1.0, 0.0, 0.0],
            baixo: vec![1.0, 0.0, 0.0, 0.0],
            interno: 1,
        };
        let esp1 = Especialista {
            porta: vec![1.0, 0.0, 0.0, 0.0],
            cima: vec![1.0, 0.0, 0.0, 0.0],
            baixo: vec![1.0, 0.0, 0.0, 0.0],
            interno: 1,
        };
        let esp_vazio = Especialista {
            porta: vec![0.0; 4],
            cima: vec![0.0; 4],
            baixo: vec![0.0; 4],
            interno: 1,
        };
        let especialistas = vec![
            esp0,
            esp1,
            esp_vazio.clone(),
            esp_vazio.clone(),
            esp_vazio.clone(),
            esp_vazio,
        ];
        let camada = CamadaMoe {
            dim: 4,
            roteador,
            especialistas,
            k: 2,
            compartilhado: Especialista {
                porta: vec![0.0; 4],
                cima: vec![0.0; 4],
                baixo: vec![0.0; 4],
                interno: 1,
            },
            portao_compartilhado: vec![0.0; 4],
        };
        let x = [1.0, 0.0, 0.0, 0.0];
        let saida = camada.aplicar(&x);
        // Só o especialista 1 contribui: peso = p1 / (p0 + p1).
        let p0 = 10f32.exp() / (10f32.exp() + 5f32.exp() + 4.0);
        let p1 = 5f32.exp() / (10f32.exp() + 5f32.exp() + 4.0);
        let peso1 = p1 / (p0 + p1);
        let esperado = peso1 * silu(1.0);
        assert!(
            (saida[0] - esperado).abs() < 1e-6,
            "saida[0]={} esperado={}",
            saida[0],
            esperado
        );
        assert_eq!(saida[1..], [0.0, 0.0, 0.0]);
    }
}
