//! F60.7 com o binário: primeira revisão, regra mudada com quem cita, versão que não subiu.

use std::fs;
use std::path::Path;
use std::process::Command;

fn revisar(raiz: &Path, extra: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_zylos-cli"))
        .args(["instrucoes", "revisar", raiz.to_str().expect("utf-8")])
        .args(extra)
        .output()
        .expect("rodar zylos-cli");
    let texto = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), texto)
}

#[test]
fn revisar_aponta_o_que_citar_a_regra_mudada() {
    let d = tempfile::tempdir().expect("tempdir");
    let raiz = d.path();
    fs::write(
        raiz.join("ZYLOS.md"),
        "Versão das regras: 1\n- [R-teste] Rode os testes antes.\n",
    )
    .expect("w");
    fs::create_dir_all(raiz.join("skills/entregar")).expect("mkdir");
    fs::write(raiz.join("skills/entregar/SKILL.md"), "Siga R-teste.\n").expect("w");

    let (ok, saida) = revisar(raiz, &["--gravar"]);
    assert!(
        ok && saida.contains("Primeira revisão: 1 regra(s), versão 1"),
        "{saida}"
    );

    fs::write(
        raiz.join("ZYLOS.md"),
        "Versão das regras: 1\n- [R-teste] Rode os testes e o clippy antes.\n",
    )
    .expect("w");
    let (ok, saida) = revisar(raiz, &[]);
    assert!(ok, "{saida}");
    assert!(saida.contains("Mudou: [R-teste]"), "{saida}");
    assert!(saida.contains("skills/entregar/SKILL.md:1"), "{saida}");
    assert!(saida.contains("não subiu"), "{saida}");

    let (_, saida) = revisar(raiz, &["--gravar"]);
    assert!(saida.contains("guardadas"), "{saida}");
    let (_, saida) = revisar(raiz, &[]);
    assert!(saida.contains("Nenhuma regra mudou"), "{saida}");
}
