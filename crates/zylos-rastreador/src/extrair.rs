//! O que se tira de uma página HTML: Markdown limpo, links, imagens, tabelas, metadados
//! (OpenGraph, JSON-LD) e extração por seletores CSS ou XPath sem LLM, com validação opcional
//! por JSON Schema.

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
    /// Seletor CSS. Um texto que começa com `/`, `./` ou `(` é lido como XPath.
    #[serde(default)]
    pub seletor: String,
    /// XPath explícito (no lugar de `seletor`). Pode devolver texto, atributo (`/@href`) ou
    /// valor (`count(...)`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub xpath: Option<String>,
    /// Atributo a ler (`href`, `src`...); sem ele, o texto.
    #[serde(default)]
    pub atributo: Option<String>,
    /// Todos os que casam (lista) em vez do primeiro.
    #[serde(default)]
    pub varios: bool,
}

impl Campo {
    /// O XPath do campo, se ele for um.
    fn caminho(&self) -> Option<&str> {
        self.xpath
            .as_deref()
            .or_else(|| eh_xpath(&self.seletor).then_some(self.seletor.as_str()))
    }
}

/// Extração por seletores CSS ou XPath: `base` (opcional) repete o esquema para cada item.
/// Com `esquema` (JSON Schema), os textos viram número ou booleano quando o esquema pede e o
/// resultado é validado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EsquemaSeletores {
    #[serde(default)]
    pub base: Option<String>,
    pub campos: BTreeMap<String, Campo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub esquema: Option<Value>,
}

/// XPath começa com `/`, `./`, `..` ou `(`; CSS nunca começa assim.
pub fn eh_xpath(s: &str) -> bool {
    let t = s.trim_start();
    t.starts_with('/') || t.starts_with("./") || t.starts_with("..") || t.starts_with('(')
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

/// Aplica o esquema de seletores ao HTML. Seletor inválido vira erro; com `esquema`, um
/// resultado que não passa na validação também (com os erros).
pub fn por_seletores(html: &str, url: &Url, e: &EsquemaSeletores) -> Result<Value, String> {
    let v = sem_validar(html, url, e)?;
    match &e.esquema {
        None => Ok(v),
        Some(esq) => validar(v, esq),
    }
}

/// Confere seletores, XPaths e o JSON Schema sem uma página (para recusar o pedido cedo).
pub fn conferir(e: &EsquemaSeletores) -> Result<(), String> {
    let u = Url::parse("http://x.invalid/").expect("url fixa");
    sem_validar("<html><body></body></html>", &u, e)?;
    if let Some(esq) = &e.esquema {
        jsonschema::JSONSchema::compile(esq).map_err(|x| format!("esquema inválido: {x}"))?;
    }
    Ok(())
}

fn sem_validar(html: &str, url: &Url, e: &EsquemaSeletores) -> Result<Value, String> {
    let algum_xpath =
        e.base.as_deref().is_some_and(eh_xpath) || e.campos.values().any(|c| c.caminho().is_some());
    if algum_xpath {
        return por_xpath(html, url, e);
    }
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

/// O mesmo esquema, avaliado com XPath (todos os campos e a base). Um campo XPath relativo
/// (`./a/@href`) é avaliado a partir de cada item da base.
fn por_xpath(html: &str, url: &Url, e: &EsquemaSeletores) -> Result<Value, String> {
    use skyscraper::xpath::grammar::data_model::XpathItem;
    use skyscraper::xpath::grammar::XpathItemTreeNode as No;

    let arvore = skyscraper::html::parse(html).map_err(|x| format!("HTML ilegível: {x}"))?;
    let compilar = |nome: &str, x: &str| {
        skyscraper::xpath::parse(x).map_err(|er| format!("XPath inválido em {nome}: {x} ({er})"))
    };
    let mut campos = Vec::new();
    for (nome, c) in &e.campos {
        let x = c.caminho().ok_or_else(|| {
            format!("não misture CSS e XPath no mesmo esquema (o campo {nome} é CSS)")
        })?;
        campos.push((nome, c, compilar(nome, x)?));
    }
    let texto = |it: &XpathItem| -> Option<String> {
        match it {
            XpathItem::Node(No::AttributeNode(a)) => Some(a.value.to_string()),
            XpathItem::Node(n) => Some(limpo(&n.text_content(&arvore))),
            XpathItem::AnyAtomicType(v) => Some(v.to_string()),
            XpathItem::Function(_) => None,
        }
        .filter(|t| !t.is_empty())
    };
    let ler = |it: &XpathItem, c: &Campo| -> Option<String> {
        let v = match (&c.atributo, it) {
            (Some(a), XpathItem::Node(No::ElementNode(el))) => {
                el.get_attribute(&arvore, a).map(str::to_string)
            }
            _ => texto(it),
        }?;
        let attr = c.atributo.as_deref().unwrap_or("");
        let eh_link = matches!(attr, "href" | "src")
            || matches!(it, XpathItem::Node(No::AttributeNode(a)) if a.name == "href" || a.name == "src");
        Some(if eh_link {
            normalizar(url, &v).map(|u| u.to_string()).unwrap_or(v)
        } else {
            v
        })
    };
    let objeto = |raiz: Option<XpathItem>| -> Result<Value, String> {
        let mut m = Map::new();
        for (nome, c, x) in &campos {
            let achados = match &raiz {
                Some(r) => x.apply_to_item(&arvore, r.clone()),
                None => x.apply(&arvore),
            }
            .map_err(|er| format!("XPath de {nome} falhou: {er}"))?;
            let v = if c.varios {
                Value::Array(
                    achados
                        .into_iter()
                        .filter_map(|it| ler(&it, c))
                        .map(Value::String)
                        .collect(),
                )
            } else {
                achados
                    .into_iter()
                    .find_map(|it| ler(&it, c))
                    .map(Value::String)
                    .unwrap_or(Value::Null)
            };
            m.insert((*nome).clone(), v);
        }
        Ok(Value::Object(m))
    };
    match &e.base {
        Some(b) => {
            if !eh_xpath(b) {
                return Err(format!(
                    "não misture CSS e XPath no mesmo esquema (a base {b} é CSS)"
                ));
            }
            let base = compilar("base", b)?
                .apply(&arvore)
                .map_err(|er| format!("XPath da base falhou: {er}"))?;
            let itens: Result<Vec<Value>, String> =
                base.into_iter().map(|it| objeto(Some(it))).collect();
            Ok(Value::Array(itens?))
        }
        None => objeto(None),
    }
}

/// Converte os textos para o tipo que o esquema pede (número, inteiro, booleano) e valida.
pub fn validar(mut v: Value, esquema: &Value) -> Result<Value, String> {
    coagir(&mut v, esquema);
    let validador =
        jsonschema::JSONSchema::compile(esquema).map_err(|e| format!("esquema inválido: {e}"))?;
    let erros: Vec<String> = match validador.validate(&v) {
        Ok(()) => Vec::new(),
        Err(es) => es.map(|e| format!("{}: {e}", e.instance_path)).collect(),
    };
    if erros.is_empty() {
        Ok(v)
    } else {
        Err(format!(
            "o resultado não segue o esquema: {}; resultado: {}",
            erros.join("; "),
            v
        ))
    }
}

fn coagir(v: &mut Value, esquema: &Value) {
    let tipo = esquema.get("type").and_then(Value::as_str).unwrap_or("");
    match v {
        Value::Array(a) => {
            if let Some(itens) = esquema.get("items") {
                for x in a {
                    coagir(x, itens);
                }
            }
        }
        Value::Object(o) => {
            if let Some(Value::Object(props)) = esquema.get("properties") {
                for (k, x) in o.iter_mut() {
                    if let Some(p) = props.get(k) {
                        coagir(x, p);
                    }
                }
            }
        }
        Value::String(t) => {
            let n = numero(t);
            match tipo {
                "number" => {
                    if let Some(f) = n.and_then(serde_json::Number::from_f64) {
                        *v = Value::Number(f);
                    }
                }
                "integer" => {
                    if let Some(f) = n.filter(|f| f.fract() == 0.0) {
                        *v = json!(f as i64);
                    }
                }
                "boolean" => match t.trim().to_lowercase().as_str() {
                    "true" | "sim" | "yes" | "1" => *v = Value::Bool(true),
                    "false" | "não" | "nao" | "no" | "0" => *v = Value::Bool(false),
                    _ => {}
                },
                _ => {}
            }
        }
        _ => {}
    }
}

/// Número de um texto de página: "R$ 1.234,50" → 1234.5; "$1,234.50" → 1234.5; "4.8/5" → 4.8.
pub fn numero(t: &str) -> Option<f64> {
    let ini = t.find(|c: char| c.is_ascii_digit() || c == '-')?;
    let corpo: String = t[ini..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-'))
        .collect();
    let (ponto, virgula) = (corpo.rfind('.'), corpo.rfind(','));
    let normal = match (ponto, virgula) {
        (Some(p), Some(v)) if v > p => corpo.replace('.', "").replace(',', "."),
        (Some(_), Some(_)) => corpo.replace(',', ""),
        // Só vírgula: decimal se tiver 1 ou 2 dígitos depois.
        (None, Some(v)) if corpo.len() - v - 1 <= 2 => corpo.replace(',', "."),
        (None, Some(_)) => corpo.replace(',', ""),
        // Só ponto repetido ("1.234.567"): milhar.
        (Some(_), None) if corpo.matches('.').count() > 1 => corpo.replace('.', ""),
        _ => corpo,
    };
    normal.trim_end_matches(['.', '-']).parse().ok()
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

    #[test]
    fn extrai_por_xpath_com_base_relativa_e_atributos() {
        let e: EsquemaSeletores = serde_json::from_value(json!({
            "base": "//div[@class='item']",
            "campos": {
                "nome": {"seletor": "./span[@class='nome']"},
                "link": {"xpath": "./a/@href"},
                "link2": {"xpath": "./a", "atributo": "href"},
                "preco": {"seletor": "./b"}
            }
        }))
        .unwrap();
        let v = por_seletores(HTML, &url(), &e).unwrap();
        assert_eq!(v.as_array().unwrap().len(), 2, "{v}");
        assert_eq!(v[0]["nome"], "Caneca");
        assert_eq!(v[1]["link"], "https://www.loja.example/p/2");
        assert_eq!(v[1]["link2"], "https://www.loja.example/p/2");
        assert_eq!(v[1]["preco"], "R$ 50");

        let e: EsquemaSeletores = serde_json::from_value(json!({"campos": {
            "titulo": {"xpath": "//h1"},
            "itens": {"xpath": "count(//div[@class='item'])"},
            "nomes": {"xpath": "//span[contains(@class,'nome')]", "varios": true},
            "celulas": {"xpath": "//table//td", "varios": true}
        }}))
        .unwrap();
        let v = por_seletores(HTML, &url(), &e).unwrap();
        assert_eq!(v["titulo"], "Produtos");
        assert_eq!(v["itens"], "2");
        assert_eq!(v["nomes"], json!(["Caneca", "Prato"]));
        assert_eq!(v["celulas"], json!(["Caneca", "30"]));

        let misto: EsquemaSeletores = serde_json::from_value(json!({"base": "//div",
            "campos": {"a": {"seletor": ".nome"}}}))
        .unwrap();
        assert!(por_seletores(HTML, &url(), &misto)
            .unwrap_err()
            .contains("não misture"));
        let ruim: EsquemaSeletores =
            serde_json::from_value(json!({"campos": {"a": {"xpath": "//div[[["}}})).unwrap();
        assert!(por_seletores(HTML, &url(), &ruim)
            .unwrap_err()
            .contains("XPath inválido"));
    }

    #[test]
    fn esquema_converte_tipos_e_valida() {
        let e: EsquemaSeletores = serde_json::from_value(json!({
            "base": "div.item",
            "campos": {"nome": {"seletor": ".nome"}, "preco": {"seletor": ".preco"}},
            "esquema": {"type": "array", "minItems": 1, "items": {"type": "object",
                "required": ["nome", "preco"],
                "properties": {"nome": {"type": "string"}, "preco": {"type": "number"}}}}
        }))
        .unwrap();
        let v = por_seletores(HTML, &url(), &e).unwrap();
        assert_eq!(v[0]["preco"], 30.0);
        assert_eq!(v[1]["preco"], 50.0);

        let e: EsquemaSeletores = serde_json::from_value(json!({
            "campos": {"preco": {"seletor": ".nada"}},
            "esquema": {"type": "object", "properties": {"preco": {"type": "number"}}}
        }))
        .unwrap();
        let erro = por_seletores(HTML, &url(), &e).unwrap_err();
        assert!(erro.contains("/preco"), "{erro}");
    }

    #[test]
    fn numeros_de_pagina() {
        assert_eq!(numero("R$ 1.234,50"), Some(1234.5));
        assert_eq!(numero("$1,234.50"), Some(1234.5));
        assert_eq!(numero("4.8/5"), Some(4.8));
        assert_eq!(numero("1.234.567 visitas"), Some(1234567.0));
        assert_eq!(numero("12,5%"), Some(12.5));
        assert_eq!(numero("1,234"), Some(1234.0));
        assert_eq!(numero("sem"), None);
    }
}
