//! Zylos desktop: casca Tauri v2 em volta do cockpit Leptos (F19).
//!
//! O cockpit (o mesmo do navegador) é a única interface. O desktop:
//! - sobe o gateway embutido numa porta livre de `127.0.0.1` e cuida dele ([`gateway`]);
//! - ou se conecta a um gateway que já roda (configuração ou `gateway.json` do serviço);
//! - injeta `window.__ZYLOS__ = { gateway, token, desktop: true }` antes do cockpit carregar,
//!   para o cockpit saber onde está o gateway;
//! - vive na bandeja ([`bandeja`]), abre uma instância só e lembra tamanho e posição da janela.

#![deny(clippy::undocumented_unsafe_blocks)]

pub mod andamento;
pub mod apps_artefato;
pub mod atalhos;
pub mod atualizacao;
pub mod aviso_celular;
pub mod backup_gateway;
pub mod bandeja;
pub mod comandos;
pub mod computador;
pub mod config;
pub mod deep_link;
pub mod depuracao;
pub mod diagnostico;
pub mod estado;
pub mod eventos;
pub mod gateway;
pub mod gravacao;
pub mod importar;
pub mod inicio;
#[cfg(windows)]
pub mod janelas_internas;
pub mod logs;
mod memoria_janela;
pub mod menu_app;
pub mod mover;
pub mod navegacao;
pub mod notificacoes;
pub mod pastas;
pub mod segredos;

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

/// Variáveis extras do gateway embutido: as chaves do cofre do sistema (19.B9), as pastas
/// ligadas a bots (19.B8) e onde ficam os bots, as fichas de provedor e os segredos dos gatilhos.
pub fn ambiente_do_gateway(cfg: &ConfigDesktop) -> Vec<(String, String)> {
    let (mut vars, faltando) = segredos::ambiente(&segredos::CofreSistema, &cfg.chaves_no_cofre);
    if !faltando.is_empty() {
        tracing::warn!("chaves anotadas mas fora do cofre: {faltando:?}");
    }
    vars.extend(pastas::ambiente(&cfg.pastas_ligadas));
    vars.extend(pastas::ambiente_da_casa(
        pastas::pasta_bots(),
        pastas::provedores(),
        pastas::gatilhos(),
    ));
    if let Some(u) = cfg.searxng_url.as_deref() {
        vars.push(("ZYLOS_SEARXNG_URL".to_string(), u.to_string()));
    }
    if cfg.controle_computador.ligado {
        if let Some((url, token)) = computador::CANAL.get() {
            vars.push(("ZYLOS_COMPUTADOR_URL".to_string(), url.clone()));
            vars.push(("ZYLOS_COMPUTADOR_TOKEN".to_string(), token.clone()));
        }
    }
    // Sem escolha da pessoa, vai o padrão do gateway: não guarda as novas nem apaga as antigas.
    if cfg.controle_computador.imagens_escolhidas {
        vars.push((
            "ZYLOS_GUARDAR_IMAGENS_DIAS".to_string(),
            cfg.controle_computador
                .guardar_imagens_dias
                .map_or_else(|| "sempre".to_string(), |d| d.to_string()),
        ));
    }
    if cfg.celular {
        vars.push(("ZYLOS_CELULAR".to_string(), "1".to_string()));
        if cfg.celular_fora {
            vars.push(("ZYLOS_CELULAR_FORA".to_string(), "1".to_string()));
        }
    }
    vars
}

/// Mostra, tira do minimizado e foca a janela principal.
pub fn mostrar_principal<R: Runtime>(app: &AppHandle<R>) {
    if let Some(j) = app.get_webview_window(JANELA_PRINCIPAL) {
        memoria_janela::mostrar(&j);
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
                Aviso::SemSinal(msg) => {
                    bandeja::dica(&app, "Zylos: sem resposta");
                    let _ = app
                        .notification()
                        .builder()
                        .title("Zylos parou de responder")
                        .body(msg)
                        .show();
                }
                Aviso::SinalVoltou => {
                    bandeja::dica(&app, "Zylos: pronto");
                }
            }
        }
    });
}

/// Aprova ou nega pela notificação (`POST /api/v1/execucoes/:id/decidir`). O desktop fala pelo
/// loopback, que é quem pode decidir no modo local.
fn decidir(http: reqwest::Client, base: String, token: Option<String>, id: String, aprovar: bool) {
    tauri::async_runtime::spawn(async move {
        let mut corpo = serde_json::json!({ "aprovar": aprovar });
        if !aprovar {
            corpo["motivo"] = "negado pela notificação do desktop".into();
        }
        let mut req = http
            .post(format!(
                "{}/api/v1/execucoes/{id}/decidir",
                base.trim_end_matches('/')
            ))
            .json(&corpo);
        if let Some(t) = token {
            req = req.bearer_auth(t);
        }
        match req.send().await {
            Ok(r) if r.status().is_success() => {
                tracing::info!(
                    "execução {id}: {} pela notificação",
                    if aprovar { "aprovada" } else { "negada" }
                )
            }
            Ok(r) => tracing::warn!("decisão pela notificação recusada: {}", r.status()),
            Err(e) => tracing::warn!("decisão pela notificação não chegou ao gateway: {e}"),
        }
    });
}

/// Mantém a conexão com `/eventos/painel` e liga cada mudança à bandeja e às notificações.
fn ouvir_painel(
    app: AppHandle,
    ouvinte: Arc<eventos::Ouvinte>,
    http: reqwest::Client,
    url: String,
    token: Option<String>,
) {
    let mostradas = Arc::new(notificacoes::Mostradas::default());

    // Cliques nas notificações.
    let app_cliques = app.clone();
    let http_cliques = http.clone();
    let url_cliques = url.clone();
    let token_cliques = token.clone();
    notificacoes::registrar(&app, mostradas.clone(), move |pedido| {
        use notificacoes::Pedido;
        match pedido {
            Pedido::Abrir {
                destino,
                execucao_id,
            } => notificacoes::abrir_no_cockpit(&app_cliques, destino, &execucao_id),
            Pedido::Aprovar(id) => decidir(
                http_cliques.clone(),
                url_cliques.clone(),
                token_cliques.clone(),
                id,
                true,
            ),
            Pedido::Negar(id) => decidir(
                http_cliques.clone(),
                url_cliques.clone(),
                token_cliques.clone(),
                id,
                false,
            ),
        }
    });

    ouvinte.rodar(http, move || url.clone(), token);
    let mut rx = ouvinte.assinar();
    let ouvinte2 = ouvinte.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            let m = match rx.recv().await {
                Ok(m) => m,
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => None,
                Err(_) => return,
            };
            let painel = ouvinte2.painel();
            bandeja::atualizar(&app, &painel);
            let Some(m) = m else { continue };
            let em_foco = app
                .get_webview_window(JANELA_PRINCIPAL)
                .and_then(|j| j.is_focused().ok())
                .unwrap_or(false);
            let pref = app
                .try_state::<AppState>()
                .map(|s| s.config().notificacoes)
                .unwrap_or_default();
            if let Some(aviso) = notificacoes::montar(&m, em_foco, &pref) {
                notificacoes::mostrar(&app, &mostradas, aviso);
            }
        }
    });
}

/// Links `zylos://`: registra o esquema (Linux e Windows em desenvolvimento; os instaladores
/// registram na instalação), guarda o link da partida e escuta os que chegam depois.
fn preparar_links(app: &mut tauri::App) {
    use tauri_plugin_deep_link::DeepLinkExt;
    app.manage(deep_link::Pendente::default());
    #[cfg(any(target_os = "linux", all(debug_assertions, windows)))]
    if let Err(e) = app.deep_link().register_all() {
        tracing::warn!("esquema zylos:// não registrado: {e}");
    }
    let na_partida = app
        .deep_link()
        .get_current()
        .ok()
        .flatten()
        .and_then(|urls| deep_link::primeiro(urls.iter().map(|u| u.as_str())))
        .or_else(|| {
            let args: Vec<String> = std::env::args().skip(1).collect();
            deep_link::primeiro(args.iter().map(String::as_str))
        });
    if let Some(d) = na_partida {
        tracing::info!("aberto por link: {d:?}");
        app.state::<deep_link::Pendente>().guardar(d);
    }
    let handle = app.handle().clone();
    app.deep_link().on_open_url(move |ev| {
        let urls = ev.urls();
        match deep_link::primeiro(urls.iter().map(|u| u.as_str())) {
            Some(d) => {
                let (destino, id) = d.para_evento();
                notificacoes::abrir_no_cockpit(&handle, destino, id);
            }
            // Sem o texto: o link vem de fora e pode trazer segredo.
            None => tracing::warn!("link recusado ({} recebido(s))", urls.len()),
        }
    });
}

pub fn run() {
    // Terminal e arquivo diário em `<dados>/logs/desktop-AAAA-MM-DD.log` (19.E4).
    {
        use tracing_subscriber::layer::SubscriberExt;
        use tracing_subscriber::util::SubscriberInitExt;
        let arquivo = logs::Escritor(logs::ArquivoDiario::novo(
            Caminhos::padrao().logs,
            "desktop",
        ));
        tracing_subscriber::registry()
            .with(
                tracing_subscriber::EnvFilter::try_from_default_env()
                    .unwrap_or_else(|_| "info".into()),
            )
            .with(tracing_subscriber::fmt::layer())
            .with(
                tracing_subscriber::fmt::layer()
                    .with_ansi(false)
                    .with_writer(arquivo),
            )
            .init();
    }

    let builder = tauri::Builder::default();
    // Menu da aplicação só no macOS (19.B11); nos outros a janela segue sem menu.
    #[cfg(target_os = "macos")]
    let builder = builder
        .menu(menu_app::criar)
        .on_menu_event(|app, ev| menu_app::tratar(app, ev.id().as_ref()));
    builder
        // Primeiro plugin: uma segunda abertura só foca a janela que já existe.
        // Com o recurso `deep-link`, um `zylos://` aberto com o app rodando chega pelo
        // `on_open_url` abaixo; aqui só trazemos a janela.
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            // Uma segunda partida pelo login (`--minimizado`) não traz a janela.
            if !inicio::minimizado(&args) {
                mostrar_principal(app);
            }
        }))
        .plugin(tauri_plugin_deep_link::init())
        // Tamanho e posição sim; visibilidade não (a partida pelo login fica só na bandeja).
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(
                    tauri_plugin_window_state::StateFlags::all()
                        - tauri_plugin_window_state::StateFlags::VISIBLE,
                )
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(atalhos::plugin())
        .plugin(inicio::plugin())
        // Só o lado Rust usa o diálogo (escolher pasta); o front não tem permissão de dialog.
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let caminhos = Caminhos::padrao();
            caminhos.criar()?;
            if let Some(antiga) = mover::limpar_pendente(&caminhos.base, &caminhos.dados) {
                tracing::info!("pasta de dados antiga apagada: {}", antiga.display());
            }
            tracing::info!("pasta de dados: {}", caminhos.dados.display());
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
            // Controle do computador (19.G): o servidor local sobe sempre (barato); o gateway só
            // recebe o endereço com o controle ligado nas Preferências.
            let config = Arc::new(RwLock::new(cfg.clone()));
            let controle = {
                let cfg_vivo = config.clone();
                let regras = move || {
                    cfg_vivo
                        .read()
                        .map(|c| c.controle_computador.clone())
                        .unwrap_or_default()
                };
                Arc::new(computador::Controle::novo(
                    Arc::new(computador::maquina::Real::default()),
                    Arc::new(regras),
                    Arc::new(computador::AvisosTauri {
                        app: app.handle().clone(),
                    }),
                    caminhos.dados.join("computador"),
                ))
            };
            match computador::servir(controle.clone()) {
                Ok(url) => {
                    let _ = computador::CANAL.set((url, controle.token.clone()));
                }
                Err(e) => tracing::warn!("controle do computador indisponível: {e}"),
            }
            controle.vigiar_pessoa();
            controle.apagar_imagens_de_tempos_em_tempos();
            {
                // F67.11: uma captura de teste (permissão de gravação de tela) para o doutor.
                let c = controle.clone();
                std::thread::spawn(move || c.conferir_captura());
            }
            app.manage(controle);
            if let (Some(bots), Some(fichas)) = (pastas::pasta_bots(), pastas::provedores()) {
                match pastas::trazer_do_app(&caminhos.dados, &bots, &fichas) {
                    Ok(v) if v.is_empty() => {}
                    Ok(v) => tracing::info!("bots da pasta do app copiados para a casa: {v:?}"),
                    Err(e) => tracing::warn!("não deu para trazer os bots da pasta do app: {e}"),
                }
            }
            let vars = ambiente_do_gateway(&cfg);
            let controle = GatewayControle::iniciar_com_ambiente(
                origem,
                // A versão do gateway embutido é a do pacote (a tag do release), não a do crate.
                Opcoes {
                    versao_gateway: app.package_info().version.to_string(),
                    ..Opcoes::default()
                },
                http.clone(),
                vars,
            );
            // Remoto: o token da configuração. Embutido: o token do processo (19.D3).
            let token = token.or_else(|| controle.token().map(str::to_string));

            let ouvinte = eventos::Ouvinte::novo();
            app.manage(AppState {
                gateway: controle.clone(),
                ouvinte: ouvinte.clone(),
                http: http.clone(),
                config,
                caminhos,
                token: token.clone(),
            });
            app.manage(Arc::new(gravacao::Gravador::novo(
                app.state::<AppState>().caminhos.dados.join("gravacoes"),
            )));

            let script = script_inicial(&url, token.as_deref());
            let minimizado = inicio::minimizado(std::env::args());
            if minimizado {
                tracing::info!("partida pelo login: só a bandeja");
            }
            let mut janela = WebviewWindowBuilder::new(
                app,
                JANELA_PRINCIPAL,
                WebviewUrl::App("index.html".into()),
            )
            .on_navigation(navegacao::tratador(app.handle().clone()));
            if let Some(args) = depuracao::do_ambiente() {
                tracing::info!(
                    "porta de depuração da WebView2 ligada ({})",
                    depuracao::VARIAVEL
                );
                janela = janela.additional_browser_args(&args);
            }
            let janela = janela
                .title("Zylos")
                .visible(!minimizado)
                // Soltar arquivos chega ao cockpit como no navegador (anexos do chat, 19.B7).
                .disable_drag_drop_handler()
                .inner_size(1280.0, 860.0)
                .min_inner_size(900.0, 600.0)
                .center()
                .initialization_script(&script)
                .build()?;
            if minimizado {
                memoria_janela::baixa(&janela, true);
            }
            app.manage(atalhos::ScriptInicial(script));
            app.manage(apps_artefato::Trava::default());
            // F47.9: apps de artefato marcados para abrir na partida (não na partida minimizada).
            if !minimizado {
                let dados = app.state::<AppState>().caminhos.dados.clone();
                apps_artefato::abrir_os_do_inicio(app.handle(), &dados);
            }
            let atalho = app.state::<AppState>().config().atalho_pergunta;
            atalhos::registrar(app.handle(), &atalho);

            preparar_links(app);
            bandeja::criar(app.handle())?;
            // Depois da bandeja e do atalho: as janelas internas já existem (defeito 211).
            #[cfg(windows)]
            for classe in
                janelas_internas::proteger(&janelas_internas::classes(&app.config().identifier))
            {
                tracing::warn!("janela interna sem proteção contra fechar por fora: {classe}");
            }
            ouvir_avisos(app.handle().clone(), controle);
            ouvir_painel(app.handle().clone(), ouvinte, http, url, token);
            let atualizador = atualizacao::Atualizador::novo();
            app.manage(atualizador.clone());
            atualizacao::iniciar(app.handle().clone(), atualizador);
            aviso_celular::vigiar(app.handle().clone());
            Ok(())
        })
        .on_window_event(|janela, ev| {
            if janela.label() == atalhos::JANELA_RAPIDA {
                match ev {
                    // Como um lançador: clicou fora, some; fechar só esconde (a janela é reusada).
                    WindowEvent::Focused(false) => atalhos::esconder(janela.app_handle()),
                    WindowEvent::CloseRequested { api, .. } => {
                        api.prevent_close();
                        atalhos::esconder(janela.app_handle());
                    }
                    _ => {}
                }
                return;
            }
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
                    if let Some(j) = janela.app_handle().get_webview_window(JANELA_PRINCIPAL) {
                        memoria_janela::esconder(&j);
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            comandos::estado_gateway,
            comandos::status,
            comandos::reiniciar_gateway,
            comandos::definir_celular,
            comandos::definir_celular_fora,
            comandos::aprovar_pr,
            comandos::abrir_pasta_logs,
            comandos::abrir_pasta_dados,
            comandos::config_desktop,
            comandos::salvar_config_desktop,
            comandos::sair,
            comandos::assinar_aprovacao,
            comandos::chave_aprovacao_publica,
            comandos::pedido_pendente,
            comandos::mostrar_janela,
            comandos::abrir_no_principal,
            comandos::esconder_rapida,
            comandos::inicio_com_sistema,
            comandos::definir_inicio_com_sistema,
            comandos::chaves_no_cofre,
            comandos::guardar_chave,
            comandos::apagar_chave,
            comandos::importar_chaves_hermes,
            comandos::detectar_configuracao,
            comandos::importar_bots_antigos,
            comandos::escolher_pasta,
            comandos::pastas_ligadas,
            comandos::ligar_pasta,
            comandos::desligar_pasta,
            comandos::definir_busca,
            comandos::ler_logs,
            comandos::gerar_diagnostico,
            comandos::estado_atualizacao,
            comandos::procurar_atualizacao,
            comandos::aplicar_atualizacao,
            comandos::cancelar_espera_atualizacao,
            comandos::escolher_pasta_dados,
            comandos::mover_dados,
            comandos::definir_controle_computador,
            apps_artefato::apps_artefato,
            apps_artefato::instalar_app_artefato,
            apps_artefato::desinstalar_app_artefato,
            apps_artefato::abrir_app_artefato,
            apps_artefato::meu_app_artefato,
            apps_artefato::pedido_app_artefato,
            apps_artefato::responder_permissao_app,
            gravacao::gravacao_estado,
            gravacao::gravacao_microfones,
            gravacao::gravacoes,
            gravacao::gravacao_comecar,
            gravacao::gravacao_ordem,
            gravacao::gravacao_montar,
            gravacao::gravacao_abrir,
            gravacao::gravacao_foto,
            gravacao::gravacao_quadro,
            gravacao::gravacao_cobrir,
            gravacao::gravacao_conferir,
            gravacao::gravacao_aceitar_fotos,
            gravacao::gravacao_cortar,
            gravacao::gravacao_texto,
            gravacao::gravacao_salvar_guia,
            gravacao::gravacao_documento,
            gravacao::gravacao_apagar,
        ])
        .build(tauri::generate_context!())
        .expect("erro ao montar o app Tauri")
        .run(|app, ev| {
            match ev {
                RunEvent::ExitRequested { api, code, .. } => {
                    if andamento::SAIDA_DECIDIDA.load(std::sync::atomic::Ordering::SeqCst)
                        || code == Some(tauri::RESTART_EXIT_CODE)
                    {
                        return;
                    }
                    api.prevent_exit();
                    andamento::perguntar_e_sair(app.clone(), code.unwrap_or(0));
                }
                RunEvent::Exit => {
                    if let Some(g) = app.try_state::<Arc<gravacao::Gravador>>() {
                        g.encerrar();
                    }
                    if let Some(st) = app.try_state::<AppState>() {
                        let g = st.gateway.clone();
                        tauri::async_runtime::block_on(async move { g.encerrar().await });
                    }
                    // Versão nova já baixada entra ao sair (19.E1), com o gateway já parado.
                    if let Some(a) = app.try_state::<Arc<atualizacao::Atualizador>>() {
                        match a.instalar() {
                            Ok(true) => tracing::info!("versão nova instalada ao sair"),
                            Ok(false) => {}
                            Err(e) => tracing::warn!("{e}"),
                        }
                    }
                }
                _ => {}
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

    #[test]
    fn gateway_embutido_usa_os_bots_e_as_fichas_da_casa() {
        let vars = ambiente_do_gateway(&ConfigDesktop::default());
        let tem = |nome: &str, caminho: std::path::PathBuf| {
            vars.iter()
                .any(|(k, v)| k == nome && std::path::Path::new(v) == caminho)
        };
        assert!(tem("ZYLOS_BOTS_DIR", pastas::pasta_bots().unwrap()));
        assert!(tem("ZYLOS_PROVEDORES", pastas::provedores().unwrap()));
    }

    #[test]
    fn prazo_das_imagens_chega_ao_gateway() {
        let prazo = |dias, escolhidas| {
            let mut cfg = ConfigDesktop::default();
            cfg.controle_computador.guardar_imagens_dias = dias;
            cfg.controle_computador.imagens_escolhidas = escolhidas;
            ambiente_do_gateway(&cfg)
                .into_iter()
                .find(|(k, _)| k == "ZYLOS_GUARDAR_IMAGENS_DIAS")
                .map(|(_, v)| v)
        };
        assert_eq!(prazo(Some(7), true).as_deref(), Some("7"));
        assert_eq!(prazo(None, true).as_deref(), Some("sempre"));
        assert_eq!(prazo(Some(0), false), None);
    }

    #[test]
    fn chave_do_celular_liga_a_porta_no_gateway_embutido() {
        let tem = |c: &ConfigDesktop| {
            ambiente_do_gateway(c)
                .iter()
                .any(|(k, v)| k == "ZYLOS_CELULAR" && v == "1")
        };
        let mut cfg = ConfigDesktop::default();
        assert!(!tem(&cfg), "desligada de fábrica");
        cfg.celular = true;
        assert!(tem(&cfg));
        // Configuração antiga (sem o campo) continua lendo, desligada.
        let velha: ConfigDesktop = serde_json::from_str(r#"{"porta": 3917}"#).unwrap();
        assert!(!velha.celular);
    }

    #[test]
    fn fora_de_casa_so_vale_com_celular_ligado() {
        let tem_fora = |c: &ConfigDesktop| {
            ambiente_do_gateway(c)
                .iter()
                .any(|(k, v)| k == "ZYLOS_CELULAR_FORA" && v == "1")
        };
        let mut cfg = ConfigDesktop::default();
        assert!(!tem_fora(&cfg), "desligada de fábrica");
        cfg.celular_fora = true;
        assert!(!tem_fora(&cfg), "só vale com celular ligado");
        cfg.celular = true;
        assert!(tem_fora(&cfg));
        // Configuração antiga (sem o campo) continua lendo, desligada.
        let velha: ConfigDesktop = serde_json::from_str(r#"{"porta": 3917}"#).unwrap();
        assert!(!velha.celular_fora);
    }
}
