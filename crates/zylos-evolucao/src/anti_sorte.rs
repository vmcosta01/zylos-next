//! F44.12 — Portão anti-sorte para os laços de melhoria (F33, 34.18, F36, 43.14). Complementa
//! [`crate::portao::decidir`] (regressão, ruído, crítico) com o que separa ganho real de sorte
//! de quem tenta muitas variantes:
//!
//! - fatia selada: um conjunto de casos que só se abre uma vez, com registro de quem abriu
//!   ([`Selada`]);
//! - o ganho exigido cresce com o número de variantes já tentadas ([`exigido`]);
//! - os vizinhos do ajuste (variações pequenas dele) também têm de melhorar;
//! - o ganho se confirma num segundo conjunto;
//! - bootstrap pareado de 1.000 reamostras com semente: decide o percentil 10 ([`p10`]);
//! - o ganho sobrevive ao custo extra de tokens multiplicado por 1,5;
//! - melhora grande demais não é aceita: vai para auditoria.

use serde::{Deserialize, Serialize};

/// Limites do portão anti-sorte.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RegrasAntiSorte {
    /// Ganho mínimo (fração de acerto) com uma variante só.
    pub ganho_base: f64,
    pub reamostras: u32,
    pub semente: u64,
    /// O custo extra de tokens é multiplicado por isto antes de descontar.
    pub fator_custo: f64,
    /// Quanto de ganho custa dobrar os tokens (antes do fator): 0,05 = dobrar os tokens
    /// precisa pagar 5 pontos percentuais.
    pub peso_custo: f64,
    /// Ganho acima disto vai para auditoria em vez de ser aceito.
    pub suspeito: f64,
    /// Fração mínima de vizinhos que têm de melhorar.
    pub vizinhos_minimos: f64,
}

impl Default for RegrasAntiSorte {
    fn default() -> Self {
        Self {
            ganho_base: 0.02,
            reamostras: 1_000,
            semente: 0x5eed_4412,
            fator_custo: 1.5,
            peso_custo: 0.05,
            suspeito: 0.30,
            vizinhos_minimos: 2.0 / 3.0,
        }
    }
}

impl RegrasAntiSorte {
    /// `ZYLOS_ANTI_SORTE=1` liga o portão anti-sorte nos laços de melhoria.
    pub fn do_ambiente() -> Option<Self> {
        (std::env::var("ZYLOS_ANTI_SORTE").as_deref() == Ok("1")).then(Self::default)
    }
}

/// Notas por caso (0 a 1) do atual e do candidato, na mesma ordem de casos.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Medida {
    pub base: Vec<f64>,
    pub novo: Vec<f64>,
}

impl Medida {
    /// Diferenças pareadas (novo − base) dos casos medidos nos dois.
    pub fn diferencas(&self) -> Vec<f64> {
        self.base
            .iter()
            .zip(&self.novo)
            .map(|(b, n)| n - b)
            .collect()
    }

    pub fn ganho(&self) -> f64 {
        media(&self.diferencas())
    }
}

/// Tudo o que o portão olha para um candidato.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Evidencia {
    /// Medida na fatia selada (aberta uma vez para este candidato).
    pub selada: Medida,
    /// Medida num segundo conjunto, separado do primeiro.
    pub segundo: Medida,
    /// Medidas dos vizinhos do ajuste (o mesmo ajuste um pouco mais fraco ou mais forte).
    pub vizinhos: Vec<Medida>,
    /// Quantas variantes o laço já tentou neste alvo, contando esta.
    pub variantes: u32,
    pub tokens_base: u64,
    pub tokens_novo: u64,
}

/// O que o portão decide.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "veredito", rename_all = "snake_case")]
pub enum Veredito {
    Aceito {
        ganho: f64,
        p10: f64,
        exigido: f64,
    },
    Recusado {
        motivo: String,
    },
    /// Melhora grande demais para ser verdade sem olhar: alguém confere antes.
    Auditoria {
        ganho: f64,
    },
}

fn media(v: &[f64]) -> f64 {
    if v.is_empty() {
        0.0
    } else {
        v.iter().sum::<f64>() / v.len() as f64
    }
}

/// Ganho exigido depois de `variantes` tentativas: `ganho_base · (1 + ln n)`.
pub fn exigido(variantes: u32, r: &RegrasAntiSorte) -> f64 {
    r.ganho_base * (1.0 + f64::from(variantes.max(1)).ln())
}

/// SplitMix64: reamostragem determinística sem dependência nova.
struct Sorteio(u64);

impl Sorteio {
    fn proximo(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

/// Percentil 10 da média das diferenças em `reamostras` reamostras com reposição.
pub fn p10(diferencas: &[f64], reamostras: u32, semente: u64) -> f64 {
    let n = diferencas.len();
    if n == 0 {
        return 0.0;
    }
    let mut s = Sorteio(semente);
    let mut medias: Vec<f64> = (0..reamostras.max(1))
        .map(|_| {
            (0..n)
                .map(|_| diferencas[(s.proximo() % n as u64) as usize])
                .sum::<f64>()
                / n as f64
        })
        .collect();
    medias.sort_by(f64::total_cmp);
    medias[(medias.len() - 1) / 10]
}

/// Decide um candidato. Função pura: a mesma evidência dá o mesmo veredito.
pub fn decidir(e: &Evidencia, r: &RegrasAntiSorte) -> Veredito {
    let recusa = |m: String| Veredito::Recusado { motivo: m };
    if e.selada.base.len() != e.selada.novo.len() || e.selada.base.is_empty() {
        return recusa("a fatia selada não tem medidas pareadas".into());
    }
    let todas = std::iter::once(&e.selada)
        .chain(std::iter::once(&e.segundo))
        .chain(&e.vizinhos);
    if todas
        .flat_map(|m| m.base.iter().chain(&m.novo))
        .any(|x| !x.is_finite())
    {
        return recusa("há nota que não é número finito".into());
    }
    let ganho = e.selada.ganho();
    if ganho > r.suspeito {
        return Veredito::Auditoria { ganho };
    }
    let extra = e.tokens_novo.saturating_sub(e.tokens_base) as f64;
    let custo = r.fator_custo * r.peso_custo * extra / e.tokens_base.max(1) as f64;
    let liquido = ganho - custo;
    let exigido = exigido(e.variantes, r);
    if liquido < exigido {
        return recusa(format!(
            "ganho {ganho:.3} − custo {custo:.3} = {liquido:.3}, abaixo do exigido {exigido:.3} \
             para {} variantes",
            e.variantes.max(1)
        ));
    }
    let p10 = p10(&e.selada.diferencas(), r.reamostras, r.semente);
    if p10 <= 0.0 {
        return recusa(format!("percentil 10 do bootstrap é {p10:.3} (≤ 0)"));
    }
    let segundo = e.segundo.ganho();
    if e.segundo.base.is_empty() || segundo <= 0.0 {
        return recusa(format!(
            "o segundo conjunto não confirma (ganho {segundo:.3})"
        ));
    }
    if !e.vizinhos.is_empty() {
        let melhoram = e.vizinhos.iter().filter(|v| v.ganho() > 0.0).count();
        if (melhoram as f64) < r.vizinhos_minimos * e.vizinhos.len() as f64 {
            return recusa(format!(
                "só {melhoram} de {} vizinhos do ajuste melhoram",
                e.vizinhos.len()
            ));
        }
    }
    Veredito::Aceito {
        ganho,
        p10,
        exigido,
    }
}

/// Fatia selada: os casos só se abrem uma vez, e a abertura fica registrada.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Selada {
    pub casos: Vec<String>,
    /// Quem abriu e quando (texto livre do chamador), na ordem.
    pub aberturas: Vec<String>,
}

impl Selada {
    pub fn nova(casos: Vec<String>) -> Self {
        Self {
            casos,
            aberturas: Vec::new(),
        }
    }

    /// Abre a fatia para `quem`. A segunda abertura é recusada (e também fica registrada).
    pub fn abrir(&mut self, quem: &str) -> Result<&[String], String> {
        let ja = !self.aberturas.is_empty();
        self.aberturas
            .push(format!("{quem}{}", if ja { " (recusada)" } else { "" }));
        if ja {
            return Err(format!(
                "a fatia selada já foi aberta por {}",
                self.aberturas[0]
            ));
        }
        Ok(&self.casos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Uniforme em [−1, 1).
    fn ruido(s: &mut Sorteio) -> f64 {
        (s.proximo() >> 11) as f64 / (1u64 << 52) as f64 - 1.0
    }

    /// 40 casos: nota verdadeira entre 0,3 e 0,8, medida com erro de ±5%; o candidato muda a
    /// nota verdadeira em `efeito` (±5% por caso de ruído no ajuste).
    fn medida(s: &mut Sorteio, efeito: f64) -> Medida {
        let mut m = Medida::default();
        for _ in 0..40 {
            let verdade = 0.55 + 0.25 * ruido(s);
            let ajuste = efeito + 0.05 * ruido(s);
            m.base.push(verdade + 0.05 * ruido(s));
            m.novo.push(verdade + ajuste + 0.05 * ruido(s));
        }
        m
    }

    fn evidencia(s: &mut Sorteio, efeito: f64, variantes: u32) -> Evidencia {
        Evidencia {
            selada: medida(s, efeito),
            segundo: medida(s, efeito),
            vizinhos: (0..3).map(|_| medida(s, efeito * 0.8)).collect(),
            variantes,
            tokens_base: 10_000,
            tokens_novo: 11_000,
        }
    }

    #[test]
    fn propositor_de_ruido_nao_passa_em_50_rodadas() {
        let r = RegrasAntiSorte::default();
        let mut s = Sorteio(7);
        let aceitos = (1..=50)
            .filter(|&v| {
                matches!(
                    decidir(&evidencia(&mut s, 0.0, v), &r),
                    Veredito::Aceito { .. }
                )
            })
            .count();
        assert_eq!(aceitos, 0);
    }

    #[test]
    fn melhora_real_de_15_pontos_passa_em_9_de_10() {
        let r = RegrasAntiSorte::default();
        let aceitos = (0..10)
            .filter(|&semente| {
                let mut s = Sorteio(1_000 + semente);
                matches!(
                    decidir(&evidencia(&mut s, 0.15, 10), &r),
                    Veredito::Aceito { .. }
                )
            })
            .count();
        assert!(aceitos >= 9, "aceitos: {aceitos}");
    }

    #[test]
    fn ganho_grande_demais_vai_para_auditoria_e_custo_alto_derruba() {
        let r = RegrasAntiSorte::default();
        let mut s = Sorteio(3);
        assert!(matches!(
            decidir(&evidencia(&mut s, 0.5, 1), &r),
            Veredito::Auditoria { .. }
        ));
        let mut e = evidencia(&mut s, 0.15, 1);
        e.tokens_novo = 40_000; // 4× os tokens: 1,5 · 0,05 · 3 = 0,225 de custo
        match decidir(&e, &r) {
            Veredito::Recusado { motivo } => assert!(motivo.contains("custo"), "{motivo}"),
            v => panic!("{v:?}"),
        }
    }

    #[test]
    fn exigido_cresce_com_as_variantes_e_vizinhos_contam() {
        let r = RegrasAntiSorte::default();
        assert!(exigido(1, &r) < exigido(10, &r) && exigido(10, &r) < exigido(100, &r));
        let mut s = Sorteio(11);
        let mut e = evidencia(&mut s, 0.15, 1);
        e.vizinhos = (0..3).map(|_| medida(&mut s, -0.10)).collect();
        assert!(
            matches!(decidir(&e, &r), Veredito::Recusado { motivo } if motivo.contains("vizinhos"))
        );
    }

    #[test]
    fn fatia_selada_abre_uma_vez_e_registra() {
        let mut f = Selada::nova(vec!["c1".into(), "c2".into()]);
        assert_eq!(f.abrir("laço noturno").map(<[String]>::len), Ok(2));
        assert!(f.abrir("outro").is_err());
        assert_eq!(f.aberturas, ["laço noturno", "outro (recusada)"]);
    }

    #[test]
    fn nota_nan_e_recusada() {
        let mut s = Sorteio(5);
        let mut e = evidencia(&mut s, 0.15, 1);
        e.selada.novo[3] = f64::NAN;
        assert!(matches!(
            decidir(&e, &RegrasAntiSorte::default()),
            Veredito::Recusado { motivo } if motivo.contains("finito")
        ));
    }

    #[test]
    fn bootstrap_e_deterministico() {
        let d: Vec<f64> = (0..40).map(|i| (i % 7) as f64 / 100.0 - 0.02).collect();
        assert_eq!(p10(&d, 1_000, 42), p10(&d, 1_000, 42));
        assert!(p10(&d, 1_000, 42) <= media(&d));
    }
}
