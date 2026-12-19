//! F56.1: mod genérico que repete as chamadas de um conector de site (F41).
//!
//! O mesmo `mod.wasm` serve para qualquer conector: `zylos rotina conector R C --mod` escreve
//! ao lado dele o `conector.json` com os pedidos gravados e verificados, e o `mod.toml` com
//! uma ferramenta por conector e só os sites que eles chamam. O mod lê o `conector.json`,
//! põe os argumentos no pedido (o mesmo código do zylos, por `#[path]`) e chama o site pelo
//! host, que confere a permissão de rede e recusa cabeçalhos de credencial.

wit_bindgen::generate!({
    path: "../../wit/mod.wit",
    world: "zylos-mod"
});

#[path = "../../../../zylos-browser/src/conector_modelo.rs"]
#[allow(dead_code)]
mod modelo;

use serde::Deserialize;
use serde_json::{json, Value};
use zylos::mods::host;

/// O `conector.json` que acompanha o mod.
#[derive(Deserialize)]
struct Arquivo {
    conectores: Vec<ConectorMod>,
}

#[derive(Deserialize)]
struct ConectorMod {
    ferramenta: String,
    metodo: String,
    url_modelo: String,
    #[serde(default)]
    cabecalhos: Vec<(String, String)>,
    #[serde(default)]
    corpo_modelo: Option<String>,
    #[serde(default)]
    parametros: Vec<modelo::Parametro>,
}

struct ConectorSite;

impl Guest for ConectorSite {
    fn versao_api() -> u32 {
        1
    }

    fn evento(tipo: String, entrada: String) -> Result<String, String> {
        if tipo != "ferramenta" {
            return Err(format!("tipo desconhecido: {tipo}"));
        }
        let entrada: Value =
            serde_json::from_str(&entrada).map_err(|_| "entrada não é JSON".to_string())?;
        chamar(&entrada)
    }
}

export!(ConectorSite);

fn chamar(entrada: &Value) -> Result<String, String> {
    let nome = entrada["ferramenta"]
        .as_str()
        .ok_or("entrada sem o nome da ferramenta")?;
    let vazio = serde_json::Map::new();
    let args = match &entrada["argumentos"] {
        Value::Object(m) => m,
        Value::Null => &vazio,
        _ => return Err("os argumentos precisam ser um objeto".to_string()),
    };
    let texto = host::ler_arquivo("mod:conector.json")?;
    let arquivo: Arquivo =
        serde_json::from_str(&texto).map_err(|e| format!("conector.json inválido: {e}"))?;
    let c = arquivo
        .conectores
        .iter()
        .find(|c| c.ferramenta == nome)
        .ok_or_else(|| format!("ferramenta desconhecida: {nome}"))?;
    let pedido = modelo::ModeloPedido {
        metodo: &c.metodo,
        url_modelo: &c.url_modelo,
        cabecalhos: &c.cabecalhos,
        corpo_modelo: c.corpo_modelo.as_deref(),
        parametros: &c.parametros,
    };
    let (metodo, url, cabecalhos, corpo) = modelo::preencher_modelo(&pedido, args)?;
    let r = host::http_cabecalhos(&metodo, &url, &cabecalhos, &corpo.unwrap_or_default())?;
    // Resposta em JSON volta como JSON; o resto, como texto.
    let resposta = serde_json::from_str(&r.corpo).unwrap_or(Value::String(r.corpo));
    Ok(json!({"status": r.status, "resposta": resposta}).to_string())
}
