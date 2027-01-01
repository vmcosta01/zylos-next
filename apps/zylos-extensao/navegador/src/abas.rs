//! As miniaturas de aba do Alt+Tab, que ficam no Windows depois que o navegador saiu (defeito 346).
//!
//! O Edge registra cada aba no Explorer, que cria uma janela para ela. Sem janela própria
//! (`--headless`), o Edge não a retira ao fechar, e ela só some quando o Explorer reinicia. Como
//! a janela é do Explorer, a procura por processos não a vê.

#![allow(
    unsafe_code,
    reason = "a API de janelas do Windows só existe por FFI; cada bloco tem SAFETY"
)]

use anyhow::{ensure, Result};
use std::collections::HashSet;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{EnumWindows, GetClassNameW};

const CLASSE: &str = "Windows.Internal.Shell.TabProxyWindow";
/// Quanto o Explorer tem para retirar as que o navegador devolveu.
const PRAZO: Duration = Duration::from_secs(10);

/// As que já estavam lá antes do teste.
pub struct Abas(HashSet<usize>);

impl Abas {
    pub fn de_agora() -> Abas {
        Abas(com_classe(CLASSE))
    }

    /// É erro haver miniatura nova. Os títulos ficam de fora: podem ser de abas da pessoa.
    pub fn conferir(&self) -> Result<()> {
        let inicio = Instant::now();
        loop {
            let novas = com_classe(CLASSE).difference(&self.0).count();
            if novas == 0 {
                return Ok(());
            }
            ensure!(
                inicio.elapsed() < PRAZO,
                "ficaram {novas} miniaturas novas no Alt+Tab"
            );
            std::thread::sleep(Duration::from_millis(200));
        }
    }
}

struct Busca<'a> {
    classe: &'a str,
    achadas: HashSet<usize>,
}

/// SAFETY: só é chamada pelo `EnumWindows` de `com_classe`, que passa em `l` o ponteiro para uma
/// `Busca` viva durante toda a enumeração.
unsafe extern "system" fn uma(h: HWND, l: LPARAM) -> BOOL {
    let busca = &mut *(l as *mut Busca);
    let mut nome = [0u16; 256];
    let n = GetClassNameW(h, nome.as_mut_ptr(), nome.len() as i32).max(0) as usize;
    if String::from_utf16_lossy(&nome[..n]) == busca.classe {
        busca.achadas.insert(h as usize);
    }
    1
}

fn com_classe(classe: &str) -> HashSet<usize> {
    let mut busca = Busca {
        classe,
        achadas: HashSet::new(),
    };
    // SAFETY: `busca` vive até o fim desta função e o `EnumWindows` só chama `uma` antes de voltar.
    unsafe { EnumWindows(Some(uma), &mut busca as *mut Busca as LPARAM) };
    busca.achadas
}
