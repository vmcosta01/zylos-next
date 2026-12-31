//! F83.3: dez pares de versões com mudanças escondidas entre mudanças inofensivas. Todas têm de
//! aparecer, e nada além delas.

use zylos_word::alertas::{alertas, relatorio};
use zylos_word::comparar::{comparar, trechos, Mudanca};
use zylos_word::edicao::{editar, Assinatura, Pedido};
use zylos_word::pacote::Pacote;
use zylos_word::vista::{linhas, Linha, Versao};

const BASE: &str = include_str!("dados/comparar-base.txt");

fn base() -> Vec<Linha> {
    BASE.lines()
        .filter_map(|l| l.split_once('|'))
        .map(|(n, t)| Linha {
            numero: (!n.is_empty()).then(|| n.to_string()),
            texto: t.to_string(),
        })
        .collect()
}

/// O contrato com as trocas escondidas e, como disfarce, espaços dobrados na linha do objeto.
fn mexido(trocas: &[(&str, &str)]) -> Vec<Linha> {
    let mut novo = base();
    for (de, para) in trocas {
        let linha = novo.iter_mut().find(|l| l.texto.contains(de));
        let linha = linha.unwrap_or_else(|| panic!("{de:?} não está na base"));
        linha.texto = linha.texto.replacen(de, para, 1);
    }
    novo[3].texto = novo[3].texto.replace("de papelão", " de  papelão");
    novo
}

fn achadas(mudancas: &[Mudanca]) -> Vec<(String, String)> {
    let mut saida = Vec::new();
    for m in mudancas {
        match m {
            Mudanca::Alterada(p) => {
                saida.extend(trechos(p).into_iter().map(|t| (t.de, t.para)));
            }
            outra => panic!("mudança que não existe: {outra:?}"),
        }
    }
    saida
}

#[test]
fn acha_todas_as_mudancas_escondidas_de_dez_pares() {
    // Cada mudança: a frase de antes, a de depois e o que tem de aparecer (de, para, alerta).
    type Troca = (
        &'static str,
        &'static str,
        (&'static str, &'static str, &'static str),
    );
    let pares: [&[Troca]; 10] = [
        &[("multa de 2%", "multa de 20%", ("2%", "20%", "número"))],
        &[(
            "30 dias corridos",
            "30 dias úteis",
            ("corridos", "úteis", "prazo"),
        )],
        &[(
            "não podem ceder",
            "podem ceder",
            ("não", "", "negação ou exceção"),
        )],
        &[("R$ 12,50", "R$ 125,0", ("12,50", "125,0", "número"))],
        &[(
            "aviso de 60 dias",
            "aviso de 90 dias",
            ("60", "90", "número"),
        )],
        &[
            (
                "dez dias úteis",
                "doze dias úteis",
                ("dez", "doze", "número"),
            ),
            (
                "domicílio da compradora",
                "domicílio da fornecedora",
                ("compradora", "fornecedora", ""),
            ),
        ],
        &[(
            "e não se renova",
            "e se renova",
            ("não", "", "negação ou exceção"),
        )],
        &[
            (
                "500 (quinhentas)",
                "500 (cinquenta)",
                ("quinhentas", "cinquenta", "número"),
            ),
            (
                "compradora pode recusar",
                "compradora deve recusar",
                ("pode", "deve", "obrigação"),
            ),
        ],
        &[(
            "limitada ao valor",
            "limitada ao dobro do valor",
            ("", "dobro do", "número"),
        )],
        &[
            (
                "uma vez por ano, pelo IPCA",
                "uma vez por mês, pelo IPCA",
                ("ano", "mês", "prazo"),
            ),
            (
                "não responde por atraso",
                "responde por atraso",
                ("não", "", "negação ou exceção"),
            ),
            (
                "juros de 1% ao",
                "juros de 1,5% ao",
                ("1%", "1,5%", "número"),
            ),
        ],
    ];
    for (n, par) in pares.iter().enumerate() {
        let trocas: Vec<(&str, &str)> = par.iter().map(|(a, b, _)| (*a, *b)).collect();
        let mudancas = comparar(&base(), &mexido(&trocas));
        let mut achou = achadas(&mudancas);
        let mut esperado: Vec<(String, String)> = par
            .iter()
            .map(|(_, _, (de, para, _))| (de.to_string(), para.to_string()))
            .collect();
        achou.sort();
        esperado.sort();
        assert_eq!(achou, esperado, "par {n}");
        for (_, _, (de, para, alerta)) in *par {
            let avisos = alertas(de, para);
            let certo = if alerta.is_empty() {
                avisos.is_empty()
            } else {
                avisos.contains(alerta)
            };
            assert!(certo, "par {n}, {de:?} → {para:?}: {avisos:?}");
        }
    }
}

#[test]
fn clausula_nova_tirada_e_mudada_de_lugar() {
    let mut novo = base();
    let foro = novo.pop().unwrap();
    novo.insert(4, foro);
    novo.retain(|l| l.numero.as_deref() != Some("3.3"));
    novo.insert(
        9,
        Linha {
            numero: Some("2.4".to_string()),
            texto: "A fornecedora pode suspender a entrega sem aviso.".to_string(),
        },
    );
    novo[10].numero = Some("2.5".to_string());
    let texto = relatorio(&comparar(&base(), &novo));
    let esperado = "3 mudança(s) de texto, 1 com alerta.\n\
        - ⚠️ [negação ou exceção, obrigação] INCLUÍDA 2.4 A fornecedora pode suspender a entrega sem aviso.\n\
        - Cláusula 6.1 mudou de lugar, com o mesmo texto\n\
        - EXCLUÍDA 3.3 O risco passa à compradora na entrega.";
    assert_eq!(texto.split("\nMudou só").next(), Some(esperado), "{texto}");
}

#[test]
fn contrato_igual_nao_tem_mudanca() {
    assert!(comparar(&base(), &mexido(&[])).is_empty());
    assert_eq!(relatorio(&[]), "0 mudança(s) de texto, 0 com alerta.");
}

/// O caso da vida real: mandamos o arquivo limpo e a outra parte pergunta o que mudou.
#[test]
fn compara_dois_arquivos_do_word() {
    let original: &[u8] = include_bytes!("dados/contrato-marcado.docx");
    let pedidos: Vec<Pedido> = serde_json::from_str(include_str!("dados/pedidos.json")).unwrap();
    let assinatura = Assinatura {
        autor: "Dra. Advogada Exemplo".to_string(),
        data: "2026-12-20T12:00:00Z".to_string(),
    };
    let limpo = editar(original, &pedidos, &assinatura, false)
        .unwrap()
        .limpo;
    let ler = |b: &[u8]| {
        let d = zylos_word::leitura::ler(&Pacote::abrir(b).unwrap()).unwrap();
        linhas(&d, Versao::Aceita)
    };
    let texto = relatorio(&comparar(&ler(original), &ler(&limpo)));
    for trecho in [
        "7 mudança(s) de texto, 4 com alerta.",
        "Cláusula 3.1 mudou: …A multa por atraso é de [\"20%\" → \"5%\"] do valor do contrato.…",
        "EXCLUÍDA (b) software de terceiros.",
        "Cláusula 3.2 mudou: …A multa da cláusula 3.1 [saiu \"não\"] se soma",
        "INCLUÍDA As partes tentam acordo antes.",
    ] {
        assert!(texto.contains(trecho), "falta {trecho:?} em\n{texto}");
    }
}
