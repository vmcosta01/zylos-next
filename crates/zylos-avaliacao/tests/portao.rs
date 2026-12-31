//! Testes do portão com execuções construídas por `serde_json::json!`.

use serde_json::json;
use zylos_agente::Execucao;
use zylos_avaliacao::{
    avaliadores_padrao, avaliar_portao, Avaliador, FalhaGate, Nota, Politica, SucessoFerramentas,
};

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
        teto_tokens: 200_000,
    };
    assert_eq!(
        f.explicar(),
        "custo alto: US$ 0,84 (teto US$ 0,50) na execução abc"
    );
}

#[test]
fn uma_repeticao_alem_do_maximo_ja_falha() {
    // Máximo padrão 2; a mesma chamada 4 vezes = 3 repetições. Antes a nota dava 0,5
    // exatos e passava no piso (que compara com `<`).
    let passo = || ("ler_arquivo".into(), json!({ "caminho": "/mesmo" }), false);
    let e = exec("tres", vec![passo(), passo(), passo(), passo()], Some(0.10));
    let v = avaliar_portao(&[e], &avaliadores_padrao(), &Politica::default());
    assert!(notas_de(&v, "trabalho_repetido") < 0.5);
    assert!(!v.passou());
}

#[test]
fn primeiro_erro_sozinho_nao_e_sem_progresso() {
    let passos = vec![
        ("ler_arquivo".into(), json!({ "caminho": "/a" }), true),
        ("ler_arquivo".into(), json!({ "caminho": "/b" }), false),
    ];
    let e = exec("um_erro", passos, Some(0.10));
    let v = avaliar_portao(&[e], &avaliadores_padrao(), &Politica::default());
    assert!((notas_de(&v, "sem_progresso") - 1.0).abs() < f64::EPSILON);
}

#[test]
fn janela_da_falha_vem_do_avaliador() {
    let passos: Vec<(String, serde_json::Value, bool)> = (0..3)
        .map(|i| {
            (
                "ler_arquivo".into(),
                json!({ "caminho": format!("/p{i}") }),
                true,
            )
        })
        .collect();
    let e = exec("janela", passos, Some(0.10));
    let avaliadores: Vec<Box<dyn Avaliador>> =
        vec![Box::new(zylos_avaliacao::SemProgresso { janela: 3 })];
    let v = avaliar_portao(&[e], &avaliadores, &Politica::default());
    assert!(v
        .falhas
        .iter()
        .any(|f| matches!(f, FalhaGate::SemProgresso { janela: 3, .. })));
}

struct Novo;
impl Avaliador for Novo {
    fn nome(&self) -> &'static str {
        "novo"
    }
    fn avaliar(&self, _e: &Execucao) -> Nota {
        Nota {
            avaliador: "novo",
            valor: f64::NAN,
            medido: json!({}),
            detalhe: String::new(),
            nao_medido: false,
        }
    }
}

#[test]
fn avaliador_desconhecido_vira_nota_baixa_e_nan_falha() {
    let e = exec("nan", vec![], Some(0.10));
    let politica = Politica {
        pisos: vec![("novo", 0.5)],
    };
    let v = avaliar_portao(&[e], &[Box::new(Novo) as Box<dyn Avaliador>], &politica);
    assert!(!v.passou());
    assert!(v
        .falhas
        .iter()
        .any(|f| matches!(f, FalhaGate::NotaBaixa { avaliador, .. } if avaliador == "novo")));
}

#[test]
fn minimo_do_avaliador_sobe_o_piso() {
    // 2 de 3 sem erro = 0,67: passa no piso 0,5 da política, falha com minimo 0,8.
    let passos = vec![
        ("a".into(), json!({}), false),
        ("b".into(), json!({}), false),
        ("c".into(), json!({}), true),
    ];
    let e = exec("minimo", passos, Some(0.10));
    let exigente: Vec<Box<dyn Avaliador>> = vec![Box::new(SucessoFerramentas { minimo: 0.8 })];
    let v = avaliar_portao(&[e], &exigente, &Politica::default());
    assert!(v
        .falhas
        .iter()
        .any(|f| matches!(f, FalhaGate::FerramentasFalhando { .. })));
}

/// 96.7: sem nenhuma chamada não há taxa de sucesso: nem acerto, nem erro, e o relatório diz.
#[test]
fn sem_ferramenta_nao_conta_como_acerto() {
    let e = exec("vazia", vec![], Some(0.10));
    let v = avaliar_portao(&[e], &avaliadores_padrao(), &Politica::default());
    assert!(v.passou(), "{:?}", v.falhas);
    assert_eq!(v.nao_medidos.len(), 1);
    let texto = v.relatorio();
    assert!(texto.contains("=não medido"), "{texto}");
    assert!(texto.contains("na execução vazia"), "{texto}");
}

#[test]
fn explicar_custo_por_tokens_fala_do_teto_de_tokens() {
    let f = FalhaGate::CustoAlto {
        execucao: "abc".into(),
        usd: None,
        tokens: 300_000,
        teto_usd: 0.50,
        teto_tokens: 200_000,
    };
    assert_eq!(
        f.explicar(),
        "custo alto: 300000 tokens sem custo em USD (teto 200000 tokens) na execução abc"
    );
}

/// 63.17: avaliador esperado pela política que não rodou reprova o portão.
#[test]
fn avaliador_esperado_que_nao_rodou_reprova() {
    let e: Execucao = serde_json::from_value(serde_json::json!({
        "id": "x1", "bot": "b", "tenant": "t", "dono": "d",
        "conversa_id": null, "tarefa": "tarefa", "estado": "concluida",
        "motivo_fim": null, "resposta": null, "erro": null,
        "sistema": "", "mensagens": [], "passos": [], "pendentes": [],
        "limites": zylos_agente::Limites::default(), "aprovacao": {},
        "gasto": zylos_agente::Gasto::default(),
        "criada_em": "2026-01-01T00:00:00Z", "atualizada_em": "2026-01-01T00:00:00Z",
        "ultima_assinatura": null, "repeticoes": 0, "rejeicoes_objetivo": 0
    }))
    .unwrap();
    let mut so_tres = avaliadores_padrao();
    so_tres.retain(|a| a.nome() != zylos_avaliacao::SUCESSO_FERRAMENTAS);
    let v = avaliar_portao(std::slice::from_ref(&e), &so_tres, &Politica::default());
    assert!(!v.passou());
    let f = v
        .falhas
        .iter()
        .find(|f| matches!(f, FalhaGate::VerificadorAusente { .. }))
        .expect("falha de verificador ausente");
    assert!(f
        .explicar()
        .starts_with("verificador ausente: sucesso_ferramentas"));
    // Com todos, a mesma execução passa.
    let v = avaliar_portao(&[e], &avaliadores_padrao(), &Politica::default());
    assert!(v.passou(), "{}", v.relatorio());
}

/// Defeito 241: a pessoa pede uma conta sobre as 10 páginas e o modelo roda dois programas
/// diferentes (a conta e a conferência). As leituras de dentro são as mesmas, mas não é laço.
#[test]
fn paginas_relidas_por_outro_programa_nao_sao_repeticao() {
    let rodar = |codigos: &[&str], paginas: &[u32]| {
        let mut passos = Vec::new();
        for codigo in codigos {
            let pai = passos.len() as u32 + 1;
            let args = json!({ "codigo": codigo });
            passos.push(passo_ferramenta(pai, "programa.executar", args, false));
            for pagina in paginas {
                let numero = passos.len() as u32 + 1;
                let args = json!({ "pagina": pagina });
                let mut p = passo_ferramenta(numero, "loja.listar", args, false);
                p["detalhe"]["pai"] = json!(pai);
                passos.push(p);
            }
        }
        let mut e = exec("programas", vec![], Some(0.10));
        e.passos = serde_json::from_value(json!(passos)).expect("passos válidos");
        avaliar_portao(&[e], &avaliadores_padrao(), &Politica::default())
    };
    let todas: Vec<u32> = (1..=10).collect();

    let v = rodar(&["conta()", "confere()"], &todas);
    assert!(v.passou(), "falhas: {:?}", v.falhas);

    let repetiu = |v: &zylos_avaliacao::Veredito| {
        v.falhas
            .iter()
            .any(|f| matches!(f, FalhaGate::TrabalhoRepetido { .. }))
    };
    // O mesmo programa de novo, ou a mesma página dentro de um programa só, continua reprovando.
    assert!(repetiu(&rodar(&["conta()", "conta()"], &todas)));
    assert!(repetiu(&rodar(&["conta()"], &[1; 10])));
}

/// Defeito 241: um programa que errou, com as chamadas que ele fez por dentro, é um tropeço só;
/// quatro programas errados seguidos continuam reprovando.
#[test]
fn programa_que_errou_conta_uma_vez_no_sem_progresso() {
    let rodar = |errados: usize| {
        let mut passos = Vec::new();
        for i in 0..errados {
            let pai = passos.len() as u32 + 1;
            let args = json!({ "codigo": format!("tentativa {i}") });
            passos.push(passo_ferramenta(pai, "programa.executar", args, true));
            for pagina in 0..4 {
                let numero = passos.len() as u32 + 1;
                let args = json!({ "pag": pagina });
                let mut p = passo_ferramenta(numero, "loja.listar", args, true);
                p["detalhe"]["pai"] = json!(pai);
                passos.push(p);
            }
        }
        let mut e = exec("programas", vec![], Some(0.10));
        e.passos = serde_json::from_value(json!(passos)).expect("passos válidos");
        avaliar_portao(&[e], &avaliadores_padrao(), &Politica::default())
            .falhas
            .iter()
            .any(|f| matches!(f, FalhaGate::SemProgresso { .. }))
    };
    assert!(!rodar(1));
    assert!(rodar(4));
}

/// Defeito 335: dez páginas pedidas juntas, todas com o mesmo erro, são um tropeço só; o mesmo
/// erro volta após volta continua reprovando, e uma chamada boa na volta conta como progresso.
#[test]
fn chamadas_da_mesma_volta_contam_uma_vez_no_sem_progresso() {
    let medir = |voltas: usize, por_volta: usize, uma_boa: bool| {
        let mut passos = Vec::new();
        for v in 0..voltas {
            let mut pensar = passo_ferramenta(passos.len() as u32 + 1, "", json!({}), false);
            pensar["tipo"] = json!("pensamento");
            pensar["detalhe"] = json!({});
            passos.push(pensar);
            for c in 0..por_volta {
                let args = json!({ "chave": c, "de": v });
                let erro = !(uma_boa && c == 0);
                let numero = passos.len() as u32 + 1;
                passos.push(passo_ferramenta(numero, "contexto.recuperar", args, erro));
            }
        }
        let mut e = exec("voltas", vec![], Some(0.10));
        e.passos = serde_json::from_value(json!(passos)).expect("passos válidos");
        let v = avaliar_portao(&[e], &avaliadores_padrao(), &Politica::default());
        notas_de(&v, "sem_progresso")
    };
    assert_eq!(medir(1, 10, false), 1.0);
    assert_eq!(medir(6, 1, false), 0.0);
    assert_eq!(medir(6, 10, false), 0.0);
    assert_eq!(medir(6, 10, true), 1.0);
}
