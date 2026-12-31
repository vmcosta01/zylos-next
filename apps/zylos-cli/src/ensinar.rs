//! `zylos-cli ensinar`: gravar a tela explicando uma tarefa e tirar dali o roteiro que o bot usa
//! para escrever a skill (F65.17).

use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use zylos_gravacao::capturar;
use zylos_gravacao::midia::{achar_ffmpeg, Programas};
use zylos_gravacao::processar::{processar, Ouvinte, Pedido};

#[derive(Subcommand)]
pub enum EnsinarAcao {
    /// Grava a tela e o microfone enquanto você faz a tarefa e explica em voz alta
    Gravar {
        /// Pasta nova para a gravação
        pasta: PathBuf,
        /// Nome do microfone, como aparece em `ensinar microfones` (padrão: o primeiro)
        #[arg(long)]
        microfone: Option<String>,
        /// Grava só a tela, sem voz
        #[arg(long, conflicts_with = "microfone")]
        sem_microfone: bool,
    },
    /// Mostra os microfones que dá para usar
    Microfones,
    /// Transforma a gravação (a pasta do `gravar`, um vídeo ou um áudio) em roteiro.md com fotos
    Roteiro {
        entrada: PathBuf,
        /// Pasta do roteiro.md e das fotos (padrão: a da gravação, ou uma nova ao lado do arquivo)
        #[arg(long)]
        saida: Option<PathBuf>,
        #[arg(long)]
        titulo: Option<String>,
        /// Modelo ggml do whisper.cpp (padrão: ZYLOS_WHISPER_MODELO)
        #[arg(long)]
        modelo: Option<PathBuf>,
        /// Rascunho rápido, sem o whisper: use para achar trechos, não como versão final
        #[arg(long)]
        rascunho: bool,
    },
}

pub fn rodar(acao: EnsinarAcao, ambiente: &dyn Fn(&str) -> Option<String>) -> Result<()> {
    match acao {
        EnsinarAcao::Gravar {
            pasta,
            microfone,
            sem_microfone,
        } => gravar(&pasta, microfone, sem_microfone),
        EnsinarAcao::Microfones => {
            for nome in capturar::microfones(&achar_ffmpeg())? {
                println!("{nome}");
            }
            Ok(())
        }
        EnsinarAcao::Roteiro {
            entrada,
            saida,
            titulo,
            modelo,
            rascunho,
        } => roteiro(&entrada, saida, titulo, modelo, rascunho, ambiente),
    }
}

fn gravar(pasta: &Path, microfone: Option<String>, sem_microfone: bool) -> Result<()> {
    // Um bot ou um script não pode ligar a gravação da tela de ninguém.
    if !std::io::stdin().is_terminal() {
        bail!("a gravação só começa com uma pessoa no terminal");
    }
    let ffmpeg = achar_ffmpeg();
    let microfone = match (sem_microfone, microfone) {
        (true, _) => None,
        (false, Some(nome)) => Some(nome),
        (false, None) => Some(
            capturar::microfones(&ffmpeg)?
                .into_iter()
                .next()
                .context("nenhum microfone encontrado; use --sem-microfone ou --microfone NOME")?,
        ),
    };
    println!("Vou gravar em {}.", pasta.display());
    match &microfone {
        Some(nome) => println!("Voz: {nome}."),
        None => println!("Sem voz: o roteiro terá só as fotos dos cliques."),
    }
    println!("Tudo o que aparecer na tela entra no vídeo: feche o que for particular.");
    println!("O que você digita não é anotado, mas aparece no vídeo se a tela mostrar.");
    println!("Os arquivos ficam só nesta máquina.");
    println!("Enter começa a gravação; Enter de novo termina.");
    if std::io::stdin().read_line(&mut String::new())? == 0 {
        bail!("gravação cancelada");
    }
    let parar = Arc::new(AtomicBool::new(false));
    let pedido = Arc::clone(&parar);
    std::thread::spawn(move || {
        // Terminal fechado também para a gravação.
        let _ = std::io::stdin().read_line(&mut String::new());
        pedido.store(true, Ordering::Relaxed);
    });
    println!("Gravando.");
    let cliques = capturar::gravar(
        &capturar::Opcoes {
            ffmpeg,
            pasta: pasta.to_path_buf(),
            microfone,
        },
        &|| parar.load(Ordering::Relaxed),
    )?;
    println!("Gravado, com {cliques} cliques anotados.");
    println!(
        "Agora rode: zylos-cli ensinar roteiro \"{}\"",
        pasta.display()
    );
    Ok(())
}

fn roteiro(
    entrada: &Path,
    saida: Option<PathBuf>,
    titulo: Option<String>,
    modelo: Option<PathBuf>,
    rascunho: bool,
    ambiente: &dyn Fn(&str) -> Option<String>,
) -> Result<()> {
    let ouvinte = if rascunho {
        Ouvinte::Rapida {
            ffmpeg: achar_ffmpeg(),
            modelos: zylos_rag::fala::pasta(ambiente),
        }
    } else {
        Ouvinte::Whisper(Programas::do_ambiente(modelo)?)
    };
    let feito = processar(
        &Pedido {
            entrada,
            saida: &saida.unwrap_or_else(|| saida_padrao(entrada)),
            titulo: &titulo.unwrap_or_else(|| nome(entrada)),
        },
        &ouvinte,
        &|| false,
    )?;
    println!("Roteiro em {}", feito.arquivo.display());
    println!(
        "{} passos, {} fotos e {} trechos para conferir.",
        feito.passos, feito.fotos, feito.duvidosos
    );
    println!(
        "Leia o texto e olhe as fotos antes de entregar a um bot: dali em diante o conteúdo pode \
         ir para o modelo dele."
    );
    Ok(())
}

/// O nome da pasta, ou o do arquivo sem a extensão.
fn nome(entrada: &Path) -> String {
    let nome = if entrada.is_dir() {
        entrada.file_name()
    } else {
        entrada.file_stem()
    };
    nome.map_or("Tarefa gravada".into(), |n| {
        n.to_string_lossy().into_owned()
    })
}

fn saida_padrao(entrada: &Path) -> PathBuf {
    if entrada.is_dir() {
        entrada.to_path_buf()
    } else {
        entrada.with_file_name(format!("{}-roteiro", nome(entrada)))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_pasta_gravada_recebe_o_roteiro_e_da_o_titulo() {
        let pasta = tempfile::tempdir().unwrap();
        let gravacao = pasta.path().join("aula 1.5");
        std::fs::create_dir(&gravacao).unwrap();
        assert_eq!(saida_padrao(&gravacao), gravacao);
        assert_eq!(nome(&gravacao), "aula 1.5");
    }

    #[test]
    fn o_arquivo_solto_ganha_uma_pasta_ao_lado() {
        let video = Path::new("videos/aula.mkv");
        assert_eq!(saida_padrao(video), Path::new("videos/aula-roteiro"));
        assert_eq!(nome(video), "aula");
    }
}
