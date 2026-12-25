//! F32.13: rotas dos terminais vivos no daemon (`/terminais`).
//!
//! O daemon é o dono dos PTYs (`zylos_terminais::Gerente`): fechar a janela não mata o
//! terminal. As rotas ficam sob a mesma trava "só desta máquina" do `/estado`. Por
//! segurança, só abrem programas da lista `terminais_programas` da configuração e não
//! aceitam variáveis de ambiente.
//!
//! Rascunho: Sonnet 5.5 via GhostCLI.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::task;
use zylos_terminais::{Gerente, Info, Pedido, Resultado};

/// Teto de bytes por leitura da saída.
const MAX_LEITURA: usize = 1024 * 1024;
/// Teto do texto enviado ao terminal numa chamada.
const MAX_ENTRADA: usize = 64 * 1024;

/// Estado das rotas: o gerente dos terminais e os programas permitidos.
#[derive(Clone)]
pub struct EstadoTerminais {
    pub gerente: Arc<Gerente>,
    pub permitidos: Arc<Vec<String>>,
}

type Falha = (StatusCode, Json<Value>);

/// Nome do programa sem pasta e sem extensão, minúsculo.
fn base(programa: &str) -> String {
    let nome = programa.rsplit(['/', '\\']).next().unwrap_or(programa);
    let sem_ext = match nome.rfind('.') {
        Some(i) if i > 0 => &nome[..i],
        _ => nome,
    };
    sem_ext.to_lowercase()
}

/// Resposta de erro `{"erro": ...}`.
fn erro(status: StatusCode, msg: impl Into<String>) -> Falha {
    (status, Json(json!({ "erro": msg.into() })))
}

fn interno(e: impl std::fmt::Display) -> Falha {
    erro(
        StatusCode::INTERNAL_SERVER_ERROR,
        format!("falha interna: {e}"),
    )
}

fn sem_terminal(id: &str) -> Falha {
    erro(StatusCode::NOT_FOUND, format!("sem terminal {id}"))
}

#[derive(Deserialize)]
struct CorpoAbrir {
    programa: String,
    #[serde(default)]
    args: Vec<String>,
    pasta: String,
    #[serde(default = "padrao_linhas")]
    linhas: u16,
    #[serde(default = "padrao_colunas")]
    colunas: u16,
}

fn padrao_linhas() -> u16 {
    30
}
fn padrao_colunas() -> u16 {
    120
}

#[derive(Deserialize)]
struct ConsultaSaida {
    #[serde(default)]
    desde: u64,
    #[serde(default = "padrao_max")]
    max: usize,
}

fn padrao_max() -> usize {
    65536
}

#[derive(Deserialize)]
struct CorpoEntrada {
    texto: String,
}

#[derive(Deserialize)]
struct CorpoRodar {
    comando: String,
    #[serde(default)]
    prazo_s: Option<u64>,
}

#[derive(Deserialize)]
struct CorpoTamanho {
    linhas: u16,
    colunas: u16,
}

/// Rotas (montadas pelo main sob a trava "só desta máquina").
pub fn rotas(e: EstadoTerminais) -> Router {
    Router::new()
        .route("/terminais", get(listar).post(abrir))
        .route("/terminais/:id", axum::routing::delete(fechar))
        .route("/terminais/:id/saida", get(saida))
        .route("/terminais/:id/entrada", post(entrada))
        .route("/terminais/:id/tamanho", post(tamanho))
        .route("/terminais/:id/visto", post(visto))
        .route("/terminais/:id/rodar", post(rodar))
        .with_state(e)
}

async fn listar(State(e): State<EstadoTerminais>) -> Json<Vec<Info>> {
    Json(e.gerente.listar())
}

async fn abrir(
    State(e): State<EstadoTerminais>,
    Json(c): Json<CorpoAbrir>,
) -> Result<(StatusCode, Json<Info>), Falha> {
    let b = base(&c.programa);
    // Só o nome (achado no PATH): um caminho como `/tmp/x/claude` passaria pelo nome base.
    if c.programa.contains(['/', '\\']) {
        return Err(erro(
            StatusCode::FORBIDDEN,
            format!("programa não permitido: {}", c.programa),
        ));
    }
    if !e.permitidos.iter().any(|p| p.to_lowercase() == b) {
        return Err(erro(
            StatusCode::FORBIDDEN,
            format!("programa não permitido: {b}"),
        ));
    }
    let pasta = std::path::PathBuf::from(&c.pasta);
    if !pasta.is_dir() {
        return Err(erro(
            StatusCode::BAD_REQUEST,
            format!("pasta inválida: {}", c.pasta),
        ));
    }
    let pedido = Pedido {
        programa: c.programa,
        args: c.args,
        pasta,
        env: Vec::new(),
        linhas: c.linhas,
        colunas: c.colunas,
    };
    let gerente = Arc::clone(&e.gerente);
    match task::spawn_blocking(move || gerente.abrir(pedido)).await {
        Ok(Ok(info)) => Ok((StatusCode::CREATED, Json(info))),
        Ok(Err(msg)) if msg == zylos_terminais::LIMITE_DE_TERMINAIS => {
            Err(erro(StatusCode::TOO_MANY_REQUESTS, msg))
        }
        Ok(Err(msg)) => Err(erro(StatusCode::INTERNAL_SERVER_ERROR, msg)),
        Err(e) => Err(interno(e)),
    }
}

async fn saida(
    State(e): State<EstadoTerminais>,
    Path(id): Path<String>,
    Query(q): Query<ConsultaSaida>,
) -> Result<Json<Value>, Falha> {
    let t = e.gerente.pegar(&id).ok_or_else(|| sem_terminal(&id))?;
    let (bytes, inicio, perdeu) = t.ler(q.desde, q.max.clamp(1, MAX_LEITURA));
    let proximo = inicio + bytes.len() as u64;
    Ok(Json(json!({
        "texto": String::from_utf8_lossy(&bytes),
        "inicio": inicio,
        "proximo": proximo,
        "perdeu": perdeu,
        "estado": t.info().estado,
    })))
}

async fn entrada(
    State(e): State<EstadoTerminais>,
    Path(id): Path<String>,
    Json(c): Json<CorpoEntrada>,
) -> Result<StatusCode, Falha> {
    if c.texto.len() > MAX_ENTRADA {
        return Err(erro(StatusCode::PAYLOAD_TOO_LARGE, "texto passa de 64 KiB"));
    }
    let t = e.gerente.pegar(&id).ok_or_else(|| sem_terminal(&id))?;
    let bytes = c.texto.into_bytes();
    match task::spawn_blocking(move || t.escrever(&bytes)).await {
        Ok(Ok(())) => Ok(StatusCode::NO_CONTENT),
        Ok(Err(msg)) => Err(erro(StatusCode::INTERNAL_SERVER_ERROR, msg)),
        Err(e) => Err(interno(e)),
    }
}

async fn tamanho(
    State(e): State<EstadoTerminais>,
    Path(id): Path<String>,
    Json(c): Json<CorpoTamanho>,
) -> Result<StatusCode, Falha> {
    let t = e.gerente.pegar(&id).ok_or_else(|| sem_terminal(&id))?;
    t.redimensionar(c.linhas, c.colunas)
        .map_err(|m| erro(StatusCode::INTERNAL_SERVER_ERROR, m))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn visto(
    State(e): State<EstadoTerminais>,
    Path(id): Path<String>,
) -> Result<StatusCode, Falha> {
    let gerente = Arc::clone(&e.gerente);
    match task::spawn_blocking(move || gerente.marcar_visto(&id)).await {
        Ok(Ok(())) => Ok(StatusCode::NO_CONTENT),
        Ok(Err(msg)) if msg.starts_with("sem terminal") => Err(erro(StatusCode::NOT_FOUND, msg)),
        Ok(Err(msg)) => Err(erro(StatusCode::INTERNAL_SERVER_ERROR, msg)),
        Err(e) => Err(interno(e)),
    }
}

async fn rodar(
    State(e): State<EstadoTerminais>,
    Path(id): Path<String>,
    Json(c): Json<CorpoRodar>,
) -> Result<Json<Resultado>, Falha> {
    if c.comando.len() > MAX_ENTRADA {
        return Err(erro(
            StatusCode::PAYLOAD_TOO_LARGE,
            "comando passa de 64 KiB",
        ));
    }
    let prazo_s = c.prazo_s.unwrap_or(60).clamp(1, 600);
    let t = e.gerente.pegar(&id).ok_or_else(|| sem_terminal(&id))?;
    let prazo = std::time::Duration::from_secs(prazo_s);
    match task::spawn_blocking(move || t.rodar(&c.comando, prazo)).await {
        Ok(Ok(r)) => Ok(Json(r)),
        Ok(Err(msg)) => Err(erro(StatusCode::CONFLICT, msg)),
        Err(e) => Err(interno(e)),
    }
}

async fn fechar(
    State(e): State<EstadoTerminais>,
    Path(id): Path<String>,
) -> Result<StatusCode, Falha> {
    let gerente = Arc::clone(&e.gerente);
    match task::spawn_blocking(move || gerente.fechar(&id)).await {
        Ok(Ok(())) => Ok(StatusCode::NO_CONTENT),
        Ok(Err(msg)) if msg.starts_with("sem terminal") => Err(erro(StatusCode::NOT_FOUND, msg)),
        Ok(Err(msg)) => Err(erro(StatusCode::INTERNAL_SERVER_ERROR, msg)),
        Err(e) => Err(interno(e)),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use axum::body::{to_bytes, Body};
    use axum::http::Request;
    use tower::ServiceExt;

    fn estado() -> EstadoTerminais {
        EstadoTerminais {
            gerente: Arc::new(Gerente::novo(vec![])),
            permitidos: Arc::new(vec!["sh".to_string()]),
        }
    }

    async fn chamar(
        app: &Router,
        metodo: &str,
        uri: &str,
        corpo: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut req = Request::builder().method(metodo).uri(uri);
        let body = match corpo {
            Some(v) => {
                req = req.header("content-type", "application/json");
                Body::from(v.to_string())
            }
            None => Body::empty(),
        };
        let resp = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
        let status = resp.status();
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    #[tokio::test]
    async fn rodar_em_id_desconhecido_e_404() {
        let app = rotas(estado());
        let (s, _) = chamar(
            &app,
            "POST",
            "/terminais/t-9/rodar",
            Some(json!({"comando": "echo oi"})),
        )
        .await;
        assert_eq!(s, StatusCode::NOT_FOUND);
    }

    #[test]
    fn base_tira_pasta_e_extensao() {
        assert_eq!(base("C:\\x\\Claude.EXE"), "claude");
        assert_eq!(base("/usr/bin/codex"), "codex");
    }

    #[tokio::test]
    async fn lista_vazia() {
        let app = rotas(estado());
        let (s, v) = chamar(&app, "GET", "/terminais", None).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(v, json!([]));
    }

    #[tokio::test]
    async fn programa_fora_da_lista_e_403() {
        let app = rotas(estado());
        let (s, v) = chamar(
            &app,
            "POST",
            "/terminais",
            Some(json!({"programa": "bash", "pasta": "/"})),
        )
        .await;
        assert_eq!(s, StatusCode::FORBIDDEN);
        assert_eq!(v["erro"], json!("programa não permitido: bash"));
    }

    #[tokio::test]
    async fn caminho_com_nome_permitido_e_403() {
        let app = rotas(estado());
        for programa in ["/tmp/x/sh", "..\\x\\sh"] {
            let corpo = json!({"programa": programa, "pasta": "/"});
            let (s, _) = chamar(&app, "POST", "/terminais", Some(corpo)).await;
            assert_eq!(s, StatusCode::FORBIDDEN, "{programa}");
        }
    }

    #[tokio::test]
    async fn pasta_inexistente_e_400() {
        let app = rotas(estado());
        let corpo = json!({"programa": "sh", "pasta": "/pasta-que-nao-existe-xyz"});
        let (s, _) = chamar(&app, "POST", "/terminais", Some(corpo)).await;
        assert_eq!(s, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn entrada_em_id_desconhecido_e_404() {
        let app = rotas(estado());
        let (s, _) = chamar(
            &app,
            "POST",
            "/terminais/t-9/entrada",
            Some(json!({"texto": "oi"})),
        )
        .await;
        assert_eq!(s, StatusCode::NOT_FOUND);
    }

    #[cfg(unix)]
    #[tokio::test(flavor = "multi_thread")]
    async fn abre_le_e_fecha_um_terminal() {
        let app = rotas(estado());
        let corpo = json!({"programa": "sh", "args": ["-c", "printf oi; sleep 5"], "pasta": "/"});
        let (s, info) = chamar(&app, "POST", "/terminais", Some(corpo)).await;
        assert_eq!(s, StatusCode::CREATED);
        let id = info["id"].as_str().unwrap().to_string();

        let inicio = std::time::Instant::now();
        let mut texto = String::new();
        while !texto.contains("oi") && inicio.elapsed() < std::time::Duration::from_secs(5) {
            let (s, v) = chamar(&app, "GET", &format!("/terminais/{id}/saida"), None).await;
            assert_eq!(s, StatusCode::OK);
            texto = v["texto"].as_str().unwrap_or("").to_string();
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        assert!(texto.contains("oi"), "saída sem 'oi': {texto:?}");

        let (s, _) = chamar(&app, "DELETE", &format!("/terminais/{id}"), None).await;
        assert_eq!(s, StatusCode::NO_CONTENT);
        let (s, _) = chamar(&app, "DELETE", &format!("/terminais/{id}"), None).await;
        assert_eq!(s, StatusCode::NOT_FOUND);
    }
}
