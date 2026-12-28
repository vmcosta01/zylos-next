//! Mapa de uma conversa longa, sem modelo (F89.8b): poucos trechos, os mais diferentes entre si,
//! sempre com o pedido inicial e a última resposta.
//!
//! Cada passo escolhe o trecho mais longe de todos os já escolhidos. A distância é a das palavras,
//! e a palavra rara na conversa pesa mais.

use std::collections::HashMap;

use zylos_rag::raizes;

/// Quantas letras de cada mensagem o mapa mostra. Só elas são comparadas: dois trechos iguais na
/// tela nunca entram, mesmo que as mensagens sigam diferentes depois.
const TRECHO: usize = 280;
/// Mais parecido que isto com um escolhido, é repetição.
const REPETIDO: f64 = 0.8;
/// Com este tanto de palavras diferentes, um trecho vale metade do peso; "ok, pode ser" vale pouco.
const PESO_CHEIO: f64 = 8.0;

/// Uma mensagem da conversa, na ordem dela.
pub struct Fala<'a> {
    pub da_pessoa: bool,
    pub texto: &'a str,
}

/// Até `quantos` trechos, na ordem da conversa, com a posição da mensagem de cada um.
pub fn mapa(falas: &[Fala], quantos: usize) -> Vec<(usize, String)> {
    let trechos: Vec<String> = falas.iter().map(|f| comeco(f.texto)).collect();
    let vetores = vetores(&trechos);
    let mut escolhidos: Vec<usize> = Vec::new();
    let pedido = falas.iter().position(|f| f.da_pessoa);
    let resposta = falas.iter().rposition(|f| !f.da_pessoa);
    escolhidos.extend(pedido);
    escolhidos.extend(resposta);

    // A semelhança de cada trecho com o escolhido mais parecido com ele.
    let mut perto = vec![0.0_f64; trechos.len()];
    let mut comparados = 0;
    loop {
        for &e in &escolhidos[comparados..] {
            for (p, v) in perto.iter_mut().zip(&vetores) {
                *p = p.max(semelhanca(v, &vetores[e]));
            }
        }
        comparados = escolhidos.len();
        if escolhidos.len() >= quantos {
            break;
        }
        let nota = |i: &usize| {
            let palavras = vetores[*i].len() as f64;
            (1.0 - perto[*i]) * palavras / (palavras + PESO_CHEIO)
        };
        let proximo = (0..trechos.len())
            .filter(|i| !vetores[*i].is_empty() && perto[*i] < REPETIDO)
            .max_by(|a, b| nota(a).total_cmp(&nota(b)));
        match proximo {
            Some(i) => escolhidos.push(i),
            None => break,
        }
    }
    escolhidos.sort_unstable();
    escolhidos
        .into_iter()
        .map(|i| (i, trechos[i].clone()))
        .collect()
}

/// O começo da mensagem numa linha só; `…` no fim quando ela continua.
fn comeco(texto: &str) -> String {
    let linha = texto.split_whitespace().collect::<Vec<_>>().join(" ");
    match linha.char_indices().nth(TRECHO) {
        Some((fim, _)) => format!("{}…", linha[..fim].trim_end()),
        None => linha,
    }
}

/// O peso de cada palavra em cada trecho, com tamanho 1 no total. Vazio: nada a comparar.
/// Número não conta: "conferi a caixa 12" e "conferi a caixa 13" dizem o mesmo.
fn vetores(trechos: &[String]) -> Vec<HashMap<String, f64>> {
    let palavras: Vec<Vec<String>> = trechos
        .iter()
        .map(|t| {
            let mut p = raizes(t);
            p.retain(|p| p.chars().any(char::is_alphabetic));
            p
        })
        .collect();
    let mut em_quantos: HashMap<&str, usize> = HashMap::new();
    for p in &palavras {
        let mut unicas: Vec<&str> = p.iter().map(String::as_str).collect();
        unicas.sort_unstable();
        unicas.dedup();
        for u in unicas {
            *em_quantos.entry(u).or_default() += 1;
        }
    }
    let raridade = |p: &str| {
        (1.0 + trechos.len() as f64 / em_quantos.get(p).copied().unwrap_or(1) as f64).ln()
    };
    palavras
        .iter()
        .map(|p| {
            let mut v: HashMap<String, f64> = HashMap::new();
            for palavra in p {
                *v.entry(palavra.clone()).or_default() += raridade(palavra);
            }
            let tamanho = v.values().map(|x| x * x).sum::<f64>().sqrt();
            v.values_mut().for_each(|x| *x /= tamanho);
            v
        })
        .collect()
}

fn semelhanca(a: &HashMap<String, f64>, b: &HashMap<String, f64>) -> f64 {
    let (menor, maior) = if a.len() < b.len() { (a, b) } else { (b, a) };
    let iguais = menor.iter().filter_map(|(p, x)| Some(x * maior.get(p)?));
    iguais.sum()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn conversa(textos: &[String]) -> Vec<Fala<'_>> {
        let falas = textos.iter().enumerate();
        falas
            .map(|(i, t)| Fala {
                da_pessoa: i % 2 == 0,
                texto: t,
            })
            .collect()
    }

    #[test]
    fn mil_mensagens_viram_poucos_trechos_diferentes() {
        let mut textos = vec!["Ajude com a mudança do escritório para a sala nova.".to_string()];
        for i in 1..999 {
            textos.push(match i {
                300 => {
                    "O contrato de aluguel tem multa de três meses se sair antes de junho.".into()
                }
                600 => "A internet da sala nova só pode ser instalada numa quinta-feira.".into(),
                _ if i % 3 == 0 => "ok, pode ser".into(),
                _ => format!("Conferi a caixa número {i} da mudança e está tudo certo com ela."),
            });
        }
        textos.push("Mudança pronta: chaves entregues e endereço trocado.".into());
        let inicio = std::time::Instant::now();
        let m = mapa(&conversa(&textos), 8);
        assert!(inicio.elapsed().as_secs() < 2);

        let onde: Vec<usize> = m.iter().map(|(i, _)| *i).collect();
        assert!(m.len() <= 8 && onde.is_sorted(), "{onde:?}");
        for i in [0, 300, 600, 999] {
            assert!(onde.contains(&i), "falta {i}: {onde:?}");
        }
        let mut trechos: Vec<&String> = m.iter().map(|(_, t)| t).collect();
        trechos.sort();
        trechos.dedup();
        assert_eq!(trechos.len(), m.len());
    }

    #[test]
    fn mesmo_comeco_e_trecho_repetido() {
        let igual = "relatório diário do servidor principal ".repeat(20);
        let textos: Vec<String> = (0..20).map(|i| format!("{igual} {i}")).collect();
        // Só o pedido inicial e a última resposta, que entram sempre.
        assert_eq!(mapa(&conversa(&textos), 8).len(), 2);
    }

    #[test]
    fn conversa_curta_ou_vazia_nao_quebra() {
        assert!(mapa(&[], 8).is_empty());
        let so_uma = vec!["Oi".to_string()];
        assert_eq!(mapa(&conversa(&so_uma), 8), [(0, "Oi".to_string())]);
    }
}
