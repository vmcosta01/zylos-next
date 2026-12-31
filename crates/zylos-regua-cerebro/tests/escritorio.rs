//! As bases fictícias de `evals/` estão inteiras e coerentes.

use std::path::Path;

use zylos_regua_cerebro::base::{Base, TipoPergunta, CONTAGEM};

fn sem_problemas(pasta: &str, contagem: &[(TipoPergunta, usize)]) {
    let evals = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../evals");
    let base = Base::carregar(evals.join(pasta)).expect("a base carrega");
    let mut problemas = base.validar();
    problemas.extend(base.validar_contagem(contagem));
    let lista: Vec<String> = problemas
        .iter()
        .map(|p| format!("{}: {}", p.codigo, p.detalhe))
        .collect();
    assert!(lista.is_empty(), "\n{}", lista.join("\n"));
}

#[test]
fn escritorio_ficticio_sem_problemas() {
    sem_problemas("cerebro", &CONTAGEM);
}

/// Perguntas que não serviram para acertar o aviso de registros que se contradizem (F89.5).
#[test]
fn base_de_conflitos_sem_problemas() {
    sem_problemas(
        "cerebro-conflitos",
        &[(TipoPergunta::Conflito, 8), (TipoPergunta::Mudou, 8)],
    );
}
