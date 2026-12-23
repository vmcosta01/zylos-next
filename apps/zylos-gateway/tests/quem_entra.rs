//! F65.5 — Bateria de "quem pode entrar", com o gateway de verdade (o binário).
//!
//! Cada caso sobe o gateway numa pasta temporária, só em 127.0.0.1, e confere pela rede:
//! - com login ligado (`ZYLOS_AUTH_SECRET`): anônimo recebe 401; token forjado (assinado com
//!   outro segredo, `alg: none`, papel trocado no meio do caminho) e cookie com token são
//!   recusados; o login de verdade entra;
//! - nos dois modos: `Host` de outro nome (DNS rebinding) e `Origin` de outro site são
//!   recusados, e a saúde continua aberta;
//! - a configuração sobrevive a reinício: o token pessoal criado antes continua valendo, o
//!   revogado continua revogado, e o login emitido antes ainda entra.

use std::net::TcpListener as StdListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use hmac::{Hmac, Mac};
use reqwest::header::{AUTHORIZATION, COOKIE, HOST, ORIGIN};
use reqwest::StatusCode;
use serde_json::{json, Value};
use sha2::Sha256;

/// Só para o teste: segredo de assinatura e credencial de emissão (≥ 32 bytes).
const SEGREDO: &str = "segredo-de-teste-da-bateria-quem-entra-65-5";
const BOOTSTRAP: &str = "credencial-de-emissao-do-teste-quem-entra-65-5";
/// Uma rota comum que exige identidade.
const PROTEGIDA: &str = "/tokens";

fn porta_livre() -> u16 {
    StdListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

struct Gateway {
    pasta: PathBuf,
    porta: u16,
    com_login: bool,
    processo: Option<Child>,
    http: reqwest::Client,
}

impl Gateway {
    fn novo(pasta: &Path, com_login: bool) -> Self {
        std::fs::create_dir_all(pasta.join(".zylos")).unwrap();
        Gateway {
            pasta: pasta.to_path_buf(),
            porta: porta_livre(),
            com_login,
            processo: None,
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .unwrap(),
        }
    }

    fn url(&self, rota: &str) -> String {
        format!("http://127.0.0.1:{}/api/v1{rota}", self.porta)
    }

    fn log(&self) -> String {
        std::fs::read_to_string(self.pasta.join("gateway.log")).unwrap_or_default()
    }

    async fn subir(&mut self) {
        for _ in 0..5 {
            let p = &self.pasta;
            let mut c = Command::new(env!("CARGO_BIN_EXE_zylos-gateway"));
            c.current_dir(p)
                .env("HOME", p)
                .env("ZYLOS_DADOS", p.join(".zylos"))
                .env("USERPROFILE", p)
                .env("HERMES_HOME", p.join("hermes"))
                .env("ZYLOS_LISTEN", format!("127.0.0.1:{}", self.porta))
                .env("ZYLOS_EXECUCOES_DB", p.join(".zylos").join("execucoes.db"))
                .env(
                    "ZYLOS_MEMORY_DB",
                    format!("sqlite:{}", p.join("memoria.db").display()),
                )
                .env_remove("ZYLOS_SEM_LOGIN_NA_REDE")
                .env("RUST_LOG", "warn")
                .stdout(Stdio::null())
                .stderr(Stdio::from(
                    std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(p.join("gateway.log"))
                        .unwrap(),
                ));
            if self.com_login {
                c.env("ZYLOS_AUTH_SECRET", SEGREDO)
                    .env("ZYLOS_AUTH_BOOTSTRAP_TOKEN", BOOTSTRAP);
            } else {
                c.env_remove("ZYLOS_AUTH_SECRET")
                    .env_remove("ZYLOS_AUTH_BOOTSTRAP_TOKEN");
            }
            self.processo = Some(c.spawn().expect("o binário do gateway sobe"));
            let inicio = Instant::now();
            loop {
                if let Some(st) = self
                    .processo
                    .as_mut()
                    .and_then(|c| c.try_wait().ok().flatten())
                {
                    if self.log().contains("Address already in use") {
                        self.porta = porta_livre();
                        break; // tenta de novo noutra porta
                    }
                    panic!("o gateway saiu na subida ({st}): {}", self.log());
                }
                if let Ok(r) = self.http.get(self.url("/health")).send().await {
                    if r.status().is_success() {
                        return;
                    }
                }
                assert!(
                    inicio.elapsed() < Duration::from_secs(60),
                    "o gateway não ficou pronto: {}",
                    self.log()
                );
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        }
        panic!("sem porta livre para o gateway");
    }

    fn matar(&mut self) {
        if let Some(mut p) = self.processo.take() {
            let _ = p.kill();
            let _ = p.wait();
        }
    }

    async fn get(&self, rota: &str, cab: &[(reqwest::header::HeaderName, &str)]) -> StatusCode {
        let mut r = self.http.get(self.url(rota));
        for (n, v) in cab {
            r = r.header(n.clone(), *v);
        }
        r.send().await.expect("o gateway responde").status()
    }

    /// Login com a credencial de emissão; devolve o token de acesso.
    async fn entrar(&self, papeis: &[&str]) -> String {
        let r = self
            .http
            .post(self.url("/auth/login"))
            .bearer_auth(BOOTSTRAP)
            .json(&json!({"user_id": "dono", "tenant_id": "casa", "roles": papeis}))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::OK, "login de verdade entra");
        let v: Value = r.json().await.unwrap();
        v["access_token"].as_str().unwrap().to_string()
    }
}

impl Drop for Gateway {
    fn drop(&mut self) {
        self.matar();
    }
}

fn b64(v: &Value) -> String {
    URL_SAFE_NO_PAD.encode(v.to_string())
}

/// Um JWT HS256 bem formado, assinado com `segredo`.
fn jwt_assinado(segredo: &str, carga: &Value) -> String {
    let corpo = format!(
        "{}.{}",
        b64(&json!({"alg":"HS256","typ":"JWT"})),
        b64(carga)
    );
    let mut mac = Hmac::<Sha256>::new_from_slice(segredo.as_bytes()).unwrap();
    mac.update(corpo.as_bytes());
    format!(
        "{corpo}.{}",
        URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes())
    )
}

fn carga_admin() -> Value {
    let agora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    json!({
        "sub": "invasor", "tenant_id": "casa", "roles": ["admin"],
        "iat": agora, "nbf": agora, "exp": agora + 3600, "jti": "forjado",
        "token_type": "access"
    })
}

fn bearer(t: &str) -> String {
    format!("Bearer {t}")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn com_login_anonimo_e_forjado_ficam_de_fora() {
    let d = tempfile::tempdir().unwrap();
    let mut g = Gateway::novo(d.path(), true);
    g.subir().await;

    // A saúde é pública; o resto pede quem é.
    assert_eq!(g.get("/health", &[]).await, StatusCode::OK);
    assert_eq!(g.get(PROTEGIDA, &[]).await, StatusCode::UNAUTHORIZED);

    // Assinado com outro segredo.
    let outro = jwt_assinado("um-segredo-que-o-gateway-nao-conhece-0000", &carga_admin());
    assert_eq!(
        g.get(PROTEGIDA, &[(AUTHORIZATION, &bearer(&outro))]).await,
        StatusCode::UNAUTHORIZED,
        "token assinado com outro segredo"
    );
    // `alg: none`, sem assinatura.
    let nenhum = format!(
        "{}.{}.",
        b64(&json!({"alg":"none","typ":"JWT"})),
        b64(&carga_admin())
    );
    assert_eq!(
        g.get(PROTEGIDA, &[(AUTHORIZATION, &bearer(&nenhum))]).await,
        StatusCode::UNAUTHORIZED,
        "token sem assinatura"
    );
    // Token de verdade com o papel trocado no caminho (a assinatura não bate mais).
    let leitor = g.entrar(&["viewer"]).await;
    let partes: Vec<&str> = leitor.split('.').collect();
    let mut carga: Value =
        serde_json::from_slice(&URL_SAFE_NO_PAD.decode(partes[1]).unwrap()).unwrap();
    carga["roles"] = json!(["admin"]);
    let trocado = format!("{}.{}.{}", partes[0], b64(&carga), partes[2]);
    assert_eq!(
        g.get(PROTEGIDA, &[(AUTHORIZATION, &bearer(&trocado))])
            .await,
        StatusCode::UNAUTHORIZED,
        "papel trocado no token"
    );
    // Cookie não é credencial: nem com o token forjado, nem com o de verdade.
    for c in [
        format!("access_token={outro}"),
        format!("zylos_sessao={leitor}; access_token={leitor}"),
    ] {
        assert_eq!(
            g.get(PROTEGIDA, &[(COOKIE, &c)]).await,
            StatusCode::UNAUTHORIZED,
            "cookie {c:.20}…"
        );
    }
    // Credencial de emissão errada não emite.
    let r = g
        .http
        .post(g.url("/auth/login"))
        .bearer_auth("credencial-errada-mas-com-tamanho-de-sobra-000")
        .json(&json!({"user_id": "x", "tenant_id": "casa", "roles": ["admin"]}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::UNAUTHORIZED);

    // O login de verdade entra.
    assert_eq!(
        g.get(PROTEGIDA, &[(AUTHORIZATION, &bearer(&leitor))]).await,
        StatusCode::OK
    );
}

/// `Host` de outro nome e `Origin` de outro site são recusados mesmo com token bom.
async fn conferir_host_e_origin(g: &Gateway, token: Option<&str>) {
    let auth = token.map(bearer);
    let mut base: Vec<(reqwest::header::HeaderName, &str)> = Vec::new();
    if let Some(a) = auth.as_deref() {
        base.push((AUTHORIZATION, a));
    }
    let com = |extra: (reqwest::header::HeaderName, &'static str)| {
        let mut v = base.clone();
        v.push(extra);
        v
    };
    assert_eq!(
        g.get(PROTEGIDA, &base).await,
        StatusCode::OK,
        "sem truque entra"
    );
    for host in [
        "site-malicioso.example",
        "127.0.0.1.nip.io",
        "localhost@evil",
    ] {
        assert_eq!(
            g.get(PROTEGIDA, &com((HOST, host))).await,
            StatusCode::FORBIDDEN,
            "Host {host}"
        );
    }
    for origem in [
        "https://site-malicioso.example",
        "null",
        "http://localhost.evil:3001",
    ] {
        assert_eq!(
            g.get(PROTEGIDA, &com((ORIGIN, origem))).await,
            StatusCode::FORBIDDEN,
            "Origin {origem}"
        );
        // POST de outro site também.
        let mut r = g
            .http
            .post(g.url("/tokens"))
            .header(ORIGIN, origem)
            .json(&json!({"nome": "x"}));
        if let Some(a) = auth.as_deref() {
            r = r.header(AUTHORIZATION, a);
        }
        assert_eq!(
            r.send().await.unwrap().status(),
            StatusCode::FORBIDDEN,
            "POST com Origin {origem}"
        );
    }
    // A tela local continua passando.
    assert_eq!(
        g.get(PROTEGIDA, &com((ORIGIN, "http://localhost:3001")))
            .await,
        StatusCode::OK
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn host_e_origin_estranhos_sao_recusados_nos_dois_modos() {
    let d = tempfile::tempdir().unwrap();
    let mut local = Gateway::novo(&d.path().join("local"), false);
    local.subir().await;
    conferir_host_e_origin(&local, None).await;
    local.matar();

    let mut com = Gateway::novo(&d.path().join("login"), true);
    com.subir().await;
    let t = com.entrar(&["admin"]).await;
    conferir_host_e_origin(&com, Some(&t)).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn configuracao_sobrevive_ao_reinicio() {
    let d = tempfile::tempdir().unwrap();
    let mut g = Gateway::novo(d.path(), true);
    g.subir().await;
    let admin = g.entrar(&["admin"]).await;

    let criar = |nome: &'static str| {
        g.http
            .post(g.url("/tokens"))
            .bearer_auth(&admin)
            .json(&json!({"nome": nome, "escopos": ["ler"]}))
            .send()
    };
    let fica: Value = criar("fica").await.unwrap().json().await.unwrap();
    let sai: Value = criar("sai").await.unwrap().json().await.unwrap();
    let (fica_t, sai_t) = (
        fica["token"].as_str().expect("token criado").to_string(),
        sai["token"].as_str().expect("token criado").to_string(),
    );
    let sai_id = sai["ficha"]["id"].as_str().unwrap();
    let r = g
        .http
        .delete(g.url(&format!("/tokens/{sai_id}")))
        .bearer_auth(&admin)
        .send()
        .await
        .unwrap();
    assert!(r.status().is_success(), "revogar: {}", r.status());
    assert_eq!(
        g.get(PROTEGIDA, &[(AUTHORIZATION, &bearer(&fica_t))]).await,
        StatusCode::OK
    );

    // Queda sem aviso e subida de novo sobre a mesma pasta.
    g.matar();
    g.subir().await;

    assert_eq!(g.get(PROTEGIDA, &[]).await, StatusCode::UNAUTHORIZED);
    assert_eq!(
        g.get(PROTEGIDA, &[(AUTHORIZATION, &bearer(&fica_t))]).await,
        StatusCode::OK,
        "token pessoal criado antes do reinício continua valendo"
    );
    assert_eq!(
        g.get(PROTEGIDA, &[(AUTHORIZATION, &bearer(&sai_t))]).await,
        StatusCode::UNAUTHORIZED,
        "token revogado continua revogado depois do reinício"
    );
    assert_eq!(
        g.get(PROTEGIDA, &[(AUTHORIZATION, &bearer(&admin))]).await,
        StatusCode::OK,
        "login emitido antes do reinício ainda entra"
    );
}
