//! O que o E2E faz como uma pessoa no Windows: arrastar um arquivo ou pasta para cima da
//! janela do app e soltar (19.B7), e escolher uma pasta no diálogo nativo (19.B8).
//!
//! Arrastar:
//!
//! É o mesmo caminho do Explorer: o objeto de dados do próprio shell para o item
//! (`IShellItem::BindToHandler(BHID_DataObject)`) e o `DoDragDrop` do OLE. Como no Explorer,
//! o arrasto começa com o botão apertado em cima de uma janela nossa (uma janelinha de
//! origem): só assim o OLE fica com a captura do mouse e recebe o movimento e o soltar do
//! botão quando o cursor passa para a janela do app. Outra linha leva o cursor até o alvo,
//! segura um pouco por cima dele e solta o botão; a fonte responde "soltar" quando o botão
//! sobe. Se nada disso chegar, a fonte desiste sozinha e a linha manda Esc.

#[cfg(windows)]
#[allow(
    unsafe_code,
    non_snake_case,
    reason = "a FFI de automação do Windows usa nomes CamelCase e unsafe"
)]
mod imp {
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use windows::core::{implement, w, BOOL, HRESULT, HSTRING};
    use windows::Win32::Foundation::{
        DRAGDROP_S_CANCEL, DRAGDROP_S_DROP, DRAGDROP_S_USEDEFAULTCURSORS, LRESULT, S_OK,
    };
    use windows::Win32::System::Com::IDataObject;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Ole::{
        DoDragDrop, IDropSource, IDropSource_Impl, OleInitialize, OleUninitialize, DROPEFFECT,
        DROPEFFECT_COPY, DROPEFFECT_NONE,
    };
    use windows::Win32::System::SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYBD_EVENT_FLAGS,
        KEYEVENTF_KEYUP, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE, MOUSEINPUT,
        MOUSE_EVENT_FLAGS, VK_ESCAPE,
    };
    use windows::Win32::UI::Shell::{BHID_DataObject, IShellItem, SHCreateItemFromParsingName};
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, PeekMessageW,
        RegisterClassW, SetCursorPos, SetForegroundWindow, TranslateMessage, MSG, PM_REMOVE,
        WM_LBUTTONDOWN, WNDCLASSW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
    };

    #[implement(IDropSource)]
    struct Fonte {
        /// Passou disto sem soltar: desiste (o arrasto nunca fica preso).
        desistir_em: Instant,
    }

    impl IDropSource_Impl for Fonte_Impl {
        fn QueryContinueDrag(&self, esc: BOOL, teclas: MODIFIERKEYS_FLAGS) -> HRESULT {
            if esc.as_bool() || Instant::now() >= self.desistir_em {
                DRAGDROP_S_CANCEL
            } else if (teclas.0 & MK_LBUTTON.0) == 0 {
                DRAGDROP_S_DROP
            } else {
                S_OK
            }
        }

        fn GiveFeedback(&self, _efeito: DROPEFFECT) -> HRESULT {
            DRAGDROP_S_USEDEFAULTCURSORS
        }
    }

    /// O shell só aceita `\\` como separador (a pasta temporária do runner vem com `/`).
    fn caminho_do_shell(p: &Path) -> String {
        p.display().to_string().replace('/', "\\")
    }

    fn mouse(dx: i32, flags: MOUSE_EVENT_FLAGS) {
        let i = INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx,
                    dy: 0,
                    mouseData: 0,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        // SAFETY: um INPUT nosso, do tamanho informado; o SendInput só lê.
        unsafe { SendInput(&[i], std::mem::size_of::<INPUT>() as i32) };
    }

    fn esc() {
        let tecla = |flags| INPUT {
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
        let i = [tecla(KEYBD_EVENT_FLAGS(0)), tecla(KEYEVENTF_KEYUP)];
        // SAFETY: idem.
        unsafe { SendInput(&i, std::mem::size_of::<INPUT>() as i32) };
    }

    /// A janelinha de origem viu o botão descer (o arrasto pode começar).
    static APERTOU: AtomicBool = AtomicBool::new(false);

    extern "system" fn proc_origem(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        if msg == WM_LBUTTONDOWN {
            APERTOU.store(true, Ordering::SeqCst);
        }
        // SAFETY: repassa a mensagem recebida, como manda o Windows.
        unsafe { DefWindowProcW(h, msg, w, l) }
    }

    /// Cria a janelinha de origem (48×48, por cima de tudo) com o canto em (x, y).
    unsafe fn janela_de_origem(x: i32, y: i32) -> anyhow::Result<HWND> {
        let modulo = GetModuleHandleW(None)?;
        let classe = w!("ZylosE2EOrigemDoArrasto");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc_origem),
            hInstance: modulo.into(),
            lpszClassName: classe,
            ..Default::default()
        };
        // Registrar duas vezes falha sem problema (a classe é a mesma).
        RegisterClassW(&wc);
        Ok(CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            classe,
            w!("origem do arrasto"),
            WS_POPUP | WS_VISIBLE,
            x,
            y,
            48,
            48,
            None,
            None,
            Some(modulo.into()),
            None,
        )?)
    }

    /// Atende as mensagens da linha até `fim` ou até `pronto()`.
    unsafe fn bombear(fim: Instant, pronto: impl Fn() -> bool) {
        let mut m = MSG::default();
        while Instant::now() < fim && !pronto() {
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn arrastar(caminho: &Path, x: i32, y: i32, segurar: Duration) -> anyhow::Result<bool> {
        // SAFETY: o OLE e a janelinha são criados e soltos nesta mesma linha (nova, só para
        // isto); os objetos COM são soltos antes do `OleUninitialize`.
        unsafe {
            OleInitialize(None)?;
            let r = (|| -> anyhow::Result<bool> {
                let item: IShellItem =
                    SHCreateItemFromParsingName(&HSTRING::from(caminho_do_shell(caminho)), None)?;
                let dados: IDataObject = item.BindToHandler(None, &BHID_DataObject)?;

                // A origem fica à esquerda do alvo (ou à direita, se não couber).
                let ox = if x > 300 { x - 260 } else { x + 260 };
                let oy = y - 24;
                let origem = janela_de_origem(ox, oy)?;
                let _ = SetForegroundWindow(origem);
                bombear(Instant::now() + Duration::from_millis(300), || false);
                APERTOU.store(false, Ordering::SeqCst);
                SetCursorPos(ox + 24, oy + 24)?;
                mouse(0, MOUSEEVENTF_LEFTDOWN);
                bombear(Instant::now() + Duration::from_secs(3), || {
                    APERTOU.load(Ordering::SeqCst)
                });
                if !APERTOU.load(Ordering::SeqCst) {
                    mouse(0, MOUSEEVENTF_LEFTUP);
                    let _ = DestroyWindow(origem);
                    anyhow::bail!("a janela de origem não recebeu o botão apertado");
                }

                let desistir_em = Instant::now() + segurar + Duration::from_secs(20);
                let fonte: IDropSource = Fonte { desistir_em }.into();
                let parar = Arc::new(AtomicBool::new(false));
                let p = parar.clone();
                // Leva o cursor até o alvo aos poucos, segura por cima dele mexendo um pouco
                // (o alvo só avança com movimento) e solta o botão. Se o OLE não terminar,
                // solta de novo e manda Esc até ele desistir.
                let mao = std::thread::spawn(move || {
                    // O arrasto do OLE precisa estar rodando antes do primeiro movimento.
                    std::thread::sleep(Duration::from_millis(200));
                    for passo in 1..=20 {
                        let px = ox + 24 + (x - ox - 24) * passo / 20;
                        let py = oy + 24 + (y - oy - 24) * passo / 20;
                        let _ = SetCursorPos(px, py);
                        mouse(1, MOUSEEVENTF_MOVE);
                        std::thread::sleep(Duration::from_millis(30));
                    }
                    let soltar_em = Instant::now() + segurar;
                    let mut lado = 1;
                    while Instant::now() < soltar_em && !p.load(Ordering::Relaxed) {
                        mouse(lado, MOUSEEVENTF_MOVE);
                        lado = -lado;
                        std::thread::sleep(Duration::from_millis(50));
                    }
                    mouse(0, MOUSEEVENTF_LEFTUP);
                    while !p.load(Ordering::Relaxed) {
                        std::thread::sleep(Duration::from_millis(200));
                        if Instant::now() >= desistir_em {
                            mouse(0, MOUSEEVENTF_LEFTUP);
                            esc();
                        } else {
                            mouse(lado, MOUSEEVENTF_MOVE);
                            lado = -lado;
                        }
                    }
                });
                let mut efeito = DROPEFFECT_NONE;
                let hr = DoDragDrop(&dados, &fonte, DROPEFFECT_COPY, &mut efeito);
                parar.store(true, Ordering::Relaxed);
                let _ = mao.join();
                let _ = DestroyWindow(origem);
                if hr != DRAGDROP_S_DROP {
                    anyhow::bail!("o arrasto não terminou em soltar ({hr:?})");
                }
                Ok(efeito != DROPEFFECT_NONE)
            })();
            OleUninitialize();
            r
        }
    }

    // ------------------------------------------------------------ janela e diálogo

    use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::HiDpi::{
        SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumChildWindows, EnumWindows, GetClassNameW, GetDlgCtrlID, GetDlgItem, GetWindowTextW,
        GetWindowThreadProcessId, IsWindow, IsWindowVisible, PostMessageW, SendMessageTimeoutW,
        BM_CLICK, SMTO_ABORTIFHUNG, WM_SETTEXT,
    };

    /// Coordenadas em pixels de verdade (a página dá CSS × `devicePixelRatio`).
    pub fn ciente_de_dpi() {
        // SAFETY: só muda o modo de DPI deste processo; falha se já estiver definido.
        let _ =
            unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    }

    /// Canto de cima à esquerda da área do cliente da janela, na tela.
    pub fn origem(h: usize) -> Option<(i32, i32)> {
        let mut p = POINT { x: 0, y: 0 };
        // SAFETY: `p` é nosso; um HWND que sumiu faz a chamada falhar.
        unsafe { ClientToScreen(HWND(h as *mut _), &mut p) }
            .as_bool()
            .then_some((p.x, p.y))
    }

    fn titulo(h: HWND) -> String {
        let mut buf = [0u16; 256];
        // SAFETY: buffer nosso; o tamanho vai junto na fatia.
        let n = unsafe { GetWindowTextW(h, &mut buf) };
        String::from_utf16_lossy(&buf[..n.max(0) as usize])
    }

    fn classe(h: HWND) -> String {
        let mut buf = [0u16; 128];
        // SAFETY: idem.
        let n = unsafe { GetClassNameW(h, &mut buf) };
        String::from_utf16_lossy(&buf[..n.max(0) as usize])
    }

    struct Achar {
        pid: u32,
        titulo: String,
        achada: Option<HWND>,
    }

    /// SAFETY: chamada só pelo `EnumWindows` de `dialogo`, com `l` apontando para um
    /// `Achar` vivo durante a enumeração.
    unsafe extern "system" fn ver_janela(h: HWND, l: LPARAM) -> BOOL {
        let a = &mut *(l.0 as *mut Achar);
        let mut pid = 0u32;
        GetWindowThreadProcessId(h, Some(&mut pid));
        if pid == a.pid && IsWindowVisible(h).as_bool() && titulo(h) == a.titulo {
            a.achada = Some(h);
            return BOOL(0);
        }
        BOOL(1)
    }

    fn dialogo(pid: u32, t: &str) -> Option<HWND> {
        let mut a = Achar {
            pid,
            titulo: t.to_string(),
            achada: None,
        };
        // SAFETY: `a` vive até o fim; o `EnumWindows` só chama `ver_janela` antes de voltar.
        let _ = unsafe { EnumWindows(Some(ver_janela), LPARAM(&mut a as *mut Achar as isize)) };
        a.achada
    }

    struct Filhas(Vec<HWND>);

    /// SAFETY: chamada só pelo `EnumChildWindows` de `filhas`, com `l` apontando para um
    /// `Filhas` vivo.
    unsafe extern "system" fn uma_filha(h: HWND, l: LPARAM) -> BOOL {
        (*(l.0 as *mut Filhas)).0.push(h);
        BOOL(1)
    }

    fn filhas(h: HWND) -> Vec<HWND> {
        let mut f = Filhas(Vec::new());
        // SAFETY: `f` vive até o fim; a enumeração termina antes de voltar.
        let _ = unsafe {
            EnumChildWindows(
                Some(h),
                Some(uma_filha),
                LPARAM(&mut f as *mut Filhas as isize),
            )
        };
        f.0
    }

    /// O campo "Pasta:" do diálogo (o `Edit` dentro do controle 1148, o do nome).
    fn campo_da_pasta(dlg: HWND) -> Option<HWND> {
        // SAFETY: só pergunta pelo controle; um HWND que sumiu faz a chamada falhar.
        let nome = unsafe { GetDlgItem(Some(dlg), 1148) }.ok();
        let dentro = nome.map(filhas).unwrap_or_default();
        dentro.into_iter().chain(filhas(dlg)).find(|h| {
            // SAFETY: só pergunta se a janela está visível.
            classe(*h) == "Edit" && unsafe { IsWindowVisible(*h) }.as_bool()
        })
    }

    fn escrever(h: HWND, texto: &str) -> bool {
        let w: Vec<u16> = texto.encode_utf16().chain([0]).collect();
        let mut r = 0usize;
        // SAFETY: o texto é nosso e termina em zero; o `WM_SETTEXT` é copiado para o outro
        // processo pelo sistema, e o prazo evita prender o teste num processo travado.
        let ok = unsafe {
            SendMessageTimeoutW(
                h,
                WM_SETTEXT,
                WPARAM(0),
                LPARAM(w.as_ptr() as isize),
                SMTO_ABORTIFHUNG,
                2000,
                Some(&mut r),
            )
        };
        ok.0 != 0 && r != 0
    }

    /// Espera o diálogo de pasta `titulo` do processo `pid`, escreve `caminho` no campo e
    /// aperta o botão de escolher até o diálogo fechar.
    pub fn escolher_no_dialogo(
        pid: u32,
        t: &str,
        caminho: &Path,
        tempo: Duration,
    ) -> anyhow::Result<()> {
        let fim = Instant::now() + tempo;
        let dlg = loop {
            if let Some(d) = dialogo(pid, t) {
                break d;
            }
            if Instant::now() >= fim {
                anyhow::bail!("o diálogo \"{t}\" não apareceu");
            }
            std::thread::sleep(Duration::from_millis(200));
        };
        // O diálogo aparece antes de montar os campos, e nada avisa quando ele termina.
        std::thread::sleep(Duration::from_millis(800));
        let campo = campo_da_pasta(dlg).ok_or_else(|| {
            let todas: Vec<String> = filhas(dlg)
                .into_iter()
                .map(|h| {
                    // SAFETY: só lê o id do controle.
                    let id = unsafe { GetDlgCtrlID(h) };
                    format!("{}#{id}", classe(h))
                })
                .collect();
            anyhow::anyhow!(
                "o diálogo não tem o campo da pasta; controles: {}",
                todas.join(", ")
            )
        })?;
        if !escrever(campo, &caminho_do_shell(caminho)) {
            anyhow::bail!("não deu para escrever o caminho no diálogo");
        }
        // O primeiro "Selecionar pasta" pode só entrar na pasta escrita; o seguinte escolhe.
        for _ in 0..6 {
            // SAFETY: só pede o controle IDOK e enfileira o clique; se o diálogo fechou no
            // meio, as chamadas falham sem tocar memória nossa.
            unsafe {
                if !IsWindow(Some(dlg)).as_bool() {
                    return Ok(());
                }
                if let Ok(ok) = GetDlgItem(Some(dlg), 1) {
                    let _ = PostMessageW(Some(ok), BM_CLICK, WPARAM(0), LPARAM(0));
                }
            }
            std::thread::sleep(Duration::from_millis(1000));
        }
        // SAFETY: só pergunta se a janela existe.
        if unsafe { IsWindow(Some(dlg)) }.as_bool() {
            anyhow::bail!("o diálogo continuou aberto depois de escolher a pasta");
        }
        Ok(())
    }

    pub fn soltar(caminho: &Path, x: i32, y: i32, segurar: Duration) -> anyhow::Result<bool> {
        let c = caminho.to_path_buf();
        std::thread::spawn(move || arrastar(&c, x, y, segurar))
            .join()
            .map_err(|_| anyhow::anyhow!("a linha do arrasto caiu"))?
    }
}

/// Arrasta `caminho` (arquivo ou pasta) e solta no ponto (x, y) da tela, depois de segurar o
/// arrasto por `segurar`. `Ok(true)` = o alvo aceitou (copiar).
#[cfg(windows)]
pub fn soltar(
    caminho: &std::path::Path,
    x: i32,
    y: i32,
    segurar: std::time::Duration,
) -> anyhow::Result<bool> {
    imp::soltar(caminho, x, y, segurar)
}

/// Coordenadas da tela em pixels de verdade (chamar antes de medir).
#[cfg(windows)]
pub fn ciente_de_dpi() {
    imp::ciente_de_dpi();
}

/// Canto da área do cliente da janela `h` (a página do app começa ali).
#[cfg(windows)]
pub fn origem(h: usize) -> Option<(i32, i32)> {
    imp::origem(h)
}

/// Escolhe `caminho` no diálogo nativo de pasta `titulo` aberto pelo processo `pid`.
#[cfg(windows)]
pub fn escolher_no_dialogo(
    pid: u32,
    titulo: &str,
    caminho: &std::path::Path,
    tempo: std::time::Duration,
) -> anyhow::Result<()> {
    imp::escolher_no_dialogo(pid, titulo, caminho, tempo)
}

#[cfg(not(windows))]
pub fn soltar(
    _caminho: &std::path::Path,
    _x: i32,
    _y: i32,
    _segurar: std::time::Duration,
) -> anyhow::Result<bool> {
    anyhow::bail!("arrastar de verdade só no Windows")
}

#[cfg(not(windows))]
pub fn ciente_de_dpi() {}

#[cfg(not(windows))]
pub fn origem(_h: usize) -> Option<(i32, i32)> {
    None
}

#[cfg(not(windows))]
pub fn escolher_no_dialogo(
    _pid: u32,
    _titulo: &str,
    _caminho: &std::path::Path,
    _tempo: std::time::Duration,
) -> anyhow::Result<()> {
    anyhow::bail!("diálogo nativo só no Windows")
}
