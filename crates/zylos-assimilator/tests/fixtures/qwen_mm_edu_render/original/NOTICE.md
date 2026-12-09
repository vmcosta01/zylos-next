Arquivos desta pasta copiados sem mudança de QwenLM/Qwen-MM-Plugins
(https://github.com/QwenLM/Qwen-MM-Plugins, commit eea016154bf6e85a9a2d45331e7ae4e786a412c1),
licença Apache-2.0 (ver LICENSE): de src/capabilities/edu-agent/skill/scripts/, `_shared.py`,
`_render.py`, `env_config.py` e os 4 checks que medem a página renderizada no Chrome
(scene_fit, render_overlap, smooth_curve_render, circuit_closed). Usados só para gravar o
comportamento do original (F39.109, lote 9); o porte Rust é o plugin `qwen-mm-edu-render` do
sandbox, e a medição no navegador fica com o zylos-browser.
