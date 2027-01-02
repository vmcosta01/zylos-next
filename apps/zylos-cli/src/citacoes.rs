//! Confere as citações de lei de um texto contra o acervo local de normas.
//! Com --buscar procura texto no acervo; com --importar traz o ctresb/leis.
//! Sai com 1 quando alguma citação aponta artigo inexistente ou referência reprovada, ou quando o
//! `--bot` não confirma que uma frase diz o que o artigo diz.

use std::io::Read;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Args;
use zylos_juridico::acervo_ctresb::Recorte;
use zylos_juridico::frase_fiel::{self, Classe, Conferido};

/// Opções de `zylos citacoes`.
#[derive(Args)]
pub struct ArgsCitacoes {
    /// O arquivo com o texto, ou `-` para a entrada padrão.
    pub arquivo: Option<String>,
    /// Pasta do acervo de normas, a que tem `jsonl/`.
    #[arg(long, env = "ZYLOS_CORPUS_LEIS")]
    pub acervo: PathBuf,
    /// Procurar texto no acervo e listar os achados.
    #[arg(long)]
    pub buscar: Option<String>,
    /// Filtra a busca por norma.
    #[arg(long)]
    pub norma: Option<String>,
    /// Filtra a busca por categoria de norma.
    #[arg(long)]
    pub categoria: Option<String>,
    /// Mostra só os dispositivos vigentes.
    #[arg(long)]
    pub so_vigentes: bool,
    /// Máximo de achados da busca.
    #[arg(long, default_value_t = 10)]
    pub limite: usize,
    /// Clone do ctresb/leis de onde importar as normas.
    #[arg(long)]
    pub importar: Option<PathBuf>,
    /// Recortes importados, separados por vírgula.
    #[arg(
        long,
        value_delimiter = ',',
        default_value = "constituicao,codigos,sumulas"
    )]
    pub recortes: Vec<String>,
    /// Conferir sha256 e intervalo das referências citadas.
    #[arg(long)]
    pub conferir_referencia: bool,
    /// Clone local do acervo, usado na conferência de referências.
    #[arg(long, env = "ZYLOS_LEIS_CLONE")]
    pub clone: Option<PathBuf>,
    /// Ano dos fatos: marca ⏳ a redação citada que é posterior a ele.
    #[arg(long)]
    pub ano_fatos: Option<i32>,
    /// Bot que compara cada frase com o artigo citado; use um modelo diferente do que escreveu.
    #[arg(long)]
    pub bot: Option<String>,
}

fn recortes(v: &[String]) -> Result<Vec<Recorte>> {
    let mut saida = Vec::with_capacity(v.len());
    for item in v {
        let chave = item.trim().to_lowercase();
        let recorte = match chave.as_str() {
            "constituicao" => Recorte::Constituicao,
            "codigos" => Recorte::Codigos,
            "federais" => Recorte::LeisFederais,
            "sumulas" => Recorte::Sumulas,
            outro => anyhow::bail!(
                "recorte desconhecido: {outro} (use constituicao, codigos, federais, sumulas)"
            ),
        };
        saida.push(recorte);
    }
    if saida.is_empty() {
        anyhow::bail!("nenhum recorte informado");
    }
    Ok(saida)
}

/// F107.3: o bot lê cada frase junto do artigo. Falha do modelo nunca vira "fiel".
async fn comparar(
    bot: &str,
    pedidos: Vec<frase_fiel::Pedido>,
) -> Vec<(frase_fiel::Pedido, Conferido)> {
    let cfg = zylos_pensar::Config::do_ambiente();
    let cliente = reqwest::Client::new();
    let ambiente = |k: &str| std::env::var(k).ok();
    let mut itens = Vec::new();
    for p in pedidos {
        let pergunta = format!("{}\n\n{}", frase_fiel::SISTEMA, frase_fiel::instrucao(&p));
        let conferido =
            match zylos_pensar::perguntar(&cfg, &cliente, &ambiente, bot, &pergunta).await {
                Ok(r) => frase_fiel::conferir(&p, &r.resposta),
                Err(e) => Conferido::Recusado(format!("o modelo não respondeu: {e}")),
            };
        itens.push((p, conferido));
    }
    itens
}

/// Roda e devolve o código de saída.
pub async fn rodar(a: ArgsCitacoes, json: bool) -> Result<i32> {
    if let Some(clone) = a.importar.as_ref() {
        let res = zylos_juridico::importar::importar(clone, &a.acervo, &recortes(&a.recortes)?)
            .context("importando o ctresb/leis")?;
        let commit = match &res.commit {
            Some(c) => c.chars().take(10).collect::<String>(),
            None => "?".to_string(),
        };
        if json {
            println!("{}", serde_json::to_string(&res)?);
        } else {
            println!(
                "importados: {} dispositivos em {} normas ({} arquivos lidos; {}; commit {})",
                res.dispositivos,
                res.normas_escritas,
                res.arquivos_lidos,
                if res.incremental {
                    "incremental"
                } else {
                    "completo"
                },
                commit
            );
        }
        return Ok(0);
    }
    if let Some(q) = a.buscar.as_ref() {
        let idx = zylos_juridico::indice::Indice::abrir(&a.acervo)
            .context("abrindo o índice do acervo")?;
        let f = zylos_juridico::indice::Filtro {
            norma: a.norma.clone(),
            categoria: a.categoria.clone(),
            so_vigentes: a.so_vigentes,
        };
        let achados = idx.buscar(q, &f, a.limite)?;
        if json {
            println!("{}", serde_json::to_string(&achados)?);
        } else {
            for x in &achados {
                println!(
                    "{} art. {} — {}{}",
                    x.norma,
                    x.artigo,
                    x.trecho,
                    if x.revogada { " (revogada)" } else { "" }
                );
                if let Some(rf) = &x.referencia {
                    println!("   └─ {}:{}-{}", rf.caminho, rf.linhas.0, rf.linhas.1);
                }
            }
        }
        return Ok(0);
    }
    let Some(arq) = a.arquivo.as_deref() else {
        anyhow::bail!("diga o arquivo (ou -), --buscar ou --importar");
    };
    let texto = if arq == "-" {
        let mut t = String::new();
        std::io::stdin()
            .read_to_string(&mut t)
            .context("lendo o texto do stdin")?;
        t
    } else {
        std::fs::read_to_string(arq).with_context(|| format!("lendo o arquivo {}", arq))?
    };
    let acervo = zylos_juridico::Acervo::carregar(&a.acervo).context("carregando o acervo")?;
    let r = zylos_juridico::verificar::verificar_na_data(&texto, &acervo, a.ano_fatos);
    let frases = match a.bot.as_deref() {
        Some(bot) => Some(comparar(bot, frase_fiel::pedidos(&texto, &r, &acervo)).await),
        None => None,
    };
    if json {
        let mut saida = serde_json::to_value(&r)?;
        if let Some(f) = &frases {
            saida["frases"] = serde_json::to_value(f)?;
        }
        println!("{saida}");
    } else {
        if let Some(f) = &frases {
            println!("{}", frase_fiel::relatorio(f, 0));
        }
        print!("{}", zylos_juridico::relatorio_texto(&r));
    }
    if a.conferir_referencia && a.clone.is_none() {
        anyhow::bail!("--conferir-referencia precisa de --clone (ou ZYLOS_LEIS_CLONE)");
    }
    let fiel = |c: &Conferido| matches!(c, Conferido::Aceito(p) if p.classe == Classe::Fiel);
    let frase_ruim = frases.iter().flatten().any(|(_, c)| !fiel(c));
    let mut ruim = r.tem_inexistente() || frase_ruim;
    if a.conferir_referencia {
        for item in &r.itens {
            let Some(rf) = &item.referencia else { continue };
            let cit = &item.citacao.texto;
            let sha = rf.sha256.chars().take(12).collect::<String>();
            let cm = match &rf.commit {
                Some(c) => c.chars().take(10).collect::<String>(),
                None => "?".to_string(),
            };
            if !json {
                println!(
                    "🔗 {} → {}:{}-{} sha256 {} @{}",
                    cit, rf.caminho, rf.linhas.0, rf.linhas.1, sha, cm
                );
            }
            if let Some(c) = a.clone.as_deref() {
                if let Some(m) = zylos_juridico::indice::conferir_referencia(c, rf)
                    .with_context(|| format!("conferindo {} no clone", rf.caminho))?
                {
                    if json {
                        eprintln!("❌ {cit}: {m}")
                    } else {
                        println!("❌ {cit}: {m}")
                    }
                    ruim = true;
                }
            }
        }
    }
    // Quem chama sai com `process::exit`, que não esvazia a saída padrão.
    std::io::Write::flush(&mut std::io::stdout())?;
    Ok(i32::from(ruim))
}
