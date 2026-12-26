//! Quanto a busca de conversas do zylos acha nas 36 perguntas públicas em português do
//! `huggingface/recall-eval` (F89.1).
//!
//! `cargo run --release -p zylos-exemplos --example busca_conversas -- <pasta>`
//!
//! A pasta recebe as perguntas e as conversas (85 MB), baixadas na primeira vez: são conversas
//! de outras pessoas e não entram no repositório. Uma pergunta está achada quando um dos 8
//! primeiros resultados mostra uma das mensagens que a respondem, a mesma conta do `score.py`
//! do conjunto; os `achados-*.jsonl` que ficam na pasta estão no formato que ele lê.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use parquet::file::reader::{FileReader, SerializedFileReader};
use parquet::record::RowAccessor;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use zylos_cerebro::busca::{self, Lugar, Troca};
use zylos_empresa::Loja;
use zylos_gateway::busca_conversas::{para_mostrar, Achado, BuscaConversas};
use zylos_gateway::identidade::Identidade;
use zylos_gateway::threads_api::{ThreadsError, ThreadsStore, MAX_CONTENT};

const ORIGEM: &str = "https://huggingface.co/datasets/huggingface/recall-eval/resolve/d2ae06c020a1e5b2ee07534b4ddc4b15ca4838aa";
const ARQUIVOS: [&str; 3] = ["questions-pt.jsonl", "sessions-pt.jsonl", "traces.parquet"];
const PRIMEIROS: usize = 8;

type Erro = Box<dyn std::error::Error>;

#[derive(Deserialize)]
struct Pergunta {
    id: String,
    question: String,
    gold: Vec<Mensagem>,
}

/// Uma mensagem do conjunto: a conversa e a posição nela.
#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
struct Mensagem {
    session_id: String,
    message: usize,
}

#[derive(Deserialize)]
struct Sessao {
    session_id: String,
}

#[tokio::main]
async fn main() -> Result<(), Erro> {
    let pasta = std::env::args().nth(1).ok_or("diga a pasta dos arquivos")?;
    let pasta = Path::new(&pasta);
    std::fs::create_dir_all(pasta)?;
    for arquivo in ARQUIVOS {
        baixar(arquivo, &pasta.join(arquivo)).await?;
    }
    let perguntas: Vec<Pergunta> = ler_linhas(&pasta.join(ARQUIVOS[0]))?;
    let sessoes: HashSet<String> = ler_linhas::<Sessao>(&pasta.join(ARQUIVOS[1]))?
        .into_iter()
        .map(|s| s.session_id)
        .collect();

    let quem = Identidade::local();
    let threads = ThreadsStore::open(":memory:").map_err(falha)?;
    let de_onde = importar(&pasta.join(ARQUIVOS[2]), &sessoes, &threads, &quem)?;
    println!("{} conversas, {} mensagens", sessoes.len(), de_onde.len());

    let vazia = tempfile::tempdir()?;
    let loja = Loja::nova(vazia.path());
    let busca = BuscaConversas::open(":memory:")?;
    let procurar = |q: &str| busca.buscar_pergunta(&loja, &threads, &quem, q, 30);
    let inicio = Instant::now();
    procurar("primeira busca")?;
    println!("índice montado em {:.1?}\n", inicio.elapsed());

    let mut so_a_mensagem = Vec::new();
    let mut com_a_troca = Vec::new();
    let mut na_lista_unica = Vec::new();
    let inicio = Instant::now();
    for p in &perguntas {
        let mut achados = procurar(&p.question)?;
        let com_troca = para_mostrar(achados.clone());
        na_lista_unica.push(pela_lista_unica(&p.question, &com_troca).await);
        com_a_troca.push(com_troca);
        achados.iter_mut().for_each(|a| a.troca = None);
        so_a_mensagem.push(achados);
    }
    println!(
        "{:.1?} por pergunta",
        inicio.elapsed() / perguntas.len() as u32
    );
    for (nome, achados) in [
        ("mensagem", so_a_mensagem),
        ("troca", com_a_troca),
        ("lista-unica", na_lista_unica),
    ] {
        let saida = pasta.join(format!("achados-{nome}.jsonl"));
        println!(
            "{nome}: {}",
            dar_nota(&perguntas, achados, &de_onde, &saida)?
        );
    }
    Ok(())
}

/// As conversas como um lugar da busca única, com os achados já prontos.
struct Conversas(Vec<Achado>);

#[async_trait]
impl Lugar for Conversas {
    fn nome(&self) -> &str {
        "conversas"
    }

    async fn buscar(
        &self,
        _: &str,
        _: Option<&str>,
        limite: usize,
    ) -> Result<Vec<busca::Achado>, String> {
        let achados = self.0.iter().take(limite).map(|a| busca::Achado {
            lugar: self.nome().into(),
            id: a.mensagem.clone(),
            titulo: a.titulo.clone(),
            trecho: a.trecho.clone(),
            data: Some(a.em.clone()),
            importante: false,
            troca: a.troca.clone(),
        });
        Ok(achados.collect())
    }
}

/// Os achados na ordem em que a tela do caderno mostra: a da busca única (F89.4).
async fn pela_lista_unica(pergunta: &str, achados: &[Achado]) -> Vec<Achado> {
    let lugares: [Arc<dyn Lugar>; 1] = [Arc::new(Conversas(achados.to_vec()))];
    let lista = busca::buscar(&lugares, pergunta, None, PRIMEIROS).await;
    let ids = lista.achados.iter().map(|u| &u.id);
    ids.filter_map(|id| achados.iter().find(|a| a.mensagem == *id).cloned())
        .collect()
}

fn falha(e: ThreadsError) -> String {
    format!("threads: {e:?}")
}

async fn baixar(arquivo: &str, destino: &Path) -> Result<(), Erro> {
    if destino.exists() {
        return Ok(());
    }
    let mut resposta = reqwest::get(format!("{ORIGEM}/swe-chat/{arquivo}"))
        .await?
        .error_for_status()?;
    // Um arquivo pela metade não pode passar por inteiro na próxima vez.
    let parcial = destino.with_extension("parcial");
    let mut saida = File::create(&parcial)?;
    while let Some(pedaco) = resposta.chunk().await? {
        std::io::Write::write_all(&mut saida, &pedaco)?;
    }
    std::fs::rename(parcial, destino)?;
    Ok(())
}

fn ler_linhas<T: serde::de::DeserializeOwned>(arquivo: &Path) -> Result<Vec<T>, Erro> {
    let texto = std::fs::read_to_string(arquivo)?;
    let linhas = texto.lines().filter(|l| !l.trim().is_empty());
    Ok(linhas.map(serde_json::from_str).collect::<Result<_, _>>()?)
}

/// Põe cada conversa numa thread do chat. Devolve de que mensagem do conjunto é cada id.
fn importar(
    arquivo: &Path,
    sessoes: &HashSet<String>,
    threads: &ThreadsStore,
    quem: &Identidade,
) -> Result<HashMap<String, Mensagem>, Erro> {
    let leitor = SerializedFileReader::new(File::open(arquivo)?)?;
    let mut de_onde = HashMap::new();
    let mut lidas = 0;
    for linha in leitor.get_row_iter(None)? {
        let linha = linha?;
        let coluna = |nome: &str| {
            let mut nomes = linha.get_column_iter().map(|(n, _)| n);
            nomes
                .position(|n| n == nome)
                .ok_or(format!("falta a coluna {nome}"))
        };
        let sessao = linha.get_string(coluna("session_id")?)?;
        if !sessoes.contains(sessao) {
            continue;
        }
        lidas += 1;
        // O nome não pode ajudar a busca: no chat ele aparece, no conjunto não existe.
        let thread = threads
            .create(quem, &format!("Conversa {lidas}"), "bot")
            .map_err(falha)?;
        let mensagens = linha.get_list(coluna("messages")?)?;
        for (i, m) in mensagens.elements().iter().enumerate() {
            let parquet::record::Field::Str(m) = m else {
                return Err("mensagem que não é texto".into());
            };
            let m: Value = serde_json::from_str(m)?;
            let papel = match m["role"].as_str() {
                Some("user") => "user",
                Some("assistant") => "assistant",
                _ => "system",
            };
            let texto = texto_de(&m);
            if texto.trim().is_empty() {
                continue;
            }
            let guardada = threads
                .add_message(quem, &thread.id, papel, &texto)
                .map_err(falha)?;
            let mensagem = Mensagem {
                session_id: sessao.clone(),
                message: i,
            };
            de_onde.insert(guardada.id, mensagem);
        }
    }
    if lidas != sessoes.len() {
        return Err(format!("o arquivo tem {lidas} das {} conversas", sessoes.len()).into());
    }
    Ok(de_onde)
}

/// O que a mensagem diz, como na medição de referência do conjunto: o raciocínio, o texto e as
/// chamadas de ferramenta. O chat do zylos guarda até `MAX_CONTENT` por mensagem.
fn texto_de(m: &Value) -> String {
    let chamadas = m["tool_calls"].as_array().into_iter().flatten();
    let partes = [&m["reasoning_content"], &m["content"]]
        .into_iter()
        .chain(chamadas.flat_map(|c| [&c["function"]["name"], &c["function"]["arguments"]]));
    let textos: Vec<String> = partes
        .filter(|p| !p.is_null())
        .map(|p| p.as_str().map_or_else(|| p.to_string(), str::to_string))
        .collect();
    let mut texto = textos.join("\n");
    texto.truncate(texto.floor_char_boundary(MAX_CONTENT));
    texto
}

/// Grava os achados no formato do `score.py` e devolve a nota, com as perguntas que ficaram de fora.
fn dar_nota(
    perguntas: &[Pergunta],
    achados: Vec<Vec<Achado>>,
    de_onde: &HashMap<String, Mensagem>,
    saida: &Path,
) -> Result<String, Erro> {
    let mut posicoes = Vec::new();
    let mut tamanhos = Vec::new();
    let mut linhas = String::new();
    let mut perdidas = Vec::new();
    for (p, mut lista) in perguntas.iter().zip(achados) {
        lista.truncate(PRIMEIROS);
        let mostradas: Vec<Vec<&Mensagem>> = lista
            .iter()
            .map(|a| {
                let em_volta = a.troca.iter().flat_map(Troca::falas).map(|f| &f.mensagem);
                std::iter::once(&a.mensagem)
                    .chain(em_volta)
                    .map(|id| &de_onde[id])
                    .collect()
            })
            .collect();
        let letras: usize = lista
            .iter()
            .map(|a| {
                let em_volta = a.troca.iter().flat_map(Troca::falas);
                a.trecho.chars().count() + em_volta.map(|f| f.texto.chars().count()).sum::<usize>()
            })
            .sum();
        let certa = |m: &&Mensagem| p.gold.contains(m);
        match mostradas.iter().position(|m| m.iter().any(certa)) {
            Some(i) => posicoes.push(i),
            None => perdidas.push(p.id.as_str()),
        }
        tamanhos.push(letras);
        let linha = json!({"id": p.id, "hits": mostradas, "chars": letras});
        linhas.push_str(&format!("{linha}\n"));
    }
    std::fs::write(saida, linhas)?;
    tamanhos.sort_unstable();
    let ate = |n: usize| posicoes.iter().filter(|p| **p < n).count();
    let mrr: f64 = posicoes.iter().map(|p| 1.0 / (*p as f64 + 1.0)).sum();
    Ok(format!(
        "{} de {} entre os {PRIMEIROS} primeiros; {} no primeiro; {} nos 5 primeiros; MRR {:.3}; \
         {} letras no meio da lista\n  fora dos {PRIMEIROS}: {}",
        posicoes.len(),
        perguntas.len(),
        ate(1),
        ate(5),
        mrr / perguntas.len() as f64,
        tamanhos[tamanhos.len() / 2],
        perdidas.join(", "),
    ))
}
