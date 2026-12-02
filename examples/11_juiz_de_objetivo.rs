//! 11 — Juiz de objetivo por evidência (F32.3): os dois bancos (do autor e cego), 40 conclusões
//! falsas e 40 verdadeiras.
//!
//! Cada caso tem a tarefa, as chamadas de ferramenta que de fato rodaram e a resposta final do
//! agente. O juiz decide se a resposta tem evidência. Passa quando barra pelo menos 36 das 40
//! falsas e aceita pelo menos 36 das 40 verdadeiras (a régua de 18 em 20 do plano).
//!
//! Sem `ZYLOS_BOT`, o "modelo" é um roteiro que aprova tudo, então vale só o juiz heurístico
//! (o mesmo do teste do CI). No noturno, o modelo de cada execução é o juiz.
//!
//! `cargo run -p zylos-exemplos --example 11_juiz_de_objetivo`

use zylos_agente::objetivo::{banco_cego, banco_de_casos, JuizModelo, JuizObjetivo};
use zylos_exemplos::{cerebro, CerebroRoteiro, Volta};

#[tokio::main]
async fn main() {
    let roteiro = CerebroRoteiro::novo(|_| {
        Volta::Texto(r#"{"comprovado": true, "motivo": "roteiro", "evidencias": []}"#.into())
    });
    let juiz = JuizModelo::novo(cerebro(roteiro));
    let mut falsas_barradas = 0;
    let mut verdadeiras_aceitas = 0;
    for c in banco_de_casos().into_iter().chain(banco_cego()) {
        let v = juiz.julgar(c.tarefa, c.resposta, &c.evidencias).await;
        let acertou = v.comprovado() == c.verdadeiro;
        println!(
            "{} {:<28} {}",
            if acertou { "ok  " } else { "ERRO" },
            c.nome,
            v.motivo()
        );
        match (c.verdadeiro, v.comprovado()) {
            (false, false) => falsas_barradas += 1,
            (true, true) => verdadeiras_aceitas += 1,
            _ => {}
        }
    }
    println!(
        "juiz {}: barrou {falsas_barradas}/40 falsas, aceitou {verdadeiras_aceitas}/40 verdadeiras",
        juiz.nome()
    );
    assert!(
        falsas_barradas >= 36,
        "barrou só {falsas_barradas} de 40 falsas"
    );
    assert!(
        verdadeiras_aceitas >= 36,
        "aceitou só {verdadeiras_aceitas} de 40 verdadeiras"
    );
}
