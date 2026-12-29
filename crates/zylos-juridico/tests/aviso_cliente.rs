//! F91.7: o rascunho de aviso ao cliente. Os fatos e o que é inventado foram escritos à mão.

use chrono::NaiveDate;
use zylos_juridico::aviso_cliente::{conferir, fatos, recusa, Andamento, INSTRUCAO, RECENTE_DIAS};
use zylos_juridico::movimentacoes::{AudienciaMarcada, Tipo};

fn dia(a: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(a, m, d).unwrap()
}

const TEOR: &str =
    "Ante o exposto, JULGO PROCEDENTE o pedido para condenar a ré a pagar R$ 12.500,00, \
com juros de 1% ao mês. Honorários de 10%. Prazo de 15 (quinze) dias para recorrer. \
Vitória, 9 de março de 2026.";

fn sentenca(teor: Option<&str>) -> Andamento<'_> {
    Andamento {
        tipo: Tipo::Sentenca,
        nome: "Sentença",
        data: dia(2026, 3, 10),
        orgao: "1ª Vara Cível",
        classe: "Procedimento Comum Cível",
        teor,
        audiencias: &[],
        sigiloso: false,
        cancelada: false,
    }
}

fn problemas(rascunho: &str) -> Vec<String> {
    conferir(rascunho, &fatos(&sentenca(Some(TEOR))))
}

#[test]
fn rascunho_fiel_passa() {
    let fiel = "Olá, [nome do cliente]. No dia 10/03/2026 saiu a sentença do seu processo na 1ª Vara Cível. \
O juiz decidiu a seu favor e mandou a outra parte pagar R$ 12.500,00, com juros de 1% ao mês. \
A outra parte tem quinze dias para recorrer. A decisão foi assinada em 9 de março. \
Uma cópia está comigo. Qualquer dúvida, estou à disposição.";
    assert_eq!(problemas(fiel), Vec::<String>::new());
}

#[test]
fn cada_numero_inventado_reprova() {
    for inventado in [
        "O juiz mandou pagar R$ 13.500,00.",
        "O juiz mandou pagar 12 mil reais.",
        "O juiz mandou pagar doze mil reais.",
        "O juiz mandou pagar um milhão de reais.",
        "Os juros são de 2% ao mês.",
        "Os juros são de dois por cento ao mês.",
        "A sentença saiu em 11/03/2026.",
        "A sentença saiu em 10/03/2025.",
        "A sentença saiu em 11/03.",
        "A sentença saiu em 11 de março.",
        "A decisão foi assinada em 9 de abril de 2026.",
        "O recurso deve ser julgado em abril.",
        "A sentença saiu na sexta-feira.",
        "A outra parte tem 30 dias para recorrer.",
        "A outra parte tem trinta dias para recorrer.",
        "A outra parte tem vinte e cinco dias para recorrer.",
        // O número existe nos fatos, mas mede outra coisa.
        "A outra parte tem 10 dias para recorrer.",
        "O pagamento sai em 15 meses.",
        "O pagamento sai em um ano.",
        "Você precisa vir às 14h30.",
        "Você precisa vir às 14 horas.",
        "O processo é o 1234.",
        "O juiz concedeu metade do pedido.",
        "A outra parte recorre amanhã.",
        "O pagamento sai na semana que vem.",
        "A parte [[PARTE_9]] recorreu.",
    ] {
        assert!(!problemas(inventado).is_empty(), "passou: {inventado}");
    }
}

#[test]
fn promessa_de_resultado_reprova() {
    for promessa in [
        "Garantimos que o valor será pago.",
        "Com certeza a decisão será mantida.",
        "Vamos ganhar o recurso.",
        "Você vai receber o dinheiro.",
        "Você vai ser indenizado.",
        "A empresa será absolvida.",
        "A causa está ganha.",
        "Não há risco de perder.",
        "O recurso será negado.",
    ] {
        assert!(!problemas(promessa).is_empty(), "passou: {promessa}");
    }
}

#[test]
fn rascunho_vazio_reprova() {
    assert!(!problemas("  \n").is_empty());
}

#[test]
fn a_audiencia_marcada_vira_fato() {
    let marcadas = [AudienciaMarcada {
        data: dia(2026, 4, 16),
        hora: Some("14:30".into()),
    }];
    let andamento = Andamento {
        tipo: Tipo::Audiencia,
        nome: "Audiência designada",
        audiencias: &marcadas,
        ..sentenca(None)
    };
    let fatos = fatos(&andamento);
    // 16/04/2026 é uma quinta-feira.
    let certo = "Sua audiência será na quinta-feira, 16 de abril de 2026, às 14h30.";
    assert_eq!(conferir(certo, &fatos), Vec::<String>::new());
    assert!(!conferir("Sua audiência será em 16/04/2026, às 15h30.", &fatos).is_empty());
    assert!(!conferir("Sua audiência será na sexta-feira, 16/04/2026.", &fatos).is_empty());
}

#[test]
fn so_o_que_e_recente_aberto_e_importante_ganha_rascunho() {
    let publicado = dia(2026, 3, 10);
    let ultimo = publicado + chrono::Duration::days(RECENTE_DIAS);
    assert_eq!(recusa(&sentenca(Some(TEOR)), publicado), None);
    assert_eq!(recusa(&sentenca(Some(TEOR)), ultimo), None);
    assert!(recusa(&sentenca(Some(TEOR)), ultimo.succ_opt().unwrap()).is_some());

    for tipo in [
        Tipo::Citacao,
        Tipo::Audiencia,
        Tipo::Decisao,
        Tipo::Acordao,
        Tipo::Transito,
        Tipo::Baixa,
    ] {
        assert_eq!(
            recusa(
                &Andamento {
                    tipo,
                    ..sentenca(None)
                },
                publicado
            ),
            None,
            "{tipo:?}"
        );
    }
    for tipo in [Tipo::Despacho, Tipo::Intimacao, Tipo::Decurso, Tipo::Outra] {
        assert!(
            recusa(
                &Andamento {
                    tipo,
                    ..sentenca(None)
                },
                publicado
            )
            .is_some(),
            "{tipo:?}"
        );
    }
    let cancelada = Andamento {
        cancelada: true,
        ..sentenca(Some(TEOR))
    };
    assert!(recusa(&cancelada, publicado).is_some());
}

#[test]
fn sigiloso_nao_gera() {
    let hoje = dia(2026, 3, 10);
    let casos = [
        Andamento {
            sigiloso: true,
            ..sentenca(None)
        },
        Andamento {
            teor: Some("Processo em SEGREDO DE JUSTIÇA. Julgo procedente."),
            ..sentenca(None)
        },
        Andamento {
            teor: Some("Tramita em segredo. Julgo procedente."),
            ..sentenca(None)
        },
        Andamento {
            nome: "Decisão sigilosa",
            ..sentenca(None)
        },
        // CPC, art. 189, II: corre em segredo mesmo que o Diário não diga.
        Andamento {
            classe: "Divórcio Litigioso",
            ..sentenca(None)
        },
        Andamento {
            classe: "Alimentos - Lei Especial Nº 5.478/68",
            ..sentenca(None)
        },
        Andamento {
            orgao: "2ª Vara de Família",
            ..sentenca(None)
        },
    ];
    for caso in casos {
        let motivo = recusa(&caso, hoje).unwrap_or_else(|| panic!("gerou: {caso:?}"));
        assert!(motivo.contains("segredo"), "{motivo}");
    }
}

#[test]
fn o_pedido_proibe_promessa_e_numero_de_fora() {
    assert!(INSTRUCAO.contains("Não prometa"));
    assert!(INSTRUCAO.contains("[nome do cliente]"));
}
