//! Busca por significado (fase F10 do `docs/PLANO.md`).
//!
//! - [`Embeddings`]: transforma textos em vetores. [`struct@Hash`] roda local, sem rede e sem
//!   modelo; [`Remoto`] chama `/embeddings` de qualquer serviço compatível com OpenAI
//!   (OpenAI, Ollama, LM Studio, vLLM...). [`do_ambiente`] escolhe pelo ambiente.
//! - [`pedacos`]: corta documentos em pedaços com sobreposição, guardando o título da seção.
//! - [`Indice`]: guarda pedaços e vetores em SQLite e busca de forma híbrida (BM25 +
//!   cosseno, fundidos por posição recíproca).
//! - [`formatos`]: lê Markdown, texto, HTML, DOCX e PDF.

pub mod formatos;
mod indice;

pub use indice::{Achado, Colecao, DocumentoInfo, Indice};

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};

/// Transforma textos em vetores (um por texto, todos do mesmo tamanho).
#[async_trait]
pub trait Embeddings: Send + Sync {
    /// Nome do modelo: o índice guarda e recusa misturar vetores de modelos diferentes.
    fn nome(&self) -> String;
    async fn vetores(&self, textos: &[String]) -> Result<Vec<Vec<f32>>, String>;
}

/// Palavras em minúsculas, sem acento, com 2 letras ou mais; plural simples cai.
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
        .map(|p| match p.strip_suffix('s') {
            Some(r) if r.chars().count() >= 3 => r.to_string(),
            _ => p.to_string(),
        })
        .collect()
}

fn fnv(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Palavras que quase não dizem nada (português e inglês), fora do vetor.
const VAZIAS: &[&str] = &[
    "de", "da", "do", "das", "dos", "em", "no", "na", "nos", "nas", "um", "uma", "uns", "para",
    "por", "com", "sem", "que", "se", "ao", "aos", "ou", "como", "mai", "mas", "foi", "ser",
    "esta", "este", "isso", "isto", "the", "of", "and", "to", "in", "is", "for", "on", "with",
    "as", "it", "an", "be", "or", "by", "at", "are", "this", "that",
];

/// Vetores por "feature hashing" de palavras e trigramas de letras: roda em qualquer
/// máquina, sem rede, e aproxima palavras com a mesma raiz ("contrato", "contratos",
/// "contratual"). Não entende sinônimos: para isso use um modelo ([`Remoto`]).
pub struct Hash {
    pub dimensao: usize,
}

impl Default for Hash {
    fn default() -> Self {
        Hash { dimensao: 512 }
    }
}

impl Hash {
    pub fn vetor(&self, t: &str) -> Vec<f32> {
        let mut v = vec![0f32; self.dimensao];
        let mut somar = |chave: &str, peso: f32| {
            let h = fnv(chave);
            let i = (h % self.dimensao as u64) as usize;
            let sinal = if (h >> 63) == 0 { 1.0 } else { -1.0 };
            v[i] += sinal * peso;
        };
        for p in palavras(t)
            .into_iter()
            .filter(|p| !VAZIAS.contains(&p.as_str()))
        {
            somar(&format!("p:{p}"), 1.0);
            let letras: Vec<char> = format!("<{p}>").chars().collect();
            for w in letras.windows(3) {
                somar(&w.iter().collect::<String>(), 0.35);
            }
        }
        normalizar(&mut v);
        v
    }
}

#[async_trait]
impl Embeddings for Hash {
    fn nome(&self) -> String {
        format!("hash-{}", self.dimensao)
    }

    async fn vetores(&self, textos: &[String]) -> Result<Vec<Vec<f32>>, String> {
        Ok(textos.iter().map(|t| self.vetor(t)).collect())
    }
}

/// Deixa o vetor com tamanho 1 (o cosseno vira produto escalar).
pub fn normalizar(v: &mut [f32]) {
    let n = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if n > 0.0 {
        v.iter_mut().for_each(|x| *x /= n);
    }
}

pub fn cosseno(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() {
        return 0.0;
    }
    let (mut ab, mut aa, mut bb) = (0f32, 0f32, 0f32);
    for (x, y) in a.iter().zip(b) {
        ab += x * y;
        aa += x * x;
        bb += y * y;
    }
    if aa == 0.0 || bb == 0.0 {
        0.0
    } else {
        ab / (aa.sqrt() * bb.sqrt())
    }
}

/// `POST <base>/embeddings` no formato da OpenAI.
pub struct Remoto {
    pub cliente: reqwest::Client,
    /// Ex.: `https://api.openai.com/v1` ou `http://localhost:11434/v1` (Ollama).
    pub base: String,
    pub modelo: String,
    pub chave: Option<String>,
    /// Textos por chamada.
    pub lote: usize,
}

#[async_trait]
impl Embeddings for Remoto {
    fn nome(&self) -> String {
        self.modelo.clone()
    }

    async fn vetores(&self, textos: &[String]) -> Result<Vec<Vec<f32>>, String> {
        let mut out = Vec::with_capacity(textos.len());
        for lote in textos.chunks(self.lote.max(1)) {
            let url = format!("{}/embeddings", self.base.trim_end_matches('/'));
            let mut r = self
                .cliente
                .post(&url)
                .json(&json!({"model": self.modelo, "input": lote}));
            if let Some(c) = &self.chave {
                r = r.bearer_auth(c);
            }
            let resp = r.send().await.map_err(|e| format!("embeddings: {e}"))?;
            let status = resp.status();
            let v: Value = resp.json().await.map_err(|e| format!("embeddings: {e}"))?;
            if !status.is_success() {
                let m = v["error"]["message"].as_str().unwrap_or("erro").to_string();
                return Err(format!("embeddings: HTTP {status}: {m}"));
            }
            let mut dados: Vec<(usize, Vec<f32>)> = v["data"]
                .as_array()
                .ok_or("embeddings: resposta sem data")?
                .iter()
                .enumerate()
                .map(|(i, d)| {
                    let idx = d["index"].as_u64().map(|x| x as usize).unwrap_or(i);
                    let mut e: Vec<f32> = d["embedding"]
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .filter_map(Value::as_f64)
                                .map(|x| x as f32)
                                .collect()
                        })
                        .unwrap_or_default();
                    normalizar(&mut e);
                    (idx, e)
                })
                .collect();
            if dados.len() != lote.len() {
                return Err(format!(
                    "embeddings: pedi {} vetores e vieram {}",
                    lote.len(),
                    dados.len()
                ));
            }
            dados.sort_by_key(|x| x.0);
            out.extend(dados.into_iter().map(|x| x.1));
        }
        Ok(out)
    }
}

/// O embedder do ambiente:
/// - `ZYLOS_EMBEDDINGS_URL` + `ZYLOS_EMBEDDINGS_MODELO` (e `ZYLOS_EMBEDDINGS_CHAVE` se o
///   serviço pedir) → [`Remoto`];
/// - senão → [`struct@Hash`] (local).
pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Arc<dyn Embeddings> {
    let v = |k: &str| ambiente(k).filter(|s| !s.trim().is_empty());
    match (v("ZYLOS_EMBEDDINGS_URL"), v("ZYLOS_EMBEDDINGS_MODELO")) {
        (Some(base), Some(modelo)) => Arc::new(Remoto {
            cliente: reqwest::Client::new(),
            base,
            modelo,
            chave: v("ZYLOS_EMBEDDINGS_CHAVE"),
            lote: 64,
        }),
        _ => Arc::new(Hash::default()),
    }
}

/// Um pedaço de documento.
#[derive(Debug, Clone, PartialEq)]
pub struct Pedaco {
    pub posicao: usize,
    /// Título da seção (do Markdown) em que o pedaço está.
    pub secao: String,
    pub texto: String,
}

/// Corta um parágrafo longo em partes de até `max` caracteres, preferindo o fim de
/// uma frase e, senão, o de uma palavra.
fn partir(p: &str, max: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut resto: &str = p;
    while resto.chars().count() > max {
        let corte_bytes = resto
            .char_indices()
            .nth(max)
            .map(|x| x.0)
            .unwrap_or(resto.len());
        let janela = &resto[..corte_bytes];
        let fim = janela
            .rfind(['.', '!', '?', '\n'])
            .filter(|i| *i > corte_bytes / 3)
            .map(|i| i + 1)
            .or_else(|| janela.rfind(' ').filter(|i| *i > 0))
            .unwrap_or(corte_bytes);
        out.push(resto[..fim].trim().to_string());
        resto = resto[fim..].trim_start();
    }
    if !resto.trim().is_empty() {
        out.push(resto.trim().to_string());
    }
    out
}

/// O fim de `t` com até `n` caracteres, começando numa palavra inteira.
fn cauda(t: &str, n: usize) -> String {
    let c: Vec<char> = t.chars().collect();
    if n == 0 || c.is_empty() {
        return String::new();
    }
    let ini = c.len().saturating_sub(n);
    let s: String = c[ini..].iter().collect();
    if ini == 0 {
        return s;
    }
    match s.find(char::is_whitespace) {
        Some(i) => s[i..].trim_start().to_string(),
        None => s,
    }
}

/// Corta em pedaços de até `tamanho` caracteres, juntando parágrafos da mesma seção e
/// repetindo o fim do pedaço anterior (`sobreposicao`) no começo do próximo. Títulos `#`
/// viram a seção dos pedaços que vêm depois.
pub fn pedacos(texto: &str, tamanho: usize, sobreposicao: usize) -> Vec<Pedaco> {
    let tamanho = tamanho.max(100);
    let sobreposicao = sobreposicao.min(tamanho / 3);
    // (seção, parte) na ordem do texto.
    let mut partes: Vec<(String, String)> = Vec::new();
    let mut secao = String::new();
    for bloco in texto.split("\n\n") {
        let b = bloco.trim();
        if b.is_empty() {
            continue;
        }
        if let Some(t) = b.lines().next().filter(|l| l.starts_with('#')) {
            secao = t.trim_start_matches('#').trim().to_string();
        }
        for x in partir(b, tamanho - sobreposicao - 2) {
            partes.push((secao.clone(), x));
        }
    }
    let mut out: Vec<Pedaco> = Vec::new();
    let mut atual = String::new();
    let mut sec_atual = String::new();
    for (sec, parte) in partes {
        let muda = sec != sec_atual;
        let cabe = atual.chars().count() + 2 + parte.chars().count() <= tamanho;
        if !atual.is_empty() && (muda || !cabe) {
            out.push(Pedaco {
                posicao: out.len(),
                secao: sec_atual.clone(),
                texto: atual.clone(),
            });
            atual = if muda {
                String::new()
            } else {
                cauda(&atual, sobreposicao)
            };
        }
        if !atual.is_empty() {
            atual.push_str("\n\n");
        }
        atual.push_str(&parte);
        sec_atual = sec;
    }
    if !atual.trim().is_empty() {
        out.push(Pedaco {
            posicao: out.len(),
            secao: sec_atual,
            texto: atual,
        });
    }
    out
}

/// Pontuação BM25 de cada documento para a consulta (k1 = 1,2; b = 0,75).
pub fn bm25(docs: &[Vec<String>], consulta: &[String]) -> Vec<f64> {
    let n = docs.len() as f64;
    if docs.is_empty() || consulta.is_empty() {
        return vec![0.0; docs.len()];
    }
    let media = docs.iter().map(Vec::len).sum::<usize>() as f64 / n;
    let df: Vec<f64> = consulta
        .iter()
        .map(|t| docs.iter().filter(|d| d.contains(t)).count() as f64)
        .collect();
    docs.iter()
        .map(|d| {
            let tam = d.len() as f64;
            consulta
                .iter()
                .zip(&df)
                .map(|(t, n_t)| {
                    let f = d.iter().filter(|p| *p == t).count() as f64;
                    if f == 0.0 {
                        return 0.0;
                    }
                    let idf = ((n - n_t + 0.5) / (n_t + 0.5) + 1.0).ln();
                    idf * f * 2.2 / (f + 1.2 * (0.25 + 0.75 * tam / media.max(1.0)))
                })
                .sum()
        })
        .collect()
}

/// Fusão por posição recíproca: cada lista dá `1 / (k + posição)` a cada item.
pub fn rrf(listas: &[Vec<usize>], k: f64) -> Vec<(usize, f64)> {
    let mut m: std::collections::HashMap<usize, f64> = Default::default();
    for l in listas {
        for (pos, i) in l.iter().enumerate() {
            *m.entry(*i).or_default() += 1.0 / (k + pos as f64 + 1.0);
        }
    }
    let mut v: Vec<(usize, f64)> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

/// Acerto nos `k` primeiros: a fração de perguntas cujo documento esperado aparece.
pub fn acerto_em_k(resultados: &[(String, Vec<String>)], k: usize) -> f64 {
    if resultados.is_empty() {
        return 0.0;
    }
    let ok = resultados
        .iter()
        .filter(|(esperado, achados)| achados.iter().take(k).any(|a| a == esperado))
        .count();
    ok as f64 / resultados.len() as f64
}

pub(crate) fn agora() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_aproxima_mesma_raiz() {
        let h = Hash::default();
        let a = h.vetor("contrato de aluguel");
        let b = h.vetor("contratos de aluguéis");
        let c = h.vetor("receita de bolo de chocolate");
        assert!(cosseno(&a, &b) > 0.6, "{}", cosseno(&a, &b));
        assert!(cosseno(&a, &c) < 0.3, "{}", cosseno(&a, &c));
        assert!((cosseno(&a, &a) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn pedacos_com_secao_e_sobreposicao() {
        let md = format!(
            "# Instalação\n\nBaixe o binário.\n\n{}\n\n# Uso\n\nRode zylos.",
            "Uma frase comprida sobre a configuração. ".repeat(20)
        );
        let p = pedacos(&md, 300, 60);
        assert!(p.len() >= 3, "{p:#?}");
        assert_eq!(p[0].secao, "Instalação");
        assert!(
            p.iter().all(|x| x.texto.chars().count() <= 300 + 2),
            "{p:#?}"
        );
        let ultimo = p.last().unwrap();
        assert_eq!(ultimo.secao, "Uso");
        assert!(ultimo.texto.contains("Rode zylos"));
        // A sobreposição repete o fim do anterior no começo do próximo.
        let fim1: String = p[1]
            .texto
            .chars()
            .rev()
            .take(20)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        assert!(
            p[2].texto.contains(fim1.trim()) || p[2].secao != p[1].secao,
            "{p:#?}"
        );
        assert!(pedacos("", 300, 50).is_empty());
    }

    #[test]
    fn rrf_e_acerto() {
        let f = rrf(&[vec![1, 2, 3], vec![3, 1]], 60.0);
        assert_eq!(f[0].0, 1);
        assert_eq!(f[1].0, 3);
        let r = vec![
            ("a".to_string(), vec!["x".to_string(), "a".to_string()]),
            ("b".to_string(), vec!["x".to_string()]),
        ];
        assert_eq!(acerto_em_k(&r, 5), 0.5);
        assert_eq!(acerto_em_k(&r, 1), 0.0);
    }
}
