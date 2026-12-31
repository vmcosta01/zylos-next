//! Junta tudo: da gravação ao roteiro com fala, cliques, pausas e fotos.

use crate::fotos::{momentos, tirar};
use crate::marcas;
use crate::midia::{faixas, Programas};
use crate::rapida;
use crate::roteiro::{pausas, roteiro, Marca, Trecho};
use crate::transcricao::{juntar_repeticoes, ler_whisper, Segmento, REVISAR};
use crate::Erro;
use std::path::{Path, PathBuf};

/// Silêncio a partir do qual o roteiro anota uma pausa.
const PAUSA_MS: u64 = 3000;
const PASTA_FOTOS: &str = "fotos";

/// `entrada` é a pasta que [`crate::capturar`] grava ou um arquivo de vídeo ou áudio.
pub struct Pedido<'a> {
    pub entrada: &'a Path,
    pub saida: &'a Path,
    pub titulo: &'a str,
}

/// `duvidosos` conta os trechos que a transcrição marcou para a pessoa conferir.
#[derive(Debug, Clone, PartialEq)]
pub struct Resultado {
    pub roteiro: String,
    pub arquivo: PathBuf,
    pub passos: usize,
    pub fotos: usize,
    pub duvidosos: usize,
}

/// De onde vem a fala do roteiro: o whisper ou o rascunho rápido.
pub enum Ouvinte {
    Whisper(Programas),
    Rapida { ffmpeg: PathBuf, modelos: PathBuf },
}

impl Ouvinte {
    fn ffmpeg(&self) -> &Path {
        match self {
            Ouvinte::Whisper(p) => &p.ffmpeg,
            Ouvinte::Rapida { ffmpeg, .. } => ffmpeg,
        }
    }
}

/// Escreve `roteiro.md`, o rascunho `guia.json` e a pasta `fotos` em `saida`.
/// Nunca escreve por cima de um roteiro nem de um guia já corrigido.
pub fn processar(
    p: &Pedido,
    ouvinte: &Ouvinte,
    parar: &dyn Fn() -> bool,
) -> Result<Resultado, Erro> {
    let destino = p.saida.join("roteiro.md");
    if destino.exists() {
        return Err(Erro::Formato(format!(
            "{} já existe; escolha outra pasta de saída",
            destino.display()
        )));
    }
    let (midia, mut marcas) = achar_entrada(p.entrada)?;
    let faixas = faixas(ouvinte.ffmpeg(), &midia)?;
    let trechos = if faixas.audio {
        ouvir(ouvinte, &midia, parar)?
    } else {
        Vec::new()
    };
    let duvidosos = trechos.iter().filter(|t| t.texto.contains(REVISAR)).count();
    let quando = momentos(&trechos, &marcas);
    marcas.extend(pausas(&trechos, PAUSA_MS));
    std::fs::create_dir_all(p.saida).map_err(Erro::arquivo(p.saida))?;
    let mut fotos = 0;
    // Um áudio sozinho também vira roteiro, só que sem fotos.
    if faixas.video {
        for foto in tirar(
            ouvinte.ffmpeg(),
            &midia,
            &quando,
            &p.saida.join(PASTA_FOTOS),
            parar,
        )? {
            fotos += 1;
            marcas.push(na_pasta(foto));
        }
    }
    let texto = roteiro(p.titulo, &trechos, &marcas);
    std::fs::write(&destino, &texto).map_err(Erro::arquivo(&destino))?;
    let guia_destino = p.saida.join("guia.json");
    if !guia_destino.exists() {
        let guia = crate::guia::Guia::rascunho(p.titulo, &trechos, &marcas);
        guia.gravar(p.saida)?;
    }
    let passos = trechos
        .iter()
        .filter(|t| !t.texto.trim().is_empty())
        .count();
    Ok(Resultado {
        roteiro: texto,
        arquivo: destino,
        passos,
        fotos,
        duvidosos,
    })
}

fn achar_entrada(entrada: &Path) -> Result<(PathBuf, Vec<Marca>), Erro> {
    if !entrada.is_dir() {
        return Ok((entrada.to_path_buf(), Vec::new()));
    }
    let video = entrada.join("gravacao.mkv");
    if !video.exists() {
        return Err(Erro::Formato(format!(
            "{} não tem gravacao.mkv",
            entrada.display()
        )));
    }
    let marcas_arquivo = entrada.join("marcas.jsonl");
    let marcas = if marcas_arquivo.exists() {
        marcas::ler(&marcas_arquivo)?
    } else {
        Vec::new()
    };
    Ok((video, marcas))
}

/// O roteiro aponta a foto pelo caminho relativo a ele, para a pasta poder mudar de lugar.
fn na_pasta(foto: Marca) -> Marca {
    match foto {
        Marca::Foto { em_ms, arquivo } => Marca::Foto {
            em_ms,
            arquivo: format!("{PASTA_FOTOS}/{arquivo}"),
        },
        outra => outra,
    }
}

fn ouvir(ouvinte: &Ouvinte, midia: &Path, parar: &dyn Fn() -> bool) -> Result<Vec<Trecho>, Erro> {
    let segmentos = match ouvinte {
        Ouvinte::Whisper(programas) => {
            let json = programas.whisper_json(midia, parar)?;
            ler_whisper(&json).map_err(|e| Erro::Formato(e.to_string()))?
        }
        Ouvinte::Rapida { modelos, .. } => rapida::transcrever(modelos, midia, parar)?,
    };
    Ok(juntar_repeticoes(segmentos)
        .into_iter()
        .map(segmento_para_trecho)
        .collect())
}

fn segmento_para_trecho(s: Segmento) -> Trecho {
    let texto = if s.duvidoso {
        format!("{} {}", s.texto, REVISAR)
    } else {
        s.texto
    };
    Trecho {
        inicio_ms: s.ini_ms,
        fim_ms: s.fim_ms,
        texto,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn segmento(duvidoso: bool) -> Segmento {
        Segmento {
            ini_ms: 1000,
            fim_ms: 2000,
            texto: "olá".to_string(),
            confianca: None,
            duvidoso,
            sem_tempo: false,
            repeticoes: 1,
        }
    }

    #[test]
    fn duvidoso_ganha_marca_e_outro_nao() {
        let duvidoso = segmento_para_trecho(segmento(true));
        assert_eq!(duvidoso.texto, "olá «?revisar»");
        let certo = segmento_para_trecho(segmento(false));
        assert_eq!(certo.texto, "olá");
    }

    #[test]
    fn pasta_sem_gravacao_e_recusada() {
        let pasta = tempfile::tempdir().unwrap();
        let ouvinte = Ouvinte::Whisper(Programas {
            ffmpeg: PathBuf::from("inexistente"),
            whisper: PathBuf::from("inexistente"),
            modelo: PathBuf::from("inexistente"),
        });
        let pedido = Pedido {
            entrada: pasta.path(),
            saida: pasta.path(),
            titulo: "t",
        };
        let erro = processar(&pedido, &ouvinte, &|| false).unwrap_err();
        assert!(matches!(erro, Erro::Formato(_)));
    }

    #[test]
    fn roteiro_existente_e_recusado_e_intacto() {
        let pasta = tempfile::tempdir().unwrap();
        let destino = pasta.path().join("roteiro.md");
        std::fs::write(&destino, "conteúdo antigo").unwrap();
        let ouvinte = Ouvinte::Whisper(Programas {
            ffmpeg: PathBuf::from("inexistente"),
            whisper: PathBuf::from("inexistente"),
            modelo: PathBuf::from("inexistente"),
        });
        let pedido = Pedido {
            entrada: pasta.path(),
            saida: pasta.path(),
            titulo: "t",
        };
        let erro = processar(&pedido, &ouvinte, &|| false).unwrap_err();
        assert!(matches!(erro, Erro::Formato(_)));
        assert_eq!(
            std::fs::read_to_string(&destino).unwrap(),
            "conteúdo antigo"
        );
    }
}
