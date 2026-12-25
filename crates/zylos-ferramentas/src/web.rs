//! `web.ler` e `web.buscar`.
//!
//! `web.ler` baixa uma página e devolve Markdown limpo (conteúdo principal via Readability,
//! links numerados no fim). Só http/https; bloqueia endereços privados, de loopback e de
//! metadados de nuvem (proteção contra SSRF), inclusive depois de cada redirecionamento, e
//! fixa o IP resolvido na conexão (sem troca de DNS no meio). Respeita `robots.txt`.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use url::Url;
use zylos_search_mcp::engine::{SearchEngine, SearchEngineConfig};
use zylos_search_mcp::SearchProvider;

use zylos_pensar::governo::{self, Desfecho, Governo};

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
        }
    }
}

impl OpcoesWeb {
    /// `ZYLOS_WEB_PERMITIR_PRIVADOS=1` libera a rede interna.
    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Self {
        OpcoesWeb {
            permitir_privados: ambiente("ZYLOS_WEB_PERMITIR_PRIVADOS").as_deref() == Some("1"),
            ..Default::default()
        }
    }
}

/// Endereço que não deve ser alcançado a partir de conteúdo vindo do modelo.
pub fn endereco_proibido(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4_proibido(v4),
        IpAddr::V6(v6) => {
            if let Some(v4) = zylos_a2a::enderecos::ipv4_embutido(v6) {
                return v4_proibido(v4);
            }
            let s = v6.segments();
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (s[0] & 0xfe00) == 0xfc00 // fc00::/7 local único
                || (s[0] & 0xffc0) == 0xfe80 // fe80::/10 link-local
                || (s[0] & 0xffc0) == 0xfec0 // fec0::/10 site-local
                || (s[0] == 0x2001 && s[1] == 0x0db8) // 2001:db8::/32 documentação
                || v6 == Ipv6Addr::new(0xfd00, 0x0ec2, 0, 0, 0, 0, 0, 0x0254) // metadados AWS IPv6
        }
    }
}

fn v4_proibido(v4: Ipv4Addr) -> bool {
    let o = v4.octets();
    v4.is_private()
        || v4.is_loopback()
        || v4.is_link_local() // inclui 169.254.169.254
        || v4.is_unspecified()
        || v4.is_broadcast()
        || v4.is_documentation()
        || v4.is_multicast()
        || o[0] == 0
        || o[0] >= 240 // 240.0.0.0/4 reservado
        || (o[0] == 192 && o[1] == 0 && o[2] == 0) // 192.0.0.0/24
        || (o[0] == 100 && (64..128).contains(&o[1])) // 100.64/10 (CGNAT)
        || (o[0] == 198 && (o[1] == 18 || o[1] == 19)) // 198.18/15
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
        let cliente = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .resolve(&host, addr)
            .timeout(op.tempo_limite)
            .user_agent(&op.agente_usuario)
            .build()
            .map_err(|e| falhou(e.to_string()))?;
        let mut pedido = cliente.get(atual.clone()).header(
            "Accept",
            "text/html,application/xhtml+xml,text/plain;q=0.9,*/*;q=0.5",
        );
        if let Some(e) = etag {
            pedido = pedido.header(reqwest::header::IF_NONE_MATCH, e);
        }
        if let Some(m) = modificado {
            pedido = pedido.header(reqwest::header::IF_MODIFIED_SINCE, m);
        }
        if let Some(c) = crate::roteiro::cabecalho_cookie(cookies, &atual, &host_pedido) {
            pedido = pedido.header(reqwest::header::COOKIE, c);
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
        let mut r = pedido
            .send()
            .await
            .map_err(|e| ErroFerramenta::passageiro(format!("falha ao baixar {atual}: {e}")))?;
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
        let tipo = r
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_ascii_lowercase();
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

pub async fn robots_permite(url: &Url, op: &OpcoesWeb) -> bool {
    let Ok(robots) = url.join("/robots.txt") else {
        return true;
    };
    match baixar(robots.as_str(), op, 512 * 1024).await {
        Ok(p) if p.status == 200 => {
            match texting_robots::Robot::new(&op.agente_usuario, &p.corpo) {
                Ok(r) => r.allowed(url.as_str()),
                Err(_) => true,
            }
        }
        _ => true,
    }
}

/// HTML → (título, Markdown do conteúdo principal com links numerados).
pub fn html_para_markdown(html: &str, url: &str) -> (String, String) {
    let (titulo, conteudo) =
        match dom_smoothie::Readability::new(html, Some(url), None).and_then(|mut r| r.parse()) {
            Ok(a) if !a.text_content.trim().is_empty() => (a.title, a.content.to_string()),
            _ => (String::new(), html.to_string()),
        };
    let md = htmd::HtmlToMarkdown::builder()
        .skip_tags(vec!["script", "style", "noscript", "iframe", "svg", "form"])
        .build()
        .convert(&conteudo)
        .unwrap_or_default();
    (titulo.trim().to_string(), numerar_links(&md))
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

/// `web.ler`.
pub struct Ler {
    perfil: Perfil,
    op: OpcoesWeb,
    /// Leituras iguais ao mesmo tempo baixam a página uma vez só (F62.7).
    /// O resultado vai num `Arc` para quem espera não copiar a página inteira.
    em_voo: crate::em_voo::EmVoo<String, std::sync::Arc<Result<Pagina, ErroFerramenta>>>,
}

impl Ler {
    pub fn novo(op: OpcoesWeb) -> Self {
        Ler {
            perfil: Perfil::novo(
                "web.ler",
                "Baixa uma página da web e devolve o conteúdo principal em Markdown, com os \
                 links numerados no fim. Use para ler uma URL que você já tem.",
                json!({
                    "type": "object",
                    "properties": {"url": {"type": "string", "format": "uri"}},
                    "required": ["url"],
                    "additionalProperties": false
                }),
                Efeito::Rede,
            )
            .com_tempo_limite(op.tempo_limite + Duration::from_secs(10)),
            op,
            em_voo: Default::default(),
        }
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
                std::sync::Arc::new(baixar(url, &self.op, self.op.max_bytes).await)
            })
            .await;
        let p = baixada.as_ref().as_ref().map_err(Clone::clone)?;
        if p.status >= 400 {
            return Err(ErroFerramenta::Falhou {
                mensagem: format!("a página respondeu HTTP {}", p.status),
                repetivel: p.status == 429 || p.status >= 500,
            });
        }
        let texto = String::from_utf8_lossy(&p.corpo).to_string();
        let (titulo, md) = if p.tipo.contains("html") || p.tipo.is_empty() {
            html_para_markdown(&texto, p.url.as_str())
        } else if p.tipo.starts_with("text/")
            || p.tipo.contains("json")
            || p.tipo.contains("xml")
            || p.tipo.contains("markdown")
        {
            (String::new(), texto)
        } else {
            return Err(falhou(format!(
                "tipo {} ainda não é lido (PDF e outros chegam com o crawler, fase F7)",
                p.tipo
            )));
        };
        if md.trim().is_empty() {
            return Err(falhou(
                "a página veio sem texto (pode depender de JavaScript; tente o navegador)",
            ));
        }
        let cabecalho = if titulo.is_empty() {
            format!("Fonte: {}\n\n", p.url)
        } else {
            format!("# {titulo}\n\nFonte: {}\n\n", p.url)
        };
        Ok(Saida::texto(format!("{cabecalho}{md}")).com_dados(json!({
            "url": p.url.as_str(),
            "titulo": titulo,
            "tipo": p.tipo,
            "bytes": p.corpo.len(),
            "procedencia": crate::procedencia::Procedencia::Local,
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
        let texto = itens
            .iter()
            .enumerate()
            .map(|(i, x)| format!("{}. {}\n   {}\n   {}", i + 1, x.title, x.url, x.snippet))
            .collect::<Vec<_>>()
            .join("\n");
        Ok(Saida::texto(texto).com_dados(json!({ "resultados": itens })))
    }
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
    vec![
        Arc::new(Ler::novo(OpcoesWeb::do_ambiente(ambiente))),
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
    async fn limites_e_tipos() {
        let end = subir(servidor()).await;
        let e = ler(liberado(), &format!("{end}/grande")).await.unwrap_err();
        assert!(e.to_string().contains("limite"), "{e}");
        let e = ler(liberado(), &format!("{end}/404")).await.unwrap_err();
        assert!(e.to_string().contains("404"));
        let e = ler(liberado(), &format!("{end}/pdf")).await.unwrap_err();
        assert!(e.to_string().contains("application/pdf"));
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
