Este plugin é um porte para Rust de partes do QwenLM/Qwen-MM-Plugins
(https://github.com/QwenLM/Qwen-MM-Plugins, commit eea016154bf6e85a9a2d45331e7ae4e786a412c1),
Copyright Alibaba Cloud / Qwen team, licença Apache-2.0 (texto em LICENSE).

Arquivos de origem: src/capabilities/edu-agent/skill/scripts/_shared.py e os 4 scripts que medem
a página renderizada no Chrome (check_scene_fit.py, check_render_overlap.py,
check_smooth_curve_render.py, check_circuit_closed.py). O plugin porta a lógica em volta da
medição (leitura do resultado, regras, mensagens e, no circuit_closed, a checagem estática); o
JavaScript que mede dentro da página é executado pelo navegador do zylos.

Modificações: reescrito em Rust para o zylos (F39.109, lote 9); a equivalência com o original é
conferida pelo portão do zylos-assimilator contra a gravação em
crates/zylos-assimilator/tests/fixtures/qwen_mm_edu_render/.
