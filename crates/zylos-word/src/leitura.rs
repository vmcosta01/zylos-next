//! Lê o Word como ele é: alterações marcadas, comentários, notas e números (F83.1).

use crate::figura::{self, Figura};
use crate::numeracao::{Contador, Numeracao};
use crate::pacote::Pacote;
use crate::xml::Elemento;
use std::collections::HashMap;

/// Quem fez a alteração e quando (data ISO do Word, se houver).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Autoria {
    pub autor: String,
    pub data: Option<String>,
}
/// O que o controle de alterações e a formatação dizem de um trecho.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Marca {
    pub incluido: Option<Autoria>,
    pub excluido: Option<Autoria>,
    pub movido: bool,
    pub oculto: bool,
    pub riscado: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pedaco {
    Texto { texto: String, marca: Marca },
    Comentario { autoria: Autoria, texto: String },
    Nota { numero: usize, texto: String },
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Paragrafo {
    pub numero: Option<String>,
    pub numero_antes: Option<String>,
    pub titulo: Option<usize>,
    pub pedacos: Vec<Pedaco>,
    pub fim: Marca,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bloco {
    Paragrafo(Paragrafo),
    Linha {
        celulas: Vec<Vec<Paragrafo>>,
        marca: Marca,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Documento {
    pub blocos: Vec<Bloco>,
    pub formatacao: usize,
}

/// Lê o documento inteiro a partir do pacote.
pub fn ler(p: &Pacote) -> Result<Documento, String> {
    ler_corpo(p, None).map(|(d, _)| d)
}

/// O documento com uma vaga no texto para cada figura, e as figuras na ordem das vagas (34.7).
pub fn ler_com_figuras(p: &Pacote) -> Result<(Documento, Vec<Figura>), String> {
    let relacoes = p.xml("word/_rels/document.xml.rels")?;
    let figuras = Figuras {
        pacote: p,
        relacoes: figura::relacoes(relacoes.as_ref().map(|x| &x.raiz), "word"),
        achadas: Vec::new(),
    };
    ler_corpo(p, Some(figuras))
}

fn ler_corpo(p: &Pacote, figuras: Option<Figuras<'_>>) -> Result<(Documento, Vec<Figura>), String> {
    let doc = p
        .xml("word/document.xml")?
        .ok_or("falta word/document.xml")?;
    let raiz = &doc.raiz;
    if raiz.nome != "w:document" {
        return Err("word/document.xml não é um documento do Word".to_string());
    }
    let corpo = raiz
        .filho("w:body")
        .ok_or("word/document.xml não tem corpo")?;
    let numeros = p.xml("word/numbering.xml")?;
    let estilos = p.xml("word/styles.xml")?;
    let num = Numeracao::ler(
        numeros.as_ref().map(|x| &x.raiz),
        estilos.as_ref().map(|x| &x.raiz),
    );
    let mut leitor = Leitor {
        num: &num,
        aceito: Contador::default(),
        recusado: Contador::default(),
        comentarios: textos(p, "word/comments.xml")?,
        notas: textos(p, "word/footnotes.xml")?,
        finais: textos(p, "word/endnotes.xml")?,
        vistas: 0,
        figuras,
    };
    let mut documento = Documento::default();
    leitor.blocos(corpo, &Marca::default(), &mut documento.blocos);
    documento.formatacao = mudancas_de_formatacao(corpo);
    let achadas = leitor.figuras.map(|f| f.achadas).unwrap_or_default();
    Ok((documento, achadas))
}

/// As figuras achadas até agora, quando quem lê quer saber delas.
struct Figuras<'a> {
    pacote: &'a Pacote,
    relacoes: HashMap<String, String>,
    achadas: Vec<Figura>,
}

impl Figuras<'_> {
    /// A vaga da figura no texto; `None` quando o desenho não é figura (forma, caixa de texto).
    fn vaga(&mut self, desenho: &Elemento) -> Option<String> {
        let parte = |c: &str| self.pacote.xml(c).ok().flatten().map(|x| x.raiz);
        let f = figura::ler(desenho, &self.relacoes, &parte)?;
        self.achadas.push(f);
        Some(format!("\u{FFFC}{}\u{FFFC}", self.achadas.len() - 1))
    }
}

/// Estado da leitura do documento.
struct Leitor<'a> {
    num: &'a Numeracao,
    aceito: Contador,
    recusado: Contador,
    comentarios: HashMap<String, (Autoria, String)>,
    notas: HashMap<String, (Autoria, String)>,
    finais: HashMap<String, (Autoria, String)>,
    vistas: usize,
    figuras: Option<Figuras<'a>>,
}

impl Leitor<'_> {
    /// Monta os blocos de um elemento pai, recursivamente.
    fn blocos(&mut self, pai: &Elemento, marca: &Marca, saida: &mut Vec<Bloco>) {
        for filho in pai.elementos() {
            match filho.nome.as_str() {
                "w:p" => saida.push(Bloco::Paragrafo(self.paragrafo(filho, marca))),
                "w:tbl" => self.tabela(filho, marca, saida),
                "w:sdt" | "w:sdtContent" | "w:customXml" => self.blocos(filho, marca, saida),
                "w:ins" | "w:moveTo" | "w:del" | "w:moveFrom" => {
                    self.blocos(filho, &com_revisao(marca, filho), saida);
                }
                _ => {}
            }
        }
    }

    /// Lê uma tabela: cada w:tr vira uma Linha.
    fn tabela(&mut self, tbl: &Elemento, marca: &Marca, saida: &mut Vec<Bloco>) {
        for filho in tbl.elementos() {
            match filho.nome.as_str() {
                "w:tr" => self.linha(filho, marca, saida),
                "w:sdt" | "w:sdtContent" | "w:customXml" => self.tabela(filho, marca, saida),
                _ => {}
            }
        }
    }

    /// Lê uma linha de tabela, com suas células.
    fn linha(&mut self, tr: &Elemento, marca: &Marca, saida: &mut Vec<Bloco>) {
        let mut marca_linha = marca.clone();
        for revisao in tr.filho("w:trPr").into_iter().flat_map(Elemento::elementos) {
            marca_linha = com_revisao(&marca_linha, revisao);
        }
        let mut celulas: Vec<Vec<Paragrafo>> = Vec::new();
        self.celulas(tr, &marca_linha, &mut celulas);
        saida.push(Bloco::Linha {
            celulas,
            marca: marca_linha,
        });
    }

    /// As células da linha, também as que estão dentro de um campo de preencher.
    fn celulas(&mut self, pai: &Elemento, marca: &Marca, saida: &mut Vec<Vec<Paragrafo>>) {
        for filho in pai.elementos() {
            match filho.nome.as_str() {
                "w:tc" => {
                    let mut blocos = Vec::new();
                    self.blocos(filho, marca, &mut blocos);
                    let paragrafos = blocos.into_iter().flat_map(|b| match b {
                        Bloco::Paragrafo(p) => vec![p],
                        Bloco::Linha { celulas, .. } => celulas.into_iter().flatten().collect(),
                    });
                    saida.push(paragrafos.collect());
                }
                "w:sdt" | "w:sdtContent" | "w:customXml" => self.celulas(filho, marca, saida),
                _ => {}
            }
        }
    }

    /// Monta um Paragrafo a partir de um w:p.
    fn paragrafo(&mut self, p: &Elemento, marca: &Marca) -> Paragrafo {
        let ppr = p.filho("w:pPr");
        let mut fim = marca.clone();
        let marcas = ppr.and_then(|ppr| ppr.filho("w:rPr"));
        for revisao in marcas.into_iter().flat_map(Elemento::elementos) {
            fim = com_revisao(&fim, revisao);
        }
        let antigo = ppr
            .and_then(|ppr| ppr.filho("w:pPrChange"))
            .and_then(|m| m.filho("w:pPr"));
        let mut paragrafo = Paragrafo {
            titulo: self.num.titulo_de(ppr),
            ..Default::default()
        };
        if fim.excluido.is_none() {
            if let Some((num, nivel)) = self.num.lista_de(ppr) {
                paragrafo.numero = self.aceito.proximo(self.num, &num, nivel);
            }
        }
        if fim.incluido.is_none() {
            if let Some((num, nivel)) = self.num.lista_de(antigo.or(ppr)) {
                paragrafo.numero_antes = self.recusado.proximo(self.num, &num, nivel);
            }
        }
        paragrafo.fim = fim;
        self.conteudo(p, marca, &mut paragrafo.pedacos);
        paragrafo
    }

    /// Lê o conteúdo de um parágrafo, recursivamente.
    fn conteudo(&mut self, pai: &Elemento, marca: &Marca, pedacos: &mut Vec<Pedaco>) {
        for filho in pai.elementos() {
            match filho.nome.as_str() {
                "w:r" => self.trecho(filho, marca, pedacos),
                "w:ins" | "w:moveTo" | "w:del" | "w:moveFrom" => {
                    self.conteudo(filho, &com_revisao(marca, filho), pedacos);
                }
                "w:hyperlink" | "w:smartTag" | "w:sdt" | "w:sdtContent" | "w:customXml"
                | "w:fldSimple" | "w:dir" | "w:bdo" => {
                    self.conteudo(filho, marca, pedacos);
                }
                "m:oMath" => adicionar(pedacos, em_linha(filho), marca),
                "m:oMathPara" => adicionar(pedacos, em_destaque(filho), marca),
                "mc:AlternateContent" => {
                    if let Some(neto) = escolha(filho) {
                        self.conteudo(neto, marca, pedacos);
                    }
                }
                _ => {}
            }
        }
    }

    /// Lê um w:r e acrescenta o que há nele.
    fn trecho(&mut self, r: &Elemento, marca: &Marca, pedacos: &mut Vec<Pedaco>) {
        let mut m = marca.clone();
        if let Some(rpr) = r.filho("w:rPr") {
            m.oculto |= ligado(rpr.filho("w:vanish"));
            m.riscado |= ligado(rpr.filho("w:strike")) || ligado(rpr.filho("w:dstrike"));
        }
        for filho in r.elementos() {
            match filho.nome.as_str() {
                "w:commentReference" => {
                    if let Some((autoria, texto)) = por_id(&self.comentarios, filho) {
                        pedacos.push(Pedaco::Comentario { autoria, texto });
                    }
                }
                "w:footnoteReference" => self.nota(por_id(&self.notas, filho), pedacos),
                "w:endnoteReference" => self.nota(por_id(&self.finais, filho), pedacos),
                "mc:AlternateContent" | "w:drawing" | "w:pict" | "w:object" => {
                    let desenho = match filho.nome.as_str() {
                        "mc:AlternateContent" => escolha(filho),
                        _ => Some(filho),
                    };
                    let vaga = desenho.and_then(|d| self.figuras.as_mut()?.vaga(d));
                    // A versão escolhida pode trazer só texto, sem desenho.
                    let texto = match filho.nome.as_str() {
                        "mc:AlternateContent" => desenho.map(texto_vivo).unwrap_or_default(),
                        _ => caixas_de_texto(filho),
                    };
                    adicionar(pedacos, texto, &m);
                    adicionar(pedacos, vaga.unwrap_or_default(), &m);
                }
                _ => adicionar(pedacos, texto_simples(filho), &m),
            }
        }
    }

    fn nota(&mut self, nota: Option<(Autoria, String)>, pedacos: &mut Vec<Pedaco>) {
        if let Some((_, texto)) = nota {
            self.vistas += 1;
            pedacos.push(Pedaco::Nota {
                numero: self.vistas,
                texto,
            });
        }
    }
}

/// Equação no meio da frase, entre `$`. Antes ela sumia do texto, sem aviso.
fn em_linha(e: &Elemento) -> String {
    cercada(e, "$")
}

/// Equação em destaque, num parágrafo só dela.
fn em_destaque(e: &Elemento) -> String {
    cercada(e, "$$")
}

fn cercada(e: &Elemento, cerca: &str) -> String {
    let latex = crate::equacao::latex(e);
    if latex.trim().is_empty() {
        return String::new();
    }
    format!("{cerca}{}{cerca}", latex.trim())
}

/// O texto de um item de dentro do w:r; vazio se não é texto.
fn texto_simples(item: &Elemento) -> String {
    match item.nome.as_str() {
        "w:t" | "w:delText" => item.texto(),
        "w:tab" => "\t".to_string(),
        "w:br" | "w:cr" => "\n".to_string(),
        "w:noBreakHyphen" => "-".to_string(),
        "w:sym" => simbolo(item).map(String::from).unwrap_or_default(),
        "w:drawing" | "w:pict" | "w:object" => caixas_de_texto(item),
        "mc:AlternateContent" => escolha(item).map(texto_vivo).unwrap_or_default(),
        // A guia de pronúncia fica de fora: o texto é o da base.
        "w:ruby" => item.filho("w:rubyBase").map(texto_vivo).unwrap_or_default(),
        _ => String::new(),
    }
}

/// O caractere de um w:sym. De U+F000 em diante o desenho depende da fonte:
/// o que não conhecemos sai como "�", para ninguém ler um sinal pelo outro.
fn simbolo(item: &Elemento) -> Option<char> {
    let n = u32::from_str_radix(&item.attr("w:char")?, 16).ok()?;
    if n < 0xF000 {
        return char::from_u32(n);
    }
    let conhecido = match item
        .attr("w:font")
        .unwrap_or_default()
        .to_lowercase()
        .as_str()
    {
        "symbol" => da_fonte_symbol(n - 0xF000),
        "wingdings" => da_fonte_wingdings(n - 0xF000),
        _ => None,
    };
    Some(conhecido.unwrap_or(char::REPLACEMENT_CHARACTER))
}

/// Os sinais da fonte Symbol que aparecem em contrato; "n°" costuma vir assim.
fn da_fonte_symbol(codigo: u32) -> Option<char> {
    Some(match codigo {
        0xA2 => '′',
        0xA3 => '≤',
        0xB0 => '°',
        0xB1 => '±',
        0xB2 => '″',
        0xB3 => '≥',
        0xB4 => '×',
        0xB7 => '•',
        0xB8 => '÷',
        0xB9 => '≠',
        0xBC => '…',
        0xD2 | 0xE2 => '®',
        0xD3 | 0xE3 => '©',
        0xD4 | 0xE4 => '™',
        _ => return None,
    })
}

/// Caixas marcadas ou não, que dizem qual opção vale, e os marcadores de lista.
fn da_fonte_wingdings(codigo: u32) -> Option<char> {
    Some(match codigo {
        0x6F | 0xA8 => '☐',
        0xA7 | 0xD8 => '•',
        0xFB => '✗',
        0xFC => '✓',
        0xFD => '☒',
        0xFE => '☑',
        _ => return None,
    })
}

/// Acrescenta o texto, juntando com o anterior se a marca é a mesma.
fn adicionar(pedacos: &mut Vec<Pedaco>, novo: String, m: &Marca) {
    if novo.is_empty() {
        return;
    }
    if let Some(Pedaco::Texto { texto, marca }) = pedacos.last_mut() {
        if marca == m {
            texto.push_str(&novo);
            return;
        }
    }
    pedacos.push(Pedaco::Texto {
        texto: novo,
        marca: m.clone(),
    });
}

/// A marca somada à revisão `e` (w:ins, w:del, w:moveTo ou w:moveFrom); outro elemento não muda.
fn com_revisao(marca: &Marca, e: &Elemento) -> Marca {
    let mut m = marca.clone();
    match e.nome.as_str() {
        "w:ins" | "w:moveTo" => m.incluido = Some(autoria_de(e)),
        "w:del" | "w:moveFrom" => m.excluido = Some(autoria_de(e)),
        _ => return m,
    }
    m.movido |= e.nome.starts_with("w:move");
    m
}

/// O mesmo conteúdo vem em duas versões (nova e para Word antigo): lê uma só.
fn escolha(alternativa: &Elemento) -> Option<&Elemento> {
    alternativa
        .filho("mc:Choice")
        .or_else(|| alternativa.filho("mc:Fallback"))
}

fn por_id(
    mapa: &HashMap<String, (Autoria, String)>,
    referencia: &Elemento,
) -> Option<(Autoria, String)> {
    mapa.get(&referencia.attr("w:id")?).cloned()
}

/// Os textos de uma parte de comentários ou notas, por w:id.
fn textos(p: &Pacote, parte: &str) -> Result<HashMap<String, (Autoria, String)>, String> {
    let Some(xml) = p.xml(parte)? else {
        return Ok(HashMap::new());
    };
    Ok(xml
        .raiz
        .elementos()
        .filter_map(|e| Some((e.attr("w:id")?, (autoria_de(e), texto_de_paragrafos(e)))))
        .collect())
}

/// Quantas mudanças só de formatação há dentro do elemento.
fn mudancas_de_formatacao(e: &Elemento) -> usize {
    e.elementos()
        .map(|f| usize::from(f.nome.ends_with("PrChange")) + mudancas_de_formatacao(f))
        .sum()
}

/// Autoria de um elemento: w:author e w:date.
fn autoria_de(el: &Elemento) -> Autoria {
    let autor = el.attr("w:author").unwrap_or_default();
    let autor = if autor.is_empty() {
        "autor não informado".to_string()
    } else {
        autor
    };
    Autoria {
        autor,
        data: el.attr("w:date"),
    }
}

/// Se um elemento de formatação está ligado.
fn ligado(el: Option<&Elemento>) -> bool {
    match el {
        None => false,
        Some(e) => match e.attr("w:val").as_deref() {
            None => true,
            Some("0") | Some("false") | Some("off") => false,
            _ => true,
        },
    }
}

/// O texto dos w:p de dentro, também os de tabela, unidos por espaço, sem o que foi excluído.
fn texto_de_paragrafos(el: &Elemento) -> String {
    let partes: Vec<String> = el
        .elementos()
        .map(|f| match f.nome.as_str() {
            "w:p" => texto_vivo(f).trim().to_string(),
            "w:del" | "w:moveFrom" => String::new(),
            _ => texto_de_paragrafos(f),
        })
        .filter(|t| !t.is_empty())
        .collect();
    partes.join(" ")
}

fn texto_vivo(el: &Elemento) -> String {
    el.elementos()
        .map(|f| match f.nome.as_str() {
            "w:del" | "w:moveFrom" | "w:delText" => String::new(),
            "w:r" | "w:ins" | "w:moveTo" | "w:hyperlink" | "w:smartTag" | "w:sdt"
            | "w:sdtContent" | "w:fldSimple" => texto_vivo(f),
            _ => texto_simples(f),
        })
        .collect()
}

/// O texto de cada caixa de texto que houver dentro do elemento: um grupo de formas tem várias.
fn caixas_de_texto(el: &Elemento) -> String {
    el.elementos()
        .map(|f| match f.nome.as_str() {
            "w:txbxContent" => match texto_de_paragrafos(f) {
                t if t.is_empty() => t,
                t => format!("[caixa de texto: {t}]"),
            },
            "mc:AlternateContent" => escolha(f).map(caixas_de_texto).unwrap_or_default(),
            _ => caixas_de_texto(f),
        })
        .collect()
}
