Este plugin é um porte para Rust de partes do QwenLM/Qwen-MM-Plugins
(https://github.com/QwenLM/Qwen-MM-Plugins, commit eea016154bf6e85a9a2d45331e7ae4e786a412c1),
Copyright Alibaba Cloud / Qwen team, licença Apache-2.0 (texto em LICENSE).

Arquivos de origem: src/capabilities/edu-agent/skill/scripts/_shared.py e 15 scripts check_*.py de texto (caption_position, caption_safe_zone, caption_size, cjk_font, composition_root_id, frac_unrendered, katex_escaping, no_hidden_content, root_compositions, scene_layout, scene_overflow, svg_height_bound, svg_label_overlap, svg_node_graph, svg_transform_anim).

Modificações: reescrito em Rust para o zylos (F39.109); a equivalência com o original é
conferida pelo portão do zylos-assimilator contra a gravação em
crates/zylos-assimilator/tests/fixtures/qwen_mm_edu3/.

`src/html.rs` porta para Rust o `html.unescape` do CPython (Lib/html/__init__.py, Python Software Foundation License 2.0); a tabela de entidades foi gerada de `html.entities.html5`. Arquivo modificado em relação ao original.
