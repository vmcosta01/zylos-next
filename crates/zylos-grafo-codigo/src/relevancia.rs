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
    pub simbolo: f64,
    pub caminho: f64,
    pub importancia: f64,
    pub mudanca: f64,
    pub de_teste: bool,
}

impl SinaisDoArquivo {
    /// Importância e mudança multiplicam: sozinhas não respondem à pergunta.
    pub fn nota(&self, p: &Pesos) -> f64 {
        let base = p.texto * self.texto + p.simbolo * self.simbolo + p.caminho * self.caminho;
        let reforco = 1.0 + p.importancia * self.importancia + p.mudanca * self.mudanca;
        base * reforco * if self.de_teste { p.teste } else { 1.0 }
    }

    fn motivos(&self) -> Vec<&'static str> {
        [
            ("texto", self.texto > 0.3),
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

/// Tudo o que não muda de uma pergunta para outra: as contagens do texto, a importância de
/// cada arquivo no grafo e o que mudou há pouco.
pub struct Relevancia<'a> {
    g: &'a GrafoCodigo,
    textos: &'a [(String, String)],
    mudancas: &'a HashMap<String, f64>,
    /// Posição de cada radical nas contagens.
    radicais: HashMap<String, usize>,
    /// Por arquivo: quantas vezes cada radical aparece e quantos radicais há ao todo.
    contagens: Vec<(Vec<u32>, usize)>,
    media: f64,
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
        let contagens: Vec<(Vec<u32>, usize)> = textos
            .iter()
            .map(|(_, texto)| {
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
        let palavras: usize = contagens.iter().map(|(_, total)| total).sum();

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
            media: (palavras as f64 / textos.len().max(1) as f64).max(1.0),
            radicais: procurados,
            contagens,
            importancia,
            simbolos,
        }
    }

    /// Radicais da pergunta com o peso de cada um: o raro no projeto diz mais que o comum.
    fn pesados(&self, pergunta: &str) -> Vec<(String, f64)> {
        let n = self.contagens.len() as f64;
        radicais(pergunta)
            .into_iter()
            .map(|r| {
                let em = self.contagens.iter().filter(|c| self.vezes(c, &r) > 0.0);
                let df = em.count() as f64;
                let idf = (1.0 + (n - df + 0.5) / (df + 0.5)).ln();
                (r, idf)
            })
            .collect()
    }

    fn vezes(&self, contagem: &(Vec<u32>, usize), radical: &str) -> f64 {
        let i = self.radicais.get(radical);
        let v = i.and_then(|&i| contagem.0.get(i)).copied();
        f64::from(v.unwrap_or(0))
    }

    fn bm25(&self, contagem: &(Vec<u32>, usize), pesados: &[(String, f64)]) -> f64 {
        let tamanho = K1 * (1.0 - B + B * contagem.1 as f64 / self.media);
        pesados
            .iter()
            .map(|(r, idf)| {
                let vezes = self.vezes(contagem, r);
                idf * vezes * (K1 + 1.0) / (vezes + tamanho)
            })
            .sum()
    }

    /// Os sinais de cada arquivo que responde a alguma parte da pergunta.
    pub fn sinais(&self, pergunta: &str) -> Vec<SinaisDoArquivo> {
        let pesados = self.pesados(pergunta);
        let notas: Vec<f64> = self
            .contagens
            .iter()
            .map(|c| self.bm25(c, &pesados))
            .collect();
        let maior = notas.iter().copied().fold(f64::MIN_POSITIVE, f64::max);
        self.textos
            .iter()
            .zip(&notas)
            .zip(&self.importancia)
            .map(|(((arquivo, _), nota), importancia)| {
                let ids = self.simbolos.get(arquivo.as_str());
                let nomes = ids
                    .into_iter()
                    .flatten()
                    .filter_map(|&i| self.g.simbolos.get(i));
                SinaisDoArquivo {
                    texto: nota / maior,
                    simbolo: nomes.map(|s| fracao(&s.nome, &pesados)).fold(0.0, f64::max),
                    caminho: fracao(arquivo, &pesados),
                    importancia: *importancia,
                    mudanca: self.mudancas.get(arquivo).copied().unwrap_or(0.0),
                    de_teste: arquivo_de_teste(arquivo),
                    arquivo: arquivo.clone(),
                }
            })
            .filter(|s| s.texto + s.simbolo + s.caminho > 0.0)
            .collect()
    }

    /// Os arquivos mais relevantes, da maior nota para a menor.
    pub fn arquivos(&self, pergunta: &str, p: &Pesos, limite: usize) -> Vec<ArquivoRanqueado> {
        let mut v: Vec<ArquivoRanqueado> = self
            .sinais(pergunta)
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

    /// Os símbolos mais relevantes, tirados dos `ARQUIVOS_LIDOS` (15) melhores arquivos: a nota do
    /// arquivo, reforçada pelo que o próprio símbolo diz da pergunta (o nome vale em dobro,
    /// porque também está no texto).
    pub fn simbolos(&self, pergunta: &str, p: &Pesos, limite: usize) -> Vec<SimboloRanqueado> {
        let pesados = self.pesados(pergunta);
        let mut v = Vec::new();
        for a in self.arquivos(pergunta, p, ARQUIVOS_LIDOS) {
            let texto = self.textos.iter().find(|(nome, _)| *nome == a.arquivo);
            let linhas: Vec<&str> = texto.map(|(_, t)| t.lines().collect()).unwrap_or_default();
            let ids = self.simbolos.get(a.arquivo.as_str());
            for s in ids
                .into_iter()
                .flatten()
                .filter_map(|&i| self.g.simbolos.get(i))
            {
                if s.tipo == TipoSimbolo::Modulo {
                    continue;
                }
                let corpo = linhas
                    .get(s.linha.saturating_sub(1)..s.linha_fim.min(linhas.len()))
                    .unwrap_or_default()
                    .join("\n");
                let f = (fracao(&corpo, &pesados) + fracao(&s.nome, &pesados)).min(1.0);
                v.push(SimboloRanqueado {
                    id: s.id,
                    nome: nome_exibicao(s),
                    arquivo: s.arquivo.clone(),
                    linha: s.linha,
                    linha_fim: s.linha_fim,
                    nota: a.nota * (0.4 + 0.6 * f),
                    motivos: a.motivos.clone(),
                });
            }
        }
        v.sort_by(|a, b| {
            b.nota
                .total_cmp(&a.nota)
                .then_with(|| (&a.arquivo, a.linha).cmp(&(&b.arquivo, b.linha)))
        });
        v.truncate(limite);
        v
    }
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
