//! F39.109 lote 9: a medição em Rust (CDP) contra a gravação feita com o driver Node/puppeteer
//! original no Chrome real. Sem Chrome na máquina, o teste avisa e passa.
//! Mede as cenas de `qwen_mm_edu_render/entradas.json` cujo `medicao` veio do Chrome e compara
//! arquivo a arquivo (ordem ignorada: o readdirSync do Node não ordena). Texto de "measure error"
//! não se compara (puppeteer e CDP escrevem mensagens diferentes), só o tipo do resultado.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::Value;
use zylos_ferramentas::edu_render::{medir, Check};

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../zylos-assimilator/tests/fixtures/qwen_mm_edu_render/entradas.json")
}

/// Resultados por arquivo, sem o texto das mensagens de erro de medição.
fn por_arquivo(medicao: &str) -> Option<BTreeMap<String, Value>> {
    let v: Value = serde_json::from_str(medicao.trim()).ok()?;
    let lista = v.get("results")?.as_array()?;
    let mut m = BTreeMap::new();
    for r in lista {
        let mut r = r.clone();
        let f = r.get("file")?.as_str()?.to_string();
        for k in ["skip", "skipped"] {
            if let Some(Value::String(s)) = r.get(k) {
                if s.starts_with("measure error") {
                    r[k] = Value::String("measure error".into());
                }
            }
        }
        m.insert(f, r);
    }
    Some(m)
}

/// As entradas sintéticas da gravação (payloads de borda inventados, sem Chrome por trás) usam
/// cenas de mentira chamadas a.html, b.html, c.html; as cenas reais têm nome descritivo.
fn cena_real(nomes: &[String]) -> bool {
    nomes
        .iter()
        .all(|n| n.trim_end_matches(".html").chars().count() > 1)
}

/// Tolerância em pixels entre máquinas: a gravação foi feita num Chrome com outras fontes do
/// sistema (o `sans-serif` das cenas muda de máquina para máquina), e o texto acima do SVG empurra
/// o desenho alguns pixels. Coordenadas e medidas podem diferir até isso; o resto é exato.
/// Números pequenos (contagens, linhas, percentuais baixos) continuam exatos: só valores a
/// partir de `MIN_PX` dos dois lados são tratados como posição na tela.
const TOL_PX: f64 = 6.0;
const MIN_PX: f64 = 20.0;

fn px_perto(x: f64, y: f64) -> bool {
    x == y || (x.abs().min(y.abs()) >= MIN_PX && (x - y).abs() <= TOL_PX)
}

fn perto(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap_or(0.0), y.as_f64().unwrap_or(0.0));
            px_perto(x, y) || (x - y).abs() <= 1e-6 * (1.0 + x.abs().max(y.abs()))
        }
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(a, b)| perto(a, b))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| perto(v, w)))
        }
        _ => a == b,
    }
}

/// Separa o texto em trechos de número e de não número.
fn pedacos(s: &str) -> Vec<(bool, &str)> {
    let mut out = Vec::new();
    let mut ini = 0;
    let mut num: Option<bool> = None;
    for (i, c) in s.char_indices() {
        let e = c.is_ascii_digit()
            || (c == '.'
                && num == Some(true)
                && s[i + 1..].starts_with(|d: char| d.is_ascii_digit()));
        if num.is_some_and(|n| n != e) {
            out.push((num.unwrap_or(false), &s[ini..i]));
            ini = i;
        }
        num = Some(e);
    }
    if ini < s.len() {
        out.push((num.unwrap_or(false), &s[ini..]));
    }
    out
}

/// Textos iguais, exceto números (coordenadas, medidas) que podem diferir até `TOL_PX`.
fn texto_perto(a: &str, b: &str) -> bool {
    let (pa, pb) = (pedacos(a), pedacos(b));
    pa.len() == pb.len()
        && pa.iter().zip(&pb).all(|((na, ta), (nb, tb))| {
            na == nb
                && if *na {
                    match (ta.parse::<f64>(), tb.parse::<f64>()) {
                        (Ok(x), Ok(y)) => px_perto(x, y),
                        _ => ta == tb,
                    }
                } else {
                    ta == tb
                }
        })
}

#[test]
fn texto_perto_tolera_pixels() {
    assert!(texto_perto(
        "ponta solta em (120, 156)",
        "ponta solta em (120, 159)"
    ));
    assert!(!texto_perto(
        "ponta solta em (120, 156)",
        "ponta solta em (120, 170)"
    ));
    assert!(!texto_perto("FAIL: a", "OK: a"));
    assert!(!texto_perto("linha 12", "linha 18"));
    assert!(!texto_perto("x 12.5", "x 12."));
}

#[tokio::test(flavor = "multi_thread")]
async fn medicao_cdp_igual_ao_driver_node() {
    let Some(exe) = zylos_browser::cdp::achar_executavel() else {
        eprintln!("sem Chrome: teste pulado");
        return;
    };
    let entradas: Vec<Value> =
        serde_json::from_str(&std::fs::read_to_string(fixture()).expect("fixture")).expect("json");
    let mut comparadas = 0;
    let mut falhas = Vec::new();
    for (i, e) in entradas.iter().enumerate() {
        if e["chrome"] != Value::Bool(true) {
            continue;
        }
        let Some(med) = e["medicao"].as_str() else {
            continue;
        };
        let Some(esperado) = por_arquivo(med) else {
            continue;
        };
        let Some(check) = e["funcao"].as_str().and_then(Check::de_funcao) else {
            continue;
        };
        let Some(arquivos) = e["arquivos"].as_object() else {
            continue;
        };
        // Só cenas gravadas de verdade: os arquivos medidos são os .html de compositions/.
        let htmls: Vec<String> = arquivos
            .keys()
            .filter_map(|k| k.strip_prefix("compositions/"))
            .filter(|k| k.ends_with(".html") && !k.contains('/'))
            .map(str::to_string)
            .collect();
        if htmls.is_empty()
            || !cena_real(&htmls)
            || esperado.keys().cloned().collect::<Vec<_>>() != {
                let mut h = htmls.clone();
                h.sort();
                h
            }
        {
            continue;
        }
        let tmp = tempfile::tempdir().expect("tmp");
        let comp = tmp.path().join("compositions");
        for (rel, txt) in arquivos {
            let Some(nome) = rel.strip_prefix("compositions/") else {
                continue;
            };
            if nome.contains('/') {
                continue;
            }
            std::fs::create_dir_all(&comp).unwrap();
            std::fs::write(comp.join(nome), txt.as_str().unwrap_or_default()).unwrap();
        }
        let saida = medir(check, &comp, &exe).await;
        let obtido = por_arquivo(&saida).unwrap_or_default();
        comparadas += 1;
        for (f, esp) in &esperado {
            match obtido.get(f) {
                Some(obt) if perto(esp, obt) => {}
                outro => falhas.push(format!("entrada {i} {f}: esperado {esp} obtido {outro:?}")),
            }
        }
    }
    assert!(
        comparadas >= 40,
        "poucas cenas gravadas comparadas: {comparadas}"
    );
    assert!(
        falhas.is_empty(),
        "{} diferenças:\n{}",
        falhas.len(),
        falhas.join("\n")
    );
}

/// A ferramenta inteira (`multimodal.edu_verificar_render`: medição CDP + plugin) dá o mesmo
/// veredito que o script Python original gravado com o Chrome real.
#[tokio::test(flavor = "multi_thread")]
async fn ferramenta_igual_ao_original() {
    use zylos_ferramentas::{plugins_wasm, Contexto, Registro};
    if zylos_browser::cdp::achar_executavel().is_none() {
        eprintln!("sem Chrome: teste pulado");
        return;
    }
    let caminho = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../zylos-assimilator/tests/fixtures/qwen_mm_edu_render/gravacao/recording.json");
    let gravacao: Value =
        serde_json::from_str(&std::fs::read_to_string(caminho).expect("gravação")).expect("json");
    let mut reg = Registro::novo();
    for f in plugins_wasm::ferramentas() {
        reg.registrar_arc(f).expect("registrar");
    }
    let mut rodados = 0;
    let mut falhas = Vec::new();
    for (i, caso) in gravacao["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .enumerate()
    {
        let e = &caso["entrada"];
        if e["chrome"] != Value::Bool(true) {
            continue;
        }
        let (Some(med), Some(arquivos)) = (e["medicao"].as_str(), e["arquivos"].as_object()) else {
            continue;
        };
        let Some(esperado) = por_arquivo(med) else {
            continue;
        };
        let mut htmls: Vec<String> = arquivos
            .keys()
            .filter_map(|k| k.strip_prefix("compositions/"))
            .filter(|k| k.ends_with(".html") && !k.contains('/'))
            .map(str::to_string)
            .collect();
        htmls.sort();
        if htmls.is_empty()
            || !cena_real(&htmls)
            || esperado.keys().cloned().collect::<Vec<_>>() != htmls
        {
            continue;
        }
        if arquivos
            .keys()
            .any(|k| k.contains("..") || k.starts_with('/'))
        {
            continue;
        }
        let raiz = tempfile::tempdir().expect("tmp");
        for (rel, txt) in arquivos {
            let destino = raiz.path().join("exec/proj").join(rel);
            std::fs::create_dir_all(destino.parent().unwrap()).unwrap();
            std::fs::write(&destino, txt.as_str().unwrap_or_default()).unwrap();
        }
        let ctx = Contexto {
            pasta_trabalho: Some(raiz.path().join("exec")),
            ..Default::default()
        };
        let args = serde_json::json!({"funcao": e["funcao"], "pasta": "proj"});
        let saida = reg
            .chamar("multimodal.edu_verificar_render", args, &ctx)
            .await
            .expect("chamada falhou");
        rodados += 1;
        let esp = &caso["resultado"]["valor"]["resultado"];
        let igual = saida.dados.as_ref().is_some_and(|obt| {
            obt["codigo"] == esp["codigo"]
                && match (obt["saida"].as_str(), esp["saida"].as_str()) {
                    (Some(a), Some(b)) => texto_perto(a, b),
                    _ => obt["saida"] == esp["saida"],
                }
        });
        if !igual {
            falhas.push(format!(
                "caso {i}: esperado {esp}\nobtido {:?}",
                saida.dados
            ));
        }
    }
    assert!(rodados >= 30, "poucos casos rodados: {rodados}");
    assert!(
        falhas.is_empty(),
        "{} diferenças:\n{}",
        falhas.len(),
        falhas.join("\n")
    );
}
