//! Elementos de uma janela pela acessibilidade do Windows (UI Automation), para clicar pelo
//! nome (76.6). Só papel, nome e lugar: o valor dos campos não é lido. A exceção é
//! [`antes_do_cursor`], que relê o que o agente acabou de digitar; o texto não sai do app.
#![cfg_attr(
    windows,
    allow(
        unsafe_code,
        reason = "UI Automation e COM são APIs C do Windows; cada bloco unsafe tem seu SAFETY."
    )
)]

#[cfg(windows)]
use super::elementos::MAX_ELEMENTOS;
use super::elementos::{Elemento, Geracao};

#[cfg(windows)]
const PRAZO: std::time::Duration = std::time::Duration::from_secs(8);
#[cfg(any(windows, test))]
const MAX_NOME: usize = 120;

/// Lê os elementos interativos visíveis de uma janela, numa thread própria com COM em MTA:
/// um programa travado não segura quem pediu.
#[cfg(windows)]
pub fn ler(janela_id: u32, pid: u32) -> Result<(Geracao, Vec<Elemento>), String> {
    use std::sync::mpsc::{channel, RecvTimeoutError};
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let _ = tx.send(ler_windows(janela_id, pid));
    });
    rx.recv_timeout(PRAZO).unwrap_or_else(|e| {
        Err(match e {
            RecvTimeoutError::Timeout => "a janela não respondeu à leitura de elementos",
            RecvTimeoutError::Disconnected => "a leitura de elementos falhou",
        }
        .to_string())
    })
}

#[cfg(not(windows))]
pub fn ler(_janela_id: u32, _pid: u32) -> Result<(Geracao, Vec<Elemento>), String> {
    Err("a leitura de elementos só existe no Windows".to_string())
}

#[cfg(windows)]
fn ler_windows(janela_id: u32, pid: u32) -> Result<(Geracao, Vec<Elemento>), String> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
    use windows::Win32::UI::Accessibility::{CUIAutomation, IUIAutomation};

    // SAFETY: a thread é nova e só nossa; S_OK e S_FALSE são desfeitos pela guarda.
    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }
        .ok()
        .map_err(|e| format!("falha ao inicializar o COM: {e}"))?;
    // Declarada antes dos objetos COM: eles são soltos antes do CoUninitialize.
    let _com = ComGuarda;
    // SAFETY: COM já inicializado nesta thread, de onde o objeto não sai.
    let automacao: IUIAutomation =
        unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) }
            .map_err(|e| format!("falha ao criar a automação de UI: {e}"))?;
    let janela = HWND(janela_id as usize as *mut core::ffi::c_void);
    let elementos =
        coletar(&automacao, janela).map_err(|e| format!("falha ao ler os elementos: {e}"))?;
    Ok((geracao(pid)?, elementos))
}

/// Até `quantos` caracteres logo antes do cursor de texto do programa `pid`, quando ele tem o
/// foco. `None` = não dá para ler, demorou, ou é campo de senha.
#[cfg(windows)]
pub fn antes_do_cursor(pid: u32, quantos: usize) -> Option<String> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(antes_do_cursor_windows(pid, quantos).ok().flatten());
    });
    rx.recv_timeout(std::time::Duration::from_secs(2))
        .ok()
        .flatten()
}

#[cfg(not(windows))]
pub fn antes_do_cursor(_pid: u32, _quantos: usize) -> Option<String> {
    None
}

#[cfg(windows)]
fn antes_do_cursor_windows(pid: u32, quantos: usize) -> windows::core::Result<Option<String>> {
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
    };
    use windows::Win32::UI::Accessibility::{
        CUIAutomation, IUIAutomation, IUIAutomationTextPattern, TextPatternRangeEndpoint_End,
        TextPatternRangeEndpoint_Start, TextUnit_Character, UIA_TextPatternId,
    };
    let quantos = i32::try_from(quantos).unwrap_or(i32::MAX);
    // SAFETY: a thread é nova e só nossa; S_OK e S_FALSE são desfeitos pela guarda.
    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok()?;
    // Declarada antes dos objetos COM: eles são soltos antes do CoUninitialize.
    let _com = ComGuarda;
    // SAFETY: COM já inicializado nesta thread, de onde nenhum objeto sai; um campo que sumiu
    // vira erro.
    unsafe {
        let automacao: IUIAutomation =
            CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
        let campo = automacao.GetFocusedElement()?;
        if campo.CurrentProcessId()? as u32 != pid || campo.CurrentIsPassword()?.as_bool() {
            return Ok(None);
        }
        let padrao: IUIAutomationTextPattern = campo.GetCurrentPatternAs(UIA_TextPatternId)?;
        let selecao = padrao.GetSelection()?;
        if selecao.Length()? < 1 {
            return Ok(None);
        }
        let cursor = selecao.GetElement(0)?;
        let trecho = cursor.Clone()?;
        trecho.MoveEndpointByRange(
            TextPatternRangeEndpoint_End,
            &cursor,
            TextPatternRangeEndpoint_Start,
        )?;
        trecho.MoveEndpointByUnit(
            TextPatternRangeEndpoint_Start,
            TextUnit_Character,
            quantos.saturating_neg(),
        )?;
        Ok(Some(trecho.GetText(-1)?.to_string()))
    }
}

#[cfg(windows)]
struct ComGuarda;

#[cfg(windows)]
impl Drop for ComGuarda {
    fn drop(&mut self) {
        // SAFETY: pareado com o CoInitializeEx bem-sucedido desta thread.
        unsafe { windows::Win32::System::Com::CoUninitialize() };
    }
}

#[cfg(windows)]
fn coletar(
    automacao: &windows::Win32::UI::Accessibility::IUIAutomation,
    janela: windows::Win32::Foundation::HWND,
) -> windows::core::Result<Vec<Elemento>> {
    use windows::Win32::UI::Accessibility::{
        TreeScope_Descendants, UIA_BoundingRectanglePropertyId, UIA_ControlTypePropertyId,
        UIA_IsEnabledPropertyId, UIA_IsOffscreenPropertyId, UIA_IsPasswordPropertyId,
        UIA_NamePropertyId,
    };
    // SAFETY: chamadas COM na thread que criou `automacao`; uma janela que já fechou vira erro.
    // A cache traz só estas propriedades, numa chamada só; o valor dos campos nunca é pedido.
    let achados = unsafe {
        let cache = automacao.CreateCacheRequest()?;
        for propriedade in [
            UIA_ControlTypePropertyId,
            UIA_NamePropertyId,
            UIA_BoundingRectanglePropertyId,
            UIA_IsEnabledPropertyId,
            UIA_IsOffscreenPropertyId,
            UIA_IsPasswordPropertyId,
        ] {
            cache.AddProperty(propriedade)?;
        }
        automacao.ElementFromHandle(janela)?.FindAllBuildCache(
            TreeScope_Descendants,
            &automacao.ControlViewCondition()?,
            &cache,
        )?
    };
    let ler_um = |i: i32| -> windows::core::Result<Option<Elemento>> {
        // SAFETY: `i` vem de `Length`; as propriedades lidas estão todas na cache.
        unsafe {
            let e = achados.GetElement(i)?;
            if e.CachedIsOffscreen()?.as_bool() {
                return Ok(None);
            }
            let r = e.CachedBoundingRectangle()?;
            Ok(montar(
                e.CachedControlType()?.0,
                &e.CachedName()?.to_string(),
                e.CachedIsPassword()?.as_bool(),
                e.CachedIsEnabled()?.as_bool(),
                r.left,
                r.top,
                r.right.saturating_sub(r.left),
                r.bottom.saturating_sub(r.top),
            ))
        }
    };
    // SAFETY: só lê o tamanho da lista já recebida.
    let total = unsafe { achados.Length()? };
    // Um elemento que não dá para ler não derruba os outros.
    Ok((0..total)
        .filter_map(|i| ler_um(i).ok().flatten())
        .take(MAX_ELEMENTOS)
        .collect())
}

/// O instante de criação distingue o programa de outro que reusou o mesmo pid.
#[cfg(windows)]
pub fn geracao(pid: u32) -> Result<Geracao, String> {
    use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE};
    use windows::Win32::System::Threading::{
        GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    // SAFETY: pid é um identificador de processo; o handle é fechado antes de retornar.
    let handle: HANDLE = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }
        .map_err(|e| format!("falha ao abrir o processo {pid}: {e}"))?;
    let mut criacao = FILETIME::default();
    let mut saida = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut usuario = FILETIME::default();
    // SAFETY: os quatro ponteiros são FILETIME válidos e o handle é válido.
    let resultado =
        unsafe { GetProcessTimes(handle, &mut criacao, &mut saida, &mut kernel, &mut usuario) };
    // SAFETY: handle veio de OpenProcess e ainda não foi fechado.
    let _ = unsafe { CloseHandle(handle) };
    resultado.map_err(|e| format!("falha ao ler os tempos do processo {pid}: {e}"))?;
    Ok(Geracao {
        pid,
        criado_em: ((criacao.dwHighDateTime as u64) << 32) | criacao.dwLowDateTime as u64,
    })
}

#[cfg(not(windows))]
pub fn geracao(_pid: u32) -> Result<Geracao, String> {
    Err("a leitura de elementos só existe no Windows".to_string())
}

/// ControlType do UIA → papel; `None` = não interativo.
#[cfg(any(windows, test))]
fn papel(tipo: i32) -> Option<&'static str> {
    Some(match tipo {
        50000 => "botão",
        50002 => "caixa de seleção",
        50003 => "lista suspensa",
        50004 => "caixa de texto",
        50005 => "link",
        50007 => "item de lista",
        50011 => "item de menu",
        50013 => "opção",
        50015 => "controle deslizante",
        50019 => "aba",
        50024 => "item de árvore",
        50030 => "documento",
        50031 => "botão",
        _ => return None,
    })
}

/// O elemento, se serve para clicar. De campo de senha não sai nem o nome.
#[cfg(any(windows, test))]
#[allow(
    clippy::too_many_arguments,
    reason = "são as propriedades lidas, uma a uma"
)]
fn montar(
    tipo: i32,
    nome: &str,
    senha: bool,
    habilitado: bool,
    x: i32,
    y: i32,
    largura: i32,
    altura: i32,
) -> Option<Elemento> {
    let papel = papel(tipo)?;
    if largura <= 0 || altura <= 0 {
        return None;
    }
    let nome: String = if senha {
        String::new()
    } else {
        nome.split(|c: char| c.is_whitespace() || c.is_control())
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(MAX_NOME)
            .collect()
    };
    if nome.is_empty() && papel != "caixa de texto" && papel != "documento" {
        return None;
    }
    Some(Elemento {
        papel: if senha {
            "senha".to_string()
        } else {
            papel.to_string()
        },
        nome,
        x,
        y,
        largura: largura as u32,
        altura: altura as u32,
        habilitado,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn papel_usa_os_numeros_do_uia() {
        assert_eq!(papel(50000), Some("botão"));
        assert_eq!(papel(50004), Some("caixa de texto"));
        assert_eq!(papel(50020), None, "texto parado não é clicável");
    }

    #[test]
    fn montar_rejeita_retangulo_vazio() {
        assert_eq!(montar(50000, "OK", false, true, 0, 0, 0, 20), None);
        assert_eq!(montar(50000, "OK", false, true, 0, 0, 80, 0), None);
        assert_eq!(montar(50000, "OK", false, true, 0, 0, -1, 20), None);
        assert_eq!(montar(50000, "OK", false, true, 0, 0, 80, -1), None);
    }

    #[test]
    fn montar_rejeita_papel_desconhecido() {
        assert_eq!(montar(50001, "OK", false, true, 0, 0, 80, 20), None);
        assert_eq!(montar(0, "OK", false, true, 0, 0, 80, 20), None);
    }

    #[test]
    fn montar_rejeita_nome_vazio_exceto_texto_e_documento() {
        assert_eq!(montar(50000, "", false, true, 0, 0, 80, 20), None);
        assert_eq!(montar(50005, "", false, true, 0, 0, 80, 20), None);
        assert!(montar(50004, "", false, true, 0, 0, 80, 20).is_some());
        assert!(montar(50030, "", false, true, 0, 0, 80, 20).is_some());
    }

    #[test]
    fn montar_senha_zera_nome_e_muda_papel() {
        let elemento = montar(50004, "segredo", true, true, 10, 20, 80, 20).unwrap();
        assert_eq!(elemento.papel, "senha");
        assert_eq!(elemento.nome, "");
        assert_eq!(elemento.x, 10);
        assert_eq!(elemento.y, 20);
        assert_eq!(elemento.largura, 80);
        assert_eq!(elemento.altura, 20);
        assert!(elemento.habilitado);
    }

    #[test]
    fn montar_normaliza_nome() {
        let elemento = montar(50000, " Salvar\t\n arquivo ", false, true, 0, 0, 80, 20).unwrap();
        assert_eq!(elemento.nome, "Salvar arquivo");
        assert_eq!(elemento.papel, "botão");
    }

    #[test]
    fn montar_corta_nome_em_120_caracteres() {
        let nome = "ã".repeat(200);
        let elemento = montar(50000, &nome, false, true, 0, 0, 80, 20).unwrap();
        assert_eq!(elemento.nome.chars().count(), 120);
    }

    #[test]
    fn montar_preserva_habilitado_e_geometria() {
        let elemento = montar(50005, "Ajuda", false, false, 5, 6, 30, 10).unwrap();
        assert!(!elemento.habilitado);
        assert_eq!(elemento.x, 5);
        assert_eq!(elemento.y, 6);
        assert_eq!(elemento.largura, 30);
        assert_eq!(elemento.altura, 10);
    }
}
