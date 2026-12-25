//! Busca no DJEN por nome de parte ou empresa, com finalidade declarada.
//! F66.4 — toda consulta é registrada em buscas-por-nome.jsonl.
use anyhow::Context;
use std::io::Write;
use std::path::{Path, PathBuf};
use zylos_juridico::djen_parte::{self, ItemParte, TipoAlvo};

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

/// A chave da comunicação: o id quando houver, senão a serialização JSON do item.
fn chave(item: &ItemParte) -> String {
    match &item.id {
        Some(id) => id.to_string(),
        None => serde_json::to_string(item).unwrap_or_default(),
    }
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
    let mut filtro: Vec<(&str, String)> = Vec::new();
    filtro.push(("nomeParte", a.nome.clone()));
    if let Some(t) = &a.tribunal {
        filtro.push(("siglaTribunal", t.clone()));
    }
    let itens = match zylos_juridico_ferramentas::consulta_djen::Api::oficial()?
        .periodo(&filtro, inicio, fim, "zylos djen-parte", chave)
        .await
    {
        Ok(itens) => itens,
        Err(e) => {
            eprintln!("erro de consulta (não é 'sem resultados'): {e:#}");
            return Ok(1);
        }
    };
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
