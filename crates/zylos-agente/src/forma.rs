//! F44.4 — Resumo de forma para JSON e log grandes: em vez de só cabeça e cauda, a visão
//! compacta do CCR ganha contagens por molde (ou por chave), as linhas (objetos) raras e os
//! extremos. Só entra quando a saída tem forma repetitiva; o original continua no depósito.

use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

use regex::Regex;
use serde_json::{Map, Value};

/// O resumo nunca passa disto.
pub const MAX_BYTES: usize = 2048;
const MIN_LINHAS: usize = 200;
const MIN_OBJETOS: usize = 20;
const MOLDES_MOSTRADOS: usize = 5;
const MAX_RARAS: usize = 8;
const MAX_OBJETOS_RAROS: usize = 5;
const MAX_EXTREMOS: usize = 3;
/// Molde ou valor que aparece até este número de vezes é raro.
const RARO: usize = 2;

/// Contagens + raros + extremos, ou `None` se a saída não tem forma repetitiva.
pub fn resumo(texto: &str) -> Option<String> {
    let t = texto.trim_start();
    if t.starts_with('[') {
        if let Ok(Value::Array(v)) = serde_json::from_str::<Value>(t) {
            return de_json(&v).map(|l| juntar(&l));
        }
    }
    de_log(texto).map(|l| juntar(&l))
}

fn campos() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#""[^"]*"|\d+"#).expect("regex fixa"))
}

/// Dígitos viram `#`, textos entre aspas viram `"…"`, espaços colapsados, até 160 caracteres.
fn molde(linha: &str) -> String {
    let m = campos().replace_all(linha, |c: &regex::Captures| {
        if c[0].starts_with('"') {
            "\"…\""
        } else {
            "#"
        }
    });
    cortar(&m.split_whitespace().collect::<Vec<_>>().join(" "), 160)
}

/// Os números fora de aspas, na ordem em que aparecem.
fn numeros(linha: &str) -> Vec<u64> {
    campos()
        .find_iter(linha)
        .filter(|m| !m.as_str().starts_with('"'))
        .filter_map(|m| m.as_str().parse().ok())
        .collect()
}

fn cortar(s: &str, max: usize) -> String {
    match s.char_indices().nth(max) {
        Some((i, _)) => format!("{}…", &s[..i]),
        None => s.to_string(),
    }
}

/// Junta por linhas inteiras até `MAX_BYTES`; se cortou, termina com "…".
fn juntar(linhas: &[String]) -> String {
    let mut t = String::new();
    for (i, l) in linhas.iter().enumerate() {
        let sep = usize::from(!t.is_empty());
        let resto = if i + 1 < linhas.len() {
            "\n…".len()
        } else {
            0
        };
        if t.len() + sep + l.len() + resto > MAX_BYTES {
            t.push_str(if t.is_empty() { "…" } else { "\n…" });
            return t;
        }
        if sep == 1 {
            t.push('\n');
        }
        t.push_str(l);
    }
    t
}

/// Conta por chave, lembrando a primeira aparição para desempatar.
fn contar<'a>(itens: impl Iterator<Item = &'a str>) -> HashMap<&'a str, (usize, usize)> {
    let mut c: HashMap<&str, (usize, usize)> = HashMap::new();
    for (i, k) in itens.enumerate() {
        c.entry(k).or_insert((0, i)).0 += 1;
    }
    c
}

fn de_log(texto: &str) -> Option<Vec<String>> {
    let linhas: Vec<&str> = texto.lines().collect();
    if linhas.len() < MIN_LINHAS {
        return None;
    }
    let moldes: Vec<String> = linhas.iter().map(|l| molde(l)).collect();
    let contagem = contar(moldes.iter().map(String::as_str));
    let mut ordem: Vec<(&str, usize, usize)> =
        contagem.iter().map(|(m, (n, p))| (*m, *n, *p)).collect();
    ordem.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));
    let cobertos: usize = ordem.iter().take(MOLDES_MOSTRADOS).map(|x| x.1).sum();
    if cobertos * 100 < linhas.len() * 80 {
        return None;
    }
    let mut out = vec![format!(
        "Forma da saída: {} linhas, {} moldes.",
        linhas.len(),
        ordem.len()
    )];
    for (m, n, _) in ordem.iter().take(MOLDES_MOSTRADOS) {
        out.push(format!("  {n}× {m}"));
    }
    let raras: Vec<usize> = (0..linhas.len())
        .filter(|&i| contagem[moldes[i].as_str()].0 <= RARO)
        .collect();
    if !raras.is_empty() {
        out.push(format!("Linhas raras ({}):", raras.len()));
        for &i in raras.iter().take(MAX_RARAS) {
            out.push(format!("linha {}: {}", i + 1, cortar(linhas[i], 200)));
        }
    }
    // Extremos dos últimos campos numéricos que variam no molde mais comum (os primeiros
    // costumam ser a data e a hora).
    let comum = ordem[0].0;
    let mut extremos: Vec<((u64, usize), (u64, usize))> = Vec::new();
    for (i, l) in linhas
        .iter()
        .enumerate()
        .filter(|(i, _)| moldes[*i] == comum)
    {
        for (k, v) in numeros(l).into_iter().enumerate() {
            if k == extremos.len() {
                extremos.push(((v, i), (v, i)));
            }
            let e = &mut extremos[k];
            if v < e.0 .0 {
                e.0 = (v, i);
            }
            if v > e.1 .0 {
                e.1 = (v, i);
            }
        }
    }
    let variam: Vec<usize> = (0..extremos.len())
        .filter(|&k| extremos[k].0 .0 != extremos[k].1 .0)
        .collect();
    let extremos: Vec<String> = variam[variam.len().saturating_sub(MAX_EXTREMOS)..]
        .iter()
        .map(|&k| (k, extremos[k]))
        .map(|(k, ((a, la), (b, lb)))| {
            format!(
                "  campo {}: menor {a} (linha {}), maior {b} (linha {})",
                k + 1,
                la + 1,
                lb + 1
            )
        })
        .collect();
    if !extremos.is_empty() {
        out.push("Extremos (molde mais comum):".into());
        out.extend(extremos);
    }
    Some(out)
}

/// Valor categórico (texto, booleano, nulo) como texto; `None` para os outros.
fn categoria(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Bool(b) => Some(b.to_string()),
        Value::Null => Some("null".into()),
        _ => None,
    }
}

fn de_json(itens: &[Value]) -> Option<Vec<String>> {
    let vazio = Map::new();
    let objetos: Vec<&Map<String, Value>> = itens
        .iter()
        .map(|v| v.as_object().unwrap_or(&vazio))
        .collect();
    if objetos.len() < MIN_OBJETOS {
        return None;
    }
    let formas: Vec<String> = objetos
        .iter()
        .map(|o| o.keys().cloned().collect::<Vec<_>>().join(","))
        .collect();
    let por_forma = contar(formas.iter().map(String::as_str));
    let maior = por_forma.values().map(|x| x.0).max().unwrap_or(0);
    if maior * 100 < objetos.len() * 80 {
        return None;
    }
    let mut out = vec![format!("Forma da saída: {} objetos.", objetos.len())];
    let mut chaves: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
    for o in &objetos {
        for (k, v) in o.iter() {
            chaves.entry(k.as_str()).or_default().push(v);
        }
    }
    // Contagem por valor categórico, para achar os raros.
    let mut valores: HashMap<(&str, String), usize> = HashMap::new();
    for (k, vs) in &chaves {
        out.push(format!("  {k}: presente em {}", vs.len()));
        let nums: Vec<f64> = vs.iter().filter_map(|v| v.as_f64()).collect();
        if nums.len() == vs.len() {
            let menor = nums.iter().copied().fold(f64::INFINITY, f64::min);
            let maior = nums.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            out.push(format!("    números de {menor} a {maior}"));
            continue;
        }
        let mut c: BTreeMap<String, usize> = BTreeMap::new();
        for v in vs {
            if let Some(s) = categoria(v) {
                *c.entry(s.clone()).or_default() += 1;
                *valores.entry((k, s)).or_default() += 1;
            }
        }
        if !c.is_empty() && c.len() <= 8 {
            let partes: Vec<String> = c.iter().map(|(v, n)| format!("{v}: {n}")).collect();
            out.push(format!("    {}", cortar(&partes.join(", "), 200)));
        }
    }
    let raros: Vec<usize> = (0..objetos.len())
        .filter(|&i| {
            por_forma[formas[i].as_str()].0 <= RARO
                || objetos[i]
                    .iter()
                    .any(|(k, v)| categoria(v).is_some_and(|s| valores[&(k.as_str(), s)] <= RARO))
        })
        .collect();
    if !raros.is_empty() {
        out.push(format!("Objetos raros ({}):", raros.len()));
        for &i in raros.iter().take(MAX_OBJETOS_RAROS) {
            out.push(format!("  [{i}] {}", cortar(&itens[i].to_string(), 200)));
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn log_de_5000_linhas_com_3_erros_diferentes_cabe_em_2kb() {
        let mut t = String::new();
        for i in 1..=5000 {
            match i {
                123 => t.push_str("ERROR banco recusou a conexão: senha expirada\n"),
                2345 => t.push_str("panic at 'índice fora do limite', src/fila.rs:88\n"),
                4999 => t.push_str("FATAL disco cheio em /var/dados\n"),
                _ => t.push_str(&format!(
                    "2026-12-12T09:{:02}:{:02}Z INFO item {i} ok em {} ms\n",
                    i / 60 % 60,
                    i % 60,
                    10 + i % 41
                )),
            }
        }
        let r = resumo(&t).expect("log repetitivo");
        assert!(r.len() <= MAX_BYTES, "{} bytes", r.len());
        for n in ["linha 123:", "linha 2345:", "linha 4999:"] {
            assert!(r.contains(n), "faltou {n}:\n{r}");
        }
        assert!(r.starts_with("Forma da saída: 5000 linhas,"), "{r}");
        assert!(r.contains("menor 10"), "extremos do tempo:\n{r}");
    }

    #[test]
    fn objeto_diferente_aparece_entre_os_raros() {
        let mut v: Vec<Value> = (0..100)
            .map(|i| json!({"id": i, "estado": "ok", "ativo": true}))
            .collect();
        v.push(json!({"id": 999, "estado": "quebrado", "ativo": false, "extra": 1}));
        let r = resumo(&Value::Array(v).to_string()).expect("json repetitivo");
        assert!(r.len() <= MAX_BYTES);
        assert!(r.starts_with("Forma da saída: 101 objetos."), "{r}");
        assert!(r.contains("Objetos raros (1):"), "{r}");
        assert!(r.contains("quebrado"), "{r}");
        assert!(r.contains("números de 0 a 999"), "{r}");
    }

    #[test]
    fn saida_curta_ou_variada_fica_sem_resumo() {
        assert_eq!(resumo("oi"), None);
        let variado: String = (0..300)
            .map(|i| {
                format!(
                    "{}\n",
                    "abcdefghij"
                        .repeat(i % 7 + 1)
                        .replace('a', &"x".repeat(i % 13))
                )
            })
            .collect();
        assert_eq!(resumo(&variado), None);
        let poucos = Value::Array((0..10).map(|i| json!({ "a": i })).collect());
        assert_eq!(resumo(&poucos.to_string()), None);
    }

    #[test]
    fn corte_e_por_linha_inteira_e_mesmo_texto_da_o_mesmo_resumo() {
        let mut t = String::new();
        for i in 0..400 {
            if i % 20 == 0 {
                let marca = char::from(b'a' + (i / 20) as u8).to_string().repeat(3);
                t.push_str(&format!("ação rara {marca} {}\n", "ç".repeat(190)));
            }
            t.push_str(&format!("execução {i} concluída\n"));
        }
        let r = resumo(&t).expect("repetitivo");
        assert!(r.len() <= MAX_BYTES, "{} bytes", r.len());
        assert!(r.ends_with('…'), "deveria ter cortado:\n{r}");
        assert_eq!(resumo(&t), Some(r));
    }
}
