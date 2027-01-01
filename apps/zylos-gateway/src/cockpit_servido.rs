//! F18.5 e 18.6: o gateway serve o cockpit (o `dist/` do Trunk), para quem sobe só o gateway
//! (Docker, `cargo install`, serviço) ter interface sem Trunk nem Cloudflare.
//!
//! Pasta: `ZYLOS_COCKPIT_DIR` (vazia desliga; o app desktop serve o cockpit pelo Tauri), senão
//! `cockpit/` ao lado do binário, senão `/usr/share/zylos/cockpit`. Só vale se tiver `index.html`.
//!
//! - `index.html` sai com o meta `zylos-gateway-url` = `mesma-origem` (quando vazio no arquivo):
//!   o cockpit chama a API na própria origem. Vale também para qualquer rota que não é arquivo
//!   (as rotas do cockpit são do lado do navegador).
//! - Cabeçalhos (18.6): CSP só com a própria origem e os `sha256` de cada `<script>` embutido do
//!   `index.html`, calculados na carga (nada de `'unsafe-inline'` para script),
//!   `frame-ancestors 'none'`; cache imutável para os arquivos com hash do Trunk
//!   (`zylos-cockpit-*`) e `no-cache` para o resto.
//! - `/api/...` nunca cai no cockpit: rota de API que não existe segue 404.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{header, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Router;
use base64::Engine;
use sha2::{Digest, Sha256};
use tower::ServiceExt;
use tower_http::services::ServeDir;
use zylos_live_comm::security::{permissoes_para, PERMISSOES_PADRAO, PERMISSOES_PAGINA};

const META_VAZIO: &str = r#"name="zylos-gateway-url" content="""#;
const META_MESMA_ORIGEM: &str = r#"name="zylos-gateway-url" content="mesma-origem""#;

/// A pasta do cockpit, se existe uma com `index.html`.
pub fn pasta_do_ambiente(amb: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let candidatas: Vec<PathBuf> = match amb("ZYLOS_COCKPIT_DIR") {
        Some(v) if v.trim().is_empty() => return None,
        Some(v) => vec![PathBuf::from(v)],
        None => {
            let mut c = Vec::new();
            if let Some(d) = std::env::current_exe()
                .ok()
                .and_then(|e| e.parent().map(Path::to_path_buf))
            {
                c.push(d.join("cockpit"));
            }
            c.push(PathBuf::from("/usr/share/zylos/cockpit"));
            c
        }
    };
    candidatas
        .into_iter()
        .find(|p| p.join("index.html").is_file())
}

struct Cockpit {
    pasta: PathBuf,
    index: String,
    csp: String,
}

/// Os `sha256-...` de cada `<script>` sem `src` do HTML.
fn hashes_dos_scripts(html: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut resto = html;
    while let Some(i) = resto.find("<script") {
        let depois = &resto[i..];
        let Some(fim_tag) = depois.find('>') else {
            break;
        };
        let tag = &depois[..fim_tag];
        let corpo_ini = fim_tag + 1;
        let Some(fim) = depois[corpo_ini..].find("</script>") else {
            break;
        };
        let corpo = &depois[corpo_ini..corpo_ini + fim];
        if !tag.contains(" src=") && !tag.contains(" src =") {
            let h = Sha256::digest(corpo.as_bytes());
            v.push(format!(
                "'sha256-{}'",
                base64::engine::general_purpose::STANDARD.encode(h)
            ));
        }
        resto = &depois[corpo_ini + fim..];
    }
    v
}

fn csp_para(index: &str) -> String {
    let scripts = hashes_dos_scripts(index).join(" ");
    format!(
        "default-src 'self'; script-src 'self' 'wasm-unsafe-eval' {scripts}; \
         style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; media-src 'self' data: blob:; \
         font-src 'self' data:; \
         connect-src 'self'; worker-src 'self' blob:; manifest-src 'self'; object-src 'none'; \
         frame-src http://localhost:* http://127.0.0.1:*; \
         frame-ancestors 'none'; base-uri 'self'; form-action 'self'"
    )
}

impl Cockpit {
    fn abrir(pasta: PathBuf) -> std::io::Result<Self> {
        let bruto = std::fs::read_to_string(pasta.join("index.html"))?;
        let index = bruto.replacen(META_VAZIO, META_MESMA_ORIGEM, 1);
        let csp = csp_para(&index);
        Ok(Self { pasta, index, csp })
    }

    fn cabecalhos(&self, r: &mut Response, cache: &'static str) {
        let h = r.headers_mut();
        if let Ok(v) = HeaderValue::from_str(&self.csp) {
            h.insert(header::CONTENT_SECURITY_POLICY, v);
        }
        h.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    }

    fn pagina(&self, caminho: &str) -> Response {
        let mut r = (
            [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
            self.index.clone(),
        )
            .into_response();
        self.cabecalhos(&mut r, "no-cache");
        // O ditado do chat pede o microfone; a sala já tem a sua regra, com a câmera.
        if permissoes_para(caminho) == PERMISSOES_PADRAO {
            r.headers_mut().insert(
                header::HeaderName::from_static("permissions-policy"),
                HeaderValue::from_static(PERMISSOES_PAGINA),
            );
        }
        r
    }
}

fn cache_do_arquivo(caminho: &str) -> &'static str {
    if caminho.starts_with("/zylos-cockpit-") {
        "public, max-age=31536000, immutable"
    } else if caminho.starts_with("/icons/") || caminho.starts_with("/fonts/") {
        "public, max-age=604800"
    } else {
        "no-cache"
    }
}

async fn servir(State(c): State<Arc<Cockpit>>, req: Request) -> Response {
    let caminho = req.uri().path().to_string();
    if caminho.starts_with("/api/") || caminho == "/api" {
        return (StatusCode::NOT_FOUND, "não encontrado").into_response();
    }
    if req.method() != Method::GET && req.method() != Method::HEAD {
        return StatusCode::METHOD_NOT_ALLOWED.into_response();
    }
    if caminho == "/" || caminho == "/index.html" {
        return c.pagina(&caminho);
    }
    let r = ServeDir::new(&c.pasta)
        .append_index_html_on_directories(false)
        .oneshot(req)
        .await;
    match r {
        Ok(r) if r.status().is_success() || r.status() == StatusCode::NOT_MODIFIED => {
            let mut r = r.map(Body::new);
            c.cabecalhos(&mut r, cache_do_arquivo(&caminho));
            r
        }
        // Não é arquivo: rota do cockpit (do lado do navegador).
        _ => c.pagina(&caminho),
    }
}

/// Rota de reserva que serve o cockpit da pasta, ou `None` se não há cockpit.
pub fn rotas(pasta: Option<PathBuf>) -> Option<Router> {
    let pasta = pasta?;
    match Cockpit::abrir(pasta.clone()) {
        Ok(c) => {
            tracing::info!(pasta = %pasta.display(), "cockpit servido pelo gateway");
            Some(Router::new().fallback(servir).with_state(Arc::new(c)))
        }
        Err(e) => {
            tracing::warn!(pasta = %pasta.display(), erro = %e, "cockpit não carregou");
            None
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn hash_de_cada_script_embutido() {
        let html = r#"<script>a()</script><script src="/x.js"></script>
            <script type="module">import init from '/z.js';</script>"#;
        let h = hashes_dos_scripts(html);
        assert_eq!(h.len(), 2, "{h:?}");
        let esperado = base64::engine::general_purpose::STANDARD.encode(Sha256::digest(b"a()"));
        assert_eq!(h[0], format!("'sha256-{esperado}'"));
    }

    #[test]
    fn csp_deixa_tocar_a_voz_do_agente_da_sala() {
        // F49.11: a voz do agente chega como `data:audio/mpeg`.
        let csp = csp_para("<html></html>");
        assert!(csp.contains("media-src 'self' data: blob:"), "{csp}");
        assert!(csp.contains("default-src 'self'"));
    }

    #[test]
    fn cache_por_tipo_de_arquivo() {
        assert!(cache_do_arquivo("/zylos-cockpit-abc123_bg.wasm").contains("immutable"));
        assert_eq!(cache_do_arquivo("/extras.js"), "no-cache");
        assert_eq!(cache_do_arquivo("/sw.js"), "no-cache");
    }

    #[tokio::test]
    async fn serve_o_cockpit_com_cabecalhos_e_rotas_do_navegador() {
        use axum::routing::get;
        let d = tempfile::tempdir().unwrap();
        std::fs::write(
            d.path().join("index.html"),
            r#"<html><head><meta name="zylos-gateway-url" content="" />
            <script>tema()</script></head><body></body></html>"#,
        )
        .unwrap();
        std::fs::write(d.path().join("zylos-cockpit-abc123.js"), "js").unwrap();
        std::fs::write(d.path().join("sw.js"), "sw").unwrap();
        let app = Router::new()
            .route("/api/v1/existe", get(|| async { "api" }))
            .merge(rotas(Some(d.path().into())).unwrap())
            .layer(axum::middleware::from_fn(
                crate::security_headers::security_headers,
            ));
        let pedir = |u: &str| {
            let app = app.clone();
            let u = u.to_string();
            async move {
                let r = app
                    .oneshot(Request::get(&u).body(Body::empty()).unwrap())
                    .await
                    .unwrap();
                let st = r.status();
                let h = r.headers().clone();
                let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
                (st, h, String::from_utf8_lossy(&b).into_owned())
            }
        };
        let (st, h, corpo) = pedir("/").await;
        assert_eq!(st, StatusCode::OK);
        assert!(corpo.contains(r#"content="mesma-origem""#), "{corpo}");
        let csp = h["content-security-policy"].to_str().unwrap();
        let tema = base64::engine::general_purpose::STANDARD.encode(Sha256::digest(b"tema()"));
        assert!(csp.contains(&format!("'sha256-{tema}'")), "{csp}");
        assert!(
            csp.contains("frame-ancestors 'none'")
                && !csp.contains("script-src 'self' 'unsafe-inline'")
        );
        assert_eq!(h["cache-control"], "no-cache");
        assert_eq!(h["x-frame-options"], "DENY");
        assert_eq!(h["permissions-policy"], PERMISSOES_PAGINA);
        let (_, h, _) = pedir("/sala/abc").await;
        assert_eq!(
            h["permissions-policy"],
            zylos_live_comm::security::PERMISSOES_SALA
        );
        let (_, h, _) = pedir("/api/v1/existe").await;
        assert_eq!(h["permissions-policy"], PERMISSOES_PADRAO);
        // Rota do cockpit (do navegador) devolve a página.
        let (st, _, corpo) = pedir("/aprovacoes/123").await;
        assert_eq!(st, StatusCode::OK);
        assert!(corpo.contains("mesma-origem"));
        // Arquivo com hash: cache imutável; sem hash: revalida.
        let (st, h, corpo) = pedir("/zylos-cockpit-abc123.js").await;
        assert_eq!((st, corpo.as_str()), (StatusCode::OK, "js"));
        assert!(h["cache-control"].to_str().unwrap().contains("immutable"));
        let (_, h, _) = pedir("/sw.js").await;
        assert_eq!(h["cache-control"], "no-cache");
        // API: a rota existe; a que não existe é 404 e não vira página.
        assert_eq!(pedir("/api/v1/existe").await.2, "api");
        let (st, h, corpo) = pedir("/api/v1/nao-existe").await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        assert!(!corpo.contains("<html"));
        assert_eq!(h["cache-control"], "no-store");
        // Fora da pasta: nada vaza.
        let (_, _, corpo) = pedir("/../Cargo.toml").await;
        assert!(!corpo.contains("[package]"));
    }

    #[test]
    fn pasta_vazia_desliga() {
        assert_eq!(pasta_do_ambiente(&|_| Some(String::new())), None);
        let d = tempfile::tempdir().unwrap();
        let p = d.path().to_string_lossy().into_owned();
        assert_eq!(
            pasta_do_ambiente(&|_| Some(p.clone())),
            None,
            "sem index.html"
        );
        std::fs::write(d.path().join("index.html"), "<html></html>").unwrap();
        assert_eq!(
            pasta_do_ambiente(&|_| Some(p.clone())),
            Some(d.path().into())
        );
    }
}
