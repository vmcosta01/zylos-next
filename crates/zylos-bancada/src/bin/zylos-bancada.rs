//! Comando de linha da bancada: medir, resumir, comparar e planejar.

use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

use clap::{Parser, Subcommand};
use zylos_bancada::corpus::Tarefa;
use zylos_bancada::medicao::{Alvo, Medida};
use zylos_bancada::planejador::{Maquina, Modelo, Pedido, planejar};
use zylos_bancada::relatorio::{comparar, resumir};

#[derive(Parser)]
#[command(name = "zylos-bancada", version, about = "Bancada de medição do zylos")]
struct Cli {
    #[command(subcommand)]
    comando: Comando,
}

#[derive(Subcommand)]
enum Comando {
    /// Mede alvos contra o corpus e grava cada medida em JSONL
    Medir {
        #[arg(long)]
        endereco: String,
        #[arg(long)]
        modelo: String,
        /// Nome da variável de ambiente com a chave (nunca a chave em si)
        #[arg(long)]
        chave_env: Option<String>,
        #[arg(long)]
        corpus: PathBuf,
        #[arg(long, default_value = "0,2000,8000")]
        enchimentos: String,
        #[arg(long, default_value_t = 3)]
        rodadas: u32,
        #[arg(long, default_value_t = 1)]
        aquecimento: u32,
        #[arg(long)]
        categorias: Option<String>,
        #[arg(long)]
        limite: Option<usize>,
        #[arg(long)]
        saida: PathBuf,
    },
    /// Resume um arquivo JSONL em markdown
    Resumir {
        #[arg(long)]
        entrada: PathBuf,
    },
    /// Compara dois arquivos JSONL
    Comparar {
        #[arg(long)]
        a: PathBuf,
        #[arg(long)]
        b: PathBuf,
    },
    /// Planeja camadas e cabeças de KV a partir de JSON
    Planejar {
        #[arg(long)]
        modelo_json: PathBuf,
        #[arg(long)]
        maquina_json: PathBuf,
        #[arg(long)]
        contexto: usize,
        #[arg(long, default_value_t = 16)]
        bits_kv: u32,
    },
}

/// Converte texto JSONL (uma Medida por linha) em lista.
fn ler_medidas(texto: &str) -> Result<Vec<Medida>, String> {
    let mut medidas = Vec::new();
    for (n, linha) in texto.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() {
            continue;
        }
        let medida: Medida =
            serde_json::from_str(linha).map_err(|e| format!("linha {}: {e}", n + 1))?;
        medidas.push(medida);
    }
    Ok(medidas)
}

/// Converte "0, 2000, 8000" em lista de números; aceita lista vazia como erro.
fn lista_usize(texto: &str) -> Result<Vec<usize>, String> {
    let mut saida = Vec::new();
    for parte in texto.split(',') {
        let parte = parte.trim();
        if parte.is_empty() {
            continue;
        }
        let n: usize = parte
            .parse()
            .map_err(|_| format!("número inválido: {parte}"))?;
        saida.push(n);
    }
    if saida.is_empty() {
        return Err("lista vazia".to_string());
    }
    Ok(saida)
}
/// Roda o subcomando `medir`: grava cada `Medida` em JSONL assim que ela termina.
/// Campos de `ArgsMedir`: endereco, modelo, chave_env, corpus, enchimentos,
/// categorias, saida (`String`/`Option<String>`), limite (`Option<usize>`),
/// rodadas e aquecimento (`u32`).
async fn cmd_medir(args: ArgsMedir) -> Result<(), String> {
    use std::io::Write;
    use std::time::Duration;
    let enchimentos = lista_usize(&args.enchimentos)?;
    if enchimentos.is_empty() {
        return Err("informe ao menos um enchimento".to_string());
    }
    let categorias: Vec<String> = args
        .categorias
        .as_deref()
        .unwrap_or("")
        .split(',')
        .map(|c| c.trim().to_string())
        .filter(|c| !c.is_empty())
        .collect();
    let tarefas: Vec<_> = ler_corpus(&args.corpus)?
        .into_iter()
        .filter(|t| {
            categorias.is_empty()
                || categorias
                    .iter()
                    .any(|c| c.as_str() == t.categoria.as_str())
        })
        .take(args.limite.unwrap_or(usize::MAX))
        .collect();
    if tarefas.is_empty() {
        return Err("o corpus não tem tarefas para essas categorias".to_string());
    }
    let chave = match args.chave_env.as_deref() {
        Some(nome) => Some(
            std::env::var(nome).map_err(|_| format!("a variável {} não está definida", nome))?,
        ),
        None => None,
    };
    let alvo = Alvo {
        endereco: args.endereco.clone(),
        modelo: args.modelo.clone(),
        chave,
    };
    let cliente = zylos_pensar::reqwest::Client::builder()
        .timeout(Duration::from_secs(1800))
        .build()
        .map_err(|e| format!("não deu para criar o cliente HTTP: {e}"))?;
    let caminho = std::path::Path::new(&args.saida);
    let mut arquivo = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(caminho)
        .map_err(|e| format!("não deu para abrir {}: {e}", caminho.display()))?;
    let taxa = |m: &Medida| -> f64 {
        let v = serde_json::to_value(m).ok()?;
        ["palavras_por_segundo", "palavras_por_s", "velocidade"]
            .iter()
            .filter_map(|k| v.get(*k).and_then(|x| x.as_f64()))
            .next()
    };
    let total = enchimentos.len() * tarefas.len();
    let mut passo = 0usize;
    let mut medidas: Vec<Medida> = Vec::new();
    for enchimento in &enchimentos {
        for tarefa in &tarefas {
            for aquecimento in [true, false] {
                let rodadas = if aquecimento {
                    args.aquecimento
                } else {
                    args.rodadas
                };
                for i in 0..rodadas {
                    let medida =
                        medicao::medir(&cliente, &alvo, tarefa, *enchimento, i + 1, aquecimento)
                            .await;
                    let linha = serde_json::to_string(&medida)
                        .map_err(|e| format!("falha ao serializar a medida: {e}"))?;
                    arquivo
                        .write_all(linha.as_bytes())
                        .and_then(|_| arquivo.write_all(b"\n"))
                        .and_then(|_| arquivo.flush())
                        .map_err(|e| format!("falha ao gravar {}: {e}", caminho.display()))?;
                    passo += 1;
                    let ritmo = taxa(&medida);
                    medidas.push(medida);
                    eprintln!(
                        "[{passo}/{total}] {} enchimento {}: {ritmo:.1} palavras/s",
                        tarefa.id, enchimento
                    );
                }
            }
        }
    }
    println!("{}", resumir(&medidas).em_markdown());
    Ok(())
}
/// Ponto de entrada da bancada: escolhe o subcomando e sai com código 1 em erro.
#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let resultado = match cli.comando {
        Comando::Medir(m) => cmd_medir(&m).await,
        Comando::Resumir(r) => cmd_resumir(&r.entrada),
        Comando::Comparar(c) => cmd_comparar(&c.a, &c.b),
        Comando::Planejar(p) => {
            cmd_planejar(&p.modelo_json, &p.maquina_json, p.contexto, p.bits_kv)
        }
    };
    if let Err(mensagem) = resultado {
        eprintln!("erro: {mensagem}");
        std::process::exit(1);
    }
}

fn cmd_resumir(entrada: &str) -> Result<(), String> {
    let texto =
        std::fs::read_to_string(entrada).map_err(|_| format!("não li o arquivo {entrada}"))?;
    let medidas = ler_medidas(&texto)?;
    println!(
        "{}",
        zylos_bancada::relatorio::resumir(&medidas).em_markdown()
    );
    Ok(())
}

fn cmd_comparar(entrada_a: &str, entrada_b: &str) -> Result<(), String> {
    let a = ler_medidas(
        &std::fs::read_to_string(entrada_a).map_err(|_| format!("não li o arquivo {entrada_a}"))?,
    )?;
    let b = ler_medidas(
        &std::fs::read_to_string(entrada_b).map_err(|_| format!("não li o arquivo {entrada_b}"))?,
    )?;
    println!(
        "{}",
        zylos_bancada::relatorio::comparar(&a, &b).em_markdown()
    );
    Ok(())
}

fn cmd_planejar(
    modelo_json: &str,
    maquina_json: &str,
    contexto: usize,
    bits_kv: u32,
) -> Result<(), String> {
    let ler = |c: &str| std::fs::read_to_string(c).map_err(|_| format!("não li o arquivo {c}"));
    let modelo: zylos_bancada::planejador::Modelo = serde_json::from_str(&ler(modelo_json)?)
        .map_err(|e| format!("modelo-json inválido: {e}"))?;
    let maquina: zylos_bancada::planejador::Maquina = serde_json::from_str(&ler(maquina_json)?)
        .map_err(|e| format!("maquina-json inválido: {e}"))?;
    let pedido = zylos_bancada::planejador::Pedido {
        contexto_tokens: contexto,
        bits_kv,
    };
    let plano = zylos_bancada::planejador::planejar(&modelo, &maquina, &pedido);
    println!(
        "{}",
        serde_json::to_string_pretty(&plano).map_err(|e| e.to_string())?
    );
    Ok(())
}

/// Lê medidas em JSONL (uma por linha), ignorando linhas vazias.
fn ler_medidas(texto: &str) -> Result<Vec<zylos_bancada::medicao::Medida>, String> {
    let mut medidas = Vec::new();
    for (i, linha) in texto.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() {
            continue;
        }
        medidas.push(
            serde_json::from_str(linha).map_err(|e| format!("linha {} inválida: {e}", i + 1))?,
        );
    }
    Ok(medidas)
}

/// Converte "0,2000,8000" em lista de números, sem aceitar sobras.
fn lista_usize(texto: &str) -> Result<Vec<usize>, String> {
    let mut lista = Vec::new();
    for parte in texto.split(',') {
        let parte = parte.trim();
        match parte.parse::<usize>() {
            Ok(valor) => lista.push(valor),
            Err(_) => return Err(format!("não é número: {parte:?}")),
        }
    }
    if lista.is_empty() {
        return Err("lista vazia".to_string());
    }
    Ok(lista)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn lista_de_usize_ok() {
        assert_eq!(lista_usize("0, 2000,8000").unwrap(), vec![0, 2000, 8000]);
    }

    #[test]
    fn lista_de_usize_ruim() {
        assert!(lista_usize("").is_err());
        assert!(lista_usize("12,x").is_err());
    }

    #[test]
    fn ler_medidas_vazio_e_ruim() {
        assert_eq!(ler_medidas("\n \n").unwrap(), Vec::new());
        assert!(ler_medidas("{ }\nlixo").is_err());
    }
}
