Arquivos desta pasta copiados sem mudança de QwenLM/Qwen-MM-Plugins
(https://github.com/QwenLM/Qwen-MM-Plugins, commit eea016154bf6e85a9a2d45331e7ae4e786a412c1),
licença Apache-2.0 (ver LICENSE): de src/shared/, `__init__.py` (aqui `shared_init.py`),
api_omni.py, api_openai.py, dashscope_upload.py, env.py, syscmd.py e video.py; de
src/capabilities/omni-video2note/qwen_mm_plugins_omni_video2note/pipeline/, schemas.py,
note_builder.py, model_gateway.py, media.py, frame_selection.py, image_quality.py, rendering.py,
config.py, omni_client.py e artifacts.py. O adaptador refaz os pacotes com `__init__` vazios
antes de importar. Usados só para gravar o comportamento das partes puras do original (F39.109,
lote 8: omni-video2note); o porte Rust fica em crates/zylos-sandbox/plugins/qwen-mm-video2note.
