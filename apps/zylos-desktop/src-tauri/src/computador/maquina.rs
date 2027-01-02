//! A máquina de verdade (19.G1): `xcap` para a tela e as janelas, `enigo` para mouse e
//! teclado, e o que cada sistema tem para focar uma janela e reconhecer campo de senha.
//! Atrás de um trait para o servidor ser testado sem mexer no computador.

use super::entrada::FalhaEntrada;
use super::lugares::{self, Area, Lugar};
use super::regras::Janela;

/// Botão do mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Botao {
    Esquerdo,
    Direito,
    Meio,
}

/// A área de trabalho inteira (todos os monitores): imagem e onde ela começa na área de trabalho virtual.
pub struct Tela {
    pub imagem: image::RgbaImage,
    pub origem: (i32, i32),
}

/// Junta as imagens dos monitores numa só, cada uma na sua posição da área de trabalho
/// virtual. A origem é o menor x/y; o espaço sem monitor fica preto.
pub fn compor(partes: Vec<((i32, i32), image::RgbaImage)>) -> Option<Tela> {
    let min_x = partes.iter().map(|((x, _), _)| *x).min()?;
    let min_y = partes.iter().map(|((_, y), _)| *y).min()?;
    let max_x = partes
        .iter()
        .map(|((x, _), i)| *x + i.width() as i32)
        .max()?;
    let max_y = partes
        .iter()
        .map(|((_, y), i)| *y + i.height() as i32)
        .max()?;
    let mut imagem = image::RgbaImage::from_pixel(
        (max_x - min_x) as u32,
        (max_y - min_y) as u32,
        image::Rgba([0, 0, 0, 255]),
    );
    for ((x, y), parte) in &partes {
        image::imageops::replace(&mut imagem, parte, (x - min_x) as i64, (y - min_y) as i64);
    }
    Some(Tela {
        imagem,
        origem: (min_x, min_y),
    })
}

/// Tamanho (largura, altura) e origem da área de trabalho inteira.
pub type Geometria = ((u32, u32), (i32, i32));

pub trait Maquina: Send + Sync {
    fn janelas(&self) -> Result<Vec<Janela>, String>;
    fn tela(&self) -> Result<Tela, String>;
    /// Largura, altura e origem da área de trabalho inteira, sem capturar.
    fn geometria(&self) -> Result<Geometria, String>;
    fn clicar(&self, x: i32, y: i32, botao: Botao, duplo: bool) -> Result<(), FalhaEntrada>;
    fn rolar(&self, x: i32, y: i32, vertical: i32, horizontal: i32) -> Result<(), FalhaEntrada>;
    fn arrastar(
        &self,
        de: (i32, i32),
        ate: (i32, i32),
        seguir: &dyn Fn() -> bool,
    ) -> Result<(), FalhaEntrada>;
    /// `seguir` é perguntado antes de cada pedaço: um erro dele para a digitação no meio.
    fn digitar(
        &self,
        texto: &str,
        seguir: &dyn Fn() -> Result<(), String>,
    ) -> Result<(), FalhaEntrada>;
    /// A janela da frente agora (`None` quando o sistema não diz).
    fn na_frente(&self) -> Option<u32> {
        None
    }
    /// Até `quantos` caracteres logo antes do cursor de texto do programa em foco, para
    /// conferir o que foi digitado. `None` = não dá para ler, ou é campo de senha.
    fn antes_do_cursor(&self, _janela: &Janela, _quantos: usize) -> Option<String> {
        None
    }
    fn tecla(&self, tecla: &str, modificadores: &[String]) -> Result<(), FalhaEntrada>;
    fn focar(&self, janela: &Janela) -> Result<(), String>;
    /// O foco do teclado está num campo de senha? (`false` quando o sistema não diz.)
    fn campo_senha_em_foco(&self) -> bool;
    /// O texto da área de transferência (`None` = vazia; erro = o que há lá não é texto).
    fn area_ler(&self) -> Result<Option<String>, String> {
        super::area::ler()
    }
    fn area_escrever(&self, texto: &str) -> Result<(), String> {
        super::area::escrever(texto)
    }
    fn area_limpar(&self) -> Result<(), String> {
        super::area::limpar()
    }
    /// Contador que muda a cada escrita na área de transferência.
    fn area_numero(&self) -> u64 {
        super::area::numero()
    }
    /// Abre um programa (e nele um site), sem interpretador de comandos. O nome já vem
    /// conferido e normalizado de [`super::abrir`], e o endereço, do `Url`.
    fn abrir(&self, programa: &str, site: Option<&str>) -> Result<(), FalhaEntrada> {
        sistema::abrir(programa, site)
    }
    /// Este programa existe neste computador?
    fn instalado(&self, programa: &str) -> bool {
        sistema::instalado(programa)
    }
    /// O que este nome abre: o executável ou o aplicativo da Loja. `None` = não achei.
    fn destino(&self, programa: &str) -> Option<String> {
        sistema::destino(programa)
    }
    /// A pessoa está segurando Shift, Ctrl, Alt ou a tecla do sistema agora?
    fn modificador_apertado(&self) -> bool {
        false
    }
    /// Onde o cursor do mouse está agora (`None` quando o sistema não diz).
    fn posicao_mouse(&self) -> Option<(i32, i32)> {
        None
    }
    /// Começa a vigiar o mouse e o teclado físicos: `aviso` é chamado quando a pessoa mexe
    /// (eventos injetados pelo próprio zylos não contam). Sem suporte no sistema, nada faz.
    fn vigiar_pessoa(&self, _aviso: std::sync::Arc<dyn Fn() + Send + Sync>) {}
    /// Solta Ctrl, Alt, Shift, Meta e os três botões do mouse, para nada ficar
    /// pressionado depois de parar.
    fn soltar_tudo(&self) -> Result<(), String>;
    /// Elementos da janela (UIA); a geração identifica a execução do programa.
    fn elementos(
        &self,
        _janela: &Janela,
    ) -> Result<(super::elementos::Geracao, Vec<super::elementos::Elemento>), String> {
        Err("a leitura de elementos não existe neste sistema".into())
    }
    /// Qual execução do programa é dona da janela.
    fn geracao(&self, janela: &Janela) -> Result<super::elementos::Geracao, String> {
        super::uia::geracao(janela.pid)
    }
    /// O texto de uma imagem, pelo leitor do sistema (105.1).
    fn ler_imagem(&self, img: &image::RgbaImage) -> Result<super::leitor::Leitura, String> {
        super::leitor::ler(img)
    }
    /// A área de cada monitor sem a barra de tarefas, o principal primeiro.
    fn areas_uteis(&self) -> Vec<Area> {
        lugares::areas_uteis()
    }
    /// Onde a janela está, para devolver depois.
    fn lugar(&self, janela: u32) -> Result<Lugar, String> {
        lugares::lugar(janela)
    }
    fn mover_janela(&self, janela: u32, destino: Area) -> Result<(), String> {
        lugares::mover(janela, destino)
    }
    fn restaurar_janela(&self, janela: u32, lugar: &Lugar) -> Result<(), String> {
        lugares::restaurar(janela, lugar)
    }
    /// A janela é de um programa aberto como administrador, e o zylos não é? O sistema
    /// ignora, sem avisar, os cliques e as teclas do zylos nela.
    fn de_administrador(&self, janela: &Janela) -> bool {
        lugares::de_administrador(janela.pid)
    }
    /// As janelas que estão noutra área de trabalho virtual: não aparecem em [`Self::janelas`].
    fn noutra_area(&self) -> Vec<Janela> {
        lugares::noutra_area()
            .into_iter()
            .map(|(id, pid, titulo)| {
                let (app, programa, loja) = nomes_do_processo(id, pid, None);
                Janela {
                    id,
                    pid,
                    app,
                    programa,
                    loja,
                    titulo,
                    x: 0,
                    y: 0,
                    largura: 0,
                    altura: 0,
                    foco: false,
                    minimizada: false,
                    atravessa: false,
                    dono: None,
                    z: 0,
                }
            })
            .collect()
    }
}

/// O que se manda de uma vez ao digitar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pedaco<'a> {
    Texto(&'a str),
    Enter,
    Tab,
}

/// Divide o texto e manda cada pedaço. `uma_a_uma` (Windows): cada letra vai sozinha, porque lá
/// o programa pergunta qual é a letra só quando trata a tecla, e a resposta é a da última
/// enviada. Com a frase inteira de uma vez, o Bloco de Notas repetia uma letra no lugar das
/// outras (defeito 330).
fn em_pedacos(
    texto: &str,
    uma_a_uma: bool,
    seguir: &dyn Fn() -> Result<(), String>,
    mut mandar: impl FnMut(Pedaco) -> Result<(), String>,
) -> Result<(), FalhaEntrada> {
    let pedacos: Vec<Pedaco> = if uma_a_uma {
        texto
            .char_indices()
            .filter_map(|(i, c)| match c {
                // Vem sempre com o `\n`, que já é o Enter.
                '\r' => None,
                '\n' => Some(Pedaco::Enter),
                '\t' => Some(Pedaco::Tab),
                _ => texto.get(i..i + c.len_utf8()).map(Pedaco::Texto),
            })
            .collect()
    } else {
        vec![Pedaco::Texto(texto)]
    };
    let total = pedacos.len();
    for (n, pedaco) in pedacos.into_iter().enumerate() {
        if let Err(motivo) = seguir() {
            return Err(if n == 0 {
                FalhaEntrada::nao_enviado(motivo)
            } else {
                FalhaEntrada::incerto(format!(
                    "a digitação parou depois de {n} de {total} caracteres: {motivo}"
                ))
            });
        }
        // Com erro, uma parte do texto pode ter saído.
        mandar(pedaco).map_err(FalhaEntrada::incerto)?;
    }
    Ok(())
}

/// Teclas que o modelo pode pedir.
pub fn tecla_enigo(nome: &str) -> Result<enigo::Key, String> {
    use enigo::Key;
    let n = nome.trim().to_lowercase();
    Ok(match n.as_str() {
        "enter" | "return" => Key::Return,
        "tab" => Key::Tab,
        "esc" | "escape" => Key::Escape,
        "backspace" => Key::Backspace,
        "delete" | "del" => Key::Delete,
        "espaco" | "espaço" | "space" => Key::Space,
        "cima" | "up" => Key::UpArrow,
        "baixo" | "down" => Key::DownArrow,
        "esquerda" | "left" => Key::LeftArrow,
        "direita" | "right" => Key::RightArrow,
        "home" => Key::Home,
        "end" => Key::End,
        "pageup" => Key::PageUp,
        "pagedown" => Key::PageDown,
        "f1" => Key::F1,
        "f2" => Key::F2,
        "f3" => Key::F3,
        "f4" => Key::F4,
        "f5" => Key::F5,
        "f6" => Key::F6,
        "f7" => Key::F7,
        "f8" => Key::F8,
        "f9" => Key::F9,
        "f10" => Key::F10,
        "f11" => Key::F11,
        "f12" => Key::F12,
        _ => {
            let mut cs = n.chars();
            match (cs.next(), cs.next()) {
                (Some(c), None) if c.is_alphanumeric() || c.is_ascii_punctuation() => {
                    Key::Unicode(c)
                }
                _ => return Err(format!("tecla desconhecida: {nome}")),
            }
        }
    })
}

fn modificador(nome: &str) -> Result<enigo::Key, String> {
    use enigo::Key;
    Ok(match nome {
        "ctrl" => Key::Control,
        "alt" => Key::Alt,
        "shift" => Key::Shift,
        "meta" => Key::Meta,
        _ => return Err(format!("modificador desconhecido: {nome}")),
    })
}

/// A combinação que o próprio sistema usa para trocar de janela ou sair da sessão não vale:
/// o agente troca de janela com `focar_janela`, dentro dos apps liberados.
pub fn combinacao_proibida(tecla: &str, modificadores: &[String]) -> Option<&'static str> {
    let t = tecla.trim().to_lowercase();
    let tem = |m: &str| modificadores.iter().any(|x| x == m);
    if tem("alt") && (t == "tab" || t == "f4" || t == "esc") {
        return Some("Alt+Tab, Alt+F4 e Alt+Esc trocam ou fecham janelas fora das regras");
    }
    if tem("meta") {
        return Some("a tecla do sistema (Windows/Cmd) abre coisas fora dos apps liberados");
    }
    if tem("ctrl") && tem("alt") && (t == "delete" || t == "del") {
        return Some("Ctrl+Alt+Del não é para o agente");
    }
    if tem("ctrl") && t == "esc" {
        return Some("Ctrl+Esc abre o menu do sistema");
    }
    None
}

/// `(app, programa, loja)` da janela. A moldura dos aplicativos da Loja não diz qual é o
/// aplicativo: quem diz é o processo de dentro dela (199). Fora do Windows o `app_name` já é o
/// do programa.
fn nomes_da_janela(w: &xcap::Window) -> (String, String, String) {
    nomes_do_processo(
        w.id().unwrap_or(0),
        w.pid().unwrap_or(0),
        Some(w.app_name().unwrap_or_default()),
    )
}

/// Os mesmos nomes, sem a janela do `xcap`. Sem o nome do app, vale o do programa.
fn nomes_do_processo(id: u32, pid: u32, app: Option<String>) -> (String, String, String) {
    #[cfg(windows)]
    {
        let programa = sistema::executavel(pid);
        let app = app.unwrap_or_else(|| programa.clone());
        if !programa.eq_ignore_ascii_case("ApplicationFrameHost.exe") {
            return (app, programa, sistema::nome_na_loja(pid));
        }
        let Some(dentro) = sistema::processo_de_dentro(id, pid) else {
            return (app, programa, String::new());
        };
        let loja = sistema::nome_na_loja(dentro);
        let app = if loja.is_empty() { app } else { loja.clone() };
        (app, sistema::executavel(dentro), loja)
    }
    #[cfg(not(windows))]
    {
        let _ = (id, pid);
        let app = app.unwrap_or_default();
        (app.clone(), app, String::new())
    }
}

/// Os cliques passam para a janela de baixo? Fora do Windows o sistema não diz.
fn atravessa(w: &xcap::Window) -> bool {
    #[cfg(windows)]
    return w.id().is_ok_and(sistema::atravessa);
    #[cfg(not(windows))]
    {
        let _ = w;
        false
    }
}

fn dono(w: &xcap::Window) -> Option<u32> {
    #[cfg(windows)]
    return w.id().ok().and_then(sistema::dono);
    #[cfg(not(windows))]
    {
        let _ = w;
        None
    }
}

/// A implementação de verdade.
///
/// O `Enigo` é aberto a cada ação: no macOS ele não é `Send` (guarda um `CGEventSource`) e
/// não pode ficar numa estrutura dividida entre threads. A trava só põe as ações em fila.
#[derive(Default)]
pub struct Real {
    fila: std::sync::Mutex<()>,
}

impl Real {
    fn com_enigo<T, E: From<String>>(
        &self,
        f: impl FnOnce(&mut enigo::Enigo) -> Result<T, E>,
    ) -> Result<T, E> {
        let _vez = self.fila.lock().unwrap_or_else(|e| e.into_inner());
        let mut e = enigo::Enigo::new(&enigo::Settings::default())
            .map_err(|e| format!("não deu para abrir o teclado e o mouse: {e}"))?;
        f(&mut e)
    }
}

impl Maquina for Real {
    fn janelas(&self) -> Result<Vec<Janela>, String> {
        let ws = xcap::Window::all().map_err(|e| format!("não deu para listar as janelas: {e}"))?;
        Ok(ws
            .iter()
            .filter_map(|w| {
                let (app, programa, loja) = nomes_da_janela(w);
                Some(Janela {
                    id: w.id().ok()?,
                    pid: w.pid().unwrap_or(0),
                    app,
                    programa,
                    loja,
                    titulo: w.title().unwrap_or_default(),
                    x: w.x().unwrap_or(0),
                    y: w.y().unwrap_or(0),
                    largura: w.width().unwrap_or(0),
                    altura: w.height().unwrap_or(0),
                    foco: w.is_focused().unwrap_or(false),
                    minimizada: w.is_minimized().unwrap_or(false),
                    atravessa: atravessa(w),
                    dono: dono(w),
                    z: w.z().unwrap_or(0),
                })
            })
            .collect())
    }

    fn tela(&self) -> Result<Tela, String> {
        let ms = xcap::Monitor::all().map_err(|e| format!("não deu para ler as telas: {e}"))?;
        let mut partes = Vec::new();
        let mut falha = None;
        for m in &ms {
            // Um monitor que falha não derruba o print dos outros.
            match m.capture_image() {
                Ok(imagem) => partes.push(((m.x().unwrap_or(0), m.y().unwrap_or(0)), imagem)),
                Err(e) => falha = Some(format!("não deu para capturar a tela: {e}")),
            }
        }
        compor(partes).ok_or_else(|| falha.unwrap_or_else(|| "nenhuma tela encontrada".to_string()))
    }

    fn geometria(&self) -> Result<Geometria, String> {
        let ms = xcap::Monitor::all().map_err(|e| format!("não deu para ler as telas: {e}"))?;
        let mut min: Option<(i32, i32)> = None;
        let mut max_x = i32::MIN;
        let mut max_y = i32::MIN;
        for m in &ms {
            let (x, y) = (m.x().unwrap_or(0), m.y().unwrap_or(0));
            let w = m.width().map_err(|e| e.to_string())? as i32;
            let h = m.height().map_err(|e| e.to_string())? as i32;
            min = Some(match min {
                Some((a, b)) => (a.min(x), b.min(y)),
                None => (x, y),
            });
            max_x = max_x.max(x + w);
            max_y = max_y.max(y + h);
        }
        let (min_x, min_y) = min.ok_or_else(|| "nenhuma tela encontrada".to_string())?;
        Ok((
            ((max_x - min_x).max(0) as u32, (max_y - min_y).max(0) as u32),
            (min_x, min_y),
        ))
    }

    fn clicar(&self, x: i32, y: i32, botao: Botao, duplo: bool) -> Result<(), FalhaEntrada> {
        use enigo::{Button, Direction, Mouse};
        let b = match botao {
            Botao::Esquerdo => Button::Left,
            Botao::Direito => Button::Right,
            Botao::Meio => Button::Middle,
        };
        self.com_enigo(|e| {
            mover(e, x, y)?;
            // Daqui em diante o botão pode ter saído mesmo com erro.
            for _ in 0..if duplo { 2 } else { 1 } {
                e.button(b, Direction::Click)
                    .map_err(|e| FalhaEntrada::incerto(e.to_string()))?;
            }
            Ok(())
        })
    }

    fn rolar(&self, x: i32, y: i32, vertical: i32, horizontal: i32) -> Result<(), FalhaEntrada> {
        use enigo::Mouse;
        self.com_enigo(|e| {
            mover(e, x, y)?;
            if vertical != 0 {
                e.scroll(vertical, enigo::Axis::Vertical)
                    .map_err(|e| FalhaEntrada::incerto(e.to_string()))?;
            }
            if horizontal != 0 {
                e.scroll(horizontal, enigo::Axis::Horizontal)
                    .map_err(|e| FalhaEntrada::incerto(e.to_string()))?;
            }
            Ok(())
        })
    }

    fn arrastar(
        &self,
        de: (i32, i32),
        ate: (i32, i32),
        seguir: &dyn Fn() -> bool,
    ) -> Result<(), FalhaEntrada> {
        use enigo::{Button, Direction, Mouse};
        use std::time::Duration;
        self.com_enigo(|e| {
            mover(e, de.0, de.1)?;
            if !seguir() {
                return Err("o arrastar parou antes de começar".to_string().into());
            }
            // O botão é sempre solto depois da tentativa de apertar, e daqui em diante toda
            // falha é incerta.
            let resultado = (|| -> Result<(), FalhaEntrada> {
                e.button(Button::Left, Direction::Press)
                    .map_err(|e| FalhaEntrada::incerto(e.to_string()))?;
                std::thread::sleep(Duration::from_millis(60));
                for (x, y) in caminho(de, ate) {
                    if !seguir() {
                        return Err(FalhaEntrada::incerto("o arrastar parou no meio"));
                    }
                    mover(e, x, y).map_err(FalhaEntrada::incerto)?;
                    std::thread::sleep(Duration::from_millis(20));
                }
                if !seguir() {
                    return Err(FalhaEntrada::incerto("o arrastar parou no meio"));
                }
                std::thread::sleep(Duration::from_millis(60));
                Ok(())
            })();
            let solto = e
                .button(Button::Left, Direction::Release)
                .map_err(|e| FalhaEntrada::incerto(e.to_string()));
            resultado.and(solto)
        })
    }

    fn digitar(
        &self,
        texto: &str,
        seguir: &dyn Fn() -> Result<(), String>,
    ) -> Result<(), FalhaEntrada> {
        use enigo::{Direction, Key, Keyboard};
        em_pedacos(texto, cfg!(windows), seguir, |pedaco| {
            // A trava é por pedaço: `seguir` também usa o `Enigo`, para achar o mouse.
            self.com_enigo(|e| {
                match pedaco {
                    Pedaco::Enter => e.key(Key::Return, Direction::Click),
                    Pedaco::Tab => e.key(Key::Tab, Direction::Click),
                    Pedaco::Texto(t) => e.text(t),
                }
                .map_err(|e| e.to_string())
            })?;
            #[cfg(windows)]
            sistema::esperar_a_tecla();
            Ok(())
        })
    }

    fn na_frente(&self) -> Option<u32> {
        #[cfg(windows)]
        {
            sistema::na_frente()
        }
        #[cfg(not(windows))]
        {
            None
        }
    }

    fn antes_do_cursor(&self, janela: &Janela, quantos: usize) -> Option<String> {
        super::uia::antes_do_cursor(janela.pid, quantos)
    }

    fn tecla(&self, tecla: &str, modificadores: &[String]) -> Result<(), FalhaEntrada> {
        use enigo::{Direction, Keyboard};
        let k = tecla_enigo(tecla)?;
        let ms = modificadores
            .iter()
            .map(|m| modificador(m))
            .collect::<Result<Vec<_>, _>>()?;
        self.com_enigo(|e| {
            let mut apertados = Vec::new();
            let mut r = Ok(());
            for m in &ms {
                // Entra na lista antes: mesmo com erro ele pode ter ficado apertado.
                apertados.push(*m);
                // Só modificador não faz nada no aplicativo: a tecla em si não saiu.
                if let Err(erro) = e.key(*m, Direction::Press) {
                    r = Err(FalhaEntrada::nao_enviado(erro.to_string()));
                    break;
                }
            }
            if r.is_ok() {
                r = e
                    .key(k, Direction::Click)
                    .map_err(|e| FalhaEntrada::incerto(e.to_string()));
            }
            // Solta os modificadores mesmo se a tecla falhar.
            for m in apertados.iter().rev() {
                let _ = e.key(*m, Direction::Release);
            }
            r
        })
    }

    fn focar(&self, janela: &Janela) -> Result<(), String> {
        sistema::focar(janela)
    }

    fn campo_senha_em_foco(&self) -> bool {
        sistema::campo_senha_em_foco()
    }

    fn modificador_apertado(&self) -> bool {
        sistema::modificador_apertado()
    }

    fn vigiar_pessoa(&self, aviso: std::sync::Arc<dyn Fn() + Send + Sync>) {
        #[cfg(windows)]
        sistema::vigiar_pessoa(aviso);
        #[cfg(not(windows))]
        let _ = aviso;
    }

    fn posicao_mouse(&self) -> Option<(i32, i32)> {
        use enigo::Mouse;
        self.com_enigo(|e| e.location().map_err(|e| e.to_string()))
            .ok()
    }

    fn elementos(
        &self,
        janela: &Janela,
    ) -> Result<(super::elementos::Geracao, Vec<super::elementos::Elemento>), String> {
        super::uia::ler(janela.id, janela.pid)
    }

    fn soltar_tudo(&self) -> Result<(), String> {
        use enigo::{Button, Direction, Key, Keyboard, Mouse};
        self.com_enigo(|e| {
            // `let _ =`: não importa se já estava solto.
            for k in [Key::Control, Key::Alt, Key::Shift, Key::Meta] {
                let _ = e.key(k, Direction::Release);
            }
            for b in [Button::Left, Button::Right, Button::Middle] {
                let _ = e.button(b, Direction::Release);
            }
            Ok(())
        })
    }
}

#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "API Win32 de janelas e teclado por FFI; cada bloco tem SAFETY"
)]
mod sistema {
    use super::super::regras::{id_da_loja, normalizar};
    use super::{FalhaEntrada, Janela};
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::sync::Mutex;
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        BringWindowToTop, GetForegroundWindow, GetGUIThreadInfo, GetWindow, GetWindowLongW,
        GetWindowTextW, GetWindowThreadProcessId, IsIconic, SetForegroundWindow, ShowWindow,
        SwitchToThisWindow, GUITHREADINFO, GWL_EXSTYLE, GWL_STYLE, GW_OWNER, SW_MINIMIZE,
        SW_RESTORE, WS_EX_LAYERED, WS_EX_TRANSPARENT,
    };

    /// `ES_PASSWORD` dos controles de edição do Win32.
    const ES_PASSWORD: i32 = 0x0020;

    /// Se os cliques passam para a janela de baixo: `WS_EX_LAYERED` e
    /// `WS_EX_TRANSPARENT` juntos em `GWL_EXSTYLE`.
    pub fn atravessa(id: u32) -> bool {
        let os_dois = WS_EX_LAYERED | WS_EX_TRANSPARENT;
        // SAFETY: só lê o estilo; com um HWND velho devolve 0.
        let estilo = unsafe { GetWindowLongW(id as usize as HWND, GWL_EXSTYLE) } as u32;
        estilo & os_dois == os_dois
    }

    /// A janela dona, se houver: a página de onde saiu um "Localizar" ou um
    /// "Salvar como". Nulo quando não tem dona.
    pub fn dono(id: u32) -> Option<u32> {
        // SAFETY: só lê o dono; com um HWND velho devolve nulo.
        let dono = unsafe { GetWindow(id as usize as HWND, GW_OWNER) };
        (!dono.is_null()).then_some(dono as usize as u32)
    }

    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
    };

    pub use mao::vigiar_pessoa;

    /// F67.1: ganchos de baixo nível do mouse e do teclado físicos.
    mod mao {
        use std::sync::{Arc, Mutex, OnceLock};
        use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            CallNextHookEx, GetMessageW, SetWindowsHookExW, HC_ACTION, KBDLLHOOKSTRUCT,
            LLKHF_INJECTED, LLMHF_INJECTED, MSG, MSLLHOOKSTRUCT, WH_KEYBOARD_LL, WH_MOUSE_LL,
            WM_KEYDOWN, WM_LBUTTONDOWN, WM_MBUTTONDOWN, WM_MOUSEMOVE, WM_MOUSEWHEEL,
            WM_RBUTTONDOWN, WM_SYSKEYDOWN,
        };

        /// Quantos pixels o mouse físico anda antes de contar como mão da pessoa.
        const FOLGA: i32 = 6;

        static AVISO: OnceLock<Arc<dyn Fn() + Send + Sync>> = OnceLock::new();
        static ULTIMO: Mutex<Option<(i32, i32)>> = Mutex::new(None);

        fn avisar() {
            if let Some(aviso) = AVISO.get() {
                aviso();
            }
        }

        unsafe extern "system" fn mouse(codigo: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
            if codigo == HC_ACTION as i32 {
                // SAFETY: com HC_ACTION o sistema passa em lparam um MSLLHOOKSTRUCT válido.
                let info = unsafe { &*(lparam as *const MSLLHOOKSTRUCT) };
                if info.flags & LLMHF_INJECTED == 0 {
                    match wparam as u32 {
                        WM_MOUSEMOVE => {
                            let (x, y) = (info.pt.x, info.pt.y);
                            let andou = {
                                let mut u = ULTIMO.lock().unwrap_or_else(|e| e.into_inner());
                                let andou = u.is_some_and(|(px, py)| {
                                    (x - px).abs() > FOLGA || (y - py).abs() > FOLGA
                                });
                                *u = Some((x, y));
                                andou
                            };
                            if andou {
                                avisar();
                            }
                        }
                        WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_MOUSEWHEEL => {
                            avisar()
                        }
                        _ => {}
                    }
                }
            }
            // SAFETY: repassa o evento ao próximo gancho; hhk nulo é aceito.
            unsafe { CallNextHookEx(std::ptr::null_mut(), codigo, wparam, lparam) }
        }

        unsafe extern "system" fn teclado(codigo: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
            if codigo == HC_ACTION as i32 {
                // SAFETY: com HC_ACTION o sistema passa em lparam um KBDLLHOOKSTRUCT válido.
                let info = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
                if info.flags & LLKHF_INJECTED == 0
                    && matches!(wparam as u32, WM_KEYDOWN | WM_SYSKEYDOWN)
                {
                    avisar();
                }
            }
            // SAFETY: repassa o evento ao próximo gancho; hhk nulo é aceito.
            unsafe { CallNextHookEx(std::ptr::null_mut(), codigo, wparam, lparam) }
        }

        /// Vigia mouse e teclado físicos numa thread própria e chama `aviso` quando a pessoa
        /// mexe: mouse andou mais de 6 px, botão apertado, rolagem ou tecla. Eventos injetados
        /// (o próprio zylos, `SendInput`) são ignorados. Chamar de novo não instala outra vez.
        pub fn vigiar_pessoa(aviso: Arc<dyn Fn() + Send + Sync>) {
            if AVISO.set(aviso).is_err() {
                return;
            }
            let r = std::thread::Builder::new()
                .name("zylos-mao-da-pessoa".into())
                .spawn(|| {
                    // SAFETY: ganchos globais de baixo nível (thread 0) com funções de
                    // assinatura HOOKPROC; o laço de mensagens abaixo os mantém vivos.
                    let (m, t) = unsafe {
                        (
                            SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), std::ptr::null_mut(), 0),
                            SetWindowsHookExW(
                                WH_KEYBOARD_LL,
                                Some(teclado),
                                std::ptr::null_mut(),
                                0,
                            ),
                        )
                    };
                    if m.is_null() || t.is_null() {
                        tracing::warn!(
                            "controle do computador: ganchos do mouse/teclado não instalados"
                        );
                    }
                    // SAFETY: MSG zerado é válido; GetMessageW só escreve nele.
                    unsafe {
                        let mut msg: MSG = std::mem::zeroed();
                        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {}
                    }
                });
            if let Err(e) = r {
                tracing::warn!("controle do computador: sem vigia da mão da pessoa: {e}");
            }
        }
    }

    pub fn modificador_apertado() -> bool {
        // SAFETY: GetAsyncKeyState só lê o estado do teclado; um código inválido só devolve 0.
        [VK_SHIFT, VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN]
            .into_iter()
            .any(|vk| unsafe { GetAsyncKeyState(i32::from(vk)) } as u16 & 0x8000 != 0)
    }

    /// O processo do aplicativo dentro da moldura `janela`, que é do processo `moldura`: o dono
    /// da `CoreWindow` filha. `None` quando ela não está lá (aplicativo minimizado).
    pub fn processo_de_dentro(janela: u32, moldura: u32) -> Option<u32> {
        use windows_sys::Win32::Foundation::{BOOL, LPARAM};
        use windows_sys::Win32::UI::WindowsAndMessaging::{EnumChildWindows, GetClassNameW};
        struct Busca {
            moldura: u32,
            achado: Option<u32>,
        }
        // SAFETY: `EnumChildWindows` chama só durante a chamada abaixo, com o `Busca` dela.
        unsafe extern "system" fn ver(filha: HWND, busca: LPARAM) -> BOOL {
            let busca = &mut *(busca as *mut Busca);
            let mut classe = [0u16; 64];
            let n = GetClassNameW(filha, classe.as_mut_ptr(), classe.len() as i32).max(0);
            if String::from_utf16_lossy(&classe[..n as usize]) != "Windows.UI.Core.CoreWindow" {
                return 1;
            }
            let mut pid = 0;
            GetWindowThreadProcessId(filha, &mut pid);
            if pid == 0 || pid == busca.moldura {
                return 1;
            }
            busca.achado = Some(pid);
            0
        }
        let mut busca = Busca {
            moldura,
            achado: None,
        };
        // SAFETY: `busca` vive até a enumeração acabar, e só ela o usa enquanto isso.
        unsafe {
            EnumChildWindows(
                janela as usize as HWND,
                Some(ver),
                &mut busca as *mut Busca as LPARAM,
            );
        }
        busca.achado
    }

    /// O id de aplicativo da Loja do processo, dito pelo Windows. `None` = não é da Loja.
    fn id_do_processo(pid: u32) -> Option<String> {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
        use windows_sys::Win32::System::Threading::{
            OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
        };
        let mut id = [0u16; 512];
        let mut n = id.len() as u32;
        // SAFETY: o buffer e o tamanho dele vão juntos, e o processo aberto é fechado aqui.
        let erro = unsafe {
            let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if p.is_null() {
                return None;
            }
            let erro = GetApplicationUserModelId(p, &mut n, id.as_mut_ptr());
            CloseHandle(p);
            erro
        };
        // O tamanho devolvido conta o zero do fim.
        let id = String::from_utf16_lossy(id.get(..(n as usize).checked_sub(1)?)?);
        (erro == 0 && id_da_loja(&id)).then_some(id)
    }

    /// Nome mostrado do aplicativo da Loja deste processo ("Calculadora"); vazio se não é um.
    pub fn nome_na_loja(pid: u32) -> String {
        static NOMES: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());
        let Some(id) = id_do_processo(pid) else {
            return String::new();
        };
        let guardados = || NOMES.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(nome) = guardados().get(&id) {
            return nome.clone();
        }
        let caminho = format!(r"shell:AppsFolder\{id}");
        let Some(nome) = com_shell(move || nome_do_caminho(&caminho)) else {
            return String::new();
        };
        guardados().insert(id, nome.clone());
        nome
    }

    fn nome_do_caminho(caminho: &str) -> Option<String> {
        use windows::Win32::System::Com::IBindCtx;
        use windows::Win32::UI::Shell::{
            IShellItem, SHCreateItemFromParsingName, SIGDN_NORMALDISPLAY,
        };
        // SAFETY: o texto termina em zero e vive até a chamada acabar.
        let item: IShellItem = unsafe {
            SHCreateItemFromParsingName(&windows::core::HSTRING::from(caminho), None::<&IBindCtx>)
        }
        .ok()?;
        nome_do_item(&item, SIGDN_NORMALDISPLAY)
    }

    /// Nome do arquivo executável do processo (`EXCEL.EXE`), sem a pasta; vazio se o Windows não
    /// deixar ver.
    pub fn executavel(pid: u32) -> String {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{
            OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
        };
        // O maior caminho que o Windows aceita.
        let mut nome = vec![0u16; 32_768];
        let mut n = nome.len() as u32;
        // SAFETY: o buffer e o tamanho dele vão juntos, e o processo aberto é fechado aqui.
        let ok = unsafe {
            let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if p.is_null() {
                return String::new();
            }
            let ok = QueryFullProcessImageNameW(p, 0, nome.as_mut_ptr(), &mut n);
            CloseHandle(p);
            ok
        };
        if ok == 0 {
            return String::new();
        }
        let caminho = String::from_utf16_lossy(&nome[..n as usize]);
        caminho.rsplit('\\').next().unwrap_or_default().to_string()
    }

    fn largo(t: &std::ffi::OsStr) -> Vec<u16> {
        use std::os::windows::ffi::OsStrExt;
        t.encode_wide().chain(Some(0)).collect()
    }

    /// `C:\Windows\System32` e `C:\Windows`, perguntados ao sistema (não ao ambiente).
    fn pastas_do_windows() -> Vec<PathBuf> {
        use windows_sys::Win32::System::SystemInformation::{
            GetSystemDirectoryW, GetWindowsDirectoryW,
        };
        let ler = |f: unsafe extern "system" fn(*mut u16, u32) -> u32| {
            let mut buf = [0u16; 512];
            // SAFETY: o buffer e o tamanho dele vão juntos.
            let n = unsafe { f(buf.as_mut_ptr(), buf.len() as u32) } as usize;
            (n > 0 && n < buf.len()).then(|| PathBuf::from(String::from_utf16_lossy(&buf[..n])))
        };
        [ler(GetSystemDirectoryW), ler(GetWindowsDirectoryW)]
            .into_iter()
            .flatten()
            .collect()
    }

    /// Onde o instalador do programa registrou o executável (`App Paths`).
    fn registrado(programa: &str) -> Option<PathBuf> {
        use windows_sys::Win32::System::Registry::{
            RegGetValueW, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ,
        };
        let chave = largo(std::ffi::OsStr::new(&format!(
            "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths\\{programa}.exe"
        )));
        [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER]
            .into_iter()
            .find_map(|raiz| {
                let mut buf = [0u16; 1024];
                let mut bytes = (buf.len() * 2) as u32;
                // Um valor com %VARIÁVEL% chega já expandido, como texto comum. Pedir também
                // EXPAND_SZ sem NOEXPAND faz a chamada falhar sempre.
                // SAFETY: a chave termina em zero; o buffer e o tamanho dele vão juntos.
                let r = unsafe {
                    RegGetValueW(
                        raiz,
                        chave.as_ptr(),
                        std::ptr::null(),
                        RRF_RT_REG_SZ,
                        std::ptr::null_mut(),
                        buf.as_mut_ptr().cast(),
                        &mut bytes,
                    )
                };
                if r != 0 {
                    return None;
                }
                let t = String::from_utf16_lossy(&buf[..bytes as usize / 2]);
                let p = PathBuf::from(t.trim_end_matches('\0').trim().trim_matches('"'));
                (p.is_absolute() && p.is_file()).then_some(p)
            })
    }

    /// O atalho do menu Iniciar com este nome.
    fn no_menu_iniciar(programa: &str) -> Option<PathBuf> {
        let mut pastas: Vec<(PathBuf, u8)> = ["ProgramData", "APPDATA"]
            .into_iter()
            .filter_map(std::env::var_os)
            .map(|p| {
                let menu = PathBuf::from(p).join(r"Microsoft\Windows\Start Menu\Programs");
                (menu, 0)
            })
            .collect();
        while let Some((pasta, nivel)) = pastas.pop() {
            for e in std::fs::read_dir(pasta).into_iter().flatten().flatten() {
                let p = e.path();
                if p.is_dir() {
                    if nivel < 4 {
                        pastas.push((p, nivel + 1));
                    }
                    continue;
                }
                let atalho = p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk"));
                let nome = p.file_stem().unwrap_or_default().to_string_lossy();
                if atalho && normalizar(&nome) == programa {
                    return Some(p);
                }
            }
        }
        None
    }

    /// O caminho completo do programa. Procurar só pelo nome (como o `PATH`) poderia achar um
    /// executável plantado numa pasta qualquer.
    fn achar(programa: &str) -> Option<PathBuf> {
        pastas_do_windows()
            .into_iter()
            .map(|p| p.join(format!("{programa}.exe")))
            .find(|p| p.is_file())
            .or_else(|| registrado(programa))
            .or_else(|| no_menu_iniciar(programa))
            .or_else(|| na_lista_de_apps(programa))
    }

    pub fn instalado(programa: &str) -> bool {
        achar(programa).is_some()
    }

    /// O executável, o alvo do atalho ou o id da Loja; vazio no atalho que não dá para ler.
    pub fn destino(programa: &str) -> Option<String> {
        let caminho = achar(programa)?;
        if caminho
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("lnk"))
        {
            return Some(alvo_do_atalho(caminho).unwrap_or_default());
        }
        Some(caminho.to_string_lossy().into_owned())
    }

    /// Para onde aponta um atalho `.lnk`. Vazio no atalho para uma pasta do sistema.
    fn alvo_do_atalho(atalho: PathBuf) -> Option<String> {
        use windows::core::{Interface, HSTRING};
        use windows::Win32::System::Com::{
            CoCreateInstance, IPersistFile, CLSCTX_INPROC_SERVER, STGM_READ,
        };
        use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
        com_shell(move || {
            let mut alvo = [0u16; 1024];
            // SAFETY: COM já iniciado nesta thread, de onde os objetos não saem; o caminho
            // termina em zero e o buffer vai com o tamanho dele.
            unsafe {
                let link: IShellLinkW =
                    CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
                let arquivo: IPersistFile = link.cast().ok()?;
                arquivo
                    .Load(&HSTRING::from(atalho.as_os_str()), STGM_READ)
                    .ok()?;
                link.GetPath(&mut alvo, std::ptr::null_mut(), 0).ok()?;
            }
            let fim = alvo.iter().position(|c| *c == 0)?;
            Some(String::from_utf16_lossy(&alvo[..fim]))
        })
    }

    /// O aplicativo da Loja que a pessoa vê com este nome (a Calculadora não tem .exe nem
    /// atalho .lnk), como `shell:AppsFolder\{id}`. Só ids com `!`: os programas comuns têm
    /// outros caminhos.
    fn na_lista_de_apps(programa: &str) -> Option<PathBuf> {
        let programa = programa.to_string();
        com_shell(move || buscar_na_lista(&programa))
    }

    /// Roda uma pergunta ao shell numa thread própria, com COM iniciado, e espera até 5 s.
    fn com_shell<T: Send + 'static>(
        pergunta: impl FnOnce() -> Option<T> + Send + 'static,
    ) -> Option<T> {
        use windows::Win32::System::Com::{
            CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED,
        };
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            // SAFETY: thread própria; a pergunta solta os objetos COM antes de voltar.
            let iniciou = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
            let resposta = pergunta();
            if iniciou {
                // SAFETY: par do CoInitializeEx que deu certo nesta thread.
                unsafe { CoUninitialize() };
            }
            let _ = tx.send(resposta);
        });
        rx.recv_timeout(std::time::Duration::from_secs(5))
            .ok()
            .flatten()
    }

    fn nome_do_item(
        item: &windows::Win32::UI::Shell::IShellItem,
        qual: windows::Win32::UI::Shell::SIGDN,
    ) -> Option<String> {
        // SAFETY: o texto é do shell, terminado em zero, e liberado uma vez só.
        unsafe {
            let p = item.GetDisplayName(qual).ok()?;
            let texto = p.to_string().ok();
            windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const _));
            texto
        }
    }

    fn buscar_na_lista(programa: &str) -> Option<PathBuf> {
        use windows::Win32::System::Com::IBindCtx;
        use windows::Win32::UI::Shell::{
            BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, SHGetKnownFolderItem,
            KF_FLAG_DEFAULT, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
        };
        // SAFETY: os argumentos são constantes do Windows; as interfaces se soltam sozinhas.
        let lista: IEnumShellItems = unsafe {
            let pasta: IShellItem =
                SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None).ok()?;
            pasta
                .BindToHandler(None::<&IBindCtx>, &BHID_EnumItems)
                .ok()?
        };
        loop {
            let mut item = [None];
            // SAFETY: a fatia tem lugar para um item, o que se pede.
            unsafe { lista.Next(&mut item, None) }.ok()?;
            // No fim da lista não vem erro, vem vazio.
            let item = item[0].take()?;
            if nome_do_item(&item, SIGDN_NORMALDISPLAY).is_none_or(|n| normalizar(&n) != programa) {
                continue;
            }
            if let Some(id) =
                nome_do_item(&item, SIGDN_PARENTRELATIVEPARSING).filter(|id| id_da_loja(id))
            {
                return Some(PathBuf::from(format!(r"shell:AppsFolder\{id}")));
            }
        }
    }

    pub fn abrir(programa: &str, site: Option<&str>) -> Result<(), FalhaEntrada> {
        let caminho = achar(programa).ok_or_else(|| {
            FalhaEntrada::nao_enviado(format!("não achei \"{programa}\" neste computador"))
        })?;
        let caminho = largo(caminho.as_os_str());
        let site = site.map(|s| largo(std::ffi::OsStr::new(s)));
        let (tx, rx) = std::sync::mpsc::channel();
        // Thread própria: o ShellExecute pede COM de uma thread só.
        std::thread::spawn(move || {
            let _ = tx.send(executar(&caminho, site.as_deref()));
        });
        match rx.recv_timeout(std::time::Duration::from_secs(10)) {
            Ok(codigo) if codigo > 32 => Ok(()),
            Ok(codigo) => Err(FalhaEntrada::nao_enviado(format!(
                "o Windows não abriu \"{programa}\" (código {codigo})"
            ))),
            Err(_) => Err(FalhaEntrada::incerto(format!(
                "o Windows não respondeu ao abrir \"{programa}\""
            ))),
        }
    }

    /// `ShellExecuteW`; acima de 32 deu certo.
    fn executar(caminho: &[u16], site: Option<&[u16]>) -> isize {
        use windows_sys::Win32::System::Com::{
            CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
        };
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        // SAFETY: a thread é nova; os textos terminam em zero e vivem até a chamada acabar. O
        // COM só é desfeito se foi iniciado aqui.
        unsafe {
            let modo = (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32;
            let iniciou = CoInitializeEx(std::ptr::null(), modo) >= 0;
            let r = ShellExecuteW(
                std::ptr::null_mut(),
                std::ptr::null(),
                caminho.as_ptr(),
                site.map_or(std::ptr::null(), <[u16]>::as_ptr),
                std::ptr::null(),
                SW_SHOWNORMAL,
            ) as isize;
            if iniciou {
                CoUninitialize();
            }
            r
        }
    }

    /// Põe o cursor em `(x, y)` da área de trabalho virtual (qualquer monitor).
    pub fn mover_mouse(x: i32, y: i32) -> Result<(), String> {
        use windows_sys::Win32::Foundation::POINT;
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            SendInput, INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_MOVE,
            MOUSEEVENTF_VIRTUALDESK, MOUSEINPUT,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetCursorPos, GetSystemMetrics, SetCursorPos, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN,
            SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
        };
        // SAFETY: GetSystemMetrics só recebe um inteiro.
        let (ox, oy, largura, altura) = unsafe {
            (
                GetSystemMetrics(SM_XVIRTUALSCREEN),
                GetSystemMetrics(SM_YVIRTUALSCREEN),
                GetSystemMetrics(SM_CXVIRTUALSCREEN),
                GetSystemMetrics(SM_CYVIRTUALSCREEN),
            )
        };
        let entrada = INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: super::absoluto(x, ox, largura),
                    dy: super::absoluto(y, oy, altura),
                    mouseData: 0,
                    dwFlags: MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK,
                    time: 0,
                    dwExtraInfo: enigo::EVENT_MARKER as usize,
                },
            },
        };
        // SAFETY: um INPUT válido, vivo durante a chamada, com o tamanho dele.
        if unsafe { SendInput(1, &entrada, std::mem::size_of::<INPUT>() as i32) } != 1 {
            return Err(format!("não deu para levar o mouse a ({x},{y})"));
        }
        // O Windows processa a entrada depois que a chamada volta: espera o cursor chegar.
        for _ in 0..50 {
            let mut p = POINT { x: 0, y: 0 };
            // SAFETY: GetCursorPos escreve num POINT nosso.
            if unsafe { GetCursorPos(&mut p) } != 0 && (p.x, p.y) == (x, y) {
                return Ok(());
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        // SAFETY: SetCursorPos só recebe dois inteiros; o sistema limita o ponto às telas.
        if unsafe { SetCursorPos(x, y) } == 0 {
            return Err(format!("não deu para levar o mouse a ({x},{y})"));
        }
        Ok(())
    }

    pub fn focar(j: &Janela) -> Result<(), String> {
        use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
        let hwnd = j.id as usize as HWND;
        // SAFETY: chamadas Win32 com um HWND vindo da lista de janelas; um HWND velho só faz
        // as funções falharem. O AttachThreadInput é desfeito antes de sair.
        unsafe {
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            }
            let na_frente = || GetForegroundWindow() == hwnd;
            for tentativa in 0..3 {
                if na_frente() {
                    return Ok(());
                }
                // O Windows só deixa um processo em segundo plano trocar o foco se ele dividir
                // a fila de entrada de quem está na frente, ou logo depois de uma entrada: as
                // tentativas usam as duas coisas (o Alt solto é o truque do Gerenciador de
                // Tarefas).
                if tentativa > 0 {
                    use enigo::{Direction, Key, Keyboard};
                    if let Ok(mut e) = enigo::Enigo::new(&enigo::Settings::default()) {
                        let _ = e.key(Key::Alt, Direction::Click);
                    }
                }
                let frente = GetForegroundWindow();
                let minha = GetCurrentThreadId();
                let dela = if frente.is_null() {
                    0
                } else {
                    GetWindowThreadProcessId(frente, std::ptr::null_mut())
                };
                let juntou = dela != 0 && dela != minha && AttachThreadInput(minha, dela, 1) != 0;
                BringWindowToTop(hwnd);
                SetForegroundWindow(hwnd);
                if juntou {
                    AttachThreadInput(minha, dela, 0);
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            if na_frente() {
                return Ok(());
            }
            // Último recurso: minimizar e restaurar ativa a janela, e o SwitchToThisWindow é o
            // que o próprio Alt+Tab usa.
            ShowWindow(hwnd, SW_MINIMIZE);
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
            if !na_frente() {
                SwitchToThisWindow(hwnd, 1);
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
            if na_frente() {
                Ok(())
            } else {
                let frente = GetForegroundWindow();
                let mut buf = [0u16; 256];
                let n = GetWindowTextW(frente, buf.as_mut_ptr(), buf.len() as i32);
                // O título da janela da frente fica só no log desta máquina (pode ser de um
                // banco); o modelo recebe a recusa sem ele.
                tracing::warn!(
                    "não deu para focar \"{}\"; na frente: {:?} \"{}\"",
                    j.titulo,
                    frente,
                    String::from_utf16_lossy(&buf[..n.max(0) as usize])
                );
                Err(format!("o Windows não deixou focar \"{}\"", j.titulo))
            }
        }
    }

    pub fn na_frente() -> Option<u32> {
        // SAFETY: não recebe ponteiro; sem janela na frente devolve nulo.
        let frente = unsafe { GetForegroundWindow() };
        (!frente.is_null()).then_some(frente as usize as u32)
    }

    /// Dá ao programa em foco tempo de tratar a tecla que acabou de sair. A mensagem vazia só
    /// volta quando ele está atendendo: se ele engasga, a próxima letra espera (até 1 s).
    pub fn esperar_a_tecla() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SendMessageTimeoutW, SMTO_ABORTIFHUNG, WM_NULL,
        };
        let pausa = || std::thread::sleep(std::time::Duration::from_millis(8));
        pausa();
        // SAFETY: estrutura zerada com o tamanho certo; WM_NULL não leva ponteiro, e uma janela
        // que já fechou só faz a chamada falhar.
        unsafe {
            let frente = GetForegroundWindow();
            let thread = GetWindowThreadProcessId(frente, std::ptr::null_mut());
            let mut info: GUITHREADINFO = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
            let foco = if thread != 0
                && GetGUIThreadInfo(thread, &mut info) != 0
                && !info.hwndFocus.is_null()
            {
                info.hwndFocus
            } else {
                frente
            };
            if !foco.is_null() {
                SendMessageTimeoutW(
                    foco,
                    WM_NULL,
                    0,
                    0,
                    SMTO_ABORTIFHUNG,
                    1_000,
                    std::ptr::null_mut(),
                );
            }
        }
        pausa();
    }

    pub fn campo_senha_em_foco() -> bool {
        // SAFETY: estruturas zeradas com o tamanho certo, como a API pede.
        unsafe {
            let frente = GetForegroundWindow();
            if frente.is_null() {
                return false;
            }
            let thread = GetWindowThreadProcessId(frente, std::ptr::null_mut());
            let mut info: GUITHREADINFO = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
            if GetGUIThreadInfo(thread, &mut info) == 0 || info.hwndFocus.is_null() {
                return false;
            }
            GetWindowLongW(info.hwndFocus, GWL_STYLE) & ES_PASSWORD != 0
        }
    }
}

/// Começa o programa fora do Windows, sem esperar ele acabar.
#[cfg(not(windows))]
fn comecar(mut comando: std::process::Command, programa: &str) -> Result<(), FalhaEntrada> {
    use std::process::Stdio;
    let mut filho = comando
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| {
            FalhaEntrada::nao_enviado(format!("não deu para abrir \"{programa}\": {e}"))
        })?;
    // Alguém precisa recolher o processo quando ele acabar.
    std::thread::spawn(move || filho.wait());
    Ok(())
}

#[cfg(target_os = "macos")]
mod sistema {
    use super::{FalhaEntrada, Janela};

    pub fn instalado(programa: &str) -> bool {
        std::process::Command::new("open")
            .args(["-R", "-a", programa])
            .status()
            .is_ok_and(|s| s.success())
    }

    pub fn destino(programa: &str) -> Option<String> {
        Some(programa.to_string())
    }

    pub fn abrir(programa: &str, site: Option<&str>) -> Result<(), FalhaEntrada> {
        let mut c = std::process::Command::new("open");
        c.args(["-a", programa]).args(site);
        super::comecar(c, programa)
    }

    pub fn focar(j: &Janela) -> Result<(), String> {
        let script = format!(
            "tell application \"System Events\" to set frontmost of (first process whose unix id is {}) to true",
            j.pid
        );
        let ok = std::process::Command::new("osascript")
            .args(["-e", &script])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            Ok(())
        } else {
            Err(format!(
                "o macOS não deixou focar \"{}\" (permissão de Acessibilidade?)",
                j.titulo
            ))
        }
    }

    pub fn campo_senha_em_foco() -> bool {
        // O macOS liga a "entrada segura" em campos de senha: nada digitado chega lá.
        false
    }

    pub fn modificador_apertado() -> bool {
        // sem leitura do teclado físico aqui
        false
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
mod sistema {
    use super::{FalhaEntrada, Janela};

    /// O programa numa das pastas de programas do sistema.
    fn achar(programa: &str) -> Option<std::path::PathBuf> {
        ["/usr/local/bin", "/usr/bin", "/bin", "/snap/bin"]
            .into_iter()
            .map(|p| std::path::Path::new(p).join(programa))
            .find(|p| p.is_file())
    }

    pub fn instalado(programa: &str) -> bool {
        achar(programa).is_some()
    }

    pub fn destino(programa: &str) -> Option<String> {
        achar(programa).map(|p| p.to_string_lossy().into_owned())
    }

    pub fn abrir(programa: &str, site: Option<&str>) -> Result<(), FalhaEntrada> {
        let caminho = achar(programa).ok_or_else(|| {
            FalhaEntrada::nao_enviado(format!("não achei \"{programa}\" neste computador"))
        })?;
        let mut c = std::process::Command::new(caminho);
        c.args(site);
        super::comecar(c, programa)
    }

    pub fn focar(j: &Janela) -> Result<(), String> {
        let id = j.id.to_string();
        for (cmd, args) in [
            ("xdotool", vec!["windowactivate", "--sync", id.as_str()]),
            ("wmctrl", vec!["-i", "-a", &format!("0x{:08x}", j.id)]),
        ] {
            if std::process::Command::new(cmd)
                .args(&args)
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
            {
                return Ok(());
            }
        }
        Err(format!(
            "não deu para focar \"{}\" (instale xdotool ou wmctrl)",
            j.titulo
        ))
    }

    pub fn campo_senha_em_foco() -> bool {
        false
    }

    pub fn modificador_apertado() -> bool {
        // sem leitura do teclado físico aqui
        false
    }
}

/// Põe o mouse no ponto. No Windows o enigo mapeia a posição absoluta só no monitor
/// principal, e o `SetCursorPos` sozinho não chega aos programas que seguem a entrada de
/// ponteiro: o Paint não desenhava (191).
fn mover(e: &mut enigo::Enigo, x: i32, y: i32) -> Result<(), String> {
    #[cfg(windows)]
    {
        let _ = e;
        sistema::mover_mouse(x, y)
    }
    #[cfg(not(windows))]
    enigo::Mouse::move_mouse(e, x, y, enigo::Coordinate::Abs).map_err(|e| e.to_string())
}

/// Pixel `p` na escala 0..=65535 do `SendInput`, arredondado para cima para o Windows voltar
/// ao mesmo pixel quando faz `n * tamanho / 65536`.
#[cfg(any(windows, test))]
fn absoluto(p: i32, origem: i32, tamanho: i32) -> i32 {
    if tamanho <= 0 {
        return 0;
    }
    let t = i64::from(tamanho);
    let p = (i64::from(p) - i64::from(origem)).clamp(0, t - 1);
    ((p * 65536 + t - 1) / t) as i32
}

/// Os 20 pontos do caminho reto de `de` até `ate`, terminando exatamente em `ate`.
fn caminho(de: (i32, i32), ate: (i32, i32)) -> impl Iterator<Item = (i32, i32)> {
    let dx = ate.0 as i64 - de.0 as i64;
    let dy = ate.1 as i64 - de.1 as i64;
    (1..=20).map(move |passo| {
        let p = passo as i64;
        (
            (de.0 as i64 + dx * p / 20) as i32,
            (de.1 as i64 + dy * p / 20) as i32,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absoluto_volta_ao_mesmo_pixel() {
        for (origem, tamanho) in [(0, 1920), (-1920, 3840), (0, 1366)] {
            for p in origem..origem + tamanho {
                let n = absoluto(p, origem, tamanho);
                assert_eq!(n as i64 * tamanho as i64 / 65536, p as i64 - origem as i64);
            }
        }
        assert_eq!(absoluto(0, 0, 0), 0);
        assert_eq!(absoluto(0, 0, -1), 0);
        assert_eq!(absoluto(-1, 0, 1920), 0);
        assert_eq!(absoluto(1920, 0, 1920), absoluto(1919, 0, 1920));
    }

    #[test]
    fn teclas_e_combinacoes() {
        assert_eq!(tecla_enigo("Enter").unwrap(), enigo::Key::Return);
        assert_eq!(tecla_enigo("s").unwrap(), enigo::Key::Unicode('s'));
        assert!(tecla_enigo("tecla-inventada").is_err());
        let v = |m: &[&str]| m.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(combinacao_proibida("tab", &v(&["alt"])).is_some());
        assert!(combinacao_proibida("r", &v(&["meta"])).is_some());
        assert!(combinacao_proibida("delete", &v(&["ctrl", "alt"])).is_some());
        assert!(combinacao_proibida("s", &v(&["ctrl"])).is_none());
        assert!(combinacao_proibida("enter", &[]).is_none());
    }

    #[test]
    fn caminho_termina_em_ate_com_20_pontos() {
        let pontos: Vec<_> = caminho((-10, -5), (30, 15)).collect();
        assert_eq!(pontos.len(), 20);
        assert_eq!(*pontos.last().unwrap(), (30, 15));
        assert_eq!(pontos[0], (-8, -4));
    }

    #[test]
    fn digitar_no_windows_manda_uma_letra_por_vez_e_para_no_meio() {
        let ver = |texto: &str, uma: bool, para_em: usize| {
            let vistos = std::cell::RefCell::new(Vec::new());
            let r = em_pedacos(
                texto,
                uma,
                &|| {
                    if vistos.borrow().len() >= para_em {
                        return Err("a janela mudou".into());
                    }
                    Ok(())
                },
                |p| {
                    vistos.borrow_mut().push(match p {
                        Pedaco::Texto(t) => t.to_string(),
                        outro => format!("{outro:?}"),
                    });
                    Ok(())
                },
            );
            (vistos.into_inner(), r)
        };
        let (v, r) = ver("é 😀\r\nb\t", true, 99);
        assert_eq!(v, ["é", " ", "😀", "Enter", "b", "Tab"]);
        assert!(r.is_ok());
        assert_eq!(ver("a\nb", false, 99).0, ["a\nb"]);

        let (v, r) = ver("abc", true, 2);
        assert_eq!(v, ["a", "b"]);
        let e = r.unwrap_err();
        assert_eq!(e.estado, super::super::entrada::EstadoEntrada::Incerto);
        assert!(e.erro.contains("2 de 3"), "{}", e.erro);
        // Parou antes da primeira letra: nada saiu.
        assert_eq!(
            ver("abc", true, 0).1.unwrap_err().estado,
            super::super::entrada::EstadoEntrada::NaoEnviado
        );
    }

    #[test]
    fn compor_junta_os_monitores_nas_posicoes() {
        let branco = image::RgbaImage::from_pixel(100, 50, image::Rgba([255, 255, 255, 255]));
        let vermelho = image::RgbaImage::from_pixel(80, 60, image::Rgba([255, 0, 0, 255]));
        let t = compor(vec![((0, 0), branco), ((-80, -10), vermelho)]).unwrap();
        assert_eq!(t.origem, (-80, -10));
        assert_eq!(t.imagem.dimensions(), (180, 60));
        assert_eq!(t.imagem.get_pixel(0, 0).0, [255, 0, 0, 255]);
        assert_eq!(t.imagem.get_pixel(85, 15).0, [255, 255, 255, 255]);
        assert_eq!(t.imagem.get_pixel(85, 5).0, [0, 0, 0, 255]);
        assert!(compor(vec![]).is_none());
    }
}
