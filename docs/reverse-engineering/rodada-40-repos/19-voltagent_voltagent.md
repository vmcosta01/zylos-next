## voltagent/voltagent (067b472, TypeScript, MIT)
**O que é:** Framework TypeScript para criar e orquestrar agentes (memória, ferramentas, workflows, MCP, A2A, observabilidade), com console na nuvem VoltOps.
**Como funciona:**
- `packages/core/src/agent/agent.ts`: ferramentas tipadas (Zod), guardrails, middlewares, subagentes, `OperationContext` (span, abort, memória), sobre o AI SDK da Vercel.
- `packages/core/src/workflow/` (`chain.ts`, `suspend-controller.ts`): workflows declarativos (`andThen`, `andAgent`, `andGuardrail`) com suspender/retomar durável.
- `packages/server-hono/src/app-factory.ts`: REST/SSE por agente, MCP (`/mcp/:id/mcp`) e A2A (`/.well-known/:id/agent-card.json`).
**Ideias novas para o zylos:**
- Guardrails de entrada/saída plugáveis com padrões prontos (PII, injeção) — `agent/guardrails/defaults.ts`. Estende 14.7/32.1.
- Stream retomável por conversa (`/stream/:id`) — `resumable-streams/src/chat-session.ts`. Estende 43.10/46.3.
- Saída com esquema mantendo chamada de ferramentas — estende 37.10.
- Cartão A2A por agente — verificar se o zylos já expõe.
**Veredito:** garimpar (fraco; zylos já cobre a maior parte).
