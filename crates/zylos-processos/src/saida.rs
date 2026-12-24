//! A saída deste processo não passa para um filho que vai viver mais que ele (defeito 150).
//!
//! No Windows, um filho herda todo identificador marcado como herdável, mesmo com a saída dele
//! desviada para um arquivo. Quando outro programa lê a saída da CLI por um cano, o serviço que
//! ela liga ficava com uma ponta desse cano, e a leitura só acabava com o serviço.

// Chamadas ao Windows: cada `unsafe` diz por que é seguro.
#![allow(unsafe_code, reason = "chamadas aos identificadores do Windows")]

/// Tira a marca de herdável da entrada, da saída e do erro deste processo. Eles continuam
/// funcionando aqui, e um filho aberto depois com `Stdio::inherit` ainda recebe uma cópia. Fora do
/// Windows não há o que fazer: o filho com a saída desviada não fica com a do pai.
pub fn nao_passar_adiante() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{
            SetHandleInformation, HANDLE_FLAG_INHERIT, INVALID_HANDLE_VALUE,
        };
        use windows_sys::Win32::System::Console::{
            GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
        };

        for qual in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
            // SAFETY: só lê um identificador padrão deste processo.
            let h = unsafe { GetStdHandle(qual) };
            if h.is_null() || h == INVALID_HANDLE_VALUE {
                continue;
            }
            // SAFETY: `h` é deste processo e a chamada só muda uma marca dele.
            if unsafe { SetHandleInformation(h, HANDLE_FLAG_INHERIT, 0) } == 0 {
                tracing::warn!(erro = %std::io::Error::last_os_error(), "a saída ainda pode passar ao filho");
            }
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

    const MARCA: &str = "ZYLOS_TESTE_SAIDA";

    /// Roda de novo este teste como a CLI: com a saída num cano, abre um programa que dura 40 s e
    /// acaba. Quem lê o cano não pode esperar o programa.
    #[test]
    #[allow(
        clippy::zombie_processes,
        reason = "o teste é sobre um filho que vive mais"
    )]
    fn quem_le_a_saida_nao_espera_o_servico() {
        if std::env::var_os(MARCA).is_some() {
            super::nao_passar_adiante();
            let raiz = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
            Command::new(std::path::Path::new(&raiz).join(r"System32\ping.exe"))
                .args(["-n", "41", "127.0.0.1"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .unwrap();
            return;
        }
        let inicio = Instant::now();
        let s = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "saida::tests::quem_le_a_saida_nao_espera_o_servico",
            ])
            .env(MARCA, "1")
            .output()
            .unwrap();
        let saida = String::from_utf8_lossy(&s.stdout);
        assert!(s.status.success(), "{saida}");
        assert!(saida.contains("1 passed"), "{saida}");
        assert!(
            inicio.elapsed() < Duration::from_secs(25),
            "{:?}",
            inicio.elapsed()
        );
    }
}
