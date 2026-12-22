## croffasia/itsaplan (14640a3, TypeScript/Bun, AGPL-3.0; runner Apache-2.0)
**O que é:** Gerenciador de projetos auto-hospedado onde agentes de IA pegam issues como membros da equipe, por execuções internas (Mastra) ou CLIs externas (Claude Code, Codex).
**Como funciona:**
- `apps/api/src/mcp/dispatch.ts` + `server.ts`: o servidor MCP não reimplementa nada; cada chamada é repassada às rotas HTTP reais (loopback) com escopo por projeto; resultado compacto com `view: "full"` sob demanda (`mcp/compact.ts`).
- `packages/runner/src/execute.ts` + `presets.ts`: roda Claude Code/Codex por stdin com presets, grupo de processos próprio, timeout, e guarda `session_id` para retomar.
- `packages/agent-tools/src/registry.ts` + `tools/*/verify.ts`: cada integração tem um verificador de credencial grátis antes de salvar; `model-pricing.ts` + `scripts/update-model-prices.ts` atualizam preços toda semana (models.dev).
**Ideias novas para o zylos:**
- MCP gerado como espelho da API HTTP (uma fonte de verdade, sem duplicar lógica) — estende F27A.
- Resultado de ferramenta compacto por padrão, completo sob pedido — estende 44.1/44.4.
- Verificador de credencial por integração antes de salvar — estende 28.10.
- Tabela de preços de modelos atualizada automaticamente — estende 44.7/F52.
**Veredito:** garimpar.
