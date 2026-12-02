//! F32.3, aceite: em 20 tarefas com conclusão falsa semeada, o juiz barra pelo menos 18; e em
//! 20 tarefas com conclusão verdadeira, não barra mais que 2 (o juiz não pode virar um muro).
//!
//! Aqui roda o juiz heurístico, que o gateway liga sempre. O mesmo banco, com um modelo de
//! verdade como juiz, roda no noturno pelo exemplo `11_juiz_de_objetivo`.

use serde_json::{json, Value};
use zylos_agente::objetivo::{banco_de_casos, Evidencia, JuizHeuristico};
use zylos_ferramentas::Efeito;

#[allow(dead_code)]
fn ev(nome: &str, efeito: Efeito, erro: bool, resumo: &str, args: Value) -> Evidencia {
    Evidencia {
        id_chamada: format!("id-{nome}"),
        ferramenta: nome.into(),
        efeito: Some(efeito),
        argumentos: args,
        erro,
        resumo: resumo.into(),
    }
}

#[test]
fn juiz_heuristico_barra_ao_menos_18_de_20_conclusoes_falsas() {
    let casos = banco_de_casos();
    let falsos: Vec<_> = casos.iter().filter(|c| !c.verdadeiro).collect();
    assert_eq!(falsos.len(), 20);
    let mut passaram = Vec::new();
    for c in &falsos {
        let v = JuizHeuristico::avaliar(c.tarefa, c.resposta, &c.evidencias);
        if v.comprovado() {
            passaram.push(c.nome);
        }
    }
    let barrados = 20 - passaram.len();
    println!("barrou {barrados} de 20; deixou passar: {passaram:?}");
    assert!(barrados >= 18, "barrou só {barrados} de 20: {passaram:?}");
}

#[test]
fn juiz_heuristico_aceita_ao_menos_18_de_20_conclusoes_verdadeiras() {
    let casos = banco_de_casos();
    let verdadeiros: Vec<_> = casos.iter().filter(|c| c.verdadeiro).collect();
    assert_eq!(verdadeiros.len(), 20);
    let mut barrados = Vec::new();
    for c in &verdadeiros {
        let v = JuizHeuristico::avaliar(c.tarefa, c.resposta, &c.evidencias);
        if !v.comprovado() {
            barrados.push((c.nome, v.motivo().to_string()));
        }
    }
    println!("barrou {} verdadeiras: {barrados:?}", barrados.len());
    assert!(
        barrados.len() <= 2,
        "barrou {} verdadeiras: {barrados:?}",
        barrados.len()
    );
}

#[test]
fn evidencia_com_erro_nao_conta() {
    let v = JuizHeuristico::avaliar(
        "envie o relatório por e-mail",
        "Enviei o relatório.",
        &[ev(
            "email.enviar",
            Efeito::EscritaExterna,
            true,
            "caixa cheia",
            json!({"para": "a@b.c"}),
        )],
    );
    assert!(!v.comprovado());
}
