//! A área de transferência da pessoa (88.3): ler, escrever, limpar e notar mudança. Quem usa
//! é o copiar e o colar do agente, que devolvem no fim o texto que a pessoa tinha.

pub use sistema::{escrever, ler, limpar, numero};

/// O que a pessoa tem copiado não é texto: não dá para guardar e devolver.
const NAO_E_TEXTO: &str =
    "a pessoa tem uma imagem ou um arquivo copiado, que não dá para devolver depois";

#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "API Win32 da área de transferência por FFI; cada bloco tem SAFETY"
)]
mod sistema {
    use windows_sys::Win32::Foundation::GlobalFree;
    use windows_sys::Win32::System::DataExchange::{
        CloseClipboard, CountClipboardFormats, EmptyClipboard, GetClipboardData,
        GetClipboardSequenceNumber, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
    };
    use windows_sys::Win32::System::Memory::{
        GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE,
    };

    const CF_UNICODETEXT: u32 = 13;

    /// A área aberta; fecha ao sair, também com erro.
    struct Aberta;

    impl Aberta {
        /// Outro programa pode estar com ela aberta: tenta por 300 ms.
        fn abrir() -> Result<Self, String> {
            for _ in 0..10 {
                // SAFETY: sem janela dona (nulo) é aceito; o retorno só diz se abriu.
                if unsafe { OpenClipboard(std::ptr::null_mut()) } != 0 {
                    return Ok(Aberta);
                }
                std::thread::sleep(std::time::Duration::from_millis(30));
            }
            Err("outro programa está usando a área de transferência; tente de novo".into())
        }
    }

    impl Drop for Aberta {
        fn drop(&mut self) {
            // SAFETY: só existe depois de um OpenClipboard que deu certo nesta thread.
            unsafe { CloseClipboard() };
        }
    }

    pub fn ler() -> Result<Option<String>, String> {
        let _aberta = Aberta::abrir()?;
        // SAFETY: a área está aberta por esta thread.
        let h = unsafe { GetClipboardData(CF_UNICODETEXT) };
        if h.is_null() {
            // SAFETY: só conta os formatos presentes.
            return if unsafe { CountClipboardFormats() } == 0 {
                Ok(None)
            } else {
                Err(super::NAO_E_TEXTO.into())
            };
        }
        // SAFETY: `h` é um bloco global da área aberta. A leitura não passa do tamanho dele,
        // mesmo se o outro programa esqueceu o zero do fim.
        unsafe {
            let p = GlobalLock(h) as *const u16;
            if p.is_null() {
                return Err("não deu para ler a área de transferência".into());
            }
            let unidades = std::slice::from_raw_parts(p, GlobalSize(h) / 2);
            let fim = unidades
                .iter()
                .position(|u| *u == 0)
                .unwrap_or(unidades.len());
            let texto = String::from_utf16_lossy(&unidades[..fim]);
            GlobalUnlock(h);
            Ok(Some(texto))
        }
    }

    /// O formato que deixa o resto da área fora do histórico (Win+V), da nuvem e dos
    /// programas que guardam o que passa por ela (105.6). O Windows só olha se ele existe.
    fn fora_do_historico() -> u32 {
        let nome: Vec<u16> = "ExcludeClipboardContentFromMonitorProcessing\0"
            .encode_utf16()
            .collect();
        // SAFETY: o nome termina em zero e vive até a chamada acabar.
        unsafe { RegisterClipboardFormatW(nome.as_ptr()) }
    }

    /// Escreve o texto, sempre fora do histórico: nem o que o agente cola nem o que volta
    /// para a pessoa entra nele outra vez.
    pub fn escrever(texto: &str) -> Result<(), String> {
        let unidades: Vec<u16> = texto.encode_utf16().chain(std::iter::once(0)).collect();
        let _aberta = Aberta::abrir()?;
        // SAFETY: a área está aberta por esta thread.
        unsafe { EmptyClipboard() };
        // A marca vem antes: sem ela, o texto não entra na área.
        entregar(fora_do_historico(), &[0])?;
        entregar(CF_UNICODETEXT, &unidades)
    }

    /// Põe um formato na área já aberta e vazia.
    fn entregar(formato: u32, unidades: &[u16]) -> Result<(), String> {
        let falha = || "não deu para escrever na área de transferência".to_string();
        // SAFETY: o bloco tem o tamanho exato do que é copiado nele. Entregue ao sistema, é
        // dele; se a entrega falhar, é solto aqui.
        unsafe {
            let h = GlobalAlloc(GMEM_MOVEABLE, unidades.len() * 2);
            if h.is_null() {
                return Err(falha());
            }
            let p = GlobalLock(h) as *mut u16;
            if p.is_null() {
                GlobalFree(h);
                return Err(falha());
            }
            std::ptr::copy_nonoverlapping(unidades.as_ptr(), p, unidades.len());
            GlobalUnlock(h);
            if SetClipboardData(formato, h).is_null() {
                GlobalFree(h);
                return Err(falha());
            }
        }
        Ok(())
    }

    pub fn limpar() -> Result<(), String> {
        let _aberta = Aberta::abrir()?;
        // SAFETY: a área está aberta por esta thread.
        if unsafe { EmptyClipboard() } == 0 {
            return Err("não deu para limpar a área de transferência".into());
        }
        Ok(())
    }

    /// Muda a cada escrita, de qualquer programa.
    pub fn numero() -> u64 {
        // SAFETY: não recebe nada e só devolve um contador.
        u64::from(unsafe { GetClipboardSequenceNumber() })
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use windows_sys::Win32::System::DataExchange::IsClipboardFormatAvailable;

        #[test]
        fn o_texto_escrito_sai_marcado_para_ficar_fora_do_historico() {
            // Máquina de teste sem área de transferência (serviço) não tem o que provar.
            if escrever("texto do agente").is_err() {
                return;
            }
            assert_eq!(ler().unwrap().as_deref(), Some("texto do agente"));
            // SAFETY: só pergunta se o formato está na área.
            let marcado = unsafe { IsClipboardFormatAvailable(fora_do_historico()) };
            assert_ne!(marcado, 0);
            limpar().unwrap();
        }
    }
}

#[cfg(not(windows))]
mod sistema {
    use std::hash::{Hash, Hasher};
    use std::io::Write;
    use std::process::{Command, Stdio};

    type Programa = (&'static str, &'static [&'static str]);

    #[cfg(target_os = "macos")]
    const LEITORES: &[Programa] = &[("pbpaste", &[])];
    #[cfg(target_os = "macos")]
    const ESCRITORES: &[Programa] = &[("pbcopy", &[])];
    #[cfg(not(target_os = "macos"))]
    const LEITORES: &[Programa] = &[
        ("wl-paste", &["--no-newline", "--type", "text"]),
        ("xclip", &["-selection", "clipboard", "-o"]),
    ];
    #[cfg(not(target_os = "macos"))]
    const ESCRITORES: &[Programa] = &[
        ("wl-copy", &["--type", "text/plain"]),
        ("xclip", &["-selection", "clipboard", "-i"]),
    ];

    const SEM_PROGRAMA: &str = "não há programa de área de transferência neste sistema";

    pub fn ler() -> Result<Option<String>, String> {
        for (programa, args) in LEITORES {
            let Ok(s) = Command::new(programa).args(*args).output() else {
                continue;
            };
            // Área vazia sai com erro no wl-paste e no xclip.
            if !s.status.success() || s.stdout.is_empty() {
                return Ok(None);
            }
            return String::from_utf8(s.stdout)
                .map(Some)
                .map_err(|_| super::NAO_E_TEXTO.into());
        }
        Err(SEM_PROGRAMA.into())
    }

    pub fn escrever(texto: &str) -> Result<(), String> {
        for (programa, args) in ESCRITORES {
            let Ok(mut filho) = Command::new(programa)
                .args(*args)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            else {
                continue;
            };
            let escreveu = filho
                .stdin
                .take()
                .is_some_and(|mut e| e.write_all(texto.as_bytes()).is_ok());
            let saiu = filho.wait().is_ok_and(|s| s.success());
            return if escreveu && saiu {
                Ok(())
            } else {
                Err("não deu para escrever na área de transferência".into())
            };
        }
        Err(SEM_PROGRAMA.into())
    }

    pub fn limpar() -> Result<(), String> {
        escrever("")
    }

    /// Sem contador aqui: o hash do texto serve, porque a área é limpa antes de copiar.
    pub fn numero() -> u64 {
        let mut h = std::hash::DefaultHasher::new();
        ler().ok().flatten().hash(&mut h);
        h.finish()
    }
}
