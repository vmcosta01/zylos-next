## trailhq/Trail-Code (d8a59c1, TypeScript, MIT)
**O que é:** CLI que dá aos agentes de código um mapa do código (grafo tree-sitter) e "aprendizados" salvos das conversas, para gastar menos contexto e não esquecer decisões.
**Como funciona:**
- `src/graph/wasm-runtime.ts` + `generic.ts`: 24+ linguagens via web-tree-sitter; grafo de símbolos/chamadas em `graft/.graph/wiring.json`.
- `src/ask/graphrank.ts` + `src/context/savings.ts` + `check.ts`: busca lexical+grafo com orçamento de tokens, "tokens economizados" medidos contra ler o arquivo inteiro; grafo atualizado por mtime/hash (~50 ms) antes de cada consulta.
- `src/skills/save-gate.ts` + `receipts.ts`: gancho PreToolUse que só deixa salvar aprendizado com recibo (linha do transcrito por offset+sha, inode conferido).
**Ideias novas para o zylos:**
- Atualização barata do mapa de código antes de cada consulta — estende 38.5/38.6.
- Recibo anti-falsificação para salvar memória/skill (prova de que veio da conversa) — estende 35.1/35.4.
- Aprendizados como Markdown versionado no repositório (conflito vira PR) — estende 34.20/33.2.
- Listas `RISKY_FLAG`/`RISKY_ENV` (`src/skills/risk-delta.ts`) — estende 34.1.
- Medir "tokens economizados" por consulta — estende F52.
**Veredito:** garimpar (forte).
