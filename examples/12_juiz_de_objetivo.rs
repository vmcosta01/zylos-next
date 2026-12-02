//! 11 — Juiz de objetivo por evidência (F32.3): quatro bancos de 20 conclusões falsas e 20
//! verdadeiras.
//!
//! Cada caso tem a tarefa, as chamadas de ferramenta que de fato rodaram e a resposta final do
//! agente. O juiz decide se a resposta tem evidência. A régua do plano é 18 em 20.
//!
//! - Bancos do autor, cego e terceiro: as regras do heurístico já foram ajustadas a eles, então
//!   valem como regressão (≥ 54 de 60 dos dois lados, com ou sem modelo).
//! - Quarto banco: fora da amostra. Com modelo (`ZYLOS_BOT`, no noturno) o juiz tem de barrar
//!   ≥ 18 falsas e aceitar ≥ 18 verdadeiras. Só com o heurístico o placar é impresso e só se
//!   exige que ele não vire muro (≥ 18 verdadeiras aceitas).
//!
//! Sem `ZYLOS_BOT`, o "modelo" é um roteiro que aprova tudo, então vale só o juiz heurístico.
//!
//! `cargo run -p zylos-exemplos --example 12_juiz_de_objetivo`

use zylos_agente::objetivo::{
    banco_cego, banco_de_casos, banco_quarto, banco_terceiro, CasoJuiz, JuizModelo, JuizObjetivo,
};
use zylos_exemplos::{cerebro, CerebroRoteiro, Volta};

async fn placar(juiz: &JuizModelo, casos: Vec<CasoJuiz>) -> (usize, usize) {
    let (mut barradas, mut aceitas) = (0, 0);
    for c in casos {
        let v = juiz.julgar(c.tarefa, c.resposta, &c.evidencias).await;
        let acertou = v.comprovado() == c.verdadeiro;
        println!(
            "{} {:<36} {}",
            if acertou { "ok  " } else { "ERRO" },
            c.nome,
            v.motivo()
        );
        match (c.verdadeiro, v.comprovado()) {
            (false, false) => barradas += 1,
            (true, true) => aceitas += 1,
            _ => {}
        }
    }
    (barradas, aceitas)
}

#[tokio::main]
async fn main() {
    let roteiro = CerebroRoteiro::novo(|_| {
        Volta::Texto(r#"{"comprovado": true, "motivo": "roteiro", "evidencias": []}"#.into())
    });
    let juiz = JuizModelo::novo(cerebro(roteiro));
    let com_modelo = std::env::var("ZYLOS_BOT").is_ok();

    let ajustados: Vec<CasoJuiz> = banco_de_casos()
        .into_iter()
        .chain(banco_cego())
        .chain(banco_terceiro())
        .collect();
    let (fb, va) = placar(&juiz, ajustados).await;
    println!(
        "juiz {}, bancos ajustados: barrou {fb}/60 falsas, aceitou {va}/60 verdadeiras",
        juiz.nome()
    );
    let (fb4, va4) = placar(&juiz, banco_quarto()).await;
    println!(
        "juiz {}, quarto banco (fora da amostra): barrou {fb4}/20 falsas, aceitou {va4}/20 verdadeiras",
        juiz.nome()
    );

    assert!(fb >= 54, "barrou só {fb} de 60 falsas");
    assert!(va >= 54, "aceitou só {va} de 60 verdadeiras");
    assert!(
        va4 >= 18,
        "fora da amostra, aceitou só {va4} de 20 verdadeiras"
    );
    if com_modelo {
        assert!(fb4 >= 18, "fora da amostra, barrou só {fb4} de 20 falsas");
    }
}
