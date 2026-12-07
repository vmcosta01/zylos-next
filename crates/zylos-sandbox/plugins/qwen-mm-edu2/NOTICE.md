Este plugin é um porte para Rust de partes do QwenLM/Qwen-MM-Plugins
(https://github.com/QwenLM/Qwen-MM-Plugins, commit eea016154bf6e85a9a2d45331e7ae4e786a412c1),
Copyright Alibaba Cloud / Qwen team, licença Apache-2.0 (texto em LICENSE).

Arquivos de origem: src/capabilities/edu-agent/skill/scripts/_shared.py e 5 scripts check_*.py de texto (splint_orientation, smooth_curve, svg_arrow, svg_label_on_figure, geometry_verification).

Modificações: reescrito em Rust para o zylos (F39.109); a equivalência com o original é
conferida pelo portão do zylos-assimilator contra a gravação em
crates/zylos-assimilator/tests/fixtures/qwen_mm_edu2/.

`src/html.rs` (compartilhado com o qwen-mm-edu3) porta para Rust o `html.unescape` do CPython (Lib/html/__init__.py, Python Software Foundation License 2.0); a tabela de entidades foi gerada de `html.entities.html5`. Arquivo modificado em relação ao original.
