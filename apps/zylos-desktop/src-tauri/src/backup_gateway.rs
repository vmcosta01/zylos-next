//! Atualização segura do gateway embutido (19.E2).
//!
//! O gateway vem dentro do app, então a versão dele muda quando o app é atualizado. Antes da
//! primeira partida de uma versão nova, os bancos (`<dados>/data`) são copiados para
//! `<dados>/backups/antes-de-<versão>-<unix>/`. Quando o gateway novo fica pronto, a versão é
//! anotada em `<dados>/versao-do-gateway` e só as 3 cópias mais novas ficam. Se ele não sobe
//! de jeito nenhum, a cópia volta para o lugar (as migrações da versão nova podem ter mexido
//! nos bancos) e a mensagem de erro diz qual versão rodava antes.
//!
//! Instalação nova (sem `data/`) não faz cópia; instalação antiga, de antes desta anotação,
//! faz (a versão anterior aparece como "desconhecida").

use std::path::{Path, PathBuf};

/// Arquivo com a versão do gateway que subiu da última vez.
pub const ARQUIVO_VERSAO: &str = "versao-do-gateway";
/// Cópias guardadas.
pub const COPIAS_GUARDADAS: usize = 3;

/// Cópia feita antes de subir uma versão nova.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Copia {
    pub pasta: PathBuf,
    pub versao_anterior: String,
}

fn pasta_bancos(dados: &Path) -> PathBuf {
    dados.join("data")
}

fn pasta_copias(dados: &Path) -> PathBuf {
    dados.join("backups")
}

/// Versão anotada da última partida boa.
pub fn versao_anotada(dados: &Path) -> Option<String> {
    std::fs::read_to_string(dados.join(ARQUIVO_VERSAO))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn tem_bancos(dados: &Path) -> bool {
    std::fs::read_dir(pasta_bancos(dados))
        .map(|mut it| it.next().is_some())
        .unwrap_or(false)
}

fn copiar_pasta(de: &Path, para: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(para)?;
    for e in std::fs::read_dir(de)? {
        let e = e?;
        let tipo = e.file_type()?;
        let destino = para.join(e.file_name());
        if tipo.is_dir() {
            copiar_pasta(&e.path(), &destino)?;
        } else if tipo.is_file() {
            std::fs::copy(e.path(), destino)?;
        }
    }
    Ok(())
}

/// Antes de subir: copia os bancos se a versão mudou. `None` quando não precisa.
pub fn preparar(dados: &Path, atual: &str, agora_unix: u64) -> std::io::Result<Option<Copia>> {
    let anterior = versao_anotada(dados);
    if anterior.as_deref() == Some(atual) || !tem_bancos(dados) {
        return Ok(None);
    }
    let pasta = pasta_copias(dados).join(format!("antes-de-{atual}-{agora_unix}"));
    copiar_pasta(&pasta_bancos(dados), &pasta.join("data"))?;
    let versao_anterior = anterior.unwrap_or_else(|| "desconhecida".into());
    std::fs::write(pasta.join(ARQUIVO_VERSAO), &versao_anterior)?;
    Ok(Some(Copia {
        pasta,
        versao_anterior,
    }))
}

/// O gateway subiu: anota a versão e apaga as cópias mais velhas.
pub fn confirmar(dados: &Path, atual: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(dados)?;
    std::fs::write(dados.join(ARQUIVO_VERSAO), atual)?;
    let Ok(it) = std::fs::read_dir(pasta_copias(dados)) else {
        return Ok(());
    };
    let mut copias: Vec<(u64, PathBuf)> = it
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| {
            let nome = e.file_name().to_string_lossy().into_owned();
            let unix = nome
                .strip_prefix("antes-de-")?
                .rsplit('-')
                .next()?
                .parse()
                .ok()?;
            Some((unix, e.path()))
        })
        .collect();
    copias.sort_by_key(|a| std::cmp::Reverse(a.0));
    for (_, velha) in copias.into_iter().skip(COPIAS_GUARDADAS) {
        let _ = std::fs::remove_dir_all(velha);
    }
    Ok(())
}

/// O gateway novo não subiu: os bancos voltam a ser os da cópia. O que a versão nova criou
/// e não existia antes sai junto (a pasta inteira é trocada).
pub fn restaurar(dados: &Path, copia: &Copia) -> std::io::Result<()> {
    let bancos = pasta_bancos(dados);
    let falhou = dados.join("data.falhou");
    let _ = std::fs::remove_dir_all(&falhou);
    if bancos.exists() {
        std::fs::rename(&bancos, &falhou)?;
    }
    copiar_pasta(&copia.pasta.join("data"), &bancos)?;
    let _ = std::fs::remove_dir_all(&falhou);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn banco(dados: &Path, nome: &str, conteudo: &str) {
        std::fs::create_dir_all(dados.join("data")).unwrap();
        std::fs::write(dados.join("data").join(nome), conteudo).unwrap();
    }

    fn ler(dados: &Path, nome: &str) -> Option<String> {
        std::fs::read_to_string(dados.join("data").join(nome)).ok()
    }

    #[test]
    fn instalacao_nova_nao_copia_e_mesma_versao_tambem_nao() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(preparar(d.path(), "1.0.0", 1).unwrap(), None);
        banco(d.path(), "memory.db", "v1");
        confirmar(d.path(), "1.0.0").unwrap();
        assert_eq!(versao_anotada(d.path()).as_deref(), Some("1.0.0"));
        assert_eq!(preparar(d.path(), "1.0.0", 2).unwrap(), None);
        assert!(!d.path().join("backups").exists());
    }

    #[test]
    fn versao_nova_copia_e_falha_restaura() {
        let d = tempfile::tempdir().unwrap();
        banco(d.path(), "memory.db", "antes");
        confirmar(d.path(), "1.0.0").unwrap();

        let c = preparar(d.path(), "1.1.0", 50).unwrap().expect("copia");
        assert_eq!(c.versao_anterior, "1.0.0");
        assert!(c.pasta.ends_with("antes-de-1.1.0-50"));

        // A versão nova migrou um banco e criou outro, e depois não subiu.
        banco(d.path(), "memory.db", "migrado-e-quebrado");
        banco(d.path(), "novo.db", "x");
        restaurar(d.path(), &c).unwrap();
        assert_eq!(ler(d.path(), "memory.db").as_deref(), Some("antes"));
        assert_eq!(ler(d.path(), "novo.db"), None);
        // A anotação continua na versão que funcionava.
        assert_eq!(versao_anotada(d.path()).as_deref(), Some("1.0.0"));
    }

    #[test]
    fn instalacao_antiga_sem_anotacao_copia_e_guarda_so_tres() {
        let d = tempfile::tempdir().unwrap();
        banco(d.path(), "memory.db", "v0");
        let c = preparar(d.path(), "1.0.0", 10).unwrap().expect("copia");
        assert_eq!(c.versao_anterior, "desconhecida");
        for (i, v) in ["1.1.0", "1.2.0", "1.3.0", "1.4.0"].iter().enumerate() {
            confirmar(d.path(), "x").unwrap();
            preparar(d.path(), v, 20 + i as u64)
                .unwrap()
                .expect("copia");
        }
        confirmar(d.path(), "1.4.0").unwrap();
        let mut nomes: Vec<String> = std::fs::read_dir(d.path().join("backups"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        nomes.sort();
        assert_eq!(
            nomes,
            [
                "antes-de-1.2.0-21",
                "antes-de-1.3.0-22",
                "antes-de-1.4.0-23"
            ]
        );
    }
}
