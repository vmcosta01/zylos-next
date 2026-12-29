//! Interface gerada pelo agente (F11): componentes que a tela desenha no chat.
//!
//! - `grafico.criar`: monta um gráfico Vega-Lite (barras, linhas, área, dispersão ou pizza) a
//!   partir de linhas JSON, de um CSV no texto ou de um CSV do espaço de trabalho.
//! - `interface.tabela`: mostra linhas como tabela.
//! - `interface.tela`: o guia da linguagem das telas ao vivo (F85.8). A tela mesma o agente
//!   escreve na resposta, para aparecer aos poucos.
//!
//! O resultado traz `dados.interface`; o laço do agente repassa como evento `Interface`
//! (AG-UI `CUSTOM zylos.interface`). Para pedir dados num formulário, use `humano.perguntar`
//! com `campos`.

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Map, Value};

use zylos_pensar::conversa::Parte;

use crate::arquivos::{raiz, resolver};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// A ferramenta que dá o guia das telas ao vivo.
pub const TELA: &str = "interface.tela";

/// Mais linhas que isto não vão para a tela.
pub const MAX_LINHAS: usize = 5000;
const MAX_CSV: u64 = 5 * 1024 * 1024;

/// Lê CSV (vírgula, ponto e vírgula ou tabulação, com aspas) em linhas `{coluna: valor}`.
/// Números viram números.
pub fn ler_csv(texto: &str) -> Result<Vec<Value>, String> {
    let primeira = texto.lines().next().unwrap_or_default();
    let sep = [',', ';', '\t']
        .into_iter()
        .max_by_key(|c| primeira.matches(*c).count())
        .unwrap_or(',');
    let mut registros: Vec<Vec<String>> = Vec::new();
    let mut campo = String::new();
    let mut atual: Vec<String> = Vec::new();
    let mut aspas = false;
    let mut chars = texto.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if aspas && chars.peek() == Some(&'"') => {
                campo.push('"');
                chars.next();
            }
            '"' => aspas = !aspas,
            c if c == sep && !aspas => atual.push(std::mem::take(&mut campo)),
            '\r' if !aspas => {}
            '\n' if !aspas => {
                atual.push(std::mem::take(&mut campo));
                if atual.iter().any(|x| !x.trim().is_empty()) {
                    registros.push(std::mem::take(&mut atual));
                } else {
                    atual.clear();
                }
            }
            c => campo.push(c),
        }
    }
    if !campo.is_empty() || !atual.is_empty() {
        atual.push(campo);
        if atual.iter().any(|x| !x.trim().is_empty()) {
            registros.push(atual);
        }
    }
    let mut it = registros.into_iter();
    let cab: Vec<String> = it
        .next()
        .ok_or("CSV vazio")?
        .into_iter()
        .map(|c| c.trim().to_string())
        .collect();
    if cab.iter().any(String::is_empty) {
        return Err("CSV com coluna sem nome no cabeçalho".into());
    }
    Ok(it
        .take(MAX_LINHAS)
        .map(|r| {
            let mut m = Map::new();
            for (i, k) in cab.iter().enumerate() {
                let v = r.get(i).map(|s| s.trim()).unwrap_or("");
                m.insert(k.clone(), valor(v));
            }
            Value::Object(m)
        })
        .collect())
}

fn valor(v: &str) -> Value {
    if v.is_empty() {
        return Value::Null;
    }
    if let Ok(n) = v.parse::<i64>() {
        return json!(n);
    }
    if let Ok(f) = v.parse::<f64>() {
        if f.is_finite() {
            return json!(f);
        }
    }
    // "1.234,5" (brasileiro)
    let br = v.replace('.', "").replace(',', ".");
    if v.contains(',') {
        if let Ok(f) = br.parse::<f64>() {
            if f.is_finite() {
                return json!(f);
            }
        }
    }
    json!(v)
}

/// O tipo Vega-Lite de uma coluna pelos valores: números = quantitativo, datas ISO =
/// temporal, o resto = nominal.
pub fn tipo_coluna(linhas: &[Value], campo: &str) -> &'static str {
    let vals: Vec<&Value> = linhas
        .iter()
        .map(|l| &l[campo])
        .filter(|v| !v.is_null())
        .collect();
    if vals.is_empty() {
        return "nominal";
    }
    if vals.iter().all(|v| v.is_number()) {
        return "quantitative";
    }
    let data = |s: &str| {
        let b = s.as_bytes();
        s.len() >= 7 && b[4] == b'-' && b[..4].iter().all(u8::is_ascii_digit)
    };
    if vals.iter().all(|v| v.as_str().is_some_and(data)) {
        return "temporal";
    }
    "nominal"
}

/// Monta o Vega-Lite. `tipo`: barra, linha, area, dispersao ou pizza.
pub fn vega_lite(
    tipo: &str,
    linhas: &[Value],
    x: &str,
    y: &str,
    serie: Option<&str>,
    titulo: Option<&str>,
) -> Result<Value, String> {
    for c in [Some(x), Some(y), serie].into_iter().flatten() {
        if !linhas.iter().any(|l| l.get(c).is_some()) {
            let cols: Vec<String> = linhas
                .first()
                .and_then(Value::as_object)
                .map(|m| m.keys().cloned().collect())
                .unwrap_or_default();
            return Err(format!(
                "a coluna {c:?} não existe; há: {}",
                cols.join(", ")
            ));
        }
    }
    if tipo_coluna(linhas, y) != "quantitative" {
        return Err(format!("a coluna {y:?} precisa ser numérica"));
    }
    let mut spec = json!({
        "$schema": "https://vega.github.io/schema/vega-lite/v5.json",
        "data": {"values": linhas},
    });
    if let Some(t) = titulo.filter(|t| !t.trim().is_empty()) {
        spec["title"] = json!(t);
    }
    if tipo == "pizza" {
        spec["mark"] = json!({"type": "arc", "tooltip": true});
        spec["encoding"] = json!({
            "theta": {"field": y, "type": "quantitative", "aggregate": "sum"},
            "color": {"field": x, "type": "nominal"},
        });
        return Ok(spec);
    }
    let marca = match tipo {
        "barra" => "bar",
        "linha" => "line",
        "area" => "area",
        "dispersao" => "point",
        outro => return Err(format!("tipo de gráfico {outro:?} desconhecido")),
    };
    spec["mark"] = json!({"type": marca, "tooltip": true});
    let tx = tipo_coluna(linhas, x);
    spec["encoding"] = json!({
        "x": {"field": x, "type": if marca == "bar" && tx == "quantitative" { "ordinal" } else { tx }},
        "y": {"field": y, "type": "quantitative"},
    });
    if let Some(s) = serie {
        spec["encoding"]["color"] = json!({"field": s, "type": "nominal"});
    }
    Ok(spec)
}

/// As linhas do pedido: `dados` (lista de objetos), `csv` (texto) ou `arquivo` (CSV/JSON
/// do espaço de trabalho).
fn linhas_do_pedido(a: &Value, ctx: &Contexto) -> Result<Vec<Value>, ErroFerramenta> {
    let invalido = |m: String| ErroFerramenta::ArgumentosInvalidos(m);
    if let Some(d) = a.get("dados").and_then(Value::as_array) {
        if d.iter().any(|l| !l.is_object()) {
            return Err(invalido("cada item de 'dados' deve ser um objeto".into()));
        }
        return Ok(d.iter().take(MAX_LINHAS).cloned().collect());
    }
    if let Some(c) = a.get("csv").and_then(Value::as_str) {
        return ler_csv(c).map_err(invalido);
    }
    if let Some(arq) = a.get("arquivo").and_then(Value::as_str) {
        let r = raiz(ctx)?;
        let p = resolver(&r, arq)?;
        let tam = std::fs::metadata(&p)
            .map_err(|e| ErroFerramenta::falhou(format!("{arq}: {e}")))?
            .len();
        if tam > MAX_CSV {
            return Err(ErroFerramenta::falhou(format!("{arq} é grande demais")));
        }
        let t = std::fs::read_to_string(&p)
            .map_err(|e| ErroFerramenta::falhou(format!("{arq}: {e}")))?;
        if arq.to_ascii_lowercase().ends_with(".json") {
            let v: Value = serde_json::from_str(&t)
                .map_err(|e| ErroFerramenta::falhou(format!("{arq}: JSON inválido: {e}")))?;
            return match v {
                Value::Array(l) if l.iter().all(Value::is_object) => {
                    Ok(l.into_iter().take(MAX_LINHAS).collect())
                }
                _ => Err(ErroFerramenta::falhou(format!(
                    "{arq} precisa ser uma lista de objetos"
                ))),
            };
        }
        return ler_csv(&t).map_err(ErroFerramenta::falhou);
    }
    Err(invalido("mande 'dados', 'csv' ou 'arquivo'".into()))
}

pub struct Grafico {
    perfil: Perfil,
}

impl Default for Grafico {
    fn default() -> Self {
        Grafico {
            perfil: Perfil::novo(
                "grafico.criar",
                "Cria um gráfico (barra, linha, area, dispersao ou pizza) que aparece no chat. \
                 Os dados vêm de 'dados' (lista de objetos), 'csv' (texto) ou 'arquivo' (CSV ou \
                 JSON do espaço de trabalho). 'x' e 'y' são nomes de coluna; 'y' deve ser numérica.",
                json!({
                    "type": "object",
                    "properties": {
                        "tipo": {"type": "string", "enum": ["barra", "linha", "area", "dispersao", "pizza"]},
                        "x": {"type": "string", "minLength": 1},
                        "y": {"type": "string", "minLength": 1},
                        "serie": {"type": "string", "description": "Coluna que separa as cores."},
                        "titulo": {"type": "string", "maxLength": 200},
                        "dados": {"type": "array", "items": {"type": "object"}, "maxItems": 5000},
                        "csv": {"type": "string", "maxLength": 1000000},
                        "arquivo": {"type": "string"}
                    },
                    "required": ["tipo", "x", "y"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }
}

#[async_trait]
impl Ferramenta for Grafico {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let linhas = linhas_do_pedido(&a, ctx)?;
        if linhas.is_empty() {
            return Err(ErroFerramenta::falhou("não há linhas para desenhar"));
        }
        let tipo = a["tipo"].as_str().unwrap_or("barra");
        let x = a["x"].as_str().unwrap_or("");
        let y = a["y"].as_str().unwrap_or("");
        let spec = vega_lite(
            tipo,
            &linhas,
            x,
            y,
            a.get("serie").and_then(Value::as_str),
            a.get("titulo").and_then(Value::as_str),
        )
        .map_err(ErroFerramenta::falhou)?;
        Ok(Saida::texto(format!(
            "Gráfico de {tipo} com {} linhas ({x} × {y}) mostrado na tela.",
            linhas.len()
        ))
        .com_dados(json!({"interface": {"tipo": "grafico", "vega_lite": spec}})))
    }
}

pub struct Tabela {
    perfil: Perfil,
}

impl Default for Tabela {
    fn default() -> Self {
        Tabela {
            perfil: Perfil::novo(
                "interface.tabela",
                "Mostra linhas como uma tabela no chat. Use 'dados' (lista de objetos), 'csv' ou \
                 'arquivo'; 'colunas' escolhe e ordena as colunas.",
                json!({
                    "type": "object",
                    "properties": {
                        "titulo": {"type": "string", "maxLength": 200},
                        "colunas": {"type": "array", "items": {"type": "string"}, "maxItems": 50},
                        "dados": {"type": "array", "items": {"type": "object"}, "maxItems": 5000},
                        "csv": {"type": "string", "maxLength": 1000000},
                        "arquivo": {"type": "string"}
                    },
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }
}

#[async_trait]
impl Ferramenta for Tabela {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let linhas = linhas_do_pedido(&a, ctx)?;
        let colunas: Vec<String> = match a.get("colunas").and_then(Value::as_array) {
            Some(c) => c
                .iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect(),
            None => {
                let mut v: Vec<String> = Vec::new();
                for l in &linhas {
                    for k in l.as_object().into_iter().flat_map(|m| m.keys()) {
                        if !v.contains(k) {
                            v.push(k.clone());
                        }
                    }
                }
                v
            }
        };
        let celulas: Vec<Vec<Value>> = linhas
            .iter()
            .map(|l| colunas.iter().map(|c| l[c].clone()).collect())
            .collect();
        Ok(Saida::texto(format!(
            "Tabela com {} linhas e {} colunas ({}) mostrada na tela.",
            linhas.len(),
            colunas.len(),
            colunas.join(", ")
        ))
        .com_dados(json!({"interface": {
            "tipo": "tabela",
            "titulo": a.get("titulo").and_then(Value::as_str).unwrap_or(""),
            "colunas": colunas,
            "linhas": celulas,
        }})))
    }
}

pub fn texto(partes: &[Parte]) -> String {
    let textos = partes.iter().filter_map(|p| match p {
        Parte::Texto { texto } => Some(texto.as_str()),
        _ => None,
    });
    textos.collect()
}

/// O que uma `Query` da tela recebe: o JSON do texto da ferramenta. Sem JSON no texto, vão o
/// texto e, se houver, o estruturado, cada um com o seu nome.
pub fn para_a_tela(partes: &[Parte], dados: Option<&Value>) -> Value {
    let texto = texto(partes);
    match (serde_json::from_str::<Value>(&texto), dados) {
        (Ok(v @ (Value::Object(_) | Value::Array(_))), _) => v,
        (_, Some(d)) => json!({ "texto": texto, "dados": d }),
        _ => json!({ "texto": texto }),
    }
}

/// Os campos do que uma `Query` recebe, sem os valores. O agente só vê o texto da ferramenta, e
/// a tela lê também o estruturado: sem isto, ele teria de adivinhar os nomes.
pub fn campos_na_tela(partes: &[Parte], dados: Option<&Value>) -> String {
    const MAXIMO: usize = 1500;
    let mut campos = String::new();
    desenhar_campos(&para_a_tela(partes, dados), 0, &mut campos);
    if let Some((corte, _)) = campos.char_indices().nth(MAXIMO) {
        campos.truncate(corte);
        campos.push('…');
    }
    format!("Numa Query chega assim: {campos}")
}

fn desenhar_campos(v: &Value, fundo: usize, s: &mut String) {
    const FUNDO: usize = 5;
    const CAMPOS: usize = 30;
    const NOME: usize = 60;
    match v {
        Value::Object(_) | Value::Array(_) if fundo >= FUNDO => s.push('…'),
        Value::Object(o) => {
            s.push('{');
            for (i, (nome, v)) in o.iter().take(CAMPOS).enumerate() {
                s.push_str(if i > 0 { ", " } else { "" });
                let simples = nome.chars().all(|c| c.is_alphanumeric() || c == '_');
                if simples && nome.len() <= NOME {
                    s.push_str(nome);
                } else {
                    let curto: String = nome.chars().take(NOME).collect();
                    s.push_str(&Value::String(curto).to_string());
                }
                s.push_str(": ");
                desenhar_campos(v, fundo + 1, s);
            }
            s.push_str(if o.len() > CAMPOS { ", …}" } else { "}" });
        }
        Value::Array(l) => {
            s.push('[');
            // Um item pode não ter um campo que o outro tem: vale a soma dos primeiros.
            let mut soma = Map::new();
            for (nome, v) in l.iter().take(200).filter_map(Value::as_object).flatten() {
                let visto = soma.entry(nome).or_insert(Value::Null);
                if visto.is_null() {
                    *visto = v.clone();
                }
            }
            if soma.is_empty() {
                if let Some(v) = l.first() {
                    desenhar_campos(v, fundo + 1, s);
                }
            } else {
                desenhar_campos(&Value::Object(soma), fundo + 1, s);
            }
            s.push(']');
        }
        Value::String(_) => s.push_str("texto"),
        Value::Number(_) => s.push_str("número"),
        Value::Bool(_) => s.push_str("sim ou não"),
        Value::Null => s.push_str("nulo"),
    }
}

/// O guia só entra na conversa quando o agente vai montar uma tela.
pub struct Tela {
    perfil: Perfil,
}

impl Default for Tela {
    fn default() -> Self {
        Tela {
            perfil: Perfil::novo(
                TELA,
                "Mostra como escrever uma tela ao vivo na sua resposta: painel com números, \
                 tabelas, gráficos, filtros, formulário e botões que chamam as suas ferramentas. \
                 Leia uma vez antes da primeira tela da conversa. Para uma tabela ou um gráfico \
                 sozinho, use interface.tabela ou grafico.criar.",
                json!({"type": "object", "properties": {}, "additionalProperties": false}),
                Efeito::Leitura,
            ),
        }
    }
}

#[async_trait]
impl Ferramenta for Tela {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, _: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        Ok(Saida::texto(zylos_telas::catalogo::guia()))
    }
}

pub fn todas() -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(Grafico::default()),
        Arc::new(Tabela::default()),
        Arc::new(Tela::default()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_csv_com_aspas_e_numeros() {
        let l =
            ler_csv("mes;vendas;obs\njan;1.234,5;\"a; b\"\nfev;20;\"diz \"\"oi\"\"\"\n\n").unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!(l[0]["vendas"], json!(1234.5));
        assert_eq!(l[0]["obs"], "a; b");
        assert_eq!(l[1]["vendas"], json!(20));
        assert_eq!(l[1]["obs"], "diz \"oi\"");
        assert!(ler_csv("").is_err());
    }

    #[test]
    fn monta_vega_lite() {
        let l = ler_csv("dia,valor,loja\n2026-01-01,3,a\n2026-01-02,5,b\n").unwrap();
        let s = vega_lite("linha", &l, "dia", "valor", Some("loja"), Some("Vendas")).unwrap();
        assert_eq!(s["mark"]["type"], "line");
        assert_eq!(s["encoding"]["x"]["type"], "temporal");
        assert_eq!(s["encoding"]["color"]["field"], "loja");
        assert_eq!(s["title"], "Vendas");
        let p = vega_lite("pizza", &l, "loja", "valor", None, None).unwrap();
        assert_eq!(p["mark"]["type"], "arc");
        assert!(vega_lite("barra", &l, "dia", "loja", None, None)
            .unwrap_err()
            .contains("numérica"));
        assert!(vega_lite("barra", &l, "nada", "valor", None, None)
            .unwrap_err()
            .contains("há: dia"));
    }

    #[tokio::test]
    async fn grafico_de_arquivo_do_espaco() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("v.csv"), "produto,qtd\nmaçã,3\npera,7\n").unwrap();
        let ctx = Contexto {
            pasta_trabalho: Some(d.path().to_path_buf()),
            ..Default::default()
        };
        let s = Grafico::default()
            .executar(
                json!({"tipo": "barra", "x": "produto", "y": "qtd", "arquivo": "v.csv"}),
                &ctx,
            )
            .await
            .unwrap();
        let i = &s.dados.unwrap()["interface"];
        assert_eq!(i["tipo"], "grafico");
        assert_eq!(i["vega_lite"]["data"]["values"][1]["qtd"], 7);
        let t = Tabela::default()
            .executar(json!({"dados": [{"a": 1, "b": 2}, {"a": 3, "c": 4}]}), &ctx)
            .await
            .unwrap();
        let i = &t.dados.unwrap()["interface"];
        assert_eq!(i["colunas"], json!(["a", "b", "c"]));
        assert_eq!(i["linhas"][1], json!([3, null, 4]));
    }

    /// Defeito 244: o agente via só o texto e adivinhava os nomes que a tela lê.
    #[test]
    fn os_campos_da_tela_saem_sem_os_valores() {
        let partes = [Parte::texto("contrato.pdf")];
        let dados = json!({"itens": [
            {"caminho": "contrato.pdf"},
            {"caminho": "b.pdf", "bytes": 3, "Data de entrada": null},
        ]});
        let campos = campos_na_tela(&partes, Some(&dados));
        for certo in [
            "texto: texto",
            "itens: [{",
            "caminho: texto",
            "bytes: número",
            "\"Data de entrada\": nulo",
        ] {
            assert!(campos.contains(certo), "faltou {certo} em {campos}");
        }
        assert!(!campos.contains("contrato.pdf"), "{campos}");
        // Texto que já é JSON vai como está, sem o estruturado.
        let partes = [Parte::texto(r#"{"valor": 12}"#)];
        assert_eq!(
            campos_na_tela(&partes, Some(&dados)),
            "Numa Query chega assim: {valor: número}"
        );
        assert_eq!(
            para_a_tela(&[Parte::texto("oi")], None),
            json!({"texto": "oi"})
        );
    }
}
