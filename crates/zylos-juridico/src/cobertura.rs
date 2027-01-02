//! Nenhuma peça esquecida (F92.2): compara a lista de peças dos autos com o que a resposta de
//! fato usou. A conta é feita aqui, sem modelo:
//!
//! - **usada**: a resposta traz entre aspas um trecho que existe na peça;
//! - **lida, nada a aproveitar**: o texto inteiro foi entregue ao modelo, e nada dele foi citado;
//! - **não lida**: o resto, com o motivo. Peça sem texto legível está sempre aqui.
//!
//! O trecho que existe em mais de uma peça (a contestação que transcreve a inicial) só conta para
//! a peça que a resposta aponta ao lado dele.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use regex::Regex;
use serde::Serialize;

use crate::autos::{Peca, Sistema};
use crate::hashes::sha256_hex;
use crate::normas::sem_acento;

/// Quanto texto uma parte leva. Fica abaixo do que o laço do agente entrega sem compactar.
pub const TETO_PARTE: usize = 8_000;
/// Citação mais curta que isto não prova nada.
const PALAVRAS_MINIMAS: usize = 3;
/// Até onde, depois do trecho, a indicação da peça ainda é dele.
const ALCANCE_DA_INDICACAO: usize = 80;

const SEM_TEXTO: &str = "sem texto legível (imagem ou digitalização)";
/// O motivo da peça em que falta ler a imagem de alguma página.
pub const POR_LER: &str = "as páginas em imagem ainda não foram lidas";

/// Linha antes do texto que veio do OCR (F114.3): a leitura pode trocar um número.
pub const LIDA_DA_IMAGEM: &str = "[lida da imagem: confira valores e datas no original]";
/// Linhas da página em imagem que ficou sem leitura.
pub const IMAGEM_POR_LER: &str =
    "[página em imagem ainda não lida: peça a leitura de novo para o programa continuar]";
pub const IMAGEM_SEM_LEITURA: &str = "[página em imagem que o programa não conseguiu ler]";
pub const IMAGEM_SEM_OCR: &str = "[página em imagem não lida: falta instalar o tesseract]";

pub fn lida_da_imagem(pagina: &str) -> bool {
    pagina.lines().any(|l| l == LIDA_DA_IMAGEM)
}

/// O aviso da página em imagem que ficou sem leitura.
fn aviso_de_imagem(pagina: &str) -> Option<&str> {
    let avisos = [IMAGEM_POR_LER, IMAGEM_SEM_LEITURA, IMAGEM_SEM_OCR];
    pagina.lines().find(|l| avisos.contains(l))
}

/// O programa não leu esta página: está vazia, ou é imagem e só o carimbo foi lido.
pub fn sem_leitura(pagina: &str) -> bool {
    pagina.trim().is_empty() || aviso_de_imagem(pagina).is_some()
}

/// Falta ler a imagem desta página, e pedir de novo resolve.
pub fn por_ler(pagina: &str) -> bool {
    aviso_de_imagem(pagina) == Some(IMAGEM_POR_LER)
}

/// Uma peça com o texto dela, venha do PDF dos autos ou do PJe.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PecaAutos {
    pub id: String,
    /// O nome que o sistema deu.
    pub titulo: Option<String>,
    /// `AAAA-MM-DD` ou `AAAA-MM-DDTHH:MM:SS`.
    pub data: Option<String>,
    /// A primeira página, contada de 1 nos autos (PDF) ou no documento (PJe).
    pub pagina_inicio: usize,
    /// Falso quando o documento não tem página de verdade (HTML, texto).
    pub paginado: bool,
    pub paginas: Vec<String>,
    /// Por que o texto não está à mão (não baixada, sigilosa, fora do PDF).
    pub falta: Option<String>,
    /// Outros ids com o mesmo conteúdo.
    pub iguais: Vec<String>,
}

impl PecaAutos {
    pub fn pagina_fim(&self) -> usize {
        self.pagina_inicio + self.paginas.len().saturating_sub(1)
    }

    /// Os ids por que a peça pode ser chamada.
    pub(crate) fn ids(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.id.as_str()).chain(self.iguais.iter().map(String::as_str))
    }

    pub fn tem_id(&self, id: &str) -> bool {
        self.ids().any(|i| i == id)
    }

    /// Páginas em que não há o que ler, fora as folhas de separação do eproc.
    pub fn paginas_sem_texto(&self) -> usize {
        self.paginas
            .iter()
            .filter(|p| !e_separacao(p) && !legivel(p))
            .count()
    }

    /// Por que esta peça não tem como ser lida, se não tem.
    pub fn impedimento(&self) -> Option<&str> {
        match &self.falta {
            Some(m) => Some(m),
            None if self.paginas.iter().any(|p| legivel(p)) => None,
            None if self.paginas.iter().any(|p| por_ler(p)) => Some(POR_LER),
            None => Some(SEM_TEXTO),
        }
    }

    /// As páginas desta peça que vieram do OCR.
    fn paginas_da_imagem(&self) -> Vec<String> {
        let paginas = self.paginas.iter().enumerate();
        paginas
            .filter(|(_, p)| lida_da_imagem(p))
            .map(|(i, _)| (self.pagina_inicio + i).to_string())
            .collect()
    }

    /// "id-123 (Contestação), págs. 4 a 9".
    pub fn nome(&self) -> String {
        let mut nome = self.id.clone();
        if let Some(titulo) = &self.titulo {
            nome.push_str(&format!(" ({titulo})"));
        }
        if self.paginado && !self.paginas.is_empty() {
            let (inicio, fim) = (self.pagina_inicio, self.pagina_fim());
            if fim == inicio {
                nome.push_str(&format!(", pág. {fim}"));
            } else {
                nome.push_str(&format!(", págs. {inicio} a {fim}"));
            }
        }
        if !self.iguais.is_empty() {
            nome.push_str(&format!(", igual a {}", self.iguais.join(", ")));
        }
        nome
    }
}

struct Padroes {
    rodape: Regex,
    linha_do_sistema: Regex,
    assinatura: Regex,
    data: Regex,
}

fn padroes() -> Option<&'static Padroes> {
    static P: OnceLock<Option<Padroes>> = OnceLock::new();
    P.get_or_init(|| {
        Some(Padroes {
            rodape: Regex::new(r"Num\. \d{7,10} - Pág\.?\s*\d*").ok()?,
            linha_do_sistema: Regex::new(
                r"(?i)^\s*(https?://|n[úu]mero do documento:|este documento foi gerado|c[óo]digo verificador|c[óo]digo crc|a autenticidade d|a confer[êe]ncia da autenticidade)",
            )
            .ok()?,
            assinatura: Regex::new(r"(?i)(assinado|assinatura) (eletronicamente|digitalmente|eletr[ôo]nica)").ok()?,
            data: Regex::new(r"\b(\d{2})/(\d{2})/(\d{4})(?:\s+(\d{2}:\d{2})(?::\d{2})?)?").ok()?,
        })
    })
    .as_ref()
}

fn e_separacao(pagina: &str) -> bool {
    pagina.contains("PÁGINA DE SEPARAÇÃO")
}

/// O texto da página sem o que o sistema do tribunal carimba nela. A página digitalizada também
/// traz o carimbo como texto, e ele não é conteúdo da peça.
pub fn sem_carimbo(pagina: &str) -> String {
    let Some(p) = padroes() else {
        return pagina.to_string();
    };
    if e_separacao(pagina) {
        return String::new();
    }
    let sem_rodape = p.rodape.replace_all(pagina, " ");
    let mut saida = String::with_capacity(sem_rodape.len());
    let mut linhas = sem_rodape.lines();
    while let Some(l) = linhas.next() {
        if p.linha_do_sistema.is_match(l) || l == LIDA_DA_IMAGEM || aviso_de_imagem(l).is_some() {
            continue;
        }
        if let Some(m) = p.assinatura.find(l) {
            saida.push_str(&l[..m.start()]);
            saida.push('\n');
            // O nome comprido joga a data da assinatura para a linha de baixo.
            if !p.data.is_match(l) {
                if let Some(seguinte) = linhas.next() {
                    if !p.data.is_match(seguinte) {
                        saida.push_str(seguinte);
                        saida.push('\n');
                    }
                }
            }
            continue;
        }
        saida.push_str(l);
        saida.push('\n');
    }
    saida
}

/// Há pelo menos uma palavra de verdade na página ("Cite-se." é um despacho inteiro).
fn legivel(pagina: &str) -> bool {
    let texto = sem_carimbo(pagina);
    let estranhos = texto
        .chars()
        .filter(|c| *c == '\u{fffd}' || ('\u{e000}'..='\u{f8ff}').contains(c))
        .count();
    let letras = texto.chars().filter(|c| c.is_alphabetic()).count();
    estranhos <= letras
        && palavras(&texto).iter().any(|p| {
            p.len() >= 4
                && p.bytes().all(|b| b.is_ascii_alphabetic())
                && p.bytes().any(|b| b"aeiou".contains(&b))
        })
}

fn palavras(texto: &str) -> Vec<String> {
    sem_acento(texto)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

/// `DD/MM/AAAA HH:MM` ou `AAAA-MM-DD...` em forma que se compara como texto.
pub fn data_ordenavel(bruta: &str) -> Option<String> {
    let b = bruta.trim();
    if let Some(c) = padroes()?.data.captures(b) {
        let hora = c.get(4).map_or("00:00", |h| h.as_str());
        let dia = format!("{}-{}-{}", &c[3], &c[2], &c[1]);
        chrono::NaiveDate::parse_from_str(&dia, "%Y-%m-%d").ok()?;
        return Some(format!("{dia}T{hora}:00"));
    }
    let dia = b.get(..10)?;
    chrono::NaiveDate::parse_from_str(dia, "%Y-%m-%d").ok()?;
    let hora = b.get(11..19).unwrap_or("00:00:00");
    Some(format!("{dia}T{hora}"))
}

/// As peças do PDF dos autos com o texto. Entram também a peça que consta do índice do PJe e não
/// tem página no arquivo, e as páginas com texto que não são de peça nenhuma. A capa e o índice,
/// que vêm antes da primeira peça, não são peça.
pub fn pecas_do_pdf(sistema: Sistema, pecas: &[Peca], paginas: &[String]) -> Vec<PecaAutos> {
    let das_paginas = |ini: usize, fim: usize| -> Vec<String> {
        paginas
            .get(ini.saturating_sub(1)..fim.min(paginas.len()))
            .unwrap_or_default()
            .to_vec()
    };
    let do_indice = if sistema == Sistema::Pje {
        crate::autos::indice_dos_autos(paginas)
    } else {
        Vec::new()
    };
    let mut v: Vec<PecaAutos> = pecas
        .iter()
        .map(|p| {
            let data = if sistema == Sistema::Eproc {
                paginas
                    .get(p.pagina_inicio.saturating_sub(1))
                    .and_then(|t| data_ordenavel(t))
            } else {
                do_indice
                    .iter()
                    .find(|e| p.id == e.id)
                    .and_then(|e| e.data.as_deref())
                    .and_then(data_ordenavel)
            };
            PecaAutos {
                id: p.id.clone(),
                titulo: p.titulo.clone(),
                data,
                pagina_inicio: p.pagina_inicio,
                paginado: true,
                paginas: das_paginas(p.pagina_inicio, p.pagina_fim),
                ..Default::default()
            }
        })
        .collect();
    for e in do_indice {
        if !pecas.iter().any(|p| p.id == e.id) {
            v.push(PecaAutos {
                data: e.data.as_deref().and_then(data_ordenavel),
                id: e.id,
                titulo: e.titulo,
                falta: Some("consta do índice, mas não tem página neste PDF".into()),
                ..Default::default()
            });
        }
    }
    let primeira = pecas.iter().map(|p| p.pagina_inicio).min().unwrap_or(1);
    let de_peca = |n: usize| {
        pecas
            .iter()
            .any(|p| (p.pagina_inicio..=p.pagina_fim).contains(&n))
    };
    let mut n = primeira;
    while n <= paginas.len() {
        if de_peca(n) {
            n += 1;
            continue;
        }
        let ini = n;
        while n <= paginas.len() && !de_peca(n) {
            n += 1;
        }
        v.push(PecaAutos {
            id: format!("pag-{ini}-{}", n - 1),
            titulo: Some("páginas sem peça identificada".into()),
            pagina_inicio: ini,
            paginado: true,
            paginas: das_paginas(ini, n - 1),
            ..Default::default()
        });
    }
    juntar_iguais(v)
}

/// Documento repetido conta uma vez: mesmo id, ou o mesmo texto com ids diferentes.
pub fn juntar_iguais(pecas: Vec<PecaAutos>) -> Vec<PecaAutos> {
    let mut v: Vec<PecaAutos> = Vec::with_capacity(pecas.len());
    let mut por_texto: BTreeMap<String, usize> = BTreeMap::new();
    for p in pecas {
        if v.iter().any(|x| x.tem_id(&p.id)) {
            continue;
        }
        // Página sem texto impede a comparação: a parte que não dá para ler pode ser outra.
        if p.impedimento().is_none() && p.paginas_sem_texto() == 0 {
            let texto: Vec<String> = p.paginas.iter().map(|t| sem_carimbo(t)).collect();
            let chave = sha256_hex(palavras(&texto.join("\n")).join(" ").as_bytes());
            if let Some(&i) = por_texto.get(&chave) {
                let igual: &mut PecaAutos = &mut v[i];
                igual.iguais.push(p.id);
                igual.iguais.extend(p.iguais);
                continue;
            }
            por_texto.insert(chave, v.len());
        }
        v.push(p);
    }
    v
}

/// O texto da peça em partes que cabem numa resposta de ferramenta, com a página marcada.
/// Sempre a mesma divisão para o mesmo texto.
pub fn partes(p: &PecaAutos) -> Vec<String> {
    if p.impedimento().is_some() {
        return Vec::new();
    }
    let mut v = Vec::new();
    let mut atual = String::new();
    let mut tamanho = 0;
    for (i, pagina) in p.paginas.iter().enumerate() {
        let marca = if p.paginado {
            format!("\n=== página {} ===\n", p.pagina_inicio + i)
        } else {
            "\n".to_string()
        };
        let texto = if legivel(pagina) || e_separacao(pagina) {
            pagina.trim_end()
        } else {
            aviso_de_imagem(pagina).unwrap_or("(sem texto legível: imagem ou digitalização)")
        };
        for pedaco in pedacos(texto) {
            let novo = marca.chars().count() + pedaco.chars().count();
            if tamanho > 0 && tamanho + novo > TETO_PARTE {
                v.push(std::mem::take(&mut atual));
                tamanho = 0;
            }
            atual.push_str(&marca);
            atual.push_str(pedaco);
            tamanho += novo;
        }
    }
    if !atual.is_empty() {
        v.push(atual);
    }
    v
}

/// Corta o texto comprido em pedaços, de preferência num espaço.
fn pedacos(texto: &str) -> Vec<&str> {
    let maximo = TETO_PARTE - 100;
    let mut v = Vec::new();
    let mut resto = texto;
    while let Some((limite, _)) = resto.char_indices().nth(maximo) {
        let corte = resto[..limite]
            .rfind(char::is_whitespace)
            .filter(|c| *c > limite / 2)
            .unwrap_or(limite);
        let (a, b) = resto.split_at(corte);
        v.push(a);
        resto = b;
    }
    v.push(resto);
    v
}

/// Uma parte entregue ao modelo.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Entrega {
    pub peca: String,
    pub parte: usize,
    /// Em quantas partes a peça estava dividida.
    pub de: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "estado", content = "motivo", rename_all = "snake_case")]
pub enum Estado {
    Usada,
    LidaSemAproveitar,
    NaoLida(String),
}

/// O estado de cada peça, na ordem da lista.
pub fn conferir(pecas: &[PecaAutos], entregas: &[Entrega], resposta: &str) -> Vec<Estado> {
    let usadas = usadas(pecas, resposta);
    pecas
        .iter()
        .enumerate()
        .map(|(i, p)| {
            if let Some(m) = p.impedimento() {
                return Estado::NaoLida(m.to_string());
            }
            if usadas.contains(&i) {
                return Estado::Usada;
            }
            let de = partes(p).len();
            let lidas: BTreeSet<usize> = entregas
                .iter()
                .filter(|e| e.de == de && (1..=de).contains(&e.parte) && p.tem_id(&e.peca))
                .map(|e| e.parte)
                .collect();
            match lidas.len() {
                0 => Estado::NaoLida("não foi aberta".into()),
                n if n < de => Estado::NaoLida(format!("lida só em parte ({n} de {de})")),
                _ => Estado::LidaSemAproveitar,
            }
        })
        .collect()
}

/// As peças de que a resposta cita um trecho que existe nelas.
fn usadas(pecas: &[PecaAutos], resposta: &str) -> BTreeSet<usize> {
    let fontes: Vec<Vec<String>> = pecas
        .iter()
        .map(|p| {
            if p.impedimento().is_some() {
                return Vec::new();
            }
            let texto: Vec<String> = p.paginas.iter().map(|t| sem_carimbo(t)).collect();
            procuravel(&texto.join("\n")).to_vec()
        })
        .collect();
    let mut v = BTreeSet::new();
    for c in citacoes(resposta) {
        let em: Vec<usize> = (0..pecas.len())
            .filter(|&i| {
                let titulo = pecas[i].titulo.as_deref().map(palavras);
                titulo.as_ref() != Some(&palavras(&c.trecho))
                    && fontes[i].iter().any(|f| contem(f, &c.trecho))
            })
            .collect();
        match em.as_slice() {
            [] => {}
            [uma] => {
                v.insert(*uma);
            }
            varias => {
                if let Some(i) = indicada(pecas, &c) {
                    if varias.contains(&i) {
                        v.insert(i);
                    }
                }
            }
        }
    }
    v
}

/// O texto em palavras separadas por um espaço, para o [`contem`]: com a palavra partida no fim da
/// linha e com ela emendada.
pub(crate) fn procuravel(texto: &str) -> [String; 2] {
    [texto, &emendar(texto)].map(|t| format!(" {} ", palavras(t).join(" ")))
}

fn emendar(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut resto = texto;
    while let Some(i) = resto.find("-\n") {
        saida.push_str(&resto[..i]);
        resto = resto[i + 2..].trim_start();
    }
    saida + resto
}

/// `fonte` vem de [`procuravel`]. Os cortes (`...`) têm de estar em ordem.
pub(crate) fn contem(fonte: &str, trecho: &str) -> bool {
    contem_igual(fonte, trecho) || contem_adaptado(fonte, trecho)
}

/// 297: citação ajustada entre colchetes. `decret[ou]` vale qualquer final de palavra, `[D]ecretou`
/// é a mesma palavra, e `[a ré]` solto é acréscimo de quem cita, que conta como corte. O que fica
/// fora dos colchetes tem de bastar como citação.
fn contem_adaptado(fonte: &str, trecho: &str) -> bool {
    static COLCHETES: OnceLock<Option<Regex>> = OnceLock::new();
    let Some(colchetes) =
        COLCHETES.get_or_init(|| Regex::new(r"(\p{L}*)\[([^\[\]]*)\](\p{L}*)").ok())
    else {
        return false;
    };
    if !colchetes.is_match(trecho) {
        return false;
    }
    // Daqui em diante, `*` marca a palavra de final livre.
    let limpo = trecho.replace('*', " ").replace('…', "...");
    let ajustado =
        colchetes.replace_all(&limpo, |c: &regex::Captures| match (&c[1], &c[2], &c[3]) {
            ("", _, "") => " ... ".to_string(),
            ("", dentro, depois) => format!("{dentro}{depois}"),
            (antes, _, _) => format!("{antes}*"),
        });
    let mut total = 0;
    let pedacos: Vec<String> = sem_acento(&ajustado)
        .split("...")
        .map(|pedaco| {
            let palavras: Vec<String> = pedaco
                .split(|c: char| !c.is_alphanumeric() && c != '*')
                .filter(|p| p.contains(char::is_alphanumeric))
                .map(|p| p.replace('*', "[^ ]*"))
                .collect();
            total += palavras.len();
            palavras.join(" ")
        })
        .filter(|p| !p.is_empty())
        .collect();
    total >= PALAVRAS_MINIMAS
        && Regex::new(&format!(" {} ", pedacos.join(" (?:.* )?"))).is_ok_and(|r| r.is_match(fonte))
}

fn contem_igual(fonte: &str, trecho: &str) -> bool {
    let trecho = trecho.replace('…', "...");
    let mut desde = 0;
    let mut algum = false;
    for pedaco in trecho.split("...").map(palavras).filter(|p| !p.is_empty()) {
        let alvo = format!(" {} ", pedaco.join(" "));
        let Some(i) = fonte[desde..].find(&alvo) else {
            return false;
        };
        // O espaço do fim serve de começo para o próximo pedaço.
        desde += i + alvo.len() - 1;
        algum = true;
    }
    algum
}

struct Citacao {
    trecho: String,
    antes: String,
    depois: String,
}

/// Os trechos entre aspas e os blocos `>`, com o texto do parágrafo em volta.
fn citacoes(resposta: &str) -> Vec<Citacao> {
    let mut v = Vec::new();
    let mut guardar = |trecho: &str, antes: &str, depois: &str| {
        if palavras(trecho).len() >= PALAVRAS_MINIMAS {
            v.push(Citacao {
                trecho: trecho.to_string(),
                antes: antes.to_string(),
                depois: depois.to_string(),
            });
        }
    };
    let resposta = resposta.replace("\r\n", "\n");
    let mut anterior = "";
    for paragrafo in resposta.split("\n\n") {
        let bloco: Vec<&str> = paragrafo
            .lines()
            .filter_map(|l| l.trim_start().strip_prefix('>'))
            .collect();
        if !bloco.is_empty() {
            // A última linha do bloco costuma ser só a indicação da peça.
            let fora: Vec<&str> = paragrafo
                .lines()
                .filter(|l| !l.trim_start().starts_with('>'))
                .collect();
            let fora = fora.join("\n");
            let inteiro = bloco.join("\n");
            // "Na contestação (id-2):" costuma vir no parágrafo de cima.
            guardar(&inteiro, anterior, &fora);
            for l in &bloco {
                guardar(l, anterior, &format!("{inteiro}\n{fora}"));
            }
        }
        anterior = paragrafo;
        let mut inicio = 0;
        while let Some(i) = paragrafo[inicio..].find(['"', '“', '«']) {
            let abre = inicio + i;
            let Some(aspa) = paragrafo[abre..].chars().next() else {
                break;
            };
            let fecha = match aspa {
                '“' => '”',
                '«' => '»',
                _ => '"',
            };
            let dentro = abre + aspa.len_utf8();
            let Some(fim) = paragrafo[dentro..].find(fecha) else {
                break;
            };
            let depois = dentro + fim + fecha.len_utf8();
            guardar(
                &paragrafo[dentro..dentro + fim],
                &paragrafo[..abre],
                &paragrafo[depois..],
            );
            inicio = depois;
        }
    }
    v
}

/// A peça apontada junto do trecho: a primeira logo depois dele; senão, a última antes.
fn indicada(pecas: &[PecaAutos], c: &Citacao) -> Option<usize> {
    let mencoes = |texto: &str| -> Vec<(usize, usize)> {
        let texto = sem_acento(texto);
        let mut v: Vec<(usize, usize)> = pecas
            .iter()
            .enumerate()
            .flat_map(|(i, p)| p.ids().map(move |id| (i, id)))
            .flat_map(|(i, id)| onde_menciona(&texto, id).into_iter().map(move |o| (o, i)))
            .collect();
        v.sort_unstable();
        v
    };
    let perto: String = c.depois.chars().take(ALCANCE_DA_INDICACAO).collect();
    mencoes(&perto)
        .first()
        .or(mencoes(&c.antes).last())
        .map(|(_, i)| *i)
}

/// Onde o texto fala do id: "id-123", "id. 123", "evento 5", "1g-1001".
fn onde_menciona(texto: &str, id: &str) -> Vec<usize> {
    let id = id.to_lowercase();
    let formas = match id.split_once('-') {
        Some(("ev", n)) => vec![id.clone(), format!("evento {n}"), format!("ev. {n}")],
        Some(("id" | "1g" | "2g", n)) => vec![
            id.clone(),
            format!("id {n}"),
            format!("id. {n}"),
            format!("id: {n}"),
        ],
        _ => vec![id.clone()],
    };
    let borda = |c: Option<char>| !c.is_some_and(char::is_alphanumeric);
    formas
        .iter()
        .flat_map(|f| {
            texto.match_indices(f.as_str()).filter(|(i, _)| {
                borda(texto[..*i].chars().next_back()) && borda(texto[i + f.len()..].chars().next())
            })
        })
        .map(|(i, _)| i)
        .collect()
}

/// O quadro que acompanha a resposta: a conta e as peças que a pessoa precisa saber.
pub fn quadro(pecas: &[PecaAutos], estados: &[Estado]) -> String {
    let nomes = |quais: &dyn Fn(&Estado) -> bool| -> Vec<&PecaAutos> {
        pecas
            .iter()
            .zip(estados)
            .filter(|(_, e)| quais(e))
            .map(|(p, _)| p)
            .collect()
    };
    let usadas = nomes(&|e| *e == Estado::Usada).len();
    let lidas = nomes(&|e| *e == Estado::LidaSemAproveitar);
    let nao_lidas = pecas.len() - usadas - lidas.len();
    let mut s = format!(
        "**Conferência das peças** (feita pelo programa): {} ao todo, {usadas} citada(s) na resposta, {} lida(s) sem nada a aproveitar, {nao_lidas} não lida(s).\n",
        pecas.len(),
        lidas.len()
    );
    if nao_lidas > 0 {
        s.push_str("\nNão lidas:\n");
        for (p, e) in pecas.iter().zip(estados) {
            if let Estado::NaoLida(motivo) = e {
                s.push_str(&format!("- {}: {motivo}\n", p.nome()));
            }
        }
    }
    if !lidas.is_empty() {
        s.push_str("\nLidas, sem nada a aproveitar:\n");
        for p in &lidas {
            s.push_str(&format!("- {}\n", p.nome()));
        }
    }
    let falhas: Vec<String> = pecas
        .iter()
        .zip(estados)
        .filter(|(p, e)| !matches!(e, Estado::NaoLida(_)) && p.paginas_sem_texto() > 0)
        .map(|(p, _)| format!("- {}: {} página(s)\n", p.nome(), p.paginas_sem_texto()))
        .collect();
    if !falhas.is_empty() {
        s.push_str("\nCom páginas em imagem, que não foram lidas:\n");
        s.extend(falhas);
    }
    s.push_str(&lidas_da_imagem(pecas, estados));
    s
}

/// Quais páginas das peças lidas vieram do OCR; vazio se nenhuma.
pub fn lidas_da_imagem(pecas: &[PecaAutos], estados: &[Estado]) -> String {
    let linhas: String = pecas
        .iter()
        .zip(estados)
        .filter(|(_, e)| !matches!(e, Estado::NaoLida(_)))
        .map(|(p, _)| (p, p.paginas_da_imagem()))
        .filter(|(_, paginas)| !paginas.is_empty())
        .map(|(p, paginas)| {
            let (nome, paginas) = (p.nome(), paginas.join(", "));
            // O nome já diz a página, na peça de uma só.
            if nome.ends_with(&format!("pág. {paginas}")) {
                format!("- {nome}\n")
            } else {
                format!("- {nome}: pág. {paginas}\n")
            }
        })
        .collect();
    if linhas.is_empty() {
        return linhas;
    }
    format!("\nPáginas lidas da imagem (confira valores e datas no original):\n{linhas}")
}

#[cfg(test)]
mod testes;
