//! Login OAuth 2.1 nos servidores MCP remotos (F37.16), pela especificação de autorização do
//! MCP 2025-06-18: o servidor responde 401 com `WWW-Authenticate`, os metadados do recurso
//! protegido (RFC 9728) apontam o servidor de autorização (RFC 8414), o zylos se registra
//! sozinho quando dá (RFC 7591) e faz o código de autorização com PKCE S256 e `resource`
//! (RFC 8707), recebendo a volta num endereço local (`127.0.0.1`).
//!
//! Os tokens ficam em `~/.zylos/mcp-oauth/<servidor>.json` (ou `ZYLOS_MCP_OAUTH_DIR`), só
//! para o usuário. O cliente MCP põe o `Authorization: Bearer` sozinho e renova quando vence.
//! O login em si é `zylos-cli mcp login <servidor>`.

use std::path::PathBuf;
use std::time::Duration;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// Quanto tempo a pessoa tem para terminar o login no navegador.
const TEMPO_LOGIN: Duration = Duration::from_secs(5 * 60);
/// Renova quando faltam menos que isto para vencer.
const FOLGA_S: i64 = 60;

/// A ficha do zylos (93.10), em `docs/oauth/zylos.json`. O endereço dela é o `client_id` nos
/// servidores que leem a ficha em vez de registrar o cliente; os dois têm de ser iguais.
pub const FICHA_DO_ZYLOS: &str = "https://vmcosta01.github.io/zylos-next/oauth/zylos.json";

/// Tokens de um servidor, com o que é preciso para renovar.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Tokens {
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: Option<String>,
    /// Quando o `access_token` vence (segundos Unix).
    #[serde(default)]
    pub expira_em: Option<i64>,
    pub token_endpoint: String,
    pub client_id: String,
    #[serde(default)]
    pub client_secret: Option<String>,
    /// URL canônica do servidor MCP (o `resource` dos pedidos); vazia no login direto.
    pub recurso: String,
    #[serde(default)]
    pub escopo: Option<String>,
}

/// O que o `mcp.toml` diz sobre o login (F55): cliente registrado à mão, escopos e
/// parâmetros a mais. Vazio = descoberta e registro automáticos.
#[derive(Debug, Clone, Default)]
pub struct OpcoesLogin {
    pub client_id: Option<String>,
    pub client_secret: Option<String>,
    /// Vazio = os escopos que o servidor anuncia.
    pub escopos: Vec<String>,
    /// Parâmetros a mais na URL de autorização.
    pub extras: Vec<(String, String)>,
}

/// `(client_id, client_secret)` do JSON de cliente OAuth baixado do Google Cloud
/// (`installed`, `web` ou na raiz). O erro nunca mostra o conteúdo: há segredo nele.
pub fn ler_cliente_arquivo(caminho: &std::path::Path) -> Result<(String, Option<String>), String> {
    let erro = |motivo: &str| format!("cliente OAuth {}: {motivo}", caminho.display());
    let texto = std::fs::read_to_string(caminho).map_err(|e| erro(&e.kind().to_string()))?;
    let v: Value = serde_json::from_str(&texto).map_err(|_| erro("não é JSON"))?;
    let c = v.get("installed").or_else(|| v.get("web")).unwrap_or(&v);
    let id = c["client_id"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| erro("sem client_id"))?;
    Ok((
        id.to_string(),
        c["client_secret"].as_str().map(str::to_string),
    ))
}

/// `~/x` vira a pasta do usuário + `x`; outros caminhos voltam como vieram.
pub fn expandir_casa(caminho: &str) -> PathBuf {
    let resto = caminho
        .strip_prefix("~/")
        .or_else(|| caminho.strip_prefix("~\\"));
    let casa = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"));
    match (resto, casa) {
        (Some(r), Some(c)) => PathBuf::from(c).join(r),
        _ => PathBuf::from(caminho),
    }
}

/// O que a descoberta achou.
#[derive(Debug, Clone, PartialEq)]
pub struct Metadados {
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub registration_endpoint: Option<String>,
    /// O servidor aceita o endereço de uma ficha como `client_id`.
    pub aceita_ficha: bool,
    pub escopos: Vec<String>,
    /// O emissor dos metadados: a volta que trouxer outro é recusada (RFC 9207).
    pub issuer: Option<String>,
}

fn agora() -> i64 {
    chrono::Utc::now().timestamp()
}

fn nome_valido(servidor: &str) -> Result<(), String> {
    if servidor.is_empty()
        || !servidor
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    {
        return Err(format!("nome de servidor MCP inválido: {servidor:?}"));
    }
    Ok(())
}

/// Onde os tokens ficam.
pub fn pasta_tokens() -> Option<PathBuf> {
    let amb = |k: &str| std::env::var(k).ok();
    if let Some(p) = amb("ZYLOS_MCP_OAUTH_DIR").filter(|p| !p.trim().is_empty()) {
        return Some(PathBuf::from(p));
    }
    Some(zylos_pensar::casa_zylos(&amb).join("mcp-oauth"))
}

fn arquivo(servidor: &str) -> Option<PathBuf> {
    nome_valido(servidor).ok()?;
    Some(pasta_tokens()?.join(format!("{servidor}.json")))
}

/// Os tokens guardados de um servidor, se houver.
pub fn ler(servidor: &str) -> Option<Tokens> {
    let t = std::fs::read_to_string(arquivo(servidor)?).ok()?;
    serde_json::from_str(&t).ok()
}

/// Grava só para o usuário (arquivo temporário e troca, para não deixar meio arquivo).
pub fn gravar(servidor: &str, tokens: &Tokens) -> Result<(), String> {
    nome_valido(servidor)?;
    let pasta = pasta_tokens().ok_or("sem pasta do usuário para os tokens")?;
    std::fs::create_dir_all(&pasta).map_err(|e| format!("{}: {e}", pasta.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&pasta, std::fs::Permissions::from_mode(0o700));
    }
    let destino = pasta.join(format!("{servidor}.json"));
    let temporario = pasta.join(format!(".{servidor}.{}.tmp", estado_aleatorio()));
    let corpo = serde_json::to_vec_pretty(tokens).map_err(|e| e.to_string())?;
    {
        let mut op = std::fs::OpenOptions::new();
        op.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            op.mode(0o600);
        }
        let mut f = op
            .open(&temporario)
            .map_err(|e| format!("{}: {e}", temporario.display()))?;
        use std::io::Write;
        f.write_all(&corpo).map_err(|e| e.to_string())?;
        f.sync_all().map_err(|e| e.to_string())?;
    }
    std::fs::rename(&temporario, &destino).map_err(|e| {
        let _ = std::fs::remove_file(&temporario);
        format!("{}: {e}", destino.display())
    })
}

/// Esquece os tokens de um servidor (logout).
pub fn apagar(servidor: &str) -> Result<bool, String> {
    let a = arquivo(servidor).ok_or("nome de servidor inválido")?;
    match std::fs::remove_file(&a) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!("{}: {e}", a.display())),
    }
}

/// URL canônica do servidor MCP: esquema e host em minúsculas, sem fragmento nem barra final.
pub fn recurso_canonico(url_mcp: &str) -> Result<String, String> {
    let mut u = url::Url::parse(url_mcp).map_err(|e| format!("URL do MCP inválida: {e}"))?;
    if u.host_str().is_none() {
        return Err("URL do MCP sem host".into());
    }
    u.set_fragment(None);
    // O `url` já põe esquema e host em minúsculas.
    let mut s = u.to_string();
    if u.query().is_none() {
        while s.ends_with('/') {
            s.pop();
        }
    }
    Ok(s)
}

/// Endpoint aceitável: `https`, ou `http` só no próprio computador.
pub fn endpoint_seguro(endpoint: &str) -> Result<url::Url, String> {
    let u = url::Url::parse(endpoint).map_err(|e| format!("endpoint inválido {endpoint}: {e}"))?;
    let local = matches!(
        u.host(),
        Some(url::Host::Domain("localhost"))
            | Some(url::Host::Ipv4(std::net::Ipv4Addr::LOCALHOST))
            | Some(url::Host::Ipv6(std::net::Ipv6Addr::LOCALHOST))
    );
    match u.scheme() {
        "https" => Ok(u),
        "http" if local => Ok(u),
        _ => Err(format!(
            "o endpoint OAuth {endpoint} não usa https; o zylos não manda credenciais assim"
        )),
    }
}

/// `(verificador, desafio)` do PKCE S256.
pub fn pkce() -> (String, String) {
    use rand::Rng;
    const ALFABETO: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~";
    let mut r = rand::thread_rng();
    let verificador: String = (0..64)
        .map(|_| ALFABETO[r.gen_range(0..ALFABETO.len())] as char)
        .collect();
    let desafio = desafio_s256(&verificador);
    (verificador, desafio)
}

fn desafio_s256(verificador: &str) -> String {
    use sha2::{Digest, Sha256};
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(verificador.as_bytes()))
}

/// Texto aleatório para o `state` (e nomes temporários).
pub fn estado_aleatorio() -> String {
    use rand::RngCore;
    let mut b = [0u8; 24];
    rand::thread_rng().fill_bytes(&mut b);
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b)
}

/// Código de confirmação de 6 caracteres, sem os que se confundem (0/O, 1/I/L).
fn codigo_confirmacao() -> String {
    use rand::Rng;
    const ALFABETO: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
    let mut r = rand::thread_rng();
    (0..6)
        .map(|_| ALFABETO[r.gen_range(0..ALFABETO.len())] as char)
        .collect()
}

/// Compara ignorando maiúsculas e espaços, sem parar na primeira letra diferente. O tamanho
/// do código não é segredo.
fn confirmacao_confere(esperado: &str, dado: &str) -> bool {
    let dado: String = dado
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_uppercase)
        .collect();
    if dado.len() != esperado.len() {
        return false;
    }
    dado.bytes()
        .zip(esperado.bytes())
        .fold(0u8, |dif, (a, b)| dif | (a ^ b))
        == 0
}

/// Escapa o mínimo para texto dentro de HTML.
fn escapar_html(texto: &str) -> String {
    texto
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// O `resource_metadata="..."` do cabeçalho `WWW-Authenticate`, se vier.
pub fn metadados_do_cabecalho(www_authenticate: &str) -> Option<String> {
    // O nome do parâmetro tem de começar no início ou depois de espaço/vírgula (não vale
    // `xresource_metadata=`), com espaços opcionais em volta do `=`.
    // O nome do parâmetro não diferencia maiúsculas (RFC 9110); minúsculas ASCII mantêm as
    // posições.
    let minusculo = www_authenticate.to_ascii_lowercase();
    let mut resto = None;
    for (i, _) in minusculo.match_indices("resource_metadata") {
        let antes = www_authenticate[..i].chars().last();
        if !matches!(antes, None | Some(' ' | ',')) {
            continue;
        }
        let depois = www_authenticate[i + "resource_metadata".len()..].trim_start();
        if let Some(r) = depois.strip_prefix('=') {
            resto = Some(r.trim_start());
            break;
        }
    }
    let resto = resto?;
    let valor = if let Some(r) = resto.strip_prefix('"') {
        &r[..r.find('"')?]
    } else {
        resto.split([',', ' ']).next()?
    };
    (!valor.is_empty()).then(|| valor.to_string())
}

async fn buscar_json(cliente: &reqwest::Client, url: &str) -> Result<Option<Value>, String> {
    endpoint_seguro(url)?;
    let r = cliente
        .get(url)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| format!("{url}: {e}"))?;
    if !r.status().is_success() {
        return Ok(None);
    }
    r.json::<Value>()
        .await
        .map(Some)
        .map_err(|_| format!("{url} não devolveu JSON"))
}

fn com_caminho_bem_conhecido(base: &url::Url, nome: &str, sufixo: &str) -> String {
    let mut u = base.clone();
    u.set_query(None);
    u.set_fragment(None);
    let caminho = sufixo.trim_end_matches('/');
    u.set_path(&format!("/.well-known/{nome}{caminho}"));
    u.to_string()
}

/// Descobre os endpoints do servidor de autorização de um servidor MCP.
pub async fn descobrir(
    cliente: &reqwest::Client,
    url_mcp: &str,
    www_authenticate: Option<&str>,
) -> Result<Metadados, String> {
    let mcp = url::Url::parse(url_mcp).map_err(|e| format!("URL do MCP inválida: {e}"))?;
    let mut tentativas = Vec::new();
    if let Some(u) = www_authenticate.and_then(metadados_do_cabecalho) {
        tentativas.push(u);
    } else {
        if mcp.path() != "/" && !mcp.path().is_empty() {
            tentativas.push(com_caminho_bem_conhecido(
                &mcp,
                "oauth-protected-resource",
                mcp.path(),
            ));
        }
        tentativas.push(com_caminho_bem_conhecido(
            &mcp,
            "oauth-protected-resource",
            "",
        ));
    }
    let mut recurso = None;
    for t in &tentativas {
        if let Some(v) = buscar_json(cliente, t).await? {
            recurso = Some(v);
            break;
        }
    }
    // Servidor que segue a versão 2025-03-26 do MCP (o da Atlassian) não publica o recurso: nela
    // o servidor de autorização é a própria origem do MCP.
    let recurso = recurso
        .unwrap_or_else(|| json!({"authorization_servers": [mcp.origin().ascii_serialization()]}));
    let emissor = recurso["authorization_servers"][0]
        .as_str()
        .ok_or("os metadados do recurso não dizem o servidor de autorização")?;
    let emissor_url = endpoint_seguro(emissor)?;
    let caminho = emissor_url.path().trim_end_matches('/').to_string();
    let candidatos = if caminho.is_empty() {
        vec![
            com_caminho_bem_conhecido(&emissor_url, "oauth-authorization-server", ""),
            com_caminho_bem_conhecido(&emissor_url, "openid-configuration", ""),
        ]
    } else {
        let mut junto = emissor_url.clone();
        junto.set_path(&format!("{caminho}/.well-known/openid-configuration"));
        vec![
            com_caminho_bem_conhecido(&emissor_url, "oauth-authorization-server", &caminho),
            com_caminho_bem_conhecido(&emissor_url, "openid-configuration", &caminho),
            junto.to_string(),
        ]
    };
    let mut meta = None;
    for c in &candidatos {
        if let Some(v) = buscar_json(cliente, c).await? {
            meta = Some(v);
            break;
        }
    }
    let meta = meta.ok_or("o servidor de autorização não publica os metadados")?;
    let campo = |k: &str| meta[k].as_str().map(str::to_string);
    let authorization_endpoint =
        campo("authorization_endpoint").ok_or("metadados sem authorization_endpoint")?;
    let token_endpoint = campo("token_endpoint").ok_or("metadados sem token_endpoint")?;
    endpoint_seguro(&authorization_endpoint)?;
    endpoint_seguro(&token_endpoint)?;
    let registration_endpoint = campo("registration_endpoint");
    if let Some(r) = &registration_endpoint {
        endpoint_seguro(r)?;
    }
    if let Some(m) = meta["code_challenge_methods_supported"].as_array() {
        if !m.iter().any(|x| x.as_str() == Some("S256")) {
            return Err("o servidor de autorização não oferece PKCE S256, que o MCP exige".into());
        }
    }
    let escopos = recurso["scopes_supported"]
        .as_array()
        .map(|l| {
            l.iter()
                .filter_map(|s| s.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    Ok(Metadados {
        authorization_endpoint,
        token_endpoint,
        registration_endpoint,
        aceita_ficha: meta["client_id_metadata_document_supported"] == true,
        escopos,
        issuer: campo("issuer"),
    })
}

/// Registro dinâmico do zylos como cliente público.
pub async fn registrar(
    cliente: &reqwest::Client,
    registration_endpoint: &str,
    redirect_uri: &str,
) -> Result<(String, Option<String>), String> {
    endpoint_seguro(registration_endpoint)?;
    let r = cliente
        .post(registration_endpoint)
        .json(&json!({
            "client_name": "zylos",
            // Sem isto vale "web", e há servidor que recusa a volta para o próprio computador.
            "application_type": "native",
            "redirect_uris": [redirect_uri],
            "grant_types": ["authorization_code", "refresh_token"],
            "response_types": ["code"],
            "token_endpoint_auth_method": "none",
        }))
        .send()
        .await
        .map_err(|e| format!("registro do cliente: {e}"))?;
    let status = r.status();
    let v: Value = r.json().await.unwrap_or(Value::Null);
    if !status.is_success() {
        return Err(format!(
            "registro do cliente recusado: {}",
            erro_oauth(&v, status)
        ));
    }
    let id = v["client_id"]
        .as_str()
        .ok_or("o registro não devolveu client_id")?
        .to_string();
    Ok((id, v["client_secret"].as_str().map(str::to_string)))
}

fn erro_oauth(v: &Value, status: reqwest::StatusCode) -> String {
    let limpo = |s: &str| s.chars().take(200).collect::<String>();
    match (v["error"].as_str(), v["error_description"].as_str()) {
        (Some(e), Some(d)) => format!("{} ({})", limpo(e), limpo(d)),
        (Some(e), None) => limpo(e),
        _ => format!("HTTP {status}"),
    }
}

/// URL que a pessoa abre no navegador.
#[allow(
    clippy::too_many_arguments,
    reason = "a URL de autorização leva todos os parâmetros do PKCE e do escopo"
)]
pub fn url_autorizacao(
    meta: &Metadados,
    client_id: &str,
    redirect_uri: &str,
    desafio: &str,
    estado: &str,
    recurso: &str,
    escopo: Option<&str>,
    extras: &[(String, String)],
) -> String {
    let mut u = match url::Url::parse(&meta.authorization_endpoint) {
        Ok(u) => u,
        Err(_) => return meta.authorization_endpoint.clone(),
    };
    {
        let mut q = u.query_pairs_mut();
        q.append_pair("response_type", "code")
            .append_pair("client_id", client_id)
            .append_pair("redirect_uri", redirect_uri)
            .append_pair("code_challenge", desafio)
            .append_pair("code_challenge_method", "S256")
            .append_pair("state", estado);
        if !recurso.is_empty() {
            q.append_pair("resource", recurso);
        }
        if let Some(e) = escopo.filter(|e| !e.is_empty()) {
            q.append_pair("scope", e);
        }
        for (k, v) in extras {
            q.append_pair(k, v);
        }
    }
    u.to_string()
}

async fn pedir_token(
    cliente: &reqwest::Client,
    token_endpoint: &str,
    form: &[(&str, &str)],
) -> Result<Value, String> {
    endpoint_seguro(token_endpoint)?;
    let r = cliente
        .post(token_endpoint)
        .header("Accept", "application/json")
        .form(form)
        .send()
        .await
        .map_err(|e| format!("pedido de token: {e}"))?;
    let status = r.status();
    let v: Value = r.json().await.unwrap_or(Value::Null);
    if !status.is_success() || v["access_token"].as_str().is_none() {
        return Err(format!("token recusado: {}", erro_oauth(&v, status)));
    }
    Ok(v)
}

fn expira(v: &Value) -> Option<i64> {
    v["expires_in"].as_i64().map(|s| agora() + s.max(0))
}

/// Troca o código de autorização pelos tokens.
#[allow(
    clippy::too_many_arguments,
    reason = "trocar o código precisa de metadados, cliente, código, verificador e retorno"
)]
pub async fn trocar_codigo(
    cliente: &reqwest::Client,
    meta: &Metadados,
    client_id: &str,
    client_secret: Option<&str>,
    codigo: &str,
    verificador: &str,
    redirect_uri: &str,
    recurso: &str,
) -> Result<Tokens, String> {
    let mut form = vec![
        ("grant_type", "authorization_code"),
        ("code", codigo),
        ("redirect_uri", redirect_uri),
        ("client_id", client_id),
        ("code_verifier", verificador),
    ];
    if !recurso.is_empty() {
        form.push(("resource", recurso));
    }
    if let Some(s) = client_secret {
        form.push(("client_secret", s));
    }
    let v = pedir_token(cliente, &meta.token_endpoint, &form).await?;
    Ok(Tokens {
        access_token: v["access_token"].as_str().unwrap_or_default().to_string(),
        refresh_token: v["refresh_token"].as_str().map(str::to_string),
        expira_em: expira(&v),
        token_endpoint: meta.token_endpoint.clone(),
        client_id: client_id.to_string(),
        client_secret: client_secret.map(str::to_string),
        recurso: recurso.to_string(),
        escopo: v["scope"].as_str().map(str::to_string),
    })
}

/// Renova com o `refresh_token`. Sem um novo na resposta, fica o antigo.
pub async fn renovar(cliente: &reqwest::Client, t: &Tokens) -> Result<Tokens, String> {
    let refresh = t
        .refresh_token
        .as_deref()
        .ok_or("sem refresh_token para renovar")?;
    let mut form = vec![
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh),
        ("client_id", t.client_id.as_str()),
    ];
    if !t.recurso.is_empty() {
        form.push(("resource", t.recurso.as_str()));
    }
    if let Some(s) = &t.client_secret {
        form.push(("client_secret", s.as_str()));
    }
    let v = pedir_token(cliente, &t.token_endpoint, &form).await?;
    let mut novo = t.clone();
    novo.access_token = v["access_token"].as_str().unwrap_or_default().to_string();
    if let Some(r) = v["refresh_token"].as_str() {
        novo.refresh_token = Some(r.to_string());
    }
    novo.expira_em = expira(&v);
    if let Some(e) = v["scope"].as_str() {
        novo.escopo = Some(e.to_string());
    }
    Ok(novo)
}

/// Uma renovação por vez para cada servidor (dois pedidos ao mesmo tempo não gastam o mesmo
/// `refresh_token`, que muitos servidores só aceitam uma vez).
fn trava(servidor: &str) -> std::sync::Arc<tokio::sync::Mutex<()>> {
    type Travas =
        std::sync::Mutex<std::collections::HashMap<String, std::sync::Arc<tokio::sync::Mutex<()>>>>;
    static T: std::sync::OnceLock<Travas> = std::sync::OnceLock::new();
    T.get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .entry(servidor.to_string())
        .or_default()
        .clone()
}

/// Token pronto para usar: o guardado se ainda vale, ou renovado.
pub async fn token_valido(servidor: &str, cliente: &reqwest::Client) -> Option<String> {
    let t = ler(servidor)?;
    if t.expira_em.is_none_or_folga() {
        return Some(t.access_token);
    }
    renovar_se_igual(servidor, cliente, &t.access_token).await
}

/// Renova já (o servidor recusou o token). Devolve o novo, se deu.
pub async fn renovar_agora(servidor: &str, cliente: &reqwest::Client) -> Option<String> {
    let t = ler(servidor)?;
    renovar_se_igual(servidor, cliente, &t.access_token).await
}

/// Renova se o token guardado ainda é `visto`; se outro pedido já renovou, usa o dele.
async fn renovar_se_igual(
    servidor: &str,
    cliente: &reqwest::Client,
    visto: &str,
) -> Option<String> {
    let t = trava(servidor);
    let _g = t.lock().await;
    let t = ler(servidor)?;
    if t.access_token != visto {
        return Some(t.access_token);
    }
    match renovar(cliente, &t).await {
        Ok(novo) => {
            if let Err(e) = gravar(servidor, &novo) {
                tracing::warn!(servidor, erro = %e, "não gravei o token MCP renovado");
            }
            Some(novo.access_token)
        }
        Err(e) => {
            tracing::warn!(servidor, erro = %e, "renovação do token MCP falhou");
            None
        }
    }
}

trait Folga {
    fn is_none_or_folga(&self) -> bool;
}

impl Folga for Option<i64> {
    /// Sem prazo conhecido, ou ainda longe de vencer.
    fn is_none_or_folga(&self) -> bool {
        match self {
            None => true,
            Some(e) => *e - agora() > FOLGA_S,
        }
    }
}

/// Um pedido HTTP mínimo: método, caminho com a consulta e corpo (só POST).
struct Pedido {
    metodo: String,
    alvo: String,
    corpo: String,
}

/// Lê um pedido HTTP mínimo. O prazo é total (cabeçalho e corpo): uma conexão parada não
/// segura o login.
async fn ler_pedido(s: &mut tokio::net::TcpStream) -> Option<Pedido> {
    tokio::time::timeout(Duration::from_secs(10), ler_pedido_sem_prazo(s))
        .await
        .ok()?
}

async fn ler_pedido_sem_prazo(s: &mut tokio::net::TcpStream) -> Option<Pedido> {
    const MAX_CORPO: usize = 4096;
    let mut buf = Vec::with_capacity(1024);
    let fim_cabecalho = loop {
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break i + 4;
        }
        if buf.len() > 8192 || s.read_buf(&mut buf).await.ok()? == 0 {
            return None;
        }
    };
    let cabecalho = String::from_utf8_lossy(&buf[..fim_cabecalho]).into_owned();
    let mut linhas = cabecalho.lines();
    let mut partes = linhas.next()?.split(' ');
    let metodo = partes.next()?.to_string();
    let alvo = partes.next()?.to_string();
    let tamanho: usize = linhas
        .filter_map(|l| l.split_once(':'))
        .find(|(nome, _)| nome.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, valor)| valor.trim().parse().ok())
        .unwrap_or(0);
    if tamanho > MAX_CORPO {
        return None;
    }
    let fim = fim_cabecalho + tamanho;
    while buf.len() < fim {
        if s.read_buf(&mut buf).await.ok()? == 0 {
            return None;
        }
    }
    let corpo = String::from_utf8_lossy(&buf[fim_cabecalho..fim]).into_owned();
    Some(Pedido {
        metodo,
        alvo,
        corpo,
    })
}

/// Formulário de confirmação. O `state` vai num campo escondido; o `code`, não vai.
fn formulario_confirmacao(estado: &str, errou: bool) -> String {
    let aviso = if errou {
        "<p>O código não confere. Tente de novo.</p>"
    } else {
        ""
    };
    format!(
        "<p>Digite o código de confirmação que o zylos mostrou.</p>{aviso}\
         <form method=\"post\" action=\"/callback\">\
         <input type=\"hidden\" name=\"state\" value=\"{}\">\
         <input name=\"confirmacao\" autocomplete=\"off\" autofocus>\
         <button>Confirmar</button></form>",
        escapar_html(estado)
    )
}

async fn responder_html(s: &mut tokio::net::TcpStream, status: &str, texto: &str) {
    responder_corpo(s, status, &format!("<p>{}</p>", escapar_html(texto))).await;
}

/// `conteudo` já é HTML: quem chama escapa o que veio de fora.
async fn responder_corpo(s: &mut tokio::net::TcpStream, status: &str, conteudo: &str) {
    let corpo = format!(
        "<!doctype html><html lang=\"pt-BR\"><meta charset=\"utf-8\"><title>zylos</title>\
         <body style=\"font-family:sans-serif;padding:2em\">{conteudo}</body></html>"
    );
    let r = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\n\
         Content-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\
         Referrer-Policy: no-referrer\r\nX-Frame-Options: DENY\r\n\
         Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; \
         form-action 'self'; frame-ancestors 'none'\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = s.write_all(r.as_bytes()).await;
    let _ = s.shutdown().await;
}

/// O login inteiro: descobre, registra (ou usa o cliente das `opcoes`), abre o navegador
/// com `abrir`, espera a volta no endereço local, troca o código e grava os tokens.
pub async fn entrar(
    servidor: &str,
    url_mcp: &str,
    opcoes: &OpcoesLogin,
    abrir: impl Fn(&str),
    mostrar_codigo: impl Fn(&str),
) -> Result<Tokens, String> {
    nome_valido(servidor)?;
    // O token iria depois em texto aberto: servidor MCP remoto só por https.
    endpoint_seguro(url_mcp)?;
    let cliente = cliente_do_login()?;
    let recurso = recurso_canonico(url_mcp)?;
    let r = cliente
        .post(url_mcp)
        .header("Accept", "application/json, text/event-stream")
        .header("MCP-Protocol-Version", crate::mcp::VERSAO_PROTOCOLO)
        .json(
            &json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {
                "protocolVersion": crate::mcp::VERSAO_PROTOCOLO,
                "capabilities": {},
                "clientInfo": {"name": "zylos", "version": env!("CARGO_PKG_VERSION")}
            }}),
        )
        .send()
        .await
        .map_err(|e| format!("não alcancei {url_mcp}: {e}"))?;
    let client_id = opcoes.client_id.as_deref().filter(|c| !c.is_empty());
    // Os servidores do Google respondem ao `initialize` sem token (só as ferramentas pedem):
    // com cliente configurado, o login segue pela descoberta.
    if r.status().is_success() && client_id.is_none() {
        return Err(format!("o servidor MCP {servidor} não pede login"));
    }
    let www = r
        .headers()
        .get(reqwest::header::WWW_AUTHENTICATE)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let meta = descobrir(&cliente, url_mcp, www.as_deref()).await?;
    entrar_em(servidor, &meta, &recurso, opcoes, abrir, mostrar_codigo).await
}

pub(crate) fn cliente_do_login() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| e.to_string())
}

/// O login num servidor de autorização já conhecido. `recurso` vazio = não é um servidor MCP.
pub async fn entrar_em(
    servidor: &str,
    meta: &Metadados,
    recurso: &str,
    opcoes: &OpcoesLogin,
    abrir: impl Fn(&str),
    mostrar_codigo: impl Fn(&str),
) -> Result<Tokens, String> {
    nome_valido(servidor)?;
    let cliente = cliente_do_login()?;
    let client_id = opcoes.client_id.as_deref().filter(|c| !c.is_empty());
    let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("não abri a porta local para a volta do login: {e}"))?;
    let porta = ouvinte.local_addr().map_err(|e| e.to_string())?.port();
    let redirect_uri = format!("http://127.0.0.1:{porta}/callback");
    let (client_id, client_secret) = match client_id {
        Some(c) => (c.to_string(), opcoes.client_secret.clone()),
        None => match &meta.registration_endpoint {
            Some(reg) => registrar(&cliente, reg, &redirect_uri).await?,
            None if meta.aceita_ficha => (FICHA_DO_ZYLOS.to_string(), None),
            None => {
                return Err(format!(
                    "o servidor de autorização de {servidor} não aceita registro automático: \
                     ponha `oauth_client_id` no mcp.toml"
                ))
            }
        },
    };
    let (verificador, desafio) = pkce();
    let estado = estado_aleatorio();
    let confirmacao = codigo_confirmacao();
    mostrar_codigo(&confirmacao);
    let escopos = if opcoes.escopos.is_empty() {
        &meta.escopos
    } else {
        &opcoes.escopos
    };
    let escopo = (!escopos.is_empty()).then(|| escopos.join(" "));
    abrir(&url_autorizacao(
        meta,
        &client_id,
        &redirect_uri,
        &desafio,
        &estado,
        recurso,
        escopo.as_deref(),
        &opcoes.extras,
    ));
    let codigo = tokio::time::timeout(TEMPO_LOGIN, async {
        // O primeiro `code` que chega vale; o POST só conclui com o código certo.
        let mut codigo_oauth: Option<String> = None;
        let mut tentativas = 0u32;
        loop {
            let Ok((mut s, _)) = ouvinte.accept().await else {
                continue;
            };
            let Some(pedido) = ler_pedido(&mut s).await else {
                continue;
            };
            let Ok(u) = url::Url::parse(&format!("http://127.0.0.1{}", pedido.alvo)) else {
                responder_html(&mut s, "400 Bad Request", "Pedido estranho.").await;
                continue;
            };
            if u.path() != "/callback" {
                responder_html(&mut s, "404 Not Found", "Nada aqui.").await;
                continue;
            }
            // A volta do servidor traz os campos na URL; o formulário, no corpo.
            let q: std::collections::HashMap<String, String> = match pedido.metodo.as_str() {
                "GET" => u.query_pairs().into_owned().collect(),
                "POST" => url::form_urlencoded::parse(pedido.corpo.as_bytes())
                    .into_owned()
                    .collect(),
                _ => {
                    responder_html(&mut s, "405 Method Not Allowed", "Método não aceito.").await;
                    continue;
                }
            };
            if q.get("state").map(String::as_str) != Some(estado.as_str()) {
                // Outra página batendo na porta local não derruba o login nem gasta tentativa:
                // só conta o pedido com o `state` certo.
                responder_html(&mut s, "400 Bad Request", "O login não confere.").await;
                continue;
            }
            if pedido.metodo == "GET" {
                // RFC 9207: a volta que diz o emissor tem de dizer o que foi descoberto.
                if let (Some(esperado), Some(iss)) = (&meta.issuer, q.get("iss")) {
                    if iss != esperado {
                        responder_html(&mut s, "400 Bad Request", "O login não confere.").await;
                        return Err("a volta do login veio de outro emissor".to_string());
                    }
                }
                if let Some(e) = q.get("error") {
                    responder_html(
                        &mut s,
                        "200 OK",
                        "O login foi recusado. Pode fechar esta aba.",
                    )
                    .await;
                    let e: String = e.chars().filter(|c| !c.is_control()).take(100).collect();
                    return Err(format!("o servidor de autorização recusou: {e}"));
                }
                let Some(c) = q.get("code") else {
                    responder_html(&mut s, "400 Bad Request", "Faltou o código.").await;
                    return Err("a volta do login não trouxe o código".to_string());
                };
                codigo_oauth.get_or_insert_with(|| c.clone());
                responder_corpo(&mut s, "200 OK", &formulario_confirmacao(&estado, false)).await;
                continue;
            }
            let Some(codigo) = &codigo_oauth else {
                responder_html(&mut s, "400 Bad Request", "Confirme depois da volta.").await;
                continue;
            };
            let dado = q.get("confirmacao").map_or("", String::as_str);
            if confirmacao_confere(&confirmacao, dado) {
                responder_html(
                    &mut s,
                    "200 OK",
                    "Pronto, login feito. Pode fechar esta aba.",
                )
                .await;
                return Ok(codigo.clone());
            }
            tentativas += 1;
            if tentativas >= 5 {
                responder_html(
                    &mut s,
                    "200 OK",
                    "Muitas tentativas erradas. O login foi encerrado.",
                )
                .await;
                return Err("o código de confirmação não conferiu em 5 tentativas".to_string());
            }
            responder_corpo(&mut s, "200 OK", &formulario_confirmacao(&estado, true)).await;
        }
    })
    .await
    .map_err(|_| "o login não terminou em 5 minutos".to_string())??;
    let tokens = trocar_codigo(
        &cliente,
        meta,
        &client_id,
        client_secret.as_deref(),
        &codigo,
        &verificador,
        &redirect_uri,
        recurso,
    )
    .await?;
    gravar(servidor, &tokens)?;
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Os testes mexem em `ZYLOS_MCP_OAUTH_DIR`: um por vez.
    pub(crate) fn trava_ambiente() -> std::sync::MutexGuard<'static, ()> {
        static T: std::sync::Mutex<()> = std::sync::Mutex::new(());
        T.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn recurso_canonico_tira_barra_e_fragmento() {
        assert_eq!(
            recurso_canonico("HTTPS://Exemplo.COM/mcp/#x").unwrap(),
            "https://exemplo.com/mcp"
        );
        assert_eq!(
            recurso_canonico("https://exemplo.com/").unwrap(),
            "https://exemplo.com"
        );
        assert!(recurso_canonico("nada").is_err());
    }

    /// Quem lê a ficha recusa se o endereço dentro dela não for o mesmo de onde ela veio. A porta
    /// da volta não conta (RFC 8252), por isso a ficha não traz nenhuma.
    #[test]
    fn ficha_publicada_e_a_do_client_id() {
        let ficha: Value =
            serde_json::from_str(include_str!("../../../docs/oauth/zylos.json")).unwrap();
        assert_eq!(ficha["client_id"], FICHA_DO_ZYLOS);
        assert_eq!(ficha["redirect_uris"], json!(["http://127.0.0.1/callback"]));
        assert_eq!(ficha["token_endpoint_auth_method"], "none");
    }

    #[test]
    fn pkce_s256() {
        let (v, d) = pkce();
        assert_eq!(v.len(), 64);
        assert!(v
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._~".contains(&b)));
        assert_eq!(d, desafio_s256(&v));
        // Conferido fora (Python hashlib + base64url sem preenchimento).
        assert_eq!(
            desafio_s256("dBjftJeZ4CVP-mJ92K1rmF8bkHBnG0A98kDpEXAMPLE"),
            "BGfq_OiQiis9SCfkCn3zqN9Aw3XZ68_1Be39anxQjYU"
        );
        assert_ne!(estado_aleatorio(), estado_aleatorio());
    }

    #[test]
    fn le_resource_metadata_do_cabecalho() {
        assert_eq!(
            metadados_do_cabecalho(
                r#"Bearer realm="mcp", resource_metadata="https://a/.well-known/oauth-protected-resource""#
            )
            .as_deref(),
            Some("https://a/.well-known/oauth-protected-resource")
        );
        assert_eq!(
            metadados_do_cabecalho("Bearer resource_metadata=https://b/x, erro=1").as_deref(),
            Some("https://b/x")
        );
        assert_eq!(metadados_do_cabecalho("Bearer realm=\"x\""), None);
        assert_eq!(
            metadados_do_cabecalho(
                r#"Bearer xresource_metadata="https://mau", resource_metadata = "https://bom""#
            )
            .as_deref(),
            Some("https://bom")
        );
    }

    #[test]
    fn so_https_ou_local() {
        assert!(endpoint_seguro("https://auth.exemplo.com/token").is_ok());
        assert!(endpoint_seguro("http://127.0.0.1:9/token").is_ok());
        assert!(endpoint_seguro("http://localhost/token").is_ok());
        assert!(endpoint_seguro("http://[::1]:1/token").is_ok());
        assert!(endpoint_seguro("http://auth.exemplo.com/token").is_err());
        assert!(endpoint_seguro("http://127.0.0.1.exemplo.com/token").is_err());
        assert!(endpoint_seguro("file:///etc/passwd").is_err());
    }

    #[test]
    fn grava_le_e_apaga() {
        let _t = trava_ambiente();
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("ZYLOS_MCP_OAUTH_DIR", d.path());
        let t = Tokens {
            access_token: "a".into(),
            refresh_token: Some("r".into()),
            expira_em: Some(1),
            token_endpoint: "https://x/token".into(),
            client_id: "c".into(),
            client_secret: None,
            recurso: "https://x/mcp".into(),
            escopo: None,
        };
        gravar("srv", &t).unwrap();
        assert_eq!(ler("srv"), Some(t));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let m = std::fs::metadata(d.path().join("srv.json")).unwrap();
            assert_eq!(m.permissions().mode() & 0o777, 0o600);
        }
        assert!(gravar(
            "../fora",
            &Tokens {
                ..ler("srv").unwrap()
            }
        )
        .is_err());
        assert!(apagar("srv").unwrap());
        assert!(!apagar("srv").unwrap());
        assert_eq!(ler("srv"), None);
        std::env::remove_var("ZYLOS_MCP_OAUTH_DIR");
    }

    #[test]
    fn url_de_autorizacao_tem_pkce_e_recurso() {
        let m = Metadados {
            authorization_endpoint: "https://a/authorize?x=1".into(),
            token_endpoint: "https://a/token".into(),
            registration_endpoint: None,
            aceita_ficha: false,
            escopos: vec![],
            issuer: None,
        };
        let u = url::Url::parse(&url_autorizacao(
            &m,
            "cli",
            "http://127.0.0.1:5/callback",
            "dd",
            "ee",
            "https://r/mcp",
            Some("ler escrever"),
            &[("access_type".into(), "offline".into())],
        ))
        .unwrap();
        let q: std::collections::HashMap<_, _> = u.query_pairs().into_owned().collect();
        assert_eq!(q["x"], "1");
        assert_eq!(q["code_challenge_method"], "S256");
        assert_eq!(q["code_challenge"], "dd");
        assert_eq!(q["state"], "ee");
        assert_eq!(q["resource"], "https://r/mcp");
        assert_eq!(q["scope"], "ler escrever");
        assert_eq!(q["response_type"], "code");
        assert_eq!(q["access_type"], "offline");
    }

    #[test]
    fn le_cliente_do_google_sem_mostrar_o_segredo() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("c.json");
        for (json, id) in [
            (
                r#"{"installed":{"client_id":"id1","client_secret":"s1"}}"#,
                "id1",
            ),
            (r#"{"web":{"client_id":"id2","client_secret":"s1"}}"#, "id2"),
        ] {
            std::fs::write(&p, json).unwrap();
            assert_eq!(
                ler_cliente_arquivo(&p).unwrap(),
                (id.to_string(), Some("s1".to_string()))
            );
        }
        std::fs::write(&p, r#"{"installed":{"client_secret":"segredo-x"}}"#).unwrap();
        let e = ler_cliente_arquivo(&p).unwrap_err();
        assert!(
            e.contains("sem client_id") && !e.contains("segredo-x"),
            "{e}"
        );
        std::fs::write(&p, "segredo-y").unwrap();
        assert!(!ler_cliente_arquivo(&p).unwrap_err().contains("segredo-y"));
        assert_eq!(expandir_casa("/tmp/x"), PathBuf::from("/tmp/x"));
    }

    /// Servidor MCP com OAuth de mentira, de ponta a ponta: 401, descoberta, registro,
    /// autorização com PKCE, troca, renovação e o cliente MCP usando o token.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    #[allow(
        clippy::await_holding_lock,
        reason = "a trava do ambiente fica de propósito durante todo o teste"
    )]
    async fn login_de_ponta_a_ponta_e_renovacao() {
        use axum::extract::{Form, Query, State};
        use axum::http::{HeaderMap, StatusCode};
        use axum::response::{IntoResponse, Redirect, Response};
        use axum::routing::{get, post};
        use std::collections::HashMap;
        use std::sync::{Arc, Mutex};

        #[derive(Clone, Default)]
        struct Est {
            base: Arc<Mutex<String>>,
            desafio: Arc<Mutex<String>>,
            valido: Arc<Mutex<String>>,
        }
        async fn mcp(State(e): State<Est>, cab: HeaderMap, corpo: String) -> Response {
            let esperado = format!("Bearer {}", e.valido.lock().unwrap());
            let ok = cab.get("authorization").and_then(|v| v.to_str().ok()) == Some(&esperado);
            if !ok {
                let b = e.base.lock().unwrap().clone();
                return (
                    StatusCode::UNAUTHORIZED,
                    [(
                        "WWW-Authenticate",
                        format!(r#"Bearer resource_metadata="{b}/.well-known/oauth-protected-resource/mcp""#),
                    )],
                )
                    .into_response();
            }
            let v: Value = serde_json::from_str(&corpo).unwrap();
            if v.get("id").is_none() {
                return StatusCode::ACCEPTED.into_response();
            }
            axum::Json(json!({"jsonrpc": "2.0", "id": v["id"], "result": {
                "protocolVersion": "2025-06-18", "capabilities": {}, "serverInfo": {"name": "t", "version": "1"}
            }}))
            .into_response()
        }
        async fn recurso(State(e): State<Est>) -> axum::Json<Value> {
            let b = e.base.lock().unwrap().clone();
            axum::Json(
                json!({"resource": format!("{b}/mcp"), "authorization_servers": [b], "scopes_supported": ["mcp"]}),
            )
        }
        async fn autorizacao(State(e): State<Est>) -> axum::Json<Value> {
            let b = e.base.lock().unwrap().clone();
            axum::Json(json!({
                "issuer": b,
                "authorization_endpoint": format!("{b}/authorize"),
                "token_endpoint": format!("{b}/token"),
                "registration_endpoint": format!("{b}/register"),
                "code_challenge_methods_supported": ["S256"]
            }))
        }
        async fn registro(axum::Json(v): axum::Json<Value>) -> axum::Json<Value> {
            assert_eq!(v["token_endpoint_auth_method"], "none");
            axum::Json(json!({"client_id": "cid"}))
        }
        async fn autorizar(
            State(e): State<Est>,
            Query(q): Query<HashMap<String, String>>,
        ) -> Redirect {
            assert_eq!(q["code_challenge_method"], "S256");
            assert_eq!(q["client_id"], "cid");
            assert_eq!(q["scope"], "mcp");
            assert!(q["resource"].ends_with("/mcp"));
            *e.desafio.lock().unwrap() = q["code_challenge"].clone();
            Redirect::to(&format!(
                "{}?code=codigo1&state={}",
                q["redirect_uri"], q["state"]
            ))
        }
        async fn token(State(e): State<Est>, Form(f): Form<HashMap<String, String>>) -> Response {
            assert!(f["resource"].ends_with("/mcp"));
            let novo = match f["grant_type"].as_str() {
                "authorization_code" => {
                    if desafio_s256(&f["code_verifier"]) != *e.desafio.lock().unwrap()
                        || f["code"] != "codigo1"
                    {
                        return (
                            StatusCode::BAD_REQUEST,
                            axum::Json(json!({"error": "invalid_grant"})),
                        )
                            .into_response();
                    }
                    "t1"
                }
                "refresh_token" => {
                    assert_eq!(f["refresh_token"], "r1");
                    "t2"
                }
                _ => unreachable!(),
            };
            *e.valido.lock().unwrap() = novo.to_string();
            let mut v = json!({"access_token": novo, "token_type": "Bearer", "expires_in": 3600});
            if novo == "t1" {
                v["refresh_token"] = json!("r1");
            }
            axum::Json(v).into_response()
        }

        let _t = trava_ambiente();
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("ZYLOS_MCP_OAUTH_DIR", d.path());
        let est = Est::default();
        let app = axum::Router::new()
            .route("/mcp", post(mcp))
            .route("/.well-known/oauth-protected-resource/mcp", get(recurso))
            .route("/.well-known/oauth-authorization-server", get(autorizacao))
            .route("/register", post(registro))
            .route("/authorize", get(autorizar))
            .route("/token", post(token))
            .with_state(est.clone());
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        *est.base.lock().unwrap() = base.clone();
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });

        // O "navegador": segue o redirecionamento do /authorize até a volta local,
        // confere que o login ainda não terminou e manda o POST com o código.
        let codigo = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
        let codigo_navegador = codigo.clone();
        let abrir = |url: &str| {
            let url = url.to_string();
            let codigo = codigo_navegador.clone();
            tokio::spawn(async move {
                let c = reqwest::Client::builder()
                    .redirect(reqwest::redirect::Policy::none())
                    .build()
                    .unwrap();
                let r = c.get(&url).send().await.unwrap();
                let destino = r.headers()["location"].to_str().unwrap().to_string();
                let r = c.get(&destino).send().await.unwrap();
                assert!(r.status().is_success());
                let texto = r.text().await.unwrap();
                assert!(texto.contains("name=\"confirmacao\""), "{texto}");
                assert!(!texto.contains("codigo1"), "o code não vai na página");
                // O login ainda não terminou: o código do terminal é o que falta.
                let codigo = codigo.lock().unwrap().clone();
                assert!(!codigo.is_empty());
                let u = url::Url::parse(&destino).unwrap();
                let state = u
                    .query_pairs()
                    .find(|(k, _)| k == "state")
                    .map(|(_, v)| v.into_owned())
                    .unwrap();
                let r = c
                    .post(u.join("/callback").unwrap())
                    .form(&[("state", state.as_str()), ("confirmacao", codigo.as_str())])
                    .send()
                    .await
                    .unwrap();
                assert!(r.status().is_success());
            });
        };
        let mostrar_codigo = |c: &str| {
            *codigo.lock().unwrap() = c.to_string();
        };
        let url_mcp = format!("{base}/mcp");
        let t = entrar(
            "teste",
            &url_mcp,
            &OpcoesLogin::default(),
            abrir,
            mostrar_codigo,
        )
        .await
        .unwrap();
        assert_eq!(t.access_token, "t1");
        assert_eq!(t.client_id, "cid");
        assert_eq!(ler("teste").unwrap().refresh_token.as_deref(), Some("r1"));

        // Vencido: o cliente MCP renova sozinho e conecta com o token novo.
        let mut v = ler("teste").unwrap();
        v.expira_em = Some(agora() - 10);
        gravar("teste", &v).unwrap();
        let cfg = crate::mcp::ConfigServidor {
            nome: "teste".into(),
            url: Some(url_mcp.clone()),
            ligado: true,
            ..Default::default()
        };
        crate::mcp::ClienteMcp::conectar(&cfg).await.unwrap();
        let v = ler("teste").unwrap();
        assert_eq!(v.access_token, "t2");
        assert_eq!(
            v.refresh_token.as_deref(),
            Some("r1"),
            "fica o refresh antigo"
        );

        // Sem login, o erro diz o comando.
        apagar("teste").unwrap();
        let e = crate::mcp::ClienteMcp::conectar(&cfg).await.err().unwrap();
        assert!(e.to_string().contains("zylos-cli mcp login teste"), "{e}");
        std::env::remove_var("ZYLOS_MCP_OAUTH_DIR");
    }

    #[test]
    fn confirmacao_ignora_maiusculas_e_espacos() {
        assert!(confirmacao_confere("ABC234", " abc 234 "));
        assert!(confirmacao_confere("ABC234", "abc234"));
        assert!(!confirmacao_confere("ABC234", "ABC235"));
        assert!(!confirmacao_confere("ABC234", "ABC23"));
        assert!(!confirmacao_confere("ABC234", ""));
    }

    #[test]
    fn codigo_confirmacao_tem_seis_caracteres_sem_ambiguos() {
        for _ in 0..20 {
            let c = codigo_confirmacao();
            assert_eq!(c.len(), 6, "{c}");
            assert!(
                c.chars()
                    .all(|ch| "ABCDEFGHJKMNPQRSTUVWXYZ23456789".contains(ch)),
                "{c}"
            );
        }
    }
}
