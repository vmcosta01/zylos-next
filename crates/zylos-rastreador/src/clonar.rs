//! Módulo de clonagem estática de sites próprios ou autorizados.
//!
//! Este módulo implementa a lógica para baixar um site, remover scripts e
//! elementos interativos, substituir marcas registradas (logos, favicons, fontes
//! externas) por marcadores genéricos e salvar o resultado como um conjunto de
//! arquivos estáticos seguros para análise ou arquivamento.

use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;

use dom_query::{Document, NodeRef};
use futures::StreamExt;
use regex::{Captures, Regex};
use url::Url;

/// Aviso legal obrigatório exibido ao usuário antes da clonagem.
pub const AVISO: &str = "Clonar um site copia textos, imagens e o visual dele. Use só em sites seus ou com permissão escrita do dono. Logos e fontes licenciadas são trocados por marcadores; revise o resultado antes de publicar. Para continuar, confirme que o site é seu ou que você tem permissão.";

/// Declaração de propriedade ou autorização sobre o site alvo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Declaracao {
    SouDono,
    TenhoPermissao,
}

/// Parâmetros para iniciar uma clonagem.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PedidoClone {
    pub url: String,
    pub declaracao: Option<Declaracao>,
    /// Se true, não substitui logos/favicons/fontes por marcadores.
    #[serde(default)]
    pub manter_marcas: bool,
    /// Limite máximo de recursos baixados. Padrão recomendado: 200.
    #[serde(default = "padrao_max_recursos")]
    pub max_recursos: usize,
}

fn padrao_max_recursos() -> usize {
    200
}

/// Erros possíveis durante o processo de clonagem.
#[derive(Debug)]
pub enum ErroClone {
    PrecisaDeclaracao(String),
    Url(String),
    Baixar(String),
    Disco(String),
}

impl std::fmt::Display for ErroClone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErroClone::PrecisaDeclaracao(msg) => write!(f, "{}", msg),
            ErroClone::Url(msg) => write!(f, "URL inválida: {}", msg),
            ErroClone::Baixar(msg) => write!(f, "Erro de download: {}", msg),
            ErroClone::Disco(msg) => write!(f, "Erro de disco: {}", msg),
        }
    }
}

impl std::error::Error for ErroClone {}

/// Classificação de recurso baixado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoRecurso {
    Css,
    Imagem,
    Fonte,
    Icone,
}

/// Registro de uma marca substituída por marcador.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct MarcaTrocada {
    pub tipo: String,
    /// O endereço como estava no site (ou "svg embutido").
    pub original: String,
    pub marcador: String,
    pub motivo: String,
    /// Tamanho do marcador (largura, altura).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimensoes: Option<(u32, u32)>,
}

/// Relatório final da clonagem, salvo como clone.json.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Relatorio {
    pub url: String,
    pub declaracao: Declaracao,
    pub quando: String,
    pub recursos_baixados: usize,
    pub recursos_falhos: Vec<String>,
    pub marcas: Vec<MarcaTrocada>,
    pub scripts_removidos: usize,
    pub sha256_original: String,
}

/// Uma resposta baixada.
#[derive(Debug, Clone)]
pub struct Baixado {
    /// Endereço final, depois dos redirecionamentos.
    pub url: Url,
    pub tipo: String,
    pub corpo: Vec<u8>,
}

/// Trait para abstrair o download de recursos (permite testes sem rede).
#[async_trait::async_trait]
pub trait Baixador: Send + Sync {
    async fn baixar(&self, url: &Url) -> Result<Baixado, String>;
}

/// Implementação real usando zylos_ferramentas::web.
pub struct BaixadorWeb {
    pub op: zylos_ferramentas::web::OpcoesWeb,
}

#[async_trait::async_trait]
impl Baixador for BaixadorWeb {
    async fn baixar(&self, url: &Url) -> Result<Baixado, String> {
        const MAX_BYTES: usize = 10 * 1024 * 1024; // 10 MiB
        let p = zylos_ferramentas::web::baixar(url.as_str(), &self.op, MAX_BYTES)
            .await
            .map_err(|e| format!("falha ao baixar {url}: {e}"))?;
        if !(200..300).contains(&p.status) {
            return Err(format!("{url} respondeu HTTP {}", p.status));
        }
        Ok(Baixado {
            url: p.url,
            tipo: p.tipo,
            corpo: p.corpo,
        })
    }
}

// ---------------------------------------------------------------------------
// Percurso: uma passada só acha os endereços (coleta) ou os troca (reescrita)
// ---------------------------------------------------------------------------

fn regex(r: &str) -> Regex {
    Regex::new(r).expect("regex constante")
}

/// `url(...)` com aspas duplas, simples ou sem aspas.
static RE_URL: LazyLock<Regex> =
    LazyLock::new(|| regex(r#"(?i)url\(\s*(?:"([^"]*)"|'([^']*)'|([^'"()\s]+))\s*\)"#));
/// O que o CSS tem de endereço, na ordem: `@import`, bloco `@font-face`, `url()` solta.
static RE_CSS: LazyLock<Regex> = LazyLock::new(|| {
    regex(concat!(
        r#"(?is)@import\s+(?:url\(\s*)?(?:"([^"]*)"|'([^']*)'|([^'"()\s;]+))\s*\)?([^;]*)(?:;|$)"#,
        r#"|(@font-face\s*\{[^}]*\})"#,
        r#"|(url\(\s*(?:"[^"]*"|'[^']*'|[^'"()\s]+)\s*\))"#
    ))
});
static RE_COMENTARIO: LazyLock<Regex> = LazyLock::new(|| regex(r"(?s)/\*.*?\*/"));
/// "logo" como palavra ("site-logo", "siteLogo", "logotipo"), não dentro de "catalogo".
static RE_LOGO: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r"(?:^|[^A-Za-z])(?i:logo(?:tipo|marca|type)?s?)(?:[^a-z]|$)|[a-z]Logo(?:tipo)?(?:[^a-z]|$)",
    )
});
static RE_CHARSET: LazyLock<Regex> =
    LazyLock::new(|| regex(r#"(?i)charset\s*=\s*["']?\s*([a-z0-9_:-]+)"#));

const SERVICOS_FONTE: [&str; 5] = [
    "fonts.googleapis.com",
    "fonts.gstatic.com",
    "use.typekit.net",
    "fonts.adobe.com",
    "cloud.typography.com",
];

fn eh_servico_de_fonte(url: &Url) -> bool {
    url.host_str().is_some_and(|h| {
        SERVICOS_FONTE
            .iter()
            .any(|s| h == *s || h.ends_with(&format!(".{s}")))
    })
}

/// Recebe cada endereço achado e o tipo; devolve o texto que fica no lugar.
type Troca<'a> = dyn FnMut(&Url, TipoRecurso) -> String + 'a;

/// Aplica a troca a um endereço escrito na página. `None` = deixa como está (`data:`, `#x`).
fn trocar(bruto: &str, base: &Url, tipo: TipoRecurso, f: &mut Troca) -> Option<String> {
    let bruto = bruto.trim();
    if bruto.is_empty() || bruto.starts_with('#') {
        return None;
    }
    let mut url = base.join(bruto).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    // O fragmento (`icones.svg#seta`) não vai no download, mas continua no endereço.
    let fragmento = url.fragment().map(str::to_string);
    url.set_fragment(None);
    let novo = f(&url, tipo);
    Some(match fragmento {
        Some(x) => format!("{novo}#{x}"),
        None => novo,
    })
}

fn grupo<'a>(c: &'a Captures, de: usize) -> &'a str {
    (de..de + 3)
        .find_map(|i| c.get(i))
        .map_or("", |m| m.as_str())
}

/// Percorre um CSS trocando endereços. Sem `manter_marcas`, fonte e `@import` de outro site
/// saem (e vão para `marcas`).
fn percorrer_css(
    css: &str,
    base: &Url,
    manter_marcas: bool,
    marcas: &mut Vec<MarcaTrocada>,
    f: &mut Troca,
) -> String {
    let css = RE_COMENTARIO.replace_all(css, "");
    let trocar_urls = |texto: &str, tipo: TipoRecurso, f: &mut Troca| {
        RE_URL
            .replace_all(texto, |c: &Captures| {
                match trocar(grupo(c, 1), base, tipo, f) {
                    Some(novo) => format!("url('{}')", novo.replace('\'', "%27")),
                    None => c[0].to_string(),
                }
            })
            .into_owned()
    };
    RE_CSS
        .replace_all(&css, |c: &Captures| {
            if let Some(bloco) = c.get(5) {
                let bloco = bloco.as_str();
                let de_fora = RE_URL.captures_iter(bloco).find_map(|u| {
                    let abs = base.join(grupo(&u, 1).trim()).ok()?;
                    (matches!(abs.scheme(), "http" | "https")
                        && (eh_servico_de_fonte(&abs) || abs.host() != base.host()))
                    .then_some(abs)
                });
                return match de_fora {
                    Some(abs) if !manter_marcas => {
                        marca_de_fonte(marcas, abs.as_str());
                        String::new()
                    }
                    _ => trocar_urls(bloco, TipoRecurso::Fonte, f),
                };
            }
            if let Some(solta) = c.get(6) {
                return trocar_urls(solta.as_str(), TipoRecurso::Imagem, f);
            }
            let Ok(abs) = base.join(grupo(c, 1).trim()) else {
                return String::new();
            };
            if !manter_marcas && abs.host() != base.host() {
                if eh_servico_de_fonte(&abs) {
                    marca_de_fonte(marcas, abs.as_str());
                }
                return String::new();
            }
            let condicao = c.get(4).map_or("", |m| m.as_str()).trim();
            match trocar(abs.as_str(), base, TipoRecurso::Css, f) {
                Some(novo) => format!("@import '{}' {condicao};", novo.replace('\'', "%27")),
                None => String::new(),
            }
        })
        .into_owned()
}

/// Os candidatos de um `srcset`: (endereço, descritor).
fn candidatos_srcset(srcset: &str) -> Vec<(String, String)> {
    let mut v = Vec::new();
    let mut resto = srcset;
    loop {
        resto = resto.trim_start_matches(|c: char| c.is_whitespace() || c == ',');
        if resto.is_empty() {
            return v;
        }
        let fim = resto.find(char::is_whitespace).unwrap_or(resto.len());
        let (url, depois) = resto.split_at(fim);
        if let Some(u) = url.strip_suffix(',') {
            v.push((u.to_string(), String::new()));
            resto = depois;
            continue;
        }
        let fim = depois.find(',').unwrap_or(depois.len());
        v.push((url.to_string(), depois[..fim].trim().to_string()));
        resto = &depois[fim..];
    }
}

fn rel_tem(no: &NodeRef, valores: &[&str]) -> bool {
    no.attr("rel").is_some_and(|r| {
        r.split_ascii_whitespace()
            .any(|x| valores.iter().any(|v| x.eq_ignore_ascii_case(v)))
    })
}

/// Percorre os endereços de recurso do HTML (já limpo) trocando-os por `f`.
fn percorrer_html(
    doc: &Document,
    base: &Url,
    manter_marcas: bool,
    marcas: &mut Vec<MarcaTrocada>,
    f: &mut Troca,
) {
    let atributo = |no: &NodeRef, nome: &str, tipo: TipoRecurso, f: &mut Troca| {
        if let Some(v) = no.attr(nome) {
            // O marcador do logo já é local.
            if v.starts_with("marcas/") {
                return;
            }
            if let Some(novo) = trocar(&v, base, tipo, f) {
                no.set_attr(nome, &novo);
            }
        }
    };
    for no in doc.select("*").nodes() {
        match no.node_name().as_deref().unwrap_or_default() {
            "link" if rel_tem(no, &["stylesheet"]) => atributo(no, "href", TipoRecurso::Css, f),
            "link" if rel_tem(no, &["icon", "apple-touch-icon", "mask-icon"]) => {
                atributo(no, "href", TipoRecurso::Icone, f)
            }
            "img" | "input" => atributo(no, "src", TipoRecurso::Imagem, f),
            "video" => atributo(no, "poster", TipoRecurso::Imagem, f),
            "image" | "use" => {
                atributo(no, "href", TipoRecurso::Imagem, f);
                atributo(no, "xlink:href", TipoRecurso::Imagem, f);
            }
            "style" => {
                let css = percorrer_css(&no.text(), base, manter_marcas, marcas, f);
                no.set_text(css);
            }
            _ => {}
        }
        if let Some(srcset) = no.attr("srcset") {
            let novo: Vec<String> = candidatos_srcset(&srcset)
                .into_iter()
                .map(|(u, d)| {
                    let u = trocar(&u, base, TipoRecurso::Imagem, f).unwrap_or(u);
                    format!("{u} {d}").trim_end().to_string()
                })
                .collect();
            no.set_attr("srcset", &novo.join(", "));
        }
        if let Some(estilo) = no.attr("style").filter(|e| RE_URL.is_match(e)) {
            no.set_attr(
                "style",
                &percorrer_css(&estilo, base, manter_marcas, marcas, f),
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Limpeza e marcas
// ---------------------------------------------------------------------------

/// Tira o que executa ou manda dados para fora e devolve quantos pedaços de script saíram.
fn limpar(doc: &Document, base: &Url) -> usize {
    let executa = doc.select("script, iframe, object, embed, applet, frame");
    let mut removidos = executa.length();
    executa.remove();
    doc.select("noscript, base, meta[http-equiv]").remove();
    for no in doc.select("link").nodes() {
        if rel_tem(
            no,
            &[
                "preload",
                "prefetch",
                "modulepreload",
                "manifest",
                "canonical",
                "preconnect",
                "dns-prefetch",
            ],
        ) {
            no.remove_from_parent();
        }
    }
    for no in doc.select("*").nodes() {
        for a in no.attrs() {
            let nome = a.name.local.to_string();
            let codigo = a
                .value
                .chars()
                .filter(|c| !c.is_whitespace() && !c.is_control())
                .take(11)
                .collect::<String>()
                .eq_ignore_ascii_case("javascript:");
            if nome.to_ascii_lowercase().starts_with("on") || codigo || nome == "srcdoc" {
                no.remove_attr(&nome);
                removidos += 1;
            }
        }
        // O clone não manda formulário a ninguém.
        for nome in ["action", "formaction"] {
            if no.attr(nome).is_some() {
                no.set_attr(nome, "#");
            }
        }
        match no.node_name().as_deref().unwrap_or_default() {
            // Imagem que só o JavaScript do site carregaria.
            "img" | "source" => {
                let vazio =
                    |v: Option<&str>| v.is_none_or(|s| s.is_empty() || s.starts_with("data:"));
                if vazio(no.attr("src").as_deref()) {
                    if let Some(v) = no.attr("data-src").or_else(|| no.attr("data-lazy-src")) {
                        no.set_attr("src", &v);
                    }
                }
                if vazio(no.attr("srcset").as_deref()) {
                    if let Some(v) = no.attr("data-srcset") {
                        no.set_attr("srcset", &v);
                    }
                }
                no.remove_attr("integrity");
            }
            // O CSS muda (os endereços viram locais): a conferência de integridade o barraria.
            "link" => {
                no.remove_attr("integrity");
                no.remove_attr("crossorigin");
            }
            _ => {}
        }
        // Vídeo e áudio não são copiados: seguem apontando para o site.
        if no.is("video, audio, source") {
            if let Some(abs) = no.attr("src").and_then(|v| base.join(&v).ok()) {
                no.set_attr("src", abs.as_str());
            }
        }
        if no.is("a, area") {
            let href = no.attr("href").filter(|h| !h.starts_with('#'));
            if let Some(abs) = href.and_then(|h| base.join(&h).ok()) {
                no.set_attr("href", abs.as_str());
            }
        }
    }
    removidos
}

fn marca_de_fonte(marcas: &mut Vec<MarcaTrocada>, original: &str) {
    if marcas.iter().any(|m| m.original == original) {
        return;
    }
    marcas.push(MarcaTrocada {
        tipo: "fonte".into(),
        original: original.to_string(),
        marcador: String::new(),
        motivo: "fonte possivelmente licenciada; troque por uma fonte livre ou pela sua".into(),
        dimensoes: None,
    });
}

/// Troca logos, ícone do site e fontes de serviço por marcadores. O elemento trocado fica com
/// `data-zylos-marca`, para a comparação com o original saber que ali a diferença é de propósito.
fn trocar_marcas(doc: &Document, base: &Url) -> Vec<MarcaTrocada> {
    let mut marcas: Vec<MarcaTrocada> = Vec::new();
    let mut logos = 0usize;
    for no in doc.select("img, svg").nodes() {
        let texto = |a: &str| no.attr(a).map(|v| v.to_string()).unwrap_or_default();
        let eh_img = no.node_name().as_deref() == Some("img");
        let nomeado = ["src", "alt", "class", "id", "aria-label"]
            .iter()
            .any(|a| !texto(a).starts_with("data:") && RE_LOGO.is_match(&texto(a)));
        if !nomeado && !leva_ao_inicio(no, base) {
            continue;
        }
        let medida = |a: &str, padrao: u32| {
            texto(a)
                .trim_end_matches("px")
                .parse::<u32>()
                .ok()
                .filter(|n| (1..=4000).contains(n))
                .unwrap_or(padrao)
        };
        let (l, a) = (medida("width", 160), medida("height", 48));
        logos += 1;
        let marcador = format!("marcas/logo-{logos}.svg");
        marcas.push(MarcaTrocada {
            tipo: "logo".into(),
            original: if eh_img {
                texto("src")
            } else {
                "svg embutido".into()
            },
            marcador: marcador.clone(),
            motivo: if nomeado {
                "o nome diz que é logo".into()
            } else {
                "imagem do cabeçalho que leva à página inicial".into()
            },
            dimensoes: Some((l, a)),
        });
        if eh_img {
            no.set_attr("src", &marcador);
            no.set_attr("data-zylos-marca", "logo");
            no.remove_attr("srcset");
            if let Some(pai) = no.parent().filter(|p| p.is("picture")) {
                for irmao in pai.children().iter().filter(|x| x.is("source")) {
                    irmao.remove_from_parent();
                }
            }
        } else {
            let nova = Document::fragment("<img alt=\"Logo\">");
            let img = nova.select("img");
            img.set_attr("src", &marcador);
            img.set_attr("data-zylos-marca", "logo");
            for a in ["class", "id", "style", "width", "height"] {
                if no.attr(a).is_some() {
                    img.set_attr(a, &texto(a));
                }
            }
            no.replace_with_html(img.html());
        }
    }
    for no in doc.select("link[href]").nodes() {
        let href = no.attr("href").unwrap_or_default();
        if rel_tem(no, &["icon", "apple-touch-icon", "mask-icon"]) {
            marcas.push(MarcaTrocada {
                tipo: "favicon".into(),
                original: href.to_string(),
                marcador: "marcas/icone.svg".into(),
                motivo: "ícone do site trocado por marcador genérico".into(),
                dimensoes: Some((64, 64)),
            });
            no.set_attr("href", "marcas/icone.svg");
            no.remove_attr("type");
        } else if let Some(abs) = base.join(&href).ok().filter(eh_servico_de_fonte) {
            marca_de_fonte(&mut marcas, abs.as_str());
            no.remove_from_parent();
        }
    }
    marcas
}

/// Está num link do cabeçalho ou menu que leva à página inicial?
fn leva_ao_inicio(no: &NodeRef, base: &Url) -> bool {
    let (mut link, mut topo) = (false, false);
    let mut atual = no.parent();
    while let Some(p) = atual {
        match p.node_name().as_deref() {
            Some("a") => {
                link = p
                    .attr("href")
                    .and_then(|h| base.join(&h).ok())
                    .is_some_and(|u| {
                        u.host() == base.host()
                            && u.path() == "/"
                            && u.query().is_none()
                            && u.fragment().is_none()
                    })
            }
            Some("header" | "nav") => topo = true,
            _ => {}
        }
        atual = p.parent();
    }
    link && topo
}

// ---------------------------------------------------------------------------
// Função principal assíncrona
// ---------------------------------------------------------------------------

/// Downloads ao mesmo tempo.
const PARALELO: usize = 6;
/// Até onde seguir `@import` dentro de `@import` (e as imagens deles).
const NIVEIS: usize = 6;

/// O recurso na fila: o endereço, o tipo e, baixado, o nome local e o conteúdo.
struct Recurso {
    url: Url,
    tipo: TipoRecurso,
    baixado: Option<(String, Baixado)>,
}

fn juntar(recursos: &mut Vec<Recurso>, max: usize, url: &Url, tipo: TipoRecurso) {
    if recursos.len() < max && !recursos.iter().any(|r| r.url == *url) {
        recursos.push(Recurso {
            url: url.clone(),
            tipo,
            baixado: None,
        });
    }
}

/// Texto da página ou do CSS na codificação certa (cabeçalho, depois `<meta>`/`@charset`).
fn decodificar(tipo: &str, corpo: &[u8]) -> String {
    let nome = |t: &str| {
        RE_CHARSET
            .captures(t)
            .and_then(|c| encoding_rs::Encoding::for_label(c[1].as_bytes()))
    };
    let inicio = String::from_utf8_lossy(&corpo[..corpo.len().min(2048)]);
    let codificacao = nome(tipo)
        .or_else(|| nome(&inicio))
        .unwrap_or(encoding_rs::UTF_8);
    codificacao.decode(corpo).0.into_owned()
}

fn conferir_pedido(pedido: &PedidoClone) -> Result<Declaracao, ErroClone> {
    let declaracao = pedido
        .declaracao
        .ok_or_else(|| ErroClone::PrecisaDeclaracao(AVISO.to_string()))?;
    if pedido.manter_marcas && declaracao != Declaracao::SouDono {
        return Err(ErroClone::PrecisaDeclaracao(
            "manter logos e fontes só vale para quem declara ser o dono do site".into(),
        ));
    }
    Ok(declaracao)
}

/// Executa a clonagem completa: valida declaração, baixa página e recursos,
/// reescreve HTML/CSS, grava arquivos e gera relatório.
pub async fn clonar(
    pedido: &PedidoClone,
    destino: &Path,
    baixador: &dyn Baixador,
) -> Result<Relatorio, ErroClone> {
    // A declaração vem antes de qualquer rede.
    conferir_pedido(pedido)?;
    let url = Url::parse(&pedido.url).map_err(|e| ErroClone::Url(e.to_string()))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(ErroClone::Url("apenas http/https são permitidos".into()));
    }
    let pagina = baixador.baixar(&url).await.map_err(ErroClone::Baixar)?;
    if !pagina.tipo.is_empty() && !pagina.tipo.contains("html") {
        return Err(ErroClone::Baixar(format!(
            "{url} não é uma página ({})",
            pagina.tipo
        )));
    }
    let html = decodificar(&pagina.tipo, &pagina.corpo);
    clonar_de_html(pedido, &html, &pagina.url, destino, baixador).await
}

/// Como [`clonar`], com o HTML já pronto: o que o navegador desenhou, quando o site é feito em
/// JavaScript.
pub async fn clonar_de_html(
    pedido: &PedidoClone,
    html: &str,
    url: &Url,
    destino: &Path,
    baixador: &dyn Baixador,
) -> Result<Relatorio, ErroClone> {
    let declaracao = conferir_pedido(pedido)?;
    let manter = pedido.manter_marcas;
    let mut recursos: Vec<Recurso> = Vec::new();
    // O `Document` não atravessa `await` (não é `Send`): cada passo abre o seu.
    let (limpo, base, mut marcas, scripts_removidos) = {
        let doc = Document::from(html);
        let base = doc
            .select("base[href]")
            .attr("href")
            .and_then(|h| url.join(&h).ok())
            .filter(|b| matches!(b.scheme(), "http" | "https"))
            .unwrap_or_else(|| url.clone());
        let scripts = limpar(&doc, &base);
        let mut marcas = if manter {
            Vec::new()
        } else {
            trocar_marcas(&doc, &base)
        };
        let limpo = doc.html().to_string();
        percorrer_html(&doc, &base, manter, &mut marcas, &mut |u, t| {
            juntar(&mut recursos, pedido.max_recursos, u, t);
            u.to_string()
        });
        (limpo, base, marcas, scripts)
    };

    let mut feitos = 0;
    for _ in 0..NIVEIS {
        let fila: Vec<(usize, Url)> = recursos
            .iter()
            .enumerate()
            .skip(feitos)
            .map(|(i, r)| (i, r.url.clone()))
            .collect();
        if fila.is_empty() {
            break;
        }
        feitos = recursos.len();
        let chegadas: Vec<(usize, Result<Baixado, String>)> = futures::stream::iter(fila)
            .map(|(i, u)| async move { (i, baixador.baixar(&u).await) })
            .buffered(PARALELO)
            .collect()
            .await;
        for (i, chegada) in chegadas {
            let Ok(b) = chegada else { continue };
            // Página de erro ou de login no lugar do arquivo.
            if b.tipo.contains("text/html") {
                continue;
            }
            let (prefixo, ext) = match recursos[i].tipo {
                TipoRecurso::Css => ("css", "css".to_string()),
                TipoRecurso::Imagem => ("img", extrair_extensao(&recursos[i].url, &b.tipo)),
                TipoRecurso::Fonte => ("fonte", extrair_extensao(&recursos[i].url, &b.tipo)),
                TipoRecurso::Icone => ("icone", extrair_extensao(&recursos[i].url, &b.tipo)),
            };
            if recursos[i].tipo == TipoRecurso::Css {
                percorrer_css(
                    &decodificar(&b.tipo, &b.corpo),
                    &b.url,
                    manter,
                    &mut marcas,
                    &mut |u, t| {
                        juntar(&mut recursos, pedido.max_recursos, u, t);
                        u.to_string()
                    },
                );
            }
            recursos[i].baixado = Some((format!("{prefixo}-{}.{ext}", i + 1), b));
        }
    }

    // O que baixou vira arquivo local; o que não baixou aponta para o site original.
    let nomes: HashMap<&Url, &str> = recursos
        .iter()
        .filter_map(|r| r.baixado.as_ref().map(|(nome, _)| (&r.url, nome.as_str())))
        .collect();
    let disco = |e: std::io::Error| ErroClone::Disco(e.to_string());
    std::fs::create_dir_all(destino.join("recursos")).map_err(disco)?;
    std::fs::create_dir_all(destino.join("marcas")).map_err(disco)?;
    for m in marcas.iter().filter(|m| !m.marcador.is_empty()) {
        let (l, a) = m.dimensoes.unwrap_or((160, 48));
        let rotulo = if m.tipo == "logo" { "LOGO" } else { "ÍCONE" };
        std::fs::write(destino.join(&m.marcador), svg_marcador(rotulo, l, a)).map_err(disco)?;
    }
    for r in &recursos {
        let Some((nome, b)) = &r.baixado else {
            continue;
        };
        let conteudo = if r.tipo == TipoRecurso::Css {
            // Dentro do CSS o endereço é relativo ao próprio CSS, que mora em recursos/.
            percorrer_css(
                &decodificar(&b.tipo, &b.corpo),
                &b.url,
                manter,
                &mut Vec::new(),
                &mut |u, _| {
                    nomes
                        .get(u)
                        .map_or_else(|| u.to_string(), |n| n.to_string())
                },
            )
            .into_bytes()
        } else if nome.ends_with(".svg") {
            limpar_svg(&String::from_utf8_lossy(&b.corpo)).into_bytes()
        } else {
            b.corpo.clone()
        };
        std::fs::write(destino.join("recursos").join(nome), conteudo).map_err(disco)?;
    }
    std::fs::write(
        destino.join("recursos/ajustes.css"),
        "/* ajustes da comparação com o original */\n",
    )
    .map_err(disco)?;

    let final_ = {
        let doc = Document::from(limpo);
        percorrer_html(&doc, &base, manter, &mut Vec::new(), &mut |u, _| {
            nomes
                .get(u)
                .map_or_else(|| u.to_string(), |n| format!("recursos/{n}"))
        });
        // O arquivo gravado é UTF-8, seja qual for a codificação do site.
        doc.select("meta[charset]").remove();
        let meta = Document::fragment("<meta name=\"zylos-clone\">");
        let meta = meta.select("meta");
        meta.set_attr(
            "content",
            &format!("{url} {}", chrono::Utc::now().to_rfc3339()),
        );
        let cabeca = doc.select("head");
        cabeca.prepend_html(format!(
            "<meta charset=\"utf-8\">{}<!-- {AVISO} -->",
            meta.html()
        ));
        cabeca.append_html("<link rel=\"stylesheet\" href=\"recursos/ajustes.css\">");
        doc.html().to_string()
    };
    std::fs::write(destino.join("index.html"), final_).map_err(disco)?;

    let relatorio = Relatorio {
        url: url.to_string(),
        declaracao,
        quando: chrono::Utc::now().to_rfc3339(),
        recursos_baixados: nomes.len(),
        recursos_falhos: recursos
            .iter()
            .filter(|r| r.baixado.is_none())
            .map(|r| r.url.to_string())
            .collect(),
        marcas,
        scripts_removidos,
        sha256_original: hex_sha256(html.as_bytes()),
    };
    let json =
        serde_json::to_string_pretty(&relatorio).map_err(|e| ErroClone::Disco(e.to_string()))?;
    std::fs::write(destino.join("clone.json"), json).map_err(disco)?;
    Ok(relatorio)
}

// ---------------------------------------------------------------------------
// Helpers internos
// ---------------------------------------------------------------------------

/// Tira script e atributos de evento de um SVG baixado (texto, para não mexer no resto).
fn limpar_svg(svg: &str) -> String {
    static SCRIPT: LazyLock<Regex> =
        LazyLock::new(|| regex(r"(?is)<script\b[^>]*/>|<script\b.*?</script\s*>"));
    static EVENTO: LazyLock<Regex> =
        LazyLock::new(|| regex(r#"(?i)\son[a-z]+\s*=\s*(?:"[^"]*"|'[^']*')"#));
    EVENTO
        .replace_all(&SCRIPT.replace_all(svg, ""), "")
        .into_owned()
}

/// Gera SVG marcador genérico.
pub fn svg_marcador(rotulo: &str, largura: u32, altura: u32) -> String {
    let rotulo_esc = rotulo
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;");
    format!(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="0 0 {} {}">
  <rect width="100%" height="100%" fill="#cccccc"/>
  <text x="50%" y="50%" dominant-baseline="middle" text-anchor="middle" font-family="sans-serif" font-size="{}" fill="#666666">{}</text>
</svg>"##,
        largura,
        altura,
        largura,
        altura,
        std::cmp::min(largura, altura) / 4,
        rotulo_esc
    )
}

/// A extensão do arquivo baixado: pelo tipo que o servidor declarou (`/logo.php` pode ser SVG)
/// e, se ele não diz, pelo endereço.
fn extrair_extensao(url: &Url, tipo: &str) -> String {
    let base = tipo.split(';').next().unwrap_or_default().trim();
    let conhecida = match base.to_ascii_lowercase().as_str() {
        "image/png" => "png",
        "image/jpeg" | "image/jpg" => "jpg",
        "image/gif" => "gif",
        "image/svg+xml" => "svg",
        "image/webp" => "webp",
        "image/avif" => "avif",
        "image/x-icon" | "image/vnd.microsoft.icon" => "ico",
        "font/woff2" | "application/font-woff2" => "woff2",
        "font/woff" | "application/font-woff" | "application/x-font-woff" => "woff",
        "font/ttf" | "application/x-font-ttf" => "ttf",
        "font/otf" | "application/x-font-otf" => "otf",
        _ => "",
    };
    if !conhecida.is_empty() {
        return conhecida.into();
    }
    match url.path().rsplit_once('.') {
        Some((_, e))
            if (1..=5).contains(&e.len()) && e.chars().all(|c| c.is_ascii_alphanumeric()) =>
        {
            e.to_ascii_lowercase()
        }
        _ => "bin".into(),
    }
}

fn hex_sha256(dados: &[u8]) -> String {
    use sha2::Digest;
    let mut hasher = sha2::Sha256::new();
    hasher.update(dados);
    let resultado = hasher.finalize();
    // Codificação hex manual para evitar dependência do crate `hex`
    resultado.iter().map(|b| format!("{:02x}", b)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    struct BaixadorFalso {
        dados: HashMap<String, (String, Vec<u8>)>,
        chamadas: Arc<AtomicUsize>,
    }

    impl BaixadorFalso {
        fn novo(dados: HashMap<String, (String, Vec<u8>)>) -> (Self, Arc<AtomicUsize>) {
            let chamadas = Arc::new(AtomicUsize::new(0));
            (
                Self {
                    dados,
                    chamadas: chamadas.clone(),
                },
                chamadas,
            )
        }
    }

    #[async_trait::async_trait]
    impl Baixador for BaixadorFalso {
        async fn baixar(&self, url: &Url) -> Result<Baixado, String> {
            self.chamadas.fetch_add(1, Ordering::SeqCst);
            self.dados
                .get(url.as_str())
                .map(|(tipo, corpo)| Baixado {
                    url: url.clone(),
                    tipo: tipo.clone(),
                    corpo: corpo.clone(),
                })
                .ok_or_else(|| format!("não encontrado: {}", url))
        }
    }

    fn montar_site_teste() -> HashMap<String, (String, Vec<u8>)> {
        let mut map = HashMap::new();

        let html = r#"<!DOCTYPE html>
<html>
<head>
<link rel="icon" href="/favicon.ico">
<link rel="stylesheet" href="/a.css">
<link href="https://fonts.googleapis.com/css?family=Roboto" rel="stylesheet">
<script>alert('xss')</script>
</head>
<body>
<header>
<a href="/">
<img class="site-logo" src="/logo.png" alt="Logo" width="200" height="60">
</a>
<a href="/">
<svg width="50" height="50"><circle r="10"/></svg>
</a>
</header>
<nav><a href="/sobre">Sobre</a></nav>
<img src="/foto.jpg" onclick="alert('click')">
<img srcset="/hero.webp 1x, /hero-2x.webp 2x" alt="Hero">
<iframe src="https://evil.test"></iframe>
</body>
</html>"#;

        let css = r#"
@import url('https://fonts.googleapis.com/css2?family=Open+Sans');
@import '/local.css';
@font-face { font-family: 'GFont'; src: url('https://fonts.gstatic.com/s/gfont.woff2'); }
@font-face { font-family: 'Local'; src: url('/f.woff2'); }
body { background: url('/bg.png'); }
"#;

        map.insert(
            "https://exemplo.test/".into(),
            ("text/html".into(), html.as_bytes().to_vec()),
        );
        map.insert(
            "https://exemplo.test/a.css".into(),
            ("text/css".into(), css.as_bytes().to_vec()),
        );
        map.insert(
            "https://exemplo.test/logo.png".into(),
            ("image/png".into(), b"PNG_LOGO".to_vec()),
        );
        map.insert(
            "https://exemplo.test/favicon.ico".into(),
            ("image/x-icon".into(), b"FAVICON".to_vec()),
        );
        map.insert(
            "https://exemplo.test/bg.png".into(),
            ("image/png".into(), b"BG_IMG".to_vec()),
        );
        map.insert(
            "https://exemplo.test/f.woff2".into(),
            ("font/woff2".into(), b"WOFF2_LOCAL".to_vec()),
        );
        map.insert(
            "https://exemplo.test/foto.jpg".into(),
            ("image/jpeg".into(), b"FOTO".to_vec()),
        );
        map.insert(
            "https://exemplo.test/hero.webp".into(),
            ("image/webp".into(), b"HERO_WEBP".to_vec()),
        );

        map
    }

    #[tokio::test]
    async fn teste_sem_declaracao_retorna_erro_e_nao_baixa() {
        let (baixador, chamadas) = BaixadorFalso::novo(HashMap::new());
        let pedido = PedidoClone {
            url: "https://exemplo.test/".into(),
            declaracao: None,
            manter_marcas: false,
            max_recursos: 200,
        };
        let tmp = tempfile::tempdir().unwrap();
        let res = clonar(&pedido, tmp.path(), &baixador).await;
        assert!(matches!(res, Err(ErroClone::PrecisaDeclaracao(_))));
        assert_eq!(chamadas.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn teste_clonagem_completa_com_marcas() {
        let dados = montar_site_teste();
        let (baixador, _chamadas) = BaixadorFalso::novo(dados);
        let pedido = PedidoClone {
            url: "https://exemplo.test/".into(),
            declaracao: Some(Declaracao::SouDono),
            manter_marcas: false,
            max_recursos: 200,
        };
        let tmp = tempfile::tempdir().unwrap();
        let rel = clonar(&pedido, tmp.path(), &baixador).await.unwrap();

        // Verificar relatório
        // Marcas esperadas: logo img, logo svg, favicon, fonte gstatic, link googleapis
        assert!(
            rel.marcas.len() >= 4,
            "Esperado pelo menos 4 marcas, encontrado {}",
            rel.marcas.len()
        );
        assert!(rel.scripts_removidos >= 3); // script + onclick + iframe
        assert!(rel.recursos_baixados > 0);

        // Verificar HTML final
        let html_final = std::fs::read_to_string(tmp.path().join("index.html")).unwrap();
        assert!(!html_final.contains("<script"));
        assert!(!html_final.contains("onclick"));
        assert!(!html_final.contains("<iframe"));

        // Assert crítico da tarefa: logos devem estar presentes
        assert!(
            html_final.contains("marcas/logo-"),
            "HTML deve conter referência a marcas/logo-"
        );
        assert!(html_final.contains("marcas/icone.svg"));
        assert!(html_final.contains("zylos-clone"));
        assert!(html_final.contains(AVISO));
        assert!(html_final.contains("https://exemplo.test/sobre"));

        // Verificar CSS final
        let css_final = std::fs::read_to_string(tmp.path().join("recursos/css-1.css")).unwrap();
        assert!(
            !css_final.contains("fonts.gstatic.com"),
            "@font-face externo deve ser removido"
        );
        assert!(
            !css_final.contains("@import url('https://fonts.googleapis.com"),
            "@import absoluto deve ser removido"
        );
        assert!(
            css_final.contains("url('img-") && !css_final.contains("recursos/"),
            "Background image deve ser localizado"
        );
        assert!(
            css_final.contains("url('fonte-"),
            "Fonte local deve ser mantida"
        );
        // @import local deve ser preservado (não é absoluto)
        assert!(
            css_final.contains("@import 'https://exemplo.test/local.css'"),
            "@import que não baixou aponta para o site: {css_final}"
        );

        // Verificar arquivos existem
        assert!(tmp.path().join("marcas/logo-1.svg").exists());
        assert!(tmp.path().join("marcas/icone.svg").exists());
        assert!(tmp.path().join("clone.json").exists());
    }

    #[tokio::test]
    async fn teste_manter_marcas_true_nao_troca() {
        let dados = montar_site_teste();
        let (baixador, _chamadas) = BaixadorFalso::novo(dados);
        let pedido = PedidoClone {
            url: "https://exemplo.test/".into(),
            declaracao: Some(Declaracao::SouDono),
            manter_marcas: true,
            max_recursos: 200,
        };
        let tmp = tempfile::tempdir().unwrap();
        let rel = clonar(&pedido, tmp.path(), &baixador).await.unwrap();
        assert!(rel.marcas.is_empty());
        let html_final = std::fs::read_to_string(tmp.path().join("index.html")).unwrap();
        // Com as marcas mantidas o logo é baixado como imagem comum, nunca trocado por marcador.
        assert!(html_final.contains("site-logo"));
        assert!(!html_final.contains("marcas/"));
        assert!(html_final.contains("recursos/icone-"));
    }

    #[tokio::test]
    async fn teste_recurso_falhando_nao_aborta() {
        let mut dados = montar_site_teste();
        // Remover bg.png para simular falha
        dados.remove("https://exemplo.test/bg.png");
        let (baixador, _chamadas) = BaixadorFalso::novo(dados);
        let pedido = PedidoClone {
            url: "https://exemplo.test/".into(),
            declaracao: Some(Declaracao::SouDono),
            manter_marcas: false,
            max_recursos: 200,
        };
        let tmp = tempfile::tempdir().unwrap();
        let rel = clonar(&pedido, tmp.path(), &baixador).await.unwrap();
        assert!(rel.recursos_falhos.iter().any(|u| u.contains("bg.png")));
        assert!(rel.recursos_baixados > 0);
    }

    #[tokio::test]
    async fn teste_links_relativos_viram_absolutos() {
        let dados = montar_site_teste();
        let (baixador, _chamadas) = BaixadorFalso::novo(dados);
        let pedido = PedidoClone {
            url: "https://exemplo.test/".into(),
            declaracao: Some(Declaracao::SouDono),
            manter_marcas: false,
            max_recursos: 200,
        };
        let tmp = tempfile::tempdir().unwrap();
        clonar(&pedido, tmp.path(), &baixador).await.unwrap();
        let html_final = std::fs::read_to_string(tmp.path().join("index.html")).unwrap();
        assert!(html_final.contains("https://exemplo.test/sobre"));
    }

    #[tokio::test]
    async fn teste_srcset_processa_primeiro_candidato() {
        let dados = montar_site_teste();
        let (baixador, _chamadas) = BaixadorFalso::novo(dados);
        let pedido = PedidoClone {
            url: "https://exemplo.test/".into(),
            declaracao: Some(Declaracao::SouDono),
            manter_marcas: false,
            max_recursos: 200,
        };
        let tmp = tempfile::tempdir().unwrap();
        let rel = clonar(&pedido, tmp.path(), &baixador).await.unwrap();

        // Deve ter baixado hero.webp (primeiro do srcset)
        let tem_hero = rel.recursos_baixados > 0
            && std::fs::read_to_string(tmp.path().join("index.html"))
                .unwrap()
                .contains("recursos/img-");
        assert!(tem_hero, "Imagem do srcset deve ser baixada e referenciada");

        // Verificar se o arquivo físico existe (pode ser img-N.webp)
        let arquivos: Vec<_> = std::fs::read_dir(tmp.path().join("recursos"))
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        assert!(
            arquivos.iter().any(|f| f.ends_with(".webp")),
            "Arquivo webp do srcset deve existir"
        );
        let html_final = std::fs::read_to_string(tmp.path().join("index.html")).unwrap();
        assert!(
            !html_final.contains("/hero.webp 1x"),
            "srcset deve apontar para os arquivos locais: {html_final}"
        );
    }

    #[tokio::test]
    async fn teste_import_absolvido_removido_local_mantido() {
        let dados = montar_site_teste();
        let (baixador, _chamadas) = BaixadorFalso::novo(dados);
        let pedido = PedidoClone {
            url: "https://exemplo.test/".into(),
            declaracao: Some(Declaracao::SouDono),
            manter_marcas: false,
            max_recursos: 200,
        };
        let tmp = tempfile::tempdir().unwrap();
        clonar(&pedido, tmp.path(), &baixador).await.unwrap();

        let css_final = std::fs::read_to_string(tmp.path().join("recursos/css-1.css")).unwrap();

        // Absoluto removido
        assert!(
            !css_final.contains("fonts.googleapis.com/css2"),
            "@import absoluto deve ser removido"
        );

        // Local mantido
        assert!(
            css_final.contains("/local.css"),
            "@import relativo/local deve ser mantido"
        );
    }

    /// Clona `html` com estes recursos e devolve a pasta, o HTML final e o relatório.
    async fn rodar(
        html: &str,
        extras: &[(&str, &str, &str)],
    ) -> (tempfile::TempDir, String, Relatorio) {
        let mut dados: HashMap<String, (String, Vec<u8>)> = extras
            .iter()
            .map(|(u, t, c)| (u.to_string(), (t.to_string(), c.as_bytes().to_vec())))
            .collect();
        dados.insert(
            "https://exemplo.test/p/".into(),
            ("text/html".into(), html.as_bytes().to_vec()),
        );
        let (b, _) = BaixadorFalso::novo(dados);
        let pedido = PedidoClone {
            url: "https://exemplo.test/p/".into(),
            declaracao: Some(Declaracao::SouDono),
            manter_marcas: false,
            max_recursos: 200,
        };
        let tmp = tempfile::tempdir().unwrap();
        let rel = clonar(&pedido, tmp.path(), &b).await.unwrap();
        let html = std::fs::read_to_string(tmp.path().join("index.html")).unwrap();
        (tmp, html, rel)
    }

    #[tokio::test]
    async fn endereco_relativo_vira_local_e_o_que_faltou_vira_absoluto() {
        let (tmp, html, rel) = rodar(
            r#"<img src="img/a.png?v=2"><img src="../b.png"><img src="falta.png">
               <img src="data:image/gif;base64,AA" data-src="c"><div style="background:url(d.svg#x)"></div>
               <style>/* url(nao.png) */ p{background:url("e.png")}</style>"#,
            &[
                ("https://exemplo.test/p/img/a.png?v=2", "image/png", "a"),
                ("https://exemplo.test/b.png", "image/png", "b"),
                ("https://exemplo.test/p/c", "image/webp", "c"),
                (
                    "https://exemplo.test/p/d.svg",
                    "image/svg+xml",
                    "<svg onload='x()'><script>1</script><g/></svg>",
                ),
                ("https://exemplo.test/p/e.png", "image/png", "e"),
            ],
        )
        .await;
        for esperado in [
            "recursos/img-1.png",
            "recursos/img-2.png",
            "https://exemplo.test/p/falta.png",
            "recursos/img-4.webp",
            "recursos/img-5.svg#x",
            "url('recursos/img-6.png')",
        ] {
            assert!(html.contains(esperado), "{esperado}: {html}");
        }
        assert_eq!(rel.recursos_falhos, ["https://exemplo.test/p/falta.png"]);
        let svg = std::fs::read_to_string(tmp.path().join("recursos/img-5.svg")).unwrap();
        assert_eq!(svg, "<svg><g/></svg>");
    }

    #[tokio::test]
    async fn import_do_mesmo_site_e_seguido() {
        let (tmp, _, _) = rodar(
            r#"<link rel="stylesheet" href="a.css">"#,
            &[
                (
                    "https://exemplo.test/p/a.css",
                    "text/css",
                    "@import 'css/b.css' screen;p{color:red}",
                ),
                (
                    "https://exemplo.test/p/css/b.css",
                    "text/css",
                    "i{background:url(../x.png)}",
                ),
                ("https://exemplo.test/p/x.png", "image/png", "x"),
            ],
        )
        .await;
        let ler = |n: &str| std::fs::read_to_string(tmp.path().join("recursos").join(n)).unwrap();
        assert_eq!(ler("css-1.css"), "@import 'css-2.css' screen;p{color:red}");
        assert_eq!(ler("css-2.css"), "i{background:url('img-3.png')}");
    }

    #[tokio::test]
    async fn nada_executa_nem_envia() {
        let (_tmp, html, rel) = rodar(
            r#"<a href=" java&#10;script:x()">a</a><p onpointerdown="x()">p</p>
               <form action="/enviar"><button formaction="/b">b</button></form><a href="&#35;fim">c</a>"#,
            &[],
        )
        .await;
        assert!(
            !html.contains("script:") && !html.contains("onpointer"),
            "{html}"
        );
        assert!(
            !html.contains("enviar") && !html.contains("\"/b\""),
            "{html}"
        );
        assert!(html.contains("href=\"#fim\""), "{html}");
        assert_eq!(rel.scripts_removidos, 2);
    }

    #[tokio::test]
    async fn logo_e_palavra_inteira_e_fica_marcado() {
        let (_tmp, html, rel) = rodar(
            r#"<img src="catalogo.png"><picture><source srcset="l.webp"><img src="x.png" class="siteLogo"></picture>"#,
            &[],
        )
        .await;
        let logos: Vec<_> = rel.marcas.iter().filter(|m| m.tipo == "logo").collect();
        assert_eq!(logos.len(), 1, "{logos:?}");
        assert_eq!(logos[0].original, "x.png");
        assert!(html.contains("data-zylos-marca=\"logo\""), "{html}");
        assert!(
            !html.contains("l.webp") && !html.contains("width=\"160\""),
            "{html}"
        );
    }

    #[tokio::test]
    async fn manter_marcas_e_so_para_o_dono() {
        let (b, chamadas) = BaixadorFalso::novo(HashMap::new());
        let pedido = PedidoClone {
            url: "https://exemplo.test/".into(),
            declaracao: Some(Declaracao::TenhoPermissao),
            manter_marcas: true,
            max_recursos: 200,
        };
        let tmp = tempfile::tempdir().unwrap();
        assert!(matches!(
            clonar(&pedido, tmp.path(), &b).await,
            Err(ErroClone::PrecisaDeclaracao(_))
        ));
        assert_eq!(chamadas.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn pagina_antiga_em_latin1() {
        let corpo = b"<meta charset=iso-8859-1><p>a\xe7\xe3o</p>";
        assert!(decodificar("text/html", corpo).contains("ação"));
    }

    #[test]
    fn extensao_vem_do_tipo_e_depois_do_endereco() {
        let ext = |u: &str, t: &str| extrair_extensao(&Url::parse(u).unwrap(), t);
        assert_eq!(
            ext("https://a.test/logo.php", "image/svg+xml; charset=utf-8"),
            "svg"
        );
        assert_eq!(ext("https://a.test/img/logo", "image/png"), "png");
        assert_eq!(
            ext("https://a.test/f.WOFF2?v=1", "application/octet-stream"),
            "woff2"
        );
        assert_eq!(ext("https://a.test/v1.2/logo", ""), "bin");
    }

    #[test]
    fn srcset_com_virgula_no_endereco() {
        assert_eq!(
            candidatos_srcset("data:image/png,A 1x, b.png 2x,c.png"),
            [
                ("data:image/png,A".to_string(), "1x".to_string()),
                ("b.png".into(), "2x".into()),
                ("c.png".into(), String::new())
            ]
        );
    }
}
