//! Previsão de duração a partir de execuções parecidas já terminadas.

use std::collections::{HashMap, HashSet};

use serde::Serialize;

/// Um caso do histórico: o texto da tarefa e quanto tempo levou, em segundos.
#[derive(Debug, Clone, PartialEq)]
pub struct Caso {
    pub tarefa: String,
    pub segundos: f64,
}

/// A faixa prevista: de `de_s` a `ate_s` segundos, com base em `casos` parecidas.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Faixa {
    pub de_s: u64,
    pub ate_s: u64,
    pub casos: usize,
}

impl Faixa {
    /// "costuma levar de 3 a 8 min (6 parecidas)"; quando os dois lados dão o
    /// mesmo texto, "cerca de X".
    pub fn frase(&self) -> String {
        let (de_s, ate_s) = (self.de_s, self.ate_s.div_ceil(60) * 60);
        let (de, ate) = (duracao(de_s), duracao(ate_s));
        let base = if de == ate {
            format!("cerca de {de}")
        } else if de_s < 60 {
            format!("até {ate}")
        } else {
            // "de 3 a 8 min": a unidade igual sai uma vez só.
            let unidade = |t: &str| t.rsplit_once(' ').map(|(_, u)| u.to_string());
            let de = match unidade(&de) {
                Some(u) if unidade(&ate) == Some(u.clone()) => {
                    de.trim_end_matches(&u).trim_end().to_string()
                }
                _ => de,
            };
            format!("de {de} a {ate}")
        };
        format!("costuma levar {base} ({} parecidas)", self.casos)
    }
}

/// Duração curta: abaixo de 60 s, "menos de 1 min"; a partir de 90 min, horas.
fn duracao(segundos: u64) -> String {
    if segundos < 60 {
        return "menos de 1 min".to_string();
    }
    if segundos >= 90 * 60 {
        let horas = (segundos as f64 / 3600.0).round();
        if horas >= 1.0 && (horas as u64) * 3600 == segundos {
            return format!("{} h", horas as u64);
        }
        return format!("{:.1} h", segundos as f64 / 3600.0).replace('.', ",");
    }
    format!("{} min", segundos / 60)
}

/// Letras que valem de cada palavra: "corrigir" e "correção", "pagamento" e "pagamentos".
const RADICAL: usize = 5;
/// Parecença mínima para um caso contar.
const MINIMA: f64 = 0.1;

/// Radicais das palavras de 4 letras ou mais, em minúsculas e sem acento, das primeiras 400.
fn palavras(texto: &str) -> HashSet<String> {
    texto
        .split_whitespace()
        .take(400)
        .filter_map(|palavra| {
            let limpa: Vec<char> = palavra
                .chars()
                .filter(|c| c.is_alphanumeric())
                .flat_map(char::to_lowercase)
                .map(sem_acento)
                .collect();
            (limpa.len() >= 4).then(|| limpa.into_iter().take(RADICAL).collect())
        })
        .collect()
}

fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        outro => outro,
    }
}

/// Parecença entre duas tarefas: o peso das palavras em comum sobre o das duas juntas.
fn parecenca(a: &HashSet<String>, b: &HashSet<String>, peso: impl Fn(&String) -> f64) -> f64 {
    let comum: f64 = a.intersection(b).map(&peso).sum();
    let juntas: f64 = a.union(b).map(&peso).sum();
    if juntas > 0.0 {
        comum / juntas
    } else {
        0.0
    }
}

/// Percentil com interpolação linear sobre valores já ordenados.
fn percentil(ordenados: &[f64], p: f64) -> f64 {
    if ordenados.is_empty() {
        return 0.0;
    }
    let pos = p * (ordenados.len() - 1) as f64;
    let baixo = pos.floor() as usize;
    let alto = pos.ceil() as usize;
    if baixo == alto {
        return ordenados[baixo];
    }
    let fracao = pos - baixo as f64;
    ordenados[baixo] * (1.0 - fracao) + ordenados[alto] * fracao
}

/// Previsão para `tarefa` a partir do histórico. `None` quando há menos de 5 parecidas. Palavra
/// rara no histórico pesa mais: "login" aproxima, "para" e "projeto" quase nada. Usa as 30 mais
/// parecidas; a faixa é o percentil 10 a 90, alargada em 10% para cada lado e arredondada para
/// fora.
pub fn prever(historico: &[Caso], tarefa: &str) -> Option<Faixa> {
    let alvo = palavras(tarefa);
    let casos: Vec<(HashSet<String>, f64)> = historico
        .iter()
        .filter(|c| c.segundos.is_finite() && c.segundos > 0.0)
        .map(|c| (palavras(&c.tarefa), c.segundos))
        .collect();
    let mut em_quantos: HashMap<&String, usize> = HashMap::new();
    for p in casos.iter().flat_map(|(ps, _)| ps) {
        *em_quantos.entry(p).or_default() += 1;
    }
    let total = casos.len() as f64;
    let peso = |p: &String| (1.0 + total / (1 + em_quantos.get(p).unwrap_or(&0)) as f64).ln();
    let mut parecidas: Vec<(f64, f64)> = casos
        .iter()
        .map(|(ps, segundos)| (parecenca(&alvo, ps, peso), *segundos))
        .filter(|(p, _)| *p >= MINIMA)
        .collect();
    if parecidas.len() < 5 {
        return None;
    }
    parecidas.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut ordenados: Vec<f64> = parecidas.into_iter().take(30).map(|(_, s)| s).collect();
    ordenados.sort_by(f64::total_cmp);
    let de = percentil(&ordenados, 0.1) * 0.9;
    let ate = percentil(&ordenados, 0.9) * 1.1;
    Some(Faixa {
        de_s: de.floor() as u64,
        ate_s: ate.ceil() as u64,
        casos: ordenados.len(),
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn caso(tarefa: &str, segundos: f64) -> Caso {
        Caso {
            tarefa: tarefa.to_string(),
            segundos,
        }
    }

    #[test]
    fn poucas_parecidas_da_none() {
        let historico = vec![
            caso("corrigir bug de login", 300.0),
            caso("corrigir bug de login", 320.0),
            caso("corrigir bug de login", 310.0),
            caso("corrigir bug de login", 290.0),
        ];
        assert_eq!(prever(&historico, "corrigir bug de login"), None);
    }

    #[test]
    fn frase_de_a_ate() {
        let faixa = Faixa {
            de_s: 180,
            ate_s: 480,
            casos: 6,
        };
        assert_eq!(faixa.frase(), "costuma levar de 3 a 8 min (6 parecidas)");
    }

    #[test]
    fn frase_cerca_de_quando_iguais() {
        let faixa = Faixa {
            de_s: 300,
            ate_s: 300,
            casos: 5,
        };
        assert_eq!(faixa.frase(), "costuma levar cerca de 5 min (5 parecidas)");
    }

    #[test]
    fn frase_menos_de_um_minuto() {
        let faixa = Faixa {
            de_s: 30,
            ate_s: 45,
            casos: 5,
        };
        assert_eq!(faixa.frase(), "costuma levar até 1 min (5 parecidas)");
    }

    #[test]
    fn frase_horas_a_partir_de_90_min() {
        let faixa = Faixa {
            de_s: 5400,
            ate_s: 7200,
            casos: 5,
        };
        assert_eq!(faixa.frase(), "costuma levar de 1,5 a 2 h (5 parecidas)");
    }

    #[test]
    fn ignora_segundos_invalidos() {
        let historico = vec![
            caso("corrigir bug de login", 300.0),
            caso("corrigir bug de login", 320.0),
            caso("corrigir bug de login", 310.0),
            caso("corrigir bug de login", 290.0),
            caso("corrigir bug de login", 0.0),
            caso("corrigir bug de login", -10.0),
            caso("corrigir bug de login", f64::NAN),
        ];
        assert_eq!(prever(&historico, "corrigir bug de login"), None);
    }
}
