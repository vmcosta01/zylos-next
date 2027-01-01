//! O rastreamento: fila (BFS, DFS ou melhor primeiro), filtros, `robots.txt`, `sitemap.xml`,
//! limite por domínio, cache condicional (ETag / Last-Modified) e checkpoint em disco para
//! retomar do ponto em que parou.
//!
//! Disco, em `dir`:
//! - `<id>/estado.json`: pedido, fila, URLs vistas e contadores (o checkpoint).
//! - `<id>/paginas/00001.json`...: uma página por arquivo, na ordem em que foram lidas.
//! - `cache/<sha256 da url>.json`: HTML, ETag e Last-Modified da última busca.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::sync::{broadcast, Mutex};
use tokio_util::sync::CancellationToken;
use url::Url;
use zylos_ferramentas::documento_web;
pub use zylos_ferramentas::furtivo::{self, Uso};
use zylos_ferramentas::procedencia::Procedencia;
pub use zylos_ferramentas::renderizar::Renderizador;
use zylos_ferramentas::renderizar::{desafio_anti_robo, ERRO_DESAFIO};
use zylos_ferramentas::roteiro::{AcaoPagina, CookieSimples, Roteiro};
use zylos_ferramentas::web::{baixar, baixar_para_ler, nome_do_arquivo, OpcoesWeb};

use crate::adaptativo::{Impressoes, Troca};
use crate::ajuste::{ajustado, cobertura, nota_link, palavras};
use crate::ancoragem::ancorar;
use crate::extrair::{
    analisar, conferir, mesmo_site, normalizar, por_seletores, Documento, EsquemaSeletores,
};

/// Mais páginas que isto num rastreamento.
pub const MAX_PAGINAS: usize = 5000;
const MAX_HTML: usize = 5 * 1024 * 1024;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Modo {
    #[default]
    Bfs,
    Dfs,
    /// Melhor primeiro: os links mais parecidos com a `consulta` vão na frente.
    Melhor,
}

/// Extração estruturada de cada página.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Extracao {
    /// Seletores CSS, sem LLM.
    Seletores(EsquemaSeletores),
    /// LLM com JSON Schema: a resposta é validada e, se falhar, o modelo corrige.
    Llm {
        esquema: Value,
        #[serde(default)]
        instrucao: Option<String>,
        /// Bot cujo modelo faz a extração (no gateway).
        #[serde(default)]
        bot: Option<String>,
    },
}

fn padrao_profundidade() -> u32 {
    2
}
fn padrao_max() -> usize {
    50
}
fn verdade() -> bool {
    true
}
fn padrao_por_segundo() -> f64 {
    2.0
}
fn padrao_paralelo() -> usize {
    4
}
fn padrao_minimo() -> f64 {
    0.25
}
fn padrao_peso() -> f64 {
    0.5
}

/// Com que sessão buscar as páginas (sites com login).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sessao {
    /// Perfil de navegador com login já feito (no gateway: `POST /crawl/perfis`). As páginas
    /// abrem nele e os cookies dele vão também nas buscas sem navegador.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub perfil: Option<String>,
    /// Cookies dados na hora (ficam gravados no estado do rastreamento; para segredo, use
    /// `cofre`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cookies: Vec<CookieSimples>,
    /// Nome de um valor do cofre com os cookies (lista JSON ou `a=1; b=2`). Lido na hora de
    /// rodar e nunca gravado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cofre: Option<String>,
}

/// O que [`Credenciais`] devolve para uma [`Sessao`].
#[derive(Debug, Clone, Default)]
pub struct SessaoPronta {
    pub perfil: Option<PathBuf>,
    pub cookies: Vec<CookieSimples>,
}

/// Filtro de relevância: a página que fica abaixo de `minimo` é marcada como irrelevante e
/// os links dela não são seguidos. A nota junta as palavras da consulta presentes (título
/// conta mais) com a similaridade por embeddings, quando há um [`Embutidor`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FiltroRelevancia {
    /// Sem ela, vale a `consulta` do pedido.
    #[serde(default)]
    pub consulta: Option<String>,
    #[serde(default = "padrao_minimo")]
    pub minimo: f64,
    /// Peso da parte por embeddings (0 = só palavras).
    #[serde(default = "padrao_peso")]
    pub peso_embedding: f64,
}

/// Orçamento do rastreamento fundo: para no que vier primeiro.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Orcamento {
    #[serde(default)]
    pub segundos: Option<u64>,
    #[serde(default)]
    pub bytes: Option<u64>,
    /// Para depois de tantas páginas irrelevantes seguidas (precisa do `filtro`).
    #[serde(default)]
    pub irrelevantes_seguidas: Option<u32>,
}

/// O que rastrear.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pedido {
    pub url: String,
    #[serde(default)]
    pub modo: Modo,
    #[serde(default = "padrao_profundidade")]
    pub profundidade: u32,
    #[serde(default = "padrao_max")]
    pub max_paginas: usize,
    #[serde(default = "verdade")]
    pub mesmo_dominio: bool,
    /// Globs de URL (`*` dentro de um segmento, `**` qualquer coisa). Vazio = tudo.
    #[serde(default)]
    pub incluir: Vec<String>,
    #[serde(default)]
    pub excluir: Vec<String>,
    /// Regex que a URL precisa casar.
    #[serde(default)]
    pub regex: Option<String>,
    /// Para o modo `melhor` e para o Markdown ajustado.
    #[serde(default)]
    pub consulta: Option<String>,
    /// Lê o `sitemap.xml` (e os listados no `robots.txt`) para achar páginas.
    #[serde(default)]
    pub sitemap: bool,
    /// Requisições por segundo a um mesmo domínio.
    #[serde(default = "padrao_por_segundo")]
    pub por_segundo: f64,
    #[serde(default = "padrao_paralelo")]
    pub paralelo: usize,
    #[serde(default = "verdade")]
    pub respeitar_robots: bool,
    /// Página que parece precisar de JavaScript é aberta no navegador (se houver um).
    #[serde(default = "verdade")]
    pub renderizar_js: bool,
    #[serde(default)]
    pub extracao: Option<Extracao>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sessao: Option<Sessao>,
    /// Ações no navegador antes de ler cada página (rolar, clicar em "mais", esperar).
    /// Com ações, toda página abre no navegador.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub acoes: Vec<AcaoPagina>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filtro: Option<FiltroRelevancia>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orcamento: Option<Orcamento>,
    /// Links com nota menor que esta (0 a 1, palavras da consulta no link) não entram na
    /// fila. Só vale com `consulta`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nota_minima_link: Option<f64>,
}

impl Pedido {
    pub fn novo(url: impl Into<String>) -> Self {
        serde_json::from_value(json!({"url": url.into()})).expect("pedido mínimo")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Situacao {
    Rodando,
    Concluido,
    Cancelado,
    Falhou,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub url: String,
    pub profundidade: u32,
    #[serde(default)]
    pub nota: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Erro {
    pub url: String,
    pub erro: String,
}

/// O checkpoint de um rastreamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Estado {
    pub id: String,
    pub pedido: Pedido,
    pub situacao: Situacao,
    pub fila: Vec<Item>,
    pub vistos: BTreeSet<String>,
    pub paginas: usize,
    /// Quantas vieram do cache sem baixar de novo (304 ou cópia salva).
    pub do_cache: usize,
    pub erros: Vec<Erro>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motivo: Option<String>,
    pub criado_em: DateTime<Utc>,
    pub atualizado_em: DateTime<Utc>,
    /// Bytes de HTML lidos (para o orçamento).
    #[serde(default)]
    pub bytes: u64,
    /// Segundos rodando, somadas as retomadas (para o orçamento).
    #[serde(default)]
    pub segundos: f64,
    /// Páginas abaixo do filtro de relevância.
    #[serde(default)]
    pub irrelevantes: usize,
    #[serde(default)]
    pub irrelevantes_seguidas: u32,
}

impl Estado {
    /// Visão curta, sem a fila e as URLs vistas.
    pub fn resumo(&self) -> Value {
        json!({
            "id": self.id,
            "url": self.pedido.url,
            "modo": self.pedido.modo,
            "situacao": self.situacao,
            "paginas": self.paginas,
            "do_cache": self.do_cache,
            "na_fila": self.fila.len(),
            "erros": self.erros.len(),
            "irrelevantes": self.irrelevantes,
            "bytes": self.bytes,
            "segundos": (self.segundos * 10.0).round() / 10.0,
            "motivo": self.motivo,
            "criado_em": self.criado_em,
            "atualizado_em": self.atualizado_em,
        })
    }
}

/// Uma página rastreada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResultadoPagina {
    pub n: usize,
    pub url: String,
    pub profundidade: u32,
    pub status: u16,
    pub do_cache: bool,
    pub renderizada: bool,
    #[serde(default)]
    pub procedencia: Procedencia,
    pub documento: Documento,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ajustado: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extraido: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub erro_extracao: Option<String>,
    /// Seletores que não achavam mais nada e foram trocados pelo elemento parecido (69.4).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trocas: Vec<Troca>,
    /// Nota de relevância (0 a 1), com o filtro ligado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relevancia: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relevante: Option<bool>,
}

/// Resolve o perfil e os cookies do cofre de uma [`Sessao`] para o rastreamento `id` (o
/// gateway sabe de que tenant ele é).
#[async_trait]
pub trait Credenciais: Send + Sync {
    async fn resolver(&self, id: &str, s: &Sessao) -> Result<SessaoPronta, String>;
}

/// Similaridade por significado entre a consulta e o texto, já na escala de 0 a 1.
#[async_trait]
pub trait Embutidor: Send + Sync {
    async fn similaridade(&self, consulta: &str, texto: &str) -> Result<f64, String>;
}

/// Um modelo que completa um pedido de texto (para a extração por LLM).
#[async_trait]
pub trait ExtratorLlm: Send + Sync {
    async fn completar(
        &self,
        bot: Option<&str>,
        sistema: &str,
        pedido: &str,
    ) -> Result<String, String>;
}

/// Glob de URL → regex. `**` casa qualquer coisa, `*` não passa de `/`, `?` um caractere.
pub fn glob(padrao: &str) -> Result<regex::Regex, String> {
    let mut r = String::from("^");
    let mut it = padrao.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '*' if it.peek() == Some(&'*') => {
                it.next();
                r.push_str(".*");
            }
            '*' => r.push_str("[^/]*"),
            '?' => r.push('.'),
            c => r.push_str(&regex::escape(&c.to_string())),
        }
    }
    r.push('$');
    regex::Regex::new(&r).map_err(|e| format!("glob {padrao:?}: {e}"))
}

/// De quem é o rastreamento `id` (as impressões de um dono não servem a outro).
pub type DonoDe = Arc<dyn Fn(&str) -> String + Send + Sync>;

struct Filtros {
    raiz: Url,
    mesmo_dominio: bool,
    incluir: Vec<regex::Regex>,
    excluir: Vec<regex::Regex>,
    regex: Option<regex::Regex>,
}

impl Filtros {
    fn de(p: &Pedido, raiz: &Url) -> Result<Self, String> {
        Ok(Filtros {
            raiz: raiz.clone(),
            mesmo_dominio: p.mesmo_dominio,
            incluir: p
                .incluir
                .iter()
                .map(|g| glob(g))
                .collect::<Result<_, _>>()?,
            excluir: p
                .excluir
                .iter()
                .map(|g| glob(g))
                .collect::<Result<_, _>>()?,
            regex: p
                .regex
                .as_deref()
                .map(regex::Regex::new)
                .transpose()
                .map_err(|e| format!("regex: {e}"))?,
        })
    }

    fn aceita(&self, u: &Url) -> bool {
        let s = u.as_str();
        (!self.mesmo_dominio || mesmo_site(u, &self.raiz))
            && (self.incluir.is_empty() || self.incluir.iter().any(|r| r.is_match(s)))
            && !self.excluir.iter().any(|r| r.is_match(s))
            && self.regex.as_ref().is_none_or(|r| r.is_match(s))
            && !parece_arquivo(u)
    }
}

/// Link para arquivo que não se lê (imagem, zip...). PDF e DOCX são lidos (F69.2).
fn parece_arquivo(u: &Url) -> bool {
    let p = u.path().to_ascii_lowercase();
    [
        ".png", ".jpg", ".jpeg", ".gif", ".webp", ".svg", ".ico", ".zip", ".gz", ".tar", ".mp4",
        ".mp3", ".webm", ".woff", ".woff2", ".ttf", ".css", ".js", ".exe", ".dmg",
    ]
    .iter()
    .any(|e| p.ends_with(e))
}

#[derive(Serialize, Deserialize)]
struct Cache {
    url: String,
    etag: Option<String>,
    modificado: Option<String>,
    html: String,
    /// PDF ou DOCX já lido (aí `html` é vazio).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    documento: Option<Documento>,
}

/// O que [`Rastreador::buscar`] trouxe.
struct Buscada {
    status: u16,
    html: String,
    do_cache: bool,
    renderizada: bool,
    procedencia: Procedencia,
    documento: Option<Documento>,
    bytes: usize,
}

/// PDF ou DOCX baixado como [`Documento`]. Os avisos (escaneado, cortado) vão no texto.
async fn ler_documento(
    url: &Url,
    corpo: Vec<u8>,
    formato: documento_web::Formato,
) -> Result<Documento, String> {
    let d = documento_web::ler(corpo, formato, 1).await?;
    let mut markdown = String::new();
    for a in &d.avisos {
        markdown.push_str(&format!("Aviso: {a}\n"));
    }
    if !markdown.is_empty() {
        markdown.push('\n');
    }
    markdown.push_str(&d.texto);
    Ok(Documento {
        url: url.to_string(),
        titulo: if d.titulo.is_empty() {
            nome_do_arquivo(url)
        } else {
            d.titulo
        },
        markdown,
        metadados: [("formato".to_string(), formato.nome().to_string())].into(),
        ..Default::default()
    })
}

fn escrever_atomico(p: &Path, v: &impl Serialize) -> Result<(), String> {
    let tmp = p.with_extension("tmp");
    let b = serde_json::to_vec(v).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, b).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, p).map_err(|e| e.to_string())
}

fn id_valido(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// O rastreador. Clone barato.
#[derive(Clone)]
pub struct Rastreador {
    pub dir: PathBuf,
    pub op: OpcoesWeb,
    renderizador: Option<Arc<dyn Renderizador>>,
    extrator: Option<Arc<dyn ExtratorLlm>>,
    credenciais: Option<Arc<dyn Credenciais>>,
    embutidor: Option<Arc<dyn Embutidor>>,
    impressoes: Option<(Arc<Impressoes>, DonoDe)>,
    /// Próximo horário livre de cada domínio (limite por domínio).
    agenda: Arc<Mutex<HashMap<String, Instant>>>,
    robots: Arc<Mutex<HashMap<String, Option<Arc<texting_robots::Robot>>>>>,
}

impl Rastreador {
    pub fn novo(dir: impl Into<PathBuf>, op: OpcoesWeb) -> Self {
        Rastreador {
            dir: dir.into(),
            op,
            renderizador: None,
            extrator: None,
            credenciais: None,
            embutidor: None,
            impressoes: None,
            agenda: Arc::default(),
            robots: Arc::default(),
        }
    }

    pub fn com_renderizador(mut self, r: Arc<dyn Renderizador>) -> Self {
        self.renderizador = Some(r);
        self
    }

    pub fn com_extrator(mut self, e: Arc<dyn ExtratorLlm>) -> Self {
        self.extrator = Some(e);
        self
    }

    pub fn com_credenciais(mut self, c: Arc<dyn Credenciais>) -> Self {
        self.credenciais = Some(c);
        self
    }

    /// Onde guardar as impressões dos elementos (69.4) e de quem é cada rastreamento.
    pub fn com_impressoes(mut self, i: Arc<Impressoes>, dono: DonoDe) -> Self {
        self.impressoes = Some((i, dono));
        self
    }

    pub fn com_embutidor(mut self, e: Arc<dyn Embutidor>) -> Self {
        self.embutidor = Some(e);
        self
    }

    /// A pasta do rastreamento `id` (estado, páginas e o que mais quem usa quiser guardar).
    pub fn pasta(&self, id: &str) -> PathBuf {
        self.dir.join(id)
    }

    /// Valida o pedido e grava o estado inicial.
    pub fn criar(&self, mut pedido: Pedido) -> Result<Estado, String> {
        let raiz = Url::parse(pedido.url.trim()).map_err(|e| format!("URL inválida: {e}"))?;
        if !matches!(raiz.scheme(), "http" | "https") {
            return Err("use uma URL http ou https".into());
        }
        Filtros::de(&pedido, &raiz)?;
        if pedido.max_paginas == 0 || pedido.max_paginas > MAX_PAGINAS {
            return Err(format!("max_paginas vai de 1 a {MAX_PAGINAS}"));
        }
        if pedido.profundidade > 20 {
            return Err("profundidade vai até 20".into());
        }
        if pedido.modo == Modo::Melhor && pedido.consulta.as_deref().is_none_or(str::is_empty) {
            return Err("o modo melhor precisa de uma consulta".into());
        }
        if let Some(Extracao::Llm { esquema, .. }) = &pedido.extracao {
            jsonschema::JSONSchema::compile(esquema)
                .map_err(|e| format!("esquema de extração inválido: {e}"))?;
            if self.extrator.is_none() {
                return Err("extração por LLM não está disponível aqui".into());
            }
        }
        if let Some(Extracao::Seletores(e)) = &pedido.extracao {
            conferir(e)?;
        }
        if let Some(s) = &pedido.sessao {
            if (s.perfil.is_some() || s.cofre.is_some()) && self.credenciais.is_none() {
                return Err("perfis e cookies do cofre não estão disponíveis aqui".into());
            }
            if s.perfil.is_some() && self.renderizador.is_none() {
                return Err("perfil precisa de navegador, e não há um aqui".into());
            }
        }
        if !pedido.acoes.is_empty() && self.renderizador.is_none() {
            return Err("ações precisam de navegador, e não há um aqui".into());
        }
        if pedido.acoes.len() > 50 {
            return Err("no máximo 50 ações".into());
        }
        if let Some(f) = &pedido.filtro {
            if !(0.0..=1.0).contains(&f.minimo) || !(0.0..=1.0).contains(&f.peso_embedding) {
                return Err("filtro: minimo e peso_embedding vão de 0 a 1".into());
            }
            let c = f.consulta.as_deref().or(pedido.consulta.as_deref());
            if c.is_none_or(|c| palavras(c).is_empty()) {
                return Err("o filtro de relevância precisa de uma consulta".into());
            }
        }
        if let Some(n) = pedido.nota_minima_link {
            if !(0.0..=1.0).contains(&n) {
                return Err("nota_minima_link vai de 0 a 1".into());
            }
        }
        pedido.url = raiz.to_string();
        pedido.por_segundo = pedido.por_segundo.clamp(0.1, 50.0);
        pedido.paralelo = pedido.paralelo.clamp(1, 16);
        let agora = Utc::now();
        let id = format!(
            "{}-{:08x}",
            agora.format("%Y%m%d%H%M%S"),
            rand_u32(&pedido.url)
        );
        let e = Estado {
            id: id.clone(),
            fila: vec![Item {
                url: pedido.url.clone(),
                profundidade: 0,
                nota: 1.0,
            }],
            vistos: BTreeSet::from([pedido.url.clone()]),
            pedido,
            situacao: Situacao::Rodando,
            paginas: 0,
            do_cache: 0,
            erros: Vec::new(),
            motivo: None,
            criado_em: agora,
            atualizado_em: agora,
            bytes: 0,
            segundos: 0.0,
            irrelevantes: 0,
            irrelevantes_seguidas: 0,
        };
        std::fs::create_dir_all(self.pasta(&id).join("paginas")).map_err(|e| e.to_string())?;
        self.salvar(&e)?;
        Ok(e)
    }

    fn salvar(&self, e: &Estado) -> Result<(), String> {
        escrever_atomico(&self.pasta(&e.id).join("estado.json"), e)
    }

    pub fn estado(&self, id: &str) -> Option<Estado> {
        if !id_valido(id) {
            return None;
        }
        let b = std::fs::read(self.pasta(id).join("estado.json")).ok()?;
        serde_json::from_slice(&b).ok()
    }

    /// Páginas de `desde` (1 = a primeira) em diante, até `limite`.
    pub fn paginas(&self, id: &str, desde: usize, limite: usize) -> Vec<ResultadoPagina> {
        if !id_valido(id) {
            return Vec::new();
        }
        let pasta = self.pasta(id).join("paginas");
        (desde.max(1)..)
            .take(limite)
            .map_while(|n| {
                let b = std::fs::read(pasta.join(format!("{n:05}.json"))).ok()?;
                serde_json::from_slice(&b).ok()
            })
            .collect()
    }

    /// Todos os rastreamentos, do mais novo ao mais velho.
    pub fn listar(&self) -> Vec<Estado> {
        let mut v: Vec<Estado> = std::fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter_map(|e| self.estado(&e.file_name().to_string_lossy()))
            .collect();
        v.sort_by_key(|e| std::cmp::Reverse(e.criado_em));
        v
    }

    /// Os que pararam no meio (o processo caiu): para retomar.
    pub fn interrompidos(&self) -> Vec<String> {
        self.listar()
            .into_iter()
            .filter(|e| e.situacao == Situacao::Rodando)
            .map(|e| e.id)
            .collect()
    }

    /// Marca como cancelado sem rodar (quando nenhuma tarefa está com ele).
    pub fn marcar_cancelado(&self, id: &str) -> Option<Estado> {
        let mut e = self.estado(id)?;
        if e.situacao == Situacao::Rodando {
            e.situacao = Situacao::Cancelado;
            e.motivo = Some("cancelado".into());
            e.atualizado_em = Utc::now();
            self.salvar(&e).ok()?;
        }
        Some(e)
    }

    async fn esperar_vez(&self, host: &str, por_segundo: f64, atraso_robots: Option<f32>) {
        let intervalo = Duration::from_secs_f64(
            (1.0 / por_segundo).max(atraso_robots.unwrap_or(0.0).min(30.0) as f64),
        );
        let quando = {
            let mut a = self.agenda.lock().await;
            let agora = Instant::now();
            let livre = a.get(host).copied().unwrap_or(agora).max(agora);
            a.insert(host.to_string(), livre + intervalo);
            livre
        };
        tokio::time::sleep_until(quando.into()).await;
    }

    async fn robot(&self, u: &Url) -> Option<Arc<texting_robots::Robot>> {
        let chave = format!("{}://{}", u.scheme(), u.host_str().unwrap_or(""));
        if let Some(r) = self.robots.lock().await.get(&chave) {
            return r.clone();
        }
        let r = match u.join("/robots.txt") {
            Ok(ru) => match baixar(ru.as_str(), &self.op, 512 * 1024).await {
                Ok(p) if p.status == 200 => {
                    texting_robots::Robot::new(&self.op.agente_usuario, &p.corpo)
                        .ok()
                        .map(Arc::new)
                }
                _ => None,
            },
            Err(_) => None,
        };
        self.robots.lock().await.insert(chave, r.clone());
        r
    }

    async fn sitemaps(&self, raiz: &Url) -> Vec<String> {
        let mut fila: Vec<String> = Vec::new();
        if let Some(r) = self.robot(raiz).await {
            fila.extend(r.sitemaps.iter().cloned());
        }
        if let Ok(s) = raiz.join("/sitemap.xml") {
            if !fila.contains(&s.to_string()) {
                fila.push(s.to_string());
            }
        }
        let loc = regex::Regex::new(r"(?is)<loc>\s*(.*?)\s*</loc>").expect("regex fixa");
        let mut urls = Vec::new();
        let mut lidos = 0;
        while let Some(s) = fila.pop() {
            lidos += 1;
            if lidos > 20 {
                break;
            }
            let Ok(p) = baixar(&s, &self.op, MAX_HTML).await else {
                continue;
            };
            if p.status != 200 {
                continue;
            }
            let t = String::from_utf8_lossy(&p.corpo);
            let indice = t.contains("<sitemapindex");
            for c in loc.captures_iter(&t) {
                let u = c[1].replace("&amp;", "&");
                if indice {
                    fila.push(u);
                } else {
                    urls.push(u);
                }
            }
        }
        urls
    }

    /// Busca uma página: cache condicional, `robots.txt`, limite por domínio e, se a página
    /// parecer precisar de JavaScript, o navegador. Com ações ou perfil, abre direto no
    /// navegador. Com sessão, o cache em disco não é usado (o conteúdo é de quem logou).
    async fn buscar(
        &self,
        p: &Pedido,
        url: &Url,
        sessao: &SessaoPronta,
    ) -> Result<Buscada, String> {
        let host = url.host_str().unwrap_or("").to_string();
        let robot = if p.respeitar_robots {
            self.robot(url).await
        } else {
            None
        };
        if let Some(r) = &robot {
            if !r.allowed(url.as_str()) {
                return Err("bloqueada pelo robots.txt".into());
            }
        }
        self.esperar_vez(&host, p.por_segundo, robot.as_ref().and_then(|r| r.delay))
            .await;
        if !p.acoes.is_empty() || sessao.perfil.is_some() {
            let r = self
                .renderizador
                .as_ref()
                .ok_or("ações e perfil precisam de navegador")?;
            if r.pago() {
                return Err("ações e perfil não usam o navegador pago".into());
            }
            let roteiro = Roteiro {
                perfil: sessao.perfil.clone(),
                cookies: sessao.cookies.clone(),
                acoes: p.acoes.clone(),
            };
            let html = r.renderizar_roteiro(url.as_str(), &roteiro).await?;
            if desafio_anti_robo(200, &html) {
                return Err(ERRO_DESAFIO.to_string());
            }
            return Ok(Buscada {
                status: 200,
                bytes: html.len(),
                html,
                do_cache: false,
                renderizada: true,
                procedencia: r.procedencia(),
                documento: None,
            });
        }
        let com_sessao = !sessao.cookies.is_empty();
        let cache_p = self.dir.join("cache").join(format!(
            "{:x}.json",
            Sha256::digest(url.as_str().as_bytes())
        ));
        let cache: Option<Cache> = if com_sessao {
            None
        } else {
            std::fs::read(&cache_p)
                .ok()
                .and_then(|b| serde_json::from_slice(&b).ok())
        };
        let pag = baixar_para_ler(
            url.as_str(),
            &self.op,
            cache.as_ref().and_then(|c| c.etag.as_deref()),
            cache.as_ref().and_then(|c| c.modificado.as_deref()),
            &sessao.cookies,
        )
        .await
        .map_err(|e| e.to_string())?;
        if pag.status == 304 {
            if let Some(c) = cache {
                // 304: o site confirmou agora que a cópia ainda vale.
                return Ok(Buscada {
                    status: 200,
                    bytes: c.html.len(),
                    html: c.html,
                    do_cache: true,
                    renderizada: false,
                    procedencia: Procedencia::Local,
                    documento: c.documento,
                });
            }
        }
        if (pag.status >= 400 || pag.status < 300)
            && desafio_anti_robo(pag.status, &String::from_utf8_lossy(&pag.corpo))
        {
            return self.passar_desafio(&pag.url, com_sessao).await;
        }
        if pag.status >= 400 {
            return Err(format!("HTTP {}", pag.status));
        }
        let bytes = pag.corpo.len();
        let (html, documento) = if let Some(f) = documento_web::formato(&pag.corpo) {
            (
                String::new(),
                Some(ler_documento(&pag.url, pag.corpo, f).await?),
            )
        } else if !pag.tipo.is_empty() && !pag.tipo.contains("html") && !pag.tipo.contains("text") {
            return Err(format!("não é página ({})", pag.tipo));
        } else {
            (String::from_utf8_lossy(&pag.corpo).into_owned(), None)
        };
        if !com_sessao && (pag.etag.is_some() || pag.modificado.is_some()) {
            let _ = std::fs::create_dir_all(self.dir.join("cache"));
            let _ = escrever_atomico(
                &cache_p,
                &Cache {
                    url: url.to_string(),
                    etag: pag.etag.clone(),
                    modificado: pag.modificado.clone(),
                    html: html.clone(),
                    documento: documento.clone(),
                },
            );
        }
        Ok(Buscada {
            status: pag.status,
            html,
            do_cache: false,
            renderizada: false,
            procedencia: Procedencia::Local,
            documento,
            bytes,
        })
    }

    /// Desafio anti-robô: só o navegador em modo furtivo, só em domínio que a pessoa ligou e
    /// nunca com sessão (F69.3).
    async fn passar_desafio(&self, url: &Url, com_sessao: bool) -> Result<Buscada, String> {
        if Uso::para(self.op.casa_furtivo.as_deref(), url)?.is_none() {
            return Err(format!("{ERRO_DESAFIO}{}", furtivo::dica(url)));
        }
        let r = match &self.renderizador {
            Some(r) if !com_sessao && !r.pago() => r,
            _ => return Err(ERRO_DESAFIO.to_string()),
        };
        let html = r.renderizar(url.as_str()).await?;
        if desafio_anti_robo(200, &html) {
            return Err(ERRO_DESAFIO.to_string());
        }
        Ok(Buscada {
            status: 200,
            bytes: html.len(),
            html,
            do_cache: false,
            renderizada: true,
            procedencia: r.procedencia(),
            documento: None,
        })
    }

    /// Perfil e cookies da sessão do pedido, resolvidos na hora (os do cofre nunca vão ao
    /// disco).
    async fn preparar_sessao(&self, e: &Estado) -> Result<SessaoPronta, String> {
        let Some(s) = &e.pedido.sessao else {
            return Ok(SessaoPronta::default());
        };
        let mut pronta = if s.perfil.is_some() || s.cofre.is_some() {
            self.credenciais
                .as_ref()
                .ok_or("perfis e cookies do cofre não estão disponíveis aqui")?
                .resolver(&e.id, s)
                .await?
        } else {
            SessaoPronta::default()
        };
        pronta.cookies.extend(s.cookies.iter().cloned());
        Ok(pronta)
    }

    /// Nota de relevância da página para a consulta (0 a 1).
    async fn relevancia(&self, f: &FiltroRelevancia, consulta: &str, doc: &Documento) -> f64 {
        let q = palavras(consulta);
        let mut texto = palavras(&doc.titulo);
        texto.extend(texto.clone());
        texto.extend(texto.clone());
        texto.extend(palavras(&doc.markdown));
        let lex = cobertura(&q, &texto);
        let sem = match (&self.embutidor, f.peso_embedding > 0.0) {
            (Some(emb), true) => {
                let trecho: String = format!("{}\n\n{}", doc.titulo, doc.markdown)
                    .chars()
                    .take(2000)
                    .collect();
                emb.similaridade(consulta, &trecho).await.ok()
            }
            _ => None,
        };
        match sem {
            Some(s) => (1.0 - f.peso_embedding) * lex + f.peso_embedding * s.clamp(0.0, 1.0),
            None => lex,
        }
    }

    async fn extrair_llm(
        &self,
        doc: &Documento,
        esquema: &Value,
        instrucao: Option<&str>,
        bot: Option<&str>,
    ) -> Result<Value, String> {
        let ext = self
            .extrator
            .as_ref()
            .ok_or("extração por LLM não está disponível")?;
        let validador = jsonschema::JSONSchema::compile(esquema).map_err(|e| e.to_string())?;
        let sistema =
            "Você extrai dados de páginas web. Responda só com um JSON válido que siga o \
                       JSON Schema pedido, sem texto em volta. Use null quando a página não tiver \
                       o dado; não invente.";
        let texto: String = doc.markdown.chars().take(40_000).collect();
        let mut pedido = format!(
            "{}JSON Schema:\n{}\n\nPágina {} ({}):\n{}",
            instrucao.map(|i| format!("{i}\n\n")).unwrap_or_default(),
            esquema,
            doc.url,
            doc.titulo,
            texto
        );
        let mut ultimo = String::new();
        for _ in 0..3 {
            let r = ext.completar(bot, sistema, &pedido).await?;
            let bruto = sem_cercas(&r);
            match serde_json::from_str::<Value>(bruto) {
                Ok(v) => {
                    let erros: Vec<String> = match validador.validate(&v) {
                        Ok(()) => Vec::new(),
                        Err(es) => es.map(|e| format!("{}: {e}", e.instance_path)).collect(),
                    };
                    if erros.is_empty() {
                        // F65.15: o que não está na página vira null (não inventar).
                        let pagina = format!("{}\n{}", doc.titulo, doc.markdown);
                        return Ok(ancorar(&v, &pagina).0);
                    }
                    ultimo = erros.join("; ");
                }
                Err(e) => ultimo = format!("não é JSON: {e}"),
            }
            pedido.push_str(&format!(
                "\n\nSua resposta anterior:\n{bruto}\nEla não passou na validação: {ultimo}. \
                 Corrija e responda só com o JSON."
            ));
        }
        Err(format!("o modelo não chegou a um JSON válido: {ultimo}"))
    }

    /// Roda (ou retoma) o rastreamento `id` até acabar, ser cancelado ou bater o limite.
    /// Cada página vai para o disco antes da próxima, então uma queda perde no máximo as
    /// páginas em andamento.
    pub async fn rodar(
        &self,
        id: &str,
        cancelar: CancellationToken,
        avisos: Option<broadcast::Sender<Value>>,
    ) -> Result<Estado, String> {
        let mut e = self
            .estado(id)
            .ok_or_else(|| format!("rastreamento {id} não existe"))?;
        if e.situacao != Situacao::Rodando {
            return Ok(e);
        }
        let avisar = |v: Value| {
            if let Some(t) = &avisos {
                let _ = t.send(v);
            }
        };
        let raiz = Url::parse(&e.pedido.url).map_err(|x| x.to_string())?;
        let filtros = Filtros::de(&e.pedido, &raiz)?;
        let consulta = palavras(e.pedido.consulta.as_deref().unwrap_or(""));
        let sessao = match self.preparar_sessao(&e).await {
            Ok(s) => s,
            Err(m) => {
                e.situacao = Situacao::Falhou;
                e.motivo = Some(format!("sessão: {m}"));
                self.salvar(&e)?;
                avisar(
                    json!({"tipo": "fim", "situacao": e.situacao, "paginas": e.paginas, "motivo": e.motivo}),
                );
                return Ok(e);
            }
        };
        let consulta_filtro = e.pedido.filtro.as_ref().map(|f| {
            f.consulta
                .clone()
                .or_else(|| e.pedido.consulta.clone())
                .unwrap_or_default()
        });
        let inicio_rodada = Instant::now();
        let segundos_antes = e.segundos;
        if e.pedido.sitemap && e.paginas == 0 && e.fila.len() == 1 {
            for s in self.sitemaps(&raiz).await {
                if let Some(u) = normalizar(&raiz, &s) {
                    let k = u.to_string();
                    if filtros.aceita(&u) && e.vistos.insert(k.clone()) {
                        e.fila.push(Item {
                            nota: nota_link(&k, "", &consulta),
                            url: k,
                            profundidade: 1,
                        });
                    }
                }
            }
            avisar(json!({"tipo": "sitemap", "na_fila": e.fila.len()}));
            self.salvar(&e)?;
        }
        avisar(
            json!({"tipo": "inicio", "id": e.id, "paginas": e.paginas, "na_fila": e.fila.len()}),
        );
        while e.paginas < e.pedido.max_paginas && !e.fila.is_empty() {
            if cancelar.is_cancelled() {
                e.situacao = Situacao::Cancelado;
                e.motivo = Some("cancelado".into());
                break;
            }
            e.segundos = segundos_antes + inicio_rodada.elapsed().as_secs_f64();
            if let Some(m) = e
                .pedido
                .orcamento
                .as_ref()
                .and_then(|o| motivo_orcamento(o, &e))
            {
                e.situacao = Situacao::Concluido;
                e.motivo = Some(m);
                break;
            }
            let vaga = (e.pedido.max_paginas - e.paginas).min(e.pedido.paralelo);
            let lote: Vec<Item> = match e.pedido.modo {
                Modo::Bfs => e.fila.drain(..vaga.min(e.fila.len())).collect(),
                Modo::Dfs => {
                    let n = e.fila.len();
                    e.fila.drain(n - vaga.min(n)..).rev().collect()
                }
                Modo::Melhor => {
                    e.fila.sort_by(|a, b| b.nota.total_cmp(&a.nota));
                    e.fila.drain(..vaga.min(e.fila.len())).collect()
                }
            };
            let pedido = e.pedido.clone();
            let buscas = futures::future::join_all(lote.iter().map(|it| {
                let pedido = &pedido;
                let cancelar = &cancelar;
                let sessao = &sessao;
                async move {
                    let u = Url::parse(&it.url).map_err(|x| x.to_string())?;
                    tokio::select! {
                        r = self.buscar(pedido, &u, sessao) => r.map(|r| (u, r)),
                        _ = cancelar.cancelled() => Err("cancelado".to_string()),
                    }
                }
            }))
            .await;
            let mut novos: Vec<Item> = Vec::new();
            for (it, r) in lote.into_iter().zip(buscas) {
                let (u, buscada) = match r {
                    Ok(x) => x,
                    Err(erro) if erro == "cancelado" => {
                        // Volta para a fila: a retomada busca de novo.
                        e.fila.insert(0, it);
                        continue;
                    }
                    Err(erro) => {
                        avisar(json!({"tipo": "erro", "url": it.url, "erro": erro}));
                        e.erros.push(Erro { url: it.url, erro });
                        continue;
                    }
                };
                let Buscada {
                    status,
                    mut html,
                    do_cache,
                    mut renderizada,
                    mut procedencia,
                    documento,
                    bytes,
                } = buscada;
                e.bytes += bytes as u64;
                let eh_documento = documento.is_some();
                let mut doc = documento.unwrap_or_else(|| analisar(&html, &u));
                if !renderizada && doc.precisa_js && pedido.renderizar_js {
                    if let Some(r) = &self.renderizador {
                        let roteiro = Roteiro {
                            perfil: None,
                            cookies: sessao.cookies.clone(),
                            acoes: Vec::new(),
                        };
                        if let Some(h) = r
                            .renderizar_roteiro(u.as_str(), &roteiro)
                            .await
                            .ok()
                            .filter(|h| !desafio_anti_robo(200, h))
                        {
                            html = h;
                            doc = analisar(&html, &u);
                            renderizada = true;
                            procedencia = r.procedencia();
                        }
                    }
                }
                // 353: a página pedia o navegador e ficou só o que veio sem ele.
                if !renderizada && doc.precisa_js {
                    procedencia = Procedencia::PlanoB;
                }
                let relevancia = match (&pedido.filtro, &consulta_filtro) {
                    (Some(f), Some(c)) => Some(self.relevancia(f, c, &doc).await),
                    _ => None,
                };
                let relevante = match (&pedido.filtro, relevancia) {
                    (Some(f), Some(n)) => Some(n >= f.minimo),
                    _ => None,
                };
                if relevante == Some(false) {
                    e.irrelevantes += 1;
                    e.irrelevantes_seguidas += 1;
                } else if relevante == Some(true) {
                    e.irrelevantes_seguidas = 0;
                }
                let mut trocas = Vec::new();
                let (extraido, erro_extracao) = match &pedido.extracao {
                    None => (None, None),
                    Some(Extracao::Seletores(_)) if eh_documento => {
                        (None, Some("seletores não se aplicam a PDF nem DOCX".into()))
                    }
                    Some(Extracao::Seletores(es)) => {
                        // Página de quem está logado não deixa impressão guardada.
                        let adaptado = match &self.impressoes {
                            Some((i, dono)) if es.adaptativo && pedido.sessao.is_none() => i
                                .adaptar(&dono(&e.id), &u, &html, es)
                                .inspect_err(|m| tracing::warn!(erro = %m, "impressões"))
                                .ok(),
                            _ => None,
                        };
                        let es = match &adaptado {
                            Some((novo, t)) => {
                                trocas.clone_from(t);
                                novo
                            }
                            None => es,
                        };
                        match por_seletores(&html, &u, es) {
                            Ok(v) => (Some(v), None),
                            Err(x) => (None, Some(x)),
                        }
                    }
                    Some(Extracao::Llm {
                        esquema,
                        instrucao,
                        bot,
                    }) => match self
                        .extrair_llm(&doc, esquema, instrucao.as_deref(), bot.as_deref())
                        .await
                    {
                        Ok(v) => (Some(v), None),
                        Err(x) => (None, Some(x)),
                    },
                };
                // Página irrelevante não abre caminho (poda do rastreamento fundo).
                if it.profundidade < pedido.profundidade && relevante != Some(false) {
                    let textos = textos_de_links(&html, &u);
                    let minima = pedido.nota_minima_link.filter(|_| !consulta.is_empty());
                    let mut ver = |l: &String, t: &str| {
                        let Ok(lu) = Url::parse(l) else { return };
                        if !filtros.aceita(&lu) || e.vistos.contains(l) {
                            return;
                        }
                        let nota = nota_link(l, t, &consulta);
                        if minima.is_some_and(|m| nota < m) {
                            return;
                        }
                        e.vistos.insert(l.clone());
                        novos.push(Item {
                            url: l.clone(),
                            profundidade: it.profundidade + 1,
                            nota,
                        });
                    };
                    for l in &doc.links_internos {
                        ver(l, textos.get(l).map(String::as_str).unwrap_or(""));
                    }
                    if !pedido.mesmo_dominio {
                        for l in &doc.links_externos {
                            ver(l, "");
                        }
                    }
                }
                let ajuste = pedido
                    .consulta
                    .as_deref()
                    .filter(|c| !c.trim().is_empty())
                    .map(|c| ajustado(&doc.markdown, c, 6000));
                e.paginas += 1;
                if do_cache {
                    e.do_cache += 1;
                }
                let r = ResultadoPagina {
                    n: e.paginas,
                    url: u.to_string(),
                    profundidade: it.profundidade,
                    status,
                    do_cache,
                    renderizada,
                    procedencia,
                    documento: doc,
                    ajustado: ajuste,
                    extraido,
                    erro_extracao,
                    trocas,
                    relevancia: relevancia.map(|n| (n * 1000.0).round() / 1000.0),
                    relevante,
                };
                escrever_atomico(
                    &self
                        .pasta(&e.id)
                        .join("paginas")
                        .join(format!("{:05}.json", e.paginas)),
                    &r,
                )?;
                avisar(json!({
                    "tipo": "pagina",
                    "n": r.n,
                    "url": r.url,
                    "titulo": r.documento.titulo,
                    "do_cache": do_cache,
                    "renderizada": renderizada,
                    "extraido": r.extraido.is_some(),
                    "relevante": r.relevante,
                    "trocas": r.trocas,
                }));
            }
            match pedido.modo {
                // Na pilha, o primeiro link da página sai primeiro.
                Modo::Dfs => e.fila.extend(novos.into_iter().rev()),
                _ => e.fila.extend(novos),
            }
            e.atualizado_em = Utc::now();
            self.salvar(&e)?;
        }
        e.segundos = segundos_antes + inicio_rodada.elapsed().as_secs_f64();
        if e.situacao == Situacao::Rodando {
            e.situacao = Situacao::Concluido;
            e.motivo = Some(if e.paginas >= e.pedido.max_paginas {
                "chegou ao máximo de páginas".into()
            } else {
                "não há mais páginas para visitar".into()
            });
        }
        e.atualizado_em = Utc::now();
        self.salvar(&e)?;
        avisar(
            json!({"tipo": "fim", "situacao": e.situacao, "paginas": e.paginas, "motivo": e.motivo}),
        );
        Ok(e)
    }
}

/// Por que o orçamento acabou, se acabou.
fn motivo_orcamento(o: &Orcamento, e: &Estado) -> Option<String> {
    if let Some(s) = o.segundos {
        if e.segundos >= s as f64 {
            return Some(format!("orçamento de tempo ({s} s) acabou"));
        }
    }
    if let Some(b) = o.bytes {
        if e.bytes >= b {
            return Some(format!("orçamento de bytes ({b}) acabou"));
        }
    }
    if let Some(n) = o.irrelevantes_seguidas {
        if n > 0 && e.irrelevantes_seguidas >= n {
            return Some(format!("{n} páginas irrelevantes seguidas"));
        }
    }
    None
}

/// Texto de cada link (para a nota do modo melhor).
fn textos_de_links(html: &str, base: &Url) -> HashMap<String, String> {
    let doc = dom_query::Document::from(html);
    let mut m = HashMap::new();
    for a in doc.select("a[href]").iter() {
        if let Some(u) = a.attr("href").and_then(|h| normalizar(base, &h)) {
            m.entry(u.to_string())
                .or_insert_with(|| a.text().split_whitespace().collect::<Vec<_>>().join(" "));
        }
    }
    m
}

fn sem_cercas(t: &str) -> &str {
    let t = t.trim();
    let t = t
        .strip_prefix("```json")
        .or_else(|| t.strip_prefix("```"))
        .unwrap_or(t);
    t.strip_suffix("```").unwrap_or(t).trim()
}

fn rand_u32(semente: &str) -> u32 {
    let agora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let h = Sha256::digest(format!("{semente}{agora}{:?}", std::thread::current().id()));
    u32::from_le_bytes([h[0], h[1], h[2], h[3]])
}
