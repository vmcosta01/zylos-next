//! F65.3: o PC fica acordado enquanto uma execução longa roda (o laço noturno, uma bateria de
//! testes de horas) e volta a poder dormir quando ela acaba.
//!
//! Cada execução segura um [`Pedido`] enquanto vive. [`vigiar`] confere de tempos em tempos:
//! se alguma passou de [`LONGA`], pede ao sistema para não dormir; quando nenhuma longa
//! sobra, solta. Execução curta não muda nada (o PC dorme no horário de sempre).
//!
//! No Windows o pedido é um `PowerCreateRequest` + `PowerSetRequest(SystemRequired)`: preso a
//! um identificador do processo, não à thread (a tarefa do tokio pode trocar de thread), e
//! o Windows o solta sozinho se o processo morrer. A tela pode apagar; só o sono do sistema é
//! barrado. Nos outros sistemas não há pedido (servidor não costuma dormir); `segurar` devolve
//! `Ok(None)`.
#![allow(
    unsafe_code,
    reason = "chamadas ao sistema (Windows/Unix) para controlar processos e energia"
)]

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

/// A partir de quanto tempo rodando uma execução conta como longa.
pub const LONGA: Duration = Duration::from_secs(120);
/// De quanto em quanto tempo [`vigiar`] confere.
pub const INTERVALO: Duration = Duration::from_secs(30);

static PROXIMO: AtomicU64 = AtomicU64::new(1);
static ATIVOS: LazyLock<Mutex<Vec<(u64, Instant)>>> = LazyLock::new(|| Mutex::new(Vec::new()));

/// Uma execução em andamento. Solta ao cair.
#[derive(Debug)]
pub struct Pedido(u64);

impl Pedido {
    pub fn novo() -> Self {
        let id = PROXIMO.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut a) = ATIVOS.lock() {
            a.push((id, Instant::now()));
        }
        Pedido(id)
    }
}

impl Default for Pedido {
    fn default() -> Self {
        Self::novo()
    }
}

impl Drop for Pedido {
    fn drop(&mut self) {
        if let Ok(mut a) = ATIVOS.lock() {
            a.retain(|(id, _)| *id != self.0);
        }
    }
}

/// Há execução rodando há mais de `longa`?
pub fn precisa(agora: Instant, longa: Duration) -> bool {
    ATIVOS
        .lock()
        .map(|a| {
            a.iter()
                .any(|(_, desde)| agora.duration_since(*desde) >= longa)
        })
        .unwrap_or(false)
}

/// Pedido ao sistema para não dormir. Cair = soltar.
pub struct Trava {
    #[cfg(windows)]
    handle: windows_sys::Win32::Foundation::HANDLE,
}

// SAFETY: o HANDLE de um pedido de energia é do processo, não da thread; só é usado em
// `drop` (PowerClearRequest + CloseHandle), uma vez.
#[cfg(windows)]
unsafe impl Send for Trava {}

/// Pede ao sistema para não dormir. `Ok(None)` = o sistema não tem esse pedido.
pub fn segurar(motivo: &str) -> Result<Option<Trava>, String> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
        use windows_sys::Win32::System::Power::{
            PowerCreateRequest, PowerRequestSystemRequired, PowerSetRequest,
        };
        use windows_sys::Win32::System::Threading::{
            POWER_REQUEST_CONTEXT_SIMPLE_STRING, REASON_CONTEXT, REASON_CONTEXT_0,
        };
        let mut texto: Vec<u16> = motivo.encode_utf16().chain(std::iter::once(0)).collect();
        let contexto = REASON_CONTEXT {
            Version: 0, // POWER_REQUEST_CONTEXT_VERSION
            Flags: POWER_REQUEST_CONTEXT_SIMPLE_STRING,
            Reason: REASON_CONTEXT_0 {
                SimpleReasonString: texto.as_mut_ptr(),
            },
        };
        // SAFETY: `contexto` e `texto` vivem até o fim da chamada; o Windows copia o texto.
        let h = unsafe { PowerCreateRequest(&contexto) };
        if h.is_null() || h == INVALID_HANDLE_VALUE {
            return Err(format!(
                "PowerCreateRequest falhou: {}",
                std::io::Error::last_os_error()
            ));
        }
        // SAFETY: `h` é o pedido que acabamos de criar.
        if unsafe { PowerSetRequest(h, PowerRequestSystemRequired) } == 0 {
            let e = std::io::Error::last_os_error();
            // SAFETY: fecha o identificador que é nosso.
            unsafe { CloseHandle(h) };
            return Err(format!("PowerSetRequest falhou: {e}"));
        }
        Ok(Some(Trava { handle: h }))
    }
    #[cfg(not(windows))]
    {
        let _ = motivo;
        Ok(None)
    }
}

#[cfg(windows)]
impl Drop for Trava {
    fn drop(&mut self) {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Power::{PowerClearRequest, PowerRequestSystemRequired};
        // SAFETY: o identificador é nosso e só é fechado aqui.
        unsafe {
            PowerClearRequest(self.handle, PowerRequestSystemRequired);
            CloseHandle(self.handle);
        }
    }
}

/// Um passo da vigia: segura se precisa, solta se não precisa mais. Devolve se está segurando.
pub fn passo(trava: &mut Option<Trava>, agora: Instant, longa: Duration) -> bool {
    let quer = precisa(agora, longa);
    if quer && trava.is_none() {
        match segurar("zylos: execução longa em andamento") {
            Ok(t) => *trava = t,
            Err(e) => tracing::warn!(erro = %e, "não consegui pedir ao sistema para não dormir"),
        }
    } else if !quer && trava.is_some() {
        *trava = None;
    }
    trava.is_some()
}

/// Liga a vigia (uma por processo): confere a cada [`INTERVALO`].
pub fn vigiar() {
    static LIGADA: std::sync::Once = std::sync::Once::new();
    LIGADA.call_once(|| {
        tokio::spawn(async {
            let mut trava = None;
            let mut relogio = tokio::time::interval(INTERVALO);
            loop {
                relogio.tick().await;
                passo(&mut trava, Instant::now(), LONGA);
            }
        });
    });
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_execucao_longa_conta() {
        let p = Pedido::novo();
        let agora = Instant::now();
        assert!(
            !precisa(agora, Duration::from_secs(3600)),
            "curta não segura"
        );
        assert!(precisa(
            agora + Duration::from_secs(5),
            Duration::from_secs(1)
        ));
        drop(p);
        // Outros testes deste processo podem ter pedidos; o nosso saiu.
        let p2 = Pedido::novo();
        let id = p2.0;
        drop(p2);
        assert!(!ATIVOS.lock().unwrap().iter().any(|(i, _)| *i == id));
    }

    /// A chamada ao sistema de verdade: no Windows cria, liga e solta o pedido de energia.
    #[test]
    fn chamada_ao_sistema_segura_e_solta() {
        // A trava é solta no fim do bloco.
        {
            let t = segurar("teste do zylos").expect("o pedido ao sistema funciona");
            if cfg!(windows) {
                assert!(t.is_some(), "no Windows o pedido existe");
            } else {
                assert!(t.is_none());
            }
        }
        // Pode pedir de novo depois de soltar.
        assert!(segurar("de novo").is_ok());
    }

    #[test]
    fn passo_segura_com_longa_e_solta_quando_acaba() {
        let mut trava = None;
        let p = Pedido::novo();
        let depois = Instant::now() + Duration::from_secs(10);
        let segurando = passo(&mut trava, depois, Duration::from_secs(1));
        assert_eq!(segurando, cfg!(windows));
        drop(p);
        // Sem pedidos longos (os de outros testes são novos), solta.
        assert!(!passo(
            &mut trava,
            Instant::now(),
            Duration::from_secs(3600)
        ));
        assert!(trava.is_none());
    }
}
