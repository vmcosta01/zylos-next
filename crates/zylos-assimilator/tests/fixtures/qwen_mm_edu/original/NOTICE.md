Arquivos desta pasta copiados sem mudança de QwenLM/Qwen-MM-Plugins
(https://github.com/QwenLM/Qwen-MM-Plugins, commit eea016154bf6e85a9a2d45331e7ae4e786a412c1),
licença Apache-2.0 (ver LICENSE): de src/capabilities/edu-agent/skill/scripts/, `_shared.py` e
10 scripts `check_*.py` que só usam expressões regulares sobre os arquivos do projeto (os que
renderizam com Chromium ficam de fora). Usados só para gravar o comportamento do original
(F39.109, lote 5); o porte Rust é o plugin `qwen-mm-edu` do sandbox.
