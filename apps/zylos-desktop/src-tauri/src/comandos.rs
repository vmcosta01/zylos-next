//! Comandos que o cockpit chama pelo IPC do Tauri (`window.__TAURI__.core.invoke`).
//!
//! A ponte do lado do cockpit é `apps/zylos-cockpit/src/nativo.rs`. Tudo o que é dado do
//! zylos (bots, execuções, aprovações) o cockpit busca direto no gateway por HTTP; aqui só
//! fica o que é do computador: o processo do gateway, pastas, configuração do desktop e sair.

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::config::ConfigDesktop;
use crate::estado::{AppState, Status};
use crate::gateway::Situacao;

/// O que a tela de partida precisa para decidir entre "iniciando", o cockpit e a tela de erro.
#[derive(Debug, Clone, Serialize)]
pub struct Partida {
    #[serde(flatten)]
    pub situacao: Situacao,
    /// Fim do log do gateway (40 linhas), para a tela de erro.
    pub log_final: Vec<String>,
    pub pasta_logs: String,
}

#[tauri::command]
pub fn estado_gateway(state: State<'_, AppState>) -> Partida {
    Partida {
        situacao: state.gateway.situacao(),
        log_final: state.gateway.log_final(40),
        pasta_logs: state.caminhos.logs.display().to_string(),
    }
}

#[tauri::command]
pub async fn status(state: State<'_, AppState>) -> Result<Status, String> {
    Ok(state.status().await)
}

/// "Tentar de novo" da tela de erro.
#[tauri::command]
pub fn reiniciar_gateway(state: State<'_, AppState>) {
    state.gateway.reiniciar();
}

#[tauri::command]
pub fn abrir_pasta_logs(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let _ = std::fs::create_dir_all(&state.caminhos.logs);
    app.opener()
        .open_path(state.caminhos.logs.display().to_string(), None::<&str>)
        .map_err(|e| format!("não deu para abrir a pasta de logs: {e}"))
}

#[tauri::command]
pub fn abrir_pasta_dados(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    app.opener()
        .open_path(state.caminhos.dados.display().to_string(), None::<&str>)
        .map_err(|e| format!("não deu para abrir a pasta de dados: {e}"))
}

/// Configuração do desktop, sem o token do gateway remoto (só diz se existe).
#[derive(Debug, Clone, Serialize)]
pub struct ConfigVisivel {
    #[serde(flatten)]
    pub config: ConfigDesktop,
    pub tem_token_remoto: bool,
}

#[tauri::command]
pub fn config_desktop(state: State<'_, AppState>) -> ConfigVisivel {
    let mut config = state.config();
    let tem_token_remoto = config
        .gateway_remoto
        .as_ref()
        .is_some_and(|r| r.token.is_some());
    if let Some(r) = config.gateway_remoto.as_mut() {
        r.token = None;
    }
    ConfigVisivel {
        config,
        tem_token_remoto,
    }
}

/// Grava a configuração. Devolve `true` quando a troca só vale depois de reiniciar o app
/// (mudou o gateway usado).
#[tauri::command]
pub fn salvar_config_desktop(
    mut nova: ConfigDesktop,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let atual = state.config();
    // Token omitido na tela = manter o que já estava.
    if let (Some(n), Some(a)) = (nova.gateway_remoto.as_mut(), atual.gateway_remoto.as_ref()) {
        if n.token.is_none() && n.url == a.url {
            n.token = a.token.clone();
        }
    }
    let reiniciar = nova.gateway_remoto != atual.gateway_remoto
        || nova.usar_gateway_existente != atual.usar_gateway_existente;
    state
        .salvar_config(nova)
        .map_err(|e| format!("não deu para gravar a configuração: {e}"))?;
    Ok(reiniciar)
}

/// Sair de verdade (menu da bandeja ou `Ctrl+Q`): encerra o gateway embutido e fecha o app.
#[tauri::command]
pub fn sair(app: AppHandle) {
    app.exit(0);
}

/// Mostra e foca a janela principal.
#[tauri::command]
pub fn mostrar_janela(app: AppHandle) {
    crate::mostrar_principal(&app);
}
