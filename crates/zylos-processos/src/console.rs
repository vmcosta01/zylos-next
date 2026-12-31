//! Um console invisível para o serviço que nasceu sem nenhum (defeito 133).
//!
//! No Windows, o filho herda o console do pai. Um processo sem console (ligado por
//! `DETACHED_PROCESS`, por um programa de janela ou pelo WMI) não tem o que passar: cada `git` ou
//! `cmd` que ele abre ganha um console novo, com `conhost.exe` e `OpenConsole.exe` que podem
//! ficar para trás. Com um console invisível só dele, tudo o que o serviço abre, e o que esses
//! programas abrem, usa o mesmo.

// Chamadas ao console do Windows: cada `unsafe` diz por que é seguro.
#![allow(unsafe_code, reason = "chamadas ao console do Windows")]

/// Garante que este processo tem console, sem janela. Chame na partida do serviço, antes de abrir
/// outros programas. Devolve se foi preciso criar; fora do Windows não há o que fazer.
pub fn garantir_invisivel() -> std::io::Result<bool> {
    #[cfg(windows)]
    return windows::garantir();
    #[cfg(not(windows))]
    Ok(false)
}

#[cfg(windows)]
mod windows {
    use std::io;
    use std::os::windows::process::CommandExt;
    use std::process::{Child, Command, Stdio};
    use std::time::Duration;

    use windows_sys::Win32::System::Console::{
        AttachConsole, GetConsoleCP, GetStdHandle, SetStdHandle, STD_ERROR_HANDLE,
        STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
    };
    use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

    pub(super) fn tem_console() -> bool {
        // SAFETY: sem parâmetros; devolve 0 quando o processo não tem console.
        unsafe { GetConsoleCP() != 0 }
    }

    /// Um `cmd` parado, à espera de uma linha na entrada, que não chega.
    pub(super) fn cmd_parado(sinais: u32) -> io::Result<Child> {
        let raiz = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
        Command::new(std::path::Path::new(&raiz).join(r"System32\cmd.exe"))
            .args(["/d", "/c", "set /p x="])
            .env_clear()
            .env("SystemRoot", &raiz)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(sinais)
            .spawn()
    }

    /// `AllocConsole` abriria uma janela, e a versão sem janela só existe no Windows 11 24H2.
    /// Aqui um `cmd` nasce com um console sem janela, este processo entra nele e o `cmd` sai: o
    /// console vive enquanto alguém estiver nele.
    pub(super) fn garantir() -> io::Result<bool> {
        if tem_console() {
            return Ok(false);
        }
        let saidas = [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE];
        // SAFETY: só lê os três identificadores padrão deste processo.
        let antes = saidas.map(|s| unsafe { GetStdHandle(s) });
        let mut dono = cmd_parado(CREATE_NO_WINDOW)?;
        // O console do `cmd` leva um instante para existir.
        let mut entrou = Err(io::Error::other("o console não apareceu"));
        for _ in 0..100 {
            // SAFETY: recebe só o número de um processo filho que ainda não foi recolhido.
            if unsafe { AttachConsole(dono.id()) } != 0 {
                entrou = Ok(true);
                break;
            }
            entrou = Err(io::Error::last_os_error());
            std::thread::sleep(Duration::from_millis(20));
        }
        // Entrar no console pode trocar a entrada e a saída; o log já aberto continua onde estava.
        for (s, h) in saidas.into_iter().zip(antes) {
            // SAFETY: devolve os identificadores lidos acima, que são deste processo.
            unsafe { SetStdHandle(s, h) };
        }
        let _ = dono.kill();
        let _ = dono.wait();
        entrou
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::os::windows::process::CommandExt;
    use windows_sys::Win32::System::Console::GetConsoleProcessList;
    use windows_sys::Win32::System::Threading::DETACHED_PROCESS;

    const MARCA: &str = "ZYLOS_TESTE_SEM_CONSOLE";

    fn no_mesmo_console(pid: u32) -> bool {
        let mut lista = [0u32; 64];
        // SAFETY: a lista vive na pilha e o tamanho informado é o dela.
        let n = unsafe { GetConsoleProcessList(lista.as_mut_ptr(), lista.len() as u32) };
        lista.iter().take(n as usize).any(|p| *p == pid)
    }

    /// Roda de novo este teste num processo sem console, como o serviço ligado à parte.
    #[test]
    fn servico_sem_console_ganha_um_e_o_filho_usa_o_mesmo() {
        if std::env::var_os(MARCA).is_none() {
            let s = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "console::tests::servico_sem_console_ganha_um_e_o_filho_usa_o_mesmo",
                ])
                .env(MARCA, "1")
                .creation_flags(DETACHED_PROCESS)
                .output()
                .unwrap();
            let saida = String::from_utf8_lossy(&s.stdout);
            assert!(s.status.success(), "{saida}");
            assert!(saida.contains("1 passed"), "{saida}");
            return;
        }
        assert!(!windows::tem_console());
        assert!(garantir_invisivel().unwrap());
        assert!(windows::tem_console());
        assert!(
            !garantir_invisivel().unwrap(),
            "o segundo pedido não cria outro"
        );
        // Um programa aberto sem marca nenhuma, como o `git` do gateway.
        let mut filho = windows::cmd_parado(0).unwrap();
        let junto = (0..100).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(20));
            no_mesmo_console(filho.id())
        });
        let _ = filho.kill();
        let _ = filho.wait();
        assert!(junto, "o filho abriu outro console");
    }
}
