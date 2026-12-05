Você é revisor de código Rust do projeto zylos-next (agente de IA em Rust). Um OUTRO modelo escreveu o arquivo abaixo a partir da especificação abaixo. Revise em duas etapas, nesta ordem:

1. Conformidade com a especificação: liste cada requisito da especificação e diga se o código cumpre (SIM/NÃO/PARCIAL), citando a função. Requisito faltando ou diferente é problema.
2. Qualidade: bugs (off-by-one, pânico possível, overflow, fatias de string em byte que não é limite de char, laços infinitos, divisão por zero), testes que não testam o que dizem, código que não compila com rustc estável ou que falha no `cargo clippy -- -D warnings`, desempenho ruim óbvio.

Formato da resposta:
- Primeira linha exatamente: `VEREDITO: APROVADO` ou `VEREDITO: CORRIGIR`.
- Depois a lista de conformidade (curta).
- Depois os problemas, numerados, cada um com: gravidade (alta/média/baixa), onde (função), o que está errado, e a correção exata (trecho de código substituto).
Não reescreva o arquivo inteiro. Não invente problemas: se estiver bom, aprove.

## Especificação
# Tarefa T7 (F39.72): arquivo `crates/zylos-grafo-codigo/src/ranking.rs`

Contexto: o crate `zylos-grafo-codigo` já monta um grafo de símbolos (funções, structs...) com arestas de chamada/uso, com arquivo e linha. Falta ranquear quais símbolos são mais relevantes para uma pergunta, para alimentar o contexto do agente com o arquivo e a linha certos (inspirado no cxpak: PageRank + sinais). Também falta uma chave de cache por arquivo para reconstruir só o que mudou.

Tipos existentes no crate (use `use crate::{GrafoCodigo, SimboloNodo, ArestaEvidencia, TipoAresta, TipoSimbolo, Confianca};`, NÃO redefina):
```rust
pub enum TipoSimbolo { Funcao, Metodo, Struct, Enum, Trait, Tipo, Classe, Interface, Modulo, Constante, Macro } // Copy, Eq, Serialize
pub enum TipoAresta { Chama, UsaTipo, Implementa } // Copy, Eq, Hash
pub enum Confianca { Alta, Media, Baixa } // Copy, Eq
pub struct SimboloNodo { pub id: usize, pub nome: String, pub tipo: TipoSimbolo, pub arquivo: String, pub linha: usize, pub linha_fim: usize, pub dono: Option<String> }
pub struct ArestaEvidencia { pub de: usize, pub para: Vec<usize>, pub nome_alvo: String, pub tipo: TipoAresta, pub arquivo: String, pub linha: usize, pub trecho: String, pub confianca: Confianca }
pub struct GrafoCodigo { pub simbolos: Vec<SimboloNodo>, pub arestas: Vec<ArestaEvidencia>, pub arquivos_lidos: usize, pub arquivos_pulados: Vec<(String, String)> }
// `id` de SimboloNodo == índice em `simbolos`. `de`/`para` são ids. Construtor de teste: GrafoCodigo::de_textos(&[(String /*caminho*/, String /*código*/)]) -> GrafoCodigo
```
Dependências permitidas: serde (Serialize), sha2 NÃO está disponível: para hash use `std::hash::{Hash, Hasher}` com `std::collections::hash_map::DefaultHasher` NÃO (não é estável entre versões) — implemente FNV-1a 64 bits à mão.

Especificação:
- `pub fn pagerank(g: &GrafoCodigo, amortecimento: f64, iteracoes: usize) -> Vec<f64>`: PageRank clássico sobre arestas de→para (cada `para` recebe; peso da aresta: Alta 1.0, Media 0.6, Baixa 0.3); nós sem saída distribuem igualmente; soma ≈ 1; grafo vazio = vec![].
- `#[derive(Debug, Clone, PartialEq, Serialize)] pub struct SimboloRanqueado { pub id: usize, pub nome: String, pub arquivo: String, pub linha: usize, pub linha_fim: usize, pub nota: f64, pub motivos: Vec<&'static str> }`.
- `pub fn termos_da_pergunta(pergunta: &str) -> Vec<String>`: separa em identificadores (alfanum e '_'), minúsculas, 3+ chars; também quebra snake_case e CamelCase em partes (ex.: "compactarAte" → "compactarate","compactar","ate"; descarte partes < 3).
- `pub fn ranquear(g: &GrafoCodigo, pergunta: &str, arquivos_recentes: &[String], limite: usize) -> Vec<SimboloRanqueado>`: nota = 0.45 * casamento_nome (1.0 se nome inteiro em minúsculas é termo; 0.6 se alguma parte do nome é termo; 0 senão; motivo "nome") + 0.15 * casamento_arquivo (algum termo aparece no caminho do arquivo; motivo "arquivo") + 0.25 * pagerank_normalizado (pr / max pr; motivo "central" se > 0.5) + 0.15 * recente (arquivo em arquivos_recentes; motivo "recente") + vizinhança: símbolos que chamam ou são chamados por um símbolo com casamento_nome 1.0 ganham +0.1 (motivo "vizinho"). Só devolve nota > 0; ordena por nota desc, empate por arquivo e linha; corta em `limite`.
- Cache: `pub const VERSAO_EXTRATOR: u32 = 1;` `pub fn fnv1a(bytes: &[u8]) -> u64`; `pub fn chave_cache(caminho_relativo: &str, tamanho: u64, mtime_seg: i64, conteudo_hash: Option<u64>) -> String` = hex de fnv1a sobre "{VERSAO_EXTRATOR}|{caminho com '\\' trocado por '/'}|{tamanho}|{mtime}|{hash ou '-'}". O caminho é sempre relativo (cache portável entre clones).

Critério de aceite (testes com GrafoCodigo::de_textos de 3-4 arquivos Rust pequenos, ex. `fn a() { b(); c(); } fn b() { c(); } fn c() {}`): pagerank soma ≈ 1 e o mais chamado tem a maior nota; pergunta "onde c é chamado" ranqueia `c` primeiro; vizinho aparece com motivo "vizinho"; arquivo recente sobe; limite corta; chave_cache muda com tamanho/mtime/versão e é igual com '\\' e '/'; termos_da_pergunta quebra CamelCase e snake_case.

## Resultado: compila, clippy limpo, testes do módulo passam. Rascunho do GPTAstra; o transporte perdeu linhas soltas (valores 0.0/1.0/0.6) que o coordenador restaurou. No T7 o coordenador também corrigiu termos_da_pergunta (o rascunho passava tudo para minúsculas antes de quebrar CamelCase) e trocou os nomes de uma letra dos testes por nomes reais, porque termos com menos de 3 letras são descartados pela própria especificação.

## Arquivo crates/zylos-grafo-codigo/src/ranking.rs
```rust
//! Ranking de símbolos para uma pergunta (F39.72): PageRank no grafo de chamadas mais casamento
//! de nome, caminho do arquivo, arquivos recentes e vizinhança, para o contexto do agente vir do
//! mapa do código (arquivo e linha certos) e não de busca por texto. Também a chave de cache
//! por arquivo, para reconstruir só o que mudou.

use crate::{Confianca, GrafoCodigo};
use serde::Serialize;
use std::collections::HashSet;

/// Versão do extrator: mudou o jeito de ler os arquivos, o cache antigo deixa de valer.
pub const VERSAO_EXTRATOR: u32 = 1;

/// Um símbolo com a nota para a pergunta e os motivos da nota.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SimboloRanqueado {
    pub id: usize,
    pub nome: String,
    pub arquivo: String,
    pub linha: usize,
    pub linha_fim: usize,
    pub nota: f64,
    pub motivos: Vec<&'static str>,
}

/// FNV-1a de 64 bits (estável entre versões do Rust, ao contrário do `DefaultHasher`).
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// Chave de cache de um arquivo. O caminho é relativo e com `/`, para valer entre clones.
pub fn chave_cache(
    caminho_relativo: &str,
    tamanho: u64,
    mtime_seg: i64,
    conteudo_hash: Option<u64>,
) -> String {
    let hash = conteudo_hash.map_or_else(|| "-".to_string(), |h| h.to_string());
    let entrada = format!(
        "{VERSAO_EXTRATOR}|{}|{tamanho}|{mtime_seg}|{hash}",
        caminho_relativo.replace('\\', "/")
    );
    format!("{:016x}", fnv1a(entrada.as_bytes()))
}

/// PageRank sobre as arestas de→para, com peso pela confiança da ligação. Nós sem saída
/// distribuem igualmente. A soma dá ≈ 1; grafo vazio dá vetor vazio.
pub fn pagerank(g: &GrafoCodigo, amortecimento: f64, iteracoes: usize) -> Vec<f64> {
    let n = g.simbolos.len();
    if n == 0 {
        return vec![];
    }
    let mut saidas: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n];
    for a in &g.arestas {
        let w = match a.confianca {
            Confianca::Alta => 1.0,
            Confianca::Media => 0.6,
            Confianca::Baixa => 0.3,
        };
        for &p in &a.para {
            if a.de < n && p < n {
                saidas[a.de].push((p, w));
            }
        }
    }
    let somas: Vec<f64> = saidas
        .iter()
        .map(|s| s.iter().map(|(_, w)| w).sum())
        .collect();
    let mut pr = vec![1.0 / n as f64; n];
    for _ in 0..iteracoes {
        let mut nova = vec![(1.0 - amortecimento) / n as f64; n];
        let mut sem_saida = 0.0;
        for i in 0..n {
            if somas[i] <= 0.0 {
                sem_saida += pr[i];
                continue;
            }
            for &(dest, w) in &saidas[i] {
                nova[dest] += amortecimento * pr[i] * w / somas[i];
            }
        }
        let extra = amortecimento * sem_saida / n as f64;
        for v in &mut nova {
            *v += extra;
        }
        pr = nova;
    }
    pr
}

/// Quebra um identificador em snake_case e CamelCase, em minúsculas (`compactarAte` →
/// `compactar`, `ate`).
fn partes_do_identificador(s: &str) -> Vec<String> {
    let mut partes = Vec::new();
    for seg in s.split('_').filter(|x| !x.is_empty()) {
        let mut atual = String::new();
        let mut anterior_minuscula = false;
        for c in seg.chars() {
            if c.is_uppercase() && anterior_minuscula && !atual.is_empty() {
                partes.push(std::mem::take(&mut atual).to_lowercase());
            }
            anterior_minuscula = c.is_lowercase() || c.is_ascii_digit();
            atual.push(c);
        }
        if !atual.is_empty() {
            partes.push(atual.to_lowercase());
        }
    }
    partes
}

/// Termos da pergunta: identificadores inteiros e suas partes, em minúsculas, com 3+ letras.
pub fn termos_da_pergunta(pergunta: &str) -> Vec<String> {
    let mut termos = Vec::new();
    let mut vistos = HashSet::new();
    for tok in pergunta
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|t| !t.is_empty())
    {
        let inteiro = tok.to_lowercase();
        let mut candidatos = vec![inteiro];
        candidatos.extend(partes_do_identificador(tok));
        for t in candidatos {
            if t.chars().count() >= 3 && vistos.insert(t.clone()) {
                termos.push(t);
            }
        }
    }
    termos
}

/// Ranqueia os símbolos para a pergunta. Só volta nota > 0, da maior para a menor (empate por
/// arquivo e linha), cortado em `limite`.
pub fn ranquear(
    g: &GrafoCodigo,
    pergunta: &str,
    arquivos_recentes: &[String],
    limite: usize,
) -> Vec<SimboloRanqueado> {
    let termos: HashSet<String> = termos_da_pergunta(pergunta).into_iter().collect();
    let pr = pagerank(g, 0.85, 30);
    let max_pr = pr.iter().copied().fold(0.0_f64, f64::max);
    let n = g.simbolos.len();
    let exato: Vec<bool> = g
        .simbolos
        .iter()
        .map(|s| termos.contains(&s.nome.to_lowercase()))
        .collect();
    let mut vizinhos = HashSet::new();
    for a in &g.arestas {
        for &p in &a.para {
            if a.de < n && p < n {
                if exato[a.de] {
                    vizinhos.insert(p);
                }
                if exato[p] {
                    vizinhos.insert(a.de);
                }
            }
        }
    }
    let recentes: HashSet<String> = arquivos_recentes
        .iter()
        .map(|s| s.replace('\\', "/"))
        .collect();
    let mut saida = Vec::new();
    for (i, s) in g.simbolos.iter().enumerate() {
        let mut motivos = Vec::new();
        let nome = if exato[i] {
            1.0
        } else if partes_do_identificador(&s.nome)
            .iter()
            .any(|p| termos.contains(p))
        {
            0.6
        } else {
            0.0
        };
        if nome > 0.0 {
            motivos.push("nome");
        }
        let caminho = s.arquivo.to_lowercase();
        let arquivo = if termos.iter().any(|t| caminho.contains(t.as_str())) {
            motivos.push("arquivo");
            1.0
        } else {
            0.0
        };
        let central = if max_pr > 0.0 { pr[i] / max_pr } else { 0.0 };
        if central > 0.5 {
            motivos.push("central");
        }
        let recente = if recentes.contains(&s.arquivo.replace('\\', "/")) {
            motivos.push("recente");
            1.0
        } else {
            0.0
        };
        let mut nota = 0.45 * nome + 0.15 * arquivo + 0.25 * central + 0.15 * recente;
        if vizinhos.contains(&i) && !exato[i] {
            nota += 0.1;
            motivos.push("vizinho");
        }
        if nota > 0.0 {
            saida.push(SimboloRanqueado {
                id: s.id,
                nome: s.nome.clone(),
                arquivo: s.arquivo.clone(),
                linha: s.linha,
                linha_fim: s.linha_fim,
                nota,
                motivos,
            });
        }
    }
    saida.sort_by(|a, b| {
        b.nota
            .total_cmp(&a.nota)
            .then_with(|| a.arquivo.cmp(&b.arquivo))
            .then_with(|| a.linha.cmp(&b.linha))
    });
    saida.truncate(limite);
    saida
}

#[cfg(test)]
mod testes {
    use super::*;

    fn grafo() -> GrafoCodigo {
        GrafoCodigo::de_textos(&[
            (
                "inicio.rs".into(),
                "fn inicio() { ler(); salvar(); }\n".into(),
            ),
            ("ler.rs".into(), "fn ler() { salvar(); }\n".into()),
            ("salvar.rs".into(), "fn salvar() {}\n".into()),
            ("outro.rs".into(), "fn outro() {}\n".into()),
        ])
    }

    #[test]
    fn pagerank_soma_um_e_o_mais_chamado_lidera() {
        let g = grafo();
        let pr = pagerank(&g, 0.85, 50);
        assert!((pr.iter().sum::<f64>() - 1.0).abs() < 1e-6);
        let c = g.simbolos.iter().position(|s| s.nome == "salvar").unwrap();
        assert!(pr.iter().all(|&v| v <= pr[c]));
        assert!(pagerank(&GrafoCodigo::de_textos(&[]), 0.85, 10).is_empty());
    }

    #[test]
    fn pergunta_ranqueia_o_simbolo_citado_primeiro() {
        let res = ranquear(&grafo(), "onde salvar é chamado", &[], 10);
        assert_eq!(res[0].nome, "salvar");
        assert!(res[0].motivos.contains(&"nome"));
    }

    #[test]
    fn vizinho_aparece_com_motivo() {
        let res = ranquear(&grafo(), "onde salvar é chamado", &[], 10);
        let ler = res.iter().find(|r| r.nome == "ler").unwrap();
        assert!(ler.motivos.contains(&"vizinho"));
    }

    #[test]
    fn arquivo_recente_sobe() {
        let g = grafo();
        let sem = ranquear(&g, "salvar", &[], 10);
        let com = ranquear(&g, "salvar", &["outro.rs".to_string()], 10);
        let nota =
            |v: &[SimboloRanqueado]| v.iter().find(|r| r.nome == "outro").map_or(0.0, |r| r.nota);
        assert!(nota(&com) > nota(&sem));
    }

    #[test]
    fn limite_corta() {
        assert_eq!(ranquear(&grafo(), "salvar", &[], 1).len(), 1);
    }

    #[test]
    fn chave_cache_portavel_e_sensivel() {
        let k = chave_cache("src\\a.rs", 100, 1000, Some(42));
        assert_eq!(k, chave_cache("src/a.rs", 100, 1000, Some(42)));
        assert_ne!(k, chave_cache("src/a.rs", 200, 1000, Some(42)));
        assert_ne!(k, chave_cache("src/a.rs", 100, 1001, Some(42)));
        assert_ne!(k, chave_cache("src/a.rs", 100, 1000, None));
    }

    #[test]
    fn termos_quebram_camel_e_snake() {
        let t = termos_da_pergunta("compactarAte limpar_dados x");
        for esperado in [
            "compactarate",
            "compactar",
            "ate",
            "limpar_dados",
            "limpar",
            "dados",
        ] {
            assert!(t.iter().any(|s| s == esperado), "{esperado} em {t:?}");
        }
        assert!(!t.iter().any(|s| s == "x"));
    }
}
```
