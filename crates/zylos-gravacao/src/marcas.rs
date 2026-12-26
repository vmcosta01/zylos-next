//! O arquivo `marcas.jsonl`: uma marca por linha.

use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

use crate::roteiro::Marca;
use crate::Erro;

/// Lê marcas de um arquivo JSON Lines: uma `Marca` por linha.
/// Linhas vazias são ignoradas. Linha inválida vira `Erro::Formato`
/// com o caminho e o número da linha.
pub fn ler(arquivo: &Path) -> Result<Vec<Marca>, Erro> {
    let leitor = File::open(arquivo).map_err(Erro::arquivo(arquivo))?;
    let mut marcas = Vec::new();
    for (indice, linha) in BufReader::new(leitor).lines().enumerate() {
        let linha = linha.map_err(Erro::arquivo(arquivo))?;
        if linha.trim().is_empty() {
            continue;
        }
        let marca: Marca = serde_json::from_str(&linha).map_err(|e| {
            Erro::Formato(format!(
                "{}: linha {}: {}",
                arquivo.display(),
                indice + 1,
                e
            ))
        })?;
        marcas.push(marca);
    }
    Ok(marcas)
}

/// Grava marcas em um arquivo JSON Lines: uma `Marca` por linha.
pub fn gravar(arquivo: &Path, marcas: &[Marca]) -> Result<(), Erro> {
    let mut saida = File::create(arquivo).map_err(Erro::arquivo(arquivo))?;
    for marca in marcas {
        let linha = serde_json::to_string(marca)
            .map_err(|e| Erro::Formato(format!("{}: {}", arquivo.display(), e)))?;
        writeln!(saida, "{}", linha).map_err(Erro::arquivo(arquivo))?;
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::roteiro::Marca;

    #[test]
    fn ida_e_volta_com_clique_e_pausa() {
        let pasta = tempfile::tempdir().unwrap();
        let caminho = pasta.path().join("marcas.jsonl");
        let marcas = vec![
            Marca::Clique {
                em_ms: 5000,
                x: 10,
                y: 20,
                alvo: Some("botão".to_string()),
            },
            Marca::Pausa {
                em_ms: 6000,
                duracao_ms: 1500,
            },
        ];
        gravar(&caminho, &marcas).unwrap();
        let lidas = ler(&caminho).unwrap();
        assert_eq!(lidas, marcas);
    }

    #[test]
    fn linha_ruim_cita_linha_2() {
        let pasta = tempfile::tempdir().unwrap();
        let caminho = pasta.path().join("marcas.jsonl");
        std::fs::write(
            &caminho,
            "{\"tipo\":\"pausa\",\"em_ms\":1,\"duracao_ms\":2}\nlinha ruim\n",
        )
        .unwrap();
        let erro = ler(&caminho).unwrap_err();
        match erro {
            Erro::Formato(texto) => assert!(texto.contains("linha 2"), "{}", texto),
            outra => panic!("esperava Formato, veio {:?}", outra),
        }
    }
}
