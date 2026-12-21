//! Testes de integração do núcleo do decisor.

use std::collections::HashSet;

use zylos_decisor::{Caso, Distribuicao, ErroDecisor, Modo, Opcao, Ponto};

fn opcao(id: &str) -> Opcao {
    Opcao {
        id: id.to_string(),
        descricao: format!("descriçãode {id}"),
    }
}

fn caso_valido() -> Caso {
    Caso {
        id: "caso-1".to_string(),
        ponto: Ponto::Roteador,
        estado: "estado curto".to_string(),
        opcoes: vec![opcao("a"), opcao("b")],
    }
}

#[test]
fn normaliza_para_somar_um() {
    let resultado = Distribuicao::nova(
        vec![("a".to_string(), 2.0), ("b".to_string(), 1.0)],
        &[opcao("a"), opcao("b")],
    );
    let distribuicao = resultado.expect("deve normalizar");
    assert!((distribuicao.prob("a") - 2.0 / 3.0).abs() < 1e-12);
    assert!((distribuicao.prob("b") - 1.0 / 3.0).abs() < 1e-12);
    let soma: f64 = distribuicao.pares().iter().map(|(_, p)| *p).sum();
    assert!((soma - 1.0).abs() < 1e-12);
}

#[test]
fn rejeita_id_desconhecido() {
    let erro = Distribuicao::nova(vec![("x".to_string(), 1.0)], &[opcao("a"), opcao("b")])
        .expect_err("id desconhecido deve falhar");
    assert!(matches!(erro, ErroDecisor::RespostaInvalida(_)));
}

#[test]
fn rejeita_nan() {
    let erro = Distribuicao::nova(vec![("a".to_string(), f64::NAN)], &[opcao("a"), opcao("b")])
        .expect_err("NaN deve falhar");
    assert!(matches!(erro, ErroDecisor::RespostaInvalida(_)));
}

#[test]
fn rejeita_infinito() {
    let erro = Distribuicao::nova(
        vec![("a".to_string(), f64::INFINITY)],
        &[opcao("a"), opcao("b")],
    )
    .expect_err("infinito deve falhar");
    assert!(matches!(erro, ErroDecisor::RespostaInvalida(_)));
}

#[test]
fn rejeita_negativo() {
    let erro = Distribuicao::nova(vec![("a".to_string(), -0.5)], &[opcao("a"), opcao("b")])
        .expect_err("negativo deve falhar");
    assert!(matches!(erro, ErroDecisor::RespostaInvalida(_)));
}

#[test]
fn rejeita_soma_zero() {
    let erro = Distribuicao::nova(
        vec![("a".to_string(), 0.0), ("b".to_string(), 0.0)],
        &[opcao("a"), opcao("b")],
    )
    .expect_err("soma zero deve falhar");
    assert!(matches!(erro, ErroDecisor::RespostaInvalida(_)));
}

#[test]
fn opcao_ausente_vale_zero() {
    let distribuicao = Distribuicao::nova(vec![("a".to_string(), 1.0)], &[opcao("a"), opcao("b")])
        .expect("deve aceitar opção ausente");
    assert_eq!(distribuicao.prob("b"), 0.0);
    assert_eq!(distribuicao.prob("a"), 1.0);
}

#[test]
fn empate_fica_com_a_primeira() {
    let distribuicao = Distribuicao::nova(
        vec![("a".to_string(), 1.0), ("b".to_string(), 1.0)],
        &[opcao("a"), opcao("b")],
    )
    .expect("empate deve normalizar");
    assert_eq!(distribuicao.escolha(), "a");
}

#[test]
fn validar_menos_de_duas_opcoes() {
    let mut caso = caso_valido();
    caso.opcoes = vec![opcao("a")];
    assert!(matches!(caso.validar(), Err(ErroDecisor::CasoInvalido(_))));
}

#[test]
fn validar_id_vazio() {
    let mut caso = caso_valido();
    caso.opcoes[0].id = String::new();
    assert!(matches!(caso.validar(), Err(ErroDecisor::CasoInvalido(_))));
}

#[test]
fn validar_id_repetido() {
    let mut caso = caso_valido();
    caso.opcoes[1].id = "a".to_string();
    assert!(matches!(caso.validar(), Err(ErroDecisor::CasoInvalido(_))));
}

#[test]
fn validar_estado_longo_demais() {
    let mut caso = caso_valido();
    caso.estado = "x".repeat(zylos_decisor::LIMITE_ESTADO + 1);
    assert!(matches!(caso.validar(), Err(ErroDecisor::CasoInvalido(_))));
}

#[test]
fn validar_caso_ok() {
    assert!(caso_valido().validar().is_ok());
}

#[test]
fn pode_mandar_seis_pontos() {
    assert!(Ponto::Roteador.pode_mandar());
    assert!(!Ponto::Juiz.pode_mandar());
    assert!(!Ponto::Injecao.pode_mandar());
    assert!(Ponto::TriagemMensagens.pode_mandar());
    assert!(Ponto::TriagemPrs.pode_mandar());
    assert!(!Ponto::RiscoComando.pode_mandar());
}

#[test]
fn modo_de_texto() {
    assert_eq!(Modo::de_texto("desligado"), Some(Modo::Desligado));
    assert_eq!(Modo::de_texto("off"), Some(Modo::Desligado));
    assert_eq!(Modo::de_texto("0"), Some(Modo::Desligado));
    assert_eq!(Modo::de_texto("sombra"), Some(Modo::Sombra));
    assert_eq!(Modo::de_texto("SOMBRA"), Some(Modo::Sombra));
    assert_eq!(Modo::de_texto("Desligado"), Some(Modo::Desligado));
    assert_eq!(Modo::de_texto("manda"), None);
    assert_eq!(Modo::de_texto(""), None);
}

#[test]
fn modo_default_e_desligado() {
    assert_eq!(Modo::default(), Modo::Desligado);
}

#[test]
fn rotulo_e_serde_snake_case() {
    let mut vistos = HashSet::new();
    for ponto in [
        Ponto::Roteador,
        Ponto::Juiz,
        Ponto::Injecao,
        Ponto::TriagemMensagens,
        Ponto::TriagemPrs,
        Ponto::RiscoComando,
    ] {
        assert!(!ponto.rotulo().is_empty());
        assert!(vistos.insert(ponto.rotulo()));
    }
    let texto = serde_json::to_string(&Ponto::TriagemMensagens).expect("serializa");
    assert_eq!(texto, "\"triagem_mensagens\"");
    let de_volta: Ponto = serde_json::from_str("\"triagem_prs\"").expect("desserializa");
    assert_eq!(de_volta, Ponto::TriagemPrs);
}

#[test]
fn rejeita_id_repetido_nos_pares() {
    let erro = Distribuicao::nova(
        vec![("a".to_string(), 1.0), ("a".to_string(), 1.0)],
        &[opcao("a"), opcao("b")],
    )
    .expect_err("id repetido deve falhar");
    assert!(matches!(erro, ErroDecisor::RespostaInvalida(_)));
}
