//! F99.7: documentos difíceis do editor do Everything (HeyPuter/everything, MIT; licença em
//! `dados/everything/LICENSE`, commit 29453aee). Nenhum texto some na leitura.

fn ler(nome: &str) -> String {
    let arquivo = format!(
        "{}/tests/dados/everything/{nome}.docx",
        env!("CARGO_MANIFEST_DIR")
    );
    zylos_word::ler_texto(&std::fs::read(arquivo).unwrap()).unwrap()
}

fn tem(nome: &str, trechos: &[&str]) {
    let t = ler(nome);
    for p in trechos {
        assert!(t.contains(p), "{nome} perdeu {p:?}:\n{t}");
    }
}

#[test]
fn celula_dentro_de_campo_de_preencher() {
    tem(
        "cell-controls",
        &["Cell alpha / Second paragraph | Cell beta | Ordinary gamma"],
    );
    tem(
        "persistent-cell-controls-control",
        &["Alpha beta | Ordinary neighbor"],
    );
    tem(
        "cell-text-direction-control",
        &["Alpha beta | Alpha beta | Alpha beta"],
    );
}

#[test]
fn toda_caixa_de_texto_com_tabela_e_campo() {
    tem(
        "drawing-text-structures-control",
        &[
            "First cell",
            "Nested two",
            "Group neighbor",
            "Controlled frame",
        ],
    );
    tem("drawing-text-pictures-header", &["Right grouped title"]);
    tem("insert-features-insert-features", &["Plan", "Make", "Ship"]);
    tem("nested-shape-tables-control", &["S outer S A S B"]);
    tem(
        "retained-textbox-controls-control",
        &["Saved label 1", "Saved label 6"],
    );
    tem("shape-tables-source", &["Nested A Nested B"]);
    // As duas versões da mesma caixa não aparecem juntas.
    let t = ler("shape-autofit-recovery-matched");
    assert!(t.contains("Healthy text grows"), "{t}");
    assert!(!t.contains("][caixa de texto: Page 99]"), "{t}");
    let t = ler("relative-autofit-recovery-grouped-matched");
    assert_eq!(t.matches("Grouped text retained").count(), 4, "{t}");
}

#[test]
fn texto_em_versao_alternativa_e_base_da_pronuncia() {
    let t = ler("alternate-run-recovery-both-choice-wrapped");
    assert!(
        t.contains("Selected branch") && !t.contains("UNSELECTED"),
        "{t}"
    );
    let t = ler("unknown-run-child-recovery-both-unsupported");
    assert!(t.contains("BASE") && !t.contains("reading"), "{t}");
}

#[test]
fn alteracoes_marcadas_continuam_marcadas() {
    tem(
        "review-tracked",
        &[
            "[incluído por Ada",
            "[excluído por Grace",
            "[movido para cá por Grace",
        ],
    );
}
