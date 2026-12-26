//! `zylos-cli documentos`: conferências de markdown que rodam sem gateway (F45.5).

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use clap::{Args, Subcommand};
use serde_json::json;
use zylos_documentos::{links, proibidos};

#[derive(Args)]
pub struct ArgsDocumentos {
    #[command(subcommand)]
    acao: AcaoDocumentos,
}

#[derive(Subcommand)]
enum AcaoDocumentos {
    /// Põe no ar os documentos e skills que passam na conferência; o reprovado espera, e a
    /// versão antiga dele continua no ar (F39.107 e F39.108)
    Publicar {
        /// A pasta com os `.md` e as skills
        origem: PathBuf,
        /// Onde publicar (padrão: `publicado`, na pasta do zylos)
        #[arg(long)]
        destino: Option<PathBuf>,
    },
    /// Links relativos e entradas de CONTEXT.md quebrados; notas `status: stub` ficam de fora
    Links {
        /// A pasta a conferir (padrão: a atual)
        pasta: Option<PathBuf>,
    },
    /// Confere arquivos (ou pastas: .md, .txt, .rs) contra uma lista de termos proibidos (F45.7)
    Proibidos {
        /// A lista: um termo ou uma impressão `sha256:<hex>` por linha
        lista: PathBuf,
        /// Arquivos ou pastas a conferir
        #[arg(required = true)]
        alvos: Vec<PathBuf>,
    },
    /// A impressão de um termo, para pôr numa lista pública sem o termo em claro
    Impressao { termo: String },
    /// Gera o _index.md de cada pasta com notas (F45.9); --conferir só aponta os desatualizados
    Indice {
        /// A pasta (padrão: a atual)
        pasta: Option<PathBuf>,
        /// Não grava: sai com erro se algum índice está desatualizado (para o CI)
        #[arg(long)]
        conferir: bool,
    },
    /// Frases de 8+ palavras repetidas em arquivos diferentes: uma casa por fato (F45.13)
    Fatos {
        /// A pasta (padrão: a atual)
        pasta: Option<PathBuf>,
    },
    /// Quem é afetado se este documento mudar: consumes/produces, CONTEXT.md, links e consumidores de fora (F45.10)
    Impacto {
        /// O arquivo, relativo à pasta
        alvo: String,
        /// A pasta do projeto (padrão: a atual)
        #[arg(long)]
        pasta: Option<PathBuf>,
    },
    /// Reorganizar pastas com segurança: propor (mostra o hash) e aplicar com o hash aprovado (F45.11)
    Reorganizar {
        #[command(subcommand)]
        acao: AcaoReorganizar,
    },
    /// Teste do agente frio: dá para se orientar só lendo os arquivos? (F45.12)
    Frio {
        /// A pasta (padrão: a atual)
        pasta: Option<PathBuf>,
    },
}

#[derive(Subcommand)]
enum AcaoReorganizar {
    /// Mostra o que o plano faria e o hash a aprovar
    Propor {
        /// O plano: `[[mover]] de = "a/x.md" para = "b/x.md"`
        plano: PathBuf,
        /// A pasta do projeto (padrão: a atual)
        #[arg(long)]
        pasta: Option<PathBuf>,
    },
    /// Aplica o plano; recusa se o disco mudou desde a proposta
    Aplicar {
        plano: PathBuf,
        /// O hash mostrado pelo propor
        #[arg(long)]
        aprovado: String,
        #[arg(long)]
        pasta: Option<PathBuf>,
    },
}

pub fn rodar(args: ArgsDocumentos, json_saida: bool) -> Result<()> {
    match args.acao {
        AcaoDocumentos::Links { pasta } => {
            links(pasta.unwrap_or_else(|| PathBuf::from(".")), json_saida)
        }
        AcaoDocumentos::Publicar { origem, destino } => publicar(&origem, destino, json_saida),
        AcaoDocumentos::Proibidos { lista, alvos } => conferir_proibidos(&lista, &alvos),
        AcaoDocumentos::Impressao { termo } => {
            // A conferência só olha sequências de até 6 palavras: impressão maior nunca acharia.
            if proibidos::normalizar(&termo).len() > 6 {
                bail!("o termo passa de 6 palavras e nunca seria achado");
            }
            println!("{}", proibidos::impressao(&termo));
            Ok(())
        }
        AcaoDocumentos::Indice { pasta, conferir } => indice(&pasta_ou_atual(pasta), conferir),
        AcaoDocumentos::Fatos { pasta } => fatos(&pasta_ou_atual(pasta)),
        AcaoDocumentos::Frio { pasta } => frio(&pasta_ou_atual(pasta)),
        AcaoDocumentos::Impacto { alvo, pasta } => {
            impacto(&pasta_ou_atual(pasta), &alvo, json_saida)
        }
        AcaoDocumentos::Reorganizar { acao } => reorganizar(acao),
    }
}

fn pasta_ou_atual(pasta: Option<PathBuf>) -> PathBuf {
    pasta.unwrap_or_else(|| PathBuf::from("."))
}

fn indice(pasta: &Path, so_conferir: bool) -> Result<()> {
    if !so_conferir {
        let gravados = zylos_documentos::indice_pasta::aplicar(pasta)
            .with_context(|| format!("gravar os índices em {}", pasta.display()))?;
        println!("{gravados} índice(s) gravado(s)");
        return Ok(());
    }
    let velhos = zylos_documentos::indice_pasta::conferir(pasta);
    for v in &velhos {
        eprintln!("desatualizado: {}", v.display());
    }
    if !velhos.is_empty() {
        bail!(
            "{} índice(s) desatualizado(s): rode zylos-cli documentos indice",
            velhos.len()
        );
    }
    println!("índices em dia");
    Ok(())
}

fn publicar(origem: &Path, destino: Option<PathBuf>, json_saida: bool) -> Result<()> {
    use zylos_documentos::publicacao::{publicar, Resultado};
    let casa = crate::mods::casa();
    let destino = destino.unwrap_or_else(|| casa.join("publicado"));
    let conferir = |md: &str| -> Vec<String> {
        zylos_skills::escrita::lint(md)
            .into_iter()
            .filter(|a| a.bloqueia)
            .map(|a| a.detalhe)
            .collect()
    };
    let assinar = |pasta: &Path, versao: u64| -> Result<(), String> {
        let chave = crate::mods::obter_ou_criar_chave(&casa).map_err(|e| format!("{e:#}"))?;
        zylos_assinatura::assinar_pasta(pasta, "publicacao", versao, &chave)
            .map(drop)
            .map_err(|e| e.to_string())
    };
    let feito = publicar(origem, &destino, &conferir, &assinar, chrono::Utc::now())
        .map_err(anyhow::Error::msg)?;
    let (frase, estado) = match feito {
        Resultado::NadaAPublicar(e) => (format!("nada a publicar (versão {} no ar)", e.versao), e),
        Resultado::Publicada(e) => (format!("publicada a versão {}", e.versao), e),
    };
    if json_saida {
        println!("{}", serde_json::to_string_pretty(&estado)?);
        return Ok(());
    }
    println!("{frase}: {} item(ns) no ar", estado.publicados.len());
    if !estado.aguardando.is_empty() {
        println!("{} aguardando correção:", estado.aguardando.len());
    }
    for a in &estado.aguardando {
        let no_ar = if a.segue_no_ar {
            " (a versão antiga segue no ar)"
        } else {
            ""
        };
        println!("  {}{no_ar}: {}", a.item, a.motivos.join("; "));
    }
    Ok(())
}

fn impacto(pasta: &Path, alvo: &str, json_saida: bool) -> Result<()> {
    if !pasta.join(alvo).exists() {
        bail!("{alvo} não existe em {}", pasta.display());
    }
    let i = zylos_grafo_codigo::impacto_docs::impacto(pasta, alvo);
    if json_saida {
        println!("{}", serde_json::to_string(&i)?);
        return Ok(());
    }
    println!("Se você mexer em {alvo}:");
    for (titulo, lista) in [
        ("consomem direto", &i.diretos),
        ("consomem o que esses produzem", &i.indiretos),
        ("de fora do projeto", &i.de_fora),
    ] {
        println!(
            "  {titulo}: {}",
            if lista.is_empty() {
                "nenhum".to_string()
            } else {
                lista.join(", ")
            }
        );
    }
    Ok(())
}

fn ler_plano(caminho: &Path) -> Result<zylos_documentos::reorganizar::Plano> {
    let texto =
        std::fs::read_to_string(caminho).with_context(|| format!("ler {}", caminho.display()))?;
    zylos_documentos::reorganizar::Plano::ler(&texto).map_err(anyhow::Error::msg)
}

fn reorganizar(acao: AcaoReorganizar) -> Result<()> {
    use zylos_documentos::reorganizar::{aplicar, propor};
    match acao {
        AcaoReorganizar::Propor { plano, pasta } => {
            let p =
                propor(&pasta_ou_atual(pasta), &ler_plano(&plano)?).map_err(anyhow::Error::msg)?;
            for (de, para) in &p.movimentos {
                println!("mover {de} -> {para}");
            }
            for (arquivo, de, para) in &p.links_a_atualizar {
                println!("link em {arquivo}: {de} -> {para}");
            }
            println!(
                "para aplicar: zylos-cli documentos reorganizar aplicar {} --aprovado {}",
                plano.display(),
                p.hash
            );
            Ok(())
        }
        AcaoReorganizar::Aplicar {
            plano,
            aprovado,
            pasta,
        } => {
            aplicar(&pasta_ou_atual(pasta), &ler_plano(&plano)?, &aprovado)
                .map_err(anyhow::Error::msg)?;
            println!("reorganizado, sem link quebrado");
            Ok(())
        }
    }
}

fn frio(pasta: &Path) -> Result<()> {
    let relatorio = zylos_documentos::agente_frio::frio(pasta);
    for n in &relatorio.notas {
        println!("nota: {n}");
    }
    for p in &relatorio.problemas {
        eprintln!("problema: {p}");
    }
    if !relatorio.problemas.is_empty() {
        bail!(
            "{} problema(s): um agente sem contexto não se orienta nesta pasta",
            relatorio.problemas.len()
        );
    }
    println!("um agente sem contexto se orienta nesta pasta");
    Ok(())
}

fn fatos(pasta: &Path) -> Result<()> {
    let duplicados = zylos_documentos::fatos::fatos(pasta);
    for d in &duplicados {
        eprintln!("\"{}\"\n  em {}", d.trecho, d.lugares_texto());
        eprintln!("  deixe em {} e ponha um link nos outros", d.lugares[0].0);
    }
    if !duplicados.is_empty() {
        bail!("{} fato(s) repetido(s)", duplicados.len());
    }
    println!("nenhum fato repetido");
    Ok(())
}

fn links(pasta: PathBuf, json_saida: bool) -> Result<()> {
    let relatorio = links::conferir(&pasta);
    if json_saida {
        let quebrados: Vec<_> = relatorio
            .quebrados
            .iter()
            .map(|q| json!({"arquivo": q.arquivo, "destino": q.destino}))
            .collect();
        let saida = json!({
            "quebrados": quebrados,
            "stubs": relatorio.stubs,
            "arquivos": relatorio.arquivos,
        });
        println!("{saida}");
    } else {
        for q in &relatorio.quebrados {
            eprintln!("{} -> {}", q.arquivo, q.destino);
        }
        println!("{} notas em rascunho (status: stub)", relatorio.stubs.len());
    }
    if !relatorio.quebrados.is_empty() {
        bail!(
            "{} link(s) ou entrada(s) quebrado(s) em {} arquivo(s)",
            relatorio.quebrados.len(),
            relatorio.arquivos
        );
    }
    Ok(())
}

/// Os arquivos a conferir: o próprio arquivo, ou os .md/.txt/.rs dentro da pasta.
fn arquivos_de(alvo: &Path, saida: &mut Vec<PathBuf>) -> Result<()> {
    if alvo.is_file() {
        saida.push(alvo.to_path_buf());
        return Ok(());
    }
    for entrada in std::fs::read_dir(alvo).with_context(|| format!("ler {}", alvo.display()))? {
        let caminho = entrada?.path();
        let conferido = caminho
            .extension()
            .is_some_and(|e| e == "md" || e == "txt" || e == "rs");
        if caminho.is_dir() {
            arquivos_de(&caminho, saida)?;
        } else if conferido {
            saida.push(caminho);
        }
    }
    Ok(())
}

fn conferir_proibidos(lista: &Path, alvos: &[PathBuf]) -> Result<()> {
    let texto =
        std::fs::read_to_string(lista).with_context(|| format!("ler {}", lista.display()))?;
    let lista = proibidos::Lista::ler(&texto);
    let mut arquivos = Vec::new();
    for alvo in alvos {
        arquivos_de(alvo, &mut arquivos)?;
    }
    let mut total = 0;
    for arquivo in &arquivos {
        let Ok(conteudo) = std::fs::read_to_string(arquivo) else {
            continue;
        };
        for achado in lista.conferir(&conteudo) {
            let termo = achado
                .termo
                .as_deref()
                .unwrap_or("termo da lista (impressão)");
            eprintln!("{}:{}: {termo}", arquivo.display(), achado.linha);
            total += 1;
        }
    }
    if total > 0 {
        bail!(
            "{total} termo(s) proibido(s) em {} arquivo(s) conferido(s)",
            arquivos.len()
        );
    }
    println!("proibidos: ok ({} arquivo(s))", arquivos.len());
    Ok(())
}
