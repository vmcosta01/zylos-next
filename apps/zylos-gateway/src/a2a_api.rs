//! Bots como agentes A2A 1.0 (F27 27.17).
//!
//! - `GET /.well-known/agent-card.json`: cartão do primeiro bot exposto.
//! - `GET /api/v1/a2a/:bot/.well-known/agent-card.json`: cartão de cada bot exposto (público).
//! - `POST /api/v1/a2a/:bot`: JSON-RPC 2.0 (`SendMessage`, `SendStreamingMessage`, `GetTask`,
//!   `ListTasks`, `CancelTask`, `SubscribeToTask`), com o login de sempre do `/api/v1`
//!   (token pessoal como Bearer, declarado no cartão).
//!
//! Só bots listados em `ZYLOS_A2A_BOTS` (separados por vírgula) ficam expostos: sem a
//! variável, nada de A2A. Cada tarefa A2A é uma execução durável normal (rastro, caixa,
//! cockpit). Estados: rodando = `WORKING`; esperando resposta a `humano.perguntar` =
//! `INPUT_REQUIRED` (a próxima mensagem com o `taskId` é a resposta); esperando aprovação =
//! `AUTH_REQUIRED` (seção 7.6 da especificação: a aprovação é humana e fica na caixa de
//! aprovações do zylos, nunca com o agente remoto).

use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use zylos_a2a::{
    codigos, metodos, Artefato, AtualizacaoArtefato, AtualizacaoStatus, Capacidades, Cartao,
    ErroRpc, EstadoTarefa, Habilidade, Interface, ItemFluxo, Mensagem, Papel, Parte, PedidoEnvio,
    PedidoTarefa, StatusTarefa, Tarefa,
};
use zylos_agente::{EstadoExecucao, Execucao, LimitesPedidos};

use crate::execucoes_api::{self, Entrada, ExecucoesState, Inicio};
use crate::identidade::Identidade;

/// Quanto um `SendMessage` bloqueante espera antes de devolver a tarefa ainda rodando.
const ESPERA_ENVIO: Duration = Duration::from_secs(600);

/// Os bots expostos por A2A (`ZYLOS_A2A_BOTS`).
pub fn bots_expostos() -> Vec<String> {
    std::env::var("ZYLOS_A2A_BOTS")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|b| zylos_pensar::bots::nome_valido(b))
        .map(str::to_string)
        .collect()
}

/// `/api/v1/a2a/<bot>/.well-known/agent-card.json` é público (o cartão diz como entrar).
pub fn rota_publica(path: &str) -> bool {
    path.strip_prefix("/api/v1/a2a/")
        .and_then(|r| r.strip_suffix(zylos_a2a::CAMINHO_CARTAO))
        .is_some_and(|b| !b.is_empty() && !b.contains('/'))
}

/// Rotas do `/api/v1` (o `POST` passa pelo login).
pub fn create_a2a_router(st: ExecucoesState) -> Router {
    Router::new()
        .route("/a2a/:bot", post(post_rpc))
        .route("/a2a/:bot/.well-known/agent-card.json", get(get_cartao))
        .with_state(st)
}

/// A rota da raiz (`/.well-known/agent-card.json`).
pub fn create_a2a_raiz(st: ExecucoesState) -> Router {
    Router::new()
        .route(zylos_a2a::CAMINHO_CARTAO, get(get_cartao_raiz))
        .with_state(st)
}

fn base_publica(cab: &HeaderMap) -> String {
    if let Ok(u) = std::env::var("ZYLOS_A2A_URL_PUBLICA") {
        if !u.trim().is_empty() {
            return u.trim().trim_end_matches('/').to_string();
        }
    }
    let host = cab
        .get(axum::http::header::HOST)
        .and_then(|h| h.to_str().ok())
        .unwrap_or("127.0.0.1");
    let esquema = cab
        .get("x-forwarded-proto")
        .and_then(|h| h.to_str().ok())
        .filter(|p| *p == "https")
        .unwrap_or("http");
    format!("{esquema}://{host}")
}

/// O cartão do bot (sem a ALMA: o cartão é público).
pub fn cartao_do_bot(st: &ExecucoesState, bot: &str, base: &str) -> Option<Cartao> {
    if !bots_expostos().iter().any(|b| b == bot) {
        return None;
    }
    let b = zylos_pensar::bots::carregar(&st.cfg.pasta_bots, bot).ok()?;
    let nome = b.nome_exibicao.clone().unwrap_or_else(|| b.nome.clone());
    let descricao = format!("Bot \"{nome}\" do zylos.");
    Some(
        Cartao {
            name: nome.clone(),
            description: descricao.clone(),
            supported_interfaces: vec![Interface {
                url: format!("{base}/api/v1/a2a/{bot}"),
                protocol_binding: zylos_a2a::LIGACAO_JSONRPC.into(),
                tenant: None,
                protocol_version: zylos_a2a::VERSAO.into(),
            }],
            version: env!("CARGO_PKG_VERSION").into(),
            capabilities: Capacidades {
                streaming: Some(true),
                push_notifications: Some(false),
                extended_agent_card: Some(false),
            },
            default_input_modes: vec!["text/plain".into()],
            default_output_modes: vec!["text/plain".into()],
            skills: vec![Habilidade {
                id: bot.into(),
                name: nome,
                description: descricao,
                tags: vec!["zylos".into()],
                examples: vec![],
            }],
            ..Default::default()
        }
        .com_bearer("Token pessoal do zylos (Configurações > Tokens)"),
    )
}

async fn get_cartao(
    State(st): State<ExecucoesState>,
    Path(bot): Path<String>,
    cab: HeaderMap,
) -> Response {
    match cartao_do_bot(&st, &bot, &base_publica(&cab)) {
        Some(c) => Json(c).into_response(),
        None => axum::http::StatusCode::NOT_FOUND.into_response(),
    }
}

async fn get_cartao_raiz(State(st): State<ExecucoesState>, cab: HeaderMap) -> Response {
    let Some(bot) = bots_expostos().into_iter().next() else {
        return axum::http::StatusCode::NOT_FOUND.into_response();
    };
    get_cartao(State(st), Path(bot), cab).await
}

fn estado_a2a(e: EstadoExecucao) -> EstadoTarefa {
    match e {
        EstadoExecucao::Pendente => EstadoTarefa::Enviada,
        EstadoExecucao::Rodando => EstadoTarefa::Trabalhando,
        EstadoExecucao::AguardandoAprovacao | EstadoExecucao::Travada => {
            EstadoTarefa::PedeAutorizacao
        }
        EstadoExecucao::AguardandoResposta => EstadoTarefa::PedeEntrada,
        EstadoExecucao::Concluida => EstadoTarefa::Concluida,
        EstadoExecucao::Falhou => EstadoTarefa::Falhou,
        EstadoExecucao::Cancelada => EstadoTarefa::Cancelada,
    }
}

fn contexto(e: &Execucao) -> String {
    e.conversa_id.clone().unwrap_or_else(|| e.id.clone())
}

fn do_agente(e: &Execucao, texto: String) -> Mensagem {
    Mensagem {
        message_id: format!("{}-{}", e.id, e.passos.len()),
        context_id: Some(contexto(e)),
        task_id: Some(e.id.clone()),
        role: Papel::Agente,
        parts: vec![Parte::texto(texto)],
        ..Default::default()
    }
}

/// A execução vista como tarefa A2A.
pub fn tarefa_de(e: &Execucao) -> Tarefa {
    let state = estado_a2a(e.estado);
    let aviso = match e.estado {
        EstadoExecucao::AguardandoResposta => e
            .pendentes
            .iter()
            .find(|c| c.nome == zylos_ferramentas::PERGUNTA)
            .and_then(|c| c.argumentos["pergunta"].as_str())
            .map(|p| zylos_egress::tela::marcar(p).into_owned()),
        // F72.2: o motivo da trava está escrito no pedido.
        EstadoExecucao::Travada => e.pedido.as_ref().map(|p| p.detalhe.clone()),
        EstadoExecucao::AguardandoAprovacao => Some(format!(
            "Aguardando aprovação humana no zylos para: {}. Quem decide é a caixa de \
             aprovações do zylos; depois a tarefa continua sozinha.",
            e.pendentes
                .iter()
                .map(|c| c.nome.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )),
        EstadoExecucao::Falhou => e.erro.clone(),
        _ => None,
    };
    Tarefa {
        id: e.id.clone(),
        context_id: Some(contexto(e)),
        status: StatusTarefa {
            state,
            message: aviso.map(|t| do_agente(e, t)),
            timestamp: Some(e.atualizada_em.to_rfc3339()),
        },
        artifacts: artefato(e).into_iter().collect(),
        history: vec![],
        metadata: None,
    }
}

fn artefato(e: &Execucao) -> Option<Artefato> {
    let r = e.resposta.as_ref().filter(|r| !r.trim().is_empty())?;
    Some(Artefato {
        artifact_id: "resposta".into(),
        name: Some("resposta".into()),
        parts: vec![Parte::texto(r.clone())],
        ..Default::default()
    })
}

fn erro(code: i64, m: impl Into<String>) -> ErroRpc {
    ErroRpc::novo(code, m)
}

fn foto(entrada: &Arc<Entrada>) -> Option<Execucao> {
    entrada.mostrar()
}

/// A execução `id` deste bot, se `quem` pode vê-la (senão "não encontrada", sem dizer mais).
fn achar(
    st: &ExecucoesState,
    quem: &Identidade,
    bot: &str,
    id: &str,
) -> Result<(Arc<Entrada>, Execucao), ErroRpc> {
    execucoes_api::visivel(st, quem, id)
        .and_then(|en| foto(&en).filter(|e| e.bot == bot).map(|e| (en, e)))
        .ok_or_else(|| {
            erro(
                codigos::TAREFA_NAO_ENCONTRADA,
                format!("tarefa {id} não encontrada"),
            )
        })
}

fn pode_alterar(quem: &Identidade, e: &Execucao) -> Result<(), ErroRpc> {
    if quem.pode_alterar(&e.tenant, &e.dono) {
        Ok(())
    } else {
        Err(erro(
            codigos::OPERACAO_NAO_SUPORTADA,
            "esta tarefa é de outra pessoa",
        ))
    }
}

fn params<T: serde::de::DeserializeOwned>(v: &Value) -> Result<T, ErroRpc> {
    serde_json::from_value(v.clone()).map_err(|e| {
        erro(
            codigos::PARAMETROS_INVALIDOS,
            format!("parâmetros inválidos: {e}"),
        )
    })
}

/// Começa uma tarefa nova ou continua uma parada em `INPUT_REQUIRED`.
async fn enviar(
    st: &ExecucoesState,
    quem: &Identidade,
    bot: &str,
    p: &PedidoEnvio,
) -> Result<Arc<Entrada>, ErroRpc> {
    let texto = p.message.texto();
    if texto.trim().is_empty() {
        return Err(erro(
            codigos::CONTEUDO_NAO_SUPORTADO,
            "a mensagem não tem texto (o zylos aceita texto por A2A)",
        ));
    }
    if let Some(id) = p.message.task_id.as_deref() {
        let (entrada, e) = achar(st, quem, bot, id)?;
        pode_alterar(quem, &e)?;
        return match e.estado {
            // Quem fala por A2A é outro agente: não declara pela pessoa, como não aprova.
            EstadoExecucao::AguardandoResposta if e.declaracao.is_some() => Err(erro(
                codigos::OPERACAO_NAO_SUPORTADA,
                "esta pergunta só a pessoa responde, no zylos",
            )),
            EstadoExecucao::AguardandoResposta => {
                let d = zylos_agente::Decisao {
                    aprovar: true,
                    motivo: None,
                    quem: Some(format!("a2a:{}", quem.dono)),
                    resposta: Some(texto),
                    valor_usd: None,
                    pedido: None,
                    automatica: true,
                };
                execucoes_api::decidir(st, id, d).await.map_err(|r| {
                    erro(
                        codigos::INTERNO,
                        format!("não retomou (HTTP {})", r.status()),
                    )
                })?;
                Ok(entrada)
            }
            EstadoExecucao::AguardandoAprovacao | EstadoExecucao::Travada => Err(erro(
                codigos::OPERACAO_NAO_SUPORTADA,
                "a tarefa espera aprovação humana na caixa de aprovações do zylos; \
                 por A2A só dá para acompanhar",
            )),
            s if s.terminou() => Err(erro(
                codigos::OPERACAO_NAO_SUPORTADA,
                "a tarefa já terminou; mande uma mensagem nova com o mesmo contextId",
            )),
            _ => Err(erro(
                codigos::OPERACAO_NAO_SUPORTADA,
                "a tarefa ainda está trabalhando; acompanhe com SubscribeToTask",
            )),
        };
    }
    if p.message.context_id.as_deref().is_some_and(|c| {
        c.trim_start()
            .starts_with(zylos_agente::barreira_memoria::PREFIXO_TELA)
    }) {
        return Err(erro(
            codigos::PARAMETROS_INVALIDOS,
            "contextId não pode começar com tela:",
        ));
    }
    let inicio = Inicio {
        vaga: crate::cotas::Vaga::Pessoa,
        profundidade_evento: 0,
        tarefa: texto,
        historico: Vec::new(),
        conversa_id: Some(
            p.message
                .context_id
                .clone()
                .filter(|c| !c.trim().is_empty())
                .unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
        ),
        limites: LimitesPedidos::default(),
        id: None,
        pai: None,
        anexos: Vec::new(),
        quem: quem.clone(),
        modo: None,
        escolha: Default::default(),
        sistema: None,
        cliente: Default::default(),
        fim: Default::default(),
    };
    execucoes_api::iniciar(st, bot, inicio)
        .await
        .map(|(_, en)| en)
        .map_err(|r| {
            erro(
                codigos::INTERNO,
                format!("o bot {bot} não começou (HTTP {})", r.status()),
            )
        })
}

async fn post_rpc(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(bot): Path<String>,
    cab: HeaderMap,
    corpo: axum::body::Bytes,
) -> Response {
    // Seção 3.6 da especificação: sem cabeçalho vale a versão atual; outra versão é recusada.
    if let Some(v) = cab.get("A2A-Version").and_then(|v| v.to_str().ok()) {
        let v = v.trim();
        if !v.is_empty() && v != zylos_a2a::VERSAO && v != "1" {
            let id = serde_json::from_slice::<Value>(&corpo)
                .ok()
                .and_then(|p| p.get("id").cloned())
                .unwrap_or(Value::Null);
            return Json(zylos_a2a::resposta_erro(
                &id,
                &erro(
                    codigos::VERSAO_NAO_SUPORTADA,
                    format!(
                        "versão A2A {v} não suportada; este agente fala {}",
                        zylos_a2a::VERSAO
                    ),
                ),
            ))
            .into_response();
        }
    }
    let pedido: Value = match serde_json::from_slice(&corpo) {
        Ok(v) => v,
        Err(e) => {
            return Json(zylos_a2a::resposta_erro(
                &Value::Null,
                &erro(codigos::JSON_INVALIDO, format!("JSON inválido: {e}")),
            ))
            .into_response()
        }
    };
    let id = pedido.get("id").cloned().unwrap_or(Value::Null);
    let r = rpc(&st, &quem, &bot, &pedido).await;
    match r {
        Ok(Resultado::Valor(v)) => Json(zylos_a2a::resposta_ok(&id, v)).into_response(),
        Ok(Resultado::Fluxo(entrada)) => fluxo(entrada, id).into_response(),
        Err(e) => Json(zylos_a2a::resposta_erro(&id, &e)).into_response(),
    }
}

enum Resultado {
    Valor(Value),
    Fluxo(Arc<Entrada>),
}

async fn rpc(
    st: &ExecucoesState,
    quem: &Identidade,
    bot: &str,
    pedido: &Value,
) -> Result<Resultado, ErroRpc> {
    if pedido["jsonrpc"] != "2.0" || !pedido["method"].is_string() {
        return Err(erro(
            codigos::PEDIDO_INVALIDO,
            "pedido JSON-RPC 2.0 inválido",
        ));
    }
    if !bots_expostos().iter().any(|b| b == bot) {
        return Err(erro(
            codigos::METODO_DESCONHECIDO,
            format!("o bot {bot} não está exposto por A2A (ZYLOS_A2A_BOTS)"),
        ));
    }
    if !quem.pode_executar() {
        return Err(erro(
            codigos::OPERACAO_NAO_SUPORTADA,
            "seu papel não pode executar bots",
        ));
    }
    let p = &pedido["params"];
    match pedido["method"].as_str().unwrap_or_default() {
        metodos::ENVIAR => {
            let pe: PedidoEnvio = params(p)?;
            let entrada = enviar(st, quem, bot, &pe).await?;
            let cfg = pe.configuration.unwrap_or_default();
            let e = if cfg.return_immediately {
                foto(&entrada)
            } else {
                Some(execucoes_api::esperar_fim(&entrada, ESPERA_ENVIO, true).await)
            }
            .ok_or_else(|| erro(codigos::INTERNO, "execução perdida"))?;
            Ok(Resultado::Valor(json!({"task": tarefa_de(&e)})))
        }
        metodos::ENVIAR_FLUXO => {
            let pe: PedidoEnvio = params(p)?;
            Ok(Resultado::Fluxo(enviar(st, quem, bot, &pe).await?))
        }
        metodos::OBTER => {
            let pt: PedidoTarefa = params(p)?;
            let (_, e) = achar(st, quem, bot, &pt.id)?;
            Ok(Resultado::Valor(json!(tarefa_de(&e))))
        }
        metodos::CANCELAR => {
            let pt: PedidoTarefa = params(p)?;
            let (entrada, e) = achar(st, quem, bot, &pt.id)?;
            pode_alterar(quem, &e)?;
            if e.estado.terminou() {
                return Err(erro(
                    codigos::TAREFA_NAO_CANCELAVEL,
                    format!("a tarefa já terminou ({:?})", e.estado),
                ));
            }
            let r = execucoes_api::cancelar(st, &pt.id);
            if !r.status().is_success() {
                // Sem isso o cliente esperava 10 s por um cancelamento que não aconteceu.
                return Err(erro(
                    codigos::INTERNO,
                    format!("não consegui cancelar a tarefa (HTTP {})", r.status()),
                ));
            }
            let e = execucoes_api::esperar_fim(&entrada, Duration::from_secs(10), false).await;
            Ok(Resultado::Valor(json!(tarefa_de(&e))))
        }
        metodos::ASSINAR => {
            let pt: PedidoTarefa = params(p)?;
            let (entrada, e) = achar(st, quem, bot, &pt.id)?;
            if e.estado.terminou() {
                return Err(erro(
                    codigos::OPERACAO_NAO_SUPORTADA,
                    "a tarefa já terminou; use GetTask",
                ));
            }
            Ok(Resultado::Fluxo(entrada))
        }
        metodos::LISTAR => Ok(Resultado::Valor(listar(st, quem, bot, p)?)),
        metodos::CARTAO_ESTENDIDO => Err(erro(
            codigos::CARTAO_ESTENDIDO_AUSENTE,
            "este agente não tem cartão estendido",
        )),
        m if m.contains("PushNotificationConfig") => Err(erro(
            codigos::PUSH_NAO_SUPORTADO,
            "notificações push não são suportadas; use SubscribeToTask",
        )),
        m => Err(erro(
            codigos::METODO_DESCONHECIDO,
            format!("método desconhecido: {m}"),
        )),
    }
}

/// `ListTasks`: as tarefas deste bot que `quem` vê, mais novas primeiro (sem paginação além
/// da primeira página: `nextPageToken` vazio).
fn listar(st: &ExecucoesState, quem: &Identidade, bot: &str, p: &Value) -> Result<Value, ErroRpc> {
    let contexto_pedido = p["contextId"].as_str();
    let estado: Option<EstadoTarefa> = match p.get("status") {
        Some(v) if !v.is_null() => Some(params(v)?),
        _ => None,
    };
    let tamanho = p["pageSize"].as_u64().unwrap_or(50).clamp(1, 100) as usize;
    // Filtra com a trava na mão e só copia as execuções que entram na lista.
    let mut todas: Vec<Execucao> = st
        .execucoes
        .iter()
        .filter_map(|x| {
            let e = x.value().execucao.lock().ok()?;
            let entra = e.bot == bot
                && quem.pode_ver(&e.tenant)
                && contexto_pedido.is_none_or(|c| contexto(&e) == c)
                && estado.is_none_or(|s| estado_a2a(e.estado) == s);
            entra.then(|| e.escondida().into_owned())
        })
        .collect();
    todas.sort_by_key(|a| std::cmp::Reverse(a.atualizada_em));
    let total = todas.len();
    let tarefas: Vec<Tarefa> = todas.iter().take(tamanho).map(tarefa_de).collect();
    Ok(json!({"tasks": tarefas, "nextPageToken": "", "pageSize": tamanho, "totalSize": total}))
}

fn evento(id: &Value, item: &ItemFluxo) -> Event {
    Event::default().data(zylos_a2a::resposta_ok(id, item).to_string())
}

/// O fluxo SSE de uma tarefa: a tarefa primeiro, depois cada ferramenta usada e cada troca
/// de estado; fecha no estado terminal ou interrompido.
fn fluxo(entrada: Arc<Entrada>, id: Value) -> impl IntoResponse {
    let s = async_stream::stream! {
        let mut rx = entrada.aviso.subscribe();
        let Some(e) = foto(&entrada) else { return };
        let mut estado = estado_a2a(e.estado);
        let mut passos = e.passos.len();
        let primeiro = ItemFluxo::Task(Tarefa { artifacts: vec![], ..tarefa_de(&e) });
        yield Ok::<_, std::convert::Infallible>(evento(&id, &primeiro));
        let mut fim = estado.terminal() || estado.interrompida();
        while !fim {
            let mudou = tokio::time::timeout(Duration::from_millis(500), rx.changed()).await;
            let Some(e) = foto(&entrada) else { break };
            for d in e.passos.iter().skip(passos).filter_map(zylos_agente::Passo::ferramenta) {
                let (nome, falhou) = (d.nome.as_str(), d.erro);
                let item = ItemFluxo::StatusUpdate(AtualizacaoStatus {
                    task_id: e.id.clone(),
                    context_id: contexto(&e),
                    status: StatusTarefa {
                        state: EstadoTarefa::Trabalhando,
                        message: Some(do_agente(&e, format!(
                            "Usou {nome}{}", if falhou { " (deu erro)" } else { "" }
                        ))),
                        timestamp: Some(e.atualizada_em.to_rfc3339()),
                    },
                    metadata: Some(serde_json::Map::from_iter([
                        ("zylos.ferramenta".to_string(), json!(nome)),
                    ])),
                });
                yield Ok(evento(&id, &item));
            }
            passos = e.passos.len();
            let t = tarefa_de(&e);
            if t.status.state != estado {
                estado = t.status.state;
                fim = estado.terminal() || estado.interrompida();
                if fim {
                    if let Some(a) = t.artifacts.first() {
                        let item = ItemFluxo::ArtifactUpdate(AtualizacaoArtefato {
                            task_id: e.id.clone(),
                            context_id: contexto(&e),
                            artifact: a.clone(),
                            append: false,
                            last_chunk: true,
                            metadata: None,
                        });
                        yield Ok(evento(&id, &item));
                    }
                }
                let item = ItemFluxo::StatusUpdate(AtualizacaoStatus {
                    task_id: e.id.clone(),
                    context_id: contexto(&e),
                    status: t.status,
                    metadata: None,
                });
                yield Ok(evento(&id, &item));
            }
            if matches!(mudou, Ok(Err(_))) && !fim {
                break; // a execução sumiu
            }
        }
    };
    Sse::new(s).keep_alive(KeepAlive::default())
}
