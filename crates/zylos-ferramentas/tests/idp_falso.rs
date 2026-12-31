//! F39.35: o provedor de identidade falso recusa o que um de verdade recusaria.

#[path = "comum/idp_falso.rs"]
mod idp_falso;

use std::collections::HashMap;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use idp_falso::{assinar_com, chave_outra, claims_validas, conferir, desafio_s256, IdpFalso};
use serde_json::{json, Value};
use sha2::Sha256;
use zylos_ferramentas::mcp_oauth::{self, OpcoesLogin, Tokens};

const RECURSO: &str = "http://recurso/mcp";

/// Pede em `caminho` com um formulário e devolve o JSON, ou o erro HTTP.
async fn pedir(idp: &IdpFalso, caminho: &str, campos: &[(&str, &str)]) -> Result<Value, u16> {
    let r = reqwest::Client::new()
        .post(idp.url(caminho))
        .form(campos)
        .send()
        .await
        .unwrap();
    if !r.status().is_success() {
        return Err(r.status().as_u16());
    }
    Ok(r.json().await.unwrap())
}

fn sem_redirecionar() -> reqwest::Client {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap()
}

/// O `code` que o navegador traria de volta do `/authorize`.
async fn codigo(idp: &IdpFalso, verificador: &str) -> String {
    let r = sem_redirecionar()
        .get(idp.url("/authorize"))
        .query(&[
            ("redirect_uri", "http://127.0.0.1/callback"),
            ("state", "estado-1"),
            ("code_challenge", &desafio_s256(verificador)),
            ("code_challenge_method", "S256"),
        ])
        .send()
        .await
        .unwrap();
    let volta = url::Url::parse(r.headers()["location"].to_str().unwrap()).unwrap();
    let q: HashMap<_, _> = volta.query_pairs().into_owned().collect();
    assert_eq!(q["state"], "estado-1");
    q["code"].clone()
}

async fn trocar(idp: &IdpFalso, code: &str, verificador: &str) -> Result<Value, u16> {
    let campos = [
        ("grant_type", "authorization_code"),
        ("code", code),
        ("code_verifier", verificador),
        ("resource", RECURSO),
    ];
    pedir(idp, "/token", &campos).await
}

/// Login completo: devolve (access_token, refresh_token).
async fn entrar(idp: &IdpFalso) -> (String, String) {
    let v = trocar(idp, &codigo(idp, "verificador").await, "verificador")
        .await
        .unwrap();
    let texto = |c: &str| v[c].as_str().unwrap().to_string();
    (texto("access_token"), texto("refresh_token"))
}

#[tokio::test]
async fn token_valido_passa_so_para_o_recurso_e_o_emissor_certos() {
    let idp = IdpFalso::subir().await;
    let (token, _) = entrar(&idp).await;
    let jwks = idp.jwks_json().await;
    let claims = conferir(&token, &jwks, idp.base(), RECURSO).unwrap();
    assert_eq!(claims["aud"], RECURSO);
    assert!(conferir(&token, &jwks, idp.base(), "http://outro").is_err());
    assert!(conferir(&token, &jwks, "http://outro", RECURSO).is_err());
}

#[tokio::test]
async fn tokens_forjados_sao_recusados() {
    use hmac::{Hmac, Mac};
    let idp = IdpFalso::subir().await;
    let jwks = idp.jwks_json().await;
    let kid = jwks["keys"][0]["kid"].as_str().unwrap();
    let claims = claims_validas(idp.base(), RECURSO);
    let recusado = |token: &str| conferir(token, &jwks, idp.base(), RECURSO).unwrap_err();

    // Outra chave com o mesmo kid.
    let outra = assinar_com(&chave_outra(), kid, claims.clone());
    assert_eq!(recusado(&outra), "assinatura invalida");

    let montar = |alg: &str| {
        let parte = |v: &Value| URL_SAFE_NO_PAD.encode(v.to_string());
        let cabecalho = json!({"alg": alg, "typ": "JWT", "kid": kid});
        format!("{}.{}", parte(&cabecalho), parte(&claims))
    };
    assert!(recusado(&format!("{}.", montar("none"))).contains("alg"));

    // HS256 com a chave pública como segredo (confusão de algoritmo).
    let publica = URL_SAFE_NO_PAD
        .decode(jwks["keys"][0]["x"].as_str().unwrap())
        .unwrap();
    let entrada = montar("HS256");
    let mut mac = Hmac::<Sha256>::new_from_slice(&publica).unwrap();
    mac.update(entrada.as_bytes());
    let assinatura = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
    assert!(recusado(&format!("{entrada}.{assinatura}")).contains("alg"));
}

#[tokio::test]
async fn girar_a_chave_mantem_os_antigos_ate_esquecer() {
    let idp = IdpFalso::subir().await;
    let (antigo, _) = entrar(&idp).await;
    idp.girar_chave();
    let (novo, _) = entrar(&idp).await;
    let jwks = idp.jwks_json().await;
    assert!(conferir(&antigo, &jwks, idp.base(), RECURSO).is_ok());
    assert!(conferir(&novo, &jwks, idp.base(), RECURSO).is_ok());
    idp.esquecer_antigas();
    let jwks = idp.jwks_json().await;
    assert!(conferir(&antigo, &jwks, idp.base(), RECURSO).is_err());
    assert!(conferir(&novo, &jwks, idp.base(), RECURSO).is_ok());
}

#[tokio::test]
async fn codigo_vale_uma_vez_e_exige_o_verificador() {
    let idp = IdpFalso::subir().await;
    let c = codigo(&idp, "certo").await;
    assert!(trocar(&idp, &c, "certo").await.is_ok());
    assert_eq!(trocar(&idp, &c, "certo").await, Err(400));
    let c = codigo(&idp, "certo").await;
    assert_eq!(trocar(&idp, &c, "errado").await, Err(400));
}

#[tokio::test]
async fn renovacao_troca_o_refresh_e_recusa_o_antigo() {
    let idp = IdpFalso::subir().await;
    let (_, refresh) = entrar(&idp).await;
    let campos = [
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh.as_str()),
    ];
    let v = pedir(&idp, "/token", &campos).await.unwrap();
    assert_ne!(v["refresh_token"], refresh);
    let jwks = idp.jwks_json().await;
    let token = v["access_token"].as_str().unwrap();
    assert!(conferir(token, &jwks, idp.base(), RECURSO).is_ok());
    assert_eq!(pedir(&idp, "/token", &campos).await, Err(400));
}

#[tokio::test]
async fn token_exchange_muda_a_audiencia() {
    let idp = IdpFalso::subir().await;
    let (origem, _) = entrar(&idp).await;
    let campos = [
        (
            "grant_type",
            "urn:ietf:params:oauth:grant-type:token-exchange",
        ),
        ("subject_token", origem.as_str()),
        ("resource", "http://outro"),
    ];
    let v = pedir(&idp, "/token-exchange", &campos).await.unwrap();
    let jwks = idp.jwks_json().await;
    let token = v["access_token"].as_str().unwrap();
    assert!(conferir(token, &jwks, idp.base(), "http://outro").is_ok());
    assert!(conferir(token, &jwks, idp.base(), RECURSO).is_err());
}

#[tokio::test]
async fn descoberta_aponta_os_enderecos() {
    let idp = IdpFalso::subir().await;
    let d: Value = reqwest::get(idp.url("/.well-known/openid-configuration"))
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(d["issuer"], idp.base());
    assert_eq!(d["jwks_uri"], idp.url("/jwks"));
    assert_eq!(d["code_challenge_methods_supported"], json!(["S256"]));
}

/// Faz o login de verdade do zylos contra o provedor falso. `navegar` faz o papel da pessoa:
/// recebe a volta do provedor (já com `code` e `state`) e o código mostrado no terminal.
async fn login<F, R>(idp: &IdpFalso, navegar: F) -> Result<Tokens, String>
where
    F: Fn(url::Url, String) -> R + Send + Clone + 'static,
    R: std::future::Future<Output = ()> + Send,
{
    let mostrado = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let abrir = |autorizar: &str| {
        let (autorizar, navegar) = (autorizar.to_string(), navegar.clone());
        let codigo = mostrado.lock().unwrap().clone();
        tokio::spawn(async move {
            let r = sem_redirecionar().get(autorizar).send().await.unwrap();
            let volta = url::Url::parse(r.headers()["location"].to_str().unwrap()).unwrap();
            navegar(volta, codigo).await;
        });
    };
    let mostrar = |c: &str| *mostrado.lock().unwrap() = c.to_string();
    let (url, opcoes) = (idp.url("/mcp"), OpcoesLogin::default());
    let espera = mcp_oauth::entrar("falso", &url, &opcoes, abrir, mostrar);
    tokio::time::timeout(std::time::Duration::from_secs(20), espera)
        .await
        .expect("o login não terminou")
}

/// Envia o formulário de confirmação como o navegador: sem nada na URL.
async fn confirmar(volta: &url::Url, state: &str, codigo: &str) -> u16 {
    let r = reqwest::Client::new()
        .post(volta.join("/callback").unwrap())
        .form(&[("state", state), ("confirmacao", codigo)])
        .send()
        .await
        .unwrap();
    r.status().as_u16()
}

fn state_de(volta: &url::Url) -> String {
    let (_, v) = volta.query_pairs().find(|(k, _)| k == "state").unwrap();
    v.into_owned()
}

/// F39.60: a volta com o `state` certo não basta; falta o código que só o terminal mostrou.
#[tokio::test]
async fn login_do_zylos_pede_o_codigo_do_terminal() {
    let pasta = tempfile::tempdir().unwrap();
    std::env::set_var("ZYLOS_MCP_OAUTH_DIR", pasta.path());
    let idp = IdpFalso::subir().await;

    let t = login(&idp, |volta, codigo| async move {
        let state = state_de(&volta);
        // Antes da volta do provedor não há o que confirmar.
        assert_eq!(confirmar(&volta, &state, &codigo).await, 400);
        let pagina = reqwest::get(volta.clone()).await.unwrap();
        assert_eq!(pagina.headers()["cache-control"], "no-store");
        assert_eq!(pagina.headers()["x-frame-options"], "DENY");
        assert!(!pagina.text().await.unwrap().contains("codigo-"));
        // Outro `code` com o mesmo `state` não toma o lugar do primeiro.
        let mut outra = volta.clone();
        outra.set_query(Some(&format!("code=intruso&state={state}")));
        reqwest::get(outra).await.unwrap();
        // `state` errado não gasta tentativa, nem com o código certo.
        for _ in 0..6 {
            assert_eq!(confirmar(&volta, "outro", &codigo).await, 400);
        }
        assert_eq!(confirmar(&volta, &state, "").await, 200);
        confirmar(&volta, &state, &codigo.to_lowercase()).await;
    })
    .await
    .unwrap();
    let jwks = idp.jwks_json().await;
    assert!(conferir(&t.access_token, &jwks, idp.base(), &idp.url("/mcp")).is_ok());

    let e = login(&idp, |volta, _| async move {
        reqwest::get(volta.clone()).await.unwrap();
        for _ in 0..5 {
            confirmar(&volta, &state_de(&volta), "errado").await;
        }
    })
    .await
    .unwrap_err();
    assert!(e.contains("5 tentativas"), "{e}");

    // RFC 9207: a volta diz que veio de outro emissor.
    let e = login(&idp, |mut volta, _| async move {
        volta
            .query_pairs_mut()
            .append_pair("iss", "https://outro.exemplo");
        reqwest::get(volta).await.unwrap();
    })
    .await
    .unwrap_err();
    assert!(e.contains("outro emissor"), "{e}");
    std::env::remove_var("ZYLOS_MCP_OAUTH_DIR");
}
