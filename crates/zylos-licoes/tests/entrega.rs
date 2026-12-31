//! Aceite da 90.3: tarefas escritas por um modelo que não viu os sinais, com a lição esperada
//! anotada antes. Formato de `tarefas.txt`: lição|papel|tarefa|arquivos.
use zylos_licoes::{Caderno, Papel, LIMITE_DO_BLOCO};

#[test]
fn a_licao_certa_chega_em_18_de_20_tarefas() {
    let caderno = Caderno::embutido().unwrap();
    let mut faltou = Vec::new();
    let mut total = 0;
    for linha in include_str!("tarefas.txt").lines() {
        let [esperada, papel, tarefa, arquivos] =
            linha.split('|').collect::<Vec<_>>().try_into().unwrap();
        let papel = match papel {
            "coordena" => Papel::Coordena,
            "programa" => Papel::Programa,
            outro => panic!("papel {outro}"),
        };
        let arquivos: Vec<&str> = arquivos.split(',').filter(|a| !a.is_empty()).collect();
        let licao = caderno.licoes().iter().find(|l| l.id == esperada).unwrap();
        let bloco = caderno.bloco(papel, tarefa, &arquivos).unwrap_or_default();
        assert!(bloco.chars().count() <= LIMITE_DO_BLOCO);
        total += 1;
        if !bloco.contains(&licao.evitar) {
            let vieram = caderno.escolher(papel, tarefa, &arquivos);
            faltou.push((esperada, vieram.iter().map(|l| &l.id).collect::<Vec<_>>()));
        }
    }
    assert_eq!(total, 20);
    assert!(total - faltou.len() >= 18, "faltaram: {faltou:#?}");
}

/// Controle: tarefas comuns, de outro tipo de sistema, recebem no máximo uma ou outra lição geral.
#[test]
fn tarefa_comum_quase_nao_recebe_licao() {
    let caderno = Caderno::embutido().unwrap();
    let mut entregues = 0;
    for linha in include_str!("controle.txt").lines() {
        let (tarefa, arquivo) = linha.split_once('|').unwrap();
        let vieram = caderno.escolher(Papel::Programa, tarefa, &[arquivo]);
        entregues += vieram.len();
        assert!(vieram.len() <= 2, "{tarefa}: {vieram:?}");
    }
    assert!(entregues <= 20, "{entregues} lições em 20 tarefas comuns");
}
