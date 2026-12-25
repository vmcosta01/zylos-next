//! F76.7: um servidor MCP por stdio só é aceito se for exatamente o processo que o zylos
//! lançou. O zylos passa `ZYLOS_LANCAMENTO=<id>` ao filho; o servidor que conhece o
//! protocolo devolve o id em `_meta["zylos/lancamento"]` no `initialize`. Sem marcador, o
//! servidor só é aceito quando a configuração não exige identidade (servidores de
//! terceiros não conhecem o protocolo).

use std::io::Read;
use std::path::{Path, PathBuf};

/// Variável de ambiente que carrega o id do lançamento.
pub const VAR_LANCAMENTO: &str = "ZYLOS_LANCAMENTO";

/// Id de um lançamento: 32 hex sorteados.
pub fn novo_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

/// Resultado da conferência do processo lançado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Identidade {
    /// O pid é o programa esperado.
    Confere,
    /// O pid é outro programa (só o nome do arquivo, sem o caminho).
    Diferente(String),
    /// Não deu para saber: pid sumiu, comando sem caminho, script (quem roda é o
    /// interpretador) ou plataforma sem leitura.
    NaoSei,
}

/// Confere se `pid` está rodando o arquivo `esperado`.
pub fn conferir_processo(pid: u32, esperado: &Path) -> Identidade {
    let Ok(esperado) = std::fs::canonicalize(esperado) else {
        return Identidade::NaoSei;
    };
    if e_script(&esperado) {
        return Identidade::NaoSei;
    }
    // Canonizar os dois lados iguala atalhos e, no Windows, o prefixo `\\?\`.
    let Some(achado) = executavel(pid).and_then(|p| std::fs::canonicalize(p).ok()) else {
        return Identidade::NaoSei;
    };
    if achado == esperado {
        Identidade::Confere
    } else {
        let nome = achado.file_name().unwrap_or_default();
        Identidade::Diferente(nome.to_string_lossy().into_owned())
    }
}

/// Script (`#!`, `.cmd`, `.bat`): o processo é o interpretador, não o arquivo.
fn e_script(p: &Path) -> bool {
    let mut inicio = [0u8; 2];
    let shebang = std::fs::File::open(p)
        .and_then(|mut f| f.read_exact(&mut inicio))
        .is_ok_and(|()| &inicio == b"#!");
    shebang
        || p.extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("cmd") || x.eq_ignore_ascii_case("bat"))
}

#[cfg(target_os = "linux")]
fn executavel(pid: u32) -> Option<PathBuf> {
    std::fs::read_link(format!("/proc/{pid}/exe")).ok()
}

#[cfg(windows)]
fn executavel(pid: u32) -> Option<PathBuf> {
    use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
    let pid = Pid::from_u32(pid);
    let mut s = System::new();
    s.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::Always),
    );
    s.process(pid)?.exe().map(Path::to_path_buf)
}

#[cfg(not(any(target_os = "linux", windows)))]
fn executavel(_pid: u32) -> Option<PathBuf> {
    None
}

/// Confere o marcador do `initialize`: `marcador` é o devolvido, `esperado` o id do
/// lançamento e `exigir` vem de `exigir_identidade`. O erro é o motivo da recusa.
pub fn conferir_marcador(
    marcador: Option<&str>,
    esperado: &str,
    exigir: bool,
) -> Result<(), &'static str> {
    match marcador {
        Some(m) if m == esperado => Ok(()),
        Some(_) => Err("o marcador de lançamento devolvido é de outro processo"),
        None if exigir => Err(
            "o servidor não devolveu o marcador de lançamento e a configuração exige identidade",
        ),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_tem_32_hex_e_nao_repete() {
        let id = novo_id();
        assert_eq!(id.len(), 32);
        assert!(id.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_ne!(id, novo_id());
    }

    #[test]
    fn marcador() {
        assert!(conferir_marcador(Some("abc"), "abc", true).is_ok());
        assert!(conferir_marcador(None, "abc", false).is_ok());
        // Marcador errado recusa mesmo sem exigir identidade.
        assert!(conferir_marcador(Some("outro"), "abc", false).is_err());
        assert!(conferir_marcador(None, "abc", true).is_err());
    }

    #[cfg(any(target_os = "linux", windows))]
    #[test]
    fn confere_o_proprio_processo() {
        let (pid, exe) = (std::process::id(), std::env::current_exe().unwrap());
        assert_eq!(conferir_processo(pid, &exe), Identidade::Confere);
        let d = tempfile::tempdir().unwrap();
        let outro = d.path().join("outro.exe");
        std::fs::write(&outro, b"MZ").unwrap();
        assert_eq!(
            conferir_processo(pid, &outro),
            Identidade::Diferente(exe.file_name().unwrap().to_string_lossy().into_owned())
        );
        // Script: quem roda é o interpretador, então não dá para dizer que é outro.
        std::fs::write(&outro, b"#!/bin/sh\n").unwrap();
        assert_eq!(conferir_processo(pid, &outro), Identidade::NaoSei);
        assert_eq!(conferir_processo(u32::MAX, &exe), Identidade::NaoSei);
    }
}
