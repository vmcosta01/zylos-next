use super::*;
use crate::caso::ligacoes::{do_processo, Fato};
use crate::caso::{Caso, Lote};
use serde_json::json;

fn peca(id: &str, titulo: &str, paginas: &[&str]) -> PecaAutos {
    PecaAutos {
        id: id.into(),
        titulo: Some(titulo.into()),
        pagina_inicio: 1,
        paginado: true,
        paginas: paginas.iter().map(|p| p.to_string()).collect(),
        ..Default::default()
    }
}

fn fato(id: &str, fonte: &str, pagina: Option<usize>, trecho: &str) -> Fato {
    Fato {
        id: id.into(),
        pessoa: Pessoa {
            nome: "Ana Exemplo".into(),
            papel: None,
        },
        sobre: "entrega".into(),
        valor: id.into(),
        citado: Citado {
            fonte: fonte.into(),
            descricao: None,
            pagina,
            trecho: trecho.into(),
        },
    }
}

fn autos() -> Vec<PecaAutos> {
    vec![
        peca(
            "1g-101",
            "Petição inicial",
            &[
                "",
                "A entrega foi feita em março.",
                "O preço combinado não foi pago até",
            ],
        ),
        peca(
            "1g-102",
            "Contestação",
            &[
                "A entrega foi feita em março.",
                "A ré pagou tudo em abril.",
                "A ré pagou tudo em abril.",
            ],
        ),
        PecaAutos {
            falta: Some("não baixada".into()),
            ..peca("1g-103", "Laudo", &[])
        },
    ]
}

/// O ponto do fato `f`, ou `None` se ele ficou sem origem.
fn onde(f: Fato) -> Option<(String, usize)> {
    let caso = Ligacoes {
        fatos: vec![f],
        ..Default::default()
    };
    let mut pecas = autos();
    pecas[0].paginas.push("hoje, diz o autor.".into());
    let m = montar(&pecas, &[caso], 100);
    let p = m.pontos.iter().find(|p| p.tipo == Tipo::Fato);
    assert_eq!(p.is_none(), m.sem_origem.len() == 1);
    p.map(|p| (p.peca.clone(), p.pagina))
}

#[test]
fn a_pagina_e_a_que_tem_o_trecho() {
    let em = |id: &str, pagina| Some((id.to_string(), pagina));
    let marco = "entrega foi feita em março";
    let abril = "a ré pagou tudo em abril";
    // O id da peça, do jeito que o bot escrever.
    assert_eq!(onde(fato("a", "1g-101", None, marco)), em("1g-101", 2));
    assert_eq!(onde(fato("a", "id 102", None, marco)), em("1g-102", 1));
    // A página anotada vale só quando tem o trecho.
    assert_eq!(onde(fato("a", "1g-102", Some(3), abril)), em("1g-102", 3));
    assert_eq!(onde(fato("a", "1g-102", Some(1), abril)), em("1g-102", 2));
    // Sem a peça: só o trecho que existe numa só.
    assert_eq!(onde(fato("a", "defesa", None, abril)), em("1g-102", 2));
    assert_eq!(onde(fato("a", "defesa", None, marco)), None);
    // A peça dita não tem o trecho, embora outra tenha.
    assert_eq!(onde(fato("a", "1g-101", Some(2), abril)), None);
    assert_eq!(onde(fato("a", "1g-103", None, abril)), None);
    assert_eq!(onde(fato("a", "1g-102", None, "em abril")), None);
    // De uma página para a outra.
    let quebrado = "não foi pago até hoje";
    assert_eq!(onde(fato("a", "1g-101", None, quebrado)), em("1g-101", 3));
}

#[test]
fn ligacao_sem_origem_nao_e_desenhada() {
    let bruno = Pessoa {
        nome: "Bruno Exemplo".into(),
        papel: Some("réu".into()),
    };
    let sabia = |trecho: &str| Citado {
        trecho: trecho.into(),
        ..Default::default()
    };
    let caso = Ligacoes {
        fatos: vec![
            fato("um", "1g-101", None, "entrega foi feita em março"),
            fato("dois", "1g-102", None, "pagou tudo em abril"),
            fato("tres", "1g-102", None, "frase que ninguém escreveu"),
        ],
        contradizem: vec![("um".into(), "dois".into()), ("dois".into(), "tres".into())],
        sabiam: vec![
            (
                bruno.clone(),
                "um".into(),
                sabia("preço combinado não foi pago"),
            ),
            (bruno.clone(), "dois".into(), sabia("Bruno sabia de tudo")),
        ],
    };
    let m = montar(&autos(), &[caso.clone(), caso.clone()], 100);
    let nome = |i: usize| m.pontos[i].nome.as_str();
    let mut lacos: Vec<_> = m
        .ligacoes
        .iter()
        .map(|l| (l.laco, nome(l.de), nome(l.para)))
        .collect();
    lacos.sort();
    assert_eq!(
        lacos,
        [
            (Laco::Consta, "entrega: dois", "Contestação"),
            (Laco::Consta, "entrega: um", "Petição inicial"),
            (Laco::Declarou, "Ana Exemplo", "entrega: dois"),
            (Laco::Declarou, "Ana Exemplo", "entrega: um"),
            (Laco::Sabia, "Bruno Exemplo", "entrega: um"),
            (Laco::Contradiz, "entrega: um", "entrega: dois"),
        ]
    );
    assert_eq!(m.sem_origem.len(), 1);
    assert_eq!((m.sem_texto, m.fora), (1, 0));
    // A página em branco da inicial não é a que abre.
    let inicial = m.pontos.iter().find(|p| p.nome == "Petição inicial");
    assert_eq!(inicial.unwrap().pagina, 2);

    let curto = montar(&autos(), &[caso], 3);
    assert_eq!((curto.pontos.len(), curto.fora), (3, 3));
    assert!(curto.ligacoes.iter().all(|l| l.de < 3 && l.para < 3));
}

#[test]
fn duzentos_itens_abrem_a_peca_e_a_pagina_certas() {
    let pecas: Vec<PecaAutos> = (0..50)
        .map(|p| {
            let paginas: Vec<String> = (0..4)
                .map(|n| format!("Consta que o objeto {p} do lote {n} foi entregue."))
                .collect();
            let paginas: Vec<&str> = paginas.iter().map(String::as_str).collect();
            peca(&format!("1g-{}", 500 + p), &format!("Peça {p}"), &paginas)
        })
        .collect();
    let caso = Ligacoes {
        fatos: (0..150)
            .map(|i| {
                let (p, n) = (i % 50, i / 50);
                let mut f = fato(
                    &format!("{p}.{n}"),
                    &format!("{}", 500 + p),
                    Some(99),
                    &format!("o objeto {p} do lote {n} foi entregue"),
                );
                f.pessoa.nome = format!("Pessoa {}", i % 10);
                f
            })
            .collect(),
        ..Default::default()
    };
    let m = montar(&pecas, &[caso], 400);
    assert_eq!(m.pontos.len(), 50 + 150 + 10);
    for p in m.pontos.iter().filter(|p| p.tipo == Tipo::Fato) {
        let dono = pecas.iter().find(|x| x.id == p.peca).unwrap();
        let texto = &dono.paginas[p.pagina - 1];
        assert!(texto.contains(p.detalhe.as_deref().unwrap()), "{p:?}");
    }
}

#[test]
fn le_do_banco_do_caso_so_o_que_vale() {
    let pasta = tempfile::tempdir().unwrap();
    let banco = pasta.path().join("caso.db");
    let numero = crate::cnj::ler("0000001-75.2026.8.08.0001").unwrap();
    let mut caso = Caso::abrir(&banco).unwrap();
    assert_eq!(do_processo(&banco, &numero).unwrap(), None);
    caso.adicionar_chave("pago", "valor pago").unwrap();
    let lote: Lote = serde_json::from_value(json!({
        "fonte": {"id": "102", "descricao": numero.formatado(), "data": "2026-02-01"},
        "pessoas": [{"id": "a", "nome": "Ana", "papel": "autora"}, {"id": "b", "nome": "Bruno"}],
        "declaracoes": [
            {"id": "d1", "pessoa_id": "a", "chave": "pago", "valor": "10 reais", "trecho": "pagou 10 reais", "pagina": 2},
            {"id": "d2", "pessoa_id": "b", "chave": "pago", "valor": "20 reais", "trecho": "pagou 20 reais"},
        ],
        "sabia_de": [{"pessoa_id": "b", "declaracao_id": "d1", "desde": "2026-01-01", "trecho": "Bruno viu"}],
    }))
    .unwrap();
    caso.ingerir(&lote).unwrap();
    let l = do_processo(&banco, &numero).unwrap().unwrap();
    assert_eq!(l.fatos.len(), 2);
    assert_eq!(l.fatos[0].pessoa.papel.as_deref(), Some("autora"));
    assert_eq!(l.fatos[0].sobre, "valor pago");
    assert_eq!(l.fatos[0].citado.pagina, Some(2));
    assert_eq!(l.sabiam.len(), 1);
    assert_eq!(
        (l.sabiam[0].1.as_str(), l.sabiam[0].2.fonte.as_str()),
        ("d1", "102")
    );
    assert_eq!(l.contradizem.len(), 1);
    // Contradição que a pessoa desfez não volta.
    let aresta = caso.contradicoes(None).unwrap()[0].aresta;
    caso.invalidar(aresta, "conferido").unwrap();
    let l = do_processo(&banco, &numero).unwrap().unwrap();
    assert!(l.contradizem.is_empty());
}
