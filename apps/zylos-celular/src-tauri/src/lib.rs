//! App Android do zylos (F29, etapa E): abre o cockpit embutido ligado ao proxy local, que
//! fala com o PC pareado. A lógica está em `zylos-celular-nucleo`; aqui só há a casca.

mod android;
mod comandos;

use std::sync::{Arc, Mutex};

use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager, Runtime, Url, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_zylos_celular::CelularExt;
use zylos_celular_nucleo::cofre::Cofre;
use zylos_celular_nucleo::sessao::Celular;

type Erro = Box<dyn std::error::Error>;

/// As páginas do próprio app, conforme a plataforma e o Tauri.
const ORIGENS: [&str; 3] = [
    "http://tauri.localhost",
    "https://tauri.localhost",
    "tauri://localhost",
];

/// O que uma notificação ou o botão do painel rápido pediu para abrir. A página busca com
/// `pedido_pendente`: na partida a frio ela ainda não ouve eventos.
#[derive(Default)]
struct PedidoPendente(Mutex<Option<Value>>);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn rodar() {
    // No Android o Tauri leva a saída de erro ao logcat.
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .without_time()
        .init();
    let app = tauri::Builder::default().plugin(tauri_plugin_zylos_celular::init());
    #[cfg(target_os = "android")]
    let app = app
        .plugin(tauri_plugin_biometric::init())
        .plugin(tauri_plugin_barcode_scanner::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init());
    let r = app
        .manage(PedidoPendente::default())
        .invoke_handler(tauri::generate_handler![
            comandos::vinculo_estado,
            comandos::convite_ler,
            comandos::convite_sondar,
            comandos::parear,
            comandos::pin_criar,
            comandos::pin_conferir,
            comandos::biometria,
            comandos::desparear,
            comandos::controle_estado,
            comandos::controle_ligar,
            comandos::controle_parar,
            comandos::tela_abrir,
            comandos::arquivo_baixar,
            comandos::proibidos_mudar,
            comandos::abrir_ajustes,
            comandos::rascunho_pegar,
            comandos::pedido_pendente,
        ])
        .setup(|app| preparar(app.handle()))
        .run(tauri::generate_context!());
    if let Err(erro) = r {
        tracing::error!(%erro, "o app não abriu");
        std::process::exit(1);
    }
}

fn preparar(app: &AppHandle) -> Result<(), Erro> {
    let ponte = Arc::new(android::Ponte::nova(app.clone()));
    let celular = Celular::abrir(cofre()?, ponte.clone(), ponte.clone())?;
    let proxy = tauri::async_runtime::block_on(celular.iniciar())?;
    app.manage(Arc::clone(&celular));
    let versao = app.package_info().version.to_string();
    let gateway = format!("http://{}", proxy.endereco);
    // A janela só nasce agora, para a página já encontrar o proxy e os comandos de pé.
    WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
        .initialization_script(script_inicial(&gateway, &proxy.sessao, &versao))
        .on_navigation(navegacao_permitida)
        .build()?;
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(erro) = ouvir(&app, celular).await {
            tracing::error!(%erro, "sem os eventos do Android");
        }
        // Depois de ouvir, para uma mudança no meio não se perder.
        ponte.reler_servico().await;
    });
    Ok(())
}

#[cfg(target_os = "android")]
fn cofre() -> Result<Arc<dyn Cofre>, Erro> {
    Ok(Arc::new(android::CofreKeystore::abrir()?))
}

#[cfg(not(target_os = "android"))]
fn cofre() -> Result<Arc<dyn Cofre>, Erro> {
    Ok(Arc::new(
        zylos_celular_nucleo::cofre::CofreMemoria::default(),
    ))
}

async fn ouvir<R: Runtime>(app: &AppHandle<R>, celular: Arc<Celular>) -> Result<(), String> {
    let plugin = app.celular();
    // Primeiro o Parar: é o que não pode faltar.
    let c = Arc::clone(&celular);
    plugin.ouvir("parar", move |_| c.parar()).await?;
    let ponte = app.clone();
    plugin
        .ouvir("servico", move |v| android::servico_mudou(&ponte, &v))
        .await?;
    let a = app.clone();
    plugin
        .ouvir("abrir", move |v| {
            let Some(id) = v["id"].as_str() else { return };
            let pedido = json!({ "destino": destino(id) });
            if let Ok(mut p) = a.state::<PedidoPendente>().0.lock() {
                *p = Some(pedido);
            }
            avisar_pagina(&a, "zylos:abrir");
        })
        .await?;
    let a = app.clone();
    plugin
        .ouvir("compartilhado", move |v| {
            if let Some(texto) = v["texto"].as_str() {
                celular.rascunho_guardar(texto);
                avisar_pagina(&a, "rascunho");
            }
        })
        .await
}

/// Só diz que há algo; a página busca o conteúdo pelo comando.
fn avisar_pagina<R: Runtime>(app: &AppHandle<R>, evento: &str) {
    if let Err(erro) = app.emit_to("main", evento, ()) {
        tracing::warn!(%erro, evento, "a página não foi avisada");
    }
}

/// O botão do painel rápido manda `conversa`; o resto é o id de um pedido de aprovação.
fn destino(id: &str) -> &'static str {
    if id == "conversa" {
        "nova-conversa"
    } else {
        "aprovacoes"
    }
}

/// `window.__ZYLOS__`, só nas páginas do app: este script roda em toda página que a janela
/// carregar, e a sessão do proxy não pode chegar a outra.
fn script_inicial(gateway: &str, sessao: &str, versao: &str) -> String {
    let dados = json!({
        "gateway": gateway,
        "token": sessao,
        "desktop": false,
        "celular": true,
        "versao": versao,
    });
    format!(
        "if ({}.includes(location.origin)) window.__ZYLOS__ = {};",
        json!(ORIGENS),
        // O JSON vai dentro de um script: sem `<` nem quebras de linha do Unicode.
        dados
            .to_string()
            .replace('<', "\\u003c")
            .replace('\u{2028}', "\\u2028")
            .replace('\u{2029}', "\\u2029")
    )
}

fn navegacao_permitida(url: &Url) -> bool {
    let origem = format!("{}://{}", url.scheme(), url.host_str().unwrap_or(""));
    url.port().is_none() && ORIGENS.contains(&origem.as_str())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn script_so_vale_nas_paginas_do_app_e_nao_fecha_a_tag() {
        let s = script_inicial("http://127.0.0.1:4000", "abc</script>\u{2028}", "1.0.0");
        assert!(s.starts_with(r#"if (["http://tauri.localhost","#), "{s}");
        assert!(!s.contains('<') && !s.contains('\u{2028}'), "{s}");
        let json = s
            .split_once("__ZYLOS__ = ")
            .unwrap()
            .1
            .trim_end_matches(';');
        let v: Value = serde_json::from_str(json).unwrap();
        assert_eq!(v["token"], "abc</script>\u{2028}");
        assert_eq!(
            (&v["celular"], &v["desktop"]),
            (&json!(true), &json!(false))
        );
    }

    #[test]
    fn a_janela_so_navega_no_proprio_app() {
        for (url, pode) in [
            ("http://tauri.localhost/", true),
            ("https://tauri.localhost/index.html#/x", true),
            ("tauri://localhost/", true),
            ("http://tauri.localhost:8080/", false),
            ("http://tauri.localhost.exemplo.com/", false),
            ("http://127.0.0.1:4000/", false),
            ("https://exemplo.com/", false),
            ("javascript:alert(1)", false),
        ] {
            assert_eq!(
                navegacao_permitida(&Url::parse(url).unwrap()),
                pode,
                "{url}"
            );
        }
    }

    #[test]
    fn destino_do_aviso_e_do_botao_rapido() {
        assert_eq!(destino("conversa"), "nova-conversa");
        assert_eq!(destino("6b0c"), "aprovacoes");
    }
}
