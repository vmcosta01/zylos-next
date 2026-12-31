//! Importar configuração existente (F19.C3).
//!
//! Na primeira partida (e nas preferências) o desktop procura o que já existe na máquina:
//!
//! - `~/.zylos` com bots e `provedores.toml`: o gateway embutido já usa os dois, então só
//!   avisa o que encontrou;
//! - o `.env` do Hermes: oferece levar as chaves para o cofre do sistema
//!   ([`crate::segredos::importar`]);
//! - a configuração do desktop antigo (`~/Zylos/desktop-config.json`, com `gateway_url` e
//!   `agents_root`, padrão `~/Zylos/agents`): oferece copiar os bots de lá para `~/.zylos/bots`
//!   e usar o gateway de lá se ele não era o local padrão.
//!
//! Nada é apagado nem sobrescrito: bot com o mesmo nome em `~/.zylos/bots` é pulado.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Endereço que o desktop antigo usava por padrão (não vale importar).
const GATEWAY_ANTIGO_PADRAO: &str = "http://localhost:3000";

/// O que foi encontrado (só caminhos e nomes, nunca valores de chave).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Encontrado {
    /// `~/.zylos` e os bots dela.
    pub casa_zylos: Option<String>,
    pub bots_atuais: Vec<String>,
    /// `.env` do Hermes e os nomes das linhas que parecem chave.
    pub env_hermes: Option<String>,
    pub chaves_hermes: Vec<String>,
    /// Configuração do desktop antigo.
    pub config_antiga: Option<String>,
    /// Gateway que o desktop antigo usava, quando não era o local padrão.
    pub gateway_antigo: Option<String>,
    /// Pasta de bots do desktop antigo e os bots que dá para trazer (não existem em `~/.zylos`).
    pub pasta_bots_antiga: Option<String>,
    pub bots_para_importar: Vec<String>,
}

impl Encontrado {
    /// Tem algo para oferecer?
    pub fn tem_o_que_importar(&self) -> bool {
        !self.chaves_hermes.is_empty()
            || self.gateway_antigo.is_some()
            || !self.bots_para_importar.is_empty()
    }
}

#[derive(Debug, Deserialize)]
struct ConfigAntiga {
    gateway_url: Option<String>,
    agents_root: Option<String>,
}

/// Nome de bot que o gateway aceita (minúsculas, dígitos e `-`).
pub fn nome_de_bot(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 64
        && !n.starts_with('-')
        && n.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Subpastas com `bot.toml` (pastas de link simbólico não contam).
pub(crate) fn bots_em(pasta: &Path) -> Vec<String> {
    let Ok(ler) = std::fs::read_dir(pasta) else {
        return Vec::new();
    };
    let mut v: Vec<String> = ler
        .flatten()
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .filter(|e| e.path().join("bot.toml").is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    v.sort();
    v
}

fn expandir(caminho: &str, casa: &Path) -> PathBuf {
    match caminho
        .strip_prefix("~/")
        .or_else(|| caminho.strip_prefix("~\\"))
    {
        Some(resto) => casa.join(resto),
        None if caminho == "~" => casa.to_path_buf(),
        None => PathBuf::from(caminho),
    }
}

/// Procura o que existe. `casa` é a pasta do usuário; `env_hermes` vem de
/// [`crate::segredos::env_hermes`].
pub fn detectar(casa: &Path, env_hermes: Option<PathBuf>) -> Encontrado {
    let mut r = Encontrado::default();
    let zylos = casa.join(".zylos");
    let bots_atuais_pasta = zylos.join("bots");
    if zylos.is_dir() {
        r.casa_zylos = Some(zylos.display().to_string());
        r.bots_atuais = bots_em(&bots_atuais_pasta);
    }
    if let Some(env) = env_hermes {
        if let Ok(t) = std::fs::read_to_string(&env) {
            r.chaves_hermes = crate::segredos::ler_env(&t)
                .into_iter()
                .map(|(k, _)| k)
                .filter(|k| crate::segredos::parece_segredo(k) && crate::segredos::nome_valido(k))
                .collect();
            r.env_hermes = Some(env.display().to_string());
        }
    }
    let arq_antigo = casa.join("Zylos").join("desktop-config.json");
    let antiga = std::fs::read_to_string(&arq_antigo)
        .ok()
        .and_then(|t| serde_json::from_str::<ConfigAntiga>(&t).ok());
    if let Some(a) = &antiga {
        r.config_antiga = Some(arq_antigo.display().to_string());
        r.gateway_antigo = a
            .gateway_url
            .as_deref()
            .map(|u| u.trim().trim_end_matches('/'))
            .filter(|u| !u.is_empty() && *u != GATEWAY_ANTIGO_PADRAO)
            .filter(|u| u.starts_with("http://") || u.starts_with("https://"))
            .map(str::to_string);
    }
    let pasta_antiga = antiga
        .and_then(|a| a.agents_root)
        .map(|p| expandir(&p, casa))
        .unwrap_or_else(|| casa.join("Zylos").join("agents"));
    if pasta_antiga.is_dir() && pasta_antiga != bots_atuais_pasta {
        r.bots_para_importar = bots_em(&pasta_antiga)
            .into_iter()
            .filter(|b| nome_de_bot(b) && !r.bots_atuais.contains(b))
            .collect();
        r.pasta_bots_antiga = Some(pasta_antiga.display().to_string());
    }
    r
}

/// Resultado da cópia de bots.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct BotsImportados {
    pub copiados: Vec<String>,
    /// Nome inválido, inexistente na pasta antiga ou já presente em `~/.zylos/bots`.
    pub pulados: Vec<String>,
}

/// Copia os bots pedidos da pasta antiga para `~/.zylos/bots` (sem sobrescrever).
pub fn copiar_bots(
    origem: &Path,
    destino: &Path,
    nomes: &[String],
) -> std::io::Result<BotsImportados> {
    let mut r = BotsImportados::default();
    for n in nomes {
        let de = origem.join(n);
        let para = destino.join(n);
        let ok = nome_de_bot(n)
            && std::fs::symlink_metadata(&de).is_ok_and(|m| m.is_dir())
            && de.join("bot.toml").is_file()
            && !para.exists();
        if !ok {
            r.pulados.push(n.clone());
            continue;
        }
        copiar_pasta(&de, &para)?;
        r.copiados.push(n.clone());
    }
    Ok(r)
}

/// Cópia recursiva que ignora links simbólicos (nada de fora entra pela importação).
fn copiar_pasta(de: &Path, para: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(para)?;
    for e in std::fs::read_dir(de)? {
        let e = e?;
        let t = e.file_type()?;
        let alvo = para.join(e.file_name());
        if t.is_dir() {
            copiar_pasta(&e.path(), &alvo)?;
        } else if t.is_file() {
            std::fs::copy(e.path(), alvo)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bot(p: &Path, nome: &str) {
        let d = p.join(nome);
        std::fs::create_dir_all(d.join("skills")).unwrap();
        std::fs::write(d.join("bot.toml"), "provedor = \"x\"\n").unwrap();
        std::fs::write(d.join("ALMA.md"), "alma").unwrap();
        std::fs::write(d.join("skills").join("a.md"), "skill").unwrap();
    }

    #[test]
    fn nada_na_maquina_nada_a_oferecer() {
        let d = tempfile::tempdir().unwrap();
        let r = detectar(d.path(), None);
        assert_eq!(r, Encontrado::default());
        assert!(!r.tem_o_que_importar());
    }

    #[test]
    fn acha_zylos_hermes_e_desktop_antigo() {
        let d = tempfile::tempdir().unwrap();
        let casa = d.path();
        bot(&casa.join(".zylos").join("bots"), "calc");
        let env = casa.join("hermes.env");
        std::fs::write(&env, "OPENAI_API_KEY=x\nHERMES_MODEL=y\n").unwrap();
        std::fs::create_dir_all(casa.join("Zylos")).unwrap();
        std::fs::write(
            casa.join("Zylos").join("desktop-config.json"),
            r#"{"gateway_url":"https://gw.exemplo/","agents_root":"~/meus-agentes"}"#,
        )
        .unwrap();
        let antigos = casa.join("meus-agentes");
        bot(&antigos, "pesquisador");
        bot(&antigos, "calc"); // já existe em ~/.zylos: não oferece
        bot(&antigos, "Nome_Ruim");
        std::fs::create_dir_all(antigos.join("sem-toml")).unwrap();

        let r = detectar(casa, Some(env));
        assert_eq!(r.bots_atuais, ["calc"]);
        assert_eq!(r.chaves_hermes, ["OPENAI_API_KEY"]);
        assert_eq!(r.gateway_antigo.as_deref(), Some("https://gw.exemplo"));
        assert_eq!(r.bots_para_importar, ["pesquisador"]);
        assert!(r.tem_o_que_importar());

        let destino = casa.join(".zylos").join("bots");
        let nomes: Vec<String> = ["pesquisador", "calc", "../fora", "sumiu"]
            .map(String::from)
            .to_vec();
        let c = copiar_bots(&antigos, &destino, &nomes).unwrap();
        assert_eq!(c.copiados, ["pesquisador"]);
        assert_eq!(c.pulados, ["calc", "../fora", "sumiu"]);
        assert_eq!(
            std::fs::read_to_string(destino.join("pesquisador/skills/a.md")).unwrap(),
            "skill"
        );
        // O calc de ~/.zylos não foi tocado.
        assert!(destino.join("calc/ALMA.md").is_file());
    }

    #[test]
    fn gateway_antigo_padrao_nao_e_oferecido() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("Zylos")).unwrap();
        std::fs::write(
            d.path().join("Zylos").join("desktop-config.json"),
            r#"{"gateway_url":"http://localhost:3000"}"#,
        )
        .unwrap();
        let r = detectar(d.path(), None);
        assert!(r.config_antiga.is_some());
        assert_eq!(r.gateway_antigo, None);
    }

    #[cfg(unix)]
    #[test]
    fn link_simbolico_nao_entra_na_copia() {
        let d = tempfile::tempdir().unwrap();
        let antigos = d.path().join("a");
        bot(&antigos, "b1");
        std::fs::write(d.path().join("segredo"), "x").unwrap();
        std::os::unix::fs::symlink(d.path().join("segredo"), antigos.join("b1/link")).unwrap();
        let destino = d.path().join("dest");
        copiar_bots(&antigos, &destino, &["b1".into()]).unwrap();
        assert!(destino.join("b1/bot.toml").is_file());
        assert!(!destino.join("b1/link").exists());
    }
}
