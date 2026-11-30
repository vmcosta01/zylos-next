//! Chaves de provedor no cofre do sistema (F19.B9).
//!
//! O que a pessoa digita no desktop vai para o Credential Manager do Windows, o Keychain do
//! macOS ou o Secret Service do Linux (crate `keyring`), nunca para um `.env` em texto. O
//! `desktop.json` guarda só os **nomes** (`chaves_no_cofre`); os valores ficam no cofre.
//! Na partida, o desktop lê cada chave e passa ao gateway embutido como variável do processo
//! filho (o gateway já procura a chave no ambiente quando ela não está no `.env`).
//!
//! Migração: [`importar`] lê o `.env` do Hermes, guarda no cofre as linhas que parecem chave
//! (`*_KEY`, `*_TOKEN`, `*_SECRET`, `*_PASSWORD`), confere cada uma lendo de volta e só então,
//! se pedido, apaga o arquivo.

use std::path::{Path, PathBuf};

use serde::Serialize;

/// Nome do serviço no cofre (o "usuário" de cada entrada é o nome da chave).
pub const SERVICO: &str = "dev.zylos.desktop";

/// Onde guardar e ler as chaves. [`CofreSistema`] no app; os testes usam um em memória.
pub trait Cofre: Send + Sync {
    fn guardar(&self, nome: &str, valor: &str) -> Result<(), String>;
    fn ler(&self, nome: &str) -> Result<Option<String>, String>;
    fn apagar(&self, nome: &str) -> Result<(), String>;
}

/// O cofre do sistema operacional.
pub struct CofreSistema;

impl CofreSistema {
    fn entrada(nome: &str) -> Result<keyring::Entry, String> {
        keyring::Entry::new(SERVICO, nome).map_err(|e| format!("cofre do sistema: {e}"))
    }
}

impl Cofre for CofreSistema {
    fn guardar(&self, nome: &str, valor: &str) -> Result<(), String> {
        Self::entrada(nome)?
            .set_password(valor)
            .map_err(|e| format!("não deu para guardar {nome} no cofre do sistema: {e}"))
    }

    fn ler(&self, nome: &str) -> Result<Option<String>, String> {
        match Self::entrada(nome)?.get_password() {
            Ok(v) => Ok(Some(v)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(format!("não deu para ler {nome} do cofre do sistema: {e}")),
        }
    }

    fn apagar(&self, nome: &str) -> Result<(), String> {
        match Self::entrada(nome)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(format!(
                "não deu para apagar {nome} do cofre do sistema: {e}"
            )),
        }
    }
}

/// Nome de variável aceito: começa com letra, só `A-Z`, `0-9` e `_`, até 64.
pub fn nome_valido(n: &str) -> bool {
    (1..=64).contains(&n.len())
        && n.starts_with(|c: char| c.is_ascii_uppercase())
        && n.chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// A linha do `.env` parece uma chave (e não uma configuração comum)?
pub fn parece_segredo(n: &str) -> bool {
    ["_KEY", "_TOKEN", "_SECRET", "_PASSWORD"]
        .iter()
        .any(|f| n.ends_with(f))
}

/// Lê `NOME=valor` de um `.env` (comentários, linhas vazias, `export ` e aspas tratados).
pub fn ler_env(texto: &str) -> Vec<(String, String)> {
    texto
        .lines()
        .filter_map(|l| {
            let l = l.trim();
            if l.is_empty() || l.starts_with('#') {
                return None;
            }
            let l = l.strip_prefix("export ").unwrap_or(l);
            let (k, v) = l.split_once('=')?;
            let v = v.trim();
            let v = v
                .strip_prefix('"')
                .and_then(|x| x.strip_suffix('"'))
                .or_else(|| v.strip_prefix('\'').and_then(|x| x.strip_suffix('\'')))
                .unwrap_or(v);
            Some((k.trim().to_string(), v.to_string()))
        })
        .collect()
}

/// As variáveis para o gateway e os nomes que sumiram do cofre.
pub fn ambiente(cofre: &dyn Cofre, nomes: &[String]) -> (Vec<(String, String)>, Vec<String>) {
    let mut vars = Vec::new();
    let mut faltando = Vec::new();
    for n in nomes {
        match cofre.ler(n) {
            Ok(Some(v)) if !v.is_empty() => vars.push((n.clone(), v)),
            Ok(_) => faltando.push(n.clone()),
            Err(e) => {
                tracing::warn!("{e}");
                faltando.push(n.clone());
            }
        }
    }
    (vars, faltando)
}

/// Guarda uma chave e anota o nome. O valor nunca vai para o log.
pub fn guardar(
    cofre: &dyn Cofre,
    nomes: &mut Vec<String>,
    nome: &str,
    valor: &str,
) -> Result<(), String> {
    if !nome_valido(nome) {
        return Err(format!(
            "nome de chave inválido: {nome:?} (use letras maiúsculas, dígitos e _)"
        ));
    }
    let valor = valor.trim();
    if valor.is_empty() {
        return Err("a chave está vazia".into());
    }
    cofre.guardar(nome, valor)?;
    if cofre.ler(nome)?.as_deref() != Some(valor) {
        return Err(format!(
            "o cofre do sistema não devolveu {nome} igual; nada mudou"
        ));
    }
    if !nomes.iter().any(|n| n == nome) {
        nomes.push(nome.to_string());
        nomes.sort();
    }
    Ok(())
}

/// Tira a chave do cofre e da lista.
pub fn apagar(cofre: &dyn Cofre, nomes: &mut Vec<String>, nome: &str) -> Result<(), String> {
    cofre.apagar(nome)?;
    nomes.retain(|n| n != nome);
    Ok(())
}

/// Resultado de [`importar`] (só nomes, nunca valores).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Importacao {
    pub arquivo: String,
    pub importadas: Vec<String>,
    /// Linhas que não parecem chave (ficam no arquivo).
    pub ignoradas: Vec<String>,
    pub apagou_arquivo: bool,
}

/// Importa as chaves de um `.env`. Apaga o arquivo só se pedido, se todas as chaves foram
/// conferidas no cofre e se o arquivo não tinha mais nada além delas.
pub fn importar(
    cofre: &dyn Cofre,
    nomes: &mut Vec<String>,
    arquivo: &Path,
    apagar_arquivo: bool,
) -> Result<Importacao, String> {
    let texto = std::fs::read_to_string(arquivo)
        .map_err(|e| format!("não deu para ler {}: {e}", arquivo.display()))?;
    let mut r = Importacao {
        arquivo: arquivo.display().to_string(),
        ..Default::default()
    };
    for (k, v) in ler_env(&texto) {
        let usavel = parece_segredo(&k) && nome_valido(&k) && !v.is_empty() && !v.contains("${");
        if !usavel {
            r.ignoradas.push(k);
            continue;
        }
        guardar(cofre, nomes, &k, &v)?;
        r.importadas.push(k);
    }
    if apagar_arquivo && !r.importadas.is_empty() {
        if r.ignoradas.is_empty() {
            std::fs::remove_file(arquivo)
                .map_err(|e| format!("chaves no cofre, mas o arquivo não foi apagado: {e}"))?;
            r.apagou_arquivo = true;
        } else {
            tracing::info!(
                "{} tem outras configurações; o arquivo fica (só as chaves foram para o cofre)",
                arquivo.display()
            );
        }
    }
    tracing::info!(
        "importadas para o cofre: {:?} de {}",
        r.importadas,
        arquivo.display()
    );
    Ok(r)
}

/// `.env` do Hermes, na ordem: `HERMES_HOME`, `%LOCALAPPDATA%\hermes`, `~/.hermes`.
pub fn env_hermes(ambiente: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let candidatos = [
        ambiente("HERMES_HOME").map(PathBuf::from),
        ambiente("LOCALAPPDATA").map(|l| PathBuf::from(l).join("hermes")),
        dirs::home_dir().map(|h| h.join(".hermes")),
    ];
    candidatos
        .into_iter()
        .flatten()
        .map(|p| p.join(".env"))
        .find(|p| p.is_file())
}

#[cfg(test)]
pub mod memoria {
    use super::Cofre;
    use std::collections::HashMap;
    use std::sync::Mutex;

    /// Cofre de teste.
    #[derive(Default)]
    pub struct CofreMemoria(pub Mutex<HashMap<String, String>>);

    impl Cofre for CofreMemoria {
        fn guardar(&self, nome: &str, valor: &str) -> Result<(), String> {
            self.0.lock().unwrap().insert(nome.into(), valor.into());
            Ok(())
        }
        fn ler(&self, nome: &str) -> Result<Option<String>, String> {
            Ok(self.0.lock().unwrap().get(nome).cloned())
        }
        fn apagar(&self, nome: &str) -> Result<(), String> {
            self.0.lock().unwrap().remove(nome);
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::memoria::CofreMemoria;
    use super::*;

    #[test]
    fn nomes_e_o_que_parece_chave() {
        assert!(nome_valido("OPENAI_API_KEY"));
        assert!(!nome_valido("openai_key"));
        assert!(!nome_valido("1KEY"));
        assert!(!nome_valido("A B"));
        assert!(!nome_valido(""));
        assert!(parece_segredo("ANTHROPIC_API_KEY"));
        assert!(parece_segredo("SLACK_BOT_TOKEN"));
        assert!(!parece_segredo("HERMES_MODEL"));
    }

    #[test]
    fn le_env_com_aspas_export_e_comentarios() {
        let t = "# chaves\nexport A_KEY=\"x y\"\nB_TOKEN='z'\n\nMODELO = gpt\nsem_igual\n";
        assert_eq!(
            ler_env(t),
            vec![
                ("A_KEY".into(), "x y".into()),
                ("B_TOKEN".into(), "z".into()),
                ("MODELO".into(), "gpt".into()),
            ]
        );
    }

    #[test]
    fn guardar_ler_e_apagar() {
        let c = CofreMemoria::default();
        let mut nomes = Vec::new();
        guardar(&c, &mut nomes, "OPENAI_API_KEY", "  sk-1  ").unwrap();
        guardar(&c, &mut nomes, "OPENAI_API_KEY", "sk-2").unwrap();
        assert_eq!(nomes, ["OPENAI_API_KEY"]);
        assert!(guardar(&c, &mut nomes, "ruim", "x").is_err());
        assert!(guardar(&c, &mut nomes, "OUTRA_KEY", "  ").is_err());
        nomes.push("SUMIU_KEY".into());
        let (vars, faltando) = ambiente(&c, &nomes);
        assert_eq!(vars, [("OPENAI_API_KEY".to_string(), "sk-2".to_string())]);
        assert_eq!(faltando, ["SUMIU_KEY"]);
        apagar(&c, &mut nomes, "OPENAI_API_KEY").unwrap();
        assert_eq!(c.ler("OPENAI_API_KEY").unwrap(), None);
        assert_eq!(nomes, ["SUMIU_KEY"]);
    }

    #[test]
    fn importar_so_apaga_quando_o_arquivo_era_so_de_chaves() {
        let d = tempfile::tempdir().unwrap();
        let c = CofreMemoria::default();
        let mut nomes = Vec::new();

        let so_chaves = d.path().join("a.env");
        std::fs::write(&so_chaves, "OPENAI_API_KEY=sk-a\nGHOST_KEY=g\n").unwrap();
        let r = importar(&c, &mut nomes, &so_chaves, true).unwrap();
        assert_eq!(r.importadas, ["OPENAI_API_KEY", "GHOST_KEY"]);
        assert!(r.apagou_arquivo && !so_chaves.exists());
        assert_eq!(c.ler("GHOST_KEY").unwrap().as_deref(), Some("g"));

        let misto = d.path().join("b.env");
        std::fs::write(&misto, "B_TOKEN=t\nHERMES_MODEL=x\nC_KEY=${OUTRA}\n").unwrap();
        let r = importar(&c, &mut nomes, &misto, true).unwrap();
        assert_eq!(r.importadas, ["B_TOKEN"]);
        assert_eq!(r.ignoradas, ["HERMES_MODEL", "C_KEY"]);
        assert!(!r.apagou_arquivo && misto.exists());
        assert_eq!(nomes, ["B_TOKEN", "GHOST_KEY", "OPENAI_API_KEY"]);
    }
}

/// Contra o cofre de verdade (precisa de um Secret Service, Credential Manager ou Keychain
/// destravado): `cargo test -p zylos-desktop-app --lib cofre_do_sistema -- --ignored`.
#[cfg(test)]
mod cofre_real {
    use super::*;

    #[test]
    #[ignore = "precisa do cofre do sistema destravado"]
    fn cofre_do_sistema_guarda_le_e_apaga() {
        let c = CofreSistema;
        let mut nomes = Vec::new();
        let nome = "ZYLOS_TESTE_COFRE_KEY";
        guardar(&c, &mut nomes, nome, "valor-de-teste").unwrap();
        assert_eq!(c.ler(nome).unwrap().as_deref(), Some("valor-de-teste"));
        apagar(&c, &mut nomes, nome).unwrap();
        assert_eq!(c.ler(nome).unwrap(), None);
        // Apagar o que não existe não é erro.
        c.apagar(nome).unwrap();
    }

    /// Auditoria manual da migração: `ZYLOS_IMPORTAR_ENV=<arquivo .env>` importa para o cofre
    /// de verdade e apaga o arquivo (mesmo caminho do comando `importar_chaves_hermes`).
    #[test]
    #[ignore = "auditoria manual com o cofre do sistema"]
    fn importar_env_de_verdade() {
        let Ok(arq) = std::env::var("ZYLOS_IMPORTAR_ENV") else {
            return;
        };
        let mut nomes = Vec::new();
        let r = importar(&CofreSistema, &mut nomes, Path::new(&arq), true).unwrap();
        println!("importadas={:?} apagou={}", r.importadas, r.apagou_arquivo);
        assert!(r.apagou_arquivo);
    }
}
