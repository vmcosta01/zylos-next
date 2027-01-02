//! Uma segunda área de trabalho do Windows, que a pessoa não vê (111.1).

use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use image::RgbaImage;
use windows::core::{BOOL, PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GdiFlush, SelectObject,
    BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS,
};
use windows::Win32::Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
    SetInformationJobObject, TerminateJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};
use windows::Win32::System::StationsAndDesktops::{
    CloseDesktop, CreateDesktopW, EnumDesktopWindows, SetThreadDesktop, DESKTOP_CONTROL_FLAGS,
    HDESK,
};
use windows::Win32::System::Threading::{
    CreateProcessW, ResumeThread, TerminateProcess, CREATE_SUSPENDED, PROCESS_INFORMATION,
    STARTUPINFOW,
};
use windows::Win32::UI::HiDpi::{
    SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetWindowRect, GetWindowTextW, IsIconic, IsWindowVisible, PostMessageW,
    SendMessageTimeoutW, SMTO_ABORTIFHUNG, WM_CLOSE, WM_NULL,
};

const GENERIC_ALL: u32 = 0x1000_0000;
const PW_RENDERFULLCONTENT: PRINT_WINDOW_FLAGS = PRINT_WINDOW_FLAGS(2);

type Pedido = Box<dyn FnOnce() + Send>;

pub struct SegundaTela {
    nome: String,
    hdesk: isize,
    job: isize,
    pedidos: Option<Sender<Pedido>>,
    dona: Option<JoinHandle<()>>,
}

#[derive(Debug, Clone)]
pub struct JanelaDaTela {
    pub id: isize,
    pub titulo: String,
    pub classe: String,
    pub largura: i32,
    pub altura: i32,
}

pub fn hwnd(id: isize) -> HWND {
    HWND(id as *mut c_void)
}

fn largo(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain([0]).collect()
}

impl SegundaTela {
    /// Cria a área, sem trocar a que a pessoa vê.
    pub fn criar() -> Result<Self, String> {
        static CONTADOR: AtomicU32 = AtomicU32::new(0);
        let n = CONTADOR.fetch_add(1, Ordering::Relaxed);
        let nome = format!("zylos-{}-{n}", std::process::id());
        let nome_w = largo(&nome);
        // SAFETY: `nome_w` termina em zero e vive durante a chamada.
        let hdesk = unsafe {
            CreateDesktopW(
                PCWSTR(nome_w.as_ptr()),
                PCWSTR::null(),
                None,
                DESKTOP_CONTROL_FLAGS(0),
                GENERIC_ALL,
                None,
            )
        }
        .map_err(|e| format!("a segunda tela não abriu: {e}"))?;
        // Montada já aqui: se algo abaixo falhar, o Drop solta o que foi criado.
        let mut tela = Self {
            nome,
            hdesk: hdesk.0 as isize,
            job: 0,
            pedidos: None,
            dona: None,
        };
        tela.job = criar_job()?;
        let (pedidos, dona) = iniciar_dona(tela.hdesk)?;
        tela.pedidos = Some(pedidos);
        tela.dona = Some(dona);
        Ok(tela)
    }

    /// Roda `f` na thread que entrou na área.
    pub fn na_tela<T: Send + 'static>(
        &self,
        prazo: Duration,
        f: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, String> {
        let (tx, rx) = channel();
        self.pedidos
            .as_ref()
            .ok_or("a segunda tela já foi encerrada")?
            .send(Box::new(move || {
                let _ = tx.send(f());
            }))
            .map_err(|_| "a segunda tela já foi encerrada")?;
        rx.recv_timeout(prazo)
            .map_err(|_| "a segunda tela não respondeu a tempo".to_string())
    }

    /// Abre um programa na área; tudo o que ele abrir morre junto com ela.
    pub fn abrir(&self, linha: &str) -> Result<u32, String> {
        let mut area = largo(&format!("WinSta0\\{}", self.nome));
        let mut comando = largo(linha);
        let inicio = STARTUPINFOW {
            cb: std::mem::size_of::<STARTUPINFOW>() as u32,
            lpDesktop: PWSTR(area.as_mut_ptr()),
            ..Default::default()
        };
        let mut processo = PROCESS_INFORMATION::default();
        // SAFETY: `area`, `comando` e `inicio` vivem durante a chamada; sem herdar handles.
        unsafe {
            CreateProcessW(
                PCWSTR::null(),
                Some(PWSTR(comando.as_mut_ptr())),
                None,
                None,
                false,
                CREATE_SUSPENDED,
                None,
                PCWSTR::null(),
                &inicio,
                &mut processo,
            )
        }
        .map_err(|e| format!("o programa não abriu: {e}"))?;
        // SAFETY: os handles vieram de CreateProcessW e são fechados uma vez só. Ele só começa
        // a rodar já dentro do job.
        unsafe {
            let preso =
                AssignProcessToJobObject(HANDLE(self.job as *mut c_void), processo.hProcess);
            if preso.is_ok() {
                ResumeThread(processo.hThread);
            } else {
                let _ = TerminateProcess(processo.hProcess, 1);
            }
            let _ = CloseHandle(processo.hThread);
            let _ = CloseHandle(processo.hProcess);
            preso.map_err(|e| format!("o programa não ficou preso à tela: {e}"))?;
        }
        Ok(processo.dwProcessId)
    }

    /// Janelas visíveis da área, a da frente primeiro.
    pub fn janelas(&self) -> Vec<JanelaDaTela> {
        listar(self.hdesk)
    }

    /// Foto de uma janela; `None` se ela não responde.
    pub fn foto(&self, id: isize) -> Result<Option<RgbaImage>, String> {
        self.na_tela(Duration::from_secs(5), move || fotografar(id))?
    }
}

impl Drop for SegundaTela {
    fn drop(&mut self) {
        // O Explorador de outra área segura a pasta aberta até a janela fechar.
        let pastas = |j: &JanelaDaTela| j.classe == "CabinetWClass";
        for janela in self.janelas().iter().filter(|j| pastas(j)) {
            // SAFETY: só põe uma mensagem na fila; janela que sumiu vira erro.
            let _ = unsafe { PostMessageW(Some(hwnd(janela.id)), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        }
        let limite = Instant::now() + Duration::from_secs(2);
        while self.janelas().iter().any(pastas) && Instant::now() < limite {
            std::thread::sleep(Duration::from_millis(50));
        }
        // Os programas antes da thread: uma leitura presa num deles volta quando ele morre.
        if self.job != 0 {
            let job = HANDLE(self.job as *mut c_void);
            // SAFETY: handle criado por esta tela e fechado uma vez só.
            unsafe {
                let _ = TerminateJobObject(job, 0);
                let _ = CloseHandle(job);
            }
        }
        self.pedidos = None;
        if let Some(dona) = self.dona.take() {
            let limite = Instant::now() + Duration::from_secs(5);
            while !dona.is_finished() && Instant::now() < limite {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        // SAFETY: handle criado por esta tela. Com a thread ainda presa na área, o Windows
        // recusa o fechamento e a solta no fim do processo.
        let _ = unsafe { CloseDesktop(HDESK(self.hdesk as *mut c_void)) };
    }
}

/// Job que encerra todos os programas quando o último handle fecha, também numa queda.
fn criar_job() -> Result<isize, String> {
    let mut limites = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limites.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // SAFETY: `limites` vive durante a chamada e o tamanho é o dela.
    unsafe {
        let job = CreateJobObjectW(None, PCWSTR::null())
            .map_err(|e| format!("falha ao criar o job: {e}"))?;
        if let Err(e) = SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            (&raw const limites).cast(),
            std::mem::size_of_val(&limites) as u32,
        ) {
            let _ = CloseHandle(job);
            return Err(format!("falha ao configurar o job: {e}"));
        }
        Ok(job.0 as isize)
    }
}

fn iniciar_dona(hdesk: isize) -> Result<(Sender<Pedido>, JoinHandle<()>), String> {
    let (tx, rx) = channel::<Pedido>();
    let (pronta, entrou) = channel();
    let dona = std::thread::spawn(move || {
        // SAFETY: a thread é nova, sem janelas; a área só fecha depois que ela termina.
        let entrada = unsafe {
            SetThreadDesktop(HDESK(hdesk as *mut c_void)).and_then(|()| {
                SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
                CoInitializeEx(None, COINIT_MULTITHREADED).ok()
            })
        };
        let ok = entrada.is_ok();
        let _ = pronta.send(entrada.map_err(|e| format!("falha ao entrar na segunda tela: {e}")));
        if !ok {
            return;
        }
        for pedido in rx {
            pedido();
        }
        // SAFETY: pareado com o CoInitializeEx desta thread.
        unsafe { CoUninitialize() };
    });
    entrou
        .recv()
        .map_err(|_| "a thread da segunda tela caiu".to_string())??;
    Ok((tx, dona))
}

/// Janelas da área de quem está no computador: servem só para comparar antes e depois.
pub fn janelas_da_pessoa() -> Vec<JanelaDaTela> {
    listar(0)
}

/// `hdesk` zero é a área da thread que chama.
fn listar(hdesk: isize) -> Vec<JanelaDaTela> {
    let mut janelas = Vec::new();
    // SAFETY: `janelas` vive durante a chamada, que é síncrona. Área vazia volta como erro.
    unsafe {
        let _ = EnumDesktopWindows(
            (hdesk != 0).then_some(HDESK(hdesk as *mut c_void)),
            Some(anotar),
            LPARAM(&raw mut janelas as isize),
        );
    }
    janelas
}

unsafe extern "system" fn anotar(h: HWND, lista: LPARAM) -> BOOL {
    // SAFETY: `lista` é o Vec de `listar`, sem outra referência viva; os textos têm tamanho fixo.
    unsafe {
        let janelas = &mut *(lista.0 as *mut Vec<JanelaDaTela>);
        let mut r = RECT::default();
        if !IsWindowVisible(h).as_bool()
            || IsIconic(h).as_bool()
            || GetWindowRect(h, &mut r).is_err()
            || r.right - r.left < 100
            || r.bottom - r.top < 100
        {
            return true.into();
        }
        let (mut titulo, mut classe) = ([0u16; 512], [0u16; 256]);
        let t = GetWindowTextW(h, &mut titulo).max(0) as usize;
        let c = GetClassNameW(h, &mut classe).max(0) as usize;
        janelas.push(JanelaDaTela {
            id: h.0 as isize,
            titulo: String::from_utf16_lossy(&titulo[..t]),
            classe: String::from_utf16_lossy(&classe[..c]),
            largura: r.right - r.left,
            altura: r.bottom - r.top,
        });
    }
    true.into()
}

/// A janela responde em 200 ms? Fotografar uma travada prenderia a thread.
pub fn responde(h: HWND) -> bool {
    // SAFETY: mensagem vazia, com prazo.
    unsafe {
        SendMessageTimeoutW(
            h,
            WM_NULL,
            WPARAM(0),
            LPARAM(0),
            SMTO_ABORTIFHUNG,
            200,
            None,
        )
        .0 != 0
    }
}

fn fotografar(id: isize) -> Result<Option<RgbaImage>, String> {
    let h = hwnd(id);
    if !responde(h) {
        return Ok(None);
    }
    let mut r = RECT::default();
    // SAFETY: `r` é válido; janela que sumiu vira erro.
    unsafe { GetWindowRect(h, &mut r) }.map_err(|e| format!("a janela sumiu: {e}"))?;
    let (largura, altura) = (r.right - r.left, r.bottom - r.top);
    if largura <= 0 || altura <= 0 {
        return Err("a janela não tem tamanho".into());
    }
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: largura,
            biHeight: -altura, // de cima para baixo
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    // SAFETY: `pontos` aponta para largura*altura*4 bytes enquanto o bitmap existe, e é copiado
    // antes de ele ser apagado. Os objetos GDI são soltos nos dois caminhos.
    unsafe {
        let dc = CreateCompatibleDC(None);
        let mut pontos = std::ptr::null_mut();
        let bitmap = match CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut pontos, None, 0) {
            Ok(b) => b,
            Err(e) => {
                let _ = DeleteDC(dc);
                return Err(format!("falha ao preparar a foto: {e}"));
            }
        };
        let anterior = SelectObject(dc, bitmap.into());
        let saiu = PrintWindow(h, dc, PW_RENDERFULLCONTENT).as_bool();
        let _ = GdiFlush();
        let mut bytes = saiu.then(|| {
            std::slice::from_raw_parts(pontos as *const u8, largura as usize * altura as usize * 4)
                .to_vec()
        });
        SelectObject(dc, anterior);
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(dc);
        for p in bytes.iter_mut().flat_map(|b| b.as_chunks_mut::<4>().0) {
            p.swap(0, 2);
            p[3] = 255;
        }
        bytes
            .and_then(|b| RgbaImage::from_raw(largura as u32, altura as u32, b))
            .map(Some)
            .ok_or_else(|| "o Windows não fotografou a janela".into())
    }
}
