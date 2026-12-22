## langbot-app/LangBot (ac9c57c, Python/React, Apache-2.0)
**O que é:** Plataforma de bots de mensageiros com LLM: backend Quart, WebUI, SDK de plugins e runtimes separados (`langbot-plugin`). QQ, WeChat, Telegram, Discord, Slack etc., com pipelines, agentes, workflows e RAG.
**Como funciona por dentro:**
- `src/langbot/pkg/pipeline/`: cadeia controller → pipelinemgr → handlers/chat com concorrência global e por sessão.
- `sdk/src/langbot_plugin/runtime/io/handler.py`: RPC bidirecional (stdio/WebSocket) com vínculo imutável de instalação (instância, workspace, geração, uuid, revisão, digest do artefato); ações fora do enum proibidas; backpressure com ACK e limites por quadro (1 MiB/8 MiB, 8 quadros sem ACK).
- `sdk/src/langbot_plugin/runtime/plugin/mgr.py`: workers dedicados ou compartilhados, pool por digest, ambientes de dependência imutáveis em `environments/sha256/<digest>`, circuit breaker de reinício.
- `sdk/src/langbot_plugin/box/runtime.py`: sandbox Docker/nsjail/E2B, artefatos de skill montados só leitura por digest.
- `src/langbot/pkg/api/application/service_operations.py`: catálogo único versionado de operações consumido por HTTP, MCP, plugins e workflows.
**Ideias que o zylos ainda NÃO tem:**
- Reconciliação de estado desejado dos workers de plugin com geração/fencing e ambiente imutável por digest — `runtime/plugin/mgr.py`. Estende F17/F41.
- Catálogo tipado único de operações (id, permissão, risco, exposição) que gera MCP, API e SDK — `service_operations.py` + `scripts/build/generate_plugin_workspace_api.py`. Estende F27A.
- Skill fixada por execução (versão travada num ledger, não muda após reinício) — `skill_store.py`, `dev-docs/SKILL_PERSISTENCE.md`. Estende F41/51.4.
- Backpressure com ACK no RPC de plugins — `handler.py`. Novo vs 46.3.
**Veredito:** garimpar.
