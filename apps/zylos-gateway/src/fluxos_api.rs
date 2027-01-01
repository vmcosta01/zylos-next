//! Fluxos visuais (F8): blocos ligados por arestas, guardados com versões e executados
//! pelo orquestrador.
//!
//! - `GET/POST /api/v1/fluxos`, `GET/PUT/DELETE /api/v1/fluxos/:id` (`?versao=N`).
//! - `GET /api/v1/fluxos/:id/versoes`.
//! - `POST /api/v1/fluxos/:id/executar` `{entradas, esperar}` → `202 {execucao_id}`.
//! - `GET /api/v1/fluxos/:id/execucoes[/:eid]`, `.../:eid/eventos` (SSE), `.../:eid/cancelar`.
//! - `GET /api/v1/fluxos/:id/exportar?formato=toml|json`, `POST /api/v1/fluxos/importar`.
//! - `POST /api/v1/fluxos/:id/gatilho/:segredo` (webhook), e a agenda (cron) roda sozinha.
//! - `GET /api/v1/fluxos/esquemas`, `POST /api/v1/fluxos/validar`.
//! - `GET /api/v1/fluxos/ferramentas`: cada ferramenta do registro como um bloco pronto.
//! - Passo a passo (F25.1b): `executar` com `passo_a_passo: true` e
//!   `POST .../:eid/continuar` libera um nó por vez (o evento `esperando` mostra a entrada).
//! - `GET /api/v1/fluxos/:id/api[?formato=html]`: o fluxo como API, com exemplos em curl.
//!
//! Tudo fica em `ZYLOS_FLUXOS_DIR` (padrão `~/.zylos/fluxos`): `<id>/vN.json` por versão,
//! `<id>/segredo` do webhook e `<id>/execucoes/<eid>.json`.

use std::convert::Infallible;
use std::path::{Path as Caminho, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use dashmap::DashMap;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::broadcast;
use tokio_util::sync::CancellationToken;
use zylos_fluxos::{agenda::Cron, Fluxo};

use crate::execucoes_api::{problema_simples, ExecucoesState};
use crate::identidade::Identidade;
use crate::orchestrate_api::{executar_fluxo_com, Contexto, DagNode};

/// Execuções guardadas por fluxo (as mais velhas saem).
const MAX_EXECUCOES: usize = 200;

/// Uma execução em andamento: o cancelamento, os eventos ao vivo e, no passo a passo, as
/// licenças que o `continuar` libera.
struct Ativo {
    cancelar: CancellationToken,
    eventos: broadcast::Sender<Value>,
    passo: Option<Arc<tokio::sync::Semaphore>>,
    /// O estado de cada nó até agora (o arquivo só ganha `nos` no fim).
    nos: Arc<Mutex<serde_json::Map<String, Value>>>,
}

type Ativos = DashMap<String, Ativo>;

/// Os fluxos guardados e as execuções em andamento.
///
/// F16: os fluxos do tenant `local` ficam direto em `dir` (como antes); os de outro tenant em
/// `dir/.tenants/<tenant>/`. [`Fluxos::do_tenant`] devolve a visão de um tenant, que
/// compartilha as execuções ativas e a agenda com as outras.
#[derive(Clone)]
pub struct Fluxos {
    pub dir: PathBuf,
    /// O tenant desta visão (F16).
    pub tenant: String,
    ativos: Arc<Ativos>,
    /// Último minuto (`AAAAMMDDHHMM`) em que a agenda disparou cada fluxo.
    disparos: Arc<DashMap<String, String>>,
    gravando: Arc<Mutex<()>>,
}

/// Pasta dos fluxos: `ZYLOS_FLUXOS_DIR`, senão `~/.zylos/fluxos`.
pub fn pasta_do_ambiente() -> PathBuf {
    crate::bots_api::ambiente("ZYLOS_FLUXOS_DIR")
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| zylos_pensar::casa_zylos(&crate::bots_api::ambiente).join("fluxos"))
}

fn ler_json<T: serde::de::DeserializeOwned>(p: &Caminho) -> Option<T> {
    serde_json::from_slice(&std::fs::read(p).ok()?).ok()
}

fn gravar_json(p: &Caminho, v: &impl serde::Serialize) -> std::io::Result<()> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(v)?)?;
    std::fs::rename(tmp, p)
}

fn agora() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

impl Fluxos {
    pub fn novo(dir: impl Into<PathBuf>) -> Self {
        Fluxos {
            dir: dir.into(),
            tenant: zylos_agente::TENANT_LOCAL.to_string(),
            ativos: Default::default(),
            disparos: Default::default(),
            gravando: Default::default(),
        }
    }

    /// A visão dos fluxos de um tenant.
    pub fn do_tenant(&self, tenant: &str) -> Fluxos {
        let mut f = self.clone();
        f.tenant = tenant.to_string();
        if tenant != zylos_agente::TENANT_LOCAL {
            f.dir = crate::identidade::raiz_do_tenant(&self.dir, tenant);
            // O nome do tenant fica na pasta para a agenda saber de quem ela é.
            if !f.dir.join("tenant").is_file() && std::fs::create_dir_all(&f.dir).is_ok() {
                let _ = std::fs::write(f.dir.join("tenant"), tenant);
            }
        }
        f
    }

    /// Quem roda o fluxo quando ninguém pediu na hora (agenda, webhook, evento): o dono dele, no
    /// tenant dele, como operador.
    pub(crate) fn em_nome_do_dono(&self, id: &str) -> Identidade {
        Identidade {
            tenant: self.tenant.clone(),
            dono: self
                .dono(id)
                .unwrap_or_else(|| zylos_agente::DONO_LOCAL.to_string()),
            papeis: vec![crate::identidade::Papel::Operador],
        }
    }

    /// A visão de cada tenant que tem fluxos (o local sempre), para a agenda e gatilhos.
    pub(crate) fn todos_os_tenants(&self) -> Vec<Fluxos> {
        let mut v = vec![self.clone()];
        let outros = std::fs::read_dir(self.dir.join(crate::identidade::PASTA_TENANTS))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().is_dir());
        for e in outros {
            // Só a pasta que é mesmo a do tenant escrito nela (nada de arquivo forjado).
            let Ok(t) = std::fs::read_to_string(e.path().join("tenant")) else {
                continue;
            };
            let t = t.trim();
            if !t.is_empty() && self.do_tenant(t).dir == e.path() {
                v.push(self.do_tenant(t));
            }
        }
        v
    }

    /// Quem criou o fluxo (`local:dono` para os de antes do F16).
    pub fn dono(&self, id: &str) -> Option<String> {
        let p = self.pasta(id).filter(|p| p.is_dir())?;
        Some(
            std::fs::read_to_string(p.join("dono"))
                .map(|s| s.trim().to_string())
                .unwrap_or_else(|_| zylos_agente::DONO_LOCAL.to_string()),
        )
    }

    fn pasta(&self, id: &str) -> Option<PathBuf> {
        zylos_fluxos::id_valido(id).then(|| self.dir.join(id))
    }

    /// Números das versões guardadas, em ordem.
    fn numeros(&self, id: &str) -> Vec<u32> {
        let Some(p) = self.pasta(id) else {
            return vec![];
        };
        let mut v: Vec<u32> = std::fs::read_dir(p)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let n = e.file_name().into_string().ok()?;
                n.strip_prefix('v')?.strip_suffix(".json")?.parse().ok()
            })
            .collect();
        v.sort_unstable();
        v
    }

    /// A versão `n` (ou a última).
    pub fn ler(&self, id: &str, n: Option<u32>) -> Option<Fluxo> {
        let n = match n {
            Some(n) => n,
            None => *self.numeros(id).last()?,
        };
        ler_json(&self.pasta(id)?.join(format!("v{n}.json")))
    }

    pub fn listar(&self) -> Vec<Fluxo> {
        let mut ids: Vec<String> = std::fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().is_dir())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| zylos_fluxos::id_valido(n))
            .collect();
        ids.sort();
        ids.iter().filter_map(|i| self.ler(i, None)).collect()
    }

    /// Grava uma nova versão. `criar` = o fluxo não pode existir ainda.
    /// `dono` vai para o arquivo `dono` na criação.
    pub fn gravar(
        &self,
        mut f: Fluxo,
        criar: bool,
        dono: &str,
    ) -> Result<Fluxo, (StatusCode, Value)> {
        let problemas = conferir(self, &f);
        if !problemas.is_empty() {
            return Err((
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({"problemas": problemas}),
            ));
        }
        let _g = self.gravando.lock().unwrap_or_else(|e| e.into_inner());
        let ultima = self.numeros(&f.id).last().copied();
        if criar && ultima.is_some() {
            return Err((
                StatusCode::CONFLICT,
                json!({"problemas": [{"mensagem": format!("já existe o fluxo {}", f.id)}]}),
            ));
        }
        if !criar && ultima.is_none() {
            return Err((StatusCode::NOT_FOUND, json!({})));
        }
        f.versao = ultima.unwrap_or(0) + 1;
        let pasta = self.dir.join(&f.id);
        gravar_json(&pasta.join(format!("v{}.json", f.versao)), &f).map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                json!({"erro": e.to_string()}),
            )
        })?;
        if criar {
            let _ = std::fs::write(pasta.join("dono"), dono);
        }
        if f.webhook && !pasta.join("segredo").exists() {
            let s = uuid::Uuid::new_v4().simple().to_string();
            let _ = std::fs::write(pasta.join("segredo"), s);
        }
        Ok(f)
    }

    /// Tira o fluxo da lista; a pasta vai para `.apagados/` (dá para recuperar à mão).
    pub fn apagar(&self, id: &str) -> bool {
        let Some(p) = self.pasta(id).filter(|p| p.is_dir()) else {
            return false;
        };
        let destino = self.dir.join(".apagados").join(format!(
            "{id}-{}",
            chrono::Utc::now().format("%Y%m%d%H%M%S%3f")
        ));
        let _ = std::fs::create_dir_all(self.dir.join(".apagados"));
        std::fs::rename(p, destino).is_ok()
    }

    pub fn segredo(&self, id: &str) -> Option<String> {
        std::fs::read_to_string(self.pasta(id)?.join("segredo"))
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    }

    fn arquivo_execucao(&self, id: &str, eid: &str) -> Option<PathBuf> {
        let ok = !eid.is_empty()
            && eid
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        ok.then(|| self.pasta(id))
            .flatten()
            .map(|p| p.join("execucoes").join(format!("{eid}.json")))
    }

    /// Troca os `nos` do registro pelos de agora, se a execução está viva (o arquivo só
    /// recebe os blocos no fim). Devolve se ela está viva.
    fn por_nos_vivos(&self, eid: &str, registro: &mut Value) -> bool {
        let Some(a) = self.ativos.get(eid) else {
            return false;
        };
        registro["nos"] = Value::Object(a.nos.lock().map(|m| m.clone()).unwrap_or_default());
        true
    }

    pub fn execucao(&self, id: &str, eid: &str) -> Option<Value> {
        ler_json(&self.arquivo_execucao(id, eid)?)
    }

    /// Execuções do fluxo, da mais nova para a mais velha.
    pub fn execucoes(&self, id: &str) -> Vec<Value> {
        let Some(p) = self.pasta(id) else {
            return vec![];
        };
        let mut v: Vec<(String, Value)> = std::fs::read_dir(p.join("execucoes"))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let n = e.file_name().into_string().ok()?;
                n.ends_with(".json").then_some(())?;
                Some((n, ler_json(&e.path())?))
            })
            .collect();
        v.sort_by(|a, b| b.0.cmp(&a.0));
        v.into_iter().map(|x| x.1).collect()
    }

    fn podar(&self, id: &str) {
        let Some(p) = self.pasta(id) else { return };
        let mut v: Vec<PathBuf> = std::fs::read_dir(p.join("execucoes"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .collect();
        if v.len() <= MAX_EXECUCOES {
            return;
        }
        v.sort();
        for x in &v[..v.len() - MAX_EXECUCOES] {
            let _ = std::fs::remove_file(x);
        }
    }
}

/// F60.11: o fluxo pronto para rodar. Derivado (`base`) vira a base com os encaixes dele.
pub(crate) fn resolver(fl: &Fluxos, f: Fluxo) -> Result<Fluxo, Vec<zylos_fluxos::Problema>> {
    let Some(b) = f.base.clone() else {
        return Ok(f);
    };
    let base = fl.ler(&b, None).ok_or_else(|| {
        vec![zylos_fluxos::Problema {
            no: None,
            mensagem: format!("a base {b} não existe"),
        }]
    })?;
    zylos_fluxos::aplicar_encaixes(&base, &f)
}

/// Tudo o que impede o fluxo de rodar: os blocos, os encaixes (derivado) e as chamadas a
/// outros fluxos (existem, contrato, sem ciclo, profundidade).
pub(crate) fn conferir(fl: &Fluxos, f: &Fluxo) -> Vec<zylos_fluxos::Problema> {
    let mut p = zylos_fluxos::validar(f);
    if !p.is_empty() {
        return p;
    }
    let pronto = match resolver(fl, f.clone()) {
        Ok(x) => x,
        Err(e) => return e,
    };
    if f.base.is_some() {
        p = zylos_fluxos::validar(&pronto);
        if !p.is_empty() {
            return p;
        }
    }
    zylos_fluxos::validar_chamadas(&pronto, &|id| {
        fl.ler(id, None).and_then(|x| resolver(fl, x).ok())
    })
}

/// As saídas de uma execução: o valor de cada bloco de saída que rodou com sucesso.
fn saidas_da_execucao(
    f: &Fluxo,
    r: &crate::orchestrate_api::OrchestrateResponse,
) -> serde_json::Map<String, Value> {
    f.nos
        .iter()
        .filter(|n| n.tipo == zylos_fluxos::TipoNo::Saida)
        .filter_map(|n| {
            let r = r.results.iter().find(|x| x.node_id == n.id)?;
            r.success.then(|| (n.id.clone(), r.output.clone()))
        })
        .collect()
}

/// O bloco `chamar` (F60.11): roda outro fluxo do mesmo tenant com as entradas dadas (já
/// preenchidas com `{{no.campo}}`) e devolve as saídas dele. Profundidade e ciclo são
/// conferidos de novo aqui, porque o fluxo chamado pode ter mudado depois de gravado.
/// Devolve um futuro em caixa: a execução do fluxo chamado volta a passar por aqui.
pub(crate) fn chamar<'a>(
    motor: &'a ExecucoesState,
    payload: &'a Value,
    ctx: &'a Contexto,
) -> futures_util::future::BoxFuture<'a, Result<Value, (String, Value)>> {
    Box::pin(chamar_dentro(motor, payload, ctx))
}

async fn chamar_dentro(
    motor: &ExecucoesState,
    payload: &Value,
    ctx: &Contexto,
) -> Result<Value, (String, Value)> {
    let erro = |m: String| (m, Value::Null);
    let nivel = ctx.profundidade_chamada as usize + 2;
    if nivel > zylos_fluxos::MAX_PROFUNDIDADE_CHAMADA {
        return Err(erro(format!(
            "chamadas fundas demais: no máximo {} níveis",
            zylos_fluxos::MAX_PROFUNDIDADE_CHAMADA
        )));
    }
    let tenant = ctx
        .quem
        .as_ref()
        .map_or(zylos_agente::TENANT_LOCAL, |q| q.tenant.as_str());
    let fl = motor.areas.fluxos.do_tenant(tenant);
    let id = payload
        .get("fluxo")
        .and_then(Value::as_str)
        .ok_or_else(|| erro("falta o campo fluxo".into()))?;
    let f = fl
        .ler(id, None)
        .ok_or_else(|| erro(format!("o fluxo {id} não existe")))?;
    let problemas = conferir(&fl, &f);
    if !problemas.is_empty() {
        return Err((
            format!("o fluxo {id} não pode rodar"),
            json!({"problemas": problemas}),
        ));
    }
    let f = resolver(&fl, f).map_err(|p| {
        (
            format!("o fluxo {id} não pode rodar"),
            json!({"problemas": p}),
        )
    })?;
    let nodes = dag(&f).map_err(erro)?;
    let filho = Contexto {
        entradas: payload
            .get("entradas")
            .cloned()
            .unwrap_or_else(|| json!({})),
        avisar: None,
        cancelar: ctx.cancelar.clone(),
        rotulo: Some(f.id.clone()),
        quem: ctx.quem.clone(),
        profundidade_evento: ctx.profundidade_evento,
        passo_a_passo: None,
        profundidade_chamada: ctx.profundidade_chamada + 1,
        sozinho: ctx.sozinho,
        entradas_de_fora: ctx.entradas_de_fora,
    };
    let r = executar_fluxo_com(motor, &nodes, false, &filho)
        .await
        .map_err(|fora| {
            (
                format!("o fluxo {id} tem blocos que não podem rodar"),
                json!({"fora": fora}),
            )
        })?;
    if let Some(x) = r.results.iter().find(|x| !x.success && !x.skipped) {
        return Err((
            format!(
                "o fluxo {id} falhou no bloco {}: {}",
                x.node_id,
                x.error.clone().unwrap_or_default()
            ),
            Value::Null,
        ));
    }
    Ok(Value::Object(saidas_da_execucao(&f, &r)))
}

/// O DAG do orquestrador para um fluxo.
fn dag(f: &Fluxo) -> Result<Vec<DagNode>, String> {
    serde_json::from_value(
        serde_json::to_value(zylos_fluxos::para_dag(f)).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}

/// Começa uma execução do fluxo em segundo plano. Devolve o id e o fim (o registro final).
pub fn lancar(
    st: &ExecucoesState,
    fl: Fluxos,
    f: Fluxo,
    entradas: Value,
    origem: &str,
    quem: Identidade,
) -> (String, tokio::task::JoinHandle<Value>) {
    lancar_com(st, fl, f, entradas, origem, quem, false)
}

/// [`lancar`] com a opção de rodar passo a passo (cada nó espera o `continuar`).
pub fn lancar_com(
    st: &ExecucoesState,
    fl: Fluxos,
    f: Fluxo,
    entradas: Value,
    origem: &str,
    quem: Identidade,
    passo_a_passo: bool,
) -> (String, tokio::task::JoinHandle<Value>) {
    let eid = format!(
        "{}-{}",
        chrono::Utc::now().format("%Y%m%dT%H%M%S%3f"),
        &uuid::Uuid::new_v4().simple().to_string()[..6]
    );
    let cancelar = CancellationToken::new();
    let (tx, _) = broadcast::channel::<Value>(512);
    let passo = passo_a_passo.then(|| Arc::new(tokio::sync::Semaphore::new(0)));
    let nos: Arc<Mutex<serde_json::Map<String, Value>>> = Default::default();
    fl.ativos.insert(
        eid.clone(),
        Ativo {
            cancelar: cancelar.clone(),
            eventos: tx.clone(),
            passo: passo.clone(),
            nos: nos.clone(),
        },
    );
    let mut registro = json!({
        "id": eid, "fluxo": f.id, "versao": f.versao, "origem": origem,
        "passo_a_passo": passo_a_passo,
        "entradas": entradas, "situacao": "rodando", "inicio": agora(), "nos": {},
    });
    let arquivo = fl.arquivo_execucao(&f.id, &eid);
    if let Some(a) = &arquivo {
        let _ = gravar_json(a, &registro);
    }
    let st = st.clone();
    let sozinho = origem != "manual";
    let entradas_de_fora = matches!(origem, "webhook" | "evento" | "incidente");
    let id_exec = eid.clone();
    let fl2 = fl.clone();
    let fim = tokio::spawn(async move {
        let t0 = Instant::now();
        let (tx2, nos2) = (tx.clone(), nos.clone());
        let avisar: Arc<dyn Fn(Value) + Send + Sync> = Arc::new(move |v: Value| {
            if let Some(no) = v["no"].as_str() {
                if let Ok(mut m) = nos2.lock() {
                    let mut estado = v.clone();
                    if let Some(o) = estado.as_object_mut() {
                        o.remove("no");
                    }
                    m.insert(no.to_string(), estado);
                }
            }
            let mut e = v;
            e["tipo"] = json!("no");
            let _ = tx2.send(e);
        });
        let _ = tx.send(json!({"tipo": "inicio", "execucao_id": id_exec, "fluxo": f.id}));
        // Profundidade da cadeia de gatilhos por evento: vem das entradas quando o fluxo
        // foi disparado por evento; manual/agenda/webhook não têm o campo (default 0).
        let prof_evento = entradas
            .get("profundidade")
            .and_then(Value::as_u64)
            .unwrap_or(0) as u32;
        let ctx = Contexto {
            entradas: entradas.clone(),
            avisar: Some(avisar),
            cancelar: Some(cancelar.clone()),
            rotulo: Some(f.id.clone()),
            quem: Some(quem),
            profundidade_evento: prof_evento,
            passo_a_passo: passo,
            profundidade_chamada: 0,
            sozinho,
            entradas_de_fora,
        };
        // Fluxo derivado: roda a base com os encaixes dele (F60.11).
        // A base pode ter mudado depois de o derivado ser gravado: confere de novo.
        let (f, pronto) = match resolver(&fl2, f.clone()) {
            Ok(r) => {
                let p = zylos_fluxos::validar(&r);
                let pronto = if p.is_empty() {
                    Ok(())
                } else {
                    Err(json!({"problemas": p}))
                };
                (r, pronto)
            }
            Err(p) => (f, Err(json!({"problemas": p}))),
        };
        let (situacao, resultado, erro) = match pronto.and_then(|()| dag(&f).map_err(|e| json!(e)))
        {
            Err(Value::String(e)) => ("falhou", Value::Null, Some(e)),
            Err(p) => (
                "falhou",
                p,
                Some("o fluxo derivado não encaixa na base".to_string()),
            ),
            Ok(nodes) => match executar_fluxo_com(&st, &nodes, false, &ctx).await {
                Err(fora) => (
                    "falhou",
                    json!({"fora": fora}),
                    Some("o fluxo tem blocos que não podem rodar".to_string()),
                ),
                Ok(r) => {
                    let saidas = saidas_da_execucao(&f, &r);
                    let s = if cancelar.is_cancelled() {
                        "cancelado"
                    } else if r.failed > 0 {
                        "falhou"
                    } else {
                        "ok"
                    };
                    let erro = r
                        .results
                        .iter()
                        .find(|x| !x.success && !x.skipped)
                        .and_then(|x| x.error.as_ref().map(|e| format!("{}: {e}", x.node_id)));
                    (
                        s,
                        json!({
                            "saidas": saidas,
                            "sucesso": r.succeeded, "falhas": r.failed, "pulados": r.skipped,
                            "resultados": r.results,
                        }),
                        erro,
                    )
                }
            },
        };
        registro["situacao"] = json!(situacao);
        registro["fim"] = json!(agora());
        registro["ms"] = json!(t0.elapsed().as_millis() as u64);
        registro["nos"] = Value::Object(nos.lock().map(|m| m.clone()).unwrap_or_default());
        if let Some(o) = resultado.as_object() {
            for (k, v) in o {
                registro[k] = v.clone();
            }
        }
        if let Some(e) = &erro {
            registro["erro"] = json!(e);
        }
        if let Some(a) = &arquivo {
            let _ = gravar_json(a, &registro);
        }
        fl2.podar(&f.id);
        let _ = tx.send(json!({
            "tipo": "fim", "situacao": situacao, "erro": erro,
            "saidas": registro.get("saidas").cloned().unwrap_or(Value::Null),
        }));
        fl2.ativos.remove(&id_exec);
        registro
    });
    (eid, fim)
}

/// A agenda: a cada 20 s olha os fluxos com `agenda` e dispara os do minuto atual.
pub fn agendar(st: ExecucoesState) {
    if tokio::runtime::Handle::try_current().is_err() {
        return;
    }
    tokio::spawn(async move {
        let mut t = tokio::time::interval(std::time::Duration::from_secs(20));
        loop {
            t.tick().await;
            disparar_agenda(&st, chrono::Local::now());
        }
    });
}

/// Dispara os fluxos cuja agenda casa com `t` (uma vez por minuto). Devolve os ids.
pub fn disparar_agenda<T>(st: &ExecucoesState, t: T) -> Vec<String>
where
    T: chrono::Datelike + chrono::Timelike,
{
    let minuto = format!(
        "{:04}{:02}{:02}{:02}{:02}",
        t.year(),
        t.month(),
        t.day(),
        t.hour(),
        t.minute()
    );
    let mut disparados = vec![];
    for fl in st.areas.fluxos.todos_os_tenants() {
        disparados.extend(disparar_agenda_de(st, &fl, &t, &minuto));
    }
    disparados
}

fn disparar_agenda_de<T>(st: &ExecucoesState, fl: &Fluxos, t: &T, minuto: &str) -> Vec<String>
where
    T: chrono::Datelike + chrono::Timelike,
{
    let mut disparados = vec![];
    for f in fl.listar() {
        let Some(expr) = f.agenda.as_deref() else {
            continue;
        };
        let Ok(c) = Cron::ler(expr) else { continue };
        if !c.casa(t) {
            continue;
        }
        let chave = format!("{}|{}", fl.dir.display(), f.id);
        if fl.disparos.get(&chave).is_some_and(|m| *m == minuto) {
            continue;
        }
        fl.disparos.insert(chave, minuto.to_string());
        let entradas = f.entradas_agenda.clone().unwrap_or_else(|| json!({}));
        let id = f.id.clone();
        let quem = fl.em_nome_do_dono(&id);
        let (eid, _) = lancar(st, fl.clone(), f, entradas, "agenda", quem);
        tracing::info!(fluxo = %id, execucao = %eid, "fluxo disparado pela agenda");
        disparados.push(id);
    }
    disparados
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/fluxos", get(get_lista).post(post_fluxo))
        .route("/fluxos/esquemas", get(get_esquemas))
        .route("/fluxos/ferramentas", get(get_ferramentas))
        .route("/fluxos/validar", post(post_validar))
        .route("/fluxos/importar", post(post_importar))
        .route(
            "/fluxos/:id",
            get(get_fluxo).put(put_fluxo).delete(delete_fluxo),
        )
        .route("/fluxos/:id/versoes", get(get_versoes))
        .route("/fluxos/:id/exportar", get(get_exportar))
        .route("/fluxos/:id/executar", post(post_executar))
        .route("/fluxos/:id/gatilho/:segredo", post(post_gatilho))
        .route("/fluxos/:id/execucoes", get(get_execucoes))
        .route("/fluxos/:id/execucoes/:eid", get(get_execucao))
        .route("/fluxos/:id/execucoes/:eid/eventos", get(get_eventos))
        .route("/fluxos/:id/execucoes/:eid/cancelar", post(post_cancelar))
        .route("/fluxos/:id/execucoes/:eid/continuar", post(post_continuar))
        .route("/fluxos/:id/api", get(get_api))
}

fn sem_permissao() -> Response {
    problema_simples(
        StatusCode::FORBIDDEN,
        "sem-permissao",
        "Sem permissão",
        "seu papel não permite mexer neste fluxo".to_string(),
    )
}

/// Para mudar ou apagar: o fluxo é do tenant (senão 404) e quem pede pode mexer (senão 403).
#[allow(
    clippy::result_large_err,
    reason = "o Err já é a resposta HTTP pronta, devolvida uma vez"
)]
fn pode_mexer(fl: &Fluxos, quem: &Identidade, id: &str) -> Result<(), Response> {
    match fl.dono(id) {
        None => Err(nao_achou(id)),
        Some(d) if quem.pode_alterar(&quem.tenant, &d) => Ok(()),
        Some(_) => Err(sem_permissao()),
    }
}

fn nao_achou(id: &str) -> Response {
    problema_simples(
        StatusCode::NOT_FOUND,
        "fluxo-inexistente",
        "Fluxo não encontrado",
        format!("não há fluxo {id}"),
    )
}

fn invalido(status: StatusCode, detalhe: Value) -> Response {
    let mut v = json!({
        "type": "https://zylos.dev/problemas/fluxo-invalido",
        "title": "Fluxo inválido",
        "status": status.as_u16(),
    });
    if let Some(o) = detalhe.as_object() {
        for (k, x) in o {
            v[k] = x.clone();
        }
    }
    (status, Json(v)).into_response()
}

fn ler_fluxo(corpo: Value) -> Result<Fluxo, Box<Response>> {
    serde_json::from_value(corpo).map_err(|e| {
        Box::new(invalido(
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({"problemas": [{"mensagem": e.to_string()}]}),
        ))
    })
}

/// O fluxo com o que o cockpit precisa: resumo e endereço do webhook.
fn com_extras(fl: &Fluxos, f: &Fluxo, quem: &Identidade) -> Value {
    let mut v = serde_json::to_value(f).unwrap_or_default();
    if f.webhook {
        if let Some(s) = fl.segredo(&f.id) {
            let segredo = if quem.pode_executar() {
                s
            } else {
                "<segredo>".to_string()
            };
            v["webhook_caminho"] = json!(format!("/api/v1/fluxos/{}/gatilho/{segredo}", f.id));
        }
    }
    v["resumo"] = zylos_fluxos::resumo(f);
    v
}

async fn get_lista(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    let l: Vec<Value> = fl.listar().iter().map(zylos_fluxos::resumo).collect();
    Json(json!({"fluxos": l})).into_response()
}

async fn get_esquemas() -> Response {
    Json(zylos_fluxos::esquemas()).into_response()
}

/// As ferramentas do registro como blocos `ferramenta` prontos para a paleta do editor.
async fn get_ferramentas(State(st): State<ExecucoesState>, _quem: Identidade) -> Response {
    let mut defs = st
        .ferramentas
        .read()
        .map(|r| r.definicoes())
        .unwrap_or_default();
    defs.sort_by(|a, b| a.nome.cmp(&b.nome));
    let blocos: Vec<Value> = defs
        .into_iter()
        .map(|d| {
            json!({
                "nome": d.nome,
                "descricao": d.descricao,
                "esquema": d.esquema,
                "bloco": {"tipo": "ferramenta", "config": {"ferramenta": d.nome, "argumentos": {}}},
            })
        })
        .collect();
    Json(json!({"ferramentas": blocos})).into_response()
}

async fn post_validar(Json(corpo): Json<Value>) -> Response {
    match ler_fluxo(corpo) {
        Err(r) => *r,
        Ok(f) => {
            let p = zylos_fluxos::validar(&f);
            Json(json!({
                "valido": p.is_empty(),
                "problemas": p,
                "avisos": zylos_fluxos::avisos(&f),
                "dag": zylos_fluxos::para_dag(&f)
            }))
            .into_response()
        }
    }
}

async fn post_fluxo(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(corpo): Json<Value>,
) -> Response {
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    let f = match ler_fluxo(corpo) {
        Ok(f) => f,
        Err(r) => return *r,
    };
    if !quem.pode_executar() {
        return sem_permissao();
    }
    match fl.gravar(f, true, &quem.dono) {
        Ok(f) => (StatusCode::CREATED, Json(com_extras(&fl, &f, &quem))).into_response(),
        Err((s, d)) => invalido(s, d),
    }
}

async fn put_fluxo(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(mut corpo): Json<Value>,
) -> Response {
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    if corpo.get("id").is_none() {
        corpo["id"] = json!(id);
    }
    let f = match ler_fluxo(corpo) {
        Ok(f) => f,
        Err(r) => return *r,
    };
    if f.id != id {
        return invalido(
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({"problemas": [{"mensagem": "o id do corpo não é o do caminho"}]}),
        );
    }
    if let Err(r) = pode_mexer(&fl, &quem, &id) {
        return r;
    }
    match fl.gravar(f, false, &quem.dono) {
        Ok(f) => Json(com_extras(&fl, &f, &quem)).into_response(),
        Err((StatusCode::NOT_FOUND, _)) => nao_achou(&id),
        Err((s, d)) => invalido(s, d),
    }
}

#[derive(Deserialize)]
struct QualVersao {
    #[serde(default)]
    versao: Option<u32>,
}

async fn get_fluxo(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Query(q): Query<QualVersao>,
) -> Response {
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    match fl.ler(&id, q.versao) {
        Some(f) => Json(com_extras(&fl, &f, &quem)).into_response(),
        None => nao_achou(&id),
    }
}

async fn delete_fluxo(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    if let Err(r) = pode_mexer(&fl, &quem, &id) {
        return r;
    }
    if fl.apagar(&id) {
        StatusCode::NO_CONTENT.into_response()
    } else {
        nao_achou(&id)
    }
}

async fn get_versoes(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    let ns = fl.numeros(&id);
    if ns.is_empty() {
        return nao_achou(&id);
    }
    let v: Vec<Value> = ns
        .iter()
        .rev()
        .filter_map(|n| {
            let f = fl.ler(&id, Some(*n))?;
            let quando = std::fs::metadata(fl.dir.join(&id).join(format!("v{n}.json")))
                .and_then(|m| m.modified())
                .ok()
                .map(|t| chrono::DateTime::<chrono::Utc>::from(t).to_rfc3339());
            Some(json!({"versao": n, "nome": f.nome, "blocos": f.nos.len(), "gravado_em": quando}))
        })
        .collect();
    Json(json!({"versoes": v})).into_response()
}

#[derive(Deserialize)]
struct Formato {
    #[serde(default)]
    formato: Option<String>,
    #[serde(default)]
    versao: Option<u32>,
}

async fn get_exportar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Query(q): Query<Formato>,
) -> Response {
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    let Some(mut f) = fl.ler(&id, q.versao) else {
        return nao_achou(&id);
    };
    f.versao = 0;
    match q.formato.as_deref().unwrap_or("toml") {
        "json" => Json(serde_json::to_value(&f).unwrap_or_default()).into_response(),
        "toml" => match zylos_fluxos::para_toml(&f) {
            Ok(t) => (
                [
                    (
                        header::CONTENT_TYPE,
                        "application/toml; charset=utf-8".to_string(),
                    ),
                    (
                        header::CONTENT_DISPOSITION,
                        format!("attachment; filename=\"{id}.fluxo.toml\""),
                    ),
                ],
                t,
            )
                .into_response(),
            Err(e) => problema_simples(
                StatusCode::INTERNAL_SERVER_ERROR,
                "exportacao-falhou",
                "Exportação falhou",
                e,
            ),
        },
        outro => problema_simples(
            StatusCode::BAD_REQUEST,
            "formato-desconhecido",
            "Formato desconhecido",
            format!("formato {outro}: use toml ou json"),
        ),
    }
}

#[derive(Deserialize)]
struct PedidoImportar {
    /// `toml`, `json` ou `langflow` (padrão: descobre pelo conteúdo).
    #[serde(default)]
    formato: Option<String>,
    conteudo: Value,
    /// Troca o id (útil para importar duas vezes o mesmo arquivo).
    #[serde(default)]
    id: Option<String>,
    /// Grava como fluxo novo (padrão) ou só devolve a conversão.
    #[serde(default = "sim")]
    gravar: bool,
}

fn sim() -> bool {
    true
}

async fn post_importar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(p): Json<PedidoImportar>,
) -> Response {
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    let erro = |m: String| {
        invalido(
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({"problemas": [{"mensagem": m}]}),
        )
    };
    let conteudo = match &p.conteudo {
        Value::String(s) => match p.formato.as_deref() {
            Some("toml") => Value::String(s.clone()),
            _ => serde_json::from_str(s).unwrap_or_else(|_| Value::String(s.clone())),
        },
        v => v.clone(),
    };
    let formato = p.formato.clone().unwrap_or_else(|| match &conteudo {
        Value::String(_) => "toml".into(),
        v if v.get("data").is_some_and(|d| d.get("nodes").is_some()) => "langflow".into(),
        _ => "json".into(),
    });
    let id_padrao = p.id.clone().unwrap_or_else(|| "importado".into());
    let mut bots: Vec<zylos_fluxos::langflow::BotImportado> = Vec::new();
    let (mut f, mut avisos) = match (formato.as_str(), &conteudo) {
        ("toml", Value::String(s)) => match zylos_fluxos::de_toml(s) {
            Ok(f) => (f, vec![]),
            Err(e) => return erro(e),
        },
        ("json", v) => match serde_json::from_value::<Fluxo>(v.clone()) {
            Ok(f) => (f, vec![]),
            Err(e) => return erro(e.to_string()),
        },
        ("langflow", v) => match zylos_fluxos::langflow::importar_completo(v, &id_padrao) {
            Ok(x) => {
                bots = x.bots;
                (x.fluxo, x.avisos)
            }
            Err(e) => return erro(e),
        },
        (outro, _) => return erro(format!("formato {outro}: use toml, json ou langflow")),
    };
    if let Some(id) = &p.id {
        f.id = id.clone();
    }
    let problemas = zylos_fluxos::validar(&f);
    if !p.gravar || !problemas.is_empty() {
        let s = if problemas.is_empty() {
            StatusCode::OK
        } else {
            StatusCode::UNPROCESSABLE_ENTITY
        };
        return (
            s,
            Json(json!({"fluxo": f, "avisos": avisos, "problemas": problemas, "gravado": false, "bots": bots})),
        )
            .into_response();
    }
    if !quem.pode_executar() {
        return sem_permissao();
    }
    // F25.1b: cada agente do langflow ganha um bot com o modelo padrão da instalação, para o
    // fluxo rodar sem ajuste. A pasta de bots é da instalação: só quem a administra cria.
    let mut criados = Vec::new();
    if !bots.is_empty() {
        if quem.administra_a_instalacao() {
            let cfg = st.cfg.clone();
            let lista = bots.clone();
            match tokio::task::spawn_blocking(move || criar_bots(&cfg, &lista)).await {
                Ok((c, mut a)) => {
                    criados = c;
                    avisos.append(&mut a);
                }
                Err(_) => avisos.push("não consegui criar os bots dos agentes".into()),
            }
        } else {
            avisos.push(format!(
                "os blocos agente usam os bots {}; peça a quem administra a instalação para importar, ou troque o bot de cada bloco",
                bots.iter().map(|b| b.nome.as_str()).collect::<Vec<_>>().join(", ")
            ));
        }
    }
    match fl.gravar(f, true, &quem.dono) {
        Ok(f) => (
            StatusCode::CREATED,
            Json(json!({"fluxo": com_extras(&fl, &f, &quem), "avisos": avisos, "problemas": [], "gravado": true, "bots": bots, "bots_criados": criados})),
        )
            .into_response(),
        Err((s, d)) => invalido(s, d),
    }
}

/// Grava a pasta de cada bot importado do langflow (`provedor = "padrao"`). Não mexe num bot
/// que já existe. Devolve (criados, avisos).
fn criar_bots(
    cfg: &zylos_pensar::Config,
    bots: &[zylos_fluxos::langflow::BotImportado],
) -> (Vec<String>, Vec<String>) {
    let (mut criados, mut avisos) = (Vec::new(), Vec::new());
    if !matches!(zylos_pensar::modelo_padrao(cfg), Ok(Some(_))) {
        avisos.push(
            "não há modelo padrão na instalação: escolha um em Provedores para os bots do fluxo rodarem"
                .into(),
        );
    }
    let aspas = |s: &str| serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into());
    for b in bots {
        if !zylos_pensar::bots::nome_valido(&b.nome) {
            continue;
        }
        let pasta = cfg.pasta_bots.join(&b.nome);
        if pasta.join("bot.toml").exists() {
            avisos.push(format!("o bot {} já existia e ficou como estava", b.nome));
            continue;
        }
        let permitidas: Vec<String> = b.permitidas.iter().map(|p| aspas(p)).collect();
        let toml = format!(
            "# Criado ao importar um fluxo do langflow. Ajuste à vontade.\nprovedor = \"padrao\"\nnome_exibicao = {}\n\n[ferramentas]\npermitidas = [{}]\n",
            aspas(&b.nome_exibicao),
            permitidas.join(", ")
        );
        let ok = std::fs::create_dir_all(&pasta)
            .and_then(|_| std::fs::write(pasta.join("bot.toml"), toml))
            .and_then(|_| std::fs::write(pasta.join("ALMA.md"), &b.alma));
        match ok {
            Ok(()) => criados.push(b.nome.clone()),
            Err(e) => avisos.push(format!("não criei o bot {}: {e}", b.nome)),
        }
    }
    (criados, avisos)
}

#[derive(Deserialize, Default)]
struct PedidoExecutar {
    #[serde(default)]
    entradas: Option<Value>,
    /// Espera o fim e devolve o registro completo (`200`), em vez de `202`.
    #[serde(default)]
    esperar: bool,
    #[serde(default)]
    versao: Option<u32>,
    /// Roda um nó por vez: cada um espera `POST .../execucoes/:eid/continuar`.
    #[serde(default)]
    passo_a_passo: bool,
}

async fn executar(
    st: &ExecucoesState,
    fl: Fluxos,
    f: Fluxo,
    p: PedidoExecutar,
    origem: &str,
    quem: Identidade,
) -> Response {
    let problemas = conferir(&fl, &f);
    if !problemas.is_empty() {
        return invalido(
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({"problemas": problemas}),
        );
    }
    let entradas = p.entradas.unwrap_or_else(|| json!({}));
    let (eid, fim) = lancar_com(st, fl, f, entradas, origem, quem, p.passo_a_passo);
    if p.esperar {
        return match fim.await {
            Ok(r) => Json(r).into_response(),
            Err(e) => problema_simples(
                StatusCode::INTERNAL_SERVER_ERROR,
                "execucao-falhou",
                "Execução falhou",
                e.to_string(),
            ),
        };
    }
    (StatusCode::ACCEPTED, Json(json!({"execucao_id": eid}))).into_response()
}

async fn post_executar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    corpo: Option<Json<PedidoExecutar>>,
) -> Response {
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    let p = corpo.map(|c| c.0).unwrap_or_default();
    let Some(f) = fl.ler(&id, p.versao) else {
        return nao_achou(&id);
    };
    if !quem.pode_executar() {
        return sem_permissao();
    }
    executar(&st, fl, f, p, "manual", quem).await
}

#[derive(Deserialize)]
struct Esperar {
    #[serde(default)]
    esperar: Option<bool>,
}

/// Webhook: o corpo (JSON) vira as entradas do fluxo.
async fn post_gatilho(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((id, segredo)): Path<(String, String)>,
    Query(q): Query<Esperar>,
    corpo: Option<Json<Value>>,
) -> Response {
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    let f = fl.ler(&id, None).filter(|f| f.webhook);
    let certo = fl.segredo(&id);
    let (Some(f), Some(certo)) = (f, certo) else {
        return nao_achou(&id);
    };
    if !crate::tempo_constante::iguais(certo.as_bytes(), segredo.as_bytes()) {
        return nao_achou(&id);
    }
    let p = PedidoExecutar {
        entradas: Some(corpo.map(|c| c.0).unwrap_or_else(|| json!({}))),
        esperar: q.esperar.unwrap_or(false),
        versao: None,
        passo_a_passo: false,
    };
    let dono = fl.em_nome_do_dono(&id);
    executar(&st, fl, f, p, "webhook", dono).await
}

async fn get_execucoes(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    if fl.ler(&id, None).is_none() {
        return nao_achou(&id);
    }
    let l: Vec<Value> = fl
        .execucoes(&id)
        .into_iter()
        .take(100)
        .map(|mut e| {
            if let Some(o) = e.as_object_mut() {
                o.remove("resultados");
                o.remove("nos");
            }
            e
        })
        .collect();
    Json(json!({"execucoes": l})).into_response()
}

fn execucao_inexistente(eid: &str) -> Response {
    problema_simples(
        StatusCode::NOT_FOUND,
        "execucao-inexistente",
        "Execução não encontrada",
        format!("não há execução {eid}"),
    )
}

async fn get_execucao(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((id, eid)): Path<(String, String)>,
) -> Response {
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    match fl.execucao(&id, &eid) {
        Some(mut e) => {
            e["ativo"] = json!(fl.por_nos_vivos(&eid, &mut e));
            Json(e).into_response()
        }
        None => execucao_inexistente(&eid),
    }
}

async fn post_cancelar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((id, eid)): Path<(String, String)>,
) -> Response {
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    if fl.execucao(&id, &eid).is_none() {
        return execucao_inexistente(&eid);
    }
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let ativo = fl.ativos.get(&eid).map(|a| a.cancelar.clone());
    match ativo {
        Some(c) => {
            c.cancel();
            (StatusCode::ACCEPTED, Json(json!({"cancelando": eid}))).into_response()
        }
        None => (
            StatusCode::CONFLICT,
            Json(json!({"erro": "a execução já terminou"})),
        )
            .into_response(),
    }
}

/// Passo a passo: libera o próximo nó (ou `nos` nós) da execução.
async fn post_continuar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((id, eid)): Path<(String, String)>,
    corpo: Option<Json<Value>>,
) -> Response {
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    if fl.execucao(&id, &eid).is_none() {
        return execucao_inexistente(&eid);
    }
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let nos = corpo
        .and_then(|c| c.0.get("nos").and_then(Value::as_u64))
        .unwrap_or(1)
        .clamp(1, 1000) as usize;
    let passo = fl.ativos.get(&eid).map(|a| a.passo.clone());
    match passo {
        Some(Some(s)) => {
            s.add_permits(nos);
            (
                StatusCode::ACCEPTED,
                Json(json!({"continuando": eid, "nos": nos})),
            )
                .into_response()
        }
        Some(None) => (
            StatusCode::CONFLICT,
            Json(json!({"erro": "a execução não está no passo a passo"})),
        )
            .into_response(),
        None => (
            StatusCode::CONFLICT,
            Json(json!({"erro": "a execução já terminou"})),
        )
            .into_response(),
    }
}

/// O fluxo como API (F25.1b): as entradas que ele espera, as saídas e como chamar (curl).
async fn get_api(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Query(q): Query<Formato>,
) -> Response {
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    let Some(f) = fl.ler(&id, None) else {
        return nao_achou(&id);
    };
    let doc = documentar_api(&fl, &f, &quem);
    if q.formato.as_deref() == Some("html") {
        return Html(api_em_html(&doc)).into_response();
    }
    Json(doc).into_response()
}

/// A descrição da API do fluxo, com exemplos prontos.
fn documentar_api(fl: &Fluxos, f: &Fluxo, quem: &Identidade) -> Value {
    use zylos_fluxos::TipoNo;
    let entradas: Vec<Value> = f
        .nos
        .iter()
        .filter(|n| n.tipo == TipoNo::Entrada)
        .map(|n| json!({"nome": n.id, "padrao": n.config.get("padrao")}))
        .collect();
    let saidas: Vec<&str> = f
        .nos
        .iter()
        .filter(|n| n.tipo == TipoNo::Saida)
        .map(|n| n.id.as_str())
        .collect();
    let exemplo: serde_json::Map<String, Value> = entradas
        .iter()
        .filter_map(|e| {
            let nome = e["nome"].as_str()?;
            let v = e["padrao"].clone();
            Some((nome.to_string(), if v.is_null() { json!("...") } else { v }))
        })
        .collect();
    let corpo = json!({"entradas": exemplo, "esperar": true});
    let base = "http://127.0.0.1:8080/api/v1";
    let executar = format!(
        "curl -X POST {base}/fluxos/{}/executar \\\n  -H \"Authorization: Bearer $ZYLOS_TOKEN\" \\\n  -H \"Content-Type: application/json\" \\\n  -d '{}'",
        f.id, corpo
    );
    let mut doc = json!({
        "fluxo": f.id,
        "nome": f.nome,
        "versao": f.versao,
        "entradas": entradas,
        "saidas": saidas,
        "executar": {
            "metodo": "POST",
            "caminho": format!("/api/v1/fluxos/{}/executar", f.id),
            "corpo": corpo,
            "resposta": "com esperar=true, 200 com {situacao, saidas, erro?}; sem, 202 com {execucao_id}",
            "curl": executar,
        },
        "eventos": format!("/api/v1/fluxos/{}/execucoes/{{execucao_id}}/eventos", f.id),
    });
    if f.webhook {
        if let Some(s) = fl.segredo(&f.id) {
            let segredo = if quem.pode_executar() {
                s
            } else {
                "<segredo>".to_string()
            };
            let caminho = format!("/api/v1/fluxos/{}/gatilho/{segredo}", f.id);
            doc["webhook"] = json!({
                "metodo": "POST",
                "caminho": caminho,
                "corpo": Value::Object(exemplo.clone()),
                "observacao": "sem token: o segredo do caminho é a chave; ?esperar=true espera o fim",
                "curl": format!(
                    "curl -X POST \"http://127.0.0.1:8080{caminho}?esperar=true\" \\\n  -H \"Content-Type: application/json\" \\\n  -d '{}'",
                    Value::Object(exemplo)
                ),
            });
        }
    }
    doc
}

fn escapar_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn api_em_html(doc: &Value) -> String {
    let t = |v: &Value| escapar_html(v.as_str().unwrap_or_default());
    let mut h = format!(
        "<!doctype html><meta charset=utf-8><title>API do fluxo {}</title>\
         <style>body{{font-family:system-ui;max-width:52rem;margin:2rem auto;padding:0 1rem}}\
         pre{{background:#f4f4f5;padding:1rem;overflow:auto}}</style>\
         <h1>{}</h1><p>Fluxo <code>{}</code>, versão {}.</p><h2>Entradas</h2><ul>",
        t(&doc["fluxo"]),
        t(&doc["nome"]),
        t(&doc["fluxo"]),
        doc["versao"]
    );
    for e in doc["entradas"].as_array().into_iter().flatten() {
        h.push_str(&format!("<li><code>{}</code></li>", t(&e["nome"])));
    }
    h.push_str("</ul><h2>Executar</h2><pre>");
    h.push_str(&t(&doc["executar"]["curl"]));
    h.push_str("</pre>");
    if doc.get("webhook").is_some() {
        h.push_str("<h2>Webhook</h2><pre>");
        h.push_str(&t(&doc["webhook"]["curl"]));
        h.push_str("</pre>");
    }
    h.push_str(&format!(
        "<h2>Eventos ao vivo (SSE)</h2><pre>{}</pre>",
        t(&doc["eventos"])
    ));
    h
}

/// Eventos ao vivo: `estado` (o registro atual), `inicio`, `no` (um por mudança) e `fim`.
async fn get_eventos(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((id, eid)): Path<(String, String)>,
) -> Response {
    let fl = st.areas.fluxos.do_tenant(&quem.tenant);
    let rx = fl.ativos.get(&eid).map(|a| a.eventos.subscribe());
    let Some(mut e) = fl.execucao(&id, &eid) else {
        return execucao_inexistente(&eid);
    };
    let terminado = e["situacao"] != "rodando";
    // Depois do `subscribe`: o que mudou antes vem aqui; o que mudar depois, pelo canal.
    if !terminado {
        fl.por_nos_vivos(&eid, &mut e);
    }
    let fluxo = async_stream::stream! {
        yield Ok::<_, Infallible>(Event::default().event("estado").data(e.to_string()));
        if let (false, Some(mut rx)) = (terminado, rx) {
            loop {
                match rx.recv().await {
                    Ok(v) => {
                        let tipo = v["tipo"].as_str().unwrap_or("evento").to_string();
                        let fim = tipo == "fim";
                        yield Ok(Event::default().event(tipo).data(v.to_string()));
                        if fim {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(_) => break,
                }
            }
        }
    };
    Sse::new(fluxo)
        .keep_alive(KeepAlive::default())
        .into_response()
}
