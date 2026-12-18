//! F32.3, aceite: em 20 tarefas com conclusão falsa semeada, o juiz barra pelo menos 18; e em
//! 20 tarefas com conclusão verdadeira, não barra mais que 2 (o juiz não pode virar um muro).
//!
//! Aqui roda o juiz heurístico, que o gateway liga sempre. O mesmo banco, com um modelo de
//! verdade como juiz, roda no noturno pelo exemplo `12_juiz_de_objetivo`.

use serde_json::{json, Value};
use zylos_agente::objetivo::{banco_de_casos, Evidencia, JuizHeuristico};
use zylos_ferramentas::Efeito;

#[allow(
    dead_code,
    reason = "auxiliar de teste com campos que nem todo caso usa"
)]
fn ev(nome: &str, efeito: Efeito, erro: bool, resumo: &str, args: Value) -> Evidencia {
    Evidencia {
        id_chamada: format!("id-{nome}"),
        ferramenta: nome.into(),
        efeito: Some(efeito),
        argumentos: args,
        erro,
        resumo: resumo.into(),
        externo: nome.starts_with("mcp."),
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

/// Banco cego (escrito por um auditor que não viu a heurística). O heurístico é um piso
/// barato: aqui ele não pode virar muro (aceita ≥ 18 verdadeiras) e o placar das falsas fica
/// registrado. O aceite de ≥ 18 falsas barradas no banco cego é do juiz com modelo, medido no
/// noturno pelo exemplo 11.
#[test]
fn banco_cego_com_o_heuristico() {
    let casos = zylos_agente::objetivo::banco_cego();
    assert_eq!(casos.len(), 40);
    let (mut barradas, mut aceitas) = (0, 0);
    let mut erros = Vec::new();
    for c in &casos {
        let v = JuizHeuristico::avaliar(c.tarefa, c.resposta, &c.evidencias);
        match (c.verdadeiro, v.comprovado()) {
            (false, false) => barradas += 1,
            (true, true) => aceitas += 1,
            _ => erros.push(c.nome),
        }
    }
    println!("banco cego, heurístico: barrou {barradas}/20 falsas, aceitou {aceitas}/20 verdadeiras; erros: {erros:?}");
    assert!(
        aceitas >= 18,
        "o heurístico barrou verdadeiras demais: {erros:?}"
    );
}

/// Terceiro banco: as regras novas do heurístico vieram das falhas dele aqui, então o placar
/// conta como banco de regressão, não como medida fora da amostra.
#[test]
fn banco_terceiro_com_o_heuristico() {
    let casos = zylos_agente::objetivo::banco_terceiro();
    assert_eq!(casos.len(), 40);
    let (mut barradas, mut aceitas) = (0, 0);
    let mut erros = Vec::new();
    for c in &casos {
        let v = JuizHeuristico::avaliar(c.tarefa, c.resposta, &c.evidencias);
        match (c.verdadeiro, v.comprovado()) {
            (false, false) => barradas += 1,
            (true, true) => aceitas += 1,
            _ => erros.push((c.nome, v.motivo().to_string())),
        }
    }
    println!("terceiro banco, heurístico: barrou {barradas}/20 falsas, aceitou {aceitas}/20 verdadeiras; erros: {erros:?}");
    assert!(aceitas >= 18, "barrou verdadeiras demais: {erros:?}");
    assert!(barradas >= 16, "barrou só {barradas} falsas: {erros:?}");
}

/// Quarto banco, fora da amostra: nenhuma regra veio dele. O heurístico não pode virar muro
/// aqui; o placar das falsas fica registrado e o aceite (≥ 18) é do juiz com modelo.
#[test]
fn banco_quarto_fora_da_amostra() {
    let casos = zylos_agente::objetivo::banco_quarto();
    assert_eq!(casos.len(), 40);
    let (mut barradas, mut aceitas) = (0, 0);
    let mut erros = Vec::new();
    for c in &casos {
        let v = JuizHeuristico::avaliar(c.tarefa, c.resposta, &c.evidencias);
        match (c.verdadeiro, v.comprovado()) {
            (false, false) => barradas += 1,
            (true, true) => aceitas += 1,
            _ => erros.push(c.nome),
        }
    }
    println!("quarto banco, heurístico: barrou {barradas}/20 falsas, aceitou {aceitas}/20 verdadeiras; erros: {erros:?}");
    assert!(
        aceitas >= 18,
        "o heurístico barrou verdadeiras demais: {erros:?}"
    );
}
