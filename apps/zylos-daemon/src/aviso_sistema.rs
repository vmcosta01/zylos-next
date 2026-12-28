//! C17: aviso de prioridade alta na tela, mandado por um processo sem janela.
//!
//! No Windows o daemon é um serviço (sessão 0), onde janela e notificação não aparecem:
//! `WTSSendMessageW` abre uma caixa na sessão de quem está no computador, e ela fica lá até
//! a pessoa fechar. No Linux usa `notify-send`; no macOS, `osascript`. Nenhum texto passa
//! por shell.

#![cfg_attr(
    windows,
    allow(
        unsafe_code,
        reason = "WTSSendMessageW do Win32; cada bloco tem SAFETY"
    )
)]

/// Quanto esperar o programa de aviso antes de desistir dele.
#[cfg(any(target_os = "linux", target_os = "macos"))]
const PRAZO: std::time::Duration = std::time::Duration::from_secs(5);

/// Mostra o aviso para quem está usando o computador.
#[cfg(windows)]
pub fn mostrar(titulo: &str, texto: &str) -> Result<(), String> {
    use windows_sys::Win32::System::RemoteDesktop::{
        WTSGetActiveConsoleSessionId, WTSSendMessageW, WTS_CURRENT_SERVER_HANDLE,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MB_ICONWARNING, MB_OK, MB_SETFOREGROUND, MB_TOPMOST,
    };

    // SAFETY: não recebe nada e só devolve um número.
    let sessao = unsafe { WTSGetActiveConsoleSessionId() };
    // Sem ninguém no monitor vem u32::MAX; a 0 é a dos serviços, onde nada aparece.
    if sessao == u32::MAX || sessao == 0 {
        return Err("ninguém está usando o computador agora".into());
    }
    let titulo: Vec<u16> = titulo.encode_utf16().chain([0]).collect();
    let texto: Vec<u16> = texto.encode_utf16().chain([0]).collect();
    // O Windows quer o tamanho em bytes, sem contar o zero final.
    let bytes = |v: &[u16]| u32::try_from((v.len() - 1) * 2).unwrap_or(0);
    let mut resposta = 0;
    // SAFETY: os dois textos e `resposta` vivem até o fim da chamada, que não guarda os
    // ponteiros: com `bWait` falso ela volta na hora.
    let ok = unsafe {
        WTSSendMessageW(
            WTS_CURRENT_SERVER_HANDLE,
            sessao,
            titulo.as_ptr(),
            bytes(&titulo),
            texto.as_ptr(),
            bytes(&texto),
            MB_OK | MB_ICONWARNING | MB_SETFOREGROUND | MB_TOPMOST,
            0,
            &mut resposta,
            0,
        )
    };
    if ok == 0 {
        return Err(format!(
            "o Windows recusou o aviso: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(())
}

/// Mostra o aviso para quem está usando o computador.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn mostrar(titulo: &str, texto: &str) -> Result<(), String> {
    use std::process::{Command, Stdio};

    let (programa, args) = comando(titulo, texto);
    let mut filho = Command::new(programa)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("não consegui abrir {programa}: {e}"))?;
    let fim = std::time::Instant::now() + PRAZO;
    loop {
        match filho.try_wait() {
            Ok(Some(s)) if s.success() => return Ok(()),
            Ok(Some(s)) => return Err(format!("{programa} falhou ({s})")),
            Ok(None) if std::time::Instant::now() < fim => {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            Ok(None) => {
                let _ = filho.kill();
                let _ = filho.wait();
                return Err(format!("{programa} não terminou em {} s", PRAZO.as_secs()));
            }
            Err(e) => return Err(format!("não consegui acompanhar {programa}: {e}")),
        }
    }
}

/// Mostra o aviso para quem está usando o computador.
#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub fn mostrar(_titulo: &str, _texto: &str) -> Result<(), String> {
    Err("este sistema não tem aviso na tela".into())
}

#[cfg(target_os = "linux")]
fn comando(titulo: &str, texto: &str) -> (&'static str, Vec<String>) {
    (
        "notify-send",
        vec![
            "-u".to_string(),
            "critical".to_string(),
            "-a".to_string(),
            "Zylos".to_string(),
            "--".to_string(),
            titulo.to_string(),
            texto.to_string(),
        ],
    )
}

#[cfg(target_os = "macos")]
fn comando(titulo: &str, texto: &str) -> (&'static str, Vec<String>) {
    (
        "osascript",
        vec![
            "-e".to_string(),
            "on run argv".to_string(),
            "-e".to_string(),
            "display notification (item 2 of argv) with title (item 1 of argv)".to_string(),
            "-e".to_string(),
            "end run".to_string(),
            titulo.to_string(),
            texto.to_string(),
        ],
    )
}

#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
mod testes {
    use super::*;

    #[test]
    #[cfg(target_os = "linux")]
    fn comando_linux_separa_titulo_e_texto() {
        let (programa, argumentos) = comando("a \"b\" $(x) -c", "-texto $(y)");
        assert_eq!(programa, "notify-send");
        assert_eq!(
            argumentos,
            vec![
                "-u",
                "critical",
                "-a",
                "Zylos",
                "--",
                "a \"b\" $(x) -c",
                "-texto $(y)",
            ]
        );
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn comando_macos_separa_titulo_e_texto() {
        let (programa, argumentos) = comando("a \"b\" $(x) -c", "-texto $(y)");
        assert_eq!(programa, "osascript");
        assert_eq!(
            argumentos,
            vec![
                "-e",
                "on run argv",
                "-e",
                "display notification (item 2 of argv) with title (item 1 of argv)",
                "-e",
                "end run",
                "a \"b\" $(x) -c",
                "-texto $(y)",
            ]
        );
    }
}
