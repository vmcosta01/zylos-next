//! `zylos-verificar` (F14.10): confere um livro de evidências exportado, sem o gateway.
//!
//! ```text
//! zylos-verificar evidencias.jsonl --chave <chave pública hex> [--json] [--cabecas <arquivo.jsonl>]
//! ```
//!
//! Com `--cabecas` (F39.56), confere também as cabeças assinadas que o gateway guarda fora do
//! banco (`evidencias.cabecas.jsonl`): um livro cortado no fim ou reescrito aparece aqui mesmo
//! que a cadeia que sobrou esteja íntegra.
//!
//! O JSONL sai de `GET /api/v1/evidence/exportar` (ou `zylos-cli evidencias exportar`) e a
//! chave de `GET /api/v1/evidence/chave`. Para cada entrada confere o hash do conteúdo, o
//! hash da entrada, a assinatura Ed25519, o elo com a anterior, a sequência e se quem
//! assinou é a chave dada (ou uma anterior autorizada por rotação).
//!
//! Saída: 0 cadeia íntegra, 1 cadeia com problema, 2 uso errado ou arquivo ilegível.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use zylos_evidence_ledger::{ler_jsonl, verificar_cadeia};

const USO: &str =
    "uso: zylos-verificar <evidencias.jsonl> --chave <chave pública hex> [--json] [--cabecas <arquivo.jsonl>] [--recibos <arquivo.json>]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match rodar(&args) {
        Ok((texto, ok)) => {
            println!("{texto}");
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(m) => {
            eprintln!("{m}");
            ExitCode::from(2)
        }
    }
}

fn rodar(args: &[String]) -> Result<(String, bool), String> {
    let mut arquivo = None;
    let mut chave = None;
    let mut json = false;
    let mut cabecas = None;
    let mut recibos = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--chave" => {
                i += 1;
                chave = Some(args.get(i).ok_or(USO)?.trim().to_string());
            }
            "--cabecas" => {
                i += 1;
                cabecas = Some(args.get(i).ok_or(USO)?.trim().to_string());
            }
            "--recibos" => {
                i += 1;
                recibos = Some(args.get(i).ok_or(USO)?.trim().to_string());
            }
            "--json" => json = true,
            "-h" | "--help" => return Err(USO.into()),
            a if a.starts_with('-') => return Err(format!("opção desconhecida: {a}\n{USO}")),
            a => arquivo = Some(a.to_string()),
        }
        i += 1;
    }
    let arquivo = arquivo.ok_or(USO)?;
    let chave = chave.ok_or(USO)?;
    if chave.len() != 64 || !chave.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("a chave pública tem 64 caracteres hexadecimais".into());
    }
    let texto = std::fs::read_to_string(&arquivo).map_err(|e| format!("{arquivo}: {e}"))?;
    let entradas = ler_jsonl(&texto).map_err(|e| format!("{arquivo}: JSONL inválido: {e}"))?;
    let r = verificar_cadeia(&entradas, &chave);
    let invalidas: Vec<_> = r.iter().zip(&entradas).filter(|(v, _)| !v.valid).collect();
    let problemas_cabecas: Vec<zylos_evidence_ledger::cabeca::ProblemaCabeca> = match &cabecas {
        Some(c) => {
            let t = std::fs::read_to_string(c).map_err(|e| format!("{c}: {e}"))?;
            let lidas = zylos_evidence_ledger::cabeca::ler_jsonl(&t)
                .map_err(|e| format!("{c}: JSONL inválido: {e}"))?;
            zylos_evidence_ledger::cabeca::conferir_cabecas(&entradas, &chave, &lidas)
        }
        None => Vec::new(),
    };
    // F39.58: fatos por digest nos recibos — refaz o digest de cada entrada de chamada de
    // ferramenta e confere com o "fato" gravado no payload.
    let mut fatos_conferidos: usize = 0;
    let mut fatos_divergentes: Vec<String> = Vec::new();
    for e in &entradas {
        if e.evidence_type != "chamada_ferramenta" {
            continue;
        }
        let Some(fato) = e.payload.get("fato").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let mut sem_fato = e.payload.clone();
        if let serde_json::Value::Object(m) = &mut sem_fato {
            m.remove("fato");
        }
        let f = zylos_evidence_ledger::fatos::Fato {
            tipo: e.evidence_type.clone(),
            conteudo: sem_fato,
            certeza: None,
        };
        if zylos_evidence_ledger::fatos::digest(&f) == fato {
            fatos_conferidos += 1;
        } else {
            fatos_divergentes.push(e.id.clone());
        }
    }
    // F39.58: recibos de saída — cada recibo com fato precisa bater com uma entrada do
    // livro de mesmo fato, id_chamada e ferramenta no payload.
    let mut recibos_conferidos: usize = 0;
    let mut recibos_sem_fato: usize = 0;
    let mut problemas_recibos: Vec<String> = Vec::new();
    if let Some(arquivo_recibos) = &recibos {
        let texto = std::fs::read_to_string(arquivo_recibos)
            .map_err(|e| format!("{arquivo_recibos}: {e}"))?;
        let lista: serde_json::Value = serde_json::from_str(&texto)
            .map_err(|e| format!("{arquivo_recibos}: JSON inválido: {e}"))?;
        let itens = lista
            .get("recibos")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| format!("{arquivo_recibos}: sem o campo \"recibos\""))?;
        for item in itens {
            let Some(fato) = item.get("fato").and_then(serde_json::Value::as_str) else {
                recibos_sem_fato += 1;
                continue;
            };
            let id_chamada = item
                .get("id_chamada")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("");
            let ferramenta = item
                .get("ferramenta")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("");
            let bate = entradas.iter().any(|e| {
                e.evidence_type == "chamada_ferramenta"
                    && e.payload.get("fato").and_then(serde_json::Value::as_str) == Some(fato)
                    && e.payload
                        .get("id_chamada")
                        .and_then(serde_json::Value::as_str)
                        == Some(id_chamada)
                    && e.payload
                        .get("ferramenta")
                        .and_then(serde_json::Value::as_str)
                        == Some(ferramenta)
            });
            if bate {
                recibos_conferidos += 1;
            } else {
                problemas_recibos.push(format!(
                    "recibo {id_chamada} cita um fato que não está no livro"
                ));
            }
        }
    }
    let ok = invalidas.is_empty()
        && problemas_cabecas.is_empty()
        && fatos_divergentes.is_empty()
        && problemas_recibos.is_empty();
    if json {
        let v = serde_json::json!({
            "valida": ok,
            "total": r.len(),
            "invalidas": invalidas.iter().map(|(v, e)| serde_json::json!({
                "id": e.id,
                "sequencia": e.sequence,
                "falhas": v.checks.iter().filter(|c| !c.passed).map(|c| &c.name).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "cabecas": problemas_cabecas,
            "fatos": {
                "conferidos": fatos_conferidos,
                "divergentes": fatos_divergentes,
            },
            "recibos": {
                "conferidos": recibos_conferidos,
                "sem_fato": recibos_sem_fato,
                "problemas": problemas_recibos,
            },
        });
        return Ok((v.to_string(), ok));
    }
    let mut s = String::new();
    if ok {
        s.push_str(&format!(
            "ok: {} entradas, cadeia íntegra e assinada pela chave {}…",
            r.len(),
            &chave[..16]
        ));
        if fatos_conferidos > 0 {
            s.push_str(&format!(", {fatos_conferidos} fatos conferidos"));
        }
        if recibos.is_some() {
            s.push_str(&format!(
                ", {recibos_conferidos} recibos conferidos, {recibos_sem_fato} sem fato"
            ));
        }
    } else if !invalidas.is_empty() {
        s.push_str(&format!(
            "PROBLEMA: {} de {} entradas não conferem",
            invalidas.len(),
            r.len()
        ));
        for (v, e) in &invalidas {
            let falhas: Vec<String> = v
                .checks
                .iter()
                .filter(|c| !c.passed)
                .map(|c| format!("{} ({})", c.name, c.detail.as_deref().unwrap_or("")))
                .collect();
            s.push_str(&format!(
                "\n  #{} {}: {}",
                e.sequence,
                e.id,
                falhas.join("; ")
            ));
        }
    }
    for p in &problemas_cabecas {
        s.push_str(&format!("\nPROBLEMA nas cabeças: {p:?}"));
    }
    for id in &fatos_divergentes {
        s.push_str(&format!("\nPROBLEMA: fato {id} não confere com o payload"));
    }
    for p in &problemas_recibos {
        s.push_str(&format!("\nPROBLEMA: {p}"));
    }
    Ok((s, ok))
}
