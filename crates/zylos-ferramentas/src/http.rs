//! `http.ler` e `http.requisitar` (F28.7): chamar qualquer API HTTP.
//!
//! - `http.ler`: GET (ou HEAD), efeito `Rede`, não pede aprovação por padrão.
//! - `http.requisitar`: qualquer método, efeito `EscritaExterna`, pede aprovação por padrão.
//!
//! O efeito de uma ferramenta é fixo no perfil (é ele que decide aprovação, paralelismo e
//! marca de "não confiável" em todo o laço), por isso a leitura e a escrita são duas
//! ferramentas em vez de uma só com o efeito mudando pelo método.
//!
//! Segredos vão por nome, `{{cofre:GITHUB_TOKEN}}`, em URL, cabeçalhos, consulta e corpo. A
//! troca pelo valor acontece aqui dentro, **depois** da validação dos argumentos e do egress
//! (que veem só o nome), e o valor que voltar na resposta é trocado de novo pelo nome: o
//! modelo nunca vê o segredo. Um segredo só sai para host listado em `[http] hosts` do bot,
//! por HTTPS, e só os nomes de `[http] segredos`.
//!
//! Mesma proteção contra SSRF do `web.ler` (endereço interno bloqueado, IP resolvido preso na
//! conexão), sem seguir redirecionamento (o 3xx volta com o `Location`), resposta limitada.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use regex::Regex;
use serde_json::{json, Map, Value};
use url::Url;

use crate::web::{resolver_seguro, OpcoesWeb};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

pub use zylos_pensar::bots::SecaoHttp as PoliticaHttp;

/// Onde buscar o valor de `{{cofre:NOME}}`.
type Busca = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;

#[derive(Clone, Default)]
pub struct Segredos(Option<Busca>);

impl std::fmt::Debug for Segredos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.0.is_some() {
            "Segredos(..)"
        } else {
            "Segredos(nenhum)"
        })
    }
}

impl Segredos {
    pub fn de(f: impl Fn(&str) -> Option<String> + Send + Sync + 'static) -> Self {
        Segredos(Some(Arc::new(f)))
    }

    pub fn de_pares(pares: &[(&str, &str)]) -> Self {
        let m: std::collections::HashMap<String, String> = pares
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        Self::de(move |k| m.get(k).cloned())
    }

    pub fn valor(&self, nome: &str) -> Option<String> {
        self.0
            .as_ref()
            .and_then(|f| f(nome))
            .filter(|v| !v.is_empty())
    }
}

/// Opções de rede das ferramentas HTTP.
#[derive(Debug, Clone)]
pub struct OpcoesHttp {
    /// Libera endereços internos e segredo por `http://` (só testes).
    pub permitir_privados: bool,
    pub max_bytes: usize,
    /// Quanto do corpo vai ao modelo (o resto é cortado com aviso).
    pub max_caracteres: usize,
    pub tempo_limite: Duration,
}

impl Default for OpcoesHttp {
    fn default() -> Self {
        OpcoesHttp {
            permitir_privados: false,
            max_bytes: 2 * 1024 * 1024,
            max_caracteres: 30_000,
            tempo_limite: Duration::from_secs(30),
        }
    }
}

impl OpcoesHttp {
    /// `ZYLOS_WEB_PERMITIR_PRIVADOS=1` libera a rede interna (o mesmo do `web.ler`).
    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Self {
        OpcoesHttp {
            permitir_privados: ambiente("ZYLOS_WEB_PERMITIR_PRIVADOS").as_deref() == Some("1"),
            ..Default::default()
        }
    }
}

/// Corpo do pedido.
#[derive(Debug, Clone, PartialEq)]
pub enum Corpo {
    Json(Value),
    Formulario(Vec<(String, String)>),
    Texto(String),
    Multipart {
        campos: Vec<(String, String)>,
        arquivo: Anexo,
    },
}

/// O arquivo de um [`Corpo::Multipart`].
#[derive(Debug, Clone, PartialEq)]
pub struct Anexo {
    pub campo: String,
    pub nome: String,
    pub tipo: String,
    pub bytes: Vec<u8>,
}

/// Um pedido ainda com `{{cofre:...}}`.
#[derive(Debug, Clone)]
pub struct Pedido {
    pub metodo: reqwest::Method,
    pub url: String,
    pub cabecalhos: Vec<(String, String)>,
    pub consulta: Vec<(String, String)>,
    pub corpo: Option<Corpo>,
}

/// Quem decide se um segredo pode ir para um endereço.
pub trait RegraSegredo: Send + Sync {
    /// `Err(motivo)` recusa.
    fn pode(&self, nome: &str, url: &Url) -> Result<(), String>;
    /// O pedido pode ir para este host? (independente de segredo)
    fn host_permitido(&self, url: &Url) -> Result<(), String>;
}

/// A regra do `[http]` do bot.
pub struct RegraDoBot<'a> {
    pub politica: &'a PoliticaHttp,
    pub exigir_https: bool,
}

impl RegraSegredo for RegraDoBot<'_> {
    fn pode(&self, nome: &str, url: &Url) -> Result<(), String> {
        let host = url.host_str().unwrap_or_default();
        if self.politica.hosts.is_empty() || !self.politica.segredo_permitido(nome) {
            return Err(format!(
                "o segredo {nome} não está liberado para este bot (ponha em `[http] segredos` e \
                 o host em `[http] hosts` do bot.toml)"
            ));
        }
        if !self.politica.host_permitido(host) {
            return Err(format!(
                "o segredo {nome} só vai para os hosts de `[http] hosts`; {host} não está lá"
            ));
        }
        if self.exigir_https && url.scheme() != "https" {
            return Err(format!("o segredo {nome} só vai por https"));
        }
        Ok(())
    }

    fn host_permitido(&self, url: &Url) -> Result<(), String> {
        let host = url.host_str().unwrap_or_default();
        if self.politica.hosts.is_empty() || self.politica.host_permitido(host) {
            Ok(())
        } else {
            Err(format!(
                "{host} não está em `[http] hosts` do bot ({})",
                self.politica.hosts.join(", ")
            ))
        }
    }
}

fn padrao_cofre() -> &'static Regex {
    static R: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"\{\{\s*cofre:([A-Za-z_][A-Za-z0-9_]{0,127})\s*\}\}").expect("regex válida")
    })
}

/// Os nomes de `{{cofre:...}}` num texto.
pub fn nomes_no_texto(t: &str, nomes: &mut BTreeSet<String>) {
    for c in padrao_cofre().captures_iter(t) {
        nomes.insert(c[1].to_string());
    }
}

fn nomes_no_json(v: &Value, nomes: &mut BTreeSet<String>) {
    match v {
        Value::String(s) => nomes_no_texto(s, nomes),
        Value::Array(a) => a.iter().for_each(|x| nomes_no_json(x, nomes)),
        Value::Object(o) => o.values().for_each(|x| nomes_no_json(x, nomes)),
        _ => {}
    }
}

/// O texto da pessoa não pode puxar um segredo: a credencial sairia publicada.
pub(crate) fn puxa_segredo(c: &Corpo) -> bool {
    match c {
        Corpo::Json(v) => cita_segredo(&v.to_string()),
        Corpo::Formulario(campos) | Corpo::Multipart { campos, .. } => {
            campos.iter().any(|(_, v)| cita_segredo(v))
        }
        Corpo::Texto(t) => cita_segredo(t),
    }
}

pub(crate) fn cita_segredo(t: &str) -> bool {
    padrao_cofre().is_match(t)
}

fn trocar(t: &str, valores: &[(String, String)], codificar: bool) -> String {
    padrao_cofre()
        .replace_all(t, |c: &regex::Captures| {
            let v = valores
                .iter()
                .find(|(n, _)| n == &c[1])
                .map(|(_, v)| v.as_str())
                .unwrap_or_default();
            if codificar {
                url::form_urlencoded::byte_serialize(v.as_bytes()).collect::<String>()
            } else {
                v.to_string()
            }
        })
        .into_owned()
}

fn trocar_json(v: &Value, valores: &[(String, String)]) -> Value {
    match v {
        Value::String(s) => Value::String(trocar(s, valores, false)),
        Value::Array(a) => Value::Array(a.iter().map(|x| trocar_json(x, valores)).collect()),
        Value::Object(o) => Value::Object(
            o.iter()
                .map(|(k, x)| (k.clone(), trocar_json(x, valores)))
                .collect(),
        ),
        x => x.clone(),
    }
}

/// Troca o valor de cada segredo usado pelo nome dele (resposta que ecoa o token).
pub fn esconder(t: &str, valores: &[(String, String)]) -> String {
    let mut s = t.to_string();
    for (n, v) in valores {
        if v.len() >= 4 {
            s = s.replace(v.as_str(), &format!("{{{{cofre:{n}}}}}"));
        }
    }
    s
}

/// A resposta, já com os segredos escondidos.
#[derive(Debug, Clone)]
pub struct Resposta {
    pub status: u16,
    pub tipo: String,
    pub location: Option<String>,
    pub corpo: String,
    pub bytes: usize,
    pub cortado: bool,
    pub segredos_usados: Vec<String>,
}

fn falhou(m: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::falhou(m)
}

fn invalido(m: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(m.into())
}

const CABECALHOS_PROIBIDOS: [&str; 7] = [
    "host",
    "content-length",
    "transfer-encoding",
    "connection",
    "upgrade",
    "te",
    "trailer",
];

/// Manda o pedido: confere host e segredos, troca os nomes pelos valores, conecta no IP
/// conferido e devolve a resposta com os segredos escondidos.
pub async fn enviar(
    p: &Pedido,
    op: &OpcoesHttp,
    segredos: &Segredos,
    regra: &dyn RegraSegredo,
) -> Result<Resposta, ErroFerramenta> {
    // 1) Host, sem segredo nenhum no endereço da máquina (seria vazamento por DNS).
    let marcado = padrao_cofre().replace_all(&p.url, "zylossegredo");
    let previa = Url::parse(&marcado).map_err(|e| invalido(format!("URL inválida: {e}")))?;
    if !matches!(previa.scheme(), "http" | "https") {
        return Err(invalido(format!(
            "esquema {} não é permitido; use http ou https",
            previa.scheme()
        )));
    }
    if !previa.username().is_empty() || previa.password().is_some() {
        return Err(invalido(
            "URL com usuário e senha não é permitida; use um cabeçalho com {{cofre:...}}",
        ));
    }
    let host = previa
        .host_str()
        .ok_or_else(|| invalido("URL sem host"))?
        .to_string();
    if host.to_ascii_lowercase().contains("zylossegredo") {
        return Err(ErroFerramenta::Negada(
            "segredo no nome da máquina não é permitido".into(),
        ));
    }
    regra
        .host_permitido(&previa)
        .map_err(ErroFerramenta::Negada)?;
    for (n, _) in &p.cabecalhos {
        if CABECALHOS_PROIBIDOS.contains(&n.to_ascii_lowercase().as_str()) {
            return Err(invalido(format!("o cabeçalho {n} é definido pelo zylos")));
        }
    }

    // 2) Quais segredos, e se cada um pode ir para lá.
    let mut nomes = BTreeSet::new();
    nomes_no_texto(&p.url, &mut nomes);
    for (_, v) in p.cabecalhos.iter().chain(&p.consulta) {
        nomes_no_texto(v, &mut nomes);
    }
    match &p.corpo {
        Some(Corpo::Json(v)) => nomes_no_json(v, &mut nomes),
        Some(Corpo::Formulario(f)) => f.iter().for_each(|(_, v)| nomes_no_texto(v, &mut nomes)),
        Some(Corpo::Texto(t)) => nomes_no_texto(t, &mut nomes),
        Some(Corpo::Multipart { campos, .. }) => campos
            .iter()
            .for_each(|(_, v)| nomes_no_texto(v, &mut nomes)),
        None => {}
    }
    let mut valores = Vec::new();
    for n in &nomes {
        regra.pode(n, &previa).map_err(ErroFerramenta::Negada)?;
        let v = segredos.valor(n).ok_or_else(|| {
            ErroFerramenta::Negada(format!(
                "não há segredo {n} no cofre (cadastre em Preferências → Cofre)"
            ))
        })?;
        valores.push((n.clone(), v));
    }

    // 3) Troca e conexão no IP conferido.
    let url = Url::parse(&trocar(&p.url, &valores, true))
        .map_err(|e| invalido(format!("URL inválida: {e}")))?;
    let opw = OpcoesWeb {
        permitir_privados: op.permitir_privados,
        ..Default::default()
    };
    let addr = resolver_seguro(&url, &opw).await?;
    let cliente = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .resolve(url.host_str().unwrap_or_default(), addr)
        .timeout(op.tempo_limite)
        .user_agent(opw.agente_usuario.clone())
        .build()
        .map_err(|e| falhou(e.to_string()))?;
    let mut pedido = cliente.request(p.metodo.clone(), url.clone());
    if !p.consulta.is_empty() {
        let q: Vec<(String, String)> = p
            .consulta
            .iter()
            .map(|(k, v)| (k.clone(), trocar(v, &valores, false)))
            .collect();
        pedido = pedido.query(&q);
    }
    for (n, v) in &p.cabecalhos {
        pedido = pedido.header(n.as_str(), trocar(v, &valores, false));
    }
    // Monta o corpo em bytes para gravar o recibo antes do envio.
    let (pedido, bytes_saida) = match &p.corpo {
        Some(Corpo::Json(v)) => {
            let b = serde_json::to_vec(&trocar_json(v, &valores))
                .map_err(|e| ErroFerramenta::passageiro(e.to_string()))?;
            (
                pedido
                    .header(reqwest::header::CONTENT_TYPE, "application/json")
                    .body(b.clone()),
                b,
            )
        }
        Some(Corpo::Formulario(f)) => {
            let f: Vec<(String, String)> = f
                .iter()
                .map(|(k, v)| (k.clone(), trocar(v, &valores, false)))
                .collect();
            let b = serde_urlencoded::to_string(&f)
                .map_err(|e| ErroFerramenta::passageiro(e.to_string()))?
                .into_bytes();
            (
                pedido
                    .header(
                        reqwest::header::CONTENT_TYPE,
                        "application/x-www-form-urlencoded",
                    )
                    .body(b.clone()),
                b,
            )
        }
        Some(Corpo::Texto(t)) => {
            let b = trocar(t, &valores, false).into_bytes();
            (pedido.body(b.clone()), b)
        }
        Some(Corpo::Multipart { campos, arquivo }) => {
            let campos: Vec<(String, String)> = campos
                .iter()
                .map(|(k, v)| (k.clone(), trocar(v, &valores, false)))
                .collect();
            let divisa = format!("zylos-{}", uuid::Uuid::new_v4().simple());
            let b = multipart(&campos, arquivo, &divisa);
            let tipo = format!("multipart/form-data; boundary={divisa}");
            (
                pedido
                    .header(reqwest::header::CONTENT_TYPE, tipo)
                    .body(b.clone()),
                b,
            )
        }
        None => {
            // Sem corpo: usa os bytes da URL completa (inclui consulta) como dado de saída.
            let b = url.as_str().as_bytes().to_vec();
            // Sem dizer que o corpo é vazio, a Microsoft e o Spotify recusam POST e PUT.
            if matches!(p.metodo.as_str(), "POST" | "PUT" | "PATCH") {
                pedido = pedido.header(reqwest::header::CONTENT_LENGTH, 0);
            }
            (pedido, b)
        }
    };

    // Grava o recibo de saída antes de enviar dados da pessoa.
    let destino =
        zylos_egress::recibo::Destino::de_url(zylos_egress::recibo::TipoDestino::Web, url.as_str());
    let consentimento = zylos_egress::recibo::Consentimento::Configuracao {
        chave: format!("ferramenta:http:{host}"),
    };
    if let Err(bloqueio) = zylos_egress::recibo::registrar(&destino, &bytes_saida, consentimento) {
        return Err(ErroFerramenta::passageiro(format!(
            "saída bloqueada antes do envio: {bloqueio:?}"
        )));
    }

    let mut r = pedido.send().await.map_err(|e| {
        let m = esconder(&e.to_string(), &valores);
        ErroFerramenta::passageiro(format!("falha ao chamar {host}: {m}"))
    })?;
    let status = r.status().as_u16();
    let cab = |n: reqwest::header::HeaderName| {
        r.headers()
            .get(n)
            .and_then(|v| v.to_str().ok())
            .map(|v| esconder(v, &valores))
    };
    let tipo = cab(reqwest::header::CONTENT_TYPE)
        .unwrap_or_default()
        .to_ascii_lowercase();
    let location = cab(reqwest::header::LOCATION);
    if r.content_length()
        .is_some_and(|n| n as usize > op.max_bytes)
    {
        return Err(falhou(format!(
            "a resposta passa do limite de {} bytes",
            op.max_bytes
        )));
    }
    let mut corpo = Vec::new();
    while let Some(pedaco) = r
        .chunk()
        .await
        .map_err(|e| ErroFerramenta::passageiro(e.to_string()))?
    {
        if corpo.len() + pedaco.len() > op.max_bytes {
            return Err(falhou(format!(
                "a resposta passa do limite de {} bytes",
                op.max_bytes
            )));
        }
        corpo.extend_from_slice(&pedaco);
    }
    let bytes = corpo.len();
    let mut texto = String::from_utf8_lossy(&corpo).into_owned();
    if tipo.contains("json") {
        if let Ok(v) = serde_json::from_str::<Value>(&texto) {
            texto = serde_json::to_string_pretty(&v).unwrap_or(texto);
        }
    }
    let mut texto = esconder(&texto, &valores);
    let cortado = texto.chars().count() > op.max_caracteres;
    if cortado {
        texto = texto.chars().take(op.max_caracteres).collect();
    }
    Ok(Resposta {
        status,
        tipo,
        location,
        corpo: texto,
        bytes,
        cortado,
        segredos_usados: nomes.into_iter().collect(),
    })
}

fn multipart(campos: &[(String, String)], a: &Anexo, divisa: &str) -> Vec<u8> {
    // Aspas e quebra de linha fechariam o nome e deixariam escrever outro cabeçalho.
    let limpo = |t: &str| t.replace(['"', '\r', '\n'], "_");
    let mut b = Vec::with_capacity(a.bytes.len() + 512);
    for (nome, valor) in campos {
        let parte = format!(
            "--{divisa}\r\nContent-Disposition: form-data; name=\"{}\"\r\n\r\n{valor}\r\n",
            limpo(nome)
        );
        b.extend_from_slice(parte.as_bytes());
    }
    let cabeca = format!(
        "--{divisa}\r\nContent-Disposition: form-data; name=\"{}\"; filename=\"{}\"\r\nContent-Type: {}\r\n\r\n",
        limpo(&a.campo),
        limpo(&a.nome),
        limpo(&a.tipo)
    );
    b.extend_from_slice(cabeca.as_bytes());
    b.extend_from_slice(&a.bytes);
    b.extend_from_slice(format!("\r\n--{divisa}--\r\n").as_bytes());
    b
}

/// A resposta como saída para o modelo. Status ≥ 400 vira erro (com o corpo, que costuma
/// explicar o problema), repetível em 429 e 5xx.
pub fn saida_da_resposta(r: Resposta, metodo: &str, url: &str) -> Result<Saida, ErroFerramenta> {
    let dados = json!({
        "metodo": metodo,
        "url": url,
        "status": r.status,
        "tipo": r.tipo,
        "bytes": r.bytes,
        "cortado": r.cortado,
        "segredos": r.segredos_usados,
    });
    if r.status >= 400 {
        let corpo: String = r.corpo.chars().take(2000).collect();
        return Err(ErroFerramenta::Falhou {
            mensagem: format!("{metodo} {url} respondeu HTTP {}: {corpo}", r.status),
            repetivel: r.status == 429 || r.status >= 500,
        });
    }
    let mut t = format!("HTTP {}", r.status);
    if !r.tipo.is_empty() {
        t.push_str(&format!("\ncontent-type: {}", r.tipo));
    }
    if let Some(l) = &r.location {
        t.push_str(&format!("\nlocation: {l}"));
    }
    t.push_str("\n\n");
    t.push_str(&r.corpo);
    if r.cortado {
        t.push_str("\n\n[resposta cortada; peça menos dados, por exemplo com paginação]");
    }
    Ok(Saida::texto(t).com_dados(dados))
}

fn pares(v: &Value, campo: &str) -> Result<Vec<(String, String)>, ErroFerramenta> {
    match v.get(campo) {
        None | Some(Value::Null) => Ok(vec![]),
        Some(Value::Object(o)) => o
            .iter()
            .map(|(k, x)| match x {
                Value::String(s) => Ok((k.clone(), s.clone())),
                Value::Number(_) | Value::Bool(_) => Ok((k.clone(), x.to_string())),
                _ => Err(invalido(format!("{campo}.{k} deve ser texto"))),
            })
            .collect(),
        Some(_) => Err(invalido(format!("{campo} deve ser um objeto"))),
    }
}

fn esquema_mapa(descricao: &str) -> Value {
    json!({
        "type": "object",
        "additionalProperties": {"type": ["string", "number", "boolean"]},
        "description": descricao
    })
}

fn esquema(com_metodo: bool) -> Value {
    let mut props = Map::new();
    if com_metodo {
        props.insert(
            "metodo".into(),
            json!({"type": "string", "enum": ["GET", "HEAD", "POST", "PUT", "PATCH", "DELETE"]}),
        );
    }
    props.insert(
        "url".into(),
        json!({"type": "string", "minLength": 8, "maxLength": 8000}),
    );
    props.insert(
        "cabecalhos".into(),
        esquema_mapa(
            "Cabeçalhos. Segredo por nome: {\"Authorization\": \"Bearer {{cofre:GITHUB_TOKEN}}\"}",
        ),
    );
    props.insert(
        "consulta".into(),
        esquema_mapa("Parâmetros da query string."),
    );
    if com_metodo {
        props.insert("json".into(), json!({"description": "Corpo JSON."}));
        props.insert(
            "formulario".into(),
            esquema_mapa("Corpo application/x-www-form-urlencoded."),
        );
        props.insert(
            "texto".into(),
            json!({"type": "string", "description": "Corpo em texto puro."}),
        );
    }
    let mut obrig = vec![json!("url")];
    if com_metodo {
        obrig.insert(0, json!("metodo"));
    }
    json!({
        "type": "object",
        "properties": props,
        "required": obrig,
        "additionalProperties": false
    })
}

/// `http.ler` ou `http.requisitar`.
pub struct FerramentaHttp {
    perfil: Perfil,
    op: OpcoesHttp,
    escrita: bool,
}

impl FerramentaHttp {
    pub fn ler(op: OpcoesHttp) -> Self {
        FerramentaHttp {
            perfil: Perfil::novo(
                "http.ler",
                "Faz um GET numa API HTTP e devolve status e corpo (JSON formatado). Para \
                 páginas para ler, prefira web.ler. Segredos vão por nome, nunca por valor: \
                 {\"Authorization\": \"Bearer {{cofre:NOME}}\"} (só para os hosts liberados \
                 no bot).",
                esquema(false),
                Efeito::Rede,
            )
            .com_tempo_limite(op.tempo_limite + Duration::from_secs(5)),
            op,
            escrita: false,
        }
    }

    pub fn requisitar(op: OpcoesHttp) -> Self {
        FerramentaHttp {
            perfil: Perfil::novo(
                "http.requisitar",
                "Chama uma API HTTP com qualquer método (POST, PUT, PATCH, DELETE...) e corpo \
                 JSON, formulário ou texto. Muda coisas fora daqui, por isso pede aprovação. \
                 Para só ler, use http.ler. Segredos por nome: {{cofre:NOME}}.",
                esquema(true),
                Efeito::EscritaExterna,
            )
            .com_equivalencia(&["metodo", "url"])
            .com_tempo_limite(op.tempo_limite + Duration::from_secs(5)),
            op,
            escrita: true,
        }
    }
}

/// As duas, com as opções do ambiente.
pub fn ferramentas(op: OpcoesHttp) -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(FerramentaHttp::ler(op.clone())),
        Arc::new(FerramentaHttp::requisitar(op)),
    ]
}

#[async_trait]
impl Ferramenta for FerramentaHttp {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let metodo = if self.escrita {
            a["metodo"].as_str().unwrap_or("GET").to_ascii_uppercase()
        } else {
            "GET".to_string()
        };
        let metodo_r = reqwest::Method::from_bytes(metodo.as_bytes())
            .map_err(|_| invalido(format!("método {metodo} inválido")))?;
        let corpo = if !self.escrita {
            None
        } else {
            let n = ["json", "formulario", "texto"]
                .iter()
                .filter(|c| a.get(**c).is_some_and(|v| !v.is_null()))
                .count();
            if n > 1 {
                return Err(invalido("use só um de json, formulario ou texto"));
            }
            if let Some(v) = a.get("json").filter(|v| !v.is_null()) {
                Some(Corpo::Json(v.clone()))
            } else if a.get("formulario").is_some_and(|v| !v.is_null()) {
                Some(Corpo::Formulario(pares(&a, "formulario")?))
            } else {
                a["texto"].as_str().map(|t| Corpo::Texto(t.to_string()))
            }
        };
        if corpo.is_some() && matches!(metodo.as_str(), "GET" | "HEAD") {
            return Err(invalido(format!("{metodo} não leva corpo")));
        }
        let url = a["url"].as_str().unwrap_or_default().to_string();
        let p = Pedido {
            metodo: metodo_r,
            url: url.clone(),
            cabecalhos: pares(&a, "cabecalhos")?,
            consulta: pares(&a, "consulta")?,
            corpo,
        };
        let regra = RegraDoBot {
            politica: &ctx.http,
            exigir_https: !self.op.permitir_privados,
        };
        let r = enviar(&p, &self.op, &ctx.segredos, &regra).await?;
        saida_da_resposta(r, &metodo, &url)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use axum::http::HeaderMap;
    use axum::routing::{any, get};
    use axum::{Json, Router};

    async fn subir(app: Router) -> String {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = format!("http://{}", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        end
    }

    async fn eco(
        metodo: axum::http::Method,
        cab: HeaderMap,
        uri: axum::http::Uri,
        corpo: String,
    ) -> Json<Value> {
        Json(json!({
            "metodo": metodo.as_str(),
            "auth": cab.get("authorization").and_then(|v| v.to_str().ok()),
            "uri": uri.to_string(),
            "corpo": corpo,
        }))
    }

    fn servidor() -> Router {
        Router::new()
            .route("/eco", any(eco))
            .route(
                "/erro",
                get(|| async { (axum::http::StatusCode::NOT_FOUND, "nada aqui") }),
            )
            .route(
                "/vai",
                get(|| async {
                    (
                        axum::http::StatusCode::FOUND,
                        [("location", "http://169.254.169.254/")],
                    )
                }),
            )
    }

    fn op() -> OpcoesHttp {
        OpcoesHttp {
            permitir_privados: true,
            ..Default::default()
        }
    }

    fn ctx(hosts: &[&str], segredos: &[&str]) -> Contexto {
        Contexto {
            segredos: Segredos::de_pares(&[("TOKEN_API", "tok-super-secreto-123")]),
            http: PoliticaHttp {
                hosts: hosts.iter().map(|s| s.to_string()).collect(),
                segredos: segredos.iter().map(|s| s.to_string()).collect(),
            },
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn segredo_por_nome_vai_e_volta_escondido() {
        let end = subir(servidor()).await;
        let f = FerramentaHttp::requisitar(op());
        let s = f
            .executar(
                json!({
                    "metodo": "POST",
                    "url": format!("{end}/eco?k={{{{cofre:TOKEN_API}}}}"),
                    "cabecalhos": {"Authorization": "Bearer {{cofre:TOKEN_API}}"},
                    "json": {"x": "valor {{cofre:TOKEN_API}}"}
                }),
                &ctx(&["127.0.0.1"], &["TOKEN_API"]),
            )
            .await
            .unwrap();
        let t = match &s.partes[0] {
            zylos_pensar::conversa::Parte::Texto { texto } => texto.clone(),
            p => panic!("{p:?}"),
        };
        assert!(t.starts_with("HTTP 200"), "{t}");
        assert!(
            !t.contains("tok-super-secreto-123"),
            "o valor não volta: {t}"
        );
        assert!(t.contains("Bearer {{cofre:TOKEN_API}}"), "{t}");
        assert!(t.contains("\"metodo\": \"POST\""), "{t}");
        assert_eq!(s.dados.unwrap()["segredos"], json!(["TOKEN_API"]));
    }

    #[tokio::test]
    async fn segredo_recusado_fora_da_politica() {
        let end = subir(servidor()).await;
        let f = FerramentaHttp::ler(op());
        let pedir = |c: Contexto| {
            let f = &f;
            let end = end.clone();
            async move {
                f.executar(
                    json!({"url": format!("{end}/eco"), "cabecalhos": {"X": "{{cofre:TOKEN_API}}"}}),
                    &c,
                )
                .await
            }
        };
        // Sem [http]: nenhum segredo.
        assert!(matches!(
            pedir(ctx(&[], &[])).await,
            Err(ErroFerramenta::Negada(_))
        ));
        // Host liberado, segredo não.
        assert!(matches!(
            pedir(ctx(&["127.0.0.1"], &["OUTRO"])).await,
            Err(ErroFerramenta::Negada(_))
        ));
        // Segredo liberado, host não.
        assert!(matches!(
            pedir(ctx(&["api.exemplo.com"], &["TOKEN_API"])).await,
            Err(ErroFerramenta::Negada(_))
        ));
        // Tudo certo.
        assert!(pedir(ctx(&["127.0.0.1"], &["*"])).await.is_ok());
        // Segredo que não existe.
        let r = f
            .executar(
                json!({"url": format!("{end}/eco"), "cabecalhos": {"X": "{{cofre:NAO_HA}}"}}),
                &ctx(&["127.0.0.1"], &["*"]),
            )
            .await;
        assert!(matches!(r, Err(ErroFerramenta::Negada(m)) if m.contains("NAO_HA")));
        // Segredo no nome da máquina.
        let r = f
            .executar(
                json!({"url": "https://{{cofre:TOKEN_API}}.exemplo.com/"}),
                &ctx(&["*.exemplo.com"], &["*"]),
            )
            .await;
        assert!(r.is_err());
    }

    #[tokio::test]
    async fn hosts_do_bot_ssrf_e_https() {
        let end = subir(servidor()).await;
        // Sem permitir privados: loopback bloqueado.
        let f = FerramentaHttp::ler(OpcoesHttp::default());
        let r = f
            .executar(json!({"url": format!("{end}/eco")}), &Contexto::default())
            .await;
        assert!(matches!(r, Err(ErroFerramenta::Negada(m)) if m.contains("SSRF")));
        // Com [http] hosts, outro host é recusado antes de conectar.
        let f = FerramentaHttp::ler(op());
        let r = f
            .executar(
                json!({"url": format!("{end}/eco")}),
                &ctx(&["api.exemplo.com"], &[]),
            )
            .await;
        assert!(matches!(r, Err(ErroFerramenta::Negada(m)) if m.contains("[http] hosts")));
        // Segredo por http:// sem permitir privados.
        let regra = RegraDoBot {
            politica: &PoliticaHttp {
                hosts: vec!["api.exemplo.com".into()],
                segredos: vec!["*".into()],
            },
            exigir_https: true,
        };
        assert!(regra
            .pode("X", &Url::parse("http://api.exemplo.com/").unwrap())
            .is_err());
        assert!(regra
            .pode("X", &Url::parse("https://api.exemplo.com/").unwrap())
            .is_ok());
        assert!(regra
            .pode(
                "X",
                &Url::parse("https://api.exemplo.com.mal.com/").unwrap()
            )
            .is_err());
    }

    #[tokio::test]
    async fn erro_redirecionamento_e_limites() {
        let end = subir(servidor()).await;
        let f = FerramentaHttp::ler(op());
        let r = f
            .executar(json!({"url": format!("{end}/erro")}), &Contexto::default())
            .await;
        assert!(
            matches!(&r, Err(ErroFerramenta::Falhou { mensagem, repetivel: false }) if mensagem.contains("404") && mensagem.contains("nada aqui")),
            "{r:?}"
        );
        // 3xx não é seguido (o destino seria metadados de nuvem).
        let s = f
            .executar(json!({"url": format!("{end}/vai")}), &Contexto::default())
            .await
            .unwrap();
        assert_eq!(s.dados.unwrap()["status"], 302);
        let req = FerramentaHttp::requisitar(op());
        let r = req
            .executar(
                json!({"metodo": "GET", "url": format!("{end}/eco"), "json": {}}),
                &Contexto::default(),
            )
            .await;
        assert!(matches!(r, Err(ErroFerramenta::ArgumentosInvalidos(_))));
        let r = req
            .executar(
                json!({"metodo": "POST", "url": format!("{end}/eco"), "cabecalhos": {"Host": "x"}}),
                &Contexto::default(),
            )
            .await;
        assert!(matches!(r, Err(ErroFerramenta::ArgumentosInvalidos(_))));
        let pequeno = OpcoesHttp {
            max_bytes: 10,
            ..op()
        };
        let r = FerramentaHttp::ler(pequeno)
            .executar(json!({"url": format!("{end}/eco")}), &Contexto::default())
            .await;
        assert!(r.is_err());
    }

    #[test]
    fn perfis() {
        let l = FerramentaHttp::ler(OpcoesHttp::default());
        assert_eq!(l.perfil().efeito, Efeito::Rede);
        let r = FerramentaHttp::requisitar(OpcoesHttp::default());
        assert!(r.perfil().pede_aprovacao_por_padrao());
        assert!(r.perfil().envia_para_fora);
        let mut reg = crate::Registro::novo();
        for f in ferramentas(OpcoesHttp::default()) {
            reg.registrar_arc(f).unwrap();
        }
        assert_eq!(
            esconder("a tok-1234 b", &[("T".into(), "tok-1234".into())]),
            "a {{cofre:T}} b"
        );
    }
}
