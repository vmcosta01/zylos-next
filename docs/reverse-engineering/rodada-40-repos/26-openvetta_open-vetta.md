## openvetta/open-vetta (129b044, TypeScript/Bun + Electron + Swift + Kotlin + Go, Apache-2.0)
**O que é:** Lado cliente aberto do agente desktop Vetta: app Electron, CLI, SDK/RPC, plugins e temas, apps de celular e gateway de mensageiros; tem uma "versão leve" sem servidor obrigatório.
**Como funciona:**
- `packages/runtime-core`, `runtime-mcp`, `runtime-storage`: núcleo genérico com admissão de turno, geração imutável por turno e persistência por portas.
- `apps/desktop` + `packages/capability-sdk`/`capability-runtime`: IPC fino, plugins via Module Federation, modelo de capacidades/permissões, temas por SDK.
- `scripts/quality/check-package-boundaries.mjs`, `check-coding-agent-architecture.mjs`, `scripts/release/release-preflight.mjs`: limites de arquitetura testados no CI e pré-voo de release com rollback de tag.
**Ideias novas para o zylos:**
- Regras de arquitetura (quem pode depender de quem) checadas por script no CI — estende 13.5/38.1.
- Pré-voo de release com rollback de tag — estende 26.9.
- Já coberto: skills com roteador (44.9/F51), plugins com permissões (F41).
**Veredito:** garimpar (fraco).
