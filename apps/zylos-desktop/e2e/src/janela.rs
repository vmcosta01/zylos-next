//! Fechar a janela principal como quem clica no X (`WM_CLOSE`) e ver se ela sumiu.
//!
//! Só no Windows, que é onde o E2E do app instalado roda (19.F2). O `close` do WebDriver não
//! serve: ele derruba a WebView em vez de pedir à janela para fechar.

// A API de janelas do Windows só existe como FFI; cada bloco diz por que é seguro.
#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "a API de janelas do Windows só existe por FFI; cada bloco tem SAFETY"
)]
mod imp {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumChildWindows, EnumWindows, GetForegroundWindow, GetWindowTextW,
        GetWindowThreadProcessId, IsWindowVisible, PostMessageW, SendMessageTimeoutW, ShowWindow,
        SMTO_ABORTIFHUNG, SW_MINIMIZE, WM_CLOSE, WM_GETTEXT,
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

    pub fn principal(pid: u32) -> Option<usize> {
        janelas(pid)
            .into_iter()
            .find(|(_, v)| *v)
            .map(|(h, _)| h as usize)
    }

    /// SAFETY: `h` é uma janela válida durante a chamada; o buffer é nosso e o tamanho
    /// passado é o dele.
    unsafe fn texto(h: HWND) -> String {
        let mut buf = [0u16; 512];
        let n = GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32);
        String::from_utf16_lossy(&buf[..n.max(0) as usize])
    }

    struct Textos {
        pids: Vec<u32>,
        achados: Vec<String>,
    }

    /// O texto de um controle de outro processo. O `GetWindowTextW` só lê o título de janelas
    /// de outros processos; o conteúdo de um campo (o texto do Bloco de Notas) só vem pelo
    /// `WM_GETTEXT`, mandado com prazo para um processo travado não prender o teste.
    ///
    /// SAFETY: `h` é uma janela válida durante a chamada; o buffer é nosso, vive até o fim e
    /// o tamanho passado é o dele.
    unsafe fn conteudo(h: HWND) -> String {
        let mut buf = vec![0u16; 8192];
        let mut copiados: usize = 0;
        let ok = SendMessageTimeoutW(
            h,
            WM_GETTEXT,
            buf.len(),
            buf.as_mut_ptr() as LPARAM,
            SMTO_ABORTIFHUNG,
            2000,
            &mut copiados,
        );
        if ok == 0 {
            return texto(h);
        }
        String::from_utf16_lossy(&buf[..copiados.min(buf.len())])
    }

    /// SAFETY: chamada só pelo `EnumChildWindows` de `cada`, com `l` apontando para o
    /// `Vec<String>` vivo durante a enumeração.
    unsafe extern "system" fn filho(h: HWND, l: LPARAM) -> BOOL {
        let v = &mut *(l as *mut Vec<String>);
        let t = conteudo(h);
        if !t.trim().is_empty() {
            v.push(t);
        }
        1
    }

    /// SAFETY: chamada só pelo `EnumWindows` de `textos`, com `l` apontando para `Textos`
    /// vivo durante a enumeração.
    unsafe extern "system" fn cada(h: HWND, l: LPARAM) -> BOOL {
        let b = &mut *(l as *mut Textos);
        let mut pid = 0u32;
        GetWindowThreadProcessId(h, &mut pid);
        if b.pids.contains(&pid) && IsWindowVisible(h) != 0 {
            let mut filhos: Vec<String> = Vec::new();
            EnumChildWindows(h, Some(filho), &mut filhos as *mut Vec<String> as LPARAM);
            b.achados
                .push(format!("[{pid}] \"{}\": {}", texto(h), filhos.join(" | ")));
        }
        1
    }

    pub fn textos(pids: &[u32]) -> Vec<String> {
        let mut b = Textos {
            pids: pids.to_vec(),
            achados: Vec::new(),
        };
        // SAFETY: `b` vive até o fim desta função e o `EnumWindows` só chama `cada` antes de voltar.
        unsafe { EnumWindows(Some(cada), &mut b as *mut Textos as LPARAM) };
        b.achados
    }

    struct PorTitulo {
        prefixo: String,
        achou: bool,
    }

    /// SAFETY: chamada só pelo `EnumWindows` de `com_titulo`, com `l` apontando para a
    /// `PorTitulo` viva durante a enumeração.
    unsafe extern "system" fn titulo(h: HWND, l: LPARAM) -> BOOL {
        let b = &mut *(l as *mut PorTitulo);
        if IsWindowVisible(h) != 0 && texto(h).starts_with(&b.prefixo) {
            b.achou = true;
            return 0;
        }
        1
    }

    pub fn com_titulo(prefixo: &str) -> bool {
        let mut b = PorTitulo {
            prefixo: prefixo.to_string(),
            achou: false,
        };
        // SAFETY: `b` vive até o fim desta função e o `EnumWindows` só chama `titulo` antes de voltar.
        unsafe { EnumWindows(Some(titulo), &mut b as *mut PorTitulo as LPARAM) };
        b.achou
    }

    struct Tirar {
        prefixo: String,
        achadas: Vec<HWND>,
    }

    /// SAFETY: chamada só pelo `EnumWindows` de `tirar_da_frente`, com `l` apontando para a
    /// `Tirar` viva durante a enumeração.
    unsafe extern "system" fn tirar(h: HWND, l: LPARAM) -> BOOL {
        let b = &mut *(l as *mut Tirar);
        if IsWindowVisible(h) != 0 && texto(h).starts_with(&b.prefixo) {
            b.achadas.push(h);
        }
        1
    }

    pub fn tirar_da_frente(prefixo: &str) -> Vec<u32> {
        let mut b = Tirar {
            prefixo: prefixo.to_string(),
            achadas: Vec::new(),
        };
        // SAFETY: `b` vive até o fim desta função e o `EnumWindows` só chama `tirar` antes de voltar.
        unsafe { EnumWindows(Some(tirar), &mut b as *mut Tirar as LPARAM) };
        let mut pids = Vec::new();
        for h in &b.achadas {
            let mut pid = 0u32;
            // SAFETY: as chamadas só pedem coisas à janela; uma que sumiu nesse meio-tempo
            // faz a chamada falhar, sem tocar memória nossa.
            unsafe {
                GetWindowThreadProcessId(*h, &mut pid);
                PostMessageW(*h, WM_CLOSE, 0, 0);
                ShowWindow(*h, SW_MINIMIZE);
            }
            if !pids.contains(&pid) {
                pids.push(pid);
            }
        }
        pids
    }

    pub fn clicar_no_app(pid: u32) -> bool {
        use windows_sys::Win32::Foundation::RECT;
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            SendInput, INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
            MOUSEINPUT,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowRect, SetCursorPos};
        let Some((h, _)) = janelas(pid).into_iter().find(|(_, v)| *v) else {
            return false;
        };
        let mut r = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        // SAFETY: `r` é nosso; um HWND que sumiu faz a chamada falhar.
        if unsafe { GetWindowRect(h, &mut r) } == 0 {
            return false;
        }
        // Um ponto da barra de título, longe dos botões de minimizar/fechar.
        let x = r.left + (r.right - r.left) / 3;
        let y = r.top + 12;
        let clique = |flags: u32| INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: 0,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        let entradas = [clique(MOUSEEVENTF_LEFTDOWN), clique(MOUSEEVENTF_LEFTUP)];
        // SAFETY: entradas nossas com o tamanho certo, como a API pede.
        unsafe {
            SetCursorPos(x, y);
            SendInput(
                entradas.len() as u32,
                entradas.as_ptr(),
                std::mem::size_of::<INPUT>() as i32,
            ) == entradas.len() as u32
        }
    }

    pub fn frente() -> Option<(usize, u32, String)> {
        // SAFETY: só pede o HWND da frente, o dono e o título; um HWND que sumiu faz as
        // chamadas falharem sem tocar memória nossa.
        unsafe {
            let h = GetForegroundWindow();
            if h.is_null() {
                return None;
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(h, &mut pid);
            Some((h as usize, pid, texto(h)))
        }
    }

    /// A janela de cima (a raiz, não o filho da WebView) no ponto da tela (x, y), com o dono
    /// e o título: diz se um soltar ali cai mesmo no app ou numa notificação por cima dele.
    pub fn no_ponto(x: i32, y: i32) -> Option<(usize, u32, String)> {
        use windows_sys::Win32::Foundation::POINT;
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetAncestor, WindowFromPoint, GA_ROOT};
        // SAFETY: só consulta a janela no ponto, a raiz dela, o dono e o título; um HWND que
        // sumiu faz as chamadas falharem sem tocar memória nossa.
        unsafe {
            let h = WindowFromPoint(POINT { x, y });
            if h.is_null() {
                return None;
            }
            let raiz = GetAncestor(h, GA_ROOT);
            let raiz = if raiz.is_null() { h } else { raiz };
            let mut pid = 0u32;
            GetWindowThreadProcessId(raiz, &mut pid);
            Some((raiz as usize, pid, texto(raiz)))
        }
    }

    pub fn fechar_janela(h: usize) {
        // SAFETY: mensagens para um HWND que pode ter sumido; aí a chamada só falha.
        unsafe {
            PostMessageW(h as HWND, WM_CLOSE, 0, 0);
            ShowWindow(h as HWND, SW_MINIMIZE);
        }
    }

    pub fn minimizar(h: usize) {
        // SAFETY: pedido para um HWND que pode ter sumido; aí a chamada só falha.
        unsafe { ShowWindow(h as HWND, SW_MINIMIZE) };
    }

    pub fn apertar_esc() -> anyhow::Result<()> {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_ESCAPE,
        };
        let tecla = |flags: u32| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_ESCAPE,
                    wScan: 0,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        let entradas = [tecla(0), tecla(KEYEVENTF_KEYUP)];
        // SAFETY: o vetor é nosso, vive durante a chamada, e o tamanho passado é o de `INPUT`.
        let n = unsafe {
            SendInput(
                entradas.len() as u32,
                entradas.as_ptr(),
                std::mem::size_of::<INPUT>() as i32,
            )
        };
        if n != entradas.len() as u32 {
            anyhow::bail!("SendInput entregou {n} de {} eventos", entradas.len());
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn fechar(_pid: u32) -> anyhow::Result<()> {
        anyhow::bail!("fechar a janela pelo X só está implementado no Windows")
    }

    pub fn principal(_pid: u32) -> Option<usize> {
        None
    }

    pub fn no_ponto(_x: i32, _y: i32) -> Option<(usize, u32, String)> {
        None
    }

    pub fn visivel(_pid: u32) -> Option<bool> {
        None
    }

    pub fn textos(_pids: &[u32]) -> Vec<String> {
        Vec::new()
    }

    pub fn com_titulo(_prefixo: &str) -> bool {
        false
    }

    pub fn tirar_da_frente(_prefixo: &str) -> Vec<u32> {
        Vec::new()
    }

    pub fn clicar_no_app(_pid: u32) -> bool {
        false
    }

    pub fn frente() -> Option<(usize, u32, String)> {
        None
    }

    pub fn fechar_janela(_h: usize) {}

    pub fn minimizar(_h: usize) {}

    pub fn apertar_esc() -> anyhow::Result<()> {
        anyhow::bail!("apertar Esc só está implementado no Windows")
    }
}

/// Pede à janela principal do processo para fechar (o X).
pub fn fechar(pid: u32) -> anyhow::Result<()> {
    imp::fechar(pid)
}

/// A janela "Zylos" visível do processo (HWND como número).
pub fn principal(pid: u32) -> Option<usize> {
    imp::principal(pid)
}

/// A janela principal está na tela? `None` quando não dá para saber (fora do Windows).
pub fn visivel(pid: u32) -> Option<bool> {
    imp::visivel(pid)
}

/// Título e textos das janelas visíveis dos processos (para ver uma caixa de diálogo
/// parada, como a de um instalador). Vazio fora do Windows.
pub fn textos(pids: &[u32]) -> Vec<String> {
    imp::textos(pids)
}

/// Há alguma janela visível, de qualquer processo, cujo título começa assim? Sempre `false`
/// fora do Windows.
pub fn com_titulo(prefixo: &str) -> bool {
    imp::com_titulo(prefixo)
}

/// Fecha (e, se não fechar, minimiza) as janelas visíveis de qualquer processo cujo título
/// começa assim; devolve os processos donos delas. Serve para tirar da frente avisos do próprio runner,
/// como o "Windows Security", que o Windows não deixa outro app passar na frente.
pub fn tirar_da_frente(prefixo: &str) -> Vec<u32> {
    imp::tirar_da_frente(prefixo)
}

/// Aperta e solta Esc como o teclado de verdade (`SendInput`), para o atalho global ver.
pub fn apertar_esc() -> anyhow::Result<()> {
    imp::apertar_esc()
}

/// Dá para fechar pelo X neste sistema?
pub const SUPORTADO: bool = cfg!(windows);

/// A janela que está na frente agora: HWND, processo dono e título. `None` fora do Windows.
pub fn frente() -> Option<(usize, u32, String)> {
    imp::frente()
}

/// Fecha (e minimiza) uma janela pelo HWND, mesmo invisível. Nada fora do Windows.
pub fn fechar_janela(h: usize) {
    imp::fechar_janela(h)
}

/// Minimiza a janela `h`, sem fechar o programa dela.
pub fn minimizar(h: usize) {
    imp::minimizar(h)
}

/// Clica na barra de título da janela principal do app, como quem acabou de usar o chat:
/// deixa o app na frente pelo próprio sistema. `false` fora do Windows ou sem janela.
pub fn clicar_no_app(pid: u32) -> bool {
    imp::clicar_no_app(pid)
}

/// A janela raiz no ponto (x, y) da tela: HWND, processo dono e título. `None` fora do Windows.
pub fn no_ponto(x: i32, y: i32) -> Option<(usize, u32, String)> {
    imp::no_ponto(x, y)
}
