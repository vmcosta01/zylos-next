wit_bindgen::generate!({
    path: "../../wit/mod.wit",
    world: "zylos-mod"
});

use zylos::mods::host;
use serde_json::{json, Value};

struct Guarda;

impl Guest for Guarda {
    fn versao_api() -> u32 {
        1
    }

    fn evento(tipo: String, entrada: String) -> Result<String, String> {
        let valor: Value = match serde_json::from_str(&entrada) {
            Ok(v) => v,
            Err(_) => return Err("entrada não é JSON".to_string()),
        };
        incrementar_contador();

        match tipo.as_str() {
            "gancho" => tratar_gancho(&valor),
            "teste" => tratar_teste(&valor),
            "comando" => tratar_comando(&valor),
            "ferramenta" => tratar_ferramenta(&valor),
            "status" => Ok(json!({"texto": format!("guarda: {} eventos", eventos())}).to_string()),
            "tela" => Ok(tela_painel()),
            "acao" => tratar_acao(&valor),
            _ => Err(format!("tipo desconhecido: {tipo}")),
        }
    }
}

export!(Guarda);

fn eventos() -> u64 {
    host::estado_ler("eventos")
        .and_then(|texto| texto.parse::<u64>().ok())
        .unwrap_or(0)
}

/// Painel declarativo (nada de HTML): o cockpit desenha com os próprios componentes.
fn tela_painel() -> String {
    let n = eventos();
    json!({
        "titulo": "Guarda",
        "blocos": [
            {"tipo": "texto", "texto": format!("{n} eventos recebidos")},
            {"tipo": "progresso", "rotulo": "até 100 eventos", "valor": n.min(100) as f64, "maximo": 100.0},
            {"tipo": "botoes", "botoes": [{"rotulo": "Zerar", "acao": "zerar"}]}
        ]
    })
    .to_string()
}

fn tratar_acao(valor: &Value) -> Result<String, String> {
    match valor["acao"].as_str() {
        Some("zerar") => {
            let _ = host::estado_gravar("eventos", "0");
            Ok(tela_painel())
        }
        _ => Err("ação desconhecida".to_string()),
    }
}

fn tratar_comando(valor: &Value) -> Result<String, String> {
    if valor["comando"] == "oi" {
        let args = valor["args"].as_str().unwrap_or("");
        Ok(json!({"texto": format!("oi, {args}")}).to_string())
    } else {
        Err("comando desconhecido".to_string())
    }
}

fn tratar_ferramenta(valor: &Value) -> Result<String, String> {
    if valor["ferramenta"] == "guarda.contar" {
        Ok(json!({"eventos": eventos()}).to_string())
    } else {
        Err("ferramenta desconhecida".to_string())
    }
}

fn incrementar_contador() {
    let atual = host::estado_ler("eventos");
    let proximo = match atual {
        Some(valor) => valor.parse::<u64>().unwrap_or(0) + 1,
        None => 1,
    };
    let _ = host::estado_gravar("eventos", &proximo.to_string());
}

fn tratar_gancho(valor: &Value) -> Result<String, String> {
    let evento = valor.get("evento").and_then(|v| v.as_str()).unwrap_or("");
    let ferramenta = valor.get("ferramenta").and_then(|v| v.as_str()).unwrap_or("");

    match (evento, ferramenta) {
        ("antes_ferramenta", "arquivos.apagar") => {
            let resposta = serde_json::json!({
                "decisao": "bloquear",
                "motivo": "o mod guarda não deixa apagar arquivos"
            });
            Ok(resposta.to_string())
        }
        ("antes_ferramenta", "shell.rodar") => {
            let comando = valor
                .get("argumentos")
                .and_then(|a| a.get("comando"))
                .and_then(|c| c.as_str())
                .unwrap_or("");
            if comando.contains("rm -rf") {
                let resposta = serde_json::json!({
                    "decisao": "pedir_aprovacao",
                    "motivo": "comando perigoso"
                });
                Ok(resposta.to_string())
            } else {
                Ok("{}".to_string())
            }
        }
        ("enviar_mensagem", _) => {
            let mensagem = valor
                .get("mensagem")
                .and_then(|m| m.as_str())
                .unwrap_or("");
            // ASCII: mantém as posições em bytes iguais às da mensagem original.
            let minusculas = mensagem.to_ascii_lowercase();
            if minusculas.contains("senha") {
                let mut escondida = String::with_capacity(mensagem.len());
                let mut resto = mensagem;
                let mut resto_lower = minusculas.as_str();
                while let Some(pos) = resto_lower.find("senha") {
                    escondida.push_str(&resto[..pos]);
                    escondida.push_str("[escondido]");
                    resto = &resto[pos + 5..];
                    resto_lower = &resto_lower[pos + 5..];
                }
                escondida.push_str(resto);
                let resposta = serde_json::json!({
                    "mensagem": escondida,
                    "contexto": "o mod guarda escondeu uma senha"
                });
                Ok(resposta.to_string())
            } else {
                Ok("{}".to_string())
            }
        }
        ("inicio_turno", _) => {
            let contador = host::estado_ler("eventos").unwrap_or_else(|| "0".to_string());
            let resposta = serde_json::json!({
                "contexto": format!("eventos vistos: {contador}")
            });
            Ok(resposta.to_string())
        }
        _ => Ok("{}".to_string()),
    }
}

fn tratar_teste(valor: &Value) -> Result<String, String> {
    let acao = valor.get("acao").and_then(|v| v.as_str()).unwrap_or("");

    match acao {
        "http" => {
            let url = valor.get("url").and_then(|v| v.as_str()).unwrap_or("");
            match host::http("GET", url, "") {
                Ok(resp) => {
                    let resposta = serde_json::json!({ "status": resp.status });
                    Ok(resposta.to_string())
                }
                Err(msg) => Err(msg),
            }
        }
        "ler" => {
            let caminho = valor.get("caminho").and_then(|v| v.as_str()).unwrap_or("");
            match host::ler_arquivo(caminho) {
                Ok(texto) => Ok(texto),
                Err(msg) => Err(msg),
            }
        }
        "laco" => {
            let mut soma: u64 = 0;
            loop {
                soma = soma.wrapping_add(1);
                core::hint::black_box(soma);
            }
        }
        "memoria" => {
            let mut blocos: Vec<Vec<u8>> = Vec::new();
            loop {
                let bloco = vec![0u8; 16 * 1024 * 1024];
                blocos.push(core::hint::black_box(bloco));
            }
        }
        "panico" => {
            panic!("de propósito");
        }
        "estado" => {
            let valor_estado = host::estado_ler("eventos").unwrap_or_else(|| "nenhum".to_string());
            Ok(valor_estado)
        }
        _ => Ok("{}".to_string()),
    }
}
