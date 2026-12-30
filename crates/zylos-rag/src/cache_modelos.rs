//! Cache dos modelos do RAG local (F39.65).
//!
//! O cache do CI às vezes volta como "esqueleto": a pasta e os nomes existem, mas os
//! arquivos estão vazios ou truncados, e o carregamento falha de forma intermitente.
//! Aqui só se olham os tamanhos (o SHA-256 é conferido ao carregar).

use std::fs;
use std::path::Path;

#[derive(Debug, PartialEq)]
pub enum EstadoCache {
    Ausente,
    Esqueleto {
        faltando: Vec<String>,
        vazios: Vec<String>,
        truncados: Vec<(String, u64, u64)>,
    },
    Completo,
}

pub fn diagnosticar(pasta: &Path, arquivos: &[(&str, u64)]) -> EstadoCache {
    let vazia = fs::read_dir(pasta)
        .map(|mut d| d.next().is_none())
        .unwrap_or(true);
    if vazia {
        return EstadoCache::Ausente;
    }

    let mut faltando = Vec::new();
    let mut vazios = Vec::new();
    let mut truncados = Vec::new();

    for (nome, esperado) in arquivos {
        let caminho = pasta.join(nome);
        match fs::metadata(&caminho) {
            Ok(meta) => {
                let tamanho = meta.len();
                if tamanho == 0 {
                    vazios.push((*nome).to_string());
                } else if tamanho != *esperado {
                    truncados.push(((*nome).to_string(), tamanho, *esperado));
                }
            }
            Err(_) => {
                faltando.push((*nome).to_string());
            }
        }
    }

    if faltando.is_empty() && vazios.is_empty() && truncados.is_empty() {
        EstadoCache::Completo
    } else {
        EstadoCache::Esqueleto {
            faltando,
            vazios,
            truncados,
        }
    }
}

pub fn limpar_esqueleto(pasta: &Path, arquivos: &[(&str, u64)]) -> std::io::Result<Vec<String>> {
    let mut apagados = Vec::new();

    for (nome, esperado) in arquivos {
        if !nome_simples(nome) {
            continue;
        }
        let caminho = pasta.join(nome);
        if let Ok(meta) = fs::symlink_metadata(&caminho) {
            let tamanho = meta.len();
            if meta.is_file() && tamanho != *esperado {
                fs::remove_file(&caminho)?;
                apagados.push((*nome).to_string());
            }
        }
    }

    let Ok(entradas) = fs::read_dir(pasta) else {
        return Ok(apagados);
    };
    for entrada in entradas {
        let entrada = entrada?;
        let caminho = entrada.path();
        // Link simbólico nunca é seguido nem apagado.
        if entrada.file_type()?.is_file() {
            if let Some(ext) = caminho.extension().and_then(|e| e.to_str()) {
                if ext == "parcial" || ext == "tmp" || ext == "part" {
                    if let Some(nome) = caminho.file_name().and_then(|n| n.to_str()) {
                        fs::remove_file(&caminho)?;
                        apagados.push(nome.to_string());
                    }
                }
            }
        }
    }

    Ok(apagados)
}

// peça solta: o teste `cache_modelos` confere o cache no CI
pub fn conferir_para_ci(pasta: &Path, arquivos: &[(&str, u64)]) -> Result<(), String> {
    match diagnosticar(pasta, arquivos) {
        EstadoCache::Completo => Ok(()),
        EstadoCache::Ausente => Err(format!(
            "cache de modelos ausente em {}; apague a chave do cache ou rode o download",
            pasta.display()
        )),
        EstadoCache::Esqueleto {
            faltando,
            vazios,
            truncados,
        } => {
            let mut detalhes = Vec::new();
            if !faltando.is_empty() {
                detalhes.push(format!("faltando: {}", faltando.join(", ")));
            }
            if !vazios.is_empty() {
                detalhes.push(format!("vazios: {}", vazios.join(", ")));
            }
            if !truncados.is_empty() {
                let desc: Vec<String> = truncados
                    .iter()
                    .map(|(n, atual, esp)| format!("{n} ({atual}/{esp})"))
                    .collect();
                detalhes.push(format!("truncados: {}", desc.join(", ")));
            }
            Err(format!(
                "cache de modelos restaurado como esqueleto: {}; apague a chave do cache ou rode o download",
                detalhes.join("; ")
            ))
        }
    }
}

/// Só um nome de arquivo, sem pasta nem `..`: nada fora da pasta é tocado.
fn nome_simples(nome: &str) -> bool {
    !nome.is_empty() && nome != "." && nome != ".." && !nome.contains(['/', '\\', ':'])
}
