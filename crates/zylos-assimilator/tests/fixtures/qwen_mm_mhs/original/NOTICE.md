Arquivos desta pasta copiados sem mudança de QwenLM/Qwen-MM-Plugins
(https://github.com/QwenLM/Qwen-MM-Plugins, commit eea016154bf6e85a9a2d45331e7ae4e786a412c1),
licença Apache-2.0 (ver LICENSE): src/shared/{__init__,env,content}.py e, de
src/capabilities/mhs/qwen_mm_plugins_mhs/, protocol.py, config.py e http_client.py. O adaptador
refaz os pacotes com `__init__` vazios antes de importar. Usados só para gravar o comportamento
do original (F39.109, lote 4); o porte Rust fica em crates/zylos-sandbox/plugins/qwen-mm-mhs.
