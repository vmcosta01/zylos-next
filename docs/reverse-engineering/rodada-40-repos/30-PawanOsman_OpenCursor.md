## PawanOsman/OpenCursor (b78b8e5, TypeScript/Electron+React, MIT)
**O que é:** Agente de código aberto em duas formas (extensão VS Code e app Electron) com o mesmo núcleo; traz seu próprio modelo (conta OAuth, chave ou local).
**Como funciona:**
- `packages/core/src/agent/loop.ts`, `backgroundTasks.ts`: laço com subagentes e agentes destacados que sobrevivem ao fim da execução.
- `packages/core/src/agent/provider.ts` + `agent/oauth/` + `providerLimits.ts`: 25+ provedores via OAuth (claude-code, codex, antigravity, kiro), pool de chaves com troca automática, reserva de tokens de saída.
- `apps/desktop/src/guard.ts`, `browserPolicy.ts`, `runtimeIntegrity.ts`: caminhos confinados por realpath, política de URLs, conferência sha512 do runtime antes de carregá-lo em processo elevado.
**Ideias novas para o zylos:**
- Interruptor de "busca sem progresso": detecta rodadas de busca sem evidência nova e força o fechamento — `agent/retrievalProgress.ts`. Estende 32.3/52.5.
- Compressão de contexto incremental com resumo prefixado e checkpoint revalidado — `agent/contextState.ts`. Estende 44.5/44.6.
- Conferir integridade do runtime antes de rodar com privilégio — estende 17.10/35.4.
**Veredito:** garimpar.
