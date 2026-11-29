//! Zylos Desktop Shell — Tauri v2 application entrypoint.
//!
//! Wires up IPC commands, system tray, embedded gateway lifecycle,
//! and deep link handling.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::Arc;
use tauri::State;
use tokio::sync::Mutex;

// Re-use types from the zylos-desktop crate
use zylos_desktop::{
    gateway_embed::GatewayManager, notifications::NotificationManager, tray::TrayManager,
    workspace::WorkspaceManager, DesktopConfig, IpcResponse, PlaybookSummary, SkillSummary,
};

/// Shared application state accessible from all IPC commands.
pub struct AppState {
    pub gateway: GatewayManager,
    pub tray: TrayManager,
    pub workspace: WorkspaceManager,
    pub notifications: NotificationManager,
    pub config: DesktopConfig,
    /// Reusable HTTP client for gateway API calls
    pub http: reqwest::Client,
}

impl AppState {
    fn gateway_url(&self) -> &str {
        &self.config.gateway_url
    }
}

// ---------------------------------------------------------------------------
// IPC Command Handlers
// ---------------------------------------------------------------------------

#[tauri::command]
async fn get_status(state: State<'_, Arc<Mutex<AppState>>>) -> Result<IpcResponse, String> {
    let s = state.lock().await;
    let gw_status = s.gateway.status().await;

    // Bots trabalhando agora, de GET /api/v1/bots (estado "trabalhando").
    let active_agents = if gw_status.running {
        match obter(&s.http, &api(s.gateway_url(), "bots")).await {
            Ok(v) => v["bots"]
                .as_array()
                .map(|b| b.iter().filter(|x| x["estado"] == "trabalhando").count())
                .unwrap_or(0),
            Err(_) => 0,
        }
    } else {
        0
    };

    Ok(IpcResponse::Status {
        healthy: gw_status.running,
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_secs: gw_status.uptime_secs.unwrap_or(0),
        active_agents,
    })
}

/// `/api/v1/<caminho>` no gateway.
fn api(base: &str, caminho: &str) -> String {
    format!("{}/api/v1/{}", base.trim_end_matches('/'), caminho)
}

/// Lê a resposta do gateway: JSON se deu certo, senão o `detail`/`error` dele.
async fn ler(resp: reqwest::Response) -> Result<serde_json::Value, String> {
    let status = resp.status();
    let txt = resp.text().await.unwrap_or_default();
    let v: serde_json::Value = serde_json::from_str(&txt).unwrap_or(serde_json::Value::Null);
    if status.is_success() {
        return Ok(v);
    }
    let msg = v["detail"]
        .as_str()
        .or_else(|| v["error"].as_str())
        .map(str::to_string)
        .unwrap_or_else(|| txt.trim().to_string());
    Err(format!("gateway respondeu {status}: {msg}"))
}

async fn obter(http: &reqwest::Client, url: &str) -> Result<serde_json::Value, String> {
    let r = http
        .get(url)
        .send()
        .await
        .map_err(|e| format!("não deu para falar com o gateway: {e}"))?;
    ler(r).await
}

async fn postar(
    http: &reqwest::Client,
    url: &str,
    corpo: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let r = http
        .post(url)
        .json(&corpo)
        .send()
        .await
        .map_err(|e| format!("não deu para falar com o gateway: {e}"))?;
    ler(r).await
}

/// Copia o que precisa sem segurar o estado durante a chamada HTTP.
async fn conexao(state: &State<'_, Arc<Mutex<AppState>>>) -> (reqwest::Client, String) {
    let s = state.lock().await;
    (s.http.clone(), s.gateway_url().to_string())
}

/// Os bots do gateway (`GET /api/v1/bots`): nome, nome para mostrar, estado, problema.
#[tauri::command]
async fn list_bots(state: State<'_, Arc<Mutex<AppState>>>) -> Result<serde_json::Value, String> {
    let (http, base) = conexao(&state).await;
    let v = obter(&http, &api(&base, "bots")).await?;
    Ok(v["bots"].clone())
}

/// Dá a tarefa ao bot (`POST /api/v1/bots/:bot/executar`) e devolve o id da execução.
/// `thread_id` vira a `conversa_id`, para o bot lembrar das mensagens anteriores.
#[tauri::command]
async fn send_prompt(
    message: String,
    bot: String,
    thread_id: Option<String>,
    state: State<'_, Arc<Mutex<AppState>>>,
) -> Result<IpcResponse, String> {
    let (http, base) = conexao(&state).await;
    let mut corpo = serde_json::json!({ "tarefa": message });
    if let Some(c) = thread_id.filter(|c| !c.is_empty()) {
        corpo["conversa_id"] = serde_json::Value::String(c);
    }
    let v = postar(&http, &api(&base, &format!("bots/{bot}/executar")), corpo).await?;
    let run_id = v["execucao_id"]
        .as_str()
        .ok_or("o gateway não devolveu execucao_id")?
        .to_string();
    tracing::info!("execução iniciada: {run_id} (bot {bot})");
    Ok(IpcResponse::PromptAck { run_id })
}

/// O estado de uma execução (`GET /api/v1/execucoes/:id`), resumido para a tela.
#[tauri::command]
async fn get_run(
    run_id: String,
    state: State<'_, Arc<Mutex<AppState>>>,
) -> Result<serde_json::Value, String> {
    let (http, base) = conexao(&state).await;
    let e = obter(&http, &api(&base, &format!("execucoes/{run_id}"))).await?;
    Ok(resumo_execucao(&e))
}

/// Aprova ou recusa o que a execução espera (`POST /api/v1/execucoes/:id/decidir`).
#[tauri::command]
async fn decide_run(
    run_id: String,
    approve: bool,
    reason: Option<String>,
    state: State<'_, Arc<Mutex<AppState>>>,
) -> Result<(), String> {
    let (http, base) = conexao(&state).await;
    let mut corpo = serde_json::json!({ "aprovar": approve });
    if let Some(m) = reason.filter(|m| !m.trim().is_empty()) {
        corpo["motivo"] = serde_json::Value::String(m);
    }
    postar(
        &http,
        &api(&base, &format!("execucoes/{run_id}/decidir")),
        corpo,
    )
    .await?;
    Ok(())
}

/// Responde a pergunta da execução (`POST /api/v1/execucoes/:id/responder`).
#[tauri::command]
async fn answer_run(
    run_id: String,
    answer: String,
    state: State<'_, Arc<Mutex<AppState>>>,
) -> Result<(), String> {
    let (http, base) = conexao(&state).await;
    postar(
        &http,
        &api(&base, &format!("execucoes/{run_id}/responder")),
        serde_json::json!({ "resposta": answer }),
    )
    .await?;
    Ok(())
}

/// Cancela a execução (`POST /api/v1/execucoes/:id/cancelar`).
#[tauri::command]
async fn cancel_run(run_id: String, state: State<'_, Arc<Mutex<AppState>>>) -> Result<(), String> {
    let (http, base) = conexao(&state).await;
    postar(
        &http,
        &api(&base, &format!("execucoes/{run_id}/cancelar")),
        serde_json::json!({}),
    )
    .await?;
    Ok(())
}

const TRECHO: usize = 300;

fn cortar(s: &str) -> String {
    let mut t: String = s.chars().take(TRECHO).collect();
    if s.chars().count() > TRECHO {
        t.push('…');
    }
    t.replace('\n', " ")
}

/// Estado, resposta, erro, pendências e uma linha por ferramenta chamada.
fn resumo_execucao(e: &serde_json::Value) -> serde_json::Value {
    let mut passos = Vec::new();
    for m in e["mensagens"].as_array().into_iter().flatten() {
        match m["papel"].as_str() {
            Some("assistente") => {
                for c in m["chamadas"].as_array().into_iter().flatten() {
                    passos.push(format!(
                        "→ {} {}",
                        c["nome"].as_str().unwrap_or("?"),
                        cortar(&c["argumentos"].to_string())
                    ));
                }
            }
            Some("resultado_ferramenta") => {
                let texto: Vec<&str> = m["partes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|p| p["texto"].as_str())
                    .collect();
                let marca = if m["erro"] == true { "✗" } else { "←" };
                passos.push(format!("  {marca} {}", cortar(&texto.join(" "))));
            }
            _ => {}
        }
    }
    let pendentes: Vec<serde_json::Value> = e["pendentes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| {
            serde_json::json!({
                "ferramenta": c["nome"],
                "argumentos": c["argumentos"],
                "pergunta": c["argumentos"]["pergunta"],
                "opcoes": c["argumentos"]["opcoes"],
            })
        })
        .collect();
    serde_json::json!({
        "id": e["id"],
        "estado": e["estado"],
        "resposta": e["resposta"],
        "erro": e["erro"].as_str().or_else(|| e["motivo_fim"].as_str()),
        "pendentes": pendentes,
        "passos": passos,
    })
}

#[tauri::command]
async fn list_skills(state: State<'_, Arc<Mutex<AppState>>>) -> Result<IpcResponse, String> {
    let (http, base) = conexao(&state).await;
    let v = obter(&http, &api(&base, "skills")).await?;
    let lista = v
        .as_array()
        .or_else(|| v["skills"].as_array())
        .cloned()
        .unwrap_or_default();
    let skills = lista
        .iter()
        .map(|k| SkillSummary {
            name: k["name"]
                .as_str()
                .or_else(|| k["nome"].as_str())
                .unwrap_or("?")
                .to_string(),
            description: k["description"]
                .as_str()
                .or_else(|| k["descricao"].as_str())
                .unwrap_or("")
                .to_string(),
            category: k["category"]
                .as_str()
                .or_else(|| k["categoria"].as_str())
                .map(str::to_string),
        })
        .collect();
    Ok(IpcResponse::Skills { skills })
}

/// Os playbooks SOAR (`GET /api/v1/soar/playbooks`).
#[tauri::command]
async fn list_playbooks(state: State<'_, Arc<Mutex<AppState>>>) -> Result<IpcResponse, String> {
    let (http, base) = conexao(&state).await;
    let v = obter(&http, &api(&base, "soar/playbooks")).await?;
    let playbooks = v
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| {
            let nome = p["name"].as_str().unwrap_or("?").to_string();
            PlaybookSummary {
                id: nome.clone(),
                description: format!(
                    "versão {} · {} gatilhos",
                    p["version"].as_str().unwrap_or("?"),
                    p["triggers_count"].as_u64().unwrap_or(0)
                ),
                name: nome,
                steps: p["states_count"].as_u64().unwrap_or(0) as usize,
            }
        })
        .collect();
    Ok(IpcResponse::Playbooks { playbooks })
}

/// O gateway não tem rota de ação avulsa: ações passam por um bot (`send_prompt`), que
/// respeita `[aprovacao]` e deixa rastro. Responde com erro claro em vez de chamar uma rota
/// que não existe.
#[tauri::command]
async fn execute_action(
    provider: String,
    action: String,
    _params: serde_json::Value,
) -> Result<IpcResponse, String> {
    Ok(IpcResponse::ActionResult {
        success: false,
        result: None,
        error: Some(format!(
            "{provider}/{action}: ações avulsas não existem no gateway; peça a um bot pelo chat"
        )),
    })
}

#[tauri::command]
async fn open_external(url: String) -> Result<(), String> {
    open::that(&url).map_err(|e| format!("Failed to open URL: {e}"))
}

#[tauri::command]
async fn minimize_to_tray(state: State<'_, Arc<Mutex<AppState>>>) -> Result<(), String> {
    let s = state.lock().await;
    s.tray.set_visible(false).await;
    Ok(())
}

/// Ainda não há canal de atualização: responde `NoUpdate` sem chamar o gateway.
#[tauri::command]
async fn check_update() -> Result<IpcResponse, String> {
    Ok(IpcResponse::NoUpdate)
}

#[tauri::command]
async fn is_first_run(state: State<'_, Arc<Mutex<AppState>>>) -> Result<bool, String> {
    let s = state.lock().await;
    // App-level config lives next to the Agents root (~/Zylos/)
    let config_dir = s
        .workspace
        .agents_root()
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."))
        .to_path_buf();
    let marker = config_dir.join(".onboarding_complete");
    Ok(!marker.exists())
}

#[tauri::command]
async fn complete_onboarding(
    gateway_url: Option<String>,
    state: State<'_, Arc<Mutex<AppState>>>,
) -> Result<IpcResponse, String> {
    let mut s = state.lock().await;

    // Update gateway URL if provided
    if let Some(ref url) = gateway_url {
        s.config.gateway_url = url.clone();
    }

    // Persist config to default location
    let config_dir = s
        .workspace
        .agents_root()
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."))
        .to_path_buf();
    std::fs::create_dir_all(&config_dir)
        .map_err(|e| format!("Failed to create config dir: {e}"))?;
    let config_path = config_dir.join("desktop-config.json");
    s.config
        .save(&config_path)
        .map_err(|e| format!("Failed to save config: {e}"))?;

    // Create onboarding marker
    let marker = config_dir.join(".onboarding_complete");
    std::fs::write(&marker, "true")
        .map_err(|e| format!("Failed to write onboarding marker: {e}"))?;

    tracing::info!("Onboarding completed. gateway={:?}", gateway_url);

    Ok(IpcResponse::ActionResult {
        success: true,
        result: None,
        error: None,
    })
}

// ---------------------------------------------------------------------------
// Application Setup
// ---------------------------------------------------------------------------

fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,zylos_desktop=debug".into()),
        )
        .init();

    let config = DesktopConfig::default();

    // Resolve gateway binary path relative to app executable
    let app_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));
    let gateway_bin = GatewayManager::resolve_binary(&app_dir);

    let state = Arc::new(Mutex::new(AppState {
        gateway: GatewayManager::new(gateway_bin, None),
        tray: TrayManager::new(),
        workspace: WorkspaceManager::new(),
        notifications: NotificationManager::new(),
        config: config.clone(),
        http: reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .expect("Failed to build HTTP client"),
    }));

    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .manage(state.clone())
        .setup(move |app| {
            let handle = app.handle().clone();

            // Auto-start embedded gateway
            let gateway_state = state.clone();
            tauri::async_runtime::spawn(async move {
                let s = gateway_state.lock().await;
                match s.gateway.start().await {
                    Ok(status) => {
                        tracing::info!(
                            "Embedded gateway started: pid={:?}, running={}",
                            status.pid,
                            status.running
                        );
                    }
                    Err(e) => {
                        tracing::error!("Failed to start embedded gateway: {e}");
                    }
                }
            });

            // Set up notification manager with app handle
            let notif_state = state.clone();
            tauri::async_runtime::spawn(async move {
                let s = notif_state.lock().await;
                s.notifications.set_app_handle(handle.clone()).await;
            });

            // Set up system tray
            let tray_state = state.clone();
            tauri::async_runtime::spawn(async move {
                let s = tray_state.lock().await;
                s.tray
                    .set_status(zylos_desktop::tray::TrayStatus::Healthy)
                    .await;
                tracing::info!("System tray initialized");
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_status,
            list_bots,
            send_prompt,
            get_run,
            decide_run,
            answer_run,
            cancel_run,
            list_skills,
            list_playbooks,
            execute_action,
            open_external,
            minimize_to_tray,
            check_update,
            is_first_run,
            complete_onboarding,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn resumo_mostra_ferramentas_e_pendencias() {
        let e = json!({
            "id": "x", "estado": "aguardando_aprovacao", "resposta": null,
            "mensagens": [
                {"papel": "usuario", "partes": [{"texto": "oi"}]},
                {"papel": "assistente", "chamadas": [{"nome": "matematica.calcular", "argumentos": {"expressao": "2*3"}}]},
                {"papel": "resultado_ferramenta", "erro": false, "partes": [{"texto": "6"}]}
            ],
            "pendentes": [{"nome": "humano.perguntar", "argumentos": {"pergunta": "Qual?", "opcoes": ["a", "b"]}}]
        });
        let r = resumo_execucao(&e);
        assert_eq!(
            r["passos"][0],
            r#"→ matematica.calcular {"expressao":"2*3"}"#
        );
        assert_eq!(r["passos"][1], "  ← 6");
        assert_eq!(r["pendentes"][0]["pergunta"], "Qual?");
        assert_eq!(r["pendentes"][0]["opcoes"][1], "b");
    }

    #[test]
    fn rota_da_api() {
        assert_eq!(api("http://h:3000/", "bots"), "http://h:3000/api/v1/bots");
    }
}
