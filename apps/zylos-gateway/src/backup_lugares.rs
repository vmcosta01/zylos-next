//! O que o zylos usa fora da pasta de dados e a cópia de segurança leva junto.
//!
//! No app, a pasta de dados é a dele (`%APPDATA%\Zylos` no Windows), mas os bots, as fichas de
//! provedor, os gatilhos e as fichas de agentes externos ficam em `.zylos`, na pasta do usuário.
//! Nas outras instalações tudo fica na pasta de dados, a não ser que uma variável diga outro
//! lugar.

use std::path::{Path, PathBuf};

/// Nome na casa do zylos e a variável que muda o lugar.
const PECAS: [(&str, &str); 4] = [
    ("bots", "ZYLOS_BOTS_DIR"),
    ("provedores.toml", "ZYLOS_PROVEDORES"),
    ("gatilhos", "ZYLOS_GATILHOS_DIR"),
    ("agentes_acp.toml", "ZYLOS_AGENTES_ACP"),
];

/// Onde cada peça fica. Só entram as que estão fora da pasta de dados.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Lugares(Vec<(&'static str, PathBuf)>);

impl Lugares {
    pub fn do_ambiente(pasta: &Path) -> Self {
        Self::de(pasta, &crate::bots_api::ambiente)
    }

    pub fn de(pasta: &Path, ambiente: &dyn Fn(&str) -> Option<String>) -> Self {
        let casa = if e_do_app(pasta, ambiente) {
            zylos_pensar::casa_zylos(&|n| ambiente(n).filter(|_| n != "ZYLOS_DADOS"))
        } else {
            pasta.to_path_buf()
        };
        let pasta = normal(pasta);
        Self(
            PECAS
                .iter()
                .map(|(nome, var)| {
                    let lugar = definida(ambiente, var).unwrap_or_else(|| casa.join(nome));
                    (*nome, lugar)
                })
                .filter(|(_, lugar)| !normal(lugar).starts_with(&pasta))
                .collect(),
        )
    }

    pub fn iter(&self) -> impl Iterator<Item = (&'static str, &Path)> {
        self.0.iter().map(|(n, p)| (*n, p.as_path()))
    }

    /// Onde a peça `nome` fica, se for fora da pasta de dados.
    pub fn de_fora(&self, nome: &str) -> Option<&Path> {
        self.iter().find(|(n, _)| *n == nome).map(|(_, p)| p)
    }
}

fn definida(ambiente: &dyn Fn(&str) -> Option<String>, var: &str) -> Option<PathBuf> {
    ambiente(var)
        .filter(|v| !v.trim().is_empty())
        .map(PathBuf::from)
}

/// `pasta` é a pasta de dados do app? Mesma regra de `Caminhos::padrao` do desktop, que segue o
/// `pasta-de-dados.txt` quando a pessoa mudou os dados de lugar.
fn e_do_app(pasta: &Path, ambiente: &dyn Fn(&str) -> Option<String>) -> bool {
    let do_sistema = || {
        if cfg!(windows) {
            return definida(ambiente, "APPDATA");
        }
        let casa = definida(ambiente, "HOME")?;
        if cfg!(target_os = "macos") {
            return Some(casa.join("Library/Application Support"));
        }
        definida(ambiente, "XDG_DATA_HOME").or_else(|| Some(casa.join(".local/share")))
    };
    let Some(base) =
        definida(ambiente, "ZYLOS_DESKTOP_DADOS").or_else(|| do_sistema().map(|d| d.join("Zylos")))
    else {
        return false;
    };
    let mudada = std::fs::read_to_string(base.join("pasta-de-dados.txt"))
        .ok()
        .map(|t| PathBuf::from(t.trim()))
        .filter(|p| p.is_absolute() && p.is_dir());
    normal(pasta) == normal(&mudada.unwrap_or(base))
}

/// O caminho real. O que ainda não existe é resolvido pelo pai.
fn normal(p: &Path) -> PathBuf {
    if let Ok(c) = p.canonicalize() {
        return c;
    }
    match (p.parent(), p.file_name()) {
        (Some(pai), Some(nome)) => normal(pai).join(nome),
        _ => p.to_path_buf(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn nomes(l: &Lugares) -> Vec<&'static str> {
        l.iter().map(|(n, _)| n).collect()
    }

    #[test]
    fn no_app_as_pecas_ficam_na_casa_do_usuario() {
        let t = tempfile::tempdir().unwrap();
        let app = t.path().join("Zylos");
        let usuario = t.path().join("usuario");
        let amb = |n: &str| match n {
            "ZYLOS_DESKTOP_DADOS" | "ZYLOS_DADOS" => Some(app.display().to_string()),
            "USERPROFILE" => Some(usuario.display().to_string()),
            _ => None,
        };
        let l = Lugares::de(&app, &amb);
        assert_eq!(
            nomes(&l),
            ["bots", "provedores.toml", "gatilhos", "agentes_acp.toml"]
        );
        assert_eq!(
            l.de_fora("bots"),
            Some(usuario.join(".zylos/bots").as_path())
        );
        // Restaurar noutra pasta, para conferir, não mexe nos bots da pessoa.
        assert_eq!(Lugares::de(&t.path().join("ensaio"), &amb).0, []);
        // Dados mudados de lugar pelo app.
        let nova = t.path().join("outro");
        std::fs::create_dir_all(&nova).unwrap();
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(app.join("pasta-de-dados.txt"), nova.display().to_string()).unwrap();
        assert_eq!(Lugares::de(&nova, &amb), l);
    }

    #[test]
    fn a_variavel_manda_e_dentro_da_pasta_nao_conta() {
        let t = tempfile::tempdir().unwrap();
        let dados = t.path().join("dados");
        let fora = t.path().join("fichas.toml");
        let amb = |n: &str| match n {
            "ZYLOS_PROVEDORES" => Some(fora.display().to_string()),
            "ZYLOS_BOTS_DIR" => Some(dados.join("meus-bots").display().to_string()),
            "ZYLOS_GATILHOS_DIR" => Some(" ".into()),
            _ => None,
        };
        let l = Lugares::de(&dados, &amb);
        assert_eq!(nomes(&l), ["provedores.toml"]);
        assert_eq!(l.de_fora("provedores.toml"), Some(fora.as_path()));
    }
}
