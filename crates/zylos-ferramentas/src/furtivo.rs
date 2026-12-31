//! Modo furtivo (F69.3), desligado por padrão: os domínios que a pessoa ligou (com motivo e
//! prazo), os cabeçalhos coerentes de um navegador e o rodízio de proxies. Cada uso fica
//! registrado. Nunca vale para Meta e WhatsApp.

use std::collections::HashMap;
use std::io::{self, Write};
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use base64::Engine;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use url::Url;

mod uso;

pub use uso::{dica, Uso};

/// Depois disto a pessoa precisa rever e ligar de novo.
pub const PRAZO_DIAS: i64 = 90;
const MIN_MOTIVO: usize = 10;
const MAX_REGISTRO: u64 = 5 * 1024 * 1024;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Dominio {
    pub dominio: String,
    pub motivo: String,
    pub ligado_em: DateTime<Utc>,
    pub rever_em: DateTime<Utc>,
    /// Nomes das variáveis de ambiente que guardam a URL de cada proxy; nunca a URL.
    #[serde(default)]
    pub proxies: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Lista {
    pub dominios: Vec<Dominio>,
}

pub fn arquivo(ambiente: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    arquivo_na(&zylos_pensar::casa_zylos(ambiente))
}

fn arquivo_na(casa: &Path) -> PathBuf {
    casa.join("furtivo.json")
}

impl Lista {
    /// Sem arquivo, a lista é vazia: o modo nasce desligado.
    pub fn abrir(p: &Path) -> Result<Self, String> {
        match std::fs::read(p) {
            Ok(b) => serde_json::from_slice(&b).map_err(|e| format!("furtivo.json: {e}")),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("furtivo.json: {e}")),
        }
    }

    pub fn salvar(&self, p: &Path) -> Result<(), String> {
        let gravar = || -> io::Result<()> {
            if let Some(pasta) = p.parent() {
                std::fs::create_dir_all(pasta)?;
            }
            let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
            std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
            std::fs::rename(&tmp, p)
        };
        gravar().map_err(|e| format!("não gravei furtivo.json: {e}"))
    }

    /// Liga por [`PRAZO_DIAS`]; ligar de novo renova o prazo e troca o motivo.
    pub fn ligar(
        &mut self,
        dominio: &str,
        motivo: &str,
        proxies: Vec<String>,
        agora: DateTime<Utc>,
    ) -> Result<&Dominio, String> {
        let dominio = normalizar(dominio)?;
        let motivo = motivo.trim();
        if motivo.chars().count() < MIN_MOTIVO {
            return Err(format!(
                "escreva o motivo com pelo menos {MIN_MOTIVO} letras"
            ));
        }
        let nome_de_variavel = |n: &String| {
            !n.is_empty()
                && n.bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
        };
        if !proxies.iter().all(nome_de_variavel) {
            // Sem repetir o valor: quem errou pode ter colado a URL com a senha.
            return Err("o proxy é o nome de uma variável de ambiente (A-Z, 0-9 e _)".into());
        }
        self.dominios.retain(|d| d.dominio != dominio);
        self.dominios.push(Dominio {
            dominio,
            motivo: motivo.to_string(),
            ligado_em: agora,
            rever_em: agora + chrono::Duration::days(PRAZO_DIAS),
            proxies,
        });
        Ok(&self.dominios[self.dominios.len() - 1])
    }

    pub fn desligar(&mut self, dominio: &str) -> bool {
        // Sem validar: o que foi escrito à mão no arquivo também sai.
        let alvo = so_host(dominio);
        let antes = self.dominios.len();
        self.dominios.retain(|d| d.dominio != alvo);
        self.dominios.len() != antes
    }

    /// O domínio que vale para esta URL: ele ou um subdomínio, no prazo e nunca proibido (o
    /// arquivo pode ter sido editado à mão).
    pub fn para(&self, url: &Url, agora: DateTime<Utc>) -> Option<&Dominio> {
        let host = url.host_str()?.trim_end_matches('.');
        if proibido(host) {
            return None;
        }
        self.dominios
            .iter()
            .find(|d| agora < d.rever_em && dentro_de(host, &d.dominio))
    }
}

/// `host` é `dominio` ou um subdomínio dele.
fn dentro_de(host: &str, dominio: &str) -> bool {
    host.strip_suffix(dominio)
        .is_some_and(|antes| antes.is_empty() || antes.ends_with('.'))
}

/// O domínio de uma URL ou texto, em minúsculas, sem `www.` nem ponto final.
fn so_host(texto: &str) -> String {
    let t = texto.trim();
    let com_esquema = if t.contains("://") {
        t.to_string()
    } else {
        format!("http://{t}")
    };
    let host = Url::parse(&com_esquema)
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
        .unwrap_or_default();
    let host = host.trim_end_matches('.');
    host.strip_prefix("www.").unwrap_or(host).to_string()
}

fn normalizar(texto: &str) -> Result<String, String> {
    /// Ligar um destes valeria para sites demais.
    const LARGOS: [&str; 13] = [
        "com.br", "gov.br", "jus.br", "org.br", "net.br", "adv.br", "leg.br", "mp.br", "edu.br",
        "art.br", "co.uk", "com.ar", "com.pt",
    ];
    let host = so_host(texto);
    let e_ip = host.trim_matches(['[', ']']).parse::<IpAddr>().is_ok();
    if host.contains('*') || e_ip || !host.contains('.') || LARGOS.contains(&host.as_str()) {
        return Err(format!(
            "\"{}\" não é o domínio de um site; use algo como exemplo.com.br",
            texto.trim()
        ));
    }
    if proibido(&host) {
        return Err("Meta e WhatsApp nunca usam o modo furtivo".into());
    }
    Ok(host)
}

/// Meta e WhatsApp, por decisão do projeto.
pub fn proibido(host: &str) -> bool {
    const NUNCA: [&str; 13] = [
        "facebook.com",
        "fb.com",
        "fbcdn.net",
        "messenger.com",
        "instagram.com",
        "cdninstagram.com",
        "whatsapp.com",
        "whatsapp.net",
        "wa.me",
        "threads.net",
        "threads.com",
        "meta.com",
        "oculus.com",
    ];
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    NUNCA.iter().any(|d| dentro_de(&host, d))
}

/// Acrescenta uma linha em `casa/furtivo-uso.jsonl`, sem o caminho nem a busca da URL.
pub fn registrar(casa: &Path, dominio: &Dominio, url: &Url, como: &str) {
    let host = url.host_str().unwrap_or_default();
    tracing::info!(dominio = %dominio.dominio, host, como, "modo furtivo usado");
    let linha = json!({
        "quando": Utc::now(),
        "dominio": dominio.dominio,
        "host": host,
        "motivo": dominio.motivo,
        "como": como,
    });
    let gravar = || -> io::Result<()> {
        std::fs::create_dir_all(casa)?;
        let p = casa.join("furtivo-uso.jsonl");
        if std::fs::metadata(&p).is_ok_and(|m| m.len() > MAX_REGISTRO) {
            std::fs::rename(&p, casa.join("furtivo-uso.jsonl.1"))?;
        }
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(p)?
            .write_all(format!("{linha}\n").as_bytes())
    };
    if let Err(e) = gravar() {
        tracing::warn!("não registrei o uso do modo furtivo: {e}");
    }
}

/// Versão do Chrome quando não dá para perguntar ao navegador instalado.
pub const VERSAO_PADRAO: u32 = 143;

/// O sistema em que o zylos roda, como aparece no cabeçalho e no agente.
fn sistema() -> (&'static str, &'static str) {
    match std::env::consts::OS {
        "windows" => ("Windows", "Windows NT 10.0; Win64; x64"),
        "macos" => ("macOS", "Macintosh; Intel Mac OS X 10_15_7"),
        _ => ("Linux", "X11; Linux x86_64"),
    }
}

fn marcas(versao: u32) -> [(&'static str, u32); 3] {
    [
        ("Google Chrome", versao),
        ("Chromium", versao),
        ("Not A(Brand", 24),
    ]
}

pub fn agente(versao: u32) -> String {
    format!(
        "Mozilla/5.0 ({}) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{versao}.0.0.0 \
         Safari/537.36",
        sistema().1
    )
}

/// Os cabeçalhos que o Chrome manda ao abrir uma página, na ordem dele.
pub fn cabecalhos(versao: u32) -> Vec<(&'static str, String)> {
    let marcas = marcas(versao)
        .map(|(nome, v)| format!("\"{nome}\";v=\"{v}\""))
        .join(", ");
    vec![
        ("sec-ch-ua", marcas),
        ("sec-ch-ua-mobile", "?0".into()),
        ("sec-ch-ua-platform", format!("\"{}\"", sistema().0)),
        ("upgrade-insecure-requests", "1".into()),
        ("user-agent", agente(versao)),
        (
            "accept",
            "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,\
             image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7"
                .into(),
        ),
        ("sec-fetch-site", "none".into()),
        ("sec-fetch-mode", "navigate".into()),
        ("sec-fetch-user", "?1".into()),
        ("sec-fetch-dest", "document".into()),
        ("accept-language", "pt-BR,pt;q=0.9,en;q=0.8".into()),
    ]
}

/// O `userAgentMetadata` do navegador, com as mesmas marcas dos cabeçalhos.
pub fn metadados_agente(versao: u32) -> Value {
    let lista = |sufixo: &str| {
        marcas(versao)
            .map(|(nome, v)| json!({"brand": nome, "version": format!("{v}{sufixo}")}))
            .to_vec()
    };
    json!({
        "brands": lista(""),
        "fullVersionList": lista(".0.0.0"),
        "platform": sistema().0,
        "platformVersion": match std::env::consts::OS {
            "windows" => "15.0.0",
            "macos" => "14.0.0",
            _ => "",
        },
        "architecture": "x86",
        "bitness": "64",
        "model": "",
        "mobile": false,
    })
}

/// `HeadlessChrome/143.0.7499.4` vira 143.
pub fn versao_do_produto(produto: &str) -> Option<u32> {
    produto.split_once('/')?.1.split('.').next()?.parse().ok()
}

/// Um proxy HTTP de fora.
#[derive(Clone)]
pub struct ProxyFora {
    pub nome: String,
    /// `host:porta`
    pub endereco: String,
    pub usuario: Option<String>,
    pub senha: Option<String>,
}

/// Sem usuário nem senha.
impl std::fmt::Debug for ProxyFora {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProxyFora")
            .field("nome", &self.nome)
            .field("endereco", &self.endereco)
            .finish_non_exhaustive()
    }
}

/// `http://[usuario:senha@]host:porta`. O erro nunca repete a URL, que pode ter senha.
pub fn ler_proxy(nome: &str, url: &str) -> Result<ProxyFora, String> {
    let erro = || format!("{nome} não guarda um proxy no formato http://usuario:senha@host:porta");
    let u = Url::parse(url.trim()).map_err(|_| erro())?;
    let host = u
        .host_str()
        .filter(|_| u.scheme() == "http")
        .ok_or_else(erro)?;
    let decifrar = |t: &str| {
        let mut bytes = Vec::with_capacity(t.len());
        let mut resto = t.as_bytes();
        while let [b, depois @ ..] = resto {
            resto = depois;
            let hex = (*b == b'%')
                .then(|| depois.get(..2))
                .flatten()
                .and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok());
            match hex {
                Some(v) => {
                    bytes.push(v);
                    resto = &depois[2..];
                }
                None => bytes.push(*b),
            }
        }
        String::from_utf8_lossy(&bytes).into_owned()
    };
    Ok(ProxyFora {
        nome: nome.to_string(),
        endereco: format!("{host}:{}", u.port_or_known_default().ok_or_else(erro)?),
        usuario: Some(u.username()).filter(|s| !s.is_empty()).map(decifrar),
        senha: u.password().map(decifrar),
    })
}

/// Reveza os proxies e deixa de lado por um tempo o que falha.
pub struct Rodizio {
    proxies: Vec<ProxyFora>,
    proximo: AtomicUsize,
    /// Falhas seguidas e até quando o proxy fica de fora.
    castigo: Mutex<HashMap<String, (u32, Instant)>>,
}

impl Rodizio {
    const FALHAS: u32 = 3;
    const MAX_CASTIGO: Duration = Duration::from_secs(30 * 60);

    pub fn novo(proxies: Vec<ProxyFora>) -> Self {
        Rodizio {
            proxies,
            proximo: AtomicUsize::new(0),
            castigo: Mutex::default(),
        }
    }

    /// O próximo fora de castigo; com todos de castigo, o que sai antes.
    pub fn escolher(&self, agora: Instant) -> Option<&ProxyFora> {
        let n = self.proxies.len();
        if n == 0 {
            return None;
        }
        let castigo = self.castigo.lock().unwrap_or_else(PoisonError::into_inner);
        let ate = |p: &ProxyFora| castigo.get(&p.nome).map(|c| c.1).filter(|t| *t > agora);
        let inicio = self.proximo.load(Ordering::Relaxed);
        let i = (0..n)
            .map(|k| (inicio + k) % n)
            .min_by_key(|i| ate(&self.proxies[*i]))?;
        self.proximo.store((i + 1) % n, Ordering::Relaxed);
        Some(&self.proxies[i])
    }

    /// Três falhas seguidas = 1 minuto de castigo, que dobra a cada nova falha até 30.
    pub fn anotar(&self, nome: &str, deu_certo: bool, agora: Instant) {
        let mut castigo = self.castigo.lock().unwrap_or_else(PoisonError::into_inner);
        if deu_certo {
            castigo.remove(nome);
            return;
        }
        let c = castigo.entry(nome.to_string()).or_insert((0, agora));
        c.0 += 1;
        if let Some(alem) = c.0.checked_sub(Self::FALHAS) {
            c.1 = agora + (Duration::from_secs(60) * (1 << alem.min(5))).min(Self::MAX_CASTIGO);
        }
    }
}

/// Túnel `CONNECT` até `destino`, um IP já conferido: o proxy não resolve o nome.
pub async fn tunel_por(proxy: &ProxyFora, destino: SocketAddr) -> io::Result<TcpStream> {
    tokio::time::timeout(Duration::from_secs(15), async {
        let mut s = TcpStream::connect(&proxy.endereco).await?;
        let mut pedido = format!("CONNECT {destino} HTTP/1.1\r\nHost: {destino}\r\n");
        if let Some(u) = &proxy.usuario {
            let senha = proxy.senha.as_deref().unwrap_or_default();
            let chave = base64::engine::general_purpose::STANDARD.encode(format!("{u}:{senha}"));
            pedido.push_str(&format!("Proxy-Authorization: Basic {chave}\r\n"));
        }
        pedido.push_str("\r\n");
        s.write_all(pedido.as_bytes()).await?;
        // Byte a byte: o que vem depois do cabeçalho já é do túnel.
        let mut resposta = Vec::new();
        while !resposta.ends_with(b"\r\n\r\n") {
            if resposta.len() >= 16 * 1024 {
                return Err(io::Error::other("resposta do proxy longa demais"));
            }
            resposta.push(s.read_u8().await?);
        }
        let texto = String::from_utf8_lossy(&resposta);
        match texto.split_whitespace().nth(1) {
            Some("200") => Ok(s),
            status => Err(io::Error::other(format!(
                "o proxy {} respondeu {}",
                proxy.nome,
                status.unwrap_or("nada")
            ))),
        }
    })
    .await?
}

#[cfg(test)]
mod testes {
    use super::*;
    use tokio::net::TcpListener;

    const MOTIVO: &str = "tabela pública de preços";

    fn url(s: &str) -> Url {
        Url::parse(s).unwrap()
    }

    #[test]
    fn dominio_e_normalizado_ou_recusado() {
        let mut l = Lista::default();
        let d = l
            .ligar(
                " https://www.Exemplo.com.br/a?b ",
                MOTIVO,
                vec![],
                Utc::now(),
            )
            .unwrap();
        assert_eq!(d.dominio, "exemplo.com.br");
        for ruim in [
            "",
            "com",
            "com.br",
            "*.x.com",
            "localhost",
            "10.0.0.1",
            "[::1]",
            "a b.com",
        ] {
            let e = l.ligar(ruim, MOTIVO, vec![], Utc::now()).unwrap_err();
            assert!(e.contains("não é o domínio"), "{ruim}: {e}");
        }
        for meta in [
            "instagram.com",
            "https://web.whatsapp.com/",
            "m.facebook.com.",
        ] {
            let e = l.ligar(meta, MOTIVO, vec![], Utc::now()).unwrap_err();
            assert!(e.contains("Meta"), "{meta}: {e}");
        }
        assert!(l.ligar("a.com", "curto", vec![], Utc::now()).is_err());
        let com_senha = vec!["http://u:segredo@p:1".to_string()];
        let e = l.ligar("a.com", MOTIVO, com_senha, Utc::now()).unwrap_err();
        assert!(!e.contains("segredo"));
        assert_eq!(l.dominios.len(), 1);
    }

    #[test]
    fn vale_no_prazo_e_so_no_dominio() {
        let mut l = Lista::default();
        let agora = Utc::now();
        l.ligar("exemplo.com", MOTIVO, vec![], agora).unwrap();
        assert!(l.para(&url("https://a.b.exemplo.com/x"), agora).is_some());
        assert!(l.para(&url("https://naoexemplo.com/"), agora).is_none());
        let depois = agora + chrono::Duration::days(PRAZO_DIAS);
        assert!(l.para(&url("https://exemplo.com/"), depois).is_none());
        l.ligar("exemplo.com", "outro motivo qualquer", vec![], depois)
            .unwrap();
        assert_eq!(l.dominios.len(), 1);
        assert!(l.para(&url("https://exemplo.com/"), depois).is_some());
        // Escrito à mão no arquivo.
        l.dominios[0].dominio = "instagram.com".into();
        assert!(l.para(&url("https://www.instagram.com/"), depois).is_none());
        assert!(l.desligar("instagram.com") && l.dominios.is_empty());
    }

    #[test]
    fn grava_e_reabre() {
        let pasta = tempfile::tempdir().unwrap();
        let p = pasta.path().join("casa/furtivo.json");
        let mut l = Lista::abrir(&p).unwrap();
        assert!(l.dominios.is_empty());
        l.ligar("exemplo.com", MOTIVO, vec!["PROXY_1".into()], Utc::now())
            .unwrap();
        l.salvar(&p).unwrap();
        assert_eq!(Lista::abrir(&p).unwrap(), l);
        std::fs::write(&p, "{").unwrap();
        assert!(Lista::abrir(&p).is_err());
    }

    #[test]
    fn registro_nao_guarda_o_caminho() {
        let pasta = tempfile::tempdir().unwrap();
        let mut l = Lista::default();
        let d = l.ligar("exemplo.com", MOTIVO, vec![], Utc::now()).unwrap();
        registrar(
            pasta.path(),
            d,
            &url("https://a.exemplo.com/processo?n=1"),
            "http",
        );
        let t = std::fs::read_to_string(pasta.path().join("furtivo-uso.jsonl")).unwrap();
        assert!(t.contains("a.exemplo.com") && t.contains(MOTIVO), "{t}");
        assert!(!t.contains("processo"), "{t}");
    }

    #[test]
    fn cabecalhos_e_metadados_contam_a_mesma_historia() {
        let c: HashMap<_, _> = cabecalhos(150).into_iter().collect();
        assert!(c["sec-ch-ua"].contains("\"Google Chrome\";v=\"150\""));
        assert!(c["user-agent"].contains("Chrome/150.0.0.0"));
        let m = metadados_agente(150);
        assert_eq!(m["brands"][0]["version"], "150");
        assert_eq!(c["sec-ch-ua-platform"], format!("{}", m["platform"]));
        assert_eq!(versao_do_produto("HeadlessChrome/143.0.7499.4"), Some(143));
        assert_eq!(versao_do_produto("nada"), None);
    }

    #[test]
    fn proxy_lido_sem_vazar_a_senha() {
        let p = ler_proxy("P", "http://ana:s%40l@proxy.com:3128").unwrap();
        assert_eq!(p.endereco, "proxy.com:3128");
        assert_eq!(p.senha.as_deref(), Some("s@l"));
        assert!(!format!("{p:?}").contains("s@l") && !format!("{p:?}").contains("ana"));
        for ruim in ["socks5://u:segredo@x:1", "segredo", "http://"] {
            assert!(!ler_proxy("P", ruim).unwrap_err().contains("segredo"));
        }
    }

    #[test]
    fn rodizio_reveza_e_castiga() {
        let p = |n: &str| ler_proxy(n, "http://x:1").unwrap();
        let r = Rodizio::novo(vec![p("A"), p("B")]);
        let t = Instant::now();
        let s = Duration::from_secs;
        let nome = |t| r.escolher(t).unwrap().nome.clone();
        assert_eq!([nome(t), nome(t), nome(t)], ["A", "B", "A"]);
        for _ in 0..3 {
            r.anotar("A", false, t);
        }
        assert_eq!([nome(t), nome(t)], ["B", "B"]);
        assert_eq!(nome(t + s(61)), "A");
        r.anotar("A", false, t + s(61));
        assert_eq!([nome(t + s(150)), nome(t + s(150))], ["B", "B"]);
        // Todos de castigo: o que sai antes.
        for _ in 0..3 {
            r.anotar("B", false, t + s(61));
        }
        assert_eq!([nome(t + s(62)), nome(t + s(62))], ["B", "B"]);
        r.anotar("A", true, t + s(62));
        assert_eq!(nome(t + s(62)), "A");
        assert!(Rodizio::novo(vec![]).escolher(t).is_none());
    }

    async fn proxy_que_responde(
        resposta: &'static str,
    ) -> (ProxyFora, tokio::task::JoinHandle<String>) {
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let u = format!("http://ana:sol@{}", l.local_addr().unwrap());
        let pedido = tokio::spawn(async move {
            let (mut s, _) = l.accept().await.unwrap();
            let mut lido = vec![0; 1024];
            let n = s.read(&mut lido).await.unwrap();
            s.write_all(resposta.as_bytes()).await.unwrap();
            String::from_utf8_lossy(&lido[..n]).into_owned()
        });
        (ler_proxy("P", &u).unwrap(), pedido)
    }

    #[tokio::test]
    async fn tunel_pelo_proxy_nao_perde_dados() {
        let destino = "203.0.113.7:443".parse().unwrap();
        let (p, pedido) = proxy_que_responde("HTTP/1.1 200 OK\r\n\r\ndados").await;
        let mut s = tunel_por(&p, destino).await.unwrap();
        let mut dados = String::new();
        s.read_to_string(&mut dados).await.unwrap();
        assert_eq!(dados, "dados");
        let pedido = pedido.await.unwrap();
        assert!(pedido.starts_with("CONNECT 203.0.113.7:443 HTTP/1.1\r\n"));
        assert!(pedido.contains("Proxy-Authorization: Basic YW5hOnNvbA==\r\n"));

        let (p, _) = proxy_que_responde("HTTP/1.1 407 Auth\r\n\r\n").await;
        let e = tunel_por(&p, destino).await.unwrap_err();
        assert!(e.to_string().contains("407"), "{e}");
    }
}
