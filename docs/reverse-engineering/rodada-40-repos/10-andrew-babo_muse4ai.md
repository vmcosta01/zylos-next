## andrew-babo/muse4ai (00b898b, TypeScript/Electron, MIT)
**O que é:** App desktop que transforma contas Muse em "funcionários de IA" com identidade, memória e skills persistentes, controláveis por MCP, REST e CLI.
**Como funciona:**
- `desktop/src/main/employee/` + `shared/employee/plan.ts`: cada funcionário é um perfil de arquivos (`IDENTITY.md`, `SOUL.md`, `MEMORY.md`); troca de conta em 7 passos com backup, verificação SHA-256 após escrever e desfazer.
- `desktop/src/main/api/mcp.ts` + `shared/api/scope.ts`: servidor MCP sem estado, 33+ ferramentas, escopos `read ⊂ generate ⊂ staff`; chaves guardadas só como SHA-256; idempotência por `request_id`.
- `desktop/src/main/execution.ts`: saúde do canal HTTP por conta (janela de falhas, sondas) com queda para o caminho pela interface; leases no coordenador.
**Ideias novas para o zylos:**
- Identidade de bot como arquivos editáveis com snapshot por hash, leitura de volta e desfazer — estende F22/34.20.
- Lista de ferramentas filtrada pelo escopo da chave (o agente só vê o que pode chamar) — estende 14.2/16.6.
- Leases unificados por conta (job, login, proxy no mesmo mapa de travas) — estende 32.10.
- Canal direto com queda automática para automação de interface quando a API falha — novo.
**Veredito:** garimpar.
