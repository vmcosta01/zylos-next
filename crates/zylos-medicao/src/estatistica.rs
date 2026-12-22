fn limpar(dados: &[f64]) -> Vec<f64> {
    dados.iter().copied().filter(|v| v.is_finite()).collect()
}

pub fn mediana(dados: &[f64]) -> Option<f64> {
    let mut v = limpar(dados);
    if v.is_empty() {
        return None;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    let n = v.len();
    if n.is_multiple_of(2) {
        Some((v[n / 2 - 1] + v[n / 2]) / 2.0)
    } else {
        Some(v[n / 2])
    }
}

/// Quartis por interpolacao linear (metodo R-7).
/// Para probabilidade p e n elementos (ordenados), o indice continuo
/// e h = (n - 1) * p. O resultado e v[floor(h)] + (h - floor(h)) * (v[ceil(h)] - v[floor(h)]).
pub fn quartis(dados: &[f64]) -> Option<(f64, f64, f64)> {
    let mut v = limpar(dados);
    if v.is_empty() {
        return None;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    let n = v.len();
    let q = |p: f64| -> f64 {
        let h = (n as f64 - 1.0) * p;
        let lo = h.floor() as usize;
        let hi = h.ceil() as usize;
        let frac = h - lo as f64;
        v[lo] + frac * (v[hi] - v[lo])
    };
    Some((q(0.25), q(0.50), q(0.75)))
}

pub fn iqr(dados: &[f64]) -> Option<f64> {
    quartis(dados).map(|(q1, _, q3)| q3 - q1)
}

pub fn mad(dados: &[f64]) -> Option<f64> {
    let med = mediana(dados)?;
    let v = limpar(dados);
    let desvios: Vec<f64> = v.into_iter().map(|x| (x - med).abs()).collect();
    mediana(&desvios)
}

pub fn mad_relativo(dados: &[f64]) -> Option<f64> {
    let m = mad(dados)?;
    let med = mediana(dados)?;
    if med == 0.0 {
        None
    } else {
        Some(m / med)
    }
}

pub fn iqr_relativo(dados: &[f64]) -> Option<f64> {
    let i = iqr(dados)?;
    let med = mediana(dados)?;
    if med == 0.0 {
        None
    } else {
        Some(i / med)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn teste_mediana() {
        assert_eq!(mediana(&[3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(mediana(&[4.0, 1.0, 3.0, 2.0]), Some(2.5));
        assert_eq!(mediana(&[]), None);
        assert_eq!(mediana(&[f64::NAN, f64::INFINITY]), None);
    }

    #[test]
    fn teste_quartis() {
        let d = [1.0, 2.0, 3.0, 4.0, 5.0];
        let (q1, q2, q3) = quartis(&d).unwrap();
        assert!((q1 - 2.0).abs() < 1e-9);
        assert!((q2 - 3.0).abs() < 1e-9);
        assert!((q3 - 4.0).abs() < 1e-9);
    }

    #[test]
    fn teste_iqr_mad() {
        let d = [1.0, 2.0, 3.0, 4.0, 5.0];
        assert!((iqr(&d).unwrap() - 2.0).abs() < 1e-9);
        assert!((mad(&d).unwrap() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn teste_relativos() {
        let d = [10.0, 10.0, 10.0, 10.0, 10.0];
        assert_eq!(mad_relativo(&d), Some(0.0));
        assert_eq!(iqr_relativo(&d), Some(0.0));
    }

    #[test]
    fn teste_mad_relativo_valores_conhecidos() {
        // dados: 1..=5 => mediana=3, desvios absolutos: [2,1,0,1,2] => mad=1, mad_relativo=1/3
        let d = [1.0, 2.0, 3.0, 4.0, 5.0];
        let mr = mad_relativo(&d).unwrap();
        assert!((mr - 1.0 / 3.0).abs() < 1e-9);
        // mediana zero => None (tratado como instavel no portao)
        let z = [-1.0, 0.0, 1.0];
        assert_eq!(mad_relativo(&z), None);
        // entrada vazia => None
        assert_eq!(mad_relativo(&[]), None);
    }

    #[test]
    fn teste_iqr_relativo_valores_conhecidos() {
        // dados: 1..=5 => q1=2, q3=4, iqr=2, mediana=3, iqr_relativo=2/3
        let d = [1.0, 2.0, 3.0, 4.0, 5.0];
        let ir = iqr_relativo(&d).unwrap();
        assert!((ir - 2.0 / 3.0).abs() < 1e-9);
        // mediana zero => None (tratado como instavel no portao)
        let z = [-1.0, 0.0, 1.0];
        assert_eq!(iqr_relativo(&z), None);
        // entrada vazia => None
        assert_eq!(iqr_relativo(&[]), None);
    }
}
