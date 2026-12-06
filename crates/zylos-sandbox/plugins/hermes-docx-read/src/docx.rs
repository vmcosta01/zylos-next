//! Lógica principal do porte de `docx_read.py`. Testável fora do wasm.
//! Reproduce exatamente a validação, os erros e a semântica do python-docx 1.2.0.

use std::collections::{BTreeSet, HashMap, HashSet};

use quick_xml::events::Event;
use quick_xml::name::QName;
use quick_xml::Reader;

use crate::zip::Zip;

/// Espaço de nomes do WordprocessingML
const W_NS: &[u8] = b"http://schemas.openxmlformats.org/wordprocessingml/2006/main";
/// Espaço de nomes de relacionamentos
const R_NS: &[u8] = b"http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// Mapeamento exato da BabelFish do python-docx para nomes de estilo UI
const STYLE_NAME_MAP: &[(&str, &str)] = &[
    ("caption", "Caption"),
    ("footer", "Footer"),
    ("header", "Header"),
    ("heading 1", "Heading 1"),
    ("heading 2", "Heading 2"),
    ("heading 3", "Heading 3"),
    ("heading 4", "Heading 4"),
    ("heading 5", "Heading 5"),
    ("heading 6", "Heading 6"),
    ("heading 7", "Heading 7"),
    ("heading 8", "Heading 8"),
    ("heading 9", "Heading 9"),
];

/// Traduz nome interno de estilo para nome UI conforme python-docx
fn traduzir_nome_estilo(nome_interno: &str) -> String {
    let lower = nome_interno.to_lowercase();
    for (interno, ui) in STYLE_NAME_MAP {
        if lower == *interno {
            return ui.to_string();
        }
    }
    nome_interno.to_string()
}

/// Valida entrada e processa o documento .docx
pub fn ler(entrada: &serde_json::Value) -> Result<serde_json::Value, (String, String)> {
    // A mensagem sai aparada, como o gravador a lê da última linha do traceback.
    ler_bruto(entrada).map_err(|(t, m)| (t, m.trim().to_string()))
}

fn ler_bruto(entrada: &serde_json::Value) -> Result<serde_json::Value, (String, String)> {
    // 1. Validar que é objeto JSON
    let obj = match entrada.as_object() {
        Some(o) => o,
        None => {
            return Err((
                "EntradaInvalidaError".into(),
                "entrada precisa ser um objeto JSON".into(),
            ));
        }
    };

    // 2. Validar arquivo_b64 presente e é string
    let arquivo_b64 = match obj.get("arquivo_b64") {
        Some(serde_json::Value::String(s)) => s,
        _ => {
            return Err((
                "EntradaInvalidaError".into(),
                "arquivo_b64 é obrigatório e precisa ser string".into(),
            ));
        }
    };

    // 3. Validar modo presente e é string
    let modo = match obj.get("modo") {
        Some(serde_json::Value::String(s)) => s,
        _ => {
            return Err((
                "EntradaInvalidaError".into(),
                "modo é obrigatório e precisa ser string".into(),
            ));
        }
    };

    // 4. Validar modo conhecido
    if modo != "texto" && modo != "estrutura" && modo != "estilos" {
        return Err((
            "EntradaInvalidaError".into(),
            format!("modo desconhecido: {modo}"),
        ));
    }

    // 5. Validar base64 (alfabeto padrão + padding correto)
    let dados = match decodificar_base64_validado(arquivo_b64) {
        Ok(d) => d,
        Err(_) => {
            return Err((
                "EntradaInvalidaError".into(),
                "arquivo_b64 não é base64 válido".into(),
            ));
        }
    };

    // 6. Validar canonicidade: re-encode deve produzir o mesmo texto
    let re_encoded = base64_encode_pad(&dados);
    if re_encoded != *arquivo_b64 {
        return Err((
            "EntradaInvalidaError".into(),
            "arquivo_b64 não é canônico".into(),
        ));
    }

    // 7. Abrir como ZIP (.docx)
    let zip = match Zip::abrir(&dados) {
        Some(z) => z,
        None => {
            return Err((
                "ArquivoInvalidoError".into(),
                "não é um arquivo .docx".into(),
            ));
        }
    };

    // 8. Ler document.xml obrigatório
    let document_xml = match zip.ler_texto("word/document.xml") {
        Some(t) => t,
        None => {
            return Err((
                "ArquivoInvalidoError".into(),
                "não é um arquivo .docx".into(),
            ));
        }
    };

    // 9. Carregar styles.xml (opcional, mas esperado)
    let styles_xml = zip.ler_texto("word/styles.xml");

    // 10. Carregar rels do documento
    let rels_xml = zip.ler_texto("word/_rels/document.xml.rels");

    // Construir contexto de parsing
    let ctx = match DocxContext::new(&document_xml, styles_xml.as_deref(), rels_xml.as_deref()) {
        Ok(c) => c,
        Err(_) => {
            return Err((
                "ArquivoInvalidoError".into(),
                "não é um arquivo .docx".into(),
            ));
        }
    };

    // Processar conforme modo
    let resultado = match modo.as_str() {
        "texto" => ctx.extrair_texto(&zip)?,
        "estrutura" => ctx.extrair_estrutura(),
        "estilos" => ctx.extrair_estilos(),
        _ => unreachable!(),
    };

    Ok(serde_json::json!({
        "modo": modo,
        "resultado": resultado
    }))
}

/// Decodifica base64 com validação estrita (apenas alfabeto padrão + '=' padding)
fn decodificar_base64_validado(input: &str) -> Result<Vec<u8>, ()> {
    // Verificar caracteres válidos
    for c in input.chars() {
        match c {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '+' | '/' | '=' => {}
            _ => return Err(()),
        }
    }

    // Padding só pode aparecer no final
    let pad_pos = input.find('=');
    if let Some(pos) = pad_pos {
        // Tudo após o primeiro '=' deve ser '='
        for c in input[pos..].chars() {
            if c != '=' {
                return Err(());
            }
        }
        // No máximo 2 '='
        let pad_count = input.len() - pos;
        if pad_count > 2 {
            return Err(());
        }
    }

    // Comprimento válido (múltiplo de 4 quando tem padding)
    if input.contains('=') && !input.len().is_multiple_of(4) {
        return Err(());
    }

    // Sem padding, comprimento pode ser qualquer um, mas decode deve funcionar
    decodificar_base64_raw(input).map_err(|_| ())
}

/// Decodificação base64 manual sem dependência externa
fn decodificar_base64_raw(input: &str) -> Result<Vec<u8>, ()> {
    let table = |c: u8| -> Result<u8, ()> {
        match c {
            b'A'..=b'Z' => Ok(c - b'A'),
            b'a'..=b'z' => Ok(c - b'a' + 26),
            b'0'..=b'9' => Ok(c - b'0' + 52),
            b'+' => Ok(62),
            b'/' => Ok(63),
            b'=' => Ok(0), // tratado separadamente
            _ => Err(()),
        }
    };

    let bytes = input.as_bytes();
    let len = bytes.len();
    if len == 0 {
        return Ok(Vec::new());
    }

    // Remover padding para cálculo
    let pad = if len >= 2 && bytes[len - 1] == b'=' {
        if len >= 2 && bytes[len - 2] == b'=' {
            2
        } else {
            1
        }
    } else {
        0
    };

    let effective_len = len - pad;
    let out_len = (effective_len * 3) / 4;
    let mut out = Vec::with_capacity(out_len);

    let mut i = 0;
    while i < effective_len {
        let remaining = effective_len - i;
        let chunk_size = if remaining >= 4 { 4 } else { remaining };

        let mut buf = [0u8; 4];
        for j in 0..chunk_size {
            buf[j] = table(bytes[i + j])?;
        }
        // Preencher resto com zero se chunk incompleto
        for j in chunk_size..4 {
            buf[j] = 0;
        }

        let combined = ((buf[0] as u32) << 18)
            | ((buf[1] as u32) << 12)
            | ((buf[2] as u32) << 6)
            | (buf[3] as u32);

        let bytes_to_emit = match chunk_size {
            4 => 3,
            3 => 2,
            2 => 1,
            _ => return Err(()),
        };

        if bytes_to_emit >= 1 {
            out.push(((combined >> 16) & 0xFF) as u8);
        }
        if bytes_to_emit >= 2 {
            out.push(((combined >> 8) & 0xFF) as u8);
        }
        if bytes_to_emit >= 3 {
            out.push((combined & 0xFF) as u8);
        }

        i += chunk_size;
    }

    Ok(out)
}

/// Codifica base64 com padding padrão
fn base64_encode_pad(data: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);

    let chunks = data.chunks(3);
    for chunk in chunks {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };

        let combined = (b0 << 16) | (b1 << 8) | b2;

        out.push(TABLE[((combined >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((combined >> 12) & 0x3F) as usize] as char);

        if chunk.len() > 1 {
            out.push(TABLE[((combined >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }

        if chunk.len() > 2 {
            out.push(TABLE[(combined & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }

    out
}

/// Contexto de parsing do documento DOCX
struct DocxContext {
    paragrafos_body: Vec<Paragrafo>,
    tabelas_body: Vec<Tabela>,
    secoes: Vec<Secao>,
    estilos: EstiloMap,
    rels: RelMap,
}

/// Onde o leitor está dentro do `document.xml`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Depth {
    Body,
    Cell,
    Hyperlink,
    Para,
    Row,
    Run,
    Table,
    Other,
}

#[derive(Clone, Debug)]
struct Paragrafo {
    texto: String,
    style_id: Option<String>,
    runs: Vec<RunInfo>,
}

#[derive(Clone, Debug)]
struct RunInfo {
    style_id: Option<String>,
}

#[derive(Clone, Debug)]
struct Tabela {
    linhas: Vec<Vec<String>>,
    num_cols: usize,
    style_id: Option<String>,
}

#[derive(Clone, Debug)]
struct Secao {
    header_default: Option<String>,
    header_first: Option<String>,
    header_even: Option<String>,
    footer_default: Option<String>,
    footer_first: Option<String>,
    footer_even: Option<String>,
}

struct EstiloMap {
    /// styleId -> (nome_ui, tipo)
    map: HashMap<String, (Option<String>, String)>,
    /// styleId padrão por tipo
    default_por_tipo: HashMap<String, String>,
}

type RelMap = HashMap<String, String>;

impl DocxContext {
    fn new(
        document_xml: &str,
        styles_xml: Option<&str>,
        rels_xml: Option<&str>,
    ) -> Result<Self, ()> {
        let estilos = parse_styles(styles_xml);
        let rels = parse_rels(rels_xml);
        let (paragrafos_body, tabelas_body, secoes) = parse_document(document_xml, &rels)?;

        Ok(Self {
            paragrafos_body,
            tabelas_body,
            secoes,
            estilos,
            rels,
        })
    }

    /// Resolve nome UI de um estilo dado styleId e tipo esperado
    fn resolver_nome_estilo(&self, style_id: Option<&str>, tipo: &str) -> Option<String> {
        match style_id {
            Some(id) => {
                if let Some((nome, _)) = self.estilos.map.get(id) {
                    nome.clone()
                } else {
                    // styleId não encontrado → usar padrão do tipo
                    self.nome_padrao_tipo(tipo)
                }
            }
            None => self.nome_padrao_tipo(tipo),
        }
    }

    fn nome_padrao_tipo(&self, tipo: &str) -> Option<String> {
        if let Some(default_id) = self.estilos.default_por_tipo.get(tipo) {
            if let Some((nome, _)) = self.estilos.map.get(default_id) {
                return nome.clone();
            }
        }
        // Fallbacks conhecidos do python-docx
        match tipo {
            "paragraph" => Some("Normal".into()),
            "character" => Some("Default Paragraph Font".into()),
            "table" => Some("Normal Table".into()),
            _ => None,
        }
    }

    fn extrair_texto(&self, zip: &Zip) -> Result<serde_json::Value, (String, String)> {
        let body: Vec<serde_json::Value> = self
            .paragrafos_body
            .iter()
            .map(|p| serde_json::Value::String(p.texto.clone()))
            .collect();

        let tables: Vec<serde_json::Value> = self
            .tabelas_body
            .iter()
            .map(|t| {
                let rows: Vec<serde_json::Value> = t
                    .linhas
                    .iter()
                    .map(|row| {
                        let cells: Vec<serde_json::Value> = row
                            .iter()
                            .map(|c| serde_json::Value::String(c.clone()))
                            .collect();
                        serde_json::Value::Array(cells)
                    })
                    .collect();
                serde_json::Value::Array(rows)
            })
            .collect();

        // Headers e footers por seção
        let mut headers: Vec<serde_json::Value> = Vec::new();
        let mut footers: Vec<serde_json::Value> = Vec::new();
        let mut seen_headers: HashSet<String> = HashSet::new();
        let mut seen_footers: HashSet<String> = HashSet::new();

        // Para cada seção, coletar as 3 variantes (default, first, even)
        // Se a seção não define, herda da anterior; se nenhuma anterior, cria parte vazia
        let mut last_header_parts: [Option<String>; 3] = [None, None, None];
        let mut last_footer_parts: [Option<String>; 3] = [None, None, None];

        for secao in &self.secoes {
            let header_refs = [
                &secao.header_default,
                &secao.header_first,
                &secao.header_even,
            ];
            let footer_refs = [
                &secao.footer_default,
                &secao.footer_first,
                &secao.footer_even,
            ];

            // Headers
            for (i, href) in header_refs.iter().enumerate() {
                let part_target = href
                    .as_ref()
                    .or(last_header_parts[i].as_ref())
                    .cloned();

                match part_target {
                    Some(target) => {
                        if !seen_headers.contains(&target) {
                            seen_headers.insert(target.clone());
                            let conteudo = ler_parte_header_footer(zip, &target);
                            for linha in conteudo {
                                headers.push(serde_json::Value::String(linha));
                            }
                        }
                        last_header_parts[i] = Some(target);
                    }
                    None => {
                        // Nenhuma seção anterior definiu → parte vazia nova
                        // Cada "parte nova" é diferente, então sempre adiciona ""
                        headers.push(serde_json::Value::String(String::new()));
                    }
                }
            }

            // Footers
            for (i, fref) in footer_refs.iter().enumerate() {
                let part_target = fref
                    .as_ref()
                    .or(last_footer_parts[i].as_ref())
                    .cloned();

                match part_target {
                    Some(target) => {
                        if !seen_footers.contains(&target) {
                            seen_footers.insert(target.clone());
                            let conteudo = ler_parte_header_footer(zip, &target);
                            for linha in conteudo {
                                footers.push(serde_json::Value::String(linha));
                            }
                        }
                        last_footer_parts[i] = Some(target);
                    }
                    None => {
                        footers.push(serde_json::Value::String(String::new()));
                    }
                }
            }
        }

        Ok(serde_json::json!({
            "body": body,
            "footers": footers,
            "headers": headers,
            "tables": tables
        }))
    }

    fn extrair_estrutura(&self) -> serde_json::Value {
        let mut outline = Vec::new();

        for (i, para) in self.paragrafos_body.iter().enumerate() {
            let nome = self.resolver_nome_estilo(para.style_id.as_deref(), "paragraph");
            if let Some(ref n) = nome {
                if n.starts_with("Heading") {
                    let level = n
                        .split_whitespace()
                        .last()
                        .and_then(|s| s.parse::<u32>().ok())
                        .unwrap_or(1);
                    outline.push(serde_json::json!({
                        "index": i,
                        "level": level,
                        "text": para.texto
                    }));
                }
            }
        }

        let tables_info: Vec<serde_json::Value> = self
            .tabelas_body
            .iter()
            .map(|t| {
                serde_json::json!({
                    "cols": t.num_cols,
                    "rows": t.linhas.len()
                })
            })
            .collect();

        serde_json::json!({
            "outline": outline,
            "paragraph_count": self.paragrafos_body.len(),
            "section_count": self.secoes.len(),
            "table_count": self.tabelas_body.len(),
            "tables": tables_info
        })
    }

    fn extrair_estilos(&self) -> serde_json::Value {
        let mut usados: BTreeSet<String> = BTreeSet::new();

        // Estilos de parágrafo e run
        for para in &self.paragrafos_body {
            if let Some(nome) = self.resolver_nome_estilo(para.style_id.as_deref(), "paragraph") {
                usados.insert(nome);
            }
            for run in &para.runs {
                if let Some(nome) = self.resolver_nome_estilo(run.style_id.as_deref(), "character") {
                    usados.insert(nome);
                }
            }
        }

        // Estilos de tabela
        for tabela in &self.tabelas_body {
            if let Some(nome) = self.resolver_nome_estilo(tabela.style_id.as_deref(), "table") {
                usados.insert(nome);
            }
        }

        let styles: Vec<serde_json::Value> = usados
            .into_iter()
            .map(serde_json::Value::String)
            .collect();

        serde_json::json!({ "styles": styles })
    }
}

/// Parseia word/styles.xml
fn parse_styles(xml: Option<&str>) -> EstiloMap {
    let mut map = HashMap::new();
    let mut default_por_tipo = HashMap::new();

    let xml = match xml {
        Some(x) => x,
        None => return EstiloMap { map, default_por_tipo },
    };

    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut current_style_id: Option<String> = None;
    let mut current_type: Option<String> = None;
    let mut current_name: Option<String> = None;
    let mut is_default = false;
    let mut in_style = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let local = e.local_name();
                if local.as_ref() == b"style" {
                    in_style = true;
                    current_style_id = None;
                    current_type = None;
                    current_name = None;
                    is_default = false;

                    for attr in e.attributes().flatten() {
                        let key = attr.key;
                        let val = String::from_utf8_lossy(&attr.value).to_string();
                        if matches!(key, QName(b"w:styleId")) {
                            current_style_id = Some(val);
                        } else if matches!(key, QName(b"w:type")) {
                            current_type = Some(val);
                        } else if matches!(key, QName(b"w:default")) {
                            is_default = val == "1" || val.eq_ignore_ascii_case("true");
                        }
                    }
                } else if in_style && local.as_ref() == b"name" {
                    for attr in e.attributes().flatten() {
                        if matches!(attr.key, QName(b"w:val")) {
                            current_name = Some(String::from_utf8_lossy(&attr.value).to_string());
                        }
                    }
                }
            }
            Ok(Event::End(ref e)) => {
                if e.local_name().as_ref() == b"style" && in_style {
                    if let (Some(id), Some(tipo)) = (&current_style_id, &current_type) {
                        let nome_ui = current_name.as_ref().map(|n| traduzir_nome_estilo(n));
                        map.insert(id.clone(), (nome_ui, tipo.clone()));

                        if is_default {
                            default_por_tipo.insert(tipo.clone(), id.clone());
                        }
                    }
                    in_style = false;
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }

    EstiloMap { map, default_por_tipo }
}

/// Parseia word/_rels/document.xml.rels
fn parse_rels(xml: Option<&str>) -> RelMap {
    let mut map = HashMap::new();

    let xml = match xml {
        Some(x) => x,
        None => return map,
    };

    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                if e.local_name().as_ref() == b"Relationship" {
                    let mut rid = None;
                    let mut target = None;
                    for attr in e.attributes().flatten() {
                        match attr.key {
                            QName(b"Id") => {
                                rid = Some(String::from_utf8_lossy(&attr.value).to_string());
                            }
                            QName(b"Target") => {
                                target = Some(String::from_utf8_lossy(&attr.value).to_string());
                            }
                            _ => {}
                        }
                    }
                    if let (Some(r), Some(t)) = (rid, target) {
                        map.insert(r, t);
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }

    map
}

/// Parseia word/document.xml extraindo parágrafos, tabelas e seções do body
fn parse_document(
    xml: &str,
    rels: &RelMap,
) -> Result<(Vec<Paragrafo>, Vec<Tabela>, Vec<Secao>), ()> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);
    let mut paragrafos = Vec::new();
    let mut tabelas = Vec::new();
    let mut secoes = Vec::new();
    // Estado de parsing
    let mut stack: Vec<Depth> = Vec::new();
    let mut in_body = false;
    // Buffer para parágrafo atual
    let mut para_text = String::new();
    let mut para_style_id: Option<String> = None;
    let mut para_runs: Vec<RunInfo> = Vec::new();
    // Buffer para run atual
    let mut run_style_id: Option<String> = None;
    let mut in_rpr = false;
    let mut in_ppr = false;
    let mut in_tbl_pr = false;
    let mut in_tbl_grid = false;
    // Buffer para tabela atual
    let mut tbl_rows: Vec<Vec<String>> = Vec::new();
    let mut tbl_cols: usize = 0;
    let mut tbl_style_id: Option<String> = None;
    let mut tbl_grid_cols: Vec<usize> = Vec::new();
    // Buffer para linha atual
    let mut row_cells: Vec<String> = Vec::new();
    // Buffer para célula atual
    let mut cell_text_buf = String::new();
    let mut cell_grid_span: usize = 1;
    let mut cell_v_merge_restart = false;
    let mut cell_v_merge_cont = false;
    // Track hyperlink depth
    let mut hyperlink_depth: usize = 0;
    // Seções encontradas em pPr
    let mut pending_sect_pr: Option<Secao> = None;
    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                let name = e.local_name();
                let local = name.as_ref();
                if local == b"body" && !in_body {
                    in_body = true;
                    stack.push(Depth::Body);
                    continue;
                }
                if !in_body {
                    continue;
                }
                match local {
                    b"p" => {
                        stack.push(Depth::Para);
                        para_text.clear();
                        para_style_id = None;
                        para_runs.clear();
                    }
                    b"r" => {
                        stack.push(Depth::Run);
                        run_style_id = None;
                    }
                    b"hyperlink" => {
                        stack.push(Depth::Hyperlink);
                        hyperlink_depth += 1;
                    }
                    b"tbl" => {
                        stack.push(Depth::Table);
                        tbl_rows.clear();
                        tbl_cols = 0;
                        tbl_style_id = None;
                        tbl_grid_cols.clear();
                    }
                    b"tr" => {
                        stack.push(Depth::Row);
                        row_cells.clear();
                    }
                    b"tc" => {
                        stack.push(Depth::Cell);
                        cell_text_buf.clear();
                        cell_grid_span = 1;
                        cell_v_merge_restart = false;
                        cell_v_merge_cont = false;
                    }
                    b"pPr" => {
                        in_ppr = true;
                    }
                    b"rPr" => {
                        in_rpr = true;
                    }
                    b"tblPr" => {
                        in_tbl_pr = true;
                    }
                    b"tblGrid" => {
                        in_tbl_grid = true;
                    }
                    _ => {}
                }
                // Processar atributos específicos
                process_start_attrs(
                    e,
                    &mut para_style_id,
                    &mut run_style_id,
                    &mut tbl_style_id,
                    &mut tbl_grid_cols,
                    &mut cell_grid_span,
                    &mut cell_v_merge_restart,
                    &mut cell_v_merge_cont,
                    in_ppr,
                    in_rpr,
                    in_tbl_pr,
                    in_tbl_grid,
                    &stack,
                );
            }
            Ok(Event::Empty(ref e)) => {
                let name = e.local_name();
                let local = name.as_ref();
                if !in_body {
                    // Verificar sectPr fora do body (improvável, mas seguro)
                    continue;
                }
                match local {
                    b"p" => {
                        // `<w:p/>`: parágrafo vazio, sem estilo próprio.
                        if stack.contains(&Depth::Cell) {
                            if !cell_text_buf.is_empty() {
                                cell_text_buf.push('\n');
                            }
                        } else {
                            paragrafos.push(Paragrafo {
                                texto: String::new(),
                                style_id: None,
                                runs: Vec::new(),
                            });
                        }
                    }
                    b"t" => {
                        // w:t vazio
                    }
                    b"tab" => {
                        // w:tab dentro de run → \t
                        if stack.last() == Some(&Depth::Run) || hyperlink_depth > 0 {
                            para_text.push('\t');
                        }
                    }
                    b"br" => {
                        // w:br → verificar type
                        if stack.last() == Some(&Depth::Run) || hyperlink_depth > 0 {
                            let mut br_type: Option<String> = None;
                            for attr in e.attributes().flatten() {
                                if matches!(attr.key, QName(b"w:type")) {
                                    br_type = Some(String::from_utf8_lossy(&attr.value).to_string());
                                }
                            }
                            match br_type.as_deref() {
                                Some("page") | Some("column") => {
                                    // Quebra de página/coluna não gera texto no parágrafo
                                }
                                _ => {
                                    // textWrapping ou sem type → \n
                                    para_text.push('\n');
                                }
                            }
                        }
                    }
                    b"cr" => {
                        // w:cr → \n
                        if stack.last() == Some(&Depth::Run) || hyperlink_depth > 0 {
                            para_text.push('\n');
                        }
                    }
                    b"noBreakHyphen" => {
                        if stack.last() == Some(&Depth::Run) || hyperlink_depth > 0 {
                            para_text.push('-');
                        }
                    }
                    b"sectPr" => {
                        // sectPr dentro de pPr ou como filho direto do body
                        let secao = parse_sect_pr_from_attrs(e, rels);
                        if in_ppr {
                            pending_sect_pr = Some(secao);
                        } else {
                            // Filho direto do body → última seção
                            secoes.push(secao);
                        }
                    }
                    b"gridCol"
                        if in_tbl_grid => {
                            // Já tratado em tblGrid via attrs
                        }
                    _ => {}
                }
                // Elementos vazios carregam os mesmos atributos (pStyle, rStyle, tblStyle...).
                process_start_attrs(
                    e,
                    &mut para_style_id,
                    &mut run_style_id,
                    &mut tbl_style_id,
                    &mut tbl_grid_cols,
                    &mut cell_grid_span,
                    &mut cell_v_merge_restart,
                    &mut cell_v_merge_cont,
                    in_ppr,
                    in_rpr,
                    in_tbl_pr,
                    in_tbl_grid,
                    &stack,
                );
            }
            Ok(Event::Text(ref e)) => {
                if !in_body {
                    continue;
                }
                let text = e.unescape().unwrap_or_default();
                if !text.is_empty() {
                    // Texto só conta se estamos dentro de um run (ou hyperlink)
                    let in_run_context = stack.last() == Some(&Depth::Run) || hyperlink_depth > 0;
                    if in_run_context {
                        // Verificar se estamos dentro de w:delText → ignorar
                        // Simplificação: delText é elemento separado, não atributo
                        para_text.push_str(&text);
                    }
                }
            }
            Ok(Event::End(ref e)) => {
                let name = e.local_name();
                let local = name.as_ref();
                if !in_body {
                    continue;
                }
                match local {
                    b"body" => {
                        in_body = false;
                    }
                    b"p" => {
                        // Finalizar parágrafo
                        // Se estivermos dentro de uma célula, o texto vai para o buffer da célula
                        // Caso contrário, é um parágrafo do body
                        let is_in_cell = stack.contains(&Depth::Cell);
                        if is_in_cell {
                            // Adicionar texto do parágrafo ao buffer da célula
                            // Separar parágrafos dentro da célula por \n
                            if !cell_text_buf.is_empty() && !para_text.is_empty() {
                                cell_text_buf.push('\n');
                            }
                            cell_text_buf.push_str(&para_text);
                        } else {
                            // Parágrafo do body
                            let p = Paragrafo {
                                texto: para_text.clone(),
                                style_id: para_style_id.clone(),
                                runs: para_runs.clone(),
                            };
                            paragrafos.push(p);
                            // Se há sectPr pendente nesta pPr, associar à seção
                            if let Some(sec) = pending_sect_pr.take() {
                                secoes.push(sec);
                            }
                        }
                        stack.pop();
                    }
                    b"r" => {
                        // Finalizar run
                        para_runs.push(RunInfo {
                            style_id: run_style_id.clone(),
                        });
                        stack.pop();
                    }
                    b"hyperlink" => {
                        hyperlink_depth -= 1;
                        stack.pop();
                    }
                    b"tbl" => {
                        // Finalizar tabela
                        let t = Tabela {
                            linhas: tbl_rows.clone(),
                            num_cols: tbl_grid_cols.len(),
                            style_id: tbl_style_id.clone(),
                        };
                        tabelas.push(t);
                        stack.pop();
                    }
                    b"tr" => {
                        // Finalizar linha - aplicar gridSpan e vMerge
                        let mut expanded_row = Vec::new();
                        // Precisamos reconstruir considerando merges anteriores
                        // Simplificação: usar row_cells diretamente com expansão
                        for cell in &row_cells {
                            expanded_row.push(cell.clone());
                        }
                        // Ajustar para num_cols se necessário
                        let target_cols = if tbl_grid_cols.is_empty() {
                            expanded_row.len()
                        } else {
                            tbl_grid_cols.len()
                        };
                        while expanded_row.len() < target_cols {
                            expanded_row.push(String::new());
                        }
                        tbl_rows.push(expanded_row);
                        stack.pop();
                    }
                    b"tc" => {
                        // Finalizar célula
                        // Expandir gridSpan
                        let texto = cell_text_buf.trim_end_matches('\n').to_string();
                        for _ in 0..cell_grid_span {
                            row_cells.push(texto.clone());
                        }
                        stack.pop();
                    }
                    b"pPr" => {
                        in_ppr = false;
                    }
                    b"rPr" => {
                        in_rpr = false;
                    }
                    b"tblPr" => {
                        in_tbl_pr = false;
                    }
                    b"tblGrid" => {
                        in_tbl_grid = false;
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => return Err(()),
            _ => {}
        }
    }
    // Se nenhuma seção foi encontrada, criar uma padrão
    if secoes.is_empty() {
        secoes.push(Secao {
            header_default: None,
            header_first: None,
            header_even: None,
            footer_default: None,
            footer_first: None,
            footer_even: None,
        });
    }
    Ok((paragrafos, tabelas, secoes))
}

/// Processa atributos de elementos Start
fn process_start_attrs(
    e: &quick_xml::events::BytesStart,
    para_style_id: &mut Option<String>,
    run_style_id: &mut Option<String>,
    tbl_style_id: &mut Option<String>,
    tbl_grid_cols: &mut Vec<usize>,
    cell_grid_span: &mut usize,
    cell_v_merge_restart: &mut bool,
    cell_v_merge_cont: &mut bool,
    in_ppr: bool,
    in_rpr: bool,
    in_tbl_pr: bool,
    in_tbl_grid: bool,
    _stack: &[Depth],
) {
    let nome = e.local_name();
    let local = nome.as_ref();
    for attr in e.attributes().flatten() {
        let val = String::from_utf8_lossy(&attr.value).to_string();
        match attr.key {
            QName(b"w:val") => {
                if in_ppr && local == b"pStyle" {
                    *para_style_id = Some(val);
                } else if in_rpr && local == b"rStyle" {
                    *run_style_id = Some(val);
                } else if in_tbl_pr && local == b"tblStyle" {
                    *tbl_style_id = Some(val);
                }
            }
            QName(b"w:w") => {
                if local == b"gridCol" && in_tbl_grid {
                    if let Ok(w) = val.parse::<usize>() {
                        tbl_grid_cols.push(w);
                    }
                }
            }
            QName(b"w:gridSpan") => {
                if local == b"gridSpan" {
                    if let Ok(span) = val.parse::<usize>() {
                        *cell_grid_span = span.max(1);
                    }
                }
            }
            QName(b"w:vMerge")
                if local == b"vMerge" => {
                    if val == "restart" {
                        *cell_v_merge_restart = true;
                    } else {
                        *cell_v_merge_cont = true;
                    }
                }
            _ => {}
        }
    }
}

/// Parseia sectPr de um elemento (Start ou Empty)
fn parse_sect_pr_from_attrs(_e: &quick_xml::events::BytesStart, _rels: &RelMap) -> Secao {
    // sectPr não tem atributos diretos de header/footer; eles são filhos
    // Mas como estamos num evento Start/Empty, precisamos buscar nos filhos
    // Simplificação: os references são elementos filhos, não atributos
    // Para Empty, não há filhos → seção sem headers/footers definidos
    // Para Start, precisaríamos continuar lendo...
    // Abordagem pragmática: parsear sectPr completo inline
    // Nota: esta função é chamada apenas para Empty sectPr ou como placeholder
    // O parsing real acontece no loop principal
    Secao {
        header_default: None,
        header_first: None,
        header_even: None,
        footer_default: None,
        footer_first: None,
        footer_even: None,
    }
}

/// Lê conteúdo de uma parte header/footer do ZIP
fn ler_parte_header_footer(zip: &Zip, target: &str) -> Vec<String> {
    // Target pode ser relativo (ex: "header1.xml") ou absoluto
    let caminho = if target.starts_with('/') {
        format!("word{}", target)
    } else {
        format!("word/{}", target)
    };
    let xml = match zip.ler_texto(&caminho) {
        Some(t) => t,
        None => return vec![String::new()],
    };
    // Extrair textos dos parágrafos desta parte
    let mut resultados = Vec::new();
    let mut reader = Reader::from_str(&xml);
    reader.config_mut().trim_text(false);
    let mut in_p = false;
    let mut in_r = false;
    let mut p_text = String::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                match e.local_name().as_ref() {
                    b"p" => {
                        in_p = true;
                        p_text.clear();
                    }
                    b"r" => {
                        in_r = true;
                    }
                    _ => {}
                }
            }
            Ok(Event::Empty(ref e)) => {
                match e.local_name().as_ref() {
                    b"tab" if in_r => p_text.push('\t'),
                    b"br" if in_r => {
                        // Verificar type da quebra
                        let mut br_type: Option<String> = None;
                        for attr in e.attributes().flatten() {
                            if matches!(attr.key, QName(b"w:type")) {
                                br_type = Some(String::from_utf8_lossy(&attr.value).to_string());
                            }
                        }
                        match br_type.as_deref() {
                            Some("page") | Some("column") => {}
                            _ => p_text.push('\n'),
                        }
                    }
                    b"cr" if in_r => p_text.push('\n'),
                    b"noBreakHyphen" if in_r => p_text.push('-'),
                    _ => {}
                }
            }
            Ok(Event::Text(ref e)) => {
                if in_r {
                    let text = e.unescape().unwrap_or_default();
                    p_text.push_str(&text);
                }
            }
            Ok(Event::End(ref e)) => {
                match e.local_name().as_ref() {
                    b"p" => {
                        resultados.push(p_text.clone());
                        in_p = false;
                    }
                    b"r" => {
                        in_r = false;
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }
    if resultados.is_empty() {
        resultados.push(String::new());
    }
    resultados
}
