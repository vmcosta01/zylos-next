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

use std::process::ExitCode;

use zylos_evidence_ledger::{ler_jsonl, verificar_cadeia};

const USO: &str =
    "uso: zylos-verificar <evidencias.jsonl> --chave <chave pública hex> [--json] [--cabecas <arquivo.jsonl>]";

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
    let problemas_cabecas: Vec<String> = match &cabecas {
        Some(c) => {
            let t = std::fs::read_to_string(c).map_err(|e| format!("{c}: {e}"))?;
            let lidas = zylos_evidence_ledger::cabeca::ler_jsonl(&t)
                .map_err(|e| format!("{c}: JSONL inválido: {e}"))?;
            zylos_evidence_ledger::cabeca::conferir_cabecas(&entradas, &chave, &lidas)
                .iter()
                .map(|p| format!("{p:?}"))
                .collect()
        }
        None => Vec::new(),
    };
    let ok = invalidas.is_empty() && problemas_cabecas.is_empty();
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
        s.push_str(&format!("\nPROBLEMA nas cabeças: {p}"));
    }
    Ok((s, ok))
}
