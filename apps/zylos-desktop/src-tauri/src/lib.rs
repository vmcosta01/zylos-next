//! Zylos desktop: casca Tauri v2 em volta do cockpit Leptos (F19).
//!
//! O cockpit (o mesmo do navegador) é a única interface. O desktop:
//! - sobe o gateway embutido numa porta livre de `127.0.0.1` e cuida dele ([`gateway`]);
//! - ou se conecta a um gateway que já roda (configuração ou `~/.zylos/gateway.json`);
//! - injeta `window.__ZYLOS__ = { gateway, token, desktop: true }` antes do cockpit carregar,
//!   para o cockpit saber onde está o gateway;
//! - vive na bandeja ([`bandeja`]), abre uma instância só e lembra tamanho e posição da janela.

pub mod bandeja;
pub mod comandos;
pub mod config;
pub mod estado;
pub mod gateway;

use std::sync::{Arc, RwLock};

use tauri::{AppHandle, Manager, RunEvent, Runtime, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_notification::NotificationExt;

use config::{Caminhos, ConfigDesktop, GatewayAnunciado};
use estado::AppState;
use gateway::{Aviso, GatewayControle, Opcoes, Origem};

/// Rótulo da janela principal (as capabilities usam o mesmo nome).
pub const JANELA_PRINCIPAL: &str = "principal";

/// Script que roda antes do cockpit em toda carga de página. Só preenche `__ZYLOS__` nas
/// origens do próprio app (nunca numa página de fora, que receberia o token).
pub fn script_inicial(gateway: &str, token: Option<&str>) -> String {
    let dados = serde_json::json!({
        "gateway": gateway,
        "token": token,
        "desktop": true,
        "versao": env!("CARGO_PKG_VERSION"),
    });
    format!(
        "(function(){{var h=location.hostname,p=location.protocol;\
         if(p==='tauri:'||h==='tauri.localhost'||h==='localhost'||h==='127.0.0.1'){{\
         Object.defineProperty(window,'__ZYLOS__',{{value:Object.freeze({dados}),writable:false}});}}}})();"
    )
}

/// Decide de onde vem o gateway e devolve também o token do cockpit (só no remoto).
fn decidir_origem(
    cfg: &mut ConfigDesktop,
    caminhos: &Caminhos,
    http: &reqwest::Client,
) -> (Origem, Option<String>, bool) {
    if let Ok(url) = std::env::var("ZYLOS_DESKTOP_GATEWAY_URL") {
        return (Origem::Externo { url }, None, false);
    }
    if let Some(r) = &cfg.gateway_remoto {
        return (
            Origem::Externo { url: r.url.clone() },
            r.token.clone(),
            false,
        );
    }
    if cfg.usar_gateway_existente {
        let anunciado = GatewayAnunciado::arquivo_padrao()
            .and_then(|a| GatewayAnunciado::ler(&a))
            .and_then(|g| g.url());
        if let Some(url) = anunciado {
            if tauri::async_runtime::block_on(gateway::saudavel(http, &url)) {
                tracing::info!("usando o gateway que já roda nesta máquina em {url}");
                return (Origem::Externo { url }, None, false);
            }
        }
    }
    let porta = gateway::escolher_porta(cfg.porta);
    let mudou = cfg.porta != Some(porta);
    cfg.porta = Some(porta);
    (
        Origem::Embutido {
            binario: gateway::achar_binario(),
            porta,
            dados: caminhos.dados.clone(),
            logs: caminhos.logs.clone(),
        },
        None,
        mudou,
    )
}

/// Mostra, tira do minimizado e foca a janela principal.
pub fn mostrar_principal<R: Runtime>(app: &AppHandle<R>) {
    if let Some(j) = app.get_webview_window(JANELA_PRINCIPAL) {
        let _ = j.show();
        let _ = j.unminimize();
        let _ = j.set_focus();
    }
}

fn ouvir_avisos(app: AppHandle, gateway: Arc<GatewayControle>) {
    let mut rx = gateway.assinar_avisos();
    tauri::async_runtime::spawn(async move {
        while let Ok(aviso) = rx.recv().await {
            match aviso {
                Aviso::Pronto => bandeja::dica(&app, "Zylos: pronto"),
                Aviso::QuedasRepetidas(n) => {
                    let texto = format!("O gateway do Zylos caiu {n} vezes seguidas");
                    bandeja::dica(&app, &format!("Zylos: {texto}"));
                    let _ = app
                        .notification()
                        .builder()
                        .title("Zylos")
                        .body(format!(
                            "{texto}. Ele está sendo reiniciado; veja os logs se continuar."
                        ))
                        .show();
                }
                Aviso::Falhou(msg) => {
                    bandeja::dica(&app, "Zylos: o gateway não subiu");
                    // A tela de erro está na janela: mostra para a pessoa ver a causa.
                    mostrar_principal(&app);
                    tracing::error!("gateway não subiu: {msg}");
                }
            }
        }
    });
}

pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    tauri::Builder::default()
        // Primeiro plugin: uma segunda abertura só foca a janela que já existe.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            mostrar_principal(app);
        }))
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let caminhos = Caminhos::padrao();
            caminhos.criar()?;
            let http = estado::cliente_http();
            let mut cfg = ConfigDesktop::carregar(&caminhos.config);
            let (origem, token, mudou) = decidir_origem(&mut cfg, &caminhos, &http);
            if mudou {
                if let Err(e) = cfg.salvar(&caminhos.config) {
                    tracing::warn!("não deu para gravar a porta escolhida: {e}");
                }
            }
            let url = origem.url();
            tracing::info!("gateway do desktop: {url} ({origem:?})");
            let controle = GatewayControle::iniciar(origem, Opcoes::default(), http.clone());

            app.manage(AppState {
                gateway: controle.clone(),
                http,
                config: Arc::new(RwLock::new(cfg)),
                caminhos,
                token: token.clone(),
            });

            WebviewWindowBuilder::new(app, JANELA_PRINCIPAL, WebviewUrl::App("index.html".into()))
                .title("Zylos")
                .inner_size(1280.0, 860.0)
                .min_inner_size(900.0, 600.0)
                .center()
                .initialization_script(script_inicial(&url, token.as_deref()))
                .build()?;

            bandeja::criar(app.handle())?;
            ouvir_avisos(app.handle().clone(), controle);
            Ok(())
        })
        .on_window_event(|janela, ev| {
            if let WindowEvent::CloseRequested { api, .. } = ev {
                if janela.label() != JANELA_PRINCIPAL {
                    return;
                }
                let esconder = janela
                    .app_handle()
                    .try_state::<AppState>()
                    .map(|s| s.config().fechar_esconde)
                    .unwrap_or(true);
                if esconder {
                    api.prevent_close();
                    let _ = janela.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            comandos::estado_gateway,
            comandos::status,
            comandos::reiniciar_gateway,
            comandos::abrir_pasta_logs,
            comandos::abrir_pasta_dados,
            comandos::config_desktop,
            comandos::salvar_config_desktop,
            comandos::sair,
            comandos::mostrar_janela,
        ])
        .build(tauri::generate_context!())
        .expect("erro ao montar o app Tauri")
        .run(|app, ev| {
            if let RunEvent::Exit = ev {
                if let Some(st) = app.try_state::<AppState>() {
                    let g = st.gateway.clone();
                    tauri::async_runtime::block_on(async move { g.encerrar().await });
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_inicial_so_vale_nas_origens_do_app_e_escapa_dados() {
        let s = script_inicial("http://127.0.0.1:3917", Some("a\"b</script>"));
        assert!(s.contains("p==='tauri:'"));
        assert!(s.contains("h==='tauri.localhost'"));
        assert!(s.contains(r#""gateway":"http://127.0.0.1:3917""#));
        // Aspas escapadas pelo JSON: o token não fecha a string nem o script.
        assert!(s.contains(r#"a\"b</script>"#));
        assert!(s.contains(r#""desktop":true"#));
        let sem = script_inicial("http://x", None);
        assert!(sem.contains(r#""token":null"#));
    }
}
