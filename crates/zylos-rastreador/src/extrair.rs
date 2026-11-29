//! O que se tira de uma página HTML: Markdown limpo, links, imagens, tabelas, metadados
//! (OpenGraph, JSON-LD) e extração por seletores CSS sem LLM.

use std::collections::BTreeMap;

use dom_query::Document;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use url::Url;

/// Uma imagem com o texto alternativo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Imagem {
    pub src: String,
    #[serde(default)]
    pub alt: String,
}

/// Uma página analisada.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Documento {
    pub url: String,
    pub titulo: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub descricao: Option<String>,
    /// Conteúdo principal em Markdown, com links numerados no fim.
    pub markdown: String,
    pub links_internos: Vec<String>,
    pub links_externos: Vec<String>,
    pub imagens: Vec<Imagem>,
    /// Tabelas como linhas de células.
    pub tabelas: Vec<Vec<Vec<String>>>,
    /// `og:*`, `twitter:*`, `description`, `canonical`, `lang`...
    pub metadados: BTreeMap<String, String>,
    pub json_ld: Vec<Value>,
    /// A página parece depender de JavaScript para mostrar o conteúdo.
    pub precisa_js: bool,
}

/// Normaliza um link: absoluto, sem fragmento, só http/https.
pub fn normalizar(base: &Url, href: &str) -> Option<Url> {
    let h = href.trim();
    if h.is_empty()
        || h.starts_with('#')
        || h.starts_with("javascript:")
        || h.starts_with("mailto:")
        || h.starts_with("tel:")
        || h.starts_with("data:")
    {
        return None;
    }
    let mut u = base.join(h).ok()?;
    if !matches!(u.scheme(), "http" | "https") {
        return None;
    }
    u.set_fragment(None);
    Some(u)
}

/// Mesmo site: mesmo host, ignorando `www.`.
pub fn mesmo_site(a: &Url, b: &Url) -> bool {
    let h = |u: &Url| {
        u.host_str()
            .unwrap_or("")
            .trim_start_matches("www.")
            .to_ascii_lowercase()
    };
    h(a) == h(b)
}

fn limpo(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Analisa o HTML de `url`.
pub fn analisar(html: &str, url: &Url) -> Documento {
    let doc = Document::from(html);
    let mut base = url.clone();
    if let Some(b) = doc.select("base[href]").attr("href") {
        if let Ok(u) = url.join(&b) {
            base = u;
        }
    }

    let mut metadados = BTreeMap::new();
    for m in doc.select("meta").iter() {
        let chave = m
            .attr("property")
            .or_else(|| m.attr("name"))
            .map(|c| c.to_ascii_lowercase());
        if let (Some(c), Some(v)) = (chave, m.attr("content")) {
            let v = limpo(&v);
            if !v.is_empty()
                && (c.starts_with("og:")
                    || c.starts_with("twitter:")
                    || c.starts_with("article:")
                    || matches!(c.as_str(), "description" | "author" | "keywords" | "robots"))
            {
                metadados.entry(c).or_insert(v);
            }
        }
    }
    if let Some(c) = doc.select("link[rel=canonical]").attr("href") {
        if let Some(u) = normalizar(&base, &c) {
            metadados.insert("canonical".into(), u.to_string());
        }
    }
    if let Some(l) = doc.select("html").attr("lang") {
        metadados.insert("lang".into(), l.to_string());
    }

    let mut json_ld = Vec::new();
    for s in doc.select("script[type='application/ld+json']").iter() {
        let t = s.text();
        if let Ok(v) = serde_json::from_str::<Value>(t.trim()) {
            match v {
                Value::Array(a) => json_ld.extend(a),
                outro => json_ld.push(outro),
            }
        }
    }

    let mut links_internos = Vec::new();
    let mut links_externos = Vec::new();
    for a in doc.select("a[href]").iter() {
        let Some(u) = a.attr("href").and_then(|h| normalizar(&base, &h)) else {
            continue;
        };
        let s = u.to_string();
        let lista = if mesmo_site(&u, url) {
            &mut links_internos
        } else {
            &mut links_externos
        };
        if !lista.contains(&s) {
            lista.push(s);
        }
    }

    let mut imagens = Vec::new();
    for i in doc.select("img").iter() {
        let src = i
            .attr("src")
            .or_else(|| i.attr("data-src"))
            .and_then(|s| normalizar(&base, &s));
        if let Some(src) = src {
            let src = src.to_string();
            if !imagens.iter().any(|x: &Imagem| x.src == src) {
                imagens.push(Imagem {
                    src,
                    alt: limpo(&i.attr("alt").unwrap_or_default()),
                });
            }
        }
    }

    let mut tabelas = Vec::new();
    for t in doc.select("table").iter() {
        let mut linhas = Vec::new();
        for tr in t.select("tr").iter() {
            let celulas: Vec<String> = tr
                .select("th, td")
                .iter()
                .map(|c| limpo(&c.text()))
                .collect();
            if !celulas.is_empty() {
                linhas.push(celulas);
            }
        }
        if !linhas.is_empty() {
            tabelas.push(linhas);
        }
    }

    let titulo_html = limpo(&doc.select("title").text());
    let texto_corpo = limpo(&doc.select("body").text());
    let tem_noscript = doc.select("noscript").exists();
    let raiz_spa = doc
        .select("#root, #app, #__next, #__nuxt, [data-reactroot], [ng-app]")
        .exists();
    let scripts = doc.select("script[src]").length();
    drop(doc);

    let (titulo, markdown) = zylos_ferramentas::web::html_para_markdown(html, url.as_str());
    let palavras = markdown.split_whitespace().count();
    // Pouco texto e sinal de aplicação de página única (raiz vazia de framework, aviso
    // <noscript> ou muitos scripts com o corpo quase vazio).
    let corpo_vazio = texto_corpo.split_whitespace().count() < 50;
    let precisa_js = palavras < 50 && (raiz_spa || tem_noscript || (scripts >= 3 && corpo_vazio));

    Documento {
        url: url.to_string(),
        titulo: if titulo.is_empty() {
            metadados.get("og:title").cloned().unwrap_or(titulo_html)
        } else {
            titulo
        },
        descricao: metadados
            .get("description")
            .or_else(|| metadados.get("og:description"))
            .cloned(),
        markdown,
        links_internos,
        links_externos,
        imagens,
        tabelas,
        metadados,
        json_ld,
        precisa_js,
    }
}

/// Um campo da extração por seletores.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Campo {
    pub seletor: String,
    /// Atributo a ler (`href`, `src`...); sem ele, o texto.
    #[serde(default)]
    pub atributo: Option<String>,
    /// Todos os que casam (lista) em vez do primeiro.
    #[serde(default)]
    pub varios: bool,
}

/// Extração por seletores CSS: `base` (opcional) repete o esquema para cada item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EsquemaSeletores {
    #[serde(default)]
    pub base: Option<String>,
    pub campos: BTreeMap<String, Campo>,
}

fn valor_de(sel: &dom_query::Selection, c: &Campo, base: &Url) -> Value {
    let um = |s: &dom_query::Selection| -> Option<String> {
        match &c.atributo {
            Some(a) => {
                let v = s.attr(a)?.to_string();
                if matches!(a.as_str(), "href" | "src") {
                    Some(normalizar(base, &v).map(|u| u.to_string()).unwrap_or(v))
                } else {
                    Some(v)
                }
            }
            None => Some(limpo(&s.text())).filter(|t| !t.is_empty()),
        }
    };
    let achados = sel.select(&c.seletor);
    if c.varios {
        Value::Array(
            achados
                .iter()
                .filter_map(|s| um(&s))
                .map(Value::String)
                .collect(),
        )
    } else {
        achados
            .iter()
            .next()
            .and_then(|s| um(&s))
            .map(Value::String)
            .unwrap_or(Value::Null)
    }
}

/// Aplica o esquema de seletores ao HTML. Seletor inválido vira erro.
pub fn por_seletores(html: &str, url: &Url, e: &EsquemaSeletores) -> Result<Value, String> {
    let doc = Document::from(html);
    for (nome, c) in &e.campos {
        if !seletor_valido(&c.seletor) {
            return Err(format!("seletor inválido em {nome}: {}", c.seletor));
        }
    }
    let objeto = |raiz: &dom_query::Selection| -> Value {
        let mut m = Map::new();
        for (nome, c) in &e.campos {
            m.insert(nome.clone(), valor_de(raiz, c, url));
        }
        Value::Object(m)
    };
    match &e.base {
        Some(b) => {
            if !seletor_valido(b) {
                return Err(format!("seletor base inválido: {b}"));
            }
            Ok(Value::Array(
                doc.select(b).iter().map(|s| objeto(&s)).collect(),
            ))
        }
        None => Ok(objeto(&doc.select("html"))),
    }
}

fn seletor_valido(s: &str) -> bool {
    dom_query::Matcher::new(s).is_ok()
}

/// Resumo curto da página para listas.
pub fn resumo(d: &Documento) -> Value {
    json!({
        "url": d.url,
        "titulo": d.titulo,
        "palavras": d.markdown.split_whitespace().count(),
        "links_internos": d.links_internos.len(),
        "precisa_js": d.precisa_js,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HTML: &str = r##"<!doctype html><html lang="pt-BR"><head>
        <title>Loja X - Produtos</title>
        <meta name="description" content="Os melhores produtos">
        <meta property="og:title" content="Loja X">
        <link rel="canonical" href="/produtos">
        <script type="application/ld+json">{"@type":"Product","name":"Caneca"}</script>
      </head><body>
        <nav><a href="/">Início</a> <a href="https://outro.site/x#y">Fora</a></nav>
        <article><h1>Produtos</h1>
          <p>Texto principal sobre canecas de cerâmica feitas à mão, com detalhes suficientes
             para virar conteúdo principal na leitura do artigo inteiro.</p>
          <div class="item"><span class="nome">Caneca</span><a class="ver" href="/p/1">ver</a><b class="preco">R$ 30</b></div>
          <div class="item"><span class="nome">Prato</span><a class="ver" href="/p/2">ver</a><b class="preco">R$ 50</b></div>
          <img src="/img/c.png" alt="Uma caneca">
          <table><tr><th>Item</th><th>Preço</th></tr><tr><td>Caneca</td><td>30</td></tr></table>
          <a href="mailto:a@b.c">mail</a> <a href="#topo">topo</a>
        </article></body></html>"##;

    fn url() -> Url {
        Url::parse("https://www.loja.example/produtos/index.html").unwrap()
    }

    #[test]
    fn analisa_metadados_links_imagens_e_tabelas() {
        let d = analisar(HTML, &url());
        assert_eq!(d.metadados["description"], "Os melhores produtos");
        assert_eq!(
            d.metadados["canonical"],
            "https://www.loja.example/produtos"
        );
        assert_eq!(d.metadados["lang"], "pt-BR");
        assert_eq!(d.json_ld[0]["name"], "Caneca");
        assert!(d
            .links_internos
            .contains(&"https://www.loja.example/p/1".to_string()));
        assert_eq!(d.links_externos, ["https://outro.site/x"]);
        assert_eq!(d.imagens[0].alt, "Uma caneca");
        assert_eq!(d.tabelas[0][1], ["Caneca", "30"]);
        assert!(d.markdown.contains("canecas de cerâmica"));
        assert!(!d.precisa_js);
    }

    #[test]
    fn spa_vazia_precisa_de_js() {
        let html = r#"<html><body><div id="root"></div><noscript>Ative o JavaScript</noscript>
            <script src="/a.js"></script></body></html>"#;
        assert!(analisar(html, &url()).precisa_js);
    }

    #[test]
    fn extrai_por_seletores_com_base() {
        let e: EsquemaSeletores = serde_json::from_value(json!({
            "base": "div.item",
            "campos": {
                "nome": {"seletor": ".nome"},
                "link": {"seletor": "a.ver", "atributo": "href"},
                "preco": {"seletor": ".preco"}
            }
        }))
        .unwrap();
        let v = por_seletores(HTML, &url(), &e).unwrap();
        assert_eq!(v[0]["nome"], "Caneca");
        assert_eq!(v[1]["link"], "https://www.loja.example/p/2");
        assert_eq!(v[1]["preco"], "R$ 50");

        let e: EsquemaSeletores = serde_json::from_value(json!({
            "campos": {"nomes": {"seletor": ".nome", "varios": true}, "nada": {"seletor": ".x"}}
        }))
        .unwrap();
        let v = por_seletores(HTML, &url(), &e).unwrap();
        assert_eq!(v["nomes"], json!(["Caneca", "Prato"]));
        assert!(v["nada"].is_null());

        let ruim: EsquemaSeletores =
            serde_json::from_value(json!({"campos": {"a": {"seletor": "div[[["}}})).unwrap();
        assert!(por_seletores(HTML, &url(), &ruim).is_err());
    }
}
