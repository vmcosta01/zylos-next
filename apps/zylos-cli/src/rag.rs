//! `zylos-cli rag`: como os documentos da busca são cortados (F74.11 e F74.12). Roda sem gateway,
//! no mesmo índice que ele usa.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::{Args, Subcommand};
use serde_json::json;
use zylos_rag::corte::{Corte, Receita};
use zylos_rag::{ver, Indice};

#[derive(Args)]
pub struct ArgsRag {
    #[command(subcommand)]
    acao: AcaoRag,
}

#[derive(Subcommand)]
enum AcaoRag {
    /// Mostra como um arquivo é cortado, sem indexar
    Pedacos {
        /// Markdown, texto, HTML, DOCX, PDF, planilha ou código
        arquivo: PathBuf,
        /// A receita (padrão: a de ZYLOS_RAG_CORTE), como tokens:270/40;tabelas
        #[arg(long)]
        corte: Option<String>,
        /// Grava uma página HTML com uma cor por pedaço, os tokens e o que se repete
        #[arg(long, value_name = "SAIDA.html")]
        ver: Option<PathBuf>,
    },
    /// As coleções e quantos documentos foram cortados com uma receita antiga
    Colecoes,
    /// Corta de novo, com a receita atual, os documentos feitos com outra
    Reindexar {
        /// Só esta coleção (padrão: todas)
        colecao: Option<String>,
    },
}

pub async fn rodar(args: ArgsRag, json_saida: bool) -> Result<()> {
    let amb = |n: &str| std::env::var(n).ok();
    let receita = zylos_ferramentas::corte_por_bot::receita_do_ambiente(&amb);
    let emb = zylos_rag::do_ambiente(&amb);
    let abrir = |receita: Receita| -> Result<Indice> {
        let caminho = zylos_ferramentas::pasta_documentos(&amb).join("indice.db");
        let i = Indice::abrir(&caminho, emb.clone()).map_err(anyhow::Error::msg)?;
        Ok(i.com_receita(receita))
    };
    match args.acao {
        AcaoRag::Pedacos {
            arquivo,
            corte,
            ver,
        } => {
            let mut receita = receita_pedida(corte.as_deref(), &amb)?;
            if receita.corte.modelo && receita.decisor.is_none() {
                eprintln!(
                    "aviso: `modelo` foi ignorado; diga em ZYLOS_RAG_CORTE_BOT qual bot decide os cortes"
                );
            }
            // Aqui a conta de tokens é o assunto: sempre a mais exata que houver.
            receita.contador = zylos_rag::contador_do_ambiente(&amb);
            pedacos(&arquivo, &receita, &*emb, ver.as_deref(), json_saida).await
        }
        AcaoRag::Colecoes => colecoes(&abrir(receita)?, json_saida),
        AcaoRag::Reindexar { colecao } => reindexar(&abrir(receita)?, colecao, json_saida).await,
    }
}

/// A receita do ambiente com o corte pedido na linha de comando no lugar de `ZYLOS_RAG_CORTE`.
/// Troca antes de montar a receita, porque o bot que decide os cortes só entra se ela pede `modelo`.
fn receita_pedida(corte: Option<&str>, amb: &dyn Fn(&str) -> Option<String>) -> Result<Receita> {
    if let Some(c) = corte {
        Corte::ler(c).map_err(anyhow::Error::msg)?;
    }
    Ok(zylos_ferramentas::corte_por_bot::receita_do_ambiente(
        &|n| match (n, corte) {
            ("ZYLOS_RAG_CORTE", Some(c)) => Some(c.to_string()),
            _ => amb(n),
        },
    ))
}

async fn pedacos(
    arquivo: &Path,
    receita: &Receita,
    emb: &dyn zylos_rag::Embeddings,
    pagina: Option<&Path>,
    json_saida: bool,
) -> Result<()> {
    let bytes = std::fs::read(arquivo).with_context(|| format!("ler {}", arquivo.display()))?;
    let nome = arquivo.file_name().unwrap_or_default().to_string_lossy();
    let cancelar = tokio_util::sync::CancellationToken::new();
    let olhos = receita.olhos.as_deref();
    let (texto, avisos) = zylos_ferramentas::documentos::ler(&nome, bytes, olhos, &cancelar)
        .await
        .map_err(anyhow::Error::msg)?;
    for aviso in avisos {
        eprintln!("{nome}: {aviso}");
    }
    let ps = receita
        .cortar(&nome, &texto, emb)
        .await
        .map_err(anyhow::Error::msg)?;
    let tokens: Vec<usize> = ps
        .iter()
        .map(|p| receita.contador.contar(&p.texto))
        .collect();
    let corte = receita.versao();
    if let Some(saida) = pagina {
        let html = ver::html(&ver::Vista {
            nome: &nome,
            corte: &corte,
            pedacos: &ps,
            tokens: &tokens,
            contador: &receita.contador.nome(),
        });
        std::fs::write(saida, html).with_context(|| format!("gravar {}", saida.display()))?;
    }
    if json_saida {
        let lista: Vec<_> = ps
            .iter()
            .zip(&tokens)
            .map(|(p, t)| {
                json!({"posicao": p.posicao, "secao": p.secao, "pagina": p.pagina, "modalidade": p.modalidade,
                       "tokens": t, "texto": p.texto, "contexto": p.contexto})
            })
            .collect();
        println!("{}", json!({"corte": corte, "pedacos": lista}));
        return Ok(());
    }
    println!("{} pedaços, corte {corte}", ps.len());
    if let Some(saida) = pagina {
        println!("página gravada em {}", saida.display());
        return Ok(());
    }
    for (p, t) in ps.iter().zip(&tokens) {
        let comeco: String = p.texto.split_whitespace().collect::<Vec<_>>().join(" ");
        let comeco: String = comeco.chars().take(70).collect();
        println!("#{:<4} {t:>4} tokens  {}  {comeco}", p.posicao + 1, p.secao);
    }
    Ok(())
}

fn colecoes(i: &Indice, json_saida: bool) -> Result<()> {
    let cs = i.colecoes().map_err(anyhow::Error::msg)?;
    if json_saida {
        println!("{}", serde_json::to_string(&cs)?);
        return Ok(());
    }
    println!("corte atual: {}", i.corte());
    for c in &cs {
        println!(
            "{}: {} documentos, {} pedaços",
            c.nome, c.documentos, c.pedacos
        );
        if c.desatualizados > 0 {
            println!(
                "  {} com corte antigo ({} sem o original guardado): zylos-cli rag reindexar {:?}",
                c.desatualizados, c.sem_texto, c.nome
            );
        }
    }
    Ok(())
}

async fn reindexar(i: &Indice, colecao: Option<String>, json_saida: bool) -> Result<()> {
    let cs = i.colecoes().map_err(anyhow::Error::msg)?;
    if let Some(c) = &colecao {
        anyhow::ensure!(cs.iter().any(|x| x.nome == *c), "não há a coleção {c}");
    }
    let mut feitas = serde_json::Map::new();
    for c in cs {
        if colecao.as_ref().is_some_and(|x| *x != c.nome) {
            continue;
        }
        let r = i
            .reindexar_corte(&c.nome)
            .await
            .map_err(anyhow::Error::msg)?;
        if !json_saida {
            println!("{}: {} refeitos, {} em dia", c.nome, r.refeitos, r.em_dia);
            for d in &r.sem_texto {
                println!("  {d}: sem o original guardado; importe o arquivo de novo");
            }
        }
        feitas.insert(c.nome, json!(r));
    }
    if json_saida {
        println!("{}", serde_json::Value::Object(feitas));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corte_da_linha_de_comando_liga_o_bot() {
        let amb = |n: &str| match n {
            "ZYLOS_RAG_CORTE_BOT" => Some("leitor".to_string()),
            "ZYLOS_RAG_CORTE" => Some("tokens:480".to_string()),
            _ => None,
        };
        let r = receita_pedida(Some("tokens:270;modelo"), &amb).unwrap();
        assert!(r.corte.modelo && r.decisor.is_some());
        assert_eq!(r.corte.versao(), "tokens:270/0;modelo");
        let sem_bot = receita_pedida(Some("tokens:270;modelo"), &|_| None).unwrap();
        assert!(sem_bot.decisor.is_none());
        assert_eq!(
            receita_pedida(None, &amb).unwrap().corte.versao(),
            "tokens:480/0"
        );
        assert!(receita_pedida(Some("bobagem"), &amb).is_err());
    }

    #[tokio::test]
    async fn pagina_dos_pedacos() {
        let dir = tempfile::tempdir().unwrap();
        let (doc, html) = (dir.path().join("a.md"), dir.path().join("a.html"));
        let texto = format!("# Título\n\n{}", "Uma frase do texto. ".repeat(60));
        std::fs::write(&doc, texto).unwrap();
        let r = Receita::from(Corte::ler("tokens:100/20").unwrap());
        let emb = zylos_rag::Hash::default();
        pedacos(&doc, &r, &emb, Some(&html), false).await.unwrap();
        let h = std::fs::read_to_string(html).unwrap();
        assert!(h.contains("#2 · Título") && h.contains("<mark>"));
    }
}
