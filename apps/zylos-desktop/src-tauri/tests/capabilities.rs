//! 19.D2: cada janela só alcança os comandos que a capability dela lista.
//!
//! Usa o runtime falso do Tauri com as capabilities e o manifesto de comandos de verdade
//! (`capabilities/*.json`, `build.rs`). Os comandos aqui são de mentira: a checagem de
//! permissão acontece antes de o comando rodar, pelo nome.

use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{get_ipc_response, mock_builder, INVOKE_KEY};
use tauri::webview::InvokeRequest;
use tauri::{WebviewUrl, WebviewWindowBuilder};

/// Origem das páginas do app: no Windows o WebView2 serve em `http://tauri.localhost`.
#[cfg(windows)]
const ORIGEM_DO_APP: &str = "http://tauri.localhost";
#[cfg(not(windows))]
const ORIGEM_DO_APP: &str = "tauri://localhost";

macro_rules! falsos {
    ($($nome:ident),* $(,)?) => {
        $( #[tauri::command] fn $nome() -> &'static str { "ok" } )*
    };
}

falsos!(
    estado_gateway,
    esconder_rapida,
    abrir_no_principal,
    guardar_chave,
    apagar_chave,
    ligar_pasta,
    salvar_config_desktop,
    status,
    mostrar_janela,
);

fn chamar(
    app: &tauri::App<tauri::test::MockRuntime>,
    janela: &str,
    cmd: &str,
) -> Result<(), String> {
    let w = match tauri::Manager::get_webview_window(app, janela) {
        Some(w) => w,
        None => WebviewWindowBuilder::new(app, janela, WebviewUrl::default())
            .build()
            .expect("janela"),
    };
    get_ipc_response(
        &w,
        InvokeRequest {
            cmd: cmd.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: ORIGEM_DO_APP.parse().unwrap(),
            body: InvokeBody::default(),
            headers: Default::default(),
            invoke_key: INVOKE_KEY.to_string(),
        },
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

#[test]
fn cada_janela_so_alcanca_o_que_a_capability_lista() {
    let app = mock_builder()
        .invoke_handler(tauri::generate_handler![
            estado_gateway,
            esconder_rapida,
            abrir_no_principal,
            guardar_chave,
            apagar_chave,
            ligar_pasta,
            salvar_config_desktop,
            status,
            mostrar_janela,
        ])
        .build(tauri::generate_context!())
        .expect("app falso");

    // Pergunta rápida: só o mínimo.
    for ok in ["estado_gateway", "esconder_rapida", "abrir_no_principal"] {
        assert_eq!(chamar(&app, "rapida", ok), Ok(()), "rapida → {ok}");
    }
    for negado in [
        "guardar_chave",
        "apagar_chave",
        "ligar_pasta",
        "salvar_config_desktop",
    ] {
        let r = chamar(&app, "rapida", negado);
        assert!(r.is_err(), "rapida não pode chamar {negado}: {r:?}");
    }

    // Principal: cofre, pastas e configuração, mas não o que só a pergunta rápida usa.
    for ok in [
        "estado_gateway",
        "guardar_chave",
        "ligar_pasta",
        "salvar_config_desktop",
    ] {
        assert_eq!(chamar(&app, "principal", ok), Ok(()), "principal → {ok}");
    }
    for negado in [
        "esconder_rapida",
        "abrir_no_principal",
        "status",
        "mostrar_janela",
    ] {
        let r = chamar(&app, "principal", negado);
        assert!(r.is_err(), "principal não pode chamar {negado}: {r:?}");
    }

    // Janela sem capability nenhuma (ex.: uma página de fora aberta por engano): nada.
    let r = chamar(&app, "outra", "estado_gateway");
    assert!(r.is_err(), "janela sem capability: {r:?}");
}

/// Todo comando registrado no `generate_handler!` do app precisa estar no manifesto do
/// `build.rs` e em alguma capability; senão o Tauri recusa o pedido em silêncio (foi o que
/// aconteceu com `definir_celular`: a chave do celular não fazia nada).
#[test]
fn todo_comando_registrado_esta_no_manifesto_e_numa_capability() {
    let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let lib = std::fs::read_to_string(raiz.join("src/lib.rs")).expect("lib.rs");
    let build = std::fs::read_to_string(raiz.join("build.rs")).expect("build.rs");
    let mut caps = String::new();
    for e in std::fs::read_dir(raiz.join("capabilities")).expect("capabilities") {
        caps += &std::fs::read_to_string(e.expect("entrada").path()).expect("capability");
    }
    let registrados: Vec<&str> = lib
        .split("comandos::")
        .skip(1)
        .filter_map(|r| r.split(|c: char| !(c.is_alphanumeric() || c == '_')).next())
        .filter(|n| !n.is_empty())
        .collect();
    assert!(
        registrados.len() > 10,
        "achou poucos comandos: {registrados:?}"
    );
    let mut faltam = Vec::new();
    for n in registrados {
        if !build.contains(&format!("\"{n}\"")) {
            faltam.push(format!("{n}: fora do COMANDOS do build.rs"));
        }
        let permissao = format!("\"allow-{}\"", n.replace('_', "-"));
        // De propósito sem janela: só o próprio app (bandeja, atalhos) usa.
        let sem_janela = ["status", "mostrar_janela"];
        if !sem_janela.contains(&n) && !caps.contains(&permissao) {
            faltam.push(format!("{n}: nenhuma capability lista {permissao}"));
        }
    }
    assert!(faltam.is_empty(), "{}", faltam.join("\n"));
}
