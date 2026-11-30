//! Fechar a janela principal como quem clica no X (`WM_CLOSE`) e ver se ela sumiu.
//!
//! Só no Windows, que é onde o E2E do app instalado roda (19.F2). O `close` do WebDriver não
//! serve: ele derruba a WebView em vez de pedir à janela para fechar.

// A API de janelas do Windows só existe como FFI; cada bloco diz por que é seguro.
#[cfg(windows)]
#[allow(unsafe_code)]
mod imp {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, PostMessageW,
        WM_CLOSE,
    };

    struct Busca {
        pid: u32,
        achadas: Vec<(HWND, bool)>,
    }

    /// SAFETY: só é chamada pelo `EnumWindows` de `janelas`, que passa em `l` o ponteiro para
    /// uma `Busca` viva durante toda a enumeração; `h` é uma janela válida naquele momento.
    unsafe extern "system" fn uma(h: HWND, l: LPARAM) -> BOOL {
        let b = &mut *(l as *mut Busca);
        let mut pid = 0u32;
        GetWindowThreadProcessId(h, &mut pid);
        if pid == b.pid {
            let mut buf = [0u16; 128];
            let n = GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32);
            if String::from_utf16_lossy(&buf[..n.max(0) as usize]) == "Zylos" {
                b.achadas.push((h, IsWindowVisible(h) != 0));
            }
        }
        1
    }

    fn janelas(pid: u32) -> Vec<(HWND, bool)> {
        let mut b = Busca {
            pid,
            achadas: Vec::new(),
        };
        // SAFETY: `b` vive até o fim desta função e o `EnumWindows` só chama `uma` antes de voltar.
        unsafe { EnumWindows(Some(uma), &mut b as *mut Busca as LPARAM) };
        b.achadas
    }

    pub fn fechar(pid: u32) -> anyhow::Result<()> {
        let l = janelas(pid);
        let Some((h, _)) = l.iter().find(|(_, v)| *v) else {
            anyhow::bail!("nenhuma janela \"Zylos\" visível do processo {pid}");
        };
        // SAFETY: `PostMessageW` só enfileira a mensagem; uma janela que sumiu nesse meio-tempo
        // faz a chamada falhar, sem tocar memória nossa.
        unsafe { PostMessageW(*h, WM_CLOSE, 0, 0) };
        Ok(())
    }

    pub fn visivel(pid: u32) -> Option<bool> {
        let l = janelas(pid);
        (!l.is_empty()).then(|| l.iter().any(|(_, v)| *v))
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn fechar(_pid: u32) -> anyhow::Result<()> {
        anyhow::bail!("fechar a janela pelo X só está implementado no Windows")
    }

    pub fn visivel(_pid: u32) -> Option<bool> {
        None
    }
}

/// Pede à janela principal do processo para fechar (o X).
pub fn fechar(pid: u32) -> anyhow::Result<()> {
    imp::fechar(pid)
}

/// A janela principal está na tela? `None` quando não dá para saber (fora do Windows).
pub fn visivel(pid: u32) -> Option<bool> {
    imp::visivel(pid)
}

/// Dá para fechar pelo X neste sistema?
pub const SUPORTADO: bool = cfg!(windows);
