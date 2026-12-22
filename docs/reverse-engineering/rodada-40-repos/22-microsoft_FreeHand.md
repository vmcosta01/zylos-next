## microsoft/FreeHand (67a9683, Python + JS/Electron, MIT)
**O que é:** Harness mínimo da Microsoft: ~200 palavras de prompt, uma única ferramenta `bash` e o modelo controla o próprio contexto; diz bater Codex/Claude Code/Gemini CLI em 5 benchmarks.
**Como funciona:**
- `src/freehand/runtime/agent.py`: laço só com a biblioteca padrão, sem sandbox nem aprovação.
- `src/freehand/runtime/calltrace.py`: registro sem perda de cada chamada (blobs por SHA-256 + requests.jsonl) que reconstrói exatamente o que foi enviado/recebido.
- `src/freehand/session.py`, `mcp.py`, `daemon.py`: confiança na pasta antes de carregar AGENTS.md/skills; MCP chamado via bash (não vira ferramenta); daemon troca de versão só quando ocioso.
**Ideias novas para o zylos:**
- Rastro sem perda com blobs deduplicados e reconstrução exata do pedido — estende 14.6/44.7.
- Título automático e sugestão de próxima mensagem fora da conversa principal (sem cobrar duas vezes) — novo para o cockpit.
- Gancho `pre_bash` que só o usuário configura (nunca o repositório) — estende 37.3.
- Modo "harness mínimo" como baseline nos benchmarks do zylos (medir se nossas camadas ajudam) — estende F25/F36.
**Veredito:** garimpar (forte pelo baseline mínimo).
