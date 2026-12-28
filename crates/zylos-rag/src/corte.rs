//! A receita do corte (F74): como um documento vira pedaços.
//!
//! O padrão é o corte por caracteres de [`crate::pedacos`]. Os outros medem em tokens (F74.3),
//! repetem o cabeçalho das tabelas (F74.4), cortam código por função (F74.5) e dão a cada pedaço
//! o contexto dos vizinhos (F74.6). Nenhum vira padrão sem vencer o atual na avaliação de 200
//! perguntas (`comparar_cortes`, em `tests/avaliacao.rs`; resultados em `evals/rag/CORTES.md`).
//!
//! A receita é um texto curto ([`Corte::versao`]), guardado com cada documento do índice:
//! `caracteres:800/120`, `tokens:270/40;tabelas;codigo;vizinho=ambos:40`.
//!
//! Ideias dos cortadores do feyninc/chonkie (MIT), reescritas.

use std::sync::Arc;

use zylos_tokens::{Aproximado, Contador};

use crate::descrever::Enxergar;
use crate::indice::{SOBREPOSICAO, TAMANHO};
use crate::por_modelo::Decidir;
use crate::regras::{partir_linhas, Medir, Regras};
use crate::{cerca_de, fecha, formatos, titulo, unidades, Embeddings, Pedaco, MAX_PEDACO};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unidade {
    Caracteres,
    Tokens,
}

/// De que lado vem o contexto dos vizinhos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vizinho {
    Nenhum,
    Antes,
    Depois,
    Ambos,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Corte {
    pub unidade: Unidade,
    /// Maior medida de um pedaço.
    pub tamanho: usize,
    pub sobreposicao: usize,
    /// O último pedaço de uma seção não fica com menos frases que isto, se o anterior puder
    /// ceder.
    pub min_frases: usize,
    pub tabelas: bool,
    pub codigo: bool,
    pub vizinho: Vizinho,
    pub vizinho_tamanho: usize,
    /// Corta a prosa onde o assunto muda ([`crate::semantico`], F74.7).
    pub semantico: bool,
    /// Um modelo de linguagem diz onde o assunto muda ([`crate::por_modelo`], F74.9).
    pub modelo: bool,
    /// O vetor de cada pedaço lê a seção inteira (F74.8).
    pub tardio: bool,
}

/// O e5 lê 512 tokens, contando os 2 especiais; o nome do documento e a seção também entram.
const MAX_TOKENS: usize = 480;

impl Corte {
    /// O corte medido e em uso: [`crate::pedacos`] com 800 caracteres e 120 de sobreposição.
    pub fn padrao() -> Corte {
        Self::simples(Unidade::Caracteres, TAMANHO, SOBREPOSICAO)
    }

    fn simples(unidade: Unidade, tamanho: usize, sobreposicao: usize) -> Corte {
        Corte {
            unidade,
            tamanho,
            sobreposicao,
            min_frases: 1,
            tabelas: false,
            codigo: false,
            vizinho: Vizinho::Nenhum,
            vizinho_tamanho: 0,
            semantico: false,
            modelo: false,
            tardio: false,
        }
    }

    /// A receita em texto; [`Corte::ler`] lê de volta.
    pub fn versao(&self) -> String {
        let unidade = match self.unidade {
            Unidade::Caracteres => "caracteres",
            Unidade::Tokens => "tokens",
        };
        let mut s = format!("{unidade}:{}/{}", self.tamanho, self.sobreposicao);
        if self.min_frases > 1 {
            s.push_str(&format!(";frases={}", self.min_frases));
        }
        for (liga, nome) in [(self.tabelas, ";tabelas"), (self.codigo, ";codigo")] {
            if liga {
                s.push_str(nome);
            }
        }
        let lado = match self.vizinho {
            Vizinho::Nenhum => "",
            Vizinho::Antes => "antes",
            Vizinho::Depois => "depois",
            Vizinho::Ambos => "ambos",
        };
        if !lado.is_empty() {
            s.push_str(&format!(";vizinho={lado}:{}", self.vizinho_tamanho));
        }
        for (liga, nome) in [
            (self.semantico, ";semantico"),
            (self.modelo, ";modelo"),
            (self.tardio, ";tardio"),
        ] {
            if liga {
                s.push_str(nome);
            }
        }
        s
    }

    pub fn ler(receita: &str) -> Result<Corte, String> {
        let ruim = |m: &str| format!("receita de corte {receita:?}: {m}");
        let numero = |t: &str| {
            t.parse::<usize>()
                .map_err(|_| ruim(&format!("{t:?} não é um número")))
        };
        let limpa: String = receita
            .to_lowercase()
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        let mut campos = limpa.split(';');
        let (unidade, medidas) = campos
            .next()
            .and_then(|c| c.split_once(':'))
            .ok_or_else(|| ruim("comece com caracteres:TAMANHO ou tokens:TAMANHO"))?;
        let (unidade, min, max) = match unidade {
            "caracteres" => (Unidade::Caracteres, 100, MAX_PEDACO),
            "tokens" => (Unidade::Tokens, 32, MAX_TOKENS),
            _ => return Err(ruim("a unidade é caracteres ou tokens")),
        };
        let (tamanho, sobra) = medidas.split_once('/').unwrap_or((medidas, "0"));
        let mut c = Self::simples(unidade, numero(tamanho)?, numero(sobra)?);
        if !(min..=max).contains(&c.tamanho) {
            return Err(ruim(&format!("o tamanho vai de {min} a {max}")));
        }
        if c.sobreposicao > c.tamanho / 3 {
            return Err(ruim("a sobreposição passa de um terço do tamanho"));
        }
        for campo in campos {
            match campo.split_once('=') {
                None if campo == "tabelas" => c.tabelas = true,
                None if campo == "codigo" => c.codigo = true,
                None if campo == "semantico" => c.semantico = true,
                None if campo == "modelo" => c.modelo = true,
                None if campo == "tardio" => c.tardio = true,
                Some(("frases", n)) => c.min_frases = numero(n)?.clamp(1, 50),
                Some(("vizinho", v)) => {
                    let (lado, n) = v.split_once(':').unwrap_or((v, "40"));
                    c.vizinho = match lado {
                        "antes" => Vizinho::Antes,
                        "depois" => Vizinho::Depois,
                        "ambos" => Vizinho::Ambos,
                        _ => return Err(ruim("vizinho é antes, depois ou ambos")),
                    };
                    c.vizinho_tamanho = numero(n)?;
                    if !(1..=c.tamanho / 2).contains(&c.vizinho_tamanho) {
                        return Err(ruim("o contexto vai de 1 à metade do tamanho"));
                    }
                }
                _ => return Err(ruim(&format!("não conheço {campo:?}"))),
            }
        }
        Ok(c)
    }

    /// Mede um texto na unidade desta receita.
    pub fn medir(&self, texto: &str, contador: &dyn Contador) -> usize {
        match self.unidade {
            Unidade::Caracteres => texto.chars().count(),
            Unidade::Tokens => contador.contar(texto),
        }
    }
}

/// Uma frase, ou um trecho que não se mistura (código, tabela).
pub(crate) struct Item {
    secao: String,
    pagina: Option<usize>,
    pub(crate) texto: String,
    medida: usize,
    /// Começa um parágrafo: entra depois de uma linha em branco.
    paragrafo: bool,
    /// Código ou tabela: sem sobreposição por perto.
    pub(crate) inteiro: bool,
    /// Assunto novo: o pedaço fecha aqui, se já tem corpo.
    pub(crate) quebra: bool,
}

impl Item {
    /// Prosa da mesma seção e página que `outro`.
    pub(crate) fn continua(&self, outro: &Item) -> bool {
        !self.inteiro && self.secao == outro.secao && self.pagina == outro.pagina
    }
}

/// Tudo o que decide onde os pedaços começam e acabam.
#[derive(Clone)]
pub struct Receita {
    pub corte: Corte,
    pub contador: Arc<dyn Contador>,
    pub regras: Regras,
    /// Quem responde quando o corte tem `modelo` (F74.9). Sem ele, `modelo` não muda nada.
    pub decisor: Option<Arc<dyn Decidir>>,
    /// Quem descreve as figuras na importação (34.7). Não muda o corte.
    pub olhos: Option<Arc<dyn Enxergar>>,
}

impl From<Corte> for Receita {
    fn from(corte: Corte) -> Self {
        Receita {
            corte,
            contador: Arc::new(Aproximado),
            regras: Regras::padrao().clone(),
            decisor: None,
            olhos: None,
        }
    }
}

impl Receita {
    /// `ZYLOS_RAG_CORTE` (a receita) e `ZYLOS_RAG_REGRAS` (um TOML com as regras de frase).
    /// Valor ruim avisa no log e fica o padrão: a busca não para por causa disso.
    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Receita {
        let valor = |n: &str| ambiente(n).filter(|v| !v.trim().is_empty());
        let mut r = Receita::from(Corte::padrao());
        if let Some(v) = valor("ZYLOS_RAG_CORTE") {
            match Corte::ler(&v) {
                Ok(c) => r.corte = c,
                Err(e) => tracing::warn!("ZYLOS_RAG_CORTE: {e}; usando o corte padrão"),
            }
        }
        if let Some(v) = valor("ZYLOS_RAG_REGRAS") {
            let lidas = std::fs::read_to_string(v.trim()).map_err(|e| e.to_string());
            match lidas.and_then(|t| Regras::de_toml(&t)) {
                Ok(x) => r.regras = x,
                Err(e) => tracing::warn!("ZYLOS_RAG_REGRAS: {e}; usando as regras padrão"),
            }
        }
        // Abrir o tokenizador custa um segundo: só quando ele vai ser usado.
        if r.corte.unidade == Unidade::Tokens || r.corte.modelo {
            r.contador = crate::contador_do_ambiente(ambiente);
        }
        r
    }

    /// A receita como fica guardada com cada documento: o corte, quem conta os tokens e as
    /// regras de frase, se não forem as padrão.
    pub fn versao(&self) -> String {
        let mut s = self.corte.versao();
        if self.corte.codigo {
            s.push_str(&format!("~{}", zylos_grafo_codigo::versao_do_leitor()));
        }
        if self.corte.unidade == Unidade::Tokens {
            s.push_str(&format!("@{}", self.contador.nome()));
        }
        let impressao = self.regras.impressao();
        if impressao != Regras::padrao().impressao() {
            s.push_str(&format!("#{impressao}"));
        }
        s
    }

    /// Corta `texto`, com os cortes por assunto (`semantico` e `modelo`).
    pub async fn cortar(
        &self,
        nome: &str,
        texto: &str,
        emb: &dyn Embeddings,
    ) -> Result<Vec<Pedaco>, String> {
        let (c, contador) = (&self.corte, &*self.contador);
        if let Some(s) = crate::modal::separar(texto) {
            let prosa = Box::pin(self.cortar(nome, &s.prosa, emb)).await?;
            return Ok(s.juntar(prosa, c.tamanho, &|t| c.medir(t, contador)));
        }
        if !c.semantico && !c.modelo {
            return Ok(cortar(nome, texto, c, contador, &self.regras));
        }
        let mut itens = itens(nome, texto, c, &|t| c.medir(t, contador), &self.regras);
        if c.semantico {
            crate::semantico::marcar(&mut itens, c.min_frases, emb).await?;
        }
        if let Some(d) = self.decisor.as_deref().filter(|_| c.modelo) {
            crate::por_modelo::marcar(&mut itens, d, contador).await;
        }
        Ok(fechar(&itens, c, contador, &self.regras))
    }
}

/// Corta `texto` pela receita, sem as partes que pedem um modelo ([`Receita::cortar`]).
pub fn cortar(
    nome: &str,
    texto: &str,
    c: &Corte,
    contador: &dyn Contador,
    regras: &Regras,
) -> Vec<Pedaco> {
    if *c == Corte::simples(Unidade::Caracteres, c.tamanho, c.sobreposicao) {
        return crate::pedacos(texto, c.tamanho, c.sobreposicao);
    }
    let itens = itens(nome, texto, c, &|t| c.medir(t, contador), regras);
    fechar(&itens, c, contador, regras)
}

fn fechar(itens: &[Item], c: &Corte, contador: &dyn Contador, regras: &Regras) -> Vec<Pedaco> {
    let medir = |t: &str| c.medir(t, contador);
    let mut ps = agrupar(itens, c, &medir);
    por_contexto(&mut ps, c, &medir, regras);
    ps
}

fn itens(nome: &str, texto: &str, c: &Corte, medir: Medir, regras: &Regras) -> Vec<Item> {
    let texto = texto.replace("\r\n", "\n");
    let mut out = Vec::new();
    let mut por = |secao: &str, pagina, texto: &str, paragrafo, inteiro| {
        if !texto.trim().is_empty() {
            out.push(Item {
                secao: secao.to_string(),
                pagina,
                medida: medir(texto),
                texto: texto.to_string(),
                paragrafo,
                inteiro,
                quebra: false,
            });
        }
    };
    let fonte = c.codigo.then(|| crate::codigo::linguagem(nome)).flatten();
    if let Some(ps) = fonte.and_then(|l| crate::codigo::partir_fonte(l, &texto, c.tamanho, medir)) {
        for p in ps {
            por("", None, p.trim_end(), true, true);
        }
        return out;
    }
    let texto = if crate::e_html(&texto) {
        if c.tabelas {
            formatos::html_com_tabelas(&texto)
        } else {
            formatos::html_para_texto(&texto)
        }
    } else {
        texto
    };
    let paginado = texto.contains('\x0c');
    let mut titulos: Vec<(usize, String)> = Vec::new();
    for (np, pagina) in texto.split('\x0c').enumerate() {
        let pag = paginado.then_some(np + 1);
        for (b, codigo) in unidades(pagina) {
            if let Some((nivel, t)) = b.lines().next().filter(|_| !codigo).and_then(titulo) {
                titulos.retain(|(n, _)| *n < nivel);
                titulos.push((nivel, t));
            }
            let nomes: Vec<&str> = titulos.iter().map(|x| x.1.as_str()).collect();
            let secao = nomes.join(" > ");
            if codigo {
                for p in partir_cercado(&b, c, medir) {
                    por(&secao, pag, &p, true, true);
                }
            } else if c.tabelas && crate::tabela::e_tabela(&b) {
                for p in crate::tabela::partir_tabela(&b, c.tamanho, medir) {
                    por(&secao, pag, &p, true, true);
                }
            } else {
                let mut primeira = true;
                for f in regras.frases(&b) {
                    for p in regras.partir(f, c.tamanho, medir) {
                        por(&secao, pag, p, primeira, false);
                        primeira = false;
                    }
                }
            }
        }
    }
    out
}

/// Bloco de código cercado que não cabe: cada parte repete a abertura e fecha a cerca.
fn partir_cercado(b: &str, c: &Corte, medir: Medir) -> Vec<String> {
    if medir(b) <= c.tamanho {
        return vec![b.to_string()];
    }
    let soltas = |t: &str| -> Vec<String> {
        let ps = partir_linhas(t, c.tamanho, medir).into_iter();
        ps.map(|p| p.trim_end().to_string()).collect()
    };
    let linhas: Vec<&str> = b.split_inclusive('\n').collect();
    let Some((i, cerca)) = linhas
        .iter()
        .enumerate()
        .find_map(|(i, l)| Some((i, cerca_de(l)?)))
    else {
        return soltas(b);
    };
    let abre = linhas[i].trim_end();
    // Abertura longa demais para repetir em cada parte.
    if medir(abre) > c.tamanho / 2 {
        return soltas(b);
    }
    let fim = linhas[i + 1..]
        .iter()
        .position(|l| fecha(l, cerca))
        .map_or(linhas.len(), |k| i + 1 + k);
    let marca = cerca.0.to_string().repeat(cerca.1);
    // 4 de folga: a emenda das linhas pode medir um pouco mais que a soma.
    let espaco = c
        .tamanho
        .saturating_sub(medir(&format!("{abre}\n\n{marca}")) + 4)
        .max(c.tamanho / 4);
    let miolo = linhas[i + 1..fim].concat();
    let lingua = abre.trim_start().trim_start_matches(cerca.0).trim();
    let partes = c
        .codigo
        .then(|| crate::codigo::linguagem(lingua))
        .flatten()
        .and_then(|l| crate::codigo::partir_fonte(l, &miolo, espaco, medir))
        .unwrap_or_else(|| {
            let ps = partir_linhas(&miolo, espaco, medir);
            ps.into_iter().map(str::to_string).collect()
        });
    let mut out = soltas(&linhas[..i].concat());
    out.extend(
        partes
            .iter()
            .filter(|p| !p.trim().is_empty())
            .map(|p| format!("{abre}\n{}\n{marca}", p.trim_end())),
    );
    out.extend(soltas(&linhas.get(fim + 1..).unwrap_or_default().concat()));
    out
}

fn montar(itens: &[Item]) -> String {
    let mut s = String::new();
    for (i, x) in itens.iter().enumerate() {
        if i > 0 && x.paragrafo {
            s.truncate(s.trim_end().len());
            s.push_str("\n\n");
        }
        s.push_str(&x.texto);
    }
    // Só as linhas em branco do começo saem: o recuo de código fica.
    s.trim_end().trim_start_matches('\n').to_string()
}

/// Junta os itens vizinhos da mesma seção e página até o tamanho; o próximo pedaço começa com
/// as últimas frases do anterior que cabem na sobreposição.
fn agrupar(itens: &[Item], c: &Corte, medir: Medir) -> Vec<Pedaco> {
    let junto =
        |a: usize, b: usize| itens[a].secao == itens[b].secao && itens[a].pagina == itens[b].pagina;
    // A emenda de parágrafo ("\n\n") só pesa em caracteres; a medida final confere.
    let emenda = if c.unidade == Unidade::Caracteres {
        2
    } else {
        0
    };
    let peso = |i: usize| itens[i].medida + if itens[i].paragrafo { emenda } else { 0 };
    let mut out: Vec<Pedaco> = Vec::new();
    // `i` = primeiro item novo do pedaço; `de` = onde ele começa, contando o que se repete.
    let (mut i, mut de) = (0, 0);
    while i < itens.len() {
        let mut fim = i + 1;
        let mut soma: usize = (de..fim).map(peso).sum();
        let cabe = |k: usize, soma: usize| {
            soma + peso(k) <= c.tamanho && !(itens[k].quebra && soma >= c.tamanho / 4)
        };
        while fim < itens.len() && junto(i, fim) && cabe(fim, soma) {
            soma += peso(fim);
            fim += 1;
        }
        let resto = (fim..itens.len())
            .take(c.min_frases)
            .take_while(|k| junto(i, *k))
            .count();
        if resto > 0 && resto < c.min_frases {
            fim = fim
                .saturating_sub(c.min_frases - resto)
                .max((i + c.min_frases).min(fim));
        }
        let texto = loop {
            let t = montar(&itens[de..fim]);
            if medir(&t) <= c.tamanho || (de == i && fim == i + 1) {
                break t;
            }
            if fim > i + 1 {
                fim -= 1;
            } else {
                de += 1;
            }
        };
        out.push(Pedaco {
            posicao: out.len(),
            secao: itens[i].secao.clone(),
            texto,
            pagina: itens[i].pagina,
            ..Default::default()
        });
        de = fim;
        if fim < itens.len() && junto(i, fim) && !itens[fim].inteiro && !itens[fim].quebra {
            let mut soma = 0;
            while de > i + 1 && !itens[de - 1].inteiro && soma + peso(de - 1) <= c.sobreposicao {
                de -= 1;
                soma += peso(de);
            }
        }
        i = fim;
    }
    out
}

/// F74.6: põe em `contexto` o fim do pedaço anterior e/ou o começo do próximo, da mesma seção.
/// Entra no vetor e na busca por palavras; o texto mostrado não muda.
fn por_contexto(ps: &mut [Pedaco], c: &Corte, medir: Medir, regras: &Regras) {
    if c.vizinho == Vizinho::Nenhum {
        return;
    }
    let mut contextos = Vec::with_capacity(ps.len());
    for (i, p) in ps.iter().enumerate() {
        let vizinho = |k: Option<usize>| {
            k.and_then(|k| ps.get(k))
                .filter(|v| v.secao == p.secao)
                .map(|v| v.texto.as_str())
        };
        let mut lados = Vec::new();
        if c.vizinho != Vizinho::Depois {
            if let Some(v) = vizinho(i.checked_sub(1)) {
                // O que a sobreposição já repetiu não entra de novo.
                let v = &v[..v.len() - crate::ver::sobreposicao(v, &p.texto)];
                lados.push(ponta(v, c.vizinho_tamanho, true, medir, regras));
            }
        }
        if c.vizinho != Vizinho::Antes {
            if let Some(v) = vizinho(Some(i + 1)) {
                let v = &v[crate::ver::sobreposicao(&p.texto, v)..];
                lados.push(ponta(v, c.vizinho_tamanho, false, medir, regras));
            }
        }
        lados.retain(|l| !l.is_empty());
        contextos.push(lados.join("\n…\n"));
    }
    for (p, x) in ps.iter_mut().zip(contextos) {
        p.contexto = x;
    }
}

/// As últimas (ou primeiras) frases inteiras que cabem em `max`; se nem uma cabe, a ponta dela.
fn ponta(t: &str, max: usize, fim: bool, medir: Medir, regras: &Regras) -> String {
    let t = t.trim();
    let mut partes = regras.frases(t);
    if fim {
        partes.reverse();
    }
    let (mut usado, mut soma) = (0, 0);
    for f in &partes {
        soma += medir(f);
        if soma > max {
            break;
        }
        usado += f.len();
    }
    if usado == 0 {
        let pedacos = partes.first().map(|f| regras.partir(f, max, medir));
        let pedacos = pedacos.unwrap_or_default();
        let p = if fim { pedacos.last() } else { pedacos.first() };
        return p.map(|p| p.trim().to_string()).unwrap_or_default();
    }
    let fatia = if fim {
        &t[t.len() - usado..]
    } else {
        &t[..usado]
    };
    fatia.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Um token por palavra.
    struct Palavras;

    impl Contador for Palavras {
        fn nome(&self) -> String {
            "palavras".into()
        }
        fn contar(&self, t: &str) -> usize {
            t.split_whitespace().count()
        }
        fn exato(&self) -> bool {
            true
        }
    }

    fn com(receita: &str, nome: &str, t: &str) -> Vec<Pedaco> {
        let c = Corte::ler(receita).unwrap();
        cortar(nome, t, &c, &Palavras, Regras::padrao())
    }

    #[test]
    fn abertura_de_cerca_enorme_nao_estoura_o_limite() {
        let t = format!("```{}\nlet a = 1;\nlet b = 2;\n```\n", "x ".repeat(600));
        for p in com("tokens:100;codigo", "a.md", &t) {
            assert!(Palavras.contar(&p.texto) <= 100, "{}", p.texto);
        }
    }

    #[test]
    fn a_receita_vai_e_volta() {
        for r in [
            "caracteres:800/120",
            "tokens:220/40;frases=2;tabelas;codigo;vizinho=ambos:40;semantico;modelo;tardio",
            "tokens:64/0;vizinho=antes:10",
        ] {
            assert_eq!(Corte::ler(r).unwrap().versao(), r);
        }
        assert_eq!(
            Corte::ler(" Tokens: 200 ; TABELAS").unwrap().versao(),
            "tokens:200/0;tabelas"
        );
        assert_eq!(Corte::padrao().versao(), "caracteres:800/120");
        for r in [
            "",
            "bytes:10",
            "tokens:x",
            "tokens:5",
            "tokens:900",
            "tokens:90/60",
            "tokens:90;oi",
            "tokens:90;vizinho=lado",
        ] {
            assert!(Corte::ler(r).is_err(), "{r}");
        }
    }

    #[test]
    fn o_padrao_e_o_corte_de_sempre() {
        let t = "# Título\n\n".to_string() + &"Uma frase qualquer do texto. ".repeat(90);
        let p = cortar("a.md", &t, &Corte::padrao(), &Palavras, Regras::padrao());
        assert_eq!(p, crate::pedacos(&t, 800, 120));
    }

    #[test]
    fn junta_por_tokens_e_repete_frases_inteiras() {
        let frases: Vec<String> = (0..40).map(|i| format!("Esta é a frase {i}.")).collect();
        let t = format!("# Um\n\n{}\n\n# Dois\n\nFim aqui.", frases.join(" "));
        let ps = com("tokens:32/10", "a.md", &t);
        assert!(ps.iter().all(|p| p.texto.split_whitespace().count() <= 32));
        assert!(frases
            .iter()
            .all(|f| ps.iter().any(|p| p.texto.contains(f))));
        let um: Vec<_> = ps.iter().filter(|p| p.secao == "Um").collect();
        for par in um.windows(2) {
            let ultima = par[0].texto.rsplit("Esta").next().unwrap();
            assert!(par[1].texto.starts_with("Esta") && par[1].texto.contains(ultima.trim()));
        }
        let dois = ps.last().unwrap();
        assert_eq!(
            (dois.secao.as_str(), dois.texto.as_str()),
            ("Dois", "# Dois\n\nFim aqui.")
        );
        assert!(ps.iter().enumerate().all(|(i, p)| p.posicao == i));
    }

    #[test]
    fn frase_gigante_pagina_e_minimo_de_frases() {
        let t = format!("{}\x0cOutra página.", "palavra ".repeat(100));
        let ps = com("tokens:32", "a.pdf", &t);
        assert!(ps.iter().all(|p| p.texto.split_whitespace().count() <= 32));
        assert_eq!(ps.last().unwrap().pagina, Some(2));
        assert_eq!(ps[0].pagina, Some(1));

        let t = "Aqui há oito palavras nesta frase bem curta. ".repeat(5);
        let ultimo = |r: &str| {
            com(r, "a", &t)
                .last()
                .unwrap()
                .texto
                .matches("Aqui")
                .count()
        };
        assert_eq!(ultimo("tokens:32"), 1);
        assert_eq!(ultimo("tokens:32;frases=2"), 2);
    }

    #[test]
    fn codigo_cercado_fica_cercado() {
        let corpo: Vec<String> = (0..60).map(|i| format!("    faz {i} coisa")).collect();
        let t = format!(
            "Texto antes.\n\n```text\n{}\n```\n\nDepois.",
            corpo.join("\n")
        );
        let ps = com("tokens:40/10", "a.md", &t);
        assert!(corpo.iter().all(|l| ps.iter().any(|p| p.texto.contains(l))));
        for p in &ps {
            assert_eq!(p.texto.matches("```").count() % 2, 0, "{}", p.texto);
            assert!(p.texto.split_whitespace().count() <= 40);
        }
    }

    #[test]
    fn contexto_dos_vizinhos_fica_na_secao() {
        let frases: Vec<String> = (0..24).map(|i| format!("Esta é a frase {i}.")).collect();
        let t = format!("# Um\n\n{}\n\n# Dois\n\nFim aqui.", frases.join(" "));
        let ps = com("tokens:32;vizinho=ambos:6", "a.md", &t);
        assert_eq!(ps[1].contexto.split("\n…\n").count(), 2);
        assert!(ps[0]
            .texto
            .ends_with(ps[1].contexto.split("\n…\n").next().unwrap()));
        assert_eq!(ps.last().unwrap().contexto, "");
        assert!(ps
            .iter()
            .all(|p| !p.texto.contains(&p.contexto) || p.contexto.is_empty()));
    }
}
