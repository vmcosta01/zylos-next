//! Aceite da F85.9: contas em centavos escritas à mão, nenhuma hora cobrada duas vezes e fatura
//! fechada que só muda com registro. Clientes e valores inventados.

use chrono::NaiveDate;
use zylos_juridico::honorarios::{
    pedido_nfse, DadosNota, Livro, NovoContrato, Periodicidade, Situacao, TipoItem,
};

const EU: &str = "advogada de teste";

fn dia(d: u32, m: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, m, d).unwrap()
}

fn contrato() -> NovoContrato {
    NovoContrato {
        titulo: "Cobrança de aluguel".into(),
        cliente: "Loja Fictícia Ltda".into(),
        processo: None,
        fixo_centavos: None,
        fixo_periodicidade: Periodicidade::Unico,
        hora_centavos: None,
        exito_centesimos: None,
        inicio: dia(1, 10),
        regras: Default::default(),
    }
}

fn por_hora(centavos: i64) -> NovoContrato {
    NovoContrato {
        hora_centavos: Some(centavos),
        ..contrato()
    }
}

/// Fecha o que houver no período e devolve o número.
fn fechar(l: &mut Livro, c: i64, de: NaiveDate, ate: NaiveDate) -> i64 {
    let p = l.previa(c, de, ate).unwrap().impressao().unwrap();
    l.fechar(EU, c, de, ate, dia(31, 12), &p).unwrap()
}

#[test]
fn contas_batem_com_o_valor_escrito_a_mao() {
    // (minutos, centavos por hora, esperado)
    for (minutos, hora, esperado) in [
        (60, 30_000, 30_000), // hora inteira
        (120, 25_050, 50_100),
        (90, 30_000, 45_000), // fracionada
        (50, 20_000, 16_667), // 166,666… sobe
        (20, 10_000, 3_333),  // 33,333… desce
        (1, 30, 1),           // meio centavo sobe
    ] {
        let mut l = Livro::em_memoria().unwrap();
        let c = l.criar_contrato(EU, &por_hora(hora)).unwrap();
        l.anotar_horas(EU, c, dia(5, 10), minutos, "Reunião", dia(6, 10))
            .unwrap();
        let p = l.previa(c, dia(1, 10), dia(31, 10)).unwrap();
        assert_eq!(p.total_centavos, esperado, "{minutos} min a {hora}");
    }
    // (base, percentual em centésimos, esperado)
    for (base, pct, esperado) in [
        (100_000, 2_000, 20_000),  // 20% de R$ 1.000,00
        (100_003, 2_000, 20_001),  // 200,006 sobe
        (4, 1_250, 1),             // 0,5 centavo sobe
        (999_999, 3_333, 333_300), // 3.332,9966… sobe
    ] {
        let mut l = Livro::em_memoria().unwrap();
        let c = l
            .criar_contrato(
                EU,
                &NovoContrato {
                    exito_centesimos: Some(pct),
                    ..contrato()
                },
            )
            .unwrap();
        l.anotar_exito(EU, c, dia(5, 10), base, "Acordo recebido", dia(5, 10))
            .unwrap();
        let p = l.previa(c, dia(1, 10), dia(31, 10)).unwrap();
        assert_eq!(p.total_centavos, esperado, "{pct} de {base}");
    }
}

#[test]
fn fixo_mais_hora_mais_exito_na_mesma_fatura() {
    let mut l = Livro::em_memoria().unwrap();
    let c = l
        .criar_contrato(
            EU,
            &NovoContrato {
                fixo_centavos: Some(150_000),
                hora_centavos: Some(30_000),
                exito_centesimos: Some(1_000),
                ..contrato()
            },
        )
        .unwrap();
    // Duas horas fracionadas: cada uma arredonda sozinha, e a soma é a das linhas.
    for minutos in [50, 50] {
        l.anotar_horas(EU, c, dia(7, 10), minutos, "Petição", dia(7, 10))
            .unwrap();
    }
    l.anotar_exito(EU, c, dia(9, 10), 500_000, "Acordo", dia(9, 10))
        .unwrap();
    let p = l.previa(c, dia(1, 10), dia(31, 10)).unwrap();
    let tipos: Vec<TipoItem> = p.itens.iter().map(|i| i.tipo).collect();
    assert_eq!(
        tipos,
        [
            TipoItem::Hora,
            TipoItem::Hora,
            TipoItem::Fixo,
            TipoItem::Exito
        ]
    );
    // 250,00 + 250,00 + 1.500,00 + 500,00
    assert_eq!(p.total_centavos, 250_000);
    let n = fechar(&mut l, c, dia(1, 10), dia(31, 10));
    assert_eq!(l.fatura(n, dia(1, 11)).unwrap().total_centavos, 250_000);
}

#[test]
fn a_mesma_hora_nunca_e_cobrada_duas_vezes() {
    let mut l = Livro::em_memoria().unwrap();
    let c = l.criar_contrato(EU, &por_hora(30_000)).unwrap();
    let h = l
        .anotar_horas(EU, c, dia(5, 10), 60, "Audiência", dia(5, 10))
        .unwrap();
    let primeira = l.previa(c, dia(1, 10), dia(31, 10)).unwrap();
    let n = fechar(&mut l, c, dia(1, 10), dia(31, 10));
    assert_eq!(l.horas(c).unwrap()[0].fatura, Some(n));
    // Outro período que inclui o mesmo dia não a traz de novo, nem com a prévia antiga na mão.
    assert!(l
        .previa(c, dia(5, 10), dia(5, 10))
        .unwrap()
        .itens
        .is_empty());
    let e = l.fechar(
        EU,
        c,
        dia(1, 10),
        dia(31, 10),
        dia(31, 12),
        &primeira.impressao().unwrap(),
    );
    assert!(e.is_err());
    assert!(l.apagar_horas(EU, h, "engano").is_err());
    // Cancelada, a hora volta; a fatura nova tem outro número.
    l.cancelar(EU, n, "valor combinado mudou").unwrap();
    assert_eq!(l.horas(c).unwrap()[0].fatura, None);
    let n2 = fechar(&mut l, c, dia(1, 10), dia(31, 10));
    assert_ne!(n, n2);
}

#[test]
fn fixo_mensal_cobra_cada_mes_uma_vez() {
    let mut l = Livro::em_memoria().unwrap();
    let c = l
        .criar_contrato(
            EU,
            &NovoContrato {
                fixo_centavos: Some(100_000),
                fixo_periodicidade: Periodicidade::Mensal,
                inicio: dia(15, 10),
                ..contrato()
            },
        )
        .unwrap();
    // Setembro é antes do contrato.
    let p = l.previa(c, dia(1, 9), dia(30, 11)).unwrap();
    let chaves: Vec<&str> = p.itens.iter().map(|i| i.chave.as_str()).collect();
    assert_eq!(
        chaves,
        [format!("fixo:{c}:2026-10"), format!("fixo:{c}:2026-11")]
    );
    fechar(&mut l, c, dia(1, 9), dia(30, 11));
    l.encerrar_contrato(EU, c, dia(10, 12)).unwrap();
    let p = l.previa(c, dia(1, 11), dia(31, 12)).unwrap();
    assert_eq!(p.itens.len(), 1);
    assert_eq!(p.itens[0].chave, format!("fixo:{c}:2026-12"));
}

#[test]
fn o_valor_da_hora_fica_o_do_dia_em_que_foi_anotada_e_a_previa_velha_nao_fecha() {
    let mut l = Livro::em_memoria().unwrap();
    let c = l.criar_contrato(EU, &por_hora(30_000)).unwrap();
    l.anotar_horas(EU, c, dia(5, 10), 60, "Reunião", dia(5, 10))
        .unwrap();
    let vista = l.previa(c, dia(1, 10), dia(31, 10)).unwrap();
    l.anotar_horas(EU, c, dia(6, 10), 60, "Outra", dia(6, 10))
        .unwrap();
    let e = l
        .fechar(
            EU,
            c,
            dia(1, 10),
            dia(31, 10),
            dia(31, 12),
            &vista.impressao().unwrap(),
        )
        .unwrap_err();
    assert!(e.to_string().to_lowercase().contains("prévia"), "{e}");
}

#[test]
fn pagamento_muda_a_situacao_e_nao_passa_do_total() {
    let mut l = Livro::em_memoria().unwrap();
    let c = l.criar_contrato(EU, &por_hora(30_000)).unwrap();
    l.anotar_horas(EU, c, dia(5, 10), 60, "Reunião", dia(5, 10))
        .unwrap();
    let n = fechar(&mut l, c, dia(1, 10), dia(31, 10));
    let situacao = |l: &Livro, hoje| l.fatura(n, hoje).unwrap().situacao;
    assert_eq!(situacao(&l, dia(31, 12)), Situacao::EmAberto);
    let amanha = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
    assert_eq!(situacao(&l, amanha), Situacao::Vencida);
    let p = l.pagar(EU, n, dia(10, 11), 10_000).unwrap();
    assert_eq!(situacao(&l, dia(31, 12)), Situacao::Parcial);
    assert!(l.pagar(EU, n, dia(11, 11), 20_001).is_err());
    assert!(l.cancelar(EU, n, "engano").is_err());
    l.pagar(EU, n, dia(11, 11), 20_000).unwrap();
    assert_eq!(situacao(&l, amanha), Situacao::Paga);
    l.estornar(EU, p, "cheque devolvido").unwrap();
    assert!(l.estornar(EU, p, "de novo").is_err());
    assert_eq!(l.fatura(n, amanha).unwrap().pago_centavos, 20_000);
}

#[test]
fn fatura_fechada_nao_muda_sem_registro() {
    let d = tempfile::tempdir().unwrap();
    let arquivo = d.path().join("honorarios.db");
    let mut l = Livro::abrir(&arquivo).unwrap();
    let c = l.criar_contrato(EU, &por_hora(30_000)).unwrap();
    l.anotar_horas(EU, c, dia(5, 10), 60, "Reunião", dia(5, 10))
        .unwrap();
    let n = fechar(&mut l, c, dia(1, 10), dia(31, 10));
    l.pagar(EU, n, dia(6, 11), 100).unwrap();
    // Nem quem abre o banco por fora muda: os gatilhos barram.
    let fora = rusqlite::Connection::open(&arquivo).unwrap();
    let tabela = |nome: &str| -> Vec<String> {
        let mut q = fora
            .prepare(&format!("SELECT name FROM pragma_table_info('{nome}')"))
            .unwrap();
        let v = q.query_map([], |r| r.get(0)).unwrap();
        v.map(Result::unwrap).collect()
    };
    for t in ["faturas", "fatura_itens", "registro", "horas"] {
        assert!(!tabela(t).is_empty(), "falta a tabela {t}");
        for coluna in tabela(t) {
            // O que muda de propósito, sempre com registro: o cancelamento e a nota.
            if t == "faturas" && ["nota_fiscal", "motivo_cancelamento"].contains(&&*coluna) {
                continue;
            }
            if t == "fatura_itens" && coluna == "viva" {
                continue;
            }
            let r = fora.execute(&format!("UPDATE {t} SET {coluna} = '999'"), []);
            assert!(r.is_err(), "{t}.{coluna} mudou sem registro");
        }
        assert!(
            fora.execute(&format!("DELETE FROM {t}"), []).is_err(),
            "{t} apagou"
        );
    }
    assert!(fora.execute("DELETE FROM pagamentos", []).is_err());
    assert!(fora
        .execute("UPDATE pagamentos SET centavos = 1", [])
        .is_err());
    // O caminho certo deixa rastro: quem, o quê e por quê.
    let antes = l.registro().unwrap().len();
    l.anotar_nota(EU, n, "nota 77").unwrap();
    assert!(l.cancelar(EU, n, "erro").is_err(), "tem nota e pagamento");
    let r = l.registro().unwrap();
    assert_eq!(r.len(), antes + 1, "a recusa não deixa registro falso");
    assert!(r.iter().all(|x| x.quem == EU && !x.quando.is_empty()));
}

#[test]
fn a_nota_leva_o_total_e_nao_leva_o_cliente_no_texto() {
    let mut l = Livro::em_memoria().unwrap();
    let c = l.criar_contrato(EU, &por_hora(30_000)).unwrap();
    l.anotar_horas(EU, c, dia(5, 10), 90, "Reunião", dia(5, 10))
        .unwrap();
    let n = fechar(&mut l, c, dia(1, 10), dia(31, 10));
    let dados = DadosNota {
        serie: "1".into(),
        numero: 7,
        competencia: dia(31, 10),
        codigo_servico: "171401".into(),
        tomador: None,
        nbs: None,
    };
    let p = pedido_nfse(&l.fatura(n, dia(1, 11)).unwrap(), &dados).unwrap();
    assert_eq!((p.valor_centavos, p.numero), (45_000, 7));
    assert!(!p.descricao.contains("Fictícia"), "{}", p.descricao);
    l.anotar_nota(EU, n, "nota 7").unwrap();
    assert!(pedido_nfse(&l.fatura(n, dia(1, 11)).unwrap(), &dados).is_err());
}

#[test]
fn entradas_erradas_sao_recusadas() {
    let mut l = Livro::em_memoria().unwrap();
    assert!(l.criar_contrato(EU, &contrato()).is_err(), "sem preço");
    assert!(l.criar_contrato(" ", &por_hora(1)).is_err(), "sem autor");
    let c = l.criar_contrato(EU, &por_hora(30_000)).unwrap();
    for (d, minutos, descricao) in [
        (dia(5, 10), 0, "x"),
        (dia(5, 10), 1_441, "x"),
        (dia(5, 10), 60, " "),
        (dia(7, 10), 60, "futuro"),
        (dia(30, 9), 60, "antes do contrato"),
    ] {
        assert!(l
            .anotar_horas(EU, c, d, minutos, descricao, dia(6, 10))
            .is_err());
    }
    // Duas anotações que juntas passam do dia.
    l.anotar_horas(EU, c, dia(6, 10), 1_000, "x", dia(6, 10))
        .unwrap();
    assert!(l
        .anotar_horas(EU, c, dia(6, 10), 441, "x", dia(6, 10))
        .is_err());
    l.apagar_horas(EU, 1, "teste").unwrap();
    assert!(l
        .anotar_exito(EU, c, dia(5, 10), 100, "sem êxito", dia(6, 10))
        .is_err());
    assert!(l.previa(c, dia(2, 10), dia(1, 10)).is_err());
    let vazia = l.previa(c, dia(1, 10), dia(31, 10)).unwrap();
    let i = vazia.impressao().unwrap();
    assert!(l
        .fechar(EU, c, dia(1, 10), dia(31, 10), dia(31, 12), &i)
        .is_err());
    assert!(l.previa(99, dia(1, 10), dia(31, 10)).is_err());
}
