//! Busca por significado (fase F10 do `docs/PLANO.md`).
//!
//! - [`Embeddings`]: transforma textos em vetores. [`struct@Hash`] roda local, sem rede e sem
//!   modelo; [`Remoto`] chama `/embeddings` de qualquer serviço compatível com OpenAI
//!   (OpenAI, Ollama, LM Studio, vLLM...). [`do_ambiente`] escolhe pelo ambiente.
//! - [`pedacos`]: corta documentos em pedaços com sobreposição, guardando o título da seção.
//! - [`Indice`]: guarda pedaços e vetores em SQLite e busca de forma híbrida (BM25 +
//!   cosseno, fundidos por posição recíproca).
//! - [`formatos`]: lê Markdown, texto, HTML, DOCX e PDF.

#[cfg(feature = "local")]
pub mod cache_modelos;
pub mod codigo;
pub mod contexto;
pub mod corte;
pub mod descrever;
#[cfg(feature = "local")]
pub mod embeddings_onnx;
pub mod enxugar;
#[cfg(feature = "local")]
pub mod fala;
pub mod formatos;
mod indice;
pub mod marcar;
mod modal;
#[cfg(feature = "local")]
mod nucleos_tract;
pub mod pdf_grade;
pub mod pdf_pagina;
pub mod pdf_tabela;
pub mod pdf_xml;
pub mod por_modelo;
pub mod regras;
pub mod semantico;
pub mod tabela;
pub mod ver;
#[cfg(feature = "local")]
pub mod voz;

pub use indice::{
    nome_ok, Achado, Colecao, DocumentoInfo, Indice, OpcoesBusca, Reindexacao, Variante,
};

pub use modal::Modalidade;

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};

/// Partes vizinhas de uma seção, para [`Embeddings::vetores_tardios`].
#[derive(Debug, Clone)]
pub struct SecaoTardia {
    /// Nome do documento e da seção, lidos antes das partes.
    pub prefixo: String,
    pub partes: Vec<String>,
}

/// Um vetor por parte de cada seção, ou `None` se o modelo não sabe fazer.
pub type VetoresTardios = Result<Option<Vec<Vec<Vec<f32>>>>, String>;

/// Transforma textos em vetores (um por texto, todos do mesmo tamanho).
#[async_trait]
pub trait Embeddings: Send + Sync {
    /// Nome do modelo: o índice guarda e recusa misturar vetores de modelos diferentes.
    fn nome(&self) -> String;
    /// Vetores de trechos (o que se guarda no índice).
    async fn vetores(&self, textos: &[String]) -> Result<Vec<Vec<f32>>, String>;
    /// Vetores de consultas. Modelos como o e5 tratam pergunta e trecho de jeitos
    /// diferentes (prefixos `query:`/`passage:`); os outros usam [`Embeddings::vetores`].
    async fn vetores_consulta(&self, textos: &[String]) -> Result<Vec<Vec<f32>>, String> {
        self.vetores(textos).await
    }
    /// Vetores de partes vizinhas lidas juntas (F74.8, "late chunking"): cada parte sai com o
    /// contexto da seção. `None` = este modelo não dá vetor por token.
    async fn vetores_tardios(&self, _: &[SecaoTardia]) -> VetoresTardios {
        Ok(None)
    }
    /// Similaridade (cosseno) a partir da qual dois textos "falam da mesma coisa" para
    /// este modelo. Cada modelo tem a sua escala: o e5 dá 0,75 a textos sem relação.
    fn limiar(&self) -> f32 {
        0.45
    }
    /// Se o texto sai desta máquina para virar vetor.
    fn de_fora(&self) -> bool {
        false
    }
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

/// Raízes das palavras para a busca por palavras (F22.3): "cancelamento", "cancelar" e
/// "cancelado" viram a mesma raiz. Usa o stemmer Snowball do português; palavras em
/// inglês passam pelo mesmo corte dos dois lados (consulta e texto), então ainda casam.
pub fn raizes(t: &str) -> Vec<String> {
    use rust_stemmers::{Algorithm, Stemmer};
    thread_local! {
        static PT: Stemmer = Stemmer::create(Algorithm::Portuguese);
    }
    PT.with(|pt| {
        palavras(t)
            .into_iter()
            .filter(|p| !VAZIAS.contains(&p.as_str()))
            .map(|p| pt.stem(&p).into_owned())
            .filter(|p| p.chars().count() >= 2)
            .collect()
    })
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
pub(crate) const VAZIAS: &[&str] = &[
    "de", "da", "do", "das", "dos", "em", "no", "na", "nos", "nas", "um", "uma", "uns", "para",
    "por", "com", "sem", "que", "se", "ao", "aos", "ou", "como", "mai", "mas", "foi", "ser",
    "esta", "este", "isso", "isto", "the", "of", "and", "to", "in", "is", "for", "on", "with",
    "as", "it", "an", "be", "or", "by", "at", "are", "this", "that",
];

/// `true` para palavras que quase não dizem nada ("de", "the"...), já normalizadas
/// (minúsculas, sem acento).
pub fn vazia(palavra: &str) -> bool {
    VAZIAS.contains(&palavra)
}

/// Reordena candidatos lendo a pergunta e o trecho juntos (cross-encoder). Nota maior =
/// mais relevante; a escala depende do modelo.
#[async_trait]
pub trait Reordenar: Send + Sync {
    fn nome(&self) -> String;
    async fn notas(&self, consulta: &str, textos: &[String]) -> Result<Vec<f32>, String>;
}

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

    fn de_fora(&self) -> bool {
        true
    }

    async fn vetores(&self, textos: &[String]) -> Result<Vec<Vec<f32>>, String> {
        let mut out = Vec::with_capacity(textos.len());
        for lote in textos.chunks(self.lote.max(1)) {
            let url = format!("{}/embeddings", self.base.trim_end_matches('/'));
            let corpo = serde_json::to_vec(&json!({"model": self.modelo, "input": lote}))
                .map_err(|e| format!("embeddings: serializar: {e}"))?;
            let destino = zylos_egress::recibo::Destino::de_url(
                zylos_egress::recibo::TipoDestino::ProvedorIa,
                &url,
            );
            zylos_egress::recibo::registrar(
                &destino,
                &corpo,
                zylos_egress::recibo::Consentimento::Configuracao {
                    chave: "provedor:embeddings".into(),
                },
            )
            .map_err(|b| format!("saída bloqueada antes do envio: {b:?}"))?;
            let mut r = self
                .cliente
                .post(&url)
                .header("content-type", "application/json")
                .body(corpo);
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
/// - `ZYLOS_EMBEDDINGS=hash` → [`struct@Hash`];
/// - `ZYLOS_EMBEDDINGS=local` → o modelo local (`multilingual-e5-large`, ou o de
///   `ZYLOS_MODELO_EMBEDDINGS=e5-small`), baixado no primeiro uso se faltar;
/// - sem `ZYLOS_EMBEDDINGS` (ou `auto`) → o modelo local se ele já estiver na pasta de
///   modelos (`zylos modelos baixar`, ou o gateway baixa em segundo plano na primeira vez);
///   senão [`struct@Hash`]. Coleções indexadas com um modelo são refeitas sozinhas quando
///   o modelo muda.
pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Arc<dyn Embeddings> {
    let v = |k: &str| ambiente(k).filter(|s| !s.trim().is_empty());
    if let (Some(base), Some(modelo)) = (v("ZYLOS_EMBEDDINGS_URL"), v("ZYLOS_EMBEDDINGS_MODELO")) {
        return Arc::new(Remoto {
            cliente: reqwest::Client::new(),
            base,
            modelo,
            chave: v("ZYLOS_EMBEDDINGS_CHAVE"),
            lote: 64,
        });
    }
    let escolha = v("ZYLOS_EMBEDDINGS")
        .map(|s| s.trim().to_lowercase())
        .unwrap_or_else(|| "auto".into());
    #[cfg(feature = "local")]
    {
        let pasta = embeddings_onnx::pasta_modelos(ambiente);
        let espec = embeddings_onnx::especificacao_do_ambiente(ambiente);
        let url = espelho(ambiente, espec.id);
        match escolha.as_str() {
            "hash" => {}
            "local" | "onnx" | "e5" => {
                return embeddings_onnx::Local::compartilhado(espec, &pasta, true, url);
            }
            _ => {
                let l = embeddings_onnx::Local::compartilhado(espec, &pasta, false, url);
                if l.presente() {
                    return l;
                }
                tracing::info!(
                    pasta = %l.pasta().display(),
                    "modelo de embeddings local ausente; usando hashing até ele ser baixado"
                );
            }
        }
    }
    #[cfg(not(feature = "local"))]
    let _ = escolha;
    Arc::new(Hash::default())
}

/// Como [`do_ambiente`], mas sempre nesta máquina: para o que não pode ir a um serviço de fora
/// nem como vetor (o caderno, F89.6).
pub fn desta_maquina(ambiente: &dyn Fn(&str) -> Option<String>) -> Arc<dyn Embeddings> {
    do_ambiente(&|nome| ambiente(nome).filter(|_| nome != "ZYLOS_EMBEDDINGS_URL"))
}

/// O contador de tokens do modelo de busca do ambiente (F74.1): o tokenizador do modelo quando
/// ele está na pasta de modelos; senão a conta aproximada por caracteres, com aviso no log.
pub fn contador_do_ambiente(
    ambiente: &dyn Fn(&str) -> Option<String>,
) -> Arc<dyn zylos_tokens::Contador> {
    #[cfg(feature = "local")]
    {
        let e = embeddings_onnx::especificacao_do_ambiente(ambiente);
        let arquivo = embeddings_onnx::pasta_modelos(ambiente)
            .join(e.id)
            .join(e.tokenizador.nome);
        if arquivo.is_file() {
            match zylos_tokens::Tokenizador::abrir(&arquivo) {
                Ok(t) => return Arc::new(t),
                Err(e) => tracing::warn!("{e}; contando tokens por caracteres"),
            }
        }
    }
    #[cfg(not(feature = "local"))]
    let _ = ambiente;
    Arc::new(zylos_tokens::Aproximado)
}

/// `ZYLOS_MODELOS_URL/<id>`: um espelho com uma pasta por modelo.
#[cfg(feature = "local")]
fn espelho(ambiente: &dyn Fn(&str) -> Option<String>, id: &str) -> Option<String> {
    ambiente("ZYLOS_MODELOS_URL")
        .filter(|s| !s.trim().is_empty())
        .map(|u| format!("{}/{id}", u.trim().trim_end_matches('/')))
}

/// `ZYLOS_REORDENADOR=nenhum` (ou `0`) desliga o reordenador.
#[cfg(feature = "local")]
fn reordenador_desligado(ambiente: &dyn Fn(&str) -> Option<String>) -> bool {
    matches!(
        ambiente("ZYLOS_REORDENADOR")
            .map(|v| v.trim().to_lowercase())
            .as_deref(),
        Some("nenhum" | "0" | "nao" | "não" | "off" | "desligado")
    )
}

/// O reordenador local do ambiente (F22.3): o [`embeddings_onnx::JINA_V2`] quando está na
/// pasta de modelos (ou com `ZYLOS_EMBEDDINGS=local`, baixado no primeiro uso). Sem ele
/// a busca fica só na fusão de palavras e vetor.
pub fn reordenador_do_ambiente(
    ambiente: &dyn Fn(&str) -> Option<String>,
) -> Option<Arc<dyn Reordenar>> {
    #[cfg(feature = "local")]
    {
        if reordenador_desligado(ambiente) {
            return None;
        }
        let escolha = ambiente("ZYLOS_EMBEDDINGS")
            .map(|s| s.trim().to_lowercase())
            .unwrap_or_default();
        if escolha == "hash" {
            return None;
        }
        let e = embeddings_onnx::JINA_V2;
        let baixa = matches!(escolha.as_str(), "local" | "onnx" | "e5");
        let r = embeddings_onnx::Reordenador::compartilhado(
            e,
            &embeddings_onnx::pasta_modelos(ambiente),
            baixa,
            espelho(ambiente, e.id),
        );
        if baixa || r.presente() {
            return Some(r);
        }
        None
    }
    #[cfg(not(feature = "local"))]
    {
        let _ = ambiente;
        None
    }
}

/// O que o modelo local do ambiente precisa: os embeddings e, se não estiver desligado,
/// o reordenador.
#[cfg(feature = "local")]
pub fn modelos_locais(
    ambiente: &dyn Fn(&str) -> Option<String>,
) -> (embeddings_onnx::Local, Option<embeddings_onnx::Reordenador>) {
    let pasta = embeddings_onnx::pasta_modelos(ambiente);
    let e = embeddings_onnx::especificacao_do_ambiente(ambiente);
    let l = embeddings_onnx::Local::com(e, &pasta, true, espelho(ambiente, e.id));
    let r = (!reordenador_desligado(ambiente)).then(|| {
        let e = embeddings_onnx::JINA_V2;
        embeddings_onnx::Reordenador::com(e, &pasta, true, espelho(ambiente, e.id))
    });
    (l, r)
}

/// Baixa o modelo local (e o reordenador) para a pasta de modelos do ambiente (o que
/// `zylos modelos baixar` e o gateway fazem). Devolve a pasta de cada um.
#[cfg(feature = "local")]
pub async fn baixar_modelo_local(
    ambiente: &(dyn Fn(&str) -> Option<String> + Sync),
) -> Result<Vec<std::path::PathBuf>, String> {
    let (l, r) = modelos_locais(ambiente);
    l.garantir().await?;
    let mut pastas = vec![l.pasta().to_path_buf()];
    if let Some(r) = r {
        r.garantir().await?;
        pastas.push(r.pasta().to_path_buf());
    }
    Ok(pastas)
}

/// Um pedaço de documento.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Pedaco {
    pub posicao: usize,
    /// Caminho de títulos (do Markdown) em que o pedaço está: `"Instalação > Windows"`.
    pub secao: String,
    pub texto: String,
    /// Página (começando em 1) quando o texto veio de um PDF (páginas separadas por `\x0c`).
    pub pagina: Option<usize>,
    /// Texto dos vizinhos que entra no vetor e na busca, mas não no texto mostrado (F74.6).
    pub contexto: String,
    /// Figura, tabela ou equação ganham um pedaço só delas (34.7).
    pub modalidade: Modalidade,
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
            .rmatch_indices(['.', '!', '?', '\n'])
            .map(|(i, _)| i + 1)
            // O ponto de `R$ 1.480,00` ou do número do processo não termina frase.
            .find(|f| janela[..*f].ends_with('\n') || resto[*f..].starts_with(char::is_whitespace))
            .filter(|f| *f > corte_bytes / 3)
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

/// O nível e o texto de um título Markdown (`## Uso` → `(2, "Uso")`).
fn titulo(linha: &str) -> Option<(usize, String)> {
    let l = linha.trim_start();
    let n = l.chars().take_while(|c| *c == '#').count();
    if !(1..=6).contains(&n) {
        return None;
    }
    let resto = &l[n..];
    if !resto.is_empty() && !resto.starts_with(' ') {
        return None;
    }
    let t = resto.trim().trim_end_matches('#').trim();
    (!t.is_empty()).then(|| (n, t.to_string()))
}

/// Teto de um pedaço em caracteres, qualquer que seja o `tamanho` pedido (F44.3).
pub const MAX_PEDACO: usize = 4096;

/// A cerca de código no começo da linha (CommonMark): o caractere e quantas vezes ele se
/// repete (3 ou mais).
fn cerca_de(l: &str) -> Option<(char, usize)> {
    let t = l.trim_start();
    let c = t.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let n = t.chars().take_while(|x| *x == c).count();
    (n >= 3).then_some((c, n))
}

/// A linha fecha a cerca `aberta`: mesmo caractere, pelo menos o mesmo tamanho, nada depois.
fn fecha(l: &str, aberta: (char, usize)) -> bool {
    cerca_de(l).is_some_and(|(c, n)| {
        c == aberta.0 && n >= aberta.1 && l.trim().chars().skip(n).all(char::is_whitespace)
    })
}

/// Uma unidade da estrutura: um parágrafo, ou um bloco de código cercado inteiro (mesmo com
/// linhas em branco dentro).
fn unidades(pagina: &str) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    let mut aberta: Option<(char, usize)> = None;
    for bloco in pagina.split("\n\n") {
        let dentro = aberta.is_some();
        let mut tem_cerca = false;
        for l in bloco.lines() {
            match aberta {
                Some(c) if fecha(l, c) => {
                    aberta = None;
                    tem_cerca = true;
                }
                None => {
                    if let Some(c) = cerca_de(l) {
                        aberta = Some(c);
                        tem_cerca = true;
                    }
                }
                _ => {}
            }
        }
        if dentro {
            if let Some((t, _)) = out.last_mut() {
                t.push_str("\n\n");
                t.push_str(bloco);
                continue;
            }
        }
        let b = bloco.trim();
        if !b.is_empty() {
            out.push((b.to_string(), tem_cerca));
        }
    }
    out
}

/// Bloco de código longo: cada parte repete a linha de abertura e fecha a cerca. As linhas
/// antes da cerca (prosa colada no bloco) vão só na primeira parte.
fn partir_codigo(b: &str, max: usize) -> Vec<String> {
    let linhas: Vec<&str> = b.lines().collect();
    let Some(i) = linhas.iter().position(|l| cerca_de(l).is_some()) else {
        return partir(b, max);
    };
    let antes = linhas[..i].join("\n");
    let abre = linhas[i];
    let (c, n) = cerca_de(abre).unwrap_or(('`', 3));
    let cerca = c.to_string().repeat(n);
    let fim = linhas[i + 1..]
        .iter()
        .position(|l| fecha(l, (c, n)))
        .map_or(linhas.len(), |k| i + 1 + k);
    let corpo = &linhas[i + 1..fim];
    let depois = linhas.get(fim + 1..).unwrap_or_default().join("\n");
    let mut out = partir_corpo(
        abre,
        &cerca,
        corpo,
        max.saturating_sub(antes.chars().count()),
    );
    if !antes.is_empty() {
        if let Some(p) = out.first_mut() {
            *p = format!("{antes}\n{p}");
        }
    }
    if !depois.trim().is_empty() {
        out.extend(partir(&depois, max));
    }
    out
}

fn partir_corpo(abre: &str, cerca: &str, corpo: &[&str], max: usize) -> Vec<String> {
    let espaco = max
        .saturating_sub(abre.chars().count() + cerca.len() + 2)
        .max(40);
    let mut out = Vec::new();
    let mut atual: Vec<String> = Vec::new();
    let mut n = 0;
    for l in corpo {
        let pedacos = if l.chars().count() < espaco {
            vec![l.to_string()]
        } else {
            partir(l, espaco)
        };
        for pedaco in pedacos {
            let c = pedaco.chars().count() + 1;
            if n + c > espaco && !atual.is_empty() {
                out.push(format!("{abre}\n{}\n{cerca}", atual.join("\n")));
                atual.clear();
                n = 0;
            }
            n += c;
            atual.push(pedaco);
        }
    }
    if !atual.is_empty() || out.is_empty() {
        out.push(format!("{abre}\n{}\n{cerca}", atual.join("\n")));
    }
    out
}

/// Recuo de uma linha, em caracteres.
fn recuo(l: &str) -> usize {
    l.chars().take_while(|c| c.is_whitespace()).count()
}

/// Bloco recuado longo (JSON, YAML, log com contexto): cada parte começa com as linhas-pai
/// (as de recuo menor acima dela) da primeira linha da parte.
fn partir_recuado(b: &str, max: usize) -> Vec<String> {
    let linhas: Vec<&str> = b.lines().collect();
    let mut out = Vec::new();
    let mut atual: Vec<&str> = Vec::new();
    let mut pais: Vec<&str> = Vec::new();
    let mut pais_da_parte: Vec<&str> = Vec::new();
    let tamanho = |v: &[&str]| v.iter().map(|l| l.chars().count() + 1).sum::<usize>();
    for l in linhas {
        let r = recuo(l);
        let cabe = tamanho(&pais_da_parte) + tamanho(&atual) + l.chars().count() < max;
        if !atual.is_empty() && !cabe {
            out.push(
                [pais_da_parte.as_slice(), atual.as_slice()]
                    .concat()
                    .join("\n"),
            );
            atual.clear();
            pais_da_parte = pais.iter().copied().filter(|p| recuo(p) < r).collect();
            // Pais demais não cabem: ficam só os mais próximos.
            while !pais_da_parte.is_empty() && tamanho(&pais_da_parte) > max / 2 {
                pais_da_parte.remove(0);
            }
        }
        if l.chars().count() + 1 > max {
            out.extend(partir(l, max));
            continue;
        }
        atual.push(l);
        pais.retain(|p| recuo(p) < r);
        pais.push(l);
    }
    if !atual.is_empty() {
        out.push(
            [pais_da_parte.as_slice(), atual.as_slice()]
                .concat()
                .join("\n"),
        );
    }
    out
}

/// Parece HTML inteiro (página ou trecho com marcação de bloco)?
fn e_html(t: &str) -> bool {
    let c: String = t
        .trim_start()
        .chars()
        .take(200)
        .collect::<String>()
        .to_ascii_lowercase();
    c.starts_with("<!doctype html") || c.starts_with("<html") || c.contains("<body")
}

/// Corta em pedaços de até `tamanho` caracteres (no máximo [`MAX_PEDACO`]) seguindo a
/// estrutura do texto (F22.4, F44.3): páginas de PDF (`\x0c`), títulos Markdown (o caminho de
/// títulos vira a seção e um pedaço nunca cruza título) e parágrafos. Bloco de código cercado
/// não se parte em parágrafos; se for maior que o pedaço, cada parte repete a abertura e fecha
/// a cerca. Bloco recuado (JSON, YAML) longo leva as linhas-pai em cada parte. HTML vira texto
/// legível antes. Parágrafos da mesma seção e página se juntam até o tamanho; dentro da mesma
/// seção, o fim do pedaço anterior (`sobreposicao`) se repete no começo do próximo, menos
/// perto de código.
pub fn pedacos(texto: &str, tamanho: usize, sobreposicao: usize) -> Vec<Pedaco> {
    let tamanho = tamanho.clamp(100, MAX_PEDACO);
    let sobreposicao = sobreposicao.min(tamanho / 3);
    let texto = texto.replace("\r\n", "\n");
    let texto = if e_html(&texto) {
        formatos::html_para_texto(&texto)
    } else {
        texto
    };
    let paginado = texto.contains('\x0c');
    // (seção, página, parte, é código) na ordem do texto.
    let mut partes: Vec<(String, Option<usize>, String, bool)> = Vec::new();
    let mut titulos: Vec<(usize, String)> = Vec::new();
    let max_parte = tamanho - sobreposicao - 2;
    for (np, pagina) in texto.split('\x0c').enumerate() {
        let pag = paginado.then_some(np + 1);
        for (b, codigo) in unidades(pagina) {
            // Um `# comentário` dentro de bloco de código não é título.
            if !codigo {
                if let Some((nivel, t)) = b.lines().next().and_then(titulo) {
                    titulos.retain(|(n, _)| *n < nivel);
                    titulos.push((nivel, t));
                }
            }
            let secao = titulos
                .iter()
                .map(|x| x.1.as_str())
                .collect::<Vec<_>>()
                .join(" > ");
            let recuado = b.lines().filter(|l| recuo(l) > 0).count() >= 2;
            let pedacos = if b.chars().count() <= max_parte {
                vec![b]
            } else if codigo {
                partir_codigo(&b, max_parte)
            } else if recuado {
                partir_recuado(&b, max_parte)
            } else {
                partir(&b, max_parte)
            };
            for x in pedacos {
                partes.push((secao.clone(), pag, x, codigo));
            }
        }
    }
    let mut out: Vec<Pedaco> = Vec::new();
    let mut atual = String::new();
    let mut sec_atual = String::new();
    let mut pag_atual: Option<usize> = None;
    let mut codigo_atual = false;
    for (sec, pag, parte, codigo) in partes {
        let muda = sec != sec_atual;
        let cabe = atual.chars().count() + 2 + parte.chars().count() <= tamanho;
        if !atual.is_empty() && (muda || pag != pag_atual || !cabe) {
            out.push(Pedaco {
                posicao: out.len(),
                secao: sec_atual.clone(),
                texto: atual.clone(),
                pagina: pag_atual,
                ..Default::default()
            });
            // A sobreposição só fica dentro da mesma seção e página (a citação aponta a página
            // certa) e longe de código (não abre nem fecha cerca pela metade).
            atual = if muda || pag != pag_atual || codigo || codigo_atual {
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
        pag_atual = pag;
        codigo_atual = codigo;
    }
    if !atual.trim().is_empty() {
        out.push(Pedaco {
            posicao: out.len(),
            secao: sec_atual,
            texto: atual,
            pagina: pag_atual,
            ..Default::default()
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
    let pesos = vec![1.0; listas.len()];
    rrf_ponderado(listas, &pesos, k)
}

/// Como [`rrf`], com um peso por lista (`peso / (k + posição)`).
pub fn rrf_ponderado(listas: &[Vec<usize>], pesos: &[f64], k: f64) -> Vec<(usize, f64)> {
    let mut m: std::collections::HashMap<usize, f64> = Default::default();
    for (l, w) in listas.iter().zip(pesos) {
        for (pos, i) in l.iter().enumerate() {
            *m.entry(*i).or_default() += w / (k + pos as f64 + 1.0);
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
    fn o_corte_nao_parte_numero() {
        for n in ["1.480,00", "0001234-56.2026.8.08.0024"] {
            // O limite cai em cada posição dentro do número.
            for folga in 0..n.len() + 2 {
                let t = format!("{}. Vale {n} desde então.", "a".repeat(80 - folga));
                let ps = partir(&t, 90);
                assert!(ps.iter().any(|p| p.contains(n)), "{ps:?}");
            }
        }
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
    fn comentario_em_bloco_de_codigo_nao_vira_secao() {
        let t = "# Instalar\n\nRode:\n\n```bash\n# Liveness probe\ncurl localhost\n\n# outro comentário\nls\n```\n\nPronto.";
        let ps = pedacos(t, 2000, 0);
        assert!(ps.iter().all(|p| p.secao == "Instalar"), "{ps:#?}");
    }

    #[test]
    fn raizes_juntam_formas_da_mesma_palavra() {
        assert_eq!(raizes("cancelamento"), raizes("cancelar"));
        assert_eq!(raizes("contratos"), raizes("contrato"));
        // As vazias saem.
        assert!(raizes("de da do").is_empty());
    }

    #[test]
    fn pedacos_seguem_titulos_e_paginas() {
        let md = "# Guia\n\nIntro.\n\n## Instalação\n\nBaixe.\n\n### Windows\n\nRode o .msi.\n\n## Uso\n\nRode zylos.";
        let p = pedacos(md, 300, 60);
        let secoes: Vec<&str> = p.iter().map(|x| x.secao.as_str()).collect();
        assert_eq!(
            secoes,
            [
                "Guia",
                "Guia > Instalação",
                "Guia > Instalação > Windows",
                "Guia > Uso"
            ]
        );
        assert!(p.iter().all(|x| x.pagina.is_none()));
        let pdf = "Primeira página.\x0cSegunda página, mais texto.\x0c\x0cQuarta.";
        let p = pedacos(pdf, 300, 60);
        let pags: Vec<Option<usize>> = p.iter().map(|x| x.pagina).collect();
        assert_eq!(pags, [Some(1), Some(2), Some(4)]);
        assert!(p[1].texto.starts_with("Segunda"));
        // "#hashtag" não é título.
        assert_eq!(pedacos("#zylos é legal", 300, 0)[0].secao, "");
    }

    /// Cada cerca aberta no pedaço é fechada nele.
    fn cercas_fechadas(t: &str) -> bool {
        t.lines()
            .filter(|l| l.trim_start().starts_with("```"))
            .count()
            % 2
            == 0
    }

    #[test]
    fn bloco_de_codigo_longo_repete_a_abertura_e_fecha() {
        let corpo: String = (0..200)
            .map(|i| format!("    let x{i} = calcular({i});\n\n"))
            .collect();
        let md = format!("# Guia\n\n## Código\n\n```rust\nfn main() {{\n{corpo}}}\n```\n\nFim.");
        let ps = pedacos(&md, 1000, 100);
        let codigo: Vec<&Pedaco> = ps.iter().filter(|p| p.texto.contains("calcular")).collect();
        assert!(codigo.len() >= 3, "{ps:#?}");
        for p in &codigo {
            assert!(p.texto.contains("```rust\n"), "{}", p.texto);
            assert!(
                p.texto.contains("\n    let x"),
                "recuo perdido: {}",
                p.texto
            );
            assert!(cercas_fechadas(&p.texto), "{}", p.texto);
            assert_eq!(p.secao, "Guia > Código");
        }
        assert!(ps.iter().all(|p| !p.secao.is_empty()), "{ps:#?}");
        assert!(ps.iter().all(|p| p.texto.chars().count() <= 1000 + 2));
        assert!(ps.last().is_some_and(|p| p.texto.contains("Fim.")));
    }

    #[test]
    fn cerca_maior_guarda_cerca_menor_e_prosa_colada_vai_na_primeira_parte() {
        let corpo: String = (0..120)
            .map(|i| format!("linha {i} do exemplo\n\n"))
            .collect();
        let md =
            format!("# Doc\n\nVeja o exemplo:\n````md\n```bash\nls\n```\n\n{corpo}````\n\nFim.");
        let ps = pedacos(&md, 600, 0);
        let codigo: Vec<&Pedaco> = ps
            .iter()
            .filter(|p| p.texto.contains("do exemplo"))
            .collect();
        assert!(codigo.len() >= 3, "{ps:#?}");
        for p in &codigo {
            assert!(p.texto.contains("````md\n"), "{}", p.texto);
            assert!(p.texto.lines().any(|l| l == "````"), "{}", p.texto);
        }
        assert!(codigo[0].texto.contains("Veja o exemplo:"));
        assert!(!codigo[1].texto.contains("Veja o exemplo:"));
        assert!(ps.last().is_some_and(|p| p.texto.contains("Fim.")));
    }

    #[test]
    fn json_longo_leva_as_linhas_pai() {
        let itens: String = (0..300)
            .map(|i| format!("      {{\"id\": {i}, \"nome\": \"item número {i}\"}},\n"))
            .collect();
        let json = format!("{{\n  \"pedidos\": {{\n    \"abertos\": [\n{itens}    ]\n  }}\n}}");
        let ps = pedacos(&json, 800, 0);
        assert!(ps.len() >= 5, "{}", ps.len());
        for p in ps.iter().skip(1).filter(|p| p.texto.contains("\"id\"")) {
            assert!(p.texto.contains("\"abertos\": ["), "sem pai:\n{}", p.texto);
            assert!(p.texto.contains("\"pedidos\": {"), "sem avô:\n{}", p.texto);
        }
    }

    #[test]
    fn html_vira_texto_com_secoes() {
        let h = "<!DOCTYPE html><html><body><h1>Manual</h1><p>Intro &amp; uso.</p>\
                 <h2>Instalação</h2><p>Baixe o instalador.</p><script>x()</script></body></html>";
        let ps = pedacos(h, 300, 0);
        let secoes: Vec<&str> = ps.iter().map(|p| p.secao.as_str()).collect();
        assert_eq!(secoes, ["Manual", "Manual > Instalação"], "{ps:#?}");
        assert!(ps.iter().all(|p| !p.texto.contains('<')), "{ps:#?}");
        assert!(ps[0].texto.contains("Intro & uso."));
    }

    #[test]
    fn nunca_passa_do_teto_nem_corta_caractere() {
        let t = format!("# Título\n\n{}", "ação çé ".repeat(3000));
        let ps = pedacos(&t, 100_000, 0);
        assert!(ps.len() >= 5);
        assert!(ps.iter().all(|p| p.texto.chars().count() <= MAX_PEDACO + 2));
        assert!(ps.iter().all(|p| p.secao == "Título"));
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
