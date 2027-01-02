//! `POST /api/v1/bots/:nome/perguntar` — o bot pensa sozinho (zylos-pensar).
//!
//! Sem token, por decisão do Victor (2026-11-09); fica atrás da trava
//! só-desta-máquina (`local_guard`), como as outras rotas de ação.
//!
//! Tenant (F16): os bots e os provedores são da instalação. Todo tenant lista e usa os bots
//! (perguntar pede papel que executa), mas os contadores da Frota são por tenant. Cadastrar
//! provedor, trocar o modelo padrão e varrer a rede pedem quem administra a instalação
//! (dono ou admin do tenant local); de outro tenant é 403.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post, put},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use zylos_pensar::{Config, ErroPensar};

use crate::identidade::Identidade;

fn sem_permissao(o_que: &str) -> Response {
    crate::execucoes_api::problema_simples(
        StatusCode::FORBIDDEN,
        "sem-permissao",
        "Sem permissão",
        format!("seu papel não pode {o_que}"),
    )
}

#[derive(Clone)]
pub struct BotsState {
    pub cfg: Arc<Config>,
    pub cliente: reqwest::Client,
    pub egress: zylos_agent_shield::network_egress::NetworkEgressFilter,
    /// Barramento SSE: quando o bot falha por culpa do provedor/chave/rede, o cockpit recebe
    /// um `AgentStateChanged` com `new_state = "error"`.
    pub bus: Option<zylos_live_comm::EventBus>,
    /// Quantas perguntas cada bot está respondendo agora. Só em memória: some quando o gateway
    /// reinicia, e o bot volta a `ocioso`.
    pub ativos: Arc<Mutex<HashMap<String, usize>>>,
    /// Contadores por (tenant, bot) desde que o gateway subiu (só em memória; reiniciar zera).
    pub metricas: Arc<Mutex<HashMap<(String, String), Metrica>>>,
    /// Quando o gateway subiu: o "desde" dos contadores.
    pub desde: chrono::DateTime<chrono::Utc>,
    /// Preços do operador (`ZYLOS_PRECOS_FILE`); vazia = nenhum custo é calculado.
    pub precos: Arc<crate::precos::Precos>,
}

/// O que se mede de verdade de cada bot: quantas perguntas, quantas falharam e quanto tempo levaram.
#[derive(Debug, Default, Clone)]
pub struct Metrica {
    pub total: u64,
    pub falhas: u64,
    pub soma_ms: u64,
    /// Soma dos tokens que os provedores informaram (só das respostas que informaram).
    pub tokens: u64,
    /// Quantas respostas informaram tokens: sem nenhuma, `total_tokens` sai `null` (não 0).
    pub com_tokens: u64,
    /// Soma do custo (US$) das respostas que tinham preço e divisão entrada/saída.
    pub custo_usd: f64,
    /// Quantas respostas entraram em `custo_usd`: sem nenhuma, `cost_usd` sai `null` (não 0).
    pub com_custo: u64,
}

/// Um bot em `GET /fleet/metrics`. Sem pergunta ainda, taxa e latência são `null` (não 0%).
#[derive(Debug, Serialize)]
struct BotMetricas {
    bot_id: String,
    bot_name: String,
    total_actions: u64,
    failed_actions: u64,
    success_rate_pct: Option<f64>,
    avg_response_ms: Option<u64>,
    /// Tokens informados pelos provedores desde que o gateway subiu; `null` se nenhum informou.
    total_tokens: Option<u64>,
    /// Custo em US$ pela tabela de preços do operador; `null` se nenhuma resposta pôde ser
    /// precificada (sem tabela, sem preço do modelo ou provedor sem divisão entrada/saída).
    cost_usd: Option<f64>,
    /// De quantas perguntas vem `cost_usd` (pode ser menos que `total_actions`).
    cost_covered_actions: u64,
}

fn metricas_do_bot(bot_id: String, bot_name: String, m: &Metrica) -> BotMetricas {
    BotMetricas {
        bot_id,
        bot_name,
        total_actions: m.total,
        failed_actions: m.falhas,
        success_rate_pct: (m.total > 0)
            .then(|| (m.total - m.falhas) as f64 * 100.0 / m.total as f64),
        avg_response_ms: (m.total > 0).then(|| m.soma_ms / m.total),
        total_tokens: (m.com_tokens > 0).then_some(m.tokens),
        cost_usd: (m.com_custo > 0).then_some(m.custo_usd),
        cost_covered_actions: m.com_custo,
    }
}

/// Marca o bot como `trabalhando` enquanto vive; ao sair do escopo (resposta, erro ou pedido
/// cancelado pelo cliente) desmarca. Por ser `Drop`, o cancelamento não deixa o bot preso.
/// Publica `AgentStateChanged` `idle`→`running` ao começar e `running`→`idle` ao terminar (o
/// fim por falha publica `error`, em `avisa_falha`, e não `idle`).
struct EmTrabalho {
    ativos: Arc<Mutex<HashMap<String, usize>>>,
    nome: String,
    bus: Option<zylos_live_comm::EventBus>,
    /// A pergunta terminou em falha do agente: o estado final já foi `error`.
    falhou: bool,
}

impl EmTrabalho {
    fn novo(
        ativos: &Arc<Mutex<HashMap<String, usize>>>,
        nome: &str,
        bus: &Option<zylos_live_comm::EventBus>,
    ) -> Self {
        let primeiro = ativos
            .lock()
            .map(|mut m| {
                let n = m.entry(nome.to_string()).or_insert(0);
                *n += 1;
                *n == 1
            })
            .unwrap_or(false);
        if primeiro {
            publica_estado(bus, nome, "idle", "running");
        }
        Self {
            ativos: Arc::clone(ativos),
            nome: nome.to_string(),
            bus: bus.clone(),
            falhou: false,
        }
    }
}

impl Drop for EmTrabalho {
    fn drop(&mut self) {
        let ultimo = self
            .ativos
            .lock()
            .map(|mut m| match m.get_mut(&self.nome) {
                Some(n) => {
                    *n = n.saturating_sub(1);
                    let zerou = *n == 0;
                    if zerou {
                        m.remove(&self.nome);
                    }
                    zerou
                }
                None => false,
            })
            .unwrap_or(false);
        if ultimo && !self.falhou {
            publica_estado(&self.bus, &self.nome, "running", "idle");
        }
    }
}

/// Publica a troca de estado do bot no barramento (SSE). Sem barramento ou sem runtime, não faz nada.
fn publica_estado(bus: &Option<zylos_live_comm::EventBus>, nome: &str, antes: &str, depois: &str) {
    let Some(bus) = bus.clone() else { return };
    let Ok(rt) = tokio::runtime::Handle::try_current() else {
        return;
    };
    let evento = zylos_live_comm::ZylosEvent::AgentStateChanged(
        zylos_live_comm::event_types::AgentStateChanged {
            agent_id: nome.to_string(),
            previous_state: antes.to_string(),
            new_state: depois.to_string(),
            reason: None,
        },
    );
    rt.spawn(async move {
        if let Err(err) = bus.publish("agent.state", evento, 1).await {
            tracing::warn!(error = %err, "falha ao publicar AgentStateChanged");
        }
    });
}

/// Um bot da lista com o que ele está fazendo agora (`trabalhando` ou `ocioso`).
#[derive(Debug, Serialize)]
struct BotComEstado {
    #[serde(flatten)]
    info: zylos_pensar::bots::InfoBot,
    estado: &'static str,
    /// F49.20: forma e cor do robô dele.
    robo: serde_json::Value,
    /// F49.21: id da voz dele.
    voz: &'static str,
    /// Prova da persona nova, quando ainda está em prova.
    #[serde(skip_serializing_if = "Option::is_none")]
    em_prova: Option<crate::prova::Prova>,
}

#[derive(Debug, Deserialize)]
pub struct PedidoPergunta {
    pub pergunta: String,
}

/// Roteador já com estado próprio (vira `Router<()>` para o `.merge`), publicando falhas do
/// bot no barramento de eventos e com a tabela de preços do operador para o custo da Frota.
pub fn create_bots_router_with_precos(
    cfg: Config,
    bus: Option<zylos_live_comm::EventBus>,
    precos: crate::precos::Precos,
) -> Router {
    use zylos_agent_shield::network_egress::{EgressConfig, EgressRule, NetworkEgressFilter};
    let mut rules = std::collections::HashMap::new();
    rules.insert(
        "zylos-pensar".to_string(),
        EgressRule {
            allowed_hosts: vec![
                "api.anthropic.com".into(),
                "api.openai.com".into(),
                "*.anthropic.com".into(),
                "*.openai.com".into(),
            ],
            allowed_ports: vec![443],
            deny_all: false,
        },
    );
    let egress = NetworkEgressFilter::new(EgressConfig {
        egress_rules: rules,
        log_blocked: true,
        allow_dns_resolution: true,
    });
    Router::new()
        .route("/bots", get(get_bots))
        .route("/fleet/metrics", get(get_fleet_metrics))
        .route("/bots/:nome/perguntar", post(post_perguntar))
        .route("/bots/:nome/provar", post(post_provar))
        // F49.20: a forma e a cor do robô do bot.
        .route("/bots/:nome/robo", put(crate::robos::put_robo))
        // F49.21: a voz do bot.
        .route("/bots/:nome/voz", put(crate::vozes::put_voz))
        .route("/provedores", get(get_provedores).post(post_provedor))
        .route("/provedores/descobrir", get(get_descobrir))
        .route("/provedores/padrao", get(get_padrao).put(put_padrao))
        .route("/provedores/:nome/modelos", get(get_modelos))
        .route("/modelos", get(crate::modelos_api::get_modelos_todos))
        .route("/modelos/precos", get(crate::precos::get_tabela))
        .route(
            "/modelos/local/:provedor",
            get(crate::modelo_local_api::get_estado),
        )
        .route(
            "/modelos/local/:provedor/dormir",
            post(crate::modelo_local_api::post_dormir),
        )
        .route(
            "/modelos/local/:provedor/acordar",
            post(crate::modelo_local_api::post_acordar),
        )
        // F37.3: ver e aprovar ganchos pelo cockpit (só dono/admin da instalação).
        .route(
            zylos_contrato::gateway::rotas::GANCHOS,
            get(crate::ganchos_api::get_ganchos),
        )
        // F37.11: comandos com barra do usuário e do bot.
        .route("/comandos", get(crate::comandos_api::get_comandos))
        // F37.14: processos em segundo plano das execuções.
        .route("/fundo", get(crate::fundo_api::get_fundo))
        .route(
            "/fundo/:execucao/:id/parar",
            post(crate::fundo_api::post_parar),
        )
        .route("/ganchos/aprovar", post(crate::ganchos_api::post_aprovar))
        .route("/ganchos/remover", post(crate::ganchos_api::post_remover))
        .route(
            "/ganchos/regras/aceitar",
            post(crate::regras_api::post_aceitar),
        )
        // F41: mods (lista, comandos com barra, status, ligar/desligar, modo seguro).
        .route("/mods", get(crate::mods_api::get_mods))
        .route("/mods/comandos", get(crate::mods_api::get_comandos))
        .route(
            "/mods/comandos/rodar",
            post(crate::mods_api::post_rodar_comando),
        )
        .route("/mods/status", get(crate::mods_api::get_status))
        .route("/mods/ligar", post(crate::mods_api::post_ligar))
        .route("/mods/desligar", post(crate::mods_api::post_desligar))
        .route("/mods/modo-seguro", post(crate::mods_api::post_modo_seguro))
        .route("/mods/telas", get(crate::mods_api::get_telas))
        .route("/mods/telas/acao", post(crate::mods_api::post_acao_tela))
        .route("/mods/temas", get(crate::mods_api::get_temas))
        .route("/mods/estilos", get(crate::mods_api::get_estilos))
        .with_state(BotsState {
            cfg: Arc::new(cfg),
            cliente: reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),
            egress,
            bus,
            ativos: Arc::new(Mutex::new(HashMap::new())),
            metricas: Arc::new(Mutex::new(HashMap::new())),
            desde: chrono::Utc::now(),
            precos: Arc::new(precos),
        })
}

/// Status HTTP e tipo de problema de cada erro.
pub fn status_e_tipo(e: &ErroPensar) -> (StatusCode, &'static str, &'static str) {
    use ErroPensar::*;
    match e {
        NomeInvalido => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "nome-de-bot-invalido",
            "Nome de bot inválido",
        ),
        PerguntaVazia | PerguntaGrande => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "pergunta-invalida",
            "Pergunta inválida",
        ),
        BotInexistente(_) => (StatusCode::NOT_FOUND, "bot-inexistente", "Bot não existe"),
        BotMalFeito { .. } => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "bot-mal-configurado",
            "Bot mal configurado",
        ),
        Catalogo(_) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "fichas-de-provedor-invalidas",
            "Fichas de provedor com problema",
        ),
        ProvedorDesconhecido { .. } => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "provedor-desconhecido",
            "Provedor desconhecido",
        ),
        ProvedorRetirado(_) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "provedor-retirado",
            "Provedor saiu do zylos",
        ),
        ProvedorNaoExiste { .. } => (
            StatusCode::NOT_FOUND,
            "provedor-inexistente",
            "Provedor não existe",
        ),
        SemModelo(_) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "bot-sem-modelo",
            "Bot sem modelo",
        ),
        SemModeloPadrao => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "sem-modelo-padrao",
            "Modelo padrão não escolhido",
        ),
        ChaveFaltando { .. } => (
            StatusCode::FAILED_DEPENDENCY,
            "chave-faltando",
            "Chave de API faltando",
        ),
        ChaveInvalida { .. } => (
            StatusCode::FAILED_DEPENDENCY,
            "chave-invalida",
            "Chave de API não pode ser usada",
        ),
        ProvedorRecusou { .. } => (
            StatusCode::BAD_GATEWAY,
            "provedor-recusou",
            "O provedor recusou",
        ),
        Rede(_) => (
            StatusCode::BAD_GATEWAY,
            "provedor-inalcancavel",
            "Falha de rede com o provedor",
        ),
        RespostaEstranha(_) => (
            StatusCode::BAD_GATEWAY,
            "resposta-inesperada",
            "Resposta inesperada do provedor",
        ),
        TempoEsgotado(_) => (
            StatusCode::GATEWAY_TIMEOUT,
            "tempo-esgotado",
            "O provedor não respondeu a tempo",
        ),
    }
}

pub(crate) fn problema(e: &ErroPensar, instancia: String) -> Response {
    let (status, tipo, titulo) = status_e_tipo(e);
    let corpo = serde_json::json!({
        "type": format!("https://zylos.dev/errors/{tipo}"),
        "title": titulo,
        "status": status.as_u16(),
        "detail": e.to_string(),
        "instance": instancia,
    });
    (
        status,
        [(header::CONTENT_TYPE, "application/problem+json")],
        Json(corpo),
    )
        .into_response()
}

pub fn ambiente(n: &str) -> Option<String> {
    std::env::var(n).ok()
}

/// 63.3: `POST /bots/:nome/provar` faz uma pergunta real com palavra-senha ao modelo do bot.
/// A lista de modelos não prova nada (responde 200 até com chave revogada); só o eco prova.
async fn post_provar(
    State(st): State<BotsState>,
    quem: Identidade,
    Path(nome): Path<String>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("provar os bots");
    }
    if !crate::identidade::eh_tenant_da_instalacao(&quem.tenant) {
        return sem_permissao("provar bots com as chaves da instalação");
    }
    let pronto = match zylos_pensar::preparar(&st.cfg, &ambiente, &nome) {
        Ok(p) => p,
        Err(e) => {
            let (status, tipo, titulo) = status_e_tipo(&e);
            return crate::execucoes_api::problema_simples(status, tipo, titulo, e.to_string());
        }
    };
    let prova = zylos_pensar::prova_vida::provar(
        &pronto.provedor,
        &pronto.modelo,
        &pronto.chave,
        pronto.tempo_limite.min(std::time::Duration::from_secs(60)),
    )
    .await;
    let corpo = match prova {
        Ok(p) => serde_json::json!({
            "bot": nome,
            "provedor": pronto.provedor.nome,
            "modelo": pronto.modelo,
            "viva": p.viva(),
            "detalhe": format!("{p:?}"),
        }),
        Err(e) => serde_json::json!({
            "bot": nome,
            "provedor": pronto.provedor.nome,
            "modelo": pronto.modelo,
            "viva": false,
            "detalhe": format!("{e:?}"),
        }),
    };
    Json(corpo).into_response()
}

async fn post_perguntar(
    State(st): State<BotsState>,
    quem: Identidade,
    Path(nome): Path<String>,
    Json(pedido): Json<PedidoPergunta>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("perguntar aos bots");
    }
    // F16 (auditoria): a pergunta direta usa as chaves da instalação e não passa pela cota nem
    // pelo cofre do tenant. Fora do tenant da instalação, o caminho é `/bots/:nome/executar`.
    if !crate::identidade::eh_tenant_da_instalacao(&quem.tenant) {
        return crate::execucoes_api::problema_simples(
            StatusCode::FORBIDDEN,
            "pergunta-so-da-instalacao",
            "Use /bots/:nome/executar",
            "a pergunta direta usa as chaves da instalação; o seu tenant usa \
             POST /api/v1/bots/:nome/executar, com o seu cofre e a sua cota"
                .into(),
        );
    }
    // Só bot que existe vira evento no barramento (a rota aceita qualquer nome na URL).
    let existe = zylos_pensar::bots::nome_valido(&nome) && st.cfg.pasta_bots.join(&nome).is_dir();
    let bus_do_bot = if existe { st.bus.clone() } else { None };
    let mut em_trabalho = EmTrabalho::novo(&st.ativos, &nome, &bus_do_bot);
    let inicio = std::time::Instant::now();
    let resultado =
        zylos_pensar::perguntar(&st.cfg, &st.cliente, &ambiente, &nome, &pedido.pergunta).await;
    // Conta só bot que existe e erro do agente (chave, provedor, rede): bot inexistente ou
    // pergunta inválida é erro de quem pediu, não do bot.
    let contar = existe
        && match &resultado {
            Ok(_) => true,
            Err(e) => !erro_de_entrada(status_e_tipo(e).0),
        };
    if contar {
        if let Ok(mut m) = st.metricas.lock() {
            let e = m.entry((quem.tenant.clone(), nome.clone())).or_default();
            e.total += 1;
            e.falhas += u64::from(resultado.is_err());
            e.soma_ms += inicio.elapsed().as_millis() as u64;
            if let Some(t) = resultado.as_ref().ok().and_then(|r| r.tokens) {
                e.tokens = e.tokens.saturating_add(t);
                e.com_tokens += 1;
            }
            // Custo só com a divisão entrada/saída E o preço do modelo; senão fica de fora.
            if let Some((r, uso)) = resultado.as_ref().ok().and_then(|r| r.uso.map(|u| (r, u))) {
                if let Some(c) = st
                    .precos
                    .custo_usd(&r.provedor, &r.modelo, uso.entrada, uso.saida)
                {
                    e.custo_usd += c;
                    e.com_custo += 1;
                }
            }
        }
    }
    match resultado {
        Ok(r) => Json(r).into_response(),
        Err(e) => {
            em_trabalho.falhou = !erro_de_entrada(status_e_tipo(&e).0);
            avisa_falha(&st, &nome, &e);
            problema(&e, format!("/api/v1/bots/{nome}/perguntar"))
        }
    }
}

/// Erro de entrada do usuário (nome, pergunta, bot ou provedor inexistente/mal configurado)?
/// Esses não são falha do agente: só chave, provedor e rede viram aviso.
fn erro_de_entrada(status: StatusCode) -> bool {
    status == StatusCode::NOT_FOUND || status == StatusCode::UNPROCESSABLE_ENTITY
}

/// Publica `AgentStateChanged` (`running` → `error`) para o toast do cockpit.
/// O motivo é o título curto do problema, nunca o detalhe (pode citar chave ou URL).
fn avisa_falha(st: &BotsState, nome: &str, e: &ErroPensar) {
    let (status, _, titulo) = status_e_tipo(e);
    if erro_de_entrada(status) {
        return;
    }
    let Some(bus) = st.bus.clone() else { return };
    let evento = zylos_live_comm::ZylosEvent::AgentStateChanged(
        zylos_live_comm::event_types::AgentStateChanged {
            agent_id: nome.to_string(),
            previous_state: "running".to_string(),
            new_state: "error".to_string(),
            reason: Some(titulo.to_string()),
        },
    );
    tokio::spawn(async move {
        if let Err(err) = bus.publish("agent.state", evento, 1).await {
            tracing::warn!(error = %err, "falha ao publicar AgentStateChanged");
        }
    });
}

/// `GET /api/v1/bots` — os bots da pasta de bots (nome, provedor, modelo, estado; nunca a `ALMA.md`).
async fn get_bots(
    State(st): State<BotsState>,
    quem: Identidade,
    threads: Option<axum::Extension<crate::threads_api::ThreadsStore>>,
) -> Response {
    let pasta = st.cfg.pasta_bots.clone();
    // Lê o disco fora do executor async.
    let lista = tokio::task::spawn_blocking(move || {
        let bots = zylos_pensar::bots::listar(&pasta);
        let robos = crate::robos::dos_bots(&pasta, &bots);
        let voz = |b: &zylos_pensar::bots::InfoBot| crate::vozes::do_bot(&pasta, &b.nome).id;
        let vozes: Vec<_> = bots.iter().map(voz).collect();
        // Só consulta o banco para bot que tem marca de prova.
        let provas: Vec<Option<crate::prova::Prova>> = bots
            .iter()
            .map(|info| {
                let desde = crate::prova::desde(&pasta, &info.nome)?;
                let axum::Extension(store) = threads.as_ref()?;
                let aprovacoes = store
                    .aprovacoes_do_bot(&quem, &info.nome, &desde)
                    .unwrap_or_else(|e| {
                        tracing::warn!(bot = %info.nome, erro = ?e, "não contou as aprovações da prova");
                        0
                    });
                crate::prova::prova(aprovacoes)
            })
            .collect();
        (bots, robos, vozes, provas)
    });
    match lista.await {
        Ok((bots, robos, vozes, provas)) => {
            let ativos = st.ativos.lock().map(|m| m.clone()).unwrap_or_default();
            let bots: Vec<BotComEstado> = bots
                .into_iter()
                .zip(robos)
                .zip(vozes)
                .zip(provas)
                .map(|(((info, robo), voz), em_prova)| {
                    let estado = if ativos.contains_key(&info.nome) {
                        "trabalhando"
                    } else {
                        "ocioso"
                    };
                    BotComEstado {
                        info,
                        estado,
                        robo: crate::robos::json(robo),
                        voz,
                        em_prova,
                    }
                })
                .collect();
            Json(serde_json::json!({ "bots": bots })).into_response()
        }
        Err(_) => problema(
            &ErroPensar::Rede("leitura da pasta de bots falhou".into()),
            "/api/v1/bots".into(),
        ),
    }
}

/// `GET /api/v1/fleet/metrics` — o que se mede de verdade de cada bot desde que o gateway subiu:
/// perguntas, falhas, taxa de sucesso, latência média e os tokens que os provedores informaram
/// (`usage` da resposta). O custo em dinheiro só existe com a tabela de preços do operador
/// (`ZYLOS_PRECOS_FILE`, ver `precos.rs`): sem ela, sem o modelo nela ou sem a divisão
/// entrada/saída no `usage`, `cost_usd` é `null`.
async fn get_fleet_metrics(State(st): State<BotsState>, quem: Identidade) -> Response {
    let pasta = st.cfg.pasta_bots.clone();
    let Ok(bots) = tokio::task::spawn_blocking(move || zylos_pensar::bots::listar(&pasta)).await
    else {
        return problema(
            &ErroPensar::Rede("leitura da pasta de bots falhou".into()),
            "/api/v1/fleet/metrics".into(),
        );
    };
    let m = st.metricas.lock().map(|m| m.clone()).unwrap_or_default();
    let lista: Vec<BotMetricas> = bots
        .into_iter()
        .filter(|b| b.problema.is_none())
        .map(|b| {
            let nome = b.nome_exibicao.clone().unwrap_or_else(|| b.nome.clone());
            let dado = m
                .get(&(quem.tenant.clone(), b.nome.clone()))
                .cloned()
                .unwrap_or_default();
            metricas_do_bot(b.nome, nome, &dado)
        })
        .collect();
    Json(serde_json::json!({ "since": st.desde.to_rfc3339(), "bots": lista })).into_response()
}

/// `GET /api/v1/provedores` — fichas + se a chave de cada uma está pronta (nunca o valor),
/// o aviso de tráfego sem criptografia e, por modelo, o resultado das sondagens de chamada de
/// ferramentas já feitas neste processo (`"ferramentas": "nativo" | "texto"`).
async fn get_provedores(State(st): State<BotsState>, _quem: Identidade) -> Response {
    match zylos_pensar::listar_provedores(&st.cfg, &ambiente) {
        Ok(l) => {
            let sondagens = zylos_agente::cerebro::capacidades().sondagens_feitas();
            let lista: Vec<serde_json::Value> = l
                .into_iter()
                .map(|p| {
                    let modelos: Vec<serde_json::Value> = sondagens
                        .iter()
                        .filter(|(e, _, _)| *e == p.endereco)
                        .map(|(_, m, nativo)| {
                            serde_json::json!({
                                "modelo": m,
                                "ferramentas": if *nativo { "nativo" } else { "texto" },
                            })
                        })
                        .collect();
                    let mut v = serde_json::to_value(&p).unwrap_or_default();
                    v["sondagens"] = serde_json::Value::Array(modelos);
                    v
                })
                .collect();
            Json(serde_json::json!({ "provedores": lista })).into_response()
        }
        Err(e) => problema(&e, "/api/v1/provedores".into()),
    }
}

/// O modelo padrão já separado: `padrao` (`"provedor/modelo"`, como no `provedores.toml`),
/// `provedor` e `modelo` (`null` = o modelo da ficha). Tudo `null` se ninguém escolheu.
fn resposta_padrao(alvo: Option<String>) -> serde_json::Value {
    let alvo = alvo.map(|a| a.trim().to_string()).filter(|a| !a.is_empty());
    let (provedor, modelo) = alvo
        .as_deref()
        .and_then(zylos_pensar::bots::separar_alvo)
        .map_or((None, None), |(p, m)| (Some(p), m));
    serde_json::json!({ "padrao": alvo, "provedor": provedor, "modelo": modelo })
}

/// F47.4: a troca do padrão de `antigo` para `novo` sugere a carta de despedida do antigo. A
/// tela pergunta à pessoa antes de pedir (custa uma execução do modelo antigo); `tarefa` é o
/// atalho `/despedida` e `modelo` vai no `executar` para quem escreve ser o antigo.
pub fn sugestao_de_despedida(
    antigo: Option<&str>,
    novo: Option<&str>,
) -> Option<serde_json::Value> {
    let (a, n) = (antigo?.trim(), novo?.trim());
    if a.is_empty() || n.is_empty() || a == n {
        return None;
    }
    Some(serde_json::json!({ "de": a, "para": n, "tarefa": format!("/despedida {n}") }))
}

/// `GET /api/v1/provedores/padrao` — o modelo padrão global, que os bots com
/// `provedor = "padrao"` usam (ver [`resposta_padrao`]).
async fn get_padrao(State(st): State<BotsState>, _quem: Identidade) -> Response {
    match zylos_pensar::modelo_padrao(&st.cfg) {
        Ok(a) => Json(resposta_padrao(a)).into_response(),
        Err(e) => problema(&e, "/api/v1/provedores/padrao".into()),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PedidoPadrao {
    /// `"provedor"` ou `"provedor/modelo"`; `null` tira o padrão. Forma antiga: prefira
    /// `provedor` + `modelo`.
    padrao: Option<String>,
    /// O provedor; sem ele (e sem `padrao`) o padrão sai.
    provedor: Option<String>,
    /// O modelo do provedor; vazio = o modelo da ficha.
    modelo: Option<String>,
}

impl PedidoPadrao {
    /// O texto que vai para o `provedores.toml`, ou um erro se o pedido mistura as duas formas.
    fn alvo(self) -> Result<Option<String>, &'static str> {
        let limpo = |x: Option<String>| x.map(|a| a.trim().to_string()).filter(|a| !a.is_empty());
        match (limpo(self.padrao), limpo(self.provedor), limpo(self.modelo)) {
            (Some(_), Some(_), _) | (Some(_), _, Some(_)) => {
                Err("use `padrao` ou `provedor`/`modelo`, não os dois")
            }
            (None, None, Some(_)) => Err("`modelo` sem `provedor`"),
            (Some(a), None, None) => Ok(Some(a)),
            (None, Some(p), m) => Ok(Some(match m {
                Some(m) => format!("{p}/{m}"),
                None => p,
            })),
            (None, None, None) => Ok(None),
        }
    }
}

/// `PUT /api/v1/provedores/padrao` — troca o modelo padrão global no `provedores.toml`.
async fn put_padrao(
    State(st): State<BotsState>,
    quem: Identidade,
    corpo: Result<Json<PedidoPadrao>, axum::extract::rejection::JsonRejection>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return sem_permissao("trocar o modelo padrão da instalação");
    }
    let Json(p) = match corpo {
        Ok(c) => c,
        Err(e) => {
            return crate::execucoes_api::problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "pedido-invalido",
                "Pedido inválido",
                e.body_text(),
            )
        }
    };
    let alvo = match p.alvo() {
        Ok(a) => a,
        Err(m) => {
            return crate::execucoes_api::problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "pedido-invalido",
                "Pedido inválido",
                m.into(),
            )
        }
    };
    let cfg = st.cfg.clone();
    let gravar = alvo.clone();
    match tokio::task::spawn_blocking(move || {
        let antigo = zylos_pensar::modelo_padrao(&cfg).ok().flatten();
        zylos_pensar::definir_modelo_padrao(&cfg, gravar.as_deref())?;
        let novo = zylos_pensar::modelo_padrao(&cfg).ok().flatten();
        Ok::<_, ErroPensar>(sugestao_de_despedida(antigo.as_deref(), novo.as_deref()))
    })
    .await
    {
        Ok(Ok(despedida)) => {
            let mut r = resposta_padrao(alvo);
            if let Some(d) = despedida {
                r["despedida"] = d;
            }
            Json(r).into_response()
        }
        Ok(Err(ErroPensar::Catalogo(m))) => crate::execucoes_api::problema_simples(
            StatusCode::UNPROCESSABLE_ENTITY,
            "padrao-invalido",
            "Modelo padrão inválido",
            m,
        ),
        Ok(Err(e)) => problema(&e, "/api/v1/provedores/padrao".into()),
        Err(_) => crate::execucoes_api::problema_simples(
            StatusCode::INTERNAL_SERVER_ERROR,
            "erro-interno",
            "Erro interno",
            "falha ao gravar o modelo padrão".into(),
        ),
    }
}

#[derive(Deserialize)]
struct PedidoDescobrir {
    /// `true` = varrer também a rede local (o /24 desta máquina). Só com a permissão do usuário.
    #[serde(default)]
    rede: bool,
}

/// `GET /api/v1/provedores/descobrir?rede=true` — procura Ollama, LM Studio, vLLM, llama.cpp,
/// LocalAI e Jan nesta máquina (e na rede local, se `rede=true`) e devolve cada um com os
/// modelos e a ficha pronta. `ja_cadastrado` diz se alguma ficha já aponta para o endereço.
async fn get_descobrir(
    State(st): State<BotsState>,
    quem: Identidade,
    axum::extract::Query(q): axum::extract::Query<PedidoDescobrir>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return sem_permissao("procurar provedores nesta máquina ou na rede");
    }
    let op = zylos_pensar::descoberta::Opcoes {
        rede: q.rede,
        ..Default::default()
    };
    let achados = zylos_pensar::descoberta::descobrir(&op).await;
    // Detectar chama programas do sistema (wmic, nvidia-smi): fora do executor assíncrono.
    let maquina = tokio::task::spawn_blocking(|| {
        let m = zylos_pensar::hardware::detectar();
        zylos_pensar::hardware::texto(&m, &zylos_pensar::hardware::sugerir(&m))
    })
    .await
    .unwrap_or_else(|e| {
        tracing::warn!(erro = %e, "a detecção da máquina falhou");
        String::new()
    });
    let cadastrados: Vec<String> = zylos_pensar::listar_provedores(&st.cfg, &ambiente)
        .map(|l| l.into_iter().map(|p| p.endereco).collect())
        .unwrap_or_default();
    let lista: Vec<serde_json::Value> = achados
        .into_iter()
        .map(|a| {
            let mut v = serde_json::to_value(&a).unwrap_or_default();
            v["ja_cadastrado"] = serde_json::json!(
                cadastrados.contains(&a.endereco)
                    || (a.local
                        && cadastrados.contains(&a.endereco.replace("localhost", "127.0.0.1")))
            );
            v["aviso"] = serde_json::json!(a.ficha.aviso());
            v
        })
        .collect();
    Json(serde_json::json!({ "rede": q.rede, "achados": lista, "maquina": maquina }))
        .into_response()
}

/// `POST /api/v1/provedores` — grava uma ficha nova no `provedores.toml` (o corpo é a ficha:
/// `nome`, `lingua`, `endereco`, `nome_chave` opcional, `rede_interna`...). Nunca recebe o
/// valor de uma chave: campo desconhecido é recusado.
async fn post_provedor(
    State(st): State<BotsState>,
    quem: Identidade,
    corpo: Result<
        Json<zylos_pensar::provedores::Provedor>,
        axum::extract::rejection::JsonRejection,
    >,
) -> Response {
    if !quem.administra_a_instalacao() {
        return sem_permissao("cadastrar provedores na instalação");
    }
    let instancia = "/api/v1/provedores".to_string();
    let Json(ficha) = match corpo {
        Ok(f) => f,
        Err(e) => {
            return crate::execucoes_api::problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "ficha-invalida",
                "Ficha de provedor inválida",
                e.body_text(),
            )
        }
    };
    let cfg = st.cfg.clone();
    let f2 = ficha.clone();
    match tokio::task::spawn_blocking(move || zylos_pensar::adicionar_ficha(&cfg, &f2)).await {
        Ok(Ok(())) => (
            StatusCode::CREATED,
            Json(serde_json::json!({ "provedor": ficha.nome, "aviso": ficha.aviso() })),
        )
            .into_response(),
        Ok(Err(ErroPensar::Catalogo(m))) => crate::execucoes_api::problema_simples(
            StatusCode::UNPROCESSABLE_ENTITY,
            "ficha-invalida",
            "Ficha de provedor inválida",
            m,
        ),
        Ok(Err(e)) => problema(&e, instancia),
        Err(_) => crate::execucoes_api::problema_simples(
            StatusCode::INTERNAL_SERVER_ERROR,
            "erro-interno",
            "Erro interno",
            "falha ao gravar a ficha".into(),
        ),
    }
}

/// `GET /api/v1/provedores/:nome/modelos` — pergunta ao provedor quais modelos ele oferece.
async fn get_modelos(
    State(st): State<BotsState>,
    _quem: Identidade,
    Path(nome): Path<String>,
) -> Response {
    match zylos_pensar::listar_modelos(&st.cfg, &st.cliente, &ambiente, &nome).await {
        Ok(m) => Json(serde_json::json!({ "provedor": nome, "modelos": m })).into_response(),
        Err(e) => problema(&e, format!("/api/v1/provedores/{nome}/modelos")),
    }
}
