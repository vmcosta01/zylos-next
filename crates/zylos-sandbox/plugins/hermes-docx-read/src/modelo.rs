// Modelo de leitura DOCX para plugin Hermes (Rust/WASM).
// Porta fiel da semântica python-docx 1.2.0 usando apenas quick-xml e serde_json.

use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

/// Nó da árvore DOM simplificada.
#[derive(Debug, Clone)]
pub struct No {
    pub nome: String,
    pub attrs: Vec<(String, String)>,
    pub filhos: Vec<Filho>,
}

/// Filho de um nó: texto ou outro elemento.
#[derive(Debug, Clone)]
pub enum Filho {
    No(No),
    Texto(String),
}

impl No {
    fn attr(&self, nome_local: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == nome_local)
            .map(|(_, v)| v.as_str())
    }

    fn filhos_no(&self) -> impl Iterator<Item = &No> {
        self.filhos.iter().filter_map(|f| match f {
            Filho::No(n) => Some(n),
            _ => None,
        })
    }

    fn filho_no_nome(&self, nome_local: &str) -> Option<&No> {
        self.filhos_no().find(|n| n.nome == nome_local)
    }
}

/// Constrói árvore DOM a partir de XML. Retorna None se falhar.
pub fn arvore(xml: &str) -> Option<No> {
    use quick_xml::events::Event;
    use quick_xml::reader::Reader;

    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);
    let mut pilha: Vec<No> = Vec::new();
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                if pilha.len() >= 512 {
                    return None;
                }
                let nome = String::from_utf8_lossy(e.local_name().as_ref()).to_string();
                let mut attrs = Vec::new();
                for a in e.attributes().flatten() {
                    let chave = String::from_utf8_lossy(a.key.local_name().as_ref()).to_string();
                    let val = String::from_utf8_lossy(&a.value).to_string();
                    attrs.push((chave, val));
                }
                pilha.push(No {
                    nome,
                    attrs,
                    filhos: Vec::new(),
                });
            }
            Ok(Event::Empty(e)) => {
                let nome = String::from_utf8_lossy(e.local_name().as_ref()).to_string();
                let mut attrs = Vec::new();
                for a in e.attributes().flatten() {
                    let chave = String::from_utf8_lossy(a.key.local_name().as_ref()).to_string();
                    let val = String::from_utf8_lossy(&a.value).to_string();
                    attrs.push((chave, val));
                }
                let no = No {
                    nome,
                    attrs,
                    filhos: Vec::new(),
                };
                if let Some(pai) = pilha.last_mut() {
                    pai.filhos.push(Filho::No(no));
                } else {
                    return Some(no);
                }
            }
            Ok(Event::End(_)) => {
                if let Some(no) = pilha.pop() {
                    if let Some(pai) = pilha.last_mut() {
                        pai.filhos.push(Filho::No(no));
                    } else {
                        return Some(no);
                    }
                }
            }
            Ok(Event::Text(e)) => {
                if let Ok(txt) = e.unescape() {
                    let s = txt.to_string();
                    if !s.is_empty() {
                        if let Some(pai) = pilha.last_mut() {
                            pai.filhos.push(Filho::Texto(s));
                        }
                    }
                }
            }
            Ok(Event::CData(e)) => {
                let s = String::from_utf8_lossy(e.as_ref()).to_string();
                if !s.is_empty() {
                    if let Some(pai) = pilha.last_mut() {
                        pai.filhos.push(Filho::Texto(s));
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => return None,
            _ => {}
        }
        buf.clear();
    }
    pilha.into_iter().next()
}

/// Extrai texto de um run (w:r) conforme semântica python-docx.
fn texto_run(r: &No) -> String {
    let mut out = String::new();
    for f in &r.filhos {
        if let Filho::No(n) = f {
            match n.nome.as_str() {
                "t" => {
                    for tf in &n.filhos {
                        if let Filho::Texto(t) = tf {
                            out.push_str(t);
                        }
                    }
                }
                "tab" | "ptab" => out.push('\t'),
                "cr" => out.push('\n'),
                "noBreakHyphen" => out.push('-'),
                "br" => {
                    let tipo = n.attr("type");
                    if tipo.is_none() || tipo == Some("textWrapping") {
                        out.push('\n');
                    }
                }
                _ => {}
            }
        }
    }
    out
}

/// Extrai texto de hyperlink (filhos w:r diretos).
fn texto_hyperlink(hl: &No) -> String {
    let mut out = String::new();
    for f in &hl.filhos {
        if let Filho::No(n) = f {
            if n.nome == "r" {
                out.push_str(&texto_run(n));
            }
        }
    }
    out
}

/// Texto de parágrafo: join de w:r e w:hyperlink diretos.
fn texto_paragrafo(p: &No) -> String {
    let mut out = String::new();
    for f in &p.filhos {
        if let Filho::No(n) = f {
            match n.nome.as_str() {
                "r" => out.push_str(&texto_run(n)),
                "hyperlink" => out.push_str(&texto_hyperlink(n)),
                _ => {}
            }
        }
    }
    out
}

/// Runs diretos de um parágrafo.
fn runs_paragrafo(p: &No) -> Vec<&No> {
    p.filhos_no().filter(|n| n.nome == "r").collect()
}

/// Estilo de parágrafo via pPr/pStyle.
fn estilo_paragrafo_id(p: &No) -> Option<String> {
    p.filho_no_nome("pPr")
        .and_then(|ppr| ppr.filho_no_nome("pStyle"))
        .and_then(|ps| ps.attr("val"))
        .map(|s| s.to_string())
}

/// Estilo de run via rPr/rStyle.
fn estilo_run_id(r: &No) -> Option<String> {
    r.filho_no_nome("rPr")
        .and_then(|rpr| rpr.filho_no_nome("rStyle"))
        .and_then(|rs| rs.attr("val"))
        .map(|s| s.to_string())
}

/// Estilo de tabela via tblPr/tblStyle.
fn estilo_tabela_id(tbl: &No) -> Option<String> {
    tbl.filho_no_nome("tblPr")
        .and_then(|tp| tp.filho_no_nome("tblStyle"))
        .and_then(|ts| ts.attr("val"))
        .map(|s| s.to_string())
}

/// GridSpan de célula (padrão 1).
fn grid_span(tc: &No) -> usize {
    tc.filho_no_nome("tcPr")
        .and_then(|p| p.filho_no_nome("gridSpan"))
        .and_then(|g| g.attr("val"))
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(1)
}

/// Verifica se célula é continuação vertical.
fn eh_vmerge_continue(tc: &No) -> bool {
    if let Some(tcpr) = tc.filho_no_nome("tcPr") {
        if let Some(vm) = tcpr.filho_no_nome("vMerge") {
            match vm.attr("val") {
                None | Some("continue") => return true,
                _ => return false,
            }
        }
    }
    false
}

/// Conteúdo interno de célula: parágrafos e tabelas diretas.
fn conteudo_celula(tc: &No) -> Vec<&No> {
    tc.filhos_no()
        .filter(|n| n.nome == "p" || n.nome == "tbl")
        .collect()
}

/// Parágrafos diretos de célula.
fn paragrafos_celula(tc: &No) -> Vec<&No> {
    tc.filhos_no().filter(|n| n.nome == "p").collect()
}

/// Converte tabela em linhas de texto com resolução de merges.
fn tabela_para_linhas(tbl: &No) -> Vec<Vec<String>> {
    let trs: Vec<&No> = tbl.filhos_no().filter(|n| n.nome == "tr").collect();
    if trs.is_empty() {
        return Vec::new();
    }
    let mut resultado: Vec<Vec<String>> = Vec::with_capacity(trs.len());
    for (ri, tr) in trs.iter().enumerate() {
        let tcs: Vec<&No> = tr.filhos_no().filter(|n| n.nome == "tc").collect();
        let mut linha_atual: Vec<String> = Vec::new();
        let mut col_grade = 0usize;
        for tc in &tcs {
            let span = grid_span(tc);
            if eh_vmerge_continue(tc) {
                // Herda da linha anterior na mesma coluna de grade
                if ri > 0 && col_grade < resultado[ri - 1].len() {
                    let val = resultado[ri - 1][col_grade].clone();
                    for _ in 0..span {
                        linha_atual.push(val.clone());
                    }
                } else {
                    for _ in 0..span {
                        linha_atual.push(String::new());
                    }
                }
            } else {
                let txt = texto_celula(tc);
                for _ in 0..span {
                    linha_atual.push(txt.clone());
                }
            }
            col_grade += span;
        }
        resultado.push(linha_atual);
    }
    resultado
}

/// Texto completo de célula (parágrafos + tabelas aninhadas).
fn texto_celula(tc: &No) -> String {
    let mut partes: Vec<String> = Vec::new();
    for bloco in conteudo_celula(tc) {
        if bloco.nome == "tbl" {
            // Tabela aninhada: entram as células não vazias, linha a linha (como o original).
            for linha in tabela_para_linhas(bloco) {
                partes.extend(linha.into_iter().filter(|t| !t.is_empty()));
            }
        } else if bloco.nome == "p" {
            let t = texto_paragrafo(bloco);
            if !t.is_empty() {
                partes.push(t);
            }
        }
    }
    partes.join("\n")
}

/// Serializa tabela como JSON compatível com python json.dumps(separators=(",", ": "))
fn serializar_tabela_json(linhas: &[Vec<String>]) -> String {
    let mut out = String::from("[");
    for (i, linha) in linhas.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push('[');
        for (j, cel) in linha.iter().enumerate() {
            if j > 0 {
                out.push_str(", ");
            }
            out.push('"');
            for ch in cel.chars() {
                match ch {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    c if c.is_control() => {
                        out.push_str(&format!("\\u{:04x}", c as u32));
                    }
                    c => out.push(c),
                }
            }
            out.push('"');
        }
        out.push(']');
    }
    out.push(']');
    out
}

/// Colunas da tabela = nº de gridCol em tblGrid.
fn cols_tabela(tbl: &No) -> usize {
    tbl.filho_no_nome("tblGrid")
        .map(|g| g.filhos_no().filter(|n| n.nome == "gridCol").count())
        .unwrap_or(0)
}

/// Linhas da tabela = nº de w:tr diretos.
fn rows_tabela(tbl: &No) -> usize {
    tbl.filhos_no().filter(|n| n.nome == "tr").count()
}

/// Mapeia estilos de word/styles.xml.
fn carregar_estilos(zip: &crate::zip::Zip<'_>) -> HashMap<String, (String, String)> {
    let mut mapa: HashMap<String, (String, String)> = HashMap::new();
    if let Some(xml) = zip.ler_texto("word/styles.xml") {
        if let Some(raiz) = arvore(&xml) {
            for st in raiz.filhos_no().filter(|n| n.nome == "style") {
                let tipo = st.attr("type").unwrap_or("").to_string();
                let id = st.attr("styleId").unwrap_or("").to_string();
                let default = st.attr("default") == Some("1");
                let nome_raw = st
                    .filho_no_nome("name")
                    .and_then(|n| n.attr("val"))
                    .unwrap_or("")
                    .to_string();
                let nome_display = mapear_nome_estilo(&nome_raw);
                if !id.is_empty() {
                    mapa.insert(id.clone(), (tipo.clone(), nome_display.clone()));
                }
                if default {
                    let chave_padrao = format!("__default__{}", tipo);
                    mapa.insert(chave_padrao, (tipo, nome_display));
                }
            }
        }
    }
    mapa
}

/// Aplica regra BabelFish para nomes de estilo.
fn mapear_nome_estilo(nome: &str) -> String {
    let lower = nome.to_lowercase();
    match lower.as_str() {
        "caption" => "Caption".to_string(),
        "footer" => "Footer".to_string(),
        "header" => "Header".to_string(),
        _ if lower.starts_with("heading ") => {
            if let Some(num) = lower.strip_prefix("heading ") {
                if num.chars().all(|c| c.is_ascii_digit()) && !num.is_empty() {
                    return format!("Heading {}", num);
                }
            }
            nome.to_string()
        }
        _ => nome.to_string(),
    }
}

/// Resolve nome de estilo dado ID e tipo.
fn resolver_estilo(
    estilos: &HashMap<String, (String, String)>,
    id: Option<&str>,
    tipo: &str,
) -> Option<String> {
    if let Some(sid) = id {
        if let Some((t, nome)) = estilos.get(sid) {
            if t == tipo {
                return Some(nome.clone());
            }
        }
    }
    let chave = format!("__default__{}", tipo);
    estilos.get(&chave).map(|(_, n)| n.clone())
}

/// Carrega relationships de word/_rels/document.xml.rels.
fn carregar_rels(zip: &crate::zip::Zip<'_>) -> HashMap<String, String> {
    let mut mapa = HashMap::new();
    if let Some(xml) = zip.ler_texto("word/_rels/document.xml.rels") {
        if let Some(raiz) = arvore(&xml) {
            for rel in raiz.filhos_no().filter(|n| n.nome == "Relationship") {
                if let (Some(id), Some(target)) = (rel.attr("Id"), rel.attr("Target")) {
                    mapa.insert(id.to_string(), target.to_string());
                }
            }
        }
    }
    mapa
}

/// Obtém sectPr do body: dentro de p/pPr e direto no body.
fn obter_sectprs(body: &No) -> Vec<&No> {
    let mut lista = Vec::new();
    for f in &body.filhos {
        if let Filho::No(n) = f {
            if n.nome == "p" {
                if let Some(ppr) = n.filho_no_nome("pPr") {
                    if let Some(sp) = ppr.filho_no_nome("sectPr") {
                        lista.push(sp);
                    }
                }
            }
        }
    }
    if let Some(sp) = body.filho_no_nome("sectPr") {
        lista.push(sp);
    }
    lista
}

/// Tipos de header/footer na ordem python-docx.
const TIPOS_HDR: [&str; 3] = ["default", "first", "even"];
const TIPOS_FTR: [&str; 3] = ["default", "first", "even"];

/// Extrai referência de header/footer de sectPr.
fn ref_parte_sect<'a>(sect: &'a No, tag: &str, tipo: &str) -> Option<&'a str> {
    for f in &sect.filhos {
        if let Filho::No(n) = f {
            if n.nome == tag
                && (n.attr("type") == Some(tipo) || (tipo == "default" && n.attr("type").is_none()))
            {
                return n.attr("id");
            }
        }
    }
    None
}

/// Processa headers/footers de todas as seções.
fn processar_partes_secao(
    zip: &crate::zip::Zip<'_>,
    body: &No,
    rels: &HashMap<String, String>,
    eh_header: bool,
) -> Vec<String> {
    let sectprs = obter_sectprs(body);
    let mut saida = Vec::new();
    let mut vistos: HashSet<String> = HashSet::new();
    let tags = if eh_header {
        ["headerReference", "header"]
    } else {
        ["footerReference", "footer"]
    };
    let tipos = if eh_header { &TIPOS_HDR } else { &TIPOS_FTR };
    // Cache de partes já carregadas por target
    let mut cache_partes: HashMap<String, Vec<String>> = HashMap::new();
    // Último target conhecido por tipo (para herança)
    let mut ultimo_target: [Option<String>; 3] = [None, None, None];

    for (si, sect) in sectprs.iter().enumerate() {
        for (ti, tipo) in tipos.iter().enumerate() {
            let rid = ref_parte_sect(sect, tags[0], tipo);
            let target_opt = rid.and_then(|r| rels.get(r)).cloned();
            let target_final = target_opt.or_else(|| ultimo_target[ti].clone());

            if let Some(ref tgt) = target_final {
                ultimo_target[ti] = Some(tgt.clone());
                if vistos.contains(tgt) {
                    continue;
                }
                vistos.insert(tgt.clone());

                let textos = if let Some(cache) = cache_partes.get(tgt) {
                    cache.clone()
                } else {
                    let caminho = match tgt.strip_prefix('/') {
                        Some(abs) => abs.to_string(),
                        None => format!("word/{tgt}"),
                    };
                    let mut txts = Vec::new();
                    if let Some(xml) = zip.ler_texto(&caminho) {
                        if let Some(raiz) = arvore(&xml) {
                            // Como o original: primeiro `part.paragraphs`, depois `part.tables`.
                            for n in raiz.filhos_no().filter(|n| n.nome == "p") {
                                txts.push(texto_paragrafo(n));
                            }
                            for n in raiz.filhos_no().filter(|n| n.nome == "tbl") {
                                txts.push(serializar_tabela_json(&tabela_para_linhas(n)));
                            }
                        }
                    }
                    cache_partes.insert(tgt.clone(), txts.clone());
                    txts
                };
                saida.extend(textos);
            } else {
                // O python-docx cria uma parte nova (um parágrafo vazio) nesta seção; as
                // seções seguintes herdam essa mesma parte, que então é pulada.
                let criada = format!("\u{0}criada:{si}:{ti}");
                vistos.insert(criada.clone());
                ultimo_target[ti] = Some(criada);
                saida.push(String::new());
            }
        }
    }
    saida
}

/// Função principal chamada pela validação.
pub fn processar(zip: &crate::zip::Zip<'_>, modo: &str) -> Result<Value, (String, String)> {
    let doc_xml = zip.ler_texto("word/document.xml").ok_or_else(|| {
        (
            "ArquivoInvalidoError".into(),
            "não é um arquivo .docx".into(),
        )
    })?;

    let raiz = arvore(&doc_xml).ok_or_else(|| {
        (
            "ArquivoInvalidoError".into(),
            "não é um arquivo .docx".into(),
        )
    })?;

    let body = raiz.filho_no_nome("body").ok_or_else(|| {
        (
            "ArquivoInvalidoError".into(),
            "não é um arquivo .docx".into(),
        )
    })?;

    let paragrafos: Vec<&No> = body.filhos_no().filter(|n| n.nome == "p").collect();
    let tabelas: Vec<&No> = body.filhos_no().filter(|n| n.nome == "tbl").collect();

    match modo {
        "texto" => {
            let body_texts: Vec<Value> = paragrafos
                .iter()
                .map(|p| Value::String(texto_paragrafo(p)))
                .collect();
            let tables_data: Vec<Value> = tabelas
                .iter()
                .map(|t| {
                    let linhas = tabela_para_linhas(t);
                    let rows: Vec<Value> = linhas
                        .into_iter()
                        .map(|row| {
                            let cells: Vec<Value> = row.into_iter().map(Value::String).collect();
                            Value::Array(cells)
                        })
                        .collect();
                    Value::Array(rows)
                })
                .collect();

            let rels = carregar_rels(zip);
            let headers = processar_partes_secao(zip, body, &rels, true);
            let footers = processar_partes_secao(zip, body, &rels, false);

            let hdr_vals: Vec<Value> = headers.into_iter().map(Value::String).collect();
            let ftr_vals: Vec<Value> = footers.into_iter().map(Value::String).collect();

            Ok(json!({
                "body": body_texts,
                "tables": tables_data,
                "headers": hdr_vals,
                "footers": ftr_vals
            }))
        }
        "estrutura" => {
            let estilos = carregar_estilos(zip);
            let mut outline = Vec::new();
            for (i, p) in paragrafos.iter().enumerate() {
                let est_id = estilo_paragrafo_id(p);
                let nome_est = resolver_estilo(&estilos, est_id.as_deref(), "paragraph");
                if let Some(ref nome) = nome_est {
                    if nome.starts_with("Heading") {
                        let level = nome
                            .split_whitespace()
                            .last()
                            .and_then(|s| s.parse::<u32>().ok())
                            .unwrap_or(1);
                        outline.push(json!({
                            "index": i,
                            "level": level,
                            "text": texto_paragrafo(p)
                        }));
                    }
                }
            }
            let table_infos: Vec<Value> = tabelas
                .iter()
                .map(|t| {
                    json!({
                        "rows": rows_tabela(t),
                        "cols": cols_tabela(t)
                    })
                })
                .collect();
            let sect_count = obter_sectprs(body).len();
            Ok(json!({
                "outline": outline,
                "paragraph_count": paragrafos.len(),
                "table_count": tabelas.len(),
                "tables": table_infos,
                "section_count": sect_count
            }))
        }
        "estilos" => {
            let estilos_map = carregar_estilos(zip);
            let mut usados: HashSet<String> = HashSet::new();

            for p in &paragrafos {
                let eid = estilo_paragrafo_id(p);
                if let Some(nome) = resolver_estilo(&estilos_map, eid.as_deref(), "paragraph") {
                    usados.insert(nome);
                }
                for r in runs_paragrafo(p) {
                    let rid = estilo_run_id(r);
                    if let Some(nome) = resolver_estilo(&estilos_map, rid.as_deref(), "character") {
                        usados.insert(nome);
                    }
                }
            }

            for t in &tabelas {
                let tid = estilo_tabela_id(t);
                if let Some(nome) = resolver_estilo(&estilos_map, tid.as_deref(), "table") {
                    usados.insert(nome);
                }
                for tr in t.filhos_no().filter(|n| n.nome == "tr") {
                    for tc in tr.filhos_no().filter(|n| n.nome == "tc") {
                        for cp in paragrafos_celula(tc) {
                            let eid = estilo_paragrafo_id(cp);
                            if let Some(nome) =
                                resolver_estilo(&estilos_map, eid.as_deref(), "paragraph")
                            {
                                usados.insert(nome);
                            }
                        }
                    }
                }
            }

            let mut lista: Vec<String> = usados.into_iter().collect();
            lista.sort();
            let vals: Vec<Value> = lista.into_iter().map(Value::String).collect();
            Ok(json!({ "styles": vals }))
        }
        _ => Err((
            "ArgumentoInvalidoError".into(),
            format!("modo desconhecido: {}", modo),
        )),
    }
}
