//! A memória dos bots acompanha um fato que muda? (F99.3)
//!
//! `cargo run -p zylos-exemplos --example memoria_mudancas`
//! Cada caso de `evals/memoria-mudancas/casos.jsonl` começa com a memória vazia. Cada fala é uma
//! conversa nova, em que o bot decide o que guardar; a pergunta vem por último, também em
//! conversa nova: só a memória liga umas às outras. Com `ZYLOS_BOT=<bot>` quem decide é o
//! modelo real; sem ele, um roteiro guarda a fala e troca a primeira parecida que aparecer, o
//! que mede só o aviso de parecida.
//! `ZYLOS_MUDANCAS_RESPOSTAS=<arquivo>` guarda cada resposta assim que chega: rodar de novo só
//! faz os casos que faltam.
//!
//! Sem número no nome de propósito: o noturno roda todos os numerados, e este pede umas 190
//! execuções.

use std::collections::{BTreeMap, HashMap};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::Deserialize;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::{Agente, EstadoExecucao, PedidoExecucao};
use zylos_exemplos::{agente, limites, resultados, ultimo_resultado, CerebroRoteiro, Volta};
use zylos_ferramentas::memoria;
use zylos_ferramentas::normaliza::normalizar;
use zylos_ferramentas::Registro;
use zylos_memory_system::ContextGraph;
use zylos_pensar::conversa::{Mensagem, Parte};

const SISTEMA: &str = "Você é o assistente pessoal de quem escreve. O que a pessoa contar e \
puder servir depois, guarde com memoria.lembrar. Antes de responder a uma pergunta, procure em \
memoria.buscar. Responda em uma frase, só com o que vale; se não souber, diga que não sabe.";

#[derive(Deserialize)]
struct Caso {
    id: String,
    tipo: String,
    falas: Vec<String>,
    pergunta: String,
    /// Todos precisam aparecer; `a|b` aceita qualquer um dos dois.
    certo: Vec<String>,
    /// Nenhum pode aparecer.
    errado: Vec<String>,
}

#[derive(Default)]
struct Nota {
    casos: usize,
    certos: usize,
    lembrancas: usize,
}

#[tokio::main]
async fn main() -> Result<(), String> {
    let casos = casos()?;
    let arquivo = std::env::var_os("ZYLOS_MUDANCAS_RESPOSTAS").map(PathBuf::from);
    let mut guardadas = match &arquivo {
        Some(a) => ler(a)?,
        None => HashMap::new(),
    };
    for (i, c) in casos.iter().enumerate() {
        if guardadas.contains_key(&c.id) {
            continue;
        }
        match rodar(c).await {
            Ok(linha) => {
                let resposta = linha["resposta"].as_str().unwrap_or_default();
                let sinal = if acertou(c, resposta) {
                    "certo"
                } else {
                    "ERRADO"
                };
                println!("{}/{} {} {sinal}: {resposta}", i + 1, casos.len(), c.id);
                if let Some(a) = &arquivo {
                    guardar(a, &linha)?;
                }
                guardadas.insert(c.id.clone(), linha);
            }
            Err(e) => println!("{}/{} {} FALHOU: {e}", i + 1, casos.len(), c.id),
        }
    }

    let mut notas: BTreeMap<&str, Nota> = BTreeMap::new();
    for c in &casos {
        let linha = guardadas.get(&c.id);
        for tipo in [c.tipo.as_str(), "total"] {
            let n = notas.entry(tipo).or_default();
            n.casos += 1;
            if let Some(l) = linha {
                n.certos += usize::from(acertou(c, l["resposta"].as_str().unwrap_or_default()));
                n.lembrancas += l["lembrancas"].as_u64().unwrap_or(0) as usize;
            }
        }
    }
    println!(
        "\nSem resposta por falha da execução (contam como erro): {}\n",
        casos.len() - guardadas.len()
    );
    println!("| tipo | certas | lembranças por caso |\n|---|---|---|");
    for (tipo, n) in &notas {
        let por_caso = n.lembrancas as f64 / n.casos as f64;
        println!("| {tipo} | {} de {} | {por_caso:.1} |", n.certos, n.casos);
    }
    Ok(())
}

fn casos() -> Result<Vec<Caso>, String> {
    let arquivo =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../evals/memoria-mudancas/casos.jsonl");
    std::fs::read_to_string(&arquivo)
        .map_err(|e| format!("{}: {e}", arquivo.display()))?
        .lines()
        .map(|l| serde_json::from_str(l).map_err(|e| format!("{e}: {l}")))
        .collect()
}

fn acertou(c: &Caso, resposta: &str) -> bool {
    let r = normalizar(resposta);
    let tem = |p: &str| r.contains(&normalizar(p));
    c.certo.iter().all(|p| p.split('|').any(tem)) && !c.errado.iter().any(|p| tem(p))
}

/// As falas e a pergunta do caso, sobre uma memória só dele.
async fn rodar(c: &Caso) -> Result<Value, String> {
    let grafo = Arc::new(ContextGraph::open(":memory:").map_err(|e| e.to_string())?);
    for fala in &c.falas {
        conversa(&montar(&grafo, false)?, fala).await?;
    }
    let lembrancas = grafo.stats().await.node_count;
    let resposta = conversa(&montar(&grafo, true)?, &c.pergunta).await?;
    Ok(json!({"id": c.id, "resposta": resposta, "lembrancas": lembrancas}))
}

fn montar(grafo: &Arc<ContextGraph>, pergunta: bool) -> Result<Agente, String> {
    let mut registro = Registro::novo();
    for f in memoria::ferramentas(grafo.clone()) {
        if ["memoria.lembrar", "memoria.buscar"].contains(&f.perfil().nome.as_str()) {
            registro.registrar_arc(f).map_err(|e| e.to_string())?;
        }
    }
    let roteiro = CerebroRoteiro::novo(move |msgs| {
        let pedido = pedido(msgs);
        let ultimo = ultimo_resultado(msgs).unwrap_or_default();
        match (pergunta, resultados(msgs)) {
            (true, 0) => usar("memoria.buscar", json!({"consulta": pedido, "limite": 1})),
            (false, 0) => usar("memoria.lembrar", json!({"texto": pedido})),
            (false, 1) => match ultimo
                .split_once("parecida:\n")
                .and_then(|(_, r)| r.split_once("(id "))
            {
                Some((_, resto)) => {
                    let id = resto.split(')').next().unwrap_or_default();
                    usar("memoria.lembrar", json!({"texto": pedido, "substitui": id}))
                }
                None => Volta::Texto(ultimo),
            },
            (true, _) => Volta::Texto(so_o_que_vale(&pedido, &ultimo)),
            _ => Volta::Texto(ultimo),
        }
    });
    Ok(agente(roteiro, registro))
}

/// A busca traz junto o valor de antes, que só interessa quando a pergunta é sobre ele.
fn so_o_que_vale(pergunta: &str, busca: &str) -> String {
    if ["antes", "original"].iter().any(|p| pergunta.contains(p)) {
        return busca.into();
    }
    let linhas: Vec<&str> = busca
        .lines()
        .map(|l| l.split(" [agora").next().unwrap_or(l))
        .collect();
    linhas.join("\n")
}

/// O que a pessoa escreveu.
fn pedido(msgs: &[Mensagem]) -> String {
    let partes = msgs.iter().find_map(|m| match m {
        Mensagem::Usuario { partes } => Some(partes),
        _ => None,
    });
    partes
        .into_iter()
        .flatten()
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto.as_str()),
            _ => None,
        })
        .collect()
}

fn usar(nome: &str, argumentos: Value) -> Volta {
    Volta::Ferramenta {
        nome: nome.into(),
        argumentos,
    }
}

async fn conversa(agente: &Agente, texto: &str) -> Result<String, String> {
    let e = agente
        .executar(
            PedidoExecucao {
                espaco_modo: Default::default(),
                bot: "assistente".into(),
                sistema: SISTEMA.into(),
                tarefa: texto.into(),
                historico: vec![],
                limites: limites(),
                aprovacao: Default::default(),
                conversa_id: None,
            },
            CancellationToken::new(),
        )
        .await;
    match e.resposta {
        Some(r) if e.estado == EstadoExecucao::Concluida => Ok(r),
        _ => Err(format!("{:?}: {}", e.estado, e.erro.unwrap_or_default())),
    }
}

/// Uma linha `{"id", "resposta", "lembrancas"}` por caso. Arquivo que ainda não existe é vazio.
fn ler(arquivo: &Path) -> Result<HashMap<String, Value>, String> {
    let texto = match std::fs::read_to_string(arquivo) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(HashMap::new()),
        Err(e) => return Err(format!("{}: {e}", arquivo.display())),
    };
    texto
        .lines()
        .map(|l| {
            let v: Value = serde_json::from_str(l).map_err(|e| format!("{e}: {l}"))?;
            let id = v["id"]
                .as_str()
                .ok_or_else(|| format!("linha sem id: {l}"))?;
            Ok((id.to_string(), v))
        })
        .collect()
}

fn guardar(arquivo: &Path, linha: &Value) -> Result<(), String> {
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(arquivo)
        .and_then(|mut f| writeln!(f, "{linha}"))
        .map_err(|e| format!("{}: {e}", arquivo.display()))
}
