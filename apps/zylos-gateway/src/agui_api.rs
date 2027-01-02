//! O agente ao vivo (fase F3 de `docs/PLANO.md`), no protocolo AG-UI.
//!
//! - `GET  /api/v1/execucoes/:id/eventos` (SSE): manda os eventos já emitidos e depois os
//!   novos. Cada evento tem `id:`; reconectar com `Last-Event-ID` (ou `?desde=N`) continua do
//!   ponto sem repetir nem perder.
//! - `POST /api/v1/agui/run` e `/api/v1/agui/:bot/run`: compatível com o `HttpAgent` do AG-UI
//!   (CopilotKit). Recebe `{threadId, runId, messages, forwardedProps, state, tools,
//!   context}` e responde em SSE. Sem o bot no caminho, vem de `forwardedProps.bot`.
//!   `tools` são ferramentas que o cliente executa, `state` é o estado compartilhado e
//!   `context` vai para o prompt de sistema (ver `zylos_agente::cliente`, F25.1j).
//!
//! O fluxo acaba em `RUN_FINISHED` ou `RUN_ERROR`. Enquanto a execução espera aprovação ou
//! resposta, o fluxo fica aberto (com `zylos.aprovacao_pendente` ou `zylos.pergunta`).
//!
//! Cliente AG-UI 1.0 (manda `protocolVersion`, F78.5): recebe também os eventos oficiais de
//! pausa, cancelamento, subagente e uso ([`zylos_agente::agui_oficial`]). Para ele a pausa
//! acaba o fluxo, e o pedido seguinte traz a resposta em `resume`.

use std::collections::VecDeque;
use std::convert::Infallible;
use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{
        sse::{Event, KeepAlive, Sse},
        IntoResponse, Response,
    },
    routing::{get, post},
    Json, Router,
};
use futures_util::stream::Stream;
use serde::Deserialize;
use serde_json::Value;
use zylos_agente::agui_oficial::{self, Resposta};
use zylos_agente::{Decisao, EstadoExecucao, LimitesPedidos};
use zylos_pensar::conversa::{ChamadaFerramenta, DefinicaoFerramenta, Mensagem, Parte};

use crate::execucoes_api::{
    esperando_na_arvore, iniciar, problema_simples, Entrada, ExecucoesState, Inicio,
};
use crate::identidade::Identidade;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/execucoes/:id/eventos", get(get_eventos))
        .route("/agui/run", post(post_run))
        .route("/agui/:bot/run", post(post_run_bot))
}

/// A pessoa vê o dado, não a etiqueta que o esconde do provedor (F73.6).
fn para_a_tela(ev: &serde_json::Value) -> String {
    zylos_egress::pessoal::revelar_json(ev).to_string()
}

/// Eventos a partir da posição `desde` (0 = do começo), até o fim da execução.
fn fluxo(entrada: Arc<Entrada>, desde: usize) -> impl Stream<Item = Result<Event, Infallible>> {
    let rx = entrada.aviso.subscribe();
    futures_util::stream::unfold(
        (entrada, desde, rx, false),
        |(ent, cur, mut rx, acabou)| async move {
            if acabou {
                return None;
            }
            loop {
                let prox = ent.eventos.lock().ok().and_then(|v| v.get(cur).cloned());
                if let Some(ev) = prox {
                    let fim = zylos_agente::agui::e_fim(&ev);
                    let sse = Event::default()
                        .id((cur + 1).to_string())
                        .data(para_a_tela(&ev));
                    return Some((Ok(sse), (ent, cur + 1, rx, fim)));
                }
                // Nada novo: se já terminou (e o fim já foi), encerra.
                let terminou = ent
                    .execucao
                    .lock()
                    .map(|e| e.estado.terminou())
                    .unwrap_or(true);
                let total = ent.eventos.lock().map(|v| v.len()).unwrap_or(0);
                if terminou && cur >= total {
                    return None;
                }
                if rx.changed().await.is_err() {
                    return None;
                }
            }
        },
    )
}

/// De quanto em quanto tempo o fluxo oficial olha se um subagente parou para perguntar: o
/// evento dele sai na execução dele, não na da mãe.
const OLHAR_SUBAGENTES: std::time::Duration = std::time::Duration::from_secs(1);

/// O fluxo de um cliente AG-UI 1.0.
struct Oficial {
    st: ExecucoesState,
    entrada: Arc<Entrada>,
    rx: tokio::sync::watch::Receiver<usize>,
    tradutor: agui_oficial::Tradutor,
    /// Próximo evento da execução a traduzir.
    cur: usize,
    prontos: VecDeque<Value>,
}

impl Oficial {
    fn novo(st: ExecucoesState, entrada: Arc<Entrada>, thread: &str, run: &str) -> Self {
        Self {
            rx: entrada.aviso.subscribe(),
            tradutor: agui_oficial::Tradutor::novo(thread, run),
            cur: 0,
            prontos: VecDeque::new(),
            st,
            entrada,
        }
    }

    /// O fluxo que continua depois do evento `desde`.
    fn retomado(
        st: ExecucoesState,
        entrada: Arc<Entrada>,
        thread: &str,
        run: &str,
        desde: usize,
    ) -> Self {
        let anteriores: Vec<Value> = entrada
            .eventos
            .lock()
            .map(|v| v.iter().take(desde).cloned().collect())
            .unwrap_or_default();
        let (tradutor, inicio) = agui_oficial::Tradutor::retomado(thread, run, &anteriores);
        Self {
            rx: entrada.aviso.subscribe(),
            tradutor,
            cur: desde,
            prontos: inicio.into(),
            st,
            entrada,
        }
    }

    async fn proximo(&mut self) -> Option<Value> {
        loop {
            if let Some(ev) = self.prontos.pop_front() {
                return Some(ev);
            }
            if self.tradutor.terminou() {
                return None;
            }
            let ev = self.entrada.eventos.lock().ok()?.get(self.cur).cloned();
            if let Some(ev) = ev {
                self.cur += 1;
                if let Some((provedor, modelo)) = self.modelo() {
                    self.tradutor.usar_modelo(&provedor, &modelo);
                }
                self.prontos = self.tradutor.traduzir(self.cur, ev).into();
                continue;
            }
            let terminou = self.entrada.execucao.lock().ok()?.estado.terminou();
            if terminou && self.cur >= self.entrada.eventos.lock().ok()?.len() {
                return None;
            }
            if !self.tradutor.tem_subagente() {
                self.rx.changed().await.ok()?;
                continue;
            }
            match tokio::time::timeout(OLHAR_SUBAGENTES, self.rx.changed()).await {
                Ok(mudou) => mudou.ok()?,
                Err(_) => {
                    if let Some(p) = self.pausa_de_subagente() {
                        self.prontos = self.tradutor.pausar(p).into();
                    }
                }
            }
        }
    }

    /// O modelo do último passo (pode trocar no meio da execução).
    fn modelo(&self) -> Option<(String, String)> {
        let e = self.entrada.execucao.lock().ok()?;
        e.passos.iter().rev().find_map(|p| {
            let campo = |c: &str| p.detalhe[c].as_str().map(str::to_string);
            campo("provedor").zip(campo("modelo"))
        })
    }

    fn pausa_de_subagente(&self) -> Option<Value> {
        let raiz = self.entrada.execucao.lock().ok()?.id.clone();
        let espera = esperando_na_arvore(&self.st, &raiz).filter(|e| e.id != raiz)?;
        let (marca, ev) = ultima_pausa(&self.st, &espera.id)?;
        agui_oficial::pausa(&raiz, self.cur, marca, &ev)
    }

    fn responder(self) -> Response {
        let fluxo = futures_util::stream::unfold(self, |mut o| async move {
            let ev = o.proximo().await?;
            Some((
                Ok::<_, Infallible>(Event::default().data(para_a_tela(&ev))),
                o,
            ))
        });
        Sse::new(fluxo)
            .keep_alive(KeepAlive::default())
            .into_response()
    }
}

/// O último evento de pausa de uma execução e a posição dele (a partir de 1).
fn ultima_pausa(st: &ExecucoesState, id: &str) -> Option<(usize, Value)> {
    let entrada = st.execucoes.get(id).map(|e| e.value().clone())?;
    let eventos = entrada.eventos.lock().ok()?;
    let i = eventos.iter().rposition(agui_oficial::e_pausa)?;
    Some((i + 1, eventos.get(i)?.clone()))
}

/// Responde às pausas de um pedido com `resume` e devolve o resto do fluxo.
async fn retomar(st: ExecucoesState, quem: Identidade, e: EntradaRun) -> Response {
    // O zylos para num ponto só: uma pausa, uma resposta.
    let [resposta] = e.resume.as_slice() else {
        return invalido("resume precisa ter uma resposta só");
    };
    let id: agui_oficial::IdDaPausa =
        match resposta["interruptId"].as_str().unwrap_or_default().parse() {
            Ok(id) => id,
            Err(motivo) => return invalido(motivo),
        };
    if let Err(r) = crate::execucoes_api::alteravel(&st, &quem, &id.raiz) {
        return r;
    }
    let Some(entrada) = crate::execucoes_api::visivel(&st, &quem, &id.raiz) else {
        return invalido("a execução dessa pausa não existe mais");
    };
    let espera = esperando_na_arvore(&st, &id.raiz)
        .filter(|x| ultima_pausa(&st, &x.id).is_some_and(|(marca, _)| marca == id.marca));
    let Some(espera) = espera else {
        return problema_simples(
            StatusCode::CONFLICT,
            "pausa-vencida",
            "Esta pausa já foi respondida",
            "a execução não está mais esperando essa resposta".into(),
        );
    };
    let pergunta = espera.estado == EstadoExecucao::AguardandoResposta;
    let mut decisao = Decisao {
        aprovar: true,
        motivo: None,
        quem: Some(quem.dono.clone()),
        resposta: None,
        valor_usd: None,
        pedido: None,
        automatica: false,
    };
    match agui_oficial::ler_resposta(resposta, pergunta) {
        Ok(Resposta::Aprovar) => {}
        Ok(Resposta::Responder(r)) => decisao.resposta = Some(r),
        Ok(Resposta::Negar(motivo)) => {
            decisao.aprovar = false;
            decisao.motivo = motivo;
        }
        Err(motivo) => return invalido(motivo),
    }
    if let Err(r) = crate::execucoes_api::conferir_assinatura(&st, &id.raiz, decisao.aprovar).await
    {
        return *r;
    }
    let thread = e.thread_id.unwrap_or_default();
    let run = e.run_id.unwrap_or_else(|| id.raiz.clone());
    let fluxo = Oficial::retomado(st.clone(), entrada, &thread, &run, id.desde);
    match crate::execucoes_api::decidir(&st, &id.raiz, decisao).await {
        Ok(()) => fluxo.responder(),
        Err(r) => *r,
    }
}

fn sse(entrada: Arc<Entrada>, desde: usize) -> Response {
    Sse::new(fluxo(entrada, desde))
        .keep_alive(KeepAlive::default())
        .into_response()
}

#[derive(Debug, Deserialize)]
struct Desde {
    desde: Option<usize>,
}

async fn get_eventos(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Query(q): Query<Desde>,
    cab: HeaderMap,
) -> Response {
    // F16 16.9: o fluxo só abre para quem pode ver a execução.
    let Some(entrada) = crate::execucoes_api::visivel(&st, &quem, &id) else {
        return problema_simples(
            StatusCode::NOT_FOUND,
            "execucao-inexistente",
            "Execução não existe",
            format!("nenhuma execução com id {id}"),
        );
    };
    let ultimo = cab
        .get("last-event-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse::<usize>().ok());
    sse(entrada, ultimo.or(q.desde).unwrap_or(0))
}

/// `RunAgentInput` do AG-UI (só o que o zylos usa; o resto é ignorado).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct EntradaRun {
    #[serde(default)]
    thread_id: Option<String>,
    #[serde(default)]
    run_id: Option<String>,
    #[serde(default)]
    messages: Vec<Value>,
    #[serde(default)]
    forwarded_props: Value,
    /// Estado compartilhado (CopilotKit `useCoAgent`).
    #[serde(default)]
    state: Value,
    /// Ferramentas que o cliente executa (CopilotKit `useCopilotAction`).
    #[serde(default)]
    tools: Vec<FerramentaCliente>,
    /// O que a tela quer que o modelo saiba (CopilotKit `useCopilotReadable`).
    #[serde(default)]
    context: Vec<Contexto>,
    /// Só os clientes AG-UI 1.0 mandam.
    #[serde(default)]
    protocol_version: Option<String>,
    /// Respostas às pausas do pedido anterior (`{interruptId, status, payload}`).
    #[serde(default)]
    resume: Vec<Value>,
}

#[derive(Debug, Deserialize)]
struct FerramentaCliente {
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    parameters: Value,
}

#[derive(Debug, Deserialize)]
struct Contexto {
    #[serde(default)]
    description: String,
    #[serde(default)]
    value: Value,
}

/// Uma mensagem AG-UI no formato do zylos. `None` para as que não entram (sistema, vazias).
fn mensagem(m: &Value) -> Option<Mensagem> {
    let t = conteudo(m);
    match m["role"].as_str() {
        Some("user") if !t.trim().is_empty() => Some(Mensagem::usuario(t)),
        Some("assistant") => {
            let chamadas: Vec<ChamadaFerramenta> = m["toolCalls"]
                .as_array()
                .map(|l| {
                    l.iter()
                        .filter_map(|c| {
                            let args = c["function"]["arguments"].as_str().unwrap_or("{}");
                            Some(ChamadaFerramenta {
                                id: c["id"].as_str()?.to_string(),
                                nome: c["function"]["name"].as_str()?.to_string(),
                                argumentos: serde_json::from_str(args)
                                    .unwrap_or_else(|_| Value::String(args.to_string())),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            if t.trim().is_empty() && chamadas.is_empty() {
                return None;
            }
            let partes = if t.trim().is_empty() {
                vec![]
            } else {
                vec![Parte::texto(t)]
            };
            Some(Mensagem::Assistente { partes, chamadas })
        }
        Some("tool") => Some(Mensagem::ResultadoFerramenta {
            id_chamada: m["toolCallId"].as_str()?.to_string(),
            partes: vec![Parte::texto(t)],
            erro: m["error"].as_str().is_some_and(|e| !e.is_empty()),
        }),
        _ => None,
    }
}

/// Tira do histórico as chamadas de ferramenta sem resultado (e resultados sem chamada):
/// os provedores recusam uma conversa assim.
fn so_pares(msgs: Vec<Mensagem>) -> Vec<Mensagem> {
    use std::collections::HashSet;
    let com_resultado: HashSet<String> = msgs
        .iter()
        .filter_map(|m| match m {
            Mensagem::ResultadoFerramenta { id_chamada, .. } => Some(id_chamada.clone()),
            _ => None,
        })
        .collect();
    let chamadas: HashSet<String> = msgs
        .iter()
        .flat_map(|m| match m {
            Mensagem::Assistente { chamadas, .. } => {
                chamadas.iter().map(|c| c.id.clone()).collect()
            }
            _ => Vec::new(),
        })
        .collect();
    msgs.into_iter()
        .filter_map(|m| match m {
            Mensagem::Assistente { partes, chamadas } => {
                let chamadas: Vec<_> = chamadas
                    .into_iter()
                    .filter(|c| com_resultado.contains(&c.id))
                    .collect();
                (!partes.is_empty() || !chamadas.is_empty())
                    .then_some(Mensagem::Assistente { partes, chamadas })
            }
            Mensagem::ResultadoFerramenta { ref id_chamada, .. }
                if !chamadas.contains(id_chamada) =>
            {
                None
            }
            m => Some(m),
        })
        .collect()
}

/// Texto de `content`, que pode ser string ou lista de partes `{type: "text", text}`.
fn conteudo(m: &Value) -> String {
    match &m["content"] {
        Value::String(s) => s.clone(),
        Value::Array(l) => l
            .iter()
            .filter(|p| p["type"] == "text")
            .filter_map(|p| p["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

/// Id que vira nome de pasta (o espaço de trabalho da execução): começa com letra ou dígito,
/// então `..` e `.tenants` (a raiz dos outros tenants, F16 16.4) ficam de fora.
fn id_valido(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphanumeric())
        && s.len() <= 100
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

fn invalido(detalhe: impl Into<String>) -> Response {
    problema_simples(
        StatusCode::UNPROCESSABLE_ENTITY,
        "pedido-invalido",
        "Pedido inválido",
        detalhe.into(),
    )
}

async fn rodar(st: ExecucoesState, quem: Identidade, bot: String, e: EntradaRun) -> Response {
    if !quem.pode_executar() {
        return problema_simples(
            StatusCode::FORBIDDEN,
            "sem-permissao",
            "Sem permissão",
            "seu papel não permite executar bots".into(),
        );
    }
    if !e.resume.is_empty() {
        return retomar(st, quem, e).await;
    }
    let oficial = e.protocol_version.is_some();
    let Some(ultima) = e.messages.iter().rposition(|m| m["role"] == "user") else {
        return invalido("messages precisa ter ao menos uma mensagem com role user");
    };
    // F37.16: prompt MCP como comando com barra.
    let tarefa = match crate::mcp_prompts::expandir(&st, &quem, conteudo(&e.messages[ultima])).await
    {
        Ok(t) => t,
        Err(motivo) => return invalido(motivo),
    };
    let historico = so_pares(e.messages[..ultima].iter().filter_map(mensagem).collect());
    // Depois da última fala do usuário: a chamada a uma ferramenta do cliente e o resultado
    // que ele mandou (F25.1j). A execução continua dali.
    let depois = so_pares(
        e.messages[ultima + 1..]
            .iter()
            .filter_map(mensagem)
            .collect(),
    );
    let ferramentas_cliente: Vec<DefinicaoFerramenta> = e
        .tools
        .iter()
        .filter(|t| !t.name.trim().is_empty())
        .map(|t| DefinicaoFerramenta {
            nome: t.name.clone(),
            descricao: t.description.clone(),
            esquema: if t.parameters.is_object() {
                t.parameters.clone()
            } else {
                serde_json::json!({"type": "object", "properties": {}})
            },
        })
        .collect();
    let estado_cliente = zylos_agente::cliente::limpar(e.state.clone());
    let contexto: Vec<(String, String)> = e
        .context
        .iter()
        .map(|c| {
            let v = match &c.value {
                Value::String(s) => s.clone(),
                v => v.to_string(),
            };
            (c.description.clone(), v)
        })
        .collect();
    let nota_sistema = zylos_agente::cliente::nota_de_sistema(estado_cliente.as_ref(), &contexto);
    let limites: LimitesPedidos = match e.forwarded_props.get("limites") {
        Some(v) => match serde_json::from_value(v.clone()) {
            Ok(l) => l,
            Err(err) => return invalido(format!("forwardedProps.limites: {err}")),
        },
        None => LimitesPedidos::default(),
    };
    // F37.23 e F37.24: modelo e raciocínio escolhidos no cliente.
    let escolha = match crate::execucoes_api::escolha_do_pedido(
        e.forwarded_props.get("modelo").and_then(|v| v.as_str()),
        e.forwarded_props.get("raciocinio").and_then(|v| v.as_str()),
        e.forwarded_props.get("rapido").and_then(|v| v.as_bool()),
    ) {
        Ok(x) => x,
        Err(motivo) => return invalido(motivo),
    };
    // F37.27: interruptores da conversa.
    let interruptores: crate::interruptores::Interruptores =
        match e.forwarded_props.get("interruptores") {
            None | Some(serde_json::Value::Null) => Default::default(),
            Some(v) => match serde_json::from_value(v.clone()) {
                Ok(i) => i,
                Err(err) => return invalido(format!("forwardedProps.interruptores: {err}")),
            },
        };
    if let Err(motivo) = interruptores.conferir() {
        return invalido(motivo);
    }
    let tarefa = match crate::interruptores::com_estilo_ou_mod(
        interruptores.tarefa(tarefa),
        e.forwarded_props.get("estilo").and_then(|v| v.as_str()),
    )
    .await
    {
        Ok(t) => t,
        Err(motivo) => return invalido(motivo),
    };
    let (thread, run) = (e.thread_id.clone(), e.run_id.clone());
    let id = e.run_id.filter(|r| id_valido(r));
    let conversa_id = e.thread_id.filter(|t| id_valido(t));
    match iniciar(
        &st,
        &bot,
        Inicio {
            vaga: crate::cotas::Vaga::Pessoa,
            profundidade_evento: 0,
            tarefa,
            historico,
            conversa_id,
            limites,
            id,
            pai: None,
            anexos: Vec::new(),
            quem,
            sistema: None,
            cliente: crate::execucoes_api::DoCliente {
                origem: None,
                depois,
                ferramentas: ferramentas_cliente,
                estado: estado_cliente,
                nota_sistema,
                aninhada: false,
                plateia: Default::default(),
                pedido_da_pessoa: None,
            },
            modo: None,
            escolha,
            fim: crate::execucoes_api::FimPedido {
                negar: interruptores.negar(),
                ..Default::default()
            },
        },
    )
    .await
    {
        Ok((id, entrada)) if oficial => {
            let run = run.unwrap_or(id);
            let thread = thread.unwrap_or_else(|| run.clone());
            Oficial::novo(st.clone(), entrada, &thread, &run).responder()
        }
        Ok((_, entrada)) => sse(entrada, 0),
        Err(r) => *r,
    }
}

async fn post_run(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(e): Json<EntradaRun>,
) -> Response {
    let Some(bot) = e.forwarded_props["bot"].as_str().map(str::to_string) else {
        return invalido("diga o bot em forwardedProps.bot ou use /agui/:bot/run");
    };
    rodar(st, quem, bot, e).await
}

async fn post_run_bot(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(bot): Path<String>,
    Json(e): Json<EntradaRun>,
) -> Response {
    rodar(st, quem, bot, e).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn id_de_execucao_nao_vira_pasta_fora_do_espaco() {
        assert!(id_valido("run-1"));
        assert!(id_valido("a.b_c"));
        for ruim in ["", "..", ".", ".tenants", "-x", "a/b", "a\\b"] {
            assert!(!id_valido(ruim), "{ruim:?}");
        }
    }

    #[test]
    fn conteudo_aceita_string_e_partes() {
        assert_eq!(conteudo(&json!({"content": "oi"})), "oi");
        assert_eq!(
            conteudo(
                &json!({"content": [{"type": "text", "text": "a"}, {"type": "image"}, {"type": "text", "text": "b"}]})
            ),
            "a\nb"
        );
        assert!(id_valido("run-1_a.b"));
        assert!(!id_valido("../x"));
    }
}
