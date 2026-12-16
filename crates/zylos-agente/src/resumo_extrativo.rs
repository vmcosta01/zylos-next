//! 63.23 — Resumo de execução sem modelo.
//!
//! Escolhe frases do que o modelo escreveu durante a execução, sem gastar token: cada frase
//! vira um vetor TF-IDF (sem as palavras vazias do português), as frases parecidas se ligam
//! num grafo e o TextRank dá a nota. Saem o objetivo (o pedido da pessoa), as decisões (as
//! frases de nota mais alta) e os próximos passos (frases com "falta", "próximo",
//! "pendente"...). Determinístico: o mesmo texto dá sempre o mesmo resumo.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use zylos_pensar::conversa::{Mensagem, Parte};

/// Palavras que não dizem nada sozinhas.
const VAZIAS: &[&str] = &[
    "a", "à", "ao", "aos", "as", "às", "o", "os", "um", "uma", "uns", "umas", "de", "da", "das",
    "do", "dos", "em", "na", "nas", "no", "nos", "por", "pela", "pelas", "pelo", "pelos", "para",
    "pra", "com", "sem", "sob", "sobre", "e", "ou", "mas", "que", "se", "como", "quando", "onde",
    "porque", "pois", "já", "não", "sim", "mais", "menos", "muito", "muita", "muitos", "muitas",
    "eu", "você", "ele", "ela", "eles", "elas", "nós", "me", "te", "lhe", "seu", "sua", "seus",
    "suas", "meu", "minha", "isso", "isto", "esse", "essa", "este", "esta", "aquele", "aquela",
    "é", "são", "foi", "foram", "ser", "estar", "está", "estão", "era", "tem", "têm", "ter", "há",
    "vai", "vou", "fazer", "feito", "ainda", "também", "só", "então", "aqui", "ali", "agora",
    "depois", "antes", "até", "entre", "cada", "todo", "toda", "todos", "todas", "qual", "quais",
    "the", "of", "to", "and", "is", "in", "it",
];

/// Marcas de próximo passo.
const PROXIMOS: &[&str] = &[
    "falta",
    "faltam",
    "próximo",
    "próxima",
    "próximos",
    "pendente",
    "pendentes",
    "depois",
    "ainda",
    "precisa",
    "precisam",
    "todo",
    "a seguir",
];

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ResumoExtrativo {
    pub objetivo: String,
    pub decisoes: Vec<String>,
    pub proximos_passos: Vec<String>,
}

fn termos(frase: &str) -> Vec<String> {
    frase
        .split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|p| p.chars().count() >= 3 && !VAZIAS.contains(&p.as_str()))
        .collect()
}

/// Quebra em frases (fim de frase ou linha), sem as curtas demais.
pub fn frases(texto: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut atual = String::new();
    let mut it = texto.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\n' {
            empurrar(&mut v, &mut atual);
            continue;
        }
        atual.push(c);
        if matches!(c, '.' | '!' | '?') && it.peek().is_none_or(|p| p.is_whitespace()) {
            empurrar(&mut v, &mut atual);
        }
    }
    empurrar(&mut v, &mut atual);
    v
}

fn empurrar(v: &mut Vec<String>, atual: &mut String) {
    let f = atual
        .trim()
        .trim_start_matches(['-', '*', '•', '#', ' '])
        .trim()
        .to_string();
    if termos(&f).len() >= 3 && !v.contains(&f) {
        v.push(f);
    }
    atual.clear();
}

/// Nota TextRank de cada frase (mesma ordem da entrada).
pub fn textrank(frases: &[String]) -> Vec<f64> {
    let n = frases.len();
    if n == 0 {
        return vec![];
    }
    let docs: Vec<Vec<String>> = frases.iter().map(|f| termos(f)).collect();
    let mut df: BTreeMap<&str, usize> = BTreeMap::new();
    for d in &docs {
        for t in d.iter().collect::<BTreeSet<_>>() {
            *df.entry(t.as_str()).or_default() += 1;
        }
    }
    let vetores: Vec<BTreeMap<&str, f64>> = docs
        .iter()
        .map(|d| {
            let mut tf: BTreeMap<&str, f64> = BTreeMap::new();
            for t in d {
                *tf.entry(t.as_str()).or_default() += 1.0;
            }
            tf.into_iter()
                .map(|(t, f)| {
                    (
                        t,
                        f * ((1.0 + n as f64) / (1.0 + df[t] as f64)).ln().max(0.0) + f * 1e-3,
                    )
                })
                .collect()
        })
        .collect();
    let norma = |v: &BTreeMap<&str, f64>| v.values().map(|x| x * x).sum::<f64>().sqrt();
    let mut peso = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in (i + 1)..n {
            let dot: f64 = vetores[i]
                .iter()
                .filter_map(|(t, a)| vetores[j].get(t).map(|b| a * b))
                .sum();
            let den = norma(&vetores[i]) * norma(&vetores[j]);
            let s = if den > 0.0 { dot / den } else { 0.0 };
            peso[i][j] = s;
            peso[j][i] = s;
        }
    }
    let saida: Vec<f64> = peso.iter().map(|l| l.iter().sum()).collect();
    let mut nota = vec![1.0 / n as f64; n];
    for _ in 0..40 {
        let ant = nota.clone();
        for i in 0..n {
            let soma: f64 = (0..n)
                .filter(|&j| saida[j] > 0.0)
                .map(|j| peso[j][i] / saida[j] * ant[j])
                .sum();
            nota[i] = 0.15 / n as f64 + 0.85 * soma;
        }
    }
    nota
}

/// As `k` melhores frases, na ordem em que apareceram.
fn melhores(frases: &[String], notas: &[f64], k: usize) -> Vec<String> {
    let mut idx: Vec<usize> = (0..frases.len()).collect();
    idx.sort_by(|&a, &b| notas[b].total_cmp(&notas[a]).then(a.cmp(&b)));
    let mut escolhidas: Vec<usize> = idx.into_iter().take(k).collect();
    escolhidas.sort_unstable();
    escolhidas.into_iter().map(|i| frases[i].clone()).collect()
}

fn texto_de(partes: &[Parte]) -> String {
    partes
        .iter()
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Resume as mensagens de uma execução.
pub fn resumir(mensagens: &[Mensagem], k: usize) -> ResumoExtrativo {
    let objetivo = mensagens
        .iter()
        .find_map(|m| match m {
            Mensagem::Usuario { partes } => Some(texto_de(partes)),
            _ => None,
        })
        .map(|t| {
            frases(&t)
                .into_iter()
                .next()
                .unwrap_or(t.trim().to_string())
        })
        .unwrap_or_default();
    let escrito: String = mensagens
        .iter()
        .filter_map(|m| match m {
            Mensagem::Assistente { partes, .. } => Some(texto_de(partes)),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n");
    let fs = frases(&escrito);
    let notas = textrank(&fs);
    let (prox, resto): (Vec<usize>, Vec<usize>) = (0..fs.len()).partition(|&i| {
        let f = fs[i].to_lowercase();
        PROXIMOS.iter().any(|p| {
            f.split(|c: char| !c.is_alphanumeric()).any(|w| w == *p)
                || (p.contains(' ') && f.contains(p))
        })
    });
    let sub = |ids: &[usize]| -> (Vec<String>, Vec<f64>) {
        (
            ids.iter().map(|&i| fs[i].clone()).collect(),
            ids.iter().map(|&i| notas[i]).collect(),
        )
    };
    let (fr, nr) = sub(&resto);
    let (fp, np) = sub(&prox);
    ResumoExtrativo {
        objetivo,
        decisoes: melhores(&fr, &nr, k),
        proximos_passos: melhores(&fp, &np, k),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn conversa() -> Vec<Mensagem> {
        vec![
            Mensagem::usuario("Migrar o cadastro de clientes para o banco novo. Sem perder dados."),
            Mensagem::Assistente {
                partes: vec![Parte::texto(
                    "Li o esquema do banco antigo de clientes. O banco novo usa chaves UUID para clientes. \
                     Decidi migrar os clientes em lotes de mil registros para o banco novo. \
                     O tempo hoje está bom.",
                )],
                chamadas: vec![],
            },
            Mensagem::Assistente {
                partes: vec![Parte::texto(
                    "A migração dos clientes em lotes terminou sem erro no banco novo.\n\
                     Falta conferir os índices do banco novo depois da migração.\n\
                     - Próximo passo: apagar a tabela temporária de clientes.",
                )],
                chamadas: vec![],
            },
        ]
    }

    #[test]
    fn resumo_tem_objetivo_decisoes_e_proximos_passos() {
        let r = resumir(&conversa(), 2);
        assert_eq!(
            r.objetivo,
            "Migrar o cadastro de clientes para o banco novo."
        );
        assert_eq!(r.decisoes.len(), 2);
        assert!(
            r.decisoes.iter().all(|d| !d.contains("tempo hoje")),
            "frase solta fica de fora: {:?}",
            r.decisoes
        );
        assert_eq!(r.proximos_passos.len(), 2, "{:?}", r.proximos_passos);
        assert!(r.proximos_passos[0].starts_with("Falta conferir"));
        assert!(r.proximos_passos[1].starts_with("Próximo passo"));
    }

    #[test]
    fn deterministico_e_vazio_nao_quebra() {
        assert_eq!(resumir(&conversa(), 3), resumir(&conversa(), 3));
        assert_eq!(resumir(&[], 3), ResumoExtrativo::default());
        assert!(textrank(&[]).is_empty());
    }
}
