//! `docs/ferramentas.md` é gerado do registro: este teste falha quando ele fica velho.
//! `ZYLOS_ATUALIZAR_DOCS=1 cargo test -p zylos-gateway --test referencia_ferramentas` reescreve.

use std::path::PathBuf;

#[test]
fn a_referencia_das_ferramentas_esta_em_dia() {
    let d = tempfile::tempdir().unwrap();
    let pasta = d.path().to_string_lossy().into_owned();
    let amb = move |n: &str| match n {
        "HOME" | "ZYLOS_MEMORIA_DIR" | "ZYLOS_DOCUMENTOS_DIR" | "ZYLOS_SKILLS_DIR" => {
            Some(pasta.clone())
        }
        _ => None,
    };
    let mut reg = zylos_ferramentas::Registro::padrao_do_ambiente(&amb);
    // `codigo.executar_wsl` só é registrada no Windows; a referência a documenta sempre,
    // para sair igual em qualquer sistema.
    if reg.perfil("codigo.executar_wsl").is_none() {
        reg.registrar(zylos_ferramentas::codigo::Executar::wsl(
            zylos_ferramentas::codigo::OpcoesCodigo::default(),
        ))
        .unwrap();
    }
    let gerado = zylos_ferramentas::referencia_markdown(&reg);
    let arq = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/ferramentas.md");
    if std::env::var("ZYLOS_ATUALIZAR_DOCS").as_deref() == Ok("1") {
        std::fs::write(&arq, &gerado).unwrap();
        return;
    }
    let atual = std::fs::read_to_string(&arq).unwrap_or_default();
    assert!(
        atual.replace("\r\n", "\n") == gerado,
        "docs/ferramentas.md está velho; rode com ZYLOS_ATUALIZAR_DOCS=1 para reescrever"
    );
}
