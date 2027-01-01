//! O binário `zylos-verificar` contra um livro de verdade exportado.

use std::process::Command;

use zylos_evidence_ledger::fatos::{digest, Fato};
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

/// Um livro em que cada chamada leva o digest do próprio fato, menos a `errada`, que leva
/// outro (gravado assim, com a cadeia válida). Devolve também o fato de cada uma.
async fn com_fatos(n: usize, errada: Option<usize>) -> (String, String, Vec<String>) {
    let l = EvidenceLedger::open(":memory:").await.unwrap();
    let k = LedgerKeys::generate();
    let mut fatos = vec![];
    for i in 0..n {
        let mut payload = serde_json::json!({"id_chamada": format!("c{i}"), "ferramenta": "codigo.executar", "passo": i});
        let fato = digest(&Fato {
            tipo: "chamada_ferramenta".into(),
            conteudo: payload.clone(),
            certeza: None,
        });
        payload["fato"] = match errada {
            Some(e) if e == i => "fato:errado".into(),
            _ => fato.clone().into(),
        };
        fatos.push(fato);
        l.append(
            &AppendRequest {
                evidence_type: "chamada_ferramenta".into(),
                actor: "ana".into(),
                description: format!("passo {i}"),
                payload,
                tags: vec![],
            },
            &k,
        )
        .await
        .unwrap();
    }
    (l.export_jsonl().await.unwrap(), k.public_hex(), fatos)
}

#[tokio::test]
async fn cem_chamadas_com_fato_conferem() {
    let (j, k, fatos) = com_fatos(100, None).await;
    let recibo = |i: usize| serde_json::json!({"id_chamada": format!("c{i}"), "ferramenta": "codigo.executar", "recibo": "r-1", "fato": fatos[i]});
    let mut todos: Vec<_> = (0..100).map(recibo).collect();
    todos.push(serde_json::json!({"id_chamada": "velha", "ferramenta": "x", "recibo": "r-2", "fato": null}));
    let d = tempfile::tempdir().unwrap();
    let arquivo = d.path().join("recibos.json");
    let arq = arquivo.to_str().unwrap();
    std::fs::write(&arquivo, serde_json::json!({"recibos": todos}).to_string()).unwrap();
    let (c, s) = rodar(&j, &k, &["--recibos", arq]);
    assert_eq!(c, 0, "{s}");
    assert!(s.contains("100 fatos conferidos"), "{s}");
    assert!(s.contains("100 recibos conferidos, 1 sem fato"), "{s}");

    // O fato existe no livro, mas é de outra chamada.
    let mut trocado = recibo(1);
    trocado["id_chamada"] = "c2".into();
    std::fs::write(
        &arquivo,
        serde_json::json!({"recibos": [trocado]}).to_string(),
    )
    .unwrap();
    let (c, s) = rodar(&j, &k, &["--recibos", arq]);
    assert_eq!(c, 1, "{s}");
    assert!(
        s.contains("recibo c2 cita um fato que não está no livro"),
        "{s}"
    );
}

#[tokio::test]
async fn fato_errado_no_livro_sai_um() {
    let (j, k, _) = com_fatos(3, Some(1)).await;
    let (c, s) = rodar(&j, &k, &["--json"]);
    assert_eq!(c, 1, "{s}");
    let v: serde_json::Value = serde_json::from_str(s.trim()).unwrap();
    assert_eq!(v["invalidas"].as_array().unwrap().len(), 0);
    assert_eq!(v["fatos"]["conferidos"], 2);
    assert_eq!(v["fatos"]["divergentes"].as_array().unwrap().len(), 1);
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

#[tokio::test]
async fn cabecas_pegam_livro_cortado() {
    use zylos_evidence_ledger::cabeca::{emitir, para_jsonl};
    let l = EvidenceLedger::open(":memory:").await.unwrap();
    let k = LedgerKeys::generate();
    for i in 0..4 {
        l.append(
            &AppendRequest {
                evidence_type: "chamada_ferramenta".into(),
                actor: "ana".into(),
                description: format!("passo {i}"),
                payload: serde_json::json!({"passo": i}),
                tags: vec![],
            },
            &k,
        )
        .await
        .unwrap();
    }
    let entradas = l.list_entries(0, 100).await.unwrap();
    let ultima = entradas.iter().max_by_key(|e| e.sequence).unwrap();
    let cab = para_jsonl(&emitir(&k, ultima, chrono::Utc::now()));
    let d = tempfile::tempdir().unwrap();
    let fc = d.path().join("cab.jsonl");
    std::fs::write(&fc, format!("{cab}\n")).unwrap();
    let fc = fc.to_str().unwrap().to_string();
    let j = l.export_jsonl().await.unwrap();
    let pub_hex = k.public_hex();

    let (c, s) = rodar(&j, &pub_hex, &["--cabecas", &fc]);
    assert_eq!(c, 0, "{s}");

    let cortado: Vec<&str> = j.lines().take(2).collect();
    let (c, s) = rodar(&cortado.join("\n"), &pub_hex, &["--cabecas", &fc, "--json"]);
    assert_eq!(c, 1, "{s}");
    let v: serde_json::Value = serde_json::from_str(s.trim()).unwrap();
    assert_eq!(v["cabecas"][0]["problema"], "truncado", "{s}");

    // Remendado: a última entrada foi trocada (e o resto da cadeia refeito por quem tem
    // acesso ao banco); a cabeça guardada fora aponta para o hash antigo.
    let mut linhas: Vec<serde_json::Value> = j
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    linhas.last_mut().unwrap()["entry_hash"] = serde_json::json!("ab".repeat(32));
    let remendado: Vec<String> = linhas.iter().map(|v| v.to_string()).collect();
    let (c, s) = rodar(
        &remendado.join("\n"),
        &pub_hex,
        &["--cabecas", &fc, "--json"],
    );
    assert_eq!(c, 1, "{s}");
    let v: serde_json::Value = serde_json::from_str(s.trim()).unwrap();
    assert_eq!(v["cabecas"][0]["problema"], "divergente", "{s}");

    // Arquivo de cabeças com linha inválida: erro de uso, não "ok".
    std::fs::write(&fc, "isto não é json\n").unwrap();
    let (c, s) = rodar(&j, &pub_hex, &["--cabecas", &fc]);
    assert_eq!(c, 2, "{s}");
}
