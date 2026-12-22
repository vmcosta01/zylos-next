//! F60.8: `zylos instrucoes pilha` mostra cada camada e o que aconteceu com ela, sem gateway.

use std::fs;
use std::process::Command;

#[test]
fn pilha_mostra_escondida_e_secao_trocada() {
    let d = tempfile::tempdir().expect("tempdir");
    let casa = tempfile::tempdir().expect("casa");
    fs::write(d.path().join("AGENTS.md"), "## Testes\nrode tudo\n").expect("agents");
    fs::write(
        d.path().join("ZYLOS.md"),
        "---\nmodo: trocar\nsecao: Testes\n---\nrode só o crate",
    )
    .expect("zylos");
    let out = Command::new(env!("CARGO_BIN_EXE_zylos-cli"))
        .args(["instrucoes", "pilha"])
        .arg(d.path())
        .env("ZYLOS_DADOS", casa.path())
        .env("ZYLOS_GATEWAY_URL", "http://127.0.0.1:9")
        .output()
        .expect("rodar zylos-cli");
    let texto = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{texto}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        texto.contains("1. AGENTS.md [depois]: seção \"Testes\" trocada por ZYLOS.md"),
        "{texto}"
    );
    assert!(
        texto.contains("2. ZYLOS.md [trocar a seção \"Testes\"]: ativa"),
        "{texto}"
    );
}
