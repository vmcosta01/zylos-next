//! F62.8: antes × depois na mesma máquina. `cargo xtask orcamento --comparar ANTES DEPOIS`
//! mede as duas versões (pastas com `zylos-gateway` e `zylos-daemon`) alternando A, B, A, B…
//! para o barulho da máquina cair igual nas duas, e diz por métrica a média de cada uma, a
//! diferença e o ruído (o quanto a mesma versão variou entre as suas rodadas). Diferença menor
//! que o ruído (ou que [`PISO_PCT`]) não é resultado. Avisa quando as duas versões são o mesmo binário.

use std::collections::BTreeMap;
use std::path::Path;

/// Diferença abaixo disto (em %) nunca é resultado: duas rodadas do mesmo binário já
/// variaram 0,7% na memória do daemon (medido na nuvem, 2026-12-17).
pub const PISO_PCT: f64 = 2.0;

/// O que a comparação concluiu sobre uma métrica (todas são "menor é melhor").
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Veredito {
    Melhorou,
    Piorou,
    /// A diferença cabe no ruído: não dá para dizer.
    NoRuido,
    /// Uma das versões não mediu essa métrica.
    Faltou,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Comparacao {
    pub metrica: String,
    pub antes: Option<f64>,
    pub depois: Option<f64>,
    /// (depois − antes) / antes, em %.
    pub diferenca_pct: Option<f64>,
    /// Maior variação relativa de uma versão entre as suas rodadas ((máx − mín) / média, em %).
    pub ruido_pct: Option<f64>,
    pub veredito: Veredito,
}

fn media(v: &[f64]) -> Option<f64> {
    (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64)
}

/// Variação relativa entre rodadas, em %: zero com uma rodada só.
fn variacao_pct(v: &[f64]) -> Option<f64> {
    let m = media(v)?;
    let max = v.iter().cloned().fold(f64::MIN, f64::max);
    let min = v.iter().cloned().fold(f64::MAX, f64::min);
    Some(if m.abs() < f64::EPSILON {
        0.0
    } else {
        (max - min) / m.abs() * 100.0
    })
}

/// Compara as rodadas de cada versão, métrica por métrica.
pub fn comparar(
    antes: &[BTreeMap<String, f64>],
    depois: &[BTreeMap<String, f64>],
) -> Vec<Comparacao> {
    let valores = |rodadas: &[BTreeMap<String, f64>], m: &str| -> Vec<f64> {
        rodadas.iter().filter_map(|r| r.get(m).copied()).collect()
    };
    let mut metricas: Vec<&String> = antes.iter().chain(depois).flat_map(|r| r.keys()).collect();
    metricas.sort();
    metricas.dedup();
    metricas
        .into_iter()
        .map(|m| {
            let (va, vb) = (valores(antes, m), valores(depois, m));
            let (ma, mb) = (media(&va), media(&vb));
            let ruido = match (variacao_pct(&va), variacao_pct(&vb)) {
                (Some(a), Some(b)) => Some(a.max(b)),
                _ => None,
            };
            let diferenca = match (ma, mb) {
                (Some(a), Some(b)) if a.abs() > f64::EPSILON => Some((b - a) / a.abs() * 100.0),
                (Some(_), Some(b)) => Some(if b.abs() > f64::EPSILON { 100.0 } else { 0.0 }),
                _ => None,
            };
            let veredito = match (diferenca, ruido) {
                // Com poucas rodadas a variação medida subestima o ruído: abaixo do piso,
                // nem olhando a variação dá para afirmar nada.
                (Some(d), Some(r)) if d.abs() <= r.max(PISO_PCT) => Veredito::NoRuido,
                (Some(d), Some(_)) if d < 0.0 => Veredito::Melhorou,
                (Some(_), Some(_)) => Veredito::Piorou,
                _ => Veredito::Faltou,
            };
            Comparacao {
                metrica: m.clone(),
                antes: ma,
                depois: mb,
                diferenca_pct: diferenca,
                ruido_pct: ruido,
                veredito,
            }
        })
        .collect()
}

/// As duas pastas têm os mesmos binários (byte a byte): a comparação não mede mudança nenhuma.
pub fn identicas(antes: &Path, depois: &Path, nomes: &[&str]) -> bool {
    nomes.iter().all(
        |n| match (std::fs::read(antes.join(n)), std::fs::read(depois.join(n))) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        },
    )
}

/// A tabela para o terminal e para o resumo do job.
pub fn tabela(linhas: &[Comparacao], rodadas: usize) -> String {
    let num = |v: Option<f64>| v.map(|x| format!("{x:.1}")).unwrap_or("—".into());
    let pct = |v: Option<f64>| v.map(|x| format!("{x:+.1}%")).unwrap_or("—".into());
    let mut s = format!(
        "| Métrica | Antes | Depois | Diferença | Ruído | Resultado |\n|---|---|---|---|---|---|\n\
         <!-- {rodadas} rodada(s) de cada, alternadas -->\n"
    );
    for l in linhas {
        let resultado = match l.veredito {
            Veredito::Melhorou => "melhorou",
            Veredito::Piorou => "PIOROU",
            Veredito::NoRuido => "dentro do ruído",
            Veredito::Faltou => "faltou medida",
        };
        s.push_str(&format!(
            "| {} | {} | {} | {} | {} | {resultado} |\n",
            l.metrica,
            num(l.antes),
            num(l.depois),
            pct(l.diferenca_pct),
            l.ruido_pct
                .map(|r| format!("±{r:.1}%"))
                .unwrap_or("—".into()),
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
    fn diferenca_maior_que_o_ruido_e_resultado_menor_nao() {
        let antes = [
            rodada(&[("memoria", 100.0), ("pronto", 1000.0)]),
            rodada(&[("memoria", 102.0), ("pronto", 1040.0)]),
        ];
        let depois = [
            rodada(&[("memoria", 80.0), ("pronto", 1030.0)]),
            rodada(&[("memoria", 81.0), ("pronto", 1010.0), ("trocas", 5.0)]),
        ];
        let c = comparar(&antes, &depois);
        let de = |m: &str| c.iter().find(|x| x.metrica == m).unwrap().clone();
        // Memória: −20,3% com ruído de ~2%: melhorou.
        assert_eq!(de("memoria").veredito, Veredito::Melhorou);
        assert!((de("memoria").diferenca_pct.unwrap() + 20.3).abs() < 0.1);
        // Pronto: +0,0% com ruído de ~4%: não dá para dizer.
        assert_eq!(de("pronto").veredito, Veredito::NoRuido);
        // Só uma versão mediu: falta.
        assert_eq!(de("trocas").veredito, Veredito::Faltou);
    }

    #[test]
    fn mesmo_binario_com_ruido_subestimado_nao_vira_piora() {
        // As medidas reais de dois binários idênticos: +0,7% com variação de 0,4%.
        let antes = [rodada(&[("mem", 18.2)]), rodada(&[("mem", 18.27)])];
        let depois = [rodada(&[("mem", 18.4)]), rodada(&[("mem", 18.47)])];
        assert_eq!(comparar(&antes, &depois)[0].veredito, Veredito::NoRuido);
    }

    #[test]
    fn piora_acima_do_ruido_aparece_na_tabela() {
        let antes = [rodada(&[("cpu", 1.0)]), rodada(&[("cpu", 1.0)])];
        let depois = [rodada(&[("cpu", 2.0)]), rodada(&[("cpu", 2.1)])];
        let c = comparar(&antes, &depois);
        assert_eq!(c[0].veredito, Veredito::Piorou);
        let t = tabela(&c, 2);
        assert!(
            t.contains("| cpu | 1.0 | 2.0 | +105.0% | ±4.9% | PIOROU |"),
            "{t}"
        );
    }

    #[test]
    fn mesmo_binario_nas_duas_pastas_e_avisado() {
        let dir = std::env::temp_dir().join(format!("zylos-comparar-{}", std::process::id()));
        let (a, b) = (dir.join("a"), dir.join("b"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(a.join("gw"), b"binario 1").unwrap();
        std::fs::write(b.join("gw"), b"binario 1").unwrap();
        assert!(identicas(&a, &b, &["gw"]));
        std::fs::write(b.join("gw"), b"binario 2").unwrap();
        assert!(!identicas(&a, &b, &["gw"]));
        // Faltando arquivo não conta como idêntico.
        assert!(!identicas(&a, &b, &["nao-existe"]));
        std::fs::remove_dir_all(dir).ok();
    }
}
