//! Um pedido HTTP de leitura (GET, ou POST de busca) sem navegador (F34.6), com as proteções do
//! `web.ler`: endereço interno recusado, IP conferido, recibo antes de sair e limite de tamanho.

use reqwest::header::{HeaderMap, HeaderName, HeaderValue, CONTENT_TYPE, LOCATION, USER_AGENT};
use reqwest::Method;
use url::Url;

use crate::web::{resolver_seguro, OpcoesWeb};
use crate::ErroFerramenta;

#[derive(Debug, Clone)]
pub struct PedidoWeb {
    pub metodo: String,
    pub url: String,
    pub cabecalhos: Vec<(String, String)>,
    pub corpo: Option<String>,
}

#[derive(Debug, Clone)]
pub struct RespostaWeb {
    pub status: u16,
    pub corpo: String,
}

/// Faz o pedido. Só GET segue redirecionamento, e só dentro do mesmo site.
pub async fn pedir(p: &PedidoWeb, op: &OpcoesWeb) -> Result<RespostaWeb, ErroFerramenta> {
    let invalido = |t: String| ErroFerramenta::ArgumentosInvalidos(t);
    let metodo = match p.metodo.to_ascii_uppercase().as_str() {
        "GET" => Method::GET,
        "POST" => Method::POST,
        outro => return Err(invalido(format!("método {outro} não é de leitura"))),
    };
    let mut atual = Url::parse(&p.url).map_err(|e| invalido(format!("URL inválida: {e}")))?;
    for _ in 0..=op.max_redirecionamentos {
        if !matches!(atual.scheme(), "http" | "https") {
            return Err(invalido("só http e https".into()));
        }
        if !atual.username().is_empty() || atual.password().is_some() {
            return Err(invalido("URL com usuário e senha não é permitida".into()));
        }
        let r = enviar(&metodo, &atual, p, op).await?;
        let destino = r
            .headers()
            .get(LOCATION)
            .filter(|_| r.status().is_redirection())
            .and_then(|l| l.to_str().ok())
            .and_then(|l| atual.join(l).ok());
        let Some(destino) = destino else {
            return ler(r, op.max_bytes).await;
        };
        // Outro site (ou o mesmo sem proteção) receberia o que a pessoa buscou.
        if metodo != Method::GET || destino.origin() != atual.origin() {
            return Err(ErroFerramenta::falhou(format!(
                "o site mandou o pedido para {}",
                destino.host_str().unwrap_or("outro endereço")
            )));
        }
        atual = destino;
    }
    Err(ErroFerramenta::falhou("redirecionamentos demais"))
}

async fn enviar(
    metodo: &Method,
    url: &Url,
    p: &PedidoWeb,
    op: &OpcoesWeb,
) -> Result<reqwest::Response, ErroFerramenta> {
    use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
    let addr = resolver_seguro(url, op).await?;
    let corpo = p.corpo.as_deref().filter(|_| *metodo == Method::POST);
    let sai = format!("{url}\n{}", corpo.unwrap_or_default());
    recibo::registrar(
        &Destino::de_url(TipoDestino::Web, url.as_str()),
        sai.trim_end().as_bytes(),
        Consentimento::Configuracao {
            chave: "ferramenta:web".into(),
        },
    )
    .map_err(|b| ErroFerramenta::falhou(format!("saída bloqueada antes do envio: {b:?}")))?;
    let cliente = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .resolve(url.host_str().unwrap_or_default(), addr)
        .timeout(op.tempo_limite)
        .build()
        .map_err(|e| ErroFerramenta::falhou(e.to_string()))?;
    let mut pedido = cliente
        .request(metodo.clone(), url.clone())
        .headers(cabecalhos(p, op));
    if let Some(c) = corpo {
        pedido = pedido.body(c.to_string());
    }
    pedido
        .send()
        .await
        .map_err(|e| ErroFerramenta::passageiro(e.without_url().to_string()))
}

/// Os do pedido, menos os que são da conexão ou da sessão de alguém.
fn cabecalhos(p: &PedidoWeb, op: &OpcoesWeb) -> HeaderMap {
    let mut m = HeaderMap::new();
    for (n, v) in &p.cabecalhos {
        let n = n.to_ascii_lowercase();
        let fora = n.starts_with("sec-")
            || n.starts_with("proxy-")
            || matches!(
                n.as_str(),
                "cookie"
                    | "host"
                    | "user-agent"
                    | "content-length"
                    | "connection"
                    | "accept-encoding"
                    | "transfer-encoding"
            );
        if fora {
            continue;
        }
        if let (Ok(n), Ok(v)) = (n.parse::<HeaderName>(), HeaderValue::from_str(v)) {
            m.insert(n, v);
        }
    }
    if let Ok(v) = HeaderValue::from_str(&op.agente_usuario) {
        m.insert(USER_AGENT, v);
    }
    m
}

async fn ler(mut r: reqwest::Response, max: usize) -> Result<RespostaWeb, ErroFerramenta> {
    let status = r.status().as_u16();
    let tipo = r
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let mut bytes = Vec::new();
    while let Some(pedaco) = r
        .chunk()
        .await
        .map_err(|e| ErroFerramenta::passageiro(e.without_url().to_string()))?
    {
        if bytes.len() + pedaco.len() > max {
            return Err(ErroFerramenta::falhou("resposta grande demais"));
        }
        bytes.extend_from_slice(&pedaco);
    }
    let latin1 = ["latin1", "iso-8859-1", "windows-1252"]
        .iter()
        .any(|c| tipo.contains(c));
    let corpo = if latin1 {
        bytes.iter().map(|b| char::from(*b)).collect()
    } else {
        String::from_utf8_lossy(&bytes).into_owned()
    };
    Ok(RespostaWeb { status, corpo })
}

#[cfg(test)]
mod testes {
    use super::*;
    use axum::{routing::get, routing::post, Router};
    use std::sync::{Arc, Mutex};
    use tokio::net::TcpListener;

    fn op_teste() -> OpcoesWeb {
        OpcoesWeb {
            permitir_privados: true,
            ..Default::default()
        }
    }

    async fn subir(app: Router) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        format!("http://{addr}")
    }

    #[tokio::test]
    async fn post_json_chega_com_corpo_e_content_type() {
        let vistos = Arc::new(Mutex::new(Vec::new()));
        let vistos2 = vistos.clone();
        let app = Router::new().route(
            "/eco",
            post(
                move |headers: axum::http::HeaderMap, body: String| async move {
                    let mut lista = Vec::new();
                    for (k, v) in headers.iter() {
                        lista.push((k.to_string(), v.to_str().unwrap_or("").to_string()));
                    }
                    vistos2.lock().unwrap().push((body, lista));
                    "ok"
                },
            ),
        );
        let base = subir(app).await;
        let p = PedidoWeb {
            metodo: "POST".into(),
            url: format!("{base}/eco"),
            cabecalhos: vec![("Content-Type".into(), "application/json".into())],
            corpo: Some(r#"{"a":1}"#.into()),
        };
        let r = pedir(&p, &op_teste()).await.unwrap();
        assert_eq!(r.status, 200);
        let guard = vistos.lock().unwrap();
        assert_eq!(guard.len(), 1);
        assert_eq!(guard[0].0, r#"{"a":1}"#);
        assert!(guard[0]
            .1
            .iter()
            .any(|(k, v)| k == "content-type" && v == "application/json"));
    }

    #[tokio::test]
    async fn cookie_e_sec_nao_chegam() {
        let vistos = Arc::new(Mutex::new(Vec::<String>::new()));
        let vistos2 = vistos.clone();
        let app = Router::new().route(
            "/eco",
            get(move |headers: axum::http::HeaderMap| async move {
                let mut nomes: Vec<String> = headers.keys().map(|k| k.to_string()).collect();
                nomes.sort();
                *vistos2.lock().unwrap() = nomes;
                "ok"
            }),
        );
        let base = subir(app).await;
        let p = PedidoWeb {
            metodo: "GET".into(),
            url: format!("{base}/eco"),
            cabecalhos: vec![
                ("Cookie".into(), "sessao=1".into()),
                ("Sec-Fetch-Mode".into(), "navigate".into()),
                ("X-Teste".into(), "sim".into()),
            ],
            corpo: None,
        };
        let r = pedir(&p, &op_teste()).await.unwrap();
        assert_eq!(r.status, 200);
        let guard = vistos.lock().unwrap();
        assert!(!guard.iter().any(|n| n == "cookie"));
        assert!(!guard.iter().any(|n| n.starts_with("sec-")));
        assert!(guard.iter().any(|n| n == "x-teste"));
    }

    #[tokio::test]
    async fn redirecionamento_mesmo_host_segue() {
        let app = Router::new()
            .route(
                "/vai",
                get(|| async {
                    axum::http::Response::builder()
                        .status(302)
                        .header("Location", "/destino")
                        .body(axum::body::Body::from(""))
                        .unwrap()
                }),
            )
            .route("/destino", get(|| async { "chegou" }));
        let base = subir(app).await;
        let p = PedidoWeb {
            metodo: "GET".into(),
            url: format!("{base}/vai"),
            cabecalhos: vec![],
            corpo: None,
        };
        let r = pedir(&p, &op_teste()).await.unwrap();
        assert_eq!(r.status, 200);
        assert_eq!(r.corpo, "chegou");
    }

    #[tokio::test]
    async fn redirecionamento_outro_host_recusado() {
        let app = Router::new().route(
            "/vai",
            get(|| async {
                axum::http::Response::builder()
                    .status(302)
                    .header("Location", "http://127.0.0.1:9/outro")
                    .body(axum::body::Body::from(""))
                    .unwrap()
            }),
        );
        let base = subir(app).await;
        let p = PedidoWeb {
            metodo: "GET".into(),
            url: format!("{base}/vai"),
            cabecalhos: vec![],
            corpo: None,
        };
        let e = pedir(&p, &op_teste()).await.unwrap_err();
        assert!(e.to_string().contains("mandou o pedido para"), "{e}");
    }

    #[tokio::test]
    async fn corpo_grande_demais_e_erro() {
        let app = Router::new().route("/grande", get(|| async { "x".repeat(2048) }));
        let base = subir(app).await;
        let mut op = op_teste();
        op.max_bytes = 1024;
        let p = PedidoWeb {
            metodo: "GET".into(),
            url: format!("{base}/grande"),
            cabecalhos: vec![],
            corpo: None,
        };
        let e = pedir(&p, &op).await.unwrap_err();
        assert!(e.to_string().contains("grande demais"), "{e}");
    }

    #[tokio::test]
    async fn padrao_127_e_negada() {
        let app = Router::new().route("/x", get(|| async { "ok" }));
        let base = subir(app).await;
        let p = PedidoWeb {
            metodo: "GET".into(),
            url: format!("{base}/x"),
            cabecalhos: vec![],
            corpo: None,
        };
        let e = pedir(&p, &OpcoesWeb::default()).await.unwrap_err();
        assert!(matches!(e, ErroFerramenta::Negada(_)), "{e:?}");
    }

    #[tokio::test]
    async fn delete_recusado() {
        let p = PedidoWeb {
            metodo: "DELETE".into(),
            url: "http://127.0.0.1:9/x".into(),
            cabecalhos: vec![],
            corpo: None,
        };
        let e = pedir(&p, &op_teste()).await.unwrap_err();
        assert!(matches!(e, ErroFerramenta::ArgumentosInvalidos(_)), "{e:?}");
    }
}
