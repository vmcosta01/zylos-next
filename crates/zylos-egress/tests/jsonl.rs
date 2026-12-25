use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;
use std::thread;

use serde_json::{json, Value};
use zylos_egress::jsonl::{
    anexar_jsonl, anexar_linhas, e_marca_truncada, reparar_cauda, ErroAnexo,
};

fn caminho(dir: &Path, nome: &str) -> std::path::PathBuf {
    dir.join(nome)
}

fn ler(caminho: &Path) -> String {
    fs::read_to_string(caminho).unwrap()
}

fn linhas_validas(caminho: &Path) -> Vec<String> {
    let texto = ler(caminho);
    texto.lines().map(|l| l.to_string()).collect()
}

fn contar_marcas(caminho: &Path) -> usize {
    linhas_validas(caminho)
        .iter()
        .filter(|l| e_marca_truncada(l))
        .count()
}

#[test]
fn arquivo_novo_anexa() {
    let dir = tempfile::tempdir().unwrap();
    let p = caminho(dir.path(), "novo.jsonl");
    let r = anexar_jsonl(&p, &json!({"a": 1})).unwrap();
    assert_eq!(r.truncados, 0);
    assert_eq!(ler(&p), "{\"a\":1}\n");
}

#[test]
fn duas_linhas() {
    let dir = tempfile::tempdir().unwrap();
    let p = caminho(dir.path(), "duas.jsonl");
    anexar_jsonl(&p, &json!({"n": 1})).unwrap();
    anexar_jsonl(&p, &json!({"n": 2})).unwrap();
    assert_eq!(ler(&p), "{\"n\":1}\n{\"n\":2}\n");
}

#[test]
fn cauda_cortada_em_todas_posicoes() {
    let dir = tempfile::tempdir().unwrap();
    let linha1 = "{\"id\":1,\"texto\":\"primeira\"}";
    let ultima = "{\"id\":2,\"texto\":\"acentuação çãõé e emoji 😀 fim\"}";
    let bytes = ultima.as_bytes();
    for k in 0..=bytes.len() {
        let p = caminho(dir.path(), &format!("pos-{k}.jsonl"));
        let mut f = fs::File::create(&p).unwrap();
        f.write_all(format!("{linha1}\n").as_bytes()).unwrap();
        f.write_all(&bytes[..k]).unwrap();
        drop(f);
        anexar_jsonl(&p, &json!({"id": 3})).unwrap();
        let linhas = linhas_validas(&p);
        assert!(
            linhas
                .iter()
                .all(|l| serde_json::from_str::<Value>(l).is_ok()),
            "k={k}: {linhas:?}"
        );
        assert!(linhas.iter().any(|l| l == &linha1.to_string()), "k={k}");
        assert!(linhas.iter().any(|l| l == "{\"id\":3}"), "k={k}");
        assert!(contar_marcas(&p) <= 1, "k={k}");
    }
}

#[test]
fn cauda_completa_sem_nova_linha() {
    let dir = tempfile::tempdir().unwrap();
    let p = caminho(dir.path(), "completa.jsonl");
    fs::write(&p, "{\"id\":1}").unwrap();
    let r = anexar_jsonl(&p, &json!({"id": 2})).unwrap();
    assert_eq!(r.truncados, 0);
    assert_eq!(ler(&p), "{\"id\":1}\n{\"id\":2}\n");
}

#[test]
fn bytes_nul_no_fim() {
    let dir = tempfile::tempdir().unwrap();
    let p = caminho(dir.path(), "nul.jsonl");
    let mut f = fs::File::create(&p).unwrap();
    f.write_all(b"{\"id\":1}\n{\"id\":2}\0\0").unwrap();
    drop(f);
    anexar_jsonl(&p, &json!({"id": 3})).unwrap();
    let linhas = linhas_validas(&p);
    assert!(
        linhas
            .iter()
            .all(|l| serde_json::from_str::<Value>(l).is_ok()),
        "{linhas:?}"
    );
    assert!(linhas.iter().any(|l| l == "{\"id\":1}"));
    assert!(linhas.iter().any(|l| l == "{\"id\":3}"));
    assert!(contar_marcas(&p) <= 1);
}

#[test]
fn cauda_grande_sem_nova_linha() {
    let dir = tempfile::tempdir().unwrap();
    let p = caminho(dir.path(), "grande.jsonl");
    let grande = "x".repeat(200 * 1024);
    let mut f = fs::File::create(&p).unwrap();
    f.write_all(format!("{{\"id\":1,\"d\":\"{grande}\"").as_bytes())
        .unwrap();
    drop(f);
    anexar_jsonl(&p, &json!({"id": 2})).unwrap();
    let linhas = linhas_validas(&p);
    assert!(
        linhas
            .iter()
            .all(|l| serde_json::from_str::<Value>(l).is_ok()),
        "linhas={}",
        linhas.len()
    );
    assert!(linhas.iter().any(|l| l == "{\"id\":2}"));
    assert!(contar_marcas(&p) <= 1);
}

#[test]
fn linha_invalida_nao_muda_arquivo() {
    let dir = tempfile::tempdir().unwrap();
    let p = caminho(dir.path(), "invalida.jsonl");
    fs::write(&p, "{\"id\":1}\n").unwrap();
    let antes = fs::read(&p).unwrap();
    let r = anexar_linhas(&p, &["{\"id\":2}".to_string(), "texto solto".to_string()]);
    assert!(matches!(r, Err(ErroAnexo::Json(_))));
    assert_eq!(fs::read(&p).unwrap(), antes);
    let r = anexar_linhas(&p, &["{\"id\":2}\n{\"id\":3}".to_string()]);
    assert!(matches!(r, Err(ErroAnexo::Json(_))));
    assert_eq!(fs::read(&p).unwrap(), antes);
}

#[test]
fn oito_threads_quatrocentas_linhas() {
    let dir = tempfile::tempdir().unwrap();
    let p = Arc::new(caminho(dir.path(), "threads.jsonl"));
    let mut handles = Vec::new();
    for t in 0..8 {
        let p = Arc::clone(&p);
        handles.push(thread::spawn(move || {
            for i in 0..50 {
                anexar_jsonl(&p, &json!({"t": t, "i": i})).unwrap();
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    let linhas = linhas_validas(&p);
    assert_eq!(linhas.len(), 400);
    assert!(linhas
        .iter()
        .all(|l| serde_json::from_str::<Value>(l).is_ok()));
}

#[test]
fn reparar_cauda_duas_vezes() {
    let dir = tempfile::tempdir().unwrap();
    let p = caminho(dir.path(), "reparar.jsonl");
    fs::write(&p, "{\"id\":1}\n{\"id\":2").unwrap();
    let r1 = reparar_cauda(&p).unwrap();
    assert_eq!(r1.truncados, 7); // bytes de `{"id":2`
    let depois1 = fs::read(&p).unwrap();
    let r2 = reparar_cauda(&p).unwrap();
    assert_eq!(r2.truncados, 0);
    assert_eq!(fs::read(&p).unwrap(), depois1);
}

#[test]
fn reparar_cauda_inexistente_nao_cria() {
    let dir = tempfile::tempdir().unwrap();
    let p = caminho(dir.path(), "ausente.jsonl");
    let r = reparar_cauda(&p).unwrap();
    assert_eq!(r, Default::default());
    assert!(!p.exists());
}

#[test]
fn marca_truncada_so_para_marca() {
    assert!(e_marca_truncada(
        "{\"truncada\":true,\"bytes\":5,\"sha256\":\"abc\"}"
    ));
    assert!(!e_marca_truncada("{\"truncada\":false}"));
    assert!(!e_marca_truncada("texto solto"));
    assert!(!e_marca_truncada("{\"truncada\":true}"));
    assert!(!e_marca_truncada("{\"truncada\":true,\"bytes\":5}"));
    assert!(!e_marca_truncada(
        "{\"truncada\":true,\"bytes\":5,\"sha256\":123}"
    ));
}
