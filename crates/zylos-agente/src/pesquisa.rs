//! Pesquisa profunda (F25.1d): a conferência das citações do relatório final.
//!
//! Com `[pesquisa] min_fontes` no `bot.toml`, o laço só aceita a resposta final quando ela cita
//! fontes de verdade: cada `[n]` do texto tem a linha `[n] título — URL` na lista do fim, e
//! cada URL da lista foi lida com `web.ler` nesta execução ou num subagente. Senão, o relatório
//! volta ao modelo com o que falta (até `max_rodadas`). Uma URL inventada pelo modelo não passa.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

/// Quantas vezes o relatório volta ao modelo, se o bot não disser.
pub const RODADAS_PADRAO: u32 = 2;
/// Teto de `max_rodadas`.
pub const MAX_RODADAS: u32 = 5;

/// Resultado da conferência, guardado na execução (`citacoes`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conferencia {
    /// Fontes distintas listadas, citadas no texto e lidas.
    pub fontes_validas: usize,
    pub minimo: u32,
    /// Entradas na lista de fontes.
    pub listadas: usize,
    /// `[n]` citados no texto sem entrada na lista.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sem_entrada: Vec<u32>,
    /// URLs da lista que ninguém leu nesta execução.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nao_lidas: Vec<String>,
    /// Entradas da lista nunca citadas no texto (não contam como fonte).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nao_citadas: Vec<u32>,
    /// Quantas vezes o relatório voltou ao modelo.
    #[serde(default)]
    pub rodadas: u32,
    pub ok: bool,
}

/// URL comparável: sem esquema, fragmento, `www.` nem barra final; host em minúsculas.
pub fn normalizar(url: &str) -> Option<String> {
    let u = reqwest::Url::parse(url.trim()).ok()?;
    if !matches!(u.scheme(), "http" | "https") {
        return None;
    }
    let host = u.host_str()?.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    let porta = u.port().map(|p| format!(":{p}")).unwrap_or_default();
    let caminho = u.path().trim_end_matches('/');
    let consulta = u.query().map(|q| format!("?{q}")).unwrap_or_default();
    Some(format!("{host}{porta}{caminho}{consulta}"))
}

static URL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"https?://[^\s<>()\[\]"'`]+"#).expect("regex"));
/// `[1]`, `[^1]:`, `1.` ou `- [1]` no começo da linha.
static ENTRADA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:[-*]\s*)?\[\^?(\d{1,4})\]:?|^\s*(\d{1,4})[.)]\s").expect("regex")
});
/// `[1]`, `[1, 2]`, `[1-3]`, `[^4]`.
static CITACAO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[\^?(\d{1,4}(?:\s*[,–-]\s*\d{1,4})*)\]").expect("regex"));
static TITULO_FONTES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^\s*(?:#{1,6}\s*|\*\*)?(fontes|refer[êe]ncias|sources|references|bibliografia)\b",
    )
    .expect("regex")
});

fn url_da_linha(l: &str) -> Option<String> {
    URL.find(l).map(|m| {
        m.as_str()
            .trim_end_matches(['.', ',', ';', ':', '!', '?', '*', '_'])
            .to_string()
    })
}

/// Lista de números de uma citação (`1, 3-5` → 1, 3, 4, 5), com teto para não explodir.
fn numeros(s: &str) -> Vec<u32> {
    let mut v = Vec::new();
    for parte in s.split(',') {
        let parte = parte.trim();
        let mut lados = parte.split(['-', '–']).map(|x| x.trim().parse::<u32>());
        match (lados.next(), lados.next()) {
            (Some(Ok(a)), Some(Ok(b))) if b >= a && b - a < 50 => v.extend(a..=b),
            (Some(Ok(a)), None) => v.push(a),
            _ => {}
        }
    }
    v
}

/// Confere `texto` contra as URLs lidas (já normalizadas por [`normalizar`]).
pub fn conferir(texto: &str, lidas: &BTreeSet<String>, minimo: u32) -> Conferencia {
    let mut lista: BTreeMap<u32, String> = BTreeMap::new();
    let mut citadas: BTreeSet<u32> = BTreeSet::new();
    let mut na_secao = false;
    for linha in texto.lines() {
        if TITULO_FONTES.is_match(linha) {
            na_secao = true;
            continue;
        }
        if let Some(c) = ENTRADA.captures(linha) {
            // `1.` só é entrada dentro da seção de fontes (fora dela é lista comum).
            let n = c
                .get(1)
                .or_else(|| c.get(2).filter(|_| na_secao))
                .and_then(|m| m.as_str().parse::<u32>().ok());
            if let (Some(n), Some(u)) = (n, url_da_linha(linha)) {
                lista.entry(n).or_insert(u);
                // Uma citação no resto da linha da entrada não conta.
                continue;
            }
        }
        for c in CITACAO.captures_iter(linha) {
            citadas.extend(numeros(&c[1]));
        }
    }
    let sem_entrada: Vec<u32> = citadas
        .iter()
        .filter(|n| !lista.contains_key(n))
        .copied()
        .collect();
    let nao_citadas: Vec<u32> = lista
        .keys()
        .filter(|n| !citadas.contains(n))
        .copied()
        .collect();
    let mut nao_lidas = Vec::new();
    let mut validas = BTreeSet::new();
    for (n, u) in &lista {
        match normalizar(u) {
            Some(k) if lidas.contains(&k) => {
                if citadas.contains(n) {
                    validas.insert(k);
                }
            }
            _ => {
                if !nao_lidas.contains(u) {
                    nao_lidas.push(u.clone());
                }
            }
        }
    }
    let fontes_validas = validas.len();
    Conferencia {
        fontes_validas,
        minimo,
        listadas: lista.len(),
        ok: sem_entrada.is_empty() && nao_lidas.is_empty() && fontes_validas >= minimo as usize,
        sem_entrada,
        nao_lidas,
        nao_citadas,
        rodadas: 0,
    }
}

impl Conferencia {
    /// O pedido que volta ao modelo quando a conferência falha.
    pub fn pedido(&self, rodada: u32, max: u32) -> String {
        let mut s = format!(
            "Conferi as citações do relatório (rodada {rodada} de {max}) e ele ainda não pode ser \
             entregue:\n"
        );
        if self.fontes_validas < self.minimo as usize {
            s.push_str(&format!(
                "- Só {} fonte(s) válida(s); o mínimo é {}. Fonte válida é uma URL que você (ou um \
                 subagente) leu com web.ler, citada no texto como [n] e listada no fim como \
                 `[n] título — URL`.\n",
                self.fontes_validas, self.minimo
            ));
        }
        if !self.sem_entrada.is_empty() {
            let l: Vec<String> = self.sem_entrada.iter().map(|n| format!("[{n}]")).collect();
            s.push_str(&format!(
                "- Citações sem entrada na lista de fontes: {}.\n",
                l.join(", ")
            ));
        }
        if !self.nao_lidas.is_empty() {
            let l: Vec<&str> = self.nao_lidas.iter().take(10).map(String::as_str).collect();
            s.push_str(&format!(
                "- Fontes listadas que ninguém leu nesta pesquisa (leia com web.ler ou tire): {}.\n",
                l.join(", ")
            ));
        }
        s.push_str("Corrija e entregue o relatório inteiro de novo.");
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lidas(v: &[&str]) -> BTreeSet<String> {
        v.iter().filter_map(|u| normalizar(u)).collect()
    }

    #[test]
    fn normaliza_variacoes_da_mesma_url() {
        let a = normalizar("https://www.Exemplo.com/a/b/#sec").unwrap();
        assert_eq!(a, "exemplo.com/a/b");
        assert_eq!(normalizar("http://exemplo.com/a/b").unwrap(), a);
        assert_eq!(normalizar("ftp://x.com/a"), None);
        assert_eq!(
            normalizar("http://x.com:8080/?q=1").unwrap(),
            "x.com:8080?q=1"
        );
    }

    #[test]
    fn relatorio_certo_passa() {
        let t = "# Relatório\n\nO Rust 2.0 saiu [1]. Ele é rápido [2, 3].\n\n## Fontes\n\n\
                 [1] Notas — https://rust.org/notas\n[2] Bench — https://b.com/x.\n\
                 3. Outro — <https://c.com/y>\n";
        let c = conferir(
            t,
            &lidas(&[
                "https://rust.org/notas/",
                "https://b.com/x",
                "https://c.com/y",
            ]),
            3,
        );
        assert!(c.ok, "{c:?}");
        assert_eq!(c.fontes_validas, 3);
        assert_eq!(c.listadas, 3);
    }

    #[test]
    fn url_inventada_citacao_solta_e_poucas_fontes_falham() {
        let t = "Fato [1]. Outro fato [2]. Mais um [4].\n\nFontes:\n\
                 [1] A — https://a.com/1\n[2] Inventada — https://naoexiste.com/x\n\
                 [3] Nunca citada — https://c.com/3\n";
        let c = conferir(t, &lidas(&["https://a.com/1", "https://c.com/3"]), 2);
        assert!(!c.ok);
        assert_eq!(c.fontes_validas, 1, "a [3] foi lida mas não citada");
        assert_eq!(c.sem_entrada, vec![4]);
        assert_eq!(c.nao_lidas, vec!["https://naoexiste.com/x".to_string()]);
        assert_eq!(c.nao_citadas, vec![3]);
        let p = c.pedido(1, 2);
        assert!(
            p.contains("[4]") && p.contains("naoexiste.com") && p.contains("mínimo é 2"),
            "{p}"
        );
    }

    #[test]
    fn faixas_e_notas_de_rodape() {
        let t = "Visto em [1-3] e [^4].\n\n[^4]: Nota — https://d.com\n\
                 - [1] https://a.com\n- [2] https://b.com\n- [3] https://c.com\n";
        let c = conferir(
            t,
            &lidas(&[
                "https://a.com",
                "https://b.com",
                "https://c.com",
                "https://d.com",
            ]),
            4,
        );
        assert!(c.ok, "{c:?}");
        // Lista numerada fora da seção de fontes não vira entrada.
        let t = "Passos:\n1. veja https://a.com\n\nTexto [1].";
        let c = conferir(t, &lidas(&["https://a.com"]), 1);
        assert_eq!(c.sem_entrada, vec![1]);
    }
}
