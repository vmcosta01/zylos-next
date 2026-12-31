//! Catraca dos nomes fixos na pasta temporária (F39.67): dois testes que gravam em
//! `temp_dir().join("nome")` pisam um no outro. Arquivo novo usa `tempfile`; os antigos
//! estão em `docs/deriva/temporarios-fixos.txt` e a lista só diminui.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

/// Acha em `apps/*/{src,tests}` e `crates/*/{src,tests}` as linhas de Rust
/// com `temp_dir().join("` seguido de literal sem nada aleatório na mesma
/// expressão (nome fixo na pasta temporária).
///
/// Devolve `(arquivo, quantidade)` por arquivo, na ordem do caminho.
fn caminhos_fixos(raiz: &Path) -> Vec<(String, usize)> {
    let mut saida = Vec::new();
    for grupo in ["apps", "crates"] {
        let Ok(grupos) = fs::read_dir(raiz.join(grupo)) else {
            continue;
        };
        let mut grupos: Vec<PathBuf> = grupos
            .filter_map(std::result::Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        grupos.sort();
        for grupo in grupos {
            for sub in ["src", "tests"] {
                let pasta = grupo.join(sub);
                if !pasta.is_dir() {
                    continue;
                }
                let mut arquivos: Vec<PathBuf> = Vec::new();
                coletar_rs(&pasta, &mut arquivos);
                arquivos.sort();
                for arquivo in arquivos {
                    let Ok(texto) = fs::read_to_string(&arquivo) else {
                        continue;
                    };
                    let quantidade = texto
                        .lines()
                        .filter(|linha| linha_tem_caminho_fixo(linha))
                        .count();
                    if quantidade > 0 {
                        saida.push((
                            arquivo
                                .strip_prefix(raiz)
                                .unwrap_or(&arquivo)
                                .to_string_lossy()
                                .into_owned(),
                            quantidade,
                        ));
                    }
                }
            }
        }
    }
    saida
}

/// Coleta os `.rs` de `pasta` e das subpastas, sem seguir links.
fn coletar_rs(pasta: &Path, saida: &mut Vec<PathBuf>) {
    let Ok(entradas) = fs::read_dir(pasta) else {
        return;
    };
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        if caminho.is_dir() {
            coletar_rs(&caminho, saida);
        } else if caminho.extension().is_some_and(|e| e == "rs") {
            saida.push(caminho);
        }
    }
}

/// Se a linha tem `temp_dir().join("` e o literal que segue não traz nada
/// aleatório na mesma expressão (sem `format!`, sem `+`, sem `::`).
fn linha_tem_caminho_fixo(linha: &str) -> bool {
    let Some(pos) = linha.find("temp_dir().join(\"") else {
        return false;
    };
    let resto = &linha[pos + "temp_dir().join(\"".len()..];
    let Some(fim) = resto.find('"') else {
        return false;
    };
    let literal = &resto[..fim];
    // Literal vazio ou com marcador de aleatoriedade não é nome fixo.
    if literal.is_empty() || literal.contains('{') || literal.contains('}') {
        return false;
    }
    // O `join` seguinte pode trazer a parte única (`.join(&e.id)`).
    let depois = &resto[fim + 1..];
    !(depois.contains('+') || depois.contains("format!") || depois.contains(".join(&"))
}

/// Lê `docs/deriva/temporarios-fixos.txt` (`arquivo | quantidade | motivo`).
///
/// Devolve um mapa `arquivo -> (quantidade, motivo)`.
fn ler_temporarios_fixos(raiz: &Path) -> Result<BTreeMap<String, (usize, String)>> {
    let caminho = raiz.join("docs/deriva/temporarios-fixos.txt");
    let texto =
        fs::read_to_string(&caminho).with_context(|| format!("lendo {}", caminho.display()))?;
    let mut mapa = BTreeMap::new();
    for linha in texto.lines() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let mut partes = linha.splitn(3, " | ");
        let arquivo = partes.next().unwrap_or("").trim();
        let quantidade: usize = partes
            .next()
            .unwrap_or("")
            .trim()
            .parse()
            .with_context(|| format!("quantidade inválida em {caminho:?}: {linha}"))?;
        let motivo = partes.next().unwrap_or("").trim().to_string();
        if arquivo.is_empty() || motivo.is_empty() {
            bail!("linha sem arquivo ou motivo em {caminho:?}: {linha}");
        }
        mapa.insert(arquivo.to_string(), (quantidade, motivo));
    }
    Ok(mapa)
}

#[test]
fn nenhum_caminho_fixo_novo() {
    let raiz = crate::raiz();
    let achados = caminhos_fixos(&raiz);
    let esperado = ler_temporarios_fixos(&raiz).unwrap();
    let mut problemas = Vec::new();
    for (arquivo, quantidade) in &achados {
        match esperado.get(arquivo) {
            None => problemas.push(format!(
                "{arquivo}: {quantidade} caminho(s) fixo(s) novo(s)"
            )),
            Some((esperado_qtd, _)) if *esperado_qtd != *quantidade => {
                problemas.push(format!(
                    "{arquivo}: {quantidade} caminho(s) fixo(s), esperado {esperado_qtd}"
                ));
            }
            _ => {}
        }
    }
    for arquivo in esperado.keys() {
        if !achados.iter().any(|(a, _)| a == arquivo) {
            problemas.push(format!("{arquivo}: linha velha na lista, sem caminho fixo"));
        }
    }
    assert!(problemas.is_empty(), "{}", problemas.join("\n"));
}
