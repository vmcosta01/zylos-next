//! Orquestrador de DAG: `POST /api/v1/orchestrate`.
//!
//! Cada nó tem um `subsystem`. Os do motor de agente (F6, docs/PLANO.md):
//!
//! - `agente`: `action` é o nome do bot e `payload.tarefa` o pedido. Roda uma execução
//!   de verdade (com ferramentas, aprovações e rastro) e devolve a resposta.
//! - `ferramenta`: `action` é o nome da ferramenta e `payload` os argumentos. Só
//!   ferramentas que não pedem aprovação; as outras vão num nó `agente`.
//! - `condicao`: compara `payload.valor` (`igual`, `diferente`, `contem`, `maior`,
//!   `menor`, `existe`). Quem depende de uma condição falsa é pulado, a não ser que
//!   tenha `"ramo": false` (o "senão").
//!
//! Strings do `payload` aceitam `{{no.campo}}`, trocado pela saída de um nó anterior.
//! Nós sem dependência entre si rodam em paralelo. Continuam os subsistemas `memory`,
//! `skills`, `verification`, `soar` e `live-comm`, sem os despachos de demonstração.

use axum::{extract::State, http::StatusCode, response::IntoResponse, routing::post, Json, Router};
use serde::{Deserialize, Serialize};
use tracing::{error, info};

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use futures_util::StreamExt;
use std::time::Duration;

use axum::Extension;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use zylos_agente::contrato::{AoEstourar, ContextoEtapa, Contrato};
use zylos_agente::{EstadoExecucao, LimitesPedidos};

use crate::execucoes_api::{esperar_fim, iniciar, ExecucoesState, Inicio};
use crate::fluxo_de_fora;
use crate::identidade::IdentidadeAdmin;
use crate::linhagem_nos::{reusavel, EstadoNo, Identidade, Saidas};
use crate::AppState;

// ---------------------------------------------------------------------------
// Request / Response types
// ---------------------------------------------------------------------------

/// A single node in the orchestration DAG.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DagNode {
    /// Unique identifier within this DAG.
    pub id: String,
    /// Subsystem that handles this node.
    pub subsystem: String,
    /// Action to perform (subsystem-specific).
    pub action: String,
    /// Payload forwarded to the subsystem handler.
    #[serde(default)]
    pub payload: serde_json::Value,
    /// IDs of nodes that must complete before this one starts.
    #[serde(default)]
    pub depends_on: Vec<String>,
    /// Para quem depende de `condicao`: `true` (padrão) roda quando as condições
    /// deram verdadeiro; `false` roda quando deram falso.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ramo: Option<bool>,
}

/// Top-level orchestration request.
#[derive(Debug, Deserialize)]
pub struct OrchestrateRequest {
    /// Human-readable label for tracing.
    #[serde(default = "default_dag_label")]
    pub label: String,
    /// Ordered list of DAG nodes.
    pub nodes: Vec<DagNode>,
    /// If true, rollback all completed nodes on any failure.
    #[serde(default)]
    pub rollback_on_failure: bool,
    /// Quando o DAG tem etapas que não podem rodar: `false` (padrão) recusa o
    /// pedido inteiro com 422 e o diagnóstico; `true` executa só a parte válida.
    #[serde(default)]
    pub allow_partial: bool,
    /// Aproveita a saída guardada de cada nó cuja identidade (pedido, entradas e nós de que
    /// depende) não mudou desde outra corrida do tenant: só o que mudou e o que vem depois
    /// dele roda (F71.38). Nó que age fora do fluxo nunca é aproveitado; o que um agente ou
    /// uma busca veria de novo hoje também não é visto. `false` (padrão) roda tudo.
    #[serde(default)]
    pub reuse: bool,
}

fn default_dag_label() -> String {
    "unnamed-dag".to_string()
}

/// Outcome of a single executed node.
#[derive(Debug, Clone, Serialize)]
pub struct NodeResult {
    pub node_id: String,
    pub subsystem: String,
    pub success: bool,
    pub output: serde_json::Value,
    pub error: Option<String>,
    pub duration_ms: u64,
    /// Não rodou porque a condição de que depende levou para o outro ramo.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub skipped: bool,
    /// Não rodou porque a saída de uma execução anterior foi reusada.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reused: bool,
}

/// Top-level orchestration response.
#[derive(Debug, Serialize)]
pub struct OrchestrateResponse {
    pub dag_label: String,
    pub total_nodes: usize,
    pub succeeded: usize,
    pub failed: usize,
    /// Nós pulados por condição (não contam como sucesso nem falha).
    pub skipped: usize,
    pub rolled_back: bool,
    pub results: Vec<NodeResult>,
}

// ---------------------------------------------------------------------------
// Subsistemas legados (chamadas diretas aos crates)
// ---------------------------------------------------------------------------

async fn dispatch_memory(
    action: &str,
    payload: &serde_json::Value,
) -> Result<serde_json::Value, String> {
    match action {
        "contradiction_detect" => {
            use zylos_memory_system::{ContextNode, ContradictionDetector};
            let nodes_val = payload.get("nodes").and_then(|v| v.as_array());
            let nodes: Vec<ContextNode> = match nodes_val {
                Some(arr) => {
                    let mut out = Vec::new();
                    for item in arr {
                        let node: ContextNode =
                            serde_json::from_value(item.clone()).map_err(|e| e.to_string())?;
                        out.push(node);
                    }
                    out
                }
                None => Vec::new(),
            };
            let contradictions = ContradictionDetector::detect_all(&nodes);
            Ok(serde_json::json!({
                "contradictions_found": contradictions.len(),
                "details": contradictions.iter().map(|c| serde_json::json!({
                    "kind": format!("{:?}", c.kind),
                    "confidence": c.confidence,
                })).collect::<Vec<_>>(),
            }))
        }
        _ => Err(format!("unknown memory action: {}", action)),
    }
}

async fn dispatch_skills(
    action: &str,
    _payload: &serde_json::Value,
    state: &AppState,
) -> Result<serde_json::Value, String> {
    match action {
        "list" => {
            let registry = state.skills_state.registry.read().await;
            let skills: Vec<String> = registry.list_all().iter().map(|e| e.name.clone()).collect();
            Ok(serde_json::json!({ "skills": skills, "total": skills.len() }))
        }
        _ => Err(format!("unknown skills action: {}", action)),
    }
}

async fn dispatch_verification(
    action: &str,
    payload: &serde_json::Value,
) -> Result<serde_json::Value, String> {
    match action {
        "panel_deliberate" => {
            use zylos_verification::{AdversarialPanel, Ground, PanelConfig, Verdict};
            let config = PanelConfig::default();
            let mut panel = AdversarialPanel::new(config);
            panel.begin();

            // Cada veredito precisa dizer o que o juiz achou. `ground` ausente ou
            // desconhecido é erro (antes virava "confirmed"), "refuted" conta
            // como voto inválido, para o veto do painel disparar, e um juiz só
            // vota uma vez.
            let verdicts = payload
                .get("verdicts")
                .and_then(|v| v.as_array())
                .filter(|v| !v.is_empty())
                .ok_or("panel_deliberate precisa de \"verdicts\": uma lista não vazia")?;
            let mut juizes = std::collections::HashSet::new();
            // 71.21: `indisponiveis` é opcional; juiz sem veredito legível não vota.
            let indisponiveis = payload
                .get("indisponiveis")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            for (i, v) in indisponiveis.iter().enumerate() {
                let judge_id = v
                    .get("judge_id")
                    .and_then(|j| j.as_str())
                    .filter(|j| !j.trim().is_empty())
                    .ok_or_else(|| format!("indisponivel {i}: falta o campo judge_id"))?;
                if !juizes.insert(judge_id.to_string()) {
                    return Err(format!("indisponivel {i}: juiz \"{judge_id}\" já votou"));
                }
                let motivo = v
                    .get("motivo")
                    .and_then(|m| m.as_str())
                    .unwrap_or("sem veredito legível");
                panel.add_indisponivel(judge_id, motivo);
            }
            // F24.2a: o `zylos-panel` tira o voto de quem julga o próprio trabalho
            // (`gerador_id` igual ao `judge_id`) e acusa falso sucesso (aprovação sem
            // nenhum vestígio). Com `exigir_vestigios: true`, falso sucesso veta.
            let mut votos: Vec<(zylos_panel::JudgeVote, Verdict)> = Vec::new();
            for (i, v) in verdicts.iter().enumerate() {
                let (valid, ground) = match v.get("ground").and_then(|g| g.as_str()) {
                        Some("observed") => (true, Ground::Observado),
                        Some("confirmed") => (true, Ground::Confirmado),
                        Some("refuted") => (false, Ground::Crido),
                        Some(outro) => {
                            return Err(format!(
                                "veredito {i}: ground \"{outro}\" desconhecido (use observed, confirmed ou refuted)"
                            ))
                        }
                        None => {
                            return Err(format!(
                                "veredito {i}: falta o campo ground (observed, confirmed ou refuted)"
                            ))
                        }
                    };
                let judge_id = v
                    .get("judge_id")
                    .and_then(|j| j.as_str())
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("judge-{i}"));
                if !juizes.insert(judge_id.clone()) {
                    return Err(format!("veredito {i}: juiz \"{judge_id}\" já votou"));
                }
                let rationale = v
                    .get("rationale")
                    .and_then(|r| r.as_str())
                    .unwrap_or("auto");
                let vestigios: Vec<String> = v
                    .get("vestigios")
                    .and_then(|x| x.as_array())
                    .map(|a| {
                        a.iter()
                            .filter_map(|s| s.as_str())
                            .filter(|s| !s.trim().is_empty())
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default();
                let voto = zylos_panel::JudgeVote {
                    judge_id: judge_id.clone(),
                    gerador_id: v
                        .get("gerador_id")
                        .and_then(|g| g.as_str())
                        .map(str::to_string),
                    aprovado: valid,
                    refutacao_aterrada: (!valid).then(|| rationale.to_string()),
                    lente: zylos_panel::LenteCanonica::Funcionalidade,
                    vestigios,
                    modelo: v.get("modelo").and_then(|m| m.as_str()).map(str::to_string),
                };
                votos.push((
                    voto,
                    Verdict {
                        judge_id,
                        valid,
                        ground,
                        rationale: rationale.to_string(),
                        duration_us: 100,
                    },
                ));
            }

            let todos: Vec<zylos_panel::JudgeVote> = votos.iter().map(|(j, _)| j.clone()).collect();
            let (validos, auto_julgados) = zylos_panel::filtrar_auto_julgamento(&todos);
            if validos.is_empty() {
                return Err(
                    "nenhum voto sobrou: todo juiz julgou o próprio trabalho (gerador_id = judge_id)"
                        .into(),
                );
            }
            // 63.5: duas rotas do mesmo modelo são um voto; com `freio: true`, voto da família
            // do gerador não conta; uma família só não é consenso.
            let (validos, repetidos) = zylos_panel::um_voto_por_modelo(&validos);
            let freio = payload.get("freio") == Some(&serde_json::json!(true));
            let (validos, mesma_familia) = if freio {
                zylos_panel::filtrar_familia_do_gerador(&validos)
            } else {
                (validos, 0)
            };
            let familias = zylos_panel::familias(&validos);
            let revisao_humana = familias.len() < 2;
            let falso_sucesso = zylos_panel::detector_falso_sucesso(&validos, 1);
            let exigir_vestigios =
                payload.get("exigir_vestigios") == Some(&serde_json::json!(true));
            for (j, verdict) in votos {
                if validos.iter().any(|x| x.judge_id == j.judge_id) {
                    panel.add_verdict(verdict);
                }
            }

            let result = panel.deliberate();
            let mut resposta = serde_json::json!({
                "agreed": result.agreed && !(exigir_vestigios && falso_sucesso) && !revisao_humana,
                "revisao_humana": revisao_humana,
                "familias": familias,
                "votos_repetidos_do_mesmo_modelo": repetidos,
                "filtrados_mesma_familia_do_gerador": mesma_familia,
                "consensus_ground": format!("{:?}", result.consensus_ground),
                "valid_count": result.valid_count,
                "filtrados_auto_julgamento": auto_julgados,
                "falso_sucesso_detectado": falso_sucesso,
            });
            if !result.indisponiveis.is_empty() {
                resposta["indisponiveis"] = serde_json::json!(result
                    .indisponiveis
                    .iter()
                    .map(|i| serde_json::json!({ "juiz": i.juiz, "motivo": i.motivo }))
                    .collect::<Vec<_>>());
            }
            Ok(resposta)
        }
        _ => Err(format!("unknown verification action: {}", action)),
    }
}

/// Subsistema `soar` do `/orchestrate`: manda um incidente para o SOAR (F21) no tenant local.
async fn dispatch_soar(
    action: &str,
    payload: &serde_json::Value,
    motor: &ExecucoesState,
) -> Result<serde_json::Value, String> {
    match action {
        "playbook_dispatch" | "incidente" => {
            let mut corpo = payload.clone();
            if corpo.get("titulo").is_none() && corpo.get("title").is_none() {
                corpo["titulo"] = serde_json::json!("incidente do orquestrador");
            }
            let origem = payload
                .get("source")
                .or_else(|| payload.get("origem"))
                .and_then(|s| s.as_str())
                .unwrap_or("orquestrador");
            if crate::soar_api::origem_reservada(origem) {
                return Err(format!("a origem {origem} é do gateway; use outra"));
            }
            let inc = crate::soar_api::normalizar(origem, None, &corpo)?;
            let inc = crate::soar_api::receber(motor, zylos_agente::TENANT_LOCAL, inc).await?;
            Ok(serde_json::json!({
                "incidente_id": inc["id"],
                "execucoes": inc["execucoes"],
                "playbooks_dispatched": inc["execucoes"].as_array().map_or(0, |a| a.len()),
            }))
        }
        _ => Err(format!("unknown soar action: {}", action)),
    }
}

async fn dispatch_live_comm(action: &str, state: &AppState) -> Result<serde_json::Value, String> {
    match action {
        "cockpit_status" => Ok(serde_json::json!({
            "event_bus_receivers": state.event_bus.receiver_count(),
            "streaming": true,
        })),
        _ => Err(format!("unknown live-comm action: {}", action)),
    }
}

// ---------------------------------------------------------------------------
// DAG executor
// ---------------------------------------------------------------------------

/// Uma etapa que não vai rodar e o motivo.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct EtapaFora {
    pub node_id: String,
    pub motivo: String,
}

/// O que um DAG permite executar: as etapas que rodam (em ordem) e as que ficam fora.
#[derive(Debug, Clone)]
pub struct Diagnostico {
    /// Índices de `nodes`, na ordem de execução.
    pub ordem: Vec<usize>,
    /// Índices de `nodes` que não rodam, na ordem do pedido, com o motivo.
    pub fora: Vec<(usize, String)>,
}

/// Separa o que pode rodar do que não pode. Ficam fora: etapa com id repetido
/// (todas as cópias, porque não dá para saber qual é a certa), etapa que depende
/// de id inexistente, etapa em ciclo e etapa que depende de alguma que ficou fora.
/// As demais saem em ordem que respeita `depends_on` (Kahn estável: entre as
/// prontas vai primeiro a que veio antes no pedido, então um pedido já em ordem
/// não muda de ordem).
pub fn diagnosticar(nodes: &[DagNode]) -> Diagnostico {
    let n = nodes.len();
    let mut contagem: std::collections::HashMap<&str, usize> =
        std::collections::HashMap::with_capacity(n);
    for no in nodes {
        *contagem.entry(no.id.as_str()).or_insert(0) += 1;
    }
    let mut motivo: Vec<Option<String>> = vec![None; n];
    let mut indice: std::collections::HashMap<&str, usize> =
        std::collections::HashMap::with_capacity(n);
    for (i, no) in nodes.iter().enumerate() {
        if contagem[no.id.as_str()] > 1 {
            motivo[i] = Some(format!("id repetido: {}", no.id));
        } else {
            indice.insert(no.id.as_str(), i);
        }
    }
    let mut dependentes: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut faltam: Vec<usize> = vec![0; n];
    for (i, no) in nodes.iter().enumerate() {
        if motivo[i].is_some() {
            continue;
        }
        for dep in &no.depends_on {
            match indice.get(dep.as_str()) {
                Some(&d) => {
                    dependentes[d].push(i);
                    faltam[i] += 1;
                }
                None if contagem.contains_key(dep.as_str()) => {
                    motivo[i] = Some(format!("depende de id repetido: {dep}"));
                    break;
                }
                None => {
                    motivo[i] = Some(format!("depende de etapa inexistente: {dep}"));
                    break;
                }
            }
        }
    }
    let mut prontos: std::collections::BinaryHeap<std::cmp::Reverse<usize>> = (0..n)
        .filter(|&i| motivo[i].is_none() && faltam[i] == 0)
        .map(std::cmp::Reverse)
        .collect();
    let mut ordem: Vec<usize> = Vec::with_capacity(n);
    let mut rodou = vec![false; n];
    while let Some(std::cmp::Reverse(cur)) = prontos.pop() {
        ordem.push(cur);
        rodou[cur] = true;
        for &next in &dependentes[cur] {
            faltam[next] -= 1;
            if faltam[next] == 0 && motivo[next].is_none() {
                prontos.push(std::cmp::Reverse(next));
            }
        }
    }
    let fora = (0..n)
        .filter(|&i| !rodou[i])
        .map(|i| {
            let m = motivo[i].take().unwrap_or_else(|| {
                "em ciclo de dependências ou depende de etapa que não vai rodar".into()
            });
            (i, m)
        })
        .collect();
    Diagnostico { ordem, fora }
}

/// Ordem de execução de um DAG válido; `None` se alguma etapa ficaria fora
/// (id repetido, dependência inexistente ou ciclo).
pub fn ordem_de_execucao(nodes: &[DagNode]) -> Option<Vec<usize>> {
    let d = diagnosticar(nodes);
    d.fora.is_empty().then_some(d.ordem)
}

pub async fn execute_dag(
    state: &AppState,
    motor: Option<&ExecucoesState>,
    nodes: &[DagNode],
    rollback_on_failure: bool,
) -> OrchestrateResponse {
    execute_dag_com_reuso(state, motor, nodes, rollback_on_failure, false).await
}

/// Como [`execute_dag`]; com `reuse`, aproveita a saída de nó que não mudou (F71.38).
pub async fn execute_dag_com_reuso(
    state: &AppState,
    motor: Option<&ExecucoesState>,
    nodes: &[DagNode],
    rollback_on_failure: bool,
    reuse: bool,
) -> OrchestrateResponse {
    // O pedido pode listar os nós fora de ordem: executa na ordem das dependências.
    // DAG que não dá para ordenar (id repetido, dependência inexistente, ciclo)
    // segue na ordem recebida, e o nó sem dependência cumprida falha.
    let ordem: Vec<usize> = ordem_de_execucao(nodes).unwrap_or_else(|| (0..nodes.len()).collect());
    executar(
        Some(state),
        motor,
        nodes,
        &ordem,
        &[],
        rollback_on_failure,
        &Contexto::default(),
        reuse,
    )
    .await
}

/// Executa só a parte válida de um DAG já diagnosticado: as etapas de
/// `diag.ordem` rodam; as de `diag.fora` entram no resultado como falha
/// "não executado", sem rodar.
pub async fn execute_dag_parcial(
    state: &AppState,
    motor: Option<&ExecucoesState>,
    nodes: &[DagNode],
    diag: &Diagnostico,
    rollback_on_failure: bool,
    reuse: bool,
) -> OrchestrateResponse {
    executar(
        Some(state),
        motor,
        nodes,
        &diag.ordem,
        &diag.fora,
        rollback_on_failure,
        &Contexto::default(),
        reuse,
    )
    .await
}

/// Como terminou cada nó, para decidir o que vem depois.
#[derive(Clone, Copy, PartialEq)]
enum Fim {
    Ok,
    Falhou,
    Pulado,
}

/// Troca `{{no.campo.sub}}` pelas saídas dos nós anteriores. Uma string que é só o
/// marcador vira o valor JSON inteiro; no meio de um texto, vira texto.
pub fn preencher(v: &Value, saidas: &HashMap<String, Value>) -> Value {
    match v {
        Value::String(s) => preencher_texto(s, saidas),
        Value::Array(a) => Value::Array(a.iter().map(|x| preencher(x, saidas)).collect()),
        Value::Object(o) => Value::Object(
            o.iter()
                .map(|(k, x)| (k.clone(), preencher(x, saidas)))
                .collect(),
        ),
        outro => outro.clone(),
    }
}

pub(crate) fn buscar(caminho: &str, saidas: &HashMap<String, Value>) -> Option<Value> {
    let mut partes = caminho.trim().split('.');
    let no = partes.next()?;
    let mut atual = saidas.get(no)?;
    for p in partes {
        atual = match atual {
            Value::Object(o) => o.get(p)?,
            Value::Array(a) => a.get(p.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(atual.clone())
}

fn preencher_texto(s: &str, saidas: &HashMap<String, Value>) -> Value {
    let t = s.trim();
    if t.starts_with("{{") && t.ends_with("}}") && t[2..].find("{{").is_none() {
        if let Some(v) = buscar(&t[2..t.len() - 2], saidas) {
            return v;
        }
    }
    let mut out = String::with_capacity(s.len());
    let mut resto = s;
    while let Some(i) = resto.find("{{") {
        let Some(j) = resto[i..].find("}}") else {
            break;
        };
        out.push_str(&resto[..i]);
        let chave = &resto[i + 2..i + j];
        match buscar(chave, saidas) {
            Some(Value::String(x)) => out.push_str(&x),
            Some(Value::Null) | None => {}
            Some(x) => out.push_str(&x.to_string()),
        }
        resto = &resto[i + j + 2..];
    }
    out.push_str(resto);
    Value::String(out)
}

fn como_numero(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

fn verdadeiro(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.trim().is_empty() && s.trim() != "false",
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

/// Nó `condicao` com `expressao` (F21.1): lê as saídas dos blocos anteriores, a `entrada` e,
/// num playbook, o `incidente` (atalho de `entrada.incidente`).
pub fn avaliar_expressao(texto: &str, saidas: &HashMap<String, Value>) -> Result<Value, String> {
    let mut ctx: serde_json::Map<String, Value> =
        saidas.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    if let Some(i) = saidas.get("entrada").and_then(|e| e.get("incidente")) {
        ctx.entry("incidente").or_insert_with(|| i.clone());
    }
    let resultado = zylos_fluxos::expressao::avaliar(texto, &Value::Object(ctx))?;
    Ok(json!({ "resultado": resultado, "expressao": texto }))
}

/// Nó `condicao`, com o payload já preenchido.
pub fn avaliar_condicao(p: &Value) -> Result<Value, String> {
    let valor = p.get("valor").cloned().unwrap_or(Value::Null);
    let texto = |v: &Value| match v {
        Value::String(s) => s.clone(),
        outro => outro.to_string(),
    };
    let resultado = if let Some(x) = p.get("igual") {
        valor == *x || texto(&valor) == texto(x)
    } else if let Some(x) = p.get("diferente") {
        !(valor == *x || texto(&valor) == texto(x))
    } else if let Some(x) = p.get("contem") {
        let agulha = texto(x).to_lowercase();
        match &valor {
            Value::Array(a) => a.iter().any(|i| texto(i).to_lowercase() == agulha),
            v => texto(v).to_lowercase().contains(&agulha),
        }
    } else if let Some(x) = p.get("maior") {
        match (como_numero(&valor), como_numero(x)) {
            (Some(a), Some(b)) => a > b,
            _ => return Err("\"maior\" compara números".into()),
        }
    } else if let Some(x) = p.get("menor") {
        match (como_numero(&valor), como_numero(x)) {
            (Some(a), Some(b)) => a < b,
            _ => return Err("\"menor\" compara números".into()),
        }
    } else if let Some(x) = p.get("existe") {
        !valor.is_null() == verdadeiro(x)
    } else {
        verdadeiro(&valor)
    };
    Ok(json!({ "resultado": resultado, "valor": valor }))
}

/// 80.7: ninguém acompanha uma execução de agenda, gatilho ou pulso; perguntar é parar.
/// Não solta nada: o que pede aprovação continua esperando uma pessoa.
const AVISO_SOZINHO: &str = "\n\n# Execução sem ninguém acompanhando\nEsta execução começou \
     sozinha e ninguém está lendo agora. Não faça perguntas nem espere confirmação: decida com o \
     que tem, vá até o fim e confira o resultado. Quando faltar uma informação, escolha a opção \
     mais segura e conte na resposta o que supôs. O que pede aprovação continua pedindo: peça \
     normalmente, não procure outro caminho e faça o resto que não depende dela. No fim, diga o \
     que ficou pronto e o que ficou pendente.";

/// Nó `agente`: uma execução do bot `action` com `payload.tarefa`.
/// `payload.sozinho` avisa o bot de que ninguém acompanha (80.7).
/// `profundidade_evento` vem do `Contexto` do fluxo; 0 para chamadas fora de gatilho por evento.
pub(crate) async fn rodar_agente(
    motor: &ExecucoesState,
    quem: &crate::identidade::Identidade,
    bot: &str,
    p: &Value,
    profundidade_evento: u32,
) -> Result<Value, (String, Value)> {
    let sem_saida = |e: String| (e, Value::Null);
    let etapa = match p.get("contrato").and_then(Value::as_str) {
        Some(arquivo) => Some(preparar_etapa(p, arquivo).map_err(sem_saida)?),
        None => None,
    };
    let do_bloco = p.get("tarefa").and_then(Value::as_str).unwrap_or("").trim();
    let tarefa = match &etapa {
        Some(etapa) if do_bloco.is_empty() => etapa.contexto.texto.clone(),
        Some(etapa) => format!("{}\n\n{do_bloco}", etapa.contexto.texto),
        None if do_bloco.is_empty() => {
            return Err(sem_saida("payload.tarefa é obrigatório".into()));
        }
        None => do_bloco.to_string(),
    };
    let mut limites: LimitesPedidos = match p.get("limites") {
        Some(l) => serde_json::from_value(l.clone())
            .map_err(|e| sem_saida(format!("payload.limites: {e}")))?,
        None => LimitesPedidos::default(),
    };
    let mut saida_antes = None;
    let inicio_ms = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    if let Some(etapa) = &etapa {
        // O modelo pode citar o caminho canônico ou o caminho como a pasta do fluxo foi
        // escrita (link simbólico, `/tmp` no macOS): os padrões valem para os dois.
        let como_veio = p
            .get("pasta")
            .and_then(Value::as_str)
            .zip(p.get("contrato").and_then(Value::as_str));
        let como_veio = como_veio.and_then(|(pasta, contrato)| {
            Path::new(pasta)
                .join(contrato)
                .parent()
                .map(caminho_com_barras)
        });
        let mut bases = vec![caminho_com_barras(&etapa.pasta_etapa)];
        bases.extend(como_veio.filter(|base| !bases.contains(base)));
        for base in &bases {
            for padrao in &etapa.contrato.nao_carregar {
                let absoluto = zylos_agente::contrato::normalizar(&format!("{base}/{padrao}"));
                limites.nao_carregar.push(absoluto);
            }
        }
        // A saída é conferida antes de rodar: um contrato que grava fora da pasta nem começa.
        if let Some(saida) = caminho_da_saida(etapa) {
            let (caminho, _) = saida.map_err(sem_saida)?;
            saida_antes = modificado_em(&caminho);
        }
    }
    let espera = Duration::from_secs(
        p.get("espera_segundos")
            .and_then(Value::as_u64)
            .or(limites.max_segundos)
            .unwrap_or(600)
            .saturating_add(30),
    );
    // A execução herda o nível da cadeia de gatilhos por evento, para o `TaskCompleted`
    // do fim carregar o nível certo (0 fora de gatilho por evento). Não é subagente:
    // fica sem pai.
    let de_fora = p["texto_de_fora"] == true || zylos_fluxos::gatilhos::leva_dado_de_fora(&tarefa);
    let inicio = Inicio {
        vaga: crate::cotas::Vaga::Pessoa,
        profundidade_evento,
        tarefa,
        historico: Vec::new(),
        conversa_id: None,
        limites,
        id: None,
        pai: None,
        anexos: Vec::new(),
        quem: quem.clone(),
        sistema: None,
        cliente: crate::execucoes_api::DoCliente {
            nota_sistema: (p["sozinho"] == true).then(|| AVISO_SOZINHO.to_string()),
            // Texto de fora não passa pelo preparo: as escolhas que o modelo tirasse dele iriam
            // para as instruções do bot.
            plateia: if p["sozinho"] == true && !de_fora {
                zylos_agente::preparo::Plateia::Ninguem
            } else {
                zylos_agente::preparo::Plateia::Fora
            },
            ..Default::default()
        },
        modo: None,
        escolha: zylos_agente::EscolhaModelo {
            tarefa_de_fora: p["texto_de_fora"] == true,
            ..Default::default()
        },
        fim: Default::default(),
    };
    let (id, entrada) = match iniciar(motor, bot, inicio).await {
        Ok(x) => x,
        Err(r) => {
            let status = r.status();
            let corpo = axum::body::to_bytes(r.into_body(), 64 * 1024)
                .await
                .ok()
                .and_then(|b| serde_json::from_slice::<Value>(&b).ok());
            let detalhe = corpo
                .as_ref()
                .and_then(|v| v["detail"].as_str().or(v["title"].as_str()))
                .map(|d| format!(": {d}"))
                .unwrap_or_default();
            return Err((
                format!("a execução do bot {bot} não começou (HTTP {status}){detalhe}"),
                Value::Null,
            ));
        }
    };
    // Uma pausa pedindo aprovação espera: ela aparece na caixa do cockpit.
    let e = esperar_fim(&entrada, espera, false).await;
    let estado = serde_json::to_value(e.estado).unwrap_or(Value::Null);
    let mut saida = json!({
        "execucao_id": id,
        "estado": estado,
        "resposta": e.resposta,
        "custo_usd": e.gasto.custo_usd,
        "passos": e.passos.len(),
    });
    if etapa.is_some() {
        // F45.4: o portão seguinte recusa uma checagem mais velha que esta etapa.
        saida["inicio_ms"] = json!(inicio_ms);
    }
    if let Some(etapa) = etapa.as_ref().filter(|etapa| etapa.contexto.estourou) {
        // F45.8: com `ao_estourar: bloquear` o `montar` já recusou; aqui só sobra avisar.
        debug_assert_eq!(etapa.contrato.ao_estourar, AoEstourar::Avisar);
        tracing::warn!(
            etapa = %etapa.contrato.titulo,
            tokens = etapa.contexto.tokens_estimados,
            teto = etapa.contrato.teto_tokens,
            "a etapa passou do teto de tokens"
        );
        saida["aviso_teto"] =
            json!({"usados": etapa.contexto.tokens_estimados, "teto": etapa.contrato.teto_tokens});
    }
    let lista = crate::dados::caminho("proibidos.txt");
    if let (EstadoExecucao::Concluida, Some(resposta)) = (e.estado, e.resposta.as_deref()) {
        if let Err(erro) = crate::proibidos::conferir_saidas(&lista, &[("a resposta", resposta)]) {
            saida["resposta"] = Value::Null;
            return Err((erro, saida));
        }
    }
    let resposta_da_etapa = etapa.as_ref().zip(e.resposta.as_deref());
    if let (EstadoExecucao::Concluida, Some((etapa, resposta))) = (e.estado, resposta_da_etapa) {
        let gravacao = match gravar_saida(etapa, saida_antes, resposta) {
            Ok(gravacao) => gravacao,
            Err(erro) => return Err((erro, saida)),
        };
        // O que o zylos gravou é a resposta, já conferida; o resto veio do agente ou da pessoa.
        if !matches!(gravacao, Gravacao::Gravou(_)) {
            if let Err(erro) = conferir_arquivo_da_etapa(etapa, &lista) {
                saida["resposta"] = Value::Null;
                return Err((erro, saida));
            }
        }
        match gravacao {
            Gravacao::Gravou(rel) => saida["saida_arquivo"] = json!(rel),
            Gravacao::Mantida(rel) => {
                tracing::warn!(saida = %rel, "saída mantida: editada à mão");
                saida["saida_mantida"] = json!(rel);
            }
            Gravacao::Nada => {}
        }
    }
    match e.estado {
        EstadoExecucao::Concluida => Ok(saida),
        EstadoExecucao::Falhou => Err((
            e.erro.clone().unwrap_or_else(|| "a execução falhou".into()),
            saida,
        )),
        EstadoExecucao::Cancelada => Err(("a execução foi cancelada".into(), saida)),
        _ => Err((
            format!("não terminou no tempo; continua em /api/v1/execucoes/{id}"),
            saida,
        )),
    }
}

/// 45.7: a saída foi gravada pelo agente ou editada pela pessoa: confere o arquivo, que fica no
/// disco.
fn conferir_arquivo_da_etapa(etapa: &Etapa, lista: &Path) -> Result<(), String> {
    let Some(saida) = caminho_da_saida(etapa) else {
        return Ok(());
    };
    let (caminho, rel) = saida?;
    let bytes = match std::fs::read(&caminho) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("não consegui conferir {rel}: {e}")),
    };
    // Com perda: texto em outra codificação também é conferido.
    let texto = String::from_utf8_lossy(&bytes);
    crate::proibidos::conferir_saidas(lista, &[(&rel, &texto)])
        .map_err(|erro| format!("{erro}; o arquivo continua na pasta da etapa"))
}

/// Nó `ferramenta`: chamada direta, só para ferramenta que não pede aprovação.
async fn rodar_ferramenta(
    motor: &ExecucoesState,
    tenant: &str,
    nome: &str,
    args: Value,
    rotulo: &str,
) -> Result<Value, String> {
    if zylos_ferramentas::interna(nome) {
        return Err(format!("{nome} só existe dentro de um nó agente"));
    }
    // F16 (auditoria): o mesmo registro que um agente do tenant teria (integrações do cofre
    // dele, documentos dele, sem as ferramentas da máquina fora do tenant da instalação).
    let cofres = motor.seguranca.cofres.clone();
    let t = tenant.to_string();
    let cofre = tokio::task::spawn_blocking(move || cofres.valores(&t))
        .await
        .map_err(|e| e.to_string())??;
    let registro = {
        let base = motor
            .ferramentas
            .read()
            .map_err(|_| "registro de ferramentas indisponível".to_string())?;
        crate::execucoes_api::ferramentas_do_tenant(motor, &base, tenant, &cofre)
    };
    let perfil = registro
        .perfil(nome)
        .ok_or_else(|| format!("ferramenta desconhecida: {nome}"))?;
    if perfil.pede_aprovacao_por_padrao() {
        return Err(format!(
            "{nome} pede aprovação humana; use um nó agente com um bot que tenha a ferramenta"
        ));
    }
    let pasta: String = rotulo
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .take(64)
        .collect();
    let ctx = zylos_ferramentas::Contexto {
        id_execucao: format!("fluxo-{pasta}"),
        pasta_trabalho: Some(motor.espacos_do_tenant(tenant).join("fluxos").join(pasta)),
        tenant: Some(tenant.to_string()),
        ..Default::default()
    };
    let s = registro
        .chamar(nome, args, &ctx)
        .await
        .map_err(|e| e.to_string())?;
    let texto: Vec<String> = s
        .partes
        .iter()
        .filter_map(|p| match p {
            zylos_pensar::conversa::Parte::Texto { texto } => Some(texto.clone()),
            _ => None,
        })
        .collect();
    // As marcas de origem só valem na execução que buscou: no próximo nó ninguém as confere.
    let texto = zylos_agente::origens::sem_marcas(&texto.join("\n"));
    if s.dados
        .as_ref()
        .and_then(|d| d.get("falhou"))
        .and_then(Value::as_bool)
        == Some(true)
    {
        return Err(texto);
    }
    Ok(json!({ "texto": texto, "dados": s.dados }))
}

/// O que um fluxo leva para a execução: as entradas, quem acompanha cada nó e o
/// cancelamento.
#[derive(Clone, Default)]
pub struct Contexto {
    /// Valores de entrada do fluxo: `{{entrada.x}}` nos payloads e saída dos nós `entrada`.
    pub entradas: Value,
    /// Recebe `{"no", "estado": "rodando"|"ok"|"falhou"|"pulado", "ms"?, "erro"?}`.
    pub avisar: Option<Arc<dyn Fn(Value) + Send + Sync>>,
    pub cancelar: Option<tokio_util::sync::CancellationToken>,
    /// Nome usado na pasta de trabalho dos nós `ferramenta`.
    pub rotulo: Option<String>,
    /// Em nome de quem os nós `agente` rodam (F16); `None` é o tenant local.
    pub quem: Option<crate::identidade::Identidade>,
    /// Profundidade da cadeia de gatilhos por evento (0 = manual/agenda/webhook).
    /// Propagada às execuções filhas disparadas por nós `agente` para que o
    /// `TaskCompleted` publicado no fim carregue a profundidade correta.
    pub profundidade_evento: u32,
    /// Passo a passo (F25.1b): cada nó espera uma licença antes de rodar. Antes de esperar,
    /// avisa `{"no", "estado": "esperando", "entrada"}` com o que o nó vai receber.
    pub passo_a_passo: Option<Arc<tokio::sync::Semaphore>>,
    /// F60.11: quantos fluxos acima deste chamaram até aqui (0 = o fluxo de fora).
    pub profundidade_chamada: u32,
    /// 80.7: começou por agenda, evento, webhook ou incidente, sem ninguém acompanhando.
    pub sozinho: bool,
    /// Começou por webhook, evento ou incidente: a entrada é texto de fora.
    pub entradas_de_fora: bool,
}

impl Contexto {
    fn avisar(&self, v: Value) {
        if let Some(f) = &self.avisar {
            f(v);
        }
    }
}

/// Máximo de itens num nó `laco`.
pub const MAX_ITENS_LACO: usize = 200;

/// Marca no pedido de um bloco `humano` que só dono ou admin do tenant decide (ele guarda
/// uma ação que mexe no cofre).
pub const EXIGE_PAPEL_AMPLO: &str = "exige_papel_amplo";

/// O bloco `humano` `id` é ancestral de uma ação que só dono ou admin libera (revogar no
/// cofre, reiniciar o zylos)?
fn guarda_acao_do_dono(nodes: &[DagNode], id: &str) -> bool {
    nodes
        .iter()
        .filter(|n| {
            n.subsystem == "ferramenta"
                && matches!(
                    n.action.as_str(),
                    "soar.revogar_segredo" | "soar.reiniciar_zylos"
                )
        })
        .any(|n| humanos_ancestrais(nodes, &n.id).iter().any(|h| h == id))
}

/// Ids dos blocos `humano` dos quais `id` depende, direta ou indiretamente.
fn humanos_ancestrais(nodes: &[DagNode], id: &str) -> Vec<String> {
    let por_id: HashMap<&str, &DagNode> = nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let mut vistos = std::collections::HashSet::new();
    let mut fila: Vec<&str> = por_id
        .get(id)
        .map(|n| n.depends_on.iter().map(String::as_str).collect())
        .unwrap_or_default();
    let mut humanos = Vec::new();
    while let Some(a) = fila.pop() {
        if !vistos.insert(a) {
            continue;
        }
        if let Some(n) = por_id.get(a) {
            if n.subsystem == "humano" {
                humanos.push(a.to_string());
            }
            fila.extend(n.depends_on.iter().map(String::as_str));
        }
    }
    humanos
}

/// Nó `humano`: abre um pedido na caixa de aprovações e espera alguém decidir.
async fn rodar_humano(
    motor: &ExecucoesState,
    rotulo: &str,
    p: &Value,
    quem: Option<&crate::identidade::Identidade>,
) -> Result<Value, String> {
    let ponte = motor
        .seguranca
        .caixa
        .as_ref()
        .ok_or("a caixa de aprovações não está ligada neste gateway")?;
    let mensagem = p
        .get("mensagem")
        .and_then(Value::as_str)
        .unwrap_or("O fluxo pede aprovação para continuar.")
        .to_string();
    let espera = p
        .get("espera_segundos")
        .and_then(Value::as_u64)
        .unwrap_or(24 * 3600);
    // F21: o pedido nasce no tenant de quem roda o fluxo (outro tenant não vê nem decide),
    // e o motor marca se ele guarda uma revogação no cofre (só dono ou admin decide).
    let tenant = quem.map_or(zylos_agente::TENANT_LOCAL, |q| q.tenant.as_str());
    let store = ponte.store.do_tenant(tenant);
    let exige = p.get(EXIGE_PAPEL_AMPLO) == Some(&Value::Bool(true));
    let id = store
        .create(zylos_approval::CreateApprovalRequest {
            bot_id: format!("fluxo:{rotulo}"),
            tool_name: "fluxo.humano".into(),
            action_category: "send_message".into(),
            summary: mensagem.clone(),
            arguments_json: json!({
                "fluxo": rotulo, "mensagem": mensagem, "dados": p.get("dados"),
                EXIGE_PAPEL_AMPLO: exige,
            })
            .to_string(),
            expires_in_seconds: Some(espera),
            tenant: Some(tenant.to_string()),
            dono: quem.map(|q| q.dono.clone()),
            ..Default::default()
        })
        .await
        .map_err(|e| e.to_string())?;
    let espera_do_pedido = crate::caixa_aprovacoes::EsperaDoPedido::nova(ponte, &store, &id);
    ponte.avisos.criado(&store, &id).await;
    let ate = std::time::Instant::now() + Duration::from_secs(espera);
    loop {
        let r = store.get(&id).await.map_err(|e| e.to_string())?;
        if r.status != "pending" {
            espera_do_pedido.terminou();
            let aprovado = r.decision.as_deref().is_some_and(|d| d != "refuse");
            if !aprovado {
                return Err(format!(
                    "recusado na caixa de aprovações{}",
                    r.refuse_reason
                        .map(|m| format!(": {m}"))
                        .unwrap_or_default()
                ));
            }
            return Ok(json!({"aprovado": true, "pedido_id": id, "decisao": r.decision}));
        }
        if std::time::Instant::now() >= ate {
            // O vigia da caixa marca o pedido como vencido.
            espera_do_pedido.terminou();
            return Err(format!("ninguém decidiu o pedido {id} a tempo"));
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

/// Nó `laco`: roda `payload.fazer` (um nó sem id) para cada item de `payload.lista`, com
/// `{{item}}` e `{{indice}}` disponíveis. Os payloads de dentro são preenchidos aqui.
async fn rodar_laco(
    state: Option<&AppState>,
    motor: Option<&ExecucoesState>,
    node: &DagNode,
    payload: &Value,
    saidas: &HashMap<String, Value>,
    ctx: &Contexto,
    de_fora: &HashSet<String>,
) -> Result<Value, (String, Value)> {
    let lista = match payload.get("lista") {
        Some(Value::Array(a)) => a.clone(),
        Some(Value::String(t)) => t
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(|l| json!(l))
            .collect(),
        _ => return Err(("payload.lista precisa ser uma lista".into(), Value::Null)),
    };
    if lista.len() > MAX_ITENS_LACO {
        return Err((
            format!(
                "lista com {} itens; o máximo é {MAX_ITENS_LACO}",
                lista.len()
            ),
            Value::Null,
        ));
    }
    let fazer = payload
        .get("fazer")
        .ok_or_else(|| ("payload.fazer é obrigatório".to_string(), Value::Null))?;
    let sub = fazer
        .get("subsystem")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if matches!(sub.as_str(), "laco" | "humano" | "entrada" | "saida") || sub.is_empty() {
        return Err((
            format!("dentro de um laço vale agente, ferramenta, condicao ou juntar, não {sub:?}"),
            Value::Null,
        ));
    }
    let paralelo = payload
        .get("paralelo")
        .and_then(Value::as_u64)
        .unwrap_or(3)
        .clamp(1, 8) as usize;
    // O item é de fora quando a lista veio de fora.
    let mut de_fora = de_fora.clone();
    if node
        .payload
        .get("lista")
        .is_some_and(|l| fluxo_de_fora::cita(l, &de_fora))
    {
        de_fora.insert("item".into());
    }
    let de_fora = &de_fora;
    let resultados: Vec<Value> = futures_util::stream::iter(lista.into_iter().enumerate())
        .map(|(i, item)| {
            let mut s = saidas.clone();
            s.insert("item".into(), item.clone());
            s.insert("indice".into(), json!(i));
            let modelo = fazer.get("payload").unwrap_or(&Value::Null);
            let interno = DagNode {
                id: format!("{}[{i}]", node.id),
                subsystem: sub.clone(),
                action: fazer
                    .get("action")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                payload: if sub == "agente" {
                    fluxo_de_fora::preencher_agente(modelo, &s, de_fora)
                } else {
                    preencher(modelo, &s)
                },
                depends_on: Vec::new(),
                ramo: None,
            };
            async move {
                let p = interno.payload.clone();
                let r = Box::pin(rodar_no(
                    state,
                    motor,
                    &interno,
                    p,
                    Value::Null,
                    &s,
                    &[],
                    ctx,
                    de_fora,
                ))
                .await;
                match r {
                    Ok(v) => json!({"item": item, "ok": true, "saida": v}),
                    Err((e, v)) => json!({"item": item, "ok": false, "erro": e, "saida": v}),
                }
            }
        })
        .buffered(paralelo)
        .collect()
        .await;
    let falhas = resultados.iter().filter(|r| r["ok"] == false).count();
    let saida = json!({"resultados": resultados, "falhas": falhas});
    if falhas > 0 && payload.get("parar_em_erro").and_then(Value::as_bool) == Some(true) {
        return Err((format!("{falhas} item(ns) falharam"), saida));
    }
    Ok(saida)
}

/// F45.3: o texto vem do `texto` do bloco ou do arquivo de checagem dentro da `pasta` do fluxo.
/// F45.4: lido do arquivo, um check.md mais velho que o começo da etapa anterior (`inicio_ms`
/// na saída dela) é de outra rodada e não vale.
fn rodar_portao(p: &Value, deps: &Value) -> Result<Value, String> {
    use zylos_fluxos::portao::{avaliar, Veredito};
    let texto = match p.get("texto").and_then(Value::as_str) {
        Some(t) if !t.trim().is_empty() => t.to_string(),
        _ => {
            let (caminho, texto) = ler_checagem(p)?;
            if checagem_velha(&caminho, deps) {
                return Err("portão reprovou: check.md mais velho que a etapa".into());
            }
            texto
        }
    };
    match avaliar(&texto)? {
        Veredito::Passou => Ok(json!({"veredito": "pass"})),
        Veredito::Reprovou(motivo) => Err(format!("portão reprovou: {motivo}")),
    }
}

/// A pasta do fluxo que o bloco `oque` usa (campo `pasta` do payload).
fn pasta_do_fluxo<'a>(p: &'a Value, oque: &str) -> Result<&'a str, String> {
    p.get("pasta")
        .and_then(Value::as_str)
        .filter(|pasta| !pasta.trim().is_empty())
        .ok_or_else(|| format!("o {oque} precisa da pasta do fluxo"))
}

/// Lê `arquivo` dentro da `pasta` do fluxo, sem sair dela e sem passar de 64 KiB. Devolve o
/// caminho canônico e o texto; `oque` nomeia o bloco nas mensagens.
fn ler_na_pasta(pasta: &str, arquivo: &str, oque: &str) -> Result<(PathBuf, String), String> {
    const TETO_BYTES: u64 = 64 * 1024;
    let rel = zylos_fluxos::portao::caminho_relativo(arquivo)
        .map_err(|e| format!("arquivo do {oque}: {e}"))?;
    let falha = |e: std::io::Error| format!("não consegui ler {rel}: {e}");
    let pasta = Path::new(pasta);
    let caminho = pasta.join(&rel).canonicalize().map_err(falha)?;
    if !caminho.starts_with(pasta.canonicalize().map_err(falha)?) {
        return Err(format!("o arquivo do {oque} sai da pasta do fluxo"));
    }
    if std::fs::metadata(&caminho).map_err(falha)?.len() > TETO_BYTES {
        return Err(format!("o arquivo do {oque} passa de 64 KiB"));
    }
    let texto = std::fs::read_to_string(&caminho).map_err(falha)?;
    Ok((caminho, texto))
}

/// Lê o arquivo de checagem do portão: caminho canônico e texto.
fn ler_checagem(p: &Value) -> Result<(PathBuf, String), String> {
    let arquivo = p
        .get("arquivo")
        .and_then(Value::as_str)
        .unwrap_or(zylos_fluxos::portao::ARQUIVO_PADRAO);
    ler_na_pasta(pasta_do_fluxo(p, "portão")?, arquivo, "portão")
}

/// O arquivo é mais velho que o começo da etapa mais recente entre as dependências do portão.
/// Sem `inicio_ms` nas dependências (etapa sem contrato), não dá para saber: vale como hoje.
fn checagem_velha(caminho: &Path, deps: &Value) -> bool {
    let Some(inicio_ms) = deps
        .as_object()
        .into_iter()
        .flat_map(|d| d.values())
        .filter_map(|saida| saida.get("inicio_ms").and_then(Value::as_u64))
        .max()
    else {
        return false;
    };
    let Some(modificado) = modificado_em(caminho) else {
        return false;
    };
    let modificado_ms = modificado
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    modificado_ms < inicio_ms
}

/// O nó `agente` com contrato de etapa (F45): o contrato lido e o contexto montado.
struct Etapa {
    pasta: PathBuf,
    pasta_etapa: PathBuf,
    contrato: Contrato,
    contexto: ContextoEtapa,
}

/// Caminho canônico sem o prefixo `\\?\` do Windows, com `/`, para comparar com os caminhos
/// que o modelo escreve.
fn caminho_com_barras(caminho: &Path) -> String {
    let texto = caminho.to_string_lossy();
    texto.trim_start_matches(r"\\?\").replace('\\', "/")
}

/// Lê o `CONTEXT.md` apontado pelo bloco e monta o contexto da etapa.
fn preparar_etapa(p: &Value, arquivo: &str) -> Result<Etapa, String> {
    let pasta = pasta_do_fluxo(p, "agente com contrato")?;
    let (caminho, texto) = ler_na_pasta(pasta, arquivo, "contrato")?;
    let contrato = zylos_agente::contrato::ler(&texto).map_err(|e| format!("{arquivo}: {e}"))?;
    let pasta = Path::new(pasta)
        .canonicalize()
        .map_err(|e| format!("não consegui abrir a pasta do fluxo: {e}"))?;
    let pasta_etapa = caminho
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| pasta.clone());
    let contexto = contrato
        .montar(&pasta, &pasta_etapa)
        .map_err(|e| format!("{arquivo}: {e}"))?;
    Ok(Etapa {
        pasta,
        pasta_etapa,
        contrato,
        contexto,
    })
}

/// A primeira saída do contrato: caminho e forma relativa à pasta do fluxo (com `/`).
fn caminho_da_saida(etapa: &Etapa) -> Option<Result<(PathBuf, String), String>> {
    let saida = etapa.contrato.saidas.first()?;
    let caminho = etapa.pasta_etapa.join(saida);
    let relativo = caminho
        .strip_prefix(&etapa.pasta)
        .map(|r| zylos_agente::contrato::normalizar(&r.to_string_lossy()));
    Some(match relativo {
        Ok(rel) if !rel.starts_with("..") => Ok((caminho, rel)),
        _ => Err(format!("a saída {saida} sai da pasta do fluxo")),
    })
}

fn modificado_em(caminho: &Path) -> Option<SystemTime> {
    std::fs::metadata(caminho).and_then(|m| m.modified()).ok()
}

/// O que `gravar_saida` fez com a saída da etapa.
enum Gravacao {
    Gravou(String),
    /// Existia e foi editada à mão depois da última gravação do zylos: fica como está.
    Mantida(String),
    Nada,
}

/// Onde fica o sha256 do que o zylos gravou em cada saída: `<pasta do fluxo>/.zylos/`.
const HASHES_DAS_SAIDAS: &str = ".zylos/saidas.sha256";

fn sha256_hex(texto: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(texto))
}

/// As linhas `<sha256>  <saída relativa>` do arquivo lateral.
fn hashes_das_saidas(pasta: &Path) -> BTreeMap<String, String> {
    let texto = std::fs::read_to_string(pasta.join(HASHES_DAS_SAIDAS)).unwrap_or_default();
    texto
        .lines()
        .filter_map(|l| l.split_once("  "))
        .map(|(hash, rel)| (rel.to_string(), hash.to_string()))
        .collect()
}

fn anotar_hash(pasta: &Path, rel: &str, hash: String) -> std::io::Result<()> {
    let mut hashes = hashes_das_saidas(pasta);
    hashes.insert(rel.to_string(), hash);
    let texto: String = hashes
        .iter()
        .map(|(rel, hash)| format!("{hash}  {rel}\n"))
        .collect();
    let arquivo = pasta.join(HASHES_DAS_SAIDAS);
    if let Some(pai) = arquivo.parent() {
        std::fs::create_dir_all(pai)?;
    }
    std::fs::write(arquivo, texto)
}

/// F45.4: grava a resposta na primeira saída do contrato. Se o agente gravou o arquivo durante a
/// execução, vale o dele. Se o arquivo já existia, só é trocado quando ainda é o que o próprio
/// zylos gravou da última vez (sha256 em `.zylos/saidas.sha256`); editado à mão, fica.
fn gravar_saida(
    etapa: &Etapa,
    antes: Option<SystemTime>,
    resposta: &str,
) -> Result<Gravacao, String> {
    let Some(saida) = caminho_da_saida(etapa) else {
        return Ok(Gravacao::Nada);
    };
    let (caminho, rel) = saida?;
    if modificado_em(&caminho) != antes {
        return Ok(Gravacao::Nada);
    }
    if antes.is_some() {
        // Existe: sem conseguir ler, ou com conteúdo diferente do que o zylos gravou, fica.
        let atual = std::fs::read(&caminho).ok().map(|b| sha256_hex(&b));
        let gravado_pelo_zylos = hashes_das_saidas(&etapa.pasta).get(&rel).cloned();
        if atual.is_none() || atual != gravado_pelo_zylos {
            return Ok(Gravacao::Mantida(rel));
        }
    }
    let falha = |e: std::io::Error| format!("não consegui gravar {rel}: {e}");
    if let Some(pai) = caminho.parent() {
        std::fs::create_dir_all(pai).map_err(falha)?;
    }
    std::fs::write(&caminho, resposta).map_err(falha)?;
    anotar_hash(&etapa.pasta, &rel, sha256_hex(resposta.as_bytes())).map_err(falha)?;
    Ok(Gravacao::Gravou(rel))
}

#[allow(
    clippy::too_many_arguments,
    reason = "rodar_no recebe nó, carga, dependências e saídas do DAG"
)]
async fn rodar_no(
    state: Option<&AppState>,
    motor: Option<&ExecucoesState>,
    node: &DagNode,
    payload: Value,
    deps: Value,
    saidas: &HashMap<String, Value>,
    humanos: &[Value],
    ctx: &Contexto,
    de_fora: &HashSet<String>,
) -> Result<Value, (String, Value)> {
    let rotulo = ctx.rotulo.as_deref().unwrap_or("dag");
    let sem_motor = || {
        (
            "o motor de agente não está ligado neste gateway".to_string(),
            Value::Null,
        )
    };
    let simples = |r: Result<Value, String>| r.map_err(|e| (e, Value::Null));
    let legado = || {
        (
            format!(
                "subsistema {} só existe em /api/v1/orchestrate",
                node.subsystem
            ),
            Value::Null,
        )
    };
    match node.subsystem.as_str() {
        // F16: no tenant e no dono de quem pediu o fluxo (a orquestração direta é da
        // instalação e roda no local).
        "agente" => {
            let local = crate::identidade::Identidade::local();
            let mut payload = payload;
            if let Some(p) = payload.as_object_mut().filter(|_| ctx.sozinho) {
                p.insert("sozinho".into(), json!(true));
            }
            rodar_agente(
                motor.ok_or_else(sem_motor)?,
                ctx.quem.as_ref().unwrap_or(&local),
                &node.action,
                &payload,
                ctx.profundidade_evento,
            )
            .await
        }
        // F21: ações do SOAR (`soar.avisar`, `soar.revogar_segredo`, `soar.abrir_issue`).
        "ferramenta" if crate::soar_api::e_acao(&node.action) => {
            let local = crate::identidade::Identidade::local();
            simples(
                crate::soar_api::rodar_acao(
                    motor.ok_or_else(sem_motor)?,
                    ctx.quem.as_ref().unwrap_or(&local),
                    &node.action,
                    &payload,
                    saidas,
                    humanos,
                )
                .await,
            )
        }
        "ferramenta" => simples(
            rodar_ferramenta(
                motor.ok_or_else(sem_motor)?,
                ctx.quem
                    .as_ref()
                    .map_or(zylos_agente::TENANT_LOCAL, |q| q.tenant.as_str()),
                &node.action,
                payload,
                rotulo,
            )
            .await,
        ),
        "condicao" => simples(match payload.get("expressao").and_then(Value::as_str) {
            Some(e) => avaliar_expressao(e, saidas),
            None => avaliar_condicao(&payload),
        }),
        // Entrada em texto (um chat, o playground): vale para todo bloco de entrada.
        "entrada" if ctx.entradas.is_string() => Ok(ctx.entradas.clone()),
        "entrada" => Ok(ctx
            .entradas
            .get(&node.id)
            .or_else(|| payload.get("padrao"))
            .cloned()
            .unwrap_or_else(|| ctx.entradas.clone())),
        "saida" => Ok(payload.get("valor").cloned().unwrap_or(deps)),
        "juntar" => Ok(match payload.get("modelo") {
            Some(Value::String(t)) => json!({"texto": t, "partes": deps}),
            _ => deps,
        }),
        // F45.3: lê a checagem da etapa; `fail` para o fluxo aqui, com o motivo.
        "portao" => simples(rodar_portao(&payload, &deps)),
        "laco" => rodar_laco(state, motor, node, &payload, saidas, ctx, de_fora).await,
        // F60.11: encaixe vazio só repassa o que chegou; chamar roda outro fluxo.
        "encaixe" => Ok(deps),
        "chamar" => {
            let motor = motor.ok_or_else(sem_motor)?;
            let mut ctx_chamada = ctx.clone();
            ctx_chamada.entradas_de_fora =
                ctx.entradas_de_fora || fluxo_de_fora::cita(&node.payload, de_fora);
            crate::fluxos_api::chamar(motor, &payload, &ctx_chamada).await
        }
        // Só nos testes: mede o tempo de ramos independentes (71.38).
        #[cfg(test)]
        "espera" => {
            let ms = payload["ms"].as_u64().unwrap_or(0);
            tokio::time::sleep(Duration::from_millis(ms)).await;
            Ok(Value::Null)
        }
        "humano" => simples(
            rodar_humano(
                motor.ok_or_else(sem_motor)?,
                rotulo,
                &payload,
                ctx.quem.as_ref(),
            )
            .await,
        ),
        "memory" => simples(dispatch_memory(&node.action, &payload).await),
        "skills" => {
            simples(dispatch_skills(&node.action, &payload, state.ok_or_else(legado)?).await)
        }
        "verification" => simples(dispatch_verification(&node.action, &payload).await),
        "soar" => {
            simples(dispatch_soar(&node.action, &payload, motor.ok_or_else(sem_motor)?).await)
        }
        "live-comm" => simples(dispatch_live_comm(&node.action, state.ok_or_else(legado)?).await),
        other => simples(Err(format!("unknown subsystem: {other}"))),
    }
}

/// Roda um fluxo só com o motor de agente (nós `agente`, `ferramenta`, `condicao`
/// e os subsistemas que não dependem do estado do gateway). Base do editor de fluxos.
pub async fn executar_fluxo(
    motor: &ExecucoesState,
    nodes: &[DagNode],
    rollback_on_failure: bool,
) -> Result<OrchestrateResponse, Vec<EtapaFora>> {
    executar_fluxo_com(motor, nodes, rollback_on_failure, &Contexto::default()).await
}

/// Como [`executar_fluxo`], com entradas, avisos por nó e cancelamento.
pub async fn executar_fluxo_com(
    motor: &ExecucoesState,
    nodes: &[DagNode],
    rollback_on_failure: bool,
    ctx: &Contexto,
) -> Result<OrchestrateResponse, Vec<EtapaFora>> {
    let diag = diagnosticar(nodes);
    if !diag.fora.is_empty() {
        return Err(diag
            .fora
            .iter()
            .map(|(i, m)| EtapaFora {
                node_id: nodes[*i].id.clone(),
                motivo: m.clone(),
            })
            .collect());
    }
    Ok(executar(
        None,
        Some(motor),
        nodes,
        &diag.ordem,
        &[],
        rollback_on_failure,
        ctx,
        false,
    )
    .await)
}

/// Saídas que um pedido com `reuse` pode reaproveitar, separadas por tenant (F71.38).
static SAIDAS: std::sync::LazyLock<Saidas> = std::sync::LazyLock::new(Saidas::default);

/// Se a saída do nó pode ser reaproveitada: só o que não muda nada fora do fluxo. Ferramenta,
/// só as de leitura ou de rede; ação do SOAR, nunca.
fn no_reusavel(motor: Option<&ExecucoesState>, n: &DagNode) -> bool {
    if n.subsystem != "ferramenta" {
        return reusavel(&n.subsystem);
    }
    if crate::soar_api::e_acao(&n.action) {
        return false;
    }
    let Some(registro) = motor.and_then(|m| m.ferramentas.read().ok()) else {
        return false;
    };
    registro.perfil(&n.action).is_some_and(|p| {
        use zylos_ferramentas::Efeito;
        matches!(p.efeito, Efeito::Leitura | Efeito::Rede)
    })
}

/// O retrato do bot que roda o nó `agente`; os outros nós não têm executor próprio.
async fn executor_do_no(
    motor: Option<&ExecucoesState>,
    tenant: &str,
    n: &DagNode,
) -> Result<Option<String>, String> {
    match motor {
        Some(m) if n.subsystem == "agente" => {
            crate::execucoes_api::retrato_do_bot(m, tenant, &n.action)
                .await
                .map(Some)
        }
        _ => Ok(None),
    }
}

/// Um nó pronto para rodar na onda.
struct Preparado {
    indice: usize,
    /// Pedido já preenchido, artefatos de quem veio antes e a saída deste nó.
    estado: EstadoNo,
    humanos: Vec<Value>,
    /// A identidade, quando a saída pode ser reaproveitada.
    chave: Option<Identidade>,
}

#[allow(
    clippy::too_many_arguments,
    reason = "o motor recebe o contexto inteiro da execução"
)]
async fn executar(
    state: Option<&AppState>,
    motor: Option<&ExecucoesState>,
    nodes: &[DagNode],
    ordem: &[usize],
    fora: &[(usize, String)],
    rollback_on_failure: bool,
    ctx: &Contexto,
    reuse: bool,
) -> OrchestrateResponse {
    let mut ctx = ctx.clone();
    if ctx.rotulo.is_none() {
        ctx.rotulo = Some(
            nodes
                .first()
                .map(|n| n.id.clone())
                .unwrap_or_else(|| "dag".into()),
        );
    }
    let ctx = &ctx;
    // Por índice do nó; no fim saem na ordem de execução, mesmo com ondas paralelas.
    let mut por_no: Vec<Option<NodeResult>> = vec![None; nodes.len()];
    let mut fim: HashMap<String, Fim> = HashMap::new();
    let mut saidas: HashMap<String, Value> = HashMap::new();
    if !ctx.entradas.is_null() {
        saidas.insert("entrada".into(), ctx.entradas.clone());
    }
    let mut condicao: HashMap<String, bool> = HashMap::new();
    let mut de_fora: HashSet<String> = HashSet::new();
    if ctx.entradas_de_fora {
        de_fora.insert("entrada".into());
    }
    let mut pendentes: Vec<usize> = ordem.to_vec();
    let mut any_failed = false;
    let mut identidades: HashMap<String, Identidade> = HashMap::new();
    let tenant = ctx
        .quem
        .as_ref()
        .map_or(zylos_agente::TENANT_LOCAL, |q| q.tenant.as_str());
    let resultado = |node: &DagNode, success, output, error, ms, skipped| NodeResult {
        node_id: node.id.clone(),
        subsystem: node.subsystem.clone(),
        success,
        output,
        error,
        duration_ms: ms,
        skipped,
        reused: false,
    };

    while !pendentes.is_empty() {
        if ctx.cancelar.as_ref().is_some_and(|c| c.is_cancelled()) {
            for &i in &pendentes {
                por_no[i] = Some(resultado(
                    &nodes[i],
                    false,
                    Value::Null,
                    Some("cancelado".into()),
                    0,
                    false,
                ));
            }
            any_failed = true;
            break;
        }
        // A onda: todo nó cujas dependências já terminaram (de qualquer jeito).
        let (onda, resto): (Vec<usize>, Vec<usize>) = pendentes
            .iter()
            .partition(|&&i| nodes[i].depends_on.iter().all(|d| fim.contains_key(d)));
        pendentes = resto;
        if onda.is_empty() {
            for &i in &pendentes {
                let n = &nodes[i];
                por_no[i] = Some(resultado(
                    n,
                    false,
                    Value::Null,
                    Some(format!("unmet dependencies: {:?}", n.depends_on)),
                    0,
                    false,
                ));
            }
            any_failed = true;
            break;
        }
        let mut rodar: Vec<usize> = Vec::new();
        for i in onda {
            let n = &nodes[i];
            if n.depends_on.iter().any(|d| fim[d] == Fim::Falhou) {
                por_no[i] = Some(resultado(
                    n,
                    false,
                    Value::Null,
                    Some(format!("unmet dependencies: {:?}", n.depends_on)),
                    0,
                    false,
                ));
                fim.insert(n.id.clone(), Fim::Falhou);
                ctx.avisar(json!({"no": n.id, "estado": "falhou", "erro": "dependência falhou"}));
                any_failed = true;
                continue;
            }
            let ramo = n.ramo.unwrap_or(true);
            let pulado = n.depends_on.iter().any(|d| fim[d] == Fim::Pulado)
                || n.depends_on
                    .iter()
                    .filter_map(|d| condicao.get(d))
                    .any(|&c| c != ramo);
            if pulado {
                por_no[i] = Some(resultado(n, false, Value::Null, None, 0, true));
                fim.insert(n.id.clone(), Fim::Pulado);
                ctx.avisar(json!({"no": n.id, "estado": "pulado"}));
                continue;
            }
            rodar.push(i);
        }
        let saidas_agora = &saidas;
        let de_fora_agora = &de_fora;
        let mut preparados = Vec::with_capacity(rodar.len());
        for (k, &i) in rodar.iter().enumerate() {
            let n = &nodes[i];
            // No laço, `fazer` é preenchido item a item (com `{{item}}`).
            let payload = if n.subsystem == "laco" {
                let mut p = n.payload.clone();
                if let Some(l) = n.payload.get("lista") {
                    p["lista"] = preencher(l, saidas_agora);
                }
                p
            } else if n.subsystem == "agente" {
                fluxo_de_fora::preencher_agente(&n.payload, saidas_agora, de_fora_agora)
            } else {
                preencher(&n.payload, saidas_agora)
            };
            // F21: quem escreve o fluxo não escolhe isto; o motor marca o `humano` que
            // guarda uma revogação no cofre.
            let payload = if n.subsystem == "humano" {
                let mut p = payload;
                if !p.is_object() {
                    p = json!({});
                }
                p[EXIGE_PAPEL_AMPLO] = json!(guarda_acao_do_dono(nodes, &n.id));
                p
            } else {
                payload
            };
            let deps: serde_json::Map<String, Value> = n
                .depends_on
                .iter()
                .filter_map(|d| saidas_agora.get(d).map(|v| (d.clone(), v.clone())))
                .collect();
            // F21: saídas dos blocos `humano` que são ancestrais deste (só elas valem como
            // aprovação para as ações do SOAR; entradas e outros blocos não contam).
            let humanos = if n.subsystem == "ferramenta" && crate::soar_api::e_acao(&n.action) {
                humanos_ancestrais(nodes, &n.id)
                    .into_iter()
                    .filter_map(|id| saidas_agora.get(&id).cloned())
                    .collect()
            } else {
                Vec::new()
            };
            if let Some(sem) = &ctx.passo_a_passo {
                // Um nó por vez: mostra a entrada e espera o "continuar" (ou o cancelamento).
                ctx.avisar(json!({"no": n.id, "estado": "esperando", "entrada": payload}));
                let cancelado = tokio::select! {
                    l = sem.acquire() => { if let Ok(l) = l { l.forget(); } false }
                    _ = async {
                        match &ctx.cancelar {
                            Some(c) => c.cancelled().await,
                            None => std::future::pending().await,
                        }
                    } => true,
                };
                if cancelado {
                    // Os que não começaram voltam à fila; o laço os marca como cancelados.
                    pendentes.extend_from_slice(&rodar[k..]);
                    break;
                }
            }
            ctx.avisar(json!({"no": n.id, "estado": "rodando", "entrada": payload}));
            let estado = EstadoNo::novo(payload, deps);
            let chave = if reuse && no_reusavel(motor, n) {
                let pais: Vec<(&str, &Identidade)> = n
                    .depends_on
                    .iter()
                    .filter_map(|d| identidades.get(d).map(|k| (d.as_str(), k)))
                    .collect();
                // Sem o retrato do bot não dá para saber se ele mudou: não reaproveita.
                executor_do_no(motor, tenant, n)
                    .await
                    .ok()
                    .map(|e| estado.identidade(n, e.as_deref(), &pais))
            } else {
                None
            };
            preparados.push(Preparado {
                indice: i,
                estado,
                humanos,
                chave,
            });
        }
        let feitos =
            futures_util::future::join_all(preparados.into_iter().map(|mut p| async move {
                let n = &nodes[p.indice];
                let guardada = p.chave.as_ref().and_then(|k| SAIDAS.pegar(tenant, k));
                if let Some(saida) = guardada {
                    p.estado.gravar_local(saida);
                    return (p, Ok(()), 0, true);
                }
                let t = std::time::Instant::now();
                let (payload, deps) = (p.estado.contexto().clone(), p.estado.upstream().clone());
                let deps = Value::Object(deps);
                let r = tokio::select! {
                    r = rodar_no(state, motor, n, payload, deps, saidas_agora, &p.humanos, ctx, de_fora_agora) => r,
                    _ = async {
                        match &ctx.cancelar {
                            Some(c) => c.cancelled().await,
                            None => std::future::pending().await,
                        }
                    } => Err(("cancelado".to_string(), Value::Null)),
                };
                let r = match r {
                    Ok(saida) => {
                        if let Some(k) = &p.chave {
                            SAIDAS.guardar(tenant, k, &saida);
                        }
                        p.estado.gravar_local(saida);
                        Ok(())
                    }
                    Err((erro, saida)) => {
                        p.estado.gravar_local(saida);
                        Err(erro)
                    }
                };
                (p, r, t.elapsed().as_millis() as u64, false)
            }))
            .await;
        let mut parar = false;
        for (p, r, ms, reusada) in feitos {
            let i = p.indice;
            let n = &nodes[i];
            if let Some(k) = p.chave {
                identidades.insert(n.id.clone(), k);
            }
            let output = p.estado.local();
            match r {
                Ok(()) => {
                    if fluxo_de_fora::saida_de_fora(motor, n, &de_fora) {
                        de_fora.insert(n.id.clone());
                    }
                    if n.subsystem == "condicao" {
                        let c = output
                            .get("resultado")
                            .and_then(Value::as_bool)
                            .unwrap_or(false);
                        condicao.insert(n.id.clone(), c);
                    }
                    ctx.avisar(json!({"no": n.id, "estado": "ok", "ms": ms, "saida": output}));
                    saidas.insert(n.id.clone(), output.clone());
                    fim.insert(n.id.clone(), Fim::Ok);
                    por_no[i] = Some(NodeResult {
                        reused: reusada,
                        ..resultado(n, true, output, None, ms, false)
                    });
                }
                Err(err) => {
                    ctx.avisar(json!({"no": n.id, "estado": "falhou", "ms": ms, "erro": err}));
                    any_failed = true;
                    parar |= rollback_on_failure;
                    fim.insert(n.id.clone(), Fim::Falhou);
                    por_no[i] = Some(resultado(n, false, output, Some(err), ms, false));
                }
            }
        }
        if parar {
            break;
        }
    }

    let mut results: Vec<NodeResult> = ordem.iter().filter_map(|&i| por_no[i].take()).collect();
    // Etapas de fora entram como falha, mas não contam para `rolled_back`: elas
    // não rodaram, e a parte válida já executada não foi desfeita.
    for (i, motivo) in fora {
        results.push(resultado(
            &nodes[*i],
            false,
            Value::Null,
            Some(format!("não executado: {motivo}")),
            0,
            false,
        ));
    }

    let succeeded = results.iter().filter(|r| r.success).count();
    let skipped = results.iter().filter(|r| r.skipped).count();
    let failed = results.len() - succeeded - skipped;

    OrchestrateResponse {
        dag_label: String::new(), // filled by handler
        total_nodes: nodes.len(),
        succeeded,
        failed,
        skipped,
        rolled_back: rollback_on_failure && any_failed,
        results,
    }
}

// ---------------------------------------------------------------------------
// Handler
// ---------------------------------------------------------------------------

/// POST /api/v1/orchestrate — Execute a cross-subsystem DAG.
async fn post_orchestrate(
    State(state): State<AppState>,
    _quem: IdentidadeAdmin,
    motor: Option<Extension<ExecucoesState>>,
    Json(request): Json<OrchestrateRequest>,
) -> axum::response::Response {
    info!(label = %request.label, nodes = request.nodes.len(), "Orchestration DAG received");

    let diag = diagnosticar(&request.nodes);
    if !diag.fora.is_empty() && !request.allow_partial {
        // Nada roda: devolve o que ficaria fora e o que poderia rodar, para quem
        // pediu decidir se reenvia com allow_partial.
        let executaveis: Vec<&str> = diag
            .ordem
            .iter()
            .map(|&i| request.nodes[i].id.as_str())
            .collect();
        let fora: Vec<EtapaFora> = diag
            .fora
            .iter()
            .map(|(i, m)| EtapaFora {
                node_id: request.nodes[*i].id.clone(),
                motivo: m.clone(),
            })
            .collect();
        let body = serde_json::json!({
            "type": "https://zylos.dev/errors/dag-com-etapas-invalidas",
            "title": "DAG com etapas que não podem rodar",
            "status": 422,
            "detail": format!(
                "{} etapa(s) não podem rodar; nada foi executado. Para executar só a parte válida, reenvie com \"allow_partial\": true.",
                fora.len()
            ),
            "instance": "/api/v1/orchestrate",
            "executaveis": executaveis,
            "fora": fora,
        });
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            [(axum::http::header::CONTENT_TYPE, "application/problem+json")],
            Json(body),
        )
            .into_response();
    }

    let motor = motor.as_ref().map(|Extension(m)| m);
    let mut response = if diag.fora.is_empty() {
        execute_dag_com_reuso(
            &state,
            motor,
            &request.nodes,
            request.rollback_on_failure,
            request.reuse,
        )
        .await
    } else {
        execute_dag_parcial(
            &state,
            motor,
            &request.nodes,
            &diag,
            request.rollback_on_failure,
            request.reuse,
        )
        .await
    };
    response.dag_label = request.label;

    if response.failed > 0 {
        error!(
            failed = response.failed,
            "Orchestration completed with failures"
        );
    }
    (StatusCode::OK, Json(response)).into_response()
}

/// Build the orchestration router.
pub fn create_orchestrate_router() -> Router<AppState> {
    Router::new().route("/orchestrate", post(post_orchestrate))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no(id: &str, deps: &[&str]) -> DagNode {
        DagNode {
            id: id.into(),
            subsystem: "live-comm".into(),
            action: "cockpit_status".into(),
            payload: serde_json::Value::Null,
            depends_on: deps.iter().map(|d| d.to_string()).collect(),
            ramo: None,
        }
    }

    /// Um nó de verificação, que só calcula: `voto` entra no pedido e muda a identidade.
    fn no_que_calcula(id: &str, deps: &[&str], voto: &str) -> DagNode {
        DagNode {
            id: id.into(),
            subsystem: "memory".into(),
            action: "contradiction_detect".into(),
            payload: json!({"nodes": [], "voto": voto}),
            depends_on: deps.iter().map(|d| d.to_string()).collect(),
            ramo: None,
        }
    }

    fn busca_analise_sintese(busca: &str, sintese: &str) -> Vec<DagNode> {
        vec![
            no_que_calcula("busca", &[], busca),
            no_que_calcula("analise", &["busca"], "a"),
            no_que_calcula("sintese", &["analise"], sintese),
        ]
    }

    /// Os nós que rodaram de verdade, na ordem.
    async fn quem_rodou(nodes: &[DagNode], tenant: &str, reuse: bool) -> Vec<String> {
        let ctx = Contexto {
            quem: Some(crate::identidade::Identidade {
                tenant: tenant.into(),
                ..crate::identidade::Identidade::local()
            }),
            ..Default::default()
        };
        let ordem = ordem_de_execucao(nodes).unwrap();
        let r = executar(None, None, nodes, &ordem, &[], false, &ctx, reuse).await;
        assert_eq!((r.succeeded, r.failed), (nodes.len(), 0), "{:?}", r.results);
        r.results
            .into_iter()
            .filter(|n| !n.reused)
            .map(|n| n.node_id)
            .collect()
    }

    #[tokio::test]
    async fn mudar_so_a_sintese_nao_refaz_busca_nem_analise() {
        let base = busca_analise_sintese("b", "s1");
        let todos = ["busca", "analise", "sintese"];
        assert_eq!(quem_rodou(&base, "f71-a", true).await, todos);
        assert!(quem_rodou(&base, "f71-a", true).await.is_empty());
        let nova_sintese = busca_analise_sintese("b", "s2");
        assert_eq!(quem_rodou(&nova_sintese, "f71-a", true).await, ["sintese"]);
        // Mudou a raiz: todos os descendentes rodam de novo, mesmo com a mesma saída dela.
        let nova_busca = busca_analise_sintese("b2", "s2");
        assert_eq!(quem_rodou(&nova_busca, "f71-a", true).await, todos);
        // Sem `reuse`, e em outro tenant, nada se aproveita.
        assert_eq!(quem_rodou(&base, "f71-a", false).await, todos);
        assert_eq!(quem_rodou(&base, "f71-b", true).await, todos);
    }

    /// O que veio de fora chega ao bot cercado, direto, depois de um `juntar` e depois de um
    /// laço; o que a pessoa digitou ao rodar o fluxo continua sendo o pedido dela.
    #[tokio::test]
    async fn texto_de_fora_chega_ao_bot_cercado() {
        let no = |id: &str, subsystem: &str, deps: &[&str], payload: Value| DagNode {
            id: id.into(),
            subsystem: subsystem.into(),
            action: "vigia".into(),
            payload,
            depends_on: deps.iter().map(|d| d.to_string()).collect(),
            ramo: None,
        };
        let nodes = [
            no(
                "junta",
                "juntar",
                &[],
                json!({"modelo": "Assunto: {{entrada.titulo}}"}),
            ),
            no(
                "cada",
                "laco",
                &[],
                json!({"lista": "{{entrada.itens}}", "fazer": {
                "subsystem": "juntar", "payload": {"modelo": "{{item}}"}}}),
            ),
            no(
                "direto",
                "agente",
                &[],
                json!({"tarefa": "Resuma: {{entrada.titulo}}"}),
            ),
            no(
                "depois",
                "agente",
                &["junta"],
                json!({"tarefa": "Resuma: {{junta.texto}}"}),
            ),
            no(
                "do_laco",
                "agente",
                &["cada"],
                json!({"tarefa": "Resuma: {{cada}}"}),
            ),
        ];
        let ordem = ordem_de_execucao(&nodes).unwrap();
        for de_fora in [true, false] {
            let pedidos: Arc<std::sync::Mutex<Vec<Value>>> = Default::default();
            let guarda = pedidos.clone();
            let ctx = Contexto {
                entradas: json!({"titulo": "Reunião", "itens": ["a"]}),
                entradas_de_fora: de_fora,
                // Sem motor o bot não roda: o que importa é o pedido montado para ele.
                avisar: Some(Arc::new(move |v: Value| {
                    if v["estado"] == "rodando" {
                        guarda.lock().unwrap().push(v);
                    }
                })),
                ..Default::default()
            };
            executar(None, None, &nodes, &ordem, &[], false, &ctx, false).await;
            let pedidos = pedidos.lock().unwrap();
            for id in ["direto", "depois", "do_laco"] {
                let e = &pedidos.iter().find(|p| p["no"] == id).unwrap()["entrada"];
                let tarefa = e["tarefa"].as_str().unwrap();
                assert_eq!(
                    tarefa.starts_with("Resuma: \n<conteudo_externo_"),
                    de_fora,
                    "{id}: {tarefa}"
                );
                assert_eq!(e["texto_de_fora"] == true, de_fora, "{id}");
            }
        }
    }

    #[test]
    fn o_que_mexe_fora_do_fluxo_nunca_e_reaproveitado() {
        let no = |subsystem: &str, action: &str| DagNode {
            subsystem: subsystem.into(),
            action: action.into(),
            ..no_que_calcula("n", &[], "v")
        };
        assert!(no_reusavel(None, &no("agente", "pesquisador")));
        for (s, a) in [
            ("ferramenta", "soar.avisar"),
            ("ferramenta", "email.enviar"),
            ("humano", "perguntar"),
            ("condicao", ""),
            ("soar", "x"),
            ("live-comm", "x"),
            ("skills", "list"),
        ] {
            assert!(!no_reusavel(None, &no(s, a)), "{s} {a}");
        }
    }

    fn fora_ids(nodes: &[DagNode]) -> Vec<String> {
        diagnosticar(nodes)
            .fora
            .iter()
            .map(|(i, _)| nodes[*i].id.clone())
            .collect()
    }

    #[test]
    fn diagnostico_separa_valido_de_invalido() {
        let nodes = [
            no("b", &["a"]),
            no("a", &[]),
            no("x", &["nada"]),
            no("y", &["x"]),
        ];
        let d = diagnosticar(&nodes);
        assert_eq!(d.ordem, vec![1, 0]);
        assert_eq!(fora_ids(&nodes), ["x", "y"]);
        assert!(d.fora[0].1.contains("inexistente: nada"));
        assert!(d.fora[1].1.contains("não vai rodar"));
    }

    #[test]
    fn diagnostico_tira_todas_as_copias_de_id_repetido_e_quem_depende_delas() {
        let nodes = [no("d", &[]), no("d", &[]), no("e", &["d"]), no("ok", &[])];
        let d = diagnosticar(&nodes);
        assert_eq!(d.ordem, vec![3]);
        assert_eq!(fora_ids(&nodes), ["d", "d", "e"]);
        assert!(d.fora[0].1.contains("id repetido"));
        assert!(
            d.fora[2].1.contains("depende de id repetido: d"),
            "{}",
            d.fora[2].1
        );
    }

    #[test]
    fn diagnostico_de_dag_valido_nao_deixa_nada_fora() {
        let nodes = [no("b", &["a"]), no("c", &["b"]), no("a", &[])];
        let d = diagnosticar(&nodes);
        assert!(d.fora.is_empty());
        assert_eq!(d.ordem, vec![2, 0, 1]);
    }

    #[test]
    fn ordena_pedido_fora_de_ordem() {
        let nodes = [no("b", &["a"]), no("c", &["b"]), no("a", &[])];
        assert_eq!(ordem_de_execucao(&nodes), Some(vec![2, 0, 1]));
    }

    #[test]
    fn pedido_em_ordem_fica_igual() {
        let nodes = [no("a", &[]), no("b", &["a"]), no("c", &[])];
        assert_eq!(ordem_de_execucao(&nodes), Some(vec![0, 1, 2]));
    }

    #[test]
    fn dag_que_nao_da_para_ordenar_devolve_none() {
        assert_eq!(ordem_de_execucao(&[no("a", &["a"])]), None, "auto-ciclo");
        assert_eq!(
            ordem_de_execucao(&[no("a", &["b"]), no("b", &["a"])]),
            None,
            "ciclo"
        );
        assert_eq!(ordem_de_execucao(&[no("a", &["x"])]), None, "inexistente");
        assert_eq!(
            ordem_de_execucao(&[no("a", &[]), no("a", &[])]),
            None,
            "id repetido"
        );
    }

    #[test]
    fn preenche_marcadores_com_saidas_anteriores() {
        let mut saidas = HashMap::new();
        saidas.insert(
            "a".to_string(),
            json!({"texto": "42", "lista": [1, {"x": true}]}),
        );
        let v = preencher(
            &json!({"inteiro": "{{a.lista}}", "meio": "valor {{a.texto}}!", "fundo": "{{a.lista.1.x}}", "nada": "<{{b.c}}>"}),
            &saidas,
        );
        assert_eq!(v["inteiro"], json!([1, {"x": true}]));
        assert_eq!(v["meio"], "valor 42!");
        assert_eq!(v["fundo"], true);
        assert_eq!(v["nada"], "<>");
    }

    #[test]
    fn condicoes() {
        let r = |p: Value| avaliar_condicao(&p).unwrap()["resultado"].clone();
        assert_eq!(
            r(json!({"valor": "Sim, aprovado", "contem": "aprovado"})),
            true
        );
        assert_eq!(r(json!({"valor": ["a", "b"], "contem": "B"})), true);
        assert_eq!(r(json!({"valor": "10", "maior": 9})), true);
        assert_eq!(r(json!({"valor": 3, "menor": 2})), false);
        assert_eq!(r(json!({"valor": 1, "igual": "1"})), true);
        assert_eq!(r(json!({"valor": "x", "diferente": "x"})), false);
        assert_eq!(r(json!({"valor": null, "existe": true})), false);
        assert_eq!(r(json!({"valor": ""})), false);
        assert!(avaliar_condicao(&json!({"valor": "abc", "maior": 1})).is_err());
    }

    async fn deliberar(verdicts: Value) -> Result<Value, String> {
        dispatch_verification("panel_deliberate", &json!({ "verdicts": verdicts })).await
    }

    /// Veredito sem `ground` não pode virar "confirmed" por omissão.
    #[tokio::test]
    async fn painel_recusa_veredito_sem_ground() {
        assert!(deliberar(json!([{}])).await.is_err());
        assert!(deliberar(json!([{}, {}])).await.is_err());
        let erro = deliberar(json!([{"ground": "talvez"}, {"ground": "confirmed"}]))
            .await
            .unwrap_err();
        assert!(erro.contains("talvez"), "{erro}");
        assert!(deliberar(json!([{"ground": 123}, {"ground": "confirmed"}]))
            .await
            .is_err());
    }

    /// Sem vereditos não há deliberação, e o mesmo juiz não vota duas vezes.
    #[tokio::test]
    async fn painel_recusa_lista_vazia_e_juiz_repetido() {
        assert!(deliberar(json!([])).await.is_err());
        assert!(dispatch_verification("panel_deliberate", &json!({}))
            .await
            .is_err());
        let erro = deliberar(json!([
            {"judge_id": "j1", "ground": "confirmed"},
            {"judge_id": "j1", "ground": "confirmed"}
        ]))
        .await
        .unwrap_err();
        assert!(erro.contains("já votou"), "{erro}");
    }

    /// F24.2a: quem gerou o trabalho não vota nele, e aprovação sem vestígio é falso
    /// sucesso (veta quando o pedido exige vestígios).
    #[tokio::test]
    async fn painel_tira_auto_julgamento_e_acusa_falso_sucesso() {
        // j1 julga o próprio trabalho: sai, e sobra um voto só, que não basta.
        let r = deliberar(json!([
            {"judge_id": "j1", "gerador_id": "j1", "ground": "confirmed"},
            {"judge_id": "j2", "gerador_id": "j1", "ground": "confirmed"}
        ]))
        .await
        .unwrap();
        assert_eq!(r["filtrados_auto_julgamento"], 1, "{r}");
        assert_eq!(r["valid_count"], 1, "{r}");
        assert_eq!(r["agreed"], false, "{r}");

        let erro = deliberar(json!([
            {"judge_id": "j1", "gerador_id": "j1", "ground": "confirmed"}
        ]))
        .await
        .unwrap_err();
        assert!(erro.contains("próprio trabalho"), "{erro}");

        // Sem vestígios: avisa; com `exigir_vestigios`, veta.
        let sem = json!([
            {"ground": "confirmed", "modelo": "claude-opus-5-5"},
            {"ground": "observed", "modelo": "z-ai/glm-5.3"}
        ]);
        let r = deliberar(sem.clone()).await.unwrap();
        assert_eq!(r["falso_sucesso_detectado"], true, "{r}");
        assert_eq!(r["agreed"], true, "{r}");
        let r = dispatch_verification(
            "panel_deliberate",
            &json!({"verdicts": sem, "exigir_vestigios": true}),
        )
        .await
        .unwrap();
        assert_eq!(r["agreed"], false, "{r}");

        let com = json!([
            {"ground": "confirmed", "modelo": "claude-opus-5-5",
                "vestigios": ["teste passou: cargo test -p x"]},
            {"ground": "observed", "modelo": "z-ai/glm-5.3"}
        ]);
        let r = dispatch_verification(
            "panel_deliberate",
            &json!({"verdicts": com, "exigir_vestigios": true}),
        )
        .await
        .unwrap();
        assert_eq!(r["falso_sucesso_detectado"], false, "{r}");
        assert_eq!(r["agreed"], true, "{r}");
    }

    /// 63.5: juízes da mesma família (ou duas rotas do mesmo modelo) não são consenso.
    #[tokio::test]
    async fn painel_de_uma_familia_so_sobe_para_revisao_humana() {
        let r = deliberar(json!([
            {"judge_id": "a", "modelo": "claude-opus-5-5", "ground": "confirmed"},
            {"judge_id": "b", "modelo": "openrouter/anthropic/claude-sonnet-5-5", "ground": "confirmed"}
        ]))
        .await
        .unwrap();
        assert_eq!(r["agreed"], false, "{r}");
        assert_eq!(r["revisao_humana"], true, "{r}");

        let r = deliberar(json!([
            {"judge_id": "a", "modelo": "gpt-6-astra", "ground": "confirmed"},
            {"judge_id": "b", "modelo": "openrouter/openai/gpt-6-astra", "ground": "confirmed"},
            {"judge_id": "c", "modelo": "z-ai/glm-5.3", "ground": "confirmed"}
        ]))
        .await
        .unwrap();
        assert_eq!(r["votos_repetidos_do_mesmo_modelo"], 1, "{r}");
        assert_eq!(r["agreed"], true, "{r}");

        // Com freio, o voto da família do gerador sai e sobra uma família só.
        let r = dispatch_verification(
            "panel_deliberate",
            &json!({"freio": true, "verdicts": [
                {"judge_id": "a", "modelo": "claude-opus-5-5", "gerador_id": "claude-sonnet-5-5", "ground": "confirmed"},
                {"judge_id": "c", "modelo": "z-ai/glm-5.3", "gerador_id": "claude-sonnet-5-5", "ground": "confirmed"}
            ]}),
        )
        .await
        .unwrap();
        assert_eq!(r["filtrados_mesma_familia_do_gerador"], 1, "{r}");
        assert_eq!(r["agreed"], false, "{r}");
    }

    /// Refutação conta como voto inválido: duas refutações não aprovam, e uma
    /// refutação entre três juízes veta (antes `valid: true` era fixo).
    #[tokio::test]
    async fn painel_refutacao_veta() {
        let r = deliberar(json!([{"ground": "refuted"}, {"ground": "refuted"}]))
            .await
            .unwrap();
        assert_eq!(r["agreed"], false, "{r}");
        assert_eq!(r["valid_count"], 0, "{r}");

        let r = deliberar(json!([
            {"ground": "confirmed"}, {"ground": "confirmed"}, {"ground": "refuted"}
        ]))
        .await
        .unwrap();
        assert_eq!(r["agreed"], false, "{r}");
        assert_eq!(r["consensus_ground"], "Crido", "{r}");
    }

    #[tokio::test]
    async fn painel_indisponivel_nao_vota() {
        let r = deliberar(json!([
            {"ground": "confirmed", "modelo": "claude-opus-5-5"},
            {"ground": "observed", "modelo": "XiaomiMiMo/MiMo-V2.6-Pro"}
        ]))
        .await
        .unwrap();
        assert_eq!(r["agreed"], true, "{r}");
        assert_eq!(r["valid_count"], 2, "{r}");
        assert!(r.get("indisponiveis").is_none(), "{r}");
        let r = dispatch_verification(
            "panel_deliberate",
            &json!({
                "verdicts": [
                    {"ground": "confirmed", "modelo": "claude-opus-5-5"},
                    {"ground": "observed", "modelo": "XiaomiMiMo/MiMo-V2.6-Pro"}
                ],
                "indisponiveis": [{"judge_id": "juiz-3", "motivo": "saída ilegível"}]
            }),
        )
        .await
        .unwrap();
        assert_eq!(r["agreed"], true, "{r}");
        assert_eq!(r["valid_count"], 2, "{r}");
        assert_eq!(
            r["indisponiveis"],
            json!([{"juiz": "juiz-3", "motivo": "saída ilegível"}]),
            "{r}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn ramos_independentes_rodam_em_paralelo() {
        let no_espera = |id: &str, deps: &[&str]| DagNode {
            id: id.into(),
            subsystem: "espera".into(),
            action: "espera".into(),
            payload: json!({"ms": 100}),
            depends_on: deps.iter().map(|d| d.to_string()).collect(),
            ramo: None,
        };
        let paralelo = vec![
            no_espera("raiz", &[]),
            no_espera("a", &["raiz"]),
            no_espera("b", &["raiz"]),
            no_espera("c", &["raiz"]),
            no_espera("juncao", &["a", "b", "c"]),
        ];
        let sequencial = vec![
            no_espera("raiz", &[]),
            no_espera("a", &["raiz"]),
            no_espera("b", &["a"]),
            no_espera("c", &["b"]),
            no_espera("juncao", &["c"]),
        ];
        let ctx = Contexto::default();
        let inicio = tokio::time::Instant::now();
        let ordem = ordem_de_execucao(&paralelo).unwrap();
        let r = executar(None, None, &paralelo, &ordem, &[], false, &ctx, false).await;
        assert_eq!((r.succeeded, r.failed), (5, 0), "{:?}", r.results);
        let tempo_paralelo = inicio.elapsed();
        let inicio = tokio::time::Instant::now();
        let ordem = ordem_de_execucao(&sequencial).unwrap();
        let r = executar(None, None, &sequencial, &ordem, &[], false, &ctx, false).await;
        assert_eq!((r.succeeded, r.failed), (5, 0), "{:?}", r.results);
        let tempo_sequencial = inicio.elapsed();
        // Virtual: raiz, ramos juntos e junção (300 ms) contra cinco em fila (500 ms).
        assert!(
            tempo_paralelo < tempo_sequencial * 7 / 10,
            "paralelo {tempo_paralelo:?}, sequencial {tempo_sequencial:?}"
        );
    }

    #[tokio::test]
    async fn painel_dois_validos_aprovam() {
        let r = deliberar(json!([
            {"ground": "confirmed", "modelo": "claude-opus-5-5"},
            {"ground": "observed", "modelo": "XiaomiMiMo/MiMo-V2.6-Pro"}
        ]))
        .await
        .unwrap();
        assert_eq!(r["agreed"], true, "{r}");
        assert_eq!(r["valid_count"], 2, "{r}");
        // 63.5: sem dizer o modelo, os juízes não provam famílias diferentes.
        let r = deliberar(json!([{"ground": "confirmed"}, {"ground": "observed"}]))
            .await
            .unwrap();
        assert_eq!(r["agreed"], false, "{r}");
        assert_eq!(r["revisao_humana"], true, "{r}");
    }
}
