//! Segue o redirecionamento 307/308 da GhostCLI, e só ele.
//!
//! Desde 2026-12-16 a GhostCLI responde `307 Temporary Redirect` a todo POST em
//! `ghostcli.cloud/v1` e manda para um servidor regional (`us-server-….ghostcli.cloud`).
//! Os clientes HTTP do zylos não seguem redirecionamento (`Policy::none()`, de propósito:
//! um redirecionamento qualquer levaria a chave e a conversa para outro lugar). Aqui o
//! salto é feito à mão, com regras estreitas:
//!
//! - só 307 e 308 (os que mantêm método e corpo);
//! - origem e destino na GhostCLI (`ghostcli.cloud` ou um subdomínio), destino por `https`,
//!   sem usuário/senha no endereço e na porta padrão;
//! - no máximo [`MAX_SALTOS`] saltos;
//! - cada salto com corpo grava o recibo de saída (F54.3) do novo destino antes de sair.
//!
//! Fora disso a resposta 3xx volta como veio e quem chamou a trata como recusa.

use std::time::Duration;

use reqwest::header::{HeaderMap, LOCATION};
use reqwest::{Method, Response, StatusCode, Url};
use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};

/// Saltos seguidos no máximo, depois do pedido original.
pub(crate) const MAX_SALTOS: usize = 3;

/// `true` se `host` é a GhostCLI: `ghostcli.cloud` ou um subdomínio dele.
fn host_ghostcli(host: &str) -> bool {
    host == "ghostcli.cloud" || host.ends_with(".ghostcli.cloud")
}

/// Pode seguir de `origem` para `destino`? Os dois na GhostCLI e por `https`, destino na
/// porta padrão e sem credenciais no endereço.
pub(crate) fn salto_permitido(origem: &Url, destino: &Url) -> bool {
    origem.scheme() == "https"
        && origem.host_str().is_some_and(host_ghostcli)
        && destino.scheme() == "https"
        && destino.port().is_none()
        && destino.username().is_empty()
        && destino.password().is_none()
        && destino.host_str().is_some_and(host_ghostcli)
}

/// O pedido que sai em cada salto: método, cabeçalhos (com a chave) e corpo, iguais.
pub(crate) struct Envio<'a> {
    pub metodo: Method,
    pub url: &'a str,
    pub cab: HeaderMap,
    pub corpo: Option<Vec<u8>>,
    pub tempo_limite: Duration,
    /// O mesmo consentimento do recibo do pedido original, usado no recibo de cada salto.
    pub consentimento: Consentimento,
}

/// Envia e segue 307/308 dentro da GhostCLI. Antes de cada salto com corpo grava o recibo de
/// saída (F54.3) do novo destino; se o recibo for recusado, o salto não sai e volta
/// `erro_recibo(motivo)`. O pedido original já tem o seu recibo, gravado por quem chamou; como
/// nele, um GET sem corpo não grava recibo. O tempo-limite vale para cada salto.
pub(crate) async fn enviar<E>(
    cliente: &reqwest::Client,
    envio: Envio<'_>,
    erro_recibo: impl Fn(String) -> E,
    erro_rede: impl Fn(reqwest::Error) -> E,
) -> Result<Response, E> {
    enviar_com(cliente, envio, erro_recibo, erro_rede, salto_permitido).await
}

/// [`enviar`] com a regra de salto trocável (os testes usam um servidor falso em http).
pub(crate) async fn enviar_com<E>(
    cliente: &reqwest::Client,
    envio: Envio<'_>,
    erro_recibo: impl Fn(String) -> E,
    erro_rede: impl Fn(reqwest::Error) -> E,
    permitido: impl Fn(&Url, &Url) -> bool,
) -> Result<Response, E> {
    let mut url = envio.url.to_string();
    let mut saltos = 0;
    loop {
        let mut req = cliente
            .request(envio.metodo.clone(), &url)
            .headers(envio.cab.clone())
            .timeout(envio.tempo_limite);
        if let Some(corpo) = &envio.corpo {
            req = req.body(corpo.clone());
        }
        let resp = req.send().await.map_err(&erro_rede)?;
        if saltos >= MAX_SALTOS {
            return Ok(resp);
        }
        let Some(proximo) = proximo_destino(&url, &resp, &permitido) else {
            return Ok(resp);
        };
        if let Some(corpo) = &envio.corpo {
            let destino = Destino::de_url(TipoDestino::ProvedorIa, proximo.as_str());
            recibo::registrar(&destino, corpo, envio.consentimento.clone())
                .map_err(|b| erro_recibo(format!("saída bloqueada antes do envio: {b:?}")))?;
        }
        tracing::info!(
            de = %Url::parse(&url).ok().and_then(|u| u.host_str().map(str::to_owned)).unwrap_or_default(),
            para = proximo.host_str().unwrap_or_default(),
            status = resp.status().as_u16(),
            "seguindo redirecionamento da GhostCLI"
        );
        url = proximo.into();
        saltos += 1;
    }
}

/// O destino do 307/308, se a regra deixa seguir.
fn proximo_destino(
    atual: &str,
    resp: &Response,
    permitido: &impl Fn(&Url, &Url) -> bool,
) -> Option<Url> {
    if !matches!(
        resp.status(),
        StatusCode::TEMPORARY_REDIRECT | StatusCode::PERMANENT_REDIRECT
    ) {
        return None;
    }
    let origem = Url::parse(atual).ok()?;
    let local = resp.headers().get(LOCATION)?.to_str().ok()?;
    let destino = origem.join(local).ok()?;
    permitido(&origem, &destino).then_some(destino)
}

#[cfg(test)]
mod testes {
    use super::*;
    use axum::extract::State;
    use axum::http::HeaderMap as AxHeaders;
    use axum::response::IntoResponse;
    use axum::routing::any;
    use axum::Router;
    use std::sync::{Arc, Mutex};

    fn u(s: &str) -> Url {
        Url::parse(s).unwrap()
    }

    #[test]
    fn regra_do_salto() {
        let origem = u("https://ghostcli.cloud/v1/chat/completions");
        let ok = |d: &str| salto_permitido(&origem, &u(d));
        assert!(ok("https://us-server-3.ghostcli.cloud/v1/chat/completions"));
        assert!(ok("https://ghostcli.cloud/v2/x"));
        assert!(ok("https://US-SERVER-1.GHOSTCLI.CLOUD/v1")); // o Url põe em minúsculas
        assert!(!ok("https://ghostcli.cloud./v1"), "ponto final");
        assert!(!ok("http://us-server-3.ghostcli.cloud/v1"), "sem https");
        assert!(!ok("https://evilghostcli.cloud/v1"));
        assert!(!ok("https://ghostcli.cloud.evil.com/v1"));
        assert!(!ok("https://exemplo.com/v1"));
        assert!(
            !ok("https://us-server-3.ghostcli.cloud:8443/v1"),
            "porta fora da padrão"
        );
        assert!(
            !ok("https://x:y@us-server-3.ghostcli.cloud/v1"),
            "credencial no endereço"
        );
        // A origem também precisa ser https.
        assert!(!salto_permitido(
            &u("http://ghostcli.cloud/v1"),
            &u("https://us-server-1.ghostcli.cloud/v1")
        ));
        // Outro provedor não pode mandar a chave dele para a GhostCLI.
        assert!(!salto_permitido(
            &u("https://api.openai.com/v1"),
            &u("https://ghostcli.cloud/v1")
        ));
    }

    /// (método, caminho, Authorization, corpo) de cada pedido que o servidor falso viu.
    type Pedido = (String, String, String, Vec<u8>);

    #[test]
    fn location_relativo_ao_protocolo_herda_https() {
        let origem = u("https://ghostcli.cloud/v1/chat/completions");
        let d = origem
            .join("//us-server-3.ghostcli.cloud/v1/chat/completions")
            .unwrap();
        assert_eq!(
            d.as_str(),
            "https://us-server-3.ghostcli.cloud/v1/chat/completions"
        );
        assert!(salto_permitido(&origem, &d));
        let fora = origem.join("//exemplo.com/v1").unwrap();
        assert!(!salto_permitido(&origem, &fora));
    }

    #[derive(Clone, Default)]
    struct Visto {
        pedidos: Arc<Mutex<Vec<Pedido>>>,
    }

    async fn falso(
        State(v): State<Visto>,
        metodo: axum::http::Method,
        uri: axum::http::Uri,
        cab: AxHeaders,
        corpo: axum::body::Bytes,
    ) -> axum::response::Response {
        let chave = cab
            .get("authorization")
            .and_then(|h| h.to_str().ok())
            .unwrap_or("")
            .to_string();
        v.pedidos.lock().unwrap().push((
            metodo.to_string(),
            uri.path().to_string(),
            chave,
            corpo.to_vec(),
        ));
        match uri.path() {
            "/v1/chat" => (
                axum::http::StatusCode::TEMPORARY_REDIRECT,
                [("location", "/regional/v1/chat")],
            )
                .into_response(),
            "/laco" => (
                axum::http::StatusCode::PERMANENT_REDIRECT,
                [("location", "/laco")],
            )
                .into_response(),
            "/fora" => (
                axum::http::StatusCode::TEMPORARY_REDIRECT,
                [("location", "https://exemplo.com/v1/chat")],
            )
                .into_response(),
            _ => "ok".into_response(),
        }
    }

    async fn servidor() -> (String, Visto) {
        let v = Visto::default();
        let app = Router::new().fallback(any(falso)).with_state(v.clone());
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = format!("http://{}", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        (end, v)
    }

    fn cliente() -> reqwest::Client {
        reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap()
    }

    fn envio(url: &str) -> Envio<'_> {
        envio_com(
            url,
            Consentimento::Configuracao {
                chave: "provedor:teste".into(),
            },
        )
    }

    fn envio_com(url: &str, consentimento: Consentimento) -> Envio<'_> {
        let mut cab = HeaderMap::new();
        cab.insert("authorization", "Bearer chave-falsa".parse().unwrap());
        Envio {
            metodo: Method::POST,
            url,
            cab,
            corpo: Some(b"{\"oi\":1}".to_vec()),
            tempo_limite: Duration::from_secs(5),
            consentimento,
        }
    }

    fn mesmo_servidor(o: &Url, d: &Url) -> bool {
        o.host_str() == d.host_str() && o.port() == d.port()
    }

    #[tokio::test]
    async fn segue_307_mantendo_metodo_corpo_e_chave() {
        let (end, v) = servidor().await;
        let url = format!("{end}/v1/chat");
        let resp = enviar_com(
            &cliente(),
            envio(&url),
            |m| m,
            |e| e.to_string(),
            mesmo_servidor,
        )
        .await
        .unwrap();
        assert_eq!(resp.status(), 200);
        let p = v.pedidos.lock().unwrap().clone();
        assert_eq!(p.len(), 2);
        assert_eq!(p[1].0, "POST");
        assert_eq!(p[1].1, "/regional/v1/chat");
        assert_eq!(p[1].2, "Bearer chave-falsa");
        assert_eq!(p[1].3, b"{\"oi\":1}");
    }

    #[tokio::test]
    async fn sem_ghostcli_nao_segue() {
        // Regra de verdade: o servidor falso é http://127.0.0.1, não é a GhostCLI.
        let (end, v) = servidor().await;
        let url = format!("{end}/v1/chat");
        let resp = enviar(&cliente(), envio(&url), |m| m, |e| e.to_string())
            .await
            .unwrap();
        assert_eq!(resp.status(), 307);
        assert_eq!(v.pedidos.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn nao_segue_para_outro_host() {
        let (end, v) = servidor().await;
        let url = format!("{end}/fora");
        let resp = enviar_com(
            &cliente(),
            envio(&url),
            |m| m,
            |e| e.to_string(),
            mesmo_servidor,
        )
        .await
        .unwrap();
        assert_eq!(resp.status(), 307);
        assert_eq!(v.pedidos.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn para_no_limite_de_saltos() {
        let (end, v) = servidor().await;
        let url = format!("{end}/laco");
        let resp = enviar_com(
            &cliente(),
            envio(&url),
            |m| m,
            |e| e.to_string(),
            mesmo_servidor,
        )
        .await
        .unwrap();
        assert_eq!(resp.status(), 308);
        assert_eq!(v.pedidos.lock().unwrap().len(), 1 + MAX_SALTOS);
    }

    #[tokio::test]
    async fn recibo_recusado_nao_sai() {
        let (end, v) = servidor().await;
        let url = format!("{end}/v1/chat");
        // Provedor de IA sem consentimento: o recibo do salto é recusado e o salto não sai.
        let r = enviar_com(
            &cliente(),
            envio_com(&url, Consentimento::Nenhum),
            |m| m,
            |e| e.to_string(),
            mesmo_servidor,
        )
        .await;
        assert!(r.unwrap_err().contains("SemConsentimento"));
        assert_eq!(v.pedidos.lock().unwrap().len(), 1);
    }
}
