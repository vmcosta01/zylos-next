Arquivos desta pasta copiados de QwenLM/Qwen-MM-Plugins
(https://github.com/QwenLM/Qwen-MM-Plugins, commit eea016154bf6e85a9a2d45331e7ae4e786a412c1),
licença Apache-2.0 (ver LICENSE), sem mudança de conteúdo. Única mudança: o arquivo
`src/capabilities/core/qwen_mm_plugins_core/renderers/__init__.py` foi salvo com o nome
`renderers__init__.py`, porque o assimilador copia os arquivos soltos numa pasta só; o
adaptador refaz os pacotes `shared` e `qwen_mm_plugins_core` antes de importar. Usados só para
gravar o comportamento do original (F39.109, lote 2); o porte Rust será o plugin
`qwen-mm-core` do sandbox (próximo PR).
