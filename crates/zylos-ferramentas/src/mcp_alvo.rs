//! O que a pessoa lê antes de aprovar uma ação num serviço MCP (93.12): a conta no lugar do
//! código dela e a hora no horário deste computador. E o limite do plano, que é um aviso.

use std::collections::HashMap;
use std::sync::Mutex;

use serde_json::Value;

/// Códigos lembrados por serviço; passou disso, começa de novo.
const MAX_ROTULOS: usize = 2000;
const MAX_TEXTO: usize = 80;

/// Nome de cada código que o serviço já mostrou nas respostas dele.
#[derive(Default)]
pub struct Rotulos(Mutex<HashMap<String, String>>);

impl Rotulos {
    /// Guarda o nome de cada objeto com `id` que veio na resposta.
    pub fn aprender(&self, resposta: &Value) {
        match resposta {
            Value::Array(l) => l.iter().for_each(|v| self.aprender(v)),
            Value::Object(o) => {
                if let (Some(id), Some(nome)) = (o.get("id").and_then(Value::as_str), rotulo(o)) {
                    if let Ok(mut r) = self.0.lock() {
                        if r.len() >= MAX_ROTULOS && !r.contains_key(id) {
                            r.clear();
                        }
                        r.insert(id.to_string(), nome);
                    }
                }
                o.values().for_each(|v| self.aprender(v));
            }
            _ => {}
        }
    }

    /// Os códigos e as horas dos argumentos, em palavras. `None` se não há nada a explicar.
    pub fn descrever(&self, argumentos: &Value) -> Option<String> {
        let mut linhas = Vec::new();
        self.explicar("", argumentos, &mut linhas);
        (!linhas.is_empty()).then(|| linhas.join("; "))
    }

    fn explicar(&self, campo: &str, v: &Value, linhas: &mut Vec<String>) {
        match v {
            Value::Object(o) => o.iter().for_each(|(k, v)| self.explicar(k, v, linhas)),
            Value::Array(l) => l.iter().for_each(|v| self.explicar(campo, v, linhas)),
            Value::String(valor) => {
                if let Ok(hora) = chrono::DateTime::parse_from_rfc3339(valor) {
                    let local = hora.with_timezone(&chrono::Local);
                    linhas.push(format!(
                        "{campo}: {} (horário deste computador)",
                        local.format("%d/%m/%Y às %H:%M")
                    ));
                } else if campo.ends_with("Id") || campo.ends_with("_id") || campo == "id" {
                    let nome = self.0.lock().ok().and_then(|r| r.get(valor).cloned());
                    let nome = nome.unwrap_or_else(|| {
                        "o serviço ainda não mostrou a quem este código pertence".into()
                    });
                    linhas.push(format!("{campo}: {nome}"));
                }
            }
            _ => {}
        }
    }
}

fn rotulo(o: &serde_json::Map<String, Value>) -> Option<String> {
    let campo = |nomes: &[&str]| {
        nomes
            .iter()
            .find_map(|n| o.get(*n).and_then(Value::as_str))
            .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|t| !t.is_empty())
            .map(|t| t.chars().take(MAX_TEXTO).collect::<String>())
    };
    let partes: Vec<String> = [
        campo(&["service", "channelService"]),
        campo(&["displayName", "name", "title"]),
        campo(&["text"]).map(|t| format!("“{t}”")),
    ]
    .into_iter()
    .flatten()
    .collect();
    (!partes.is_empty()).then(|| partes.join(", "))
}

/// O serviço recusou por limite do plano ou de pedidos: repetir agora não adianta e a chamada
/// não tem defeito. Devolve o aviso para o bot.
pub fn aviso_de_limite(servidor: &str, mensagem: &str) -> Option<String> {
    const SINAIS: [&str; 9] = [
        "too many requests",
        "limitreached",
        "limit reached",
        "rate limit",
        "plan limit",
        "reached your limit",
        "reached the limit",
        "monthly limit",
        "quota exceeded",
    ];
    let m = mensagem.to_lowercase();
    SINAIS.iter().any(|s| m.contains(s)).then(|| {
        format!(
            "Aviso: o serviço {servidor} está no limite do plano ou de pedidos, e esta chamada não \
             foi feita. Não repita agora: conte à pessoa e diga quando dá para tentar de novo. \
             Resposta do serviço: {mensagem}"
        )
    })
}
