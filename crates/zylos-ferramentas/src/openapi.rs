//! Importar uma API pela especificação OpenAPI 3.x (F28.8).
//!
//! Cada operação escolhida vira a ferramenta `api.<nome>.<operationId>`, com o esquema de
//! entrada tirado dos parâmetros (caminho, consulta, cabeçalho) e do corpo JSON ou de
//! formulário (`$ref` locais resolvidos, ciclos cortados). O efeito sai do método (GET/HEAD
//! = `Rede`, DELETE = `Irreversivel`, o resto = `EscritaExterna`) e pode ser trocado por
//! operação. A autenticação aponta para um segredo do cofre pelo nome; o valor só é posto na
//! hora de mandar, e só para o host da API (mesmo caminho do `http.*`: SSRF, egress antes,
//! resposta com o segredo escondido).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use url::Url;

use crate::http::{enviar, saida_da_resposta, Corpo, OpcoesHttp, Pedido, RegraSegredo};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Acima disto, importar exige escolher as operações.
pub const MAX_SEM_ESCOLHA: usize = 40;
/// Teto de ferramentas por API.
pub const MAX_OPERACOES: usize = 300;
const PROFUNDIDADE_MAXIMA: usize = 12;

/// Onde vai o segredo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Autenticacao {
    /// `Authorization: Bearer <segredo>`.
    Bearer { segredo: String },
    /// `<nome>: <segredo>` (ex.: `X-API-Key`).
    Cabecalho { nome: String, segredo: String },
    /// `?<nome>=<segredo>`.
    Consulta { nome: String, segredo: String },
}

impl Autenticacao {
    pub fn segredo(&self) -> &str {
        match self {
            Autenticacao::Bearer { segredo }
            | Autenticacao::Cabecalho { segredo, .. }
            | Autenticacao::Consulta { segredo, .. } => segredo,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Local {
    Caminho,
    Consulta,
    Cabecalho,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parametro {
    /// Nome na API.
    pub nome: String,
    /// Nome no esquema da ferramenta.
    pub chave: String,
    pub em: Local,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoCorpo {
    Json,
    Formulario,
}

/// Uma operação importada (o que a ferramenta precisa para montar o pedido).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Operacao {
    /// Parte final do nome da ferramenta.
    pub id: String,
    /// `operationId` original, quando havia.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation_id: Option<String>,
    pub metodo: String,
    pub caminho: String,
    pub descricao: String,
    pub parametros: Vec<Parametro>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corpo: Option<TipoCorpo>,
    pub esquema: Value,
    pub efeito: Efeito,
}

/// Uma API importada, como fica gravada em `~/.zylos/apis/<nome>.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApiImportada {
    pub nome: String,
    #[serde(default)]
    pub titulo: String,
    pub base_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub autenticacao: Option<Autenticacao>,
    pub operacoes: Vec<Operacao>,
    /// URL de onde veio a especificação, quando veio de uma.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origem: Option<String>,
}

/// Resumo de uma operação, para escolher o que importar.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResumoOperacao {
    pub id: String,
    pub metodo: String,
    pub caminho: String,
    pub resumo: String,
    pub efeito: Efeito,
}

/// O que uma especificação oferece.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Previa {
    pub titulo: String,
    pub versao: String,
    pub base_url: Option<String>,
    pub operacoes: Vec<ResumoOperacao>,
    /// Tirada de `components.securitySchemes`; o nome do segredo é só sugestão.
    pub autenticacao_sugerida: Option<Autenticacao>,
    /// Coisas da especificação que ficaram de fora (cookie, corpo que não é JSON...).
    pub avisos: Vec<String>,
}

/// Pedido de importação.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Escolha {
    /// `None` = todas (até [`MAX_SEM_ESCOLHA`]).
    #[serde(default)]
    pub operacoes: Option<Vec<String>>,
    #[serde(default)]
    pub base_url: Option<String>,
    #[serde(default)]
    pub autenticacao: Option<Autenticacao>,
    /// Efeito por operação, no lugar do que o método sugere.
    #[serde(default)]
    pub efeitos: HashMap<String, Efeito>,
}

/// JSON ou YAML, versão 3.x.
pub fn ler_especificacao(texto: &str) -> Result<Value, String> {
    let v: Value = match serde_json::from_str(texto) {
        Ok(v) => v,
        Err(_) => serde_yaml::from_str::<Value>(texto)
            .map_err(|e| format!("a especificação não é JSON nem YAML válido: {e}"))?,
    };
    if v.get("swagger").is_some() {
        return Err(
            "Swagger 2.0 ainda não é aceito; converta para OpenAPI 3 (ex.: converter.swagger.io)"
                .into(),
        );
    }
    match v.get("openapi").and_then(Value::as_str) {
        Some(s) if s.starts_with("3.") => {}
        _ => return Err("não achei `openapi: 3.x` na especificação".into()),
    }
    if !v.get("paths").is_some_and(Value::is_object) {
        return Err("a especificação não tem `paths`".into());
    }
    Ok(v)
}

/// Nome de API aceito: minúsculas, números, `_` e `-`, até 24.
pub fn nome_valido(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 24
        && n.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
        && !n.starts_with(['_', '-'])
        && !n.ends_with(['_', '-'])
        && !n.contains("__")
}

/// `listPets` → `list_pets`; `GET /pets/{id}` → `get_pets_id`.
fn identificador(base: &str) -> String {
    let mut s = String::new();
    let mut anterior_minuscula = false;
    for c in base.chars() {
        if c.is_ascii_uppercase() {
            if anterior_minuscula {
                s.push('_');
            }
            s.push(c.to_ascii_lowercase());
            anterior_minuscula = false;
        } else if c.is_ascii_alphanumeric() {
            s.push(c);
            anterior_minuscula = c.is_ascii_lowercase() || c.is_ascii_digit();
        } else {
            s.push('_');
            anterior_minuscula = false;
        }
    }
    let mut limpo = String::new();
    for c in s.chars() {
        if c == '_' && (limpo.is_empty() || limpo.ends_with('_')) {
            continue;
        }
        limpo.push(c);
    }
    limpo.trim_end_matches('_').to_string()
}

fn efeito_do_metodo(m: &str) -> Efeito {
    match m {
        "get" | "head" => Efeito::Rede,
        "delete" => Efeito::Irreversivel,
        _ => Efeito::EscritaExterna,
    }
}

const METODOS: [&str; 6] = ["get", "head", "post", "put", "patch", "delete"];

fn seguir_ref<'a>(spec: &'a Value, v: &'a Value) -> &'a Value {
    let mut atual = v;
    for _ in 0..8 {
        match atual.get("$ref").and_then(Value::as_str) {
            Some(r) if r.starts_with("#/") => match spec.pointer(&r[1..]) {
                Some(x) => atual = x,
                None => return atual,
            },
            _ => return atual,
        }
    }
    atual
}

/// Resolve os `$ref` locais e limpa o que é só do OpenAPI. Ciclos e profundidade demais
/// viram `{}` (aceita qualquer coisa).
fn esquema_resolvido(spec: &Value, v: &Value, pilha: &mut Vec<String>) -> Value {
    if pilha.len() > PROFUNDIDADE_MAXIMA {
        return json!({});
    }
    match v {
        Value::Object(o) => {
            if let Some(r) = o.get("$ref").and_then(Value::as_str) {
                if pilha.iter().any(|x| x == r) || !r.starts_with("#/") {
                    return json!({});
                }
                let Some(alvo) = spec.pointer(&r[1..]) else {
                    return json!({});
                };
                pilha.push(r.to_string());
                let x = esquema_resolvido(spec, alvo, pilha);
                pilha.pop();
                return x;
            }
            let mut m = Map::new();
            for (k, x) in o {
                if matches!(
                    k.as_str(),
                    "example" | "examples" | "xml" | "discriminator" | "externalDocs" | "nullable"
                ) || k.starts_with("x-")
                {
                    continue;
                }
                let x = match k.as_str() {
                    // Mapas de esquemas: resolver cada valor, não as chaves.
                    "properties" | "patternProperties" | "definitions" | "$defs" => {
                        match x.as_object() {
                            Some(p) => Value::Object(
                                p.iter()
                                    .map(|(n, s)| (n.clone(), esquema_resolvido(spec, s, pilha)))
                                    .collect(),
                            ),
                            None => x.clone(),
                        }
                    }
                    _ => esquema_resolvido(spec, x, pilha),
                };
                m.insert(k.clone(), x);
            }
            if o.get("nullable").and_then(Value::as_bool) == Some(true) {
                if let Some(Value::String(t)) = m.get("type").cloned() {
                    m.insert("type".into(), json!([t, "null"]));
                }
            }
            Value::Object(m)
        }
        Value::Array(a) => Value::Array(
            a.iter()
                .map(|x| esquema_resolvido(spec, x, pilha))
                .collect(),
        ),
        x => x.clone(),
    }
}

fn texto_curto(t: &str, max: usize) -> String {
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() <= max {
        t
    } else {
        format!("{}…", t.chars().take(max).collect::<String>())
    }
}

/// O endereço base da API (o primeiro `servers`, com as variáveis no padrão).
fn base_da_spec(spec: &Value) -> Option<String> {
    let s = spec.get("servers")?.as_array()?.first()?;
    let mut url = s.get("url")?.as_str()?.to_string();
    if let Some(vars) = s.get("variables").and_then(Value::as_object) {
        for (n, v) in vars {
            if let Some(d) = v.get("default").and_then(Value::as_str) {
                url = url.replace(&format!("{{{n}}}"), d);
            }
        }
    }
    Some(url)
}

fn sugerir_autenticacao(spec: &Value) -> Option<Autenticacao> {
    let esquemas = spec.pointer("/components/securitySchemes")?.as_object()?;
    for (nome, s) in esquemas {
        let s = seguir_ref(spec, s);
        let segredo = format!(
            "{}_TOKEN",
            identificador(nome)
                .to_ascii_uppercase()
                .trim_end_matches("_TOKEN")
        );
        match (
            s.get("type").and_then(Value::as_str),
            s.get("scheme").and_then(Value::as_str),
            s.get("in").and_then(Value::as_str),
        ) {
            (Some("http"), Some(sch), _) if sch.eq_ignore_ascii_case("bearer") => {
                return Some(Autenticacao::Bearer { segredo })
            }
            (Some("oauth2" | "openIdConnect"), _, _) => {
                return Some(Autenticacao::Bearer { segredo })
            }
            (Some("apiKey"), _, Some("header")) => {
                return Some(Autenticacao::Cabecalho {
                    nome: s.get("name")?.as_str()?.to_string(),
                    segredo,
                })
            }
            (Some("apiKey"), _, Some("query")) => {
                return Some(Autenticacao::Consulta {
                    nome: s.get("name")?.as_str()?.to_string(),
                    segredo,
                })
            }
            _ => {}
        }
    }
    None
}

/// Todas as operações, já convertidas (na ordem dos `paths`).
fn todas_as_operacoes(spec: &Value, avisos: &mut Vec<String>) -> Vec<Operacao> {
    let mut ops = Vec::new();
    let mut usados = BTreeSet::new();
    let Some(paths) = spec.get("paths").and_then(Value::as_object) else {
        return ops;
    };
    for (caminho, item) in paths {
        let item = seguir_ref(spec, item);
        let comuns: Vec<Value> = item
            .get("parameters")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for metodo in METODOS {
            let Some(op) = item.get(metodo) else {
                continue;
            };
            let operation_id = op
                .get("operationId")
                .and_then(Value::as_str)
                .map(str::to_string);
            let base_id = operation_id
                .as_deref()
                .map(identificador)
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| identificador(&format!("{metodo}_{caminho}")));
            let mut id = base_id.clone();
            let mut n = 2;
            while !usados.insert(id.clone()) {
                id = format!("{base_id}_{n}");
                n += 1;
            }
            // Parâmetros: os da operação vencem os do caminho com o mesmo (nome, in).
            let mut params: BTreeMap<(String, String), Value> = BTreeMap::new();
            for p in comuns.iter().chain(
                op.get("parameters")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten(),
            ) {
                let p = seguir_ref(spec, p);
                let (Some(nome), Some(em)) = (
                    p.get("name").and_then(Value::as_str),
                    p.get("in").and_then(Value::as_str),
                ) else {
                    continue;
                };
                params.insert((em.to_string(), nome.to_string()), p.clone());
            }
            let mut props = Map::new();
            let mut obrig = Vec::new();
            let mut parametros = Vec::new();
            for ((em, nome), p) in &params {
                let local = match em.as_str() {
                    "path" => Local::Caminho,
                    "query" => Local::Consulta,
                    "header" => {
                        if matches!(
                            nome.to_ascii_lowercase().as_str(),
                            "authorization" | "content-type" | "accept"
                        ) {
                            continue;
                        }
                        Local::Cabecalho
                    }
                    _ => {
                        avisos.push(format!("{id}: parâmetro {nome} em {em} ignorado"));
                        continue;
                    }
                };
                let mut chave = nome.clone();
                if props.contains_key(&chave) {
                    chave = format!("{nome}_{em}");
                }
                let mut s = p
                    .get("schema")
                    .map(|s| esquema_resolvido(spec, s, &mut vec![]))
                    .unwrap_or_else(|| json!({"type": "string"}));
                if let (Some(d), Some(o)) = (
                    p.get("description").and_then(Value::as_str),
                    s.as_object_mut(),
                ) {
                    o.entry("description")
                        .or_insert_with(|| json!(texto_curto(d, 300)));
                }
                if local == Local::Caminho
                    || p.get("required").and_then(Value::as_bool) == Some(true)
                {
                    obrig.push(json!(chave));
                }
                props.insert(chave.clone(), s);
                parametros.push(Parametro {
                    nome: nome.clone(),
                    chave,
                    em: local,
                });
            }
            let mut corpo = None;
            if let Some(rb) = op.get("requestBody") {
                let rb = seguir_ref(spec, rb);
                let conteudo = rb.get("content").and_then(Value::as_object);
                let achar = |f: &dyn Fn(&str) -> bool| {
                    conteudo.and_then(|c| c.iter().find(|(t, _)| f(t)).map(|(_, v)| v.clone()))
                };
                let (tipo, mt) = if let Some(m) = achar(&|t| t.contains("json")) {
                    (Some(TipoCorpo::Json), Some(m))
                } else if let Some(m) = achar(&|t| t == "application/x-www-form-urlencoded") {
                    (Some(TipoCorpo::Formulario), Some(m))
                } else {
                    avisos.push(format!(
                        "{id}: corpo que não é JSON nem formulário ignorado"
                    ));
                    (None, None)
                };
                if let (Some(t), Some(mt)) = (tipo, mt) {
                    let s = mt
                        .get("schema")
                        .map(|s| esquema_resolvido(spec, s, &mut vec![]))
                        .unwrap_or_else(|| json!({}));
                    let chave = if t == TipoCorpo::Json {
                        "corpo"
                    } else {
                        "formulario"
                    };
                    props.insert(chave.into(), s);
                    if rb.get("required").and_then(Value::as_bool) == Some(true) {
                        obrig.push(json!(chave));
                    }
                    corpo = Some(t);
                }
            }
            let resumo = op
                .get("summary")
                .and_then(Value::as_str)
                .or_else(|| op.get("description").and_then(Value::as_str))
                .unwrap_or("");
            let mut descricao = texto_curto(resumo, 400);
            if let Some(d) = op.get("description").and_then(Value::as_str) {
                if !resumo.contains(d) && op.get("summary").is_some() {
                    descricao = texto_curto(&format!("{resumo}. {d}"), 600);
                }
            }
            let descricao = format!(
                "{}{}({} {caminho})",
                descricao,
                if descricao.is_empty() { "" } else { " " },
                metodo.to_ascii_uppercase()
            );
            ops.push(Operacao {
                id,
                operation_id,
                metodo: metodo.to_string(),
                caminho: caminho.clone(),
                descricao,
                parametros,
                corpo,
                esquema: json!({
                    "type": "object",
                    "properties": props,
                    "required": obrig,
                    "additionalProperties": false
                }),
                efeito: efeito_do_metodo(metodo),
            });
        }
    }
    ops
}

/// O que a especificação oferece, sem importar nada.
pub fn previa(spec: &Value) -> Previa {
    let mut avisos = Vec::new();
    let ops = todas_as_operacoes(spec, &mut avisos);
    Previa {
        titulo: spec
            .pointer("/info/title")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        versao: spec
            .pointer("/info/version")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        base_url: base_da_spec(spec),
        operacoes: ops
            .iter()
            .map(|o| ResumoOperacao {
                id: o.id.clone(),
                metodo: o.metodo.to_ascii_uppercase(),
                caminho: o.caminho.clone(),
                resumo: o.descricao.clone(),
                efeito: o.efeito,
            })
            .collect(),
        autenticacao_sugerida: sugerir_autenticacao(spec),
        avisos,
    }
}

fn nome_segredo_valido(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 128
        && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        && !n.as_bytes()[0].is_ascii_digit()
}

/// Monta a API importada. `origem` = URL da especificação (resolve `servers` relativo).
pub fn importar(
    nome: &str,
    spec: &Value,
    escolha: &Escolha,
    origem: Option<&str>,
) -> Result<ApiImportada, String> {
    if !nome_valido(nome) {
        return Err(format!(
            "nome {nome:?} inválido: minúsculas, números, _ e -, até 24 caracteres"
        ));
    }
    let mut avisos = Vec::new();
    let todas = todas_as_operacoes(spec, &mut avisos);
    let operacoes: Vec<Operacao> = match &escolha.operacoes {
        Some(ids) => {
            let mut v = Vec::new();
            for id in ids {
                let o = todas
                    .iter()
                    .find(|o| &o.id == id || o.operation_id.as_deref() == Some(id.as_str()))
                    .ok_or_else(|| format!("a operação {id} não existe na especificação"))?;
                if !v.iter().any(|x: &Operacao| x.id == o.id) {
                    v.push(o.clone());
                }
            }
            v
        }
        None if todas.len() > MAX_SEM_ESCOLHA => {
            return Err(format!(
                "a API tem {} operações; escolha quais importar (até {MAX_OPERACOES})",
                todas.len()
            ))
        }
        None => todas,
    };
    if operacoes.is_empty() {
        return Err("nenhuma operação para importar".into());
    }
    if operacoes.len() > MAX_OPERACOES {
        return Err(format!("no máximo {MAX_OPERACOES} operações por API"));
    }
    let base = escolha
        .base_url
        .clone()
        .filter(|b| !b.trim().is_empty())
        .or_else(|| base_da_spec(spec))
        .ok_or("a especificação não tem `servers`; informe base_url")?;
    let base = match Url::parse(&base) {
        Ok(u) => u,
        Err(_) => origem
            .and_then(|o| Url::parse(o).ok())
            .and_then(|o| o.join(&base).ok())
            .ok_or_else(|| format!("base_url {base:?} inválida (precisa ser absoluta)"))?,
    };
    if !matches!(base.scheme(), "http" | "https") || base.host_str().is_none() {
        return Err("base_url precisa ser http(s) com host".into());
    }
    if base.query().is_some() || !base.username().is_empty() || base.password().is_some() {
        return Err("base_url sem consulta nem usuário e senha".into());
    }
    if let Some(a) = &escolha.autenticacao {
        if !nome_segredo_valido(a.segredo()) {
            return Err(format!("nome de segredo inválido: {:?}", a.segredo()));
        }
        if let Autenticacao::Cabecalho { nome, .. } | Autenticacao::Consulta { nome, .. } = a {
            if nome.trim().is_empty() || nome.contains(['\r', '\n', ':']) {
                return Err(format!("nome de cabeçalho ou consulta inválido: {nome:?}"));
            }
        }
    }
    let mut operacoes = operacoes;
    for o in &mut operacoes {
        if let Some(e) = escolha.efeitos.get(&o.id) {
            o.efeito = *e;
        }
    }
    let api = ApiImportada {
        nome: nome.to_string(),
        titulo: spec
            .pointer("/info/title")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        base_url: base.as_str().trim_end_matches('/').to_string(),
        autenticacao: escolha.autenticacao.clone(),
        operacoes,
        origem: origem.map(str::to_string),
    };
    // Confere que todas viram ferramentas válidas.
    let mut r = crate::Registro::novo();
    for f in ferramentas(&api, OpcoesHttp::default()) {
        r.registrar_arc(f).map_err(|e| e.to_string())?;
    }
    Ok(api)
}

/// O nome da ferramenta de uma operação, cortado para caber nos 64 do fio.
pub fn nome_da_ferramenta(api: &str, id: &str) -> String {
    let prefixo = format!("api.{api}.");
    let cabe = 64usize.saturating_sub(zylos_pensar::conversa::nome_no_fio(&prefixo).len());
    let id: String = id.chars().take(cabe.max(1)).collect();
    format!("{prefixo}{}", id.trim_end_matches('_'))
}

/// Codifica um valor para um segmento de caminho.
fn segmento(v: &str) -> String {
    let mut s = String::new();
    for b in v.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            s.push(b as char);
        } else {
            s.push_str(&format!("%{b:02X}"));
        }
    }
    s
}

fn como_texto(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().map(como_texto).collect::<Vec<_>>().join(","),
        x => x.to_string(),
    }
}

struct RegraDaApi {
    host: String,
    segredo: Option<String>,
    exigir_https: bool,
}

impl RegraSegredo for RegraDaApi {
    fn pode(&self, nome: &str, url: &Url) -> Result<(), String> {
        if self.segredo.as_deref() != Some(nome) {
            return Err(format!(
                "esta API só usa o segredo da autenticação dela, não {nome}"
            ));
        }
        self.host_permitido(url)?;
        if self.exigir_https && url.scheme() != "https" {
            return Err(format!("o segredo {nome} só vai por https"));
        }
        Ok(())
    }

    fn host_permitido(&self, url: &Url) -> Result<(), String> {
        if url
            .host_str()
            .is_some_and(|h| h.eq_ignore_ascii_case(&self.host))
        {
            Ok(())
        } else {
            Err("o pedido saiu do host da API".into())
        }
    }
}

/// Uma operação como ferramenta.
pub struct FerramentaApi {
    perfil: Perfil,
    base: String,
    autenticacao: Option<Autenticacao>,
    op: Operacao,
    http: OpcoesHttp,
}

impl FerramentaApi {
    /// O pedido que esta chamada faria (com `{{cofre:...}}` ainda no lugar do segredo).
    pub fn pedido(&self, a: &Value) -> Result<Pedido, ErroFerramenta> {
        let mut caminho = self.op.caminho.clone();
        let mut consulta = Vec::new();
        let mut cabecalhos = Vec::new();
        for p in &self.op.parametros {
            let Some(v) = a.get(&p.chave).filter(|v| !v.is_null()) else {
                if p.em == Local::Caminho {
                    return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                        "falta {}",
                        p.chave
                    )));
                }
                continue;
            };
            match p.em {
                Local::Caminho => {
                    caminho = caminho.replace(&format!("{{{}}}", p.nome), &segmento(&como_texto(v)))
                }
                Local::Consulta => match v {
                    Value::Array(itens) => {
                        for i in itens {
                            consulta.push((p.nome.clone(), como_texto(i)));
                        }
                    }
                    _ => consulta.push((p.nome.clone(), como_texto(v))),
                },
                Local::Cabecalho => cabecalhos.push((p.nome.clone(), como_texto(v))),
            }
        }
        match &self.autenticacao {
            Some(Autenticacao::Bearer { segredo }) => cabecalhos.push((
                "Authorization".into(),
                format!("Bearer {{{{cofre:{segredo}}}}}"),
            )),
            Some(Autenticacao::Cabecalho { nome, segredo }) => {
                cabecalhos.push((nome.clone(), format!("{{{{cofre:{segredo}}}}}")))
            }
            Some(Autenticacao::Consulta { nome, segredo }) => {
                consulta.push((nome.clone(), format!("{{{{cofre:{segredo}}}}}")))
            }
            None => {}
        }
        let corpo = match self.op.corpo {
            Some(TipoCorpo::Json) => a
                .get("corpo")
                .filter(|v| !v.is_null())
                .cloned()
                .map(Corpo::Json),
            Some(TipoCorpo::Formulario) => match a.get("formulario") {
                Some(Value::Object(o)) => Some(Corpo::Formulario(
                    o.iter().map(|(k, v)| (k.clone(), como_texto(v))).collect(),
                )),
                _ => None,
            },
            None => None,
        };
        Ok(Pedido {
            metodo: reqwest::Method::from_bytes(self.op.metodo.to_ascii_uppercase().as_bytes())
                .map_err(|_| ErroFerramenta::falhou("método inválido"))?,
            url: format!("{}{}", self.base, caminho),
            cabecalhos,
            consulta,
            corpo,
        })
    }

    /// Parâmetros obrigatórios? (o teste de integração usa uma leitura sem nenhum)
    pub fn sem_obrigatorios(&self) -> bool {
        self.op.esquema["required"]
            .as_array()
            .is_none_or(|a| a.is_empty())
    }

    pub fn operacao(&self) -> &Operacao {
        &self.op
    }

    /// Chama a operação com estes segredos (o mesmo que `executar`, sem `Contexto`).
    pub async fn chamar(
        &self,
        a: &Value,
        segredos: &crate::http::Segredos,
    ) -> Result<Saida, ErroFerramenta> {
        let p = self.pedido(a)?;
        let host = Url::parse(&self.base)
            .ok()
            .and_then(|u| u.host_str().map(str::to_string))
            .unwrap_or_default();
        let regra = RegraDaApi {
            host,
            segredo: self.autenticacao.as_ref().map(|a| a.segredo().to_string()),
            exigir_https: !self.http.permitir_privados,
        };
        let r = enviar(&p, &self.http, segredos, &regra).await?;
        let metodo = self.op.metodo.to_ascii_uppercase();
        saida_da_resposta(r, &metodo, &p.url)
    }
}

#[async_trait]
impl Ferramenta for FerramentaApi {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        self.chamar(&a, &ctx.segredos).await
    }
}

/// As ferramentas de uma API importada.
pub fn ferramentas_concretas(api: &ApiImportada, http: OpcoesHttp) -> Vec<Arc<FerramentaApi>> {
    api.operacoes
        .iter()
        .map(|o| {
            let titulo = if api.titulo.is_empty() {
                api.nome.clone()
            } else {
                api.titulo.clone()
            };
            Arc::new(FerramentaApi {
                perfil: Perfil::novo(
                    nome_da_ferramenta(&api.nome, &o.id),
                    format!("{titulo}: {}", o.descricao),
                    o.esquema.clone(),
                    o.efeito,
                )
                .com_tempo_limite(http.tempo_limite + std::time::Duration::from_secs(5)),
                base: api.base_url.clone(),
                autenticacao: api.autenticacao.clone(),
                op: o.clone(),
                http: http.clone(),
            })
        })
        .collect()
}

pub fn ferramentas(api: &ApiImportada, http: OpcoesHttp) -> Vec<Arc<dyn Ferramenta>> {
    ferramentas_concretas(api, http)
        .into_iter()
        .map(|f| f as Arc<dyn Ferramenta>)
        .collect()
}

/// Lê as APIs gravadas numa pasta (`*.json`). Arquivo com problema fica de fora com aviso.
pub fn carregar_pasta(pasta: &std::path::Path) -> Vec<ApiImportada> {
    let mut v = Vec::new();
    let Ok(rd) = std::fs::read_dir(pasta) else {
        return v;
    };
    let mut arquivos: Vec<_> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    arquivos.sort();
    for p in arquivos {
        match std::fs::read(&p)
            .map_err(|e| e.to_string())
            .and_then(|b| serde_json::from_slice::<ApiImportada>(&b).map_err(|e| e.to_string()))
        {
            Ok(a) if nome_valido(&a.nome) => v.push(a),
            Ok(a) => tracing::warn!(nome = %a.nome, "API com nome inválido ignorada"),
            Err(e) => tracing::warn!(arquivo = %p.display(), erro = %e, "API importada ilegível"),
        }
    }
    v
}

/// Grava `<pasta>/<nome>.json` (arquivo temporário e troca).
pub fn gravar(pasta: &std::path::Path, api: &ApiImportada) -> Result<(), String> {
    std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
    let destino = pasta.join(format!("{}.json", api.nome));
    let tmp = pasta.join(format!(".{}.json.tmp", api.nome));
    let b = serde_json::to_vec_pretty(api).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, b).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &destino).map_err(|e| e.to_string())
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::http::Segredos;
    use axum::extract::{Path, Query};
    use axum::http::HeaderMap;
    use axum::routing::get;
    use axum::{Json, Router};

    const SPEC: &str = r##"
openapi: 3.0.3
info: {title: Loja, version: "1.0"}
servers: [{url: "{base}/v1", variables: {base: {default: "http://exemplo"}}}]
components:
  securitySchemes:
    chave: {type: apiKey, in: header, name: X-API-Key}
  schemas:
    Pet:
      type: object
      required: [nome]
      properties:
        nome: {type: string, example: Rex}
        dono: {$ref: "#/components/schemas/Pessoa"}
        etiqueta: {type: string, nullable: true}
    Pessoa:
      type: object
      properties:
        nome: {type: string}
        pets: {type: array, items: {$ref: "#/components/schemas/Pet"}}
  parameters:
    Limite: {name: limite, in: query, schema: {type: integer, maximum: 100}}
paths:
  /pets:
    get:
      operationId: listPets
      summary: Lista os pets
      parameters: [{$ref: "#/components/parameters/Limite"}, {name: sessao, in: cookie}]
    post:
      operationId: createPet
      summary: Cria um pet
      requestBody:
        required: true
        content: {application/json: {schema: {$ref: "#/components/schemas/Pet"}}}
  /pets/{petId}:
    parameters: [{name: petId, in: path, required: true, schema: {type: string}}]
    get: {summary: Um pet}
    delete: {operationId: deletePet}
"##;

    #[test]
    fn previa_e_esquemas() {
        let spec = ler_especificacao(SPEC).unwrap();
        let p = previa(&spec);
        assert_eq!(p.titulo, "Loja");
        assert_eq!(p.base_url.as_deref(), Some("http://exemplo/v1"));
        let ids: Vec<_> = p.operacoes.iter().map(|o| o.id.as_str()).collect();
        assert_eq!(
            ids,
            ["list_pets", "create_pet", "get_pets_pet_id", "delete_pet"]
        );
        assert_eq!(p.operacoes[0].efeito, Efeito::Rede);
        assert_eq!(p.operacoes[1].efeito, Efeito::EscritaExterna);
        assert_eq!(p.operacoes[3].efeito, Efeito::Irreversivel);
        assert_eq!(
            p.autenticacao_sugerida,
            Some(Autenticacao::Cabecalho {
                nome: "X-API-Key".into(),
                segredo: "CHAVE_TOKEN".into()
            })
        );
        assert!(p.avisos.iter().any(|a| a.contains("cookie")));
        let api = importar("loja", &spec, &Escolha::default(), None).unwrap();
        let criar = &api.operacoes[1];
        let pet = &criar.esquema["properties"]["corpo"];
        assert_eq!(pet["required"], json!(["nome"]));
        assert!(pet["properties"]["nome"].get("example").is_none());
        assert_eq!(
            pet["properties"]["etiqueta"]["type"],
            json!(["string", "null"])
        );
        // Ciclo Pet → Pessoa → Pet cortado.
        assert_eq!(
            pet["properties"]["dono"]["properties"]["pets"]["items"],
            json!({})
        );
        assert_eq!(criar.esquema["required"], json!(["corpo"]));
        assert_eq!(api.operacoes[2].esquema["required"], json!(["petId"]));
        let nomes: Vec<_> = ferramentas(&api, OpcoesHttp::default())
            .iter()
            .map(|f| f.perfil().nome.clone())
            .collect();
        assert_eq!(nomes[0], "api.loja.list_pets");
    }

    #[test]
    fn escolha_limites_e_erros() {
        let spec = ler_especificacao(SPEC).unwrap();
        let e = Escolha {
            operacoes: Some(vec!["listPets".into(), "delete_pet".into()]),
            efeitos: [("delete_pet".to_string(), Efeito::EscritaExterna)].into(),
            ..Default::default()
        };
        let api = importar("loja", &spec, &e, None).unwrap();
        assert_eq!(api.operacoes.len(), 2);
        assert_eq!(api.operacoes[1].efeito, Efeito::EscritaExterna);
        assert!(importar("Loja!", &spec, &Escolha::default(), None).is_err());
        let e = Escolha {
            operacoes: Some(vec!["naoexiste".into()]),
            ..Default::default()
        };
        assert!(importar("loja", &spec, &e, None).is_err());
        assert!(ler_especificacao("swagger: '2.0'\npaths: {}").is_err());
        assert!(ler_especificacao("{}").is_err());
        // Muitas operações sem escolha.
        let mut grande = json!({"openapi": "3.1.0", "info": {"title": "g"}, "servers": [{"url": "https://g.com"}], "paths": {}});
        for i in 0..50 {
            grande["paths"][format!("/r{i}")] = json!({"get": {}});
        }
        let erro = importar("g", &grande, &Escolha::default(), None).unwrap_err();
        assert!(erro.contains("50 operações"), "{erro}");
        // servers relativo com a origem.
        let rel =
            json!({"openapi": "3.0.0", "servers": [{"url": "/api"}], "paths": {"/x": {"get": {}}}});
        let api = importar(
            "rel",
            &rel,
            &Escolha::default(),
            Some("https://site.com/openapi.json"),
        )
        .unwrap();
        assert_eq!(api.base_url, "https://site.com/api");
        let longo = nome_da_ferramenta("a", &"x".repeat(100));
        assert_eq!(zylos_pensar::conversa::nome_no_fio(&longo).len(), 64);
        assert!(zylos_pensar::conversa::nome_ferramenta_valido(&longo));
    }

    async fn subir() -> String {
        async fn listar(cab: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Json<Value> {
            Json(json!({
                "chave": cab.get("x-api-key").and_then(|v| v.to_str().ok()),
                "limite": q.get("limite"),
                "pets": ["Rex"]
            }))
        }
        async fn um(Path(id): Path<String>) -> Json<Value> {
            Json(json!({"id": id}))
        }
        async fn criar(Json(c): Json<Value>) -> (axum::http::StatusCode, Json<Value>) {
            (axum::http::StatusCode::CREATED, Json(json!({"criado": c})))
        }
        let app = Router::new()
            .route("/v1/pets", get(listar).post(criar))
            .route("/v1/pets/:id", get(um));
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = format!("http://{}", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        end
    }

    fn texto(s: &Saida) -> String {
        match &s.partes[0] {
            zylos_pensar::conversa::Parte::Texto { texto } => texto.clone(),
            p => panic!("{p:?}"),
        }
    }

    #[tokio::test]
    async fn chama_a_api_com_o_segredo_do_cofre() {
        let end = subir().await;
        let spec = ler_especificacao(SPEC).unwrap();
        let e = Escolha {
            base_url: Some(format!("{end}/v1")),
            autenticacao: Some(Autenticacao::Cabecalho {
                nome: "X-API-Key".into(),
                segredo: "LOJA_KEY".into(),
            }),
            ..Default::default()
        };
        let api = importar("loja", &spec, &e, None).unwrap();
        let http = OpcoesHttp {
            permitir_privados: true,
            ..Default::default()
        };
        let fs = ferramentas(&api, http);
        let ctx = Contexto {
            segredos: Segredos::de_pares(&[("LOJA_KEY", "chave-da-loja-999")]),
            ..Default::default()
        };
        let s = fs[0].executar(json!({"limite": 5}), &ctx).await.unwrap();
        let t = texto(&s);
        assert!(t.contains("\"limite\": \"5\""), "{t}");
        assert!(
            t.contains("{{cofre:LOJA_KEY}}"),
            "o eco da chave volta escondido: {t}"
        );
        assert!(!t.contains("chave-da-loja-999"));
        let s = fs[2]
            .executar(json!({"petId": "a b/../c"}), &ctx)
            .await
            .unwrap();
        assert!(texto(&s).contains("\"id\": \"a b/../c\""), "{}", texto(&s));
        let s = fs[1]
            .executar(json!({"corpo": {"nome": "Bob"}}), &ctx)
            .await
            .unwrap();
        assert!(texto(&s).starts_with("HTTP 201"));
        // Sem o segredo no cofre: recusa clara.
        let r = fs[0].executar(json!({}), &Contexto::default()).await;
        assert!(matches!(r, Err(ErroFerramenta::Negada(m)) if m.contains("LOJA_KEY")));
        // Gravar e ler de volta.
        let d = tempfile::tempdir().unwrap();
        gravar(d.path(), &api).unwrap();
        assert_eq!(carregar_pasta(d.path()), vec![api]);
    }
}
