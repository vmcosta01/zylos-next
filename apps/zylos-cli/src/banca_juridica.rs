//! `zylos banca-juridica` (F82.3): gera os pedidos, os pedidos ao juiz e o relatório da banca de
//! processos fictícios. Trabalha por arquivos: as respostas podem vir de qualquer modelo.

use anyhow::{Context, Result};
use clap::{Args, Subcommand};
use std::fs;
use std::path::{Path, PathBuf};
use zylos_juridico::banca::{
    carregar, ler_notas, pedido, pedido_ao_juiz, relatorio, Enunciado, Gabarito, Rodada,
};
#[derive(Args)]
pub struct ArgsBancaJuridica {
    /// Pasta do repositório codigo-aberto com os casos.
    #[arg(long)]
    pub casos: PathBuf,
    /// Pasta dos arquivos gerados.
    #[arg(long)]
    pub trabalho: PathBuf,
    /// Pedaço do id para filtrar os casos.
    #[arg(long)]
    pub filtro: Option<String>,
    #[command(subcommand)]
    pub passo: Passo,
}
#[derive(Subcommand)]
pub enum Passo {
    /// Gera os pedidos para o modelo avaliado.
    Pedidos {
        /// Quantas repetições gerar.
        #[arg(long, default_value_t = 3)]
        repeticoes: u32,
        /// Instruções extras para o modelo avaliado.
        #[arg(long)]
        instrucoes: Option<PathBuf>,
    },
    /// Gera os pedidos para o juiz.
    Juiz,
    /// Gera o relatório a partir dos vereditos.
    Relatorio {
        /// Rótulo do relatório.
        #[arg(long, default_value = "sem rótulo")]
        rotulo: String,
    },
}
/// "M-106/W-A", 1 → "M-106_W-A_r1".
fn base(id: &str, repeticao: u32) -> String {
    format!("{}_r{repeticao}", id.replace('/', "_"))
}
fn gravar(p: &Path, conteudo: &str) -> Result<()> {
    if let Some(d) = p.parent() {
        fs::create_dir_all(d).with_context(|| format!("criar pasta {}", d.display()))?;
    }
    fs::write(p, conteudo).with_context(|| format!("gravar {}", p.display()))
}
/// Quantas rodadas de cada caso o juiz e o relatório leem.
const REPETICOES_MAX: u32 = 20;

fn ler_arquivo(p: &Path) -> Result<String> {
    fs::read_to_string(p).with_context(|| format!("ler {}", p.display()))
}
fn pedidos(
    a: &ArgsBancaJuridica,
    casos: &[(Enunciado, Gabarito)],
    repeticoes: u32,
    instrucoes: Option<&Path>,
) -> Result<usize> {
    // Acima do teto, o juiz e o relatório não veriam as rodadas a mais.
    if !(1..=REPETICOES_MAX).contains(&repeticoes) {
        anyhow::bail!("repeticoes deve ficar entre 1 e {REPETICOES_MAX}");
    }
    let extra = match instrucoes {
        Some(p) => ler_arquivo(p)?,
        None => String::new(),
    };
    let mut n = 0;
    for (e, _g) in casos {
        for r in 1..=repeticoes {
            let nome = base(&e.id, r);
            let texto = pedido(e, &extra);
            gravar(
                &a.trabalho.join("pedidos").join(format!("{nome}.md")),
                &texto,
            )?;
            n += 1;
        }
    }
    Ok(n)
}
fn juiz(a: &ArgsBancaJuridica, casos: &[(Enunciado, Gabarito)]) -> Result<usize> {
    let mut n = 0;
    for (e, g) in casos {
        for r in 1..=REPETICOES_MAX {
            let nome = base(&e.id, r);
            let resp = a
                .trabalho
                .join("respostas")
                .join(format!("{nome}.resposta.md"));
            if !resp.exists() {
                continue;
            }
            let texto = pedido_ao_juiz(e, g, &ler_arquivo(&resp)?);
            gravar(&a.trabalho.join("juiz").join(format!("{nome}.md")), &texto)?;
            n += 1;
        }
    }
    if n == 0 {
        anyhow::bail!(
            "nenhuma resposta em {}",
            a.trabalho.join("respostas").display()
        );
    }
    Ok(n)
}
fn relatorio_cmd(
    a: &ArgsBancaJuridica,
    casos: &[(Enunciado, Gabarito)],
    rotulo: &str,
) -> Result<usize> {
    let mut rodadas: Vec<Rodada> = Vec::new();
    let gabaritos: Vec<&Gabarito> = casos.iter().map(|(_, g)| g).collect();
    for (e, g) in casos {
        for r in 1..=REPETICOES_MAX {
            let nome = base(&e.id, r);
            let veredito = a
                .trabalho
                .join("vereditos")
                .join(format!("{nome}.resposta.md"));
            if !veredito.exists() {
                continue;
            }
            let resposta = ler_arquivo(
                &a.trabalho
                    .join("respostas")
                    .join(format!("{nome}.resposta.md")),
            )?;
            let notas = ler_notas(g, &resposta, &ler_arquivo(&veredito)?);
            rodadas.push(Rodada {
                caso: e.id.clone(),
                repeticao: r,
                notas,
            });
        }
    }
    if rodadas.is_empty() {
        anyhow::bail!(
            "nenhum veredito em {}",
            a.trabalho.join("vereditos").display()
        );
    }
    let texto = relatorio(&gabaritos, &rodadas, rotulo);
    gravar(&a.trabalho.join("relatorio.md"), &texto)?;
    let json = serde_json::to_string_pretty(&rodadas).context("serializar rodadas")?;
    gravar(&a.trabalho.join("rodadas.json"), &json)?;
    println!("{texto}");
    Ok(2)
}
pub fn rodar(a: ArgsBancaJuridica) -> Result<()> {
    let mut casos =
        carregar(&a.casos).with_context(|| format!("carregar casos de {}", a.casos.display()))?;
    if let Some(f) = &a.filtro {
        casos.retain(|(e, _)| e.id.contains(f));
    }
    if casos.is_empty() {
        anyhow::bail!("nenhum caso sobrou após o filtro");
    }
    fs::create_dir_all(&a.trabalho)
        .with_context(|| format!("criar pasta {}", a.trabalho.display()))?;
    let n = match &a.passo {
        Passo::Pedidos {
            repeticoes,
            instrucoes,
        } => pedidos(&a, &casos, *repeticoes, instrucoes.as_deref())?,
        Passo::Juiz => juiz(&a, &casos)?,
        Passo::Relatorio { rotulo } => relatorio_cmd(&a, &casos, rotulo)?,
    };
    println!("gravou {n} arquivo(s)");
    Ok(())
}
