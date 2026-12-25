//! Comparação entre o que foi gravado e o que o porte fez.

use std::collections::BTreeSet;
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
pub fn rodar(
    rec: &Recording,
    porte: &dyn Porte,
    proibidos: &[PathBuf],
    conhecidas: &[KnownDiff],
    comparar_mensagem: bool,
) -> Rodada {
    rodar_filtrado(rec, porte, proibidos, conhecidas, comparar_mensagem, |_| {
        true
    })
}

/// Roda só os casos invalidados e aproveita, dos outros, as diferenças da rodada anterior.
pub fn comparar_so(
    rec: &Recording,
    porte: &dyn Porte,
    proibidos: &[PathBuf],
    conhecidas: &[KnownDiff],
    comparar_mensagem: bool,
    invalidados: &BTreeSet<String>,
    anterior: &Rodada,
) -> Rodada {
    let mut rodada = rodar_filtrado(rec, porte, proibidos, conhecidas, comparar_mensagem, |id| {
        invalidados.contains(id)
    });
    rodada.mismatches.extend(
        anterior
            .mismatches
            .iter()
            .filter(|m| !invalidados.contains(&m.caso))
            .cloned(),
    );
    // A violação não diz de que caso veio: a antiga continua valendo até uma rodada inteira.
    for v in &anterior.violacoes {
        if !rodada.violacoes.contains(v) {
            rodada.violacoes.push(v.clone());
        }
    }
    rodada
}

fn rodar_filtrado(
    rec: &Recording,
    porte: &dyn Porte,
    proibidos: &[PathBuf],
    conhecidas: &[KnownDiff],
    comparar_mensagem: bool,
    entra: impl Fn(&str) -> bool,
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
        for c in casos.iter().filter(|c| entra(&c.id)) {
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

#[cfg(test)]
mod testes {
    use super::*;
    use crate::porte::Ambiente;
    use crate::record::Resultado;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    /// Porte que conta quantas vezes foi chamado e devolve sempre o mesmo resultado.
    struct PorteContador {
        chamadas: Arc<AtomicUsize>,
    }

    impl Porte for PorteContador {
        fn chamar(&self, _entrada: &Value, _amb: &mut Ambiente) -> Resultado {
            self.chamadas.fetch_add(1, Ordering::SeqCst);
            Resultado::ok(Value::Null)
        }
    }

    fn caso(id: &str) -> Case {
        Case {
            id: id.into(),
            entrada: Value::Null,
            resultado: Resultado::ok(Value::Null),
            efeitos: Vec::new(),
        }
    }

    fn gravacao() -> Recording {
        Recording {
            versao: 1,
            skill: "teste".into(),
            original: "teste".into(),
            origem_sha256: None,
            regras_http: Vec::new(),
            cases: vec![caso("c001"), caso("c002"), caso("c003")],
            heldout: vec![caso("f001")],
            instaveis: Vec::new(),
            fingerprint: String::new(),
            gravado_em: String::new(),
        }
    }

    #[test]
    fn comparar_so_executa_so_os_invalidados() {
        let rec = gravacao();
        let chamadas = Arc::new(AtomicUsize::new(0));
        let porte = PorteContador {
            chamadas: chamadas.clone(),
        };
        let mut invalidados = BTreeSet::new();
        invalidados.insert("c002".to_string());
        invalidados.insert("f001".to_string());
        let anterior = Rodada {
            mismatches: vec![
                Mismatch {
                    caso: "c001".into(),
                    conjunto: Conjunto::Gravado,
                    campo: "resultado".into(),
                    esperado: Value::Null,
                    obtido: Value::Bool(true),
                },
                Mismatch {
                    caso: "c002".into(),
                    conjunto: Conjunto::Gravado,
                    campo: "resultado".into(),
                    esperado: Value::Null,
                    obtido: Value::Bool(true),
                },
            ],
            ..Default::default()
        };
        let rodada = comparar_so(&rec, &porte, &[], &[], true, &invalidados, &anterior);
        assert_eq!(chamadas.load(Ordering::SeqCst), 2);
        assert_eq!(rodada.mismatches.len(), 1);
        assert_eq!(rodada.mismatches[0].caso, "c001");
    }
}
