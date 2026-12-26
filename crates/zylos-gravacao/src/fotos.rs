//! Escolhe os momentos e tira as fotos do vídeo.

use std::path::Path;
use std::process::Command;

use crate::midia;
use crate::roteiro::{Marca, Trecho};
use crate::Erro;

/// Mais que isto deixa o roteiro grande demais para um modelo ler.
pub const MAX_FOTOS: usize = 60;
const ESPACO_MS: u64 = 1500;

fn longe_de_todos(candidato: u64, escolhidos: &[u64]) -> bool {
    escolhidos
        .iter()
        .all(|escolhido| candidato.abs_diff(*escolhido) >= ESPACO_MS)
}

/// Escolhe os momentos das fotos: um candidato por clique, 200 ms
/// antes do clique, e um no começo de cada trecho de fala não vazio.
/// Os cliques têm preferência: primeiro escolhe os cliques, pulando o
/// que fica a menos de `ESPACO_MS` do clique já escolhido; depois
/// aceita o começo de fala que fica a pelo menos `ESPACO_MS` de todos
/// os escolhidos. Devolve em ordem crescente. Se passar de
/// `MAX_FOTOS`, fica com `MAX_FOTOS` espalhados por igual pela lista.
pub fn momentos(trechos: &[Trecho], marcas: &[Marca]) -> Vec<u64> {
    let mut cliques: Vec<u64> = marcas
        .iter()
        .filter_map(|marca| match marca {
            Marca::Clique { em_ms, .. } => Some(em_ms.saturating_sub(200)),
            _ => None,
        })
        .collect();
    cliques.sort_unstable();
    let mut escolhidos: Vec<u64> = Vec::new();
    for candidato in cliques {
        if longe_de_todos(candidato, &escolhidos) {
            escolhidos.push(candidato);
        }
    }
    let mut falas: Vec<u64> = trechos
        .iter()
        .filter(|trecho| !trecho.texto.trim().is_empty())
        .map(|trecho| trecho.inicio_ms)
        .collect();
    falas.sort_unstable();
    for candidato in falas {
        if longe_de_todos(candidato, &escolhidos) {
            escolhidos.push(candidato);
        }
    }
    escolhidos.sort_unstable();
    if escolhidos.len() <= MAX_FOTOS {
        return escolhidos;
    }
    let n = escolhidos.len();
    (0..MAX_FOTOS)
        .map(|i| escolhidos[i * (n - 1) / (MAX_FOTOS - 1)])
        .collect()
}

/// Tira uma foto por momento com o ffmpeg, guardando em `pasta`.
/// Momentos além do fim do vídeo não geram arquivo e são ignorados. A marca leva só o nome do
/// arquivo; quem monta o roteiro põe a pasta.
pub fn tirar(
    ffmpeg: &Path,
    video: &Path,
    momentos: &[u64],
    pasta: &Path,
    parar: &dyn Fn() -> bool,
) -> Result<Vec<Marca>, Erro> {
    std::fs::create_dir_all(pasta).map_err(Erro::arquivo(pasta))?;
    let mut fotos = Vec::new();
    for (indice, momento) in momentos.iter().enumerate() {
        let nome = format!("foto-{:03}.png", indice + 1);
        let destino = pasta.join(&nome);
        let segundos = format!("{:.3}", *momento as f64 / 1000.0);
        let mut cmd = Command::new(ffmpeg);
        cmd.arg("-y")
            .arg("-loglevel")
            .arg("error")
            .arg("-ss")
            .arg(&segundos)
            .arg("-i")
            .arg(video)
            .arg("-frames:v")
            .arg("1")
            .arg("-vf")
            .arg("scale='min(1280,iw)':-2")
            .arg(&destino);
        midia::rodar(cmd, "ffmpeg", parar)?;
        if !destino.exists() {
            continue;
        }
        fotos.push(Marca::Foto {
            em_ms: *momento,
            arquivo: nome,
        });
    }
    Ok(fotos)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::roteiro::Marca;

    fn clique(em_ms: u64) -> Marca {
        Marca::Clique {
            em_ms,
            x: 0,
            y: 0,
            alvo: None,
        }
    }

    fn trecho(inicio_ms: u64, texto: &str) -> Trecho {
        Trecho {
            inicio_ms,
            fim_ms: inicio_ms + 1000,
            texto: texto.to_string(),
        }
    }

    #[test]
    fn clique_e_fala_no_mesmo_lugar_dao_uma_foto() {
        let marcas = vec![clique(5000)];
        let trechos = vec![trecho(5000, "fala")];
        assert_eq!(momentos(&trechos, &marcas), vec![4800]);
    }

    #[test]
    fn fala_em_zero_e_clique_em_5000() {
        let marcas = vec![clique(5000)];
        let trechos = vec![trecho(0, "fala")];
        assert_eq!(momentos(&trechos, &marcas), vec![0, 4800]);
    }

    #[test]
    fn duzentos_cliques_dao_max_fotos_com_primeiro_e_ultimo() {
        let marcas: Vec<Marca> = (0..200).map(|i| clique(i * 2000)).collect();
        let resultado = momentos(&[], &marcas);
        assert_eq!(resultado.len(), MAX_FOTOS);
        assert_eq!(resultado.first(), Some(&0));
        assert_eq!(resultado.last(), Some(&397_800));
    }
}
