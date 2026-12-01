//! Relevância a uma consulta: BM25 sobre os parágrafos (Markdown "ajustado") e pontuação
//! de links para o rastreamento "melhor primeiro".

use std::collections::HashMap;

/// Palavras em minúsculas, sem acento nas vogais comuns, com 2 letras ou mais.
pub fn palavras(t: &str) -> Vec<String> {
    t.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c if c.is_alphanumeric() => c,
            _ => ' ',
        })
        .collect::<String>()
        .split_whitespace()
        .filter(|p| p.chars().count() >= 2)
        // Plural simples: "planos" e "plano" contam como a mesma palavra.
        .map(|p| match p.strip_suffix('s') {
            Some(r) if r.chars().count() >= 3 => r.to_string(),
            _ => p.to_string(),
        })
        .collect()
}

/// Pontuação BM25 de cada documento para a consulta (k1 = 1,2; b = 0,75).
pub fn bm25(docs: &[Vec<String>], consulta: &[String]) -> Vec<f64> {
    let n = docs.len() as f64;
    if docs.is_empty() || consulta.is_empty() {
        return vec![0.0; docs.len()];
    }
    let media = docs.iter().map(Vec::len).sum::<usize>() as f64 / n;
    let mut df: HashMap<&str, f64> = HashMap::new();
    for t in consulta {
        let c = docs.iter().filter(|d| d.iter().any(|p| p == t)).count() as f64;
        df.insert(t.as_str(), c);
    }
    docs.iter()
        .map(|d| {
            let tam = d.len() as f64;
            consulta
                .iter()
                .map(|t| {
                    let f = d.iter().filter(|p| *p == t).count() as f64;
                    if f == 0.0 {
                        return 0.0;
                    }
                    let n_t = df[t.as_str()];
                    let idf = ((n - n_t + 0.5) / (n_t + 0.5) + 1.0).ln();
                    idf * f * 2.2 / (f + 1.2 * (1.0 - 0.75 + 0.75 * tam / media.max(1.0)))
                })
                .sum()
        })
        .collect()
}

/// Só os parágrafos que falam da consulta, na ordem original, até `max_chars`.
/// A lista de links do fim é mantida se algum parágrafo escolhido cita um link.
pub fn ajustado(markdown: &str, consulta: &str, max_chars: usize) -> String {
    let (corpo, links) = match markdown.rfind("\n\nLinks:\n") {
        Some(i) => (&markdown[..i], Some(&markdown[i + 2..])),
        None => (markdown, None),
    };
    let paragrafos: Vec<&str> = corpo
        .split("\n\n")
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    let q = palavras(consulta);
    let docs: Vec<Vec<String>> = paragrafos.iter().map(|p| palavras(p)).collect();
    let notas = bm25(&docs, &q);
    let melhor = notas.iter().cloned().fold(0.0_f64, f64::max);
    if melhor <= 0.0 {
        return String::new();
    }
    // Fica o que tem pelo menos um terço da melhor nota, do melhor para o pior até o limite.
    let mut ordem: Vec<usize> = (0..paragrafos.len())
        .filter(|&i| notas[i] >= melhor / 3.0)
        .collect();
    ordem.sort_by(|a, b| notas[*b].total_cmp(&notas[*a]));
    let mut escolhidos = Vec::new();
    let mut total = 0;
    for i in ordem {
        let n = paragrafos[i].len() + 2;
        if total + n > max_chars && !escolhidos.is_empty() {
            continue;
        }
        total += n;
        escolhidos.push(i);
    }
    escolhidos.sort_unstable();
    let mut s = escolhidos
        .iter()
        .map(|&i| paragrafos[i])
        .collect::<Vec<_>>()
        .join("\n\n");
    if let Some(l) = links {
        if regex::Regex::new(r"\[\d+\]")
            .map(|r| r.is_match(&s))
            .unwrap_or(false)
        {
            s.push_str("\n\n");
            s.push_str(l.trim_end());
        }
    }
    s
}

/// Quanto do texto fala da consulta (0 a 1): para cada palavra da consulta, até 3 aparições
/// contam (1/3 cada); a nota é a média. Rápida e sem modelo, serve de filtro de relevância.
pub fn cobertura(consulta: &[String], texto: &[String]) -> f64 {
    if consulta.is_empty() {
        return 0.0;
    }
    let mut conta: HashMap<&str, usize> = HashMap::new();
    for p in texto {
        *conta.entry(p.as_str()).or_default() += 1;
    }
    let mut unicas: Vec<&String> = consulta.iter().collect();
    unicas.sort();
    unicas.dedup();
    unicas
        .iter()
        .map(|q| (conta.get(q.as_str()).copied().unwrap_or(0).min(3) as f64) / 3.0)
        .sum::<f64>()
        / unicas.len() as f64
}

/// Nota de um link para a consulta: palavras da consulta no texto do link e no caminho.
pub fn nota_link(url: &str, texto: &str, consulta: &[String]) -> f64 {
    if consulta.is_empty() {
        return 0.0;
    }
    let mut p = palavras(texto);
    p.extend(palavras(url.split_once("://").map(|x| x.1).unwrap_or(url)));
    let achadas = consulta.iter().filter(|q| p.contains(q)).count() as f64;
    achadas / consulta.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bm25_prefere_o_paragrafo_da_consulta() {
        let md = "Sobre a empresa e a história.\n\n\
                  Preços dos planos: o plano básico custa 10 e o plano pro custa 30 [1].\n\n\
                  Fale conosco pelo formulário.\n\nLinks:\n[1] https://x.example/precos\n";
        let a = ajustado(md, "preço do plano", 1000);
        assert!(a.starts_with("Preços dos planos"), "{a}");
        assert!(!a.contains("história"));
        assert!(a.contains("[1] https://x.example/precos"));
        assert_eq!(ajustado(md, "inexistente", 1000), "");
    }

    #[test]
    fn palavras_sem_acento_e_nota_de_link() {
        assert_eq!(palavras("Preços, AÇÃO e é"), ["preco", "acao"]);
        let q = palavras("documentação api");
        assert!(
            nota_link("https://x/docs/api", "Documentação", &q)
                > nota_link("https://x/blog", "Blog", &q)
        );
    }
}
