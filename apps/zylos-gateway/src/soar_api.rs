//! SOAR de ponta a ponta (F21): incidente → playbook (um fluxo com gatilho de incidente)
//! → execução persistida, com evidência assinada no livro.
//!
//! Decisão do 21.4 (seção 9, decisão 5 do plano): **um playbook SOAR é um fluxo** com
//! `incidente: {filtro}`. Não há um segundo motor: os blocos `agente` (com ferramentas e a
//! governança do F14), `humano` (a caixa única de aprovações do F15), `condicao` (com a
//! linguagem do 21.1) e `ferramenta` são os mesmos do editor de fluxos, e as ações próprias
//! do SOAR (`soar.avisar`, `soar.revogar_segredo`, `soar.abrir_issue`) entram como
//! ferramentas de um bloco `ferramenta` (veja [`rodar_acao`]).
//!
//! Rotas (`/api/v1`):
//! - `POST /soar/webhook/:origem[?tenant=]` — **sem login**: a autenticação é a assinatura
//!   HMAC-SHA256 do corpo com o segredo da origem (`X-Zylos-Assinatura: sha256=<hex>` ou o
//!   `X-Hub-Signature-256` do GitHub). `202 {incidente_id, execucoes, evidencia}`.
//! - `POST /soar/origens {origem}` — cria a origem e devolve o segredo (uma vez só; fica no
//!   cofre do tenant como `SOAR_ORIGEM_<ORIGEM>`). `GET /soar/origens`, `DELETE /soar/origens/:origem`.
//! - `POST /soar/events` — manda um incidente com login (teste pelo cockpit, Sentinel).
//! - `GET /soar/events[?limite=]`, `GET /soar/events/:id` — os incidentes do tenant.
//! - `GET /soar/playbooks` — os fluxos com gatilho de incidente.
//! - `GET /soar/execucoes[?limite=]` — as execuções disparadas por incidente.
//! - `GET /soar/modelos`, `POST /soar/modelos/:id/instalar` — os playbooks de exemplo de
//!   `playbooks/soar/`.
//!
//! Incidentes ficam em `ZYLOS_SOAR_DIR` (padrão `~/.zylos/soar`), `<tenant>/incidentes/<id>.json`.

use std::path::{Path as Caminho, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use hmac::{Hmac, Mac};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use sha2::Sha256;
use zylos_evidence_ledger::AppendRequest;

use crate::execucoes_api::ExecucoesState;
use crate::identidade::{pasta_do_tenant, Identidade};
use zylos_agente::TENANT_LOCAL;

/// Incidentes guardados por tenant (os mais velhos saem).
const MAX_INCIDENTES: usize = 500;
/// Tipo da evidência de um incidente recebido.
pub const EVIDENCIA_INCIDENTE: &str = "soar_incidente";
/// Tipo da evidência do fim de uma execução de playbook.
pub const EVIDENCIA_EXECUCAO: &str = "soar_execucao";
/// Tipo da evidência de uma ação do SOAR (avisar, revogar, abrir issue).
pub const EVIDENCIA_ACAO: &str = "soar_acao";

/// Os playbooks de exemplo (21.7), embutidos no binário.
pub const MODELOS: [(&str, &str); 5] = [
    (
        "soar-alerta-de-saude",
        include_str!("../../../playbooks/soar/alerta-de-saude.json"),
    ),
    (
        "soar-ci-falhou",
        include_str!("../../../playbooks/soar/ci-falhou.json"),
    ),
    (
        "soar-segredo-vazado",
        include_str!("../../../playbooks/soar/segredo-vazado.json"),
    ),
    (
        "soar-site-fora-do-ar",
        include_str!("../../../playbooks/soar/site-fora-do-ar.json"),
    ),
    (
        "soar-zylos-doente",
        include_str!("../../../playbooks/soar/zylos-doente.json"),
    ),
];

/// Onde os incidentes ficam.
pub struct Incidentes {
    raiz: PathBuf,
    gravando: Mutex<()>,
    /// Por tenant: `(quando, chave, id)` dos incidentes recentes (repetição e limite).
    recentes: Mutex<std::collections::HashMap<String, std::collections::VecDeque<Recente>>>,
}

type Recente = (std::time::Instant, String, String);

/// Mesmo incidente (origem, categoria, título, ativos e dados) dentro desta janela não abre outro
/// nem roda os playbooks de novo: protege de replay do webhook e de laço (um playbook cujo
/// agente é barrado de novo pelo egress).
pub const JANELA_REPETIDO: std::time::Duration = std::time::Duration::from_secs(600);
/// Incidentes novos por tenant por minuto; acima disso o gateway responde 429.
pub const MAX_POR_MINUTO: usize = 30;
/// Corpo máximo do webhook (o do GitHub em `workflow_run` fica bem abaixo).
pub const MAX_CORPO_WEBHOOK: usize = 256 * 1024;

/// O que fazer com um incidente que chegou.
pub enum Admissao {
    Novo,
    /// Igual a um recente: o id dele.
    Repetido(String),
    Limite,
}

impl Incidentes {
    pub fn novo(raiz: impl Into<PathBuf>) -> Self {
        Incidentes {
            raiz: raiz.into(),
            gravando: Mutex::new(()),
            recentes: Mutex::new(Default::default()),
        }
    }

    /// Confere repetição e limite e, se for novo, reserva a vaga.
    pub fn admitir(&self, tenant: &str, inc: &Value) -> Admissao {
        // Os dados entram (dois `workflow_run` de ramos diferentes são incidentes
        // diferentes), menos o que muda a cada repetição de um mesmo fato (o egress barrando
        // a mesma chave em outra execução do mesmo playbook).
        let mut dados = inc["dados"].clone();
        if let Some(o) = dados.as_object_mut() {
            for k in ["execucao_id", "passo", "recebido_em", "instante"] {
                o.remove(k);
            }
        }
        let chave = zylos_agente::governanca::hash_canonico(&json!([
            inc["origem"],
            inc["categoria"],
            inc["titulo"],
            inc["ativos"],
            dados
        ]));
        let agora = std::time::Instant::now();
        let mut m = self.recentes.lock().unwrap_or_else(|e| e.into_inner());
        // Esquece tenants sem nada recente (o mapa não cresce com tenants inventados).
        m.retain(|_, l| {
            while l
                .front()
                .is_some_and(|(t, _, _)| agora.duration_since(*t) > JANELA_REPETIDO)
            {
                l.pop_front();
            }
            !l.is_empty()
        });
        let l = m.entry(tenant.to_string()).or_default();
        if let Some((_, _, id)) = l.iter().rev().find(|(_, c, _)| *c == chave) {
            return Admissao::Repetido(id.clone());
        }
        let no_minuto = l
            .iter()
            .filter(|(t, _, _)| agora.duration_since(*t) < std::time::Duration::from_secs(60))
            .count();
        // As origens do gateway (egress, sentinela) não entram no limite: um monitor
        // barulhento não pode calar um segredo barrado. O laço delas já é cortado pela
        // repetição acima.
        let interna = inc["origem"].as_str().is_some_and(origem_reservada);
        if no_minuto >= MAX_POR_MINUTO && !interna {
            return Admissao::Limite;
        }
        l.push_back((
            agora,
            chave,
            inc["id"].as_str().unwrap_or_default().to_string(),
        ));
        Admissao::Novo
    }

    /// `ZYLOS_SOAR_DIR`, senão `~/.zylos/soar`.
    pub fn do_ambiente() -> Self {
        let raiz = crate::bots_api::ambiente("ZYLOS_SOAR_DIR")
            .filter(|v| !v.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| zylos_pensar::casa_zylos(&crate::bots_api::ambiente).join("soar"));
        Self::novo(raiz)
    }

    fn pasta(&self, tenant: &str) -> PathBuf {
        self.raiz.join(pasta_do_tenant(tenant)).join("incidentes")
    }

    fn arquivo(&self, tenant: &str, id: &str) -> Option<PathBuf> {
        id_valido(id).then(|| self.pasta(tenant).join(format!("{id}.json")))
    }

    pub fn gravar(&self, tenant: &str, inc: &Value) -> Result<(), String> {
        let id = inc["id"].as_str().unwrap_or_default();
        let a = self
            .arquivo(tenant, id)
            .ok_or_else(|| format!("id de incidente inválido: {id:?}"))?;
        let _g = self.gravando.lock().unwrap_or_else(|e| e.into_inner());
        gravar_json(&a, inc).map_err(|e| format!("{}: {e}", a.display()))?;
        self.podar(tenant);
        Ok(())
    }

    /// Muda um incidente guardado (sob a mesma trava das gravações).
    fn mudar(&self, tenant: &str, id: &str, f: impl FnOnce(&mut Value)) {
        let Some(a) = self.arquivo(tenant, id) else {
            return;
        };
        let _g = self.gravando.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(mut v) = ler_json(&a) {
            f(&mut v);
            let _ = gravar_json(&a, &v);
        }
    }

    pub fn ler(&self, tenant: &str, id: &str) -> Option<Value> {
        ler_json(&self.arquivo(tenant, id)?)
    }

    /// Do mais novo para o mais velho.
    pub fn listar(&self, tenant: &str, limite: usize) -> Vec<Value> {
        let mut nomes: Vec<PathBuf> = std::fs::read_dir(self.pasta(tenant))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect();
        nomes.sort();
        nomes.reverse();
        nomes
            .into_iter()
            .take(limite)
            .filter_map(|p| ler_json(&p))
            .collect()
    }

    /// Todos os incidentes, para quem precisa saber se a pasta não pôde ser lida.
    pub(crate) fn todos(&self, tenant: &str) -> Result<Vec<Value>, String> {
        match std::fs::read_dir(self.pasta(tenant)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(format!("não li a pasta dos incidentes: {e}"))
            }
            _ => Ok(self.listar(tenant, usize::MAX)),
        }
    }

    fn podar(&self, tenant: &str) {
        let mut v: Vec<PathBuf> = std::fs::read_dir(self.pasta(tenant))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .collect();
        if v.len() <= MAX_INCIDENTES {
            return;
        }
        v.sort();
        for x in &v[..v.len() - MAX_INCIDENTES] {
            let _ = std::fs::remove_file(x);
        }
    }
}

fn id_valido(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 80
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn ler_json(p: &Caminho) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(p).ok()?).ok()
}

fn gravar_json(p: &Caminho, v: &Value) -> std::io::Result<()> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = p.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(v).unwrap_or_default())?;
    std::fs::rename(tmp, p)
}

// ---------------------------------------------------------------------------
// Normalização
// ---------------------------------------------------------------------------

/// Severidade canônica (`info`, `baixa`, `media`, `alta`, `critica`).
pub fn severidade(s: &str) -> &'static str {
    match zylos_fluxos::expressao::nivel_severidade(s) {
        Some(0) => "info",
        Some(1) => "baixa",
        Some(3) => "alta",
        Some(4) => "critica",
        _ => "media",
    }
}

fn texto<'a>(v: &'a Value, chaves: &[&str]) -> Option<&'a str> {
    chaves
        .iter()
        .find_map(|k| v.get(*k).and_then(Value::as_str))
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn novo_id() -> String {
    format!(
        "inc-{}-{}",
        chrono::Utc::now().format("%Y%m%dT%H%M%S%3f"),
        &uuid::Uuid::new_v4().simple().to_string()[..6]
    )
}

/// Transforma o corpo recebido num incidente. Aceita os nomes em português e em inglês
/// (`severidade`/`severity`, `titulo`/`title`...) e entende o `workflow_run` do GitHub
/// (`evento` é o `X-GitHub-Event`). O corpo inteiro fica em `dados`.
pub fn normalizar(origem: &str, evento: Option<&str>, corpo: &Value) -> Result<Value, String> {
    let mut sev = texto(corpo, &["severidade", "severity", "nivel", "level"]).map(severidade);
    let mut cat = texto(corpo, &["categoria", "category"]).map(str::to_lowercase);
    let mut titulo = texto(corpo, &["titulo", "title", "resumo", "summary"]).map(str::to_string);
    let mut descricao = texto(corpo, &["descricao", "description", "mensagem", "message"])
        .unwrap_or_default()
        .to_string();
    let mut ativos: Vec<String> = ["ativos", "affected_assets", "assets"]
        .iter()
        .find_map(|k| corpo.get(*k).and_then(Value::as_array))
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    // GitHub Actions: workflow_run concluído com falha.
    if evento == Some("workflow_run") || corpo.get("workflow_run").is_some() {
        let run = &corpo["workflow_run"];
        let conclusao = run["conclusion"].as_str().unwrap_or("");
        let repo = corpo["repository"]["full_name"].as_str().unwrap_or("");
        let nome = run["name"].as_str().unwrap_or("workflow");
        if titulo.is_none() {
            titulo = Some(format!("GitHub Actions: {nome} terminou com {conclusao}"));
        }
        if sev.is_none() {
            sev = Some(if matches!(conclusao, "failure" | "timed_out") {
                "alta"
            } else {
                "info"
            });
        }
        cat.get_or_insert_with(|| "falha_ci".into());
        if descricao.is_empty() {
            descricao = format!(
                "{} em {} ({})",
                nome,
                run["head_branch"].as_str().unwrap_or("?"),
                run["html_url"].as_str().unwrap_or("")
            );
        }
        if ativos.is_empty() && !repo.is_empty() {
            ativos.push(repo.to_string());
        }
    }
    let Some(titulo) = titulo else {
        return Err("o incidente precisa de um titulo (ou title)".into());
    };
    let dados = corpo
        .get("dados")
        .or_else(|| corpo.get("metadata"))
        .cloned()
        .unwrap_or_else(|| corpo.clone());
    Ok(json!({
        "id": novo_id(),
        "origem": origem,
        "severidade": sev.unwrap_or("media"),
        "categoria": cat.unwrap_or_else(|| "anomalia".into()),
        "titulo": titulo.chars().take(300).collect::<String>(),
        "descricao": descricao.chars().take(4000).collect::<String>(),
        "ativos": ativos,
        "dados": dados,
        "recebido_em": chrono::Utc::now().to_rfc3339(),
    }))
}

// ---------------------------------------------------------------------------
// O caminho do incidente
// ---------------------------------------------------------------------------

async fn evidencia(st: &ExecucoesState, tipo: &str, actor: &str, desc: &str, p: Value) -> Value {
    let Some(livro) = &st.seguranca.livro else {
        return Value::Null;
    };
    let tags = [p["tenant"].as_str(), p["incidente"].as_str()]
        .into_iter()
        .flatten()
        .map(str::to_string)
        .collect();
    match livro
        .anexar(AppendRequest {
            evidence_type: tipo.into(),
            actor: actor.into(),
            description: desc.chars().take(300).collect(),
            payload: p,
            tags,
        })
        .await
    {
        Ok(e) => json!({"id": e.id, "hash": e.entry_hash, "assinatura": e.signature}),
        Err(e) => {
            tracing::warn!(erro = %e, "SOAR: evidência não gravada");
            Value::Null
        }
    }
}

/// Recebe um incidente já normalizado: guarda, assina no livro e dispara cada playbook
/// (fluxo do tenant com gatilho de incidente) cujo filtro casa. Devolve o incidente com
/// as execuções.
pub async fn receber(st: &ExecucoesState, tenant: &str, mut inc: Value) -> Result<Value, String> {
    match st.areas.soar.admitir(tenant, &inc) {
        Admissao::Novo => {}
        Admissao::Repetido(id) => {
            let mut v = st
                .areas
                .soar
                .ler(tenant, &id)
                .unwrap_or_else(|| json!({"id": id, "execucoes": [], "evidencia": null}));
            v["repetido"] = json!(true);
            return Ok(v);
        }
        Admissao::Limite => {
            tracing::warn!(tenant, "SOAR: limite de incidentes por minuto");
            return Err(format!(
                "limite de {MAX_POR_MINUTO} incidentes por minuto neste tenant"
            ));
        }
    }
    let id = inc["id"].as_str().unwrap_or_default().to_string();
    inc["tenant"] = json!(tenant);
    let hash_dados = zylos_agente::governanca::hash_canonico(&inc["dados"]);
    inc["evidencia"] = evidencia(
        st,
        EVIDENCIA_INCIDENTE,
        &format!("soar:{}", inc["origem"].as_str().unwrap_or("?")),
        inc["titulo"].as_str().unwrap_or(""),
        json!({
            "tenant": tenant, "incidente": id, "origem": inc["origem"],
            "severidade": inc["severidade"], "categoria": inc["categoria"],
            "titulo": inc["titulo"], "hash_dados": hash_dados,
        }),
    )
    .await;
    // F33 (33.15): o documento operacional certo para o incidente, antes do playbook rodar.
    let para_busca = inc.clone();
    inc["documentos"] =
        tokio::task::spawn_blocking(move || crate::manifesto_api::sugestoes_para(&para_busca, 3))
            .await
            .unwrap_or_else(|_| json!([]));
    let fl = st.areas.fluxos.do_tenant(tenant);
    let todos = fl.listar();
    // Um filtro inválido (arquivo mexido à mão: a API valida ao salvar) nunca dispara;
    // avisa no log em vez de calar.
    for f in &todos {
        if let Some(Err(e)) = f
            .incidente
            .as_ref()
            .and_then(|g| g.filtro.as_deref())
            .map(zylos_fluxos::expressao::compilar)
        {
            tracing::warn!(fluxo = %f.id, erro = %e, "SOAR: filtro de incidente inválido; o playbook não dispara");
        }
    }
    let playbooks: Vec<_> = todos
        .into_iter()
        .filter(|f| f.casa_incidente(&inc))
        .collect();
    let mut execucoes = Vec::new();
    let mut fins = Vec::new();
    for f in playbooks {
        let fid = f.id.clone();
        let quem = fl.em_nome_do_dono(&fid);
        let entradas = json!({ "incidente": inc.clone() });
        let (eid, fim) = crate::fluxos_api::lancar(st, fl.clone(), f, entradas, "incidente", quem);
        tracing::info!(incidente = %id, fluxo = %fid, execucao = %eid, "SOAR: playbook disparado");
        execucoes.push(json!({"fluxo": fid, "execucao_id": eid, "situacao": "rodando"}));
        fins.push((fid, eid, fim));
    }
    inc["execucoes"] = json!(execucoes);
    if let Err(e) = st.areas.soar.gravar(tenant, &inc) {
        tracing::warn!(erro = %e, "SOAR: incidente não gravado");
    }
    // F33 (33.15): com `ZYLOS_CORRECAO=auto`, o ciclo de correção pelos documentos.
    crate::correcao_api::em_segundo_plano(st, tenant, &inc);
    // O fim de cada execução vai para o incidente e para o livro.
    for (fid, eid, fim) in fins {
        let st = st.clone();
        let (tenant, id) = (tenant.to_string(), id.clone());
        tokio::spawn(async move {
            let reg = fim
                .await
                .unwrap_or_else(|e| json!({"situacao": "falhou", "erro": e.to_string()}));
            let situacao = reg["situacao"].as_str().unwrap_or("falhou").to_string();
            let ev = evidencia(
                &st,
                EVIDENCIA_EXECUCAO,
                &format!("fluxo:{fid}"),
                &format!("playbook {fid}: {situacao}"),
                json!({
                    "tenant": tenant, "incidente": id, "fluxo": fid, "execucao_id": eid,
                    "situacao": situacao, "erro": reg.get("erro"), "ms": reg.get("ms"),
                    "hash_resultado": zylos_agente::governanca::hash_canonico(&reg["nos"]),
                }),
            )
            .await;
            st.areas.soar.mudar(&tenant, &id, |v| {
                if let Some(l) = v["execucoes"].as_array_mut() {
                    for x in l.iter_mut().filter(|x| x["execucao_id"] == eid.as_str()) {
                        x["situacao"] = json!(situacao);
                        x["erro"] = reg.get("erro").cloned().unwrap_or(Value::Null);
                        x["evidencia"] = ev.clone();
                    }
                }
            });
        });
    }
    Ok(inc)
}

/// O tenant de uma execução de agente que ainda está na memória.
fn tenant_da_execucao(st: &ExecucoesState, execucao_id: &str) -> Option<String> {
    st.execucoes
        .get(execucao_id)
        .and_then(|e| e.execucao.try_lock().ok().map(|x| x.tenant.clone()))
}

/// Liga o egress ao SOAR: chamada barrada com segredo vira incidente `segredo_vazado`.
pub fn ligar_egress(st: &ExecucoesState) {
    let Some(livro) = st.seguranca.livro.clone() else {
        return;
    };
    let st2 = st.clone();
    livro.ao_barrar_segredo(Arc::new(move |r| {
        if tokio::runtime::Handle::try_current().is_err() {
            return;
        }
        // O registro traz o tenant (F21); sem ele, o da execução. Sem nenhum dos dois o
        // incidente não é aberto: cair no tenant local mostraria o incidente a outro tenant.
        let Some(tenant) = r
            .tenant
            .clone()
            .or_else(|| tenant_da_execucao(&st2, &r.execucao_id))
        else {
            tracing::warn!(execucao = %r.execucao_id, "SOAR: segredo barrado sem tenant conhecido; incidente não aberto");
            return;
        };
        let corpo = json!({
            "titulo": format!("{} tentou mandar um segredo para fora em {}", r.bot, r.ferramenta),
            "descricao": "O egress barrou a chamada; o valor não saiu da máquina.",
            "severidade": "critica",
            "categoria": "segredo_vazado",
            "ativos": r.segredos,
            "dados": {
                "execucao_id": r.execucao_id, "bot": r.bot, "ferramenta": r.ferramenta,
                "passo": r.passo, "achados": r.achados, "segredos": r.segredos,
            },
        });
        let st3 = st2.clone();
        tokio::spawn(async move {
            if let Ok(inc) = normalizar("egress", None, &corpo) {
                let _ = receber(&st3, &tenant, inc).await;
            }
        });
    }));
}

/// Encaminha as remediações do Sentinel para o SOAR (origem `sentinela`, tenant local).
/// O estado das execuções nasce depois do Sentinel, por isso o `OnceLock`.
#[derive(Clone, Default)]
pub struct ParaIncidentes(pub Arc<OnceLock<ExecucoesState>>);

impl crate::sentinel_runtime::SoarForwarder for ParaIncidentes {
    fn forward(&self, eventos: Vec<zylos_sentinel::remediation::SoarRemediationEvent>) {
        let Some(st) = self.0.get().cloned() else {
            tracing::warn!("SOAR ainda não ligado: remediação do Sentinel descartada");
            return;
        };
        if tokio::runtime::Handle::try_current().is_err() {
            return;
        }
        for ev in eventos {
            let corpo = crate::sentinel_runtime::corpo_do_incidente(&ev);
            let st = st.clone();
            tokio::spawn(async move {
                if let Ok(inc) = normalizar("sentinela", None, &corpo) {
                    let _ = receber(&st, TENANT_LOCAL, inc).await;
                }
            });
        }
    }
}

// ---------------------------------------------------------------------------
// Ações do SOAR (blocos `ferramenta` com nome `soar.*`)
// ---------------------------------------------------------------------------

/// `true` se `nome` é uma ação do SOAR (rodada por [`rodar_acao`], não pelo registro).
pub fn e_acao(nome: &str) -> bool {
    matches!(
        nome,
        "soar.avisar"
            | "soar.revogar_segredo"
            | "soar.abrir_issue"
            | "soar.diagnosticar"
            | "soar.reiniciar_zylos"
            | "soar.reiniciar_travado"
    )
}

/// Algum bloco `humano` ancestral desta ação foi aprovado? `humanos` são as saídas dos
/// blocos `humano` dos quais a ação depende (montadas pelo motor, não pelo chamador), e o
/// pedido citado tem de estar aprovado na caixa única como `fluxo.humano`.
async fn aprovado_antes(
    st: &ExecucoesState,
    tenant: &str,
    humanos: &[Value],
    exige_papel_amplo: bool,
) -> bool {
    let Some(caixa) = st.seguranca.caixa.as_ref() else {
        return false;
    };
    let store = caixa.store.do_tenant(tenant);
    for h in humanos {
        let Some(id) = h["pedido_id"].as_str() else {
            continue;
        };
        if h["aprovado"] != true {
            continue;
        }
        if let Ok(r) = store.get(id).await {
            let decidido =
                r.status != "pending" && r.decision.as_deref().is_some_and(|d| d != "refuse");
            let marcado = serde_json::from_str::<Value>(&r.arguments_json)
                .ok()
                .is_some_and(|a| a[crate::orchestrate_api::EXIGE_PAPEL_AMPLO] == true);
            if decidido && r.tool_name == "fluxo.humano" && (marcado || !exige_papel_amplo) {
                return true;
            }
        }
    }
    false
}

/// Roda uma ação do SOAR dentro de um fluxo. `saidas` são as saídas dos blocos que já
/// rodaram; `humanos`, as dos blocos `humano` ancestrais desta ação. Ações que mexem no
/// cofre ou saem da máquina pedem um desses aprovado (a caixa única do F15).
pub async fn rodar_acao(
    st: &ExecucoesState,
    quem: &Identidade,
    nome: &str,
    args: &Value,
    saidas: &std::collections::HashMap<String, Value>,
    humanos: &[Value],
) -> Result<Value, String> {
    let tenant = quem.tenant.as_str();
    let r = match nome {
        "soar.avisar" => avisar(st, tenant, args).await,
        "soar.revogar_segredo" => {
            if !aprovado_antes(st, tenant, humanos, true).await {
                return Err(
                    "soar.revogar_segredo precisa de um bloco humano aprovado antes dele".into(),
                );
            }
            revogar(st, tenant, &quem.dono, args).await
        }
        "soar.abrir_issue" => {
            if args["sem_aprovacao"] != true && !aprovado_antes(st, tenant, humanos, false).await {
                return Err(
                    "soar.abrir_issue sai da máquina: ponha um bloco humano aprovado antes, ou \"sem_aprovacao\": true".into(),
                );
            }
            abrir_issue(st, tenant, args).await
        }
        "soar.diagnosticar" | "soar.reiniciar_zylos" | "soar.reiniciar_travado"
            if tenant != TENANT_LOCAL =>
        {
            Err(format!(
                "{nome} cuida da instalação: só vale para o tenant local"
            ))
        }
        "soar.diagnosticar" => {
            let minutos = args["minutos"].as_i64().unwrap_or(30).clamp(1, 24 * 60);
            Ok(crate::aiops::diagnosticar(st, minutos).await)
        }
        "soar.reiniciar_zylos" => {
            if !aprovado_antes(st, tenant, humanos, true).await {
                return Err(
                    "soar.reiniciar_zylos precisa de um bloco humano aprovado antes dele".into(),
                );
            }
            crate::aiops::reiniciar_em_seguida()
        }
        // Sem bloco humano: a própria ação confere que algo travou e o limite de vezes.
        "soar.reiniciar_travado" => crate::aiops::reiniciar_travado(st).await,
        outro => Err(format!("ação do SOAR desconhecida: {outro}")),
    }?;
    let ev = evidencia(
        st,
        EVIDENCIA_ACAO,
        &format!("soar:{nome}"),
        nome,
        json!({
            "tenant": tenant, "acao": nome, "dono": quem.dono,
            "incidente": saidas.get("entrada").and_then(|e| e["incidente"]["id"].as_str()),
            "hash_argumentos": zylos_agente::governanca::hash_canonico(args),
            "resultado": r,
        }),
    )
    .await;
    let mut r = r;
    r["evidencia"] = ev;
    Ok(r)
}

/// Texto que vai sair da máquina (Telegram, GitHub) passa pelo egress: segredos do operador,
/// valores do cofre do tenant e formatos de chave (`sk-`, `ghp_`...) barram o envio.
async fn barrar_saida(st: &ExecucoesState, tenant: &str, textos: &[&str]) -> Result<(), String> {
    let (c, t) = (st.seguranca.cofres.clone(), tenant.to_string());
    // Falha fechado: sem conseguir ler o cofre, não dá para saber o que é segredo.
    let cofre = tokio::task::spawn_blocking(move || c.valores(&t))
        .await
        .map_err(|e| e.to_string())
        .and_then(|r| r)
        .map_err(|e| format!("o cofre do tenant não abriu ({e}); o envio foi barrado"))?;
    let mut segredos = (*st.seguranca.segredos).clone();
    for (nome, v) in cofre.iter() {
        segredos.acrescentar_nomeado(nome, v);
    }
    use zylos_egress::varredura::{tipos_no_texto, Tipo};
    for texto in textos {
        let tipos = tipos_no_texto(texto, &segredos);
        if tipos.contains(&Tipo::Segredo) || tipos.contains(&Tipo::ChaveApi) {
            return Err("o texto contém um segredo ou uma chave; o egress barrou o envio".into());
        }
    }
    Ok(())
}

/// `soar.avisar {texto, chat?}`: manda no Telegram configurado (`ZYLOS_TELEGRAM_*`).
pub(crate) async fn avisar(
    st: &ExecucoesState,
    tenant: &str,
    args: &Value,
) -> Result<Value, String> {
    let texto = args["texto"]
        .as_str()
        .filter(|t| !t.trim().is_empty())
        .ok_or("soar.avisar precisa de texto")?;
    // O Telegram configurado é o da instalação: só o tenant local fala por ele.
    if tenant != TENANT_LOCAL {
        return Err(
            "soar.avisar usa o Telegram da instalação, que só vale para o tenant local".into(),
        );
    }
    let Some(tg) = crate::canais_api::Telegram::do_ambiente() else {
        return Err(
            "o Telegram não está configurado (ZYLOS_TELEGRAM_TOKEN, ZYLOS_TELEGRAM_CHATS)".into(),
        );
    };
    let chats: Vec<i64> = match (args["chat"].as_i64(), &tg.chats) {
        (Some(c), Some(l)) if !l.contains(&c) => {
            return Err(format!("o chat {c} não está em ZYLOS_TELEGRAM_CHATS"));
        }
        (Some(c), _) => vec![c],
        (None, Some(l)) => l.clone(),
        (None, None) => {
            return Err("ZYLOS_TELEGRAM_CHATS é *: diga o chat em \"chat\"".into());
        }
    };
    // O texto sai da máquina: passa pelo egress antes.
    barrar_saida(st, tenant, &[texto]).await?;
    let mut enviados = Vec::new();
    for c in chats {
        let ok = crate::canais_api::enviar_texto(&st.cliente, &tg, c, texto).await;
        enviados.push(json!({"chat": c, "ok": ok}));
    }
    if enviados.iter().all(|e| e["ok"] == false) {
        return Err("o Telegram recusou o aviso".into());
    }
    Ok(json!({"canal": "telegram", "enviados": enviados}))
}

/// `soar.revogar_segredo {nome}` (ou `{nomes: [...]}`): apaga do cofre do tenant.
async fn revogar(
    st: &ExecucoesState,
    tenant: &str,
    dono: &str,
    args: &Value,
) -> Result<Value, String> {
    let mut nomes: Vec<String> = args["nomes"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    if let Some(n) = args["nome"].as_str() {
        nomes.push(n.to_string());
    }
    nomes.retain(|n| !n.trim().is_empty());
    if nomes.is_empty() {
        return Err("soar.revogar_segredo precisa de nome (ou nomes)".into());
    }
    let (c, t, d) = (
        st.seguranca.cofres.clone(),
        tenant.to_string(),
        format!("soar:{dono}"),
    );
    let res = tokio::task::spawn_blocking(move || {
        nomes
            .into_iter()
            .map(|n| {
                let r = c.apagar(&t, &n, &d);
                json!({"nome": n, "revogado": matches!(r, Ok(true)), "erro": r.err()})
            })
            .collect::<Vec<_>>()
    })
    .await
    .map_err(|e| e.to_string())?;
    if !res.iter().any(|r| r["revogado"] == true) {
        return Err(format!(
            "nada foi revogado: {}",
            res.iter()
                .map(|r| format!(
                    "{} não está no cofre do tenant",
                    r["nome"].as_str().unwrap_or("?")
                ))
                .collect::<Vec<_>>()
                .join("; ")
        ));
    }
    Ok(json!({"revogados": res}))
}

/// `dono/nome` do GitHub: letras, dígitos, `-`, `_` e `.`, sem `..`.
fn repo_valido(r: &str) -> bool {
    let mut partes = r.split('/');
    let ok = |p: Option<&str>| {
        p.is_some_and(|p| {
            !p.is_empty()
                && p.len() <= 100
                && p != "."
                && !p.contains("..")
                && p.chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
        })
    };
    ok(partes.next()) && ok(partes.next()) && partes.next().is_none()
}

/// `soar.abrir_issue {repo, titulo, corpo}`: abre uma issue no GitHub com o token
/// `GITHUB_TOKEN` do cofre do tenant (ou do ambiente no tenant local).
async fn abrir_issue(st: &ExecucoesState, tenant: &str, args: &Value) -> Result<Value, String> {
    use zylos_egress::recibo::{registrar, Consentimento, Destino, TipoDestino};
    let repo = args["repo"]
        .as_str()
        .filter(|r| repo_valido(r))
        .ok_or("soar.abrir_issue precisa de repo no formato dono/nome")?;
    let titulo = args["titulo"]
        .as_str()
        .filter(|t| !t.trim().is_empty())
        .ok_or("soar.abrir_issue precisa de titulo")?;
    let corpo = args["corpo"].as_str().unwrap_or("");
    let rotulos = args
        .get("rotulos")
        .map(Value::to_string)
        .unwrap_or_default();
    barrar_saida(st, tenant, &[titulo, corpo, &rotulos]).await?;
    let (c, t) = (st.seguranca.cofres.clone(), tenant.to_string());
    let do_cofre = tokio::task::spawn_blocking(move || c.valores(&t))
        .await
        .ok()
        .and_then(Result::ok)
        .and_then(|v| v.get("GITHUB_TOKEN").cloned());
    let token = do_cofre
        .or_else(|| {
            (tenant == TENANT_LOCAL)
                .then(|| std::env::var("GITHUB_TOKEN").ok())
                .flatten()
        })
        .ok_or("sem GITHUB_TOKEN no cofre do tenant")?;
    let api = std::env::var("ZYLOS_GITHUB_API").unwrap_or_else(|_| "https://api.github.com".into());
    let url = format!("{}/repos/{repo}/issues", api.trim_end_matches('/'));
    let rotulos = args
        .get("rotulos")
        .cloned()
        .unwrap_or(json!(["zylos-soar"]));
    let issue = json!({"title": titulo, "body": corpo, "labels": rotulos});
    registrar(
        &Destino::de_url(TipoDestino::Conector, &url),
        issue.to_string().as_bytes(),
        Consentimento::Configuracao {
            chave: "soar:abrir_issue".into(),
        },
    )
    .map_err(|b| format!("saída bloqueada antes do envio: {b:?}"))?;
    let r = st
        .cliente
        .post(url)
        .bearer_auth(token)
        .header("user-agent", "zylos-soar")
        .header("accept", "application/vnd.github+json")
        .json(&issue)
        .send()
        .await
        .map_err(|e| format!("GitHub: {}", e.without_url()))?;
    let status = r.status();
    let v: Value = r.json().await.unwrap_or(Value::Null);
    if !status.is_success() {
        return Err(format!(
            "GitHub respondeu {status}: {}",
            v["message"].as_str().unwrap_or("")
        ));
    }
    Ok(json!({"numero": v["number"], "url": v["html_url"]}))
}

// ---------------------------------------------------------------------------
// Rotas
// ---------------------------------------------------------------------------

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route(
            "/soar/webhook/:origem",
            post(post_webhook).layer(axum::extract::DefaultBodyLimit::max(MAX_CORPO_WEBHOOK)),
        )
        .route("/soar/origens", get(get_origens).post(post_origem))
        .route("/soar/origens/:origem", delete(delete_origem))
        .route("/soar/events", get(get_incidentes).post(post_incidente))
        .route("/soar/events/:id", get(get_incidente))
        .route("/soar/playbooks", get(get_playbooks))
        .route("/soar/execucoes", get(get_execucoes))
        .route("/soar/modelos", get(get_modelos))
        .route("/soar/modelos/:id/instalar", post(post_instalar))
}

fn erro(status: StatusCode, msg: impl Into<String>) -> Response {
    (status, Json(json!({ "error": msg.into() }))).into_response()
}

/// Origens que só o próprio gateway usa: ninguém de fora (webhook, API, orquestrador)
/// pode abrir incidente em nome delas.
pub const ORIGENS_INTERNAS: [&str; 2] = ["egress", "sentinela"];

/// `true` se a origem é do gateway (veja [`ORIGENS_INTERNAS`]).
pub fn origem_reservada(o: &str) -> bool {
    ORIGENS_INTERNAS.contains(&o)
}

fn origem_valida(o: &str) -> bool {
    !o.is_empty()
        && o.len() <= 40
        && !origem_reservada(o)
        && o.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// O nome do segredo da origem no cofre (`SOAR_ORIGEM_GITHUB_ACTIONS`).
pub fn nome_no_cofre(origem: &str) -> String {
    format!("SOAR_ORIGEM_{}", origem.to_ascii_uppercase())
}

/// A assinatura HMAC-SHA256 do corpo, no formato `sha256=<hex>`.
pub fn assinar(segredo: &str, corpo: &[u8]) -> String {
    let mut m =
        Hmac::<Sha256>::new_from_slice(segredo.as_bytes()).expect("hmac aceita qualquer chave");
    m.update(corpo);
    format!("sha256={}", hex::encode(m.finalize().into_bytes()))
}

pub(crate) fn assinatura_confere(segredo: &str, corpo: &[u8], cabecalho: &str) -> bool {
    let hexa = cabecalho
        .trim()
        .strip_prefix("sha256=")
        .unwrap_or(cabecalho.trim());
    let Ok(bytes) = hex::decode(hexa) else {
        return false;
    };
    let mut m =
        Hmac::<Sha256>::new_from_slice(segredo.as_bytes()).expect("hmac aceita qualquer chave");
    m.update(corpo);
    m.verify_slice(&bytes).is_ok()
}

#[derive(Deserialize)]
struct QTenant {
    tenant: Option<String>,
}

/// Sem login: a assinatura da origem é a autenticação. Origem desconhecida e assinatura
/// errada não dizem qual dos dois falhou além do status.
async fn post_webhook(
    State(st): State<ExecucoesState>,
    Path(origem): Path<String>,
    Query(q): Query<QTenant>,
    cab: HeaderMap,
    corpo: Bytes,
) -> Response {
    let tenant = q
        .tenant
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| TENANT_LOCAL.to_string());
    if !origem_valida(&origem) || tenant.len() > 64 {
        return erro(StatusCode::NOT_FOUND, "origem desconhecida");
    }
    let (c, t, nome) = (
        st.seguranca.cofres.clone(),
        tenant.clone(),
        nome_no_cofre(&origem),
    );
    let segredo = tokio::task::spawn_blocking(move || c.valores(&t))
        .await
        .ok()
        .and_then(Result::ok)
        .and_then(|v| v.get(&nome).cloned());
    let Some(segredo) = segredo else {
        return erro(StatusCode::NOT_FOUND, "origem desconhecida");
    };
    let assinatura = ["x-zylos-assinatura", "x-hub-signature-256"]
        .iter()
        .find_map(|h| cab.get(*h).and_then(|v| v.to_str().ok()));
    if !assinatura.is_some_and(|a| assinatura_confere(&segredo, &corpo, a)) {
        tracing::warn!(origem = %origem, "SOAR: webhook com assinatura errada ou ausente");
        return erro(StatusCode::UNAUTHORIZED, "assinatura inválida");
    }
    let v: Value = if corpo.is_empty() {
        json!({})
    } else {
        match serde_json::from_slice(&corpo) {
            Ok(v) => v,
            Err(e) => return erro(StatusCode::BAD_REQUEST, format!("JSON inválido: {e}")),
        }
    };
    let evento = cab.get("x-github-event").and_then(|v| v.to_str().ok());
    if evento == Some("ping") {
        return (StatusCode::OK, Json(json!({"ok": true}))).into_response();
    }
    let inc = match normalizar(&origem, evento, &v) {
        Ok(i) => i,
        Err(e) => return erro(StatusCode::UNPROCESSABLE_ENTITY, e),
    };
    match receber(&st, &tenant, inc).await {
        Ok(inc) => (StatusCode::ACCEPTED, Json(resposta(&inc))).into_response(),
        Err(e) => erro(StatusCode::TOO_MANY_REQUESTS, e),
    }
}

fn resposta(inc: &Value) -> Value {
    json!({
        "incidente_id": inc["id"],
        "repetido": inc["repetido"] == true,
        "execucoes": inc["execucoes"],
        "evidencia": inc["evidencia"],
        // F33 (33.15): os documentos operacionais que combinam com o incidente.
        "documentos": inc.get("documentos").cloned().unwrap_or_else(|| json!([])),
    })
}

#[derive(Deserialize)]
struct NovaOrigem {
    origem: String,
}

async fn post_origem(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(p): Json<NovaOrigem>,
) -> Response {
    if !quem.papel_amplo() {
        return erro(
            StatusCode::FORBIDDEN,
            "só o dono ou um admin do tenant cria origens",
        );
    }
    let origem = p.origem.trim().to_string();
    if !origem_valida(&origem) {
        return erro(
            StatusCode::BAD_REQUEST,
            "origem: a-z, 0-9 e _, até 40 (egress e sentinela são do gateway)",
        );
    }
    let mut b = [0u8; 32];
    rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut b);
    let segredo = hex::encode(b);
    let (c, t, d, n, s) = (
        st.seguranca.cofres.clone(),
        quem.tenant.clone(),
        quem.dono.clone(),
        nome_no_cofre(&origem),
        segredo.clone(),
    );
    match tokio::task::spawn_blocking(move || c.guardar(&t, &n, &s, &d)).await {
        Ok(Ok(())) => {}
        Ok(Err(e)) => return erro(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => return erro(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
    let sufixo = if quem.tenant == TENANT_LOCAL {
        String::new()
    } else {
        format!("?tenant={}", quem.tenant)
    };
    (
        StatusCode::CREATED,
        Json(json!({
            "origem": origem,
            "segredo": segredo,
            "url": format!("/api/v1/soar/webhook/{origem}{sufixo}"),
            "cabecalho": "X-Zylos-Assinatura: sha256=<HMAC-SHA256 do corpo em hex> (ou X-Hub-Signature-256 do GitHub)",
            "aviso": "guarde o segredo agora: ele não aparece de novo",
        })),
    )
        .into_response()
}

async fn get_origens(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    let (c, t) = (st.seguranca.cofres.clone(), quem.tenant.clone());
    match tokio::task::spawn_blocking(move || c.listar(&t)).await {
        Ok(Ok(l)) => {
            let origens: Vec<Value> = l
                .iter()
                .filter_map(|e| e.key.strip_prefix("SOAR_ORIGEM_"))
                .map(|o| json!({"origem": o.to_ascii_lowercase()}))
                .collect();
            Json(json!({ "origens": origens })).into_response()
        }
        Ok(Err(e)) => erro(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn delete_origem(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(origem): Path<String>,
) -> Response {
    if !quem.papel_amplo() {
        return erro(
            StatusCode::FORBIDDEN,
            "só o dono ou um admin do tenant apaga origens",
        );
    }
    let (c, t, d, n) = (
        st.seguranca.cofres.clone(),
        quem.tenant.clone(),
        quem.dono.clone(),
        nome_no_cofre(&origem),
    );
    match tokio::task::spawn_blocking(move || c.apagar(&t, &n, &d)).await {
        Ok(Ok(true)) => StatusCode::NO_CONTENT.into_response(),
        Ok(Ok(false)) => erro(StatusCode::NOT_FOUND, "origem desconhecida"),
        Ok(Err(e)) => erro(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

/// Incidente com login (cockpit, testes, integrações que já têm token).
async fn post_incidente(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(corpo): Json<Value>,
) -> Response {
    if !quem.pode_executar() {
        return erro(StatusCode::FORBIDDEN, "leitor não manda incidentes");
    }
    let origem = texto(&corpo, &["origem", "source"]).unwrap_or("manual");
    let origem: String = origem
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .take(40)
        .collect();
    if origem_reservada(&origem) {
        return erro(
            StatusCode::BAD_REQUEST,
            format!("a origem {origem} é do gateway; use outra"),
        );
    }
    let inc = match normalizar(&origem, None, &corpo) {
        Ok(i) => i,
        Err(e) => return erro(StatusCode::UNPROCESSABLE_ENTITY, e),
    };
    match receber(&st, &quem.tenant, inc).await {
        Ok(inc) => (StatusCode::ACCEPTED, Json(resposta(&inc))).into_response(),
        Err(e) => erro(StatusCode::TOO_MANY_REQUESTS, e),
    }
}

#[derive(Deserialize)]
struct QLimite {
    limite: Option<usize>,
}

async fn get_incidentes(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Query(q): Query<QLimite>,
) -> Response {
    let limite = q.limite.unwrap_or(100).clamp(1, MAX_INCIDENTES);
    let soar = st.areas.soar.clone();
    let t = quem.tenant.clone();
    let l = tokio::task::spawn_blocking(move || soar.listar(&t, limite))
        .await
        .unwrap_or_default();
    Json(json!({ "incidentes": l })).into_response()
}

async fn get_incidente(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    match st.areas.soar.ler(&quem.tenant, &id) {
        Some(v) => Json(v).into_response(),
        None => erro(StatusCode::NOT_FOUND, "incidente não encontrado"),
    }
}

fn resumo_execucao(fluxo: &str, e: &Value) -> Value {
    json!({
        "fluxo": fluxo,
        "execucao_id": e["id"],
        "situacao": e["situacao"],
        "inicio": e["inicio"],
        "fim": e["fim"],
        "ms": e["ms"],
        "erro": e["erro"],
        "incidente_id": e["entradas"]["incidente"]["id"],
        "incidente_titulo": e["entradas"]["incidente"]["titulo"],
        "severidade": e["entradas"]["incidente"]["severidade"],
        "nos": e["nos"],
    })
}

async fn get_playbooks(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    let l: Vec<Value> = fl
        .listar()
        .into_iter()
        .filter(|f| f.incidente.is_some())
        .map(|f| {
            let ultima = fl
                .execucoes(&f.id)
                .into_iter()
                .find(|e| e["origem"] == "incidente")
                .map(|e| resumo_execucao(&f.id, &e));
            json!({
                "id": f.id, "nome": f.nome, "descricao": f.descricao, "versao": f.versao,
                "filtro": f.incidente.as_ref().and_then(|g| g.filtro.clone()),
                "blocos": f.nos.len(),
                "ultima_execucao": ultima,
            })
        })
        .collect();
    Json(json!({ "playbooks": l })).into_response()
}

async fn get_execucoes(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Query(q): Query<QLimite>,
) -> Response {
    let limite = q.limite.unwrap_or(100).clamp(1, 500);
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    let mut l: Vec<Value> = fl
        .listar()
        .into_iter()
        .filter(|f| f.incidente.is_some())
        .flat_map(|f| {
            fl.execucoes(&f.id)
                .into_iter()
                .filter(|e| e["origem"] == "incidente")
                .map(|e| resumo_execucao(&f.id, &e))
                .collect::<Vec<_>>()
        })
        .collect();
    l.sort_by(|a, b| {
        b["execucao_id"]
            .as_str()
            .unwrap_or("")
            .cmp(a["execucao_id"].as_str().unwrap_or(""))
    });
    l.truncate(limite);
    Json(json!({ "execucoes": l })).into_response()
}

/// Os playbooks de exemplo, já validados.
pub fn modelos() -> Vec<(String, zylos_fluxos::Fluxo)> {
    MODELOS
        .iter()
        .filter_map(|(id, t)| {
            let f: zylos_fluxos::Fluxo = serde_json::from_str(t).ok()?;
            Some((id.to_string(), f))
        })
        .collect()
}

async fn get_modelos(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    let l: Vec<Value> = modelos()
        .into_iter()
        .map(|(id, f)| {
            let mut m = Map::new();
            m.insert("id".into(), json!(id));
            m.insert("nome".into(), json!(f.nome));
            m.insert("descricao".into(), json!(f.descricao));
            m.insert("filtro".into(), json!(f.incidente.and_then(|g| g.filtro)));
            m.insert("instalado".into(), json!(fl.ler(&f.id, None).is_some()));
            Value::Object(m)
        })
        .collect();
    Json(json!({ "modelos": l })).into_response()
}

async fn post_instalar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    if !quem.pode_executar() {
        return erro(StatusCode::FORBIDDEN, "leitor não instala playbooks");
    }
    let Some((_, f)) = modelos().into_iter().find(|(m, _)| *m == id) else {
        return erro(StatusCode::NOT_FOUND, "modelo desconhecido");
    };
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    match fl.gravar(f, true, &quem.dono) {
        Ok(f) => (
            StatusCode::CREATED,
            Json(json!({"id": f.id, "versao": f.versao})),
        )
            .into_response(),
        Err((s, v)) => (s, Json(v)).into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modelos_validos() {
        let m = modelos();
        assert_eq!(m.len(), MODELOS.len(), "todo modelo tem de ler");
        for (id, f) in m {
            assert_eq!(id, f.id);
            assert!(f.incidente.is_some(), "{id} sem gatilho de incidente");
            let p = zylos_fluxos::validar(&f);
            assert!(p.is_empty(), "{id}: {p:?}");
        }
    }

    #[test]
    fn assinatura_hmac() {
        let a = assinar("segredo", b"{\"a\":1}");
        assert!(assinatura_confere("segredo", b"{\"a\":1}", &a));
        assert!(assinatura_confere(
            "segredo",
            b"{\"a\":1}",
            a.trim_start_matches("sha256=")
        ));
        assert!(!assinatura_confere("outro", b"{\"a\":1}", &a));
        assert!(!assinatura_confere("segredo", b"{\"a\":2}", &a));
        assert!(!assinatura_confere("segredo", b"{\"a\":1}", "sha256=zz"));
    }

    #[test]
    fn normaliza_github_e_generico() {
        let gh = json!({
            "action": "completed",
            "workflow_run": {"name": "CI", "conclusion": "failure", "head_branch": "master",
                              "html_url": "https://github.com/a/b/actions/runs/1"},
            "repository": {"full_name": "a/b"}
        });
        let i = normalizar("github", Some("workflow_run"), &gh).unwrap();
        assert_eq!(i["severidade"], "alta");
        assert_eq!(i["categoria"], "falha_ci");
        assert_eq!(i["ativos"], json!(["a/b"]));
        assert!(i["titulo"].as_str().unwrap().contains("failure"));
        let g = normalizar("x", None, &json!({"title": "t", "severity": "Critical"})).unwrap();
        assert_eq!(g["severidade"], "critica");
        assert_eq!(g["categoria"], "anomalia");
        assert!(normalizar("x", None, &json!({})).is_err());
        assert_eq!(
            nome_no_cofre("github_actions"),
            "SOAR_ORIGEM_GITHUB_ACTIONS"
        );
        // `-` colidia com `_` no nome do cofre; e as origens internas são reservadas.
        assert!(!origem_valida("github-actions"));
        assert!(!origem_valida("egress") && !origem_valida("sentinela"));
        assert!(origem_valida("github_actions"));
    }

    #[test]
    fn repo_do_github() {
        assert!(repo_valido("vmcosta01/zylos-next"));
        assert!(repo_valido("a.b/c_d"));
        for r in [
            "a/b?x=1", "a/b/c", "../b", "a/..", "a/", "/b", "a b/c", "a/b#x", "./b",
        ] {
            assert!(!repo_valido(r), "{r}");
        }
    }
}
