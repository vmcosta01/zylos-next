//! O escritório fictício de `evals/cerebro/` está inteiro e coerente.

use std::path::Path;

use zylos_regua_cerebro::base::{Base, CONTAGEM};

#[test]
fn escritorio_ficticio_sem_problemas() {
    let base = Base::carregar(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../evals/cerebro"))
        .expect("evals/cerebro carrega");
    let mut problemas = base.validar();
    problemas.extend(base.validar_contagem(&CONTAGEM));
    let lista: Vec<String> = problemas
        .iter()
        .map(|p| format!("{}: {}", p.codigo, p.detalhe))
        .collect();
    assert!(lista.is_empty(), "\n{}", lista.join("\n"));
}
