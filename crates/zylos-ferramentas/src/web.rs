//! `web.ler` e `web.buscar`.
//!
//! `web.ler` baixa uma página e devolve Markdown limpo (conteúdo principal via Readability,
//! links numerados no fim). Só http/https; bloqueia endereços privados, de loopback e de
//! metadados de nuvem (proteção contra SSRF), inclusive depois de cada redirecionamento, e
//! fixa o IP resolvido na conexão (sem troca de DNS no meio). Respeita `robots.txt`.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use reqwest::header::{self, HeaderMap, HeaderName, HeaderValue};
use serde_json::{json, Value};
use url::Url;
use zylos_search_mcp::engine::{SearchEngine, SearchEngineConfig};
use zylos_search_mcp::SearchProvider;
pub use zylos_search_mcp::SearchResult;

use zylos_pensar::governo::{self, Desfecho, Governo};

use crate::documento_web;
use crate::furtivo::{self, Uso};
use crate::renderizar::{desafio_anti_robo, precisa_js, Renderizador, ERRO_DESAFIO};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Opções de rede de `web.ler`.
#[derive(Debug, Clone)]
pub struct OpcoesWeb {
    /// Libera endereços privados e de loopback (só para testes ou rede interna confiável).
    pub permitir_privados: bool,
    pub respeitar_robots: bool,
    pub max_bytes: usize,
    pub max_redirecionamentos: u8,
    pub tempo_limite: Duration,
    pub agente_usuario: String,
    /// Pasta com a lista de domínios do modo furtivo (F69.3). `None` = nunca usa.
    pub casa_furtivo: Option<PathBuf>,
    /// Porta local que o teste faz passar por site público.
    #[cfg(test)]
    pub(crate) porta_publica: Option<u16>,
}

impl Default for OpcoesWeb {
    fn default() -> Self {
        OpcoesWeb {
            permitir_privados: false,
            respeitar_robots: true,
            max_bytes: 5 * 1024 * 1024,
            max_redirecionamentos: 5,
            tempo_limite: Duration::from_secs(20),
            agente_usuario: concat!(
                "zylos/",
                env!("CARGO_PKG_VERSION"),
                " (+https://github.com/vmcosta01/zylos-next)"
            )
            .to_string(),
            casa_furtivo: None,
            #[cfg(test)]
            porta_publica: None,
        }
    }
}

impl OpcoesWeb {
    /// `ZYLOS_WEB_PERMITIR_PRIVADOS=1` libera a rede interna.
    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Self {
        OpcoesWeb {
            permitir_privados: ambiente("ZYLOS_WEB_PERMITIR_PRIVADOS").as_deref() == Some("1"),
            casa_furtivo: Some(zylos_pensar::casa_zylos(ambiente)),
            ..Default::default()
        }
    }
}

/// Endereço que não deve ser alcançado a partir de conteúdo vindo do modelo.
/// A lista é uma só: a do proxy de saída.
pub fn endereco_proibido(ip: IpAddr) -> bool {
    zylos_egress::proxy_saida::ip_interno(ip)
}

/// Uma resposta HTTP já baixada.
#[derive(Debug, Clone)]
pub struct Pagina {
    pub url: Url,
    pub status: u16,
    pub tipo: String,
    pub corpo: Vec<u8>,
    /// `ETag` e `Last-Modified` da resposta, para a próxima busca condicional.
    pub etag: Option<String>,
    pub modificado: Option<String>,
}

fn falhou(m: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::falhou(m)
}

pub(crate) async fn resolver_seguro(
    url: &Url,
    op: &OpcoesWeb,
) -> Result<SocketAddr, ErroFerramenta> {
    let host = url
        .host_str()
        .ok_or_else(|| ErroFerramenta::ArgumentosInvalidos("URL sem host".into()))?;
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let porta = url.port_or_known_default().unwrap_or(80);
    let enderecos: Vec<SocketAddr> = tokio::net::lookup_host((host, porta))
        .await
        .map_err(|e| falhou(format!("não resolvi {host}: {e}")))?
        .collect();
    let primeiro = *enderecos
        .first()
        .ok_or_else(|| falhou(format!("{host} não tem endereço")))?;
    #[cfg(test)]
    if op.porta_publica == Some(porta) {
        return Ok(primeiro);
    }
    if !op.permitir_privados && enderecos.iter().any(|a| endereco_proibido(a.ip())) {
        return Err(ErroFerramenta::Negada(format!(
            "{host} aponta para um endereço interno ({}); bloqueado para evitar SSRF",
            primeiro.ip()
        )));
    }
    Ok(primeiro)
}

/// GET com proteção contra SSRF, limite de tamanho e redirecionamentos verificados um a um.
pub async fn baixar(url: &str, op: &OpcoesWeb, max_bytes: usize) -> Result<Pagina, ErroFerramenta> {
    baixar_condicional(url, op, max_bytes, None, None).await
}

/// Como [`baixar`], mas com `If-None-Match` / `If-Modified-Since`: se nada mudou, volta
/// status 304 e corpo vazio.
pub async fn baixar_condicional(
    url: &str,
    op: &OpcoesWeb,
    max_bytes: usize,
    etag: Option<&str>,
    modificado: Option<&str>,
) -> Result<Pagina, ErroFerramenta> {
    baixar_com_cookies(url, op, max_bytes, etag, modificado, &[]).await
}

/// Como [`baixar_condicional`], mandando os `cookies` que valem para cada URL do caminho
/// (inclusive depois de um redirecionamento; cookie sem domínio só vai ao host pedido).
pub async fn baixar_com_cookies(
    url: &str,
    op: &OpcoesWeb,
    max_bytes: usize,
    etag: Option<&str>,
    modificado: Option<&str>,
    cookies: &[crate::roteiro::CookieSimples],
) -> Result<Pagina, ErroFerramenta> {
    baixar_com(url, op, max_bytes, None, etag, modificado, cookies).await
}

/// Como [`baixar_com_cookies`], aceitando PDF e DOCX até o limite maior deles.
pub async fn baixar_para_ler(
    url: &str,
    op: &OpcoesWeb,
    etag: Option<&str>,
    modificado: Option<&str>,
    cookies: &[crate::roteiro::CookieSimples],
) -> Result<Pagina, ErroFerramenta> {
    let documento = Some(documento_web::MAX_BYTES);
    baixar_com(url, op, op.max_bytes, documento, etag, modificado, cookies).await
}

/// `max_documento`: o limite quando a resposta parece PDF ou DOCX (senão vale `max_bytes`).
async fn baixar_com(
    url: &str,
    op: &OpcoesWeb,
    max_bytes: usize,
    max_documento: Option<usize>,
    etag: Option<&str>,
    modificado: Option<&str>,
    cookies: &[crate::roteiro::CookieSimples],
) -> Result<Pagina, ErroFerramenta> {
    let mut atual = Url::parse(url)
        .map_err(|e| ErroFerramenta::ArgumentosInvalidos(format!("URL inválida: {e}")))?;
    let host_pedido = atual.host_str().unwrap_or_default().to_string();
    for _ in 0..=op.max_redirecionamentos {
        if !matches!(atual.scheme(), "http" | "https") {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "esquema {} não é permitido; use http ou https",
                atual.scheme()
            )));
        }
        if !atual.username().is_empty() || atual.password().is_some() {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "URL com usuário e senha não é permitida".into(),
            ));
        }
        let addr = resolver_seguro(&atual, op).await?;
        let host = atual.host_str().unwrap_or_default().to_string();
        // Com login (cookies), nunca: o modo furtivo é só para página pública.
        let furtivo = if cookies.is_empty() {
            Uso::para(op.casa_furtivo.as_deref(), &atual).map_err(falhou)?
        } else {
            None
        };
        let mut cabecalhos = HeaderMap::new();
        if furtivo.is_some() {
            for (nome, valor) in furtivo::cabecalhos(furtivo::VERSAO_PADRAO) {
                if let Ok(v) = HeaderValue::from_str(&valor) {
                    cabecalhos.insert(HeaderName::from_static(nome), v);
                }
            }
        } else {
            cabecalhos.insert(
                header::ACCEPT,
                HeaderValue::from_static(
                    "text/html,application/xhtml+xml,text/plain;q=0.9,*/*;q=0.5",
                ),
            );
            if let Ok(v) = HeaderValue::from_str(&op.agente_usuario) {
                cabecalhos.insert(header::USER_AGENT, v);
            }
        }
        for (nome, valor) in [
            (header::IF_NONE_MATCH, etag),
            (header::IF_MODIFIED_SINCE, modificado),
            (
                header::COOKIE,
                crate::roteiro::cabecalho_cookie(cookies, &atual, &host_pedido).as_deref(),
            ),
        ] {
            if let Some(v) = valor.and_then(|v| HeaderValue::from_str(v).ok()) {
                cabecalhos.insert(nome, v);
            }
        }
        // F54.3: a URL pode levar texto da pessoa (busca, parâmetros): recibo antes de sair.
        zylos_egress::recibo::registrar(
            &zylos_egress::recibo::Destino::de_url(
                zylos_egress::recibo::TipoDestino::Web,
                atual.as_str(),
            ),
            atual.as_str().as_bytes(),
            zylos_egress::recibo::Consentimento::Configuracao {
                chave: "ferramenta:web".into(),
            },
        )
        .map_err(|b| falhou(format!("saída bloqueada antes do envio: {b:?}")))?;
        // Documento grande demora mais; `read_timeout` ainda corta servidor parado.
        let montar = || {
            reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .resolve(&host, addr)
                .timeout(op.tempo_limite * if max_documento.is_some() { 3 } else { 1 })
                .read_timeout(op.tempo_limite)
                .default_headers(cabecalhos.clone())
        };
        let mut r = enviar(&atual, montar, furtivo.as_ref()).await?;
        let status = r.status();
        if status.is_redirection() && status != reqwest::StatusCode::NOT_MODIFIED {
            let destino = r
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|v| v.to_str().ok())
                .ok_or_else(|| falhou("redirecionamento sem Location"))?;
            atual = atual
                .join(destino)
                .map_err(|e| falhou(format!("redirecionamento inválido: {e}")))?;
            continue;
        }
        let tipo = r
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_ascii_lowercase();
        let max_bytes = match max_documento {
            Some(m) if documento_web::parece_documento(&tipo, &atual) => m,
            _ => max_bytes,
        };
        if r.content_length().is_some_and(|n| n as usize > max_bytes) {
            return Err(falhou(format!(
                "a página passa do limite de {max_bytes} bytes"
            )));
        }
        let cabecalho = |n: reqwest::header::HeaderName| {
            r.headers()
                .get(n)
                .and_then(|v| v.to_str().ok())
                .map(str::to_string)
        };
        let etag = cabecalho(reqwest::header::ETAG);
        let modificado = cabecalho(reqwest::header::LAST_MODIFIED);
        let mut corpo = Vec::new();
        while let Some(pedaco) = r
            .chunk()
            .await
            .map_err(|e| ErroFerramenta::passageiro(e.to_string()))?
        {
            if corpo.len() + pedaco.len() > max_bytes {
                return Err(falhou(format!(
                    "a página passa do limite de {max_bytes} bytes"
                )));
            }
            corpo.extend_from_slice(&pedaco);
        }
        return Ok(Pagina {
            url: atual,
            status: status.as_u16(),
            tipo,
            corpo,
            etag,
            modificado,
        });
    }
    Err(falhou(format!(
        "mais de {} redirecionamentos",
        op.max_redirecionamentos
    )))
}

/// Tentativas quando o que falha é o proxy.
const TENTATIVAS_PROXY: usize = 3;

/// Manda o GET; com proxies, passa ao próximo quando o defeito é do proxy.
async fn enviar(
    url: &Url,
    montar: impl Fn() -> reqwest::ClientBuilder,
    furtivo: Option<&Uso>,
) -> Result<reqwest::Response, ErroFerramenta> {
    if let Some(uso) = furtivo {
        uso.registrar(url, "http");
    }
    let mut tentativa = 1;
    loop {
        let proxy = furtivo.and_then(Uso::escolher_proxy);
        let mut cliente = montar();
        if let Some(p) = &proxy {
            let mut fora =
                reqwest::Proxy::all(format!("http://{}", p.endereco)).map_err(sem_url)?;
            if let Some(usuario) = &p.usuario {
                fora = fora.basic_auth(usuario, p.senha.as_deref().unwrap_or_default());
            }
            cliente = cliente.proxy(fora);
        }
        let r = cliente
            .build()
            .map_err(sem_url)?
            .get(url.clone())
            .send()
            .await;
        let Some((uso, p)) = furtivo.zip(proxy) else {
            return r.map_err(|e| {
                // Conectou e o site fechou sem responder: há os que fazem isso com robô.
                let dica = if e.is_request() && !e.is_connect() && !e.is_timeout() {
                    furtivo::dica(url)
                } else {
                    String::new()
                };
                ErroFerramenta::passageiro(format!(
                    "falha ao baixar {url}: {}{dica}",
                    e.without_url()
                ))
            });
        };
        let defeito = match &r {
            Ok(r) => r.status() == reqwest::StatusCode::PROXY_AUTHENTICATION_REQUIRED,
            Err(e) => e.is_connect(),
        };
        uso.rodizio
            .anotar(&p.nome, !defeito, std::time::Instant::now());
        if defeito && tentativa < TENTATIVAS_PROXY {
            tentativa += 1;
            continue;
        }
        if defeito {
            return Err(ErroFerramenta::passageiro(format!(
                "nenhum proxy abriu {url} (o último foi {})",
                p.nome
            )));
        }
        return r.map_err(|e| {
            ErroFerramenta::passageiro(format!("falha ao baixar {url}: {}", e.without_url()))
        });
    }
}

/// O endereço do proxy não vai para a mensagem.
fn sem_url(e: reqwest::Error) -> ErroFerramenta {
    falhou(e.without_url().to_string())
}

/// Por quanto tempo as regras de um site valem sem baixar de novo (a RFC 9309 aceita até 24 h).
const VALIDADE_ROBOTS: Duration = Duration::from_secs(3600);
const MAX_ROBOTS: usize = 200;

/// O `robots.txt` de cada site já lido; `None` quando o site não tem um.
type Robots = HashMap<String, (Instant, Option<Arc<Vec<u8>>>)>;
static ROBOTS: LazyLock<Mutex<Robots>> = LazyLock::new(Mutex::default);

fn robots_guardados() -> std::sync::MutexGuard<'static, Robots> {
    ROBOTS.lock().unwrap_or_else(|e| e.into_inner())
}

// peça solta: usada pelo exemplo `medir_aprender` do zylos-rastreador, entre uma medida e outra
/// Faz a próxima leitura baixar os `robots.txt` de novo.
pub fn esquecer_robots() {
    robots_guardados().clear();
}

pub async fn robots_permite(url: &Url, op: &OpcoesWeb) -> bool {
    let Ok(robots) = url.join("/robots.txt") else {
        return true;
    };
    let guardado = robots_guardados()
        .get(robots.as_str())
        .filter(|(quando, _)| quando.elapsed() < VALIDADE_ROBOTS)
        .map(|(_, regras)| regras.clone());
    let regras = match guardado {
        Some(r) => r,
        None => {
            // Falha passageira não vira regra: a próxima leitura tenta de novo.
            let Ok(p) = baixar(robots.as_str(), op, 512 * 1024).await else {
                return true;
            };
            let regras = (p.status == 200).then(|| Arc::new(p.corpo));
            if p.status < 500 && p.status != 429 {
                let mut todos = robots_guardados();
                if todos.len() >= MAX_ROBOTS {
                    todos.clear();
                }
                todos.insert(robots.to_string(), (Instant::now(), regras.clone()));
            }
            regras
        }
    };
    let Some(regras) = regras else {
        return true;
    };
    texting_robots::Robot::new(&op.agente_usuario, &regras)
        .map_or(true, |r| r.allowed(url.as_str()))
}

/// HTML → (título, Markdown do conteúdo principal com links numerados).
pub fn html_para_markdown(html: &str, url: &str) -> (String, String) {
    let (titulo, conteudo) =
        conteudo_principal(html, url).unwrap_or_else(|| (String::new(), html.to_string()));
    let md = htmd::HtmlToMarkdown::builder()
        .skip_tags(vec!["script", "style", "noscript", "iframe", "svg", "form"])
        .build()
        .convert(ficha_sem_cabecalho(&conteudo))
        .unwrap_or_default();
    (titulo.trim().to_string(), numerar_links(&md))
}

/// (título, HTML) da parte principal da página; `None` quando não dá para separar.
fn conteudo_principal(html: &str, url: &str) -> Option<(String, String)> {
    // A página vem de fora: um `unwrap` da biblioteca perde só a separação, não a execução.
    std::panic::catch_unwind(|| {
        let mut r = dom_smoothie::Readability::new(html, Some(url), None).ok()?;
        // Página de quadros (`frameset`) não tem `body`, e a biblioteca conta com ele (defeito 237).
        if !r.doc.select_single("body").exists() {
            return None;
        }
        let a = r.parse().ok()?;
        (!a.text_content.trim().is_empty()).then(|| (a.title, a.content.to_string()))
    })
    .ok()
    .flatten()
}

/// Numa tabela de ficha (`<tr><th>Código</th><td>X1</td></tr>`), o conversor toma a primeira
/// linha por cabeçalho e joga fora as células `td` dela: a linha que mistura as duas vira só `td`.
fn ficha_sem_cabecalho(html: &str) -> String {
    use std::sync::LazyLock;
    static LINHA: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"(?is)<tr\b.*?</tr>").expect("regex fixa"));
    static TITULO: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"(?i)<(/?)th\b").expect("regex fixa"));
    static CELULA: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"(?i)<td\b").expect("regex fixa"));
    LINHA
        .replace_all(html, |c: &regex::Captures| {
            if CELULA.is_match(&c[0]) {
                TITULO.replace_all(&c[0], "<${1}td").into_owned()
            } else {
                c[0].to_string()
            }
        })
        .into_owned()
}

/// `[texto](url)` vira `texto [n]`, com a lista de links no fim.
fn numerar_links(md: &str) -> String {
    let re = regex::Regex::new(r"!?\[([^\]]*)\]\((https?://[^)\s]+)(?:\s+\x22[^\x22]*\x22)?\)")
        .expect("regex fixa");
    let mut links: Vec<String> = Vec::new();
    let corpo = re.replace_all(md, |c: &regex::Captures| {
        if c[0].starts_with('!') {
            return String::new();
        }
        let url = c[2].to_string();
        let n = match links.iter().position(|l| *l == url) {
            Some(i) => i + 1,
            None => {
                links.push(url);
                links.len()
            }
        };
        format!("{} [{n}]", &c[1])
    });
    let mut s = corpo.trim().to_string();
    // Linhas em branco repetidas.
    while s.contains("\n\n\n") {
        s = s.replace("\n\n\n", "\n\n");
    }
    if !links.is_empty() {
        s.push_str("\n\nLinks:\n");
        for (i, l) in links.iter().enumerate() {
            s.push_str(&format!("[{}] {l}\n", i + 1));
        }
    }
    s
}

/// Quanto o navegador pode levar para desenhar uma página do `web.ler`.
const TEMPO_NAVEGADOR: Duration = Duration::from_secs(90);

/// O último pedaço do caminho (`edital.pdf`), ou o host.
pub fn nome_do_arquivo(url: &Url) -> String {
    url.path_segments()
        .and_then(|mut s| s.next_back())
        .filter(|s| !s.is_empty())
        .or(url.host_str())
        .unwrap_or_default()
        .to_string()
}

/// `web.ler`.
pub struct Ler {
    perfil: Perfil,
    op: OpcoesWeb,
    /// Leituras iguais ao mesmo tempo baixam a página uma vez só (F62.7).
    /// O resultado vai num `Arc` para quem espera não copiar a página inteira.
    em_voo: crate::em_voo::EmVoo<String, std::sync::Arc<Result<Pagina, ErroFerramenta>>>,
    /// O navegador, para a página que só se monta com JavaScript (F69.1).
    renderizador: Option<Arc<dyn Renderizador>>,
}

impl Ler {
    pub fn novo(op: OpcoesWeb) -> Self {
        Ler {
            perfil: Perfil::novo(
                "web.ler",
                "Baixa uma página da web e devolve o conteúdo principal em Markdown, com os \
                 links numerados no fim. Abre sozinha o navegador quando a página depende de \
                 JavaScript e lê PDF (com texto) e DOCX. Use para ler uma URL que você já tem.",
                json!({
                    "type": "object",
                    "properties": {
                        "url": {"type": "string", "format": "uri"},
                        "pagina_inicial": {
                            "type": "integer", "minimum": 1,
                            "description": "Só para PDF longo: a página de onde continuar a leitura."
                        }
                    },
                    "required": ["url"],
                    "additionalProperties": false
                }),
                Efeito::Rede,
            )
            .com_tempo_limite(op.tempo_limite * 3 + TEMPO_NAVEGADOR),
            op,
            em_voo: Default::default(),
            renderizador: None,
        }
    }

    pub fn com_renderizador(mut self, r: Option<Arc<dyn Renderizador>>) -> Self {
        self.renderizador = r;
        self
    }

    /// O HTML desenhado pelo navegador, com o Markdown dele.
    async fn pelo_navegador(&self, url: &Url) -> Result<(String, String), String> {
        let r = self
            .renderizador
            .as_ref()
            .ok_or("sem navegador nesta instalação")?;
        let html = tokio::time::timeout(TEMPO_NAVEGADOR, r.renderizar(url.as_str()))
            .await
            .map_err(|_| "o navegador demorou demais".to_string())??;
        if desafio_anti_robo(200, &html) {
            return Err(ERRO_DESAFIO.to_string());
        }
        Ok(html_para_markdown(&html, url.as_str()))
    }

    /// PDF ou DOCX já baixado.
    async fn documento(
        &self,
        p: &Pagina,
        formato: documento_web::Formato,
        pagina_inicial: usize,
    ) -> Result<Saida, ErroFerramenta> {
        let d = documento_web::ler(p.corpo.clone(), formato, pagina_inicial)
            .await
            .map_err(falhou)?;
        let titulo = if d.titulo.is_empty() {
            nome_do_arquivo(&p.url)
        } else {
            d.titulo.clone()
        };
        let mut texto = format!("# {titulo}\n\nFonte: {} ({})\n", p.url, formato.nome());
        for a in &d.avisos {
            texto.push_str(&format!("Aviso: {a}\n"));
        }
        texto.push_str(&format!("\n{}", d.texto));
        Ok(Saida::texto(texto).com_dados(json!({
            "url": p.url.as_str(),
            "titulo": titulo,
            "tipo": p.tipo,
            "bytes": p.corpo.len(),
            "caminho": "http",
            "formato": formato.nome(),
            "paginas": d.paginas,
            "primeira": d.primeira,
            "ultima": d.ultima,
            "avisos": d.avisos,
            "procedencia": crate::procedencia::Procedencia::Local,
        })))
    }
}

#[async_trait]
impl Ferramenta for Ler {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        let url = a["url"].as_str().unwrap_or_default();
        let alvo = Url::parse(url)
            .map_err(|e| ErroFerramenta::ArgumentosInvalidos(format!("URL inválida: {e}")))?;
        if self.op.respeitar_robots && !robots_permite(&alvo, &self.op).await {
            return Err(ErroFerramenta::Negada(format!(
                "o robots.txt de {} não permite ler esta página",
                alvo.host_str().unwrap_or("")
            )));
        }
        let baixada = self
            .em_voo
            .obter(url.to_string(), || async {
                std::sync::Arc::new(baixar_para_ler(url, &self.op, None, None, &[]).await)
            })
            .await;
        let p = baixada.as_ref().as_ref().map_err(Clone::clone)?;
        let desafio = desafio_anti_robo(p.status, &String::from_utf8_lossy(&p.corpo));
        if desafio
            && Uso::para(self.op.casa_furtivo.as_deref(), &p.url)
                .map_err(falhou)?
                .is_none()
        {
            return Err(falhou(format!("{ERRO_DESAFIO}{}", furtivo::dica(&p.url))));
        }
        if p.status >= 400 && !desafio {
            let desligado =
                Uso::para(self.op.casa_furtivo.as_deref(), &p.url).is_ok_and(|uso| uso.is_none());
            let dica = if p.status == 403 && desligado {
                furtivo::dica(&p.url)
            } else {
                String::new()
            };
            return Err(ErroFerramenta::Falhou {
                mensagem: format!("a página respondeu HTTP {}{dica}", p.status),
                repetivel: p.status == 429 || p.status >= 500,
            });
        }
        if let Some(formato) = documento_web::formato(&p.corpo) {
            let inicial = a["pagina_inicial"].as_u64().unwrap_or(1) as usize;
            return self.documento(p, formato, inicial).await;
        }
        let texto = String::from_utf8_lossy(&p.corpo).to_string();
        let eh_html = p.tipo.contains("html") || p.tipo.is_empty();
        let (mut titulo, mut md) = if eh_html {
            html_para_markdown(&texto, p.url.as_str())
        } else if p.tipo.starts_with("text/")
            || p.tipo.contains("json")
            || p.tipo.contains("xml")
            || p.tipo.contains("markdown")
        {
            (String::new(), texto.clone())
        } else {
            return Err(falhou(format!(
                "tipo {} não é lido (leio HTML, texto, JSON, XML, PDF e DOCX)",
                p.tipo
            )));
        };
        let mut procedencia = crate::procedencia::Procedencia::Local;
        let mut caminho = "http";
        let mut aviso = String::new();
        if desafio {
            (titulo, md) = self.pelo_navegador(&p.url).await.map_err(falhou)?;
            caminho = "navegador furtivo";
            procedencia = crate::procedencia::Procedencia::NavegadorLocal;
            aviso = "Lida pelo navegador em modo furtivo (domínio ligado pela pessoa).\n".into();
        } else if eh_html && precisa_js(&texto, md.split_whitespace().count()) {
            match self.pelo_navegador(&p.url).await {
                // O navegador só ganha se trouxe mais texto.
                Ok((t, m)) if m.split_whitespace().count() >= md.split_whitespace().count() => {
                    (titulo, md) = (t, m);
                    caminho = "navegador";
                    procedencia = crate::procedencia::Procedencia::NavegadorLocal;
                    aviso = "Lida pelo navegador (a página depende de JavaScript).\n".into();
                }
                Ok(_) => {}
                Err(e) if md.trim().is_empty() => {
                    return Err(falhou(format!(
                        "a página depende de JavaScript e o navegador não a abriu: {e}"
                    )));
                }
                Err(e) => {
                    aviso = format!(
                        "Aviso: a página parece depender de JavaScript e o navegador não a abriu \
                         ({e}); o texto pode estar incompleto.\n"
                    );
                    procedencia = crate::procedencia::Procedencia::PlanoB;
                }
            }
        }
        if md.trim().is_empty() {
            return Err(falhou("a página veio sem texto"));
        }
        let prova = procedencia.marca();
        let cabecalho = if titulo.is_empty() {
            format!("Fonte: {}{prova}\n{aviso}\n", p.url)
        } else {
            format!("# {titulo}\n\nFonte: {}{prova}\n{aviso}\n", p.url)
        };
        Ok(Saida::texto(format!("{cabecalho}{md}")).com_dados(json!({
            "url": p.url.as_str(),
            "titulo": titulo,
            "tipo": p.tipo,
            "bytes": p.corpo.len(),
            "caminho": caminho,
            "procedencia": procedencia,
        })))
    }
}

/// Fonte de busca com castigo (75.4): 3 falhas passageiras seguidas tiram a fonte por um
/// tempo. Fora, ela responde erro na hora, sem rede, se alguma irmã ainda está dentro; com
/// todas fora, tenta assim mesmo.
struct ComCastigo {
    fonte: Arc<dyn SearchProvider>,
    irmas: Vec<String>,
}

fn nome_no_governo(fonte: &str) -> String {
    format!("busca:{fonte}")
}

fn de_castigo(fonte: &str) -> bool {
    Governo::global()
        .fora_ate(&nome_no_governo(fonte), std::time::Instant::now())
        .is_some()
}

#[async_trait]
impl SearchProvider for ComCastigo {
    fn name(&self) -> &str {
        self.fonte.name()
    }

    async fn search(
        &self,
        consulta: &str,
        max_resultados: usize,
    ) -> zylos_search_mcp::error::Result<Vec<zylos_search_mcp::SearchResult>> {
        use zylos_search_mcp::error::SearchError;
        let fonte = self.fonte.name();
        if de_castigo(fonte) && self.irmas.iter().any(|irma| !de_castigo(irma)) {
            return Err(SearchError::ProviderFailed(
                fonte.to_string(),
                "de castigo depois de falhas seguidas".to_string(),
            ));
        }
        let mut anotacao = Anotacao {
            nome: nome_no_governo(fonte),
            desfecho: Desfecho::Transitoria,
        };
        let r = self.fonte.search(consulta, max_resultados).await;
        anotacao.desfecho = match &r {
            Ok(_) => Desfecho::Certo,
            Err(SearchError::InvalidQuery(_)) => Desfecho::Outro,
            Err(_) => Desfecho::Transitoria,
        };
        r
    }
}

/// Anota o desfecho no `Drop`: o motor corta a fonte lenta largando a futura, e isso também
/// é uma falha passageira.
struct Anotacao {
    nome: String,
    desfecho: Desfecho,
}

impl Drop for Anotacao {
    fn drop(&mut self) {
        Governo::global().anotar(
            &self.nome,
            self.desfecho,
            std::time::Instant::now(),
            governo::sorteio(),
        );
    }
}

/// `web.buscar`.
pub struct Buscar {
    perfil: Perfil,
    motor: Arc<SearchEngine>,
    nomes: Vec<String>,
}

impl Buscar {
    pub fn com_provedores(provedores: Vec<Arc<dyn SearchProvider>>) -> Self {
        let nomes: Vec<String> = provedores.iter().map(|p| p.name().to_string()).collect();
        let mut motor = SearchEngine::new(SearchEngineConfig {
            provider_timeout_ms: 12_000,
            global_timeout_ms: 20_000,
            max_results: 10,
            ..Default::default()
        });
        for fonte in provedores {
            let irmas: Vec<String> = nomes
                .iter()
                .filter(|n| *n != fonte.name())
                .cloned()
                .collect();
            motor.add_provider(Arc::new(ComCastigo { fonte, irmas }));
        }
        Buscar {
            perfil: Perfil::novo(
                "web.buscar",
                "Busca na web e devolve título, URL e trecho de cada resultado. Depois use \
                 web.ler nas URLs mais promissoras e cite as fontes.",
                json!({
                    "type": "object",
                    "properties": {
                        "consulta": {"type": "string", "minLength": 1, "maxLength": 400},
                        "max_resultados": {"type": "integer", "minimum": 1, "maximum": 10}
                    },
                    "required": ["consulta"],
                    "additionalProperties": false
                }),
                Efeito::Rede,
            )
            .com_tempo_limite(Duration::from_secs(25)),
            motor: Arc::new(motor),
            nomes,
        }
    }

    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Self {
        Self::com_provedores(zylos_search_mcp::reais::provedores_do_ambiente(ambiente))
    }

    pub fn provedores(&self) -> &[String] {
        &self.nomes
    }
}

#[async_trait]
impl Ferramenta for Buscar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        let consulta = a["consulta"].as_str().unwrap_or_default();
        let max = a.get("max_resultados").and_then(Value::as_u64).unwrap_or(5) as usize;
        let r = self.motor.search(consulta).await.map_err(|e| {
            ErroFerramenta::passageiro(format!(
                "a busca falhou em todos os provedores ({}): {e}",
                self.nomes.join(", ")
            ))
        })?;
        let itens: Vec<_> = r.results.into_iter().take(max).collect();
        if itens.is_empty() {
            return Ok(Saida::texto("nenhum resultado"));
        }
        Ok(Saida::texto(texto_dos_resultados(&itens)).com_dados(json!({ "resultados": itens })))
    }
}

/// A lista de resultados como o modelo lê.
pub fn texto_dos_resultados(itens: &[zylos_search_mcp::SearchResult]) -> String {
    itens
        .iter()
        .enumerate()
        .map(|(i, x)| format!("{}. {}\n   {}\n   {}", i + 1, x.title, x.url, x.snippet))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Os resultados que `web.buscar` deixou em `dados` (o mesmo tipo que ela grava).
pub fn resultados_da_busca(s: &Saida) -> Vec<zylos_search_mcp::SearchResult> {
    s.dados
        .as_ref()
        .and_then(|d| serde_json::from_value(d["resultados"].clone()).ok())
        .unwrap_or_default()
}

/// `web.ler` e `web.buscar` configurados pelo ambiente.
pub fn todas_do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Vec<Arc<dyn Ferramenta>> {
    let op = OpcoesWeb::do_ambiente(ambiente);
    vec![
        Arc::new(
            Ler::novo(op.clone()).com_renderizador(crate::renderizar::do_ambiente(ambiente, &op)),
        ),
        Arc::new(Buscar::do_ambiente(ambiente)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::response::{Html, IntoResponse, Redirect};
    use axum::routing::get;
    use axum::Router;

    async fn subir(app: Router) -> String {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = format!("http://{}", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        end
    }

    /// Pelo nome, porque o modo furtivo vale por domínio; escuta no mesmo endereço que o nome dá.
    async fn subir_localhost(app: Router) -> String {
        let l = tokio::net::TcpListener::bind("localhost:0").await.unwrap();
        let porta = l.local_addr().unwrap().port();
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        format!("http://localhost:{porta}")
    }

    const ARTIGO: &str = r#"<html><head><title>Notícia</title></head><body>
        <nav><a href="/menu">Menu</a> | propaganda propaganda</nav>
        <div class="ad">COMPRE AGORA</div>
        <article><h1>Tokio 2.0 lançado</h1>
        <p>O runtime assíncrono Tokio chegou à versão 2.0 com muitas melhorias de desempenho e
        uma API mais simples. Veja as <a href="https://tokio.rs/blog">notas de lançamento</a>
        para os detalhes completos sobre a migração.</p>
        <p>A equipe agradece aos contribuidores que tornaram este lançamento possível, e
        recomenda que todos os projetos atualizem com cuidado, lendo o guia de migração.</p>
        <p>Mais informações estão disponíveis na <a href="https://docs.rs/tokio">documentação</a>.</p>
        </article><footer>rodapé</footer></body></html>"#;

    /// 145: a ficha do produto perdia a primeira linha, e o código saía nulo na extração.
    #[test]
    fn pagina_de_quadros_sem_body_nao_derruba() {
        let ler = |h: &str| html_para_markdown(h, "https://antigo.example/");
        // A entrada que o fuzz achou (defeito 237) e páginas de quadros comuns.
        ler("<htm;</script><frameset/p></body>crmptml>");
        ler("<html><frameset></frameset></html>");
        let (titulo, md) = ler(
            r#"<html><head><title>Loja</title></head><frameset cols="20%,80%">
            <frame src="menu.html"><frame src="centro.html"></frameset></html>"#,
        );
        assert_eq!(titulo, "");
        assert!(md.contains("Loja"), "volta ao HTML bruto: {md}");
    }

    #[test]
    fn tabela_de_ficha_mantem_todas_as_celulas() {
        let html = "<html><body><main><h1>Caneca</h1><table>\
            <tr><th>Código</th><td>CNC-881</td></tr>\
            <tr><th>Preço</th><td>30 reais</td></tr></table>\
            <table><tr><th>Cor</th><th>Estoque</th></tr><tr><td>azul</td><td>7</td></tr></table>\
            </main></body></html>";
        let (_, md) = html_para_markdown(html, "https://loja.example/p/1");
        for t in ["Código", "CNC-881", "Preço", "30 reais", "| Cor", "azul"] {
            assert!(md.contains(t), "{t}: {md}");
        }
    }

    fn liberado() -> OpcoesWeb {
        OpcoesWeb {
            permitir_privados: true,
            ..Default::default()
        }
    }

    async fn ler(op: OpcoesWeb, url: &str) -> Result<String, ErroFerramenta> {
        let s = Ler::novo(op)
            .executar(json!({ "url": url }), &Contexto::default())
            .await?;
        Ok(match &s.partes[0] {
            crate::Parte::Texto { texto } => texto.clone(),
            _ => unreachable!(),
        })
    }

    /// Fonte que sempre falha e conta as chamadas.
    struct Fora(&'static str, std::sync::atomic::AtomicUsize);

    #[async_trait]
    impl SearchProvider for Fora {
        fn name(&self) -> &str {
            self.0
        }
        async fn search(
            &self,
            _: &str,
            _: usize,
        ) -> zylos_search_mcp::error::Result<Vec<zylos_search_mcp::SearchResult>> {
            self.1.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Err(zylos_search_mcp::error::SearchError::ProviderFailed(
                self.0.into(),
                "fora do ar".into(),
            ))
        }
    }

    async fn chamadas_em_quatro_buscas(nome: &'static str, irmas: Vec<String>) -> usize {
        let fonte = Arc::new(Fora(nome, Default::default()));
        let com_castigo = ComCastigo {
            fonte: fonte.clone(),
            irmas,
        };
        for _ in 0..4 {
            let _ = com_castigo.search("x", 1).await;
        }
        fonte.1.load(std::sync::atomic::Ordering::SeqCst)
    }

    #[tokio::test]
    async fn fonte_que_falha_tres_vezes_fica_de_castigo_se_ha_outra() {
        let irma = vec!["boa-75".to_string()];
        assert_eq!(chamadas_em_quatro_buscas("fora-com-irma-75", irma).await, 3);
        assert_eq!(
            chamadas_em_quatro_buscas("fora-sozinha-75", vec![]).await,
            4
        );
    }

    fn servidor() -> Router {
        Router::new()
            .route("/artigo", get(|| async { Html(ARTIGO) }))
            .route("/texto", get(|| async { "só texto" }))
            .route("/volta", get(|| async { Redirect::temporary("/artigo") }))
            .route("/laco", get(|| async { Redirect::temporary("/laco") }))
            .route(
                "/para-dentro",
                get(|| async { Redirect::temporary("http://169.254.169.254/latest/meta-data") }),
            )
            .route("/proibido/x", get(|| async { Html(ARTIGO) }))
            .route(
                "/robots.txt",
                get(|| async { "User-agent: *\nDisallow: /proibido/\n" }),
            )
            .route("/grande", get(|| async { "a".repeat(6 * 1024 * 1024) }))
            .route(
                "/404",
                get(|| async { (axum::http::StatusCode::NOT_FOUND, "não").into_response() }),
            )
            .route(
                "/pdf",
                get(|| async {
                    ([("content-type", "application/pdf")], "%PDF-1.4").into_response()
                }),
            )
            .route(
                "/edital",
                get(|| async {
                    let pdf = crate::documento_web::testes::pdf(&["Prazo de dez dias"], "Edital 7");
                    ([("content-type", "application/octet-stream")], pdf).into_response()
                }),
            )
            .route(
                "/zip",
                get(|| async { ([("content-type", "application/zip")], "xx").into_response() }),
            )
            .route("/app", get(|| async { Html(APP) }))
            .route(
                "/app-com-sobra",
                get(|| async {
                    Html(APP.replace("</body>", "<p>Carregando os preços</p></body>"))
                }),
            )
            .route(
                "/desafio",
                get(|headers: axum::http::HeaderMap| async move {
                    let agente = headers["user-agent"]
                        .to_str()
                        .unwrap_or_default()
                        .to_string();
                    let (status, corpo) = if agente.contains("Chrome/") {
                        (axum::http::StatusCode::OK, ARTIGO)
                    } else {
                        (
                            axum::http::StatusCode::FORBIDDEN,
                            "<title>Just a moment...</title>",
                        )
                    };
                    (status, Html(corpo)).into_response()
                }),
            )
            .route(
                "/desafio-firme",
                get(|| async {
                    (
                        axum::http::StatusCode::FORBIDDEN,
                        Html("<title>Just a moment...</title>"),
                    )
                        .into_response()
                }),
            )
    }

    #[tokio::test]
    async fn le_artigo_sem_propaganda_com_links_numerados() {
        let end = subir(servidor()).await;
        let t = ler(liberado(), &format!("{end}/artigo")).await.unwrap();
        assert!(t.contains("Tokio 2.0"), "{t}");
        assert!(!t.contains("COMPRE AGORA"), "{t}");
        assert!(t.contains("notas de lançamento [1]"), "{t}");
        assert!(t.contains("[1] https://tokio.rs/blog"), "{t}");
        assert!(t.contains(&format!("Fonte: {end}/artigo")));
    }

    /// Página que só se monta com JavaScript.
    const APP: &str =
        r#"<html><body><div id="root"></div><script src="/a.js"></script></body></html>"#;

    /// Navegador de mentira: responde sempre o mesmo e conta as chamadas.
    struct Falso(Result<String, String>, std::sync::atomic::AtomicUsize);

    #[async_trait]
    impl Renderizador for Falso {
        async fn renderizar(&self, _: &str) -> Result<String, String> {
            self.1.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            self.0.clone()
        }
    }

    async fn ler_com(
        op: OpcoesWeb,
        navegador: Result<&str, &str>,
        url: &str,
    ) -> (Result<Saida, ErroFerramenta>, usize) {
        let falso = Arc::new(Falso(
            navegador.map(str::to_string).map_err(str::to_string),
            Default::default(),
        ));
        let r = Ler::novo(op)
            .com_renderizador(Some(falso.clone()))
            .executar(json!({ "url": url }), &Contexto::default())
            .await;
        (r, falso.1.load(std::sync::atomic::Ordering::SeqCst))
    }

    #[tokio::test]
    async fn navegador_so_quando_a_pagina_precisa_e_diz_o_caminho() {
        let end = subir(servidor()).await;
        let (s, vezes) = ler_com(liberado(), Ok(ARTIGO), &format!("{end}/artigo")).await;
        assert_eq!(s.unwrap().dados.unwrap()["caminho"], "http");
        assert_eq!(vezes, 0);

        let (s, vezes) = ler_com(liberado(), Ok(ARTIGO), &format!("{end}/app")).await;
        let dados = s.unwrap().dados.unwrap();
        assert_eq!(dados["caminho"], "navegador");
        assert_eq!(dados["titulo"], "Notícia");
        assert_eq!(vezes, 1);

        let (s, _) = ler_com(liberado(), Err("sem Chrome"), &format!("{end}/app")).await;
        assert!(s.unwrap_err().to_string().contains("sem Chrome"));

        // 353: ficou só o que veio sem o navegador; a fonte diz que a prova é fraca.
        let url = format!("{end}/app-com-sobra");
        let (s, _) = ler_com(liberado(), Err("sem Chrome"), &url).await;
        let s = s.unwrap();
        let crate::Parte::Texto { texto } = &s.partes[0] else {
            unreachable!()
        };
        let fonte = format!("Fonte: {url} [prova fraca: plano B]\n");
        assert!(texto.contains(&fonte), "{texto}");
        assert_eq!(s.dados.unwrap()["procedencia"], "plano_b");
    }

    /// Lista escrita à mão, porque `ligar` recusa `localhost`.
    fn casa_com(dominio: &str) -> tempfile::TempDir {
        let casa = tempfile::tempdir().unwrap();
        let agora = chrono::Utc::now();
        let lista = json!({"dominios": [{
            "dominio": dominio,
            "motivo": "teste do modo furtivo",
            "ligado_em": agora,
            "rever_em": agora + chrono::Duration::days(1),
        }]});
        std::fs::write(casa.path().join("furtivo.json"), lista.to_string()).unwrap();
        casa
    }

    #[tokio::test]
    async fn modo_furtivo_so_no_dominio_ligado_e_com_registro() {
        let end = subir_localhost(servidor()).await;
        let desligado = casa_com("outro.com.br");
        let op = |casa: &tempfile::TempDir| OpcoesWeb {
            casa_furtivo: Some(casa.path().to_path_buf()),
            ..liberado()
        };
        let url = format!("{end}/desafio");
        let (s, vezes) = ler_com(op(&desligado), Ok(ARTIGO), &url).await;
        let e = s.unwrap_err().to_string();
        assert!(
            e.contains("anti-robô") && e.contains("furtivo ligar localhost"),
            "{e}"
        );
        assert_eq!(vezes, 0);
        assert!(!desligado.path().join("furtivo-uso.jsonl").exists());

        let ligado = casa_com("localhost");
        let (s, vezes) = ler_com(op(&ligado), Ok(ARTIGO), &url).await;
        assert_eq!(s.unwrap().dados.unwrap()["caminho"], "http");
        assert_eq!(vezes, 0);
        let uso = std::fs::read_to_string(ligado.path().join("furtivo-uso.jsonl")).unwrap();
        assert!(uso.contains("teste do modo furtivo"), "{uso}");
        assert!(!uso.contains("/desafio"), "{uso}");

        let firme = format!("{end}/desafio-firme");
        let (s, vezes) = ler_com(op(&ligado), Ok(ARTIGO), &firme).await;
        assert_eq!(s.unwrap().dados.unwrap()["caminho"], "navegador furtivo");
        assert_eq!(vezes, 1);
    }

    #[tokio::test]
    async fn com_cookies_nunca_usa_o_modo_furtivo() {
        let end = subir_localhost(servidor()).await;
        let ligado = casa_com("localhost");
        let op = OpcoesWeb {
            casa_furtivo: Some(ligado.path().to_path_buf()),
            ..liberado()
        };
        let cookie = crate::roteiro::CookieSimples {
            nome: "s".into(),
            valor: "1".into(),
            dominio: None,
            caminho: "/".into(),
        };
        let p = baixar_com_cookies(
            &format!("{end}/desafio"),
            &op,
            10_000,
            None,
            None,
            &[cookie],
        )
        .await
        .unwrap();
        assert_eq!(p.status, 403);
        assert!(!ligado.path().join("furtivo-uso.jsonl").exists());
    }

    #[tokio::test]
    async fn segue_redirecionamento_e_para_em_laco() {
        let end = subir(servidor()).await;
        let t = ler(liberado(), &format!("{end}/volta")).await.unwrap();
        assert!(t.contains(&format!("Fonte: {end}/artigo")), "{t}");
        let e = ler(liberado(), &format!("{end}/laco")).await.unwrap_err();
        assert!(e.to_string().contains("redirecionamentos"), "{e}");
    }

    #[tokio::test]
    async fn ssrf_bloqueado() {
        let end = subir(servidor()).await;
        for u in [
            format!("{end}/artigo"),
            "http://127.0.0.1/".to_string(),
            "http://169.254.169.254/latest/meta-data".to_string(),
            "http://[::1]/".to_string(),
            "http://10.0.0.1/".to_string(),
            "http://localhost/".to_string(),
        ] {
            let e = ler(OpcoesWeb::default(), &u).await.unwrap_err();
            assert!(matches!(e, ErroFerramenta::Negada(_)), "{u}: {e:?}");
        }
        // Cada salto de redirecionamento passa pela mesma verificação (resolver_seguro).
        assert!(endereco_proibido("169.254.169.254".parse().unwrap()));
        assert!(endereco_proibido("::ffff:127.0.0.1".parse().unwrap()));
        assert!(endereco_proibido("fd00::1".parse().unwrap()));
        assert!(endereco_proibido("100.64.0.1".parse().unwrap()));
        assert!(!endereco_proibido("93.184.216.34".parse().unwrap()));
    }

    /// F34.15: faixas que faltavam, inclusive o IPv4 escondido em IPv6.
    #[test]
    fn faixas_reservadas_e_ipv4_embutido() {
        for (ip, esperado) in [
            ("::127.0.0.1", true),
            ("64:ff9b::169.254.169.254", true),
            ("64:ff9b:1::10.0.0.1", true),
            ("2002:7f00:1::", true),
            ("fec0::1", true),
            ("2001:db8::1", true),
            ("192.0.0.1", true),
            ("240.0.0.1", true),
            ("64:ff9b::93.184.216.34", false),
            ("192.0.1.1", false),
            ("2606:4700::1", false),
        ] {
            assert_eq!(endereco_proibido(ip.parse().unwrap()), esperado, "{ip}");
        }
    }

    /// F72.10: o site é público, mas manda para dentro; o segundo salto é barrado.
    #[tokio::test]
    async fn redirecionamento_para_dentro_e_barrado() {
        let end = subir(servidor()).await;
        let op = OpcoesWeb {
            porta_publica: Url::parse(&end).unwrap().port(),
            ..Default::default()
        };
        assert!(ler(op.clone(), &format!("{end}/volta")).await.is_ok());
        let e = ler(op, &format!("{end}/para-dentro")).await.unwrap_err();
        assert!(
            matches!(&e, ErroFerramenta::Negada(m) if m.contains("169.254.169.254")),
            "{e:?}"
        );
    }

    #[tokio::test]
    async fn esquemas_estranhos_recusados() {
        for u in [
            "file:///etc/passwd",
            "ftp://x/y",
            "http://user:senha@exemplo.com/",
        ] {
            let e = ler(liberado(), u).await.unwrap_err();
            assert!(
                matches!(e, ErroFerramenta::ArgumentosInvalidos(_)),
                "{u}: {e:?}"
            );
        }
    }

    #[tokio::test]
    async fn robots_respeitado() {
        let end = subir(servidor()).await;
        let e = ler(liberado(), &format!("{end}/proibido/x"))
            .await
            .unwrap_err();
        assert!(matches!(e, ErroFerramenta::Negada(_)), "{e:?}");
    }

    #[tokio::test]
    async fn robots_e_baixado_uma_vez_e_falha_nao_fica() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let vezes = Arc::new(AtomicUsize::new(0));
        let v = vezes.clone();
        // A primeira resposta é um erro do servidor; depois vêm as regras.
        let end = subir(Router::new().route(
            "/robots.txt",
            get(move || async move {
                if v.fetch_add(1, Ordering::SeqCst) == 0 {
                    return (axum::http::StatusCode::SERVICE_UNAVAILABLE, "");
                }
                (
                    axum::http::StatusCode::OK,
                    "User-agent: *\nDisallow: /proibido",
                )
            }),
        ))
        .await;
        let op = OpcoesWeb {
            permitir_privados: true,
            ..Default::default()
        };
        let permite = |c: &str| {
            let (u, op) = (Url::parse(&format!("{end}{c}")).unwrap(), op.clone());
            async move { robots_permite(&u, &op).await }
        };
        assert!(permite("/proibido").await);
        assert!(!permite("/proibido").await);
        assert!(!permite("/proibido/x").await);
        assert!(permite("/livre").await);
        assert_eq!(vezes.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn limites_e_tipos() {
        let end = subir(servidor()).await;
        let e = ler(liberado(), &format!("{end}/grande")).await.unwrap_err();
        assert!(e.to_string().contains("limite"), "{e}");
        let e = ler(liberado(), &format!("{end}/404")).await.unwrap_err();
        assert!(e.to_string().contains("404"));
        // Vale o começo do arquivo, não o tipo que o servidor diz.
        let s = ler(liberado(), &format!("{end}/edital")).await.unwrap();
        assert!(s.contains("Prazo de dez dias"), "{s}");
        assert!(s.contains("Edital 7"), "{s}");
        let e = ler(liberado(), &format!("{end}/pdf")).await.unwrap_err();
        assert!(e.to_string().contains("PDF"), "{e}");
        let e = ler(liberado(), &format!("{end}/zip")).await.unwrap_err();
        assert!(e.to_string().contains("application/zip"), "{e}");
        let t = ler(liberado(), &format!("{end}/texto")).await.unwrap();
        assert!(t.ends_with("só texto"));
    }

    #[tokio::test]
    async fn busca_numerada() {
        let end = subir(Router::new().route(
            "/search",
            get(|| async {
                axum::Json(json!({"results": [
                    {"title": "Tokio", "url": "https://tokio.rs", "content": "runtime"}
                ]}))
            }),
        ))
        .await;
        let b = Buscar::com_provedores(vec![Arc::new(zylos_search_mcp::reais::Searxng::novo(end))]);
        let s = b
            .executar(json!({"consulta": "tokio"}), &Contexto::default())
            .await
            .unwrap();
        assert_eq!(
            s.partes[0],
            crate::Parte::texto("1. Tokio\n   https://tokio.rs\n   runtime")
        );
    }
}
