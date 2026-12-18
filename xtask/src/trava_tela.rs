//! `cargo xtask trava-tela -- COMANDO...` (F59.10): trava de tela no PC.
//!
//! Testes que abrem janela (E2E do desktop, `cargo xtask capturas`, celular) brigam pelo foco
//! e pela tela quando rodam juntos no mesmo PC. Quem vai abrir janela pega esta trava antes:
//! um arquivo criado de forma exclusiva na pasta temporária (ou em `ZYLOS_TRAVA_TELA`), com o
//! pid e o nome de quem está usando a tela. Quem chega depois escreve uma vez "esperando o
//! teste X" e espera; trava de processo que já morreu (órfã) é tomada. A trava sai quando o
//! dono termina, mesmo com erro.
//!
//! Ideia de rokartur/rscode (Apache-2.0, `port/tools/gui-lock.sh`), sem código copiado.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

/// Quem está com a tela.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
struct Dono {
    pid: u32,
    /// Quando o processo dono começou (segundos desde 1970): pid reaproveitado pelo sistema
    /// não se passa pelo dono.
    #[serde(default)]
    inicio: u64,
    nome: String,
    desde: String,
}

/// A trava em mãos; sai no `drop`.
#[derive(Debug)]
pub struct Trava {
    caminho: PathBuf,
}

impl Drop for Trava {
    fn drop(&mut self) {
        // Só apaga se ainda for nossa (alguém pode ter tomado como órfã por engano).
        let eu = (std::process::id(), inicio_do_processo(std::process::id()));
        if ler(&self.caminho).is_some_and(|d| (d.pid, d.inicio) == eu) {
            std::fs::remove_file(&self.caminho).ok();
        }
    }
}

/// Onde fica a trava: `ZYLOS_TRAVA_TELA`, senão `<temp>/zylos-trava-tela.json`.
pub fn caminho_padrao() -> PathBuf {
    std::env::var_os("ZYLOS_TRAVA_TELA")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("zylos-trava-tela.json"))
}

/// Pega a trava em `caminho` para `nome`, esperando até `espera_max`.
pub fn pegar(caminho: &Path, nome: &str, espera_max: Duration) -> Result<Trava> {
    let inicio = Instant::now();
    let mut avisou = false;
    loop {
        match criar(caminho, nome) {
            Ok(t) => return Ok(t),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => {
                return Err(e).with_context(|| format!("criar a trava {}", caminho.display()))
            }
        }
        match ler(caminho) {
            Some(d) if vivo(&d) => {
                if !avisou {
                    println!(
                        "trava de tela: esperando o teste \"{}\" (pid {}, desde {}) liberar a tela",
                        d.nome, d.pid, d.desde
                    );
                    avisou = true;
                }
            }
            outro => {
                // Dono morto ou arquivo ilegível: trava órfã, toma.
                let quem = outro
                    .map(|d| format!("\"{}\" (pid {})", d.nome, d.pid))
                    .unwrap_or_else(|| "ilegível".into());
                println!("trava de tela: trava órfã {quem} tomada");
                std::fs::remove_file(caminho).ok();
                continue;
            }
        }
        if inicio.elapsed() >= espera_max {
            bail!(
                "trava de tela: esperei {} s e a tela não foi liberada",
                espera_max.as_secs()
            );
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// Escreve o dono num arquivo temporário e liga com `hard_link`, que falha se a trava já
/// existe: ninguém nunca vê a trava vazia ou pela metade (e tomaria como órfã).
fn criar(caminho: &Path, nome: &str) -> std::io::Result<Trava> {
    let pai = caminho.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(pai)?;
    let pid = std::process::id();
    let dono = Dono {
        pid,
        inicio: inicio_do_processo(pid),
        nome: nome.to_string(),
        desde: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
    };
    let temporario = pai.join(format!(
        ".{}.{pid}.tmp",
        caminho.file_name().unwrap_or_default().to_string_lossy()
    ));
    let mut f = std::fs::File::create(&temporario)?;
    f.write_all(serde_json::to_string(&dono)?.as_bytes())?;
    drop(f);
    let ligou = std::fs::hard_link(&temporario, caminho);
    std::fs::remove_file(&temporario).ok();
    ligou?;
    Ok(Trava {
        caminho: caminho.to_path_buf(),
    })
}

fn ler(caminho: &Path) -> Option<Dono> {
    serde_json::from_str(&std::fs::read_to_string(caminho).ok()?).ok()
}

/// O dono ainda está rodando: o pid existe e começou na mesma hora que ele.
fn vivo(d: &Dono) -> bool {
    match inicio(d.pid) {
        Some(i) => d.inicio == 0 || i == d.inicio,
        None => false,
    }
}

fn inicio_do_processo(pid: u32) -> u64 {
    inicio(pid).unwrap_or(0)
}

fn inicio(pid: u32) -> Option<u64> {
    use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
    let mut sys = System::new();
    let pid = Pid::from_u32(pid);
    sys.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing(),
    );
    sys.process(pid).map(|p| p.start_time())
}

/// `cargo xtask trava-tela [--nome X] [--espera SEGUNDOS] -- COMANDO ARGS...`
pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let nome = crate::opcao(&mut args, "--nome")?;
    let espera: u64 = crate::opcao(&mut args, "--espera")?
        .map(|s| s.parse())
        .transpose()
        .context("--espera SEGUNDOS")?
        .unwrap_or(3600);
    let Some(i) = args.iter().position(|a| a == "--") else {
        bail!("uso: cargo xtask trava-tela [--nome X] [--espera S] -- COMANDO ARGS...");
    };
    let comando: Vec<String> = args.split_off(i + 1);
    let Some((programa, resto)) = comando.split_first() else {
        bail!("faltou o comando depois de --");
    };
    let nome = nome.unwrap_or_else(|| comando.join(" "));
    let _trava = pegar(&caminho_padrao(), &nome, Duration::from_secs(espera))?;
    let status = std::process::Command::new(programa)
        .args(resto)
        .status()
        .with_context(|| format!("rodar {programa}"))?;
    if !status.success() {
        bail!("{nome}: saiu com {status}");
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn dois_testes_de_tela_rodam_um_depois_do_outro() {
        let dir = tempfile::tempdir().unwrap();
        let caminho = dir.path().join("trava.json");
        let primeira = pegar(&caminho, "desktop e2e", Duration::from_secs(1)).unwrap();
        let c2 = caminho.clone();
        let segundo = std::thread::spawn(move || {
            let t0 = Instant::now();
            let _t = pegar(&c2, "capturas", Duration::from_secs(10)).unwrap();
            t0.elapsed()
        });
        std::thread::sleep(Duration::from_millis(1200));
        drop(primeira);
        let esperou = segundo.join().unwrap();
        assert!(esperou >= Duration::from_millis(1000), "{esperou:?}");
        assert!(esperou < Duration::from_secs(5), "{esperou:?}");
        assert!(!caminho.exists(), "a trava sai quando o dono termina");
    }

    #[test]
    fn espera_tem_limite() {
        let dir = tempfile::tempdir().unwrap();
        let caminho = dir.path().join("trava.json");
        let _t = pegar(&caminho, "a", Duration::from_secs(1)).unwrap();
        let erro = pegar(&caminho, "b", Duration::from_millis(600)).unwrap_err();
        assert!(erro.to_string().contains("não foi liberada"), "{erro}");
    }

    #[test]
    fn trava_orfa_e_tomada() {
        let dir = tempfile::tempdir().unwrap();
        let caminho = dir.path().join("trava.json");
        // Um pid que não existe (acima do máximo de qualquer sistema comum).
        let morto = Dono {
            pid: u32::MAX - 7,
            inicio: 1,
            nome: "teste que caiu".into(),
            desde: "ontem".into(),
        };
        std::fs::write(&caminho, serde_json::to_string(&morto).unwrap()).unwrap();
        let t = pegar(&caminho, "novo", Duration::from_secs(2)).unwrap();
        assert_eq!(ler(&caminho).unwrap().nome, "novo");
        drop(t);
        std::fs::write(&caminho, "lixo").unwrap();
        drop(pegar(&caminho, "outro", Duration::from_secs(2)).unwrap());
        // Pid vivo (este processo) mas de outra hora: o sistema reaproveitou o pid.
        let reaproveitado = Dono {
            pid: std::process::id(),
            inicio: 1,
            nome: "antigo".into(),
            desde: "ontem".into(),
        };
        std::fs::write(&caminho, serde_json::to_string(&reaproveitado).unwrap()).unwrap();
        pegar(&caminho, "novo", Duration::from_secs(2)).unwrap();
    }
}
