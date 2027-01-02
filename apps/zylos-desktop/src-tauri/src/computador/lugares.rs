//! Arrumar janelas (105.2): lado a lado, num canto, noutro monitor, e de volta ao lugar de
//! antes. E dizer as que não dá para mexer (105.5): as abertas como administrador e as que
//! estão noutra área de trabalho virtual.

use serde_json::Value;

/// Um retângulo na tela, em pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub largura: i32,
    pub altura: i32,
}

/// Onde a janela estava, como o Windows guarda (`WINDOWPLACEMENT`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lugar {
    pub normal: Area,
    pub mostrar: u32,
    pub marcas: u32,
}

/// O que se pede para uma janela: uma parte (em % de 0 a 100) da área útil de um monitor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Destino {
    pub id: u32,
    pub parte: Area,
    /// A contar de 1. `None` = o monitor em que a janela está.
    pub monitor: Option<usize>,
}

/// Abaixo disto a janela fica pequena demais para usar.
const MENOR_PARTE: i32 = 10;

fn parte_do_nome(nome: &str) -> Option<Area> {
    let (x, y, largura, altura) = match nome {
        "tela_cheia" => (0, 0, 100, 100),
        "esquerda" => (0, 0, 50, 100),
        "direita" => (50, 0, 50, 100),
        "cima" => (0, 0, 100, 50),
        "baixo" => (0, 50, 100, 50),
        "cima_esquerda" => (0, 0, 50, 50),
        "cima_direita" => (50, 0, 50, 50),
        "baixo_esquerda" => (0, 50, 50, 50),
        "baixo_direita" => (50, 50, 50, 50),
        _ => return None,
    };
    Some(Area {
        x,
        y,
        largura,
        altura,
    })
}

/// Lê `janelas` do pedido: cada uma com `id` e `lugar` ou `parte`, e talvez `monitor`.
pub fn ler(a: &Value) -> Result<Vec<Destino>, String> {
    let lista = a["janelas"]
        .as_array()
        .filter(|l| !l.is_empty() && l.len() <= 12)
        .ok_or("mande de 1 a 12 janelas, ou \"desfazer\": true")?;
    let mut destinos: Vec<Destino> = Vec::new();
    for j in lista {
        let id = j["id"]
            .as_u64()
            .and_then(|v| u32::try_from(v).ok())
            .ok_or("falta o id de uma janela")?;
        if destinos.iter().any(|d| d.id == id) {
            return Err(format!("a janela {id} aparece duas vezes"));
        }
        let parte = match (j["lugar"].as_str(), &j["parte"]) {
            (Some(nome), Value::Null) => {
                parte_do_nome(nome).ok_or_else(|| format!("lugar desconhecido: {nome}"))?
            }
            (None, p @ Value::Object(_)) => {
                let n = |c: &str| {
                    p[c].as_i64()
                        .and_then(|v| i32::try_from(v).ok())
                        .filter(|v| (0..=100).contains(v))
                        .ok_or_else(|| format!("\"{c}\" da parte vai de 0 a 100 (%)"))
                };
                Area {
                    x: n("x")?,
                    y: n("y")?,
                    largura: n("largura")?,
                    altura: n("altura")?,
                }
            }
            _ => return Err("cada janela leva \"lugar\" ou \"parte\", um dos dois".into()),
        };
        if parte.largura < MENOR_PARTE
            || parte.altura < MENOR_PARTE
            || parte.x + parte.largura > 100
            || parte.y + parte.altura > 100
        {
            return Err(format!(
                "a parte tem de caber na tela e ter pelo menos {MENOR_PARTE}% de lado"
            ));
        }
        let monitor = match &j["monitor"] {
            Value::Null => None,
            m => Some(
                m.as_u64()
                    .filter(|m| *m > 0)
                    .and_then(|m| usize::try_from(m).ok())
                    .ok_or("monitor começa em 1")?,
            ),
        };
        destinos.push(Destino { id, parte, monitor });
    }
    Ok(destinos)
}

/// O retângulo da parte dentro da área útil. As bordas de duas partes vizinhas coincidem.
pub fn na_tela(parte: Area, util: Area) -> Area {
    let ponto = |inicio: i32, tamanho: i32, por_cento: i32| {
        inicio + (i64::from(tamanho) * i64::from(por_cento) / 100) as i32
    };
    let x = ponto(util.x, util.largura, parte.x);
    let y = ponto(util.y, util.altura, parte.y);
    Area {
        x,
        y,
        largura: ponto(util.x, util.largura, parte.x + parte.largura) - x,
        altura: ponto(util.y, util.altura, parte.y + parte.altura) - y,
    }
}

/// O monitor em que está o ponto; fora de todos (janela minimizada), o principal.
pub fn monitor_do_ponto(uteis: &[Area], x: i32, y: i32) -> usize {
    uteis
        .iter()
        .position(|u| x >= u.x && y >= u.y && x < u.x + u.largura && y < u.y + u.altura)
        .unwrap_or(0)
}

#[cfg(windows)]
pub use sistema::{areas_uteis, de_administrador, lugar, mover, noutra_area, restaurar};

#[cfg(not(windows))]
pub use fora::{areas_uteis, de_administrador, lugar, mover, noutra_area, restaurar};

#[cfg(not(windows))]
mod fora {
    use super::{Area, Lugar};
    const SO_NO_WINDOWS: &str = "arrumar janelas só existe no Windows";

    pub fn areas_uteis() -> Vec<Area> {
        Vec::new()
    }
    pub fn lugar(_id: u32) -> Result<Lugar, String> {
        Err(SO_NO_WINDOWS.into())
    }
    pub fn mover(_id: u32, _destino: Area) -> Result<(), String> {
        Err(SO_NO_WINDOWS.into())
    }
    pub fn restaurar(_id: u32, _l: &Lugar) -> Result<(), String> {
        Err(SO_NO_WINDOWS.into())
    }
    pub fn de_administrador(_pid: u32) -> bool {
        false
    }
    pub fn noutra_area() -> Vec<(u32, u32, String)> {
        Vec::new()
    }
}

#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "posição de janelas e permissão de processos por FFI; cada bloco tem SAFETY"
)]
mod sistema {
    use std::ffi::c_void;
    use std::ptr::null_mut;
    use std::time::{Duration, Instant};

    use windows_sys::Win32::Foundation::{CloseHandle, BOOL, HANDLE, HWND, LPARAM, RECT};
    use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
    use windows_sys::Win32::Graphics::Gdi::{
        EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
    };
    use windows_sys::Win32::Security::{
        GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
    };
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcessId, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowPlacement, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId,
        IsIconic, IsWindowVisible, IsZoomed, SetWindowPlacement, SetWindowPos, ShowWindowAsync,
        HWND_TOP, MONITORINFOF_PRIMARY, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SW_RESTORE,
        SW_SHOWMINIMIZED, SW_SHOWMINNOACTIVE, SW_SHOWNOACTIVATE, SW_SHOWNORMAL, WINDOWPLACEMENT,
        WPF_ASYNCWINDOWPLACEMENT,
    };

    use super::{Area, Lugar};

    const NADA: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    fn janela(id: u32) -> HWND {
        id as usize as HWND
    }

    fn area(r: &RECT) -> Area {
        Area {
            x: r.left,
            y: r.top,
            largura: r.right - r.left,
            altura: r.bottom - r.top,
        }
    }

    fn erro(o_que: &str) -> String {
        format!("{o_que}: {}", std::io::Error::last_os_error())
    }

    /// A área de cada monitor sem a barra de tarefas: o principal primeiro, depois da
    /// esquerda para a direita.
    pub fn areas_uteis() -> Vec<Area> {
        unsafe extern "system" fn cada(m: HMONITOR, _: HDC, _: *mut RECT, lista: LPARAM) -> BOOL {
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                rcMonitor: NADA,
                rcWork: NADA,
                dwFlags: 0,
            };
            // SAFETY: `m` vem do sistema e `info` diz o próprio tamanho.
            if unsafe { GetMonitorInfoW(m, &mut info) } != 0 {
                // SAFETY: é o endereço do Vec abaixo, vivo durante toda a enumeração.
                let lista = unsafe { &mut *(lista as *mut Vec<(bool, Area)>) };
                lista.push((info.dwFlags & MONITORINFOF_PRIMARY != 0, area(&info.rcWork)));
            }
            1
        }
        let mut lista: Vec<(bool, Area)> = Vec::new();
        // SAFETY: `cada` só é chamada até EnumDisplayMonitors voltar, com `lista` viva.
        unsafe {
            EnumDisplayMonitors(
                null_mut(),
                std::ptr::null(),
                Some(cada),
                &raw mut lista as LPARAM,
            )
        };
        lista.sort_by_key(|(principal, a)| (!principal, a.x, a.y));
        lista.into_iter().map(|(_, a)| a).collect()
    }

    fn colocacao() -> WINDOWPLACEMENT {
        // SAFETY: WINDOWPLACEMENT só tem números: zero vale.
        let mut p: WINDOWPLACEMENT = unsafe { std::mem::zeroed() };
        p.length = size_of::<WINDOWPLACEMENT>() as u32;
        p
    }

    pub fn lugar(id: u32) -> Result<Lugar, String> {
        let mut p = colocacao();
        // SAFETY: `p` diz o próprio tamanho; id de janela que sumiu só devolve erro.
        if unsafe { GetWindowPlacement(janela(id), &mut p) } == 0 {
            return Err(erro("não deu para ler o lugar da janela"));
        }
        Ok(Lugar {
            normal: area(&p.rcNormalPosition),
            mostrar: p.showCmd,
            marcas: p.flags,
        })
    }

    /// Quanto a moldura invisível (sombra e borda de arrastar) passa da parte que se vê:
    /// esquerda, cima, direita, baixo.
    fn margens(h: HWND) -> [i32; 4] {
        let (mut toda, mut visivel) = (NADA, NADA);
        // SAFETY: os dois RECT vivem até as chamadas acabarem, com o tamanho certo.
        let leu = unsafe {
            GetWindowRect(h, &mut toda) != 0
                && DwmGetWindowAttribute(
                    h,
                    DWMWA_EXTENDED_FRAME_BOUNDS as u32,
                    (&raw mut visivel).cast::<c_void>(),
                    size_of::<RECT>() as u32,
                ) == 0
        };
        if !leu {
            return [0; 4];
        }
        [
            visivel.left - toda.left,
            visivel.top - toda.top,
            toda.right - visivel.right,
            toda.bottom - visivel.bottom,
        ]
        .map(|m| m.clamp(0, 64))
    }

    /// Leva a parte visível da janela para `destino`, sem dar o foco a ela. Os pedidos não
    /// esperam a janela: um programa travado não trava o zylos.
    pub fn mover(id: u32, destino: Area) -> Result<(), String> {
        let h = janela(id);
        // Maximizada ou minimizada, ela não aceita lugar nem tem moldura para medir.
        // SAFETY: só consulta; id de janela que sumiu devolve 0.
        let fora_do_normal = || unsafe { IsZoomed(h) != 0 || IsIconic(h) != 0 };
        if fora_do_normal() {
            // SAFETY: só pede; id de janela que sumiu não faz nada.
            unsafe { ShowWindowAsync(h, SW_RESTORE) };
            let limite = Instant::now() + Duration::from_secs(2);
            while fora_do_normal() {
                if Instant::now() > limite {
                    return Err("a janela não respondeu; o programa pode estar travado".into());
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        // Duas vezes: ao trocar de monitor, a escala (e a moldura) muda depois da primeira.
        for _ in 0..2 {
            let [e, c, d, b] = margens(h);
            // SAFETY: não recebe ponteiros; o retorno diz se o pedido foi aceito.
            let r = unsafe {
                SetWindowPos(
                    h,
                    HWND_TOP,
                    destino.x - e,
                    destino.y - c,
                    destino.largura + e + d,
                    destino.altura + c + b,
                    SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
                )
            };
            if r == 0 {
                return Err(erro("não deu para mover a janela"));
            }
            std::thread::sleep(Duration::from_millis(150));
        }
        Ok(())
    }

    pub fn restaurar(id: u32, l: &Lugar) -> Result<(), String> {
        let mut p = colocacao();
        p.flags = l.marcas | WPF_ASYNCWINDOWPLACEMENT;
        // As formas que não dão o foco à janela.
        p.showCmd = match l.mostrar as i32 {
            SW_SHOWNORMAL => SW_SHOWNOACTIVATE as u32,
            SW_SHOWMINIMIZED => SW_SHOWMINNOACTIVE as u32,
            _ => l.mostrar,
        };
        p.rcNormalPosition = RECT {
            left: l.normal.x,
            top: l.normal.y,
            right: l.normal.x + l.normal.largura,
            bottom: l.normal.y + l.normal.altura,
        };
        // Duas vezes, pela mesma mudança de escala de `mover`.
        for _ in 0..2 {
            // SAFETY: `p` diz o próprio tamanho e vive até a chamada acabar.
            if unsafe { SetWindowPlacement(janela(id), &p) } == 0 {
                return Err(erro("não deu para devolver a janela ao lugar"));
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        Ok(())
    }

    struct Aberto(HANDLE);
    impl Drop for Aberto {
        fn drop(&mut self) {
            // SAFETY: só guarda handles que OpenProcess e OpenProcessToken entregaram.
            unsafe { CloseHandle(self.0) };
        }
    }

    fn elevado(pid: u32) -> Option<bool> {
        // SAFETY: pid é só um número; o handle é fechado pela guarda.
        let p = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if p.is_null() {
            return None;
        }
        let p = Aberto(p);
        let mut t: HANDLE = null_mut();
        // SAFETY: `p` está aberto e `t` vive até a chamada acabar.
        if unsafe { OpenProcessToken(p.0, TOKEN_QUERY, &mut t) } == 0 {
            // O processo abre, mas a permissão dele não se deixa ler: está acima do zylos.
            return Some(true);
        }
        let t = Aberto(t);
        let mut e = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut lidos = 0u32;
        // SAFETY: `e` tem o tamanho dito, e `t` está aberto.
        let r = unsafe {
            GetTokenInformation(
                t.0,
                TokenElevation,
                (&raw mut e).cast::<c_void>(),
                size_of::<TOKEN_ELEVATION>() as u32,
                &mut lidos,
            )
        };
        (r != 0).then_some(e.TokenIsElevated != 0)
    }

    /// O programa roda como administrador e o zylos não? O Windows então ignora, sem avisar,
    /// os cliques e as teclas do zylos nele. Na dúvida, `false`: quem decide é a tentativa.
    pub fn de_administrador(pid: u32) -> bool {
        // SAFETY: não recebe nada e só devolve um número.
        let eu = unsafe { GetCurrentProcessId() };
        elevado(pid) == Some(true) && elevado(eu) == Some(false)
    }

    /// `(id, pid, título)` das janelas que estão noutra área de trabalho virtual.
    pub fn noutra_area() -> Vec<(u32, u32, String)> {
        unsafe extern "system" fn cada(h: HWND, lista: LPARAM) -> BOOL {
            // SAFETY: é o endereço do Vec abaixo, vivo durante toda a enumeração.
            unsafe { &mut *(lista as *mut Vec<usize>) }.push(h as usize);
            1
        }
        let (tx, rx) = std::sync::mpsc::channel();
        // Numa thread própria: o COM daqui não mexe no de quem chama.
        std::thread::spawn(move || {
            let mut todas: Vec<usize> = Vec::new();
            // SAFETY: `cada` só é chamada até EnumWindows voltar, com `todas` viva.
            unsafe { EnumWindows(Some(cada), &raw mut todas as LPARAM) };
            let _ = tx.send(filtrar(&todas).unwrap_or_default());
        });
        rx.recv_timeout(Duration::from_secs(3)).unwrap_or_default()
    }

    fn filtrar(todas: &[usize]) -> windows::core::Result<Vec<(u32, u32, String)>> {
        use windows::Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
        };
        use windows::Win32::UI::Shell::{IVirtualDesktopManager, VirtualDesktopManager};
        // SAFETY: a thread é nova e só nossa; termina logo depois.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok()?;
        // SAFETY: COM inicializado nesta thread.
        let areas: IVirtualDesktopManager =
            unsafe { CoCreateInstance(&VirtualDesktopManager, None, CLSCTX_ALL) }?;
        let mut achadas = Vec::new();
        for h in todas {
            let janela = *h as HWND;
            // SAFETY: as consultas aceitam janela que já sumiu, e só devolvem erro.
            unsafe {
                if IsWindowVisible(janela) == 0 {
                    continue;
                }
                let com = windows::Win32::Foundation::HWND(janela);
                if !matches!(areas.IsWindowOnCurrentVirtualDesktop(com), Ok(b) if !b.as_bool()) {
                    continue;
                }
                let mut letras = [0u16; 256];
                let n = GetWindowTextW(janela, letras.as_mut_ptr(), letras.len() as i32);
                if n <= 0 {
                    continue;
                }
                let mut pid = 0u32;
                GetWindowThreadProcessId(janela, &mut pid);
                let titulo = String::from_utf16_lossy(&letras[..n as usize]);
                achadas.push((*h as u32, pid, titulo));
            }
        }
        Ok(achadas)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn o_proprio_programa_nunca_esta_acima_de_si() {
            // SAFETY: não recebe nada e só devolve um número.
            assert!(!de_administrador(unsafe { GetCurrentProcessId() }));
        }

        #[test]
        fn janela_que_nao_existe_da_erro() {
            assert!(lugar(0).is_err());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn area(x: i32, y: i32, largura: i32, altura: i32) -> Area {
        Area {
            x,
            y,
            largura,
            altura,
        }
    }

    #[test]
    fn metades_encostam_sem_sobra_em_tela_impar() {
        let util = area(-1367, 10, 1367, 701);
        let parte = |n| na_tela(parte_do_nome(n).unwrap(), util);
        let (e, d) = (parte("esquerda"), parte("direita"));
        assert_eq!(e.x + e.largura, d.x);
        assert_eq!(d.x + d.largura, 0);
        let b = parte("baixo_direita");
        assert_eq!((b.x, b.y + b.altura), (d.x, 711));
    }

    #[test]
    fn pedido_torto_e_recusado() {
        for (janelas, motivo) in [
            (json!([]), "de 1 a 12"),
            (json!([{"lugar": "esquerda"}]), "falta o id"),
            (json!([{"id": 1, "lugar": "meio"}]), "desconhecido"),
            (json!([{"id": 1}]), "um dos dois"),
            (
                json!([{"id": 1, "lugar": "esquerda"}, {"id": 1, "lugar": "direita"}]),
                "duas vezes",
            ),
            (
                json!([{"id": 1, "parte": {"x": 60, "y": 0, "largura": 50, "altura": 50}}]),
                "caber",
            ),
            (
                json!([{"id": 1, "parte": {"x": 0, "y": 0, "largura": 5, "altura": 50}}]),
                "caber",
            ),
            (
                json!([{"id": 1, "lugar": "cima", "monitor": 0}]),
                "começa em 1",
            ),
        ] {
            let e = ler(&json!({ "janelas": janelas })).unwrap_err();
            assert!(e.contains(motivo), "{e}");
        }
    }

    #[test]
    fn monitor_pelo_ponto_e_principal_na_duvida() {
        let uteis = [area(0, 0, 1920, 1040), area(-1280, 0, 1280, 1000)];
        assert_eq!(monitor_do_ponto(&uteis, 100, 100), 0);
        assert_eq!(monitor_do_ponto(&uteis, -5, 100), 1);
        assert_eq!(monitor_do_ponto(&uteis, -32000, -32000), 0);
    }
}
