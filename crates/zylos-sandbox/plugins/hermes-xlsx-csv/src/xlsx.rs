//! A conversão em si, sem nada de WebAssembly (dá para testar nativo).

use std::collections::{BTreeMap, HashMap, HashSet};

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use serde_json::{json, Value};

pub use crate::zip::Zip;

type Erro = (String, String);

fn erro(tipo: &str, mensagem: impl Into<String>) -> Erro {
    (tipo.to_string(), mensagem.into())
}

pub fn arquivo_invalido() -> Erro {
    erro("ArquivoInvalidoError", "não é uma planilha .xlsx")
}

fn nao_suportado(o_que: &str) -> Erro {
    erro(
        "NaoSuportadoError",
        format!("{o_que} ainda não foi portado"),
    )
}

/// Entrada → `{"csv", "aba", "linhas"}`, com os mesmos erros do adaptador da gravação.
/// Base64 estrito e canônico, como o `validate=True` + re-codificação do adaptador.
pub fn base64_canonico(s: &str) -> Option<Vec<u8>> {
    base64(s)
}

pub fn converter(entrada: &Value) -> Result<Value, Erro> {
    let invalida = |m: &str| erro("EntradaInvalidaError", m);
    let obj = entrada.as_object();
    let b64 = obj
        .and_then(|o| o.get("arquivo_b64"))
        .and_then(Value::as_str)
        .ok_or_else(|| invalida("arquivo_b64 é obrigatório"))?;
    let dados = base64(b64).ok_or_else(|| invalida("arquivo_b64 não é base64"))?;
    let obj = obj.expect("já conferido");
    let aba = match obj.get("aba") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(s.clone()),
        Some(_) => return Err(invalida("aba precisa ser texto")),
    };
    let delimitador = match obj.get("delimitador") {
        None => ',',
        Some(Value::String(s)) if s.chars().count() == 1 => s.chars().next().expect("1 char"),
        Some(_) => return Err(invalida("delimitador precisa ser um caractere")),
    };
    let so_valores = match obj.get("so_valores") {
        None => false,
        Some(Value::Bool(b)) => *b,
        Some(_) => return Err(invalida("so_valores precisa ser true ou false")),
    };

    let livro = Livro::abrir(&dados)?;
    let (titulo, caminho) = match aba.as_deref() {
        Some(nome) if !nome.is_empty() => livro
            .abas
            .iter()
            .find(|(t, _)| t == nome)
            .cloned()
            .ok_or_else(|| erro("AbaNaoEncontradaError", format!("a aba {nome} não existe")))?,
        _ => livro
            .abas
            .get(livro.ativa)
            .cloned()
            .ok_or_else(arquivo_invalido)?,
    };
    let xml = livro.zip.ler_texto(&caminho).ok_or_else(arquivo_invalido)?;
    let celulas = ler_aba(&xml, &livro, so_valores)?;
    let mut csv = String::new();
    let mut linhas = 0usize;
    if !celulas.is_empty() {
        let max_linha = celulas.keys().map(|k| k.0).max().unwrap_or(1);
        let max_col = celulas.keys().map(|k| k.1).max().unwrap_or(1);
        for l in 1..=max_linha {
            let campos: Vec<String> = (1..=max_col)
                .map(|c| celulas.get(&(l, c)).map(texto).unwrap_or_default())
                .collect();
            escrever_linha(&mut csv, &campos, delimitador);
            linhas += 1;
        }
    }
    Ok(json!({"csv": csv, "aba": titulo, "linhas": linhas}))
}

// ---------------------------------------------------------------------------------------
// base64 (só aceita a forma canônica, como o adaptador)

pub fn base64(s: &str) -> Option<Vec<u8>> {
    const ALFA: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let b = s.as_bytes();
    if !b.len().is_multiple_of(4) {
        return None;
    }
    let valor = |c: u8| ALFA.iter().position(|&a| a == c).map(|p| p as u32);
    let mut out = Vec::with_capacity(b.len() / 4 * 3);
    for (i, bloco) in b.chunks(4).enumerate() {
        let ultimo = i == b.len() / 4 - 1;
        let pads = bloco.iter().rev().take_while(|&&c| c == b'=').count();
        if pads > 2 || (pads > 0 && !ultimo) {
            return None;
        }
        let mut n = 0u32;
        for &c in &bloco[..4 - pads] {
            n = (n << 6) | valor(c)?;
        }
        n <<= 6 * pads as u32;
        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        // Bits que sobram no último caractere têm que ser zero (forma canônica).
        match pads {
            1 if n & 0xff != 0 => return None,
            2 if n & 0xffff != 0 => return None,
            _ => {}
        }
        out.extend_from_slice(&bytes[..3 - pads]);
    }
    Some(out)
}

// ---------------------------------------------------------------------------------------
// O livro: abas, textos compartilhados e estilos de data

pub struct Livro<'a> {
    pub zip: Zip<'a>,
    pub abas: Vec<(String, String)>,
    pub ativa: usize,
    epoca_1904: bool,
    textos: Vec<String>,
    estilos: usize,
    datas: HashSet<usize>,
    duracoes: HashSet<usize>,
}

pub fn atributos(e: &BytesStart) -> HashMap<String, String> {
    e.attributes()
        .flatten()
        .filter_map(|a| {
            let k = String::from_utf8_lossy(a.key.local_name().as_ref()).to_string();
            let cheio = String::from_utf8_lossy(a.key.as_ref()).to_string();
            let v = a.unescape_value().ok()?.to_string();
            // `r:id` vira `id`; os sem prefixo ficam como estão.
            Some((
                if cheio.contains(':') {
                    format!("@{k}")
                } else {
                    k
                },
                v,
            ))
        })
        .collect()
}

pub fn nome_local(e: &BytesStart) -> String {
    String::from_utf8_lossy(e.local_name().as_ref()).to_string()
}

/// Lê o XML e devolve (início, nome, atributos) / (fim, nome) / (texto) em sequência.
pub enum No {
    Abre(String, HashMap<String, String>),
    Fecha(String),
    Texto(String),
}

pub fn nos(xml: &str) -> Result<Vec<No>, Erro> {
    let mut r = Reader::from_str(xml);
    let mut v = Vec::new();
    loop {
        match r.read_event().map_err(|_| arquivo_invalido())? {
            Event::Start(e) => v.push(No::Abre(nome_local(&e), atributos(&e))),
            Event::Empty(e) => {
                let n = nome_local(&e);
                v.push(No::Abre(n.clone(), atributos(&e)));
                v.push(No::Fecha(n));
            }
            Event::End(e) => v.push(No::Fecha(
                String::from_utf8_lossy(e.local_name().as_ref()).to_string(),
            )),
            Event::Text(t) => {
                // O parser de XML do Python normaliza fim de linha antes das entidades.
                let bruto = String::from_utf8_lossy(&t)
                    .replace("\r\n", "\n")
                    .replace('\r', "\n");
                let s = quick_xml::escape::unescape(&bruto).map_err(|_| arquivo_invalido())?;
                v.push(No::Texto(s.to_string()));
            }
            Event::CData(t) => v.push(No::Texto(String::from_utf8_lossy(&t).to_string())),
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(v)
}

pub fn resolver(base: &str, alvo: &str) -> String {
    if let Some(abs) = alvo.strip_prefix('/') {
        return abs.to_string();
    }
    let mut partes: Vec<&str> = base.split('/').collect();
    partes.pop();
    for p in alvo.split('/') {
        match p {
            ".." => {
                partes.pop();
            }
            "." | "" => {}
            outro => partes.push(outro),
        }
    }
    partes.join("/")
}

impl<'a> Livro<'a> {
    pub fn abrir(dados: &'a [u8]) -> Result<Self, Erro> {
        let zip = Zip::abrir(dados).ok_or_else(arquivo_invalido)?;
        let tipos = zip
            .ler_texto("[Content_Types].xml")
            .ok_or_else(arquivo_invalido)?;
        let mut parte_livro = None;
        let mut parte_textos = None;
        for n in nos(&tipos)? {
            if let No::Abre(nome, a) = n {
                if nome == "Override" {
                    let ct = a.get("ContentType").cloned().unwrap_or_default();
                    let parte = a
                        .get("PartName")
                        .map(|p| p.trim_start_matches('/').to_string());
                    if ct.contains("spreadsheetml.sheet.main+xml")
                        || ct.contains("spreadsheetml.template.main+xml")
                        || ct.contains("ms-excel.sheet.macroEnabled.main+xml")
                    {
                        parte_livro = parte;
                    } else if ct.contains("spreadsheetml.sharedStrings+xml") {
                        parte_textos = parte;
                    }
                }
            }
        }
        let parte_livro = parte_livro.ok_or_else(arquivo_invalido)?;
        let xml_livro = zip.ler_texto(&parte_livro).ok_or_else(arquivo_invalido)?;
        let pasta_rels = resolver(&parte_livro, "_rels/");
        let nome_arq = parte_livro.rsplit('/').next().unwrap_or("workbook.xml");
        let rels_xml = zip
            .ler_texto(&format!("{pasta_rels}/{nome_arq}.rels"))
            .unwrap_or_default();
        let mut rels: HashMap<String, String> = HashMap::new();
        if !rels_xml.is_empty() {
            for n in nos(&rels_xml)? {
                if let No::Abre(nome, a) = n {
                    if nome == "Relationship" {
                        if let (Some(id), Some(alvo)) = (a.get("Id"), a.get("Target")) {
                            rels.insert(id.clone(), resolver(&parte_livro, alvo));
                        }
                    }
                }
            }
        }
        let mut abas = Vec::new();
        let mut ativa = None;
        let mut epoca_1904 = false;
        for n in nos(&xml_livro)? {
            if let No::Abre(nome, a) = n {
                match nome.as_str() {
                    "sheet" => {
                        let titulo = a.get("name").cloned().ok_or_else(arquivo_invalido)?;
                        let id = a.get("@id").ok_or_else(arquivo_invalido)?;
                        let caminho = rels.get(id).cloned().ok_or_else(arquivo_invalido)?;
                        abas.push((titulo, caminho));
                    }
                    "workbookView" if ativa.is_none() => {
                        ativa = Some(
                            a.get("activeTab")
                                .and_then(|v| v.parse::<usize>().ok())
                                .unwrap_or(0),
                        );
                    }
                    "workbookPr" => {
                        epoca_1904 =
                            matches!(a.get("date1904").map(String::as_str), Some("1" | "true"));
                    }
                    _ => {}
                }
            }
        }
        let textos = match parte_textos {
            Some(p) => ler_textos(&zip.ler_texto(&p).ok_or_else(arquivo_invalido)?)?,
            None => Vec::new(),
        };
        let (estilos, datas, duracoes) = match zip.ler_texto("xl/styles.xml") {
            Some(x) => ler_estilos(&x)?,
            None => (1, HashSet::new(), HashSet::new()),
        };
        Ok(Livro {
            zip,
            abas,
            ativa: ativa.unwrap_or(0),
            epoca_1904,
            textos,
            estilos,
            datas,
            duracoes,
        })
    }
}

/// Conteúdo de um `<si>`/`<is>`: o `<t>` direto mais o `<t>` de cada `<r>` (`Text.content`).
pub fn ler_textos(xml: &str) -> Result<Vec<String>, Erro> {
    let mut out = Vec::new();
    let mut atual: Option<String> = None;
    let mut em_t = false;
    let mut profundidade_rph = 0;
    for n in nos(xml)? {
        match n {
            No::Abre(nome, _) => match nome.as_str() {
                "si" => atual = Some(String::new()),
                "rPh" => profundidade_rph += 1,
                "t" if profundidade_rph == 0 => em_t = true,
                _ => {}
            },
            No::Fecha(nome) => match nome.as_str() {
                "si" => out.push(atual.take().unwrap_or_default()),
                "rPh" => profundidade_rph -= 1,
                "t" => em_t = false,
                _ => {}
            },
            No::Texto(t) => {
                if em_t {
                    if let Some(a) = atual.as_mut() {
                        a.push_str(&t);
                    }
                }
            }
        }
    }
    Ok(out)
}

const FORMATOS_PADRAO: &[(u32, &str)] = &[
    (0, "General"),
    (1, "0"),
    (2, "0.00"),
    (3, "#,##0"),
    (4, "#,##0.00"),
    (9, "0%"),
    (10, "0.00%"),
    (11, "0.00E+00"),
    (12, "# ?/?"),
    (13, "# ??/??"),
    (14, "mm-dd-yy"),
    (15, "d-mmm-yy"),
    (16, "d-mmm"),
    (17, "mmm-yy"),
    (18, "h:mm AM/PM"),
    (19, "h:mm:ss AM/PM"),
    (20, "h:mm"),
    (21, "h:mm:ss"),
    (22, "m/d/yy h:mm"),
    (45, "mm:ss"),
    (46, "[h]:mm:ss"),
    (47, "mmss.0"),
    (48, "##0.0E+0"),
    (49, "@"),
];

fn ler_estilos(xml: &str) -> Result<(usize, HashSet<usize>, HashSet<usize>), Erro> {
    let mut proprios: HashMap<u32, String> = HashMap::new();
    let mut xfs: Vec<u32> = Vec::new();
    let mut em_xfs = false;
    for n in nos(xml)? {
        match n {
            No::Abre(nome, a) => match nome.as_str() {
                "numFmt" => {
                    if let (Some(id), Some(f)) = (
                        a.get("numFmtId").and_then(|v| v.parse().ok()),
                        a.get("formatCode"),
                    ) {
                        proprios.insert(id, f.clone());
                    }
                }
                "cellXfs" => em_xfs = true,
                "xf" if em_xfs => {
                    xfs.push(a.get("numFmtId").and_then(|v| v.parse().ok()).unwrap_or(0))
                }
                _ => {}
            },
            No::Fecha(nome) if nome == "cellXfs" => em_xfs = false,
            _ => {}
        }
    }
    let mut datas = HashSet::new();
    let mut duracoes = HashSet::new();
    for (i, id) in xfs.iter().enumerate() {
        let fmt = proprios.get(id).map(String::as_str).or_else(|| {
            FORMATOS_PADRAO
                .iter()
                .find(|(k, _)| k == id)
                .map(|(_, f)| *f)
        });
        if let Some(f) = fmt {
            if e_formato_de_data(f) {
                datas.insert(i);
            }
            if e_formato_de_duracao(f) {
                duracoes.insert(i);
            }
        }
    }
    Ok((xfs.len().max(1), datas, duracoes))
}

/// `openpyxl.styles.numbers.is_date_format`.
fn e_formato_de_data(fmt: &str) -> bool {
    let primeiro: Vec<char> = fmt.split(';').next().unwrap_or("").chars().collect();
    // STRIP_RE: "...", e [...] que não seja [h], [hh], [m], [mm], [s], [ss] (sem ignorar caixa).
    let mut limpo: Vec<char> = Vec::new();
    let mut i = 0;
    while i < primeiro.len() {
        let c = primeiro[i];
        if c == '"' {
            if let Some(j) = primeiro[i + 1..].iter().position(|&x| x == '"') {
                i += j + 2;
                continue;
            }
        } else if c == '[' {
            let resto: String = primeiro[i + 1..].iter().collect();
            let protegido = ["h]", "hh]", "m]", "mm]", "s]", "ss]"]
                .iter()
                .any(|p| resto.starts_with(p));
            if !protegido {
                if let Some(j) = primeiro[i + 1..].iter().position(|&x| x == ']') {
                    i += j + 2;
                    continue;
                }
            }
        }
        limpo.push(c);
        i += 1;
    }
    limpo
        .iter()
        .enumerate()
        .any(|(k, c)| "dmhysDMHYS".contains(*c) && (k == 0 || !matches!(limpo[k - 1], '_' | '\\')))
}

/// `openpyxl.styles.numbers.is_timedelta_format`.
fn e_formato_de_duracao(fmt: &str) -> bool {
    let p = fmt.split(';').next().unwrap_or("").to_lowercase();
    ["[h]", "[hh]", "[m]", "[mm]", "[s]", "[ss]"]
        .iter()
        .any(|x| p.contains(x))
}

// ---------------------------------------------------------------------------------------
// A aba

#[derive(Debug, Clone, PartialEq)]
pub enum Celula {
    Vazia,
    Texto(String),
    Inteiro(i128),
    Real(f64),
    Logico(bool),
    DataHora { dias: i64, ms: i64 },
    Data { dias: i64 },
    Hora { ms: i64 },
    Duracao { us: i128 },
}

pub fn ler_aba(
    xml: &str,
    livro: &Livro,
    so_valores: bool,
) -> Result<BTreeMap<(u64, u64), Celula>, Erro> {
    let mut celulas = BTreeMap::new();
    let mut linha: u64 = 0;
    let mut col: u64 = 0;
    // Célula sendo lida
    struct Atual {
        pos: (u64, u64),
        tipo: String,
        estilo: usize,
        v: Option<String>,
        f: Option<(Option<String>, HashMap<String, String>)>,
        inline: Option<String>,
    }
    let mut atual: Option<Atual> = None;
    let mut dentro: Vec<String> = Vec::new();
    let mut compartilhadas: HashSet<String> = HashSet::new();
    for n in nos(xml)? {
        match n {
            No::Abre(nome, a) => {
                match nome.as_str() {
                    "row" if dentro.last().map(String::as_str) == Some("sheetData") => {
                        linha = match a.get("r") {
                            Some(r) => r
                                .parse::<u64>()
                                .ok()
                                .or_else(|| {
                                    r.parse::<f64>()
                                        .ok()
                                        .filter(|f| f.fract() == 0.0 && *f >= 0.0)
                                        .map(|f| f as u64)
                                })
                                .ok_or_else(arquivo_invalido)?,
                            None => linha + 1,
                        };
                        col = 0;
                    }
                    "c" if dentro.last().map(String::as_str) == Some("row") => {
                        let pos = match a.get("r") {
                            Some(r) => coordenada(r).ok_or_else(arquivo_invalido)?,
                            None => (linha, col + 1),
                        };
                        col = pos.1;
                        let estilo = match a.get("s") {
                            Some(s) => s.parse::<usize>().map_err(|_| arquivo_invalido())?,
                            None => 0,
                        };
                        if estilo >= livro.estilos {
                            return Err(arquivo_invalido());
                        }
                        atual = Some(Atual {
                            pos,
                            tipo: a.get("t").cloned().unwrap_or_else(|| "n".into()),
                            estilo,
                            v: None,
                            f: None,
                            inline: None,
                        });
                    }
                    "f" if dentro.last().map(String::as_str) == Some("c") => {
                        if let Some(c) = atual.as_mut() {
                            c.f = Some((None, a));
                        }
                    }
                    "is" if dentro.last().map(String::as_str) == Some("c") => {
                        if let Some(c) = atual.as_mut() {
                            c.inline = Some(String::new());
                        }
                    }
                    _ => {}
                }
                dentro.push(nome);
            }
            No::Fecha(nome) => {
                dentro.pop();
                if nome == "c" && dentro.last().map(String::as_str) == Some("row") {
                    if let Some(c) = atual.take() {
                        let valor = valor_da_celula(
                            c.tipo,
                            c.estilo,
                            c.v,
                            c.f,
                            c.inline,
                            livro,
                            so_valores,
                            &mut compartilhadas,
                        )?;
                        celulas.insert(c.pos, valor);
                    }
                }
            }
            No::Texto(t) => {
                let Some(c) = atual.as_mut() else { continue };
                let pai = dentro.last().map(String::as_str);
                let avo = dentro.len().checked_sub(2).map(|i| dentro[i].as_str());
                match pai {
                    Some("v") if avo == Some("c") => {
                        c.v.get_or_insert_with(String::new).push_str(&t)
                    }
                    Some("f") if avo == Some("c") => {
                        if let Some((txt, _)) = c.f.as_mut() {
                            txt.get_or_insert_with(String::new).push_str(&t);
                        }
                    }
                    Some("t") => {
                        // <is><t> ou <is><r><t>, fora de <rPh>
                        if dentro.iter().any(|d| d == "is") && !dentro.iter().any(|d| d == "rPh") {
                            if let Some(i) = c.inline.as_mut() {
                                i.push_str(&t);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(celulas)
}

fn coordenada(r: &str) -> Option<(u64, u64)> {
    let r = r.trim_start_matches('$');
    let letras: String = r.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    let numero = r[letras.len()..].trim_start_matches('$');
    if letras.is_empty() || letras.len() > 3 {
        return None;
    }
    let mut col = 0u64;
    for c in letras.chars() {
        col = col * 26 + (c.to_ascii_uppercase() as u64 - 'A' as u64 + 1);
    }
    let linha: u64 = numero.parse().ok()?;
    Some((linha, col))
}

#[allow(clippy::too_many_arguments, reason = "os parâmetros espelham os campos do XML da célula")]
pub fn valor_da_celula(
    tipo: String,
    estilo: usize,
    v: Option<String>,
    f: Option<(Option<String>, HashMap<String, String>)>,
    inline: Option<String>,
    livro: &Livro,
    so_valores: bool,
    compartilhadas: &mut HashSet<String>,
) -> Result<Celula, Erro> {
    let v = if tipo == "inlineStr" {
        None
    } else {
        v.filter(|s| !s.is_empty())
    };
    if !so_valores {
        if let Some((texto, attrs)) = f {
            let formula = format!("={}", texto.clone().unwrap_or_default());
            return match attrs.get("t").map(String::as_str) {
                None | Some("normal") => Ok(Celula::Texto(formula)),
                Some("shared") => {
                    let si = attrs.get("si").cloned().unwrap_or_default();
                    if compartilhadas.contains(&si) {
                        Err(nao_suportado("fórmula compartilhada"))
                    } else {
                        if formula != "=" {
                            compartilhadas.insert(si);
                        }
                        Ok(Celula::Texto(formula))
                    }
                }
                Some(_) => Err(nao_suportado("fórmula de matriz ou de tabela")),
            };
        }
    }
    let Some(v) = v else {
        if tipo == "inlineStr" {
            return Ok(inline.map(Celula::Texto).unwrap_or(Celula::Vazia));
        }
        return Ok(Celula::Vazia);
    };
    match tipo.as_str() {
        "n" => {
            let numero = if v.contains(['.', 'E', 'e']) {
                Celula::Real(v.trim().parse::<f64>().map_err(|_| arquivo_invalido())?)
            } else {
                Celula::Inteiro(v.trim().parse::<i128>().map_err(|_| arquivo_invalido())?)
            };
            if livro.datas.contains(&estilo) {
                let x = match numero {
                    Celula::Real(x) => x,
                    Celula::Inteiro(i) => i as f64,
                    _ => unreachable!(),
                };
                Ok(
                    de_excel(x, livro.epoca_1904, livro.duracoes.contains(&estilo))
                        .unwrap_or_else(|| Celula::Texto("#VALUE!".into())),
                )
            } else {
                Ok(numero)
            }
        }
        "s" => {
            let i: usize = v.trim().parse().map_err(|_| arquivo_invalido())?;
            livro
                .textos
                .get(i)
                .cloned()
                .map(Celula::Texto)
                .ok_or_else(arquivo_invalido)
        }
        "b" => {
            let i: i64 = v.trim().parse().map_err(|_| arquivo_invalido())?;
            Ok(Celula::Logico(i != 0))
        }
        "d" => Err(nao_suportado("data ISO 8601 na célula")),
        _ => Ok(Celula::Texto(v)),
    }
}

// ---------------------------------------------------------------------------------------
// Datas (`openpyxl.utils.datetime.from_excel`)

const MS_DIA: i64 = 86_400_000;

/// Dias desde 0001-01-01 (dia 0) para (ano, mês, dia), como o `date.fromordinal` - 1.
fn civil(dias_desde_epoca_unix: i64) -> (i64, u32, u32) {
    let z = dias_desde_epoca_unix + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// 1899-12-30 e 1904-01-01 em dias desde 1970-01-01.
const EPOCA_WINDOWS: i64 = -25_569;
const EPOCA_MAC: i64 = -24_107;

/// Arredonda como o `round` do Python (metade para o par).
fn arredondar_par(x: f64) -> f64 {
    let r = x.round();
    if (x - x.trunc()).abs() == 0.5 {
        2.0 * (x / 2.0).round()
    } else {
        r
    }
}

fn de_excel(valor: f64, epoca_1904: bool, duracao: bool) -> Option<Celula> {
    if !valor.is_finite() {
        return None;
    }
    if duracao {
        // timedelta(days=valor), com microssegundos arredondados ao milissegundo.
        let us = arredondar_par(valor * 86_400_000_000.0);
        if us.abs() > 86_400_000_000.0 * 999_999_999.0 {
            return None;
        }
        let us = us as i128;
        let resto = us.rem_euclid(1_000_000);
        let us = if resto != 0 {
            let segundos = us.div_euclid(1_000_000);
            let ms = arredondar_par(resto as f64 / 1000.0) as i128 * 1000;
            segundos * 1_000_000 + ms
        } else {
            us
        };
        return Some(Celula::Duracao { us });
    }
    let dia = valor.floor();
    let fracao = valor - dia;
    let ms = arredondar_par(fracao * 86_400.0 * 1000.0) as i64;
    if (0.0..1.0).contains(&valor) && ms < MS_DIA {
        return Some(Celula::Hora { ms });
    }
    let mut dia = dia as i64;
    if !epoca_1904 && 0.0 < valor && valor < 60.0 {
        dia += 1;
    }
    let base = if epoca_1904 { EPOCA_MAC } else { EPOCA_WINDOWS };
    let total_ms = (base + dia) * MS_DIA + ms;
    let dias = total_ms.div_euclid(MS_DIA);
    let ms = total_ms.rem_euclid(MS_DIA);
    let (ano, _, _) = civil(dias);
    if !(1..=9999).contains(&ano) {
        return None;
    }
    if ms == 0 {
        Some(Celula::Data { dias })
    } else {
        Some(Celula::DataHora { dias, ms })
    }
}

pub fn hora_iso(ms: i64) -> String {
    let (h, m, s, f) = (ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000);
    if f == 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{h:02}:{m:02}:{s:02}.{:06}", f * 1000)
    }
}

pub fn data_iso(dias: i64) -> String {
    let (a, m, d) = civil(dias);
    format!("{a:04}-{m:02}-{d:02}")
}

fn duracao_str(us: i128) -> String {
    let dias = us.div_euclid(86_400_000_000);
    let resto = us.rem_euclid(86_400_000_000);
    let micro = resto % 1_000_000;
    let seg = resto / 1_000_000;
    let (h, m, s) = (seg / 3600, seg / 60 % 60, seg % 60);
    let mut out = String::new();
    if dias != 0 {
        out.push_str(&format!(
            "{dias} day{}, ",
            if dias.abs() != 1 { "s" } else { "" }
        ));
    }
    out.push_str(&format!("{h}:{m:02}:{s:02}"));
    if micro != 0 {
        out.push_str(&format!(".{micro:06}"));
    }
    out
}

// ---------------------------------------------------------------------------------------
// Texto de cada célula (`to_text` + `str()` do Python) e o CSV

pub fn texto(c: &Celula) -> String {
    match c {
        Celula::Vazia => String::new(),
        Celula::Texto(s) => s.clone(),
        Celula::Inteiro(i) => i.to_string(),
        Celula::Real(x) => repr_float(*x),
        Celula::Logico(b) => if *b { "True" } else { "False" }.into(),
        Celula::Data { dias } => data_iso(*dias),
        Celula::DataHora { dias, ms } => format!("{}T{}", data_iso(*dias), hora_iso(*ms)),
        Celula::Hora { ms } => hora_iso(*ms),
        Celula::Duracao { us } => duracao_str(*us),
    }
}

/// `repr(float)` do Python: dígitos mais curtos, notação científica fora de 1e-4 <= |x| < 1e16.
pub fn repr_float(x: f64) -> String {
    if x.is_nan() {
        return "nan".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf" } else { "-inf" }.into();
    }
    if x == 0.0 {
        return if x.is_sign_negative() { "-0.0" } else { "0.0" }.into();
    }
    let sci = format!("{:e}", x.abs());
    let (mantissa, exp) = sci.split_once('e').expect("formato {:e}");
    let exp: i32 = exp.parse().expect("expoente");
    let digitos: String = mantissa.chars().filter(|c| *c != '.').collect();
    let sinal = if x < 0.0 { "-" } else { "" };
    if !(-4..16).contains(&exp) {
        let mut m = digitos[..1].to_string();
        if digitos.len() > 1 {
            m.push('.');
            m.push_str(&digitos[1..]);
        }
        let e_sinal = if exp < 0 { '-' } else { '+' };
        return format!("{sinal}{m}e{e_sinal}{:02}", exp.abs());
    }
    let ponto = exp + 1; // posição do ponto em relação aos dígitos
    let corpo = if ponto <= 0 {
        format!("0.{}{}", "0".repeat((-ponto) as usize), digitos)
    } else if ponto as usize >= digitos.len() {
        format!(
            "{}{}.0",
            digitos,
            "0".repeat(ponto as usize - digitos.len())
        )
    } else {
        let (a, b) = digitos.split_at(ponto as usize);
        format!("{a}.{b}")
    };
    format!("{sinal}{corpo}")
}

/// Uma linha do `csv.writer` do Python (QUOTE_MINIMAL, aspas duplas, fim `\r\n`).
pub fn escrever_linha(out: &mut String, campos: &[String], delim: char) {
    if campos.len() == 1 && campos[0].is_empty() {
        out.push_str("\"\"\r\n");
        return;
    }
    for (i, c) in campos.iter().enumerate() {
        if i > 0 {
            out.push(delim);
        }
        if c.chars()
            .any(|x| x == delim || x == '"' || x == '\r' || x == '\n')
        {
            out.push('"');
            out.push_str(&c.replace('"', "\"\""));
            out.push('"');
        } else {
            out.push_str(c);
        }
    }
    out.push_str("\r\n");
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn repr_igual_ao_python() {
        for (x, r) in [
            (12.5, "12.5"),
            (0.1, "0.1"),
            (1e16, "1e+16"),
            (1e-5, "1e-05"),
            (2.5e-7, "2.5e-07"),
            (1.0 / 3.0, "0.3333333333333333"),
            (-2.25, "-2.25"),
            (1e15, "1000000000000000.0"),
            (0.0001, "0.0001"),
            (123.0, "123.0"),
        ] {
            assert_eq!(repr_float(x), r);
        }
    }

    #[test]
    fn base64_so_canonico() {
        assert_eq!(base64("aGk=").unwrap(), b"hi");
        assert!(base64("aGl=").is_none());
        assert!(base64("aGk").is_none());
        assert_eq!(base64("").unwrap(), b"");
    }

    #[test]
    fn datas_do_excel() {
        assert_eq!(texto(&de_excel(15.0, false, false).unwrap()), "1900-01-15");
        assert_eq!(
            texto(&de_excel(45000.0, false, false).unwrap()),
            "2023-03-15"
        );
        assert_eq!(
            texto(&de_excel(1.75, false, true).unwrap()),
            "1 day, 18:00:00"
        );
        assert_eq!(texto(&de_excel(0.5, false, false).unwrap()), "12:00:00");
    }

    #[test]
    fn formatos() {
        assert!(e_formato_de_data("dd/mm/yyyy"));
        assert!(!e_formato_de_data("0.00 \"dias\""));
        assert!(e_formato_de_data("[h]:mm:ss"));
        assert!(!e_formato_de_data("[Red]0.00"));
        assert!(e_formato_de_duracao("[h]:mm:ss"));
    }
}
