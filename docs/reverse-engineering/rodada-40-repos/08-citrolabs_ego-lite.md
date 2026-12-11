## citrolabs/ego-lite (aa6659c, TypeScript, MIT)
**O que é:** Navegador Chromium próprio para agentes com harness Node.js sobre CDP (`ego-browser`): snapshot com refs, "TaskSpaces" isolados e scripts JS via heredoc, mais uma skill de agente.
**Como funciona:**
- `package/ego-browser/src/browser-runtime.ts`: transporte CDP com sessões em cache, auto-attach de iframes de outra origem, fila de eventos e rastreio de rede/diálogos.
- `package/ego-browser/src/page-ref-registry.ts` + `page-ledger.ts`: refs `@N` ligadas a frame/documento/nó, invalidadas quando o documento muda; fusão de snapshots parciais.
- `package/ego-browser/src/ego-errors.ts`: traduz códigos nativos (ex. `EGO_TASK_SPACE_USER_IN_CONTROL`) em paradas duras com orientação.
**Ideias novas para o zylos:**
- Refs de página com invalidação por documento — estende 34.24.
- "Humano assumiu o controle" como parada dura do agente — estende F14.7/32.1.
- Guia do agente gerado por plataforma com limite de caracteres (`render-guide.mjs`) — estende 44.9.
**Veredito:** garimpar.
