//! F39.107 e F39.108 pela linha de comando: publica assinado, não repete e segura o reprovado.
use std::path::Path;
use std::process::Command;

fn publicar(casa: &Path, origem: &Path, extra: &[&str]) -> String {
    let saida = Command::new(env!("CARGO_BIN_EXE_zylos-cli"))
        .args(extra)
        .args(["documentos", "publicar"])
        .arg(origem)
        .env("ZYLOS_DADOS", casa)
        .output()
        .unwrap();
    let erro = String::from_utf8_lossy(&saida.stderr);
    assert!(saida.status.success(), "{erro}");
    String::from_utf8(saida.stdout).unwrap()
}

#[test]
fn publica_assinado_nao_repete_e_segura_o_reprovado() {
    let tmp = tempfile::tempdir().unwrap();
    let (casa, origem) = (tmp.path().join("casa"), tmp.path().join("origem"));
    std::fs::create_dir_all(&casa).unwrap();
    std::fs::create_dir_all(origem.join("resumo")).unwrap();
    std::fs::write(origem.join("nota.md"), "# Nota").unwrap();
    // Sem a seção de autoconferência, o lint de skills recusa.
    std::fs::write(
        origem.join("resumo/SKILL.md"),
        "---\nname: resumo\n---\n# Resumo",
    )
    .unwrap();

    let texto = publicar(&casa, &origem, &[]);
    assert!(texto.contains("publicada a versão 1: 1 item"), "{texto}");
    assert!(texto.contains("  resumo: "), "{texto}");
    let versao = casa.join("publicado/versoes/1");
    assert!(versao.join("nota.md").exists() && !versao.join("resumo").exists());
    let chaves = zylos_assinatura::Confianca::de_arquivo(&casa.join("mods-chaves.txt"));
    let mut vistos = zylos_assinatura::Vistos::em_memoria();
    zylos_assinatura::verificar_pasta(&versao, Some("publicacao"), &chaves, &mut vistos).unwrap();

    let json: serde_json::Value =
        serde_json::from_str(&publicar(&casa, &origem, &["--format", "json"])).unwrap();
    assert_eq!(
        (&json["versao"], &json["aguardando"][0]["item"]),
        (&1.into(), &"resumo".into())
    );
    assert!(publicar(&casa, &origem, &[]).starts_with("nada a publicar (versão 1 no ar)"));
}
