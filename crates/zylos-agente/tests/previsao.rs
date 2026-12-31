use std::fs;
use std::path::PathBuf;

use zylos_agente::previsao::{prever, Caso};

fn carregar() -> Vec<Caso> {
    let caminho = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/dados/previsao.jsonl");
    let texto = fs::read_to_string(&caminho).expect("ler o histórico guardado");
    texto
        .lines()
        .filter(|linha| !linha.trim().is_empty())
        .map(|linha| {
            let valor: serde_json::Value =
                serde_json::from_str(linha).expect("linha válida do histórico");
            Caso {
                tarefa: valor["tarefa"].as_str().expect("tarefa").to_string(),
                segundos: valor["segundos"].as_f64().expect("segundos"),
            }
        })
        .collect()
}

#[test]
fn historico_guardado_tem_70_casos() {
    assert_eq!(carregar().len(), 70);
}

#[test]
fn previsao_acerta_70_por_cento_dos_casos() {
    let historico = carregar();
    let mut com_previsao = 0;
    let mut dentro = 0;
    let mut estreitas = 0;
    for (i, caso) in historico.iter().enumerate() {
        let resto: Vec<Caso> = historico
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, c)| c.clone())
            .collect();
        let Some(faixa) = prever(&resto, &caso.tarefa) else {
            continue;
        };
        com_previsao += 1;
        if caso.segundos >= faixa.de_s as f64 && caso.segundos <= faixa.ate_s as f64 {
            dentro += 1;
        }
        if faixa.ate_s <= 4 * faixa.de_s.max(1) {
            estreitas += 1;
        }
    }
    assert!(
        com_previsao * 5 >= historico.len() * 4,
        "ao menos 80% dos casos têm previsão: {com_previsao} de {}",
        historico.len()
    );
    assert!(
        dentro * 10 >= historico.len() * 7,
        "ao menos 70% de todos dentro da faixa: {dentro} ({com_previsao} com previsão)"
    );
    assert!(
        estreitas * 2 >= com_previsao,
        "em ao menos metade a faixa é estreita: {estreitas} de {com_previsao}"
    );
}
