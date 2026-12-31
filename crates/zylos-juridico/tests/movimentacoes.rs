use chrono::NaiveDate;
use serde_json::Value;
use zylos_juridico::calendario::Calendario;
use zylos_juridico::movimentacoes::{impressao, sugerir, Movimentacao};

fn data_de(texto: &str) -> NaiveDate {
    NaiveDate::parse_from_str(texto, "%Y-%m-%d").expect("data do caso")
}

#[test]
fn casos_do_arquivo() {
    let texto = include_str!("dados/movimentacoes.jsonl");
    let mut erros: Vec<String> = Vec::new();
    for (linha, texto_linha) in texto.lines().enumerate() {
        if texto_linha.trim().is_empty() {
            continue;
        }
        let caso: Value = match serde_json::from_str(texto_linha) {
            Ok(v) => v,
            Err(e) => {
                erros.push(format!("linha {}: json inválido: {}", linha + 1, e));
                continue;
            }
        };
        let nome = caso["nome"].as_str().unwrap_or("");
        let teor = caso["teor"].as_str();
        let tribunal = caso["tribunal"].as_str().unwrap_or("TJES");
        let orgao = caso["orgao"].as_str().unwrap_or("1ª Vara Cível de Exemplo");
        let classe = caso["classe"]
            .as_str()
            .unwrap_or("Procedimento Comum Cível");
        let data_texto = caso["data"].as_str().unwrap_or("2026-03-06");
        let data = data_de(data_texto);
        let m = Movimentacao {
            nome,
            teor,
            tribunal,
            orgao,
            classe,
        };
        let cal = zylos_juridico::calendario::Calendario::default();
        let sugestao = sugerir(&m, data, &cal);
        let rotulo = format!("caso {} ({})", caso["caso"].as_str().unwrap_or("?"), nome);
        if let Some(tipo) = caso["tipo"].as_str() {
            let veio = serde_json::to_value(sugestao.tipo).expect("tipo vira texto");
            if veio != tipo {
                erros.push(format!("{}: tipo esperado {}, veio {}", rotulo, tipo, veio));
            }
        }
        let vencimentos: Vec<String> = sugestao
            .contas
            .iter()
            .filter(|c| c.terceiro.is_none())
            .map(|c| c.vencimento.format("%Y-%m-%d").to_string())
            .collect();
        let esperados: Vec<String> = caso["vence"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        if vencimentos != esperados {
            erros.push(format!(
                "{}: vencimentos esperados {:?}, vieram {:?}",
                rotulo, esperados, vencimentos
            ));
        }
        if let Some(artigos) = caso["artigos"].as_array() {
            for artigo in artigos {
                let Some(artigo) = artigo.as_str() else {
                    continue;
                };
                if !sugestao.contas.iter().any(|c| c.base.contains(artigo)) {
                    erros.push(format!(
                        "{}: nenhuma base contém o artigo {}",
                        rotulo, artigo
                    ));
                }
            }
        }
        let audiencias: Vec<String> = sugestao
            .audiencias
            .iter()
            .map(|a| a.data.to_string())
            .collect();
        let esperadas: Vec<&str> = caso["audiencia"].as_str().into_iter().collect();
        if audiencias != esperadas {
            erros.push(format!(
                "{rotulo}: audiências esperadas {esperadas:?}, vieram {audiencias:?}"
            ));
        }
        for conta in &sugestao.contas {
            if !conta.base.contains("art") {
                erros.push(format!("{}: base sem artigo: {:?}", rotulo, conta.base));
            }
        }
        if sugestao.calendario.is_empty() {
            erros.push(format!("{}: calendário vazio", rotulo));
        }
        if sugestao.contas.is_empty() {
            if sugestao.sem_sugestao.is_none() {
                erros.push(format!("{}: sem contas e sem motivo", rotulo));
            }
        } else {
            if sugestao.sem_sugestao.is_some() {
                erros.push(format!("{}: com contas e com sem_sugestao", rotulo));
            }
            match sugestao.avisos.first() {
                Some(primeiro) if primeiro.contains("confira") => {}
                _ => erros.push(format!(
                    "{}: primeiro aviso não manda conferir: {:?}",
                    rotulo, sugestao.avisos
                )),
            }
        }
    }
    assert!(erros.is_empty(), "{}", erros.join("\n"));
}

#[test]
fn impressao_estavel() {
    let base = impressao(
        "processo-a",
        1,
        "2026-03-06",
        Some(42),
        "Sentença proferida",
    );
    let com_espacos = impressao(
        "processo-a",
        1,
        "2026-03-06",
        Some(42),
        "  Sentença   proferida  ",
    );
    let com_caixa = impressao(
        "processo-a",
        1,
        "2026-03-06",
        Some(42),
        "SENTENÇA PROFERIDA",
    );
    assert_eq!(base, com_espacos);
    assert_eq!(base, com_caixa);
    let outra_data = impressao(
        "processo-a",
        1,
        "2026-03-07",
        Some(42),
        "Sentença proferida",
    );
    assert_ne!(base, outra_data);
    let outro_grau = impressao(
        "processo-a",
        2,
        "2026-03-06",
        Some(42),
        "Sentença proferida",
    );
    assert_ne!(base, outro_grau);
    let outro_processo = impressao(
        "processo-b",
        1,
        "2026-03-06",
        Some(42),
        "Sentença proferida",
    );
    assert_ne!(base, outro_processo);
}

#[test]
fn hora_da_audiencia_depois_de_dois_pontos() {
    let m = Movimentacao {
        nome: "Audiência designada: conciliação em 10/04/2026 às 14:30",
        ..Default::default()
    };
    let data = "2026-03-06".parse().unwrap();
    let s = sugerir(&m, data, &Calendario::default());
    assert_eq!(s.audiencias[0].hora.as_deref(), Some("14:30"));
}

/// Achados da rodada no PC de 26/12, com textos inventados: (nome, teor, juizado, vencimentos da
/// parte, o que a sugestão diz, o que ela não diz).
#[test]
fn prazo_de_outro_ou_de_outro_ato_sai_com_ressalva() {
    const RELATO: &str = "a frase parece relatório";
    const OUTRO_ATO: &str = "só corre depois de outro ato";
    const CITADO: &str = "é de quem vai ser citado";
    const FORA: &str = "não contei";
    type Caso = (
        &'static str,
        &'static str,
        bool,
        &'static [&'static str],
        &'static str,
        &'static str,
    );
    let casos: &[Caso] = &[
        ("Despacho", "Concedido o prazo de 10 dias no despacho anterior. Voltem conclusos.", false, &["2026-03-23"], RELATO, FORA),
        ("Despacho", "O autor afirma que lhe foi dado prazo de 10 dias.", false, &["2026-03-23"], RELATO, FORA),
        ("Despacho", "Foi fixado prazo de 10 dias para a juntada, mas agora intime-se o autor para pagar as custas em 5 dias.", false, &["2026-03-16", "2026-03-23"], RELATO, FORA),
        ("Despacho", "Foi fixado prazo de 10 dias para a juntada.", false, &["2026-03-23"], RELATO, FORA),
        ("Despacho", "O réu deixou transcorrer o prazo de 10 dias. Voltem conclusos.", false, &[], FORA, RELATO),
        ("Despacho", "O réu deixou transcorrer o prazo de 10 dias, intime-se o autor para falar em 5 dias.", false, &["2026-03-16", "2026-03-23"], "5 dias", FORA),
        ("Intimação", "Defiro a tutela de urgência. Nesse sentido a jurisprudência. ACÓRDÃO DO TRIBUNAL de Exemplo. Agravo interno provido. Citem-se e intimem-se.", true, &[], "leia o ato", "inominado"),
        ("Intimação", "Nesse sentido decidiu, por unanimidade, a Turma de Exemplo. Defiro a liminar. Cite-se.", true, &[], "leia o ato", "inominado"),
        ("Intimação", "Relatório. O juiz disse: indefiro a tutela. ACÓRDÃO. Acordam os juízes da Turma em negar provimento.", false, &["2026-03-16", "2026-03-30"], "recurso especial", "agravo"),
        ("Decisão", "Embargos de declaração conhecidos e rejeitados, mantendo a sentença.", false, &["2026-03-16", "2026-03-30"], "recurso contra a decisão embargada", "agravo"),
        ("Decisão", "Ficam rejeitados os embargos declaratórios, mantida a sentença.", false, &["2026-03-16", "2026-03-30"], "recurso contra a decisão embargada", "agravo"),
        ("Despacho", "O perito entregará o laudo em 30 dias.", false, &[], "dado a «perito»", FORA),
        ("Despacho", "O laudo pericial deverá ser entregue no prazo de 30 dias.", false, &[], "dado a «perito»", FORA),
        ("Despacho", "Com a entrega do laudo, manifestem-se em 10 dias.", false, &["2026-03-23", "2026-03-30"], "10 dias", "dado a"),
        ("Despacho", "Havendo interposição de recurso, intime-se o recorrido para resposta em 10 dias.", false, &["2026-03-23"], OUTRO_ATO, FORA),
        ("Despacho", "Havendo recurso, intime-se a parte contrária para contrarrazões.", false, &["2026-03-30"], OUTRO_ATO, FORA),
        ("Intimação", "Cite(m)-se e intime(m)-se para resposta em 10 dias.", true, &["2026-03-23"], CITADO, FORA),
        ("Intimação", "CITE (m)-se o réu para contestar em 15 dias.", false, &["2026-03-30"], CITADO, FORA),
        ("Citação", "Responda em 15 dias.", false, &["2026-03-30"], CITADO, FORA),
        ("Sentença", "Nesse sentido: a jurisprudência. ACÓRDÃO DO TRIBUNAL DE ORIGEM MANTIDO por unanimidade. Agravo a que se nega provimento. Ante o exposto, JULGO PROCEDENTE o pedido.", false, &["2026-03-16", "2026-03-30"], "apelação", "recurso especial"),
        ("Intimação", "Ementa de exemplo. ACÓRDÃO. Decidem, por unanimidade, manter a sentença. Relatório: o juiz disse \"julgo procedente o pedido\". Voto: nego provimento ao recurso.", false, &["2026-03-16", "2026-03-30"], "recurso especial", "apelação, "),
    ];
    let mut erros = Vec::new();
    for (nome, teor, juizado, vence, diz, nao_diz) in casos {
        let m = Movimentacao {
            nome,
            teor: Some(teor),
            tribunal: "TJES",
            orgao: if *juizado {
                "1º Juizado Especial Cível de Exemplo"
            } else {
                "1ª Vara Cível de Exemplo"
            },
            classe: if *juizado {
                "Procedimento do Juizado Especial Cível"
            } else {
                "Procedimento Comum Cível"
            },
        };
        let s = sugerir(&m, data_de("2026-03-06"), &Calendario::default());
        let datas: Vec<String> = s
            .contas
            .iter()
            .filter(|c| c.terceiro.is_none())
            .map(|c| c.vencimento.to_string())
            .collect();
        let tudo = serde_json::to_string(&s).expect("vira JSON");
        if datas != *vence || !tudo.contains(diz) || tudo.contains(nao_diz) {
            erros.push(format!("{teor}\n  {datas:?}\n  {tudo}"));
        }
    }
    assert!(erros.is_empty(), "{}", erros.join("\n"));
}

#[test]
fn condicao_na_frase_anterior_marca_o_prazo_que_a_continua() {
    const CREDOR: &str = "Intime-se o devedor para pagar no prazo de 15 dias úteis. Não havendo o pagamento, façam-se as anotações. Ao credor para atualizar o cálculo no prazo de 05 dias úteis.";
    let casos = [
        (CREDOR, vec![(5, true), (15, false)]),
        ("Pague o executado em 15 dias. Decorrido o prazo, certifique-se. Vista ao exequente em 5 dias.", vec![(5, true), (15, false)]),
        // Sem prazo antes, a condição conta o que já passou.
        ("Decorrido o prazo sem resposta, decreto a revelia. Ao autor para dizer as provas em 5 dias.", vec![(5, false)]),
        ("Intime-se o réu em 15 dias. Não havendo preliminares, dou o feito por saneado. Ao autor para as provas em 5 dias.", vec![(5, false), (15, false)]),
        ("Intime-se o réu em 15 dias. Não havendo o pagamento, anote-se. Intimem-se as partes da perícia em 5 dias.", vec![(5, false), (15, false)]),
    ];
    for (teor, esperado) in casos {
        let mut achados: Vec<(u32, bool)> =
            zylos_juridico::prazo_escrito::achar(&zylos_juridico::prazo_escrito::limpar(teor))
                .iter()
                .map(|e| (e.quantidade, e.depois))
                .collect();
        achados.sort_unstable();
        assert_eq!(achados, esperado, "{teor}");
    }
    let m = Movimentacao {
        nome: "Despacho",
        teor: Some(CREDOR),
        tribunal: "TJES",
        orgao: "1ª Vara Cível de Exemplo",
        classe: "Cumprimento de Sentença",
    };
    let s = sugerir(&m, data_de("2026-03-06"), &Calendario::default());
    let tudo = serde_json::to_string(&s).expect("vira JSON");
    assert_eq!(
        tudo.matches("só corre depois de outro ato").count(),
        1,
        "{tudo}"
    );
    assert_eq!(s.contas.len(), 2, "{tudo}");
}

#[test]
fn na_frase_que_conta_e_manda_so_o_prazo_antigo_leva_a_ressalva() {
    let casos = [
        ("Foi fixado prazo de 10 dias para a juntada, mas agora intime-se o autor para pagar as custas em 5 dias.", vec![(5, false), (10, true)]),
        ("O autor foi intimado para juntar o contrato em 10 dias, e agora concedo mais 5 dias.", vec![(5, false), (10, true)]),
        ("Foi deferida a prova, e o autor deve apresentar documentos em 10 dias.", vec![(10, false)]),
        ("Intime-se o autor para pagar as custas em 5 dias.", vec![(5, false)]),
    ];
    for (teor, espera) in casos {
        let m = Movimentacao {
            nome: "Despacho",
            teor: Some(teor),
            tribunal: "TJES",
            orgao: "1ª Vara Cível de Exemplo",
            classe: "Procedimento Comum Cível",
        };
        let s = sugerir(&m, data_de("2026-03-06"), &Calendario::default());
        let mut veio: Vec<(i64, bool)> = s
            .contas
            .iter()
            .filter_map(|c| {
                let dias = c.como.split_whitespace().next()?.parse().ok()?;
                Some((dias, c.como.contains("parece relatório")))
            })
            .collect();
        veio.sort_unstable();
        assert_eq!(veio, espera, "{teor}: {:?}", s.contas);
    }
}
