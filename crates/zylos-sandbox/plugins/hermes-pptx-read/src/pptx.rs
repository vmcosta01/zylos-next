//! Lógica de leitura do PPTX, porta direta do `pptx_read.py`.
//! Usa apenas `serde_json`, `quick-xml` e o módulo `zip` local.

use quick_xml::events::{BytesStart, Event};
use quick_xml::name::QName;
use quick_xml::Reader;
use serde_json::{json, Value};
use std::collections::HashMap;

use crate::figuras;
use crate::zip::Zip;

pub(crate) type Erro = (String, String);

fn invalida(m: impl Into<String>) -> Erro {
    ("EntradaInvalidaError".to_string(), m.into())
}

pub(crate) fn arquivo_invalido() -> Erro {
    (
        "ArquivoInvalidoError".to_string(),
        "não é um arquivo .pptx".to_string(),
    )
}

/// Entrada → `{"modo", "resultado"}`, com os erros do adaptador da gravação, na mesma ordem
/// de validação. A mensagem sai aparada, como o gravador a lê do traceback.
pub fn ler(entrada: &Value) -> Result<Value, Erro> {
    ler_bruto(entrada).map_err(|(t, m)| (t, m.trim().to_string()))
}

fn ler_bruto(entrada: &Value) -> Result<Value, Erro> {
    let obj = entrada
        .as_object()
        .ok_or_else(|| invalida("entrada precisa ser um objeto JSON"))?;
    let b64 = match obj.get("arquivo_b64") {
        Some(Value::String(s)) => s.as_str(),
        _ => return Err(invalida("arquivo_b64 é obrigatório e precisa ser texto")),
    };
    let dados = decode_b64(b64).ok_or_else(|| invalida("arquivo_b64 não é base64 válido"))?;
    if encode_b64(&dados) != b64 {
        return Err(invalida("arquivo_b64 não é canônico"));
    }
    let modo = match obj.get("modo") {
        Some(Value::String(s)) => s.as_str(),
        _ => return Err(invalida("modo é obrigatório e precisa ser texto")),
    };
    if !["padrao", "outline", "notas"].contains(&modo) {
        return Err(invalida(format!("modo desconhecido: {modo}")));
    }

    let zip = Zip::abrir(&dados).ok_or_else(arquivo_invalido)?;
    if zip.ler("ppt/presentation.xml").is_none() {
        return Err(arquivo_invalido());
    }
    let resultado = if modo == "notas" {
        ler_notas(&zip)?
    } else {
        // "padrao" e "outline" dão a mesma saída no original.
        ler_outline(&zip)?
    };
    Ok(json!({"modo": modo, "resultado": resultado}))
}

const ALFABETO: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// `base64.b64decode(texto, validate=True)` do Python: só o alfabeto seguido de até dois
/// `=`, e o preenchimento precisa bastar para o resto de bits.
fn decode_b64(input: &str) -> Option<Vec<u8>> {
    let corpo = input.trim_end_matches('=');
    let pad = input.len() - corpo.len();
    if pad > 2 || corpo.bytes().any(|b| !ALFABETO.contains(&b)) {
        return None;
    }
    match corpo.len() % 4 {
        1 => return None,
        2 if pad < 2 => return None,
        3 if pad < 1 => return None,
        _ => {}
    }
    let mut buf = Vec::with_capacity(corpo.len() * 3 / 4);
    let mut accum: u32 = 0;
    let mut bits: u32 = 0;
    for b in corpo.bytes() {
        let val = ALFABETO.iter().position(|&c| c == b)? as u32;
        accum = (accum << 6) | val;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            buf.push((accum >> bits) as u8);
            accum &= (1 << bits) - 1;
        }
    }
    Some(buf)
}

fn encode_b64(dados: &[u8]) -> String {
    let mut s = String::with_capacity(dados.len().div_ceil(3) * 4);
    for bloco in dados.chunks(3) {
        let n = match bloco.len() {
            1 => (bloco[0] as u32) << 16,
            2 => (bloco[0] as u32) << 16 | (bloco[1] as u32) << 8,
            _ => (bloco[0] as u32) << 16 | (bloco[1] as u32) << 8 | bloco[2] as u32,
        };
        for k in 0..4 {
            if k <= bloco.len() {
                s.push(ALFABETO[(n >> (18 - 6 * k) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

/// Extrai apenas as notas dos slides, na ordem de apresentação.
fn ler_notas(zip: &Zip) -> Result<Value, (String, String)> {
    let pres_xml = zip.ler_texto("ppt/presentation.xml").unwrap_or_default();
    let rels_xml = zip
        .ler_texto("ppt/_rels/presentation.xml.rels")
        .unwrap_or_default();
    let rels = parse_rels_por_id(&rels_xml);

    let slide_ids = parse_slide_ids(&pres_xml);
    let mut notes_list = Vec::new();

    for (_id, r_id) in &slide_ids {
        let slide_path = match rels.get(r_id.as_str()) {
            Some(p) => p.clone(),
            None => continue,
        };
        // Caminho relativo: "slides/slide1.xml" -> "ppt/slides/slide1.xml"
        let full_slide = format!("ppt/{}", slide_path);

        // Procura relação notesSlide no .rels do slide
        let slide_name = slide_path.strip_prefix("slides/").unwrap_or(&slide_path);
        let notes_rel_path = format!("ppt/slides/_rels/{}.rels", slide_name);
        let notes_target = if let Some(nr) = zip.ler_texto(&notes_rel_path) {
            let nr_map = parse_rels_por_tipo(&nr);
            nr_map.get("http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesSlide")
                .cloned()
        } else {
            None
        };

        if let Some(nt) = notes_target {
            // nt é algo como "../notesSlides/notesSlide1.xml"
            let notes_full = resolve_relative(&full_slide, &nt);
            if let Some(xml) = zip.ler_texto(&notes_full) {
                let txt = extract_notes_body(&xml);
                notes_list.push(json!(txt));
            } else {
                notes_list.push(Value::Null);
            }
        } else {
            notes_list.push(Value::Null);
        }
    }

    Ok(json!({
        "ok": true,
        "notes": notes_list
    }))
}

/// Texto do placeholder `body` das notas (`notes_text_frame.text` do python-pptx):
/// parágrafos unidos por "\n", `a:br` vira "\v". Só o primeiro placeholder `body` conta.
fn extract_notes_body(xml: &str) -> String {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);
    let mut buf = Vec::new();
    let mut no_sp = false;
    let mut sp_e_body = false;
    let mut achou = false;
    let mut em_t = false;
    let mut paragrafos: Vec<String> = Vec::new();
    let mut atual = String::new();
    let mut corpo: Vec<String> = Vec::new();

    loop {
        let ev = reader.read_event_into(&mut buf);
        match ev {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let vazio = matches!(ev, Ok(Event::Empty(_)));
                match e.name() {
                    QName(b"p:sp") if !vazio => {
                        no_sp = true;
                        sp_e_body = false;
                        paragrafos.clear();
                    }
                    QName(b"p:ph") if no_sp => {
                        sp_e_body = e
                            .attributes()
                            .flatten()
                            .any(|a| a.key == QName(b"type") && a.value.as_ref() == b"body");
                    }
                    QName(b"a:p") => {
                        atual.clear();
                        if vazio {
                            paragrafos.push(String::new());
                        }
                    }
                    QName(b"a:t") if !vazio => em_t = true,
                    QName(b"a:br") => atual.push('\u{000B}'),
                    _ => {}
                }
            }
            Ok(Event::Text(e)) if em_t => {
                if let Ok(t) = e.unescape() {
                    atual.push_str(&t);
                }
            }
            Ok(Event::End(e)) => match e.name() {
                QName(b"a:t") => em_t = false,
                QName(b"a:p") => paragrafos.push(std::mem::take(&mut atual)),
                QName(b"p:sp") => {
                    no_sp = false;
                    if sp_e_body && !achou {
                        achou = true;
                        corpo = std::mem::take(&mut paragrafos);
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    corpo.join("\n")
}

/// Gera o outline completo do PPTX.
fn ler_outline(zip: &Zip) -> Result<Value, (String, String)> {
    let pres_xml = zip.ler_texto("ppt/presentation.xml").unwrap_or_default();
    let rels_xml = zip
        .ler_texto("ppt/_rels/presentation.xml.rels")
        .unwrap_or_default();
    let rels = parse_rels_por_id(&rels_xml);

    // Slide size
    let (cx, cy) = parse_slide_size(&pres_xml);
    let w_inches = round3(cx as f64 / 914400.0);
    let h_inches = round3(cy as f64 / 914400.0);

    // Layouts disponíveis (primeiro slide master)
    let layouts = parse_layouts_available(zip, &pres_xml, &rels);

    // Slides na ordem de p:sldIdLst
    let slide_ids = parse_slide_ids(&pres_xml);
    let mut slides_out = Vec::new();

    for (idx, (_sld_id, r_id)) in slide_ids.iter().enumerate() {
        let slide_path = match rels.get(r_id.as_str()) {
            Some(p) => p.clone(),
            None => continue,
        };
        let full_slide = format!("ppt/{}", slide_path);
        let slide_xml = zip.ler_texto(&full_slide).unwrap_or_default();

        // Layout do slide via relação
        let slide_name = slide_path.strip_prefix("slides/").unwrap_or(&slide_path);
        let slide_rels_path = format!("ppt/slides/_rels/{}.rels", slide_name);
        let slide_rels = zip.ler_texto(&slide_rels_path);
        let layout_name = if let Some(sr) = &slide_rels {
            let sr_map = parse_rels_por_tipo(sr);
            if let Some(lp) = sr_map.get(
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout",
            ) {
                // lp é algo como "../slideLayouts/slideLayout1.xml"
                let layout_full = resolve_relative(&full_slide, lp);
                if let Some(lx) = zip.ler_texto(&layout_full) {
                    parse_nome_csld(&lx).unwrap_or_default()
                } else {
                    String::new()
                }
            } else {
                String::new()
            }
        } else {
            String::new()
        };

        // Notas
        let notes_text = {
            let notes_rel_path = format!("ppt/slides/_rels/{}.rels", slide_name);
            if let Some(nr) = zip.ler_texto(&notes_rel_path) {
                let nr_map = parse_rels_por_tipo(&nr);
                if let Some(nt) = nr_map.get("http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesSlide") {
                    let notes_full = resolve_relative(&full_slide, nt);
                    if let Some(nx) = zip.ler_texto(&notes_full) {
                        let t = extract_notes_body(&nx);
                        Some(t) // como o python-pptx: notas vazias dão "", não null
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            }
        };

        // Formas (iter_shapes recursivo)
        let shapes = parse_shapes(&slide_xml)?;
        let partes = parse_rels_por_id(slide_rels.as_deref().unwrap_or_default());
        let parte = |id: &Option<String>| {
            let alvo = partes.get(id.as_deref()?)?;
            Some(resolve_relative(&full_slide, alvo))
        };

        let mut texts: Vec<String> = Vec::new();
        let mut tables: Vec<Vec<Vec<String>>> = Vec::new();
        let mut images: Vec<Value> = Vec::new();
        let mut charts: Vec<Value> = Vec::new();

        for shape in &shapes {
            match shape {
                ShapeKind::TextFrame(t) => {
                    if !t.trim().is_empty() {
                        texts.push(t.clone());
                    }
                }
                ShapeKind::Table(rows) => {
                    tables.push(rows.clone());
                }
                ShapeKind::Picture(id) => {
                    let lida = parte(id).and_then(|p| Some((zip.ler(&p)?, p)));
                    images.push(match lida {
                        Some((bytes, p)) => figuras::imagem(&p, &bytes)?,
                        None => figuras::imagem_ilegivel(),
                    });
                }
                ShapeKind::Chart(id) => {
                    let xml = parte(id).and_then(|p| zip.ler_texto(&p));
                    charts.push(figuras::grafico(&xml.ok_or_else(arquivo_invalido)?)?);
                }
            }
        }

        let notes_val = match notes_text {
            Some(t) => json!(t),
            None => Value::Null,
        };

        slides_out.push(json!({
            "index": idx,
            "layout": layout_name,
            "texts": texts,
            "tables": tables,
            "images": images,
            "charts": charts,
            "notes": notes_val
        }));
    }

    Ok(json!({
        "ok": true,
        "slide_count": slide_ids.len(),
        "slide_size_inches": [w_inches, h_inches],
        "layouts_available": layouts,
        "slides": slides_out
    }))
}

/// Arredonda para 3 casas decimais igual ao Python round(x, 3).
fn round3(x: f64) -> f64 {
    let factor = 1000.0;
    (x * factor).round() / factor
}

/// Resolve caminho relativo dentro do ZIP (ex: "ppt/slides/slide1.xml" + "../notesSlides/n1.xml")
fn resolve_relative(base: &str, rel: &str) -> String {
    if let Some(abs) = rel.strip_prefix('/') {
        return abs.to_string();
    }
    let mut parts: Vec<&str> = base.split('/').collect();
    parts.pop(); // remove o arquivo base
    for seg in rel.split('/') {
        match seg {
            "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

/// Mapeia Relationship Id -> Target.
fn parse_rels_por_id(xml: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Empty(e)) | Ok(Event::Start(e)) => {
                if e.name() == QName(b"Relationship") {
                    let mut id = String::new();
                    let mut target = String::new();
                    for attr in e.attributes().flatten() {
                        match attr.key {
                            QName(b"Id") => id = String::from_utf8_lossy(&attr.value).to_string(),
                            QName(b"Target") => {
                                target = String::from_utf8_lossy(&attr.value).to_string()
                            }
                            _ => {}
                        }
                    }
                    if !id.is_empty() && !target.is_empty() {
                        map.insert(id, target);
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    map
}

/// Mapeia Relationship Type -> primeiro Target encontrado.
fn parse_rels_por_tipo(xml: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Empty(e)) | Ok(Event::Start(e)) => {
                if e.name() == QName(b"Relationship") {
                    let mut target = String::new();
                    let mut rtype = String::new();
                    for attr in e.attributes().flatten() {
                        match attr.key {
                            QName(b"Target") => {
                                target = String::from_utf8_lossy(&attr.value).to_string()
                            }
                            QName(b"Type") => {
                                rtype = String::from_utf8_lossy(&attr.value).to_string()
                            }
                            _ => {}
                        }
                    }
                    if !rtype.is_empty() && !target.is_empty() {
                        map.entry(rtype).or_insert(target);
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    map
}

/// Extrai lista de (sldId, r:id) na ordem de <p:sldIdLst>.
fn parse_slide_ids(xml: &str) -> Vec<(String, String)> {
    let mut ids = Vec::new();
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    let mut in_list = false;
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                if e.name() == QName(b"p:sldIdLst") {
                    in_list = true;
                } else if in_list && e.name() == QName(b"p:sldId") {
                    let mut sid = String::new();
                    let mut rid = String::new();
                    for attr in e.attributes().flatten() {
                        match attr.key {
                            QName(b"id") => sid = String::from_utf8_lossy(&attr.value).to_string(),
                            QName(b"r:id") => {
                                rid = String::from_utf8_lossy(&attr.value).to_string()
                            }
                            _ => {}
                        }
                    }
                    ids.push((sid, rid));
                }
            }
            Ok(Event::End(e)) => {
                if e.name() == QName(b"p:sldIdLst") {
                    in_list = false;
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    ids
}

/// Extrai cx e cy de <p:sldSz>.
fn parse_slide_size(xml: &str) -> (i64, i64) {
    let mut cx: i64 = 0;
    let mut cy: i64 = 0;
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Empty(e)) | Ok(Event::Start(e)) => {
                if e.name() == QName(b"p:sldSz") {
                    for attr in e.attributes().flatten() {
                        match attr.key {
                            QName(b"cx") => {
                                cx = String::from_utf8_lossy(&attr.value).parse().unwrap_or(0)
                            }
                            QName(b"cy") => {
                                cy = String::from_utf8_lossy(&attr.value).parse().unwrap_or(0)
                            }
                            _ => {}
                        }
                    }
                    break;
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    (cx, cy)
}

/// Extrai nomes dos layouts do primeiro slide master.
fn parse_layouts_available(
    zip: &Zip,
    pres_xml: &str,
    rels: &HashMap<String, String>,
) -> Vec<String> {
    // Acha o primeiro sldMasterId
    let mut master_rid = String::new();
    let mut reader = Reader::from_str(pres_xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    let mut in_master_list = false;
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                if e.name() == QName(b"p:sldMasterIdLst") {
                    in_master_list = true;
                } else if in_master_list && e.name() == QName(b"p:sldMasterId") {
                    for attr in e.attributes().flatten() {
                        if attr.key == QName(b"r:id") {
                            master_rid = String::from_utf8_lossy(&attr.value).to_string();
                            break;
                        }
                    }
                    break; // só o primeiro
                }
            }
            Ok(Event::End(e)) => {
                if e.name() == QName(b"p:sldMasterIdLst") {
                    break;
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }

    if master_rid.is_empty() {
        return Vec::new();
    }

    let master_path = match rels.get(&master_rid) {
        Some(p) => p.clone(),
        None => return Vec::new(),
    };
    let full_master = format!("ppt/{}", master_path);
    let master_xml = zip.ler_texto(&full_master).unwrap_or_default();

    // Extrai r:id dos layouts na ordem de p:sldLayoutIdLst
    let mut layout_rids = Vec::new();
    let mut reader = Reader::from_str(&master_xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    let mut in_layout_list = false;
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                if e.name() == QName(b"p:sldLayoutIdLst") {
                    in_layout_list = true;
                } else if in_layout_list && e.name() == QName(b"p:sldLayoutId") {
                    for attr in e.attributes().flatten() {
                        if attr.key == QName(b"r:id") {
                            layout_rids.push(String::from_utf8_lossy(&attr.value).to_string());
                        }
                    }
                }
            }
            Ok(Event::End(e)) => {
                if e.name() == QName(b"p:sldLayoutIdLst") {
                    break;
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }

    // Resolve cada r:id via _rels do master
    let master_name = master_path
        .strip_prefix("slideMasters/")
        .unwrap_or(&master_path);
    let master_rels_path = format!("ppt/slideMasters/_rels/{}.rels", master_name);
    let master_rels_xml = zip.ler_texto(&master_rels_path).unwrap_or_default();
    let master_rels = parse_rels_por_id(&master_rels_xml);

    let mut names = Vec::new();
    for rid in &layout_rids {
        if let Some(lp) = master_rels.get(rid) {
            let layout_full = resolve_relative(&full_master, lp);
            if let Some(lx) = zip.ler_texto(&layout_full) {
                if let Some(n) = parse_nome_csld(&lx) {
                    names.push(n);
                }
            }
        }
    }
    names
}

/// Extrai atributo name de <p:cSld>.
fn parse_nome_csld(xml: &str) -> Option<String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                if e.name() == QName(b"p:cSld") {
                    for attr in e.attributes().flatten() {
                        if attr.key == QName(b"name") {
                            return Some(String::from_utf8_lossy(&attr.value).to_string());
                        }
                    }
                    return None;
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    None
}

/// Representação interna de formas extraídas.
enum ShapeKind {
    TextFrame(String),
    Table(Vec<Vec<String>>),
    /// Id da relação com a parte da imagem; `None` quando a imagem não está no arquivo.
    Picture(Option<String>),
    /// Id da relação com a parte do gráfico.
    Chart(Option<String>),
}

/// O que se sabe de um `p:pic` até ele fechar.
#[derive(Default)]
struct Imagem {
    id: Option<String>,
    /// Placeholder e vídeo têm outro tipo no python-pptx: não contam como imagem.
    outro_tipo: bool,
}

impl Imagem {
    fn anotar(&mut self, nome: QName, e: &BytesStart) {
        match nome {
            QName(b"p:ph" | b"a:videoFile") => self.outro_tipo = true,
            QName(b"a:blip") if self.id.is_none() => self.id = atributo(e, b"r:embed"),
            _ => {}
        }
    }
}

fn atributo(e: &BytesStart, nome: &[u8]) -> Option<String> {
    let a = e.try_get_attribute(nome).ok()??;
    Some(a.unescape_value().ok()?.into_owned())
}

/// Extrai todas as formas do spTree, descendo em grupos.
fn parse_shapes(xml: &str) -> Result<Vec<ShapeKind>, Erro> {
    let mut shapes = Vec::new();
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);
    let mut buf = Vec::new();

    // Pilha para rastrear contexto
    #[derive(PartialEq)]
    enum Ctx {
        Root,
        Sp,
        GrpSp,
        GraphicFrame,
        Tc,
    }
    let mut stack: Vec<Ctx> = vec![Ctx::Root];

    // Buffers temporários
    let mut text_buf: Vec<String> = Vec::new(); // parágrafos
    let mut para_runs: Vec<String> = Vec::new();
    let mut table_rows: Vec<Vec<String>> = Vec::new();
    let mut current_row: Vec<String> = Vec::new();
    let mut cell_paras: Vec<String> = Vec::new();
    let mut cell_runs: Vec<String> = Vec::new();
    let mut tem_txbody_no_sp = false;
    let mut em_t = false;
    let mut imagem: Option<Imagem> = None;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => match e.name() {
                QName(b"p:sp") => {
                    stack.push(Ctx::Sp);
                    tem_txbody_no_sp = false;
                    text_buf.clear();
                    para_runs.clear();
                    em_t = false;
                }
                QName(b"p:grpSp") => {
                    stack.push(Ctx::GrpSp);
                }
                QName(b"p:graphicFrame") => {
                    stack.push(Ctx::GraphicFrame);
                    table_rows.clear();
                    current_row.clear();
                    em_t = false;
                }
                QName(b"a:tr") => {
                    current_row.clear();
                }
                QName(b"a:tc") => {
                    stack.push(Ctx::Tc);
                    cell_paras.clear();
                }
                QName(b"p:txBody") => {
                    if stack.last() == Some(&Ctx::Sp) {
                        tem_txbody_no_sp = true;
                    }
                }
                QName(b"a:p") => {
                    para_runs.clear();
                    if stack.last() == Some(&Ctx::Tc) {
                        cell_runs.clear();
                    }
                }
                QName(b"a:t") => {
                    em_t = true;
                }
                QName(b"a:br") => {
                    if stack.last() == Some(&Ctx::Tc) {
                        cell_runs.push("\u{000B}".to_string());
                    } else if stack.iter().rev().any(|c| *c == Ctx::Sp) {
                        para_runs.push("\u{000B}".to_string());
                    }
                }
                // O python-pptx não olha dentro de `mc:AlternateContent`; o prefixo varia.
                nome if nome.local_name().as_ref() == b"AlternateContent" => {
                    if reader.read_to_end(e.name()).is_err() {
                        return Err(arquivo_invalido());
                    }
                }
                QName(b"p:pic") => imagem = Some(Imagem::default()),
                nome => {
                    if let Some(i) = imagem.as_mut() {
                        i.anotar(nome, &e);
                    }
                    if nome == QName(b"c:chart") {
                        shapes.push(ShapeKind::Chart(atributo(&e, b"r:id")));
                    }
                }
            },
            // Elementos sem filhos: `<a:br/>` (vira \v) e `<a:p/>` (parágrafo vazio, conta no "\n").
            Ok(Event::Empty(e)) => match e.name() {
                QName(b"a:br") => {
                    if stack.last() == Some(&Ctx::Tc) {
                        cell_runs.push("\u{000B}".to_string());
                    } else if stack.iter().rev().any(|c| *c == Ctx::Sp) {
                        para_runs.push("\u{000B}".to_string());
                    }
                }
                QName(b"a:p") => {
                    if stack.last() == Some(&Ctx::Tc) {
                        cell_paras.push(String::new());
                    } else if stack.iter().rev().any(|c| *c == Ctx::Sp) {
                        text_buf.push(String::new());
                    }
                }
                nome => {
                    if let Some(i) = imagem.as_mut() {
                        i.anotar(nome, &e);
                    }
                    if nome == QName(b"c:chart") {
                        shapes.push(ShapeKind::Chart(atributo(&e, b"r:id")));
                    }
                }
            },
            Ok(Event::Text(e)) if em_t => {
                if let Ok(txt) = e.unescape() {
                    let s = txt.to_string();
                    if !s.is_empty() {
                        if stack.last() == Some(&Ctx::Tc) {
                            cell_runs.push(s);
                        } else if stack.iter().rev().any(|c| *c == Ctx::Sp) {
                            para_runs.push(s);
                        }
                    }
                }
            }
            Ok(Event::End(e)) => match e.name() {
                QName(b"a:t") => {
                    em_t = false;
                }
                QName(b"a:p") => {
                    if stack.last() == Some(&Ctx::Tc) {
                        cell_paras.push(cell_runs.concat());
                    } else if stack.iter().rev().any(|c| *c == Ctx::Sp) {
                        text_buf.push(para_runs.concat());
                    }
                }
                QName(b"a:tc") => {
                    let cell_text = cell_paras.join("\n");
                    current_row.push(cell_text);
                    if matches!(stack.last(), Some(Ctx::Tc)) {
                        stack.pop();
                    }
                }
                QName(b"a:tr") => {
                    table_rows.push(current_row.clone());
                }
                QName(b"p:sp") => {
                    if tem_txbody_no_sp {
                        let full = text_buf.join("\n");
                        shapes.push(ShapeKind::TextFrame(full));
                    }
                    if matches!(stack.last(), Some(Ctx::Sp)) {
                        stack.pop();
                    }
                }
                QName(b"p:pic") => {
                    if let Some(i) = imagem.take().filter(|i| !i.outro_tipo) {
                        shapes.push(ShapeKind::Picture(i.id));
                    }
                }
                QName(b"p:grpSp") => {
                    if matches!(stack.last(), Some(Ctx::GrpSp)) {
                        stack.pop();
                    }
                }
                QName(b"p:graphicFrame") => {
                    if !table_rows.is_empty() {
                        shapes.push(ShapeKind::Table(table_rows.clone()));
                    }
                    if matches!(stack.last(), Some(Ctx::GraphicFrame)) {
                        stack.pop();
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(_) => return Err(arquivo_invalido()),
            _ => {}
        }
        buf.clear();
    }
    Ok(shapes)
}
