//! `zylos peca`: a ficha de cada tipo de peça, a estratégia antes dela, as frentes do caso e o que um
//! documento novo muda (F82.4, F82.8, F82.9, F82.10). Sai com 1 quando falta algo ou há problema.

use anyhow::{Context, Result};
use clap::{Args, Subcommand};
use std::path::{Path, PathBuf};
use zylos_juridico::{estrategia, fichas, frentes, impacto};

#[derive(Args)]
pub struct ArgsPeca {
    #[command(subcommand)]
    pub acao: Acao,
}

#[derive(Subcommand)]
pub enum Acao {
    /// Mostra a ficha de uma peça ou lista todas as fichas
    Ficha {
        /// Nome da peça (sem nome, lista todas)
        nome: Option<String>,
    },
    /// Confere se a peça tem o que a ficha dela pede
    Conferir {
        /// Arquivo da peça
        arquivo: PathBuf,
    },
    /// Gera o pedido de estratégia ou lê uma resposta do modelo
    Estrategia {
        /// Arquivo do caso
        caso: Option<PathBuf>,
        /// Arquivo da resposta do modelo
        #[arg(long)]
        resposta: Option<PathBuf>,
        /// Mostra a estratégia já formatada para a peça
        #[arg(long)]
        para_a_peca: bool,
    },
    /// Mostra o quadro de frentes e os problemas encontrados
    Frentes {
        /// Arquivo JSON com as frentes
        arquivo: PathBuf,
        /// Data de referência (padrão: hoje)
        #[arg(long)]
        hoje: Option<chrono::NaiveDate>,
    },
    /// Confere as marcas de impacto de um documento
    Impacto {
        /// Arquivo JSON com os pontos
        pontos: PathBuf,
        /// Arquivo do documento
        documento: PathBuf,
        /// Arquivo da resposta do modelo
        #[arg(long)]
        resposta: Option<PathBuf>,
    },
}

pub fn rodar(a: ArgsPeca, json: bool) -> Result<i32> {
    match a.acao {
        Acao::Ficha { nome } => ficha(nome, json),
        Acao::Conferir { arquivo } => conferir(&arquivo, json),
        Acao::Estrategia {
            caso,
            resposta,
            para_a_peca,
        } => estrategia(caso, resposta, para_a_peca, json),
        Acao::Frentes { arquivo, hoje } => frentes(&arquivo, hoje, json),
        Acao::Impacto {
            pontos,
            documento,
            resposta,
        } => impacto(&pontos, &documento, resposta, json),
    }
}

pub(crate) fn ler(arquivo: &Path) -> Result<String> {
    std::fs::read_to_string(arquivo).with_context(|| format!("lendo {}", arquivo.display()))
}

pub(crate) fn ler_json<T: serde::de::DeserializeOwned>(arquivo: &Path) -> Result<T> {
    serde_json::from_str(&ler(arquivo)?)
        .with_context(|| format!("{} não é o JSON esperado", arquivo.display()))
}

/// Um item por linha, ou a lista em JSON. Sai com 1 se houver algum.
fn mostrar_problemas(itens: &[impl AsRef<str> + serde::Serialize], json: bool) -> Result<i32> {
    if json {
        println!("{}", serde_json::to_string(itens)?);
    } else {
        for i in itens {
            println!("- {}", i.as_ref());
        }
    }
    Ok(i32::from(!itens.is_empty()))
}

fn ficha(nome: Option<String>, json: bool) -> Result<i32> {
    let Some(nome) = nome else {
        if json {
            println!("{}", serde_json::to_string(fichas::todas())?);
        } else {
            for f in fichas::todas() {
                println!("{}: {}", f.arquivo, f.titulo);
            }
        }
        return Ok(0);
    };
    let Some(f) = fichas::achar(&nome) else {
        eprintln!("não há ficha \"{nome}\"; rode sem nome para ver a lista");
        return Ok(1);
    };
    if json {
        println!("{}", serde_json::to_string(f)?);
    } else {
        print!("{}", f.texto());
    }
    Ok(0)
}

fn conferir(arquivo: &Path, json: bool) -> Result<i32> {
    let peca = ler(arquivo)?;
    let Some(ficha) = fichas::da_peca(&peca) else {
        eprintln!("não reconheci o tipo da peça; ponha o nome dela no título");
        return Ok(1);
    };
    let faltam = ficha.faltam(&peca);
    if !json {
        let resultado = if faltam.is_empty() {
            "nada falta entre os itens conferidos por palavra"
        } else {
            "não achei no texto"
        };
        println!("{}: {resultado}", ficha.titulo);
    }
    mostrar_problemas(&faltam, json)
}

fn estrategia(
    caso: Option<PathBuf>,
    resposta: Option<PathBuf>,
    para_a_peca: bool,
    json: bool,
) -> Result<i32> {
    let Some(resposta) = resposta else {
        let caso = caso.context("diga o arquivo do caso ou --resposta")?;
        println!("{}", estrategia::pedido(&ler(&caso)?));
        return Ok(0);
    };
    let e = match estrategia::ler(&ler(&resposta)?) {
        Ok(e) => e,
        Err(problema) => {
            eprintln!("estratégia recusada: {problema}");
            return Ok(1);
        }
    };
    if json {
        println!("{}", serde_json::to_string(&e)?);
    } else if para_a_peca {
        print!("{}", estrategia::para_a_peca(&e));
    } else {
        print!("{}", estrategia::texto(&e));
    }
    Ok(0)
}

fn frentes(arquivo: &Path, hoje: Option<chrono::NaiveDate>, json: bool) -> Result<i32> {
    mostrar_frentes(&ler_json::<Vec<frentes::Frente>>(arquivo)?, hoje, json)
}

/// Mostra o quadro das frentes e os problemas, se houver.
pub fn mostrar_frentes(
    f: &[frentes::Frente],
    hoje: Option<chrono::NaiveDate>,
    json: bool,
) -> Result<i32> {
    let problemas = frentes::problemas(f);
    if json {
        return mostrar_problemas(&problemas, json);
    }
    let hoje = hoje.unwrap_or_else(|| chrono::Local::now().date_naive());
    print!("{}", frentes::quadro(f, hoje));
    if !problemas.is_empty() {
        println!("## A corrigir\n");
    }
    mostrar_problemas(&problemas, json)
}

/// Mostra o que volta para análise e quantos ficam como estão.
pub fn mostrar_refazer(refazer: &[String], total: usize, json: bool) -> Result<i32> {
    if json {
        println!("{}", serde_json::to_string(refazer)?);
        return Ok(0);
    }
    for id in refazer {
        println!("- {id}");
    }
    println!(
        "{} voltam para análise, {} ficam como estão",
        refazer.len(),
        total.saturating_sub(refazer.len())
    );
    Ok(0)
}

fn impacto(pontos: &Path, documento: &Path, resposta: Option<PathBuf>, json: bool) -> Result<i32> {
    let pontos: Vec<impacto::Ponto> = ler_json(pontos)?;
    let documento = ler(documento)?;
    let Some(resposta) = resposta else {
        println!("{}", impacto::pedido(&pontos, &documento));
        return Ok(0);
    };
    let marcas = match impacto::ler_marcas(&ler(&resposta)?) {
        Ok(m) => m,
        Err(problema) => {
            eprintln!("marcas recusadas: {problema}");
            return Ok(1);
        }
    };
    let problemas = impacto::conferir(&pontos, &marcas, &documento);
    if !problemas.is_empty() {
        return mostrar_problemas(&problemas, json);
    }
    mostrar_refazer(&impacto::a_refazer(&pontos, &marcas), pontos.len(), json)
}
