//! Funções JavaScript que rodam dentro da página medida, extraídas sem mudança dos drivers Node
//! dos scripts `check_*.py` do edu-agent do QwenLM/Qwen-MM-Plugins (commit eea01615, Apache-2.0;
//! ver NOTICE.md nesta pasta). Cada uma é a função que o puppeteer passava ao `page.evaluate`,
//! entre parênteses; o zylos a chama no navegador dele com os mesmos argumentos.

/// Página de `check_scene_fit.py`.
pub const SCENE_FIT: &str = r##"((FRAME_H, FRAME_W, TOL) => {
        const root = document.querySelector('[data-composition-id]');
        const content = document.querySelector('.scene-content');
        if (!root || !content) return { file: '', ok: true, skipped: 'no .scene-content' };
        const samples = [0.35, 0.7, 1.0];
        let worstTopOver = 0, worstBotOver = 0, worstAt = 0, measuredAny = false;
        const tls = (window.__timelines && typeof window.__timelines === 'object')
          ? Object.values(window.__timelines) : [];
        for (const p of samples) {
          // seek FIRST — the scene starts at autoAlpha:0 (hidden); it only becomes
          // visible after the timeline advances, so recompute visible children per sample.
          tls.forEach(t => { try { t.pause(); t.progress(p); } catch(e){} });
          void root.getBoundingClientRect();  // force reflow
          const rr = root.getBoundingClientRect();
          const kids = Array.from(content.children).filter(el => {
            const s = getComputedStyle(el);
            return s.display !== 'none' && s.visibility !== 'hidden' && parseFloat(s.opacity || '1') >= 0.02;
          });
          let top = Infinity, bot = -Infinity;
          for (const el of kids) {
            const b = el.getBoundingClientRect();
            if (b.width < 1 || b.height < 1) continue;
            if (b.top < top) top = b.top;
            if (b.bottom > bot) bot = b.bottom;
          }
          if (!isFinite(top)) continue;
          measuredAny = true;
          const relTop = top - rr.top;              // content top relative to frame top
          const relBot = bot - rr.top;              // content bottom relative to frame top
          const topOver = (relTop < 0) ? -relTop : 0;                 // clipped above frame
          const botOver = (relBot > FRAME_H) ? (relBot - FRAME_H) : 0; // clipped below frame
          if (topOver > worstTopOver) { worstTopOver = topOver; worstAt = p; }
          if (botOver > worstBotOver) { worstBotOver = botOver; worstAt = p; }
        }
        if (!measuredAny) return { file: '', ok: true, skipped: 'empty content' };
        const ok = (worstTopOver <= TOL && worstBotOver <= TOL);
        return { ok, topOver: Math.round(worstTopOver), botOver: Math.round(worstBotOver), at: worstAt };
      })"##;

/// Página de `check_render_overlap.py`.
pub const RENDER_OVERLAP: &str = r##"((FRAC, MIN_BOX, BG_FRAC) => {
        const root = document.querySelector('[data-composition-id]');
        if (!root) return { ok: true, skipped: 'no root' };
        const rootR = root.getBoundingClientRect();
        const rootArea = Math.max(1, rootR.width * rootR.height);
        const tls = (window.__timelines && typeof window.__timelines === 'object')
          ? Object.values(window.__timelines) : [];

        function visible(el) {
          const s = getComputedStyle(el);
          if (s.display === 'none' || s.visibility === 'hidden') return false;
          if (parseFloat(s.opacity || '1') < 0.5) return false;
          return true;
        }
        function opaqueRect(el) {
          const fill = (el.getAttribute('fill') || getComputedStyle(el).fill || '').trim().toLowerCase();
          if (!fill || fill === 'none' || fill === 'transparent') return false;
          if (/rgba\([^)]*,\s*0?\.?\d*\s*\)/.test(fill)) {
            const m = fill.match(/rgba\([^)]*,\s*([0-9.]+)\s*\)/); if (m && parseFloat(m[1]) < 0.85) return false;
          }
          const fo = parseFloat(el.getAttribute('fill-opacity') || getComputedStyle(el).fillOpacity || '1');
          const op = parseFloat(getComputedStyle(el).opacity || '1');
          return fo >= 0.85 && op >= 0.85;
        }
        function interFrac(a, b) { // fraction of a covered by b
          const x = Math.max(0, Math.min(a.right, b.right) - Math.max(a.left, b.left));
          const y = Math.max(0, Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top));
          const ar = Math.max(1, a.width * a.height);
          return (x * y) / ar;
        }
        function centerIn(a, b) {
          const cx = a.left + a.width / 2, cy = a.top + a.height / 2;
          return cx >= b.left && cx <= b.right && cy >= b.top && cy <= b.bottom;
        }

        const samples = [0.5, 0.8, 1.0];
        let worst = null;
        for (const p of samples) {
          tls.forEach(t => { try { t.pause(); t.progress(p); } catch(e){} });
          void root.getBoundingClientRect();
          const texts = Array.from(root.querySelectorAll('svg text'))
            .filter(t => t.textContent.trim().length >= 1 && visible(t));
          const rects = Array.from(root.querySelectorAll('svg rect'))
            .filter(rc => visible(rc) && opaqueRect(rc));
          for (const T of texts) {
            const tb = T.getBoundingClientRect();
            if (tb.width < 4 || tb.height < 4) continue;
            for (const R of rects) {
              const rb = R.getBoundingClientRect();
              if (rb.width < MIN_BOX || rb.height < MIN_BOX) continue;
              if ((rb.width * rb.height) / rootArea > BG_FRAC) continue; // background rect
              if (centerIn(tb, rb)) continue;      // T is this box's own caption → exempt
              const fr = interFrac(tb, rb);
              if (fr > FRAC && (!worst || fr > worst.frac)) {
                worst = { frac: fr, text: T.textContent.trim().slice(0, 12), at: p };
              }
            }
          }
        }
        if (worst) return { ok: false, frac: Math.round(worst.frac * 100), text: worst.text, at: worst.at };
        return { ok: true };
      })"##;

/// Página de `check_smooth_curve_render.py`.
pub const SMOOTH_CURVE_RENDER: &str = r##"(function PAGE_FN(CORNER_DEG, MIN_CORNERS, STEP) {
  // textContent (not innerText) so SVG <text> labels & legends count toward the cue
  const txt = ((document.body && document.body.textContent) || '')
      + ' ' + Array.from(document.querySelectorAll('text,tspan')).map(function(t){return t.textContent;}).join(' ');
  const CUE = /(抛物线|双曲线|正弦|余弦|三角函数|指数|对数|衰减|增长曲线|种群|振荡|波动|阻尼|生态|平滑曲线|光滑曲线|连续曲线|正态|钟形|反比例|parabola|hyperbol|sine|cosine|logarithm|exponential|decay|oscillat|gaussian|y\s*=\s*x\s*[\^²2]|x²|y\s*=\s*1\s*\/\s*x|y\s*=\s*\\?sin|y\s*=\s*\\?cos|y\s*=\s*e\s*\^|k\s*\/\s*x|k\}\{x)/i;
  const PIECEWISE = /(分段函数|分段线性|绝对值|\|\s*x\s*\||折线统计图|折线图|折线|阶梯|台阶|距离[-—－]?时间|路程[-—－]?时间|s\s*[-—－]\s*t\s*图|v\s*[-—－]\s*t\s*图|piecewise|step\s*chart|step\s*function|line\s*chart)/i;
  if (!CUE.test(txt)) return { skip: 'no continuous-curve cue' };
  if (PIECEWISE.test(txt)) return { skip: 'piecewise-linear scene (exempt)' };

  const tls = (window.__timelines && typeof window.__timelines === 'object') ? Object.values(window.__timelines) : [];
  tls.forEach(t => { try { t.pause(); t.progress(1); } catch (e) {} });

  function isArrowOrMarker(el) {
    if (el.getAttribute('marker-end') || el.getAttribute('marker-start')) return true;
    if (el.closest('marker,defs')) return true;
    return false;
  }
  // Windowed turning: at each point compare the chord ~WIN units BEFORE vs AFTER it. A polyline
  // KINK turns sharply within the window (the full joint angle); a smooth curve turns gradually
  // (small angle in the same window). Dense sampling can't hide a kink from a window that
  // straddles it. We then count kinks as contiguous over-threshold runs, and measure how much of
  // the path is DEAD STRAIGHT (chord interiors) — the polyline signature is "long straight runs
  // punctuated by a few kinks", vs a smooth curve that bends everywhere.
  function analyze(pts) {
    const n = pts.length;
    if (n < 7) return { kinks: 0, maxAng: 0, straightFrac: 1 };
    // choose window in index units ≈ 8 user-units of arc
    const stepLen = (function () {
      let tot = 0; for (let i = 1; i < n; i++) tot += Math.hypot(pts[i].x - pts[i-1].x, pts[i].y - pts[i-1].y);
      return tot / (n - 1);
    })();
    const W = Math.max(2, Math.round(8 / Math.max(0.5, stepLen)));
    const ang = new Array(n).fill(0);
    let measured = 0, straight = 0, maxAng = 0;
    for (let i = W; i < n - W; i++) {
      const ax = pts[i].x - pts[i-W].x, ay = pts[i].y - pts[i-W].y;
      const bx = pts[i+W].x - pts[i].x, by = pts[i+W].y - pts[i].y;
      const la = Math.hypot(ax, ay), lb = Math.hypot(bx, by);
      if (la < 1e-6 || lb < 1e-6) continue;
      let c = (ax*bx + ay*by) / (la*lb); c = Math.max(-1, Math.min(1, c));
      const a = Math.acos(c) * 180 / Math.PI;
      ang[i] = a; measured++;
      if (a < 3) straight++;
      if (a > maxAng) maxAng = a;
    }
    // count kinks = contiguous runs of ang > CORNER_DEG
    let kinks = 0, inRun = false;
    for (let i = W; i < n - W; i++) {
      if (ang[i] > CORNER_DEG) { if (!inRun) { kinks++; inRun = true; } }
      else inRun = false;
    }
    return { kinks, maxAng, straightFrac: measured ? straight / measured : 1 };
  }

  const findings = [];
  const cands = Array.from(document.querySelectorAll('svg path, svg polyline'));
  for (const el of cands) {
    if (isArrowOrMarker(el)) continue;
    const cs = getComputedStyle(el);
    if (cs.fill && cs.fill !== 'none' && cs.fill !== 'rgba(0, 0, 0, 0)' && cs.fill !== 'transparent') continue; // filled shape, not a plotted curve
    if (!cs.stroke || cs.stroke === 'none') continue;
    // build a dense point list in user space
    let pts = [];
    const tag = el.tagName.toLowerCase();
    if (tag === 'polyline') {
      const raw = (el.getAttribute('points') || '').trim().split(/[\s,]+/).map(Number);
      for (let i = 0; i + 1 < raw.length; i += 2) pts.push({ x: raw[i], y: raw[i+1] });
    } else {
      let L; try { L = el.getTotalLength(); } catch (e) { continue; }
      if (!L || L < 60) continue;
      const n = Math.min(600, Math.max(12, Math.ceil(L / STEP)));
      for (let i = 0; i <= n; i++) { try { const p = el.getPointAtLength(L * i / n); pts.push({ x: p.x, y: p.y }); } catch (e) {} }
    }
    if (pts.length < 7) continue;
    // span filter (skip tiny decorations) — use bbox in px
    const bb = el.getBoundingClientRect();
    if (Math.max(bb.width, bb.height) < 120) continue;

    const { kinks, maxAng, straightFrac } = analyze(pts);
    // polyline signature: >=MIN_CORNERS sharp kinks AND long dead-straight runs between them.
    // (A smooth curve — even high-curvature 1/x — turns continuously, so straightFrac is low.)
    if (kinks >= MIN_CORNERS && straightFrac > 0.45) {
      findings.push({ id: el.id || null, tag, kinks, maxAng: Math.round(maxAng),
                      straightPct: Math.round(straightFrac * 100), samples: pts.length,
                      spanPx: Math.round(Math.max(bb.width, bb.height)) });
    }
  }
  return { checked: true, findings };
})"##;

/// Página de `check_circuit_closed.py`.
pub const CIRCUIT_CLOSED: &str = r##"(function PAGE_FN(TOL_UNITS) {
  const SIG = ['变阻器','电流表','电压表','开关','电键','电源','电池','电路','电流','电压'];
  const txt = (document.body && document.body.innerText) || '';
  const isCircuit = (SIG.filter(s => txt.includes(s)).length >= 2)
      || !!document.querySelector('[id*="wire" i],[class*="wire" i],[class*="sch-" i]');
  if (!isCircuit) return { skip: 'not a circuit scene' };

  // settle every registered timeline at its final state
  const tls = (window.__timelines && typeof window.__timelines === 'object')
      ? Object.values(window.__timelines) : [];
  tls.forEach(t => { try { t.pause(); t.progress(1); } catch (e) {} });

  // pick the SVG that carries the wiring (has a wire group, else the biggest)
  const svgs = Array.from(document.querySelectorAll('svg'));
  if (!svgs.length) return { skip: 'no svg' };
  let svg = svgs.find(s => s.querySelector('[id*="wire" i],[class*="wire" i]')) || null;
  if (!svg) {
    let best = 0;
    for (const s of svgs) { const r = s.getBoundingClientRect(); const a = r.width * r.height; if (a > best) { best = a; svg = s; } }
  }
  if (!svg) return { skip: 'no svg' };

  function toScreen(el, x, y) {
    const ctm = el.getScreenCTM ? el.getScreenCTM() : null;
    if (!ctm) return null;
    const p = svg.createSVGPoint(); p.x = x; p.y = y;
    const r = p.matrixTransform(ctm);
    return { x: r.x, y: r.y };
  }
  const c0 = svg.getScreenCTM();
  const scale = c0 ? Math.hypot(c0.a, c0.b) : 1;
  const TOL = Math.max(6, TOL_UNITS * scale);

  function isArrow(el) {
    return !!(el.getAttribute('marker-end') || el.getAttribute('marker-start')
      || el.getAttribute('marker-mid'));
  }

  // ---- wire elements: ONLY from a wire group (`#wires` / id|class contains "wire",
  // or `.wire`). We do NOT scrape all <line>/<path>, because battery plates, resistor
  // zig-zags and meter internals are also lines whose endpoints are not loop junctions —
  // scraping them false-positives. If no wire group exists we skip (cannot reliably tell
  // main wires from symbol strokes). NOTE: we do NOT exclude dasharray elements — main
  // wires commonly animate via stroke-dasharray/dashoffset (draw-on), so they are dashed
  // in the DOM even though they render solid; the parallel voltmeter branch is drawn
  // OUTSIDE the wire group and is excluded by that alone.
  let cand = [];
  const wireGroups = Array.from(svg.querySelectorAll('[id*="wire" i],[class*="wire" i]'));
  wireGroups.forEach(g => cand.push(...g.querySelectorAll('line,path')));
  cand.push(...svg.querySelectorAll('line.wire,path.wire'));
  cand = Array.from(new Set(cand));
  if (cand.length === 0) {
    return { skip: 'no <g id="wires"> / .wire elements — main wires not separable from '
      + 'symbol strokes; loop closure NOT verified', needsWireGroup: true };
  }

  const endpoints = [];  // {p:{x,y}, el}
  for (const el of cand) {
    if (isArrow(el)) continue;   // arrow indicator line, not a wire
    const tag = el.tagName.toLowerCase();
    if (tag === 'line') {
      const x1 = parseFloat(el.getAttribute('x1')), y1 = parseFloat(el.getAttribute('y1'));
      const x2 = parseFloat(el.getAttribute('x2')), y2 = parseFloat(el.getAttribute('y2'));
      if ([x1, y1, x2, y2].some(v => Number.isNaN(v))) continue;
      if (Math.hypot(x2 - x1, y2 - y1) < 2) continue; // zero-length
      const a = toScreen(el, x1, y1), b = toScreen(el, x2, y2);
      if (a && b) { endpoints.push({ p: a, el }); endpoints.push({ p: b, el }); }
    } else if (tag === 'path') {
      let L; try { L = el.getTotalLength(); } catch (e) { continue; }
      if (!L || L < 2) continue;
      let a0, b0; try { a0 = el.getPointAtLength(0); b0 = el.getPointAtLength(L); } catch (e) { continue; }
      const a = toScreen(el, a0.x, a0.y), b = toScreen(el, b0.x, b0.y);
      if (a && b) { endpoints.push({ p: a, el }); endpoints.push({ p: b, el }); }
    }
  }

  // ---- component regions: bounding boxes (screen px, post-transform) ----
  const boxes = [];
  let compEls = Array.from(svg.querySelectorAll('[id^="comp" i],[class*="sch-" i]'));
  if (!compEls.length) {
    // fallback: large rect / circle chips (skip junction dots & tiny marks)
    svg.querySelectorAll('rect').forEach(el => {
      const w = parseFloat(el.getAttribute('width')), h = parseFloat(el.getAttribute('height'));
      if (!Number.isNaN(w) && !Number.isNaN(h) && w >= 40 && h >= 30) compEls.push(el);
    });
    svg.querySelectorAll('circle').forEach(el => {
      const r = parseFloat(el.getAttribute('r'));
      if (!Number.isNaN(r) && r >= 15) compEls.push(el);
    });
  }
  for (const el of compEls) {
    const b = el.getBoundingClientRect();
    if (b.width < 4 || b.height < 4) continue;
    boxes.push({ left: b.left - TOL, top: b.top - TOL, right: b.right + TOL, bottom: b.bottom + TOL });
  }

  if (endpoints.length < 6) {
    return { skip: 'insufficient wire geometry (' + endpoints.length + ' endpoints)' };
  }
  if (boxes.length === 0) {
    return { skip: 'no component regions detected (cannot judge terminals)' };
  }

  function near(a, b) { return Math.abs(a.x - b.x) <= TOL && Math.abs(a.y - b.y) <= TOL; }
  function inBox(p) { return boxes.some(bx => p.x >= bx.left && p.x <= bx.right && p.y >= bx.top && p.y <= bx.bottom); }

  const dangling = [];
  for (let i = 0; i < endpoints.length; i++) {
    const ep = endpoints[i];
    let touchWire = false;
    for (let j = 0; j < endpoints.length; j++) {
      if (endpoints[j].el === ep.el) continue;         // same wire's own two ends don't count
      if (near(ep.p, endpoints[j].p)) { touchWire = true; break; }
    }
    if (touchWire) continue;
    if (inBox(ep.p)) continue;
    dangling.push({ x: Math.round(ep.p.x), y: Math.round(ep.p.y) });
  }

  return {
    isCircuit: true,
    nWires: endpoints.length / 2, nBoxes: boxes.length, tol: Math.round(TOL),
    dangling,
  };
})"##;

/// Página de `check_curves_rendered.py` (lote 9c): recebe os parâmetros `P` e a duração da cena.
pub const CURVES_RENDERED: &str = r##"((P, clipDur) => {
        const FW = P.FRAME_W, FH = P.FRAME_H;
        const root = document.querySelector('[data-composition-id]') || document.body;
        const tls = (window.__timelines && typeof window.__timelines === 'object')
          ? Object.values(window.__timelines) : [];
        let dur = clipDur;
        if (!dur) { try { dur = tls[0] && tls[0].duration ? tls[0].duration() : null; } catch(e) { dur = null; } }
        const L1 = dur ? dur * P.FRAC1 : null;
        const L2 = dur ? dur * P.FRAC2 : null;
        function settle(L) {
          tls.forEach(t => { try { t.pause(); if (L == null) t.progress(0.9); else t.time(Math.min(L, t.duration())); } catch(e){} });
          void root.getBoundingClientRect();
        }
        function rgb(str) {
          if (!str) return null;
          const m = str.match(/rgba?\(([^)]+)\)/); if (!m) return null;
          const p = m[1].split(',').map(s => parseFloat(s.trim()));
          if (p.length < 3 || p.some(isNaN)) return null;
          if (p.length >= 4 && p[3] < 0.5) return null;
          return [Math.round(p[0]), Math.round(p[1]), Math.round(p[2])];
        }
        function contentColor(c) {
          if (!c) return false;
          const luma = 0.299*c[0] + 0.587*c[1] + 0.114*c[2];
          const sat = Math.max(c[0],c[1],c[2]) - Math.min(c[0],c[1],c[2]);
          if (luma >= 228) return false;              // near white (background/panels)
          if (sat <= 30 && luma >= 195) return false; // light gray (gridlines/ticks)
          return true;
        }
        function ancestorVisible(el) {
          let n = el;
          while (n && n.nodeType === 1) {
            const s = getComputedStyle(n);
            if (s.display === 'none' || s.visibility === 'hidden') return false;
            if (parseFloat(s.opacity || '1') < 0.5) return false;
            n = n.parentElement;
          }
          return true;
        }
        function samplePts(el, L) {
          const ctm = el.getScreenCTM && el.getScreenCTM();
          const svg = el.ownerSVGElement || el.closest('svg');
          if (!ctm || !svg || !svg.createSVGPoint) return null;
          if (L < P.DEGENERATE_LEN) return null;
          const pts = [];
          for (let i = 0; i < P.N_SAMPLES; i++) {
            let up; try { up = el.getPointAtLength(L * i / (P.N_SAMPLES - 1)); } catch(e) { up = null; }
            if (!up) continue;
            const sp = svg.createSVGPoint(); sp.x = up.x; sp.y = up.y;
            const q = sp.matrixTransform(ctm);
            pts.push([q.x, q.y]);
          }
          return pts;
        }

        // enumerate candidate content strokes at L2
        settle(L2);
        const els = Array.from(root.querySelectorAll('svg path, svg polyline, svg line'));
        const cands = [];
        for (const el of els) {
          if (cands.length >= P.MAX_STROKES) break;
          if (el.closest('defs') || el.closest('marker') || el.closest('symbol')) continue;
          const cs = getComputedStyle(el);
          const col = rgb(cs.stroke) || rgb(el.getAttribute('stroke'));
          if (!col || !contentColor(col)) continue;
          const w = parseFloat(cs.strokeWidth) || parseFloat(el.getAttribute('stroke-width')) || 1;
          if (w < P.MIN_WIDTH) continue;
          let len = 0; try { len = el.getTotalLength ? el.getTotalLength() : 0; } catch(e) { len = 0; }
          const fill = (cs.fill || el.getAttribute('fill') || '').trim().toLowerCase();
          const fillNone = (!fill || fill === 'none' || fill === 'transparent');
          if (len < P.DEGENERATE_LEN) {
            if (fillNone && w >= 3) cands.push({ el, degenerate: true, color: col, width: w,
                                                 tag: el.tagName.toLowerCase(), id: el.id || (el.getAttribute('class')||'') });
            continue;
          }
          // Decorative dash pattern (e.g. "6 7") repeats many times → thin dashed guide, unreliable to
          // pixel-match. A draw-on reveal uses stroke-dasharray == full length (one period ≈ len), which
          // renders SOLID once revealed — keep that.
          let dashedDecorative = false;
          const da = (el.getAttribute('stroke-dasharray') || cs.strokeDasharray || '').trim();
          if (da && da !== 'none') {
            const vals = da.split(/[ ,]+/).map(parseFloat).filter(v => !isNaN(v) && v > 0);
            const period = vals.reduce((a, b) => a + b, 0);
            if (period > 0 && period < 0.5 * len) dashedDecorative = true;
          }
          cands.push({ el, degenerate: false, color: col, width: w, len, dashedDecorative,
                       tag: el.tagName.toLowerCase(), id: el.id || (el.getAttribute('class')||'') });
        }
        // points at L2
        for (const c of cands) { if (!c.degenerate) c.p2 = samplePts(c.el, c.len); }
        // points at L1 (for movement detection)
        settle(L1);
        for (const c of cands) { if (!c.degenerate) c.p1 = samplePts(c.el, c.len); }
        // back to L2 for final visibility check
        settle(L2);

        const strokes = [];
        for (const c of cands) {
          if (c.degenerate) {
            strokes.push({ degenerate: true, color: c.color, width: c.width, tag: c.tag, id: c.id });
            continue;
          }
          const p2 = (c.p2 || []).filter(q => q[0] >= 0 && q[1] >= 0 && q[0] < FW && q[1] < FH);
          if (p2.length < 4) continue;
          let minx=1e9,miny=1e9,maxx=-1e9,maxy=-1e9;
          for (const q of p2){ minx=Math.min(minx,q[0]); maxx=Math.max(maxx,q[0]); miny=Math.min(miny,q[1]); maxy=Math.max(maxy,q[1]); }
          if (Math.hypot(maxx-minx, maxy-miny) < P.MIN_SCREEN_LEN) continue;
          if (!ancestorVisible(c.el)) continue;
          // movement between L1 and L2
          let moved = 0;
          if (c.p1 && c.p1.length === c.p2.length) {
            for (let i = 0; i < c.p2.length; i++) moved = Math.max(moved, Math.hypot(c.p2[i][0]-c.p1[i][0], c.p2[i][1]-c.p1[i][1]));
          } else { moved = 1e9; }  // couldn't compare → treat as dynamic (exclude)
          strokes.push({ degenerate: false, color: c.color, width: c.width, tag: c.tag, id: c.id,
                         dynamic: moved > P.MOVE_TOL, dashedDecorative: !!c.dashedDecorative,
                         pts: p2.map(q => [Math.round(q[0]), Math.round(q[1])]) });
        }
        return { ok: true, strokes, hadTimeline: tls.length > 0, gsap: (typeof window.gsap !== 'undefined'), dur };
      })"##;
