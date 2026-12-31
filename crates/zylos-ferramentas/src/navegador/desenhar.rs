//! Página para imagem ou PDF de tamanho exato (F93.16), conferida antes de virar arquivo: texto
//! cortado, contraste e letra que não está instalada.

use base64::Engine;
use serde::Deserialize;
use serde_json::json;
use zylos_browser::cdp::Aba;

use super::{falha, Sessoes};
use crate::ErroFerramenta;

/// Medidas em pontos de CSS (96 por polegada).
pub struct Papel {
    pub largura: u32,
    pub altura: u32,
    /// Pontos da imagem para cada ponto de CSS.
    pub escala: f64,
    pub pdf: bool,
}

/// O que se viu na página. Com `cortes` ou `falhas`, não há arquivo.
#[derive(Default, Deserialize)]
pub struct Desenho {
    #[serde(skip)]
    pub bytes: Vec<u8>,
    pub cortes: Vec<String>,
    pub falhas: Vec<String>,
    pub avisos: Vec<String>,
}

const PRONTA_JS: &str = "Promise.all([document.fonts.ready, ...[...document.images].map((i) => i.decode().catch(() => null))]).then(() => true)";

const CONFERIR_JS: &str = r#"(() => {
  const cortes = new Set(), falhas = new Set(), avisos = new Set();
  const L = innerWidth, A = innerHeight;
  const cor = (c) => { const n = (c.match(/[\d.]+/g) || [0, 0, 0, 0]).map(Number); return {r: n[0], g: n[1], b: n[2], a: n.length > 3 ? n[3] : 1}; };
  const sobre = (c, f) => ({r: c.r * c.a + f.r * (1 - c.a), g: c.g * c.a + f.g * (1 - c.a), b: c.b * c.a + f.b * (1 - c.a), a: 1});
  const luz = (c) => { const f = (v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }; return 0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b); };
  const contraste = (a, b) => { const x = luz(a), y = luz(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };
  // O que há atrás do texto naquele ponto; null quando é imagem ou degradê.
  const fundo = (el, x, y) => {
    const pilha = document.elementsFromPoint(x, y);
    const camadas = [];
    for (const e of pilha.slice(Math.max(pilha.indexOf(el), 0))) {
      const s = getComputedStyle(e);
      if (s.backgroundImage !== 'none' || (e !== el && /^(img|svg|canvas|video|picture)$/i.test(e.tagName))) return null;
      const c = cor(s.backgroundColor);
      if (c.a > 0) camadas.push(c);
      if (c.a === 1) break;
    }
    return camadas.reverse().reduce((f, c) => sobre(c, f), {r: 255, g: 255, b: 255, a: 1});
  };
  const letras = new Set();
  const nos = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let no; (no = nos.nextNode());) {
    const el = no.parentElement, t = no.nodeValue.replace(/\s+/g, ' ').trim();
    if (!t || /^(style|script|title)$/i.test(el.tagName) || !el.checkVisibility({checkOpacity: true, checkVisibilityCSS: true})) continue;
    const s = getComputedStyle(el), px = parseFloat(s.fontSize), trecho = '"' + t.slice(0, 60) + '"';
    letras.add(s.fontFamily.split(',')[0].trim().replace(/^["']|["']$/g, ''));
    const faixa = document.createRange();
    faixa.selectNodeContents(no);
    const caixas = [...faixa.getClientRects()].filter((r) => r.width && r.height);
    if (!caixas.length) continue;
    const janelas = [{left: 0, top: 0, right: L, bottom: A}];
    for (let e = el; e && e !== document.body; e = e.parentElement) if (getComputedStyle(e).overflow !== 'visible') janelas.push(e.getBoundingClientRect());
    // A caixa da linha tem folga acima e abaixo das letras.
    const folga = px * 0.15;
    if (caixas.some((r) => janelas.some((j) => r.left < j.left - 1 || r.right > j.right + 1 || r.top < j.top - folga || r.bottom > j.bottom + folga))) { cortes.add(trecho); continue; }
    const r = caixas[0], f = fundo(el, r.left + r.width / 2, r.top + r.height / 2);
    if (!f) { avisos.add('texto sobre imagem ou degradê, confira a leitura: ' + trecho); continue; }
    const v = contraste(sobre(cor(s.color), f), f), min = px >= 24 || (px >= 18.66 && s.fontWeight >= 700) ? 3 : 4.5;
    if (v < min) falhas.add('contraste ' + v.toFixed(1) + ':1, abaixo de ' + min + ':1, em ' + trecho);
  }
  for (const i of document.images) if (!i.naturalWidth) falhas.add('uma imagem não abriu' + (i.alt ? ': ' + i.alt : ''));
  const c = document.createElement('canvas').getContext('2d');
  const larg = (f) => { c.font = '40px ' + f; return c.measureText('Wgyãç 0123 ilm').width; };
  for (const l of letras) {
    if (/^(serif|sans-serif|monospace|cursive|system-ui)$/.test(l)) continue;
    if (['monospace', 'serif'].every((g) => larg(JSON.stringify(l) + ', ' + g) === larg(g))) avisos.add('a letra ' + l + ' não está instalada neste computador; saiu outra no lugar');
  }
  return {cortes: [...cortes], falhas: [...falhas], avisos: [...avisos]};
})()"#;

impl Sessoes {
    /// Desenha `html` no papel, numa aba só dele.
    pub async fn desenhar(&self, html: &str, papel: &Papel) -> Result<Desenho, ErroFerramenta> {
        let aba = self.aba_isolada().await?;
        let r = desenhar_na(&aba, html, papel).await;
        let _ = aba.fechar().await;
        r
    }
}

async fn desenhar_na(aba: &Aba, html: &str, p: &Papel) -> Result<Desenho, ErroFerramenta> {
    aba.comando(
        "Emulation.setDeviceMetricsOverride",
        json!({"width": p.largura, "height": p.altura, "deviceScaleFactor": p.escala, "mobile": false}),
    )
    .await
    .map_err(falha)?;
    let quadros = aba
        .comando("Page.getFrameTree", json!({}))
        .await
        .map_err(falha)?;
    aba.comando(
        "Page.setDocumentContent",
        json!({"frameId": quadros["frameTree"]["frame"]["id"], "html": html}),
    )
    .await
    .map_err(falha)?;
    aba.avaliar(PRONTA_JS).await.map_err(falha)?;
    let visto = aba.avaliar(CONFERIR_JS).await.map_err(falha)?;
    let mut d: Desenho = serde_json::from_value(visto)
        .map_err(|e| ErroFerramenta::falhou(format!("não consegui conferir a página: {e}")))?;
    if !d.cortes.is_empty() || !d.falhas.is_empty() {
        return Ok(d);
    }
    let (metodo, opcoes) = if p.pdf {
        let polegadas = |v: u32| f64::from(v) / 96.0;
        (
            "Page.printToPDF",
            json!({
                "printBackground": true, "pageRanges": "1",
                "paperWidth": polegadas(p.largura), "paperHeight": polegadas(p.altura),
                "marginTop": 0, "marginBottom": 0, "marginLeft": 0, "marginRight": 0
            }),
        )
    } else {
        ("Page.captureScreenshot", json!({"format": "png"}))
    };
    let r = aba.comando(metodo, opcoes).await.map_err(falha)?;
    d.bytes = base64::engine::general_purpose::STANDARD
        .decode(r["data"].as_str().unwrap_or_default())
        .map_err(|e| ErroFerramenta::falhou(format!("{metodo}: {e}")))?;
    Ok(d)
}
