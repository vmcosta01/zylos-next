## agent-infra/sandbox (7f1afaf, 2026-09-14, TypeScript + Python SDK, Apache-2.0)
**O que é:** "AIO Sandbox": sandbox de agentes num único container Docker (navegador + shell + arquivos + Jupyter + VSCode + MCP), com SDKs gerados em JS/Python/Go e uma CLI de avaliação.
**Como funciona por dentro:**
- `sdk/js/src/api/resources/*`: API REST v1 por recurso: shell (sessões/exec/wait), file (read/write/grep/glob/str_replace/watch), browser (páginas, abas, cookies, rede, estado, captcha), code/jupyter/nodejs, mcp, proxy, skills, sandbox.
- `sdk/js/src/api/resources/sandbox/client/*` (`observeStart/observeLive/observeReports`, `registerHook`): daemon observa cgroup/disco/processos em modo guardrail|capture, com relatórios e hooks de ciclo de vida (shutdown).
- `evaluation/agent_loop.py`: laço de agente que chama ferramentas via MCP medindo duração por ferramenta; datasets em `evaluation/dataset/`.
- `website/docs/en/daemon/architecture.md`: `aiod` binário estático que sonda dependências e expõe `/v1/capabilities` e `aiod doctor`; rota devolve 503 quando falta a capacidade.
**Ideias que o zylos ainda NÃO tem:**
- Telemetria de recursos do sandbox consultável (cgroup/disco/top processos ao vivo + relatório) — `observe*.ts`. Estende F17/F14.
- Hooks de ciclo de vida registráveis (shutdown, prioridade, timeout) — `registerHook.ts`. Estende F17/F20.
- Capacidades declaradas com sonda + 503 por rota — `GET /v1/capabilities`. Vai além de 17.8 (doutor).
- Detectar/esperar CAPTCHA como ferramenta e salvar/carregar estado do navegador — `browserCaptcha/detect.ts`, `browserState/save.ts`. Cookies já cobertos em 32.14.
- Sessão de código com estado entre chamadas (`session_id` stateful) — `code_execute_response.py`. F17/F30 hoje são de uma vez só.
**Veredito:** garimpar.
