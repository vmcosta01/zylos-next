//! F56.1: site vira conector. As chamadas de API que o navegador fez durante uma gravação
//! viram uma ferramenta tipada que repete a ação sem navegador, aceita só depois de uma
//! verificação explícita (reverse-api-engineer, ideias).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Troca {
    pub metodo: String,
    pub url: String,
    pub cabecalhos: Vec<(String, String)>,
    pub corpo: Option<String>,
    pub tipo_recurso: String,
    pub status: u16,
    pub tipo_conteudo: String,
    pub resposta: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoParametro {
    Texto,
    Numero,
    Booleano,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parametro {
    pub nome: String,
    pub tipo: TipoParametro,
    pub exemplo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Forma {
    Nulo,
    Booleano,
    Numero,
    Texto,
    Lista { item: Option<Box<Forma>> },
    Objeto { campos: BTreeMap<String, Forma> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verificacao {
    pub quando: String,
    pub status_obtido: u16,
    pub diferencas: Vec<String>,
    pub aprovado_por: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conector {
    pub nome: String,
    pub descricao: String,
    pub metodo: String,
    pub url_modelo: String,
    pub cabecalhos: Vec<(String, String)>,
    pub corpo_modelo: Option<String>,
    pub parametros: Vec<Parametro>,
    pub credenciais: Vec<String>,
    pub status_esperado: u16,
    pub forma_esperada: Forma,
    #[serde(default)]
    pub verificacoes: Vec<Verificacao>,
}

fn percent_encode(s: &str) -> String {
    let mut resultado = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                resultado.push(b as char)
            }
            _ => {
                resultado.push('%');
                resultado.push_str(&format!("{:02X}", b));
            }
        }
    }
    resultado
}

fn percent_decode(s: &str) -> String {
    let mut resultado = Vec::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(val) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                resultado.push(val);
                i += 3;
                continue;
            }
        }
        if bytes[i] == b'+' {
            resultado.push(b' ');
        } else {
            resultado.push(bytes[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&resultado).into_owned()
}

/// Tira o acento das letras do português ("é" → "e"), para nomes de parâmetro legíveis.
fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        outro => outro,
    }
}

/// "Pesquisar na Wikipédia" → `pesquisar_na_wikipedia`.
fn normalizar_nome(s: &str) -> String {
    let mut r = String::new();
    for c in s.to_lowercase().chars().map(sem_acento) {
        let c = if c.is_ascii_alphanumeric() { c } else { '_' };
        if !(c == '_' && (r.is_empty() || r.ends_with('_'))) {
            r.push(c);
        }
    }
    let r = r.trim_end_matches('_').to_string();
    if r.is_empty() {
        "valor".to_string()
    } else {
        r
    }
}

fn tipo_do_exemplo(v: &str) -> TipoParametro {
    if v == "true" || v == "false" {
        TipoParametro::Booleano
    } else if v.parse::<f64>().is_ok() && !zero_a_esquerda(v) {
        TipoParametro::Numero
    } else {
        TipoParametro::Texto
    }
}

/// "01001000" (CEP, código) é texto: virar número perderia o zero.
fn zero_a_esquerda(v: &str) -> bool {
    let d = v.trim_start_matches('-');
    d.len() > 1 && d.starts_with('0') && !d.starts_with("0.")
}

fn e_credencial(nome: &str) -> bool {
    let n = nome.to_lowercase();
    n == "cookie"
        || n == "authorization"
        || n == "x-csrf-token"
        || n == "x-xsrf-token"
        || n == "x-api-key"
        || n.contains("token")
        || n.contains("auth")
}

fn deve_remover_cabecalho(nome: &str) -> bool {
    let n = nome.to_lowercase();
    e_credencial(&n)
        || n == "host"
        || n == "content-length"
        || n == "connection"
        || n == "accept-encoding"
        || n.starts_with(':')
        || n.starts_with("sec-")
}

fn substituir_em_json(json_str: &str, valor: &str, marcador: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(json_str).ok()?;
    let mut achou = false;
    // Valor de 1 caractere ("2") é ambíguo: marca o campo cujo nome bate com o parâmetro;
    // sem campo assim, só o primeiro igual.
    let curto = valor.chars().count() < 2;
    let nome = marcador.trim_start_matches('{').trim_end_matches('}');
    let mut novo = v.clone();
    if curto {
        novo = subs_valor(v.clone(), valor, marcador, &mut achou, Some(nome), None);
    }
    if !achou {
        novo = subs_valor(v, valor, marcador, &mut achou, None, None);
    }
    achou.then(|| novo.to_string())
}

/// `so_na_chave`: só troca valores cujo campo, normalizado, tem esse nome.
fn subs_valor(
    v: serde_json::Value,
    alvo: &str,
    marcador: &str,
    achou: &mut bool,
    so_na_chave: Option<&str>,
    chave: Option<&str>,
) -> serde_json::Value {
    let curto = alvo.chars().count() < 2;
    if curto && *achou {
        return v;
    }
    let chave_ok = so_na_chave.is_none_or(|f| chave.map(normalizar_nome).as_deref() == Some(f));
    match v {
        serde_json::Value::String(s) if chave_ok => {
            if s == alvo {
                *achou = true;
                serde_json::Value::String(marcador.to_string())
            } else if !curto && s.contains(alvo) {
                *achou = true;
                serde_json::Value::String(s.replace(alvo, marcador))
            } else {
                serde_json::Value::String(s)
            }
        }
        serde_json::Value::Number(n) if chave_ok && n.to_string() == alvo => {
            *achou = true;
            // fica como texto "{{nome}}"; `preencher` tira as aspas para número
            serde_json::Value::String(marcador.to_string())
        }
        serde_json::Value::Array(arr) => serde_json::Value::Array(
            arr.into_iter()
                .map(|x| subs_valor(x, alvo, marcador, achou, so_na_chave, chave))
                .collect(),
        ),
        serde_json::Value::Object(obj) => {
            let mut novo = serde_json::Map::new();
            for (k, val) in obj {
                let filho = subs_valor(val, alvo, marcador, achou, so_na_chave, Some(&k));
                novo.insert(k, filho);
            }
            serde_json::Value::Object(novo)
        }
        outro => outro,
    }
}

fn substituir_texto(texto: &str, valor: &str, marcador: &str) -> Option<String> {
    if valor.chars().count() >= 2 && texto.contains(valor) {
        Some(texto.replace(valor, marcador))
    } else {
        None
    }
}

fn extrair_host_caminho(url: &str) -> (String, String, String) {
    let sem_esquema = if let Some(pos) = url.find("://") {
        &url[pos + 3..]
    } else {
        url
    };
    let (host_com_porta, resto) = if let Some(pos) = sem_esquema.find('/') {
        (&sem_esquema[..pos], &sem_esquema[pos..])
    } else {
        (sem_esquema, "")
    };
    // A porta fica: o conector precisa falar com o mesmo endereço da gravação.
    let host = host_com_porta;
    let (caminho, query) = if let Some(pos) = resto.find('?') {
        (&resto[..pos], &resto[pos + 1..])
    } else {
        (resto, "")
    };
    (host.to_string(), caminho.to_string(), query.to_string())
}

fn prefixo_host(host: &str) -> String {
    let host = host.split(':').next().unwrap_or(host);
    let h = if let Some(resto) = host.strip_prefix("www.") {
        resto
    } else {
        host
    };
    h.replace('.', "_")
}

/// Só chamadas de API (XHR/Fetch) que deram certo e devolveram JSON viram conector.
fn troca_de_api(t: &Troca) -> bool {
    let tipo = t.tipo_recurso.to_lowercase();
    (tipo == "xhr" || tipo == "fetch")
        && t.tipo_conteudo.to_lowercase().contains("json")
        && (200..300).contains(&t.status)
        && t.resposta
            .as_deref()
            .is_some_and(|r| serde_json::from_str::<serde_json::Value>(r).is_ok())
}

pub fn gerar(trocas: &[Troca], digitados: &[(String, String)]) -> Vec<Conector> {
    let candidatas: Vec<&Troca> = trocas.iter().filter(|t| troca_de_api(t)).collect();

    if candidatas.is_empty() {
        return Vec::new();
    }

    let unicas_digitadas: Vec<&(String, String)> =
        digitados.iter().filter(|(_, v)| !v.is_empty()).collect();

    let mut conectores = Vec::new();
    let total_api = candidatas.len();

    for (idx, troca) in candidatas.iter().enumerate() {
        let (host, caminho, query) = extrair_host_caminho(&troca.url);
        let mut url_modelo_caminho = caminho.clone();
        let mut url_modelo_query = query.clone();
        let mut corpo_modelo = troca.corpo.clone();
        let mut params_encontrados: Vec<(String, String, String)> = Vec::new();

        for (campo, valor) in &unicas_digitadas {
            let nome_base = normalizar_nome(campo);
            let mut nome = nome_base.clone();
            let mut contador = 2;
            while params_encontrados.iter().any(|(n, _, _)| *n == nome) {
                nome = format!("{}_{}", nome_base, contador);
                contador += 1;
            }
            let marcador = format!("{{{{{}}}}}", nome);
            // valores de 1 caractere só contam quando ocupam o valor inteiro
            let curto = valor.chars().count() < 2;
            let mut achou = false;

            // procura no caminho
            if !curto && url_modelo_caminho.contains(valor.as_str()) {
                url_modelo_caminho = url_modelo_caminho.replace(valor.as_str(), &marcador);
                achou = true;
            }

            // procura na query (comparando decodificado)
            if !url_modelo_query.is_empty() {
                let mut partes_novas = Vec::new();
                for parte in url_modelo_query.split('&') {
                    if let Some(pos) = parte.find('=') {
                        let chave = &parte[..pos];
                        let val_enc = &parte[pos + 1..];
                        let val_dec = percent_decode(val_enc);
                        if val_dec == *valor {
                            partes_novas.push(format!("{}={}", chave, marcador));
                            achou = true;
                        } else if !curto && val_dec.contains(valor.as_str()) {
                            let novo_val = val_dec.replace(valor.as_str(), &marcador);
                            partes_novas.push(format!("{}={}", chave, novo_val));
                            achou = true;
                        } else {
                            partes_novas.push(parte.to_string());
                        }
                    } else {
                        let dec = percent_decode(parte);
                        if dec == *valor || (!curto && dec.contains(valor.as_str())) {
                            partes_novas.push(dec.replace(valor.as_str(), &marcador));
                            achou = true;
                        } else {
                            partes_novas.push(parte.to_string());
                        }
                    }
                }
                url_modelo_query = partes_novas.join("&");
            }

            // procura no corpo
            if let Some(ref corpo) = corpo_modelo {
                let ct = troca.tipo_conteudo.to_lowercase();
                if ct.contains("json") {
                    if let Some(novo) = substituir_em_json(corpo, valor, &marcador) {
                        corpo_modelo = Some(novo);
                        achou = true;
                    }
                } else if ct.contains("form-urlencoded") {
                    if let Some(novo) = substituir_texto(corpo, valor, &marcador) {
                        corpo_modelo = Some(novo);
                        achou = true;
                    } else {
                        let dec = percent_decode(corpo);
                        if let Some(novo) = substituir_texto(&dec, valor, &marcador) {
                            corpo_modelo = Some(novo);
                            achou = true;
                        }
                    }
                } else {
                    if let Some(novo) = substituir_texto(corpo, valor, &marcador) {
                        corpo_modelo = Some(novo);
                        achou = true;
                    }
                }
            }

            if achou {
                params_encontrados.push((nome, valor.clone(), marcador));
            }
        }

        if params_encontrados.is_empty() && total_api > 1 {
            continue;
        }

        let esquema = troca.url.split("://").next().unwrap_or("https");
        let mut url_modelo = format!("{}://{}", esquema, host);
        if !url_modelo_caminho.is_empty() {
            url_modelo.push_str(&url_modelo_caminho);
        }
        if !url_modelo_query.is_empty() {
            url_modelo.push('?');
            url_modelo.push_str(&url_modelo_query);
        }

        let parametros: Vec<Parametro> = params_encontrados
            .iter()
            .map(|(nome, valor, _)| Parametro {
                nome: nome.clone(),
                tipo: tipo_do_exemplo(valor),
                exemplo: valor.clone(),
            })
            .collect();

        let mut cabecalhos_filtrados = Vec::new();
        let mut credenciais = Vec::new();
        for (nome, valor) in &troca.cabecalhos {
            if deve_remover_cabecalho(nome) {
                if e_credencial(nome) {
                    let n_lower = nome.to_lowercase();
                    if !credenciais.contains(&n_lower) {
                        credenciais.push(n_lower);
                    }
                }
            } else {
                cabecalhos_filtrados.push((nome.clone(), valor.clone()));
            }
        }

        let pref = prefixo_host(&host);
        let nome_conector = format!("{}_{}", pref, idx + 1);
        let descricao = format!("Repete {} {} de {}", troca.metodo, caminho, host);

        let forma_resp = if let Some(ref resp) = troca.resposta {
            if let Ok(v) = serde_json::from_str(resp) {
                forma(&v)
            } else {
                Forma::Nulo
            }
        } else {
            Forma::Nulo
        };

        conectores.push(Conector {
            nome: nome_conector,
            descricao,
            metodo: troca.metodo.clone(),
            url_modelo,
            cabecalhos: cabecalhos_filtrados,
            corpo_modelo,
            parametros,
            credenciais,
            status_esperado: troca.status,
            forma_esperada: forma_resp,
            verificacoes: Vec::new(),
        });
    }

    conectores
}

/// (método, url, cabeçalhos, corpo) prontos para enviar.
pub type PedidoPreenchido = (String, String, Vec<(String, String)>, Option<String>);

pub fn preencher(
    c: &Conector,
    args: &serde_json::Map<String, serde_json::Value>,
) -> Result<PedidoPreenchido, String> {
    for p in &c.parametros {
        if !args.contains_key(&p.nome) {
            return Err(format!("parâmetro obrigatório ausente: {}", p.nome));
        }
        let val = &args[&p.nome];
        match p.tipo {
            TipoParametro::Texto => {
                if !val.is_string() {
                    return Err(format!("parâmetro {} deveria ser texto", p.nome));
                }
            }
            TipoParametro::Numero => {
                if !val.is_number() {
                    return Err(format!("parâmetro {} deveria ser número", p.nome));
                }
            }
            TipoParametro::Booleano => {
                if !val.is_boolean() {
                    return Err(format!("parâmetro {} deveria ser booleano", p.nome));
                }
            }
        }
    }

    let mut url_resultado = c.url_modelo.clone();
    let mut corpo_resultado = c.corpo_modelo.clone();

    for p in &c.parametros {
        let marcador = format!("{{{{{}}}}}", p.nome);
        let val = &args[&p.nome];

        // URL: sempre percent-encoded
        let texto = match val {
            serde_json::Value::String(s) => s.clone(),
            serde_json::Value::Number(n) => n.to_string(),
            serde_json::Value::Bool(b) => b.to_string(),
            _ => val.to_string(),
        };
        let codificado = percent_encode(&texto);
        url_resultado = url_resultado.replace(&marcador, &codificado);

        // Corpo
        if let Some(ref corpo) = corpo_resultado {
            let ct = c
                .cabecalhos
                .iter()
                .find(|(k, _)| k.to_lowercase() == "content-type")
                .map(|(_, v)| v.to_lowercase())
                .unwrap_or_default();

            if ct.contains("json")
                || corpo.trim_start().starts_with('{')
                || corpo.trim_start().starts_with('[')
            {
                // JSON: número/booleano sem aspas se marcador ocupa posição de valor inteiro
                match val {
                    serde_json::Value::Number(_) | serde_json::Value::Bool(_) => {
                        let com_aspas = format!("\"{}\"", marcador);
                        if corpo.contains(&com_aspas) {
                            corpo_resultado = Some(corpo.replace(&com_aspas, &texto));
                        } else {
                            corpo_resultado = Some(corpo.replace(&marcador, &texto));
                        }
                    }
                    serde_json::Value::String(s) => {
                        let escapado =
                            serde_json::to_string(s).unwrap_or_else(|_| format!("\"{}\"", s));
                        // se o marcador está dentro de uma string JSON, substitui só o conteúdo
                        let marcador_dentro = marcador.clone();
                        if corpo.contains(&marcador_dentro) {
                            // remove as aspas do escapado para inserir dentro da string existente
                            let conteudo_escapado = &escapado[1..escapado.len() - 1];
                            corpo_resultado =
                                Some(corpo.replace(&marcador_dentro, conteudo_escapado));
                        }
                    }
                    _ => {
                        corpo_resultado = Some(corpo.replace(&marcador, &texto));
                    }
                }
            } else if ct.contains("form-urlencoded") {
                corpo_resultado = Some(corpo.replace(&marcador, &percent_encode(&texto)));
            } else {
                corpo_resultado = Some(corpo.replace(&marcador, &texto));
            }
        }
    }

    let corpo_json = corpo_resultado
        .as_deref()
        .is_some_and(|t| t.trim_start().starts_with(['{', '[']));
    if corpo_json {
        let texto = corpo_resultado.as_deref().unwrap_or_default();
        if serde_json::from_str::<serde_json::Value>(texto).is_err() {
            return Err("os argumentos quebraram o JSON do corpo".to_string());
        }
    }

    Ok((
        c.metodo.clone(),
        url_resultado,
        c.cabecalhos.clone(),
        corpo_resultado,
    ))
}

pub fn forma(v: &serde_json::Value) -> Forma {
    match v {
        serde_json::Value::Null => Forma::Nulo,
        serde_json::Value::Bool(_) => Forma::Booleano,
        serde_json::Value::Number(_) => Forma::Numero,
        serde_json::Value::String(_) => Forma::Texto,
        serde_json::Value::Array(arr) => {
            let item = arr.first().map(|primeiro| Box::new(forma(primeiro)));
            Forma::Lista { item }
        }
        serde_json::Value::Object(obj) => {
            let mut campos = BTreeMap::new();
            for (k, val) in obj {
                campos.insert(k.clone(), forma(val));
            }
            Forma::Objeto { campos }
        }
    }
}

fn nome_tipo(f: &Forma) -> &'static str {
    match f {
        Forma::Nulo => "nulo",
        Forma::Booleano => "booleano",
        Forma::Numero => "número",
        Forma::Texto => "texto",
        Forma::Lista { .. } => "lista",
        Forma::Objeto { .. } => "objeto",
    }
}

pub fn diferencas(esperada: &Forma, obtida: &Forma) -> Vec<String> {
    let mut diffs = Vec::new();
    comp_forma(esperada, obtida, "$", &mut diffs);
    diffs
}

fn comp_forma(exp: &Forma, obt: &Forma, caminho: &str, diffs: &mut Vec<String>) {
    match (exp, obt) {
        (Forma::Objeto { campos: ce }, Forma::Objeto { campos: co }) => {
            for (chave, forma_esperada) in ce {
                let caminho_filho = format!("{}.{}", caminho, chave);
                if let Some(forma_obtida) = co.get(chave) {
                    comp_forma(forma_esperada, forma_obtida, &caminho_filho, diffs);
                } else {
                    diffs.push(format!(
                        "{}: campo esperado ausente ({})",
                        caminho_filho,
                        nome_tipo(forma_esperada)
                    ));
                }
            }
            // campos novos não contam como diferença
        }
        (Forma::Lista { item: ie }, Forma::Lista { item: io }) => match (ie, io) {
            (Some(e), Some(o)) => {
                let caminho_item = format!("{}[0]", caminho);
                comp_forma(e, o, &caminho_item, diffs);
            }
            (Some(e), None) => {
                diffs.push(format!(
                    "{caminho}: esperava lista com itens ({}), veio vazia",
                    nome_tipo(e)
                ));
            }
            _ => {}
        },
        (e, o) => {
            if std::mem::discriminant(e) != std::mem::discriminant(o) {
                diffs.push(format!(
                    "{}: esperava {}, veio {}",
                    caminho,
                    nome_tipo(e),
                    nome_tipo(o)
                ));
            }
        }
    }
}

pub fn verificar<'a>(
    c: &'a mut Conector,
    quando: &str,
    status: u16,
    corpo: &str,
) -> &'a Verificacao {
    let diffs = if status != c.status_esperado {
        vec![format!(
            "status: esperava {}, veio {}",
            c.status_esperado, status
        )]
    } else {
        let obtida = if corpo.is_empty() {
            Forma::Nulo
        } else {
            serde_json::from_str(corpo)
                .map(|v: serde_json::Value| forma(&v))
                .unwrap_or(Forma::Texto)
        };
        diferencas(&c.forma_esperada, &obtida)
    };

    c.verificacoes.push(Verificacao {
        quando: quando.to_string(),
        status_obtido: status,
        diferencas: diffs,
        aprovado_por: None,
    });

    c.verificacoes.last().expect("verificação recém-inserida")
}

pub fn aceito(c: &Conector) -> bool {
    if let Some(v) = c.verificacoes.last() {
        v.diferencas.is_empty() && v.aprovado_por.is_some()
    } else {
        false
    }
}

pub fn aprovar(c: &mut Conector, quem: &str) -> Result<(), String> {
    if let Some(v) = c.verificacoes.last_mut() {
        if !v.diferencas.is_empty() || v.status_obtido != c.status_esperado {
            return Err("última verificação falhou, não é possível aprovar".to_string());
        }
        v.aprovado_por = Some(quem.to_string());
        Ok(())
    } else {
        Err("nenhuma verificação registrada".to_string())
    }
}

/// Converte argumentos digitados como texto (`nome=valor`) no tipo de cada parâmetro.
pub fn argumentos_de_texto(
    c: &Conector,
    pares: &[(String, String)],
) -> Result<serde_json::Map<String, serde_json::Value>, String> {
    let mut args = serde_json::Map::new();
    for (nome, valor) in pares {
        let p = c
            .parametros
            .iter()
            .find(|p| &p.nome == nome)
            .ok_or_else(|| format!("o conector {} não tem o parâmetro {nome}", c.nome))?;
        let v = match p.tipo {
            TipoParametro::Texto => serde_json::Value::String(valor.clone()),
            TipoParametro::Numero => serde_json::from_str::<serde_json::Number>(valor)
                .map(serde_json::Value::Number)
                .map_err(|_| format!("{nome} precisa ser número, veio {valor:?}"))?,
            TipoParametro::Booleano => match valor.as_str() {
                "true" | "sim" => serde_json::Value::Bool(true),
                "false" | "nao" | "não" => serde_json::Value::Bool(false),
                _ => return Err(format!("{nome} precisa ser true/false, veio {valor:?}")),
            },
        };
        args.insert(nome.clone(), v);
    }
    Ok(args)
}

/// Nome do segredo que guarda o valor de um cabeçalho de credencial: `x-csrf-token` →
/// `x_csrf_token`. Quem chama busca no cofre (ou em `ZYLOS_SEGREDO_<NOME>`).
pub fn segredo_da_credencial(cabecalho: &str) -> String {
    cabecalho
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    fn troca_busca_wikipedia() -> Troca {
        Troca {
            metodo: "GET".to_string(),
            url:
                "https://pt.wikipedia.org/w/rest.php/v1/search/title?q=Rio%20de%20Janeiro&limit=10"
                    .to_string(),
            cabecalhos: vec![("Accept".to_string(), "application/json".to_string())],
            corpo: None,
            tipo_recurso: "XHR".to_string(),
            status: 200,
            tipo_conteudo: "application/json".to_string(),
            resposta: Some(r#"{"pages":[]}"#.to_string()),
        }
    }

    #[test]
    fn teste_1_busca_wikipedia() {
        let trocas = vec![troca_busca_wikipedia()];
        let digitados = vec![("busca".to_string(), "Rio de Janeiro".to_string())];
        let conectores = gerar(&trocas, &digitados);

        assert_eq!(conectores.len(), 1);
        let c = &conectores[0];
        assert_eq!(c.nome, "pt_wikipedia_org_1");
        assert!(c.url_modelo.contains("q={{busca}}"));
        assert_eq!(c.parametros.len(), 1);
        assert_eq!(c.parametros[0].nome, "busca");
        assert_eq!(c.parametros[0].tipo, TipoParametro::Texto);

        let mut args = serde_json::Map::new();
        args.insert("busca".to_string(), json!("São Paulo"));
        let (metodo, url, _cab, _corpo) = preencher(c, &args).expect("preencher falhou");
        assert_eq!(metodo, "GET");
        assert!(url.contains("q=S%C3%A3o%20Paulo"), "URL gerada: {}", url);
    }

    #[test]
    fn porta_fica_e_varios_campos_na_query() {
        let troca = Troca {
            metodo: "GET".into(),
            url: "http://127.0.0.1:8080/api?q=cadeira&cor=azul".into(),
            cabecalhos: vec![],
            corpo: None,
            tipo_recurso: "XHR".into(),
            status: 200,
            tipo_conteudo: "application/json".into(),
            resposta: Some("{}".into()),
        };
        let d = vec![
            ("Produto".to_string(), "cadeira".to_string()),
            ("Cor".to_string(), "azul".to_string()),
        ];
        let c = &gerar(&[troca], &d)[0];
        assert_eq!(
            c.url_modelo,
            "http://127.0.0.1:8080/api?q={{produto}}&cor={{cor}}"
        );
        assert_eq!(c.nome, "127_0_0_1_1");
    }

    #[test]
    fn argumentos_de_texto_respeitam_o_tipo() {
        let mut digitados = vec![("Quantidade".to_string(), "3".to_string())];
        digitados.push(("CEP".to_string(), "01001000".to_string()));
        let troca = Troca {
            metodo: "POST".into(),
            url: "https://api.exemplo.com/pedido".into(),
            cabecalhos: vec![("Content-Type".into(), "application/json".into())],
            corpo: Some(r#"{"cep":"01001000","quantidade":3}"#.into()),
            tipo_recurso: "Fetch".into(),
            status: 200,
            tipo_conteudo: "application/json".into(),
            resposta: Some("{}".into()),
        };
        let c = &gerar(&[troca], &digitados)[0];
        let a = argumentos_de_texto(
            c,
            &[
                ("quantidade".into(), "7".into()),
                ("cep".into(), "02002000".into()),
            ],
        )
        .unwrap();
        assert_eq!(a["quantidade"], json!(7));
        assert_eq!(a["cep"], json!("02002000"));
        assert!(argumentos_de_texto(c, &[("quantidade".into(), "sete".into())]).is_err());
        assert!(argumentos_de_texto(c, &[("outro".into(), "1".into())]).is_err());
        assert_eq!(segredo_da_credencial("X-CSRF-Token"), "x_csrf_token");
        assert_eq!(
            normalizar_nome("Pesquisar na Wikipédia"),
            "pesquisar_na_wikipedia"
        );
        assert_eq!(normalizar_nome("  Nº do CEP: "), "n_do_cep");
        assert_eq!(normalizar_nome("???"), "valor");
    }

    #[test]
    fn teste_2_post_json() {
        let troca = Troca {
            metodo: "POST".to_string(),
            url: "https://api.exemplo.com/pedido".to_string(),
            cabecalhos: vec![("Content-Type".to_string(), "application/json".to_string())],
            corpo: Some(r#"{"cep":"01001000","quantidade":2}"#.to_string()),
            tipo_recurso: "Fetch".to_string(),
            status: 201,
            tipo_conteudo: "application/json".to_string(),
            resposta: Some(r#"{"id":1}"#.to_string()),
        };
        let digitados = vec![
            ("CEP".to_string(), "01001000".to_string()),
            ("quantidade".to_string(), "2".to_string()),
        ];
        let conectores = gerar(&[troca], &digitados);
        assert_eq!(conectores.len(), 1);
        let c = &conectores[0];

        let corpo_m = c.corpo_modelo.as_ref().expect("corpo_modelo ausente");
        assert!(
            corpo_m.contains("\"{{cep}}\"") || corpo_m.contains("{{cep}}"),
            "corpo: {}",
            corpo_m
        );
        assert!(corpo_m.contains("{{quantidade}}"), "corpo: {}", corpo_m);

        let mut args = serde_json::Map::new();
        args.insert("cep".to_string(), json!("02002000"));
        args.insert("quantidade".to_string(), json!(5));
        let (_m, _u, _cab, corpo) = preencher(c, &args).expect("preencher falhou");
        let corpo_final = corpo.expect("corpo vazio");
        assert!(
            corpo_final.contains("\"quantidade\":5") || corpo_final.contains("\"quantidade\": 5"),
            "corpo final: {}",
            corpo_final
        );
        assert!(
            corpo_final.contains("\"02002000\""),
            "cep deveria estar entre aspas: {}",
            corpo_final
        );
    }

    #[test]
    fn teste_3_cabecalhos_credenciais() {
        let troca = Troca {
            metodo: "GET".to_string(),
            url: "https://api.exemplo.com/dados?x=teste123".to_string(),
            cabecalhos: vec![
                ("Cookie".to_string(), "sessao=abc".to_string()),
                ("Authorization".to_string(), "Bearer xyz".to_string()),
                ("X-CSRF-Token".to_string(), "tok123".to_string()),
                ("Accept".to_string(), "application/json".to_string()),
            ],
            corpo: None,
            tipo_recurso: "XHR".to_string(),
            status: 200,
            tipo_conteudo: "application/json".to_string(),
            resposta: Some(r#"{"ok":true}"#.to_string()),
        };
        let digitados = vec![("q".to_string(), "teste123".to_string())];
        let conectores = gerar(&[troca], &digitados);
        let c = &conectores[0];

        let nomes_cab: Vec<&str> = c.cabecalhos.iter().map(|(n, _)| n.as_str()).collect();
        assert!(nomes_cab.contains(&"Accept"));
        assert!(!nomes_cab.iter().any(|n| n.to_lowercase() == "cookie"));
        assert!(!nomes_cab
            .iter()
            .any(|n| n.to_lowercase() == "authorization"));
        assert!(!nomes_cab.iter().any(|n| n.to_lowercase() == "x-csrf-token"));

        assert!(c.credenciais.contains(&"cookie".to_string()));
        assert!(c.credenciais.contains(&"authorization".to_string()));
        assert!(c.credenciais.contains(&"x-csrf-token".to_string()));
    }

    #[test]
    fn teste_4_tipos_ignorados() {
        let trocas = vec![
            Troca {
                metodo: "GET".to_string(),
                url: "https://exemplo.com/img.png".to_string(),
                cabecalhos: vec![],
                corpo: None,
                tipo_recurso: "Image".to_string(),
                status: 200,
                tipo_conteudo: "image/png".to_string(),
                resposta: None,
            },
            Troca {
                metodo: "GET".to_string(),
                url: "https://exemplo.com/".to_string(),
                cabecalhos: vec![],
                corpo: None,
                tipo_recurso: "Document".to_string(),
                status: 200,
                tipo_conteudo: "text/html".to_string(),
                resposta: Some("<html></html>".to_string()),
            },
            Troca {
                metodo: "GET".to_string(),
                url: "https://exemplo.com/api".to_string(),
                cabecalhos: vec![],
                corpo: None,
                tipo_recurso: "XHR".to_string(),
                status: 200,
                tipo_conteudo: "text/html".to_string(),
                resposta: Some("<div>ok</div>".to_string()),
            },
        ];
        let digitados = vec![("q".to_string(), "teste".to_string())];
        let conectores = gerar(&trocas, &digitados);
        assert!(
            conectores.is_empty(),
            "não deveria gerar conector para imagem/documento/html"
        );
    }

    #[test]
    fn teste_5_diferencas() {
        let esperada = forma(&json!({
            "nome": "teste",
            "idade": 30,
            "ativo": true
        }));
        let obtida = forma(&json!({
            "nome": "teste",
            "idade": "trinta",
            "extra": "novo"
        }));
        let diffs = diferencas(&esperada, &obtida);
        assert!(
            diffs
                .iter()
                .any(|d| d.contains("ativo") && d.contains("ausente")),
            "deveria reportar campo sumido: {:?}",
            diffs
        );
        assert!(
            diffs
                .iter()
                .any(|d| d.contains("idade") && d.contains("número") && d.contains("texto")),
            "deveria reportar tipo trocado: {:?}",
            diffs
        );
        assert!(
            !diffs.iter().any(|d| d.contains("extra")),
            "campo novo não deveria aparecer: {:?}",
            diffs
        );

        // lista vazia não prova a forma dos itens: verificar com um valor que traga itens
        let exp_lista = forma(&json!({"itens": [1, 2]}));
        let obt_lista = forma(&json!({"itens": []}));
        assert_eq!(
            diferencas(&exp_lista, &obt_lista),
            vec!["$.itens: esperava lista com itens (número), veio vazia".to_string()]
        );

        // valor de 1 caractere marca só o primeiro campo igual
        let t = Troca {
            metodo: "POST".into(),
            url: "https://api.exemplo.com/x".into(),
            cabecalhos: vec![],
            corpo: Some(r#"{"qtd":2,"pagina":2}"#.into()),
            tipo_recurso: "Fetch".into(),
            status: 200,
            tipo_conteudo: "application/json".into(),
            resposta: Some("{}".into()),
        };
        let c = &gerar(std::slice::from_ref(&t), &[("Qtd".into(), "2".into())])[0];
        // Compara como JSON: com `preserve_order` (ligado por outra dependência do workspace)
        // a ordem das chaves no texto muda.
        let json = |c: &Conector| -> serde_json::Value {
            serde_json::from_str(c.corpo_modelo.as_deref().expect("corpo")).expect("json")
        };
        assert_eq!(json(c), serde_json::json!({"pagina": 2, "qtd": "{{qtd}}"}));
        // sem campo com o nome do parâmetro, fica só o primeiro
        let c = &gerar(&[t], &[("Quantidade".into(), "2".into())])[0];
        // Qual é o "primeiro" depende da ordem das chaves; o que vale é trocar só um.
        let v = json(c);
        let trocados = v
            .as_object()
            .expect("objeto")
            .values()
            .filter(|x| *x == "{{quantidade}}")
            .count();
        assert_eq!(trocados, 1, "{v}");
        assert!(v["pagina"] == 2 || v["qtd"] == 2, "{v}");
    }

    #[test]
    fn teste_6_aceito_e_aprovar() {
        let mut c = Conector {
            nome: "teste".to_string(),
            descricao: "teste".to_string(),
            metodo: "GET".to_string(),
            url_modelo: "https://exemplo.com".to_string(),
            cabecalhos: vec![],
            corpo_modelo: None,
            parametros: vec![],
            credenciais: vec![],
            status_esperado: 200,
            forma_esperada: forma(&json!({"ok": true})),
            verificacoes: vec![],
        };

        assert!(!aceito(&c), "sem verificação deveria ser falso");

        verificar(&mut c, "agora", 500, r#"{"erro":"falha"}"#);
        assert!(!aceito(&c), "verificação que falhou deveria ser falso");
        let res = aprovar(&mut c, "alguem");
        assert!(res.is_err(), "aprovar verificação falha deveria dar erro");

        verificar(&mut c, "depois", 200, r#"{"ok":true}"#);
        assert!(!aceito(&c), "sem aprovação deveria ser falso");

        aprovar(&mut c, "admin").expect("aprovar deveria funcionar");
        assert!(aceito(&c), "depois de aprovar deveria ser verdadeiro");
    }

    #[test]
    fn teste_7_falta_parametro() {
        let c = Conector {
            nome: "teste".to_string(),
            descricao: "teste".to_string(),
            metodo: "GET".to_string(),
            url_modelo: "https://exemplo.com?q={{busca}}".to_string(),
            cabecalhos: vec![],
            corpo_modelo: None,
            parametros: vec![Parametro {
                nome: "busca".to_string(),
                tipo: TipoParametro::Texto,
                exemplo: "teste".to_string(),
            }],
            credenciais: vec![],
            status_esperado: 200,
            forma_esperada: Forma::Nulo,
            verificacoes: vec![],
        };

        let args = serde_json::Map::new();
        let res = preencher(&c, &args);
        assert!(res.is_err());
        let err = res.unwrap_err();
        assert!(
            err.contains("busca"),
            "erro deveria mencionar o parâmetro: {}",
            err
        );
    }
}
