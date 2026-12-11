## KevRojo/Dulus (efb4cdb, Python, GPLv3)
**O que é:** Runtime de agente de terminal independente de provedor (40+ integrações), com memória, MCP, plugins, skills, subagentes e voz; núcleo aberto do app desktop Dulus.
**Como funciona:**
- `tool_registry.py`: `ToolDef` com `read_only`/`concurrent_safe`/`display_only`; saída longa truncada e salva em arquivo com ponteiro.
- `agent.py`/`compaction.py`: compactação em duas camadas (corte por regras + resumo pelo modelo a 70% da janela).
- `memory/context.py`, `memory/vector_search.py`, `memory/scan.py`: busca híbrida palavra-chave + TF-IDF sem dependências; aviso de "memória tem N dias, confira".
**Ideias novas para o zylos:**
- Ferramentas `display_only`: a saída vai só para a tela, nunca volta ao modelo — estende 25.2/44.7.
- Aviso automático de idade da memória — estende 42.13.
- Já coberto: saída longa em arquivo com ponteiro (44.2/44.8), skill em subagente (37.13).
**Veredito:** garimpar (fraco).
