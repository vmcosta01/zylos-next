Este plugin é um porte para Rust de partes do QwenLM/Qwen-MM-Plugins
(https://github.com/QwenLM/Qwen-MM-Plugins, commit eea016154bf6e85a9a2d45331e7ae4e786a412c1),
Copyright Alibaba Cloud / Qwen team, licença Apache-2.0 (texto em LICENSE).

Arquivos de origem: src/shared/image.py (norm_to_pixel, budget_to_pixels, smart_resize),
src/shared/video.py (parse_time, format_timestamp, compute_dynamic_fps) e
src/capabilities/api/qwen_mm_plugins_api/vl/grounding.py (parse_grounding).

Modificações: reescrito em Rust para o zylos (F39.109); a equivalência com o original é
conferida pelo portão do zylos-assimilator contra a gravação em
crates/zylos-assimilator/tests/fixtures/qwen_mm_shared/.
