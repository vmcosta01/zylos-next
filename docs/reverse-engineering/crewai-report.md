# crewAI: relatório factual de engenharia reversa (lente de repositório)

> Alvo: `github.com/crewaiinc/crewai` (pedido como `crewaiinc/crewai`; o `remote -v` do clone é `https://github.com/crewaiinc/crewai.git` e os manifests declaram `Repository = "https://github.com/crewAIInc/crewAI"`, mesma URL com outra caixa; sem redirecionamento observado) @ `3335573b5cee7650492303b64cf9da97995b75bf` (commit de 2026-12-01 11:14:39 -0800, "fix: generate unique tool-call IDs (#10046)").
> Clone lido: `C:/Users/<usuario>/espectro-repos/crewai` (git raso, somente leitura; nenhum código do alvo foi executado).
> Os caminhos abaixo são relativos à raiz do clone. "(só doc)" quer dizer que a afirmação vem de README/doc/docstring e não foi conferida no código que a implementa. `[NÃO-VERIFICADO]` quer dizer que não foi conferida.
> Escopo: só descrição. Não há comparação com nenhum outro sistema.

## 1. Identificação

| item | valor | fonte |
|---|---|---|
| Nome | workspace `crewai-workspace`; pacote principal `crewai` | `pyproject.toml`, `lib/crewai/pyproject.toml` |
| Versão | 1.15.47 em todos os pacotes do workspace (crewai, crewai-cli, crewai-core, crewai-files, crewai-tools, crewai-devtools) | `__version__` em `lib/*/src/*/__init__.py` |
| Licença | texto MIT, "Copyright (c) 2025 crewAI, Inc." | `LICENSE` |
| Autoria | Joao Moura (raiz, `crewai`, `crewai-cli`); Greyson R. LaLonde (`crewai-core`, `crewai-files`, `crewai-devtools`) | `pyproject.toml` de cada pacote |
| Linguagem / runtime | Python `>=3.10,<3.14`; build `hatchling`; workspace `uv` | `pyproject.toml` (`[tool.uv.workspace]`), `lib/*/pyproject.toml` |
| Tamanho | 50.699 arquivos versionados: 47.943 `.mdx`, 1.573 `.py`, 874 `.yaml`, 112 `.md`, 91 `.png` | `git ls-files` (medido) |
| LOC Python fora de testes por pacote | crewai ≈134,3 mil; crewai-core ≈139,7 mil, dos quais 134.056 linhas são um único arquivo gerado (`lib/crewai-core/src/crewai_core/platform_catalog.py`); crewai-tools ≈28,4 mil; crewai-cli ≈24,4 mil; crewai-files ≈10,2 mil; devtools ≈4,1 mil | `git ls-files <pkg> \| grep .py \| grep -v /tests/ \| xargs cat \| wc -l` (medido) |
| Histórico | clone raso (1 commit); cadência não medível pelo git | `git log` |

## 2. Propósito e público

- Framework Python para "orchestrating role-playing, autonomous AI agents" (descrição em `pyproject.toml` e `lib/crewai/pyproject.toml`).
- Dois modelos de composição: **Crews** (agentes com papéis executando tarefas em processo `sequential` ou `hierarchical`; `consensual` está só como `# TODO`) em `lib/crewai/src/crewai/process.py`, e **Flows** (métodos decorados com `@start`/`@listen`/`@router`, combinadores `and_`/`or_`, estado e persistência) em `lib/crewai/src/crewai/flow/__init__.py` e `lib/crewai/src/crewai/flow/dsl/`.
- Público: desenvolvedores Python. O README cita "over 100,000 developers certified" (só doc: `README.md`, linhas 64 e 148).
- Oferta comercial "CrewAI AMP Suite" (deploy gerenciado, observabilidade, governança) é descrita só no README (só doc). No código, o que existe dela é o lado cliente: comandos `crewai deploy`, `login`, `org`, `enterprise configure` e o cliente HTTP `lib/crewai-core/src/crewai_core/plus_api.py`.

## 3. Arquitetura e stack

### 3.1 Pacotes do workspace (`lib/*`)
| pacote | papel (conferido no código/manifest) |
|---|---|
| `crewai` (`lib/crewai`) | núcleo: `agent/`, `agents/` (executor, adaptadores `langgraph` e `openai_agents` em `agents/agent_adapters/`), `crew.py`, `task.py`, `flow/`, `memory/`, `knowledge/`, `rag/` (chromadb, qdrant), `llms/`, `mcp/`, `a2a/`, `hooks/`, `skills/`, `state/` (checkpoints), `events/` (event bus), `telemetry/`, `security/` (`lib/crewai/src/crewai/`) |
| `crewai-cli` (`lib/cli`) | binário `crewai` (`[project.scripts] crewai = "crewai_cli.cli:crewai"`); click + rich + textual (`lib/cli/pyproject.toml`) |
| `crewai-core` (`lib/crewai-core`) | código compartilhado: settings, OAuth2, `token_manager.py`, telemetria, `plus_api.py`, catálogo gerado de apps da plataforma (`lib/crewai-core/src/crewai_core/`) |
| `crewai-files` (`lib/crewai-files`) | entradas multimodais: Pillow, pypdf, python-magic, tinytag, av; extra `spreadsheets` (`lib/crewai-files/pyproject.toml`) |
| `crewai-tools` (`lib/crewai-tools`) | 86 diretórios em `src/crewai_tools/tools/`, 99 arquivos `*_tool.py` (medido); adaptadores, toolkits AWS (`src/crewai_tools/aws/`) |
| `crewai-devtools` (`lib/devtools`) | privado (`Private :: Do Not Upload`, `private = true`); scripts `bump-version`, `tag`, `release`, `docs-check` (`lib/devtools/pyproject.toml`) |

- `lib/crewai/src/crewai/cli/__init__.py` é um shim depreciado: intercepta imports `crewai.cli.X` e redireciona para `crewai_cli.X`.
- Dependências diretas do núcleo incluem pydantic `<2.13`, openai, instructor, qdrant-client, lancedb, mcp `>=1.30`, opentelemetry, aiosqlite, `cel-python`, `json-repair` (`lib/crewai/pyproject.toml`).
- Provedores de LLM nativos: anthropic, azure, bedrock, gemini, openai, openai_compatible, snowflake (`lib/crewai/src/crewai/llms/providers/`); LiteLLM é extra opcional fixado numa única versão (`litellm>=1.105.3,<1.105.4`), com catálogo de preços/janelas em `lib/crewai/src/crewai/llms/litellm_catalog/model_prices_and_context_window.json`.

### 3.2 Interfaces
- **API Python**: `Crew.kickoff`, `kickoff_for_each`, `kickoff_async`, `kickoff_for_each_async` (`lib/crewai/src/crewai/crew.py`); `Flow` e decoradores (`lib/crewai/src/crewai/flow/__init__.py`).
- **CLI** `crewai` com 70 comandos/grupos decorados (medido em `lib/cli/src/crewai_cli/cli.py`): `create` (tipos crew, flow, agent, tool, skill, template; flags `--classic`, `--declarative`, `--format python|json|yaml`), `run`, `train`, `replay`, `test`, `install`, `update`, `chat`, `memory`, `reset-memories`, `eval` (+ `export`), `login`/`logout`, grupos `deploy`, `tool`, `skill`, `template`, `flow`, `triggers`, `org`, `enterprise`, `config`, `env`, `traces`, `checkpoint` (list/info/resume/diff/prune), além de `uv` (repasse ao uv).
- **TUIs** textual: `checkpoint_tui.py`, `crew_run_tui.py`, `memory_tui.py`, `tui_picker.py` (`lib/cli/src/crewai_cli/`).

## 4. Funcionalidades principais

- **Crews**: processo sequencial ou hierárquico com `manager_llm`/`manager_agent` (`lib/crewai/src/crewai/crew.py`, `process.py`); limite `max_rpm` por crew e `max_iter` por agente (`crew.py`, `lib/crewai/src/crewai/agent/core.py`).
- **Tasks com guardrails**: `process_guardrail` em `lib/crewai/src/crewai/task.py` e `lib/crewai/src/crewai/utilities/guardrail.py`.
- **Flows**: DSL de decoradores (`flow/dsl/_start.py`, `_listen.py`, `_router.py`, `_conditions.py`), `@human_feedback` (`flow/human_feedback.py`, `flow/async_feedback/`), flows conversacionais (`flow/conversational*.py`), flows declarativos (`flow/flow_definition.py`, CLI `create flow --declarative`, `run_declarative_flow.py`), visualização (`flow/visualization/`, CLI `flow plot`).
- **Planejamento do agente**: `planning`/`planning_config` (`lib/crewai/src/crewai/agent/core.py`, `agent/planning_config.py`); `reasoning` está depreciado em favor de `planning_config`.
- **Compactação de contexto**: `respect_context_window` (resume mensagens) e `use_better_compaction` (adia resultados grandes de tool para artefatos temporários), ambos `True` por padrão (`lib/crewai/src/crewai/agent/core.py`).
- **Scaffolding declarativo**: templates JSONC (`lib/cli/src/crewai_cli/templates/json_crew/agent.jsonc`, `crew.jsonc`, `task.jsonc`); o modo clássico Python/YAML via `--classic` (`lib/cli/src/crewai_cli/cli.py`). Os templates trazem também `AGENTS.md`, `CLAUDE.md`, `CURSOR.md`, `GEMINI.md` para agentes de codificação (`lib/cli/src/crewai_cli/templates/`).
- **Skills**: carregamento de diretórios com `SKILL.md` e frontmatter YAML, com níveis de divulgação progressiva (`lib/crewai/src/crewai/skills/loader.py`, `models.py`); CLI cria/instala/publica/lista/busca skills, cache global em `~/.crewai/skills/{org}/{name}/` com `.crewai_meta.json` (`lib/cli/src/crewai_cli/skills/main.py`).
- **Templates remotos**: lista repositórios públicos com prefixo de template da org GitHub `crewAIInc-fde` e baixa o zipball (`lib/cli/src/crewai_cli/remote_template/main.py`, `GITHUB_ORG`).
- **Deploy para AMP**: criar/listar/push/validar/status/logs/remover; a validação exige `uv.lock` ou `poetry.lock` não obsoleto e o deploy gera `uv lock` se o projeto ainda não tiver lockfile (`lib/cli/src/crewai_cli/deploy/main.py`, `deploy/validate.py`).
- **Treino, replay, teste e avaliação** de crews (`train_crew.py`, `replay_from_task.py`, `evaluate_crew.py`, `experimental/eval_crew.py` em `lib/cli/src/crewai_cli/`).

## 5. Modelo de extensão, integrações e APIs expostas

- **Extras opcionais** do núcleo: `tools`, `embeddings`, `pandas`, `mem0`, `docling`, `chromadb`, `qdrant`, `qdrant-edge`, `aws`/`bedrock`, `watson`, `voyageai`, `litellm`, `google-genai`, `azure-ai-inference`, `anthropic`, `a2a`, `file-processing`, `spreadsheets`, `pdf` (`lib/crewai/pyproject.toml`).
- **Extras do crewai-tools** (medido): scrapfly, firecrawl, browserbase, hyperbrowser, selenium, spider, scrapegraph, apify, oxylabs, stagehand, tavily, serpapi, exa, linkup, composio, multion, weaviate, qdrant, couchbase, snowflake, singlestore, mongodb, oracledb, mysql, postgresql, azure-documentdb, databricks, bedrock, contextual, patronus, mcp (`mcp` + `mcpadapt`), github (`gitpython` + `PyGithub`), rag, xml, e2b, daytona (`lib/crewai-tools/pyproject.toml`).
- **MCP (cliente)**: transportes stdio, HTTP e SSE (`lib/crewai/src/crewai/mcp/transports/`), filtros e resolução de tools (`mcp/filters.py`, `mcp/tool_resolver.py`), wrapper em `lib/crewai/src/crewai/tools/mcp_tool_wrapper.py`. Não foi encontrado servidor MCP próprio: as ocorrências de `mcp.server`/`FastMCP` estão em código cliente/adaptador [NÃO-VERIFICADO] linha a linha.
- **A2A**: implementado, não só dependência. `A2AConfig`, `A2AClientConfig`, `A2AServerConfig` (`lib/crewai/src/crewai/a2a/config.py`), esquemas de autenticação de cliente e servidor (`a2a/auth/`), extensões incluindo `a2ui` (`a2a/extensions/`), e delegação de tarefas para agentes remotos com busca de agent cards (`a2a/wrapper.py`: `wrap_agent_with_a2a_instance`, `_fetch_agent_cards_concurrently`, `_execute_task_with_a2a`).
- **Adaptadores de agentes externos**: LangGraph e OpenAI Agents (`lib/crewai/src/crewai/agents/agent_adapters/langgraph`, `openai_agents`).
- **Hooks**: decoradores `before_llm_call`, `after_llm_call`, `before_tool_call`, `after_tool_call` (`lib/crewai/src/crewai/hooks/decorators.py`, `llm_hooks.py`, `tool_hooks.py`).
- **Event bus** com listeners e grafo de handlers (`lib/crewai/src/crewai/events/event_bus.py`, `handler_graph.py`).
- **Catálogo de apps da plataforma**: dicionário gerado `PLATFORM_CATALOG` com aplicações e tools (ex.: Airtable), com instruções para regenerar a partir de um YAML de repositório interno (`lib/crewai-core/src/crewai_core/platform_catalog.py`, docstring).
- **API enterprise**: especificações OpenAPI `docs/edge/enterprise-api.base.yaml` e variantes `en`/`ko`/`pt-BR` (só doc; servidor não está no repo).
- **Skills para agentes de codificação**: `npx skills add crewaiinc/skills` (só doc: `README.md`, linha 131).

## 6. Estado, persistência e memória

- **Memória unificada**: classe `Memory` em `lib/crewai/src/crewai/memory/unified_memory.py` com análise por LLM (`memory/analyze.py`), fluxos de codificação e recall (`encoding_flow.py`, `recall_flow.py`), escopos (`memory_scope.py`) e armazenamento plugável: LanceDB padrão (`storage = "lancedb"`) ou Qdrant Edge (`memory/storage/lancedb_storage.py`, `qdrant_edge_storage.py`, `factory.py`).
- **Score composto de recall**: `w_semantic*semântica + w_recency*0,5^(idade_dias/meia_vida) + w_importance*importância` (`lib/crewai/src/crewai/memory/types.py`, `compute_composite_score`).
- **mem0**: só existe o extra `mem0 = ["mem0ai>=2.0.0,<3"]` (`lib/crewai/pyproject.toml`); `git grep -i mem0` em `lib/*.py` não retornou nada (medido).
- **Knowledge/RAG**: `lib/crewai/src/crewai/knowledge/` e `rag/` com backends chromadb e qdrant.
- **Persistência de Flow**: decorador `@persist` e `SQLiteFlowPersistence` com tabelas de `state_json`/`context_json` e lock por caminho (`lib/crewai/src/crewai/flow/persistence/decorators.py`, `sqlite.py`).
- **Checkpoints de execução**: provedores JSON e SQLite (`lib/crewai/src/crewai/state/provider/json_provider.py`, `sqlite_provider.py`), listener e runtime (`state/checkpoint_listener.py`, `runtime.py`); CLI `crewai checkpoint list|info|resume|diff|prune`.
- **Settings da CLI**: `~/.config/crewai/settings.json` (docstring de `Settings` em `lib/crewai-core/src/crewai_core/settings.py`).
- **Tokens**: gravados cifrados com Fernet; a chave fica em arquivo `secret.key` no mesmo diretório de armazenamento, criado com `O_EXCL` e modo `0o600`, diretório `0o700` (`lib/crewai-core/src/crewai_core/token_manager.py`).

## 7. Segurança, isolamento e supply-chain

- **Login**: OAuth2 device flow (RFC 8628) com polling (`lib/crewai-core/src/crewai_core/auth/oauth2.py`); provedores auth0, entra_id, keycloak, okta, workos (`lib/cli/src/crewai_cli/authentication/providers/`); parâmetros OAuth obtidos de `<enterprise_url>/auth/parameters` (`lib/cli/src/crewai_cli/enterprise/main.py`).
- **Settings ocultos/somente leitura**: `HIDDEN_SETTINGS_KEYS` (`config_path`, `tool_repository_username`, `tool_repository_password`) e `READONLY_SETTINGS_KEYS` (`org_name`, `org_uuid`) definidos em `lib/crewai-core/src/crewai_core/settings.py` e reexportados por `lib/cli/src/crewai_cli/config.py`. É restrição de exibição/edição na CLI, não isolamento de processo.
- **Extração de ZIP**: templates remotos descartam membros fora do diretório raiz do zipball e conferem que o `realpath` de destino fica dentro do destino (`lib/cli/src/crewai_cli/remote_template/main.py`, linhas ~221-242).
- **Execução de código**: `allow_code_execution` e `code_execution_mode` estão depreciados; o aviso diz "CodeInterpreterTool is no longer available. Use dedicated sandbox services like E2B or Modal" (`lib/crewai/src/crewai/agent/core.py`). Sandboxes existentes são tools externas: `e2b_sandbox_tool`, `daytona_sandbox_tool` e o code interpreter do Bedrock AgentCore (`lib/crewai-tools/src/crewai_tools/tools/`, `src/crewai_tools/aws/bedrock/code_interpreter/`). Não há sandbox local no núcleo.
- **Fingerprint de agentes**: identificadores UUID para rastreio/auditoria (`lib/crewai/src/crewai/security/fingerprint.py`, `security_config.py`).
- **Supply-chain**:
  - `[tool.uv] exclude-newer = "3 days"` (janela de quarentena para versões recém-publicadas), com exceções datadas por pacote (`pyproject.toml`; repetido em `lib/crewai/pyproject.toml`, `lib/crewai-files/pyproject.toml`, `lib/devtools/pyproject.toml`).
  - Bloco de comentários com dezenas de GHSA/CVE/PYSEC e `override-dependencies` com pisos de versão (pypdf, gitpython, cryptography, urllib3, aiohttp, langchain-core, nltk, torch etc.) (`pyproject.toml`).
  - LiteLLM fixado a uma única versão revisada, justificado por releases comprometidos anteriores (`pyproject.toml`, comentário; `lib/crewai/pyproject.toml`).
  - Actions fixadas por SHA (ex.: `actions/checkout@34e1148…`, `astral-sh/setup-uv@d0cc045…` em `.github/workflows/nightly.yml`, `publish.yml`); `publish.yml` pede `id-token: write`.
  - `vulnerability-scan.yml` roda `pip-audit`; `codeql.yml` presente.
  - bandit: está nas dev-deps e tem `[tool.bandit]` (`pyproject.toml`), mas nenhum workflow o chama (`git grep bandit` em `.github` e `.pre-commit-config.yaml` vazio, medido); na CI as regras de segurança vêm do ruff (`extend-select` inclui `"S"`, rodado em `.github/workflows/linter.yml`).
- **Arquivo de ambiente de teste** versionado na raiz: `.env.test` (conteúdo não reproduzido aqui) [NÃO-VERIFICADO] quanto a conter valores reais.

## 8. Observabilidade, testes, CI e maturidade

- **Telemetria anônima ligada por padrão**: OpenTelemetry exportando para `https://telemetry.crewai.com:4319/v1/traces`; desliga com `OTEL_SDK_DISABLED`, `CREWAI_DISABLE_TELEMETRY` ou `CREWAI_DISABLE_TRACKING` (`lib/crewai-core/src/crewai_core/telemetry.py`, `_is_telemetry_disabled`; `lib/crewai/src/crewai/telemetry/constants.py`). Compartilhar dados completos da crew exige `share_crew=True` (padrão `False`, `lib/crewai/src/crewai/crew.py`).
- **Spans da CLI/login**: `feature_usage_span("login:...")` em `lib/crewai-core/src/crewai_core/auth/oauth2.py`; spans de deploy em `crewai_core/telemetry.py`.
- **Tracing (separado da telemetria)**: consentimento via `has_user_declined_tracing` (`lib/crewai-core/src/crewai_core/user_data.py`), variável `CREWAI_TRACING_ENABLED` e comandos `crewai traces enable|disable|status` (`lib/cli/src/crewai_cli/cli.py`); handlers e convenções semânticas em `lib/crewai/src/crewai/telemetry/tracing/`.
- **Integrações de observabilidade de terceiros** (Datadog, MLflow, Langtrace etc.): aparecem só como páginas de documentação (só doc) [NÃO-VERIFICADO] no código.
- **Testes**: 9.897 funções `def test_`/`async def test_` em `lib/*/tests/` (medido por `git grep`); 604 cassettes YAML (vcrpy/pytest-recording), 595 deles em `lib/crewai/tests/cassettes` (medido). Pytest com `-n auto`, `--timeout=60`, `--block-network`, `asyncio_mode = "strict"` (`pyproject.toml`). Nenhum teste foi executado nesta análise.
- **Tipagem/lint**: mypy `strict = true` com plugin pydantic (`pyproject.toml`, workflow `type-checker.yml`); ruff check + format (`linter.yml`).
- **CI**: 20 workflows em `.github/workflows/` (medido): tests (matriz Python 3.10-3.13 em `tests.yml`), linter, type-checker, codeql, vulnerability-scan, docs-broken-links, pr-size, pr-title (`amannn/action-semantic-pull-request`), nightly, publish, generate-tool-specs, update-test-durations, build-uv-cache, agents-md e agents-md-eval (testam o `AGENTS.md` que o `crewai create` gera), stale, first-contributor-welcome, ftc-require-issue, route-community-issues, close-associated-prs.
- **Conventional Commits**: configuração `[tool.commitizen]` com `schema_pattern` (`pyproject.toml`); na CI o título do PR é validado pela action semantic-pull-request, não pelo commitizen.
- **Docs versionadas**: 64 snapshots `docs/v*`, de `v1.10.0` a `v1.15.47`, mais `docs/edge` (medido). Idiomas: `en`, `ko`, `pt-BR` em `v1.10.0`; `ar` aparece em `v1.15.47` mas não em `v1.10.0` (medido por `ls`). Snapshots são congelados e gerenciados pelo devtools (`AGENTS.md`, "Changing Docs").

## 9. Limitações e lacunas observadas

- Python limitado a `>=3.10,<3.14` (`pyproject.toml`). Vários pisos de segurança só valem em 3.11+ (Pillow 13, filelock 4.2, dnspython 2.9.2, soupsieve 4.0); em 3.10 ficam versões anteriores, explicitado nos comentários de `pyproject.toml` e marcadores em `lib/crewai-files/pyproject.toml`.
- `accelerate` com advisory ignorado no pip-audit até sair release corrigido (comentário com TODO em `pyproject.toml`).
- `HallucinationGuardrail` é no-op no repositório open-source ("no-op version ... for the open-source repository", `lib/crewai/src/crewai/tasks/hallucination_guardrail.py`).
- Processo `consensual` não implementado (`# TODO` em `lib/crewai/src/crewai/process.py`).
- Sem sandbox local para execução de código; o interpretador embutido foi retirado (§7).
- `crewai eval` é experimental e depende de endpoint AMP e avaliador fora do repo (`lib/cli/src/crewai_cli/experimental/__init__.py`).
- Extra `mem0` declarado sem uso no código (§6).
- Telemetria anônima ligada por padrão (opt-out) (§8).
- Repositório dominado por documentação: 47.943 dos 50.699 arquivos são `.mdx` (medido).
- Celular: nenhum arquivo `.swift`, `.kt` ou `.java` (medido); não há superfície móvel.
- Concorrência: além de `max_rpm`, `max_iter` e execuções `async`, não foi investigado limite de paralelismo por nó [NÃO-VERIFICADO].

## 10. Lentes executadas e skips

- **Lente executada**: só a de repositório (leitura estática do clone com Read/Grep, `git ls-files`, `git grep`, `wc`, `sed`, `head`, `ls`). Nenhum código, build, teste ou script do alvo foi executado. Lentes REA (binário/runtime) e mimic (tráfego) não executadas: fora do escopo pedido e exigiriam rodar o alvo.
- **Delegação**: leitura feita diretamente pelo coordenador, sem subagentes (exigência do brief).
- **Ponto de partida**: rascunho GhostCLI `docs/reverse-engineering/rascunhos-ghost/crewai.md` (zylos-next), não conferido. Das ~45 afirmações dele, **12 foram corrigidas ou removidas** e as lacunas `[NÃO CONSTA NO RESUMO]` foram preenchidas. Exemplos:
  1. "bandit integrado ao pipeline de CI (`.github/workflows/linter.yml`)": o `linter.yml` só roda ruff; bandit não aparece em nenhum workflow (medido). Corrigido para "regras S do ruff na CI; bandit só dev-dep".
  2. "Títulos de PR validados via commitizen": `pr-title.yml` usa `amannn/action-semantic-pull-request`; commitizen só tem configuração no `pyproject.toml`.
  3. "Mais de 20 workflows": são exatamente 20 (medido).
  4. "Memória avançada via mem0ai": o extra existe, mas nenhum `.py` referencia mem0 (medido). A memória real é `unified_memory.py` com LanceDB/Qdrant Edge e score composto, que o rascunho não citava.
  5. "A2A: dependência opcional sugerindo capacidade": há implementação completa em `lib/crewai/src/crewai/a2a/` (config cliente/servidor, auth, extensões, delegação).
  6. "Documentação em inglês, português, coreano e árabe desde v1.10.0": `v1.10.0` não tem `ar` (medido).
  7. `HIDDEN_SETTINGS_KEYS` em `crewai_cli/settings/main.py` como "isolamento de permissões": definidos em `crewai_core/settings.py`, só reexportados; é restrição de exibição, não isolamento.
  8. "CLI rastreia login em `authentication/main.py`": os spans de login estão em `crewai_core/auth/oauth2.py`.
  9. "Estado de deploy via lockfiles": reescrito como validação pré-deploy que exige lockfile e geração automática de `uv lock` (`deploy/main.py`, `deploy/validate.py`).
  10. Quatro citações a fontes inexistentes (`[RESUMO DO REPOSITÓRIO]`, `[ÁRVORE DE DIRETÓRIOS]`) substituídas por comandos de medição ou marcadas (só doc).
  11. Integrações de observabilidade de terceiros: rebaixadas para (só doc), pois vinham só de páginas de documentação.
  12. "Execução remota/sandbox via E2B/Daytona": mantido, mas complementado com a retirada do CodeInterpreterTool e a ausência de sandbox local.
- Itens acrescentados que o rascunho não tinha: telemetria ligada por padrão com endpoint e variáveis de opt-out; device flow OAuth2 e 5 provedores; tokens Fernet com chave em `secret.key`; `exclude-newer = "3 days"`; litellm fixado em uma versão; Actions fixadas por SHA; catálogo gerado de 134 mil linhas; hooks LLM/tool; checkpoints JSON/SQLite; adaptadores LangGraph/OpenAI Agents; `HallucinationGuardrail` no-op; contagem de testes e cassettes.

## Funcionalidades marcantes

- **Quarentena de dependências por idade + pisos de CVE documentados**: `exclude-newer = "3 days"` com exceções datadas e `override-dependencies` comentados advisory a advisory, incluindo a fixação de LiteLLM numa única versão revisada (`pyproject.toml`).
- **Memória unificada com análise por LLM e score composto** semântica/recência (meia-vida)/importância, armazenamento plugável LanceDB ou Qdrant Edge (`lib/crewai/src/crewai/memory/unified_memory.py`, `memory/types.py`).
- **A2A cliente e servidor** com agent cards, esquemas de auth e extensão `a2ui` (`lib/crewai/src/crewai/a2a/config.py`, `a2a/wrapper.py`, `a2a/extensions/`).
- **Flows como DSL de eventos** com router, combinadores `and_`/`or_`, human feedback assíncrono, persistência SQLite e variante declarativa (`lib/crewai/src/crewai/flow/dsl/`, `flow/human_feedback.py`, `flow/persistence/sqlite.py`).
- **Checkpoints de execução com diff e resume** pela CLI (`lib/crewai/src/crewai/state/`, `lib/cli/src/crewai_cli/checkpoint_cli.py`, `checkpoint_tui.py`).
- **Skills `SKILL.md` com divulgação progressiva** e distribuição via CLI com cache por organização (`lib/crewai/src/crewai/skills/models.py`, `lib/cli/src/crewai_cli/skills/main.py`).
- **Scaffolding que já gera instruções para agentes de codificação** (`AGENTS.md`, `CLAUDE.md`, `CURSOR.md`, `GEMINI.md`) testadas por workflows próprios (`lib/cli/src/crewai_cli/templates/`, `.github/workflows/agents-md.yml`, `agents-md-eval.yml`).
