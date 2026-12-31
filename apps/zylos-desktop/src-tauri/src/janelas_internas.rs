//! Protege as janelas internas do app de um pedido de fechar vindo de fora (defeito 211).
//!
//! No Windows, além da janela principal, o app tem janelas que ninguém vê: a da instância única
//! (recebe o aviso de uma segunda abertura), a do laço de eventos, a da bandeja e a dos atalhos.
//! Um `taskkill` sem `/F` manda `WM_CLOSE` para todas. A principal só se esconde, mas as internas
//! não tratavam a mensagem e o Windows as destruía: o app seguia vivo, sem janela, e o atalho do
//! menu Iniciar não o trazia mais de volta. Aqui elas passam a ignorar esse pedido. Sair de
//! verdade não passa por ele.

// A API de janelas do Windows só existe como FFI; cada bloco diz por que é seguro.
#![cfg(windows)]
#![allow(
    unsafe_code,
    reason = "a API de janelas do Windows só existe por FFI; cada bloco tem SAFETY"
)]

use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumThreadWindows, GetClassNameW, WM_CLOSE, WM_NCDESTROY,
};

/// Número do nosso tratador dentro da janela.
const TRATADOR: usize = 211;

/// Classes das janelas internas. Os nomes são das bibliotecas (tauri-plugin-single-instance,
/// tao, tray-icon e global-hotkey); [`proteger`] diz quais não achou, para uma troca de nome
/// numa atualização aparecer no log.
pub fn classes(identificador: &str) -> [String; 4] {
    [
        format!("{identificador}-sic"),
        "Tao Thread Event Target".into(),
        "tray_icon_app".into(),
        "global_hotkey_app".into(),
    ]
}

struct Busca<'a> {
    classes: &'a [String],
    protegidas: Vec<bool>,
}

/// Faz as janelas dessas classes, criadas nesta thread, ignorarem `WM_CLOSE`. Devolve as classes
/// que não achou ou não conseguiu proteger.
pub fn proteger(classes: &[String]) -> Vec<&str> {
    let mut busca = Busca {
        classes,
        protegidas: vec![false; classes.len()],
    };
    // SAFETY: `busca` vive até o fim desta função e `uma` só é chamada antes de a enumeração voltar.
    unsafe {
        EnumThreadWindows(
            GetCurrentThreadId(),
            Some(uma),
            &mut busca as *mut Busca as LPARAM,
        )
    };
    classes
        .iter()
        .zip(busca.protegidas)
        .filter(|(_, protegida)| !protegida)
        .map(|(classe, _)| classe.as_str())
        .collect()
}

/// SAFETY: só é chamada pelo `EnumThreadWindows` de [`proteger`], que passa em `l` o ponteiro para
/// uma `Busca` viva durante toda a enumeração; `h` é uma janela desta thread, válida ali.
unsafe extern "system" fn uma(h: HWND, l: LPARAM) -> BOOL {
    let busca = &mut *(l as *mut Busca);
    let mut nome = [0u16; 256];
    let n = GetClassNameW(h, nome.as_mut_ptr(), nome.len() as i32);
    let nome = String::from_utf16_lossy(&nome[..n.max(0) as usize]);
    if let Some(i) = busca.classes.iter().position(|c| *c == nome) {
        busca.protegidas[i] = SetWindowSubclass(h, Some(ignorar_fechar), TRATADOR, 0) != 0;
    }
    1
}

/// SAFETY: o Windows só a chama para uma janela em que `SetWindowSubclass` a registrou, na thread
/// dessa janela. Ela não guarda nem lê ponteiros: repassa o que recebeu.
unsafe extern "system" fn ignorar_fechar(
    h: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    _id: usize,
    _dado: usize,
) -> LRESULT {
    match msg {
        WM_CLOSE => return 0,
        // A documentação pede para tirar o tratador antes de a janela acabar.
        WM_NCDESTROY => {
            RemoveWindowSubclass(h, Some(ignorar_fechar), TRATADOR);
        }
        _ => {}
    }
    DefSubclassProc(h, msg, w, l)
}

#[cfg(test)]
mod testes {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, IsWindow, RegisterClassW, SendMessageW,
        WNDCLASSW, WS_OVERLAPPED,
    };

    fn janela(classe: &str) -> HWND {
        let nome: Vec<u16> = classe.encode_utf16().chain([0]).collect();
        // SAFETY: `nome` termina em zero e vive até o fim da função; a classe é só de inteiros e
        // ponteiros, em que zero é válido, e usa o tratador padrão do Windows.
        unsafe {
            let mut c: WNDCLASSW = std::mem::zeroed();
            c.lpfnWndProc = Some(DefWindowProcW);
            c.lpszClassName = nome.as_ptr();
            RegisterClassW(&c);
            CreateWindowExW(
                0,
                nome.as_ptr(),
                std::ptr::null(),
                WS_OVERLAPPED,
                0,
                0,
                0,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        }
    }

    fn existe(h: HWND) -> bool {
        // SAFETY: `IsWindow` aceita qualquer valor, até o de uma janela que já acabou.
        unsafe { IsWindow(h) != 0 }
    }

    #[test]
    fn pedido_de_fechar_nao_derruba_a_janela_protegida() {
        let [interna, ausente] = ["zylos-teste-interna", "zylos-teste-ausente"].map(String::from);
        let protegida = janela(&interna);
        let comum = janela("zylos-teste-comum");
        assert!(existe(protegida) && existe(comum));

        let classes = [interna, ausente];
        assert_eq!(proteger(&classes), ["zylos-teste-ausente"]);

        // SAFETY: as duas janelas são desta thread e estão vivas; a mensagem não leva ponteiros.
        unsafe {
            SendMessageW(protegida, WM_CLOSE, 0, 0);
            SendMessageW(comum, WM_CLOSE, 0, 0);
        }
        assert!(existe(protegida), "o pedido de fechar derrubou a janela");
        assert!(!existe(comum), "sem proteção o Windows destrói a janela");

        // O próprio app continua podendo destruí-la ao sair.
        // SAFETY: a janela é desta thread e está viva.
        unsafe { DestroyWindow(protegida) };
        assert!(!existe(protegida));
    }
}
