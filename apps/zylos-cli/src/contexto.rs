//! `zylos-cli contexto ler <chave> --execucao <id>` (57.9): a saída guardada `<<ccr:chave>>`
//! inteira e em ordem, para quem só tem o terminal. Uma página por vez com `--a-partir-de`, ou
//! todas seguidas com `--tudo` (as páginas juntas são o texto exato).

use anyhow::{bail, Context, Result};
use clap::Subcommand;

#[derive(Subcommand)]
pub enum ContextoAcao {
    /// Mostra a saída guardada `<<ccr:CHAVE>>` de uma execução
    Ler {
        /// A chave que aparece em `<<ccr:CHAVE>>`
        chave: String,
        /// A execução que citou a saída
        #[arg(long)]
        execucao: String,
        /// Byte onde a página começa (a página anterior diz o próximo)
        #[arg(long, default_value_t = 0)]
        a_partir_de: usize,
        /// Todas as páginas seguidas, só o texto (sem os cabeçalhos)
        #[arg(long)]
        tudo: bool,
    },
}

/// O próximo começo que o cabeçalho `[bytes a-b de N; continue com a_partir_de=B]` dá.
pub fn proximo(cabecalho: &str) -> Option<usize> {
    cabecalho
        .split("a_partir_de=")
        .nth(1)?
        .trim_end_matches(']')
        .parse()
        .ok()
}

pub async fn rodar(base: &str, acao: ContextoAcao) -> Result<()> {
    let ContextoAcao::Ler {
        chave,
        execucao,
        mut a_partir_de,
        tudo,
    } = acao;
    let cliente = crate::http::cliente(std::time::Duration::from_secs(60))?;
    loop {
        let r = cliente
            .get(format!(
                "{base}/api/v1/execucoes/{execucao}/contexto/{chave}"
            ))
            .query(&[("a_partir_de", a_partir_de)])
            .send()
            .await
            .context("não deu para falar com o gateway")?;
        let status = r.status();
        let texto = r.text().await?;
        if !status.is_success() {
            bail!("HTTP {status}: {texto}");
        }
        if !tudo {
            println!("{texto}");
            return Ok(());
        }
        let (cab, corpo) = texto.split_once('\n').unwrap_or((texto.as_str(), ""));
        print!("{corpo}");
        match proximo(cab) {
            Some(p) if p > a_partir_de => a_partir_de = p,
            _ => return Ok(()),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_o_proximo_do_cabecalho() {
        assert_eq!(
            proximo("[bytes 0-19880 de 24500; continue com a_partir_de=19880]"),
            Some(19880)
        );
        assert_eq!(proximo("[bytes 19880-24500 de 24500; fim]"), None);
    }
}
