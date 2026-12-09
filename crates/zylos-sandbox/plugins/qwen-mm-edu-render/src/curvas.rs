//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109, lote 9c): `hit_ratio`, `run_driver` e
//! `main` de `check_curves_rendered.py`. A medição (driver Node) e o quadro do vídeo (ffmpeg)
//! chegam prontos na entrada; aqui fica só a lógica Python em volta deles, com as mesmas
//! exceções do CPython para medições de tipo errado.
use crate::curvas_amb::{find_fonts_dir, find_lib, find_video, scene_timing};
use crate::dist::*;
use crate::driver::{achar_payload, rodar_driver};
use crate::png::Quadro;
use crate::py::*;
use serde_json::{json, Map, Value};

const FRAME_W: usize = 1920;
const FRAME_H: usize = 1080;
const FRAC2: f64 = 0.85;
const SOLID_MIN_WIDTH: f64 = 3.0;
const COLOR_TOL: f64 = 66.0;
const WIN: i128 = 5;
const HIT_PRESENT: f64 = 0.50;
const HIT_MISSING: f64 = 0.20;

/// Número do Python: inteiro (bool conta como int) ou float.
#[derive(Clone, Copy)]
enum Num {
    I(i128),
    F(f64),
}

impl Num {
    fn de(v: &Value) -> Option<Num> {
        match v {
            Value::Bool(b) => Some(Num::I(*b as i128)),
            Value::Number(n) => Some(match (n.as_i64(), n.as_u64()) {
                (Some(i), _) => Num::I(i as i128),
                (_, Some(u)) => Num::I(u as i128),
                _ => Num::F(n.as_f64().unwrap_or(f64::NAN)),
            }),
            _ => None,
        }
    }
    fn f(self) -> f64 {
        match self {
            Num::I(i) => i as f64,
            Num::F(x) => x,
        }
    }
    fn mais(self, k: i128) -> Num {
        match self {
            Num::I(i) => Num::I(i + k),
            Num::F(x) => Num::F(x + k as f64),
        }
    }
}

/// Iteração Python: list → itens, dict → chaves, str → caracteres; o resto não é iterável.
fn iterar(v: &Value) -> Option<Vec<Value>> {
    match v {
        Value::Array(a) => Some(a.clone()),
        Value::Object(m) => Some(m.keys().map(|k| Value::String(k.clone())).collect()),
        Value::String(s) => Some(s.chars().map(|c| Value::String(c.to_string())).collect()),
        _ => None,
    }
}

fn nao_iteravel(v: &Value) -> PyErr {
    err(
        "TypeError",
        format!("'{}' object is not iterable", nome_tipo(v)),
    )
}

fn para_lista(v: &Value) -> Result<Vec<Value>, PyErr> {
    iterar(v).ok_or_else(|| nao_iteravel(v))
}

/// `a, b, ... = v` com `n` alvos.
fn desempacotar(v: &Value, n: usize) -> Result<Vec<Value>, PyErr> {
    let Some(itens) = iterar(v) else {
        return Err(err(
            "TypeError",
            format!("cannot unpack non-iterable {} object", nome_tipo(v)),
        ));
    };
    if itens.len() < n {
        return Err(err(
            "ValueError",
            format!(
                "not enough values to unpack (expected {n}, got {})",
                itens.len()
            ),
        ));
    }
    if itens.len() > n {
        return Err(err(
            "ValueError",
            format!("too many values to unpack (expected {n})"),
        ));
    }
    Ok(itens)
}

/// `x + k` (k int) com x de qualquer tipo JSON.
fn somar(x: &Value, k: i128) -> Result<Num, PyErr> {
    match (Num::de(x), x) {
        (Some(n), _) => Ok(n.mais(k)),
        (None, Value::String(_)) => Err(err(
            "TypeError",
            "can only concatenate str (not \"int\") to str",
        )),
        (None, Value::Array(_)) => Err(err(
            "TypeError",
            "can only concatenate list (not \"int\") to list",
        )),
        (None, _) => Err(err(
            "TypeError",
            format!(
                "unsupported operand type(s) for +: '{}' and 'int'",
                nome_tipo(x)
            ),
        )),
    }
}

/// `buf[i] - c` com c de qualquer tipo JSON.
fn subtrair(byte: u8, c: &Value) -> Result<f64, PyErr> {
    match Num::de(c) {
        Some(n) => Ok(byte as f64 - n.f()),
        None => Err(err(
            "TypeError",
            format!(
                "unsupported operand type(s) for -: 'int' and '{}'",
                nome_tipo(c)
            ),
        )),
    }
}

/// `int(round(width))` para um width numérico (o filtro `>= SOLID_MIN_WIDTH` já garantiu o tipo).
fn int_round(w: &Value) -> Result<i128, PyErr> {
    match Num::de(w) {
        Some(Num::I(i)) => Ok(i),
        Some(Num::F(x)) => round_par(x),
        None => Err(err(
            "TypeError",
            format!("type {} doesn't define __round__ method", nome_tipo(w)),
        )),
    }
}

/// `hit_ratio(frame, color, pts, width)` com frame = (1920, 1080, buf rgb24).
fn hit_ratio(buf: &[u8], color: &Value, pts: &Value, width: &Value) -> Result<f64, PyErr> {
    let (w, h) = (FRAME_W as i128, FRAME_H as i128);
    let cor = desempacotar(color, 3)?;
    let rad = WIN.max(int_round(width)? + 2);
    let tol2 = COLOR_TOL * COLOR_TOL;
    let pontos = para_lista(pts)?;
    let mut hits = 0usize;
    for p in &pontos {
        let xy = desempacotar(p, 2)?;
        let (px, py) = (&xy[0], &xy[1]);
        let mut found = false;
        for dy in -rad..=rad {
            let yy = somar(py, dy)?;
            let fora = match yy {
                Num::I(y) => y < 0 || y >= h,
                Num::F(y) => y < 0.0 || y >= h as f64,
            };
            if fora {
                continue;
            }
            for dx in -rad..=rad {
                let xx = somar(px, dx)?;
                let fora = match xx {
                    Num::I(x) => x < 0 || x >= w,
                    Num::F(x) => x < 0.0 || x >= w as f64,
                };
                if fora {
                    continue;
                }
                let i = match (yy, xx) {
                    (Num::I(y), Num::I(x)) => ((y * w + x) * 3) as usize,
                    _ => {
                        return Err(err(
                            "TypeError",
                            "byte indices must be integers or slices, not float",
                        ))
                    }
                };
                let dr = subtrair(buf[i], &cor[0])?;
                let dg = subtrair(buf[i + 1], &cor[1])?;
                let db = subtrair(buf[i + 2], &cor[2])?;
                if dr * dr + dg * dg + db * db <= tol2 {
                    found = true;
                    break;
                }
            }
            if found {
                break;
            }
        }
        if found {
            hits += 1;
        }
    }
    Ok(hits as f64 / pontos.len().max(1) as f64)
}

/// `x.get(chave)` do Python: só dict tem `.get`.
fn obter<'a>(x: &'a Value, chave: &str) -> Result<Option<&'a Value>, PyErr> {
    match x {
        Value::Object(m) => Ok(m.get(chave)),
        _ => Err(err(
            "AttributeError",
            format!("'{}' object has no attribute 'get'", nome_tipo(x)),
        )),
    }
}

/// `x[chave]` de um dict: KeyError com o repr da chave.
fn item<'a>(x: &'a Value, chave: &str) -> Result<&'a Value, PyErr> {
    obter(x, chave)?.ok_or_else(|| err("KeyError", repr_str(chave)))
}

fn verdade(v: Option<&Value>) -> bool {
    v.is_some_and(verdadeiro)
}

/// `str(s.get('id', ''))`.
fn id_de(s: &Value) -> Result<String, PyErr> {
    Ok(obter(s, "id")?.map(str_valor).unwrap_or_default())
}

/// `tuple(v)` impresso com repr.
fn tupla(v: &Value) -> Result<String, PyErr> {
    let itens = para_lista(v)?;
    let partes: Vec<String> = itens.iter().map(repr_valor).collect();
    Ok(if partes.len() == 1 {
        format!("({},)", partes[0])
    } else {
        format!("({})", partes.join(", "))
    })
}

/// `f"{v:.0f}"`.
fn fmt_0f(v: &Value) -> Result<String, PyErr> {
    match (Num::de(v), v) {
        (Some(n), _) => Ok(fmt_f(n.f(), 0)),
        (None, Value::String(_)) => Err(err(
            "ValueError",
            "Unknown format code 'f' for object of type 'str'",
        )),
        (None, _) => Err(err(
            "TypeError",
            format!(
                "unsupported format string passed to {}.__format__",
                nome_tipo(v)
            ),
        )),
    }
}

/// `s.get("width", 0) >= SOLID_MIN_WIDTH`.
fn largo(s: &Value) -> Result<bool, PyErr> {
    let w = obter(s, "width")?.cloned().unwrap_or(json!(0));
    match Num::de(&w) {
        Some(n) => Ok(n.f() >= SOLID_MIN_WIDTH),
        None => Err(err(
            "TypeError",
            format!(
                "'>=' not supported between instances of '{}' and 'float'",
                nome_tipo(&w)
            ),
        )),
    }
}

/// `timing.get(r["file"])`.
fn tempo_de(timing: &[(String, (f64, f64))], f: &Value) -> Result<Option<(f64, f64)>, PyErr> {
    match f {
        Value::String(nome) => Ok(timing.iter().find(|(k, _)| k == nome).map(|(_, t)| *t)),
        Value::Array(_) | Value::Object(_) => Err(err(
            "TypeError",
            format!("unhashable type: '{}'", nome_tipo(f)),
        )),
        _ => Ok(None),
    }
}

/// `extract_frame(video, t)` do adaptador: o quadro dado para `f"{t:.3f}"`.
fn quadro<'a>(quadros: &'a [(String, Option<Quadro>)], ts: f64) -> Option<&'a [u8]> {
    let chave = fmt_f(ts, 3);
    let (_, q) = quadros.iter().rev().find(|(k, _)| *k == chave)?;
    let (_, _, dados) = q.as_ref()?;
    let n = FRAME_W * FRAME_H * 3;
    (dados.len() >= n).then(|| &dados[..n])
}

/// O laço do ramo de vídeo de `main`: (video_fails, scenes_checked, note_lines).
fn falhas_video(
    results: &[Value],
    timing: &[(String, (f64, f64))],
    quadros: &[(String, Option<Quadro>)],
    pedidos: &mut Vec<(String, f64)>,
) -> Result<(Vec<String>, usize, Vec<String>), PyErr> {
    let (mut fails, mut checked, mut notas) = (Vec::new(), 0usize, Vec::new());
    for r in results {
        let strokes = para_lista(obter(r, "strokes")?.unwrap_or(&json!([])))?;
        let mut estaticos = Vec::new();
        for s in &strokes {
            if !verdade(obter(s, "degenerate")?)
                && !verdade(obter(s, "dynamic")?)
                && !verdade(obter(s, "dashedDecorative")?)
                && largo(s)?
                && verdade(obter(s, "pts")?)
            {
                estaticos.push(s);
            }
        }
        if estaticos.is_empty() {
            continue;
        }
        let arquivo = item(r, "file")?;
        let Some((start, dur)) = tempo_de(timing, arquivo)? else {
            continue;
        };
        let nome = str_valor(arquivo);
        let ts = start + dur * FRAC2;
        pedidos.push((fmt_f(ts, 3), ts));
        let Some(buf) = quadro(quadros, ts) else {
            notas.push(format!("skipped {nome} — 抽帧失败 (t≈{}s)。", fmt_f(ts, 2)));
            continue;
        };
        checked += 1;
        let (mut presentes, mut faltando) = (0usize, Vec::new());
        for s in estaticos {
            let ratio = hit_ratio(buf, item(s, "color")?, item(s, "pts")?, item(s, "width")?)?;
            if ratio >= HIT_PRESENT {
                presentes += 1;
            } else if ratio < HIT_MISSING {
                faltando.push((s, ratio));
            }
        }
        if !faltando.is_empty() && presentes > 0 {
            for (s, ratio) in &faltando {
                let tag = item(s, "tag")?;
                let kind = if tag == "path" { "曲线" } else { "线" };
                let tag = str_valor(item(s, "tag")?);
                let id = id_de(s)?;
                let cor = tupla(item(s, "color")?)?;
                fails.push(format!(
                    "{nome} (t≈{}s): 应绘制的{kind} <{tag}> '{id}' (stroke rgb{cor}) 在成片里缺失 \
                     (命中率 {}%，同场景其它静态线已画出) — 渲染器很可能没加载 GSAP，JS 生成的路径 d 未被绘制。",
                    fmt_f(ts, 2),
                    fmt_f(ratio * 100.0, 0)
                ));
            }
        } else if !faltando.is_empty() {
            notas.push(format!(
                "skipped {nome} — {} 条线未命中且无可对齐锚点；可能整幅图缺失(见空白帧检测)或坐标未对齐。",
                faltando.len()
            ));
        }
    }
    Ok((fails, checked, notas))
}

/// `run_driver(...)`: (payload, erro).
fn run_driver(d: &Map<String, Value>) -> (Option<Value>, String) {
    let (stdout, stderr) = match rodar_driver(d) {
        Ok(r) => r,
        Err(e) => return (None, format!("could not run node driver: {}", e.mensagem)),
    };
    let stdout = stdout.as_str().unwrap_or_default();
    match achar_payload(stdout) {
        Some(p) => (Some(p), String::new()),
        None => {
            let n = stderr.chars().count();
            let fim: String = stderr.chars().skip(n.saturating_sub(300)).collect();
            (None, format!("no measurement output. stderr: {fim}"))
        }
    }
}

pub fn check_curves_rendered(
    d: &Map<String, Value>,
    quadros: &[(String, Option<Quadro>)],
) -> Result<Value, PyErr> {
    rodar_check(d, quadros, &mut Vec::new())
}

/// Plano para o host (não existe no original): o `timing` que o driver recebe e os instantes
/// em que o check vai pedir um quadro do vídeo para a medição dada (`extract_frame(video, t)`),
/// com a chave `f"{t:.3f}"` usada em `quadros`. Erros do check só encurtam a lista.
pub fn curves_plano(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let timing: Map<String, Value> = scene_timing(&dist)
        .unwrap_or_default()
        .into_iter()
        .map(|(k, (s, dur))| (k, json!([s, dur])))
        .collect();
    let mut pedidos = Vec::new();
    let _ = rodar_check(d, &[], &mut pedidos);
    let quadros: Vec<Value> = pedidos
        .into_iter()
        .map(|(chave, t)| json!({"chave": chave, "t": t}))
        .collect();
    Ok(json!({"timing": timing, "quadros": quadros}))
}

fn rodar_check(
    d: &Map<String, Value>,
    quadros: &[(String, Option<Quadro>)],
    pedidos: &mut Vec<(String, f64)>,
) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let mut saida = String::new();
    let fim = |saida: String, codigo: i32| Ok(json!({"saida": saida, "codigo": codigo}));

    if !dist.e_pasta("compositions") || dist.glob("compositions/*.html").is_empty() {
        saida.push_str(&format!(
            "OK: no compositions/*.html under {} — nothing to curve-check.\n",
            mostrar("")
        ));
        return fim(saida, 0);
    }
    if !d.get("chrome").map(verdadeiro).unwrap_or(true) {
        saida.push_str(
            "NOTE: check_curves_rendered skipped — Chrome not found (set it in \
             ~/.qwen-mm-plugins/config / set PUPPETEER_EXECUTABLE_PATH). Curves NOT measured.\n",
        );
        return fim(saida, 0);
    }
    if find_lib(&dist, "gsap/gsap.min.js").is_none() {
        saida.push_str(
            "NOTE: check_curves_rendered skipped — no gsap.min.js found for the reference render.\n",
        );
        return fim(saida, 0);
    }
    let _katex = find_lib(&dist, "katex/katex.min.js");
    let _fonts = find_fonts_dir(&dist);
    let timing = scene_timing(&dist)?;

    let (payload, erro) = run_driver(d);
    let Some(payload) = payload else {
        saida.push_str(&format!("NOTE: check_curves_rendered skipped — {erro}\n"));
        return fim(saida, 0);
    };
    if let Some(skip) = obter(&payload, "__skip__")?.filter(|v| verdadeiro(v)) {
        saida.push_str(&format!(
            "NOTE: check_curves_rendered skipped — {}\n",
            str_valor(skip)
        ));
        return fim(saida, 0);
    }
    let results = obter(&payload, "results")?.cloned().unwrap_or(json!([]));

    // composition-level: content curves with no geometry (d never generated)
    let mut comp_fails = Vec::new();
    let lista = para_lista(&results)?;
    for r in &lista {
        let strokes = para_lista(obter(r, "strokes")?.unwrap_or(&json!([])))?;
        for s in &strokes {
            if verdade(obter(s, "degenerate")?) {
                let arquivo = str_valor(item(r, "file")?);
                let tag = str_valor(item(s, "tag")?);
                let id = id_de(s)?;
                let cor = tupla(item(s, "color")?)?;
                let largura = fmt_0f(item(s, "width")?)?;
                comp_fails.push(format!(
                    "compositions/{arquivo}: <{tag}> '{id}' (stroke rgb{cor}, width {largura}) \
                     的几何为空 (getTotalLength≈0 / d='M0 0') — 曲线/线的路径数据从未由 JS 生成。"
                ));
            }
        }
    }

    // video-level: expected STATIC strokes missing from the rendered frame
    let mut video_fails = Vec::new();
    let mut scenes_checked = 0usize;
    let mut note_lines = Vec::new();
    if find_video(&dist).is_none() {
        note_lines.push("skipped video check — no rendered video (output.mp4) found.".to_string());
    } else if !d.get("ffmpeg").map(verdadeiro).unwrap_or(true) {
        note_lines.push("skipped video check — ffmpeg not found，无法抽取成片帧核验。".to_string());
    } else if timing.is_empty() {
        note_lines.push(
            "skipped video check — could not read scene timing from index.html / render_plan.json。"
                .to_string(),
        );
    } else {
        let (f, c, n) = falhas_video(&lista, &timing, quadros, pedidos)?;
        video_fails = f;
        scenes_checked = c;
        note_lines.extend(n);
    }

    let all_fails: Vec<String> = comp_fails.iter().chain(&video_fails).cloned().collect();
    if !all_fails.is_empty() {
        saida.push_str("FAIL: 检测到应绘制的线/曲线没有画出来:\n");
        for f in &all_fails {
            saida.push_str(&format!("  - {f}\n"));
        }
        saida.push_str("\nFIX:\n");
        saida.push_str(
            "  • 成片缺失(锚点线在、独独曲线不见): 检查渲染器是否在把 composition 塞进渲染页时删除了 \
             <script src=\"./gsap/gsap.min.js\"> 却没用绝对路径重新注入 \
             (<script src=\"file://<DIST>/gsap/gsap.min.js\"></script>)。否则 gsap 未定义、\
             gsap.timeline() 抛错，生成曲线 d 的 setup() 不执行 → 路径停在 d=\"M0 0\"。\
             首选直接用 `npx hyperframes render`，不要自造渲染器。\n",
        );
        saida.push_str(
            "  • composition 级几何为空: 生成 d 的内联 JS 必须先于/独立于 gsap.timeline() 执行，\
             确保 getTotalLength()>0。\n",
        );
        saida.push_str("  • 改完重新渲染并重跑本闸门，直到通过。\n");
        return fim(saida, 1);
    }

    let msg = if scenes_checked == 0 && comp_fails.is_empty() {
        "OK: 未发现需要核验的静态内容线/曲线。".to_string()
    } else {
        format!("OK: 成片核验通过 — {scenes_checked} 个含静态线/曲线的场景，应绘制的线均已画出。")
    };
    saida.push_str(&msg);
    saida.push('\n');
    for n in &note_lines {
        saida.push_str(&format!("  NOTE: {n}\n"));
    }
    fim(saida, 0)
}
