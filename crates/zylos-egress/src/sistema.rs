//! Regras que dependem do sistema operacional, com o sistema como parâmetro (F59.8).
//!
//! Antes, cada regra era um `if cfg!(windows)` no meio do código: o CI Linux só testava o
//! lado do Linux, e um erro na regra do Windows (como chamar `npm` em vez de `npm.cmd`) só
//! aparecia no PC. Aqui a regra recebe o [`Sistema`]; o código usa [`Sistema::ATUAL`] e os
//! testes conferem as três versões em qualquer máquina. Começa por comandos e caminhos. Mora
//! no `zylos-egress` porque é o crate de base que o sandbox e as ferramentas já usam.
//!
//! Ideia de rokartur/rscode (Apache-2.0, `docs/platform.md`, `keybindings.rs::Os`), sem código
//! copiado.

/// O sistema operacional para o qual a regra vale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sistema {
    Windows,
    Mac,
    Linux,
}

impl Sistema {
    /// O sistema desta compilação.
    pub const ATUAL: Sistema = if cfg!(windows) {
        Sistema::Windows
    } else if cfg!(target_os = "macos") {
        Sistema::Mac
    } else {
        Sistema::Linux
    };

    /// Os três, para os testes passarem por todos.
    pub const TODOS: [Sistema; 3] = [Sistema::Windows, Sistema::Mac, Sistema::Linux];

    /// O `npm`. No Windows é `npm.cmd`: o `CreateProcess` não acha o script sem extensão e
    /// o comando falha com "program not found".
    pub const fn npm(self) -> &'static str {
        match self {
            Sistema::Windows => "npm.cmd",
            _ => "npm",
        }
    }

    /// O `npx`, pelo mesmo motivo do [`Sistema::npm`].
    pub const fn npx(self) -> &'static str {
        match self {
            Sistema::Windows => "npx.cmd",
            _ => "npx",
        }
    }

    /// O Python. No Windows o instalador põe `python`; o `python3` costuma ser só o atalho
    /// da loja, que abre a Microsoft Store em vez de rodar.
    pub const fn python(self) -> &'static str {
        match self {
            Sistema::Windows => "python",
            _ => "python3",
        }
    }

    /// A variável de ambiente com a pasta pessoal.
    pub const fn var_casa(self) -> &'static str {
        match self {
            Sistema::Windows => "USERPROFILE",
            _ => "HOME",
        }
    }

    /// Extensões tentadas ao procurar um programa no PATH, na ordem, terminando na sem
    /// extensão. No Windows vêm do `PATHEXT` (ou `.EXE;.CMD;.BAT` sem ele), em minúsculas.
    pub fn extensoes_do_path(self, pathext: Option<&str>) -> Vec<String> {
        match self {
            Sistema::Windows => pathext
                .unwrap_or(".EXE;.CMD;.BAT")
                .split(';')
                .filter(|e| !e.is_empty())
                .map(str::to_ascii_lowercase)
                .chain(std::iter::once(String::new()))
                .collect(),
            _ => vec![String::new()],
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn npm_vira_npm_cmd_so_no_windows() {
        for s in Sistema::TODOS {
            let (npm, npx) = (s.npm(), s.npx());
            if s == Sistema::Windows {
                assert_eq!((npm, npx), ("npm.cmd", "npx.cmd"));
            } else {
                assert_eq!((npm, npx), ("npm", "npx"));
            }
        }
    }

    #[test]
    fn python_e_pasta_pessoal_por_sistema() {
        assert_eq!(Sistema::Windows.python(), "python");
        assert_eq!(Sistema::Linux.python(), "python3");
        assert_eq!(Sistema::Mac.python(), "python3");
        assert_eq!(Sistema::Windows.var_casa(), "USERPROFILE");
        assert_eq!(Sistema::Mac.var_casa(), "HOME");
    }

    #[test]
    fn extensoes_do_path_no_windows_vem_do_pathext() {
        assert_eq!(
            Sistema::Windows.extensoes_do_path(Some(".EXE;.CMD;")),
            vec![".exe", ".cmd", ""]
        );
        assert_eq!(
            Sistema::Windows.extensoes_do_path(None),
            vec![".exe", ".cmd", ".bat", ""]
        );
        assert_eq!(Sistema::Linux.extensoes_do_path(Some(".EXE")), vec![""]);
    }

    #[test]
    fn atual_e_um_dos_tres() {
        assert!(Sistema::TODOS.contains(&Sistema::ATUAL));
        assert_eq!(Sistema::ATUAL == Sistema::Windows, cfg!(windows));
    }
}
