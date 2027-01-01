//! 25 — O que a ferramenta responde ao modelo (F80.8): mede antes e depois.
//!
//! `cargo run -p zylos-exemplos --example 25_respostas_ferramentas`
//!
//! Sem `ZYLOS_BOT`, roda os 11 cenários de `comum/f80_cenarios.rs` com um roteiro no papel do
//! modelo: cada um olha só o texto que o modelo veria. Com `ZYLOS_BOT` (modelo real), roda as
//! tarefas de `comum/f80_reais.rs`, 3 vezes cada, e anota acerto, erros de argumento,
//! releituras depois de editar e gasto. Cada linha vai para `ZYLOS_F80_SAIDA` (padrão
//! `target/f80.jsonl`) com o `ZYLOS_F80_ROTULO` (`antes`, `depois`). Com `ZYLOS_F80_EXIGIR=1`,
//! qualquer erro faz o programa sair com código 1. `ZYLOS_F80_SO` roda uma tarefa real só (pelo
//! id) e `ZYLOS_F80_VEZES` muda as repetições, para procurar o item culpado de uma piora.

use std::path::Path;

use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::{Agente, Decisao, EstadoExecucao, Execucao, PedidoExecucao};
use zylos_exemplos::{
    agente_com, cerebro, limites, modelo_real, resultados, ultimo_resultado, CerebroRoteiro, Volta,
};
use zylos_ferramentas::codigo::{self, OpcoesCodigo};
use zylos_ferramentas::{fundo, Registro};
use zylos_pensar::conversa::Mensagem;

#[path = "comum/f80_cenarios.rs"]
mod cenarios;
#[path = "comum/f80_reais.rs"]
mod reais;

use cenarios::cenarios;
use reais::{tarefas, TarefaReal};

const REPETICOES: usize = 3;
const SISTEMA: &str = "Você é um assistente cuidadoso. Use as ferramentas para ler e mudar \
arquivos na pasta de trabalho e para rodar código. Responda em português, curto, com o resultado.";

pub struct Cenario {
    pub id: &'static str,
    pub preparar: fn(&Path),
    pub chamadas: Vec<(&'static str, Value)>,
    pub certo: fn(&[String], &Path) -> bool,
}

fn registro() -> Registro {
    let mut r = Registro::com_nativas();
    let op = OpcoesCodigo::do_ambiente(&|n| std::env::var(n).ok());
    for f in codigo::ferramentas(op).into_iter().chain(fundo::todas()) {
        r.registrar_arc(f).expect("ferramenta repetida");
    }
    r
}

/// O que o modelo viu de cada chamada, sem os recibos.
fn visto(mensagens: &[Mensagem]) -> Vec<String> {
    mensagens
        .iter()
        .filter(|m| matches!(m, Mensagem::ResultadoFerramenta { .. }))
        .filter_map(|m| ultimo_resultado(std::slice::from_ref(m)))
        .collect()
}

fn truncar(s: &str) -> String {
    if s.chars().count() <= 600 {
        return s.to_string();
    }
    let mut t: String = s.chars().take(300).collect();
    t.push('…');
    t.push_str(&s.chars().skip(s.chars().count() - 300).collect::<String>());
    t
}

fn pedido(sistema: &str, tarefa: &str) -> PedidoExecucao {
    PedidoExecucao {
        espaco_modo: Default::default(),
        bot: "f80".into(),
        sistema: sistema.into(),
        tarefa: tarefa.into(),
        historico: vec![],
        limites: limites(),
        aprovacao: Default::default(),
        conversa_id: None,
    }
}

/// Roda até o fim; a pessoa aprova tudo o que for pedido.
async fn executar_aprovando(a: &Agente, p: PedidoExecucao) -> Execucao {
    let mut e = a.executar(p, CancellationToken::new()).await;
    while e.estado == EstadoExecucao::AguardandoAprovacao {
        let decisao = Decisao {
            aprovar: true,
            motivo: None,
            quem: Some("ana".into()),
            resposta: None,
            valor_usd: None,
            pedido: None,
            automatica: false,
        };
        a.retomar(&mut e, decisao, CancellationToken::new())
            .await
            .expect("estava aguardando");
    }
    e
}

async fn rodar_cenario(c: Cenario, rotulo: &str) -> Value {
    let tmp = tempfile::tempdir().expect("pasta temporária");
    let trabalho = tmp.path().join("trabalho");
    std::fs::create_dir_all(&trabalho).expect("pasta de trabalho");
    (c.preparar)(&trabalho);
    let chamadas = c.chamadas;
    let roteiro =
        CerebroRoteiro::novo(
            move |msgs: &[Mensagem]| match chamadas.get(resultados(msgs)) {
                Some((nome, argumentos)) => Volta::Ferramenta {
                    nome: nome.to_string(),
                    argumentos: argumentos.clone(),
                },
                None => Volta::Texto("fim".to_string()),
            },
        );
    let a = agente_com(roteiro, registro()).com_pasta_fixa(&trabalho);
    let e = executar_aprovando(&a, pedido("", c.id)).await;
    let texto = visto(&e.mensagens);
    json!({
    "tipo": "cenario",
    "rotulo": rotulo,
    "id": c.id,
    "certo": (c.certo)(&texto, &trabalho),
    "visto": texto.iter().map(|t| truncar(t)).collect::<Vec<_>>(),
    })
}

/// O caminho que o modelo fez: ferramenta e argumentos de cada chamada, encurtados.
fn passos(mensagens: &[Mensagem]) -> Vec<String> {
    mensagens
        .iter()
        .filter_map(|m| match m {
            Mensagem::Assistente { chamadas, .. } => Some(chamadas),
            _ => None,
        })
        .flatten()
        .map(|c| {
            let argumentos: String = c.argumentos.to_string().chars().take(300).collect();
            format!("{} {argumentos}", c.nome)
        })
        .collect()
}

/// Quantas vezes o modelo leu de novo um arquivo que ele tinha acabado de editar.
fn releituras(mensagens: &[Mensagem]) -> usize {
    let mut editados = std::collections::HashSet::new();
    let mut n = 0;
    let chamadas = mensagens
        .iter()
        .filter_map(|m| match m {
            Mensagem::Assistente { chamadas, .. } => Some(chamadas),
            _ => None,
        })
        .flatten();
    for c in chamadas {
        let caminho = c.argumentos["caminho"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        match c.nome.as_str() {
            "arquivos.escrever" | "arquivos.editar" => {
                editados.insert(caminho);
            }
            "arquivos.editar_varios" => {
                let edicoes = c.argumentos["edicoes"].as_array().into_iter().flatten();
                editados.extend(
                    edicoes
                        .filter_map(|e| e["caminho"].as_str())
                        .map(str::to_string),
                );
            }
            "arquivos.ler" if editados.remove(&caminho) => n += 1,
            _ => {}
        }
    }
    n
}

async fn rodar_tarefa(t: &TarefaReal, rotulo: &str) -> Value {
    let tmp = tempfile::tempdir().expect("pasta temporária");
    let trabalho = tmp.path().join("trabalho");
    std::fs::create_dir_all(&trabalho).expect("pasta de trabalho");
    (t.preparar)(&trabalho);
    let sem_roteiro = CerebroRoteiro::novo(|_| Volta::Texto("sem modelo real".into()));
    let a = agente_com(cerebro(sem_roteiro), registro()).com_pasta_fixa(&trabalho);
    let mut p = pedido(SISTEMA, t.pedido);
    p.limites.max_passos = 20;
    let e = executar_aprovando(&a, p).await;
    let resposta = e.resposta.clone().unwrap_or_default();
    let erros_argumento = visto(&e.mensagens)
        .iter()
        .filter(|r| r.contains("argumentos inválidos"))
        .count();
    let g = &e.gasto;
    json!({
    "tipo": "real",
    "rotulo": rotulo,
    "id": t.id,
    "certo": e.estado == EstadoExecucao::Concluida && (t.certo)(&resposta, &trabalho),
    "estado": format!("{:?}", e.estado),
    "erro": e.erro,
    "erros_argumento": erros_argumento,
    "releituras": releituras(&e.mensagens),
    "tokens_entrada": g.tokens_entrada_total.max(g.tokens_entrada),
    "tokens_saida": g.tokens_saida,
    "custo_usd": g.custo_usd,
    "voltas": g.chamadas_modelo,
    "segundos": g.segundos_ativos,
    "passos": passos(&e.mensagens),
    "resposta": truncar(&resposta),
    })
}

fn placar(l: &Value) -> String {
    let certo = if l["certo"] == true { "certo" } else { "ERRO" };
    format!("{certo:>6} {}", l["id"].as_str().unwrap_or_default())
}

#[tokio::main]
async fn main() {
    let rotulo = std::env::var("ZYLOS_F80_ROTULO").unwrap_or_else(|_| "agora".into());
    let saida = std::env::var("ZYLOS_F80_SAIDA").unwrap_or_else(|_| "target/f80.jsonl".into());
    let mut linhas = Vec::new();
    if modelo_real() {
        let so = std::env::var("ZYLOS_F80_SO").ok();
        let vezes = std::env::var("ZYLOS_F80_VEZES")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(REPETICOES);
        for _ in 0..vezes {
            for t in tarefas()
                .into_iter()
                .filter(|t| so.as_deref().is_none_or(|id| id == t.id))
            {
                let l = rodar_tarefa(&t, &rotulo).await;
                // Já na hora: se o tempo acabar no meio, o log diz até onde foi.
                println!("{}", placar(&l));
                linhas.push(l);
            }
        }
    } else {
        for c in cenarios() {
            let l = rodar_cenario(c, &rotulo).await;
            println!("{}", placar(&l));
            linhas.push(l);
        }
    }
    if let Some(pasta) = Path::new(&saida).parent() {
        std::fs::create_dir_all(pasta).expect("pasta da saída");
    }
    let texto: String = linhas.iter().map(|l| format!("{l}\n")).collect();
    std::fs::write(&saida, texto).expect("escrever saída");
    let erros = linhas.iter().filter(|l| l["certo"] != true).count();
    println!(
        "{} de {} certos ({saida})",
        linhas.len() - erros,
        linhas.len()
    );
    if std::env::var("ZYLOS_F80_EXIGIR").as_deref() == Ok("1") && erros > 0 {
        std::process::exit(1);
    }
}
