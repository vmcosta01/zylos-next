//! `zylos-cli ensinar`: gravar a tela explicando uma tarefa e tirar dali o roteiro que o bot usa
//! para escrever a skill (F65.17).

use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use anyhow::{anyhow, bail, Context, Result};
use clap::Subcommand;
use zylos_gravacao::capturar::{self, Ordem};
use zylos_gravacao::cortar::cortar as cortar_trecho;
use zylos_gravacao::guia::Guia;
use zylos_gravacao::midia::{achar_ffmpeg, achar_tesseract, Programas};
use zylos_gravacao::processar::{processar, Ouvinte, Pedido};
use zylos_gravacao::tarja;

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
    /// Tira um pedaço da gravação que mostrou o que não devia
    Cortar {
        pasta: PathBuf,
        /// De onde começa o pedaço, em mm:ss, h:mm:ss ou segundos
        #[arg(long)]
        de: String,
        /// Até onde vai o pedaço, em mm:ss, h:mm:ss ou segundos
        #[arg(long)]
        ate: String,
    },
    /// Monta o guia em Word a partir do guia.json (feito pelo `roteiro`), com os dados sigilosos dos prints cobertos
    Guia {
        pasta: PathBuf,
        /// Nome de pessoa ou empresa a apagar; repita para mais de um
        #[arg(long = "nome")]
        nomes: Vec<String>,
        /// Faz também o PDF
        #[arg(long)]
        pdf: bool,
        /// Você já olhou os prints e eles podem sair como estão
        #[arg(long)]
        prints_conferidos: bool,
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
        EnsinarAcao::Cortar { pasta, de, ate } => cortar(&pasta, &de, &ate),
        EnsinarAcao::Guia {
            pasta,
            nomes,
            pdf,
            prints_conferidos,
        } => guia(&pasta, &nomes, pdf, prints_conferidos),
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
    let ordem = Arc::new(Mutex::new(Ordem::Gravar));
    let pedido = Arc::clone(&ordem);
    println!("Antes de senha ou dado de cliente, escreva p e Enter: nada é gravado até repetir.");
    println!("Gravando.");
    std::thread::spawn(move || loop {
        let mut linha = String::new();
        let lidos = std::io::stdin().read_line(&mut linha).unwrap_or(0);
        let mut ordem = pedido.lock().unwrap_or_else(|e| e.into_inner());
        // Terminal fechado também para a gravação.
        *ordem = match *ordem {
            Ordem::Gravar if lidos > 0 && linha.trim() == "p" => {
                println!("Pausado: nada está sendo gravado.");
                Ordem::Pausar
            }
            Ordem::Pausar if lidos > 0 && linha.trim() == "p" => {
                println!("Gravando de novo.");
                Ordem::Gravar
            }
            _ => {
                *ordem = Ordem::Parar;
                return;
            }
        };
    });
    let cliques = capturar::gravar(
        &capturar::Opcoes {
            ffmpeg,
            pasta: pasta.to_path_buf(),
            microfone,
            ignorar_janela: None,
        },
        &|| *ordem.lock().unwrap_or_else(|e| e.into_inner()),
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
    println!("O rascunho do guia para outra pessoa está em guia.json; `ensinar guia` faz o Word.");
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

fn cortar(pasta: &Path, de: &str, ate: &str) -> Result<()> {
    let nova = cortar_trecho(&achar_ffmpeg(), pasta, tempo(de)?, tempo(ate)?, &|| false)?;
    println!("Cortado. O vídeo ficou com {} segundos.", nova / 1000);
    println!(
        "O roteiro, as fotos e o guia antigos foram apagados: rode `ensinar roteiro` de novo."
    );
    Ok(())
}

/// Lê "mm:ss", "h:mm:ss" ou segundos, com fração opcional, e devolve ms.
fn tempo(texto: &str) -> Result<u64> {
    let partes: Option<Vec<f64>> = texto
        .split(':')
        .map(|p| p.trim().parse().ok().filter(|n| (0.0..1e6).contains(n)))
        .collect();
    let partes = partes
        .filter(|p| p.len() <= 3)
        .with_context(|| format!("tempo inválido: {texto} (use mm:ss)"))?;
    let segundos = partes.iter().fold(0.0, |total, parte| total * 60.0 + parte);
    Ok((segundos * 1000.0).round() as u64)
}

fn guia(pasta: &Path, nomes: &[String], pdf: bool, prints_conferidos: bool) -> Result<()> {
    let mut guia = Guia::ler(pasta)?;
    if prints_conferidos {
        // Só quem olhou pode dizer que olhou.
        if !std::io::stdin().is_terminal() {
            bail!("--prints-conferidos só vale com uma pessoa no terminal");
        }
        tarja::aceitar(pasta)?;
    } else {
        let feito = tarja::conferir(&achar_tesseract(), pasta, nomes, &|| false).context(
            "não consegui procurar dados sigilosos nos prints; instale o tesseract, ou olhe cada \
             print e use --prints-conferidos",
        )?;
        println!(
            "{} de {} prints com partes cobertas.",
            feito.tarjadas, feito.fotos
        );
    }
    let feito = guia.entregar(pasta, nomes, pdf)?;
    println!("Guia em {}", feito.word.display());
    if let Some(pdf) = feito.pdf.map_err(|e| anyhow!("o PDF não saiu: {e}"))? {
        println!("PDF em {}", pdf.display());
    }
    println!(
        "Olhe os prints antes de mandar o guia a alguém: a leitura automática pode deixar passar."
    );
    for pergunta in guia.sem_resposta() {
        println!("Sem resposta: {pergunta}");
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tempo_aceita_as_tres_formas() {
        assert_eq!(tempo("90").unwrap(), 90_000);
        assert_eq!(tempo("1:02.5").unwrap(), 62_500);
        assert_eq!(tempo("1:02:03").unwrap(), 3_723_000);
    }

    #[test]
    fn tempo_recusa_o_que_nao_e_tempo() {
        for ruim in ["1:xx", "", "-5", "1:2:3:4", "nan"] {
            assert!(tempo(ruim).is_err(), "{ruim}");
        }
    }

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
