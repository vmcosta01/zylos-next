//! `zylos contrato`: lê, compara, revisa e monta contratos em Word (F83). O texto para um modelo sai
//! por `pedido` e `proposta`; a resposta dele volta por `marcar` e `montar`, que conferem tudo.

use std::path::{Path, PathBuf};

use anyhow::{anyhow, ensure, Context, Result};
use clap::{Args, Subcommand};
use zylos_juridico::verificar::Acervo;
use zylos_minutas::{montar, proposta, revisao, word};

/// Opções de `zylos contrato`.
#[derive(Args)]
pub struct ArgsContrato {
    #[command(subcommand)]
    acao: Acao,
}

#[derive(Subcommand)]
enum Acao {
    /// Mostra o contrato com as alterações marcadas, os comentários e os números
    Ler { arquivo: PathBuf },
    /// Mostra o que mudou entre duas versões, com ou sem marca
    Comparar { antes: PathBuf, depois: PathBuf },
    /// Escreve a instrução para um modelo revisar o contrato
    Pedido {
        arquivo: PathBuf,
        /// Quem você defende; sem isso, o modelo escolhe e diz por quê
        #[arg(long)]
        lado: Option<String>,
    },
    /// Confere a revisão do modelo (JSON) e grava o contrato marcado, o limpo e o relatório
    Marcar {
        arquivo: PathBuf,
        revisao: PathBuf,
        /// Nome que aparece nas marcas
        #[arg(long, env = "ZYLOS_AUTOR_MARCAS", default_value = "zylos")]
        autor: String,
        /// Pasta do acervo de normas, para conferir as bases
        #[arg(long, env = "ZYLOS_CORPUS_LEIS")]
        acervo: Option<PathBuf>,
    },
    /// Escreve a instrução para um modelo tirar os campos de uma proposta comercial (texto)
    Proposta { proposta: PathBuf },
    /// Confere os campos (JSON) contra a proposta e grava a minuta em Word
    Montar {
        proposta: PathBuf,
        campos: PathBuf,
        #[arg(long, default_value = "minuta.docx")]
        saida: PathBuf,
    },
}

/// Roda o subcomando.
pub fn rodar(args: ArgsContrato) -> Result<()> {
    match args.acao {
        Acao::Ler { arquivo } => {
            let lido = ler_word(&arquivo)?;
            println!("{}", lido.texto);
            if !lido.achados.is_empty() {
                println!("\nConferência automática:\n- {}", lido.achados.join("\n- "));
            }
        }
        Acao::Comparar { antes, depois } => {
            let relatorio = word::comparar_versoes(&bytes(&antes)?, &bytes(&depois)?);
            println!("{}", relatorio.map_err(|e| anyhow!(e))?);
        }
        Acao::Pedido { arquivo, lado } => {
            let lido = ler_word(&arquivo)?;
            let pedido = revisao::pedido(&lido.texto, lado.as_deref(), &lido.achados);
            println!("{pedido}");
        }
        Acao::Marcar {
            arquivo,
            revisao,
            autor,
            acervo,
        } => marcar(&arquivo, &revisao, &autor, acervo.as_deref())?,
        Acao::Proposta { proposta } => println!("{}", proposta::pedido(&texto(&proposta)?)),
        Acao::Montar {
            proposta,
            campos,
            saida,
        } => {
            let campos = proposta::ler(&texto(&campos)?).map_err(|e| anyhow!(e))?;
            let conferidos = proposta::conferir(&texto(&proposta)?, &campos);
            let minuta = zylos_word::novo::de_texto(&montar::minuta(&conferidos));
            gravar_novo(&saida, &minuta.map_err(|e| anyhow!(e))?)?;
            println!("{}", montar::relatorio(&conferidos));
        }
    }
    Ok(())
}

fn marcar(arquivo: &Path, revisao: &Path, autor: &str, acervo: Option<&Path>) -> Result<()> {
    let revisao = revisao::ler(&texto(revisao)?).map_err(|e| anyhow!(e))?;
    let tinha_pontos = !revisao.pontos.is_empty();
    let acervo = acervo
        .map(Acervo::carregar)
        .transpose()
        .context("carregando o acervo")?;
    let feito = word::marcar(&bytes(arquivo)?, revisao, acervo.as_ref(), autor)
        .map_err(|e| anyhow!("{}: {e}", arquivo.display()))?;
    let mut saidas = vec![("-revisao.md", feito.relatorio.as_bytes())];
    if let Some((marcado, limpo)) = &feito.word {
        saidas.extend([
            ("-marcado.docx", marcado.as_slice()),
            ("-limpo.docx", limpo),
        ]);
    }
    let base = arquivo.with_extension("");
    for (fim, conteudo) in saidas {
        let mut nome = base.clone().into_os_string();
        nome.push(fim);
        gravar_novo(Path::new(&nome), conteudo)?;
    }
    println!("{}", feito.relatorio);
    ensure!(
        feito.word.is_some() || !tinha_pontos,
        "nenhuma mudança entrou no Word; o relatório diz por quê"
    );
    if feito.word.is_none() {
        eprintln!("a revisão não tem pontos: não há o que marcar no Word");
    }
    Ok(())
}

fn ler_word(arquivo: &Path) -> Result<word::Lido> {
    word::ler(&bytes(arquivo)?).map_err(|e| anyhow!("{}: {e}", arquivo.display()))
}

fn bytes(arquivo: &Path) -> Result<Vec<u8>> {
    std::fs::read(arquivo).with_context(|| format!("lendo {}", arquivo.display()))
}

fn texto(arquivo: &Path) -> Result<String> {
    std::fs::read_to_string(arquivo).with_context(|| format!("lendo {}", arquivo.display()))
}

/// Não escreve por cima de arquivo que já existe.
fn gravar_novo(arquivo: &Path, conteudo: &[u8]) -> Result<()> {
    ensure!(
        !arquivo.exists(),
        "{} já existe; mude o nome ou apague antes",
        arquivo.display()
    );
    std::fs::write(arquivo, conteudo).with_context(|| format!("gravando {}", arquivo.display()))?;
    eprintln!("gravei {}", arquivo.display());
    Ok(())
}
