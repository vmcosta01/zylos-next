Este plugin é um porte para Rust de partes do QwenLM/Qwen-MM-Plugins
(https://github.com/QwenLM/Qwen-MM-Plugins, commit eea016154bf6e85a9a2d45331e7ae4e786a412c1),
licença Apache-2.0 (ver LICENSE). Arquivos de origem: de
src/capabilities/omni-video2note/qwen_mm_plugins_omni_video2note/pipeline/, schemas.py,
note_builder.py, model_gateway.py (partes puras), media.py, frame_selection.py,
image_quality.py e rendering.py (funções de tempo, duplicata e rótulos); de src/shared/,
api_omni.py (extract_json) e video.py (parse_time). Todos foram modificados: reescritos em
Rust para o zylos (F39.109, lote 8), com a equivalência conferida pelo portão do
zylos-assimilator contra gravações do original.

`src/difflib.rs` porta o SequenceMatcher do difflib do CPython 3.13 (Python Software
Foundation License), usado por `_deduplicate_events`.
