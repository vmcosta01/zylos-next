//! Medição dos checks do edu-agent (QwenLM/Qwen-MM-Plugins, Apache-2.0) que rodam no Chrome:
//! porte para Rust do driver Node/puppeteer dos scripts check_scene_fit, check_render_overlap,
//! check_smooth_curve_render e check_circuit_closed (arquivo modificado, F39.109 lote 9) e de
//! check_curves_rendered, com a extração de quadros do vídeo pelo ffmpeg (lote 9c). O
//! JavaScript que roda dentro da página vem sem mudança em `edu_render/pagina.rs`.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use regex::Regex;

mod pagina;
use serde_json::{json, Value};
use zylos_browser::cdp::{Navegador, OpcoesNavegador};

/// Checks disponíveis (um por script JS embutido).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    SceneFit,
    RenderOverlap,
    SmoothCurveRender,
    CircuitClosed,
}

impl Check {
    /// "check_scene_fit" etc. -> Some(Check)
    pub fn de_funcao(funcao: &str) -> Option<Check> {
        match funcao {
            "check_scene_fit" => Some(Check::SceneFit),
            "check_render_overlap" => Some(Check::RenderOverlap),
            "check_smooth_curve_render" => Some(Check::SmoothCurveRender),
            "check_circuit_closed" => Some(Check::CircuitClosed),
            _ => None,
        }
    }

    fn js(&self) -> &'static str {
        match self {
            Check::SceneFit => pagina::SCENE_FIT,
            Check::RenderOverlap => pagina::RENDER_OVERLAP,
            Check::SmoothCurveRender => pagina::SMOOTH_CURVE_RENDER,
            Check::CircuitClosed => pagina::CIRCUIT_CLOSED,
        }
    }

    /// Prefixo do arquivo temporário de cada driver (os arquivos com ele ficam de fora).
    fn prefixo_tmp(&self) -> &'static str {
        match self {
            Check::SceneFit => "__fitcheck_",
            Check::RenderOverlap => "__ovcheck_",
            Check::SmoothCurveRender => "__smoothchk_",
            Check::CircuitClosed => "__loopchk_",
        }
    }

    fn args(&self) -> &'static [&'static str] {
        match self {
            Check::SceneFit => &["1080", "1920", "8"],
            Check::RenderOverlap => &["0.12", "28", "0.6"],
            Check::SmoothCurveRender => &["14.0", "2", "3.0"],
            Check::CircuitClosed => &["16.0"],
        }
    }
}

/// Porte de unwrapFragment: as 6 trocas em sequência, como os `.replace(/.../gi, '')` do JS
/// (uma troca pode juntar texto que a seguinte remove).
fn unwrap_fragment(html: &str) -> String {
    static RES: OnceLock<Vec<Regex>> = OnceLock::new();
    let res = RES.get_or_init(|| {
        [
            r"(?i)<template[^>]*>",
            r"(?i)</template>",
            r"(?i)<!doctype[^>]*>",
            r"(?i)</?html[^>]*>",
            r"(?i)</?head[^>]*>",
            r"(?i)</?body[^>]*>",
        ]
        .iter()
        .filter_map(|p| Regex::new(p).ok())
        .collect()
    });
    let mut s = html.to_string();
    for re in res {
        s = re.replace_all(&s, "").into_owned();
    }
    s
}

/// URL file:// a partir de um caminho absoluto, escapando bytes fora do conjunto seguro.
fn url_arquivo(caminho: &Path) -> String {
    url_de_caminho(&caminho.as_os_str().to_string_lossy())
}

/// Como o `pathToFileURL` do Node: no Windows, `C:\pasta\a b.html` vira
/// `file:///C:/pasta/a%20b.html` (barras normais, "/" antes da letra do drive, ":" sem escape).
fn url_de_caminho(caminho: &str) -> String {
    let mut c = caminho.replace('\\', "/");
    if let Some(resto) = c.strip_prefix("//?/") {
        c = resto.to_string();
    }
    let b = c.as_bytes();
    if b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        c.insert(0, '/');
    }
    let mut s = String::from("file://");
    for b in c.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'.' | b'_' | b'~' | b'-' | b':' => {
                s.push(*b as char)
            }
            _ => {
                s.push('%');
                s.push_str(&format!("{:02X}", b));
            }
        }
    }
    s
}

/// Lista de arquivos .html validos, em ordem alfabetica (byte a byte).
fn listar_html(dir: &Path, prefixo: &str) -> Result<Vec<String>, String> {
    let mut nomes = Vec::new();
    for entrada in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entrada = entrada.map_err(|e| e.to_string())?;
        let caminho = entrada.path();
        if !caminho.is_file() {
            continue;
        }
        let nome = entrada.file_name().to_string_lossy().into_owned();
        if nome.ends_with(".html") && !nome.starts_with(prefixo) {
            nomes.push(nome);
        }
    }
    nomes.sort();
    Ok(nomes)
}

/// `r = await page.evaluate(...); r.file = f;` (scene_fit, render_overlap): com resultado
/// null/undefined a atribuição lança e o driver registra "measure error".
fn mesclar_campo_file(check: Check, v: Value, f: &str) -> Value {
    match v {
        Value::Object(mut mapa) => {
            mapa.insert("file".to_string(), Value::String(f.to_string()));
            Value::Object(mapa)
        }
        Value::Null => erro_medida(
            check,
            f,
            "Cannot set properties of undefined (setting 'file')",
        ),
        outro => outro,
    }
}

/// `Object.assign({ file: f }, out)` (smooth_curve_render, circuit_closed): "file" primeiro,
/// depois as chaves do resultado (que podem sobrescrever "file").
fn mesclar_assign(v: Value, f: &str) -> Value {
    let mut mapa = serde_json::Map::new();
    mapa.insert("file".to_string(), Value::String(f.to_string()));
    if let Value::Object(fonte) = v {
        for (chave, valor) in fonte {
            mapa.insert(chave, valor);
        }
    }
    Value::Object(mapa)
}

/// `r` do driver quando algo lança no try de um arquivo.
fn erro_medida(check: Check, f: &str, msg: &str) -> Value {
    match check {
        Check::SceneFit | Check::RenderOverlap => {
            json!({ "file": f, "ok": true, "skipped": format!("measure error: {msg}") })
        }
        Check::SmoothCurveRender | Check::CircuitClosed => {
            json!({ "file": f, "skip": format!("measure error: {msg}") })
        }
    }
}

/// Roda o driver sobre `dir` (a pasta compositions/). `exe` = executavel do Chrome.
/// Devolve o stdout que o driver Node imprimiria (sem \n final).
/// Apaga o arquivo temporário da cena ao sair do escopo, também quando a medição é cancelada
/// no meio (o futuro de [`medir`] descartado).
struct Temporario(PathBuf);

impl Drop for Temporario {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn erro_driver(msg: impl std::fmt::Display) -> String {
    json!({ "__skip__": format!("driver error: {msg}") }).to_string()
}

pub async fn medir(check: Check, dir: &Path, exe: &Path) -> String {
    // Como o `path.resolve` do driver: a URL file:// precisa de caminho absoluto.
    let dir = match std::path::absolute(dir) {
        Ok(d) => d,
        Err(e) => return erro_driver(e),
    };
    let arquivos = match listar_html(&dir, check.prefixo_tmp()) {
        Ok(a) => a,
        Err(msg) => return erro_driver(msg),
    };
    let nav = match Navegador::abrir(&OpcoesNavegador {
        executavel: Some(exe.to_path_buf()),
        perfil: None,
        sem_janela: true,
        largura: 1920,
        altura: 1080,
        tempo_limite: Duration::from_secs(20),
        argumentos: Vec::new(),
    })
    .await
    {
        Ok(n) => n,
        Err(e) => {
            return json!({ "__skip__": format!("chrome launch failed: {}", e) }).to_string();
        }
    };
    let chamada = format!("({})({})", check.js(), check.args().join(","));
    let mut resultados: Vec<Value> = Vec::new();
    for f in &arquivos {
        // No driver, ler/gravar o arquivo, abrir a aba e ajustar a viewport ficam fora do
        // try de cada arquivo: um erro ali derruba o driver inteiro ("driver error").
        let src = match std::fs::read(dir.join(f)) {
            Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            Err(e) => return erro_driver(e),
        };
        let doc = format!(
            "<!doctype html><html><head><meta charset=\"utf-8\"><style>html,body{{margin:0;padding:0;background:#fff;}}</style></head><body>{}</body></html>",
            unwrap_fragment(&src)
        );
        let tmp = Temporario(dir.join(format!("{}{}", check.prefixo_tmp(), f)));
        if let Err(e) = std::fs::write(&tmp.0, doc) {
            return erro_driver(e);
        }
        let aba = match nav.nova_aba().await {
            Ok(a) => a,
            Err(e) => return erro_driver(e),
        };
        if let Err(e) = aba
            .comando(
                "Emulation.setDeviceMetricsOverride",
                json!({"width": 1920, "height": 1080, "deviceScaleFactor": 1, "mobile": false}),
            )
            .await
        {
            let _ = aba.fechar().await;
            return erro_driver(e);
        }
        let medida = async {
            aba.navegar(&url_arquivo(&tmp.0)).await?;
            aba.avaliar("(async () => { try { await document.fonts.ready; } catch(e) {} })()")
                .await?;
            tokio::time::sleep(Duration::from_millis(350)).await;
            aba.avaliar(&chamada).await
        }
        .await;
        let _ = aba.fechar().await;
        drop(tmp);
        resultados.push(match medida {
            Ok(v) => match check {
                Check::SceneFit | Check::RenderOverlap => mesclar_campo_file(check, v, f),
                Check::SmoothCurveRender | Check::CircuitClosed => mesclar_assign(v, f),
            },
            Err(e) => erro_medida(check, f, &e.to_string()),
        });
    }
    drop(nav);
    serde_json::to_string(&json!({ "results": resultados })).unwrap_or_default()
}

/// Parâmetros do driver de `check_curves_rendered.py` (o `tunables` que ele passa ao Node).
const CURVAS_P: &str = r#"{"FRAME_W": 1920, "FRAME_H": 1080, "MIN_WIDTH": 2.0, "MIN_SCREEN_LEN": 55.0, "N_SAMPLES": 16, "DEGENERATE_LEN": 5.0, "MAX_STROKES": 48, "MOVE_TOL": 9.0, "FRAC1": 0.5, "FRAC2": 0.85}"#;
const CURVAS_PREFIXO: &str = "__curvechk_";
const FONTES: [(&str, &str, &str); 5] = [
    ("Noto Sans SC", "NotoSansSC-Bold.woff2", "400 700"),
    ("Noto Sans SC", "NotoSansSC-ExtraBold.woff2", "800"),
    ("Noto Sans SC", "NotoSansSC-Black.woff2", "900"),
    ("Inter", "Inter-Variable.woff2", "100 900"),
    ("JetBrains Mono", "JetBrainsMono-Bold.woff2", "700"),
];

/// Bibliotecas e fontes que o driver de curvas injeta no `<head>` (caminhos absolutos).
#[derive(Clone, Debug, Default)]
pub struct LibsCurvas {
    pub gsap: Option<PathBuf>,
    pub katex: Option<PathBuf>,
    pub fontes: Option<PathBuf>,
}

impl LibsCurvas {
    /// `find_lib` e `find_fonts_dir` do original, a partir da pasta `dist`.
    pub fn achar(dist: &Path) -> Self {
        let lib = |rel: &str| {
            [dist.join(rel), dist.join("compositions").join(rel)]
                .into_iter()
                .find(|c| c.is_file())
        };
        let fontes = [
            dist.join("assets/fonts"),
            dist.join("compositions/assets/fonts"),
        ]
        .into_iter()
        .find(|c| c.join("NotoSansSC-Bold.woff2").is_file());
        Self {
            gsap: lib("gsap/gsap.min.js"),
            katex: lib("katex/katex.min.js"),
            fontes,
        }
    }

    /// `headLibs()` do driver.
    fn head(&self) -> String {
        let mut s = String::from("<style>html,body{margin:0;padding:0;background:#fff;}</style>");
        if let Some(dir) = &self.fontes {
            s.push_str("<style>");
            for (familia, arquivo, peso) in FONTES {
                s.push_str(&format!(
                    "@font-face{{font-family:\"{familia}\";src:url(\"{}\") format(\"woff2\");font-weight:{peso};font-display:block;}}",
                    url_arquivo(&dir.join(arquivo))
                ));
            }
            s.push_str("</style>");
        }
        for lib in [&self.gsap, &self.katex].into_iter().flatten() {
            s.push_str(&format!("<script src=\"{}\"></script>", url_arquivo(lib)));
        }
        s
    }
}

/// O driver Node de `check_curves_rendered.py`: mede os traços de cada cena em `dir`
/// (compositions/) no Chrome, com `timing` = {nome do arquivo: [início, duração]}.
pub async fn medir_curvas(dir: &Path, exe: &Path, libs: &LibsCurvas, timing: &Value) -> String {
    let dir = match std::path::absolute(dir) {
        Ok(d) => d,
        Err(e) => return erro_driver(e),
    };
    let libs = LibsCurvas {
        gsap: libs
            .gsap
            .as_deref()
            .map(std::path::absolute)
            .transpose()
            .ok()
            .flatten(),
        katex: libs
            .katex
            .as_deref()
            .map(std::path::absolute)
            .transpose()
            .ok()
            .flatten(),
        fontes: libs
            .fontes
            .as_deref()
            .map(std::path::absolute)
            .transpose()
            .ok()
            .flatten(),
    };
    let arquivos = match listar_html(&dir, CURVAS_PREFIXO) {
        Ok(a) => a,
        Err(msg) => return erro_driver(msg),
    };
    let nav = match Navegador::abrir(&OpcoesNavegador {
        executavel: Some(exe.to_path_buf()),
        perfil: None,
        sem_janela: true,
        largura: 1920,
        altura: 1080,
        tempo_limite: Duration::from_secs(20),
        argumentos: Vec::new(),
    })
    .await
    {
        Ok(n) => n,
        Err(e) => {
            return json!({ "__skip__": format!("chrome launch failed: {}", e) }).to_string();
        }
    };
    let head = libs.head();
    let mut resultados: Vec<Value> = Vec::new();
    for f in &arquivos {
        let src = match std::fs::read(dir.join(f)) {
            Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            Err(e) => return erro_driver(e),
        };
        let doc = format!(
            "<!doctype html><html><head><meta charset=\"utf-8\">{head}</head><body>{}</body></html>",
            unwrap_fragment(&src)
        );
        let tmp = Temporario(dir.join(format!("{CURVAS_PREFIXO}{f}")));
        if let Err(e) = std::fs::write(&tmp.0, doc) {
            return erro_driver(e);
        }
        let aba = match nav.nova_aba().await {
            Ok(a) => a,
            Err(e) => return erro_driver(e),
        };
        if let Err(e) = aba
            .comando(
                "Emulation.setDeviceMetricsOverride",
                json!({"width": 1920, "height": 1080, "deviceScaleFactor": 1, "mobile": false}),
            )
            .await
        {
            let _ = aba.fechar().await;
            return erro_driver(e);
        }
        // `(timing[f] && timing[f][1]) ? timing[f][1] : null`
        let clip = timing
            .get(f)
            .and_then(|t| t.get(1))
            .filter(|d| d.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()))
            .cloned()
            .unwrap_or(Value::Null);
        let chamada = format!("({})({CURVAS_P}, {clip})", pagina::CURVES_RENDERED);
        let medida = async {
            aba.navegar(&url_arquivo(&tmp.0)).await?;
            aba.avaliar("(async () => { try { await document.fonts.ready; } catch(e) {} })()")
                .await?;
            tokio::time::sleep(Duration::from_millis(300)).await;
            aba.avaliar(&chamada).await
        }
        .await;
        let _ = aba.fechar().await;
        drop(tmp);
        // `rec = await page.evaluate(...); rec.file = f;` (null → TypeError → measure error).
        resultados.push(match medida {
            Ok(Value::Object(mut mapa)) => {
                mapa.insert("file".into(), Value::String(f.clone()));
                Value::Object(mapa)
            }
            Ok(Value::Null) => {
                erro_curvas(f, "Cannot set properties of undefined (setting 'file')")
            }
            Ok(outro) => outro,
            Err(e) => erro_curvas(f, &e.to_string()),
        });
    }
    drop(nav);
    serde_json::to_string(&json!({ "results": resultados })).unwrap_or_default()
}

fn erro_curvas(f: &str, msg: &str) -> Value {
    json!({ "file": f, "ok": true, "strokes": [], "skipped": format!("measure error: {msg}") })
}

/// `find_video` do original: output.mp4, final.mp4, video.mp4, ou o maior `*.mp4` de `dist`.
pub fn achar_video(dist: &Path) -> Option<PathBuf> {
    for nome in ["output.mp4", "final.mp4", "video.mp4"] {
        let p = dist.join(nome);
        if p.is_file() {
            return Some(p);
        }
    }
    let mut vids: Vec<(PathBuf, u64)> = std::fs::read_dir(dist)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "mp4"))
        .map(|p| {
            let n = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
            (p, n)
        })
        .collect();
    vids.sort_by(|a, b| a.0.cmp(&b.0));
    vids.sort_by_key(|a| std::cmp::Reverse(a.1));
    vids.into_iter().next().map(|(p, _)| p)
}

/// `extract_frame(video, t)` do original: o quadro mais próximo de `t` em rgb24 1920x1080,
/// pelo mesmo comando do ffmpeg. None se o ffmpeg falha ou devolve menos que um quadro.
pub async fn extrair_quadro(ffmpeg: &Path, video: &Path, t: f64) -> Option<Vec<u8>> {
    let pre = (t - 1.2).max(0.0);
    let inner = t - pre;
    let saida = tokio::time::timeout(
        Duration::from_secs(120),
        tokio::process::Command::new(ffmpeg)
            .args(["-nostdin", "-v", "error", "-ss", &format!("{pre:.3}"), "-i"])
            .arg(video)
            .args([
                "-ss",
                &format!("{inner:.3}"),
                "-frames:v",
                "1",
                "-f",
                "rawvideo",
            ])
            .args(["-pix_fmt", "rgb24", "-"])
            .kill_on_drop(true)
            .output(),
    )
    .await
    .ok()?
    .ok()?;
    let n = 1920 * 1080 * 3;
    (saida.stdout.len() >= n).then(|| {
        let mut v = saida.stdout;
        v.truncate(n);
        v
    })
}

/// Um quadro rgb24 1920x1080 como PNG em base64 (o formato de `quadros` do plugin).
pub fn quadro_png_b64(rgb: &[u8]) -> Option<String> {
    use base64::Engine as _;
    let mut png = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut png, 1920, 1080);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().ok()?;
        w.write_image_data(rgb).ok()?;
    }
    Some(base64::engine::general_purpose::STANDARD.encode(png))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn fragmento_removido() {
        let html = "<template><!DOCTYPE html><html><head><title>t</title></head><body><p>x</p></body></html></template>";
        // Como no JS original: só as tags saem, o <title> fica.
        assert_eq!(unwrap_fragment(html), "<title>t</title><p>x</p>");
    }

    #[test]
    fn url_de_caminho_windows_e_unix() {
        assert_eq!(
            url_de_caminho("/tmp/a b/c.html"),
            "file:///tmp/a%20b/c.html"
        );
        assert_eq!(
            url_de_caminho(r"C:\Users\x\comp\__fitcheck_c.html"),
            "file:///C:/Users/x/comp/__fitcheck_c.html"
        );
        assert_eq!(
            url_de_caminho(r"\\?\D:\dist\a.html"),
            "file:///D:/dist/a.html"
        );
    }

    #[test]
    fn nomes_de_funcao() {
        assert_eq!(Check::de_funcao("check_scene_fit"), Some(Check::SceneFit));
        assert_eq!(
            Check::de_funcao("check_circuit_closed"),
            Some(Check::CircuitClosed)
        );
        assert_eq!(Check::de_funcao("outra"), None);
    }
}
