use chrono::NaiveDate;
use zylos_juridico::calendario::Calendario;
use zylos_juridico::djen;
use zylos_juridico::movimentacoes::{self, Movimentacao};
use zylos_juridico::prazo_teor::Origem;

const TRIBUNAL: &str = "TJES";
const ORGAO: &str = "1ª Vara Cível de Vila Velha";

fn data(ano: i32, mes: u32, dia: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(ano, mes, dia).unwrap()
}

fn movimentacao() -> Movimentacao<'static> {
    Movimentacao {
        nome: "Despacho",
        teor: Some("Manifeste-se o autor no prazo de 5 (cinco) dias."),
        tribunal: TRIBUNAL,
        orgao: ORGAO,
        classe: "",
    }
}

fn sugerida(disponibilizada: NaiveDate) -> movimentacoes::Sugestao {
    movimentacoes::sugerir(&movimentacao(), disponibilizada, &Calendario::default())
}

#[test]
fn facultativo_e_feriado_na_contagem() {
    // Contado à mão: disponibilizada em 14/04/2026 (terça). Publicação no primeiro dia com
    // expediente depois: 15/04 (quarta). Contagem começa no dia útil seguinte: 16/04 (dia 1),
    // 17/04 (dia 2), 20/04 facultativo e 21/04 Tiradentes pulados, 22/04 (dia 3), 23/04
    // (dia 4), 24/04 (dia 5): vencimento principal 24/04/2026.
    // Com o facultativo útil: 16/04 (1), 17/04 (2), 20/04 (3), 21/04 feriado pulado, 22/04
    // (4), 23/04 (5): vencimento mais cedo 23/04/2026. Só 20/04 causa a diferença.
    let s = sugerida(data(2026, 4, 14));
    assert_eq!(s.contas.len(), 1);
    assert_eq!(s.contas[0].vencimento, data(2026, 4, 24));
    let mais_cedo = s.contas[0].mais_cedo.as_ref().unwrap();
    assert_eq!(mais_cedo.vencimento, data(2026, 4, 23));
    assert_eq!(
        mais_cedo.dias,
        vec!["20/04 Ponto facultativo (Ato Normativo TJES 176/2026)".to_string()]
    );
}

#[test]
fn mais_cedo_cai_em_feriado_e_avanca() {
    // Disponibilizada em 13/04/2026 (segunda): publicação 14/04, contagem começa em 15/04.
    // Principal: 15/04 (1), 16/04 (2), 17/04 (3), 20/04 facultativo e 21/04 Tiradentes
    // pulados, 22/04 (4), 23/04 (5): 23/04/2026. Com o facultativo útil, o dia 5 cairia em
    // 21/04, feriado, e avança para o próximo dia útil: 22/04/2026.
    let s = sugerida(data(2026, 4, 13));
    assert_eq!(s.contas.len(), 1);
    assert_eq!(s.contas[0].vencimento, data(2026, 4, 23));
    let mais_cedo = s.contas[0].mais_cedo.as_ref().unwrap();
    assert_eq!(mais_cedo.vencimento, data(2026, 4, 22));
    assert_eq!(
        mais_cedo.dias,
        vec!["20/04 Ponto facultativo (Ato Normativo TJES 176/2026)".to_string()]
    );
}

#[test]
fn sem_facultativo_nao_tem_mais_cedo() {
    // Disponibilizada em 09/03/2026 (segunda): publicação 10/03, contagem 11/03 (1), 12/03 (2),
    // 13/03 (3), 16/03 (4), 17/03 (5): 17/03/2026, sem nenhum facultativo no caminho.
    let s = sugerida(data(2026, 3, 9));
    assert_eq!(s.contas.len(), 1);
    assert_eq!(s.contas[0].vencimento, data(2026, 3, 17));
    assert_eq!(s.contas[0].mais_cedo, None);
}

#[test]
fn suspensao_e_feriado_nao_geram_mais_cedo() {
    // Disponibilizada em 16/10/2026 (sexta): publicação 19/10 (segunda), contagem 20/10
    // suspensão (pula), 21/10 (1), 22/10 (2), 23/10 (3), 26/10 (4), 27/10 (5): 27/10/2026.
    // Disponibilizada em 02/09/2026 (quarta): publicação 03/09, contagem 04/09 (1), 07/09
    // feriado (pula), 08/09 (2), 09/09 (3), 10/09 (4), 11/09 (5): 11/09/2026.
    let s = sugerida(data(2026, 10, 16));
    assert_eq!(s.contas.len(), 1);
    assert_eq!(s.contas[0].vencimento, data(2026, 10, 27));
    assert_eq!(s.contas[0].mais_cedo, None);
    let s = sugerida(data(2026, 9, 2));
    assert_eq!(s.contas.len(), 1);
    assert_eq!(s.contas[0].vencimento, data(2026, 9, 11));
    assert_eq!(s.contas[0].mais_cedo, None);
}

#[test]
fn corpus_christi_conta_como_util_na_mais_cedo() {
    // Disponibilizada em 03/06/2026 (quarta). Principal: 04 e 05/06 são facultativos, então a
    // publicação é em 08/06; contagem 09/06 (1), 10 (2), 11 (3), 12 (4), 15/06 (5).
    // Com o facultativo útil: publicação 04/06; 05/06 (1), 08 (2), 09 (3), 10 (4), 11/06 (5).
    let s = sugerida(data(2026, 6, 3));
    assert_eq!(s.contas.len(), 1);
    assert_eq!(s.contas[0].vencimento, data(2026, 6, 15));
    let mais_cedo = s.contas[0].mais_cedo.as_ref().unwrap();
    assert_eq!(mais_cedo.vencimento, data(2026, 6, 11));
    assert_eq!(
        mais_cedo.dias,
        vec![
            "04/06 Corpus Christi (Ato Normativo TJES 176/2026)".to_string(),
            "05/06 Ponto facultativo (Ato Normativo TJES 176/2026)".to_string(),
        ]
    );
}

#[test]
fn prazo_do_teor_mostra_data_mais_segura() {
    let origem = Origem {
        texto: "Manifeste-se o autor no prazo de 5 (cinco) dias.",
        tribunal: TRIBUNAL,
        orgao: ORGAO,
        classe: "",
    };
    let (md, _) = djen::prazo_do_teor(&origem, data(2026, 4, 14), &Calendario::default());
    assert!(md.contains("Data mais segura"));
    assert!(md.contains("23/04/2026"));
    assert!(md.contains("20/04 Ponto facultativo (Ato Normativo TJES 176/2026)"));
    let (md, _) = djen::prazo_do_teor(&origem, data(2026, 3, 9), &Calendario::default());
    assert!(!md.contains("Data mais segura"));
}
