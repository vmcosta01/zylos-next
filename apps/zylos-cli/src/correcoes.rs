//! Correções feitas no chat (84.8): entrega a lista, em JSONL, para `zylos-bancada correcoes`.

use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::Subcommand;

#[derive(Subcommand)]
pub enum CorrecoesAcao {
    /// Grava num arquivo as avaliações e correções do chat (chaves e senhas saem trocadas).
    /// Conversas marcadas com "Não usar para ensinar" ficam de fora
    Exportar {
        #[arg(short, long)]
        saida: PathBuf,
    },
}

pub async fn rodar(cli: &reqwest::Client, base: &str, acao: CorrecoesAcao) -> Result<()> {
    let CorrecoesAcao::Exportar { saida } = acao;
    let base = base.trim_end_matches('/');
    let resposta = cli
        .get(format!("{base}/api/v1/correcoes/exportar"))
        .send()
        .await
        .context("não deu para falar com o gateway")?;
    let status = resposta.status();
    let texto = resposta
        .text()
        .await
        .context("a resposta do gateway veio cortada")?;
    if !status.is_success() {
        bail!("o gateway respondeu {status} {texto}");
    }
    std::fs::write(&saida, &texto)
        .with_context(|| format!("não deu para gravar {}", saida.display()))?;
    println!(
        "{} avaliações gravadas em {}. O arquivo tem conversas de verdade: não o envie para ninguém.",
        texto.lines().count(),
        saida.display()
    );
    Ok(())
}
