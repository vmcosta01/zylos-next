Arquivos desta pasta copiados sem mudança de QwenLM/Qwen-MM-Plugins
(https://github.com/QwenLM/Qwen-MM-Plugins, commit eea016154bf6e85a9a2d45331e7ae4e786a412c1),
licença Apache-2.0 (ver LICENSE): src/shared/__init__.py, src/shared/env.py e, de
src/capabilities/nifti/qwen_mm_plugins_nifti/, renderers/nifti.py e metadata.py. O adaptador
refaz os pacotes (`shared`, `qwen_mm_plugins_nifti`) com `__init__` vazios antes de importar.
Usados só para gravar o comportamento do original (F39.109, lote 3); o porte Rust será o plugin
`qwen-mm-nifti` do sandbox (próximo PR).
