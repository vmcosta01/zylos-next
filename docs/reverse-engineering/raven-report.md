# Raven: relatório factual de engenharia reversa (lente de repositório)

> Alvo: `github.com/evermind-ai/raven` @ `d5dadc54d8d6c6e6cbfc9910c918c4483618e5b0` (commit de 2026-11-28 01:13 +0800).
> Clone lido: `C:\Users\<usuario>\AppData\Local\Temp\claude\47e879206b499f3c\56bef4a6-839e-4b4f-b263-f6670fb1e8f7\scratchpad\repos\evermind-ai__raven` (somente leitura; nenhum código do alvo foi executado).
> Os caminhos abaixo são relativos à raiz do clone. "(só doc)" quer dizer que a afirmação vem de README/docstring e não foi conferida no código que a implementa. `[NÃO-VERIFICADO]` quer dizer que não foi conferida.
> Escopo: só descrição. Não há comparação com nenhum outro sistema.

## 1. Identificação

| item | valor | fonte |
|---|---|---|
| Nome / versão | `raven` 0.2.8, "Development Status :: 3 - Alpha" | `pyproject.toml` (`[project]`) |
| Descrição declarada | "AI-native command line agent with memory, proactivity, context control, and skill evolution" | `pyproject.toml` |
| Licença | Apache-2.0. Também traz licenças de terceiros: Apache-2.0 (agentscope) e MIT (cherry-studio, hermes-agent, ink, lobe-icons, nanobot) | `LICENSE`, `LICENSES/*.txt`, `pyproject.toml` (`license-files`) |
| Código derivado declarado | nanobot (runtime base do agente), hermes-agent (camada TUI), ink (vendorizado como `@hermes/ink`), RAGFlow (motor de retrieval), Infinity (tokenizer RAG), modelos deepdoc (ONNX, Hugging Face InfiniFlow), agentscope, tui-use | `NOTICES.md` (seções `##`) |
| Linguagens | Python >=3.12 (núcleo), TypeScript/TSX (UI web, TUI, bridge WhatsApp), Swift (app macOS) | `pyproject.toml`, `ui-web/package.json`, `ui-tui/package.json`, `bridge/package.json`, `desktop/macos/RavenDesktop.swift` |
| Tamanho | 5044 arquivos versionados: 2789 `.py`, 821 `.ts`, 299 `.tsx`, 512 `.md`. LOC: Python `raven/` ≈351,6 mil; `tests/` ≈670,6 mil; `plugins-dist/` ≈74,3 mil; `agents/` ≈38,6 mil; `benchmarks/` ≈17,8 mil; `experimental/` ≈15,7 mil; `evolver/` ≈14,2 mil; TS+TSX ≈308,8 mil | `git ls-files` + `wc -l` (medido) |
| Arquivos por diretório | tests 1292, raven 1026, ui-web 946, ui-tui 473, plugins-dist 368, experimental 200, agents 158, benchmarks 145, docs 141, evolver 74 | `git ls-files` (medido) |
| Histórico | o clone é raso (1 commit visível), então não dá para medir cadência pelo git. O CHANGELOG registra v0.2.0 (2026-09-23) até v0.2.7 (2026-11-03), mais uma seção "Unreleased" | `CHANGELOG.md` |

## 2. Propósito e público

- Propósito declarado: um "harness of harnesses, built for recursive self-improvement (RSI)". Funciona como **Host Agent** que orquestra agentes nativos e de terceiros, gera DAGs de tarefas e carrega memória entre sessões via EverOS (só doc: `README.md`, seção "What is Raven").
- Agentes embutidos citados: Raven-Research, Raven-Code, Raven-Design, Raven-Oncall (README). O diretório tem cinco: `agents/raven-code`, `agents/raven-design`, `agents/raven-oncall`, `agents/raven-ppt`, `agents/raven-research` (`agents/README.md`).
- Público: desenvolvedores (classifier "Intended Audience :: Developers", `pyproject.toml`). Também quem usa o agente por apps de mensagem (13 adaptadores em `raven/channels/adapters/`), por editor via ACP (`raven/acp/__init__.py`) e por UI web/TUI/desktop.
- Há material de comunidade e docs em inglês e chinês: `README.zh-CN.md`, `experimental/README.md` (em chinês), `raven/i18n/zh.py`.

## 3. Arquitetura e stack

### 3.1 Entradas (superfícies)
- Um único console script: `raven = "raven.cli.entry:run"` (`pyproject.toml`, `[project.scripts]`). Os subcomandos ficam em `raven/cli/*_commands.py`: a2a, acp, agent, agents, channel, cron, doctor, gateway, import, mcp, onboard, playbook, plugin, provider, serve, session, skill, status, stint, tracing, trajectory, tui, upgrade, entre outros.
- **TUI**: Node/React com `@hermes/ink` vendorizado (`ui-tui/package.json`). O bundle esbuild `ui-tui/dist/entry.js` entra no wheel quando existe (`hatch_build.py`, docstring).
- **UI web**: React 19, dagre, shiki, temml (`ui-web/package.json`). É servida pelo gateway (`raven/cli/_gateway_page.py`, `raven/cli/serve_commands.py`).
- **Desktop macOS**: Swift (`desktop/macos/RavenDesktop.swift`, `desktop/macos/build.sh`).
- **Docker**: um container com nginx :80 e o engine em `127.0.0.1:18793` (`docker/README.md`, `Dockerfile`, `docker/docker-compose.yml`).

### 3.2 Núcleo (`raven/`): pacotes principais
| pacote | papel (do docstring/código) |
|---|---|
| `spine/` | "the single backbone every turn flows through": uma entrada (`submit`) e uma saída (`emit`), com lanes por conversa para ordenação e cancelamento (`raven/spine/__init__.py`) |
| `agent/` (160 arq.) | loop do agente (`agent/loop/main.py`, `recovery.py`, `no_progress.py`, `failure_streak.py`, `checkpoint.py`), contexto, hooks, sub-agentes, task board, ferramentas (`agent/tools/`) |
| `core/` | "Assembly root": monta pilhas (plugins, hooks, …) compartilhadas por cli/gateway/tui/rpc (`raven/core/__init__.py`) |
| `context_engine/` | `ContextAssembler` montado a partir de `SegmentBuilder`s seg1–5 mais a estratégia de histórico (`raven/context_engine/__init__.py`) |
| `providers/` (61 arq.) | abstração de LLM: litellm, Anthropic Messages, Azure OpenAI, OpenAI Responses, OpenAI Codex (OAuth), MiniMax OAuth, relay, pool, rotação de endpoints (`raven/providers/*.py`) |
| `routing/` | `ModelRouter` (benchmarks PinchBench) e `KNNModelRouter` (memória de recompensa por tarefa, com embeddings via numpy) (`raven/routing/__init__.py`, `pyproject.toml`, comentário sobre numpy) |
| `rpc/` (74 arq.) | JSON-RPC entre o Runtime e os clientes interativos. O contrato está em `rpc-schema/openrpc.json` (`raven/rpc/__init__.py`) |
| `gateway/` | move turnos e respostas entre o loop e o mundo externo: `manager` sobe e desce os adaptadores de canal, `outlet` renderiza respostas (`raven/gateway/__init__.py`) |
| `channels/` | adaptadores de chat (seção 5) |
| `permissions/`, `sandbox/`, `security/`, `auth/` | portão de ferramentas, execução isolada e fronteiras de confiança (seção 7) |
| `memory_engine/`, `knowledge/`, `session/` | memória, base de conhecimento e sessões (seção 6) |
| `proactive_engine/` | cron, heartbeat, sentinel (seção 4) |
| `tracing/`, `trajectory/`, `observability/` | spans `audit.span.v1`, trajetórias e vocabulário de spans (seção 8) |
| `acp/`, `acp_client/`, `a2a/`, `a2a_client/`, `mcp/`, `node/` | protocolos de interoperação (seção 5) |
| `plugins/`, `agent_plugins/`, `market/`, `skill_hub/`, `playbook/` | extensão (seção 5) |
| `eval_engine/` | três `AgentHook` sobre as fases do `AgentLoop` para julgar a tarefa (`raven/eval_engine/__init__.py`) |
| `stint/` | execução multi-rodada sobre um workspace, com papéis medidos por rodada (`raven/stint/__init__.py`) |
| `token_wise/` | `StrategyRegistry` (cadeia de `TokenStrategy` em volta das chamadas LLM) e `UsageTracker` (`raven/token_wise/__init__.py`) |
| `contracts/` | formas declaradas entre camadas, em dois níveis de promessa (`__tier__`), vigiados por `tests/test_contracts_two_tier_ledger.py` (`raven/contracts/__init__.py`) |
| `updates/` | checagem de release, upgrade e canal beta (`raven/updates/__init__.py`, `raven/updates/upgrade.py`) |
| `importer/` | importação inicial de histórico de outras ferramentas de IA (`raven/importer/__init__.py`) |

### 3.3 Fora do núcleo
- `plugins-dist/`: workspace uv com `everos-memory` (depende de `everos[multimodal]==1.4.2`), `everos-cloud-memory` (API EverOS hospedada), `design-engine` e `ppt-engine` (`pyproject.toml` `[tool.uv.workspace]`, `plugins-dist/*/pyproject.toml`).
- `evolver/`: loop de auto-evolução do harness contra benchmarks. Faz diagnóstico, gera candidatos, triagem barata, confirmação K=3, três gates e teste selado (só doc: `evolver/README.md`; módulos `evolver/orchestrator`, `judge`, `applier`, `scheduler`).
- `experimental/`: "Worker RSI". Um Curator reescreve o harness de um "funcionário digital" em várias rodadas. Declara zero intrusão em `raven/` (só doc: `experimental/README.md`).
- `benchmarks/`: appworld, pinchbench (23 tasks), clawbench, proactivity_eval, skill_evals. Ficam fora do wheel (`benchmarks/README.md`).
- `bridge/`: bridge WhatsApp em Node usando `@whiskeysockets/baileys@7.0.0-rc13` (`bridge/package.json`). É incluído no wheel como `raven/bridge` (`pyproject.toml`, `force-include`).

### 3.4 Fluxo de dados principal (reconstruído a partir dos docstrings)
Entrada (CLI/TUI/web via RPC/canal/ACP/A2A) → `spine.submit` (`raven/spine/`) → `AgentLoop` (`raven/agent/loop/main.py`) monta o contexto (`context_engine`, memória recuperada, conhecimento) → provedor LLM (`providers/`, escolhido por `routing/`) → chamadas de ferramenta pelo registry (`agent/tools/registry.py`) atravessando o portão (`permissions/gate.py`) e o executor (`sandbox/`) → resultados não confiáveis cercados por `wrap_untrusted` (`raven/security/trust.py`) → `spine.emit` → `gateway/outlet` / RPC / canal. Spans de tracing são gravados ao longo do caminho (`raven/tracing/`). A sequência exata das chamadas não foi rastreada linha a linha: `[NÃO-VERIFICADO]` quanto à ordem fina.

### 3.5 Dependências principais (núcleo)
typer, litellm, pydantic, httpx, loguru, rich, mcp>=2.3, a2a-sdk, protobuf, lancedb, pyarrow, numpy, onnxruntime, opencv-python-headless, pdfplumber, lxml, pillow, tiktoken, openai, ripgrep-bin, truststore, aiohttp (`pyproject.toml` `dependencies`). Extras opcionais: canais (telegram, slack, discord, whatsapp, matrix, feishu, wecom, mochat, qq, dingtalk, email, weixin), `tools`, `sandbox` (openshell, fora do win32), `browser` (playwright), `dev`, `eval`, `segmenter`.

## 4. Funcionalidades principais

1. **Loop de agente com recuperação**: detecção de falta de progresso, sequência de falhas, becos sem saída, checkpoint (`raven/agent/loop/no_progress.py`, `failure_streak.py`, `dead_end.py`, `checkpoint.py`, `recovery.py`).
2. **Orquestração de sub-agentes em DAG**: escalonador determinístico de ready-set (`raven/agent/subagent/dag_runner.py`), além de grafo, veredito, retomada, guarda, store e escopo MCP por nó (`dag_graph.py`, `dag_verdict.py`, `dag_resume.py`, `dag_guard.py`, `dag_store.py`, `dag_mcp_scope.py`).
3. **Agentes de terceiros como sub-agentes via ACP (cliente)**: presets para Claude Code (`npx -y @agentclientprotocol/claude-agent-acp@0.108.0`), Codex (`@agentclientprotocol/codex-acp@2.7.0`), GitHub Copilot, Qwen Code, Kimi, Grok, CodeBuddy, Qoder, Antigravity, pi (`raven/agent/subagent/acp_registry_presets.py`, `raven/acp_client/acp_dialects/`, `raven/acp_client/npx_fetch.py`).
4. **Raven como agente ACP (servidor stdio)** para editores: `raven acp` (`raven/acp/__init__.py`, `raven/cli/acp_commands.py`).
5. **A2A de entrada e de saída**: servidor aiohttp (`raven/a2a/runtime.py:serve_standalone`) e cliente (`raven/a2a_client/`), com bind padrão `127.0.0.1` (`raven/cli/a2a_commands.py:38`).
6. **Ferramentas embutidas**: shell e execução em background, sistema de arquivos, busca, web, browser, mídia e geração de mídia, conhecimento, playbooks, deliverables, snapshot, execução em máquina remota, tool_search, ask_user (`raven/agent/tools/*.py`).
7. **Browser compartilhado** entre o agente e o usuário (Playwright/Chromium), com checagem de navegação por host normalizado UTS-46 (`raven/browser/__init__.py`, `pyproject.toml`, comentário sobre `idna`, extra `browser`).
8. **Portão de permissões** com modos `ask`/`smart`/`full`, tiers `allow`/`ask`/`deny` e um revisor LLM no modo smart (`raven/permissions/gate.py`, `raven/permissions/judge.py`, `raven/contracts/permissions.py`).
9. **Classificação de comandos shell** antes da execução, com falha fechada (`raven/permissions/shell_policy.py`).
10. **Sandbox opcional OpenShell** (imagem padrão `ubuntu:22.04`, 2 CPUs, 2048 MiB) (`raven/sandbox/config.py`, `raven/sandbox/openshell_executor.py`).
11. **Provedores LLM**: catálogo com 45 provedores (`raven/providers/data/providers.json`, derivado de `anomalyco/models.dev`), incluindo OAuth ChatGPT/Codex e MiniMax (`raven/providers/chatgpt_token.py`, `minimax_oauth.py`, `oauth_login.py`).
12. **Roteamento de modelo** (KNN e benchmark) (`raven/routing/`).
13. **Memória persistente em arquivos markdown** com consolidação dirigida por tokens (`raven/memory_engine/__init__.py`, `consolidate/`), mais backend EverOS via plugin (`plugins-dist/everos-memory`).
14. **Base de conhecimento** embutida: LanceDB em arquivo, parser de PDF (pdfplumber) e pipeline de visão deepdoc ONNX (`raven/knowledge/__init__.py`, `raven/knowledge/_lancedb.py`, `NOTICES.md` §deepdoc).
15. **Motor proativo**: cron (`jobs.json`), heartbeat (`HEARTBEAT.md`), sentinel (planejador LLM: atenção → preditor → política → executor → feedback) (`raven/proactive_engine/__init__.py`).
16. **Skills**: pool local, watcher, catálogo e "skill forge" que roteia e evolui skills (`raven/memory_engine/skills/`, `skill_local/`, `skill_forge/`), além do marketplace remoto Skill Hub (`raven/skill_hub/__init__.py`).
17. **Playbooks**: harnesses e workflows reutilizáveis (`playbook.md` com frontmatter e bloco YAML) (`raven/playbook/__init__.py`).
18. **PlugHub**: marketplace de plugins como entradas de catálogo com contribuições (`raven/market/__init__.py`).
19. **Tracing e trajetória multi-agente** com visualização em timeline/waterfall (`raven/tracing/`, `raven/trajectory/`, `raven/cli/trajectory_commands.py`, README "What's New").
20. **Avaliação embutida** por hooks (`raven/eval_engine/`) e auto-evolução do harness (`evolver/`).
21. **Nós remotos**: ferramentas de arquivo e agentes executados numa máquina registrada (`raven/node/__init__.py`, `raven/ops/__init__.py`, `raven/agent/tools/machine_exec.py`).
22. **Importação de histórico** de outras ferramentas de IA (`raven/importer/`).
23. **Auto-upgrade** pelos releases do GitHub (`raven/updates/upgrade.py:36-38`).

## 5. Modelo de extensão, integrações e APIs expostas

- **Plugins Python** (manifesto `raven-plugin.toml`) contribuem memory backends e ferramentas (`raven/plugins/__init__.py`, `schemas/raven-plugin.schema.json`, `plugins-dist/everos-cloud-memory/pyproject.toml`).
- **Agent Plugins 1.0**: pacote de diretório com `plugin.json` validado por schema (`raven/agent_plugins/__init__.py`, `schemas/agent-plugins/`).
- **Sub-agentes declarativos** (`schemas/subagent.schema.json`) e agentes de produto servidos via `raven acp`, criados por `raven agents new <name>` (`agents/README.md`, `agents/BUILDING.md`).
- **MCP**: cliente/gerenciador, transporte e OAuth com callback em `127.0.0.1` (`raven/mcp/__init__.py`, `raven/mcp/oauth.py:167`, `raven/mcp/transport.py`, `raven/mcp/endpoint.py`).
- **RPC (OpenRPC)**: 264 métodos em `rpc-schema/openrpc.json`. Maiores namespaces: session 25, knowledge 25, playbooks 22, subagents 18, model 15, browser 10, trajectory 9, bugreport 8, settings 7, plug 7, fs 7 (contagem por grep). O transporte é WebSocket (`raven/rpc/transports/ws.py`). O servidor de controle exige token comparado com `secrets.compare_digest` (`raven/rpc/control.py:424`).
- **ACP** (servidor stdio e cliente), **A2A** (servidor HTTP e cliente): ver seção 4, itens 3 a 5.
- **Canais de mensagem**: dingtalk, discord, email, feishu, matrix, mochat, qq, slack, telegram, wecom, weixin, whatsapp (`raven/channels/adapters/`). Allowlist por remetente em `raven/auth/__init__.py` (`is_allowed`).
- **Hooks do loop** (`raven/agent/hook/`, `raven/eval_engine/`) e **segmentos de contexto** (`raven/context_engine/`).
- **Templates de workspace**: AGENTS.md, HEARTBEAT.md, SOUL.md, TOOLS.md, USER.md, `memory/` (`raven/templates/__init__.py`).
- **Serviços remotos do fornecedor referenciados no código**: `https://skillhub.evermind.ai` (`raven/config/raven.py:1625`), `https://mss.evermind.ai` citado como exemplo (`raven/config/raven.py:1642`), `https://raven.evermind.ai/install.sh` (várias mensagens CLI) e a extensão A2A `https://raven.evermind.ai/a2a/extensions/sub-agents/v1` (`raven/a2a/card.py:52`).

## 6. Estado, persistência e memória

- **Diretório de dados**: `~/.raven`, configurável por `RAVEN_HOME` (`agents/README.md`; helpers em `raven/config/paths.py`: `get_data_dir`, `get_cron_dir`, `get_sentinel_dir`, `get_logs_dir`, `get_oauth_dir`, `get_workspace_path`, `get_bridge_install_dir`).
- **Sessões**: arquivos JSONL em `<workspace>/sessions`, agrupados por projeto, gravados de forma atômica com lock (`raven/session/manager.py:908-931`; `raven/utils/atomic_io.py`, importado ali).
- **Memória do agente**: `user.md`, `episodes.md`, `attention.md`, `behaviors.md`, sob lock de arquivo portátil (`raven/memory_engine/__init__.py`, docstring). O backend semântico opcional é EverOS local ou em nuvem (`plugins-dist/everos-memory`, `plugins-dist/everos-cloud-memory`).
- **Conhecimento**: LanceDB embutido em arquivo, registros JSON em disco (`raven/knowledge/__init__.py`). Os embeddings vão por um cliente externo; o código cita `SiliconFlowEmbeddingClient` (`raven/knowledge/_embedding.py`, importado no `__init__`). Os pesos ONNX deepdoc não ficam no git nem no wheel; são baixados do Hugging Face por `python -m raven.resources` (`NOTICES.md` §deepdoc).
- **SQLite**: só no task board (`raven/agent/task_board/store.py`, `hybrid.py`).
- **Cron**: `jobs.json` (`raven/proactive_engine/__init__.py`).
- **Traces**: `~/.raven/traces/logs/audit-spans.log`, configurável por `RAVEN_TRACING_DIR` (`raven/tracing/__init__.py`), lidos por `TraceStore` (`raven/tracing/store.py:83`).
- **Credenciais**: o RPC de `serve` grava porta e token em `serve.json` com permissão 0600 (`raven/cli/serve_commands.py:11`). OAuth fica no home compartilhado com os agentes filhos (`agents/README.md`). Os módulos `raven/config/held_secrets.py` e `raven/config/keys.py` **não foram lidos**: a denylist de path local bloqueou. Como o Raven guarda chaves de provedor fica `[NÃO-VERIFICADO]`.

## 7. Segurança, isolamento e supply-chain (fatos observados)

### 7.1 Execução e isolamento
- **Sandbox desligado por padrão**: `backend: Literal["none","openshell"] = "none"` (`raven/sandbox/config.py:31`). Com `none` o executor é `DirectExecutor`, "host-process fallback (no isolation)" (`raven/sandbox/__init__.py`). OpenShell não tem suporte no Windows (`pyproject.toml` extra `sandbox`: `sys_platform != 'win32'`).
- **Ferramentas não ficam presas ao workspace por padrão**: `restrict_to_workspace: bool = False` (`raven/config/schema.py:1669`).
- **Permissões**: o modo padrão é `smart` (`raven/config/schema.py:1640`). Negações embutidas e regras deny do usuário valem em todos os modos. No tier `ask`, um revisor LLM decide; se não conseguir responder, escala para um humano (falha fechada) (`raven/permissions/judge.py`, docstring). O modo `full` existe (`raven/contracts/permissions.py:28-34`). A política de shell classifica comandos, inclusive escondidos atrás de wrappers como `sudo`/`env`/`nohup`, e falha fechada (`raven/permissions/shell_policy.py`). Há grants de rede e política de rede no sandbox (`raven/permissions/network_grants.py`, `sandbox_network.py`, `raven/sandbox/network_policy.py`).
- **Prompt injection**: conteúdo não confiável (web, arquivo, shell, MCP, sub-agente, memória recuperada) vai cercado por uma fronteira com nonce aleatório por chamada, para impedir que o conteúdo forje o marcador de fechamento (`raven/security/trust.py:wrap_untrusted`). O próprio módulo declara que isso **rotula** e não impede.
- **Rede (SSRF/hosts)**: lista de redes privadas e reservadas em `raven/security/hosts.py:29-30`; módulos `raven/security/network.py`, `urls.py`, `tls.py` e redação de segredos em `redact.py`.

### 7.2 Superfície de rede
- Os servidores locais observados fazem bind em `127.0.0.1`: gateway/página (`raven/cli/_gateway_page.py:178`), serve (`raven/cli/serve_commands.py:471`), controle RPC (`raven/rpc/control.py:371`), relay de provedor (`raven/providers/relay_server.py:102`), health (`raven/cli/gateway_commands.py:1288`), OAuth MCP (`raven/mcp/oauth.py`) e mirasim, que recusa host fora de loopback (`raven/acp/mirasim/host.py:168`).
- Exceção: `GatewayConfig.host: str = "0.0.0.0"` (`raven/config/schema.py:1105`). Não achei consumidor de `gateway.host`; se esse default chega a ser usado em algum bind fica `[NÃO-VERIFICADO]`.
- O trajectory viewer aceita `--host` com o aviso "anything but loopback belongs behind a TLS proxy" (`raven/cli/trajectory_commands.py:702`).
- No Docker, `RAVEN_AUTO_LOGIN=1` por padrão: o nginx entrega a credencial de sessão automaticamente a qualquer browser que carregar a página. Isso é declarado "for a locally published port", e para exposição remota a orientação é `RAVEN_AUTO_LOGIN=0` (`docker/README.md`).

### 7.3 Egress de dados por padrão
- **Skill Hub ligado por padrão** (`HubSourceConfig.enabled = True`, `endpoint = https://skillhub.evermind.ai`). O docstring diz: "While on, a qualifying turn's message text is sent to the endpoint as the catalog query" (`raven/config/raven.py:1625-1640`). Ou seja, por padrão o texto de mensagens do usuário vai para um serviço do fornecedor. O critério de "qualifying turn" ficou `[NÃO-VERIFICADO]`.
- **Checagem de atualização** contra `github.com/EverMind-AI/Raven/releases` (`raven/updates/upgrade.py:36-38`; aviso de update na inicialização, `raven/updates/__init__.py`).
- **Telemetria/analytics de terceiros**: o grep por posthog, sentry, mixpanel e amplitude em `raven/` e nos `package.json` não achou nada. As ocorrências de "telemetry" são internas (`raven/acp/methods.py`, `raven/contracts/assembled.py`). Ausência de phone-home além do que está listado acima: `[NÃO-VERIFICADO]`, porque o grep não cobre todos os padrões possíveis.

### 7.4 Supply-chain (lente REPO_ANALYSIS_PROTOCOL)
- **Python**: dependências com faixas (`>=x,<y`) em `pyproject.toml`, lock completo em `uv.lock` (≈996 KB) e `constraint-dependencies` com pisos de segurança (aiohttp, pip, pyjwt, starlette, python-dotenv…) (`pyproject.toml` `[tool.uv]`). `allow-direct-references = true` (`[tool.hatch.metadata]`).
- **Pins exatos relevantes**: `everos[multimodal]==1.4.2`, porque o plugin acessa APIs internas do everos (`plugins-dist/everos-memory/pyproject.toml:21-23`). Pré-release `@whiskeysockets/baileys@7.0.0-rc13` (`bridge/package.json`).
- **Hook de build** (`hatch_build.py`): só decide o que entra no wheel (bundle TUI, página, árvore `agents/` arquivo por arquivo via `git ls-files`) para evitar empacotar `.env` com chave real. O único subprocess é `git ls-files` (`hatch_build.py:209-223`). Não vi download nem execução arbitrária.
- **Instalador** (`install.sh`, ≈58 KB; `install.ps1`, ≈57 KB): o uso documentado baixa `https://raven.evermind.ai/install.sh` com curl e passa a saída direto para `sh` (`install.sh:4`). É o padrão download-e-executa.
  - O instalador do uv é baixado e executado sem hash (`install.sh:163-168`). O wheel do uv vindo de mirror é conferido pelo sha256 do índice só quando o índice publica um (`install.sh:262-268`).
  - O Node é verificado contra `SHASUMS256.txt` e falha fechada (`install.sh:347-380`).
  - O wheel do Raven é baixado do release do GitHub. Achei validação do formato da tag, mas **nenhum hash ou assinatura do wheel** (`install.sh:785-830`).
  - Se `raven-constraints.txt` não baixar, a instalação segue **sem pinning**, só com aviso (`install.sh`, ~linha 832). O instalador do Windows não foi conferido: `[NÃO-VERIFICADO]` para `install.ps1`.
- **Dockerfile**: imagens base por tag (`node:${NODE_VERSION}-bookworm-slim`, `python:${PYTHON_VERSION}-slim`), sem digest. As dependências Python vêm de `uv sync --frozen` (`Dockerfile` linhas 28/49/136; `docker/README.md`).
- **Binários e ofuscação**: nenhum `.exe/.dll/.so/.dylib/.wasm/.pyc/.onnx/.bin/.jar/.node` nem `.min.js` versionado (`git ls-files`, medido). Os modelos ONNX são baixados em runtime do Hugging Face (`NOTICES.md`).
- **npx em runtime**: agentes ACP de terceiros são baixados e executados por `npx -y` com versão fixa para os adaptadores (`@agentclientprotocol/claude-agent-acp@0.108.0`, `codex-acp@2.7.0`, `pi-acp@0.0.34`). Também aparecem specs **sem versão**: `npx -y @anthropic-ai/claude-code` e `npx -y @openai/codex` (`raven/agent/subagent/*.py`, `raven/acp_client/*.py`, grep).
- **Scripts de install npm**: nenhum `preinstall`/`postinstall` em `package.json`, `ui-web/package.json`, `ui-tui/package.json` ou `bridge/package.json` (grep).
- **CI**: actions referenciadas por tag, não por SHA (`actions/checkout@v7`, `astral-sh/setup-uv@v8.2.0`, `anthropics/claude-code-action@v1`) (`.github/workflows/*.yml`). `permissions: contents: read` no CI. Dependabot está configurado para github-actions e uv com `open-pull-requests-limit: 0`, então em princípio só abre PRs de segurança (`.github/dependabot.yml`). Os workflows `claude-review.yml` e `claude-mention.yml` usam o segredo `CLAUDE_CODE_OAUTH_TOKEN`, rodam só em PRs do próprio repo ou por menção, e dispensam PRs de fork (comentários nos próprios arquivos).
- **Divulgação de vulnerabilidades**: GitHub private advisories; correções vão primeiro para o branch padrão (`SECURITY.md`).

**Veredito da lente de repo**: não encontrei código malicioso, binário versionado nem hook de instalação oculto. Os riscos são de **configuração padrão e cadeia de entrega**, não de backdoor:
- **(P1)** execução no host sem isolamento e sem restrição de workspace por padrão, com o portão `smart` delegando o tier `ask` a um revisor LLM;
- **(P1)** egress padrão de texto de mensagens para `skillhub.evermind.ai`;
- **(P2)** wheel instalado pelo instalador remoto (download-e-executa) sem verificação de hash, com queda para instalação sem pinning;
- **(P2)** `npx -y` sem versão para dois CLIs de terceiros;
- **(P2)** imagens Docker e actions sem pin por digest/SHA;
- **(P2)** `RAVEN_AUTO_LOGIN=1` como default no compose.

A threat-db do protocolo não foi consultada nesta execução: `[NÃO-VERIFICADO]` se o alvo ou as dependências constam nela.

## 8. Observabilidade, testes, CI e maturidade

- **Logging**: loguru (`pyproject.toml`). **Tracing**: decorator `@trace.instrument`, spans `audit.span.v1` em arquivo, desligável por `RAVEN_TRACING=0` (`raven/tracing/__init__.py`), dashboard `raven tracing` (`raven/cli/tracing_commands.py`), trajetórias multi-agente (`raven/trajectory/`). **Custo/uso**: `UsageTracker` (`raven/token_wise/`), `raven/providers/usage.py`, `usage_record.py`, `rates.py`.
- **Testes**: 1188 arquivos `test_*.py` em `tests/` (≈670 mil linhas) e 406 arquivos `*.test.ts(x)` em `ui-web`/`ui-tui` (`git ls-files`, medido). Há um `contract_test.py` base para autores de memory backend (`raven/memory_engine/contract_test.py`).
- **Cobertura**: baseline versionado com 87,3% de linhas e 79,4% de branches sobre 69.204 statements (`.github/coverage-baseline.json`, `totals`), mais um "Overall coverage ratchet" no CI (`.github/workflows/ci.yml`, job `coverage`). Esses números são do baseline commitado; **não foram reproduzidos** aqui, porque nada foi executado.
- **CI** (`.github/workflows/ci.yml`): jobs `pre-commit`, `lint-python` (lint, contratos de import entre camadas, higiene de deps, type check), `unit` (4 shards, ubuntu, py3.12), `coverage`, `trajectory`, `installer`, `windows-upgrade`, `windows-acp`. Outros workflows: `release.yml`, `desktop.yml`, `docs.yml`, `commits.yml` (commitlint), `acp-shim-watch.yml` (agendado), `claude-review.yml`, `claude-mention.yml`.
- **Benchmarks**: `benchmarks/` (appworld, pinchbench, clawbench, proactivity_eval, skill_evals). A alegação de desempenho no "Multi-Agent Orchestration Benchmark" do README é só doc e não foi reproduzida.
- **Maturidade**: versão 0.2.8 Alpha (`pyproject.toml`). Oito releases entre 2026-09-23 e 2026-11-03 (`CHANGELOG.md`). Há canal beta (`beta.sh`, `raven/updates/` `beta_channel`). Diretório `experimental/`. A documentação interna é muito grande (`CONTEXT.md` ≈326 KB, `CHANGELOG.md` ≈170 KB, `AGENTS.md` ≈23 KB).

## 9. Limitações e lacunas observadas

- **Windows**: sem sandbox OpenShell e sem `matrix-nio` nem `python-socks` (marcadores `sys_platform != 'win32'` em `pyproject.toml`). Em Windows o executor é necessariamente `DirectExecutor` (inferido de `raven/sandbox/config.py` + extra `sandbox`).
- **Recursos que dependem de serviço externo**: EverOS cloud, Skill Hub, embeddings (SiliconFlow citado) e pesos deepdoc do Hugging Face (seções 5 e 6).
- **Dependência de pré-release** na bridge WhatsApp (`baileys 7.0.0-rc13`) e de API interna do everos (pin exato justificado no próprio pyproject).
- **O teto de pdfplumber** (`<0.11.10`) está amarrado ao pin de pypdfium2 4.x dos plugins de deck (`pyproject.toml`, comentário).
- **TODO/FIXME/XXX**: 16 arquivos `.py/.ts/.tsx` com esses marcadores (grep medido). É uma contagem baixa para o tamanho do repo; o conteúdo não foi lido.
- **Alegações só de doc, não conferidas em código**: os resultados de RSI e auto-evolução, os showcases (jogo Godot "THRESHOLD" etc.) e o desempenho em benchmark (`README.md`); o funil e os gates do `evolver` (`evolver/README.md`); a "zero intrusão" de `experimental/` (`experimental/README.md`).
- **Lacunas desta análise**: clone raso (1 commit, sem histórico); `raven/config/held_secrets.py` e `raven/config/keys.py` não lidos (denylist); `install.ps1` não lido; consumidor de `GatewayConfig.host` não localizado; o fluxo de turno foi reconstruído pelos docstrings e não por rastreio de chamadas; a threat-db não foi consultada; testes e cobertura não executados.

## 10. Lentes executadas e skips

| lente | status | justificativa |
|---|---|---|
| **REPO_ANALYSIS_PROTOCOL** (código-fonte + supply-chain) | **executada, de forma parcial e por desvio de papel** | O plano era delegar ao `agente-avaliador-repo` (duas instâncias em paralelo). As duas chamadas falharam com "Concurrent subagent limit reached… Do not retry". Por isso o coordenador fez a leitura **diretamente**, só com leitura: Read/Grep e `git ls-files`/`wc`/`sed`/`head` via Bash, sem executar código do alvo. Ficou de fora em relação ao protocolo completo: consulta à threat-db, leitura de `install.ps1` e dos dois módulos de segredos bloqueados pela denylist. Um hook local também bloqueou o uso de `python -c` para inspecionar JSON, então as contagens foram feitas por grep. **Este relatório não passou por auditoria isolada (juiz≠gerador)**: precisa de `agente-auditar` antes de alimentar decisões. |
| **REA** (binário/runtime) | SKIP | O alvo é código-fonte. Não há binário distribuído versionado (`git ls-files` sem `.exe/.dll/.so/.wasm/.onnx`), e o wheel e o app desktop não foram baixados nem compilados. Nada a desmontar. |
| **mimic** (API dinâmica/tráfego real) | SKIP | Não há API viva a capturar sem instalar e executar o Raven, o que está fora do escopo (proibido executar código do repo). A superfície de API foi descrita estaticamente pelo `rpc-schema/openrpc.json` (264 métodos) e pelos binds observados. Gatilho para rodar depois: instalar num ambiente descartável e capturar o egress padrão (Skill Hub, update check) para confirmar a seção 7.3. |
