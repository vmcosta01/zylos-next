//! F39.109 lote 9c: a medição de `check_curves_rendered` em Rust (CDP) contra a gravação feita
//! com o driver Node/puppeteer original, e a extração de quadros pelo ffmpeg.
//!
//! A medição precisa do GSAP de verdade (a gravação traz só um marcador no lugar dele, e o GSAP
//! não pode entrar no repositório): aponte `ZYLOS_TESTE_GSAP` para um `gsap.min.js`. Sem ele,
//! sem Chrome ou sem ffmpeg, o teste correspondente avisa e passa.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use regex::Regex;
use serde_json::{json, Map, Value};
use zylos_ferramentas::edu_render::{
    achar_video, extrair_quadro, medir_curvas, quadro_png_b64, LibsCurvas,
};

const TOL_PX: f64 = 6.0;
const MIN_PX: f64 = 20.0;

fn entradas() -> Vec<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../zylos-assimilator/tests/fixtures/qwen_mm_edu_curves/entradas.json");
    serde_json::from_str(&std::fs::read_to_string(p).expect("fixture")).expect("json")
}

/// Como no teste do lote 9: posições na tela podem mudar alguns pixels entre máquinas (fontes).
fn perto(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap_or(0.0), y.as_f64().unwrap_or(0.0));
            x == y
                || (x.abs().min(y.abs()) >= MIN_PX && (x - y).abs() <= TOL_PX)
                || (x - y).abs() <= 1e-6 * (1.0 + x.abs().max(y.abs()))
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

fn por_arquivo(medicao: &str) -> Option<BTreeMap<String, Value>> {
    let v: Value = serde_json::from_str(medicao.trim()).ok()?;
    let mut m = BTreeMap::new();
    for r in v.get("results")?.as_array()? {
        m.insert(r.get("file")?.as_str()?.to_string(), r.clone());
    }
    Some(m)
}

/// `scene_timing` do original, só para montar o `timing` do driver no teste (na ferramenta
/// quem calcula é o plugin).
fn timing(dist: &Path) -> Value {
    let mut t = Map::new();
    if let Ok(html) = std::fs::read_to_string(dist.join("index.html")) {
        let tag = Regex::new(r#"<[^>]*data-composition-src\s*=\s*["']([^"']+)["'][^>]*>"#).unwrap();
        let ds = Regex::new(r#"data-start\s*=\s*["']([0-9.]+)["']"#).unwrap();
        let dd = Regex::new(r#"data-duration\s*=\s*["']([0-9.]+)["']"#).unwrap();
        for c in tag.captures_iter(&html) {
            let (Some(s), Some(d)) = (ds.captures(&c[0]), dd.captures(&c[0])) else {
                continue;
            };
            let nome = c[1].rsplit('/').next().unwrap_or_default().to_string();
            let (Ok(s), Ok(d)) = (s[1].parse::<f64>(), d[1].parse::<f64>()) else {
                continue;
            };
            t.insert(nome, json!([s, d]));
        }
    }
    if t.is_empty() {
        if let Ok(texto) = std::fs::read_to_string(dist.join("render_plan.json")) {
            let plano: Value = serde_json::from_str(&texto).unwrap_or_default();
            for s in plano["scenes"].as_array().into_iter().flatten() {
                if let (Some(f), Some(a), Some(d)) = (
                    s["file"].as_str(),
                    s["start"].as_f64(),
                    s["duration"].as_f64(),
                ) {
                    t.insert(
                        f.rsplit('/').next().unwrap_or_default().into(),
                        json!([a, d]),
                    );
                }
            }
        }
    }
    Value::Object(t)
}

#[tokio::test(flavor = "multi_thread")]
async fn medicao_curvas_igual_ao_driver_node() {
    let Some(exe) = zylos_browser::cdp::achar_executavel() else {
        eprintln!("sem Chrome: teste pulado");
        return;
    };
    let Some(gsap) = std::env::var_os("ZYLOS_TESTE_GSAP").map(PathBuf::from) else {
        eprintln!("sem ZYLOS_TESTE_GSAP: teste pulado");
        return;
    };
    let gsap_js = std::fs::read_to_string(&gsap).expect("gsap");
    let mut comparadas = 0;
    let mut falhas = Vec::new();
    for (i, e) in entradas().iter().enumerate() {
        let (Some(med), Some(arquivos)) = (e["medicao"].as_str(), e["arquivos"].as_object()) else {
            continue;
        };
        let Some(esperado) = por_arquivo(med) else {
            continue;
        };
        // Só as cenas reais (as sintéticas se chamam a.html, b.html...).
        if e["chrome"] != json!(true)
            || esperado.is_empty()
            || esperado
                .keys()
                .any(|f| f.trim_end_matches(".html").chars().count() < 2)
            || !arquivos.contains_key("gsap/gsap.min.js")
        {
            continue;
        }
        let tmp = tempfile::tempdir().expect("tmp");
        for (rel, txt) in arquivos {
            let destino = tmp.path().join(rel);
            std::fs::create_dir_all(destino.parent().unwrap()).unwrap();
            let conteudo = if rel == "gsap/gsap.min.js" {
                gsap_js.as_str()
            } else {
                txt.as_str().unwrap_or_default()
            };
            std::fs::write(&destino, conteudo).unwrap();
        }
        let libs = LibsCurvas::achar(tmp.path());
        let saida = medir_curvas(
            &tmp.path().join("compositions"),
            &exe,
            &libs,
            &timing(tmp.path()),
        )
        .await;
        let obtido = por_arquivo(&saida).unwrap_or_default();
        comparadas += 1;
        for (f, esp) in &esperado {
            match obtido.get(f) {
                Some(obt) if perto(esp, obt) => {}
                outro => falhas.push(format!("entrada {i} {f}: esperado {esp}\nobtido {outro:?}")),
            }
        }
    }
    assert!(comparadas >= 15, "poucas cenas comparadas: {comparadas}");
    assert!(
        falhas.is_empty(),
        "{} diferenças:\n{}",
        falhas.len(),
        falhas.join("\n")
    );
}

#[tokio::test]
async fn quadro_do_video_pelo_ffmpeg() {
    let Some(ffmpeg) = zylos_ferramentas::video::achar("ffmpeg") else {
        eprintln!("sem ffmpeg: teste pulado");
        return;
    };
    let tmp = tempfile::tempdir().expect("tmp");
    let video = tmp.path().join("output.mp4");
    let ok = std::process::Command::new(&ffmpeg)
        .args(["-nostdin", "-v", "error", "-f", "lavfi", "-i"])
        .args([
            "color=c=0x204080:s=1920x1080:d=3:r=10",
            "-c:v",
            "libx264",
            "-qp",
            "0",
        ])
        .args(["-pix_fmt", "yuv444p"])
        .arg(&video)
        .status()
        .expect("ffmpeg")
        .success();
    assert!(ok, "ffmpeg não gerou o vídeo");
    assert_eq!(achar_video(tmp.path()).as_deref(), Some(video.as_path()));
    let rgb = extrair_quadro(&ffmpeg, &video, 2.55).await.expect("quadro");
    assert_eq!(rgb.len(), 1920 * 1080 * 3);
    let px = &rgb[(540 * 1920 + 960) * 3..][..3];
    assert!(
        (px[0] as i32 - 0x20).abs() <= 3
            && (px[1] as i32 - 0x40).abs() <= 3
            && (px[2] as i32 - 0x80).abs() <= 3,
        "cor inesperada {px:?}"
    );
    assert!(quadro_png_b64(&rgb).is_some_and(|s| s.starts_with("iVBORw0KGgo")));
    // Depois do fim do vídeo o ffmpeg não devolve quadro: None, como no original.
    assert!(extrair_quadro(&ffmpeg, &video, 30.0).await.is_none());
}
