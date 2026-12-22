//! F78.9: o banco de escolha das skills do repositório, na CI e sem rede. Os pisos são o que
//! se mediu ao criar o banco; uma skill nova que os derrube precisa de descrição melhor.

use std::path::PathBuf;

use zylos_ferramentas::skills::{descobrir, exemplos_de_escolha, para_escolha};
use zylos_skills::escolha::{medir, parecidas, LIMITE_PARECIDAS};

const PISO_PRIMEIRA: usize = 34;
const PISO_ENTRE_CINCO: usize = 35;

#[test]
fn cada_pedido_acha_a_skill_certa() {
    let raizes = [PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../skills"
    ))];
    let skills = para_escolha(&descobrir(&raizes, None));
    let exemplos = exemplos_de_escolha(&raizes).expect("exemplos-escolha.jsonl");
    for s in &skills {
        assert!(
            exemplos.iter().any(|e| e.certa == s.nome),
            "a skill {} não tem pedido de exemplo",
            s.nome
        );
    }
    for e in &exemplos {
        assert!(
            skills.iter().any(|s| s.nome == e.certa),
            "o exemplo aponta para a skill {}, que não existe",
            e.certa
        );
    }
    let placar = medir(&skills, &exemplos);
    assert!(
        placar.primeira() >= PISO_PRIMEIRA && placar.entre_cinco() >= PISO_ENTRE_CINCO,
        "{}",
        placar.relatorio()
    );
    assert_eq!(parecidas(&skills, LIMITE_PARECIDAS), []);
}
