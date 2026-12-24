//! Comando de linha da bancada: medir, resumir, comparar e planejar.

use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};
use zylos_bancada::corpus::ler_corpus;
use zylos_bancada::medicao::{Alvo, Medida};
use zylos_bancada::relatorio::resumir;

#[derive(Parser)]
#[command(name = "zylos-bancada", version, about = "Bancada de medição do zylos")]
struct Cli {
    #[command(subcommand)]
    comando: Comando,
}

#[derive(Subcommand)]
enum Comando {
    /// Mede alvos contra o corpus e grava cada medida em JSONL
    Medir(ArgsMedir),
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
    /// Mede quanto o servidor relê na 2ª pergunta da conversa (cenários A a E)
    SegundaPergunta(ArgsSegunda),
    /// Planeja camadas e cabeças de KV a partir de JSON
    Planejar {
        #[arg(long)]
        modelo_json: PathBuf,
        #[arg(long)]
        maquina_json: PathBuf,
        #[arg(long)]
        contexto: u32,
        #[arg(long, default_value_t = 16.0)]
        bits_kv: f64,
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

#[derive(clap::Args)]
struct ArgsMedir {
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
}

#[derive(clap::Args)]
struct ArgsSegunda {
    #[arg(long)]
    endereco: String,
    #[arg(long)]
    modelo: String,
    /// Nome da variável de ambiente com a chave (nunca a chave em si)
    #[arg(long)]
    chave_env: Option<String>,
    /// Tamanhos de contexto em tokens, separados por vírgula
    #[arg(long, default_value = "8000,16000")]
    contextos: String,
    /// Cenários: A, B, C, D-salvar, D-restaurar, E
    #[arg(long, default_value = "A,B,C")]
    cenarios: String,
    /// Número de agentes ao mesmo tempo no cenário E (o servidor precisa de `-np` igual)
    #[arg(long, default_value_t = 2)]
    agentes: usize,
    /// Nome do arquivo do slot salvo no cenário D (dentro de --slot-save-path do servidor)
    #[arg(long, default_value = "zylos-d.bin")]
    arquivo_slot: String,
    #[arg(long)]
    saida: PathBuf,
}

/// Roda o subcomando `segunda-pergunta`: grava cada passo em JSONL e imprime o resumo.
async fn cmd_segunda(args: &ArgsSegunda) -> Result<(), String> {
    use std::io::Write;
    use zylos_bancada::segunda_pergunta::{resumo_markdown, rodar, rodar_simultaneas, Cenario};
    let contextos = lista_usize(&args.contextos)?;
    let mut cenarios = Vec::new();
    for parte in args
        .cenarios
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
    {
        cenarios.push(
            Cenario::de_texto(parte).ok_or_else(|| format!("cenário desconhecido: {parte}"))?,
        );
    }
    let chave = match args.chave_env.as_deref() {
        Some(nome) => {
            Some(std::env::var(nome).map_err(|_| format!("variável {nome} não definida"))?)
        }
        None => None,
    };
    let alvo = Alvo {
        endereco: args.endereco.clone(),
        modelo: args.modelo.clone(),
        chave,
    };
    let cliente = zylos_pensar::reqwest::Client::new();
    let mut arquivo = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&args.saida)
        .map_err(|e| format!("não abri {}: {e}", args.saida.display()))?;
    let mut todos = Vec::new();
    for &contexto in &contextos {
        for &cenario in &cenarios {
            eprintln!("cenário {cenario:?}, contexto {contexto}");
            let passos = if cenario == Cenario::E {
                let (passos, vazao) =
                    rodar_simultaneas(&cliente, &alvo, args.agentes, contexto).await;
                eprintln!(
                    "  vazão somada na 2ª rodada: {vazao:.1} tokens/s com {} agentes",
                    args.agentes
                );
                passos
            } else {
                rodar(&cliente, &alvo, cenario, contexto, &args.arquivo_slot).await
            };
            for passo in &passos {
                let linha = serde_json::to_string(passo).map_err(|e| e.to_string())?;
                writeln!(arquivo, "{linha}").map_err(|e| e.to_string())?;
            }
            todos.extend(passos);
        }
    }
    println!("{}", resumo_markdown(&todos));
    Ok(())
}

/// Roda o subcomando `medir`: grava cada `Medida` em JSONL assim que ela termina.
async fn cmd_medir(args: &ArgsMedir) -> Result<(), String> {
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
    let tarefas: Vec<_> = ler_corpus(
        &std::fs::read_to_string(&args.corpus)
            .map_err(|e| format!("não li o corpus {}: {e}", args.corpus.display()))?,
    )?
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
    let taxa = |m: &Medida| m.tempos.geracao_tok_s().unwrap_or(0.0);
    let total = enchimentos.len() * tarefas.len() * (args.rodadas + args.aquecimento) as usize;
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
                    let medida = zylos_bancada::medicao::medir(
                        &cliente,
                        &alvo,
                        tarefa,
                        *enchimento,
                        i + 1,
                        aquecimento,
                    )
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
                        "[{passo}/{total}] {} enchimento {}: {ritmo:.1} tok/s",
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
        Comando::SegundaPergunta(a) => cmd_segunda(&a).await,
        Comando::Resumir { entrada } => cmd_resumir(&entrada),
        Comando::Comparar { a, b } => cmd_comparar(&a, &b),
        Comando::Planejar {
            modelo_json,
            maquina_json,
            contexto,
            bits_kv,
        } => cmd_planejar(&modelo_json, &maquina_json, contexto, bits_kv),
    };
    if let Err(mensagem) = resultado {
        eprintln!("erro: {mensagem}");
        std::process::exit(1);
    }
}

fn cmd_resumir(entrada: &Path) -> Result<(), String> {
    let texto = std::fs::read_to_string(entrada)
        .map_err(|_| format!("não li o arquivo {}", entrada.display()))?;
    let medidas = ler_medidas(&texto)?;
    println!(
        "{}",
        zylos_bancada::relatorio::resumir(&medidas).em_markdown()
    );
    Ok(())
}

fn cmd_comparar(entrada_a: &Path, entrada_b: &Path) -> Result<(), String> {
    let ler = |c: &Path| {
        std::fs::read_to_string(c).map_err(|_| format!("não li o arquivo {}", c.display()))
    };
    let a = ler_medidas(&ler(entrada_a)?)?;
    let b = ler_medidas(&ler(entrada_b)?)?;
    println!(
        "{}",
        zylos_bancada::relatorio::comparar(&a, &b).em_markdown()
    );
    Ok(())
}

fn cmd_planejar(
    modelo_json: &Path,
    maquina_json: &Path,
    contexto: u32,
    bits_kv: f64,
) -> Result<(), String> {
    let ler = |c: &Path| {
        std::fs::read_to_string(c).map_err(|_| format!("não li o arquivo {}", c.display()))
    };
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
        assert!(ler_medidas("\n \n").unwrap().is_empty());
        assert!(ler_medidas("{ }\nlixo").is_err());
    }
}
