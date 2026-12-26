//! Confere se algum arquivo da extensão instalada foi trocado.

use sha2::{Digest, Sha256};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Resultado da conferência da pasta da extensão.
#[derive(Debug, PartialEq, Eq)]
pub enum Conferencia {
    /// A pasta é igual ao registro.
    Igual,
    /// A pasta mudou em relação ao registro.
    Alterada,
    /// Não há registro para comparar.
    SemRegistro,
}

/// Calcula o resumo da pasta.
///
/// O resumo é o SHA-256 em hex de todos os arquivos, em ordem de
/// caminho relativo (com `/`), cada um como tamanho do caminho,
/// caminho, tamanho do conteúdo e conteúdo. Link simbólico é erro.
pub fn resumo_da_pasta(pasta: &Path) -> io::Result<String> {
    let mut arquivos: Vec<PathBuf> = Vec::new();
    coletar(pasta, &mut arquivos)?;
    arquivos.sort();
    let mut resumo = Sha256::new();
    for caminho in &arquivos {
        let relativo = caminho
            .strip_prefix(pasta)
            .unwrap_or(caminho)
            .components()
            .map(|parte| parte.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/");
        let conteudo = fs::read(caminho)?;
        escrever_u64(&mut resumo, relativo.len() as u64);
        resumo.update(relativo.as_bytes());
        escrever_u64(&mut resumo, conteudo.len() as u64);
        resumo.update(&conteudo);
    }
    Ok(format!("{:x}", resumo.finalize()))
}

/// Grava o registro da pasta.
///
/// O registro é um JSON `{"resumo":"<hex>"}` na instalação.
pub fn registrar(pasta: &Path, registro: &Path) -> io::Result<()> {
    let resumo = resumo_da_pasta(pasta)?;
    let texto = format!("{{\"resumo\":\"{resumo}\"}}");
    if let Some(pai) = registro.parent() {
        if !pai.as_os_str().is_empty() {
            fs::create_dir_all(pai)?;
        }
    }
    fs::write(registro, texto)
}

/// O resumo gravado na instalação; `None` se nada foi instalado.
pub fn registrada(registro: &Path) -> io::Result<Option<String>> {
    let texto = match fs::read_to_string(registro) {
        Ok(texto) => texto,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let invalido = |motivo: String| io::Error::new(io::ErrorKind::InvalidData, motivo);
    let valor: serde_json::Value =
        serde_json::from_str(&texto).map_err(|e| invalido(e.to_string()))?;
    match valor["resumo"].as_str() {
        Some(resumo) => Ok(Some(resumo.to_string())),
        None => Err(invalido("registro sem resumo".to_string())),
    }
}

/// Confere a pasta contra o registro.
pub fn conferir(pasta: &Path, registro: &Path) -> io::Result<Conferencia> {
    let Some(esperado) = registrada(registro)? else {
        return Ok(Conferencia::SemRegistro);
    };
    let atual = resumo_da_pasta(pasta)?;
    if atual == esperado {
        Ok(Conferencia::Igual)
    } else {
        Ok(Conferencia::Alterada)
    }
}

fn coletar(pasta: &Path, arquivos: &mut Vec<PathBuf>) -> io::Result<()> {
    for entrada in fs::read_dir(pasta)? {
        let entrada = entrada?;
        let caminho = entrada.path();
        let tipo = entrada.file_type()?;
        if tipo.is_dir() {
            coletar(&caminho, arquivos)?;
        } else if tipo.is_file() {
            arquivos.push(caminho);
        } else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "só arquivo comum pode ficar na pasta: {}",
                    caminho.display()
                ),
            ));
        }
    }
    Ok(())
}

fn escrever_u64(resumo: &mut Sha256, valor: u64) {
    resumo.update(valor.to_le_bytes());
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn pasta_com_arquivos() -> (tempfile::TempDir, PathBuf) {
        let dir = tempdir().unwrap();
        let pasta = dir.path().join("extensao");
        fs::create_dir_all(&pasta).unwrap();
        fs::write(pasta.join("a.js"), b"conteudo a").unwrap();
        fs::write(pasta.join("b.js"), b"conteudo b").unwrap();
        (dir, pasta)
    }

    #[test]
    fn registrar_e_conferir_igual() {
        let (_dir, pasta) = pasta_com_arquivos();
        let registro = pasta.parent().unwrap().join("registro.json");
        registrar(&pasta, &registro).unwrap();
        assert_eq!(conferir(&pasta, &registro).unwrap(), Conferencia::Igual);
    }

    #[test]
    fn sem_registro() {
        let (_dir, pasta) = pasta_com_arquivos();
        let registro = pasta.parent().unwrap().join("registro.json");
        assert_eq!(
            conferir(&pasta, &registro).unwrap(),
            Conferencia::SemRegistro
        );
    }

    #[test]
    fn arquivo_trocado_altera() {
        let (_dir, pasta) = pasta_com_arquivos();
        let registro = pasta.parent().unwrap().join("registro.json");
        registrar(&pasta, &registro).unwrap();
        fs::write(pasta.join("a.js"), b"conteudo diferente").unwrap();
        assert_eq!(conferir(&pasta, &registro).unwrap(), Conferencia::Alterada);
    }

    #[test]
    fn arquivo_novo_altera() {
        let (_dir, pasta) = pasta_com_arquivos();
        let registro = pasta.parent().unwrap().join("registro.json");
        registrar(&pasta, &registro).unwrap();
        fs::write(pasta.join("c.js"), b"novo").unwrap();
        assert_eq!(conferir(&pasta, &registro).unwrap(), Conferencia::Alterada);
    }

    #[test]
    fn arquivo_removido_altera() {
        let (_dir, pasta) = pasta_com_arquivos();
        let registro = pasta.parent().unwrap().join("registro.json");
        registrar(&pasta, &registro).unwrap();
        fs::remove_file(pasta.join("b.js")).unwrap();
        assert_eq!(conferir(&pasta, &registro).unwrap(), Conferencia::Alterada);
    }

    #[test]
    fn arquivo_renomeado_altera() {
        let (_dir, pasta) = pasta_com_arquivos();
        let registro = pasta.parent().unwrap().join("registro.json");
        registrar(&pasta, &registro).unwrap();
        fs::rename(pasta.join("a.js"), pasta.join("a2.js")).unwrap();
        assert_eq!(conferir(&pasta, &registro).unwrap(), Conferencia::Alterada);
    }

    #[test]
    fn conteudo_que_migra_para_o_vizinho_altera() {
        let (_dir, pasta) = pasta_com_arquivos();
        let registro = pasta.parent().unwrap().join("registro.json");
        registrar(&pasta, &registro).unwrap();
        fs::write(pasta.join("a.js"), b"conteudo b").unwrap();
        fs::write(pasta.join("b.js"), b"conteudo a").unwrap();
        assert_eq!(conferir(&pasta, &registro).unwrap(), Conferencia::Alterada);
    }

    #[cfg(unix)]
    #[test]
    fn link_simbolico_e_erro() {
        let (_dir, pasta) = pasta_com_arquivos();
        std::os::unix::fs::symlink(pasta.join("a.js"), pasta.join("link.js")).unwrap();
        assert!(resumo_da_pasta(&pasta).is_err());
    }
}
