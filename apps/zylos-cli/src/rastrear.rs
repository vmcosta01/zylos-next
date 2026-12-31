//! `zylos-cli crawl`: rastreia um site nesta máquina (sem gateway) e grava o Markdown.

use std::path::PathBuf;

use anyhow::{bail, Context};
use serde_json::Value;
use tokio_util::sync::CancellationToken;
use zylos_rastreador::ferramenta::nome_arquivo;
use zylos_rastreador::{Modo, Pedido, Rastreador, Situacao};

#[derive(clap::Args, Debug)]
pub struct ArgsCrawl {
    /// URL de partida
    pub url: String,
    #[arg(long, default_value_t = 2)]
    pub profundidade: u32,
    #[arg(long, default_value_t = 50)]
    pub max_paginas: usize,
    /// bfs, dfs ou melhor (precisa de --consulta)
    #[arg(long, default_value = "bfs")]
    pub modo: String,
    /// Assunto: prioriza páginas e grava também o trecho ajustado
    #[arg(long)]
    pub consulta: Option<String>,
    /// Glob de URL a incluir (pode repetir)
    #[arg(long)]
    pub incluir: Vec<String>,
    /// Glob de URL a excluir (pode repetir)
    #[arg(long)]
    pub excluir: Vec<String>,
    /// Lê o sitemap.xml
    #[arg(long)]
    pub sitemap: bool,
    /// Requisições por segundo ao mesmo domínio
    #[arg(long, default_value_t = 2.0)]
    pub por_segundo: f64,
    /// Pasta onde gravar as páginas
    #[arg(long, default_value = "rastreio")]
    pub saida: PathBuf,
    /// Retoma um rastreamento parado (id mostrado no início)
    #[arg(long)]
    pub retomar: Option<String>,
}

pub async fn crawl(json: bool, a: ArgsCrawl) -> anyhow::Result<()> {
    let estado_dir = a.saida.join(".zylos-rastreio");
    let amb = |n: &str| std::env::var(n).ok();
    let op = zylos_ferramentas::web::OpcoesWeb::do_ambiente(&amb);
    let navegador = zylos_ferramentas::renderizar::do_ambiente(&amb, &op);
    let mut r = Rastreador::novo(&estado_dir, op);
    if let Some(n) = navegador {
        r = r.com_renderizador(n);
    }
    let id = match &a.retomar {
        Some(id) => {
            let mut e = r.estado(id).context("rastreamento não encontrado")?;
            if e.situacao != Situacao::Rodando {
                e.situacao = Situacao::Rodando;
                std::fs::write(
                    estado_dir.join(id).join("estado.json"),
                    serde_json::to_vec(&e)?,
                )?;
            }
            id.clone()
        }
        None => {
            let mut p = Pedido::novo(&a.url);
            p.profundidade = a.profundidade;
            p.max_paginas = a.max_paginas;
            p.modo = match a.modo.as_str() {
                "bfs" => Modo::Bfs,
                "dfs" => Modo::Dfs,
                "melhor" => Modo::Melhor,
                m => bail!("modo {m} não existe (bfs, dfs, melhor)"),
            };
            p.consulta = a.consulta.clone();
            p.incluir = a.incluir.clone();
            p.excluir = a.excluir.clone();
            p.sitemap = a.sitemap;
            p.por_segundo = a.por_segundo;
            r.criar(p).map_err(anyhow::Error::msg)?.id
        }
    };
    if !json {
        eprintln!("rastreamento {id} (retome com --retomar {id})");
    }
    let cancelar = CancellationToken::new();
    let c2 = cancelar.clone();
    tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            c2.cancel();
        }
    });
    let (tx, mut rx) = tokio::sync::broadcast::channel::<Value>(256);
    let mostrar = !json;
    let impressora = tokio::spawn(async move {
        while let Ok(v) = rx.recv().await {
            if !mostrar {
                continue;
            }
            match v["tipo"].as_str() {
                Some("pagina") => eprintln!(
                    "[{}] {} {}",
                    v["n"],
                    v["url"].as_str().unwrap_or(""),
                    if v["do_cache"] == true { "(cache)" } else { "" }
                ),
                Some("erro") => eprintln!(
                    "erro {}: {}",
                    v["url"].as_str().unwrap_or(""),
                    v["erro"].as_str().unwrap_or("")
                ),
                _ => {}
            }
        }
    });
    let e = r.rodar(&id, cancelar, Some(tx)).await;
    zylos_ferramentas::navegador::encerrar_todos().await;
    let e = e.map_err(anyhow::Error::msg)?;
    let _ = impressora.await;
    std::fs::create_dir_all(&a.saida)?;
    let mut indice = format!("# Rastreio de {}\n\n", e.pedido.url);
    let paginas = r.paginas(&id, 1, zylos_rastreador::rastrear::MAX_PAGINAS);
    for p in &paginas {
        let nome = nome_arquivo(p.n, &p.url);
        let mut txt = format!(
            "# {}\n\nFonte: {}\n\n{}\n",
            p.documento.titulo, p.url, p.documento.markdown
        );
        if let Some(aj) = p.ajustado.as_deref().filter(|t| !t.is_empty()) {
            txt = format!("{txt}\n---\n\n## Trecho sobre a consulta\n\n{aj}\n");
        }
        std::fs::write(a.saida.join(&nome), txt)?;
        indice.push_str(&format!("- [{}]({nome}) {}\n", p.documento.titulo, p.url));
    }
    std::fs::write(a.saida.join("INDICE.md"), indice)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&e.resumo())?);
    } else {
        println!(
            "{} página(s) em {} ({}, {} do cache, {} erro(s)).",
            paginas.len(),
            a.saida.display(),
            e.motivo.clone().unwrap_or_default(),
            e.do_cache,
            e.erros.len()
        );
    }
    Ok(())
}
