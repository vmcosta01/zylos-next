//! Prova de que uma mudança melhorou uma nota que tem ruído (F98.1).
//!
//! Cada rodada mede três vezes, em ordem sorteada: original, mudança, original. A mudança vence
//! a rodada só se for melhor que os dois originais; sem efeito real, isso acontece uma vez em
//! três. Método aprendido com o fast-anything (MIT ou Apache-2.0), escrito de novo aqui.

use serde::{Deserialize, Serialize};

/// Chance de vencer uma rodada por puro acaso.
const ACASO: f64 = 1.0 / 3.0;

/// Sentido da nota.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sentido {
    /// Menor é melhor (tempo, bytes).
    Menor,
    /// Maior é melhor (pontos).
    Maior,
}

impl Sentido {
    /// `a` é estritamente melhor que `b`.
    pub fn melhor(self, a: f64, b: f64) -> bool {
        match self {
            Sentido::Menor => a < b,
            Sentido::Maior => a > b,
        }
    }

    /// Fração ganha por `novo` contra `antigo`: 0,20 = 20% menos tempo para o mesmo trabalho.
    pub fn ganho(self, novo: f64, antigo: f64) -> f64 {
        match self {
            Sentido::Menor => 1.0 - novo / antigo,
            Sentido::Maior => 1.0 - antigo / novo,
        }
    }
}

/// Uma rodada: duas notas do original e uma da mudança.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rodada {
    /// As duas notas do original.
    pub originais: [f64; 2],
    /// A nota da mudança.
    pub mudanca: f64,
}

/// As regras da decisão.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Regras {
    /// Rodadas antes da primeira decisão.
    pub minimo: u32,
    /// Rodadas da única extensão.
    pub maximo: u32,
    /// Ganho mínimo que vale guardar (fração).
    pub ganho_minimo: f64,
    /// Chance máxima de o resultado ser sorte.
    pub nivel: f64,
    /// Chance de ser sorte que ainda vale a extensão.
    pub promissor: f64,
}

impl Default for Regras {
    fn default() -> Self {
        Self {
            minimo: 7,
            maximo: 21,
            ganho_minimo: 0.03,
            nivel: 0.0005,
            promissor: 0.2,
        }
    }
}

impl Regras {
    /// Recusa regras que não provam nada.
    pub fn validar(&self) -> Result<(), String> {
        if self.minimo < 7 || self.maximo < self.minimo || self.maximo > 101 {
            return Err("as rodadas precisam seguir 7 <= mínimo <= máximo <= 101".into());
        }
        if !(0.0..0.9).contains(&self.ganho_minimo) {
            return Err("o ganho mínimo precisa estar entre 0 e 90%".into());
        }
        if !(self.nivel > 0.0 && self.nivel <= 0.01) {
            return Err("o nível precisa estar entre 0 e 0,01".into());
        }
        if !(self.promissor > self.nivel && self.promissor <= 0.5) {
            return Err("o promissor precisa estar entre o nível e 0,5".into());
        }
        Ok(())
    }
}

/// O que as rodadas dizem até agora.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Parecer {
    /// Falta medir.
    Continuar,
    /// O ganho é real e passa do mínimo.
    Provada,
    /// Não há prova de ganho.
    NaoProvada {
        /// Por quê, em linguagem simples.
        motivo: String,
    },
}

/// Os números de uma lista de rodadas.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Resumo {
    /// Quantas rodadas.
    pub rodadas: u32,
    /// Quantas a mudança venceu.
    pub vitorias: u32,
    /// Chance de tantas vitórias por sorte.
    pub p: f64,
    /// Ganho mediano (fração).
    pub ganho: f64,
    /// Piso do ganho com 95% de confiança; -1 quando há rodadas de menos para saber.
    pub ganho_piso: f64,
    /// Diferença mediana entre os dois originais (fração).
    pub ruido: f64,
}

/// A nota pode entrar numa rodada: finita e maior que zero.
pub fn nota_serve(v: f64) -> bool {
    v.is_finite() && v > 0.0
}

/// A mudança venceu os dois originais.
pub fn vitoria(r: &Rodada, s: Sentido) -> bool {
    r.originais.iter().all(|o| s.melhor(r.mudanca, *o))
}

/// P(X >= k) para X binomial(n, p), com 0 < p < 1.
pub fn cauda_binomial(n: u32, k: u32, p: f64) -> f64 {
    if k == 0 {
        return 1.0;
    }
    if k > n {
        return 0.0;
    }
    let ln_comb: f64 = (0..k)
        .map(|i| f64::from(n - i).ln() - f64::from(i + 1).ln())
        .sum();
    let mut termo = (ln_comb + f64::from(k) * p.ln() + f64::from(n - k) * (1.0 - p).ln()).exp();
    let mut soma = termo;
    for j in k..n {
        termo *= f64::from(n - j) / f64::from(j + 1) * p / (1.0 - p);
        soma += termo;
    }
    soma.min(1.0)
}

/// Ganho da rodada contra a média geométrica dos dois originais.
pub fn ganho_da_rodada(r: &Rodada, s: Sentido) -> f64 {
    s.ganho(r.mudanca, (r.originais[0] * r.originais[1]).sqrt())
}

fn ruido_da_rodada(r: &Rodada) -> f64 {
    let [a, b] = r.originais;
    a.max(b) / a.min(b) - 1.0
}

fn mediana(v: impl Iterator<Item = f64>) -> f64 {
    crate::estatistica::mediana(&v.collect::<Vec<_>>()).unwrap_or(0.0)
}

fn vitorias(rs: &[Rodada], s: Sentido) -> u32 {
    rs.iter().filter(|r| vitoria(r, s)).count() as u32
}

/// Resume as rodadas.
pub fn resumir(rs: &[Rodada], s: Sentido) -> Resumo {
    let n = rs.len() as u32;
    let v = vitorias(rs, s);
    let mut ganhos: Vec<f64> = rs.iter().map(|r| ganho_da_rodada(r, s)).collect();
    ganhos.sort_by(f64::total_cmp);
    // Piso da mediana: o maior i com P(Bin(n, 1/2) <= i) <= 5%.
    let piso = (0..n)
        .take_while(|i| 1.0 - cauda_binomial(n, i + 1, 0.5) <= 0.05)
        .last()
        .and_then(|i| ganhos.get(i as usize).copied());
    Resumo {
        rodadas: n,
        vitorias: v,
        p: cauda_binomial(n, v, ACASO),
        ganho: mediana(ganhos.iter().copied()),
        ganho_piso: piso.unwrap_or(-1.0),
        ruido: mediana(rs.iter().map(ruido_da_rodada)),
    }
}

/// Decide com as rodadas feitas. Só dá por provado em dois momentos, no mínimo e no máximo de
/// rodadas: olhar a cada rodada daria mais chances à sorte. Desistir cedo pode a qualquer hora.
pub fn julgar(rs: &[Rodada], s: Sentido, regras: &Regras) -> Parecer {
    let n = rs.len() as u32;
    let r = resumir(rs, s);
    let nao = |porque: &str| Parecer::NaoProvada {
        motivo: format!(
            "{porque}: venceu {} de {} rodadas, ganho mediano de {:.1}%",
            r.vitorias,
            n,
            r.ganho * 100.0
        ),
    };
    // A chance de sorte que sobraria se a mudança vencesse todas as que faltam até `fim`.
    let na_melhor_hipotese = |fim: u32| cauda_binomial(fim, r.vitorias + (fim - n), ACASO);

    if n < regras.minimo {
        if let [unica] = rs {
            if claramente_pior(unica, s, regras.ganho_minimo) {
                return nao("claramente pior");
            }
        }
        return if na_melhor_hipotese(regras.minimo) > regras.promissor {
            nao("já não dá para provar ganho")
        } else {
            Parecer::Continuar
        };
    }
    if n == regras.minimo || n >= regras.maximo {
        if r.p <= regras.nivel && r.ganho_piso >= regras.ganho_minimo {
            return Parecer::Provada;
        }
        if n >= regras.maximo {
            return nao("sem prova de ganho");
        }
        if r.p > regras.promissor || r.ganho < regras.ganho_minimo / 2.0 {
            return nao("sem sinal de ganho");
        }
    }
    if na_melhor_hipotese(regras.maximo) > regras.nivel {
        return nao("já não dá para provar ganho");
    }
    Parecer::Continuar
}

/// Perdeu dos dois originais por mais do que o mínimo e do que a diferença entre eles.
fn claramente_pior(r: &Rodada, s: Sentido, ganho_minimo: f64) -> bool {
    let perda = r
        .originais
        .iter()
        .map(|o| -s.ganho(r.mudanca, *o))
        .fold(f64::INFINITY, f64::min);
    perda > ganho_minimo.max(ruido_da_rodada(r))
}

/// A mudança não piorou a nota além do ganho mínimo, com 95% de confiança. Serve para aceitar
/// código mais curto com a mesma nota.
pub fn nao_piorou(r: &Resumo, regras: &Regras) -> bool {
    r.rodadas >= regras.minimo && r.ganho_piso >= -regras.ganho_minimo
}

/// Sorteador pequeno e repetível (splitmix64).
struct Sorteio(u64);

impl Sorteio {
    fn proximo(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn um_de(&mut self, v: &[f64]) -> f64 {
        v[(self.proximo() % v.len() as u64) as usize]
    }
}

/// Em que lugar da rodada a mudança é medida: 0, 1 ou 2.
pub fn posicao_da_mudanca(semente: u64, rodada: u32) -> usize {
    let mut s = Sorteio(semente ^ u64::from(rodada).wrapping_mul(0xA076_1D64_78BD_642F));
    (s.proximo() % 3) as usize
}

/// Ganhos experimentados para achar o menor que dá para provar.
const GRADE: [f64; 12] = [
    0.03, 0.05, 0.075, 0.10, 0.15, 0.20, 0.25, 0.30, 0.40, 0.50, 0.60, 0.75,
];
const SIMULACOES: u32 = 400;

/// F98.5: o menor ganho que estas regras provariam em 8 de cada 10 vezes, com o ruído da
/// `calibragem` (rodadas em que os três lugares mediram o mesmo código). `None`: o ruído é
/// tanto que nem um ganho de 75% seria provado.
pub fn menor_ganho_provavel(calibragem: &[Rodada], regras: &Regras, semente: u64) -> Option<f64> {
    // Desvio de cada nota contra a média da rodada; a raiz de 3/2 devolve o que a média tirou.
    let desvios: Vec<f64> = calibragem
        .iter()
        .flat_map(|r| {
            let l = [r.originais[0].ln(), r.originais[1].ln(), r.mudanca.ln()];
            let media = l.iter().sum::<f64>() / 3.0;
            l.map(|x| (x - media) * 1.5f64.sqrt())
        })
        .filter(|d| d.is_finite())
        .collect();
    if desvios.is_empty() {
        return None;
    }
    GRADE
        .into_iter()
        .filter(|g| *g >= regras.ganho_minimo)
        .find(|g| {
            let mut s = Sorteio(semente);
            let provadas = (0..SIMULACOES)
                .filter(|_| simular(&desvios, *g, regras, &mut s))
                .count();
            provadas as f64 >= 0.8 * f64::from(SIMULACOES)
        })
}

/// Uma comparação inteira com ganho `g`, sorteando o ruído dos `desvios`.
fn simular(desvios: &[f64], g: f64, regras: &Regras, s: &mut Sorteio) -> bool {
    let mut rs = Vec::new();
    loop {
        rs.push(Rodada {
            originais: [s.um_de(desvios).exp(), s.um_de(desvios).exp()],
            mudanca: s.um_de(desvios).exp() * (1.0 - g),
        });
        match julgar(&rs, Sentido::Menor, regras) {
            Parecer::Continuar => {}
            p => return p == Parecer::Provada,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use Sentido::{Maior, Menor};

    fn iguais(n: usize, mudanca: f64) -> Vec<Rodada> {
        vec![
            Rodada {
                originais: [1.0, 1.0],
                mudanca
            };
            n
        ]
    }

    /// Ruído uniforme de mais ou menos `a`.
    fn ruido(s: &mut Sorteio, a: f64) -> f64 {
        1.0 + ((s.proximo() >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * 2.0 * a
    }

    fn calibragem(a: f64) -> Vec<Rodada> {
        let mut s = Sorteio(5);
        (0..30)
            .map(|_| Rodada {
                originais: [ruido(&mut s, a), ruido(&mut s, a)],
                mudanca: ruido(&mut s, a),
            })
            .collect()
    }

    #[test]
    fn cauda_conhecida() {
        assert!((cauda_binomial(7, 7, ACASO) - 1.0 / 2187.0).abs() < 1e-12);
        assert!((cauda_binomial(4, 2, 0.5) - 11.0 / 16.0).abs() < 1e-12);
        assert_eq!(cauda_binomial(10, 0, ACASO), 1.0);
        assert_eq!(cauda_binomial(10, 11, ACASO), 0.0);
    }

    #[test]
    fn sete_vitorias_provam_so_acima_do_minimo() {
        let r = Regras::default();
        assert_eq!(julgar(&iguais(7, 0.8), Menor, &r), Parecer::Provada);
        assert_eq!(julgar(&iguais(7, 1.25), Maior, &r), Parecer::Provada);
        assert_eq!(julgar(&iguais(6, 0.8), Menor, &r), Parecer::Continuar);
        assert!(matches!(
            julgar(&iguais(7, 0.99), Menor, &r),
            Parecer::NaoProvada { .. }
        ));
    }

    #[test]
    fn claramente_pior_para_na_primeira_rodada() {
        let r = Regras::default();
        for (s, ruim) in [(Menor, 1.5), (Maior, 0.5)] {
            let p = julgar(&iguais(1, ruim), s, &r);
            assert!(
                matches!(&p, Parecer::NaoProvada { motivo } if motivo.contains("claramente")),
                "{p:?}"
            );
        }
        // Originais que já diferem em 60% explicam a nota ruim: segue medindo.
        let ruidosa = [Rodada {
            originais: [1.0, 1.6],
            mudanca: 1.7,
        }];
        assert_eq!(julgar(&ruidosa, Menor, &r), Parecer::Continuar);
    }

    #[test]
    fn promissor_estende_e_decide_no_maximo() {
        let r = Regras::default();
        let mut rs = iguais(5, 0.8);
        rs.extend(iguais(2, 1.0));
        assert_eq!(julgar(&rs, Menor, &r), Parecer::Continuar);
        let mut boa = rs.clone();
        boa.extend(iguais(13, 0.8));
        // Já bastaria, mas fora dos dois momentos de decisão não se dá por provado.
        assert_eq!(julgar(&boa, Menor, &r), Parecer::Continuar);
        boa.extend(iguais(1, 0.8));
        assert_eq!(julgar(&boa, Menor, &r), Parecer::Provada);
        rs.extend(iguais(8, 1.0));
        assert!(matches!(julgar(&rs, Menor, &r), Parecer::NaoProvada { .. }));
    }

    #[test]
    fn sem_efeito_quase_nunca_passa() {
        let (r, mut s) = (Regras::default(), Sorteio(9));
        let desvios: Vec<f64> = (0..999).map(|_| ruido(&mut s, 0.1).ln()).collect();
        let falsas = (0..4000)
            .filter(|_| simular(&desvios, 0.0, &r, &mut s))
            .count();
        assert!(falsas <= 8, "{falsas} falsas em 4000");
    }

    #[test]
    fn menor_ganho_cresce_com_o_ruido() {
        let r = Regras::default();
        let pouco = menor_ganho_provavel(&calibragem(0.01), &r, 1).unwrap();
        let muito = menor_ganho_provavel(&calibragem(0.3), &r, 1).unwrap();
        assert!(pouco <= 0.05, "{pouco}");
        assert!(muito >= 0.2, "{muito}");
        assert_eq!(menor_ganho_provavel(&[], &r, 1), None);
    }

    #[test]
    fn nao_piorou_pede_as_rodadas_minimas() {
        let r = Regras::default();
        assert!(nao_piorou(&resumir(&iguais(7, 1.0), Menor), &r));
        assert!(!nao_piorou(&resumir(&iguais(6, 1.0), Menor), &r));
        assert!(!nao_piorou(&resumir(&iguais(7, 1.1), Menor), &r));
    }

    #[test]
    fn posicao_cobre_os_tres_lugares() {
        let mut c = [0u32; 3];
        for r in 0..3000 {
            c[posicao_da_mudanca(7, r)] += 1;
        }
        assert!(c.iter().all(|n| (900..1100).contains(n)), "{c:?}");
    }

    #[test]
    fn regras_ruins_sao_recusadas() {
        let d = Regras::default();
        assert!(d.validar().is_ok());
        for ruim in [
            Regras { minimo: 6, ..d },
            Regras { maximo: 5, ..d },
            Regras { maximo: 102, ..d },
            Regras {
                ganho_minimo: 0.9,
                ..d
            },
            Regras { nivel: 0.0, ..d },
            Regras { nivel: 0.02, ..d },
            Regras {
                promissor: 0.0001,
                ..d
            },
        ] {
            assert!(ruim.validar().is_err(), "{ruim:?}");
        }
    }
}
