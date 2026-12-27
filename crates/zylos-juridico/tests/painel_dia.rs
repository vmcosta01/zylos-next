use chrono::{DateTime, Datelike, FixedOffset, NaiveDate, TimeZone, Utc};
use zylos_juridico::movimentacoes::{ContaSugerida, Sugestao, Tipo};
use zylos_juridico::painel_dia::{montar, Conferido, Fonte, Item, Origem, ProcessoVisto, Urgencia};

const HOJE: NaiveDate = NaiveDate::from_ymd_opt(2026, 3, 13).unwrap();
const PROXIMO_UTIL: NaiveDate = NaiveDate::from_ymd_opt(2026, 3, 16).unwrap();

fn agora() -> DateTime<FixedOffset> {
    let offset = FixedOffset::west_opt(3 * 3600).unwrap();
    offset
        .with_ymd_and_hms(2026, 3, 13, 9, 0, 0)
        .single()
        .unwrap()
}

fn utc(data: NaiveDate, hora: u32, minuto: u32) -> DateTime<Utc> {
    let offset = FixedOffset::west_opt(3 * 3600).unwrap();
    let local = offset
        .with_ymd_and_hms(data.year(), data.month(), data.day(), hora, minuto, 0)
        .single()
        .unwrap();
    local.with_timezone(&Utc)
}

fn data_ano_mes_dia(ano: i32, mes: u32, dia: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(ano, mes, dia).unwrap()
}

fn sugestao_vazia(tipo: Tipo) -> Sugestao {
    Sugestao {
        tipo,
        contas: Vec::new(),
        audiencias: Vec::new(),
        sem_sugestao: None,
        calendario: String::new(),
        sem_prazo: Vec::new(),
        avisos: Vec::new(),
    }
}

fn sugestao_com_conta(tipo: Tipo, vencimento: NaiveDate) -> Sugestao {
    let mut sugestao = sugestao_vazia(tipo);
    sugestao.contas.push(ContaSugerida {
        vencimento,
        como: String::new(),
        base: String::new(),
        terceiro: None,
        frase: None,
        mais_cedo: None,
    });
    sugestao
}

fn item_base(id: &str, processo: &str, tipo: Tipo) -> Item {
    Item {
        id: id.to_string(),
        origem: Origem::Djen,
        processo: processo.to_string(),
        tribunal: "TJ-SP".to_string(),
        orgao: "1ª Vara".to_string(),
        titulo: "movimentação".to_string(),
        link: None,
        data: HOJE,
        chegou_em: utc(HOJE, 8, 0),
        visto: false,
        cancelada: false,
        sugestao: sugestao_vazia(tipo),
        conferido: None,
        concluido_em: None,
        tem_certidao: false,
        pode_certidao: false,
        oab: None,
        teor: None,
        republicacoes: Vec::new(),
        vias: Vec::new(),
        aviso: None,
        pode_aviso: false,
    }
}

fn fonte_ok(nome: &str) -> Fonte {
    Fonte {
        nome: nome.to_string(),
        configurada: true,
        ultima_boa: Some(utc(HOJE, 8, 30)),
        erro: None,
    }
}

fn ids(linhas: &[zylos_juridico::painel_dia::Linha]) -> Vec<String> {
    linhas.iter().map(|linha| linha.item.id.clone()).collect()
}

fn motivos(linhas: &[zylos_juridico::painel_dia::Linha]) -> Vec<String> {
    linhas.iter().map(|linha| linha.motivo.clone()).collect()
}

#[test]
fn ordem_das_listas_e_motivos() {
    let mut conferido_a = item_base("a1", "processo-a", Tipo::Intimacao);
    conferido_a.conferido = Some(Conferido {
        vencimento: data_ano_mes_dia(2026, 3, 13),
        por: "advogada".to_string(),
        em: utc(HOJE, 8, 0),
    });
    let mut conferido_b = item_base("b1", "processo-b", Tipo::Citacao);
    conferido_b.conferido = Some(Conferido {
        vencimento: data_ano_mes_dia(2026, 3, 16),
        por: "advogada".to_string(),
        em: utc(HOJE, 8, 0),
    });
    let mut sugerido_a = item_base("a2", "processo-a", Tipo::Despacho);
    sugerido_a.sugestao = sugestao_com_conta(Tipo::Despacho, data_ano_mes_dia(2026, 3, 14));
    let mut sugerido_b = item_base("b2", "processo-b", Tipo::Sentenca);
    sugerido_b.sugestao = sugestao_com_conta(Tipo::Sentenca, data_ano_mes_dia(2026, 3, 13));
    let mut chegou_a = item_base("a3", "processo-a", Tipo::Intimacao);
    chegou_a.chegou_em = utc(data_ano_mes_dia(2026, 3, 12), 8, 0);
    let mut chegou_b = item_base("b3", "processo-b", Tipo::Outra);
    chegou_b.chegou_em = utc(HOJE, 8, 0);
    let mut concluido_a = item_base("a4", "processo-a", Tipo::Baixa);
    concluido_a.concluido_em = Some(utc(data_ano_mes_dia(2026, 3, 12), 10, 0));
    let mut concluido_b = item_base("b4", "processo-b", Tipo::Baixa);
    concluido_b.concluido_em = Some(utc(data_ano_mes_dia(2026, 3, 10), 10, 0));

    let painel = montar(
        agora(),
        PROXIMO_UTIL,
        vec![
            conferido_a,
            conferido_b,
            sugerido_a,
            sugerido_b,
            chegou_a,
            chegou_b,
            concluido_a,
            concluido_b,
        ],
        vec![],
        vec![fonte_ok("djen")],
    );

    assert_eq!(ids(&painel.conferidos), vec!["a1", "b1"]);
    assert_eq!(
        motivos(&painel.conferidos),
        vec!["vence hoje", "vence no próximo dia útil (16/03)"]
    );
    assert_eq!(ids(&painel.sugeridos), vec!["b2", "a2"]);
    assert_eq!(
        motivos(&painel.sugeridos),
        vec!["pode vencer hoje", "pode vencer amanhã"]
    );
    assert_eq!(ids(&painel.chegou), vec!["a3", "b3"]);
    assert_eq!(
        motivos(&painel.chegou),
        vec!["intimação sem leitura há 25 h", "outra movimentação nova"]
    );
    assert_eq!(ids(&painel.concluidos), vec!["a4", "b4"]);
    assert_eq!(
        motivos(&painel.concluidos),
        vec!["concluído em 12/03", "concluído em 10/03"]
    );
    assert!(!painel.nada_a_fazer);
}

#[test]
fn sugerido_nao_cai_em_conferidos_e_passa_com_data_gravada() {
    let mut item = item_base("a1", "processo-a", Tipo::Intimacao);
    item.sugestao = sugestao_com_conta(Tipo::Intimacao, data_ano_mes_dia(2026, 3, 20));
    let painel = montar(agora(), PROXIMO_UTIL, vec![item.clone()], vec![], vec![]);
    assert_eq!(ids(&painel.sugeridos), vec!["a1"]);
    assert!(painel.conferidos.is_empty());

    item.conferido = Some(Conferido {
        vencimento: data_ano_mes_dia(2026, 3, 18),
        por: "advogada".to_string(),
        em: utc(HOJE, 8, 0),
    });
    let painel = montar(agora(), PROXIMO_UTIL, vec![item], vec![], vec![]);
    assert_eq!(ids(&painel.conferidos), vec!["a1"]);
    assert_eq!(
        painel.conferidos[0].data,
        Some(data_ano_mes_dia(2026, 3, 18))
    );
    assert_eq!(painel.conferidos[0].motivo, "vence em 5 dias (18/03)");
    assert!(painel.sugeridos.is_empty());
}

#[test]
fn fontes_e_nada_a_fazer() {
    let painel = montar(
        agora(),
        PROXIMO_UTIL,
        vec![],
        vec![],
        vec![
            Fonte {
                nome: "djen".to_string(),
                configurada: true,
                ultima_boa: Some(utc(HOJE, 8, 0)),
                erro: Some("falhou".to_string()),
            },
            Fonte {
                nome: "pje".to_string(),
                configurada: true,
                ultima_boa: Some(utc(data_ano_mes_dia(2026, 3, 12), 8, 0)),
                erro: None,
            },
            Fonte {
                nome: "outra".to_string(),
                configurada: false,
                ultima_boa: Some(utc(HOJE, 8, 0)),
                erro: None,
            },
        ],
    );
    assert_eq!(painel.fontes.len(), 3);
    assert!(!painel.fontes[0].respondeu);
    assert_eq!(painel.fontes[0].situacao, "não consultada: falhou");
    assert_eq!(painel.fontes[0].ultima_boa, Some(utc(HOJE, 8, 0)));
    assert!(!painel.fontes[1].respondeu);
    assert_eq!(painel.fontes[1].situacao, "não consultada hoje");
    assert_eq!(
        painel.fontes[1].ultima_boa,
        Some(utc(data_ano_mes_dia(2026, 3, 12), 8, 0))
    );
    assert!(!painel.fontes[2].respondeu);
    assert_eq!(painel.fontes[2].situacao, "não configurada");
    assert!(!painel.nada_a_fazer);

    let painel = montar(
        agora(),
        PROXIMO_UTIL,
        vec![],
        vec![],
        vec![fonte_ok("djen")],
    );
    assert!(painel.fontes[0].respondeu);
    assert_eq!(painel.fontes[0].situacao, "consultada");
    assert!(painel.nada_a_fazer);

    let painel = montar(agora(), PROXIMO_UTIL, vec![], vec![], vec![]);
    assert!(!painel.nada_a_fazer);
}

#[test]
fn segunda_e_proximo_dia_util() {
    let mut item = item_base("a1", "processo-a", Tipo::Intimacao);
    item.conferido = Some(Conferido {
        vencimento: data_ano_mes_dia(2026, 3, 16),
        por: "advogada".to_string(),
        em: utc(HOJE, 8, 0),
    });
    let painel = montar(agora(), PROXIMO_UTIL, vec![item], vec![], vec![]);
    assert_eq!(
        painel.conferidos[0].motivo,
        "vence no próximo dia útil (16/03)"
    );
    assert_eq!(painel.conferidos[0].urgencia, Urgencia::Alta);
}

#[test]
fn conta_de_terceiro_nao_vira_prazo() {
    let mut item = item_base("a1", "processo-a", Tipo::Intimacao);
    let mut sugestao = sugestao_vazia(Tipo::Intimacao);
    sugestao.contas.push(ContaSugerida {
        vencimento: data_ano_mes_dia(2026, 3, 14),
        como: String::new(),
        base: String::new(),
        terceiro: Some("outra parte".to_string()),
        frase: None,
        mais_cedo: None,
    });
    item.sugestao = sugestao;
    let painel = montar(agora(), PROXIMO_UTIL, vec![item], vec![], vec![]);
    assert!(painel.sugeridos.is_empty());
    assert_eq!(ids(&painel.chegou), vec!["a1"]);
}

#[test]
fn concluido_ha_8_dias_some() {
    let mut item = item_base("a1", "processo-a", Tipo::Baixa);
    item.concluido_em = Some(utc(data_ano_mes_dia(2026, 3, 5), 10, 0));
    let painel = montar(agora(), PROXIMO_UTIL, vec![item], vec![], vec![]);
    assert!(painel.concluidos.is_empty());
    assert!(painel.conferidos.is_empty());
    assert!(painel.sugeridos.is_empty());
    assert!(painel.chegou.is_empty());
}

#[test]
fn processo_parado_com_item_aberto_nao_aparece() {
    let mut item = item_base("a1", "processo-a", Tipo::Intimacao);
    item.conferido = Some(Conferido {
        vencimento: data_ano_mes_dia(2026, 3, 20),
        por: "advogada".to_string(),
        em: utc(HOJE, 8, 0),
    });
    let painel = montar(
        agora(),
        PROXIMO_UTIL,
        vec![item],
        vec![ProcessoVisto {
            processo: "processo-a".to_string(),
            tribunal: "TJ-SP".to_string(),
            ultima: data_ano_mes_dia(2026, 1, 1),
            baixado: false,
            ignorado: false,
        }],
        vec![],
    );
    assert!(painel.parados.is_empty());
}

#[test]
fn parados_ordenados_e_limite() {
    let painel = montar(
        agora(),
        PROXIMO_UTIL,
        vec![],
        vec![
            ProcessoVisto {
                processo: "processo-b".to_string(),
                tribunal: "TJ-SP".to_string(),
                ultima: data_ano_mes_dia(2025, 12, 13),
                baixado: false,
                ignorado: false,
            },
            ProcessoVisto {
                processo: "processo-a".to_string(),
                tribunal: "TJ-SP".to_string(),
                ultima: data_ano_mes_dia(2026, 2, 1),
                baixado: false,
                ignorado: false,
            },
            ProcessoVisto {
                processo: "processo-c".to_string(),
                tribunal: "TJ-SP".to_string(),
                ultima: data_ano_mes_dia(2026, 2, 12),
                baixado: false,
                ignorado: false,
            },
        ],
        vec![],
    );
    // 13/12 faz 90 dias, 01/02 faz 40 e 12/02 faz 29.
    assert_eq!(painel.parados.len(), 2);
    assert_eq!(painel.parados[0].processo.processo, "processo-b");
    assert_eq!(painel.parados[0].urgencia, Urgencia::Media);
    assert_eq!(painel.parados[1].processo.processo, "processo-a");
    assert_eq!(painel.parados[1].urgencia, Urgencia::Baixa);
}

#[test]
fn o_que_ja_chegou_vencido_fica_depois_dos_abertos() {
    let item = |id: &str, vence: NaiveDate, chegou: NaiveDate| {
        let mut i = item_base(id, id, Tipo::Despacho);
        i.sugestao = sugestao_com_conta(Tipo::Despacho, vence);
        i.chegou_em = utc(chegou, 8, 0);
        i
    };
    let dia = |d| data_ano_mes_dia(2026, 3, d);
    let itens = vec![
        item("velho", data_ano_mes_dia(2026, 2, 20), HOJE),
        item("menos-velho", dia(5), HOJE),
        item("ha-pouco", dia(6), HOJE),
        item("venceu-aqui", dia(3), dia(1)),
        item("aberto", dia(20), HOJE),
    ];
    let p = montar(agora(), PROXIMO_UTIL, itens, vec![], vec![]);
    let ids = |l: &[zylos_juridico::painel_dia::Linha]| -> Vec<String> {
        l.iter().map(|l| l.item.id.clone()).collect()
    };
    assert_eq!(ids(&p.sugeridos), ["venceu-aqui", "ha-pouco", "aberto"]);
    assert_eq!(ids(&p.vencidos), ["menos-velho", "velho"]);
    assert!(p.vencidos.iter().all(|l| l.urgencia == Urgencia::Media));
    assert_eq!(
        p.vencidos[0].motivo,
        "a data sugerida passou há 8 dias: confira se o ato já foi cumprido"
    );
}
