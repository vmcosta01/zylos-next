/// Sigmóide: 1 / (1 + e^(-x)).
pub fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

/// SiLU: x · sigmoid(x).
pub fn silu(x: f32) -> f32 {
    x * sigmoid(x)
}

/// Softplus estável: ln(1 + e^x), sem estourar para x grande.
pub fn softplus(x: f32) -> f32 {
    if x > 20.0 {
        x
    } else {
        x.exp().ln_1p()
    }
}

/// RMSNorm: y_i = x_i / sqrt(média(x²) + eps) · w_i.
pub fn rms_norm(x: &[f32], w: &[f32], eps: f32) -> Vec<f32> {
    assert_eq!(x.len(), w.len(), "x e w devem ter o mesmo tamanho");
    let n = x.len();
    let mut soma_quadrados = 0.0f32;
    for &v in x {
        soma_quadrados += v * v;
    }
    let media = if n == 0 {
        0.0
    } else {
        soma_quadrados / n as f32
    };
    let escala = 1.0 / (media + eps).sqrt();
    x.iter()
        .zip(w.iter())
        .map(|(&xi, &wi)| xi * escala * wi)
        .collect()
}

/// Variante do Qwen4: RMSNorm multiplicando por (1 + w_i).
pub fn rms_norm_um_mais(x: &[f32], w: &[f32], eps: f32) -> Vec<f32> {
    assert_eq!(x.len(), w.len(), "x e w devem ter o mesmo tamanho");
    let n = x.len();
    let mut soma_quadrados = 0.0f32;
    for &v in x {
        soma_quadrados += v * v;
    }
    let media = if n == 0 {
        0.0
    } else {
        soma_quadrados / n as f32
    };
    let escala = 1.0 / (media + eps).sqrt();
    x.iter()
        .zip(w.iter())
        .map(|(&xi, &wi)| xi * escala * (1.0 + wi))
        .collect()
}

/// Normalização L2: x / sqrt(‖x‖₂² + eps), com eps dentro da raiz como no loopy.
pub fn l2_norm(x: &[f32], eps: f32) -> Vec<f32> {
    // Igual às referências do Qwen4 (loopy, fla): x / sqrt(soma(x²) + eps).
    let soma_quadrados: f32 = x.iter().map(|v| v * v).sum();
    let inverso = 1.0 / (soma_quadrados + eps).sqrt();
    x.iter().map(|&v| v * inverso).collect()
}

/// Softmax estável: subtrai o máximo antes de exponenciar.
pub fn softmax(x: &[f32]) -> Vec<f32> {
    if x.is_empty() {
        return Vec::new();
    }
    let maximo = x.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let mut soma = 0.0f32;
    let mut saida = Vec::with_capacity(x.len());
    for &v in x {
        let e = (v - maximo).exp();
        saida.push(e);
        soma += e;
    }
    for v in saida.iter_mut() {
        *v /= soma;
    }
    saida
}

/// Produto matriz-vetor: m em ordem de linhas, devolve m·x.
pub fn matvec(m: &[f32], linhas: usize, colunas: usize, x: &[f32]) -> Vec<f32> {
    assert_eq!(
        m.len(),
        linhas * colunas,
        "m deve ter linhas * colunas elementos"
    );
    assert_eq!(x.len(), colunas, "x deve ter `colunas` elementos");
    let mut saida = Vec::with_capacity(linhas);
    for r in 0..linhas {
        let linha = &m[r * colunas..(r + 1) * colunas];
        let mut acc = 0.0f32;
        for (&mi, &xi) in linha.iter().zip(x.iter()) {
            acc += mi * xi;
        }
        saida.push(acc);
    }
    saida
}

/// Maior diferença absoluta entre dois vetores de mesmo tamanho.
pub fn maior_diferenca(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len(), "a e b devem ter o mesmo tamanho");
    a.iter()
        .zip(b.iter())
        .map(|(&ai, &bi)| (ai - bi).abs())
        // NaN em qualquer lado precisa aparecer: o comparador não pode escondê-lo.
        .fold(0.0f32, |m, d| {
            if d.is_nan() || m.is_nan() {
                f32::NAN
            } else {
                m.max(d)
            }
        })
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::f32::consts::LN_2;

    #[test]
    fn sigmoid_zero_e_meio() {
        assert!((sigmoid(0.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn softplus_zero_e_ln2() {
        assert!((softplus(0.0) - LN_2).abs() < 1e-6);
    }

    #[test]
    fn softplus_grande_sem_infinito() {
        assert_eq!(softplus(100.0), 100.0);
        assert!(softplus(100.0).is_finite());
    }

    #[test]
    fn silu_zero() {
        assert_eq!(silu(0.0), 0.0);
    }

    #[test]
    fn softmax_soma_um_e_estavel() {
        let p = softmax(&[1000.0, 1000.0, 1000.0]);
        let soma: f32 = p.iter().sum();
        assert!((soma - 1.0).abs() < 1e-6);
        for v in &p {
            assert!(v.is_finite());
            assert!((v - 1.0 / 3.0).abs() < 1e-6);
        }
    }

    #[test]
    fn rms_norm_vetor_constante() {
        // x constante c: y_i = c / sqrt(c² + eps) · w_i ≈ w_i (eps pequeno).
        let x = vec![2.0f32; 4];
        let w = vec![1.0f32, 2.0f32, 3.0f32, 4.0f32];
        let y = rms_norm(&x, &w, 1e-6);
        for (yi, wi) in y.iter().zip(w.iter()) {
            assert!((yi - wi).abs() < 1e-5, "esperado ~{wi}, obtido {yi}");
        }
    }

    #[test]
    fn rms_norm_um_mais_vetor_constante() {
        let x = vec![2.0f32; 4];
        let w = vec![1.0f32, 2.0f32, 3.0f32, 4.0f32];
        let y = rms_norm_um_mais(&x, &w, 1e-6);
        for (yi, wi) in y.iter().zip(w.iter()) {
            assert!((yi - (1.0 + wi)).abs() < 1e-5);
        }
    }

    #[test]
    fn l2_norm_zero_sem_nan() {
        let y = l2_norm(&[0.0, 0.0, 0.0], 1e-6);
        for v in &y {
            assert!(v.is_finite());
            assert_eq!(*v, 0.0);
        }
    }

    #[test]
    fn l2_norm_3_4() {
        let y = l2_norm(&[3.0, 4.0], 1e-6);
        assert!((y[0] - 0.6).abs() < 1e-6);
        assert!((y[1] - 0.8).abs() < 1e-6);
    }

    #[test]
    fn matvec_2x3_a_mao() {
        // m = [[1, 2, 3], [4, 5, 6]], x = [1, 0, -1]
        // saída = [1*1 + 2*0 + 3*(-1), 4*1 + 5*0 + 6*(-1)] = [-2, -2]
        let m = vec![1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0];
        let x = vec![1.0f32, 0.0, -1.0];
        let y = matvec(&m, 2, 3, &x);
        assert_eq!(y, vec![-2.0f32, -2.0]);
    }

    #[test]
    fn maior_diferenca_basico() {
        assert_eq!(maior_diferenca(&[1.0, 5.0, 2.0], &[1.0, 3.0, 2.0]), 2.0);
        assert_eq!(maior_diferenca(&[1.0, 2.0], &[1.0, 2.0]), 0.0);
    }

    #[test]
    fn softmax_vazio() {
        assert!(softmax(&[]).is_empty());
    }

    #[test]
    fn rms_norm_vazio() {
        assert!(rms_norm(&[], &[], 1e-6).is_empty());
        assert!(rms_norm_um_mais(&[], &[], 1e-6).is_empty());
    }

    #[test]
    fn silu_valores() {
        // silu(1) = 1 * sigmoid(1) ≈ 0.7310586
        assert!((silu(1.0) - 0.7310586).abs() < 1e-6);
        // silu(-1) = -1 * sigmoid(-1) ≈ -0.2689414
        assert!((silu(-1.0) + 0.2689414).abs() < 1e-6);
    }

    #[test]
    fn softplus_negativo() {
        // softplus(-100) ≈ 0
        assert!(softplus(-100.0).abs() < 1e-6);
    }

    #[test]
    fn sigmoid_extremos() {
        assert!((sigmoid(100.0) - 1.0).abs() < 1e-6);
        assert!(sigmoid(-100.0).abs() < 1e-6);
    }

    #[test]
    fn l2_norm_unitaria() {
        let y = l2_norm(&[1.0, 2.0, 2.0], 1e-6);
        let norma: f32 = y.iter().map(|v| v * v).sum::<f32>().sqrt();
        assert!((norma - 1.0).abs() < 1e-6);
    }

    #[test]
    fn matvec_identidade() {
        let m = vec![1.0f32, 0.0, 0.0, 1.0];
        let y = matvec(&m, 2, 2, &[3.0, 4.0]);
        assert_eq!(y, vec![3.0f32, 4.0]);
    }

    #[test]
    fn maior_diferenca_nao_esconde_nan() {
        assert!(maior_diferenca(&[1.0, f32::NAN, 2.0], &[1.0, 0.0, 9.0]).is_nan());
    }

    #[test]
    fn maior_diferenca_vazio() {
        assert_eq!(maior_diferenca(&[], &[]), 0.0);
    }
}
