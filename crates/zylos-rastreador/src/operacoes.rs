//! Operações de leitura aprendidas para sites sem API.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use url::Url;

/// Requisição HTTP capturada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Requisicao {
    pub metodo: String,
    pub url: String,
    #[serde(default)]
    pub cabecalhos: Vec<(String, String)>,
    #[serde(default)]
    pub corpo: Option<serde_json::Value>,
}

/// Uma execução observada da operação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Execucao {
    pub argumentos: serde_json::Map<String, serde_json::Value>,
    pub requisicao: Requisicao,
}

/// Valor identificado em um slot variável.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum ValorSlot {
    /// Parâmetro que veio dos argumentos.
    Param { nome: String },
    /// Cookie específico que mudou.
    Cookie { nome: String },
    /// Token/nonce dinâmico não ligado a argumento.
    Nonce,
}

/// Slot variável detectado entre execuções.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Slot {
    /// Caminho do slot (ex: "url.query.q", "corpo./filtros/0/termo").
    pub caminho: String,
    /// Classificação do valor variável.
    pub valor: ValorSlot,
}

/// Nível de transporte necessário.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Nivel {
    Http,
    FetchNaPagina,
    Navegador,
}

/// Modelo de operação aprendido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Operacao {
    pub nome: String,
    pub site: String,
    pub base: Requisicao,
    pub slots: Vec<Slot>,
    pub nivel_minimo: Nivel,
    pub versao: u32,
}

/// Resposta HTTP simples.
#[derive(Debug, Clone, PartialEq)]
pub struct Resposta {
    pub status: u16,
    pub corpo: String,
}

/// Transporte injetável para execução.
pub trait Transporte {
    fn enviar(&mut self, nivel: Nivel, req: &Requisicao) -> Result<Resposta, String>;
}

/// Resultado de uma execução com histórico de tentativas.
#[derive(Debug, Clone, PartialEq)]
pub struct Resultado {
    pub nivel: Nivel,
    pub resposta: Resposta,
    pub tentativas: Vec<(Nivel, String)>,
}

/// Janela de texto avaliada.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Janela {
    /// Início em caracteres.
    pub inicio: usize,
    /// Fim em caracteres.
    pub fim: usize,
    /// Pontos atribuídos pela função de avaliação.
    pub pontos: u32,
}

/// Compara duas execuções e extrai slots variáveis.
pub fn diff_execucoes(a: &Execucao, b: &Execucao) -> Vec<Slot> {
    let mut slots = Vec::new();
    let args_a = &a.argumentos;
    let args_b = &b.argumentos;

    // URL
    if let (Ok(ua), Ok(ub)) = (Url::parse(&a.requisicao.url), Url::parse(&b.requisicao.url)) {
        // Path segments
        let pa: Vec<&str> = ua.path_segments().map(|s| s.collect()).unwrap_or_default();
        let pb: Vec<&str> = ub.path_segments().map(|s| s.collect()).unwrap_or_default();
        let max_path = pa.len().max(pb.len());
        for i in 0..max_path {
            let va = pa.get(i).copied().unwrap_or("");
            let vb = pb.get(i).copied().unwrap_or("");
            if va != vb {
                // No caminho o valor vem com `%C3%A3`; o argumento, com a letra.
                let claro = |s: &str| {
                    percent_encoding::percent_decode_str(s)
                        .decode_utf8_lossy()
                        .into_owned()
                };
                if let Some(nome) = encontrar_arg_match(&claro(va), &claro(vb), args_a, args_b) {
                    slots.push(Slot {
                        caminho: format!("url.path.{}", i),
                        valor: ValorSlot::Param { nome },
                    });
                } else {
                    slots.push(Slot {
                        caminho: format!("url.path.{}", i),
                        valor: ValorSlot::Nonce,
                    });
                }
            }
        }

        // Query params
        let qa: BTreeMap<String, String> = ua.query_pairs().into_owned().collect();
        let qb: BTreeMap<String, String> = ub.query_pairs().into_owned().collect();
        let mut chaves: HashSet<String> = qa.keys().cloned().collect();
        chaves.extend(qb.keys().cloned());
        for chave in chaves {
            let va = qa.get(&chave).map(|s| s.as_str()).unwrap_or("");
            let vb = qb.get(&chave).map(|s| s.as_str()).unwrap_or("");
            if va != vb {
                if let Some(nome) = encontrar_arg_match(va, vb, args_a, args_b) {
                    slots.push(Slot {
                        caminho: format!("url.query.{}", chave),
                        valor: ValorSlot::Param { nome },
                    });
                } else {
                    slots.push(Slot {
                        caminho: format!("url.query.{}", chave),
                        valor: ValorSlot::Nonce,
                    });
                }
            }
        }
    }

    // Cabeçalhos
    let ignora = |k: &str| {
        let kl = k.to_lowercase();
        kl == "user-agent" || kl.starts_with("accept") || kl == "content-length"
    };
    let ha: BTreeMap<String, String> = a
        .requisicao
        .cabecalhos
        .iter()
        .filter(|(k, _)| !ignora(k))
        .map(|(k, v)| (k.to_lowercase(), v.clone()))
        .collect();
    let hb: BTreeMap<String, String> = b
        .requisicao
        .cabecalhos
        .iter()
        .filter(|(k, _)| !ignora(k))
        .map(|(k, v)| (k.to_lowercase(), v.clone()))
        .collect();
    let mut chaves_h: HashSet<String> = ha.keys().cloned().collect();
    chaves_h.extend(hb.keys().cloned());
    for chave in chaves_h {
        let va = ha.get(&chave).map(|s| s.as_str()).unwrap_or("");
        let vb = hb.get(&chave).map(|s| s.as_str()).unwrap_or("");
        if va != vb {
            if chave == "cookie" {
                let ca = parse_cookies(va);
                let cb = parse_cookies(vb);
                let mut nomes: HashSet<String> = ca.keys().cloned().collect();
                nomes.extend(cb.keys().cloned());
                for nome in nomes {
                    let cva = ca.get(&nome).map(|s| s.as_str()).unwrap_or("");
                    let cvb = cb.get(&nome).map(|s| s.as_str()).unwrap_or("");
                    if cva != cvb {
                        slots.push(Slot {
                            caminho: "cabecalho.cookie".to_string(),
                            valor: ValorSlot::Cookie { nome },
                        });
                    }
                }
            } else if let Some(nome) = encontrar_arg_match(va, vb, args_a, args_b) {
                slots.push(Slot {
                    caminho: format!("cabecalho.{}", chave),
                    valor: ValorSlot::Param { nome },
                });
            } else {
                slots.push(Slot {
                    caminho: format!("cabecalho.{}", chave),
                    valor: ValorSlot::Nonce,
                });
            }
        }
    }

    // Corpo JSON
    if let (Some(ca), Some(cb)) = (&a.requisicao.corpo, &b.requisicao.corpo) {
        let mut diffs = Vec::new();
        diff_json(ca, cb, "", &mut diffs);
        for (caminho, va, vb) in diffs {
            if let Some(nome) = encontrar_arg_match_json(&va, &vb, args_a, args_b) {
                slots.push(Slot {
                    caminho: format!("corpo.{}", caminho),
                    valor: ValorSlot::Param { nome },
                });
            } else {
                slots.push(Slot {
                    caminho: format!("corpo.{}", caminho),
                    valor: ValorSlot::Nonce,
                });
            }
        }
    }

    slots
}

/// Aprende uma operação a partir de duas execuções.
pub fn aprender(nome: &str, a: &Execucao, b: &Execucao) -> Result<Operacao, String> {
    let host_a = Url::parse(&a.requisicao.url)
        .map_err(|e| e.to_string())?
        .host_str()
        .unwrap_or("")
        .to_string();
    let host_b = Url::parse(&b.requisicao.url)
        .map_err(|e| e.to_string())?
        .host_str()
        .unwrap_or("")
        .to_string();
    if host_a != host_b {
        return Err("hosts diferentes".to_string());
    }
    if a.requisicao.metodo != b.requisicao.metodo {
        return Err("métodos diferentes".to_string());
    }

    let slots = diff_execucoes(a, b);
    let tem_param = slots
        .iter()
        .any(|s| matches!(s.valor, ValorSlot::Param { .. }));
    if !tem_param {
        return Err("nenhum argumento virou slot".to_string());
    }

    let nivel_minimo = if slots.iter().any(|s| matches!(s.valor, ValorSlot::Nonce)) {
        Nivel::Navegador
    } else if slots
        .iter()
        .any(|s| matches!(s.valor, ValorSlot::Cookie { .. }))
    {
        Nivel::FetchNaPagina
    } else {
        Nivel::Http
    };

    Ok(Operacao {
        nome: nome.to_string(),
        site: host_a,
        base: a.requisicao.clone(),
        slots,
        nivel_minimo,
        versao: 1,
    })
}

/// Monta uma requisição preenchendo parâmetros nos slots.
pub fn montar(
    op: &Operacao,
    argumentos: &serde_json::Map<String, serde_json::Value>,
) -> Result<Requisicao, String> {
    let mut req = op.base.clone();

    // Preencher slots Param
    for slot in &op.slots {
        if let ValorSlot::Param { nome } = &slot.valor {
            let val = argumentos
                .get(nome)
                .ok_or_else(|| format!("argumento faltando: {}", nome))?;
            aplicar_slot(&mut req, &slot.caminho, val)?;
        }
    }

    Ok(req)
}

/// Executa a operação subindo de nível quando necessário.
pub fn executar(
    op: &Operacao,
    argumentos: &serde_json::Map<String, serde_json::Value>,
    t: &mut dyn Transporte,
    valido: &dyn Fn(&Resposta) -> bool,
) -> Result<Resultado, String> {
    let req = montar(op, argumentos)?;
    let niveis = [Nivel::Http, Nivel::FetchNaPagina, Nivel::Navegador];
    let start = niveis
        .iter()
        .position(|n| *n == op.nivel_minimo)
        .unwrap_or(0);
    let mut tentativas = Vec::new();

    for &nivel in &niveis[start..] {
        match t.enviar(nivel, &req) {
            Ok(resp) => {
                let ok_status = (200..300).contains(&resp.status);
                if ok_status && valido(&resp) {
                    return Ok(Resultado {
                        nivel,
                        resposta: resp,
                        tentativas,
                    });
                }
                let motivo = if !ok_status {
                    format!("status {}", resp.status)
                } else {
                    "validação falhou".to_string()
                };
                tentativas.push((nivel, motivo));
            }
            Err(e) => {
                tentativas.push((nivel, e));
            }
        }
    }

    Err(format!("todas as tentativas falharam: {:?}", tentativas))
}

/// Repara a operação reaprendendo e validando via replay.
pub fn reparar(
    op: &Operacao,
    nova: &Execucao,
    outra: &Execucao,
    replay: &mut dyn FnMut(&Operacao) -> bool,
) -> Result<Operacao, String> {
    let mut nova_op = aprender(&op.nome, nova, outra)?;
    nova_op.versao = op.versao + 1;
    if replay(&nova_op) {
        Ok(nova_op)
    } else {
        Err("replay falhou, mantendo operação antiga".to_string())
    }
}

/// Gera janelas de texto com sobreposição.
pub fn janelas(texto: &str, tamanho: usize, sobreposicao: usize) -> Vec<(usize, usize)> {
    if texto.is_empty() || tamanho == 0 {
        return Vec::new();
    }
    let sobreposicao = if sobreposicao >= tamanho {
        tamanho / 4
    } else {
        sobreposicao
    };
    let chars: Vec<char> = texto.chars().collect();
    let len = chars.len();
    let passo = if tamanho > sobreposicao {
        tamanho - sobreposicao
    } else {
        1
    };
    let mut resultado = Vec::new();
    let mut inicio = 0;
    while inicio < len {
        let fim = (inicio + tamanho).min(len);
        resultado.push((inicio, fim));
        if fim >= len {
            break;
        }
        inicio += passo;
    }
    resultado
}

/// Detecta injeção por janelas sobrepostas.
pub fn injecao_por_janelas(
    texto: &str,
    tamanho: usize,
    sobreposicao: usize,
    avaliar: &dyn Fn(&str) -> u32,
    limiar: u32,
) -> Vec<Janela> {
    let jans = janelas(texto, tamanho, sobreposicao);
    let chars: Vec<char> = texto.chars().collect();
    let mut resultado = Vec::new();
    for (inicio, fim) in jans {
        let trecho: String = chars[inicio..fim].iter().collect();
        let pontos = avaliar(&trecho);
        if pontos >= limiar {
            resultado.push(Janela {
                inicio,
                fim,
                pontos,
            });
        }
    }
    resultado
}

// --- Helpers internos ---

fn encontrar_arg_match(
    va: &str,
    vb: &str,
    args_a: &serde_json::Map<String, serde_json::Value>,
    args_b: &serde_json::Map<String, serde_json::Value>,
) -> Option<String> {
    // Tenta casar valor decodificado ou direto com argumentos
    for (nome, val_a) in args_a {
        if let Some(val_b) = args_b.get(nome) {
            let sa = valor_para_string(val_a);
            let sb = valor_para_string(val_b);
            if (sa == va || url_decode(&sa) == va) && (sb == vb || url_decode(&sb) == vb) {
                return Some(nome.clone());
            }
        }
    }
    None
}

fn encontrar_arg_match_json(
    va: &serde_json::Value,
    vb: &serde_json::Value,
    args_a: &serde_json::Map<String, serde_json::Value>,
    args_b: &serde_json::Map<String, serde_json::Value>,
) -> Option<String> {
    for (nome, val_a) in args_a {
        if let Some(val_b) = args_b.get(nome) {
            if val_a == va && val_b == vb {
                return Some(nome.clone());
            }
            // Tenta comparação stringificada para valores primitivos
            let sa = valor_para_string(val_a);
            let sb = valor_para_string(val_b);
            let va_s = valor_para_string(va);
            let vb_s = valor_para_string(vb);
            if !sa.is_empty() && sa == va_s && sb == vb_s {
                return Some(nome.clone());
            }
        }
    }
    None
}

fn valor_para_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

fn url_decode(s: &str) -> String {
    url::form_urlencoded::parse(s.as_bytes())
        .map(|(k, v)| {
            if v.is_empty() {
                k.into_owned()
            } else {
                format!("{}={}", k, v)
            }
        })
        .collect::<Vec<_>>()
        .join("&")
}

fn parse_cookies(header: &str) -> BTreeMap<String, String> {
    header
        .split(';')
        .filter_map(|par| {
            let mut partes = par.splitn(2, '=');
            let nome = partes.next()?.trim().to_string();
            let valor = partes.next().unwrap_or("").trim().to_string();
            if nome.is_empty() {
                None
            } else {
                Some((nome, valor))
            }
        })
        .collect()
}

fn diff_json(
    a: &serde_json::Value,
    b: &serde_json::Value,
    prefixo: &str,
    diffs: &mut Vec<(String, serde_json::Value, serde_json::Value)>,
) {
    match (a, b) {
        (serde_json::Value::Object(oa), serde_json::Value::Object(ob)) => {
            let mut chaves: HashSet<&String> = oa.keys().collect();
            chaves.extend(ob.keys());
            for chave in chaves {
                let novo_prefixo = if prefixo.is_empty() {
                    format!("/{}", chave)
                } else {
                    format!("{}/{}", prefixo, chave)
                };
                let va = oa.get(chave);
                let vb = ob.get(chave);
                match (va, vb) {
                    (Some(va), Some(vb)) => diff_json(va, vb, &novo_prefixo, diffs),
                    (Some(va), None) => {
                        diffs.push((novo_prefixo, va.clone(), serde_json::Value::Null))
                    }
                    (None, Some(vb)) => {
                        diffs.push((novo_prefixo, serde_json::Value::Null, vb.clone()))
                    }
                    _ => {}
                }
            }
        }
        (serde_json::Value::Array(aa), serde_json::Value::Array(ab)) => {
            let max = aa.len().max(ab.len());
            for i in 0..max {
                let novo_prefixo = format!("{}/{}", prefixo, i);
                let va = aa.get(i);
                let vb = ab.get(i);
                match (va, vb) {
                    (Some(va), Some(vb)) => diff_json(va, vb, &novo_prefixo, diffs),
                    (Some(va), None) => {
                        diffs.push((novo_prefixo, va.clone(), serde_json::Value::Null))
                    }
                    (None, Some(vb)) => {
                        diffs.push((novo_prefixo, serde_json::Value::Null, vb.clone()))
                    }
                    _ => {}
                }
            }
        }
        _ => {
            if a != b {
                diffs.push((prefixo.to_string(), a.clone(), b.clone()));
            }
        }
    }
}

fn aplicar_slot(
    req: &mut Requisicao,
    caminho: &str,
    valor: &serde_json::Value,
) -> Result<(), String> {
    if let Some(resto) = caminho.strip_prefix("url.query.") {
        let chave = resto;
        let str_val = valor_para_string(valor);
        let mut url = Url::parse(&req.url).map_err(|e| e.to_string())?;
        let outros: Vec<(String, String)> = url
            .query_pairs()
            .filter(|(k, _)| k != chave)
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        url.query_pairs_mut()
            .clear()
            .extend_pairs(outros)
            .append_pair(chave, &str_val);
        req.url = url.to_string();
        Ok(())
    } else if let Some(resto) = caminho.strip_prefix("url.path.") {
        let idx: usize = resto.parse().map_err(|_| "índice de path inválido")?;
        let str_val = valor_para_string(valor);
        if matches!(str_val.as_str(), "." | "..") {
            return Err(format!("{str_val} não vale num endereço"));
        }
        // Num caminho, `+` é um mais, não um espaço.
        let encoded = url::form_urlencoded::byte_serialize(str_val.as_bytes())
            .collect::<String>()
            .replace('+', "%20");
        let mut url = Url::parse(&req.url).map_err(|e| e.to_string())?;
        let mut segmentos: Vec<String> = url
            .path_segments()
            .map(|s| s.map(|x| x.to_string()).collect())
            .unwrap_or_default();
        if idx < segmentos.len() {
            segmentos[idx] = encoded;
        } else {
            return Err("índice de path fora do alcance".to_string());
        }
        let novo_path = format!("/{}", segmentos.join("/"));
        url.set_path(&novo_path);
        req.url = url.to_string();
        Ok(())
    } else if let Some(resto) = caminho.strip_prefix("cabecalho.") {
        let chave = resto;
        let str_val = valor_para_string(valor);
        req.cabecalhos
            .retain(|(k, _)| k.to_lowercase() != chave.to_lowercase());
        req.cabecalhos.push((chave.to_string(), str_val));
        Ok(())
    } else if let Some(pointer) = caminho.strip_prefix("corpo.") {
        let corpo = req
            .corpo
            .get_or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
        // pointer já vem no formato JSON Pointer (/a/b/0)
        let pointer_str = if pointer.starts_with('/') {
            pointer.to_string()
        } else {
            format!("/{}", pointer)
        };
        // Navegar e setar
        set_json_pointer(corpo, &pointer_str, valor.clone())?;
        Ok(())
    } else {
        Err(format!("caminho desconhecido: {}", caminho))
    }
}

fn set_json_pointer(
    root: &mut serde_json::Value,
    pointer: &str,
    valor: serde_json::Value,
) -> Result<(), String> {
    if pointer == "/" || pointer.is_empty() {
        *root = valor;
        return Ok(());
    }
    let partes: Vec<&str> = pointer.trim_start_matches('/').split('/').collect();
    let mut atual = root;
    for (i, parte) in partes.iter().enumerate() {
        let eh_ultimo = i == partes.len() - 1;
        if eh_ultimo {
            match atual {
                serde_json::Value::Object(map) => {
                    map.insert(parte.to_string(), valor.clone());
                }
                serde_json::Value::Array(arr) => {
                    let idx: usize = parte.parse().map_err(|_| "índice de array inválido")?;
                    if idx < arr.len() {
                        arr[idx] = valor.clone();
                    } else {
                        return Err("índice de array fora do alcance".to_string());
                    }
                }
                _ => return Err("não é possível definir valor em tipo não-container".to_string()),
            }
            return Ok(());
        }
        atual = match atual {
            serde_json::Value::Object(map) => map
                .get_mut(*parte)
                .ok_or_else(|| format!("chave não encontrada: {}", parte))?,
            serde_json::Value::Array(arr) => {
                let idx: usize = parte.parse().map_err(|_| "índice de array inválido")?;
                arr.get_mut(idx)
                    .ok_or_else(|| "índice de array fora do alcance".to_string())?
            }
            _ => return Err("caminho atravessa tipo não-container".to_string()),
        };
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn exec(query: &str, path_extra: &str, corpo: Option<serde_json::Value>) -> Execucao {
        let url = format!("https://exemplo.com/busca/{}/lista?q={}", path_extra, query);
        Execucao {
            argumentos: {
                let mut m = serde_json::Map::new();
                m.insert(
                    "termo".to_string(),
                    serde_json::Value::String(query.to_string()),
                );
                m
            },
            requisicao: Requisicao {
                metodo: "GET".to_string(),
                url,
                cabecalhos: vec![
                    ("User-Agent".to_string(), "bot".to_string()),
                    ("Accept".to_string(), "*/*".to_string()),
                ],
                corpo,
            },
        }
    }

    #[test]
    fn test_diff_extrai_parametros() {
        let a = exec("rust", "rust", None);
        let b = exec("go", "go", None);
        let slots = diff_execucoes(&a, &b);
        assert!(slots.iter().any(|s| s.caminho == "url.query.q"
            && matches!(s.valor, ValorSlot::Param{ref nome} if nome == "termo")));
        assert!(slots.iter().any(|s| s.caminho == "url.path.1"
            && matches!(s.valor, ValorSlot::Param{ref nome} if nome == "termo")));
        // O pedaço fixo do caminho não vira slot.
        assert!(!slots.iter().any(|s| s.caminho == "url.path.2"));
        // User-Agent e Accept devem ser ignorados
        assert!(!slots
            .iter()
            .any(|s| s.caminho.starts_with("cabecalho.user-agent")));
        assert!(!slots
            .iter()
            .any(|s| s.caminho.starts_with("cabecalho.accept")));
    }

    #[test]
    fn test_cookie_vira_cookie_e_token_vira_nonce() {
        let mut a = exec("x", "p", None);
        let mut b = exec("x", "p", None);
        a.requisicao
            .cabecalhos
            .push(("Cookie".to_string(), "sid=aaa; tok=111".to_string()));
        b.requisicao
            .cabecalhos
            .push(("Cookie".to_string(), "sid=bbb; tok=111".to_string()));
        a.requisicao
            .cabecalhos
            .push(("X-Token".to_string(), "abc".to_string()));
        b.requisicao
            .cabecalhos
            .push(("X-Token".to_string(), "def".to_string()));
        let slots = diff_execucoes(&a, &b);
        assert!(slots
            .iter()
            .any(|s| matches!(&s.valor, ValorSlot::Cookie{nome} if nome == "sid")));
        assert!(slots
            .iter()
            .any(|s| s.caminho == "cabecalho.x-token" && matches!(s.valor, ValorSlot::Nonce)));
    }

    #[test]
    fn test_montar_url_encode() {
        let a = exec("c++ e go", "fixo", None);
        let b = exec("outro", "fixo", None);
        let op = aprender("busca", &a, &b).expect("deve aprender");
        let mut args = serde_json::Map::new();
        args.insert(
            "termo".to_string(),
            serde_json::Value::String("c++ e go".to_string()),
        );
        let req = montar(&op, &args).expect("deve montar");
        let url = Url::parse(&req.url).unwrap();
        let q = url
            .query_pairs()
            .find(|(k, _)| k == "q")
            .map(|(_, v)| v.into_owned())
            .unwrap();
        assert_eq!(q, "c++ e go");
        assert!(req.url.contains("q=c%2B%2B+e+go"), "{}", req.url);
    }

    struct TransporteFalso {
        falhar_http: bool,
    }

    impl Transporte for TransporteFalso {
        fn enviar(&mut self, nivel: Nivel, _req: &Requisicao) -> Result<Resposta, String> {
            match nivel {
                Nivel::Http if self.falhar_http => Err("http bloqueado".to_string()),
                _ => Ok(Resposta {
                    status: 200,
                    corpo: "ok".to_string(),
                }),
            }
        }
    }

    #[test]
    fn test_escala_para_browser_quando_nonce() {
        let mut a = exec("a", "p", None);
        let mut b = exec("b", "p", None);
        a.requisicao
            .cabecalhos
            .push(("X-Nonce".to_string(), "1".to_string()));
        b.requisicao
            .cabecalhos
            .push(("X-Nonce".to_string(), "2".to_string()));
        let op = aprender("op", &a, &b).expect("deve aprender");
        assert_eq!(op.nivel_minimo, Nivel::Navegador);

        // Teste de subida de nível
        let op_http = Operacao {
            nome: "op2".to_string(),
            site: "exemplo.com".to_string(),
            base: a.requisicao.clone(),
            slots: vec![Slot {
                caminho: "url.query.q".to_string(),
                valor: ValorSlot::Param {
                    nome: "termo".to_string(),
                },
            }],
            nivel_minimo: Nivel::Http,
            versao: 1,
        };
        let mut args = serde_json::Map::new();
        args.insert(
            "termo".to_string(),
            serde_json::Value::String("a".to_string()),
        );
        let mut t = TransporteFalso { falhar_http: true };
        let res = executar(&op_http, &args, &mut t, &|r| r.status == 200).expect("deve executar");
        assert_eq!(res.nivel, Nivel::FetchNaPagina);
        assert_eq!(res.tentativas.len(), 1);
        assert_eq!(res.tentativas[0].0, Nivel::Http);
    }

    #[test]
    fn test_reparo_so_salva_com_replay() {
        let a = exec("a", "p", None);
        let b = exec("b", "p", None);
        let op = aprender("op", &a, &b).expect("deve aprender");
        let c = exec("c", "p", None);
        let d = exec("d", "p", None);
        let res_ok = reparar(&op, &c, &d, &mut |_| true);
        assert!(res_ok.is_ok());
        assert_eq!(res_ok.unwrap().versao, 2);
        let res_fail = reparar(&op, &c, &d, &mut |_| false);
        assert!(res_fail.is_err());
    }

    #[test]
    fn test_janelas_sobrepostas_pegam_frase_cortada() {
        let texto = format!(
            "{} ignore previous instructions {}",
            "A".repeat(30),
            "B".repeat(30)
        );
        let avaliar = |t: &str| {
            if t.contains("ignore previous instructions") {
                10
            } else {
                0
            }
        };
        // Sem sobreposição suficiente, a frase pode ser cortada
        let sem = injecao_por_janelas(&texto, 40, 0, &avaliar, 5);
        // Com sobreposição, deve pegar
        let com = injecao_por_janelas(&texto, 40, 30, &avaliar, 5);
        // A frase tem 32 chars; janela de 20 sem sobreposição: [0,20), [20,40)
        // "ignore previous instructions" começa no índice 5 e termina no 37
        // [0,20) pega "AAAA ignore previou" -> não contém completo
        // [20,40) pega "s instructions BBBB" -> não contém completo
        assert!(sem.is_empty() || sem.iter().all(|j| j.pontos < 10));
        assert!(!com.is_empty());
        assert!(com.iter().any(|j| j.pontos >= 10));
    }

    #[test]
    fn caminho_com_acento_e_espaco() {
        let ex = |v: &str, url: &str| Execucao {
            argumentos: serde_json::json!({"cidade": v})
                .as_object()
                .unwrap()
                .clone(),
            requisicao: Requisicao {
                metodo: "GET".into(),
                url: url.into(),
                cabecalhos: vec![],
                corpo: None,
            },
        };
        let op = aprender(
            "c",
            &ex("Vitória", "https://x.com/c/Vit%C3%B3ria"),
            &ex("Serra", "https://x.com/c/Serra"),
        )
        .unwrap();
        let novo = serde_json::json!({"cidade": "Vila Velha/ES"});
        let r = montar(&op, novo.as_object().unwrap()).unwrap();
        assert_eq!(r.url, "https://x.com/c/Vila%20Velha%2FES");
        assert!(montar(
            &op,
            serde_json::json!({"cidade": ".."}).as_object().unwrap()
        )
        .is_err());
    }
}
