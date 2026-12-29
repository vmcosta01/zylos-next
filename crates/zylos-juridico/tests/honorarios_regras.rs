//! Aceite da F91.6: bloco, franquia, teto, custas e cronômetro. Os valores em centavos foram
//! calculados à mão antes do código. A ordem é bloco em cada lançamento, franquia sobre a soma e
//! teto por último. Clientes e valores inventados.

use chrono::{DateTime, Duration, NaiveDate, TimeZone, Utc};
use zylos_juridico::honorarios::{
    pedido_nfse, DadosNota, Janela, Livro, NovoContrato, Periodicidade, Previa, Regras, Teto,
    TipoItem,
};

const EU: &str = "advogada de teste";
/// R$ 300,00 a hora.
const HORA: i64 = 30_000;

fn dia(d: u32, m: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, m, d).unwrap()
}

fn contrato(fixo: Option<i64>, hora: i64, regras: Regras) -> NovoContrato {
    NovoContrato {
        titulo: "Assessoria".into(),
        cliente: "Loja Fictícia Ltda".into(),
        processo: None,
        fixo_centavos: fixo,
        fixo_periodicidade: Periodicidade::Mensal,
        hora_centavos: Some(hora),
        exito_centesimos: None,
        inicio: dia(1, 10),
        regras,
    }
}

/// Livro com um contrato e as horas dadas, como (dia, mês, minutos).
fn livro(novo: &NovoContrato, horas: &[(u32, u32, i64)]) -> (Livro, i64) {
    let mut l = Livro::em_memoria().unwrap();
    let c = l.criar_contrato(EU, novo).unwrap();
    for (d, m, minutos) in horas {
        l.anotar_horas(EU, c, dia(*d, *m), *minutos, "Reunião", dia(31, 12))
            .unwrap();
    }
    (l, c)
}

fn outubro(l: &Livro, c: i64) -> Previa {
    l.previa(c, dia(1, 10), dia(31, 10)).unwrap()
}

fn fechar(l: &mut Livro, c: i64, de: NaiveDate, ate: NaiveDate) -> (i64, i64) {
    let p = l.previa(c, de, ate).unwrap();
    let n = l
        .fechar(EU, c, de, ate, dia(31, 12), &p.impressao().unwrap())
        .unwrap();
    (n, p.total_centavos)
}

fn centavos(p: &Previa, tipo: TipoItem) -> Vec<i64> {
    let itens = p.itens.iter().filter(|i| i.tipo == tipo);
    itens.map(|i| i.centavos).collect()
}

#[test]
fn bloco_arredonda_cada_lancamento_para_cima() {
    // (minutos, bloco, esperado)
    for (minutos, bloco, esperado) in [
        (80, 15, 45_000), // 1h20 vira 1h30
        (90, 15, 45_000), // múltiplo certo fica igual
        (1, 15, 7_500),
        (61, 60, 60_000),
    ] {
        let regras = Regras {
            bloco_minutos: Some(bloco),
            ..Regras::default()
        };
        let (l, c) = livro(&contrato(None, HORA, regras), &[(5, 10, minutos)]);
        assert_eq!(outubro(&l, c).total_centavos, esperado, "{minutos}/{bloco}");
    }
}

#[test]
fn franquia_e_descontada_da_soma_depois_do_bloco() {
    // 6h00 + 5h20 (vira 5h30) = 11h30: 180.000 + 165.000. Tira 10h: sobra 1h30 = 45.000.
    let regras = Regras {
        bloco_minutos: Some(15),
        franquia_minutos: Some(600),
        ..Regras::default()
    };
    let (l, c) = livro(
        &contrato(Some(200_000), HORA, regras),
        &[(5, 10, 360), (6, 10, 320)],
    );
    let p = outubro(&l, c);
    assert_eq!(centavos(&p, TipoItem::Hora), [180_000, 165_000]);
    assert_eq!(centavos(&p, TipoItem::Franquia), [-300_000]);
    assert_eq!(p.total_centavos, 245_000);

    // Três de 0h20 em blocos de 30 com 1h de franquia: 1h30 - 1h = 0h30. Na ordem trocada daria 0.
    let regras = Regras {
        bloco_minutos: Some(30),
        franquia_minutos: Some(60),
        ..Regras::default()
    };
    let (l, c) = livro(
        &contrato(Some(100), HORA, regras),
        &[(5, 10, 20), (6, 10, 20), (7, 10, 20)],
    );
    assert_eq!(outubro(&l, c).total_centavos, 15_100);
}

#[test]
fn teto_vem_por_ultimo_e_a_fatura_mostra_cada_etapa() {
    // 4h00 + 2h50 (vira 3h00) = 7h = 210.000. Franquia de 2h: 5h = 150.000.
    let horas = [(5, 10, 240), (6, 10, 170)];
    // (teto, corte, total com o fixo de 100.000)
    for (teto, corte, total) in [
        (Teto::Minutos(180), -60_000, 190_000), // 3h = 90.000
        (Teto::Centavos(80_000), -70_000, 180_000),
    ] {
        let regras = Regras {
            bloco_minutos: Some(30),
            franquia_minutos: Some(120),
            teto: Some(teto),
            ..Regras::default()
        };
        let (mut l, c) = livro(&contrato(Some(100_000), HORA, regras), &horas);
        let p = outubro(&l, c);
        assert_eq!(centavos(&p, TipoItem::Hora), [120_000, 90_000]);
        assert_eq!(centavos(&p, TipoItem::Franquia), [-60_000]);
        assert_eq!(centavos(&p, TipoItem::Teto), [corte]);
        assert_eq!(p.total_centavos, total);
        let bloco = p.itens.iter().find(|i| i.descricao.starts_with("06/10"));
        let bloco = &bloco.unwrap().descricao;
        assert!(bloco.contains("2h50") && bloco.contains("3h00"), "{bloco}");
        let etapa = |t: TipoItem| {
            let i = p.itens.iter().find(|i| i.tipo == t).unwrap();
            i.descricao.clone()
        };
        assert!(etapa(TipoItem::Franquia).contains("R$ 1.500,00"));
        assert!(etapa(TipoItem::Teto).contains(match teto {
            Teto::Minutos(_) => "R$ 900,00",
            Teto::Centavos(_) => "R$ 800,00",
        }));
        // A fatura fechada guarda as mesmas linhas da prévia.
        let (n, _) = fechar(&mut l, c, dia(1, 10), dia(31, 10));
        let f = l.fatura(n, dia(1, 11)).unwrap();
        assert_eq!((f.itens, f.total_centavos), (p.itens, total));
    }
}

#[test]
fn abaixo_do_teto_nada_e_cortado() {
    let regras = Regras {
        teto: Some(Teto::Minutos(120)),
        ..Regras::default()
    };
    let (l, c) = livro(&contrato(None, HORA, regras), &[(5, 10, 120)]);
    let p = outubro(&l, c);
    assert_eq!(p.total_centavos, 60_000);
    assert!(centavos(&p, TipoItem::Teto).is_empty());
}

#[test]
fn centavo_quebrado_nao_sobra_nem_falta() {
    // R$ 100,01 a hora, três de 10 min: 1.667 cada (1.666,83 sobe) = 5.001.
    // Franquia de 10 min deixa 20 min = 3.334 (3.333,67 sobe). Franquia de 30 min zera.
    for (franquia, total) in [(10, 3_334), (30, 0)] {
        let regras = Regras {
            franquia_minutos: Some(franquia),
            ..Regras::default()
        };
        let novo = contrato(Some(1), 10_001, regras);
        let (l, c) = livro(&novo, &[(5, 10, 10), (6, 10, 10), (7, 10, 10)]);
        assert_eq!(outubro(&l, c).total_centavos, total + 1);
    }
}

#[test]
fn franquia_e_teto_valem_por_mes_mesmo_com_varias_faturas() {
    let regras = Regras {
        franquia_minutos: Some(120),
        ..Regras::default()
    };
    // Outubro com 3h e novembro com 1h: a sobra de novembro não paga outubro. Fixo de 1 por mês.
    let novo = contrato(Some(1), HORA, regras);
    let (l, c) = livro(&novo, &[(5, 10, 180), (5, 11, 60)]);
    let p = l.previa(c, dia(1, 10), dia(30, 11)).unwrap();
    assert_eq!(p.total_centavos, 30_002);

    // Duas faturas no mesmo mês, 1h30 em cada: a primeira gasta 1h30 da franquia; a segunda, 0h30.
    let (mut l, c) = livro(&novo, &[(5, 10, 90), (20, 10, 90)]);
    let (primeira, total) = fechar(&mut l, c, dia(1, 10), dia(15, 10));
    assert_eq!(total, 1);
    let segunda = l.previa(c, dia(16, 10), dia(31, 10)).unwrap();
    assert_eq!(segunda.total_centavos, 30_000);
    // Cancelada a primeira, a franquia volta inteira para o que ainda não foi cobrado.
    l.cancelar(EU, primeira, "período errado").unwrap();
    let tudo = outubro(&l, c);
    assert_eq!(tudo.total_centavos, 30_001);

    // Teto de R$ 500,00 no mês: 1h na primeira, e na segunda só cabem R$ 200,00.
    let regras = Regras {
        teto: Some(Teto::Centavos(50_000)),
        ..Regras::default()
    };
    let (mut l, c) = livro(&contrato(None, HORA, regras), &[(5, 10, 60), (20, 10, 60)]);
    assert_eq!(fechar(&mut l, c, dia(1, 10), dia(15, 10)).1, 30_000);
    assert_eq!(fechar(&mut l, c, dia(16, 10), dia(31, 10)).1, 20_000);
}

#[test]
fn teto_do_contrato_inteiro_soma_os_meses() {
    let regras = Regras {
        teto: Some(Teto::Minutos(90)),
        por: Janela::Contrato,
        ..Regras::default()
    };
    let (mut l, c) = livro(&contrato(None, HORA, regras), &[(5, 10, 60), (5, 11, 60)]);
    assert_eq!(fechar(&mut l, c, dia(1, 10), dia(31, 10)).1, 30_000);
    assert_eq!(fechar(&mut l, c, dia(1, 11), dia(30, 11)).1, 15_000);
}

#[test]
fn regra_sem_sentido_e_recusada() {
    let mut l = Livro::em_memoria().unwrap();
    let certa = Regras::default();
    for regras in [
        Regras {
            bloco_minutos: Some(0),
            ..certa
        },
        Regras {
            bloco_minutos: Some(61),
            ..certa
        },
        Regras {
            franquia_minutos: Some(0),
            ..certa
        },
        Regras {
            teto: Some(Teto::Centavos(0)),
            ..certa
        },
        Regras {
            teto: Some(Teto::Minutos(-1)),
            ..certa
        },
    ] {
        assert!(l
            .criar_contrato(EU, &contrato(Some(1), HORA, regras))
            .is_err());
    }
    // Franquia é do contrato fixo, e toda regra de hora precisa do valor da hora.
    let franquia = Regras {
        franquia_minutos: Some(60),
        ..certa
    };
    assert!(l
        .criar_contrato(EU, &contrato(None, HORA, franquia))
        .is_err());
    let mut sem_hora = contrato(Some(1), HORA, franquia);
    sem_hora.hora_centavos = None;
    assert!(l.criar_contrato(EU, &sem_hora).is_err());
}

#[test]
fn custa_entra_uma_vez_e_fica_fora_do_teto_e_da_nota() {
    let regras = Regras {
        teto: Some(Teto::Centavos(10_000)),
        ..Regras::default()
    };
    let (mut l, c) = livro(&contrato(None, HORA, regras), &[(5, 10, 60)]);
    let hoje = dia(31, 12);
    let custa = l
        .anotar_custa(EU, c, dia(7, 10), 12_345, "Guia de custas", false, hoje)
        .unwrap();
    let p = outubro(&l, c);
    assert_eq!(centavos(&p, TipoItem::Custa), [12_345]);
    assert_eq!(p.total_centavos, 22_345);
    let (n, _) = fechar(&mut l, c, dia(1, 10), dia(31, 10));
    assert!(outubro(&l, c).itens.is_empty());
    assert!(l.apagar_custa(EU, custa, "engano").is_err());
    // A nota fiscal é só dos honorários: a custa é reembolso.
    let nota = DadosNota {
        serie: "1".into(),
        numero: 1,
        competencia: dia(31, 10),
        codigo_servico: "171401".into(),
        tomador: None,
        nbs: None,
    };
    let f = l.fatura(n, dia(1, 11)).unwrap();
    assert_eq!(pedido_nfse(&f, &nota).unwrap().valor_centavos, 10_000);
    // Cancelada a fatura, a custa volta para o livro.
    l.cancelar(EU, n, "valor errado").unwrap();
    assert_eq!(outubro(&l, c).total_centavos, 22_345);
    l.apagar_custa(EU, custa, "engano").unwrap();
    assert_eq!(outubro(&l, c).total_centavos, 10_000);
}

#[test]
fn custa_igual_no_mesmo_dia_pergunta_e_nao_some() {
    let (mut l, c) = livro(&contrato(None, HORA, Regras::default()), &[]);
    let hoje = dia(31, 12);
    let primeira = l
        .anotar_custa(EU, c, dia(7, 10), 5_000, "Diligência", false, hoje)
        .unwrap();
    let erro = l
        .anotar_custa(EU, c, dia(7, 10), 5_000, "Outra diligência", false, hoje)
        .unwrap_err();
    assert!(erro.to_string().contains(&format!("custa {primeira}")));
    let segunda = l
        .anotar_custa(EU, c, dia(7, 10), 5_000, "Outra diligência", true, hoje)
        .unwrap();
    assert_ne!(primeira, segunda);
    assert_eq!(outubro(&l, c).total_centavos, 10_000);
}

fn as_10h() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 10, 5, 13, 0, 0).unwrap()
}

#[test]
fn cronometro_sobrevive_ao_fechamento_e_so_vira_hora_conferido() {
    let pasta = tempfile::tempdir().unwrap();
    let banco = pasta.path().join("honorarios.db");
    let c = {
        let mut l = Livro::abrir(&banco).unwrap();
        let c = l
            .criar_contrato(EU, &contrato(None, HORA, Regras::default()))
            .unwrap();
        l.iniciar_cronometro(EU, c, "Petição", as_10h()).unwrap();
        c
    };
    let mut l = Livro::abrir(&banco).unwrap();
    let aberto = &l.cronometros().unwrap()[0];
    assert_eq!((aberto.contrato, aberto.fim), (c, None));
    let id = aberto.id;
    // Um de cada vez, e aberto não vira hora.
    assert!(l.iniciar_cronometro(EU, c, "Outra", as_10h()).is_err());
    let confirmar = |l: &mut Livro| l.confirmar_cronometro(EU, id, dia(5, 10), 75, dia(6, 10));
    assert!(confirmar(&mut l).is_err());
    let parado = l
        .parar_cronometro(EU, as_10h() + Duration::seconds(80 * 60 + 1))
        .unwrap();
    // 1h20 e 1 segundo sobe para 1h21; a pessoa confere e grava 1h15.
    assert_eq!(parado.minutos(), Some(81));
    assert!(l.horas(c).unwrap().is_empty());
    assert_eq!(outubro(&l, c).total_centavos, 0);
    confirmar(&mut l).unwrap();
    let hora = &l.horas(c).unwrap()[0];
    assert_eq!((hora.minutos, hora.descricao.as_str()), (75, "Petição"));
    assert_eq!(outubro(&l, c).total_centavos, 37_500);
    // Confirmar de novo não cobra de novo.
    assert!(l.cronometros().unwrap().is_empty());
    assert!(confirmar(&mut l).is_err());
}

#[test]
fn cronometro_esquecido_ou_com_relogio_errado_nao_sugere_tempo() {
    let (mut l, c) = livro(&contrato(None, HORA, Regras::default()), &[]);
    for passou in [Duration::hours(25), Duration::minutes(-5)] {
        l.iniciar_cronometro(EU, c, "Petição", as_10h()).unwrap();
        let parado = l.parar_cronometro(EU, as_10h() + passou).unwrap();
        assert_eq!(parado.minutos(), None);
        l.descartar_cronometro(EU, parado.id, "esquecido").unwrap();
    }
    assert!(l.cronometros().unwrap().is_empty());
    assert!(l.horas(c).unwrap().is_empty());
}

#[test]
fn livro_antigo_abre_e_cobra_o_mesmo_valor() {
    let pasta = tempfile::tempdir().unwrap();
    let banco = pasta.path().join("honorarios.db");
    let antigo = rusqlite::Connection::open(&banco).unwrap();
    antigo
        .execute_batch(include_str!("dados/honorarios-v1.sql"))
        .unwrap();
    drop(antigo);
    // No livro antigo: fixo de R$ 500,00, R$ 300,00 a hora, 1h20 já na fatura 1 e 0h50 em aberto.
    for _ in 0..2 {
        let l = Livro::abrir(&banco).unwrap();
        assert_eq!(l.contrato(1).unwrap().dados.regras, Regras::default());
        let f = l.fatura(1, dia(1, 11)).unwrap();
        assert_eq!((f.itens.len(), f.total_centavos), (2, 90_000));
        let p = l.previa(1, dia(1, 11), dia(30, 11)).unwrap();
        assert_eq!(p.total_centavos, 25_000);
    }
    // O contrato gravado em JSON sem o campo novo também abre.
    let json = r#"{"titulo":"T","cliente":"C","processo":null,"fixo_centavos":1,
        "fixo_periodicidade":"unico","hora_centavos":null,"exito_centesimos":null,"inicio":"2026-10-01"}"#;
    let c: NovoContrato = serde_json::from_str(json).unwrap();
    assert_eq!(c.regras, Regras::default());
}
