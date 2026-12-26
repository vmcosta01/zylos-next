//! Repasse para a GhostCLI: o contêiner da tarefa fala com ele e a chave fica fora do contêiner.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use axum::body::{to_bytes, Body};
use axum::extract::{Request, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};

const LIMITE_CORPO: usize = 64 * 1024 * 1024;
const CABECALHOS: [&str; 4] = [
    "content-type",
    "accept",
    "anthropic-version",
    "anthropic-beta",
];

struct Estado {
    destino: String,
    chave: String,
    /// Primeiro pedaço do endereço: a porta fica aberta para a rede do Docker, e sem ele
    /// qualquer programa da rede gastaria a chave.
    segredo: String,
    cliente: reqwest::Client,
    falhas: Arc<AtomicU32>,
}

/// O que os contêineres precisam saber, e quantos pedidos o serviço do modelo deixou de atender.
pub struct Repasse {
    pub porta: u16,
    pub segredo: String,
    falhas: Arc<AtomicU32>,
}

impl Repasse {
    pub fn falhas(&self) -> u32 {
        self.falhas.load(Ordering::Relaxed)
    }
}

pub async fn abrir(chave: String, destino: String) -> Repasse {
    let segredo = segredo();
    let falhas = Arc::new(AtomicU32::new(0));
    let estado = Arc::new(Estado {
        destino,
        chave,
        segredo: segredo.clone(),
        cliente: zylos_pensar::cliente_provedor().expect("cliente HTTP"),
        falhas: falhas.clone(),
    });
    let app = axum::Router::new().fallback(repassar).with_state(estado);
    // O Docker Desktop leva o contêiner até o localhost do Windows: lá a porta não precisa abrir
    // para a rede, nem fazer o firewall perguntar.
    let ip = if cfg!(windows) {
        "127.0.0.1"
    } else {
        "0.0.0.0"
    };
    let ouvinte = tokio::net::TcpListener::bind((ip, 0))
        .await
        .expect("abrir a porta do repasse");
    let porta = ouvinte.local_addr().expect("porta do repasse").port();
    tokio::spawn(async move { axum::serve(ouvinte, app).await });
    Repasse {
        porta,
        segredo,
        falhas,
    }
}

fn segredo() -> String {
    use std::hash::{BuildHasher, RandomState};
    let pedaco = || RandomState::new().hash_one(std::process::id());
    format!("{:016x}{:016x}", pedaco(), pedaco())
}

async fn repassar(State(e): State<Arc<Estado>>, pedido: Request) -> Response {
    let (partes, corpo) = pedido.into_parts();
    let caminho = partes
        .uri
        .path_and_query()
        .and_then(|c| c.as_str().strip_prefix('/')?.strip_prefix(&e.segredo))
        .filter(|c| c.starts_with("/v1/"));
    let Some(caminho) = caminho else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Ok(corpo) = to_bytes(corpo, LIMITE_CORPO).await else {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    };
    let mut saida = e
        .cliente
        .request(partes.method, format!("{}{caminho}", e.destino))
        .header("x-api-key", &e.chave)
        .body(corpo);
    for nome in CABECALHOS {
        if let Some(valor) = partes.headers.get(nome) {
            saida = saida.header(nome, valor);
        }
    }
    let Ok(volta) = saida.send().await else {
        e.falhas.fetch_add(1, Ordering::Relaxed);
        return StatusCode::BAD_GATEWAY.into_response();
    };
    let status = volta.status();
    if status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS {
        e.falhas.fetch_add(1, Ordering::Relaxed);
    }
    let tipo = volta.headers().get(header::CONTENT_TYPE).cloned();
    let mut r = Response::new(Body::new(reqwest::Body::from(volta)));
    *r.status_mut() = status;
    if let Some(tipo) = tipo {
        r.headers_mut().insert(header::CONTENT_TYPE, tipo);
    }
    r
}

#[cfg(test)]
mod testes {
    use super::*;

    #[tokio::test]
    async fn so_repassa_com_o_segredo_e_poe_a_chave() {
        let eco = axum::Router::new().fallback(|p: Request| async move {
            let chave = p.headers()["x-api-key"].to_str().unwrap_or("").to_string();
            format!("{} {chave}", p.uri().path())
        });
        let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("porta");
        let destino = format!("http://{}", ouvinte.local_addr().expect("endereço"));
        tokio::spawn(async move { axum::serve(ouvinte, eco).await });
        let r = abrir("a-chave".into(), destino).await;
        let base = format!("http://127.0.0.1:{}", r.porta);
        let certo = reqwest::get(format!("{base}/{}/v1/messages", r.segredo)).await;
        let texto = certo.expect("resposta").text().await.expect("texto");
        assert_eq!(texto, "/v1/messages a-chave");
        for fora in ["v1/messages".to_string(), format!("{}/outra", r.segredo)] {
            let v = reqwest::get(format!("{base}/{fora}"))
                .await
                .expect("resposta");
            assert_eq!(v.status(), StatusCode::NOT_FOUND);
        }
        assert_eq!(r.falhas(), 0);
    }
}
