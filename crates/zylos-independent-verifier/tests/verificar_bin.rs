//! O binário `zylos-verificar` contra um livro de verdade exportado.

use std::process::Command;

use zylos_evidence_ledger::{AppendRequest, EvidenceLedger, LedgerKeys};

async fn exportado(n: usize) -> (String, String) {
    let l = EvidenceLedger::open(":memory:").await.unwrap();
    let k = LedgerKeys::generate();
    for i in 0..n {
        l.append(
            &AppendRequest {
                evidence_type: "chamada_ferramenta".into(),
                actor: "ana".into(),
                description: format!("passo {i}"),
                payload: serde_json::json!({"passo": i, "ferramenta": "notas.anotar"}),
                tags: vec!["ex-1".into()],
            },
            &k,
        )
        .await
        .unwrap();
    }
    (l.export_jsonl().await.unwrap(), k.public_hex())
}

fn rodar(jsonl: &str, chave: &str, extra: &[&str]) -> (i32, String) {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("ev.jsonl");
    std::fs::write(&f, jsonl).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_zylos-verificar"))
        .arg(&f)
        .args(["--chave", chave])
        .args(extra)
        .output()
        .unwrap();
    (
        o.status.code().unwrap(),
        String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr),
    )
}

#[tokio::test]
async fn cadeia_integra_sai_zero() {
    let (j, k) = exportado(4).await;
    let (c, s) = rodar(&j, &k, &[]);
    assert_eq!(c, 0, "{s}");
    assert!(s.starts_with("ok: 4 entradas"), "{s}");
}

#[tokio::test]
async fn adulteracao_aponta_a_entrada() {
    let (j, k) = exportado(4).await;
    let mut linhas: Vec<String> = j.lines().map(str::to_string).collect();
    linhas[2] = linhas[2].replace("notas.anotar", "email.enviar");
    let (c, s) = rodar(&linhas.join("\n"), &k, &["--json"]);
    assert_eq!(c, 1, "{s}");
    let v: serde_json::Value = serde_json::from_str(s.trim()).unwrap();
    assert_eq!(v["valida"], false);
    assert_eq!(v["invalidas"].as_array().unwrap().len(), 1);
    assert_eq!(v["invalidas"][0]["sequencia"], 2);
    assert_eq!(v["invalidas"][0]["falhas"][0], "payload_hash");
}

#[tokio::test]
async fn entrada_apagada_quebra_o_elo() {
    let (j, k) = exportado(4).await;
    let linhas: Vec<&str> = j
        .lines()
        .enumerate()
        .filter(|(i, _)| *i != 1)
        .map(|(_, l)| l)
        .collect();
    let (c, s) = rodar(&linhas.join("\n"), &k, &[]);
    assert_eq!(c, 1, "{s}");
    assert!(s.contains("chain_link") && s.contains("sequence"), "{s}");
}

#[tokio::test]
async fn outra_chave_nao_confere() {
    let (j, _) = exportado(2).await;
    let (c, s) = rodar(&j, &LedgerKeys::generate().public_hex(), &[]);
    assert_eq!(c, 1, "{s}");
    assert!(s.contains("trusted_signer"), "{s}");
}

#[tokio::test]
async fn uso_errado_sai_dois() {
    let (j, _) = exportado(1).await;
    let (c, _) = rodar(&j, "curta", &[]);
    assert_eq!(c, 2);
}
