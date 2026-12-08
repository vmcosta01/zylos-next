### 2026-12-08 — F39.109 lote 9b: checks edu medidos no navegador do zylos (ferramenta do agente)

- ✅ `zylos-ferramentas/src/edu_render.rs`: porte para Rust, sobre o CDP do `zylos-browser`, do driver Node/puppeteer de `check_scene_fit`, `check_render_overlap`, `check_smooth_curve_render` e `check_circuit_closed` (Qwen-MM-Plugins, Apache-2.0, arquivo modificado). O JavaScript que roda dentro da página vem sem mudança em `edu_render/*.js`, com NOTICE.
- ✅ Nova ferramenta `multimodal.edu_verificar_render` (feature `navegador`): abre cada cena no Chrome sem janela, mede e passa a medição ao plugin `qwen-mm-edu-render` (#202), que dá o veredito do original. Sem Chrome, só a checagem estática do circuito roda.
- ✅ Medição igual à do driver original em 44 cenas gravadas no Chromium real, e veredito da ferramenta igual ao do Python original em 30+ casos. Evidência: `cargo test -p zylos-ferramentas --features codigo,navegador --test edu_render_chrome` (sem Chrome o teste avisa e passa).
- ⏳ `check_curves_rendered` (precisa de gravação de vídeo + ffmpeg) fica para depois.
