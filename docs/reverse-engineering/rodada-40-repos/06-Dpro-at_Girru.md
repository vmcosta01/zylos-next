## Dpro-at/Girru (a5e3045, 2026-12-08, TypeScript/Python, MIT)
**O que é:** "Agent OS" local-first: área de trabalho desktop (Electron/Next.js) com agentes, memória local unificada, 33 canais de mensagem e apps por loja.
**Como funciona por dentro:**
- `packages/backend/src/agent/`: laço próprio com adaptadores por provedor (Ollama, LM Studio) e `execution/subscription-turn.ts` reusando assinaturas Claude/Codex sem chave de API.
- Memória com busca híbrida (`qwen3-embedding:0.6b`), índice em segundo plano, gate de latência nos testes (250/100 ms) — `MEMORY.md`, `scripts/memory-baseline/latency.mjs`.
- ~45 skills em `packages/backend/skills/`, cada uma com `references/runtime-contract.md` e `acceptance.md`.
- `packages/mcp-server/src/index.ts`: servidor MCP stdio para Claude Code/Codex lerem a memória; `skills/computer-discovery/SKILL.md` importa memórias/CLAUDE.md/skills/MCP/SSH deixados por outros agentes na máquina, com aprovação por item.
- Avatares 2D com visemas e lip-sync (Rhubarb), TTS/STT locais; gitleaks no CI com allowlist justificada.
**Ideias que o zylos ainda NÃO tem:**
- Skill com contrato de execução e critério de aceite dentro do pacote — `skills/*/references/`. Estende F51/37.12.
- Gate de latência da memória no CI (falha se passar de 250/100 ms) — `scripts/memory-baseline/latency.mjs`. Novo para F22.
- Descoberta de artefatos de outros agentes na máquina (memórias, MCP, SSH, tokens de design, bancos) com importação aprovada item a item — `skills/computer-discovery/SKILL.md`. Vai além de 37.2.
- Avatar falante a partir de um vídeo (visemas extraídos) — `skills/avatar-designer/`. Novo, baixa prioridade.
**Veredito:** garimpar.
