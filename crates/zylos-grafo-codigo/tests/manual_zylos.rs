//! F40.8: o catálogo de comportamentos do zylos não pode apontar para código que sumiu.

use std::path::Path;

use zylos_grafo_codigo::manual::{ler_catalogo, montar};
use zylos_grafo_codigo::{GrafoCodigo, OpcoesGrafo};

#[test]
fn ancoras_do_manual_existem_no_codigo() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let texto = std::fs::read_to_string(raiz.join("docs/manual-zylos/comportamentos.toml"))
        .expect("catálogo");
    let cat = ler_catalogo(&texto).expect("catálogo válido");
    let alvo = raiz.join("crates/zylos-agente/src");
    let g = GrafoCodigo::construir(&alvo, &OpcoesGrafo::default()).expect("grafo");
    let fonte = |a: &str| std::fs::read_to_string(alvo.join(a)).ok();
    let entradas = montar(&g, &cat, &fonte, 1, 25);
    let faltando: Vec<String> = entradas
        .iter()
        .flat_map(|e| e.faltando.iter().map(move |a| format!("{}: {a}", e.id)))
        .collect();
    assert!(
        faltando.is_empty(),
        "âncoras do manual que não existem mais (corrija docs/manual-zylos/comportamentos.toml \
         e regenere com o exemplo manual_do_zylos): {faltando:?}"
    );
    assert!(entradas.iter().all(|e| !e.locais.is_empty()));
}
