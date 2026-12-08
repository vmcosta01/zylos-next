As funções JavaScript em `pagina.rs` (constantes de texto) foram extraídas sem mudança dos drivers Node de
src/capabilities/edu-agent/skill/scripts/ (check_scene_fit.py, check_render_overlap.py,
check_smooth_curve_render.py, check_circuit_closed.py e, no lote 9c, check_curves_rendered.py) do QwenLM/Qwen-MM-Plugins
(https://github.com/QwenLM/Qwen-MM-Plugins, commit eea016154bf6e85a9a2d45331e7ae4e786a412c1),
Copyright Alibaba Cloud / Qwen team, licença Apache-2.0 (texto em
crates/zylos-sandbox/plugins/qwen-mm-edu-render/LICENSE). Cada uma é a função que o puppeteer
passava ao `page.evaluate`; o zylos a roda pelo próprio navegador (`../edu_render.rs`, um porte
modificado do driver Node para Rust, F39.109 lotes 9 e 9c).
