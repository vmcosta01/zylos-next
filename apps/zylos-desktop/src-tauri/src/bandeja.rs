//! Ícone na bandeja do sistema (F19.B1).
//!
//! Três estados do ícone (tudo em dia, trabalhando, precisa de você), dica com o número de
//! pedidos esperando e menu: "Abrir Zylos", "Aprovações pendentes (N)" com as 5 mais recentes
//! (clicar abre o cartão), "Abrir pasta de dados" e "Sair". Clique esquerdo abre a janela.
//! O menu é refeito sempre que o painel do gateway muda ([`atualizar`]).

use tauri::image::Image;
use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Runtime};

use crate::eventos::{Icone, Painel};

pub const ID: &str = "principal";

const ICONE_OK: &[u8] = include_bytes!("../icons/bandeja/ok.png");
const ICONE_TRABALHANDO: &[u8] = include_bytes!("../icons/bandeja/trabalhando.png");
const ICONE_ATENCAO: &[u8] = include_bytes!("../icons/bandeja/atencao.png");

fn imagem(i: Icone) -> Option<Image<'static>> {
    let bytes = match i {
        Icone::Ok => ICONE_OK,
        Icone::Trabalhando => ICONE_TRABALHANDO,
        Icone::PrecisaDeVoce => ICONE_ATENCAO,
    };
    Image::from_bytes(bytes).ok()
}

/// Identificador do item de menu de uma pendência: `pend:<destino>:<execucao_id>`.
pub fn id_pendencia(tipo: &str, execucao_id: &str) -> String {
    let destino = if tipo == "pergunta" {
        "execucao"
    } else {
        "aprovacoes"
    };
    format!("pend:{destino}:{execucao_id}")
}

/// Identificador do item de menu de um projeto: `proj:<nome>`.
pub fn id_projeto(nome: &str) -> String {
    format!("proj:{nome}")
}

/// Lê `pend:<destino>:<execucao_id>` ou `proj:<nome>` (este vira `("projeto", nome)`).
pub fn ler_id_pendencia(id: &str) -> Option<(&str, &str)> {
    if let Some(nome) = id.strip_prefix("proj:").filter(|n| !n.is_empty()) {
        return Some(("projeto", nome));
    }
    let resto = id.strip_prefix("pend:")?;
    let (destino, execucao) = resto.split_once(':')?;
    matches!(destino, "execucao" | "aprovacoes").then_some((destino, execucao))
}

/// Texto de uma pendência no submenu (curto: o menu do sistema corta o resto).
pub fn rotulo_pendencia(bot: &str, ferramenta: &str, tipo: &str) -> String {
    let t = if tipo == "pergunta" {
        format!("{bot}: tem uma pergunta")
    } else {
        format!("{bot}: {ferramenta}")
    };
    let mut r: String = t.chars().take(60).collect();
    if t.chars().count() > 60 {
        r.push('…');
    }
    r
}

/// Texto do item marcável (o nome do sistema muda por plataforma).
const ROTULO_INICIO: &str = if cfg!(windows) {
    "Iniciar com o Windows"
} else {
    "Iniciar com o sistema"
};

fn menu<R: Runtime>(app: &AppHandle<R>, painel: &Painel) -> tauri::Result<Menu<R>> {
    let abrir = MenuItem::with_id(app, "abrir", "Abrir Zylos", true, None::<&str>)?;
    // O texto mostra o atalho que está valendo (configurável; vazio = só pelo menu).
    let atalho = app
        .try_state::<crate::estado::AppState>()
        .map(|s| s.config().atalho_pergunta)
        .unwrap_or_else(|| crate::atalhos::ATALHO_PADRAO.into());
    let rotulo_rapida = if atalho.trim().is_empty() {
        "Pergunta rápida".to_string()
    } else {
        format!(
            "Pergunta rápida ({})",
            atalho
                .replace("CmdOrCtrl", "Ctrl")
                .replace("Space", "Espaço")
        )
    };
    let rapida = MenuItem::with_id(app, "rapida", rotulo_rapida, true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let iniciar = CheckMenuItem::with_id(
        app,
        "inicio_sistema",
        ROTULO_INICIO,
        true,
        crate::inicio::ligado(app),
        None::<&str>,
    )?;
    let dados = MenuItem::with_id(
        app,
        "pasta_dados",
        "Abrir pasta de dados",
        true,
        None::<&str>,
    )?;
    let sair = MenuItem::with_id(app, "sair", "Sair", true, Some("CmdOrCtrl+Q"))?;

    let n = painel.pendencias.len();
    let itens: Vec<MenuItem<R>> = painel
        .recentes()
        .into_iter()
        .map(|p| {
            MenuItem::with_id(
                app,
                id_pendencia(&p.tipo, &p.execucao_id),
                rotulo_pendencia(&p.bot, &p.ferramenta, &p.tipo),
                true,
                None::<&str>,
            )
        })
        .collect::<tauri::Result<_>>()?;
    let refs: Vec<&dyn IsMenuItem<R>> = itens.iter().map(|i| i as &dyn IsMenuItem<R>).collect();
    let pendentes = Submenu::with_id_and_items(
        app,
        "pendentes",
        format!("Aprovações pendentes ({n})"),
        n > 0,
        &refs,
    )?;
    let total: usize = painel.projetos.iter().map(|p| p.total()).sum();
    let itens_proj: Vec<MenuItem<R>> = painel
        .projetos
        .iter()
        .take(8)
        .map(|p| {
            MenuItem::with_id(
                app,
                id_projeto(&p.nome),
                format!("{} ({})", p.nome, p.total()),
                true,
                None::<&str>,
            )
        })
        .collect::<tauri::Result<_>>()?;
    let refs_proj: Vec<&dyn IsMenuItem<R>> =
        itens_proj.iter().map(|i| i as &dyn IsMenuItem<R>).collect();
    let projetos = Submenu::with_id_and_items(
        app,
        "projetos",
        format!("Projetos esperando você ({total})"),
        total > 0,
        &refs_proj,
    )?;
    Menu::with_items(
        app,
        &[
            &abrir, &rapida, &pendentes, &projetos, &sep1, &iniciar, &dados, &sair,
        ],
    )
}

pub fn criar<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<TrayIcon<R>> {
    let painel = Painel::default();
    let mut b = TrayIconBuilder::with_id(ID)
        .tooltip("Zylos: iniciando")
        .menu(&menu(app, &painel)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, ev| {
            let id = ev.id().as_ref();
            if let Some((destino, execucao)) = ler_id_pendencia(id) {
                crate::notificacoes::abrir_no_cockpit(app, destino, execucao);
                return;
            }
            match id {
                "abrir" => crate::mostrar_principal(app),
                "rapida" => crate::atalhos::mostrar(app),
                "inicio_sistema" => {
                    let ligar = !crate::inicio::ligado(app);
                    if let Err(e) = crate::inicio::definir(app, ligar) {
                        tracing::warn!("{e}");
                    }
                    // O item marcável mostra o que o sistema diz, não o clique.
                    if let Some(st) = app.try_state::<crate::estado::AppState>() {
                        atualizar(app, &st.ouvinte.painel());
                    }
                }
                "pasta_dados" => {
                    if let Some(st) = app.try_state::<crate::estado::AppState>() {
                        use tauri_plugin_opener::OpenerExt;
                        let _ = app
                            .opener()
                            .open_path(st.caminhos.dados.display().to_string(), None::<&str>);
                    }
                }
                "sair" => app.exit(0),
                _ => {}
            }
        })
        .on_tray_icon_event(|icone, ev| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = ev
            {
                crate::mostrar_principal(icone.app_handle());
            }
        });
    if let Some(i) = imagem(Icone::Ok).or_else(|| app.default_window_icon().cloned()) {
        b = b.icon(i);
    }
    b.build(app)
}

/// Redesenha ícone, dica e menu a partir do painel.
pub fn atualizar<R: Runtime>(app: &AppHandle<R>, painel: &Painel) {
    let Some(t) = app.tray_by_id(ID) else {
        return;
    };
    let _ = t.set_tooltip(Some(painel.dica()));
    if let Some(i) = imagem(painel.icone()) {
        let _ = t.set_icon(Some(i));
    }
    match menu(app, painel) {
        Ok(m) => {
            let _ = t.set_menu(Some(m));
        }
        Err(e) => tracing::warn!("menu da bandeja não refeito: {e}"),
    }
}

/// Troca só a dica (avisos do gateway embutido: "o gateway caiu 3 vezes").
pub fn dica<R: Runtime>(app: &AppHandle<R>, texto: &str) {
    if let Some(t) = app.tray_by_id(ID) {
        let _ = t.set_tooltip(Some(texto));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_de_pendencia_ida_e_volta_e_lista_fechada() {
        let id = id_pendencia("aprovacao", "abc-1");
        assert_eq!(id, "pend:aprovacoes:abc-1");
        assert_eq!(ler_id_pendencia(&id), Some(("aprovacoes", "abc-1")));
        assert_eq!(
            ler_id_pendencia(&id_pendencia("pergunta", "x")),
            Some(("execucao", "x"))
        );
        assert_eq!(ler_id_pendencia("pend:outra:x"), None);
        assert_eq!(ler_id_pendencia("sair"), None);
        assert_eq!(
            ler_id_pendencia(&id_projeto("site")),
            Some(("projeto", "site"))
        );
        assert_eq!(ler_id_pendencia("proj:"), None);
    }

    #[test]
    fn rotulo_curto() {
        assert_eq!(
            rotulo_pendencia("pesquisador", "web.buscar", "aprovacao"),
            "pesquisador: web.buscar"
        );
        assert_eq!(
            rotulo_pendencia("p", "x", "pergunta"),
            "p: tem uma pergunta"
        );
        assert!(rotulo_pendencia(&"b".repeat(80), "f", "aprovacao").ends_with('…'));
    }

    #[test]
    fn icones_embutidos_sao_png_validos() {
        for i in [Icone::Ok, Icone::Trabalhando, Icone::PrecisaDeVoce] {
            let img = imagem(i).expect("png");
            assert_eq!((img.width(), img.height()), (64, 64));
        }
    }
}
