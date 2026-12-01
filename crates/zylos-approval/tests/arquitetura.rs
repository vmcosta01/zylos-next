//! Teste de arquitetura do F15: só existe um `struct ApprovalRequest` no zylos,
//! o de `zylos-approval` (ADR-014). Outro tipo de pedido de aprovação reabre a
//! fragmentação que o F15 fechou.

use std::path::{Path, PathBuf};

fn arquivos_rs(dir: &Path, saida: &mut Vec<PathBuf>) {
    let Ok(entradas) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entradas.flatten() {
        let p = e.path();
        let nome = e.file_name();
        let nome = nome.to_string_lossy();
        if p.is_dir() {
            if nome != "target" && !nome.starts_with('.') && nome != "node_modules" {
                arquivos_rs(&p, saida);
            }
        } else if nome.ends_with(".rs") {
            saida.push(p);
        }
    }
}

/// Declarações `struct <nome>` (com `{`, `<`, `(` ou `;` em seguida) no texto.
fn declaracoes(texto: &str, nome: &str) -> usize {
    let alvo = format!("struct {nome}");
    texto
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .filter(|l| {
            l.match_indices(&alvo).any(|(i, _)| {
                let resto = &l[i + alvo.len()..];
                matches!(
                    resto.chars().next(),
                    Some(' ' | '{' | '<' | '(' | ';') | None
                )
            })
        })
        .count()
}

#[test]
fn so_existe_um_approval_request() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut arquivos = Vec::new();
    for pasta in ["apps", "crates", "tests", "examples"] {
        arquivos_rs(&raiz.join(pasta), &mut arquivos);
    }
    assert!(arquivos.len() > 100, "não achou o código do workspace");
    let este = Path::new(file!()).file_name().unwrap();
    let achados: Vec<String> = arquivos
        .iter()
        .filter(|p| p.file_name() != Some(este))
        .filter_map(|p| {
            let t = std::fs::read_to_string(p).ok()?;
            (declaracoes(&t, "ApprovalRequest") > 0).then(|| p.display().to_string())
        })
        .collect();
    assert_eq!(
        achados.len(),
        1,
        "deve haver um só `struct ApprovalRequest` (zylos-approval); achados: {achados:?}"
    );
    assert!(
        achados[0].ends_with("zylos-approval/src/schema.rs"),
        "{achados:?}"
    );
}

#[test]
fn detector_reconhece_as_formas_de_declarar() {
    assert_eq!(
        declaracoes("pub struct ApprovalRequest {", "ApprovalRequest"),
        1
    );
    assert_eq!(
        declaracoes("struct ApprovalRequest<T>(T);", "ApprovalRequest"),
        1
    );
    assert_eq!(
        declaracoes("struct ApprovalRequestView {", "ApprovalRequest"),
        0
    );
    assert_eq!(
        declaracoes("// struct ApprovalRequest {", "ApprovalRequest"),
        0
    );
}
