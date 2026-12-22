//! Busca no DJEN por nome de parte ou empresa, com finalidade declarada.
//! F66.4 — toda consulta é registrada em buscas-por-nome.jsonl.
use anyhow::Context;
use chrono::NaiveDate;
use std::io::Write;
use std::path::{Path, PathBuf};
use zylos_juridico::djen;
use zylos_juridico::djen_parte::{self, RespostaParte, TipoAlvo};

#[derive(Clone, Copy, clap::ValueEnum)]
pub enum TipoCli {
    Pessoa,
    Empresa,
}

impl From<TipoCli> for TipoAlvo {
    fn from(t: TipoCli) -> TipoAlvo {
        match t {
            TipoCli::Pessoa => TipoAlvo::Pessoa,
            TipoCli::Empresa => TipoAlvo::Empresa,
        }
    }
}

#[derive(clap::Args)]
pub struct ArgsDjenParte {
    /// Nome da parte ou razão social, como aparece no processo.
    pub nome: String,
    /// Tipo de alvo: pessoa física ou empresa.
    #[arg(long, value_enum, default_value = "pessoa")]
    pub tipo: TipoCli,
    /// Para que é a busca: obrigatório, fica no registro.
    #[arg(long)]
    pub finalidade: String,
    /// Quem pediu; padrão: USER/USERNAME.
    #[arg(long)]
    pub quem: Option<String>,
    /// Sigla do tribunal, ex.: TJSP.
    #[arg(long)]
    pub tribunal: Option<String>,
    /// Dias para trás, no máximo 365.
    #[arg(long, default_value_t = 30)]
    pub dias: u32,
    /// Pasta do estado; o registro vai em buscas-por-nome.jsonl.
    #[arg(long, env = "ZYLOS_DJEN_ESTADO")]
    pub estado: Option<PathBuf>,
}

fn pasta_padrao() -> anyhow::Result<PathBuf> {
    let base = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .context("não sei onde fica a pasta do usuário; use --estado")?;
    Ok(PathBuf::from(base).join(".zylos").join("djen"))
}

/// Acrescenta uma linha ao registro e força a escrita no disco.
fn gravar_registro(pasta: &Path, linha: &str) -> anyhow::Result<()> {
    std::fs::create_dir_all(pasta)
        .with_context(|| format!("não criei a pasta {}", pasta.display()))?;
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(pasta.join("buscas-por-nome.jsonl"))
        .with_context(|| format!("não abri o registro em {}", pasta.display()))?;
    writeln!(f, "{linha}")?;
    f.sync_all()?;
    Ok(())
}

/// Uma página da consulta por nome (com recibo de saída: o nome vai para fora).
async fn pagina(
    cliente: &reqwest::Client,
    nome: &str,
    tribunal: Option<&str>,
    inicio: NaiveDate,
    fim: NaiveDate,
    n: u32,
) -> anyhow::Result<RespostaParte> {
    let mut consulta: Vec<(&str, String)> = Vec::new();
    consulta.push(("nomeParte", nome.to_string()));
    if let Some(t) = tribunal {
        consulta.push(("siglaTribunal", t.to_string()));
    }
    consulta.push((
        "dataDisponibilizacaoInicio",
        inicio.format("%Y-%m-%d").to_string(),
    ));
    consulta.push((
        "dataDisponibilizacaoFim",
        fim.format("%Y-%m-%d").to_string(),
    ));
    consulta.push(("pagina", n.to_string()));
    consulta.push(("itensPorPagina", djen::ITENS_POR_PAGINA.to_string()));
    {
        use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
        recibo::registrar(
            &Destino::de_url(TipoDestino::Conector, djen::URL_API),
            nome.as_bytes(),
            Consentimento::Aprovacao {
                id: "zylos djen-parte".into(),
            },
        )
        .map_err(|b| anyhow::anyhow!("saída bloqueada antes do envio: {b:?}"))?;
    }
    for tentativa in 0..2 {
        let r = cliente
            .get(djen::URL_API)
            .query(&consulta)
            .header(reqwest::header::ACCEPT, "application/json")
            .send()
            .await
            .context("sem resposta da API do DJEN")?;
        if r.status() == reqwest::StatusCode::TOO_MANY_REQUESTS && tentativa == 0 {
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            continue;
        }
        if !r.status().is_success() {
            anyhow::bail!("a API do DJEN respondeu {}", r.status());
        }
        return r
            .json()
            .await
            .context("a resposta do DJEN não veio no formato esperado");
    }
    anyhow::bail!("a API do DJEN recusou por excesso de consultas duas vezes")
}

/// Roda a busca e devolve o código de saída (0 ok, 1 erro).
pub async fn rodar(a: ArgsDjenParte, json: bool) -> anyhow::Result<i32> {
    let tipo = TipoAlvo::from(a.tipo);
    let quem = a.quem.clone().filter(|s| !s.trim().is_empty()).or_else(|| {
        std::env::var("USER")
            .or_else(|_| std::env::var("USERNAME"))
            .map(|s| s.trim().to_string())
            .ok()
    });
    let quem = quem
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "desconhecido".to_string());
    if let Err(e) = djen_parte::registro(&quem, &a.finalidade, &a.nome, tipo, 0, chrono::Utc::now())
    {
        eprintln!("finalidade recusada: {e}");
        return Ok(1);
    }
    let dias = i64::from(a.dias.clamp(1, 365));
    let fim = chrono::Utc::now().date_naive();
    let inicio = fim - chrono::Duration::days(dias);
    let cliente = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .user_agent("zylos-djen")
        .build()?;
    let mut itens = Vec::new();
    let mut cortado = false;
    for n in 1..=20u32 {
        match pagina(&cliente, &a.nome, a.tribunal.as_deref(), inicio, fim, n).await {
            Ok(p) => {
                let cheio = p.items.len() as u32 >= djen::ITENS_POR_PAGINA;
                itens.extend(p.items);
                if !cheio {
                    break;
                }
                cortado = n == 20;
            }
            Err(e) => {
                eprintln!("erro de consulta (não é 'sem resultados'): {e:#}");
                return Ok(1);
            }
        }
    }
    if cortado {
        eprintln!("aviso: resultado cortado em 20 páginas");
    }
    let ag = djen_parte::agrupar(&itens, &a.nome, tipo);
    let reg = djen_parte::registro(
        &quem,
        &a.finalidade,
        &a.nome,
        tipo,
        ag.processos.len(),
        chrono::Utc::now(),
    )
    .map_err(|e| anyhow::anyhow!("finalidade recusada: {e}"))?;
    let linha = serde_json::to_string(&reg)?;
    let pasta = match a.estado.as_ref() {
        Some(p) => p.clone(),
        None => pasta_padrao()?,
    };
    if let Err(e) = gravar_registro(&pasta, &linha) {
        eprintln!("não gravei o registro da busca; o resultado não será mostrado: {e:#}");
        return Ok(1);
    }
    if json {
        println!("{}", serde_json::to_string(&ag)?);
    } else {
        println!("{}", djen_parte::relatorio(&a.nome, &ag));
    }
    Ok(0)
}
