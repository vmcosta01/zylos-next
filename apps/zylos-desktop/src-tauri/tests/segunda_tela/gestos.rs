//! Ler, clicar e digitar na segunda tela sem o mouse, o foco nem a área de transferência da
//! pessoa (111.1). Tudo aqui roda na thread que entrou naquela área.

use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::Ole::{
    SafeArrayAccessData, SafeArrayDestroy, SafeArrayGetUBound, SafeArrayUnaccessData,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomationElement, IUIAutomationSelectionItemPattern,
    IUIAutomationTextPattern, TextUnit_Character, TreeScope_Descendants, UIA_DocumentControlTypeId,
    UIA_EditControlTypeId, UIA_SelectionItemPatternId, UIA_TextPatternId,
};
use windows::Win32::UI::WindowsAndMessaging::{
    ChildWindowFromPointEx, GetAncestor, GetGUIThreadInfo, GetWindowThreadProcessId, PostMessageW,
    SendMessageTimeoutW, WindowFromPoint, CWP_SKIPINVISIBLE, CWP_SKIPTRANSPARENT, GA_ROOT,
    GUITHREADINFO, SMTO_ABORTIFHUNG, WM_CHAR, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
};

use super::tela::{hwnd, responde};

const MAX_ITENS: i32 = 2000;
const MK_LBUTTON: usize = 1;

#[derive(Debug, Clone)]
pub struct Item {
    pub papel: i32,
    pub nome: String,
    pub x: i32,
    pub y: i32,
    pub largura: i32,
    pub altura: i32,
    pub selecionado: bool,
}

impl Item {
    pub fn centro(&self) -> (i32, i32) {
        (self.x + self.largura / 2, self.y + self.altura / 2)
    }
}

fn descendentes(janela: isize) -> Result<Vec<IUIAutomationElement>, String> {
    if !responde(hwnd(janela)) {
        return Err("a janela não responde".into());
    }
    let ler = || -> windows::core::Result<Vec<IUIAutomationElement>> {
        // SAFETY: COM já iniciado nesta thread, de onde os objetos não saem; janela que sumiu
        // vira erro.
        unsafe {
            let uia: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
            let achados = uia
                .ElementFromHandle(hwnd(janela))?
                .FindAll(TreeScope_Descendants, &uia.ControlViewCondition()?)?;
            Ok((0..achados.Length()?.min(MAX_ITENS))
                .filter_map(|i| achados.GetElement(i).ok())
                .collect())
        }
    };
    ler().map_err(|e| format!("falha ao ler a janela: {e}"))
}

pub fn itens(janela: isize) -> Result<Vec<Item>, String> {
    let ler = |e: &IUIAutomationElement| -> windows::core::Result<Item> {
        // SAFETY: elemento criado nesta thread; se sumiu, a chamada volta com erro.
        unsafe {
            let r = e.CurrentBoundingRectangle()?;
            let escolha = e.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(
                UIA_SelectionItemPatternId,
            );
            Ok(Item {
                papel: e.CurrentControlType()?.0,
                nome: e.CurrentName()?.to_string(),
                x: r.left,
                y: r.top,
                largura: r.right - r.left,
                altura: r.bottom - r.top,
                selecionado: escolha
                    .and_then(|s| s.CurrentIsSelected())
                    .is_ok_and(|s| s.as_bool()),
            })
        }
    };
    Ok(descendentes(janela)?
        .iter()
        .filter_map(|e| ler(e).ok())
        .filter(|i| i.largura > 0 && i.altura > 0)
        .collect())
}

/// Texto do primeiro campo editável da janela, e onde está o primeiro caractere dele.
pub fn texto(janela: isize) -> Result<(String, Option<(i32, i32)>), String> {
    let ler = |e: &IUIAutomationElement| -> windows::core::Result<(String, Option<(i32, i32)>)> {
        // SAFETY: objetos desta thread; o SAFEARRAY é do chamador e solto em `primeiro_ponto`.
        unsafe {
            let padrao: IUIAutomationTextPattern = e.GetCurrentPatternAs(UIA_TextPatternId)?;
            let tudo = padrao.DocumentRange()?;
            let conteudo = tudo.GetText(2000)?.to_string();
            tudo.ExpandToEnclosingUnit(TextUnit_Character)?;
            Ok((conteudo, primeiro_ponto(&tudo)))
        }
    };
    descendentes(janela)?
        .iter()
        .filter(|e| {
            // SAFETY: elemento criado nesta thread.
            unsafe { e.CurrentControlType() }
                .is_ok_and(|t| t == UIA_EditControlTypeId || t == UIA_DocumentControlTypeId)
        })
        .find_map(|e| ler(e).ok())
        .ok_or_else(|| "nenhum campo de texto com leitura".into())
}

/// Ponto na metade esquerda do primeiro retângulo do trecho.
fn primeiro_ponto(
    trecho: &windows::Win32::UI::Accessibility::IUIAutomationTextRange,
) -> Option<(i32, i32)> {
    // SAFETY: o vetor tem f64 em grupos de quatro (x, y, largura, altura); só é lido depois de
    // conferir que há quatro, e é solto uma vez.
    unsafe {
        let vetor = trecho.GetBoundingRectangles().ok()?;
        if vetor.is_null() {
            return None;
        }
        let mut dados = std::ptr::null_mut();
        let mut ponto = None;
        if SafeArrayGetUBound(vetor, 1).is_ok_and(|u| u >= 3)
            && SafeArrayAccessData(vetor, &mut dados).is_ok()
        {
            let r = std::slice::from_raw_parts(dados as *const f64, 4);
            ponto = Some(((r[0] + 1.0) as i32, (r[1] + r[3] / 2.0) as i32));
            let _ = SafeArrayUnaccessData(vetor);
        }
        let _ = SafeArrayDestroy(vetor);
        ponto
    }
}

/// A janela filha mais funda no ponto, sem sair de `janela`.
fn alvo(janela: HWND, ponto: POINT) -> HWND {
    // SAFETY: só consulta janelas; as que sumiram voltam nulas.
    unsafe {
        let direto = WindowFromPoint(ponto);
        if !direto.is_invalid() && GetAncestor(direto, GA_ROOT) == janela {
            return direto;
        }
        let mut atual = janela;
        loop {
            let mut p = ponto;
            let _ = ScreenToClient(atual, &mut p);
            let filha = ChildWindowFromPointEx(atual, p, CWP_SKIPINVISIBLE | CWP_SKIPTRANSPARENT);
            if filha.is_invalid() || filha == atual {
                return atual;
            }
            atual = filha;
        }
    }
}

pub fn clicar(janela: isize, (x, y): (i32, i32)) -> Result<(), String> {
    let h = alvo(hwnd(janela), POINT { x, y });
    if !responde(h) {
        return Err("a janela não responde".into());
    }
    let mut p = POINT { x, y };
    // SAFETY: `p` é válido; PostMessage só põe na fila da janela.
    unsafe {
        let _ = ScreenToClient(h, &mut p);
        let onde = LPARAM(((p.y as u16 as u32) << 16 | p.x as u16 as u32) as isize);
        for (mensagem, botoes) in [
            (WM_MOUSEMOVE, 0),
            (WM_LBUTTONDOWN, MK_LBUTTON),
            (WM_LBUTTONUP, 0),
        ] {
            PostMessageW(Some(h), mensagem, WPARAM(botoes), onde)
                .map_err(|e| format!("o clique não saiu: {e}"))?;
        }
    }
    Ok(())
}

pub fn digitar(janela: isize, texto: &str) -> Result<(), String> {
    let topo = hwnd(janela);
    let mut info = GUITHREADINFO {
        cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` tem o tamanho declarado; a mensagem tem prazo.
    unsafe {
        let _ = GetGUIThreadInfo(GetWindowThreadProcessId(topo, None), &mut info);
        let h = if info.hwndFocus.is_invalid() {
            topo
        } else {
            info.hwndFocus
        };
        for letra in texto.replace('\n', "\r").encode_utf16() {
            let chegou = SendMessageTimeoutW(
                h,
                WM_CHAR,
                WPARAM(letra as usize),
                LPARAM(1),
                SMTO_ABORTIFHUNG,
                1000,
                None,
            );
            if chegou.0 == 0 {
                return Err("a janela parou de responder no meio do texto".into());
            }
        }
    }
    Ok(())
}
