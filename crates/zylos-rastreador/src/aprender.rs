//! A parte pura do aprendizado de sites sem API (F34.6): preencher a receita, escolher a chamada
//! que traz os dados, conferir se a repetição é fiel e guardar por dono.

use std::collections::{BTreeSet, HashSet};
use std::path::PathBuf;

use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use url::Url;
use zylos_browser::conector::{diferencas, forma, Troca};
use zylos_ferramentas::navegador::Observacao;
use zylos_ferramentas::roteiro::AcaoPagina;

use crate::operacoes::{aprender, montar, Execucao, Operacao, Requisicao, ValorSlot};

pub type Argumentos = Map<String, Value>;

const MAX_CANDIDATAS: usize = 6;
const NA_URL: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');

/// Como chegar aos dados no navegador: o endereço e as ações, com `{{parametro}}` no que muda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Receita {
    pub url: String,
    #[serde(default)]
    pub acoes: Vec<AcaoPagina>,
}

/// Troca cada `{{nome}}` pelo que `valor` devolver, numa passada só: um valor que contenha
/// `{{outro}}` sai como está.
fn trocar(
    texto: &str,
    valor: &mut dyn FnMut(&str) -> Result<String, String>,
) -> Result<String, String> {
    let mut saida = String::new();
    let mut resto = texto;
    while let Some((antes, depois)) = resto.split_once("{{") {
        let (nome, fim) = depois.split_once("}}").ok_or("falta fechar um {{")?;
        saida.push_str(antes);
        saida.push_str(&valor(nome.trim())?);
        resto = fim;
    }
    saida.push_str(resto);
    Ok(saida)
}

fn texto_do_valor(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(_) | Value::Bool(_) => Some(v.to_string()),
        _ => None,
    }
}

impl Receita {
    /// Passa cada texto com parâmetro por `f`: o endereço (com `true`) e os textos das ações.
    fn mapear(
        &self,
        f: &mut dyn FnMut(&str, bool) -> Result<String, String>,
    ) -> Result<Receita, String> {
        let url = f(&self.url, true)?;
        let mut acoes = self.acoes.clone();
        for a in &mut acoes {
            match a {
                AcaoPagina::Digitar { texto, .. } => *texto = f(texto, false)?,
                AcaoPagina::Clicar {
                    texto_visivel: Some(t),
                    ..
                } => *t = f(t, false)?,
                _ => {}
            }
        }
        Ok(Receita { url, acoes })
    }

    pub fn nomes(&self) -> BTreeSet<String> {
        let mut nomes = BTreeSet::new();
        // Receita malformada dá erro ao preencher; aqui saem os nomes que deu para ler.
        let _ = self.mapear(&mut |t, _| {
            trocar(t, &mut |n| {
                nomes.insert(n.to_string());
                Ok(String::new())
            })
        });
        nomes
    }

    pub fn preencher(&self, args: &Argumentos) -> Result<(String, Vec<AcaoPagina>), String> {
        let site = self.url.split_once("://").map_or("", |(_, r)| r);
        if site
            .split(['/', '?', '#'])
            .next()
            .is_none_or(|h| h.contains("{{"))
        {
            return Err("o parâmetro não pode ficar no nome do site".into());
        }
        let cheia = self.mapear(&mut |t, na_url| {
            trocar(t, &mut |n| {
                let v = args
                    .get(n)
                    .and_then(texto_do_valor)
                    .ok_or_else(|| format!("falta o valor de {n}"))?;
                // `..` no caminho levaria a outra página do site.
                if na_url && matches!(v.as_str(), "." | "..") {
                    return Err(format!("{n} não pode ser {v}"));
                }
                Ok(if na_url {
                    utf8_percent_encode(&v, NA_URL).to_string()
                } else {
                    v
                })
            })
        })?;
        Url::parse(&cheia.url).map_err(|e| format!("endereço inválido: {e}"))?;
        Ok((cheia.url, cheia.acoes))
    }
}

/// O que volta da chamada aprendida.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoResposta {
    Json,
    Html,
}

/// O que fica guardado de um site.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Aprendida {
    pub descricao: String,
    pub receita: Receita,
    pub exemplos: [Argumentos; 2],
    /// A chamada direta. `None` = só no navegador, repetindo a receita.
    pub operacao: Option<Operacao>,
    pub tipo: TipoResposta,
    /// Resposta de exemplo sem os textos, para comparar a forma.
    pub modelo: Value,
    pub quando: String,
    /// Último conserto que não deu certo, para não repetir a cada consulta.
    #[serde(default)]
    pub conserto_falhou: Option<String>,
}

/// Uma chamada que pode ser a que traz os dados, com o que ela devolveu nos dois exemplos.
#[derive(Debug, Clone)]
pub struct Candidata {
    pub operacao: Operacao,
    pub tipo: TipoResposta,
    pub resposta_a: String,
    pub resposta_b: String,
}

/// Os argumentos têm exatamente os nomes da receita, com valores simples?
pub fn conferir_argumentos(r: &Receita, args: &Argumentos) -> Result<(), String> {
    let nomes = r.nomes();
    if args.len() != nomes.len() || !nomes.iter().all(|n| args.contains_key(n)) {
        let lista: Vec<&str> = nomes.iter().map(String::as_str).collect();
        return Err(format!(
            "use exatamente estes parâmetros: {}",
            lista.join(", ")
        ));
    }
    for (n, v) in args {
        let t = texto_do_valor(v).ok_or_else(|| format!("{n} precisa ser texto ou número"))?;
        if t.trim().is_empty() || t.chars().count() > 500 {
            return Err(format!("{n} precisa ter de 1 a 500 letras"));
        }
    }
    Ok(())
}

pub fn conferir_exemplos(r: &Receita, ex: &[Argumentos; 2]) -> Result<(), String> {
    let nomes = r.nomes();
    if nomes.is_empty() {
        return Err("ponha {{nome}} no que muda de uma consulta para outra".into());
    }
    for (i, e) in ex.iter().enumerate() {
        conferir_argumentos(r, e).map_err(|m| format!("exemplo {}: {m}", i + 1))?;
    }
    match nomes.iter().find(|n| ex[0].get(*n) == ex[1].get(*n)) {
        Some(n) => Err(format!(
            "{n} precisa ter valores diferentes nos dois exemplos"
        )),
        None => Ok(()),
    }
}

/// O pedido só lê? GET sim, se o endereço não fala em apagar; POST, quando é uma consulta
/// GraphQL ou o endereço é de busca.
pub fn so_le(metodo: &str, url: &str, corpo: Option<&str>) -> bool {
    const APAGA: [&str; 6] = ["delete", "remove", "excluir", "remover", "apagar", "logout"];
    const GRAVA: [&str; 17] = [
        "delete",
        "remove",
        "create",
        "update",
        "save",
        "send",
        "order",
        "checkout",
        "pay",
        "login",
        "subscribe",
        "excluir",
        "apagar",
        "salvar",
        "enviar",
        "comprar",
        "pagar",
    ];
    const BUSCA: [&str; 12] = [
        "search",
        "busca",
        "pesquis",
        "consult",
        "query",
        "find",
        "filter",
        "filtr",
        "list",
        "lookup",
        "suggest",
        "autocomplete",
    ];
    let Ok(u) = Url::parse(url) else {
        return false;
    };
    let caminho = u.path().to_lowercase();
    if metodo.eq_ignore_ascii_case("GET") {
        // Só a palavra inteira no caminho ou no nome do parâmetro: o valor é o que se busca,
        // menos no parâmetro que diz a ação (`?acao=excluir`).
        const ACAO: [&str; 6] = ["acao", "action", "act", "op", "do", "cmd"];
        let nomes = u.query_pairs().map(|(k, v)| {
            let k = k.to_lowercase();
            if ACAO.contains(&k.as_str()) {
                v.to_lowercase()
            } else {
                k
            }
        });
        return !nomes.chain([caminho]).any(|t| {
            t.split(|c: char| !c.is_alphanumeric())
                .any(|p| APAGA.contains(&p))
        });
    }
    if !metodo.eq_ignore_ascii_case("POST") || GRAVA.iter().any(|p| caminho.contains(p)) {
        return false;
    }
    // GraphQL: vale o que a consulta diz, em qualquer endereço. Pode vir um lote numa lista.
    let json = corpo.and_then(|c| serde_json::from_str::<Value>(c).ok());
    let lote = match &json {
        Some(Value::Array(l)) => l.iter().collect(),
        Some(v) => vec![v],
        None => Vec::new(),
    };
    let consultas: Vec<&str> = lote
        .iter()
        .filter_map(|v| v["query"].as_str())
        .filter(|q| q.contains('{'))
        .collect();
    if consultas.is_empty() {
        return BUSCA.iter().any(|p| caminho.contains(p));
    }
    !consultas.iter().any(|q| {
        q.split(|c: char| !c.is_alphanumeric() && c != '_')
            .any(|p| matches!(p, "mutation" | "subscription"))
    })
}

/// Mesmo método e mesmo endereço, a menos de um pedaço do caminho e do que vem depois do `?`.
fn mesmo_alvo(a: &Troca, b: &Troca) -> bool {
    let (Ok(ua), Ok(ub)) = (Url::parse(&a.url), Url::parse(&b.url)) else {
        return false;
    };
    let (ca, cb): (Vec<&str>, Vec<&str>) = (
        ua.path().split('/').collect(),
        ub.path().split('/').collect(),
    );
    a.metodo == b.metodo
        && ua.origin() == ub.origin()
        && ca.len() == cb.len()
        && ca.iter().zip(&cb).filter(|(x, y)| x != y).count() <= 1
}

/// A troca no formato que o aprendizado compara. Cookie é da visita: não é guardado.
fn execucao(t: &Troca, args: &Argumentos) -> Option<Execucao> {
    let corpo = match t.corpo.as_deref().filter(|c| !c.is_empty()) {
        None => None,
        Some(c) => match serde_json::from_str(c) {
            Ok(v) => Some(v),
            Err(_) if eh_formulario(&t.cabecalhos) => {
                let campos = url::form_urlencoded::parse(c.as_bytes());
                let total = campos.count();
                let m: Map<String, Value> = campos
                    .map(|(k, v)| (k.into_owned(), Value::String(v.into_owned())))
                    .collect();
                // Campo repetido não cabe num objeto: a repetição sairia incompleta.
                if m.len() != total {
                    return None;
                }
                Some(Value::Object(m))
            }
            Err(_) => return None,
        },
    };
    // JSON mandado como se fosse formulário (evita uma pergunta a mais ao servidor de outro
    // endereço) sairia como campos soltos na repetição: vai com o tipo certo.
    let json_disfarcado = eh_formulario(&t.cabecalhos)
        && t.corpo
            .as_deref()
            .is_some_and(|c| c.trim_start().starts_with(['{', '[']));
    let cabecalhos = t.cabecalhos.iter();
    Some(Execucao {
        argumentos: args.clone(),
        requisicao: Requisicao {
            metodo: t.metodo.clone(),
            url: t.url.clone(),
            cabecalhos: cabecalhos
                .filter(|(n, _)| !n.eq_ignore_ascii_case("cookie"))
                .map(|(n, v)| {
                    let trocar = json_disfarcado && n.eq_ignore_ascii_case("content-type");
                    let v = if trocar { "application/json" } else { v };
                    (n.clone(), v.to_string())
                })
                .collect(),
            corpo,
        },
    })
}

pub(crate) fn eh_formulario(cabecalhos: &[(String, String)]) -> bool {
    cabecalhos.iter().any(|(n, v)| {
        n.eq_ignore_ascii_case("content-type") && v.to_lowercase().contains("x-www-form-urlencoded")
    })
}

fn texto_visivel(html: &str) -> String {
    let doc = dom_query::Document::from(html);
    doc.select("script, style, noscript").remove();
    doc.select("body").text().to_lowercase()
}

fn palavras(html: &str) -> HashSet<String> {
    texto_visivel(html)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

/// Os textos e números que a resposta traz.
fn folhas(v: &Value, saida: &mut HashSet<String>) {
    match v {
        Value::Array(l) => l.iter().for_each(|x| folhas(x, saida)),
        Value::Object(m) => m.values().for_each(|x| folhas(x, saida)),
        _ => saida.extend(texto_do_valor(v)),
    }
}

fn json_ok(t: &Troca) -> Option<(&str, Value)> {
    let r = t.resposta.as_deref()?;
    let v: Value = serde_json::from_str(r).ok()?;
    ((200..300).contains(&t.status) && (v.is_object() || v.is_array())).then_some((r, v))
}

/// As chamadas que podem trazer os dados, da mais provável para a menos: primeiro as que
/// devolveram o que a página mostra, depois a própria página, e no fim as outras.
pub fn candidatas(
    nome: &str,
    a: &Observacao,
    b: &Observacao,
    ex: &[Argumentos; 2],
) -> Vec<Candidata> {
    let mostrado = texto_visivel(&b.html);
    let usa_todos = |op: &Operacao| {
        ex[0].keys().all(|k| {
            op.slots
                .iter()
                .any(|s| matches!(&s.valor, ValorSlot::Param { nome } if nome == k))
        })
    };
    let mut achadas: Vec<(usize, Candidata)> = Vec::new();
    for ta in &a.trocas {
        let Some((ra, _)) = json_ok(ta) else { continue };
        for tb in b.trocas.iter().filter(|tb| mesmo_alvo(ta, tb)) {
            let Some((rb, vb)) = json_ok(tb).filter(|(rb, _)| *rb != ra) else {
                continue;
            };
            if ![ta, tb]
                .iter()
                .all(|t| so_le(&t.metodo, &t.url, t.corpo.as_deref()))
            {
                continue;
            }
            let (Some(ea), Some(eb)) = (execucao(ta, &ex[0]), execucao(tb, &ex[1])) else {
                continue;
            };
            let Ok(operacao) = aprender(nome, &ea, &eb) else {
                continue;
            };
            // Caminho que muda sem ser por um parâmetro é outra chamada.
            let outra = operacao.slots.iter().any(|s| {
                s.caminho.starts_with("url.path") && !matches!(s.valor, ValorSlot::Param { .. })
            });
            // Faltando um parâmetro, a consulta o ignoraria calada.
            if outra || !usa_todos(&operacao) || achadas.iter().any(|(_, c)| c.operacao == operacao)
            {
                continue;
            }
            let mut textos = HashSet::new();
            folhas(&vb, &mut textos);
            let na_pagina = textos
                .iter()
                .filter(|t| t.chars().count() >= 4 && mostrado.contains(&t.to_lowercase()))
                .count();
            achadas.push((
                na_pagina,
                Candidata {
                    operacao,
                    tipo: TipoResposta::Json,
                    resposta_a: ra.to_string(),
                    resposta_b: rb.to_string(),
                },
            ));
        }
    }
    achadas.sort_by_key(|(n, _)| std::cmp::Reverse(*n));
    let visiveis = achadas.iter().filter(|(n, _)| *n > 0).count();
    let mut todas: Vec<Candidata> = achadas.into_iter().map(|(_, c)| c).collect();
    let pagina = |o: &Observacao, args: &Argumentos| Execucao {
        argumentos: args.clone(),
        requisicao: Requisicao {
            metodo: "GET".into(),
            url: o.url_final.clone(),
            cabecalhos: Vec::new(),
            corpo: None,
        },
    };
    if let Ok(operacao) = aprender(nome, &pagina(a, &ex[0]), &pagina(b, &ex[1])) {
        if usa_todos(&operacao) {
            let c = Candidata {
                operacao,
                tipo: TipoResposta::Html,
                resposta_a: a.html.clone(),
                resposta_b: b.html.clone(),
            };
            todas.insert(visiveis.min(MAX_CANDIDATAS - 1), c);
        }
    }
    todas.truncate(MAX_CANDIDATAS);
    todas
}

/// O pedido leva algum dos valores, no endereço ou no corpo?
fn leva(t: &Troca, valores: &[String]) -> bool {
    let corpo = t.corpo.as_deref().unwrap_or_default();
    let formas = |v: &String| {
        let codificado = utf8_percent_encode(v, NA_URL).to_string();
        [v.clone(), codificado.replace("%20", "+"), codificado]
    };
    valores.iter().any(|v| {
        formas(v)
            .iter()
            .any(|f| corpo.contains(f) || t.url.contains(f))
    })
}

/// Algum campo do corpo é exatamente um dos valores? Dentro de um texto maior (o endereço da
/// página, num registro de visita) não conta.
fn campo_com_valor(corpo: &str, valores: &[String]) -> bool {
    let mut campos = HashSet::new();
    match serde_json::from_str::<Value>(corpo) {
        Ok(v) => folhas(&v, &mut campos),
        Err(_) if corpo.contains("form-data") => {
            return valores.iter().any(|v| corpo.contains(v));
        }
        Err(_) => campos
            .extend(url::form_urlencoded::parse(corpo.as_bytes()).map(|(_, v)| v.into_owned())),
    }
    valores.iter().any(|v| campos.contains(v))
}

/// A resposta que a página recebeu na chamada `op` com estes argumentos, se ela ainda a faz.
/// Digitar dispara uma chamada por letra: vale a que levou o valor inteiro.
pub fn resposta_na_pagina<'a>(
    ap: &Aprendida,
    o: &'a Observacao,
    args: &Argumentos,
) -> Option<&'a str> {
    let caminho = |u: &str| Url::parse(u).map(|u| u.path().to_string()).ok();
    let op = montar(ap.operacao.as_ref()?, args).ok()?;
    let valores: Vec<String> = args.values().filter_map(texto_do_valor).collect();
    let mesma = |t: &&Troca| {
        (200..300).contains(&t.status)
            && t.metodo == op.metodo
            && caminho(&t.url) == caminho(&op.url)
            && leva(t, &valores)
    };
    o.trocas
        .iter()
        .filter(mesma)
        .filter_map(|t| t.resposta.as_deref())
        .find(|r| mesma_forma(ap, r).is_ok())
}

/// A primeira chamada ao próprio site que grava algo com o que foi digitado, ou um formulário
/// que não seja de busca.
pub fn grava_no_site(o: &Observacao, args: &Argumentos) -> Option<String> {
    let site = Url::parse(&o.url_final).ok()?;
    let valores: Vec<String> = args
        .values()
        .filter_map(texto_do_valor)
        .filter(|t| t.chars().count() >= 3)
        .collect();
    if let Some(t) = o
        .envios
        .iter()
        .find(|t| !so_le(&t.metodo, &t.url, t.corpo.as_deref()))
    {
        return Some(format!("formulário enviado para {}", t.url));
    }
    o.trocas.iter().find_map(|t| {
        let u = Url::parse(&t.url).ok()?;
        let corpo = t.corpo.as_deref();
        let digitado = corpo.is_some_and(|c| campo_com_valor(c, &valores))
            || u.query_pairs()
                .any(|(_, v)| valores.iter().any(|x| *x == v));
        (u.host_str() == site.host_str() && digitado && !so_le(&t.metodo, &t.url, corpo))
            .then(|| format!("{} {}", t.metodo, u.path()))
    })
}

fn semelhanca(a: &HashSet<String>, b: &HashSet<String>) -> f64 {
    let juntos = a.union(b).count();
    if juntos == 0 {
        return 0.0;
    }
    a.intersection(b).count() as f64 / juntos as f64
}

/// `obtida` foi pedida com os argumentos de B: ela é mesmo a resposta de B, e não a de A nem
/// uma página de erro?
pub fn fiel(
    tipo: TipoResposta,
    obtida: &str,
    resposta_a: &str,
    resposta_b: &str,
) -> Result<(), String> {
    let (o, a, b, minimo) = match tipo {
        TipoResposta::Json => {
            let ler = |t: &str| {
                serde_json::from_str::<Value>(t).map_err(|_| "a resposta não é JSON".to_string())
            };
            let (vo, vb) = (ler(obtida)?, ler(resposta_b)?);
            if let Some(d) = diferencas(&forma(&vb), &forma(&vo)).first() {
                return Err(d.clone());
            }
            let conjunto = |v: &Value| {
                let mut s = HashSet::new();
                folhas(v, &mut s);
                s
            };
            (
                conjunto(&vo),
                conjunto(&ler(resposta_a)?),
                conjunto(&vb),
                0.5,
            )
        }
        TipoResposta::Html => (
            palavras(obtida),
            palavras(resposta_a),
            palavras(resposta_b),
            0.6,
        ),
    };
    if a == b {
        return Err("os dois exemplos deram a mesma resposta".into());
    }
    let com_b = semelhanca(&o, &b);
    if com_b >= minimo && com_b > semelhanca(&o, &a) {
        Ok(())
    } else {
        Err("a repetição trouxe outra coisa".into())
    }
}

/// A resposta ainda tem a cara da aprendida? Busca sem resultado e campo vazio valem.
pub fn mesma_forma(ap: &Aprendida, corpo: &str) -> Result<(), String> {
    match ap.tipo {
        TipoResposta::Json => {
            let v: Value =
                serde_json::from_str(corpo).map_err(|_| "a resposta não é JSON".to_string())?;
            let vazio = |d: &str| {
                d.ends_with("veio vazia") || d.ends_with("veio nulo") || d.contains("esperava nulo")
            };
            match diferencas(&forma(&ap.modelo), &forma(&v))
                .into_iter()
                .find(|d| !vazio(d))
            {
                Some(d) => Err(format!("o site mudou: {d}")),
                None => Ok(()),
            }
        }
        TipoResposta::Html if texto_visivel(corpo).split_whitespace().count() < 20 => {
            Err("a página veio quase vazia".into())
        }
        TipoResposta::Html => Ok(()),
    }
}

/// Tira de `modelo` os campos que `outro` não tem: não vêm sempre.
fn so_o_comum(modelo: &mut Value, outro: &Value) {
    match (modelo, outro) {
        (Value::Object(m), Value::Object(o)) => {
            m.retain(|k, _| o.contains_key(k));
            for (k, v) in m.iter_mut() {
                so_o_comum(v, &o[k]);
            }
        }
        (Value::Array(m), Value::Array(o)) => {
            for item in m.iter_mut() {
                o.iter().for_each(|x| so_o_comum(item, x));
            }
        }
        _ => {}
    }
}

/// Um item por lista, só com os campos que todos têm, e nenhum texto: o bastante para comparar
/// a forma, sem guardar o conteúdo.
pub fn reduzir(v: &Value) -> Value {
    match v {
        Value::Array(l) => {
            let mut modelo = Value::Array(l.iter().take(1).map(reduzir).collect());
            so_o_comum(&mut modelo, v);
            modelo
        }
        Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), reduzir(x))).collect()),
        Value::String(_) => Value::String(String::new()),
        outro => outro.clone(),
    }
}

/// A forma a esperar das próximas respostas: só o que veio nos dois exemplos. Um campo que um
/// deles não trouxe depende do que se consulta, e a falta dele não quer dizer que o site mudou.
pub fn modelo(resposta_a: &str, resposta_b: &str) -> Value {
    let ler = |t: &str| serde_json::from_str::<Value>(t).unwrap_or_default();
    let mut m = reduzir(&ler(resposta_b));
    so_o_comum(&mut m, &ler(resposta_a));
    m
}

/// O que cada pessoa ensinou, um arquivo por site.
pub struct Guardadas {
    pasta: PathBuf,
}

impl Guardadas {
    pub fn nova(pasta: PathBuf) -> Self {
        Self { pasta }
    }

    fn pasta_do_dono(&self, dono: &str) -> PathBuf {
        let h = Sha256::digest(dono.as_bytes());
        let hex: String = h.iter().take(16).map(|b| format!("{b:02x}")).collect();
        self.pasta.join(hex)
    }

    fn arquivo(&self, dono: &str, nome: &str) -> Result<PathBuf, String> {
        let valido = (1..=60).contains(&nome.len())
            && nome
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'_' | b'-'));
        if !valido {
            return Err("o nome só aceita letras minúsculas sem acento, números, _ e -".into());
        }
        Ok(self.pasta_do_dono(dono).join(format!("{nome}.json")))
    }

    pub fn gravar(&self, dono: &str, nome: &str, a: &Aprendida) -> Result<(), String> {
        let destino = self.arquivo(dono, nome)?;
        let texto = serde_json::to_vec_pretty(a).map_err(|e| e.to_string())?;
        // Grava ao lado e troca: quem lê no meio vê a versão antiga inteira.
        let quem = (std::process::id(), std::thread::current().id());
        let novo = destino.with_extension(format!("{quem:?}.novo"));
        std::fs::create_dir_all(self.pasta_do_dono(dono))
            .and_then(|()| std::fs::write(&novo, texto))
            .and_then(|()| std::fs::rename(&novo, &destino))
            .map_err(|e| format!("não consegui guardar: {e}"))
    }

    pub fn ler(&self, dono: &str, nome: &str) -> Option<Aprendida> {
        let texto = std::fs::read(self.arquivo(dono, nome).ok()?).ok()?;
        serde_json::from_slice(&texto).ok()
    }

    pub fn listar(&self, dono: &str) -> Vec<(String, Aprendida)> {
        let mut v: Vec<(String, Aprendida)> = std::fs::read_dir(self.pasta_do_dono(dono))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let nome = e.file_name().to_str()?.strip_suffix(".json")?.to_string();
                let a = self.ler(dono, &nome)?;
                Some((nome, a))
            })
            .collect();
        v.sort_by(|x, y| x.0.cmp(&y.0));
        v
    }

    pub fn apagar(&self, dono: &str, nome: &str) -> Result<bool, String> {
        match std::fs::remove_file(self.arquivo(dono, nome)?) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(format!("não consegui apagar: {e}")),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    fn args(pares: &[(&str, Value)]) -> Argumentos {
        pares
            .iter()
            .map(|(k, v)| ((*k).to_string(), v.clone()))
            .collect()
    }

    fn receita_simples() -> Receita {
        Receita {
            url: "https://exemplo.com/busca?q={{q}}".to_string(),
            acoes: vec![],
        }
    }

    #[test]
    fn receita_preenche_e_codifica() {
        let r = receita_simples();
        let mut a = Argumentos::new();
        a.insert("q".to_string(), json!("a b&c"));
        let (url, _) = r.preencher(&a).unwrap();
        assert_eq!(url, "https://exemplo.com/busca?q=a%20b%26c");
    }

    #[test]
    fn valor_nao_muda_o_site() {
        let r = |url: &str| Receita {
            url: url.into(),
            acoes: vec![],
        };
        let q = |v: &str| args(&[("q", json!(v))]);
        let (url, _) = r("https://exemplo.com/{{q}}")
            .preencher(&q("@mal.example/"))
            .unwrap();
        assert_eq!(url, "https://exemplo.com/%40mal.example%2F");
        assert!(r("https://exemplo.com/a/{{q}}")
            .preencher(&q(".."))
            .is_err());
        assert!(r("https://{{q}}.exemplo.com/")
            .preencher(&q("mal.example"))
            .is_err());
        assert!(r("https://exemplo.com{{q}}").preencher(&q("x")).is_err());
        // Valor com chaves não é preenchido de novo.
        let (url, _) = r("https://exemplo.com/?a={{q}}")
            .preencher(&q("{{q}}"))
            .unwrap();
        assert_eq!(url, "https://exemplo.com/?a=%7B%7Bq%7D%7D");
    }

    #[test]
    fn gravacao_com_o_que_foi_digitado_e_achada() {
        let o = |t: Troca| Observacao {
            url_final: "https://loja.com/contato".into(),
            trocas: vec![t],
            ..Default::default()
        };
        let a = args(&[("q", json!("ana maria"))]);
        let grava = troca_json(
            "https://loja.com/api/mensagem",
            r#"{"nome":"ana maria"}"#,
            "{}",
        );
        assert_eq!(
            grava_no_site(&o(grava), &a).as_deref(),
            Some("POST /api/mensagem")
        );
        let busca = troca_json("https://loja.com/api/search", r#"{"q":"ana maria"}"#, "{}");
        assert!(grava_no_site(&o(busca), &a).is_none());
        let registro = r#"{"pagina":"https://loja.com/busca?q=ana maria"}"#;
        let visita = troca_json("https://loja.com/api/visita", registro, "{}");
        assert!(grava_no_site(&o(visita), &a).is_none());
        let grava = troca_json("https://loja.com/api/mensagem", "nome=ana+maria", "{}");
        assert!(grava_no_site(&o(grava), &a).is_some());
        let mut formulario = o(troca_json("https://loja.com/x", "{}", "{}"));
        formulario.envios = vec![troca_json("https://loja.com/contato", "nome=ana", "")];
        assert!(grava_no_site(&formulario, &a).is_some());
        formulario.envios = vec![troca_json("https://loja.com/pesquisa", "nome=ana", "")];
        assert!(grava_no_site(&formulario, &a).is_none());
        let mut sem_corpo = troca_json("https://loja.com/api/favorito?nome=ana+maria", "", "{}");
        sem_corpo.corpo = None;
        assert!(grava_no_site(&o(sem_corpo), &a).is_some());
        let outro = troca_json("https://loja.com/api/visita", r#"{"tela":"contato"}"#, "{}");
        assert!(grava_no_site(&o(outro), &a).is_none());
    }

    #[test]
    fn nome_sem_valor_e_erro() {
        let r = receita_simples();
        let a = Argumentos::new();
        let erro = r.preencher(&a).unwrap_err();
        assert!(erro.contains('q'));
    }

    #[test]
    fn exemplos_iguais_sao_recusados() {
        let r = receita_simples();
        let mut a = Argumentos::new();
        a.insert("q".to_string(), json!("mesmo"));
        let mut b = Argumentos::new();
        b.insert("q".to_string(), json!("mesmo"));
        assert!(conferir_exemplos(&r, &[a, b]).is_err());
    }

    #[test]
    fn so_le_tabela() {
        assert!(so_le("GET", "https://x.com/qualquer", None));
        assert!(so_le("GET", "https://x.com/p?q=excluir&acao=ver", None));
        assert!(!so_le("GET", "https://x.com/p?id=1&acao=excluir", None));
        assert!(so_le(
            "POST",
            "https://x.com/api/search",
            Some(r#"{"query":"{ busca }"}"#)
        ));
        assert!(!so_le(
            "POST",
            "https://x.com/api/graphql",
            Some(r#"{"query":"mutation { x }"}"#)
        ));
        assert!(!so_le(
            "POST",
            "https://x.com/api/delete",
            Some(r#"{"query":"{ x }"}"#)
        ));
        assert!(!so_le(
            "POST",
            "https://x.com/api/mensagem",
            Some(r#"{"a":1}"#)
        ));
        assert!(so_le(
            "POST",
            "https://x.com/graphql",
            Some(r#"{"query":"query Q { x }"}"#)
        ));
        assert!(!so_le("GET", "https://x.com/item/7/delete", None));
        assert!(!so_le("GET", "https://x.com/carrinho?remover=7", None));
        assert!(so_le("GET", "https://x.com/busca?q=delete", None));
        let gql = "https://x.com/api/query";
        for q in [
            r##"{"query":"# nota\nmutation { x }"}"##,
            r#"[{"query":"{ a }"},{"query":"mutation M { x }"}]"#,
            r#"{"query":"query A { a } mutation B { b }"}"#,
        ] {
            assert!(!so_le("POST", gql, Some(q)), "{q}");
        }
        assert!(!so_le("DELETE", "https://x.com/api/search", None));
        assert!(so_le("POST", "https://x.com/api/lookup", None));
    }

    fn troca_json(url: &str, corpo: &str, resposta: &str) -> Troca {
        Troca {
            metodo: "POST".to_string(),
            url: url.to_string(),
            cabecalhos: vec![("content-type".to_string(), "application/json".to_string())],
            corpo: Some(corpo.to_string()),
            tipo_recurso: "fetch".to_string(),
            status: 200,
            tipo_conteudo: "application/json".to_string(),
            resposta: Some(resposta.to_string()),
        }
    }

    #[test]
    fn candidata_escolhida_e_a_que_aparece_na_pagina() {
        let a = Observacao {
            url_final: "https://loja.com/busca?q=alpha".to_string(),
            html: "<html><body><h1>alpha</h1></body></html>".to_string(),
            trocas: vec![
                troca_json(
                    "https://loja.com/api/search",
                    r#"{"q":"alpha"}"#,
                    r#"{"resultados":[{"titulo":"alpha"}]}"#,
                ),
                troca_json(
                    "https://loja.com/api/suggest",
                    r#"{"q":"alpha"}"#,
                    r#"{"sugestoes":["alphabeto"]}"#,
                ),
            ],
            ..Default::default()
        };
        let b = Observacao {
            url_final: "https://loja.com/busca?q=beta".to_string(),
            html: "<html><body><h1>beta</h1></body></html>".to_string(),
            trocas: vec![
                troca_json(
                    "https://loja.com/api/search",
                    r#"{"q":"beta"}"#,
                    r#"{"resultados":[{"titulo":"beta"}]}"#,
                ),
                troca_json(
                    "https://loja.com/api/suggest",
                    r#"{"q":"beta"}"#,
                    r#"{"sugestoes":["betabloqueador"]}"#,
                ),
            ],
            ..Default::default()
        };
        let mut ea = Argumentos::new();
        ea.insert("q".to_string(), json!("alpha"));
        let mut eb = Argumentos::new();
        eb.insert("q".to_string(), json!("beta"));
        // A de sugestões vem primeiro na rede, mas não está na página.
        let (mut a, mut b) = (a, b);
        a.trocas.reverse();
        b.trocas.reverse();
        let cs = candidatas("busca", &a, &b, &[ea, eb]);
        assert!(!cs.is_empty());
        assert!(cs[0].operacao.base.url.contains("search"));
    }

    #[test]
    fn argumento_fora_dos_slots_deruba_a_candidata() {
        let a = Observacao {
            url_final: "https://loja.com/busca?q=alpha".to_string(),
            html: "<html><body>alpha</body></html>".to_string(),
            trocas: vec![troca_json(
                "https://loja.com/api/search",
                r#"{"q":"alpha"}"#,
                r#"{"resultados":[{"titulo":"alpha"}]}"#,
            )],
            ..Default::default()
        };
        let b = Observacao {
            url_final: "https://loja.com/busca?q=beta".to_string(),
            html: "<html><body>beta</body></html>".to_string(),
            trocas: vec![troca_json(
                "https://loja.com/api/search",
                r#"{"q":"beta"}"#,
                r#"{"resultados":[{"titulo":"beta"}]}"#,
            )],
            ..Default::default()
        };
        let mut ea = Argumentos::new();
        ea.insert("q".to_string(), json!("alpha"));
        ea.insert("extra".to_string(), json!("x"));
        let mut eb = Argumentos::new();
        eb.insert("q".to_string(), json!("beta"));
        eb.insert("extra".to_string(), json!("y"));
        let cs = candidatas("busca", &a, &b, &[ea, eb]);
        assert!(cs.iter().all(|c| c.tipo == TipoResposta::Html));
    }

    #[test]
    fn fiel_recusa_resposta_de_a() {
        let ra = r#"{"resultados":[{"titulo":"alpha"}]}"#;
        let rb = r#"{"resultados":[{"titulo":"beta"}]}"#;
        assert!(fiel(TipoResposta::Json, ra, ra, rb).is_err());
        assert!(fiel(TipoResposta::Json, rb, ra, rb).is_ok());
        // Quase tudo é igual nas duas páginas (menu, rodapé); o que muda é que decide.
        let pagina = |v: &str| format!("<body>início busca ofertas ajuda contato conta {v}</body>");
        let (pa, pb) = (pagina("alpha"), pagina("beta"));
        assert!(fiel(TipoResposta::Html, &pa, &pa, &pb).is_err());
        assert!(fiel(TipoResposta::Html, &pb, &pa, &pb).is_ok());
    }

    #[test]
    fn mesma_forma_aceita_lista_vazia_e_recusa_campo_sumido() {
        let ap = Aprendida {
            descricao: String::new(),
            receita: receita_simples(),
            exemplos: [Argumentos::new(), Argumentos::new()],
            operacao: None,
            tipo: TipoResposta::Json,
            modelo: json!({"resultados": [{"titulo": "x"}]}),
            quando: String::new(),
            conserto_falhou: None,
        };
        assert!(mesma_forma(&ap, r#"{"resultados":[]}"#).is_ok());
        assert!(mesma_forma(&ap, r#"{"outro":[]}"#).is_err());
    }

    #[test]
    fn campo_que_nem_todo_item_tem_nao_conta_como_mudanca() {
        let v = json!({"itens": [{"nome": "a", "oferta": {"ate": "x"}}, {"nome": "b"}]});
        assert_eq!(reduzir(&v), json!({"itens": [{"nome": ""}]}));
    }

    #[test]
    fn digitando_vale_a_chamada_com_o_valor_inteiro() {
        let troca = |q: &str| {
            let r = format!(r#"{{"itens":["{q}"]}}"#);
            troca_json(
                "https://loja.com/api/search",
                &format!(r#"{{"q":"{q}"}}"#),
                &r,
            )
        };
        let ex = |q: &str| Execucao {
            argumentos: args(&[("q", json!(q))]),
            requisicao: execucao(&troca(q), &Argumentos::new()).unwrap().requisicao,
        };
        let ap = Aprendida {
            descricao: String::new(),
            receita: receita_simples(),
            exemplos: [Argumentos::new(), Argumentos::new()],
            operacao: aprender("x", &ex("cola"), &ex("fita")).ok(),
            tipo: TipoResposta::Json,
            modelo: json!({"itens": [""]}),
            quando: String::new(),
            conserto_falhou: None,
        };
        let o = Observacao {
            trocas: ["l", "lá", "lápis", ""].map(troca).to_vec(),
            ..Default::default()
        };
        let achada = resposta_na_pagina(&ap, &o, &args(&[("q", json!("lápis"))]));
        assert_eq!(achada, Some(r#"{"itens":["lápis"]}"#));
    }

    #[test]
    fn formulario_com_campo_repetido_nao_e_aprendido() {
        let mut t = troca_json("https://loja.com/busca", "tag=a&tag=b", "{}");
        t.cabecalhos[0].1 = "application/x-www-form-urlencoded".into();
        assert!(execucao(&t, &Argumentos::new()).is_none());
        t.corpo = Some("tag=a&q=b+c".into());
        let r = execucao(&t, &Argumentos::new()).unwrap().requisicao;
        assert_eq!(r.corpo, Some(json!({"tag": "a", "q": "b c"})));
        assert!(eh_formulario(&r.cabecalhos));
        t.corpo = Some(r#"{"query":"b c","page":0}"#.into());
        let r = execucao(&t, &Argumentos::new()).unwrap().requisicao;
        assert_eq!(r.corpo, Some(json!({"query": "b c", "page": 0})));
        assert!(!eh_formulario(&r.cabecalhos));
    }

    #[test]
    fn campo_que_falta_num_dos_exemplos_e_opcional() {
        let a = r#"{"nome":"serde","versoes":[{"num":"1","partes":{"std":[]}}]}"#;
        let b = r#"{"nome":"tokio","versoes":[{"num":"2","partes":{"fs":[],"std":[]}}]}"#;
        let ap = Aprendida {
            descricao: String::new(),
            receita: receita_simples(),
            exemplos: [Argumentos::new(), Argumentos::new()],
            operacao: None,
            tipo: TipoResposta::Json,
            modelo: modelo(a, b),
            quando: String::new(),
            conserto_falhou: None,
        };
        let outro = r#"{"nome":"axum","versoes":[{"num":"3","partes":{"std":[]}}]}"#;
        assert_eq!(mesma_forma(&ap, outro), Ok(()));
        // O que veio nos dois continua obrigatório.
        assert!(mesma_forma(&ap, r#"{"nome":"axum","versoes":[{"partes":{}}]}"#).is_err());
    }

    #[test]
    fn guardadas_separa_donos_e_recusa_nome_ruim() {
        let pasta = std::env::temp_dir().join(format!("zylos-guardadas-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&pasta);
        let g = Guardadas::nova(pasta.clone());
        let ap = Aprendida {
            descricao: "d".to_string(),
            receita: receita_simples(),
            exemplos: [Argumentos::new(), Argumentos::new()],
            operacao: None,
            tipo: TipoResposta::Json,
            modelo: json!({}),
            quando: "2026-01-01".to_string(),
            conserto_falhou: None,
        };
        g.gravar("dono1", "busca", &ap).unwrap();
        g.gravar("dono2", "busca", &ap).unwrap();
        assert!(g.ler("dono1", "busca").is_some());
        assert!(g.ler("dono2", "busca").is_some());
        assert!(g.ler("dono3", "busca").is_none());
        assert!(g.gravar("dono1", "../x", &ap).is_err());
        assert!(g.ler("dono1", "../x").is_none());
        assert_eq!(g.listar("dono1").len(), 1);
        assert!(g.apagar("dono1", "busca").unwrap());
        assert!(g.ler("dono1", "busca").is_none());
        let _ = std::fs::remove_dir_all(&pasta);
    }
}
