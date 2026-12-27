//! Relevância de arquivos e símbolos para uma pergunta (F39.74): o texto do código (BM25),
//! os nomes e o caminho dizem do que cada arquivo trata; o grafo diz o que é central e o git
//! diz o que mudou há pouco. Importância e mudança só reforçam quem já responde à pergunta.

use crate::impacto::{eh_sintetico, nome_exibicao};
use crate::ranking::{pagerank, SimboloRanqueado};
use crate::simbolo::arquivo_de_teste;
use crate::{GrafoCodigo, TipoSimbolo};
use serde::Serialize;
use std::collections::HashMap;

/// Quanto cada sinal pesa na nota.
#[derive(Debug, Clone, Copy)]
pub struct Pesos {
    pub texto: f64,
    /// O resumo do arquivo em linguagem comum (F92.1); sem resumo, vale zero.
    pub resumo: f64,
    pub simbolo: f64,
    pub caminho: f64,
    pub importancia: f64,
    pub mudanca: f64,
    /// Multiplica a nota de arquivo de teste.
    pub teste: f64,
}

impl Default for Pesos {
    fn default() -> Self {
        Self {
            texto: 1.0,
            resumo: 1.5,
            simbolo: 0.5,
            caminho: 0.3,
            importancia: 0.15,
            mudanca: 0.2,
            teste: 0.6,
        }
    }
}

/// O que se sabe de um arquivo para uma pergunta, cada sinal de 0 a 1.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SinaisDoArquivo {
    pub arquivo: String,
    pub texto: f64,
    pub resumo: f64,
    pub simbolo: f64,
    pub caminho: f64,
    pub importancia: f64,
    pub mudanca: f64,
    pub de_teste: bool,
}

impl SinaisDoArquivo {
    /// Importância e mudança multiplicam: sozinhas não respondem à pergunta.
    pub fn nota(&self, p: &Pesos) -> f64 {
        let base = p.texto * self.texto
            + p.resumo * self.resumo
            + p.simbolo * self.simbolo
            + p.caminho * self.caminho;
        let reforco = 1.0 + p.importancia * self.importancia + p.mudanca * self.mudanca;
        base * reforco * if self.de_teste { p.teste } else { 1.0 }
    }

    fn motivos(&self) -> Vec<&'static str> {
        [
            ("texto", self.texto > 0.3),
            ("resumo", self.resumo > 0.3),
            ("nome", self.simbolo > 0.3),
            ("caminho", self.caminho > 0.2),
            ("central", self.importancia > 0.5),
            ("mudou", self.mudanca > 0.3),
        ]
        .into_iter()
        .filter_map(|(motivo, vale)| vale.then_some(motivo))
        .collect()
    }
}

/// Arquivo com a nota para a pergunta.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ArquivoRanqueado {
    pub arquivo: String,
    pub nota: f64,
    pub motivos: Vec<&'static str>,
}

const K1: f64 = 1.2;
const B: f64 = 0.75;
/// Quanto pesa, ao lado da palavra da pessoa, a palavra que um modelo acrescentou (F92.1).
const PALAVRA_A_MAIS: f64 = 0.35;
/// Uma mudança cai para 37% da força a cada 14 dias (em segundos).
const DESBOTA: f64 = 14.0 * 24.0 * 60.0 * 60.0;

/// Palavras vazias do português, fora da pergunta.
const VAZIAS: &[&str] = &[
    "que", "para", "com", "uma", "quando", "onde", "como", "qual", "quais", "por", "nao", "dos",
    "das", "nos", "nas", "pelo", "pela", "mais", "sem", "seu", "sua", "ele", "ela", "isso", "este",
    "esta", "sao", "foi", "ser", "tem", "cada", "sobre", "zylos",
];

/// Tira o acento de uma letra: pergunta e código nem sempre acentuam igual.
fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' => 'a',
        'é' | 'ê' => 'e',
        'í' => 'i',
        'ó' | 'ô' | 'õ' => 'o',
        'ú' | 'ü' => 'u',
        'ç' => 'c',
        outro => outro,
    }
}

/// Chama `f` com cada radical do texto: palavras separadas por símbolo, `snake_case` e
/// `CamelCase`, em minúsculas e sem acento, com 3 letras ou mais, cortadas nas 6 primeiras
/// (um radical barato: `cancela` e `cancelamento` viram `cancel`).
fn cada_radical(texto: &str, mut f: impl FnMut(&str)) {
    let mut palavra = String::new();
    let mut fecha = |p: &mut String| {
        if p.chars().count() >= 3 && !VAZIAS.contains(&p.as_str()) {
            let fim = p.char_indices().nth(6).map_or(p.len(), |(i, _)| i);
            f(&p[..fim]);
        }
        p.clear();
    };
    let mut anterior_minuscula = false;
    for c in texto.chars() {
        if !c.is_alphanumeric() || (c.is_uppercase() && anterior_minuscula) {
            fecha(&mut palavra);
        }
        anterior_minuscula = c.is_lowercase() || c.is_ascii_digit();
        if c.is_alphanumeric() {
            palavra.extend(c.to_lowercase().map(sem_acento));
        }
    }
    fecha(&mut palavra);
}

/// Radicais distintos do texto, na ordem em que aparecem.
fn radicais(texto: &str) -> Vec<String> {
    let mut saida: Vec<String> = Vec::new();
    cada_radical(texto, |r| {
        if !saida.iter().any(|s| s == r) {
            saida.push(r.to_string());
        }
    });
    saida
}

/// O que se procura: a pergunta da pessoa e, se houver, palavras que um modelo acrescentou
/// (sinônimos, termos técnicos). As acrescentadas só contam no texto e nos resumos.
#[derive(Debug, Clone, Copy)]
pub struct Procura<'q> {
    pub pergunta: &'q str,
    pub palavras: &'q str,
}

impl<'q> Procura<'q> {
    /// Cada texto procurado e quanto pesa uma palavra dele.
    fn partes(self) -> [(&'q str, f64); 2] {
        [(self.pergunta, 1.0), (self.palavras, PALAVRA_A_MAIS)]
    }
}

impl<'q> From<&'q str> for Procura<'q> {
    fn from(pergunta: &'q str) -> Self {
        Self {
            pergunta,
            palavras: "",
        }
    }
}

/// Contagem dos radicais procurados num conjunto de textos, um por arquivo.
struct Contagens {
    /// Por arquivo: quantas vezes cada radical aparece e quantos radicais há ao todo.
    por_arquivo: Vec<(Vec<u32>, usize)>,
    media: f64,
}

impl Contagens {
    fn de<'t>(textos: impl Iterator<Item = &'t str>, procurados: &HashMap<String, usize>) -> Self {
        let por_arquivo: Vec<(Vec<u32>, usize)> = textos
            .map(|texto| {
                let mut vezes = vec![0u32; procurados.len()];
                let mut total = 0;
                cada_radical(texto, |r| {
                    total += 1;
                    if let Some(v) = procurados.get(r).and_then(|&i| vezes.get_mut(i)) {
                        *v += 1;
                    }
                });
                (vezes, total)
            })
            .collect();
        let palavras: usize = por_arquivo.iter().map(|(_, total)| total).sum();
        Self {
            media: (palavras as f64 / por_arquivo.len().max(1) as f64).max(1.0),
            por_arquivo,
        }
    }

    fn vezes(contagem: &(Vec<u32>, usize), radical: usize) -> f64 {
        f64::from(contagem.0.get(radical).copied().unwrap_or(0))
    }

    /// O radical raro diz mais que o comum.
    fn raridade(&self, radical: usize) -> f64 {
        let n = self.por_arquivo.len() as f64;
        let em = |c: &&(Vec<u32>, usize)| Self::vezes(c, radical) > 0.0;
        let df = self.por_arquivo.iter().filter(em).count() as f64;
        (1.0 + (n - df + 0.5) / (df + 0.5)).ln()
    }

    /// BM25 de cada arquivo, de 0 a 1 (o melhor vale 1).
    fn notas(&self, radicais: &[(usize, f64)]) -> Vec<f64> {
        let pesados: Vec<(usize, f64)> = radicais
            .iter()
            .map(|&(r, peso)| (r, peso * self.raridade(r)))
            .collect();
        let mut notas: Vec<f64> = self
            .por_arquivo
            .iter()
            .map(|c| {
                let tamanho = K1 * (1.0 - B + B * c.1 as f64 / self.media);
                let nota = pesados.iter().map(|&(r, peso)| {
                    let vezes = Self::vezes(c, r);
                    peso * vezes * (K1 + 1.0) / (vezes + tamanho)
                });
                nota.sum()
            })
            .collect();
        let maior = notas.iter().copied().fold(f64::MIN_POSITIVE, f64::max);
        notas.iter_mut().for_each(|n| *n /= maior);
        notas
    }
}

/// Tudo o que não muda de uma pergunta para outra: as contagens do texto, a importância de
/// cada arquivo no grafo e o que mudou há pouco.
pub struct Relevancia<'a> {
    g: &'a GrafoCodigo,
    textos: &'a [(String, String)],
    mudancas: &'a HashMap<String, f64>,
    /// Posição de cada radical nas contagens.
    radicais: HashMap<String, usize>,
    texto: Contagens,
    resumo: Option<Contagens>,
    importancia: Vec<f64>,
    simbolos: HashMap<&'a str, Vec<usize>>,
}

impl<'a> Relevancia<'a> {
    /// Lê os textos uma vez só, contando os radicais das `perguntas` que virão depois.
    pub fn nova(
        g: &'a GrafoCodigo,
        textos: &'a [(String, String)],
        mudancas: &'a HashMap<String, f64>,
        perguntas: &[&str],
    ) -> Self {
        let mut procurados: HashMap<String, usize> = HashMap::new();
        for r in perguntas.iter().flat_map(|p| radicais(p)) {
            let novo = procurados.len();
            procurados.entry(r).or_insert(novo);
        }
        let mut simbolos: HashMap<&str, Vec<usize>> = HashMap::new();
        for s in g.simbolos.iter().filter(|s| !eh_sintetico(s)) {
            simbolos.entry(&s.arquivo).or_default().push(s.id);
        }
        let mut peso: HashMap<&str, f64> = HashMap::new();
        for (s, pr) in g.simbolos.iter().zip(pagerank(g, 0.85, 30)) {
            *peso.entry(&s.arquivo).or_default() += pr;
        }
        let maior = peso.values().copied().fold(f64::MIN_POSITIVE, f64::max);
        let importancia = textos
            .iter()
            .map(|(a, _)| (peso.get(a.as_str()).copied().unwrap_or(0.0) / maior).sqrt())
            .collect();
        Self {
            g,
            textos,
            mudancas,
            texto: Contagens::de(textos.iter().map(|(_, t)| t.as_str()), &procurados),
            resumo: None,
            radicais: procurados,
            importancia,
            simbolos,
        }
    }

    /// Procura também nos resumos dos arquivos (caminho → resumo em linguagem comum, F92.1).
    pub fn com_resumos(mut self, resumos: &HashMap<String, String>) -> Self {
        let textos = self.textos.iter();
        let textos = textos.map(|(a, _)| resumos.get(a).map_or("", String::as_str));
        self.resumo = (!resumos.is_empty()).then(|| Contagens::de(textos, &self.radicais));
        self
    }

    /// Radicais procurados com o peso de cada um: o raro no projeto diz mais que o comum.
    fn pesados(&self, q: Procura) -> Vec<(String, f64)> {
        let mut v: Vec<(String, f64)> = Vec::new();
        for (texto, peso) in q.partes() {
            for r in radicais(texto) {
                let raridade = self.radicais.get(&r).map(|&i| self.texto.raridade(i));
                if !v.iter().any(|(outro, _)| *outro == r) {
                    v.push((r, peso * raridade.unwrap_or(0.0)));
                }
            }
        }
        v
    }

    /// Posição e peso de cada radical procurado: 1 na pergunta, menos nas palavras a mais.
    fn procurados(&self, q: Procura) -> Vec<(usize, f64)> {
        let mut v: Vec<(usize, f64)> = Vec::new();
        for (texto, peso) in q.partes() {
            for i in radicais(texto).iter().filter_map(|r| self.radicais.get(r)) {
                if !v.iter().any(|(j, _)| j == i) {
                    v.push((*i, peso));
                }
            }
        }
        v
    }

    /// Os sinais de cada arquivo que responde a alguma parte da pergunta.
    pub fn sinais<'q>(&self, q: impl Into<Procura<'q>>) -> Vec<SinaisDoArquivo> {
        let q = q.into();
        let pesados = self.pesados(q.pergunta.into());
        let procurados = self.procurados(q);
        let texto = self.texto.notas(&procurados);
        let resumo = match &self.resumo {
            Some(c) => c.notas(&procurados),
            None => vec![0.0; texto.len()],
        };
        self.textos
            .iter()
            .zip(texto.into_iter().zip(resumo))
            .zip(&self.importancia)
            .map(|(((arquivo, _), (texto, resumo)), importancia)| {
                let ids = self.simbolos.get(arquivo.as_str());
                let nomes = ids
                    .into_iter()
                    .flatten()
                    .filter_map(|&i| self.g.simbolos.get(i));
                SinaisDoArquivo {
                    texto,
                    resumo,
                    simbolo: nomes.map(|s| fracao(&s.nome, &pesados)).fold(0.0, f64::max),
                    caminho: fracao(arquivo, &pesados),
                    importancia: *importancia,
                    mudanca: self.mudancas.get(arquivo).copied().unwrap_or(0.0),
                    de_teste: arquivo_de_teste(arquivo),
                    arquivo: arquivo.clone(),
                }
            })
            .filter(|s| s.texto + s.resumo + s.simbolo + s.caminho > 0.0)
            .collect()
    }

    /// Os arquivos mais relevantes, da maior nota para a menor.
    pub fn arquivos<'q>(
        &self,
        q: impl Into<Procura<'q>>,
        p: &Pesos,
        limite: usize,
    ) -> Vec<ArquivoRanqueado> {
        let mut v: Vec<ArquivoRanqueado> = self
            .sinais(q)
            .into_iter()
            .map(|s| ArquivoRanqueado {
                nota: s.nota(p),
                motivos: s.motivos(),
                arquivo: s.arquivo,
            })
            .collect();
        v.sort_by(|a, b| {
            b.nota
                .total_cmp(&a.nota)
                .then_with(|| a.arquivo.cmp(&b.arquivo))
        });
        v.truncate(limite);
        v
    }

    /// Os símbolos mais relevantes, tirados dos `ARQUIVOS_LIDOS` melhores arquivos.
    pub fn simbolos(&self, pergunta: &str, p: &Pesos, limite: usize) -> Vec<SimboloRanqueado> {
        let arquivos = self.arquivos(pergunta, p, ARQUIVOS_LIDOS);
        let simbolos = arquivos.iter().flat_map(|a| self.simbolos_de(a, pergunta));
        let mut v: Vec<SimboloRanqueado> = simbolos.collect();
        por_nota(&mut v);
        v.truncate(limite);
        v
    }

    /// Os símbolos de um arquivo, do mais para o menos relevante: a nota do arquivo, reforçada
    /// pelo que o próprio símbolo diz da pergunta (o nome vale em dobro, porque também está no
    /// texto).
    pub fn simbolos_de<'q>(
        &self,
        a: &ArquivoRanqueado,
        q: impl Into<Procura<'q>>,
    ) -> Vec<SimboloRanqueado> {
        let pesados = self.pesados(q.into());
        let texto = self.textos.iter().find(|(nome, _)| *nome == a.arquivo);
        let linhas: Vec<&str> = texto.map(|(_, t)| t.lines().collect()).unwrap_or_default();
        let ids = self.simbolos.get(a.arquivo.as_str());
        let mut v: Vec<SimboloRanqueado> = ids
            .into_iter()
            .flatten()
            .filter_map(|&i| self.g.simbolos.get(i))
            .filter(|s| s.tipo != TipoSimbolo::Modulo)
            .map(|s| {
                let corpo = linhas
                    .get(s.linha.saturating_sub(1)..s.linha_fim.min(linhas.len()))
                    .unwrap_or_default()
                    .join("\n");
                let f = (fracao(&corpo, &pesados) + fracao(&s.nome, &pesados)).min(1.0);
                SimboloRanqueado {
                    id: s.id,
                    nome: nome_exibicao(s),
                    arquivo: s.arquivo.clone(),
                    linha: s.linha,
                    linha_fim: s.linha_fim,
                    nota: a.nota * (0.4 + 0.6 * f),
                    motivos: a.motivos.clone(),
                }
            })
            .collect();
        por_nota(&mut v);
        v
    }
}

/// Da maior nota para a menor; no empate, na ordem do arquivo.
fn por_nota(v: &mut [SimboloRanqueado]) {
    v.sort_by(|a, b| {
        b.nota
            .total_cmp(&a.nota)
            .then_with(|| (&a.arquivo, a.linha).cmp(&(&b.arquivo, b.linha)))
    });
}

/// Arquivos de onde saem os símbolos.
const ARQUIVOS_LIDOS: usize = 15;

/// Quanto da pergunta (somando o peso de cada radical) aparece no texto, de 0 a 1.
fn fracao(texto: &str, pesados: &[(String, f64)]) -> f64 {
    let total: f64 = pesados.iter().map(|(_, peso)| peso).sum();
    if total <= 0.0 {
        return 0.0;
    }
    let presentes = radicais(texto);
    let soma: f64 = pesados
        .iter()
        .filter(|(r, _)| presentes.contains(r))
        .map(|(_, peso)| peso)
        .sum();
    soma / total
}

/// Commit com mais arquivos que isto (junção, formatação em massa) não diz o que importa.
const MAX_ARQUIVOS_DO_COMMIT: usize = 100;

/// Quanto cada arquivo mudou há pouco, de 0 a 1, pela saída de
/// `git log --format=@%ct --name-only` (uma linha `@<segundos>` por commit, depois os caminhos).
pub fn mudancas_do_log(log: &str, agora_seg: i64) -> HashMap<String, f64> {
    let mut soma: HashMap<String, f64> = HashMap::new();
    let mut commits: Vec<(i64, Vec<&str>)> = Vec::new();
    for l in log.lines().map(str::trim).filter(|l| !l.is_empty()) {
        // Caminho também pode começar com `@` (`@types/x.ts`): só número é data.
        if let Some(Ok(quando)) = l.strip_prefix('@').map(str::parse::<i64>) {
            commits.push((quando, Vec::new()));
        } else if let Some((_, caminhos)) = commits.last_mut() {
            caminhos.push(l);
        }
    }
    for (quando, caminhos) in commits {
        if caminhos.len() > MAX_ARQUIVOS_DO_COMMIT {
            continue;
        }
        let idade = agora_seg.saturating_sub(quando).max(0) as f64;
        for c in caminhos {
            *soma.entry(c.to_string()).or_default() += (-idade / DESBOTA).exp();
        }
    }
    let maior = soma.values().copied().fold(f64::MIN_POSITIVE, f64::max);
    soma.values_mut().for_each(|v| *v = (*v / maior).sqrt());
    soma
}

#[cfg(test)]
mod testes {
    use super::*;

    fn textos(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter()
            .map(|(a, t)| (a.to_string(), t.to_string()))
            .collect()
    }

    fn primeiro(t: &[(String, String)], mudancas: &HashMap<String, f64>, q: &str) -> String {
        let g = GrafoCodigo::de_textos(t);
        let r = Relevancia::nova(&g, t, mudancas, &[q]);
        r.arquivos(q, &Pesos::default(), 1).remove(0).arquivo
    }

    #[test]
    fn comentario_acha_o_arquivo_que_nao_tem_a_palavra_no_nome() {
        let t = textos(&[
            ("src/a.rs", "pub fn rodar() {}\n"),
            (
                "src/b.rs",
                "/// Cancelamento da operação.\npub fn parar() {}\n",
            ),
        ]);
        let achou = primeiro(&t, &HashMap::new(), "como cancelar a operacao?");
        assert_eq!(achou, "src/b.rs");
    }

    #[test]
    fn de_dois_iguais_ganha_o_mais_chamado() {
        let t = textos(&[
            ("src/a.rs", "/// Prazo.\npub fn tres() {}\n"),
            ("src/b.rs", "/// Prazo.\npub fn dois() {}\n"),
            ("src/c.rs", "fn x() { dois(); }\nfn y() { dois(); }\n"),
        ]);
        assert_eq!(primeiro(&t, &HashMap::new(), "prazo"), "src/b.rs");
    }

    #[test]
    fn de_dois_iguais_ganha_o_que_mudou() {
        let t = textos(&[
            ("src/a.rs", "/// Prazo.\npub fn tres() {}\n"),
            ("src/b.rs", "/// Prazo.\npub fn dois() {}\n"),
        ]);
        let mudou = HashMap::from([("src/b.rs".to_string(), 1.0)]);
        assert_eq!(primeiro(&t, &mudou, "prazo"), "src/b.rs");
    }

    #[test]
    fn log_do_git_desbota_com_o_tempo_e_ignora_commit_em_massa() {
        let dia = 24 * 60 * 60;
        let massa: String = (0..101).map(|i| format!("m{i}.rs\n")).collect();
        let log = format!(
            "@{}\n\n@novo/a.rs\n@{}\n\nvelho.rs\n@{}\n\n{massa}",
            30 * dia,
            2 * dia,
            30 * dia
        );
        let m = mudancas_do_log(&log, 30 * dia);
        assert_eq!(m.len(), 2);
        assert_eq!(m["@novo/a.rs"], 1.0);
        // 28 dias = duas vezes a constante: raiz de e^-2.
        assert!((m["velho.rs"] - 0.3679).abs() < 0.001, "{m:?}");
    }
}
