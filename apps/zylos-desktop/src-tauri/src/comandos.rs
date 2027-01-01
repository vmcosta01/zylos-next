//! Comandos que o cockpit chama pelo IPC do Tauri (`window.__TAURI__.core.invoke`).
//!
//! A ponte do lado do cockpit é `apps/zylos-cockpit/src/nativo.rs`. Tudo o que é dado do
//! zylos (bots, execuções, aprovações) o cockpit busca direto no gateway por HTTP; aqui só
//! fica o que é do computador: o processo do gateway, pastas, configuração do desktop e sair.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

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

/// A chave de aprovação deste computador (F39.48), criada na primeira vez.
fn chave_aprovacao() -> Result<zylos_approval::assinatura_local::ChaveLocal, String> {
    use zylos_approval::assinatura_local::{caminho_chave_padrao, ChaveLocal};
    let caminho = caminho_chave_padrao(|k| std::env::var(k).ok())
        .ok_or("não achei a pasta do usuário (USERPROFILE ou HOME)")?;
    if let Some(pai) = caminho.parent() {
        std::fs::create_dir_all(pai)
            .map_err(|e| format!("não deu para criar {}: {e}", pai.display()))?;
    }
    ChaveLocal::abrir_ou_criar(&caminho)
}

/// F39.48: assina a aprovação que a pessoa acabou de clicar no cockpit. A decisão vai
/// presa ao pedido e aos argumentos que o gateway mostrou; o gateway confere a chave.
#[tauri::command]
pub fn assinar_aprovacao(
    janela: tauri::WebviewWindow,
    aprovacao_id: String,
    decisao: String,
    arguments_json: String,
) -> Result<zylos_approval::assinatura_local::DecisaoAssinada, String> {
    if !matches!(
        decisao.as_str(),
        "allow_once" | "allow_session" | "allow_always"
    ) {
        return Err(format!("decisão inválida: {decisao}"));
    }
    // Só as janelas do próprio cockpit assinam (revisão Opus): outra janela que o app
    // venha a abrir não ganha a chave de aprovação.
    if ![crate::JANELA_PRINCIPAL, crate::atalhos::JANELA_RAPIDA].contains(&janela.label()) {
        return Err("assinatura só pela janela do cockpit".into());
    }
    let hash = zylos_approval::assinatura_local::hash_argumentos(&arguments_json);
    Ok(chave_aprovacao()?.assinar(&aprovacao_id, &decisao, &hash, chrono::Utc::now()))
}

/// A chave pública, para cadastrar no gateway (`ZYLOS_APROVACAO_CHAVES`).
#[tauri::command]
pub fn chave_aprovacao_publica() -> Result<String, String> {
    Ok(chave_aprovacao()?.publica_hex())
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
    /// Onde os dados estão agora (só leitura; muda com `mover_dados`).
    pub pasta_dados: String,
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
        pasta_dados: state.caminhos.dados.display().to_string(),
    }
}

/// Grava a configuração. Devolve `true` quando a troca só vale depois de reiniciar o app
/// (mudou o gateway usado).
#[tauri::command]
pub fn salvar_config_desktop(
    mut nova: ConfigDesktop,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let atual = state.config();
    // Chaves do cofre e pastas ligadas só mudam pelos comandos próprios.
    nova.chaves_no_cofre = atual.chaves_no_cofre.clone();
    nova.pastas_ligadas = atual.pastas_ligadas.clone();
    nova.searxng_url = atual.searxng_url.clone();
    nova.controle_computador = atual.controle_computador.clone();
    nova.celular = atual.celular;
    nova.celular_fora = atual.celular_fora;
    // Token omitido na tela = manter o que já estava.
    if let (Some(n), Some(a)) = (nova.gateway_remoto.as_mut(), atual.gateway_remoto.as_ref()) {
        if n.token.is_none() && n.url == a.url {
            n.token = a.token.clone();
        }
    }
    let atalho_antigo = atual.atalho_pergunta.clone();
    let atalho_novo = nova.atalho_pergunta.clone();
    crate::atalhos::ler_atalho(&atalho_novo)?;
    let reiniciar = nova.gateway_remoto != atual.gateway_remoto
        || nova.usar_gateway_existente != atual.usar_gateway_existente;
    state
        .salvar_config(nova)
        .map_err(|e| format!("não deu para gravar a configuração: {e}"))?;
    crate::atalhos::trocar(&app, &atalho_antigo, &atalho_novo);
    Ok(reiniciar)
}

/// Sair de verdade (menu da bandeja ou `Ctrl+Q`): encerra o gateway embutido e fecha o app.
#[tauri::command]
pub fn sair(app: AppHandle) {
    app.exit(0);
}

/// Link `zylos://` que abriu o app antes de o cockpit carregar (entregue uma vez só).
#[tauri::command]
pub fn pedido_pendente(app: AppHandle) -> Option<serde_json::Value> {
    use tauri::Manager;
    let d = app.try_state::<crate::deep_link::Pendente>()?.tirar()?;
    let (destino, id) = d.para_evento();
    Some(serde_json::json!({ "destino": destino, "execucao_id": id }))
}

/// Mostra e foca a janela principal.
#[tauri::command]
pub fn mostrar_janela(app: AppHandle) {
    crate::mostrar_principal(&app);
}

/// Pergunta rápida: leva a execução (ou o chat do bot) para a janela principal e esconde a
/// janela pequena. Só aceita os destinos que o cockpit conhece.
#[tauri::command]
pub fn abrir_no_principal(app: AppHandle, destino: String, id: String) -> Result<(), String> {
    let destino: &'static str = match destino.as_str() {
        "execucao" => "execucao",
        "chat" => "chat",
        _ => return Err(format!("destino desconhecido: {destino}")),
    };
    crate::atalhos::esconder(&app);
    crate::notificacoes::abrir_no_cockpit(&app, destino, &id);
    Ok(())
}

/// Esconde a janela de pergunta rápida (`Esc`).
#[tauri::command]
pub fn esconder_rapida(app: AppHandle) {
    crate::atalhos::esconder(&app);
}

/// Se o Zylos abre sozinho no login (lido do sistema).
#[tauri::command]
pub fn inicio_com_sistema(app: AppHandle) -> bool {
    crate::inicio::ligado(&app)
}

/// Liga ou desliga o início com o sistema; devolve o estado que ficou valendo.
#[tauri::command]
pub fn definir_inicio_com_sistema(app: AppHandle, ligar: bool) -> Result<bool, String> {
    crate::inicio::definir(&app, ligar)
}

/// Leva a lista nova de chaves para a configuração e para o gateway embutido (reinicia).
fn aplicar_chaves(state: &AppState, nomes: Vec<String>) -> Result<(), String> {
    let mut cfg = state.config();
    cfg.chaves_no_cofre = nomes;
    aplicar_ao_gateway(state, cfg)
}

/// Grava a configuração e reinicia o gateway embutido com o ambiente novo (chaves e pastas).
fn aplicar_ao_gateway(state: &AppState, cfg: crate::config::ConfigDesktop) -> Result<(), String> {
    let vars = crate::ambiente_do_gateway(&cfg);
    state
        .salvar_config(cfg)
        .map_err(|e| format!("não deu para gravar a configuração: {e}"))?;
    state.gateway.trocar_ambiente(vars);
    state.gateway.reiniciar();
    Ok(())
}

/// Liga ou desliga "Permitir acesso do celular" (F29) e reinicia o gateway embutido com a
/// porta do celular aberta ou fechada.
#[tauri::command]
pub fn definir_celular(ligar: bool, state: State<'_, AppState>) -> Result<(), String> {
    let mut cfg = state.config();
    if cfg.celular == ligar {
        return Ok(());
    }
    cfg.celular = ligar;
    aplicar_ao_gateway(&state, cfg)
}

/// Liga ou desliga "Usar fora de casa" (32.12) e reinicia o gateway embutido com o túnel
/// QUIC aberto ou fechado. Só vale com "Permitir acesso do celular" ligado.
#[tauri::command]
pub fn definir_celular_fora(ligar: bool, state: State<'_, AppState>) -> Result<(), String> {
    let mut cfg = state.config();
    if cfg.celular_fora == ligar {
        return Ok(());
    }
    cfg.celular_fora = ligar;
    aplicar_ao_gateway(&state, cfg)
}

/// Nomes das chaves guardadas no cofre do sistema (nunca os valores).
#[tauri::command]
pub fn chaves_no_cofre(state: State<'_, AppState>) -> Vec<String> {
    state.config().chaves_no_cofre
}

/// Guarda uma chave de provedor no cofre do sistema e reinicia o gateway embutido com ela.
#[tauri::command]
pub fn guardar_chave(
    nome: String,
    valor: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut nomes = state.config().chaves_no_cofre;
    crate::segredos::guardar(&crate::segredos::CofreSistema, &mut nomes, &nome, &valor)?;
    aplicar_chaves(&state, nomes)
}

/// Apaga a chave do cofre e reinicia o gateway embutido sem ela.
#[tauri::command]
pub fn apagar_chave(nome: String, state: State<'_, AppState>) -> Result<(), String> {
    let mut nomes = state.config().chaves_no_cofre;
    crate::segredos::apagar(&crate::segredos::CofreSistema, &mut nomes, &nome)?;
    aplicar_chaves(&state, nomes)
}

/// Importa as chaves do `.env` do Hermes para o cofre; com `apagar`, apaga o arquivo depois
/// (só quando ele tinha apenas chaves e todas foram conferidas no cofre).
#[tauri::command]
pub fn importar_chaves_hermes(
    apagar: bool,
    state: State<'_, AppState>,
) -> Result<crate::segredos::Importacao, String> {
    let arquivo = crate::segredos::env_hermes(&|n| std::env::var(n).ok()).ok_or(
        "nenhum .env do Hermes encontrado (HERMES_HOME, %LOCALAPPDATA%\\hermes, ~/.hermes)",
    )?;
    let mut nomes = state.config().chaves_no_cofre;
    let r =
        crate::segredos::importar(&crate::segredos::CofreSistema, &mut nomes, &arquivo, apagar)?;
    aplicar_chaves(&state, nomes)?;
    Ok(r)
}

fn casa() -> Result<std::path::PathBuf, String> {
    dirs::home_dir().ok_or_else(|| "pasta do usuário não encontrada".to_string())
}

/// O que já existe na máquina para importar (19.C3): `~/.zylos`, `.env` do Hermes e o desktop
/// antigo. Só caminhos e nomes.
#[tauri::command]
pub fn detectar_configuracao() -> Result<crate::importar::Encontrado, String> {
    let env = crate::segredos::env_hermes(&|n| std::env::var(n).ok());
    Ok(crate::importar::detectar(&casa()?, env))
}

/// Copia bots do desktop antigo para `~/.zylos/bots` (sem sobrescrever).
#[tauri::command]
pub fn importar_bots_antigos(
    nomes: Vec<String>,
) -> Result<crate::importar::BotsImportados, String> {
    let casa = casa()?;
    let achado = crate::importar::detectar(&casa, None);
    let origem = achado
        .pasta_bots_antiga
        .ok_or("nenhuma pasta de bots do desktop antigo encontrada")?;
    let destino = crate::pastas::pasta_bots().ok_or("pasta de bots não encontrada")?;
    crate::importar::copiar_bots(std::path::Path::new(&origem), &destino, &nomes)
        .map_err(|e| format!("não deu para copiar os bots: {e}"))
}

/// Abre o seletor de pasta do sistema (19.B8). `None` = a pessoa cancelou.
#[tauri::command]
pub async fn escolher_pasta(app: AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title("Escolha a pasta de trabalho do bot")
            .blocking_pick_folder()
            .and_then(|p| p.into_path().ok())
            .map(|p| p.display().to_string())
    })
    .await
    .ok()
    .flatten()
}

/// Bots ligados a pastas do computador.
#[tauri::command]
pub fn pastas_ligadas(state: State<'_, AppState>) -> Vec<crate::pastas::PastaLigada> {
    state.config().pastas_ligadas
}

/// Liga o bot a uma pasta (com ou sem escrita) e reinicia o gateway embutido com ela aprovada.
#[tauri::command]
pub fn ligar_pasta(
    bot: String,
    caminho: String,
    escrita: bool,
    state: State<'_, AppState>,
) -> Result<crate::pastas::PastaLigada, String> {
    let bots = crate::pastas::pasta_bots().ok_or("pasta de bots não encontrada")?;
    let mut cfg = state.config();
    let p = crate::pastas::ligar(
        &mut cfg.pastas_ligadas,
        &bots,
        &bot,
        std::path::Path::new(&caminho),
        escrita,
    )?;
    aplicar_ao_gateway(&state, cfg)?;
    Ok(p)
}

/// Desliga o bot da pasta (volta ao espaço descartável por execução).
#[tauri::command]
pub fn desligar_pasta(bot: String, state: State<'_, AppState>) -> Result<(), String> {
    let bots = crate::pastas::pasta_bots().ok_or("pasta de bots não encontrada")?;
    let mut cfg = state.config();
    crate::pastas::desligar(&mut cfg.pastas_ligadas, &bots, &bot)?;
    aplicar_ao_gateway(&state, cfg)
}

/// Endereço do SearXNG que o gateway embutido usa (vazio = o padrão). Reinicia o gateway.
#[tauri::command]
pub fn definir_busca(
    searxng_url: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let url = searxng_url
        .map(|u| u.trim().trim_end_matches('/').to_string())
        .filter(|u| !u.is_empty());
    if let Some(u) = url.as_deref() {
        url_de_busca_ok(u)?;
    }
    let mut cfg = state.config();
    if cfg.searxng_url == url {
        return Ok(());
    }
    cfg.searxng_url = url;
    aplicar_ao_gateway(&state, cfg)
}

/// Só `http(s)://` com host e sem espaços nem credenciais no endereço.
pub fn url_de_busca_ok(u: &str) -> Result<(), String> {
    let resto = u
        .strip_prefix("http://")
        .or_else(|| u.strip_prefix("https://"))
        .ok_or("o endereço do SearXNG começa com http:// ou https://")?;
    let host = resto.split('/').next().unwrap_or("");
    if host.is_empty() || host.contains('@') || u.chars().any(char::is_whitespace) {
        return Err(format!("endereço do SearXNG inválido: {u}"));
    }
    Ok(())
}

/// Commit completo: 40 caracteres hexadecimais.
fn sha_valido(sha: &str) -> bool {
    sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Título do PR para a janela: sem caracteres de controle e com no máximo 120 caracteres
/// (termina com '…' se cortou). O título vem do PR, que qualquer um pode escrever.
fn titulo_limpo(t: &str) -> String {
    let filtrado: String = t.chars().filter(|c| !c.is_control()).collect();
    let filtrado = filtrado.trim();
    if filtrado.chars().count() <= 120 {
        return filtrado.to_string();
    }
    let mut s: String = filtrado.chars().take(120).collect();
    s.push('…');
    s
}

/// Há uma janela de aprovação aberta agora.
static JANELA_ABERTA: AtomicBool = AtomicBool::new(false);
/// Quando a última janela de aprovação abriu.
static ULTIMA_JANELA: Mutex<Option<Instant>> = Mutex::new(None);

/// Solta a marca de janela aberta em qualquer saída do comando (erro, cancelar, aprovar).
struct GuardaJanela;

impl Drop for GuardaJanela {
    fn drop(&mut self) {
        JANELA_ABERTA.store(false, Ordering::SeqCst);
    }
}

/// No mínimo 5 s entre uma janela de aprovação e a seguinte.
fn pode_abrir_janela(ultima: Option<Instant>, agora: Instant) -> bool {
    ultima.is_none_or(|u| agora.saturating_duration_since(u) >= Duration::from_secs(5))
}

/// Procura o PR em `/prs/estado` (campo `pedidos`, chave em texto). Devolve (sha, título)
/// se o pedido existe e o sha é um commit completo; o título pode faltar ("").
fn achar_pedido(estado: &serde_json::Value, numero: u64) -> Option<(String, String)> {
    let pedido = estado.get("pedidos")?.get(numero.to_string())?;
    let sha = pedido.get("sha")?.as_str()?;
    if !sha_valido(sha) {
        return None;
    }
    let titulo = pedido.get("titulo").and_then(|t| t.as_str()).unwrap_or("");
    Some((sha.to_string(), titulo.to_string()))
}

/// Aprova um PR da fila pela janela de confirmação do sistema (F37.1). Número, título e
/// commit da janela vêm do gateway (`/prs/estado`), nunca do front: quem controla a página
/// não consegue mostrar um título falso. O sha do front, se vier, só serve para conferir.
/// Só o app tem o segredo que a rota `sim-janela` do gateway embutido exige; o segredo
/// nunca aparece nas mensagens. Cancelar não muda nada.
#[tauri::command]
pub async fn aprovar_pr(
    app: AppHandle,
    state: State<'_, AppState>,
    numero: u64,
    sha: Option<String>,
    titulo: Option<String>,
) -> Result<String, String> {
    use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
    // Só por compatibilidade: o título mostrado vem do gateway.
    let _ = titulo;
    let Some(segredo) = state.gateway.segredo_janela().map(str::to_string) else {
        return Err(
            "A aprovação pela janela só funciona com o gateway embutido do app. Use o botão do Telegram."
                .into(),
        );
    };
    let token = state.gateway.token().map(str::to_string);
    let http = state.http.clone();
    let base = state.gateway.situacao().url;

    let mut req = http
        .get(format!("{base}/api/v1/prs/estado"))
        .timeout(std::time::Duration::from_secs(10));
    if let Some(t) = &token {
        req = req.bearer_auth(t);
    }
    let r = req
        .send()
        .await
        .map_err(|e| format!("não falei com o gateway: {}", e.without_url()))?;
    if !r.status().is_success() {
        return Err("Não consegui ler a fila de PRs no gateway.".into());
    }
    let estado: serde_json::Value = r
        .json()
        .await
        .map_err(|_| "Não consegui ler a fila de PRs no gateway.".to_string())?;
    let Some((sha_pedido, titulo_pedido)) = achar_pedido(&estado, numero) else {
        return Err(format!("O #{numero} não está esperando o seu sim."));
    };
    if sha.is_some_and(|s| s != sha_pedido) {
        return Err(format!("O #{numero} mudou de commit; atualize a lista."));
    }

    // Uma janela por vez e um intervalo entre janelas: uma página não consegue abrir janela
    // atrás de janela até alguém clicar Aprovar por reflexo.
    if JANELA_ABERTA.swap(true, Ordering::SeqCst) {
        return Err("Já tem uma janela de aprovação aberta.".into());
    }
    let _guarda = GuardaJanela;
    {
        let mut ultima = ULTIMA_JANELA.lock().unwrap_or_else(|e| e.into_inner());
        let agora = Instant::now();
        if !pode_abrir_janela(*ultima, agora) {
            return Err("Espere alguns segundos antes de abrir outra aprovação.".into());
        }
        *ultima = Some(agora);
    }

    let url = format!("{base}/api/v1/prs/{numero}/sim-janela");
    let texto = format!(
        "Aprovar o PR #{numero} \"{}\" para entrar no master?\n\nCommit {}. Ele só entra se o teste do lote passar.",
        titulo_limpo(&titulo_pedido),
        &sha_pedido[..12]
    );
    let aprovou = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .message(texto)
            .title("Aprovar PR")
            .kind(MessageDialogKind::Warning)
            .buttons(MessageDialogButtons::OkCancelCustom(
                "Aprovar".into(),
                "Cancelar".into(),
            ))
            .blocking_show()
    })
    .await
    .map_err(|_| "a janela de confirmação falhou".to_string())?;
    if !aprovou {
        return Ok("Aprovação cancelada.".into());
    }
    let mut req = http
        .post(url)
        .header("x-zylos-janela", segredo)
        .json(&serde_json::json!({ "sha": sha_pedido }))
        .timeout(std::time::Duration::from_secs(20));
    if let Some(t) = token {
        req = req.bearer_auth(t);
    }
    let r = req
        .send()
        .await
        .map_err(|e| format!("não falei com o gateway: {}", e.without_url()))?;
    let ok = r.status().is_success();
    let v: serde_json::Value = r.json().await.unwrap_or_default();
    if ok {
        Ok(v["texto"].as_str().unwrap_or("Sim registrado.").into())
    } else {
        Err(v["error"]
            .as_str()
            .unwrap_or("o gateway recusou a aprovação")
            .into())
    }
}

#[cfg(test)]
mod testes_aprovar {
    use super::{achar_pedido, pode_abrir_janela, sha_valido, titulo_limpo};
    use serde_json::json;
    use std::time::{Duration, Instant};

    #[test]
    fn intervalo_entre_janelas() {
        let agora = Instant::now();
        assert!(pode_abrir_janela(None, agora));
        assert!(!pode_abrir_janela(
            Some(agora),
            agora + Duration::from_secs(4)
        ));
        assert!(pode_abrir_janela(
            Some(agora),
            agora + Duration::from_secs(5)
        ));
        assert!(!pode_abrir_janela(
            Some(agora + Duration::from_secs(1)),
            agora
        ));
    }

    #[test]
    fn pedido_vem_do_estado() {
        let sha = "0123456789abcdef0123456789abcdef01234567";
        let estado = json!({"pedidos": {
            "10": {"numero": 10, "sha": sha, "titulo": "Arruma bug"},
            "11": {"sha": "curto", "titulo": "x"},
            "12": {"titulo": "sem sha"},
            "7": {"sha": sha}
        }});
        assert_eq!(
            achar_pedido(&estado, 10),
            Some((sha.to_string(), "Arruma bug".to_string()))
        );
        assert_eq!(
            achar_pedido(&estado, 7),
            Some((sha.to_string(), String::new()))
        );
        assert_eq!(achar_pedido(&estado, 11), None);
        assert_eq!(achar_pedido(&estado, 12), None);
        assert_eq!(achar_pedido(&estado, 99), None);
        assert_eq!(achar_pedido(&json!({"sims": {}}), 10), None);
    }

    #[test]
    fn sha() {
        assert!(sha_valido("0123456789abcdef0123456789abcdef01234567"));
        assert!(sha_valido("0123456789ABCDEF0123456789ABCDEF01234567"));
        assert!(!sha_valido("0123456789abcdef0123456789abcdef0123456"));
        assert!(!sha_valido("0123456789abcdef0123456789abcdef0123456g"));
        assert!(!sha_valido(""));
    }

    #[test]
    fn titulo() {
        assert_eq!(titulo_limpo("abc\u{7}def"), "abcdef");
        assert_eq!(titulo_limpo("a\nb\u{1b}[31m"), "ab[31m");
        assert_eq!(titulo_limpo("  curto  "), "curto");
        let cortado = titulo_limpo(&"é".repeat(130));
        assert_eq!(cortado.chars().count(), 121);
        assert!(cortado.ends_with('…'));
    }
}

#[cfg(test)]
mod testes_busca {
    #[test]
    fn endereco_do_searxng() {
        use super::url_de_busca_ok as ok;
        assert!(ok("http://127.0.0.1:8888").is_ok());
        assert!(ok("https://busca.casa.lan/searx").is_ok());
        assert!(ok("ftp://x").is_err());
        assert!(ok("http://").is_err());
        assert!(ok("http://eu:senha@host").is_err());
        assert!(ok("http://host/a b").is_err());
    }
}

/// Últimas linhas do log do desktop ou do gateway (aba Logs do cockpit, 19.E4), mascaradas.
#[tauri::command]
pub fn ler_logs(
    fonte: String,
    linhas: Option<usize>,
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
    let prefixo = crate::diagnostico::prefixo_da_fonte(&fonte)
        .ok_or_else(|| format!("fonte de log desconhecida: {fonte}"))?;
    let conhecidos =
        crate::diagnostico::segredos_conhecidos(&state.config(), state.token.as_deref());
    Ok(crate::diagnostico::ler(
        &state.caminhos.logs,
        prefixo,
        linhas.unwrap_or(500).clamp(1, 5000),
        &conhecidos,
    ))
}

/// "Ajuda → Gerar diagnóstico" (19.E3): monta o zip, abre a pasta e devolve o caminho.
#[tauri::command]
pub async fn gerar_diagnostico(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    use crate::diagnostico as d;
    let cfg = state.config();
    let token = state.token.clone();
    // O cofre (Secret Service via zbus) bloqueia e não pode rodar dentro do runtime async:
    // lê numa thread comum.
    let (tx, rx) = tokio::sync::oneshot::channel();
    {
        let (cfg, token) = (cfg.clone(), token.clone());
        std::thread::spawn(move || {
            let _ = tx.send(d::segredos_conhecidos(&cfg, token.as_deref()));
        });
    }
    let conhecidos = rx
        .await
        .map_err(|_| "não deu para ler o cofre do sistema".to_string())?;
    let situacao = state.gateway.situacao();
    let gateway = d::perguntar_ao_gateway(&state.http, &situacao.url, token.as_deref()).await;
    let conteudo = d::Conteudo {
        resumo: serde_json::json!({
            "sistema": d::sistema(),
            "situacao_do_gateway": situacao,
            "gateway": gateway,
        }),
        desktop: d::ler(
            &state.caminhos.logs,
            "desktop",
            d::LINHAS_NO_DIAGNOSTICO,
            &conhecidos,
        ),
        gateway: d::ler(
            &state.caminhos.logs,
            "gateway",
            d::LINHAS_NO_DIAGNOSTICO,
            &conhecidos,
        ),
        config: d::config_sem_segredos(&cfg),
    };
    let agora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|x| x.as_secs())
        .unwrap_or(0);
    let pasta = state.caminhos.dados.join("diagnosticos");
    let caminho = d::gravar_zip(&pasta, agora, &conteudo, &conhecidos)
        .map_err(|e| format!("não deu para gravar o diagnóstico: {e}"))?;
    tracing::info!("diagnóstico gravado em {}", caminho.display());
    if let Err(e) = app.opener().reveal_item_in_dir(&caminho) {
        tracing::warn!("não deu para abrir a pasta do diagnóstico: {e}");
    }
    Ok(caminho.display().to_string())
}

/// Versão do app e o que o atualizador está fazendo (19.E1).
#[tauri::command]
pub fn estado_atualizacao(app: AppHandle) -> serde_json::Value {
    use tauri::Manager;
    let estado = app
        .try_state::<std::sync::Arc<crate::atualizacao::Atualizador>>()
        .map(|a| a.estado())
        .unwrap_or(crate::atualizacao::Estado::Parado);
    serde_json::json!({
        "versao_atual": app.package_info().version.to_string(),
        "estado": estado,
    })
}

/// "Procurar agora": procura no canal escolhido e baixa se houver versão nova.
#[tauri::command]
pub async fn procurar_atualizacao(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<crate::atualizacao::Estado, String> {
    use tauri::Manager;
    let a = app
        .try_state::<std::sync::Arc<crate::atualizacao::Atualizador>>()
        .ok_or("atualizador indisponível")?
        .inner()
        .clone();
    Ok(a.procurar(&app, state.config().canal_atualizacao).await)
}

/// "Reiniciar agora": para o gateway, instala a versão baixada e reabre o app.
///
/// No Windows o `install` do atualizador abre o instalador e encerra o processo na hora
/// (`std::process::exit`), sem passar pelo `RunEvent::Exit`. Se o gateway embutido ainda
/// estivesse rodando, o instalador não conseguiria trocar o `zylos-gateway.exe` e ficaria
/// parado; por isso o gateway é encerrado antes.
async fn aplicar_agora(
    app: AppHandle,
    atualizador: std::sync::Arc<crate::atualizacao::Atualizador>,
) -> Result<(), String> {
    use tauri::Manager;
    if let Some(st) = app.try_state::<AppState>() {
        let g = st.gateway.clone();
        g.encerrar().await;
    }
    if !atualizador.instalar()? {
        return Err("nenhuma versão nova baixada".into());
    }
    crate::andamento::SAIDA_DECIDIDA.store(true, std::sync::atomic::Ordering::SeqCst);
    app.restart();
}

/// "Reiniciar agora" com a escolha da pessoa sobre os trabalhos em andamento. Devolve a frase
/// da pergunta quando falta ela escolher.
#[tauri::command]
pub async fn aplicar_atualizacao(
    app: AppHandle,
    escolha: Option<crate::andamento::Escolha>,
) -> Result<Option<String>, String> {
    use crate::andamento::{decidir, Decisao};
    use tauri::Manager;
    let a = app
        .try_state::<std::sync::Arc<crate::atualizacao::Atualizador>>()
        .ok_or("atualizador indisponível")?
        .inner()
        .clone();
    if !a.tem_pronta() {
        return Err("nenhuma versão nova baixada".into());
    }
    let leitura = {
        let st = app.try_state::<AppState>().ok_or("app ainda abrindo")?;
        crate::andamento::do_app(&st).await
    };
    match decidir(&leitura, escolha.unwrap_or_default()) {
        Decisao::Seguir => {
            aplicar_agora(app, a).await?;
            Ok(None)
        }
        Decisao::Perguntar(trabalhos) => Ok(Some(crate::andamento::frase(&trabalhos))),
        Decisao::Esperar => {
            if a.comecar_espera() {
                tauri::async_runtime::spawn(async move {
                    let pode = a.esperar(&app, &app.state::<AppState>()).await;
                    if pode {
                        if let Err(mensagem) = aplicar_agora(app.clone(), a.clone()).await {
                            a.mudar(&app, crate::atualizacao::Estado::Erro { mensagem });
                        }
                    }
                });
            }
            Ok(None)
        }
    }
}

/// Cancela a espera: volta a `Pronta` e a versão entra só com a escolha da pessoa.
#[tauri::command]
pub fn cancelar_espera_atualizacao(app: AppHandle) {
    use tauri::Manager;
    if let Some(a) = app.try_state::<std::sync::Arc<crate::atualizacao::Atualizador>>() {
        a.cancelar_espera(&app);
    }
}

/// Diálogo nativo para escolher onde os dados devem morar (19.C2).
#[tauri::command]
pub async fn escolher_pasta_dados(app: AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title("Escolha a pasta nova para os dados do Zylos")
            .blocking_pick_folder()
            .and_then(|p| p.into_path().ok())
            .map(|p| p.display().to_string())
    })
    .await
    .ok()
    .flatten()
}

/// Move a pasta de dados para `destino` (19.C2): confere o destino, para o gateway, copia e
/// confere a cópia, grava o endereço novo e reabre o app. Se a cópia falha, o que foi copiado
/// é apagado, o erro aparece num aviso nativo e o app reabre com os dados onde estavam (o
/// gateway parado não volta sozinho).
#[tauri::command]
pub async fn mover_dados(app: AppHandle, destino: String) -> Result<(), String> {
    use tauri::Manager;
    let st = app.try_state::<AppState>().ok_or("app ainda abrindo")?;
    let caminhos = st.caminhos.clone();
    let destino = crate::mover::conferir_destino(
        &caminhos.base,
        &caminhos.dados,
        std::path::Path::new(destino.trim()),
    )?;
    let g = st.gateway.clone();
    g.encerrar().await;
    tracing::info!(
        "movendo os dados de {} para {}",
        caminhos.dados.display(),
        destino.display()
    );
    let (atual, base, alvo) = (
        caminhos.dados.clone(),
        caminhos.base.clone(),
        destino.clone(),
    );
    let feito = tauri::async_runtime::spawn_blocking(move || {
        let (n, bytes) = crate::mover::copiar(&atual, &alvo)?;
        crate::mover::trocar_endereco(&base, &atual, &alvo)
            .map_err(|e| format!("não deu para gravar o endereço novo: {e}"))?;
        Ok::<_, String>((n, bytes))
    })
    .await
    .map_err(|e| e.to_string())
    .and_then(|r| r);
    match feito {
        Ok((n, bytes)) => {
            tracing::info!("dados movidos: {n} arquivos, {bytes} bytes; reabrindo");
            crate::andamento::SAIDA_DECIDIDA.store(true, std::sync::atomic::Ordering::SeqCst);
            app.restart();
        }
        Err(e) => {
            tracing::warn!("mover dados falhou: {e}");
            use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
            let aviso = app.clone();
            let _ = tauri::async_runtime::spawn_blocking(move || {
                aviso
                    .dialog()
                    .message(format!("Os dados não foram movidos: {e}"))
                    .title("Mover dados")
                    .kind(MessageDialogKind::Error)
                    .blocking_show()
            })
            .await;
            app.restart();
        }
    }
}

/// Regras do controle do computador (19.G3). Ligar ou desligar reinicia o gateway embutido
/// (as ferramentas `computador.*` aparecem ou somem), e mudar o prazo das imagens também; os
/// apps e os títulos valem na hora.
#[tauri::command]
pub fn definir_controle_computador(
    controle: crate::computador::regras::ControleComputador,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut cfg = state.config();
    let reiniciar = cfg.controle_computador.ligado != controle.ligado
        || cfg.controle_computador.guardar_imagens_dias != controle.guardar_imagens_dias
        || cfg.controle_computador.imagens_escolhidas != controle.imagens_escolhidas;
    let mut controle = controle;
    controle.apps_por_bot.retain(|bot, apps| {
        apps.retain(|a| !a.trim().is_empty());
        !bot.trim().is_empty() && !apps.is_empty()
    });
    controle.titulos_bloqueados.retain(|t| !t.trim().is_empty());
    controle.computador_inteiro.retain(|b| !b.trim().is_empty());
    controle.computador_inteiro.sort();
    controle.computador_inteiro.dedup();
    controle
        .pastas_por_bot
        .retain(|bot, pastas| !bot.trim().is_empty() && !pastas.is_empty());
    for (bot, pastas) in &controle.pastas_por_bot {
        let ja_tinha = cfg.controle_computador.pastas_do_bot(bot);
        // Uma pasta já liberada pode estar num disco desligado agora: só a nova é conferida.
        for nova in pastas
            .iter()
            .filter(|p| !ja_tinha.iter().any(|j| j.caminho == p.caminho))
        {
            let caminho = nova.caminho.display();
            if !nova.caminho.is_absolute() || !nova.caminho.is_dir() {
                return Err(format!("a pasta {caminho} não existe neste computador"));
            }
            if crate::pastas::larga_demais(&nova.caminho) {
                return Err(format!(
                    "{caminho} é larga demais: escolha uma pasta dentro dela ou ligue o computador inteiro para o bot"
                ));
            }
        }
    }
    // Desligar passa sempre, mesmo com um nome desses na lista.
    let amplos = controle.nomes_amplos();
    if controle.ligado && !amplos.is_empty() {
        return Err(format!(
            "não salvei: \"{}\" é só o fabricante e não libera nada. Escreva o nome do programa, como excel ou word",
            amplos.join("\", \"")
        ));
    }
    cfg.controle_computador = controle;
    if reiniciar {
        aplicar_ao_gateway(&state, cfg)
    } else {
        state
            .salvar_config(cfg)
            .map_err(|e| format!("não deu para gravar a configuração: {e}"))
    }
}
