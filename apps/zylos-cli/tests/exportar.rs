//! F60.6 de ponta a ponta: exportar skills para outro agente, editar uma, exportar de novo e
//! desfazer, com os arquivos com dono (F60.5) protegendo o que a pessoa mudou.

use std::fs;
use std::path::Path;
use std::process::Command;

fn zylos(args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_zylos-cli"))
        .args(args)
        .output()
        .expect("rodar zylos-cli");
    let texto = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), texto)
}

fn skill(raiz: &Path, nome: &str, corpo: &str) {
    let pasta = raiz.join("skills").join(nome);
    fs::create_dir_all(&pasta).expect("mkdir");
    fs::write(
        pasta.join("SKILL.md"),
        format!("---\nname: {nome}\n---\n{corpo}\n"),
    )
    .expect("w");
}

#[test]
fn exporta_edita_reexporta_e_desfaz() {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    let r = raiz.to_str().expect("utf-8");
    skill(raiz, "revisar", "v1");
    skill(raiz, "testar", "v1");

    let (ok, saida) = zylos(&["exportar", "--para", "codex", "--destino", r]);
    assert!(ok, "{saida}");
    assert!(saida.contains("3 gravado(s)"), "{saida}");
    let revisar = raiz.join(".agents/skills/revisar/SKILL.md");
    let texto = fs::read_to_string(&revisar).expect("ler");
    assert!(texto.starts_with("---\nname: revisar\n---\n<!-- exportado pelo zylos para codex"));
    assert!(raiz.join(".agents/skills/ciclo-da-spec/SKILL.md").is_file());

    fs::write(&revisar, "meu jeito").expect("editar");
    skill(raiz, "revisar", "v2");
    skill(raiz, "testar", "v2");
    let (ok, saida) = zylos(&["exportar", "--para", "codex", "--destino", r]);
    assert!(ok, "{saida}");
    assert!(
        saida.contains("1 gravado(s), 1 igual(is), 1 mantido(s)"),
        "{saida}"
    );
    assert!(saida.contains("editado por você"), "{saida}");
    assert_eq!(fs::read_to_string(&revisar).expect("ler"), "meu jeito");

    let (ok, saida) = zylos(&["exportar", "--para", "codex", "--destino", r, "--desfazer"]);
    assert!(ok, "{saida}");
    assert!(saida.contains("2 apagado(s)"), "{saida}");
    assert!(revisar.is_file());
    assert!(!raiz.join(".agents/skills/testar").exists());

    let (ok, saida) = zylos(&["exportar", "--para", "cursor", "--destino", r]);
    assert!(!ok && saida.contains("desconhecido"), "{saida}");
}
