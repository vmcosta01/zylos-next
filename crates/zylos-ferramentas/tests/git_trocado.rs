//! F72.13 (defeito 202): git trocado com o zylos aberto. Ele não roda, a mensagem diz o motivo e o
//! `git.commit` não tenta criar um repositório. Fica sozinho neste arquivo porque muda o `PATH`.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use serde_json::json;
use zylos_ferramentas::programador::{Commit, Diff, Status};
use zylos_ferramentas::{Contexto, Ferramenta};

fn programa(caminho: &Path, corpo: &str) {
    std::fs::write(caminho, format!("#!/bin/sh\n{corpo}\n")).unwrap();
    std::fs::set_permissions(caminho, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[tokio::test]
async fn git_trocado_no_meio_diz_que_o_programa_mudou() {
    let d = tempfile::tempdir().unwrap();
    let programas = d.path().join("programas");
    let espaco = d.path().join("espaco");
    std::fs::create_dir_all(&programas).unwrap();
    std::fs::create_dir_all(&espaco).unwrap();
    std::env::set_var("PATH", &programas);
    let ctx = Contexto {
        id_execucao: "t".into(),
        pasta_trabalho: Some(espaco.clone()),
        ..Default::default()
    };

    // O git de sempre: responde que ali não há repositório.
    let git = programas.join("git");
    programa(&git, "exit 128");
    let s = Status::default().executar(json!({}), &ctx).await.unwrap();
    assert_eq!(s.dados.unwrap()["repositorio"], false);

    // O falso deixaria uma marca se rodasse.
    let marca = d.path().join("rodou");
    programa(&git, &format!("echo falso > '{}'", marca.display()));
    let erros = [
        Status::default().executar(json!({}), &ctx).await,
        Diff::default().executar(json!({}), &ctx).await,
        Commit::default()
            .executar(json!({"mensagem": "x"}), &ctx)
            .await,
    ];
    for r in erros {
        let e = r.unwrap_err().to_string();
        assert!(e.contains("o programa git mudou"), "{e}");
    }
    assert!(!marca.exists(), "o git trocado rodou");
}
