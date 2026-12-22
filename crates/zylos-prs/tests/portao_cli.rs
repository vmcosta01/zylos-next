//! 48.3: `zylos-revisao portao` sai com 2 quando o portão barra e mostra NDJSON.

use std::process::{Command, Output};

fn rodar(resposta: &str, args: &[&str]) -> Output {
    let dir = tempfile::tempdir().expect("tempdir");
    let arquivo = dir.path().join("resposta.json");
    std::fs::write(&arquivo, resposta).expect("escrever resposta");
    Command::new(env!("CARGO_BIN_EXE_zylos-revisao"))
        .arg("portao")
        .arg("--resposta")
        .arg(&arquivo)
        .args(args)
        .output()
        .expect("rodar zylos-revisao")
}

fn resposta(gravidade: &str) -> String {
    format!(
        r#"{{"revisado": true, "achados": [{{"gravidade": "{gravidade}", "arquivo": "src/a.rs", "linha": 3, "evidencia": "x.unwrap()", "texto": "unwrap fora de teste"}}]}}"#
    )
}

#[test]
fn achado_maior_com_portao_grave_sai_2() {
    let s = rodar(&resposta("maior"), &["--portao", "grave"]);
    assert_eq!(s.status.code(), Some(2));
}

#[test]
fn so_detalhe_com_portao_grave_sai_0() {
    let s = rodar(&resposta("detalhe"), &["--portao", "grave"]);
    assert_eq!(s.status.code(), Some(0));
}

#[test]
fn ndjson_imprime_uma_linha_json_por_achado_e_o_fim() {
    let s = rodar(&resposta("maior"), &["--ndjson"]);
    assert_eq!(s.status.code(), Some(0));
    let saida = String::from_utf8_lossy(&s.stdout);
    let linhas: Vec<serde_json::Value> = saida
        .lines()
        .map(|l| serde_json::from_str(l).expect("linha JSON"))
        .collect();
    assert_eq!(linhas.len(), 2);
    assert_eq!(linhas[0]["gravidade"], "maior");
    assert_eq!(linhas[1]["tipo"], "fim");
}

#[test]
fn nao_revisado_com_portao_sai_2() {
    let s = rodar(r#"{"revisado": false}"#, &["--portao", "bloqueador"]);
    assert_eq!(s.status.code(), Some(2));
}

#[test]
fn portao_invalido_e_erro_de_uso() {
    let s = rodar(&resposta("maior"), &["--portao", "xyz"]);
    assert_eq!(s.status.code(), Some(1));
}
