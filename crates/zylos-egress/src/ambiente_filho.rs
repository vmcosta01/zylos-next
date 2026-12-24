//! Programa filho sem as variáveis de ambiente que injetam código nele (F72.12).
//!
//! Ideia do future-agi/omega (Apache-2.0, commit c076780f), sem código copiado.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::process::Command;

/// Cada uma faz o programa filho carregar código de outro lugar antes do dele.
pub const BARRADAS: &[&str] = &[
    "LD_PRELOAD",
    "LD_AUDIT",
    "DYLD_INSERT_LIBRARIES",
    "RUSTC_WRAPPER",
    "RUSTC_WORKSPACE_WRAPPER",
    "CARGO_BUILD_RUSTC_WRAPPER",
    "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER",
    "BASH_ENV",
    "PERL5OPT",
    "RUBYOPT",
    "PYTHONSTARTUP",
];

fn node_perigoso(valor: &str) -> bool {
    valor.split_whitespace().any(|t| {
        t == "-r"
            || t.starts_with("--require")
            || t.starts_with("--import")
            || t.starts_with("--loader")
            || t.starts_with("--experimental-loader")
    })
}

fn igual_nome(a: &str, b: &str) -> bool {
    #[cfg(windows)]
    {
        a.eq_ignore_ascii_case(b)
    }
    #[cfg(not(windows))]
    {
        a == b
    }
}

/// `ENV` diz ao `sh` que arquivo rodar antes; `ENV=production` é só um nome comum e passa.
fn env_perigoso(valor: &str) -> bool {
    valor.contains(['/', '\\', '$', '`'])
}

fn barrada(nome: &str, valor: &OsStr) -> bool {
    let e = |n: &str| igual_nome(nome, n);
    if e("NODE_OPTIONS") {
        return node_perigoso(&valor.to_string_lossy());
    }
    if e("ENV") {
        return env_perigoso(&valor.to_string_lossy());
    }
    BARRADAS.iter().any(|b| e(b))
}

/// Tira do programa filho as variáveis que o fariam carregar código alheio, herdadas ou
/// postas à mão, e do PATH as pastas onde um executável falso poderia estar. Chame por último,
/// depois dos `.env()`. Devolve os nomes mexidos (os valores nunca vão para o log).
pub fn proteger(cmd: &mut Command, espaco: Option<&Path>) -> Vec<String> {
    let mut ambiente: BTreeMap<OsString, OsString> = std::env::vars_os().collect();
    for (nome, valor) in cmd.get_envs() {
        ambiente.retain(|n, _| !igual_nome(&n.to_string_lossy(), &nome.to_string_lossy()));
        if let Some(v) = valor {
            ambiente.insert(nome.to_os_string(), v.to_os_string());
        }
    }
    let mut mexidas = Vec::new();
    for (nome, valor) in ambiente {
        let texto = nome.to_string_lossy();
        if barrada(&texto, &valor) {
            cmd.env_remove(&nome);
        } else if let Some(limpo) = igual_nome(&texto, "PATH")
            .then(|| limpar_path(&valor, espaco))
            .flatten()
        {
            cmd.env(&nome, limpo);
        } else {
            continue;
        }
        mexidas.push(texto.into_owned());
    }
    if !mexidas.is_empty() {
        tracing::warn!(nomes = %mexidas.join(","), "variáveis perigosas tiradas do programa filho");
    }
    mexidas
}

/// O caminho sem `..` nem atalhos; se não existe, ele mesmo.
fn real(p: &Path) -> std::path::PathBuf {
    p.canonicalize().unwrap_or_else(|_| p.to_path_buf())
}

/// O PATH sem entrada vazia, relativa ou dentro de `espaco` (a pasta onde o bot escreve).
/// `None` se não há o que tirar.
pub fn limpar_path(path: &OsStr, espaco: Option<&Path>) -> Option<OsString> {
    let entradas: Vec<_> = std::env::split_paths(path).collect();
    let mut mudou = false;
    let mut mantidas: Vec<std::path::PathBuf> = Vec::new();
    for e in entradas {
        if e.as_os_str().is_empty() || !e.is_absolute() {
            mudou = true;
            continue;
        }
        if let Some(esp) = espaco {
            if e.starts_with(esp) || real(&e).starts_with(real(esp)) {
                mudou = true;
                continue;
            }
        }
        mantidas.push(e);
    }
    if !mudou {
        return None;
    }
    std::env::join_paths(&mantidas).ok()
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::ffi::OsString;
    use std::path::PathBuf;

    #[test]
    fn posta_mao_sai() {
        let mut c = Command::new("true");
        c.env("LD_PRELOAD", "/tmp/x.so");
        let tirados = proteger(&mut c, None);
        assert!(tirados.contains(&"LD_PRELOAD".to_string()));
        assert!(c.get_envs().all(|(n, v)| n != "LD_PRELOAD" || v.is_none()));
    }

    #[cfg(unix)]
    #[test]
    fn path_limpo_so_absolutas_de_fora() {
        let espaco = PathBuf::from("/tmp/espaco");
        let bruto = OsString::from("/usr/bin:.:/tmp/espaco:/opt/bin");
        let limpo = limpar_path(&bruto, Some(&espaco)).expect("deve limpar");
        let partes: Vec<_> = std::env::split_paths(&limpo).collect();
        assert_eq!(
            partes,
            vec![PathBuf::from("/usr/bin"), PathBuf::from("/opt/bin")]
        );
    }

    #[test]
    fn node_memoria_fica_require_sai() {
        let mut c = Command::new("true");
        c.env("NODE_OPTIONS", "--max-old-space-size=512");
        assert!(!proteger(&mut c, None).contains(&"NODE_OPTIONS".to_string()));
        let mut c = Command::new("true");
        c.env("NODE_OPTIONS", "--require ./x.js");
        assert!(proteger(&mut c, None).contains(&"NODE_OPTIONS".to_string()));
    }

    #[test]
    fn env_comum_passa_e_arquivo_sai() {
        let mut c = Command::new("true");
        assert!(!proteger(&mut c, None).contains(&"ENV".to_string()));
        c.env("ENV", "production");
        assert!(!proteger(&mut c, None).contains(&"ENV".to_string()));
        c.env("ENV", "$HOME/.rc");
        assert!(proteger(&mut c, None).contains(&"ENV".to_string()));
    }
}
