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
