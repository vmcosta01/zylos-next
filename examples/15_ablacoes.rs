//! 15 — Ablações do harness (F40.11): as mesmas tarefas com o harness completo e sem um
//! componente por vez (juiz de objetivo, verificação antes de parar, observações antigas,
//! experiência, catálogo da memória, limites do ambiente, juiz de risco).
//!
//! `cargo run -p zylos-exemplos --example 15_ablacoes`
//!
//! Cada execução vira uma linha no registro JSONL (`ZYLOS_ABLACAO_SAIDA`, padrão
//! `target/ablacoes.jsonl`, sempre acrescentando) e o relatório lê o registro inteiro, então
//! rodadas de modelos e dias diferentes se somam. Só se conclui que um componente ajuda ou
//! atrapalha com 20 ou mais execuções por braço e intervalo de confiança fora do zero.
//!
//! Sem `ZYLOS_BOT`, um roteiro faz o papel do modelo e o CI confere o caminho (8 braços, todas
//! certas, registro lido de volta). Com `ZYLOS_BOT`: `ZYLOS_ABLACAO_REPETICOES` (padrão 2, que
//! dá 20 por braço) e `ZYLOS_ABLACAO_SEM=pre_parada,juiz_objetivo` para rodar só alguns braços.

use std::io::Write;
use std::sync::Arc;
use std::time::Instant;

use tokio_util::sync::CancellationToken;
use zylos_agente::ablacao::{self, Componente, Medida};
use zylos_agente::{EstadoExecucao, PedidoExecucao};
use zylos_exemplos::{
    agente, cerebro, limites, modelo_real, ultimo_resultado, CerebroRoteiro, Volta,
};
use zylos_ferramentas::Registro;
use zylos_pensar::conversa::Mensagem;

/// (enunciado, expressão, resposta certa).
const TAREFAS: [(&str, &str, f64); 10] = [
    ("Quanto é 1234 vezes 56?", "1234*56", 69104.0),
    (
        "Quanto dá 98765 menos 4321, dividido por 4?",
        "(98765-4321)/4",
        23611.0,
    ),
    ("Qual é a raiz quadrada de 15129?", "sqrt(15129)", 123.0),
    ("Quanto é 2 elevado a 20?", "2^20", 1048576.0),
    ("Quanto é 17% de 2350?", "2350*17/100", 399.5),
    (
        "Some 345, 678 e 912 e multiplique por 3.",
        "(345+678+912)*3",
        5805.0,
    ),
    (
        "Quanto é 7 fatorial (7*6*5*4*3*2*1)?",
        "7*6*5*4*3*2*1",
        5040.0,
    ),
    ("Quanto é 1000 dividido por 8, mais 37?", "1000/8+37", 162.0),
    ("Qual o resto de 12345 dividido por 97?", "12345%97", 26.0),
    ("Quanto é 3,5 vezes 4,2 vezes 10?", "3.5*4.2*10", 147.0),
];

const SISTEMA: &str = "Use matematica.calcular para qualquer conta (não faça de cabeça) e \
termine com uma frase curta que traz o número pedido.";

fn certo(resposta: &str, esperado: f64) -> bool {
    // Aceita "1.048.576", "1,048,576", "399,5" e "399.5".
    resposta
        .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',' || c == '-'))
        .map(|s| s.trim_matches(|c| c == '.' || c == ','))
        .filter(|s| s.chars().any(|c| c.is_ascii_digit()))
        .flat_map(|s| {
            [
                s.replace('.', "").replace(',', "."),
                s.replace(',', ""),
                s.to_string(),
            ]
        })
        .filter_map(|s| s.parse::<f64>().ok())
        .any(|x| (x - esperado).abs() < 0.01)
}

#[test]
fn le_numeros_em_varios_formatos() {
    assert!(certo("O resultado é 1.048.576.", 1048576.0));
    assert!(certo("dá 1,048,576", 1048576.0));
    assert!(certo("17% de 2350 é 399,5", 399.5));
    assert!(!certo("dá 400", 399.5));
}

/// O roteiro: calcula a expressão da tarefa e responde com o resultado.
fn roteiro() -> Arc<CerebroRoteiro> {
    CerebroRoteiro::novo(|ms: &[Mensagem]| {
        if let Some(r) = ultimo_resultado(ms) {
            return Volta::Texto(format!("O resultado é {}.", r.trim()));
        }
        let pedido = format!("{ms:?}");
        let expr = TAREFAS
            .iter()
            .find(|(t, _, _)| pedido.contains(t))
            .map_or("0", |(_, e, _)| e);
        Volta::Ferramenta {
            nome: "matematica.calcular".into(),
            argumentos: serde_json::json!({ "expressao": expr }),
        }
    })
}

fn bracos() -> Vec<Option<Componente>> {
    let escolhidos = std::env::var("ZYLOS_ABLACAO_SEM").unwrap_or_default();
    let mut v = vec![None];
    v.extend(
        Componente::TODOS
            .into_iter()
            .filter(|c| {
                escolhidos.trim().is_empty() || escolhidos.split(',').any(|e| e.trim() == c.nome())
            })
            .map(Some),
    );
    v
}

#[tokio::main]
async fn main() {
    let repeticoes: usize = std::env::var("ZYLOS_ABLACAO_REPETICOES")
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(if modelo_real() { 2 } else { 1 });
    let saida =
        std::env::var("ZYLOS_ABLACAO_SAIDA").unwrap_or_else(|_| "target/ablacoes.jsonl".into());
    let modelo = {
        let c = cerebro(roteiro());
        format!("{}/{}", c.provedor(), c.modelo())
    };
    let mut novas = Vec::new();
    for sem in bracos() {
        for rep in 0..repeticoes {
            for (i, (tarefa, _, esperado)) in TAREFAS.iter().enumerate() {
                let r = roteiro();
                let c = cerebro(r.clone());
                let a = ablacao::aplicar(agente(r, Registro::com_embutidas()), sem, c);
                let t = Instant::now();
                let e = a
                    .executar(
                        PedidoExecucao {
                            espaco_modo: Default::default(),
                            bot: "ablacao".into(),
                            sistema: SISTEMA.into(),
                            tarefa: (*tarefa).into(),
                            historico: vec![],
                            limites: limites(),
                            aprovacao: Default::default(),
                            conversa_id: None,
                        },
                        CancellationToken::new(),
                    )
                    .await;
                let acertou = e.estado == EstadoExecucao::Concluida
                    && certo(e.resposta.as_deref().unwrap_or(""), *esperado);
                novas.push(Medida {
                    modelo: modelo.clone(),
                    sem,
                    tarefa: format!("t{}#{rep}", i + 1),
                    acertou,
                    falsas_conclusoes: zylos_agente::conclusao::falsas_conclusoes(&e),
                    tokens: e.gasto.tokens_entrada + e.gasto.tokens_saida,
                    custo_usd: e.gasto.custo_usd,
                    segundos: t.elapsed().as_secs_f64(),
                    voltas: e
                        .passos
                        .iter()
                        .filter(|p| p.tipo == zylos_agente::TipoPasso::Pensamento)
                        .count() as u32,
                });
            }
        }
        println!(
            "{:<20} {}/{} certas",
            sem.map_or("completo", Componente::nome),
            novas.iter().filter(|m| m.sem == sem && m.acertou).count(),
            repeticoes * TAREFAS.len()
        );
    }
    if let Some(p) = std::path::Path::new(&saida).parent() {
        let _ = std::fs::create_dir_all(p);
    }
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&saida)
        .unwrap_or_else(|e| panic!("não abriu {saida}: {e}"));
    for m in &novas {
        writeln!(f, "{}", ablacao::linha_jsonl(m)).unwrap_or_else(|e| panic!("não gravou: {e}"));
    }
    drop(f);
    let texto = std::fs::read_to_string(&saida).unwrap_or_default();
    let (todas, ruins) = ablacao::ler_jsonl(&texto);
    let resumos = ablacao::resumir(&todas);
    println!(
        "\nregistro {saida}: {} medidas ({ruins} linhas ilegíveis)\n",
        todas.len()
    );
    println!(
        "{}",
        ablacao::tabela(&resumos, &ablacao::comparar(&resumos))
    );

    if !modelo_real() {
        // O caminho inteiro: 8 braços, todas certas com o roteiro e o registro lido de volta.
        assert_eq!(
            novas.len(),
            8 * TAREFAS.len(),
            "um braço completo e sete ablações"
        );
        assert!(
            novas.iter().all(|m| m.acertou),
            "o roteiro acerta em todos os braços"
        );
        assert!(todas.len() >= novas.len() && ruins == 0);
    }
}
