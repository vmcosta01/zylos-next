//! Testes do portão com execuções construídas por `serde_json::json!`.

use serde_json::json;
use zylos_agente::Execucao;
use zylos_avaliacao::{avaliadores_padrao, avaliar_portao, FalhaGate, Nota, Politica};

/// Monta um passo de ferramenta dentro do `json!`.
fn passo_ferramenta(
    numero: u32,
    nome: &str,
    argumentos: serde_json::Value,
    erro: bool,
) -> serde_json::Value {
    json!({
        "numero": numero,
        "tipo": "ferramenta",
        "inicio": "2026-01-01T00:00:00Z",
        "fim": "2026-01-01T00:00:01Z",
        "custo_usd": null,
        "detalhe": {
            "id_chamada": format!("c{}", numero),
            "nome": nome,
            "argumentos": argumentos,
            "erro": erro,
            "duracao_s": 0.1
        }
    })
}

/// Execução completa partindo de `json!` com todos os campos do struct.
fn exec(id: &str, passos: Vec<(String, serde_json::Value, bool)>, custo: Option<f64>) -> Execucao {
    let passos_json: Vec<serde_json::Value> = passos
        .into_iter()
        .enumerate()
        .map(|(i, (nome, argumentos, erro))| {
            passo_ferramenta(i as u32 + 1, &nome, argumentos, erro)
        })
        .collect();
    serde_json::from_value(json!({
        "id": id,
        "bot": "zylos",
        "tenant": "padrao",
        "dono": "dono",
        "conversa_id": null,
        "tarefa": "tarefa de exemplo",
        "estado": "concluida",
        "motivo_fim": null,
        "resposta": Some("feito"),
        "erro": null,
        "sistema": "",
        "mensagens": [],
        "passos": passos_json,
        "pendentes": [],
        "limites": zylos_agente::Limites::default(),
        "aprovacao": {},
        "gasto": zylos_agente::Gasto {
            tokens_entrada: 100,
            tokens_saida: 50,
            custo_usd: custo,
            ..Default::default()
        },
        "criada_em": "2026-01-01T00:00:00Z",
        "atualizada_em": "2026-01-01T00:00:05Z",
        "ultima_assinatura": null,
        "repeticoes": 0,
        "rejeicoes_objetivo": 0
    }))
    .expect("execução de teste válida")
}

fn notas_de(veredito: &zylos_avaliacao::Veredito, avaliador: &str) -> f64 {
    veredito
        .notas
        .iter()
        .flat_map(|(_, ns)| ns)
        .find(|n: &&Nota| n.avaliador == avaliador)
        .map(|n| n.valor)
        .unwrap_or(1.0)
}

#[test]
fn caso_1_execucao_limpa_passa() {
    let e = exec(
        "limpa",
        vec![
            ("ler_arquivo".into(), json!({ "caminho": "/a" }), false),
            (
                "escrever_arquivo".into(),
                json!({ "caminho": "/b", "conteudo": "x" }),
                false,
            ),
        ],
        Some(0.10),
    );
    let v = avaliar_portao(&[e], &avaliadores_padrao(), &Politica::default());
    assert!(v.passou(), "falhas: {:?}", v.falhas);
}

#[test]
fn caso_2_custo_alto_falha_com_custo_alto() {
    let e = exec("cara", vec![], Some(1.20));
    let v = avaliar_portao(&[e], &avaliadores_padrao(), &Politica::default());
    assert!(!v.passou());
    assert!(v
        .falhas
        .iter()
        .any(|f| matches!(f, FalhaGate::CustoAlto { usd: Some(u), .. } if (*u - 1.20).abs() < f64::EPSILON)));
}

#[test]
fn caso_3_mesma_chamada_cinco_vezes_falha_com_trabalho_repetido() {
    let passo = || ("ler_arquivo".into(), json!({ "caminho": "/mesmo" }), false);
    let e = exec(
        "repetida",
        vec![passo(), passo(), passo(), passo(), passo()],
        Some(0.10),
    );
    let v = avaliar_portao(&[e], &avaliadores_padrao(), &Politica::default());
    assert!(!v.passou());
    assert!(v
        .falhas
        .iter()
        .any(|f| matches!(f, FalhaGate::TrabalhoRepetido { repeticoes: 4, .. })));
    assert!(notas_de(&v, "trabalho_repetido") < 0.5);
}

#[test]
fn caso_4_sete_erros_seguidos_falha_com_sem_progresso() {
    let passos: Vec<(String, serde_json::Value, bool)> = (0..7)
        .map(|i| {
            (
                "ler_arquivo".into(),
                json!({ "caminho": format!("/p{}", i) }),
                true,
            )
        })
        .collect();
    let e = exec("sem_progresso", passos, Some(0.10));
    let v = avaliar_portao(&[e], &avaliadores_padrao(), &Politica::default());
    assert!(!v.passou());
    assert!(v.falhas.iter().any(|f| matches!(
        f,
        FalhaGate::SemProgresso {
            chamadas_seguidas: 7,
            ..
        }
    )));
}

#[test]
fn caso_5_vinte_leituras_diferentes_passa_sem_falso_positivo() {
    let passos: Vec<(String, serde_json::Value, bool)> = (0..20)
        .map(|i| {
            (
                "ler_arquivo".into(),
                json!({ "caminho": format!("/p{}", i) }),
                false,
            )
        })
        .collect();
    let e = exec("leituras", passos, Some(0.10));
    let v = avaliar_portao(&[e], &avaliadores_padrao(), &Politica::default());
    assert!(v.passou(), "falhas: {:?}", v.falhas);
    assert!(notas_de(&v, "sem_progresso") > 0.5);
    assert!(notas_de(&v, "trabalho_repetido") > 0.5);
}

#[test]
fn explicar_do_custo_tem_texto_exato() {
    let f = FalhaGate::CustoAlto {
        execucao: "abc".into(),
        usd: Some(0.84),
        tokens: 10_000,
        teto_usd: 0.50,
    };
    assert_eq!(
        f.explicar(),
        "custo alto: US$ 0,84 (teto US$ 0,50) na execução abc"
    );
}
