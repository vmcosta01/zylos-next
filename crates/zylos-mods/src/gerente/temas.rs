//! Descoberta de temas e estilos de resposta nos mods carregados.

use super::Gerente;
use crate::recursos::{ler_estilo, ler_tema, Estilo, Tema};
use serde::Serialize;
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Teto de leitura: 64 KiB + 1 byte para detectar arquivos grandes.
const TETO_BYTES: u64 = 65_537;

/// Tema oferecido por um mod.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TemaMod {
    pub mod_nome: String,
    pub arquivo: String,
    pub tema: Tema,
}

/// Estilo de resposta oferecido por um mod.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct EstiloMod {
    pub mod_nome: String,
    pub arquivo: String,
    pub estilo: Estilo,
}

/// Lê o arquivo com teto de 64 KiB; `Ok(None)` significa arquivo grande demais.
fn ler_limitado(caminho: &Path) -> Result<String, String> {
    let arquivo = File::open(caminho).map_err(|e| format!("falha ao abrir: {e}"))?;
    let mut bytes = Vec::new();
    arquivo
        .take(TETO_BYTES)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("falha ao ler: {e}"))?;
    if bytes.len() as u64 >= TETO_BYTES {
        return Ok(String::new()); // sinaliza arquivo grande com conteúdo impossível
    }
    if bytes.len() > 65_536 {
        return Err("arquivo maior que 64 KiB".to_string());
    }
    String::from_utf8(bytes).map_err(|_| "arquivo nao e UTF-8 valido".to_string())
}

/// Confere que o arquivo resolve, via canonicalize, para dentro da pasta do mod.
fn dentro_da_pasta(arquivo: &Path, pasta_canonica: &Path) -> bool {
    match arquivo.canonicalize() {
        Ok(alvo) => alvo.starts_with(pasta_canonica),
        Err(_) => false,
    }
}

impl Gerente {
    /// Lista todos os temas válidos dos mods carregados.
    pub fn temas(&self) -> Vec<TemaMod> {
        let mods: Vec<(String, std::path::PathBuf, Vec<String>)> = {
            let mapa = self.mods.read().expect("lock de leitura dos mods");
            mapa.values()
                .map(|carregado| {
                    (
                        carregado.caixa.pacote().nome.clone(),
                        carregado.pasta.clone(),
                        carregado.caixa.pacote().recursos.temas.clone(),
                    )
                })
                .collect()
        }; // lock solto antes de ler o disco

        let mut saida = Vec::new();
        for (mod_nome, pasta, caminhos) in mods {
            let pasta_canonica = match pasta.canonicalize() {
                Ok(p) => p,
                Err(e) => {
                    tracing::warn!(mod = %mod_nome, "pasta do mod inacessivel: {e}");
                    continue;
                }
            };
            for caminho in caminhos {
                let arquivo = pasta.join(&caminho);
                if !dentro_da_pasta(&arquivo, &pasta_canonica) {
                    tracing::warn!(mod = %mod_nome, arquivo = %caminho, "tema escapa da pasta do mod (link simbolico?); ignorado");
                    continue;
                }
                match ler_limitado(&arquivo) {
                    Err(e) => {
                        tracing::warn!(mod = %mod_nome, arquivo = %caminho, "tema ignorado: {e}");
                    }
                    Ok(texto) => {
                        if texto.is_empty()
                            && arquivo
                                .metadata()
                                .map(|m| m.len() >= 65_536)
                                .unwrap_or(true)
                        {
                            tracing::warn!(mod = %mod_nome, arquivo = %caminho, "tema maior que 64 KiB; ignorado");
                            continue;
                        }
                        match ler_tema(&texto) {
                            Ok(tema) => saida.push(TemaMod {
                                mod_nome: mod_nome.clone(),
                                arquivo: caminho.clone(),
                                tema,
                            }),
                            Err(e) => {
                                tracing::warn!(mod = %mod_nome, arquivo = %caminho, "tema invalido: {e}");
                            }
                        }
                    }
                }
            }
        }
        saida
    }

    /// Lista todos os estilos de resposta válidos dos mods carregados.
    pub fn estilos(&self) -> Vec<EstiloMod> {
        let mods: Vec<(String, std::path::PathBuf, Vec<String>)> = {
            let mapa = self.mods.read().expect("lock de leitura dos mods");
            mapa.values()
                .map(|carregado| {
                    (
                        carregado.caixa.pacote().nome.clone(),
                        carregado.pasta.clone(),
                        carregado.caixa.pacote().recursos.estilos.clone(),
                    )
                })
                .collect()
        }; // lock solto antes de ler o disco

        let mut saida = Vec::new();
        for (mod_nome, pasta, caminhos) in mods {
            let pasta_canonica = match pasta.canonicalize() {
                Ok(p) => p,
                Err(e) => {
                    tracing::warn!(mod = %mod_nome, "pasta do mod inacessivel: {e}");
                    continue;
                }
            };
            for caminho in caminhos {
                let arquivo = pasta.join(&caminho);
                if !dentro_da_pasta(&arquivo, &pasta_canonica) {
                    tracing::warn!(mod = %mod_nome, arquivo = %caminho, "estilo escapa da pasta do mod (link simbolico?); ignorado");
                    continue;
                }
                match ler_limitado(&arquivo) {
                    Err(e) => {
                        tracing::warn!(mod = %mod_nome, arquivo = %caminho, "estilo ignorado: {e}");
                    }
                    Ok(texto) => {
                        if texto.is_empty()
                            && arquivo
                                .metadata()
                                .map(|m| m.len() >= 65_536)
                                .unwrap_or(true)
                        {
                            tracing::warn!(mod = %mod_nome, arquivo = %caminho, "estilo maior que 64 KiB; ignorado");
                            continue;
                        }
                        match ler_estilo(&texto) {
                            Ok(estilo) => saida.push(EstiloMod {
                                mod_nome: mod_nome.clone(),
                                arquivo: caminho.clone(),
                                estilo,
                            }),
                            Err(e) => {
                                tracing::warn!(mod = %mod_nome, arquivo = %caminho, "estilo invalido: {e}");
                            }
                        }
                    }
                }
            }
        }
        saida
    }
}
