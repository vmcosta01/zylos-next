//! Comparação entre o que foi gravado e o que o porte fez.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::effects::Efeito;
use crate::porte::{Ambiente, Porte, Violacao};
use crate::record::{Case, Recording, Resultado};
use crate::rules::KnownDiff;
use crate::valor::iguais;

/// De qual arquivo veio o caso.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Conjunto {
    /// `recording.json`, visível para quem porta.
    Gravado,
    /// `heldout.json`, casos de fuzz que quem porta nunca vê.
    Fuzz,
}

/// Uma diferença entre o original e o porte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mismatch {
    pub caso: String,
    pub conjunto: Conjunto,
    /// `resultado` ou `efeitos`.
    pub campo: String,
    pub esperado: Value,
    pub obtido: Value,
}

/// Saída completa de uma rodada do porte contra a gravação.
#[derive(Debug, Clone, Default)]
pub struct Rodada {
    pub mismatches: Vec<Mismatch>,
    pub violacoes: Vec<Violacao>,
    pub casos_gravados: usize,
    pub casos_fuzz: usize,
}

/// A gravação lê a mensagem da última linha do stderr do original, sem os espaços das pontas
/// (`original::ler_erro`); o porte devolve a mensagem crua. Compara as duas do mesmo jeito.
fn mensagens_iguais(gravada: &str, porte: &str) -> bool {
    gravada.trim() == porte.trim()
}

pub fn resultados_iguais(a: &Resultado, b: &Resultado, comparar_mensagem: bool) -> bool {
    match (a, b) {
        (Resultado::Ok { valor: x }, Resultado::Ok { valor: y }) => iguais(x, y),
        (
            Resultado::Erro {
                erro: e1,
                mensagem: m1,
            },
            Resultado::Erro {
                erro: e2,
                mensagem: m2,
            },
        ) => e1 == e2 && (!comparar_mensagem || mensagens_iguais(m1, m2)),
        _ => false,
    }
}

pub fn efeitos_iguais(a: &[Efeito], b: &[Efeito]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| match (x.normalizado(), y.normalizado()) {
                (
                    Efeito::Http {
                        metodo: m1,
                        url: u1,
                        corpo: c1,
                    },
                    Efeito::Http {
                        metodo: m2,
                        url: u2,
                        corpo: c2,
                    },
                ) => m1 == m2 && u1 == u2 && iguais(&c1, &c2),
                (p, q) => p == q,
            })
}

/// Compara um caso gravado com o que aconteceu agora.
pub fn comparar_caso(
    caso: &Case,
    conjunto: Conjunto,
    resultado: &Resultado,
    efeitos: &[Efeito],
    comparar_mensagem: bool,
) -> Vec<Mismatch> {
    let mut v = Vec::new();
    if !resultados_iguais(&caso.resultado, resultado, comparar_mensagem) {
        v.push(Mismatch {
            caso: caso.id.clone(),
            conjunto,
            campo: "resultado".into(),
            esperado: serde_json::to_value(&caso.resultado).unwrap_or(Value::Null),
            obtido: serde_json::to_value(resultado).unwrap_or(Value::Null),
        });
    }
    if !efeitos_iguais(&caso.efeitos, efeitos) {
        v.push(Mismatch {
            caso: caso.id.clone(),
            conjunto,
            campo: "efeitos".into(),
            esperado: serde_json::to_value(&caso.efeitos).unwrap_or(Value::Null),
            obtido: serde_json::to_value(efeitos).unwrap_or(Value::Null),
        });
    }
    v
}

/// Roda o porte em todos os casos (gravados e de fuzz) e junta diferenças e violações.
/// `proibidos` são as pastas que o porte não pode ler (onde a gravação está).
///
/// Roda sempre tudo (71.42): é o que aprova o porte, e um porte novo pode quebrar um caso que
/// batia no anterior.
pub fn rodar(
    rec: &Recording,
    porte: &dyn Porte,
    proibidos: &[PathBuf],
    conhecidas: &[KnownDiff],
    comparar_mensagem: bool,
) -> Rodada {
    let mut amb = Ambiente::novo(rec.regras_http.clone(), proibidos.to_vec());
    let mut rodada = Rodada {
        casos_gravados: rec.cases.len(),
        casos_fuzz: rec.heldout.len(),
        ..Default::default()
    };
    for (conjunto, casos) in [
        (Conjunto::Gravado, &rec.cases),
        (Conjunto::Fuzz, &rec.heldout),
    ] {
        for c in casos {
            let r = porte.chamar(&c.entrada, &mut amb);
            let ef = amb.tirar_efeitos();
            rodada.mismatches.extend(
                comparar_caso(c, conjunto, &r, &ef, comparar_mensagem)
                    .into_iter()
                    .filter(|m| !conhecidas.iter().any(|k| k.cobre(m))),
            );
        }
    }
    rodada.violacoes = amb.violacoes().to_vec();
    rodada
}

/// Só as diferenças (forma curta da 34.4).
pub fn diff(rec: &Recording, porte: &dyn Porte) -> Vec<Mismatch> {
    rodar(rec, porte, &[], &[], true).mismatches
}
