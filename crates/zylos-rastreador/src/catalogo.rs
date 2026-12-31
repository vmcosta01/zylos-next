//! Catálogo de extratores por site: API oficial antes de HTML.

use serde_json::{json, Value};
use url::Url;

#[derive(Debug, Clone, Copy)]
pub struct Extrator {
    pub nome: &'static str,
    pub generico: bool,
    pub descricao: &'static str,
    pub exemplo: &'static str,
    rota: fn(&Url) -> Option<String>,
    ler: fn(&Value) -> Result<Value, String>,
}

#[derive(Debug, Clone)]
pub struct Escolhido {
    pub extrator: &'static Extrator,
    pub url_api: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroCatalogo {
    SemExtrator,
    NomeDesconhecido,
    RotaErrada {
        extrator: &'static str,
        url: String,
        esperado: &'static str,
    },
}

fn nomes<'a>(extratores: impl Iterator<Item = &'a Extrator>) -> String {
    extratores.map(|e| e.nome).collect::<Vec<_>>().join(", ")
}

impl std::fmt::Display for ErroCatalogo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErroCatalogo::SemExtrator => write!(
                f,
                "nenhum extrator específico casa com a URL; use um genérico: {}",
                nomes(EXTRATORES.iter().filter(|e| e.generico))
            ),
            ErroCatalogo::NomeDesconhecido => write!(
                f,
                "extrator desconhecido; disponíveis: {}",
                nomes(EXTRATORES.iter())
            ),
            ErroCatalogo::RotaErrada {
                extrator,
                url,
                esperado,
            } => write!(
                f,
                "a URL {url} não é do formato aceito por {extrator}; esperado: {esperado}"
            ),
        }
    }
}

impl std::error::Error for ErroCatalogo {}

fn host_exato(url: &Url, esperado: &str) -> bool {
    matches!(url.scheme(), "https" | "http")
        && url
            .host_str()
            .is_some_and(|h| h.strip_prefix("www.").unwrap_or(h) == esperado)
}

fn valido(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

fn segmentos(url: &Url) -> Vec<&str> {
    url.path_segments()
        .map(|s| s.filter(|x| !x.is_empty()).collect())
        .unwrap_or_default()
}

fn rota_github_repo(url: &Url) -> Option<String> {
    if !host_exato(url, "github.com") {
        return None;
    }
    let seg = segmentos(url);
    if seg.len() != 2 {
        return None;
    }
    let (dono, repo) = (seg[0], seg[1]);
    if !valido(dono) || !valido(repo) || RESERVADOS_GITHUB.contains(&dono) {
        return None;
    }
    Some(format!("https://api.github.com/repos/{dono}/{repo}"))
}

fn rota_github_issue(url: &Url) -> Option<String> {
    if !host_exato(url, "github.com") {
        return None;
    }
    let seg = segmentos(url);
    if seg.len() != 4 || !matches!(seg[2], "issues" | "pull") {
        return None;
    }
    let (dono, repo, n) = (seg[0], seg[1], seg[3]);
    if !valido(dono)
        || !valido(repo)
        || RESERVADOS_GITHUB.contains(&dono)
        || !n.chars().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    Some(format!(
        "https://api.github.com/repos/{dono}/{repo}/issues/{n}"
    ))
}

fn rota_crates_io(url: &Url) -> Option<String> {
    if !host_exato(url, "crates.io") {
        return None;
    }
    let seg = segmentos(url);
    if seg.len() != 2 || seg[0] != "crates" || !valido(seg[1]) {
        return None;
    }
    Some(format!("https://crates.io/api/v1/crates/{}", seg[1]))
}

fn rota_pypi(url: &Url) -> Option<String> {
    if !host_exato(url, "pypi.org") {
        return None;
    }
    let seg = segmentos(url);
    if seg.len() != 2 || seg[0] != "project" || !valido(seg[1]) {
        return None;
    }
    Some(format!("https://pypi.org/pypi/{}/json", seg[1]))
}

fn rota_npm(url: &Url) -> Option<String> {
    if !host_exato(url, "npmjs.com") {
        return None;
    }
    let seg = segmentos(url);
    if seg.len() == 2 && seg[0] == "package" && valido(seg[1]) {
        return Some(format!("https://registry.npmjs.org/{}", seg[1]));
    }
    if seg.len() == 3
        && seg[0] == "package"
        && seg[1].starts_with('@')
        && valido(&seg[1][1..])
        && valido(seg[2])
    {
        return Some(format!(
            "https://registry.npmjs.org/{}%2F{}",
            seg[1], seg[2]
        ));
    }
    None
}

fn rota_wikipedia(url: &Url) -> Option<String> {
    if url.scheme() != "https" && url.scheme() != "http" {
        return None;
    }
    let host = url.host_str()?;
    let host = host.strip_prefix("www.").unwrap_or(host);
    let lang = host.strip_suffix(".wikipedia.org")?;
    if lang.is_empty() || !lang.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return None;
    }
    let seg = segmentos(url);
    if seg.len() != 2 || seg[0] != "wiki" || seg[1].is_empty() {
        return None;
    }
    Some(format!(
        "https://{lang}.wikipedia.org/api/rest_v1/page/summary/{}",
        seg[1]
    ))
}

fn rota_hacker_news(url: &Url) -> Option<String> {
    if !host_exato(url, "news.ycombinator.com") || url.path() != "/item" {
        return None;
    }
    let id = url
        .query_pairs()
        .find(|(k, _)| k == "id")
        .map(|(_, v)| v.into_owned())?;
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some(format!(
        "https://hacker-news.firebaseio.com/v0/item/{id}.json"
    ))
}

fn rota_json_ld(url: &Url) -> Option<String> {
    if url.scheme() != "https" && url.scheme() != "http" {
        return None;
    }
    Some(url.as_str().to_string())
}

fn texto<'a>(v: &'a Value, chave: &str) -> &'a str {
    v.get(chave).and_then(Value::as_str).unwrap_or_default()
}

fn ler_github_repo(v: &Value) -> Result<Value, String> {
    Ok(json!({
        "titulo": texto(v, "full_name"),
        "texto": texto(v, "description"),
        "url": texto(v, "html_url"),
        "dono": texto(v.get("owner").unwrap_or(&Value::Null), "login"),
        "nome": texto(v, "name"),
        "estrelas": v.get("stargazers_count").cloned().unwrap_or(Value::Null),
        "licenca": texto(v.get("license").unwrap_or(&Value::Null), "spdx_id"),
    }))
}

fn ler_github_issue(v: &Value) -> Result<Value, String> {
    Ok(json!({
        "titulo": texto(v, "title"),
        "texto": texto(v, "body"),
        "url": texto(v, "html_url"),
        "numero": v.get("number").cloned().unwrap_or(Value::Null),
        "estado": texto(v, "state"),
        "autor": texto(v.get("user").unwrap_or(&Value::Null), "login"),
    }))
}

fn ler_crates_io(v: &Value) -> Result<Value, String> {
    let c = v.get("crate").ok_or("resposta sem 'crate'")?;
    Ok(json!({
        "titulo": texto(c, "name"),
        "texto": texto(c, "description"),
        "url": format!("https://crates.io/crates/{}", texto(c, "name")),
        "versao": texto(c, "max_version"),
        "downloads": c.get("downloads").cloned().unwrap_or(Value::Null),
        "licenca": texto(c, "license"),
    }))
}

fn ler_pypi(v: &Value) -> Result<Value, String> {
    let info = v.get("info").ok_or("resposta sem 'info'")?;
    Ok(json!({
        "titulo": texto(info, "name"),
        "texto": texto(info, "summary"),
        "url": texto(info, "project_url"),
        "versao": texto(info, "version"),
        "licenca": texto(info, "license"),
    }))
}

fn ler_npm(v: &Value) -> Result<Value, String> {
    let name = texto(v, "name");
    let latest = texto(v.get("dist-tags").unwrap_or(&Value::Null), "latest");
    let versao = if latest.is_empty() {
        None
    } else {
        v.get("versions").and_then(|vs| vs.get(latest))
    };
    Ok(json!({
        "titulo": name,
        "texto": texto(v, "description"),
        "url": format!("https://www.npmjs.com/package/{name}"),
        "versao": latest,
        "licenca": versao.and_then(|v| v.get("license")).and_then(|l| l.as_str().or_else(|| l.get("type")?.as_str())).unwrap_or_default(),
    }))
}

fn ler_wikipedia(v: &Value) -> Result<Value, String> {
    Ok(json!({
        "titulo": texto(v, "title"),
        "texto": texto(v, "extract"),
        "url": v.pointer("/content_urls/desktop/page").and_then(Value::as_str).unwrap_or_default(),
        "resumo": texto(v, "description"),
    }))
}

fn ler_hacker_news(v: &Value) -> Result<Value, String> {
    Ok(json!({
        "titulo": texto(v, "title"),
        "texto": texto(v, "text"),
        "url": texto(v, "url"),
        "id": v.get("id").cloned().unwrap_or(Value::Null),
        "autor": texto(v, "by"),
        "pontos": v.get("score").cloned().unwrap_or(Value::Null),
    }))
}

fn ler_json_ld(_v: &Value) -> Result<Value, String> {
    Err("json_ld lê o HTML da página, não um JSON".into())
}

const RESERVADOS_GITHUB: &[&str] = &[
    "features",
    "settings",
    "orgs",
    "marketplace",
    "explore",
    "topics",
    "trending",
    "collections",
    "sponsors",
    "pricing",
    "login",
    "join",
    "search",
    "notifications",
    "issues",
    "pulls",
    "new",
    "about",
    "contact",
    "security",
    "enterprise",
    "team",
    "customer-stories",
    "readme",
    "desktop",
    "mobile",
    "apps",
];

pub const EXTRATORES: &[Extrator] = &[
    Extrator {
        nome: "github_repo",
        generico: false,
        descricao: "Repositório do GitHub pela API oficial.",
        exemplo: "https://github.com/dono/repo",
        rota: rota_github_repo,
        ler: ler_github_repo,
    },
    Extrator {
        nome: "github_issue",
        generico: false,
        descricao: "Issue ou pull request do GitHub pela API oficial.",
        exemplo: "https://github.com/dono/repo/issues/123",
        rota: rota_github_issue,
        ler: ler_github_issue,
    },
    Extrator {
        nome: "crates_io",
        generico: false,
        descricao: "Crate do crates.io pela API oficial.",
        exemplo: "https://crates.io/crates/nome-do-crate",
        rota: rota_crates_io,
        ler: ler_crates_io,
    },
    Extrator {
        nome: "pypi",
        generico: false,
        descricao: "Pacote do PyPI pela API oficial.",
        exemplo: "https://pypi.org/project/nome-do-pacote",
        rota: rota_pypi,
        ler: ler_pypi,
    },
    Extrator {
        nome: "npm",
        generico: false,
        descricao: "Pacote do npm pelo registry oficial.",
        exemplo: "https://www.npmjs.com/package/nome-do-pacote",
        rota: rota_npm,
        ler: ler_npm,
    },
    Extrator {
        nome: "wikipedia",
        generico: false,
        descricao: "Artigo da Wikipédia pelo resumo da API REST.",
        exemplo: "https://pt.wikipedia.org/wiki/Título",
        rota: rota_wikipedia,
        ler: ler_wikipedia,
    },
    Extrator {
        nome: "hacker_news",
        generico: false,
        descricao: "Item do Hacker News pela API Firebase.",
        exemplo: "https://news.ycombinator.com/item?id=12345",
        rota: rota_hacker_news,
        ler: ler_hacker_news,
    },
    Extrator {
        nome: "json_ld",
        generico: true,
        descricao: "Qualquer página: JSON-LD do HTML, sem API.",
        exemplo: "https://exemplo.com/qualquer-pagina",
        rota: rota_json_ld,
        ler: ler_json_ld,
    },
];

pub fn escolher(url: &Url, nome: Option<&str>) -> Result<Escolhido, ErroCatalogo> {
    if let Some(nome) = nome {
        let e = EXTRATORES
            .iter()
            .find(|e| e.nome == nome)
            .ok_or(ErroCatalogo::NomeDesconhecido)?;
        let url_api = (e.rota)(url).ok_or(ErroCatalogo::RotaErrada {
            extrator: e.nome,
            url: url.as_str().to_string(),
            esperado: e.exemplo,
        })?;
        return Ok(Escolhido {
            extrator: e,
            url_api,
        });
    }
    for e in EXTRATORES.iter().filter(|e| !e.generico) {
        if let Some(url_api) = (e.rota)(url) {
            return Ok(Escolhido {
                extrator: e,
                url_api,
            });
        }
    }
    Err(ErroCatalogo::SemExtrator)
}

pub fn ler(escolhido: &Escolhido, corpo: &str) -> Result<Value, String> {
    if escolhido.extrator.generico {
        let url = Url::parse(&escolhido.url_api).map_err(|e| format!("URL inválida: {e}"))?;
        let doc = crate::extrair::analisar(corpo, &url);
        return Ok(json!({
            "titulo": doc.titulo,
            "texto": doc.markdown,
            "url": escolhido.url_api,
            "json_ld": doc.json_ld,
        }));
    }
    let v: Value = serde_json::from_str(corpo).map_err(|e| format!("JSON inesperado: {e}"))?;
    (escolhido.extrator.ler)(&v)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn u(s: &str) -> Url {
        Url::parse(s).unwrap()
    }

    #[test]
    fn rotas_boas() {
        assert_eq!(
            escolher(&u("https://github.com/dono/repo"), None)
                .unwrap()
                .url_api,
            "https://api.github.com/repos/dono/repo"
        );
        assert_eq!(
            escolher(&u("https://github.com/dono/repo/issues/42"), None)
                .unwrap()
                .url_api,
            "https://api.github.com/repos/dono/repo/issues/42"
        );
        assert_eq!(
            escolher(&u("https://github.com/dono/repo/pull/7"), None)
                .unwrap()
                .url_api,
            "https://api.github.com/repos/dono/repo/issues/7"
        );
        assert_eq!(
            escolher(&u("https://crates.io/crates/serde"), None)
                .unwrap()
                .url_api,
            "https://crates.io/api/v1/crates/serde"
        );
        assert_eq!(
            escolher(&u("https://pypi.org/project/requests"), None)
                .unwrap()
                .url_api,
            "https://pypi.org/pypi/requests/json"
        );
        assert_eq!(
            escolher(&u("https://www.npmjs.com/package/lodash"), None)
                .unwrap()
                .url_api,
            "https://registry.npmjs.org/lodash"
        );
        assert_eq!(
            escolher(&u("https://www.npmjs.com/package/@escopo/pacote"), None)
                .unwrap()
                .url_api,
            "https://registry.npmjs.org/@escopo%2Fpacote"
        );
        assert_eq!(
            escolher(
                &u("https://pt.wikipedia.org/wiki/Rust_(linguagem_de_programação)"),
                None
            )
            .unwrap()
            .url_api,
            "https://pt.wikipedia.org/api/rest_v1/page/summary/Rust_(linguagem_de_programa%C3%A7%C3%A3o)"
        );
        assert_eq!(
            escolher(&u("https://news.ycombinator.com/item?id=12345"), None)
                .unwrap()
                .url_api,
            "https://hacker-news.firebaseio.com/v0/item/12345.json"
        );
    }

    #[test]
    fn rotas_ruins() {
        assert!(escolher(&u("https://github.com/dono"), None).is_err());
        assert!(escolher(&u("https://github.com/dono/repo/issues/abc"), None).is_err());
        assert!(escolher(&u("https://crates.io/crates/"), None).is_err());
        assert!(escolher(&u("https://pypi.org/project/"), None).is_err());
        assert!(escolher(&u("https://www.npmjs.com/package/"), None).is_err());
        assert!(escolher(&u("https://pt.wikipedia.org/wiki/"), None).is_err());
        assert!(escolher(&u("https://news.ycombinator.com/item?id=abc"), None).is_err());
        assert!(escolher(&u("https://exemplo.com/"), None).is_err());
    }

    #[test]
    fn github_reservado_nao_e_repo() {
        assert!(escolher(&u("https://github.com/features"), None).is_err());
        assert!(escolher(&u("https://github.com/settings"), None).is_err());
        assert!(escolher(&u("https://github.com/orgs"), None).is_err());
    }

    #[test]
    fn generico_so_pelo_nome() {
        let e = escolher(&u("https://exemplo.com/pagina"), Some("json_ld")).unwrap();
        assert_eq!(e.extrator.nome, "json_ld");
        assert_eq!(e.url_api, "https://exemplo.com/pagina");
        assert!(escolher(&u("https://exemplo.com/pagina"), None).is_err());
    }

    #[test]
    fn nome_desconhecido_e_rota_errada() {
        let err = escolher(&u("https://github.com/dono/repo"), Some("inexistente")).unwrap_err();
        assert!(matches!(err, ErroCatalogo::NomeDesconhecido));
        assert!(err.to_string().contains("github_repo"));
        let err = escolher(&u("https://exemplo.com/"), Some("github_repo")).unwrap_err();
        assert!(matches!(err, ErroCatalogo::RotaErrada { .. }));
        assert!(err.to_string().contains("https://github.com/dono/repo"));
    }

    #[test]
    fn ler_json_minimo() {
        let e = escolher(&u("https://github.com/dono/repo"), None).unwrap();
        let v = ler(&e, r#"{"full_name":"dono/repo","description":"desc","html_url":"https://github.com/dono/repo","owner":{"login":"dono"},"name":"repo","stargazers_count":3,"license":{"spdx_id":"MIT"}}"#).unwrap();
        assert_eq!(v["titulo"], "dono/repo");
        assert_eq!(v["texto"], "desc");
        assert_eq!(v["estrelas"], 3);

        let e = escolher(&u("https://crates.io/crates/serde"), None).unwrap();
        let v = ler(&e, r#"{"crate":{"name":"serde","description":"d","max_version":"1.0","downloads":10,"license":"MIT"}}"#).unwrap();
        assert_eq!(v["titulo"], "serde");
        assert_eq!(v["versao"], "1.0");

        let e = escolher(&u("https://pypi.org/project/requests"), None).unwrap();
        let v = ler(&e, r#"{"info":{"name":"requests","summary":"s","project_url":"https://pypi.org/project/requests","version":"2.0","license":"Apache-2.0"}}"#).unwrap();
        assert_eq!(v["titulo"], "requests");
        assert_eq!(v["versao"], "2.0");

        let e = escolher(&u("https://www.npmjs.com/package/lodash"), None).unwrap();
        let v = ler(&e, r#"{"name":"lodash","description":"d","dist-tags":{"latest":"4.17.21"},"versions":{"4.17.21":{"license":{"type":"MIT"}}}}"#).unwrap();
        assert_eq!(v["titulo"], "lodash");
        assert_eq!(v["versao"], "4.17.21");
        assert_eq!(v["licenca"], "MIT");

        let e = escolher(&u("https://pt.wikipedia.org/wiki/Rust"), None).unwrap();
        let v = ler(&e, r#"{"title":"Rust","extract":"texto","content_urls":{"desktop":{"page":"https://pt.wikipedia.org/wiki/Rust"}},"description":"desc"}"#).unwrap();
        assert_eq!(v["titulo"], "Rust");
        assert_eq!(v["texto"], "texto");

        let e = escolher(&u("https://news.ycombinator.com/item?id=1"), None).unwrap();
        let v = ler(
            &e,
            r#"{"id":1,"title":"t","text":"x","url":"https://exemplo.com","by":"autor","score":5}"#,
        )
        .unwrap();
        assert_eq!(v["titulo"], "t");
        assert_eq!(v["pontos"], 5);
    }

    #[test]
    fn ler_json_inesperado_e_erro_claro() {
        let e = escolher(&u("https://github.com/dono/repo"), None).unwrap();
        assert!(ler(&e, "não é json")
            .unwrap_err()
            .contains("JSON inesperado"));
        let e = escolher(&u("https://crates.io/crates/serde"), None).unwrap();
        assert!(ler(&e, r#"{"outro":1}"#).unwrap_err().contains("'crate'"));
    }
}
