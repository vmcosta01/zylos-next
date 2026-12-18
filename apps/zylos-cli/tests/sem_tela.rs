//! F60.14: sem tela, a pergunta sim/não para na hora e aponta a opção da linha de comando.

use std::fs;
use std::process::{Command, Stdio};

const GANCHO: &str = "[[gancho]]\nnome = \"nota\"\nevento = \"antes_ferramenta\"\n\
tipo = \"comando\"\ncomando = \"true\"\n";

#[test]
fn aprovar_sem_tela_para_e_aponta_sim() {
    let dir = tempfile::tempdir().expect("tempdir");
    let arquivo = dir.path().join("ganchos.toml");
    fs::write(&arquivo, GANCHO).expect("gravar");
    let aprovar = |extra: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_zylos-cli"))
            .args(["ganchos", "aprovar", arquivo.to_str().expect("utf-8")])
            .args(extra)
            .env("ZYLOS_DADOS", dir.path())
            .env("ZYLOS_SEM_TELA", "1")
            .stdin(Stdio::null())
            .output()
            .expect("rodar zylos-cli")
    };
    let out = aprovar(&[]);
    let erro = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(
        erro.contains("sem tela") && erro.contains("--sim"),
        "{erro}"
    );
    let out = aprovar(&["--sim"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
