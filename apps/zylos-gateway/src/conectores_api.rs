//! Conectores prontos (85.11): ligar um serviço do catálogo sem editar o `mcp.toml`.
//!
//! - `GET    /api/v1/conectores` → o catálogo, o estado de cada serviço e quantas ações dele leem,
//!   escrevem e apagam
//! - `POST   /api/v1/conectores/:id` → conecta; se o serviço pede login, devolve o endereço para a
//!   pessoa abrir e o código que ela digita no fim
//! - `DELETE /api/v1/conectores/:id` → desconecta e esquece o login
//!
//! O serviço só entra no `mcp.toml` depois do login feito. O endereço de login e o código só saem
//! na resposta do `POST`, nunca em log.

use std::sync::{Mutex, PoisonError};

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::Serialize;
use serde_json::{json, Value};
use tokio::sync::oneshot;
use zylos_ferramentas::conectores::{achar, catalogo, Conector, TipoAcao};
use zylos_ferramentas::mcp::{ArquivoMcp, ConfigServidor};
use zylos_ferramentas::mcp_oauth::{self, Metadados, OpcoesLogin};

use crate::execucoes_api::ExecucoesState;
use crate::ferramentas_api::{alterar_arquivo, caminho, problema, recarregar, StatusServidor};
use crate::identidade::IdentidadeAdmin;

/// Um login em andamento, ou o motivo de ele não ter dado certo.
pub enum Login {
    Andando(tokio::task::AbortHandle),
    Falhou(String),
}

/// O que a pessoa precisa para fazer o login.
#[derive(Debug, Serialize)]
pub struct Convite {
    pub url: String,
    pub codigo: String,
}

type Falha = (StatusCode, String);

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/conectores", get(get_conectores))
        .route(
            "/conectores/:id",
            post(post_conector).delete(delete_conector),
        )
}

async fn ler_arquivo(st: &ExecucoesState) -> Result<ArquivoMcp, Falha> {
    let arq = caminho(st);
    tokio::task::spawn_blocking(move || ArquivoMcp::ler(&arq))
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))
}

fn e_do_conector(s: &ConfigServidor, c: &Conector) -> bool {
    s.nome == c.id && s.url.as_deref() == Some(c.url.as_str())
}

/// (estado, motivo da falha) de um conector.
fn estado(
    login: Option<&Login>,
    no_arquivo: bool,
    status: Option<&StatusServidor>,
) -> (&'static str, Option<String>) {
    match login {
        Some(Login::Andando(t)) if t.is_finished() => {
            return ("falha", Some("o login parou no meio".into()))
        }
        Some(Login::Andando(_)) => return ("entrando", None),
        Some(Login::Falhou(motivo)) => return ("falha", Some(motivo.clone())),
        None => {}
    }
    if !no_arquivo {
        return ("desligado", None);
    }
    match status {
        Some(s) if s.conectado => ("ligado", None),
        Some(s) => ("falha", s.falha.clone()),
        None => ("falha", Some("ainda não conectou".into())),
    }
}

/// Quantas ações do conector leem, escrevem e apagam.
fn acoes(st: &ExecucoesState, c: &Conector) -> Value {
    let e_dele = |n: &str| match &c.direto {
        Some(d) => n == d.ferramenta,
        None => n.starts_with(&format!("mcp.{}.", c.id)),
    };
    let (mut le, mut escreve, mut apaga) = (0, 0, 0);
    if let Ok(r) = st.ferramentas.read() {
        for p in r.nomes().filter(|n| e_dele(n)).filter_map(|n| r.perfil(n)) {
            match TipoAcao::from(p.efeito) {
                TipoAcao::Le => le += 1,
                TipoAcao::Escreve => escreve += 1,
                TipoAcao::Apaga => apaga += 1,
            }
        }
    }
    json!({"le": le, "escreve": escreve, "apaga": apaga})
}

async fn get_conectores(State(st): State<ExecucoesState>, _quem: IdentidadeAdmin) -> Response {
    let arquivo = match ler_arquivo(&st).await {
        Ok(a) => a,
        Err((s, e)) => return problema(s, e),
    };
    let mcp = st.mcp.read().unwrap_or_else(PoisonError::into_inner);
    let lista: Vec<Value> = catalogo()
        .iter()
        .map(|c| {
            let login = mcp.logins.get(&c.id);
            let (estado, falha) = if c.direto.is_some() {
                match estado(login, false, None) {
                    ("desligado", _) if mcp_oauth::ler(&c.id).is_some() => ("ligado", None),
                    e => e,
                }
            } else {
                let no_arquivo = arquivo
                    .servidores
                    .iter()
                    .any(|s| s.ligado && e_do_conector(s, c));
                estado(login, no_arquivo, mcp.status.get(&c.id))
            };
            let mut v = json!(c);
            v["estado"] = json!(estado);
            v["falha"] = json!(falha);
            v["acoes"] = acoes(&st, c);
            v
        })
        .collect();
    Json(json!({ "conectores": lista })).into_response()
}

/// Põe o conector no `mcp.toml` (ou religa o que já estava lá) e conecta.
async fn ligar(st: &ExecucoesState, c: &Conector) -> Result<(), Falha> {
    let novo = c.servidor();
    alterar_arquivo(st, move |a| {
        match a.servidores.iter_mut().find(|s| s.nome == novo.nome) {
            Some(s) => s.ligado = true,
            None => a.servidores.push(novo),
        }
        Ok(())
    })
    .await?;
    recarregar(st)
        .await
        .map(drop)
        .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))
}

fn anotar_login(st: &ExecucoesState, id: &str, login: Option<Login>) {
    let mut mcp = st.mcp.write().unwrap_or_else(PoisonError::into_inner);
    let antigo = match login {
        Some(l) => mcp.logins.insert(id.to_string(), l),
        None => mcp.logins.remove(id),
    };
    if let Some(Login::Andando(t)) = antigo {
        t.abort();
    }
}

/// Conecta um serviço. `Some` = falta a pessoa fazer o login no navegador; o resto acontece
/// sozinho quando ela terminar.
pub async fn conectar(st: &ExecucoesState, c: &Conector) -> Result<Option<Convite>, Falha> {
    let arquivo = ler_arquivo(st).await?;
    if arquivo
        .servidores
        .iter()
        .any(|s| s.nome == c.id && !e_do_conector(s, c))
    {
        return Err((
            StatusCode::CONFLICT,
            format!("o mcp.toml já tem um servidor {} com outro endereço", c.id),
        ));
    }
    if !c.login {
        ligar(st, c).await?;
        return Ok(None);
    }
    let (mandar, receber) = oneshot::channel();
    // A tarefa só começa depois de anotada: assim ela nunca termina antes de existir na lista.
    let (comecar, comecou) = oneshot::channel::<()>();
    let (st2, c2) = (st.clone(), c.clone());
    let tarefa = tokio::spawn(async move {
        if comecou.await.is_err() {
            return;
        }
        let motivo = fazer_login(&st2, &c2, mandar).await.err();
        let mut mcp = st2.mcp.write().unwrap_or_else(PoisonError::into_inner);
        match motivo {
            Some(m) => mcp.logins.insert(c2.id.clone(), Login::Falhou(m)),
            None => mcp.logins.remove(&c2.id),
        };
    });
    anotar_login(st, &c.id, Some(Login::Andando(tarefa.abort_handle())));
    let _ = comecar.send(());
    if let Ok(convite) = receber.await {
        return Ok(Some(convite));
    }
    // O login acabou antes de abrir a página: espera a tarefa anotar o motivo.
    let _ = tarefa.await;
    let mcp = st.mcp.read().unwrap_or_else(PoisonError::into_inner);
    let motivo = match mcp.logins.get(&c.id) {
        Some(Login::Falhou(m)) => m.clone(),
        _ => "o login foi interrompido".to_string(),
    };
    Err((StatusCode::BAD_GATEWAY, motivo))
}

/// O cliente OAuth da pessoa: um arquivo do serviço ou, em `cofre:NOME`, o id guardado no cofre.
async fn cliente_do_direto(
    st: &ExecucoesState,
    cliente: &str,
) -> Result<(String, Option<String>), String> {
    let Some(nome) = cliente.strip_prefix("cofre:") else {
        return mcp_oauth::ler_cliente_arquivo(&mcp_oauth::expandir_casa(cliente));
    };
    // Só o dono da instalação chega aqui (`IdentidadeAdmin`).
    let tenant = zylos_agente::TENANT_LOCAL;
    let cofres = st.seguranca.cofres.clone();
    let cofre = tokio::task::spawn_blocking(move || cofres.valores(tenant))
        .await
        .map_err(|e| e.to_string())??;
    crate::execucoes_api::segredos_da_execucao(tenant, &cofre)
        .valor(nome)
        .map(|id| (id.trim().to_string(), None))
        .ok_or_else(|| format!("falta {nome} em Preferências → Cofre"))
}

async fn fazer_login(
    st: &ExecucoesState,
    c: &Conector,
    mandar: oneshot::Sender<Convite>,
) -> Result<(), String> {
    let mut opcoes = OpcoesLogin {
        escopos: c.escopos.clone(),
        ..Default::default()
    };
    // `entrar` mostra o código antes de abrir o endereço.
    let codigo = Mutex::new(String::new());
    let mandar = Mutex::new(Some(mandar));
    let abrir = |url: &str| {
        let mandar = mandar.lock().unwrap_or_else(PoisonError::into_inner).take();
        let Some(mandar) = mandar else { return };
        let codigo = codigo
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let _ = mandar.send(Convite {
            url: url.to_string(),
            codigo,
        });
    };
    let mostrar = |c: &str| {
        *codigo.lock().unwrap_or_else(PoisonError::into_inner) = c.to_string();
    };
    if let Some(d) = &c.direto {
        let (id, segredo) = cliente_do_direto(st, &d.cliente)
            .await
            .map_err(|e| format!("{e}. {}", d.guia))?;
        opcoes.client_id = Some(id);
        opcoes.client_secret = segredo;
        opcoes.extras = d.extras.clone().into_iter().collect();
        let meta = Metadados {
            authorization_endpoint: d.autorizacao.clone(),
            token_endpoint: d.token.clone(),
            registration_endpoint: None,
            aceita_ficha: false,
            escopos: Vec::new(),
            issuer: None,
        };
        return mcp_oauth::entrar_em(&c.id, &meta, "", &opcoes, abrir, mostrar)
            .await
            .map(drop);
    }
    mcp_oauth::entrar(&c.id, &c.url, &opcoes, abrir, mostrar).await?;
    ligar(st, c).await.map_err(|(_, e)| e)
}

async fn post_conector(
    State(st): State<ExecucoesState>,
    _quem: IdentidadeAdmin,
    Path(id): Path<String>,
) -> Response {
    let Some(c) = achar(&id) else {
        return problema(StatusCode::NOT_FOUND, format!("não há conector {id}"));
    };
    match conectar(&st, c).await {
        Ok(convite) => Json(json!({ "login": convite })).into_response(),
        Err((s, e)) => problema(s, e),
    }
}

/// Tira o conector do `mcp.toml` e esquece o login.
pub async fn desconectar(st: &ExecucoesState, c: &Conector) -> Result<(), Falha> {
    anotar_login(st, &c.id, None);
    // O login sai primeiro: se isso falhar, o serviço continua aparecendo como ligado.
    let id = c.id.clone();
    tokio::task::spawn_blocking(move || mcp_oauth::apagar(&id))
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let c2 = c.clone();
    alterar_arquivo(st, move |a| {
        a.servidores.retain(|s| !e_do_conector(s, &c2));
        Ok(())
    })
    .await?;
    recarregar(st)
        .await
        .map(drop)
        .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))
}

async fn delete_conector(
    State(st): State<ExecucoesState>,
    _quem: IdentidadeAdmin,
    Path(id): Path<String>,
) -> Response {
    let Some(c) = achar(&id) else {
        return problema(StatusCode::NOT_FOUND, format!("não há conector {id}"));
    };
    match desconectar(&st, c).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err((s, e)) => problema(s, e),
    }
}
