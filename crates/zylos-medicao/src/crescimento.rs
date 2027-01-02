//! Como o tempo cresce com os dados (F98.10): mede-se o mesmo programa com entradas de vários
//! tamanhos, e a curva que melhor passa pelos pontos diz quanto pesa dobrar os dados.

use serde::{Deserialize, Serialize};

/// Quantos tamanhos diferentes são precisos.
pub const MINIMO_DE_TAMANHOS: usize = 4;
/// Quantas vezes o maior tamanho tem de ser maior que o menor.
const VARIACAO_MINIMA: f64 = 8.0;
/// Erro típico acima do qual nenhuma curva serve.
const ERRO_MAXIMO: f64 = 0.15;
/// Crescimento total abaixo disto, com os dados crescendo 8 vezes ou mais, é "não pesa".
const QUASE_PARADO: f64 = 1.25;

/// A forma da curva.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Forma {
    /// O tamanho quase não muda o tempo.
    Constante,
    /// Dobrar os dados dobra o tempo.
    Linear,
    /// Dobrar os dados quadruplica o tempo.
    Quadratico,
    /// Dobrar os dados multiplica o tempo por oito.
    Cubico,
}

impl Forma {
    fn expoente(self) -> i32 {
        match self {
            Forma::Constante => 0,
            Forma::Linear => 1,
            Forma::Quadratico => 2,
            Forma::Cubico => 3,
        }
    }
}

/// A curva `fixo + por_unidade * tamanho^expoente`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Curva {
    /// A forma.
    pub forma: Forma,
    /// O tempo que não depende dos dados, como abrir o programa.
    pub fixo: f64,
    /// O peso de cada unidade.
    pub por_unidade: f64,
    /// O erro típico da curva nos pontos medidos: 0,05 é 5%.
    pub erro: f64,
}

impl Curva {
    /// O tempo previsto para um tamanho.
    pub fn prever(&self, tamanho: f64) -> f64 {
        self.fixo + self.por_unidade * tamanho.powi(self.forma.expoente())
    }
}

/// Acha a curva dos pontos `(tamanho, tempo)`.
pub fn ajustar(pontos: &[(f64, f64)]) -> Result<Curva, String> {
    if pontos
        .iter()
        .any(|&(n, t)| !(n.is_finite() && n > 0.0 && t.is_finite() && t > 0.0))
    {
        return Err("tamanho e tempo têm de ser maiores que zero".into());
    }
    let mut tamanhos: Vec<f64> = pontos.iter().map(|p| p.0).collect();
    tamanhos.sort_by(f64::total_cmp);
    tamanhos.dedup();
    if tamanhos.len() < MINIMO_DE_TAMANHOS {
        return Err(format!("meça pelo menos {MINIMO_DE_TAMANHOS} tamanhos"));
    }
    let (menor, maior) = (tamanhos[0], tamanhos[tamanhos.len() - 1]);
    if maior < menor * VARIACAO_MINIMA {
        return Err(format!(
            "o maior tamanho tem de ser pelo menos {VARIACAO_MINIMA} vezes o menor"
        ));
    }
    let parada = encaixar(pontos, Forma::Constante);
    let melhor = [Forma::Linear, Forma::Quadratico, Forma::Cubico]
        .into_iter()
        .map(|f| encaixar(pontos, f))
        .fold(parada, |a, b| if b.erro < a.erro { b } else { a });
    if melhor.erro > ERRO_MAXIMO {
        return Err(format!(
            "os tempos não seguem nenhuma curva (erro de {:.0}%): meça com o computador parado ou \
             com tamanhos maiores",
            melhor.erro * 100.0
        ));
    }
    if melhor.prever(maior) < melhor.prever(menor) * QUASE_PARADO {
        return Ok(parada);
    }
    Ok(melhor)
}

/// Mínimos quadrados do erro relativo, sem parte negativa: um tempo fixo menor que zero não
/// existe.
fn encaixar(pontos: &[(f64, f64)], forma: Forma) -> Curva {
    let x = |n: f64| n.powi(forma.expoente());
    let (mut w, mut wx, mut wxx, mut wt, mut wxt) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for &(n, t) in pontos {
        let p = 1.0 / (t * t);
        w += p;
        wx += p * x(n);
        wxx += p * x(n) * x(n);
        wt += p * t;
        wxt += p * x(n) * t;
    }
    let (fixo, por_unidade) = if forma == Forma::Constante {
        (wt / w, 0.0)
    } else {
        let b = (w * wxt - wx * wt) / (w * wxx - wx * wx);
        let a = (wt - b * wx) / w;
        if b < 0.0 {
            (wt / w, 0.0)
        } else if a < 0.0 {
            (0.0, wxt / wxx)
        } else {
            (a, b)
        }
    };
    let mut c = Curva {
        forma,
        fixo,
        por_unidade,
        erro: 0.0,
    };
    let soma: f64 = pontos
        .iter()
        .map(|&(n, t)| ((c.prever(n) - t) / t).powi(2))
        .sum();
    c.erro = (soma / pontos.len() as f64).sqrt();
    c
}

#[cfg(test)]
mod testes {
    use super::*;

    const TAMANHOS: [f64; 5] = [1000.0, 2000.0, 4000.0, 8000.0, 16000.0];
    /// Desvios fixos de até 4%, para os pontos não caírem em cima da curva.
    const DESVIOS: [f64; 5] = [1.03, 0.97, 1.04, 0.98, 1.01];

    fn forma(f: impl Fn(f64) -> f64) -> Forma {
        let pontos: Vec<_> = TAMANHOS
            .iter()
            .zip(DESVIOS)
            .map(|(&n, d)| (n, f(n) * d))
            .collect();
        ajustar(&pontos).unwrap().forma
    }

    #[test]
    fn crescimentos_conhecidos_sao_classificados() {
        assert_eq!(forma(|_| 30.0), Forma::Constante);
        assert_eq!(forma(|n| 20.0 + n * 0.01), Forma::Linear);
        assert_eq!(forma(|n| n * n.log2() * 1e-3), Forma::Linear);
        assert_eq!(forma(|n| 20.0 + n * n * 1e-5), Forma::Quadratico);
        assert_eq!(forma(|n| 5.0 + n * n * n * 1e-9), Forma::Cubico);
    }

    #[test]
    fn preve_um_tamanho_que_nao_foi_medido() {
        let pontos: Vec<_> = TAMANHOS.iter().map(|&n| (n, 10.0 + n * n * 1e-5)).collect();
        let c = ajustar(&pontos).unwrap();
        // 10 + 32000² × 0,00001
        assert!((c.prever(32_000.0) - 10_250.0).abs() < 1.0, "{c:?}");
    }

    #[test]
    fn tempo_sem_padrao_e_pouca_medida_sao_recusados() {
        let solto = [
            (1e3, 10.0),
            (2e3, 90.0),
            (4e3, 12.0),
            (8e3, 70.0),
            (16e3, 9.0),
        ];
        assert!(ajustar(&solto).is_err());
        assert!(ajustar(&solto[..3]).is_err());
        assert!(ajustar(&[(1.0, 1.0), (2.0, 2.0), (3.0, 3.0), (4.0, 4.0)]).is_err());
        assert!(ajustar(&[(1.0, 0.0), (2.0, 2.0), (4.0, 3.0), (8.0, 4.0)]).is_err());
    }
}
