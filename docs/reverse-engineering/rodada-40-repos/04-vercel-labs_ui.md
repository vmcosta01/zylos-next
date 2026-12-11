## vercel-labs/ui (1237923, 2026-12-10, TypeScript)
**O que é:** ui-sdk: biblioteca de comportamentos de UI sem estilo (foco, teclado, seleção, popups, ARIA) com adaptadores React/Vue/Svelte/Solid/Web Components/Angular. Inclui kit de testes que valida componentes contra padrões WAI-ARIA e camada para agentes operarem a interface (`snapshot`/`act`).
**Como funciona por dentro:**
- `packages/core/src/foundation/kernel/primitive.ts`: `definePrimitive` junta opções, estado, comportamentos e partes; adaptadores só mapeiam atributos.
- `packages/core/src/foundation/popups/popup.ts`: uma camada única para todos os popups (foco de retorno, top layer, dispensa, modal, posicionamento próprio).
- `packages/core/src/testing/check-pattern.ts`, `check-server.ts`, `check-direction.ts`: valida DOM contra padrões APG (papéis, estados, teclas), SSR sem DOM/relógio e simetria RTL.
- `packages/core/src/page/agent/agent.ts` + `benchmarks/agent/harness/bench.mjs`: agente opera a página por ferramentas próprias; benchmark contra Base UI/Ark/Reka/Bits com Claude Code dirigindo o navegador.
- `scripts/affected-specs.mjs`: escolhe testes afetados pelo grafo de imports.
**Ideias que o zylos ainda NÃO tem:**
- Kit de testes de padrão WAI-ARIA (setas, tab, typeahead, referências ARIA pendentes) — `check-pattern.ts`. Estende 23.4/F26 (hoje axe/contraste).
- A página expõe ferramentas próprias para o agente (`createAgent`) e benchmark "ferramentas da página vs árvore de acessibilidade" (chamadas, tokens, custo) — `benchmarks/agent/harness/task.mjs`. Novo para o cockpit e F25.
- Revisão por especialista com "última revisão por commit" e decisões registradas para não reabrir — `.agents/skills/ui-sdk-expert-review/`. Complementa F50.
- Testes afetados por grafo de imports — `affected-specs.mjs`. Ver 38.6 (raio de impacto).
**Veredito:** garimpar.
