//! Nenhum processo do teste fica no computador depois dele (defeito 346).
//!
//! O navegador e o zylos ficam presos numa árvore, que morre com a suíte. Aberto como
//! administrador, porém, o navegador se reabre por fora da árvore. Por isso a procura final é pela
//! pasta de teste, que tem nome sorteado e aparece no comando de cada processo aberto por ela.

use anyhow::{Context, Result};
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tokio::process::{Child, Command};
use zylos_processos::arvore::{preparar, Arvore};

/// Quanto os processos têm para sair sozinhos, e a pasta para se deixar apagar.
const PRAZO: Duration = Duration::from_secs(15);
const PASSO: Duration = Duration::from_millis(200);

/// Um programa aberto pelo teste. Soltar mata também os filhos dele.
pub struct Preso {
    pub filho: Child,
    pub arvore: Arvore,
}

pub fn abrir(comando: &mut Command) -> Result<Preso> {
    preparar(comando);
    let filho = comando.kill_on_drop(true).spawn()?;
    let arvore = Arvore::prender(&filho).context("não prendi o processo na árvore")?;
    Ok(Preso { filho, arvore })
}

/// A pasta de teste. Soltar encerra quem ainda a usa e a apaga, também quando o teste falha.
pub struct Pasta(tempfile::TempDir);

impl Pasta {
    pub fn nova() -> Result<Pasta> {
        Ok(Pasta(tempfile::tempdir()?))
    }

    pub fn path(&self) -> &Path {
        self.0.path()
    }

    /// Espera quem usa a pasta sair e encerra quem não saiu. Devolve os encerrados.
    pub fn encerrar_sobras(&self) -> Vec<String> {
        let Some(marca) = self.path().file_name().and_then(|n| n.to_str()) else {
            return Vec::new();
        };
        let inicio = Instant::now();
        while !sobras(marca, false).is_empty() {
            if inicio.elapsed() > PRAZO {
                return sobras(marca, true);
            }
            std::thread::sleep(PASSO);
        }
        Vec::new()
    }

    /// No Windows, um processo que ainda usa o perfil impede apagá-lo: insiste até o prazo.
    pub fn apagar(&self) -> bool {
        let inicio = Instant::now();
        while fs::remove_dir_all(self.path()).is_err() && self.path().exists() {
            if inicio.elapsed() > PRAZO {
                return false;
            }
            std::thread::sleep(PASSO);
        }
        true
    }
}

impl Drop for Pasta {
    fn drop(&mut self) {
        for sobra in self.encerrar_sobras() {
            eprintln!("encerrei um processo do teste que não saía: {sobra}");
        }
        if !self.apagar() {
            eprintln!("não apaguei a pasta de teste {}", self.path().display());
        }
    }
}

/// Os processos com a marca no programa ou no comando, como "nome (número)".
fn sobras(marca: &str, matar: bool) -> Vec<String> {
    let mut sistema = System::new();
    let ler = ProcessRefreshKind::nothing()
        .with_cmd(UpdateKind::Always)
        .with_exe(UpdateKind::Always);
    sistema.refresh_processes_specifics(ProcessesToUpdate::All, true, ler);
    let eu = std::process::id();
    let mut achados = Vec::new();
    for (pid, processo) in sistema.processes() {
        let no_programa = processo
            .exe()
            .is_some_and(|e| e.to_string_lossy().contains(marca));
        let no_comando = processo
            .cmd()
            .iter()
            .any(|a| a.to_string_lossy().contains(marca));
        // No Linux as linhas de execução também aparecem na lista.
        if pid.as_u32() == eu || processo.thread_kind().is_some() || !(no_programa || no_comando) {
            continue;
        }
        if matar {
            processo.kill();
        }
        achados.push(format!("{} ({pid})", processo.name().to_string_lossy()));
    }
    achados
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Não é teste: é o processo que o teste abaixo abre.
    #[ignore = "só dorme"]
    #[test]
    fn dorme() {
        std::thread::sleep(Duration::from_secs(20));
    }

    /// Um processo fora da árvore, como o navegador que se reabre, é achado e encerrado.
    #[test]
    fn acha_e_encerra_quem_escapou_da_arvore() -> Result<()> {
        let pasta = Pasta::nova()?;
        let marca = pasta.path().display().to_string();
        let mut fora = std::process::Command::new(std::env::current_exe()?)
            .args(["--ignored", "--exact", "sobras::testes::dorme", &marca])
            .stdout(std::process::Stdio::null())
            .spawn()?;
        // O comando de um processo recém-criado demora um instante a poder ser lido.
        let inicio = Instant::now();
        while sobras(&marca, false).is_empty() && inicio.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(PASSO);
        }
        assert_eq!(sobras(&marca, true).len(), 1);
        assert!(!fora.wait()?.success());
        assert!(sobras(&marca, false).is_empty());
        Ok(())
    }
}
