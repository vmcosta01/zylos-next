# Hermes Agent: relatório factual de engenharia reversa (lente de repositório)

> Alvo: `github.com/NousResearch/hermes-agent` @ `1cfadcf0cce07da8d8de3fc18c5cd65c0832c6a5` (commit de 2026-12-01 15:54:25 -0800).
> Clone lido: `C:/Users/<usuario>/espectro-repos/hermes-agent` (git `--depth 1`, somente leitura; nenhum código do alvo foi executado).
> Os caminhos abaixo são relativos à raiz do clone. "(só doc)" quer dizer que a afirmação vem de README, AGENTS.md ou docstring e não foi conferida no código que a implementa. `[NÃO-VERIFICADO]` quer dizer que não foi conferida.
> Escopo: só descrição. Não há comparação com nenhum outro sistema.

## 1. Identificação

| item | valor | fonte |
|---|---|---|
| Nome | `hermes-agent` (pacote Python e workspace pnpm). O app desktop se chama `hermes` | `pyproject.toml` (`[project]`), `package.json`, `apps/desktop/package.json` |
| Versão | `0.0.0` em `pyproject.toml` e `apps/desktop/package.json`; `1.0.0` no `package.json` raiz. Não há número de release único no código | idem |
| Descrição declarada | "The self-improving AI agent — creates skills from experience, improves them during use, and runs anywhere" | `pyproject.toml` |
| Licença | MIT, "Copyright (c) 2025 Nous Research" | `LICENSE`, `pyproject.toml` (`license = "MIT"`) |
| Organização | Nous Research | `LICENSE`, `pyproject.toml` (`authors`) |
| Python | `requires-python = ">=3.11,<3.15"`. O comentário diz que só 3.14 é suportado e que a faixa existe para instalações antigas atravessarem o update. As dependências do núcleo têm o marcador `python_version >= '3.14'` | `pyproject.toml` (linhas 6-11 e bloco `dependencies`) |
| Linguagens | Python (núcleo), TypeScript/TSX (TUI, desktop, dashboard web), Rust (só o instalador Tauri: o único `Cargo.toml` é `apps/bootstrap-installer/src-tauri/Cargo.toml`) | `git ls-files` (medido) |
| Tamanho | 28.376 arquivos versionados. Por extensão: 13.239 `.py`, 4.205 `.ts`, 3.003 `.yaml`, 1.656 `.tsx`, 1.554 `.md`. Por diretório: tests 9.685, apps 5.275, contributors 3.335, plugin-catalog 2.789, hermes_cli 941, optional-skills 820, website 781, ui-tui 680, agent 519, plugins 481, gateway 441 | `git ls-files` (medido) |
| Entradas (console scripts) | `hermes = "hermes_cli.main:main"`, `hermes-agent = "agent.legacy_cli:main"`, `hermes-acp = "acp_adapter.entry:main"` | `pyproject.toml` (`[project.scripts]`) |
| Distribuição | Construir wheel/sdist é bloqueado fora de build Nix (`HERMES_NIX_BUILD=1`). A docstring diz que pip/PyPI e Homebrew deixaram de ser suportados e que a distribuição é por instalador shell, imagem Docker ou Nix | `setup.py` (docstring e `_BLOCK_MESSAGE`) |
| Histórico | clone raso, 1 commit visível; não dá para medir cadência pelo git | `git log` (medido) |

## 2. Propósito e público

- Propósito declarado: agente pessoal "self-improving" com "built-in learning loop". Cria skills a partir da experiência, melhora-as no uso, se lembra de persistir conhecimento, busca nas conversas passadas e modela o usuário entre sessões. Roda em VPS, cluster de GPU ou infraestrutura serverless e pode ser usado pelo Telegram enquanto trabalha numa VM (só doc: `README.md`, parágrafo inicial).
- Definição interna: "a personal AI agent that runs one agent core across a CLI, a TUI, an Electron desktop app, a web dashboard, ACP editors and a messaging gateway (25+ platform plugins)", estendido "through plugins and skills, not by growing the core" (`AGENTS.md`, "What Hermes Is").
- Modelo de confiança: "single-tenant personal agent" (`SECURITY.md` §2). Perfis sob o mesmo usuário do SO não são tenants (`SECURITY.md` §2.6, regra 4).
- Público adicional explícito: pesquisa em modelos de tool-calling, via geração de trajetórias em lote (`batch_runner.py`) e compressão de trajetórias para treino (`trajectory_compressor.py`).
- Documentação em inglês, chinês, urdu e espanhol (`README.zh-CN.md`, `README.ur-pk.md`, `README.es.md`); i18n de runtime em `locales/`.

## 3. Arquitetura e stack

### 3.1 Núcleo e entradas
- `run_agent.py`: fachada `AIAgent`; o loop de turno mora em `agent/turn_*.py` (`AGENTS.md`, "Project Structure").
- `cli.py`: `HermesCLI` (REPL e despacho de slash commands) mais mixins em `hermes_cli/cli_*_mixin.py` (`AGENTS.md`).
- Convenção de pacote: `<stem>/__init__.py` é fachada com docstring que nomeia cada módulo; `<stem>/<topic>.py` tem o código. Limites ratchet: funções novas com CC <= 20, <= 300 linhas, aninhamento <= 6; arquivos <= 2.000 linhas (`AGENTS.md`, "Packages and Python shape"). As regras `HX0xx`/`PS-P0x` ficam em `scripts/code_health/config.py` (citado em `AGENTS.md`) [NÃO-VERIFICADO o conteúdo].
- Invariantes declaradas: o cache de prompt por conversa é "sacred" (nada muda o prefixo no meio da conversa, exceto a compressão) e o núcleo é uma "narrow waist" (capacidade nova vai para CLI+skill, ferramenta com `check_fn`, plugin ou MCP) (`AGENTS.md`). Mudar o prompt do sistema ou `tools[]` faz `tests/ci/test_prompt_surface.py` falhar até o snapshot ser regerado (`AGENTS.md`).

### 3.2 Pacotes principais (raiz)
| diretório | papel | fonte |
|---|---|---|
| `agent/` | loop, adaptadores de provedor (Anthropic, Bedrock, Azure...), clientes auxiliares, compressão de contexto (`context_compressor_*.py`, `conversation_compression_*.py`), curator de skills, revisão em background, subagentes (`agent/subagents/`), checkpoints (`agent/checkpoints/`) | `ls agent` (medido), docstrings |
| `hermes_cli/` | CLI `hermes`, config, perfis, servidor web do dashboard (`web_server.py`, `web_routers/`), comandos de plugin e MCP | `ls hermes_cli`, `web/AGENTS.md` |
| `tools/` | ferramentas do modelo, registro (`tools/registry.py`), cliente MCP (`tools/mcp/`), skills hub, browser, code execution | `ls tools` |
| `gateway/` | processo de mensageria: runner, autorização, pareamento de DM, hooks, relay, API server, "hosted rooms" | `ls gateway`, docstrings |
| `approval/` | portão de aprovação de comandos e de escritas | `approval/__init__.py` |
| `terminal_backends/` | backends de execução do `terminal()` | `terminal_backends/backends.py` |
| `persistence/` | contratos neutros de armazenamento ("22 repository protocols ... among 34 Protocol classes") e backend `persistence/sqlite/` | `persistence/__init__.py` |
| `plugins/` | plugins embutidos por tipo (platforms, model-providers, memory, computer_use, delegation, context_engine, image_gen, video_gen, web, browser, kanban...) | `ls plugins`, `plugins/AGENTS.md` |
| `plugin-catalog/` | catálogo curado de plugins externos (um YAML por entrada) | `plugin-catalog/README.md` |
| `cron/` | agendador e jobs | `ls cron`, `cron/AGENTS.md` |
| `pm/` | gerencia os ambientes Python e a política de dependências do próprio Hermes (não é gerenciador de pacotes para o usuário) | `pm/AGENTS.md` |
| `tui_gateway/` | backend JSON-RPC da TUI por IPC local | `SECURITY.md` §2.6 |
| `acp_adapter/` | servidor ACP para editores | `acp_adapter/server.py` |
| `hermes_platform/` | fatos da máquina e resolução de executáveis | `AGENTS.md` |
| `evals/` | harnesses A/B e probes com modelo real | `AGENTS.md`, `ls evals` |

### 3.3 Interfaces
- **CLI/REPL**: `hermes` (`pyproject.toml`). Os comandos `model`, `tools`, `config`, `gateway`, `setup`, `update` e `doctor` aparecem em `README.md` (só doc).
- **TUI**: Node/React com `@hermes/ink` (workspace) (`ui-tui/package.json`), falando JSON-RPC com `tui_gateway/` (`SECURITY.md` §2.6).
- **Dashboard web**: `hermes dashboard`; React 19 + Vite (`web/package.json`). A página de chat embute a TUI real por PTY: `hermes_cli/pty_bridge.py` + websocket `/api/pty` + xterm.js (`web/AGENTS.md`).
- **Desktop**: Electron 44.10.2 + React 19 + Vite (`apps/desktop/package.json`). O cliente JSON-RPC/WS é compartilhado com o dashboard em `apps/shared` (`web/AGENTS.md`).
- **Instalador**: app Tauri 2 em Rust (`apps/bootstrap-installer/package.json`; `apps/bootstrap-installer/src-tauri/src/*.rs`: `bootstrap.rs`, `powershell.rs`, `update.rs`...).
- **Editores/IDE**: ACP ("exposes Hermes Agent via the Agent Client Protocol", `acp_adapter/server.py`; entrada `hermes-acp`).
- **Mensageria**: gateway com 21 adaptadores em `plugins/platforms/` (a2a, bluebubbles, buzz, discord, email, google_chat, irc, line, matrix, mattermost, ntfy, photon, raft, signal, simplex, slack, sms, teams, telegram, whatsapp, whatsapp_cloud), mais adaptadores diretos em `gateway/platforms/` (`api_server.py`, `webhook.py`, `msgraph_webhook.py`) (medido). O "25+" de `AGENTS.md` é (só doc).
- **API HTTP compatível com OpenAI**: `/v1/chat/completions` e `/v1/responses` no adaptador API server (`gateway/platforms/api_server_openai_routes.py`).

### 3.4 Stack
- Python com as dependências diretas do núcleo em pin exato `==X.Y.Z` (ex.: `openai==2.54.0`, `httpx[socks]==0.28.1`, `rich==14.3.4`). O pin foi endurecido em 2026-05-12 após o worm "Mini Shai-Hulud"; dependências específicas de provedor vão para extras (`pyproject.toml`, comentário no bloco `dependencies`). `uv.lock` é versionado, com `[tool.uv] exclude-newer = "3 days"` (`pyproject.toml`, linha 715).
- Workspace Node/pnpm (`pnpm-workspace.yaml`, `pnpm-lock.yaml`), React 19.3.0 em TUI, web, desktop e instalador (`*/package.json`).
- SQLite com FTS5 para persistência (ver seção 6).
- Nix (`flake.nix`, `nix/`), Docker (`Dockerfile`, `docker-compose.yml`, `docker-compose.windows.yml`), `justfile`, `lefthook.yml`.

## 4. Funcionalidades principais

- **Ferramentas do agente** (`tools/`): terminal e processos (`process_registry*.py`), arquivos (`file_operations*.py`, `file_tools*.py`), browser (`browser_tool.py`, `browser_cdp_tool.py`, `browser_vault_tool.py`), memória (`memory_tool.py`), busca em sessões (`session_search_tool.py`), skills (`skill_manager_tool.py`), cron (`cronjob_tools.py`), kanban (`kanban_tools.py`), delegação (`delegate_task_tool.py`), geração de imagem (`image_generation_tool.py`), computer use (`computer_use_tool.py`), clarify (`clarify_tool.py`).
- **Programmatic Tool Calling**: o LLM escreve um script Python que chama ferramentas do Hermes por RPC, e só o stdout volta ao modelo. No backend local, usa um kernel persistente por conversa via socket Unix (TCP loopback no Windows) (`tools/code_execution_tool.py`, docstring; `tools/code_kernel.py`, `tools/code_kernel_remote.py`).
- **Aprendizado contínuo**:
  - Revisão em background: depois de um turno, `AIAgent.run_conversation` pode disparar uma thread que reexecuta o snapshot da conversa num `AIAgent` bifurcado e pergunta se alguma skill ou memória deve ser salva ou atualizada. Usa o mesmo prefixo de cache e um whitelist de ferramentas (`agent/background_review.py`, docstring).
  - Curator: manutenção de skills disparada por inatividade (sem daemon cron). Pode fixar, arquivar, consolidar ou fazer patch de skills; nunca apaga, só arquiva; skills fixadas ficam de fora (`agent/curator.py`, docstring).
- **Compressão de contexto**: dezenas de módulos (`agent/context_compressor_*.py`, `agent/conversation_compression_*.py`); comando `/compress` (só doc: `README.md`).
- **Checkpoints e rollback** do diretório de trabalho para `/rollback`, `/undo` e `hermes checkpoints` (`agent/checkpoints/__init__.py`).
- **Agendamento**: `cron/` (jobs, fila de entrega, runs perdidos, incidentes; `ls cron`), com entrega em plataformas de mensagem (só doc: `README.md`).
- **Kanban**: ferramentas (`tools/kanban_tools.py`), plugin com dashboard e unidade systemd (`plugins/kanban/dashboard`, `plugins/kanban/systemd`), observadores no gateway (`gateway/kanban_watchers*.py`).
- **Bot Mode** no desktop: cada bot é um perfil Hermes com uma única "forever-chat" canônica (`apps/desktop/src/AGENTS.md`, seção "Bot Mode"). As salas hospedadas no gateway têm log de eventos append-only (`gateway/hosted_rooms.py`).
- **Pesquisa**: execução em lote sobre dataset JSONL com pool de processos e `--resume` (`batch_runner.py`); compressão de trajetórias que preserva cabeça e cauda e não separa pares tool_call/tool_response (`trajectory_compressor.py`).
- **Importação de outros agentes** (OpenClaw, Claude Code, Codex CLI, Cursor) via plugin `agent-importers` e `hermes import-agent` (só doc: `README.md`, seção "Migrating"). O código do plugin não está neste repositório [NÃO-VERIFICADO].
- **Nous Portal / Tool Gateway**: uma assinatura cobre modelos e ferramentas (só doc: `README.md`). Há código de gateway de ferramenta gerenciado em `tools/managed_tool_gateway.py` e `tools/managed_gateway_auth.py` [conteúdo NÃO-VERIFICADO].
- **Troca de modelo** com `hermes model` / `/model` (só doc: `README.md`).

## 5. Modelo de extensão, integrações e APIs expostas

### 5.1 Plugins
- Tipos e descoberta (`plugins/AGENTS.md`, tabela "Plugin kinds"):
  - Geral: `plugins/<name>/`, `~/.hermes/plugins/`, `./.hermes/plugins/` e entry points pip. `register(ctx)` registra hooks (`pre_tool_call`, `post_tool_call`, `pre_llm_call`, `post_llm_call`, `on_session_start`, `on_session_end`), ferramentas, subcomandos CLI e pacotes de idioma (`hermes_cli/plugins.py`).
  - Memory provider: bundled-first, um ativo por vez (`plugins/memory/__init__.py`).
  - Model provider: carga lazy, last-writer-wins (`providers/__init__.py`).
  - Context engine, image-gen, delegation e outros: ABC + orquestrador (`plugins/context_engine/`, `plugins/image_gen/`, `plugins/delegation/`).
  - Adaptadores de plataforma (`plugins/platforms/<name>/adapter.py`).
  - Computer use: exatamente um provider ativo, padrão `cua`, sem fallback (`plugins/computer_use/__init__.py`).
- Fronteira: plugins só usam a API publicada (`hermes_cli/data/plugin_api.json`, `ctx`). `scripts/boundary_lint.py` falha a suíte quando surge um novo cruzamento núcleo/plugin (`AGENTS.md`).
- **Catálogo** (`plugin-catalog/`, 2.789 YAMLs): entradas só por PR revisado por maintainer, pin obrigatório de SHA de 40 caracteres, código auto-atualizável proibido, e bump de SHA exige novo PR (`plugin-catalog/README.md`, "Admission policy").
- **Provedores de modelo** embutidos (diretórios em `plugins/model-providers/`): actual, ai-gateway, alibaba, alibaba-coding-plan, anthropic, arcee, azure-foundry, bedrock, commandcode, custom, deepinfra, deepseek, fireworks, gmi, google, huggingface, kilocode, kimi-coding, lmstudio, meta-ai, minimax, nebius-token-factory, nous, novita, nvidia, ollama-cloud, openai-codex, opencode-zen, openrouter, qwen-oauth, router, stepfun, tencent-tokenhub, upstage, vertex, xai, xiaomi, zai (medido). Existe ainda `agent/agent_init_ollama.py` [conteúdo NÃO-VERIFICADO].
- **SDKs de UI**: `@hermes/plugin-sdk` do desktop segue o "vscode-module model". Hoje os plugins são bundled; o carregamento em runtime está marcado como "next phase" (`apps/desktop/src/sdk/index.ts`, comentário). A TUI tem um SDK de widgets (`WidgetApp`, `defineWidgetApp`, `launchWidget`) (`ui-tui/src/sdk/index.ts`).

### 5.2 Skills
- 44 `SKILL.md` em `skills/` e 141 em `optional-skills/` (medido). Categorias em `skills/`: apple, autonomous-ai-agents, creative, devops, email, media, note-taking, productivity, research, social-media, software-development, web.
- Skills Hub com quatro fontes: oficial, GitHub, ClawHub e skills.sh (`tools/skills_hub_official.py`, `tools/skills_hub_github.py`, `tools/skills_hub_clawhub.py`, `tools/skills_hub_skillssh.py`).
- Compatibilidade com o padrão agentskills.io (só doc: `README.md`).

### 5.3 Hooks
- Hooks de plugin (lista acima) e hooks auxiliares `pre_auxiliary_call`/`post_auxiliary_call` (`plugins/AGENTS.md`; `agent/auxiliary_hooks.py`).
- Hooks de evento do gateway: `~/.hermes/hooks/<name>/` com `HOOK.yaml` + `handler.py`. Eventos: `gateway:startup`, `session:start/end/reset`, `agent:start`, `agent:step`, `agent:end` e `command:*`. Erros nunca bloqueiam o pipeline (`gateway/hooks.py`, docstring).
- Observadores de espera humana para plugins (`approval/human_input_hooks.py`).

### 5.4 Protocolos
- **MCP (cliente)**: `tools/mcp/` (client, transport, discovery, oauth, oauth_device, sampling, elicitation, health, liveness, schema_cache, costs). Há 66 servidores prontos em `optional-mcps/` (airtable, figma, linear, notion...) (medido). Config e segurança em `hermes_cli/mcp_config.py` e `hermes_cli/mcp_security.py`.
- **MCP (servidor)**: um subconjunto curado das ferramentas Hermes exposto por stdio MCP para o runtime `codex_app_server` (`agent/transports/hermes_tools_mcp_server.py`, docstring).
- **ACP**: servidor para editores (`acp_adapter/`: `server.py`, `permissions.py`, `edit_approval.py`, `elicitation.py`). Há também um cliente ACP em `agent/acp_client.py` [conteúdo NÃO-VERIFICADO].
- **A2A**: protocolo A2A v1.0. O plugin registra um adaptador de entrada `a2a` e cinco ferramentas cliente de saída, e marca as mensagens entrantes como entrada externa não confiável (`plugins/platforms/a2a/__init__.py`). Tokens por peer, assinatura de Agent Card (§8.4) e callbacks com proteção SSRF e HMAC-SHA256 são (só doc: `plugins/platforms/a2a/README.md`); existem `security.py` e `card_signature.py` [NÃO-VERIFICADO o conteúdo].
- **API OpenAI-compatível** (ver 3.3) e **relay "Gateway Gateway"** experimental por WebSocket, ativado por `GATEWAY_RELAY_URL` ou `gateway.relay_url` (`gateway/relay/__init__.py`).

## 6. Estado, persistência e memória

- **Diretório de estado**: `~/.hermes/` (`config.yaml`, `.env` só para segredos, `logs/`), sempre resolvido por perfil via `get_hermes_home()` (`AGENTS.md`). No Windows nativo, `%LOCALAPPDATA%\hermes` (só doc: `README.md`).
- **Persistência**: contratos neutros em `persistence/` (authority, conversation, core, gateway, housekeeping, workers) e backend SQLite em `persistence/sqlite/` (`persistence/__init__.py`). As tabelas declaradas incluem `sessions`, `messages`, `system_prompts`, `async_delegations`, `resumable_subagents`, `gateway_routing`, `session_turn_leases`, `worker_executions` e `worker_receipts`, mais as FTS5 `messages_fts` e `messages_fts_trigram` (`persistence/sqlite/_schema_ddl.py`). O estado fica por perfil em `state.db`, e o compartilhado em `shared-state.db` (`gateway/hosted_rooms.py`, docstring).
- **Memória embutida**: ferramenta `memory` sobre `MEMORY.md` (notas do agente) e `USER.md` (perfil do usuário). Os dois entram no prompt como snapshot congelado no início da sessão; escritas no meio da sessão vão ao disco sem mudar o prompt (`tools/memory_tool.py`, docstring).
- **Memória plugável**: ABC `MemoryProvider` com ciclo `initialize -> system_prompt_block/prefetch/sync_turn -> shutdown`, um provider externo por vez via `memory.provider` (`agent/memory_provider.py`). `plugins/memory/` não traz nenhum provider, só `__init__.py`, `config_schema.py` e `query_rewrite.py` (medido). Honcho, hindsight, supermemory, mem0, openviking e holographic passaram ao catálogo (`CONTRIBUTING.md`, linhas 70-84; `plugin-catalog/honcho.yaml`).
- **Busca entre sessões**: `tools/session_search_tool.py` sobre as tabelas FTS5 (`persistence/sqlite/conversation/search.py`).
- **Escritas em memória e skills** passam por um gate de aprovação de escrita e por veredito de ameaça de conteúdo (`approval/write_approval.py`, `approval/threat_patterns.py`, listados em `approval/__init__.py`).
- **Sessões**: compressão, resgate e retenção (`session_rescue.py`, `session_retention.py`) [conteúdo NÃO-VERIFICADO]; checkpoints do workspace (seção 4).

## 7. Segurança, isolamento, permissões e supply-chain

- **Postura declarada**: "The only security boundary against an adversarial LLM is the operating system". Aprovação, redação e scanners são heurísticas, não contenção (`SECURITY.md` §2.2, §2.4).
- **Sandbox por backend de terminal**: seis backends embutidos, `local`, `docker`, `modal`, `daytona`, `vercel_sandbox` e `ssh` (`terminal_backends/backends.py`, `_ENV_BUILDERS`). Singularity/Apptainer está no catálogo, não no núcleo (`plugin-catalog/singularity.yaml`). Segundo o `SECURITY.md` §2.2, esse modo confina shell e ferramentas de arquivo, mas não code execution, subprocessos MCP, plugins, hooks e skills, que rodam no processo do agente.
- **Envoltório do processo inteiro**: imagem Docker própria ou NVIDIA OpenShell (políticas de FS, rede L7, syscall e roteamento de inferência). No OpenShell, as credenciais vêm do "Provider store" e não tocam o FS do sandbox (só doc: `SECURITY.md` §2.2).
- **Proxy de egress no Docker**: roteia o sandbox por um "credential firewall" no host (iron-proxy) e bloqueia variáveis que o contornariam (`HTTPS_PROXY`, `NO_PROXY`, `REQUESTS_CA_BUNDLE`, `NODE_EXTRA_CA_CERTS`...) (`terminal_backends/docker_egress.py`; `agent/proxy_sources/iron_proxy.py`).
- **Portão de aprovação** (`approval/`):
  - pisos pré-gate que nunca viram prompt (bloqueios "hardline", `sudo -S` com senha por pipe, globs `approvals.deny` do usuário) e que rodam antes de `/yolo` e de `approvals.mode: off` (`approval/floors.py`);
  - avaliação de risco por LLM auxiliar, que trata o comando como entrada não confiável, remove comentários de shell e delimita o comando em XML (`approval/smart.py`);
  - toggle `/yolo` com o mesmo contrato em CLI, TUI, desktop e Telegram (`approval/yolo.py`);
  - detecção de comandos perigosos (`approval/detection/`).
- **Credenciais**: o ambiente passado a subprocessos shell, MCP, cron e code execution é filtrado; variáveis só passam se declaradas pelo operador ou por skill carregada (`SECURITY.md` §2.3; registro em `terminal_backends/env_passthrough.py`). Os logs passam por `RedactingFormatter` (`hermes_logging.py`).
- **Superfícies externas**: allowlist obrigatória para todo adaptador exposto em rede, com fail-closed; ID de sessão não é autorização; servidores HTTP de plugin escutam em loopback por padrão (`SECURITY.md` §2.6). Autorização por usuário/chat e política de DM em `gateway/authz_mixin.py`. **Pareamento de DM**: código de 8 caracteres de um alfabeto de 32, gerado via `secrets`, validade de 1 h, até 3 pendentes por plataforma, bloqueio após 5 falhas, arquivos `chmod 0600` (`gateway/pairing.py`, docstring).
- **Browser**: IMDS/metadata de nuvem recusados sempre; endereços privados recusados, salvo com backend local ou `browser.allow_private_urls` (`tools/browser_url_policy.py`).
- **Skills e plugins**: o Skills Guard é um scan por regex com política de confiança builtin/trusted/community (em community, um achado bloqueia a instalação sem `--force`) e admite lacunas na própria docstring (`tools/skills_guard.py`). Há também auditoria AST (`tools/skills_ast_audit.py`). Plugins rodam com privilégio total; a fronteira é a revisão do operador (`SECURITY.md` §2.5).
- **Supply-chain**: antes de lançar um servidor MCP via npx/uvx, consulta o OSV por avisos de malware `MAL-*` (CVEs comuns são ignorados; fail-open em erro de rede) (`tools/mcp/osv_check.py`). Pins exatos e quarentena de 3 dias para dependências (`pyproject.toml`); workflow `osv-scanner.yml` (`.github/workflows/`).
- **Divergência documental observada**: `pm/AGENTS.md` e `AGENTS.md` pedem `>=floor,<next_major`, enquanto `pyproject.toml` diz que toda dependência direta do núcleo usa pin exato `==`. O arquivo usa `==` nas dependências conferidas.
- **Relato de vulnerabilidade**: GitHub Security Advisories ou `security@nousresearch.com` (`SECURITY.md` §1; `AGENTS.md`).

## 8. Observabilidade, testes, CI e maturidade

- **Logs**: `agent.log`, `errors.log`, `gateway.log` e `gui.log`, rotativos, gravados por uma fila assíncrona e com redação (`hermes_logging.py`). Telemetria de compressão local (`agent/context_compressor_telemetry.py`). Não há módulo de telemetria de saída no núcleo: `hermes-telemetry.yaml` e `hermes-telemetry-dashboard.yaml` são entradas do catálogo (medido), e a rubrica rejeita "outbound telemetry without an opt-in gate" (`AGENTS.md`).
- **Profiling no desktop**: `perf-live` em `apps/desktop/src/debug/perf-live.ts`, importado por `apps/desktop/src/debug/index.ts`.
- **Testes**: 9.532 arquivos `.py` em `tests/` (9.054 `test_*.py`) e 59 arquivos em `tests-js/` (medido). O runner obrigatório é `scripts/run_tests.sh`, nunca `pytest` direto; testes por plataforma usam `@pytest.mark.platforms(...)` (`AGENTS.md`). Harness de evals com modelo real em `evals/`.
- **CI**: 48 workflows (`.yml`/`.yaml`) mais um `README.md` em `.github/workflows/` (medido). Entre eles: `tests.yml`, `tests-os.yml`, `js-tests.yml`, `rust-tests.yml`, `lint.yml`, `nix.yml`, `docker.yml`, `osv-scanner.yml`, `plugin-catalog-ci.yml`, `live-providers.yml`, `remote-backends.yml`, `termux-verify.yml`, vários E2E de instalação e desktop por SO, e `canary-release.yml`/`stable-release.yml`.
- **Checks locais**: `python scripts/check` (`just check`) roda os lints bloqueantes do CI com as mesmas ferramentas pinadas (`AGENTS.md`).
- **Maturidade (sinais observáveis)**: base grande e modularizada, contratos documentados por área (`*/AGENTS.md`), snapshot de prompt com aprovação de maintainer, lint de fronteira, docs Docusaurus em `website/`. Em contrapartida, a versão de pacote é `0.0.0` e o relay está marcado "EXPERIMENTAL" (`gateway/relay/__init__.py`).

## 9. Limitações e lacunas observadas

- Python: só 3.14 é suportado; a faixa `>=3.11` serve apenas para atravessar o update (`pyproject.toml`).
- Distribuição: sem wheel/sdist fora de Nix; sem PyPI nem Homebrew (`setup.py`).
- Windows: falsos positivos de antivírus com o `uv.exe` empacotado, com procedimento de verificação por `gh attestation` (só doc: `README.md`, "Troubleshooting").
- Memória: nenhum provider externo no repositório; novos providers não são aceitos e devem ser plugins independentes (`CONTRIBUTING.md`).
- Isolamento: o backend de terminal não contém code execution, MCP, plugins, hooks nem skills, e o backend padrão roda no host (`SECURITY.md` §2.2).
- Perfis não são tenants; isolar usuários exige usuários do SO ou containers separados (`SECURITY.md` §2.6).
- Worktree por subagente só funciona no backend local e dentro de um repo git (`agent/subagents/worktree.py`).
- Skills Guard admite uma lacuna: escritas por API de linguagem em arquivos de config do agente (`tools/skills_guard.py`).
- O OSV check é fail-open em erro de rede (`tools/mcp/osv_check.py`).
- O SDK de plugin do desktop em runtime ainda é "next phase" (`apps/desktop/src/sdk/index.ts`).
- Drift documental: `SECURITY.md` §2.6 cita Signal em `gateway/platforms/`, mas o adaptador está em `plugins/platforms/signal/`; e há a política de pin divergente (seção 7).

### 9.1 Multiagente e acesso remoto/celular (temas pedidos)
- **Subagentes**: ferramenta `delegate_task` (`tools/delegate_task_tool.py`) sobre `agent/subagents/`: spawn, batch, background, worktree, registry com list/steer/stop, output_schema, continuation, auto_resume e prefix_gate (que segura os irmãos até o cache compartilhado aquecer) (`agent/subagents/__init__.py`). Padrões: profundidade máxima 1 (pai -> filho; mais fundo só com `max_spawn_depth`) e 10 filhos concorrentes (`agent/subagents/config.py`: `MAX_DEPTH = 1`, `_DEFAULT_MAX_CONCURRENT_CHILDREN = 10`). Worktree git opcional por filho em `.worktrees/subagent-<id>`; o que sobrar de trabalho é arquivado em `refs/hermes/archive/` (`agent/subagents/worktree.py`). A delegação é plugável (`plugins/delegation/`).
- **Outros agentes**: A2A (seção 5.4) e as "hosted rooms" do Bot Mode, com peers e réplicas (`gateway/hosted_room_*.py`) [semântica NÃO-VERIFICADA além da docstring de `gateway/hosted_rooms.py`].
- **Celular**: não há app móvel nativo no repositório. O acesso pelo celular é pelos adaptadores de mensageria (seção 3.3). Há pacote Termux para Android aarch64 via repositório APT assinado (só doc: `README.md`), com o workflow `termux-verify.yml`.
- **Remoto**: backends SSH, Modal, Daytona e Vercel Sandbox (seção 7); API server OpenAI-compatível e relay por WebSocket (seção 5.4). O `SECURITY.md` §4 recomenda VPN, Tailscale ou firewall para expor gateway ou API.

## 10. Lentes executadas e skips

- **Lente de repositório (estática)**: executada por leitura direta (Read/Grep/Bash só leitura: `git ls-files`, `git log`, `ls`, `head`, `sed -n`, `grep`, `wc`). Nenhum código do alvo foi executado (sem pip/uv/pnpm/cargo/just/scripts).
- **Delegação**: nada foi delegado a subagentes; o coordenador leu tudo diretamente, só leitura. Motivo: o escopo cabia numa leitura dirigida pelo rascunho, e assim se evitou consumo concorrente.
- **Lente binária/runtime (REA)**: skip; nenhum binário do alvo foi construído nem inspecionado.
- **Lente de tráfego/API dinâmica (mimic)**: skip; nenhum processo foi iniciado.
- **Ponto de partida**: rascunho GhostCLI `docs/reverse-engineering/rascunhos-ghost/hermes-agent.md` (modelo gpt-6-astra, não conferido). Das cerca de 45 afirmações do rascunho, **14 foram corrigidas ou removidas**; as demais foram confirmadas no código ou rebaixadas a "(só doc)". Exemplos:
  1. "Exige exatamente Python 3.14": corrigido. O arquivo diz `requires-python = ">=3.11,<3.15"`; só 3.14 é suportado, e a faixa ampla existe para o update (`pyproject.toml`).
  2. Memória com "modelagem dialética (Honcho)" como recurso embutido: corrigido. `plugins/memory/` não tem providers, e o Honcho está no catálogo (`CONTRIBUTING.md`, `plugin-catalog/honcho.yaml`).
  3. "49 workflows": corrigido para 48 workflows mais um `README.md` (`.github/workflows/`).
  4. Backends "Modal, Daytona, Docker, SSH": incompleto. São seis embutidos, incluindo `local` e `vercel_sandbox` (`terminal_backends/backends.py`).
  5. "Telemetria opt-in" no núcleo e "pm/ (gerenciador de pacotes)": removido e corrigido. Não há telemetria de saída no núcleo (só plugins de catálogo), e `pm/` gerencia os ambientes e as dependências do próprio Hermes (`pm/AGENTS.md`).
  - Outras correções:
    - "Credenciais não tocam o FS do sandbox" é propriedade do OpenShell, não do Hermes.
    - Os provedores "OpenAI" e "Ollama" não existem como diretórios; há `openai-codex`, `ollama-cloud` e `lmstudio`.
    - O MCP também tem modo servidor e checagem OSV.
    - "9685 arquivos de teste" é o total de arquivos em `tests/`; os `.py` são 9.532.
    - A seção 10 do rascunho (multiagente) foi movida para 9.1, e a seção 10 foi refeita.
    - O SDK do desktop ainda não carrega plugins em runtime.
    - O Rust se limita ao instalador.
    - A "migração" foi rebaixada a (só doc), porque o plugin `agent-importers` não está no repo.
    - "Componentes ... (`AGENTS.md`, `package.json`)" ganhou fontes de código.

## Funcionalidades marcantes

- **Aprendizado em background sem quebrar o cache de prompt**: um fork do agente revisa cada turno e grava memória e skills fora da conversa principal, reusando o prefixo em cache (`agent/background_review.py`). O curator arquiva e consolida skills por inatividade, sem nunca apagar (`agent/curator.py`).
- **Memória como snapshot congelado**: `MEMORY.md` e `USER.md` entram uma vez por sessão, e escritas posteriores não mudam o prompt (`tools/memory_tool.py`). O invariante de cache é cobrado por um teste de snapshot do prompt (`AGENTS.md`, `tests/ci/test_prompt_surface.py`).
- **Programmatic Tool Calling com kernel persistente**: scripts Python chamam ferramentas por RPC, e só o stdout volta ao modelo (`tools/code_execution_tool.py`, `tools/code_kernel.py`).
- **Aprovação em camadas com juiz LLM defensivo**: pisos inegociáveis antes do `/yolo`, um juiz auxiliar que remove comentários e trata o comando como não confiável, e o mesmo contrato `/yolo` em todas as superfícies (`approval/floors.py`, `approval/smart.py`, `approval/yolo.py`).
- **Supply-chain endurecida**: pins exatos, quarentena de 3 dias no `uv`, catálogo de plugins com SHA de 40 caracteres e auto-update proibido, e checagem OSV de malware antes de lançar MCP (`pyproject.toml`, `plugin-catalog/README.md`, `tools/mcp/osv_check.py`).
- **Subagentes com worktree git**, com arquivamento do trabalho restante em `refs/hermes/archive/`, mais steer/stop/continue/auto-resume (`agent/subagents/worktree.py`, `agent/subagents/__init__.py`).
- **Um núcleo, muitas superfícies**: CLI, TUI Ink, dashboard que embute a TUI real por PTY/xterm.js, desktop Electron, ACP, A2A v1.0, API OpenAI-compatível e 21 adaptadores de mensageria (`web/AGENTS.md`, `acp_adapter/server.py`, `plugins/platforms/a2a/__init__.py`, `gateway/platforms/api_server_openai_routes.py`, `plugins/platforms/`).
- **Pareamento de DM por código**, com parâmetros de segurança explícitos (`gateway/pairing.py`).
