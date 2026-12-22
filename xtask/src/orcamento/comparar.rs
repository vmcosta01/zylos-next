//! F62.8: comparar duas versões na mesma máquina sem ser enganado pelo ruído.
//!
//! `cargo xtask orcamento --antes PASTA --depois PASTA [--rodadas N]` mede as duas versões
//! alternadas (antes, depois, antes, depois...), para que uma máquina que fica mais lenta no
//! meio do caminho pese igual nos dois lados. Para cada métrica mostra a média, a variação
//! entre rodadas de cada lado e a diferença; uma diferença menor que o dobro da variação (e
//! nunca menos que [`RUIDO_MINIMO`]) é marcada "dentro do ruído". Se os binários das duas pastas são idênticos, avisa que a
//! comparação não mede nada.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};

/// Com poucas rodadas a variação medida subestima o ruído: duas rodadas do mesmo binário na
/// nuvem já deram 8% de diferença no tempo para ficar pronto. Abaixo disto, nunca é sinal.
pub const RUIDO_MINIMO: f64 = 10.0;

/// Uma linha da comparação.
#[derive(Debug, PartialEq)]
pub struct Linha {
    pub metrica: String,
    pub antes: f64,
    pub depois: f64,
    /// Desvio padrão sobre a média, em %, de cada lado.
    pub variacao_antes: f64,
    pub variacao_depois: f64,
    /// (depois − antes) / antes, em %.
    pub diferenca: f64,
    pub no_ruido: bool,
}

/// Verdadeiro se os arquivos de mesmo nome nas duas listas têm o mesmo conteúdo.
pub fn identicas(antes: &[&Path], depois: &[&Path]) -> Result<bool> {
    for (a, b) in antes.iter().zip(depois) {
        if resumo(a)? != resumo(b)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn resumo(p: &Path) -> Result<Vec<u8>> {
    let bytes = std::fs::read(p).with_context(|| format!("ler {}", p.display()))?;
    Ok(Sha256::digest(bytes).to_vec())
}

/// Média e variação (desvio padrão / média, em %) de uma série.
fn media_e_variacao(v: &[f64]) -> (f64, f64) {
    let n = v.len() as f64;
    let media = v.iter().sum::<f64>() / n;
    let desvio = (v.iter().map(|x| (x - media).powi(2)).sum::<f64>() / n).sqrt();
    let variacao = if media == 0.0 {
        0.0
    } else {
        desvio / media.abs() * 100.0
    };
    (media, variacao)
}

/// Compara as rodadas de cada lado; só entram as métricas medidas em todas as rodadas.
pub fn comparar(antes: &[BTreeMap<String, f64>], depois: &[BTreeMap<String, f64>]) -> Vec<Linha> {
    let Some(primeira) = antes.first() else {
        return Vec::new();
    };
    let serie = |rodadas: &[BTreeMap<String, f64>], m: &str| -> Option<Vec<f64>> {
        rodadas.iter().map(|r| r.get(m).copied()).collect()
    };
    let mut linhas = Vec::new();
    for metrica in primeira.keys() {
        let (Some(a), Some(b)) = (serie(antes, metrica), serie(depois, metrica)) else {
            continue;
        };
        if b.is_empty() {
            continue;
        }
        let (ma, va) = media_e_variacao(&a);
        let (mb, vb) = media_e_variacao(&b);
        let diferenca = if ma == 0.0 {
            0.0
        } else {
            (mb - ma) / ma.abs() * 100.0
        };
        linhas.push(Linha {
            metrica: metrica.clone(),
            antes: ma,
            depois: mb,
            variacao_antes: va,
            variacao_depois: vb,
            diferenca,
            no_ruido: diferenca.abs() <= (2.0 * va.max(vb)).max(RUIDO_MINIMO),
        });
    }
    linhas
}

/// Tabela para o terminal e para o resumo do job.
pub fn tabela(linhas: &[Linha]) -> String {
    let mut s = String::from(
        "| Métrica | Antes | Depois | Diferença | Variação antes | Variação depois | Leitura |\n\
         |---|---|---|---|---|---|---|\n",
    );
    for l in linhas {
        let leitura = if l.no_ruido {
            "dentro do ruído"
        } else if l.diferenca > 0.0 {
            "SUBIU"
        } else {
            "desceu"
        };
        s.push_str(&format!(
            "| {} | {:.1} | {:.1} | {:+.1}% | {:.1}% | {:.1}% | {leitura} |\n",
            l.metrica, l.antes, l.depois, l.diferenca, l.variacao_antes, l.variacao_depois
        ));
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    fn rodada(pares: &[(&str, f64)]) -> BTreeMap<String, f64> {
        pares.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    #[test]
    fn diferenca_pequena_fica_no_ruido_e_grande_nao() {
        let antes = [rodada(&[("m", 100.0)]), rodada(&[("m", 110.0)])];
        let perto = [rodada(&[("m", 104.0)]), rodada(&[("m", 112.0)])];
        // Sem variação nenhuma, 8% ainda é ruído (piso), 12% não.
        let fixo = [rodada(&[("m", 100.0)]), rodada(&[("m", 100.0)])];
        assert!(comparar(&fixo, &[rodada(&[("m", 108.0)])])[0].no_ruido);
        assert!(!comparar(&fixo, &[rodada(&[("m", 112.0)])])[0].no_ruido);
        let longe = [rodada(&[("m", 150.0)]), rodada(&[("m", 152.0)])];
        assert!(comparar(&antes, &perto)[0].no_ruido);
        let l = &comparar(&antes, &longe)[0];
        assert!(!l.no_ruido);
        assert!((l.diferenca - 43.8).abs() < 0.1, "{l:?}");
        assert!(tabela(&[comparar(&antes, &longe).remove(0)]).contains("SUBIU"));
    }

    #[test]
    fn metrica_que_faltou_numa_rodada_fica_de_fora() {
        let antes = [rodada(&[("a", 1.0), ("b", 1.0)]), rodada(&[("a", 1.0)])];
        let depois = [
            rodada(&[("a", 1.0), ("b", 1.0)]),
            rodada(&[("a", 1.0), ("b", 1.0)]),
        ];
        let linhas = comparar(&antes, &depois);
        assert_eq!(linhas.len(), 1);
        assert_eq!(linhas[0].metrica, "a");
    }

    #[test]
    fn binarios_iguais_sao_identicos() {
        let dir = tempfile::tempdir().unwrap();
        let (a, b, c) = (
            dir.path().join("a"),
            dir.path().join("b"),
            dir.path().join("c"),
        );
        std::fs::write(&a, b"x").unwrap();
        std::fs::write(&b, b"x").unwrap();
        std::fs::write(&c, b"y").unwrap();
        assert!(identicas(&[&a], &[&b]).unwrap());
        assert!(!identicas(&[&a], &[&c]).unwrap());
    }
}
