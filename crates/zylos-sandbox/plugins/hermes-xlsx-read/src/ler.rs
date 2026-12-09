//! Lógica de negócio para leitura de XLSX compatível com openpyxl 3.1.5.
//! Valida entradas e delega parsing ao crate hermes-xlsx-csv.

use std::collections::{BTreeMap, HashMap};

use serde_json::{json, Map, Value};

// Reutilizamos estruturas e funções públicas do leitor CSV
use zylos_plugin_hermes_xlsx_csv::xlsx::{
    arquivo_invalido, base64_canonico, data_iso, escrever_linha, hora_iso, ler_aba, nos, resolver,
    texto, Livro, No,
};

type Erro = (String, String);

fn erro(tipo: &str, msg: impl Into<String>) -> Erro {
    (tipo.to_string(), msg.into())
}

/// Função principal chamada pelo plugin WASM.
pub fn ler(entrada: &Value) -> Result<Value, Erro> {
    ler_bruto(entrada).map_err(|(t, m)| (t, m.trim().to_string()))
}

fn ler_bruto(entrada: &Value) -> Result<Value, Erro> {
    let obj = entrada
        .as_object()
        .ok_or_else(|| erro("EntradaInvalidaError", "entrada precisa ser um objeto JSON"))?;

    let b64 = match obj.get("arquivo_b64") {
        Some(Value::String(s)) => s,
        _ => {
            return Err(erro(
                "EntradaInvalidaError",
                "arquivo_b64 é obrigatório e deve ser string",
            ))
        }
    };

    let dados = base64_canonico(b64)
        .ok_or_else(|| erro("EntradaInvalidaError", "arquivo_b64 não é base64 válido"))?;

    let modo = match obj.get("modo") {
        Some(Value::String(s)) => s.as_str(),
        _ => {
            return Err(erro(
                "EntradaInvalidaError",
                "modo é obrigatório e deve ser string",
            ))
        }
    };

    const MODOS: &[&str] = &["folhas", "json", "csv", "formulas", "notas", "nomes"];
    if !MODOS.contains(&modo) {
        return Err(erro(
            "EntradaInvalidaError",
            format!("modo desconhecido: {modo}"),
        ));
    }

    let aba = match obj.get("aba") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(s.as_str()),
        _ => return Err(erro("EntradaInvalidaError", "aba precisa ser texto")),
    };

    let so_valores = match obj.get("so_valores") {
        None => false,
        Some(Value::Bool(b)) => *b,
        _ => {
            return Err(erro(
                "EntradaInvalidaError",
                "so_valores precisa ser true ou false",
            ))
        }
    };

    let livro = Livro::abrir(&dados)?;

    match modo {
        "folhas" => cmd_folhas(&livro),
        "nomes" => cmd_nomes(&livro),
        "json" => cmd_json(&livro, aba, so_valores),
        "csv" => cmd_csv(&livro, aba, so_valores),
        "formulas" => cmd_formulas(&livro, aba, so_valores),
        "notas" => cmd_notas(&livro, aba),
        _ => Err(erro(
            "EntradaInvalidaError",
            format!("modo desconhecido: {modo}"),
        )),
    }
    .map(|resultado| json!({"modo": modo, "resultado": resultado}))
}

// --- Comandos ---

fn cmd_folhas(livro: &Livro) -> Result<Value, Erro> {
    let mut sheets = Vec::new();
    for (titulo, caminho) in &livro.abas {
        let xml = livro.zip.ler_texto(caminho).ok_or_else(arquivo_invalido)?;

        // Verificações de suporte antes de processar metadados
        if verificar_table_parts(&xml)? {
            return Err(erro(
                "NaoSuportadoError",
                "tabelas ainda não foram portadas",
            ));
        }
        if verificar_charts(livro, caminho)? {
            return Err(erro(
                "NaoSuportadoError",
                "gráficos ainda não foram portados",
            ));
        }

        let celulas = ler_aba(&xml, livro, true)?;
        let dims = calcular_dimensoes(&celulas);
        let merged = extrair_merged(&xml)?;
        let freeze = extrair_freeze(&xml);
        let autofilter = extrair_autofilter(&xml);
        let protected = extrair_protection(&xml);

        sheets.push(json!({
            "name": titulo,
            "dimensions": dims.raw,
            "max_row": dims.max_row,
            "max_col": dims.max_col,
            "merged": merged,
            "charts": 0,
            "freeze_panes": freeze,
            "autofilter": autofilter,
            "tables": {},
            "protected": protected
        }));
    }

    let defined_names = extrair_defined_names(livro)?;

    Ok(json!({
        "sheets": sheets,
        "defined_names": defined_names
    }))
}

fn cmd_nomes(livro: &Livro) -> Result<Value, Erro> {
    let names = extrair_defined_names(livro)?;
    Ok(json!({ "defined_names": names }))
}

fn cmd_json(livro: &Livro, aba: Option<&str>, so_valores: bool) -> Result<Value, Erro> {
    let (titulo, celulas) = ler_abas_completa(livro, aba, so_valores)?;
    let rows = celulas_para_json_rows(&celulas);

    Ok(json!({
        "sheet": titulo,
        "rows": rows
    }))
}

fn cmd_csv(livro: &Livro, aba: Option<&str>, so_valores: bool) -> Result<Value, Erro> {
    let (_titulo, celulas) = ler_abas_completa(livro, aba, so_valores)?;

    let mut csv = String::new();
    if celulas.is_empty() {
        return Ok(Value::String(csv));
    }

    let max_row = celulas.keys().map(|k| k.0).max().unwrap_or(1);
    let max_col = celulas.keys().map(|k| k.1).max().unwrap_or(1);

    for r in 1..=max_row {
        let mut campos = Vec::with_capacity(max_col as usize);
        for c in 1..=max_col {
            let val = celulas.get(&(r, c)).map(texto).unwrap_or_default();
            campos.push(val);
        }
        escrever_linha(&mut csv, &campos, ',');
    }

    Ok(Value::String(csv))
}

fn cmd_formulas(livro: &Livro, aba: Option<&str>, _so_valores: bool) -> Result<Value, Erro> {
    let abas_alvo = resolver_abas(livro, aba)?;
    let mut formulas = Vec::new();

    for (titulo, caminho) in abas_alvo {
        let xml = livro.zip.ler_texto(caminho).ok_or_else(arquivo_invalido)?;

        let celulas_f = ler_aba(&xml, livro, false)?;
        let celulas_v = ler_aba(&xml, livro, true)?;

        for ((row, col), cel) in &celulas_f {
            if let zylos_plugin_hermes_xlsx_csv::xlsx::Celula::Texto(txt) = cel {
                if txt.starts_with('=') {
                    let coord = coords_para_str(*row, *col);
                    let cached = celulas_v.get(&(*row, *col)).map(celula_para_json_value);
                    formulas.push(json!({
                        "sheet": titulo,
                        "cell": coord,
                        "formula": txt,
                        "cached": cached
                    }));
                }
            }
        }
    }

    Ok(json!({ "formulas": formulas }))
}

fn cmd_notas(livro: &Livro, aba: Option<&str>) -> Result<Value, Erro> {
    let abas_alvo = resolver_abas(livro, aba)?;
    let mut notes = Vec::new();

    for (titulo, caminho) in abas_alvo {
        let comments_path = encontrar_comments(livro, caminho)?;
        if let Some(cp) = comments_path {
            if let Some(xml) = livro.zip.ler_texto(&cp) {
                let comentarios = parse_comments(&xml)?;

                let xml_sheet = livro.zip.ler_texto(caminho).ok_or_else(arquivo_invalido)?;
                let celulas = ler_aba(&xml_sheet, livro, true)?;

                let mut keys: Vec<_> = celulas.keys().cloned().collect();
                keys.sort();

                for (row, col) in keys {
                    let coord = coords_para_str(row, col);
                    if let Some((author, text)) = comentarios.get(&coord) {
                        notes.push(json!({
                            "sheet": titulo,
                            "cell": coord,
                            "text": text,
                            "author": author
                        }));
                    }
                }
            }
        }
    }

    Ok(json!({ "notes": notes }))
}

// --- Helpers de Leitura e Parsing ---

fn resolver_abas<'a>(
    livro: &'a Livro,
    aba: Option<&str>,
) -> Result<Vec<(&'a String, &'a String)>, Erro> {
    match aba {
        Some(nome) if !nome.is_empty() => {
            let found = livro.abas.iter().find(|(t, _)| t.as_str() == nome);
            match found {
                Some((t, p)) => Ok(vec![(t, p)]),
                None => Err(erro(
                    "AbaNaoEncontradaError",
                    format!("a aba {nome} não existe"),
                )),
            }
        }
        _ => Ok(livro.abas.iter().map(|(t, p)| (t, p)).collect()),
    }
}

fn ler_abas_completa(
    livro: &Livro,
    aba: Option<&str>,
    so_valores: bool,
) -> Result<
    (
        String,
        BTreeMap<(u64, u64), zylos_plugin_hermes_xlsx_csv::xlsx::Celula>,
    ),
    Erro,
> {
    let (titulo, caminho) = match aba {
        Some(nome) if !nome.is_empty() => livro
            .abas
            .iter()
            .find(|(t, _)| t.as_str() == nome)
            .cloned()
            .ok_or_else(|| erro("AbaNaoEncontradaError", format!("a aba {nome} não existe")))?,
        _ => livro
            .abas
            .get(livro.ativa)
            .cloned()
            .ok_or_else(arquivo_invalido)?,
    };

    let xml = livro.zip.ler_texto(&caminho).ok_or_else(arquivo_invalido)?;
    let celulas = ler_aba(&xml, livro, so_valores)?;
    Ok((titulo, celulas))
}

fn celulas_para_json_rows(
    celulas: &BTreeMap<(u64, u64), zylos_plugin_hermes_xlsx_csv::xlsx::Celula>,
) -> Vec<Value> {
    if celulas.is_empty() {
        return vec![];
    }
    let max_row = celulas.keys().map(|k| k.0).max().unwrap_or(1);
    let max_col = celulas.keys().map(|k| k.1).max().unwrap_or(1);

    let mut rows = Vec::with_capacity(max_row as usize);
    for r in 1..=max_row {
        let mut row = Vec::with_capacity(max_col as usize);
        for c in 1..=max_col {
            let val = celulas
                .get(&(r, c))
                .map(celula_para_json_value)
                .unwrap_or(Value::Null);
            row.push(val);
        }
        rows.push(Value::Array(row));
    }
    rows
}

fn celula_para_json_value(c: &zylos_plugin_hermes_xlsx_csv::xlsx::Celula) -> Value {
    use zylos_plugin_hermes_xlsx_csv::xlsx::Celula::*;
    match c {
        Vazia => Value::Null,
        Texto(s) => Value::String(s.clone()),
        Inteiro(i) => json!(*i),
        Real(f) => json!(*f),
        Logico(b) => Value::Bool(*b),
        Data { dias } => Value::String(data_iso(*dias) + "T00:00:00"),
        DataHora { dias, ms } => Value::String(format!("{}T{}", data_iso(*dias), hora_iso(*ms))),
        Hora { ms } => Value::String(hora_iso(*ms)),
        Duracao { .. } => Value::String(texto(c)),
    }
}

fn coords_para_str(row: u64, col: u64) -> String {
    let mut c = col;
    let mut letters = String::new();
    while c > 0 {
        c -= 1;
        letters.insert(0, (b'A' + (c % 26) as u8) as char);
        c /= 26;
    }
    format!("{letters}{row}")
}

// --- Metadados da Sheet ---

struct Dimensoes {
    max_row: u64,
    max_col: u64,
    raw: String,
}

fn calcular_dimensoes(
    celulas: &BTreeMap<(u64, u64), zylos_plugin_hermes_xlsx_csv::xlsx::Celula>,
) -> Dimensoes {
    if celulas.is_empty() {
        return Dimensoes {
            max_row: 1,
            max_col: 1,
            raw: "A1:A1".to_string(),
        };
    }

    let min_row = celulas.keys().map(|k| k.0).min().unwrap_or(1);
    let max_row = celulas.keys().map(|k| k.0).max().unwrap_or(1);
    let min_col = celulas.keys().map(|k| k.1).min().unwrap_or(1);
    let max_col = celulas.keys().map(|k| k.1).max().unwrap_or(1);

    let start = coords_para_str(min_row, min_col);
    let end = coords_para_str(max_row, max_col);

    Dimensoes {
        max_row,
        max_col,
        raw: format!("{start}:{end}"),
    }
}

fn extrair_merged(xml: &str) -> Result<Vec<String>, Erro> {
    let mut out = Vec::new();
    for n in nos(xml)? {
        if let No::Abre(nome, attrs) = n {
            if nome == "mergeCell" {
                if let Some(r) = attrs.get("ref") {
                    out.push(r.clone());
                }
            }
        }
    }
    Ok(out)
}

fn verificar_charts(livro: &Livro, sheet_path: &str) -> Result<bool, Erro> {
    let rels_path = format!(
        "xl/worksheets/_rels/{}.rels",
        sheet_path
            .strip_prefix("xl/worksheets/")
            .unwrap_or(sheet_path)
    );

    if let Some(rels_xml) = livro.zip.ler_texto(&rels_path) {
        for n in nos(&rels_xml)? {
            if let No::Abre(nome, attrs) = n {
                if nome == "Relationship" {
                    if let Some(tipo) = attrs.get("Type") {
                        if tipo.ends_with("/drawing") {
                            if let Some(target) = attrs.get("Target") {
                                let drawing_path = resolver(sheet_path, target);
                                if let Some(drawing_xml) = livro.zip.ler_texto(&drawing_path) {
                                    if drawing_xml.contains("c:chart")
                                        || drawing_xml.contains("<c:chart")
                                    {
                                        return Ok(true);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(false)
}

fn verificar_table_parts(xml: &str) -> Result<bool, Erro> {
    let mut count = 0u64;
    for n in nos(xml)? {
        if let No::Abre(nome, attrs) = n {
            if nome == "tableParts" {
                if let Some(c) = attrs.get("count") {
                    if let Ok(val) = c.parse::<u64>() {
                        count += val;
                    }
                }
            } else if nome == "tablePart" {
                count += 1;
            }
        }
    }
    Ok(count > 0)
}

fn extrair_freeze(xml: &str) -> Value {
    for n in nos(xml).unwrap_or_default() {
        if let No::Abre(nome, attrs) = n {
            if nome == "pane" {
                if let Some(state) = attrs.get("state") {
                    if state == "frozen" {
                        if let Some(cell) = attrs.get("topLeftCell") {
                            return Value::String(cell.clone());
                        }
                    }
                }
            }
        }
    }
    Value::Null
}

fn extrair_autofilter(xml: &str) -> Value {
    for n in nos(xml).unwrap_or_default() {
        if let No::Abre(nome, attrs) = n {
            if nome == "autoFilter" {
                if let Some(r) = attrs.get("ref") {
                    return Value::String(r.clone());
                }
            }
        }
    }
    Value::Null
}

fn extrair_protection(xml: &str) -> bool {
    for n in nos(xml).unwrap_or_default() {
        if let No::Abre(nome, attrs) = n {
            if nome == "sheetProtection" {
                if let Some(s) = attrs.get("sheet") {
                    return s == "1" || s.eq_ignore_ascii_case("true");
                }
                return true;
            }
        }
    }
    false
}

fn extrair_defined_names(livro: &Livro) -> Result<Map<String, Value>, Erro> {
    let wb_xml = livro
        .zip
        .ler_texto("xl/workbook.xml")
        .ok_or_else(arquivo_invalido)?;

    let mut map = Map::new();
    let nodes = nos(&wb_xml)?;
    let mut i = 0;
    while i < nodes.len() {
        if let No::Abre(nome, attrs) = &nodes[i] {
            if nome == "definedName" && !attrs.contains_key("localSheetId") {
                if let Some(name) = attrs.get("name") {
                    if let Some(No::Texto(txt)) = nodes.get(i + 1) {
                        map.insert(name.clone(), Value::String(txt.clone()));
                        i += 1;
                    }
                }
            }
        }
        i += 1;
    }

    Ok(map)
}

fn encontrar_comments(livro: &Livro, sheet_path: &str) -> Result<Option<String>, Erro> {
    let rels_path = format!(
        "xl/worksheets/_rels/{}.rels",
        sheet_path
            .strip_prefix("xl/worksheets/")
            .unwrap_or(sheet_path)
    );

    if let Some(rels_xml) = livro.zip.ler_texto(&rels_path) {
        for n in nos(&rels_xml)? {
            if let No::Abre(nome, attrs) = n {
                if nome == "Relationship" {
                    if let Some(tipo) = attrs.get("Type") {
                        if tipo.ends_with("/comments") {
                            if let Some(target) = attrs.get("Target") {
                                let full = resolver(sheet_path, target);
                                return Ok(Some(full));
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(None)
}

fn parse_comments(xml: &str) -> Result<HashMap<String, (String, String)>, Erro> {
    let mut authors: Vec<String> = Vec::new();
    let mut comments: HashMap<String, (String, String)> = HashMap::new();

    let nodes = nos(xml)?;
    let mut i = 0;
    let mut current_author_id: Option<usize> = None;
    let mut current_ref: Option<String> = None;
    let mut in_text = false;
    let mut text_buf = String::new();
    let mut in_authors = false;

    while i < nodes.len() {
        match &nodes[i] {
            No::Abre(nome, attrs) => match nome.as_str() {
                "authors" => in_authors = true,
                "author" if in_authors => {
                    if let Some(No::Texto(t)) = nodes.get(i + 1) {
                        authors.push(t.clone());
                        i += 1;
                    }
                }
                "comment" => {
                    current_ref = attrs.get("ref").cloned();
                    current_author_id = attrs.get("authorId").and_then(|s| s.parse().ok());
                    text_buf.clear();
                }
                "t" if current_ref.is_some() => {
                    in_text = true;
                }
                _ => {}
            },
            No::Texto(t) => {
                if in_text {
                    text_buf.push_str(t);
                }
            }
            No::Fecha(nome) => match nome.as_str() {
                "authors" => in_authors = false,
                "t" => in_text = false,
                "comment" => {
                    if let (Some(r), Some(aid)) = (current_ref.take(), current_author_id) {
                        let author = authors.get(aid).cloned().unwrap_or_default();
                        comments.insert(r, (author, text_buf.clone()));
                    }
                }
                _ => {}
            },
        }
        i += 1;
    }

    Ok(comments)
}
