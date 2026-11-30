//! Menu da aplicação (19.B11). Só o macOS mostra um menu de aplicação: lá ele é o lugar
//! esperado de Preferências, Sair e, principalmente, de Editar (sem Copiar/Colar no menu, o
//! `Cmd+C`/`Cmd+V` não funciona na WebView). No Windows e no Linux a janela segue sem menu,
//! com os mesmos atalhos tratados pelo cockpit.
//!
//! No macOS o menu captura o atalho antes da WebView: por isso os itens que mexem na tela
//! avisam o cockpit pelo mesmo evento `zylos:abrir` da bandeja e das notificações.

use tauri::menu::{AboutMetadata, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Manager, Runtime};

/// Prefixo dos ids, para não cruzar com os do menu da bandeja.
const PREFIXO: &str = "app:";

/// O que um item do menu faz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acao {
    /// Pede ao cockpit uma tela (`zylos:abrir` com este destino).
    Tela(&'static str),
    PerguntaRapida,
    AbrirLogs,
    AbrirDados,
    Sair,
}

/// Itens próprios: id (sem o prefixo), rótulo, atalho e ação.
const ITENS: &[(&str, &str, Option<&str>, Acao)] = &[
    (
        "preferencias",
        "Preferências…",
        Some("CmdOrCtrl+,"),
        Acao::Tela("preferencias"),
    ),
    ("sair", "Sair do Zylos", Some("CmdOrCtrl+Q"), Acao::Sair),
    (
        "nova",
        "Nova conversa",
        Some("CmdOrCtrl+N"),
        Acao::Tela("nova-conversa"),
    ),
    ("rapida", "Pergunta rápida", None, Acao::PerguntaRapida),
    (
        "paleta",
        "Paleta de comandos",
        Some("CmdOrCtrl+K"),
        Acao::Tela("paleta"),
    ),
    (
        "recarregar",
        "Recarregar",
        Some("CmdOrCtrl+R"),
        Acao::Tela("recarregar"),
    ),
    (
        "aprovacoes",
        "Aprovações",
        Some("CmdOrCtrl+Shift+A"),
        Acao::Tela("aprovacoes"),
    ),
    ("logs", "Abrir os logs", None, Acao::AbrirLogs),
    ("dados", "Abrir a pasta de dados", None, Acao::AbrirDados),
];

/// A ação de um id de menu, se ele é deste menu.
pub fn acao(id: &str) -> Option<Acao> {
    let id = id.strip_prefix(PREFIXO)?;
    ITENS.iter().find(|i| i.0 == id).map(|i| i.3)
}

fn item<R: Runtime>(app: &AppHandle<R>, id: &str) -> tauri::Result<MenuItem<R>> {
    let (_, rotulo, atalho, _) = ITENS
        .iter()
        .find(|i| i.0 == id)
        .copied()
        .expect("item do menu declarado em ITENS");
    MenuItem::with_id(app, format!("{PREFIXO}{id}"), rotulo, true, atalho)
}

/// Monta o menu: Zylos, Arquivo, Editar, Ver, Ir, Janela e Ajuda.
pub fn criar<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let info = app.package_info();
    let sobre = AboutMetadata {
        name: Some("Zylos".into()),
        version: Some(info.version.to_string()),
        comments: Some("Seus bots, no seu computador.".into()),
        ..AboutMetadata::default()
    };
    let sep = || PredefinedMenuItem::separator(app);
    let zylos = Submenu::with_items(
        app,
        "Zylos",
        true,
        &[
            &PredefinedMenuItem::about(app, Some("Sobre o Zylos"), Some(sobre))?,
            &sep()?,
            &item(app, "preferencias")?,
            &sep()?,
            &PredefinedMenuItem::services(app, Some("Serviços"))?,
            &sep()?,
            &PredefinedMenuItem::hide(app, Some("Ocultar o Zylos"))?,
            &PredefinedMenuItem::hide_others(app, Some("Ocultar os outros"))?,
            &PredefinedMenuItem::show_all(app, Some("Mostrar todos"))?,
            &sep()?,
            &item(app, "sair")?,
        ],
    )?;
    let arquivo = Submenu::with_items(
        app,
        "Arquivo",
        true,
        &[
            &item(app, "nova")?,
            &item(app, "rapida")?,
            &sep()?,
            &PredefinedMenuItem::close_window(app, Some("Fechar janela"))?,
        ],
    )?;
    let editar = Submenu::with_items(
        app,
        "Editar",
        true,
        &[
            &PredefinedMenuItem::undo(app, Some("Desfazer"))?,
            &PredefinedMenuItem::redo(app, Some("Refazer"))?,
            &sep()?,
            &PredefinedMenuItem::cut(app, Some("Recortar"))?,
            &PredefinedMenuItem::copy(app, Some("Copiar"))?,
            &PredefinedMenuItem::paste(app, Some("Colar"))?,
            &PredefinedMenuItem::select_all(app, Some("Selecionar tudo"))?,
        ],
    )?;
    let ver = Submenu::with_items(
        app,
        "Ver",
        true,
        &[
            &item(app, "paleta")?,
            &item(app, "recarregar")?,
            &sep()?,
            &PredefinedMenuItem::fullscreen(app, Some("Tela cheia"))?,
        ],
    )?;
    let ir = Submenu::with_items(app, "Ir", true, &[&item(app, "aprovacoes")?])?;
    let janela = Submenu::with_items(
        app,
        "Janela",
        true,
        &[
            &PredefinedMenuItem::minimize(app, Some("Minimizar"))?,
            &PredefinedMenuItem::maximize(app, Some("Zoom"))?,
        ],
    )?;
    let ajuda = Submenu::with_items(
        app,
        "Ajuda",
        true,
        &[&item(app, "logs")?, &item(app, "dados")?],
    )?;
    Menu::with_items(
        app,
        &[&zylos, &arquivo, &editar, &ver, &ir, &janela, &ajuda],
    )
}

/// Trata um clique no menu. Ids de outros menus (a bandeja) são ignorados.
pub fn tratar<R: Runtime>(app: &AppHandle<R>, id: &str) {
    let Some(a) = acao(id) else { return };
    match a {
        Acao::Tela(destino) => {
            crate::mostrar_principal(app);
            if let Some(j) = app.get_webview_window(crate::JANELA_PRINCIPAL) {
                let _ = j.emit(
                    "zylos:abrir",
                    serde_json::json!({ "destino": destino, "execucao_id": "" }),
                );
            }
        }
        Acao::PerguntaRapida => crate::atalhos::mostrar(app),
        Acao::AbrirLogs | Acao::AbrirDados => {
            if let Some(st) = app.try_state::<crate::estado::AppState>() {
                use tauri_plugin_opener::OpenerExt;
                let p = if a == Acao::AbrirLogs {
                    let _ = std::fs::create_dir_all(&st.caminhos.logs);
                    &st.caminhos.logs
                } else {
                    &st.caminhos.dados
                };
                let _ = app
                    .opener()
                    .open_path(p.display().to_string(), None::<&str>);
            }
        }
        Acao::Sair => app.exit(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_do_menu_e_da_bandeja_nao_se_cruzam() {
        assert_eq!(acao("app:preferencias"), Some(Acao::Tela("preferencias")));
        assert_eq!(acao("app:sair"), Some(Acao::Sair));
        assert_eq!(acao("app:nova"), Some(Acao::Tela("nova-conversa")));
        // Os ids da bandeja ("sair", "pasta_dados", "pend:...") não são deste menu.
        assert_eq!(acao("sair"), None);
        assert_eq!(acao("pasta_dados"), None);
        assert_eq!(acao("app:inexistente"), None);
        let mut ids: Vec<_> = ITENS.iter().map(|i| i.0).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), ITENS.len(), "ids repetidos");
    }

    #[test]
    fn destinos_sao_os_que_o_cockpit_aceita() {
        for (_, _, _, a) in ITENS {
            if let Acao::Tela(d) = a {
                assert!(
                    [
                        "preferencias",
                        "nova-conversa",
                        "paleta",
                        "recarregar",
                        "aprovacoes"
                    ]
                    .contains(d),
                    "{d}"
                );
            }
        }
    }

    #[test]
    fn atalhos_do_menu_sao_os_do_cockpit() {
        let atalhos: Vec<_> = ITENS.iter().filter_map(|i| i.2).collect();
        for a in [
            "CmdOrCtrl+,",
            "CmdOrCtrl+Q",
            "CmdOrCtrl+N",
            "CmdOrCtrl+K",
            "CmdOrCtrl+Shift+A",
        ] {
            assert!(atalhos.contains(&a), "{a}");
        }
    }
}
