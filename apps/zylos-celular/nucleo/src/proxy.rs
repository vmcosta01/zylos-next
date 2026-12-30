//! Proxy local (29.E1, ADR-F29-4): a WebView do app fala com ele como se fosse o gateway.
//!
//! Só escuta em `127.0.0.1`, só aceita a sessão criada nesta partida e só repassa
//! `/api/v1/`. O token do aparelho nunca chega à WebView; a sessão nunca chega ao PC.

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{header, HeaderMap, HeaderName, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use rand::RngCore;
use serde_json::{json, Value};
use subtle::ConstantTimeEq;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

use crate::pareamento::Vinculo;
use crate::pin::Liberacao;
use crate::ErroNucleo;

const MAX_CORPO: usize = 32 * 1024 * 1024;
/// Uma resposta 401 é um JSON curto; mais que isto não é do gateway.
const MAX_401: usize = 64 * 1024;
const ORIGENS: [&str; 3] = [
    "http://tauri.localhost",
    "https://tauri.localhost",
    "tauri://localhost",
];
const VAO: [HeaderName; 8] = [
    header::CONTENT_TYPE,
    header::ACCEPT,
    HeaderName::from_static("last-event-id"),
    header::ACCEPT_LANGUAGE,
    // 34.17: envio retomável (TUS).
    HeaderName::from_static("tus-resumable"),
    HeaderName::from_static("upload-offset"),
    HeaderName::from_static("upload-length"),
    HeaderName::from_static("upload-metadata"),
];
const VOLTAM: [HeaderName; 5] = [
    header::CONTENT_TYPE,
    header::RETRY_AFTER,
    header::CACHE_CONTROL,
    header::LOCATION,
    HeaderName::from_static("upload-offset"),
];
/// Rotas que só o lado Rust do app usa.
const SO_DO_RUST: [&str; 5] = [
    "/api/v1/celular/canal",
    "/api/v1/celular/parear",
    "/api/v1/celular/eu/travar",
    "/api/v1/celular/tela/abrir",
    "/api/v1/celular/arquivos/baixar",
];

pub struct EstadoProxy {
    pub vinculo: Arc<tokio::sync::RwLock<Option<Arc<Vinculo>>>>,
    pub liberacao: Arc<Liberacao>,
    /// Chamado uma vez por vínculo quando o PC não reconhece mais o aparelho.
    pub ao_desconectar: Arc<dyn Fn() + Send + Sync>,
}

pub struct Proxy {
    pub endereco: SocketAddr,
    pub sessao: String,
}

struct Interno {
    estado: EstadoProxy,
    sessao: String,
    porta: u16,
    /// O caminho que funcionou por último, para não sondar o PC a cada pedido.
    caminho: Mutex<Option<Caminho>>,
    /// Token do vínculo cuja desconexão já foi avisada.
    avisado: Mutex<Option<String>>,
}

#[derive(Clone)]
struct Caminho {
    token: String,
    cliente: reqwest::Client,
    base: String,
}

/// Sobe o proxy numa porta livre; ele cai com `parar`.
pub async fn subir(estado: EstadoProxy, parar: CancellationToken) -> Result<Proxy, ErroNucleo> {
    let falhou = |e: std::io::Error| ErroNucleo::Interno(format!("proxy local: {e}"));
    let ouvinte = TcpListener::bind(("127.0.0.1", 0)).await.map_err(falhou)?;
    let endereco = ouvinte.local_addr().map_err(falhou)?;
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    let sessao = hex::encode(bytes);
    let app = Router::new()
        .fallback(atender)
        .with_state(Arc::new(Interno {
            estado,
            sessao: sessao.clone(),
            porta: endereco.port(),
            caminho: Mutex::default(),
            avisado: Mutex::default(),
        }));
    tokio::spawn(async move {
        // `select` e não desligamento gracioso: um SSE aberto seguraria o fim para sempre.
        tokio::select! {
            r = async { axum::serve(ouvinte, app).await } => {
                if let Err(e) = r {
                    tracing::error!(erro = %e, "o proxy local parou");
                }
            }
            _ = parar.cancelled() => {}
        }
    });
    Ok(Proxy { endereco, sessao })
}

/// `erro` para o código; `error` é o texto que o cockpit mostra.
fn erro(status: StatusCode, codigo: &str, texto: &str) -> Response {
    (status, Json(json!({ "erro": codigo, "error": texto }))).into_response()
}

async fn atender(State(i): State<Arc<Interno>>, req: Request) -> Response {
    let origem = req.headers().get(header::ORIGIN).cloned();
    let permitida = origem
        .as_ref()
        .is_none_or(|o| ORIGENS.iter().any(|p| o == p));
    let mut resp = if !permitida || !host_local(req.headers(), i.porta) {
        erro(StatusCode::FORBIDDEN, "origem", "origem não permitida")
    } else if req.method() == Method::OPTIONS {
        preflight()
    } else if !tem_sessao(&req, &i.sessao) {
        erro(StatusCode::UNAUTHORIZED, "sessao", "sessão inválida")
    } else {
        i.repassar(req).await.unwrap_or_else(|r| r)
    };
    let h = resp.headers_mut();
    h.insert(header::VARY, HeaderValue::from_static("Origin"));
    if let Some(o) = origem.filter(|_| permitida) {
        h.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, o);
        h.insert(
            header::ACCESS_CONTROL_EXPOSE_HEADERS,
            HeaderValue::from_static("location, upload-offset"),
        );
    }
    resp
}

/// Contra DNS rebinding: o nome que o navegador usou tem de ser o do próprio aparelho.
fn host_local(h: &HeaderMap, porta: u16) -> bool {
    h.get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.rsplit_once(':'))
        .is_some_and(|(nome, p)| {
            matches!(nome, "127.0.0.1" | "localhost") && p.parse() == Ok(porta)
        })
}

fn preflight() -> Response {
    (
        StatusCode::NO_CONTENT,
        [
            (
                header::ACCESS_CONTROL_ALLOW_METHODS,
                "GET, HEAD, POST, PUT, PATCH, DELETE",
            ),
            (
                header::ACCESS_CONTROL_ALLOW_HEADERS,
                "authorization, content-type, accept, last-event-id, \
                 tus-resumable, upload-offset, upload-length, upload-metadata",
            ),
            (header::ACCESS_CONTROL_MAX_AGE, "600"),
        ],
    )
        .into_response()
}

/// No cabeçalho ou em `?access_token=` (o `EventSource` não manda cabeçalho).
fn tem_sessao(req: &Request, sessao: &str) -> bool {
    let cabecalho = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));
    let na_query = || {
        req.uri()
            .query()?
            .split('&')
            .find_map(|p| p.strip_prefix("access_token="))
    };
    cabecalho
        .or_else(na_query)
        .is_some_and(|s| s.as_bytes().ct_eq(sessao.as_bytes()).into())
}

fn sem_sessao(query: &str) -> String {
    query
        .split('&')
        .filter(|p| !p.is_empty() && *p != "access_token" && !p.starts_with("access_token="))
        .collect::<Vec<_>>()
        .join("&")
}

fn caminho_valido(caminho: &str) -> bool {
    let c = caminho.to_ascii_lowercase();
    c.starts_with("/api/v1/")
        && !["..", "%2e", "%2f", "%5c", "\\"]
            .iter()
            .any(|ruim| c.contains(ruim))
}

/// O roteador do PC decodifica o caminho, então `decid%69r` também é decidir.
fn eh_decidir(caminho: &str) -> bool {
    let ultimo = caminho.rsplit('/').next().unwrap_or_default();
    url::form_urlencoded::parse(ultimo.as_bytes())
        .next()
        .is_some_and(|(nome, _)| nome == "decidir")
}

/// Só a recusa explícita dispensa o PIN; corpo estranho ou contraditório pede.
fn eh_recusa(corpo: &[u8]) -> bool {
    let Ok(v) = serde_json::from_slice::<Value>(corpo) else {
        return false;
    };
    match (v.get("aprovar"), v.get("decisao")) {
        (None, None) => false,
        (a, d) => a.is_none_or(|a| a == false) && d.is_none_or(|d| d == "negar"),
    }
}

impl Interno {
    #[allow(
        clippy::result_large_err,
        reason = "o Err já é a resposta HTTP pronta, usada uma vez por pedido"
    )]
    async fn repassar(&self, req: Request) -> Result<Response, Response> {
        let caminho = req.uri().path().to_string();
        if !caminho_valido(&caminho) {
            return Err(erro(StatusCode::NOT_FOUND, "rota", "rota não encontrada"));
        }
        if SO_DO_RUST.contains(&caminho.as_str()) {
            return Err(erro(StatusCode::FORBIDDEN, "rota", "rota reservada ao app"));
        }
        let vinculo = self.estado.vinculo.read().await.clone().ok_or_else(|| {
            erro(
                StatusCode::CONFLICT,
                "sem_pareamento",
                "este celular não está pareado",
            )
        })?;
        let mut alvo = caminho.clone();
        let query = sem_sessao(req.uri().query().unwrap_or_default());
        if !query.is_empty() {
            alvo.push('?');
            alvo.push_str(&query);
        }
        let metodo = req.method().clone();
        let cabecalhos: HeaderMap = VAO
            .iter()
            .filter_map(|n| Some((n.clone(), req.headers().get(n)?.clone())))
            .collect();
        let corpo = axum::body::to_bytes(req.into_body(), MAX_CORPO)
            .await
            .map_err(|_| {
                erro(
                    StatusCode::PAYLOAD_TOO_LARGE,
                    "corpo",
                    "corpo grande demais ou cortado",
                )
            })?;
        let decide = metodo == Method::POST && eh_decidir(&caminho);

        let (mut via, da_memoria) = self.via(&vinculo).await?;
        if decide && !eh_recusa(&corpo) && !self.estado.liberacao.consumir() {
            return Err(erro(
                StatusCode::PRECONDITION_REQUIRED,
                "confirmar",
                "confirme com o PIN ou a biometria",
            ));
        }
        let mandar = |via: &Caminho| {
            via.cliente
                .request(metodo.clone(), format!("{}{alvo}", via.base))
                .headers(cabecalhos.clone())
                .bearer_auth(&via.token)
                .body(corpo.clone())
                .send()
        };
        let mut r = mandar(&via).await;
        if let Err(e) = &r {
            self.esquecer();
            // O PC pode ter trocado de IP, ou o celular de rede. O GET se repete; um POST, só se
            // a ligação nem abriu, porque senão ele pode ter chegado.
            if da_memoria && (metodo == Method::GET || e.is_connect()) {
                via = self.via(&vinculo).await?.0;
                r = mandar(&via).await;
            }
        }
        let r = r.map_err(|_| fora_do_alcance())?;
        self.devolver(r, &vinculo).await
    }

    /// O caminho até o PC e se ele veio da memória (pode estar velho).
    #[allow(
        clippy::result_large_err,
        reason = "o Err já é a resposta HTTP pronta, usada uma vez por pedido"
    )]
    async fn via(&self, v: &Vinculo) -> Result<(Caminho, bool), Response> {
        let lembrado = self.trava(&self.caminho).clone();
        if let Some(c) = lembrado.filter(|c| c.token == v.token) {
            return Ok((c, true));
        }
        match v.alcancar().await {
            Ok((cliente, base)) => {
                let c = Caminho {
                    token: v.token.clone(),
                    cliente,
                    base,
                };
                *self.trava(&self.caminho) = Some(c.clone());
                Ok((c, false))
            }
            Err(ErroNucleo::Desconectado) => {
                self.avisar_desconexao(v);
                Err(erro(
                    StatusCode::UNAUTHORIZED,
                    "aparelho",
                    "o PC não reconhece mais este celular",
                ))
            }
            Err(_) => Err(fora_do_alcance()),
        }
    }

    #[allow(
        clippy::result_large_err,
        reason = "o Err já é a resposta HTTP pronta, usada uma vez por pedido"
    )]
    async fn devolver(&self, r: reqwest::Response, v: &Vinculo) -> Result<Response, Response> {
        let mut volta = Response::builder().status(r.status());
        for n in &VOLTAM {
            if let Some(valor) = r.headers().get(n) {
                volta = volta.header(n, valor);
            }
        }
        let corpo = if r.status() == StatusCode::UNAUTHORIZED {
            let b = axum::body::to_bytes(Body::from_stream(r.bytes_stream()), MAX_401)
                .await
                .unwrap_or_default();
            if serde_json::from_slice::<Value>(&b).is_ok_and(|j| j["erro"] == "aparelho") {
                self.avisar_desconexao(v);
            }
            Body::from(b)
        } else {
            Body::from_stream(r.bytes_stream())
        };
        volta.body(corpo).map_err(|_| fora_do_alcance())
    }

    fn avisar_desconexao(&self, v: &Vinculo) {
        self.esquecer();
        let novo = self.trava(&self.avisado).replace(v.token.clone()) != Some(v.token.clone());
        if novo {
            (self.estado.ao_desconectar)();
        }
    }

    fn esquecer(&self) {
        *self.trava(&self.caminho) = None;
    }

    fn trava<'a, T>(&self, m: &'a Mutex<T>) -> std::sync::MutexGuard<'a, T> {
        m.lock().unwrap_or_else(|e| e.into_inner())
    }
}

fn fora_do_alcance() -> Response {
    erro(
        StatusCode::BAD_GATEWAY,
        "pc_fora_do_alcance",
        "o PC não respondeu; confira se ele está ligado e na mesma rede",
    )
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::teste::pc_tls;
    use axum::routing::{get, post};
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

    /// O PC falso, o proxy na frente dele e o que chegou de cada lado.
    struct Cena {
        base: String,
        sessao: String,
        chegou: Arc<Mutex<Vec<String>>>,
        avisos: Arc<AtomicUsize>,
        liberacao: Arc<Liberacao>,
        vinculo: Arc<tokio::sync::RwLock<Option<Arc<Vinculo>>>>,
        _parar: tokio_util::sync::DropGuard,
    }

    async fn cena() -> Cena {
        let chegou = Arc::new(Mutex::new(Vec::new()));
        let anotar = {
            let chegou = chegou.clone();
            move |r: Request| {
                let chegou = chegou.clone();
                async move {
                    let (p, b) = r.into_parts();
                    let b = axum::body::to_bytes(b, MAX_CORPO).await.unwrap();
                    chegou.lock().unwrap().push(format!(
                        "{} {} {:?} {}",
                        p.method,
                        p.uri,
                        p.headers,
                        String::from_utf8_lossy(&b)
                    ));
                    let volta = [
                        (header::SET_COOKIE, "a=b"),
                        (HeaderName::from_static("upload-offset"), "7"),
                    ];
                    (volta, "ok")
                }
            }
        };
        let sse = || async {
            use futures_util::StreamExt;
            let um = futures_util::stream::iter([Ok::<_, std::io::Error>("data: 1\n\n")]);
            Response::builder()
                .header(header::CONTENT_TYPE, "text/event-stream")
                .body(Body::from_stream(um.chain(futures_util::stream::pending())))
                .unwrap()
        };
        let revogado = || async { erro(StatusCode::UNAUTHORIZED, "aparelho", "x") };
        let app = Router::new()
            .route("/api/v1/celular/eu", get(|| async { "{}" }))
            .route("/api/v1/eventos", get(sse))
            .route("/api/v1/revogado", get(revogado))
            .route("/api/v1/aprovacoes/:id/decidir", post(anotar.clone()))
            .fallback(anotar);
        let (endereco, impressao) = pc_tls(app).await;
        let vinculo = Arc::new(tokio::sync::RwLock::new(Some(Arc::new(Vinculo::de_teste(
            endereco, impressao,
        )))));
        let avisos = Arc::new(AtomicUsize::new(0));
        let liberacao = Arc::new(Liberacao::default());
        let parar = CancellationToken::new();
        let p = subir(
            EstadoProxy {
                vinculo: vinculo.clone(),
                liberacao: liberacao.clone(),
                ao_desconectar: {
                    let avisos = avisos.clone();
                    Arc::new(move || {
                        avisos.fetch_add(1, SeqCst);
                    })
                },
            },
            parar.clone(),
        )
        .await
        .unwrap();
        Cena {
            base: format!("http://{}", p.endereco),
            sessao: p.sessao,
            chegou,
            avisos,
            liberacao,
            vinculo,
            _parar: parar.drop_guard(),
        }
    }

    impl Cena {
        fn pedir(&self, m: Method, caminho: &str) -> reqwest::RequestBuilder {
            reqwest::Client::new()
                .request(m, format!("{}{caminho}", self.base))
                .bearer_auth(&self.sessao)
        }
        fn chegadas(&self) -> Vec<String> {
            self.chegou.lock().unwrap().clone()
        }
    }

    async fn status(r: reqwest::RequestBuilder) -> u16 {
        r.send().await.unwrap().status().as_u16()
    }

    #[tokio::test]
    async fn so_entra_com_sessao_origem_e_host_certos() {
        let c = cena().await;
        let url = format!("{}/api/v1/bots", c.base);
        let cli = reqwest::Client::new();
        assert_eq!(status(cli.get(&url)).await, 401);
        assert_eq!(status(cli.get(&url).bearer_auth("outra")).await, 401);
        let get = || c.pedir(Method::GET, "/api/v1/bots");
        assert_eq!(
            status(get().header("origin", "https://mau.example")).await,
            403
        );
        assert_eq!(status(get().header("host", "mau.example:80")).await, 403);
        assert_eq!(status(get().header("host", "127.0.0.1:1")).await, 403);
        assert!(c.chegadas().is_empty());
        let r = get().header("origin", ORIGENS[0]).send().await.unwrap();
        assert_eq!(r.status(), 200);
        assert_eq!(r.headers()["access-control-allow-origin"], ORIGENS[0]);
        assert!(r.headers().get("set-cookie").is_none());
        // O preflight não traz sessão.
        let r = cli
            .request(Method::OPTIONS, &url)
            .header("origin", ORIGENS[0]);
        assert_eq!(status(r).await, 204);
    }

    #[tokio::test]
    async fn ao_pc_vai_o_token_do_aparelho_e_nunca_a_sessao() {
        let c = cena().await;
        let r = reqwest::Client::new()
            .post(format!(
                "{}/api/v1/threads?a=1&access_token={}&b=2",
                c.base, c.sessao
            ))
            .header("origin", ORIGENS[0])
            .header("cookie", "segredo=1")
            .body("corpo");
        assert_eq!(status(r).await, 200);
        let v = c.chegadas();
        assert_eq!(v.len(), 1);
        assert!(v[0].starts_with("POST /api/v1/threads?a=1&b=2 "), "{v:?}");
        assert!(v[0].contains("Bearer tok-do-aparelho") && v[0].ends_with(" corpo"));
        for proibido in [c.sessao.as_str(), "segredo", "tauri"] {
            assert!(!v[0].contains(proibido), "{proibido}: {v:?}");
        }
    }

    #[tokio::test]
    async fn rota_fora_do_combinado_nao_passa() {
        let c = cena().await;
        for (rota, esperado) in [
            ("/outra", 404),
            ("/api/v1/a%2fb/c", 404),
            ("/api/v1/celular/canal", 403),
            ("/api/v1/celular/eu/travar", 403),
            ("/api/v1/celular/tela/abrir", 403),
            ("/api/v1/celular/arquivos/baixar", 403),
        ] {
            assert_eq!(status(c.pedir(Method::GET, rota)).await, esperado, "{rota}");
        }
        assert!(!caminho_valido("/api/v1/../x"));
        assert!(c.chegadas().is_empty());
    }

    #[tokio::test]
    async fn sse_chega_antes_do_fim() {
        let c = cena().await;
        let mut r = c
            .pedir(Method::GET, "/api/v1/eventos")
            .send()
            .await
            .unwrap();
        // O PC nunca termina esta resposta.
        let um = tokio::time::timeout(std::time::Duration::from_secs(5), r.chunk())
            .await
            .unwrap();
        assert_eq!(um.unwrap().unwrap(), "data: 1\n\n");
    }

    #[tokio::test]
    async fn aprovar_pede_liberacao_que_vale_uma_vez() {
        let c = cena().await;
        let decidir = |v: Value| {
            c.pedir(Method::POST, "/api/v1/aprovacoes/1/decidir")
                .json(&v)
        };
        let sim = json!({"decisao": "aprovar"});
        let r = decidir(sim.clone()).send().await.unwrap();
        assert_eq!(r.status(), 428);
        assert_eq!(r.json::<Value>().await.unwrap()["erro"], "confirmar");
        let contraditorio = json!({"aprovar": false, "decisao": "aprovar"});
        assert_eq!(status(decidir(contraditorio)).await, 428);
        let disfarcado = c.pedir(Method::POST, "/api/v1/aprovacoes/1/decid%69r");
        assert_eq!(status(disfarcado.json(&sim)).await, 428);
        assert!(c.chegadas().is_empty());
        assert_eq!(status(decidir(json!({"aprovar": false}))).await, 200);
        assert_eq!(status(decidir(json!({"decisao": "negar"}))).await, 200);
        c.liberacao.liberar();
        assert_eq!(status(decidir(sim.clone())).await, 200);
        assert_eq!(status(decidir(sim)).await, 428);
        assert_eq!(c.chegadas().len(), 3);
    }

    #[tokio::test]
    async fn aparelho_revogado_avisa_uma_vez() {
        let c = cena().await;
        for _ in 0..2 {
            assert_eq!(status(c.pedir(Method::GET, "/api/v1/revogado")).await, 401);
        }
        assert_eq!(c.avisos.load(SeqCst), 1);
        *c.vinculo.write().await = None;
        assert_eq!(status(c.pedir(Method::GET, "/api/v1/bots")).await, 409);
    }

    #[tokio::test]
    async fn envio_retomavel_passa_nos_dois_sentidos() {
        let c = cena().await;
        let r = c
            .pedir(Method::PATCH, "/api/v1/files/tus/abc")
            .header("origin", ORIGENS[0])
            .header("tus-resumable", "1.0.0")
            .header("upload-offset", "42")
            .body("pedaço")
            .send()
            .await
            .unwrap();
        assert_eq!(r.headers()["upload-offset"], "7");
        assert_eq!(
            r.headers()["access-control-expose-headers"],
            "location, upload-offset"
        );
        let v = c.chegadas();
        assert!(v[0].starts_with("PATCH /api/v1/files/tus/abc "), "{v:?}");
        assert!(v[0].contains(r#""tus-resumable": "1.0.0""#), "{v:?}");
        assert!(v[0].contains(r#""upload-offset": "42""#) && v[0].ends_with(" pedaço"));
    }

    /// PC que atende a sondagem e derruba a conexão de qualquer outro pedido.
    #[tokio::test]
    async fn queda_no_meio_nao_repete_o_post() {
        let c = cena().await;
        let vezes = Arc::new(AtomicUsize::new(0));
        let cair = {
            let vezes = vezes.clone();
            move || {
                let vezes = vezes.clone();
                async move {
                    // Pânico na tarefa da conexão: o cliente vê a conexão cair sem resposta.
                    if vezes.fetch_add(1, SeqCst) < usize::MAX {
                        std::panic::resume_unwind(Box::new(()));
                    }
                    ""
                }
            }
        };
        let app = Router::new()
            .route("/api/v1/celular/eu", get(|| async { "{}" }))
            .fallback(cair);
        let (endereco, impressao) = pc_tls(app).await;
        *c.vinculo.write().await = Some(Arc::new(Vinculo::de_teste(endereco, impressao)));
        assert_eq!(status(c.pedir(Method::POST, "/api/v1/x")).await, 502);
        assert_eq!(status(c.pedir(Method::POST, "/api/v1/x")).await, 502);
        assert_eq!(vezes.load(SeqCst), 2);
    }
}
