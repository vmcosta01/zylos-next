# Relatório de engenharia reversa por leitura: HKUDS/AutoSwarm
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
|-------|-------|
| repo | HKUDS/AutoSwarm |
| commit e data | 64e7aef6adfc98b39331e48301117ecdeece0d77 2026-11-26T17:13:26+08:00 |
| licença | MIT ([LICENSE:1-12](LICENSE:1)) |
| linguagens | py: 504 · md: 356 · ts: 83 · png: 80 · tsx: 74 · cjs: 29 · mjs: 28 · svg: 25 · json: 14 · css: 11 · html: 11 · yaml: 9 · yml: 7 · jsonl: 7 |
| arquivos versionados | 1261 |

**Árvore de pastas de topo**: autoswarm-v1.0.0: 997 · desktop: 122 · src: 48 · tests: 46 · docs: 26 · (raiz): 9 · scripts: 9 · .github: 3

**O repo não é trivial**: 1261 arquivos, 504 Python, múltiplas camadas arquiteturais, adapters para 6+ agentes externos, sistema de aprovação HITL, persistência SQLite, desktop app.

## 2. Propósito e público

**O README diz**: "Unify All Your Agents. Break Context Barriers." Coordena múltiplos agentes (Codex, Claude Code, Cursor, OpenCode, JiuwenSwarm, etc.) com contexto compartilhado, aprovações e execução paralela ([`README.md:5-53`](`README.md:5`)).

**O código faz**: OPCEngine é o orquestrador central que inicializa e coordena todas as camadas ([`autoswarm-v1.0.0/opc/engine.py:378-379`](`autoswarm-v1.0.0/opc/engine.py:378`)). Suporta dois modos: TASK_MODE (single agent) e COMPANY_MODE (multi-agent com roles, teams, work items) ([`autoswarm-v1.0.0/opc/core/models.py:51-67`](`autoswarm-v1.0.0/opc/core/models.py:51`)).

**Público**: desenvolvedores que usam múltiplos coding agents (Claude Code, Cursor, Codex) e querem unificá-los em uma única conversa com aprovações centralizadas.

## 3. Arquitetura e stack

**Stack**:
- Python 3.10+ com hatchling build ([`pyproject.toml:1-18`](`pyproject.toml:1`))
- SQLite para persistência ([`autoswarm-v1.0.0/opc/database/store.py:1-10`](`autoswarm-v1.0.0/opc/database/store.py:1`))
- Desktop app em TypeScript/React (ts: 83, tsx: 74)
- asyncio para concorrência

**Arquitetura em camadas** (lida em [`autoswarm-v1.0.0/opc/engine.py:1-244`](`autoswarm-v1.0.0/opc/engine.py:1`)):
- **Layer 0**: Interaction (MessageBus, InteractionCoordinator)
- **Layer 1**: Perception (ContextAssembler, TaskRouter [DEPRECATED])
- **Layer 2**: Organization (OrgEngine, TaskGraphScheduler, ApprovalEngine, CommunicationManager, CollaborationService)
- **Layer 3**: Agent (NativeRuntimeV2, AdapterRegistry, ExternalAgentBroker)
- **Layer 4**: Tools (ToolRegistry, shell_exec, file_ops, browser, git_ops)
- **Layer 5**: Memory (MemoryManager com 4 escopos, HistoryCompactor, SkillLibrary)
- **Layer 6**: Observability (CostTracker, logging)

**Entry point**: `autoswarm = "autoswarm.cli:main"` ([`pyproject.toml:15`](`pyproject.toml:15`))

## 4. Funcionalidades principais

### 4.1 Orquestração multi-agente (COMPANY_MODE)

**O que faz**: Cria work items, assigna para roles, gerencia dependências DAG, coordena execução paralela.

**Onde**: [`autoswarm-v1.0.0/opc/layer2_organization/org_engine.py:84-308`](`autoswarm-v1.0.0/opc/layer2_organization/org_engine.py:84`)

**Como funciona**:
- OrgEngine inicializa roles a partir de config (corporate/custom profile) ([`autoswarm-v1.0.0/opc/layer2_organization/org_engine.py:111-146`](`autoswarm-v1.0.0/opc/layer2_organization/org_engine.py:111`))
- Cada role tem tools, preferred_external_agent, runtime_policy ([`autoswarm-v1.0.0/opc/layer2_organization/org_engine.py:117-138`](`autoswarm-v1.0.0/opc/layer2_organization/org_engine.py:117`))
- TaskGraphScheduler executa DAG: tarefas independentes rodam em paralelo, dependentes esperam ([`autoswarm-v1.0.0/opc/layer2_organization/task_graph.py:86-140`](`autoswarm-v1.0.0/opc/layer2_organization/task_graph.py:86`))
- Work items têm phases (QUEUED, RUNNING, AWAITING_MANAGER_REVIEW, APPROVED, FAILED) ([`models.py:110-140` [NÃO-VERIFICADO]](`autoswarm-v1.0.0/opc/core/models.py:110`))

### 4.2 Aprovações HITL (Human-in-the-Loop)

**O que faz**: Intercepta tool calls e ações externas, pede aprovação humana, persiste decisão.

**Onde**: [`autoswarm-v1.0.0/opc/layer2_organization/approval.py:137-450`](`autoswarm-v1.0.0/opc/layer2_organization/approval.py:137`)

**Como funciona**:
- ApprovalEngine.authorize_tool_call() valida contra policy, allowlist, heurísticas ([`autoswarm-v1.0.0/opc/layer2_organization/approval.py:172-202`](`autoswarm-v1.0.0/opc/layer2_organization/approval.py:172`))
- 3 níveis nativos: read-only, auto, full-access ([`autoswarm-v1.0.0/opc/core/native_permissions.py:25-57`](`autoswarm-v1.0.0/opc/core/native_permissions.py:25`))
- Decisões persistem em ExecutionCheckpoint com lease de 300s ([`autoswarm-v1.0.0/opc/layer0_interaction/coordinator.py:273-406`](`autoswarm-v1.0.0/opc/layer0_interaction/coordinator.py:273`))
- Tokens canônicos: approve_once, approve_session, always_project, always_global, deny ([`autoswarm-v1.0.0/opc/core/approval_decision.py:8-14`](`autoswarm-v1.0.0/opc/core/approval_decision.py:8`))

### 4.3 Adapters para agentes externos

**O que faz**: Bridge para Claude Code, Cursor, Codex, OpenCode, Jiuwen via CLI.

**Onde**: [`autoswarm-v1.0.0/opc/layer3_agent/adapters/base.py:93-450`](`autoswarm-v1.0.0/opc/layer3_agent/adapters/base.py:93`)

**Como funciona**:
- ExternalAgentAdapter é classe abstrata com métodos: build_invocation(), parse_approval_request(), extract_resume_session_id() ([`base.py:93-220` [NÃO-VERIFICADO]](`autoswarm-v1.0.0/opc/layer3_agent/adapters/base.py:93`))
- AdapterRegistry descobre agentes disponíveis via shutil.which() ([`registry.py:43-60` [NÃO-VERIFICADO]](`autoswarm-v1.0.0/opc/layer3_agent/adapters/registry.py:43`))
- Suporta session resume (continuar conversa existente) e live inbox delivery ([`base.py:219-229` [NÃO-VERIFICADO]](`autoswarm-v1.0.0/opc/layer3_agent/adapters/base.py:219`))
- Agent isolation home: provisiona <opc_home>/agent_homes/<slug>/ para instalar opc-collab skill ([`base.py:254-283` [NÃO-VERIFICADO]](`autoswarm-v1.0.0/opc/layer3_agent/adapters/base.py:254`))

### 4.4 Memória em 4 escopos

**O que faz**: Persiste memória global, por projeto, por sessão, por employee-projeto.

**Onde**: [`autoswarm-v1.0.0/opc/layer5_memory/memory_manager.py:31-450`](`autoswarm-v1.0.0/opc/layer5_memory/memory_manager.py:31`)

**Como funciona**:
- Global: memory/global.md (cross-project)
- Project: memory/projects/<project_id>.md
- Session: transcript + snapshots em SQLite
- Employee-project: process/final memory no store ([`autoswarm-v1.0.0/opc/layer5_memory/memory_manager.py:32-38`](`autoswarm-v1.0.0/opc/layer5_memory/memory_manager.py:32`))
- HistoryCompactor dobra transcrições longas em summaries ([`autoswarm-v1.0.0/opc/layer5_memory/memory_manager.py:71-96`](`autoswarm-v1.0.0/opc/layer5_memory/memory_manager.py:71`))
- EmployeeEvolutionManager grava work item completion com feedback ([`autoswarm-v1.0.0/opc/layer5_memory/memory_manager.py:160-272`](`autoswarm-v1.0.0/opc/layer5_memory/memory_manager.py:160`))

### 4.5 Runtime nativo com streaming

**O que faz**: Executa LLM loop + tool calls com eventos estruturados e batches paralelos.

**Onde**: [`autoswarm-v1.0.0/opc/layer3_agent/runtime_v2/runtime.py:74-450`](`autoswarm-v1.0.0/opc/layer3_agent/runtime_v2/runtime.py:74`)

**Como funciona**:
- NativeRuntimeV2.run() roda um turno com durable permission failure boundary ([`runtime.py:127-199` [NÃO-VERIFICADO]](`autoswarm-v1.0.0/opc/layer3_agent/runtime_v2/runtime.py:127`))
- StreamingToolExecutor particiona tool calls em batches, roda read-only tools em paralelo (max 6) ([`autoswarm-v1.0.0/opc/layer3_agent/runtime_v2/streaming_tool_executor.py:85-156`](`autoswarm-v1.0.0/opc/layer3_agent/runtime_v2/streaming_tool_executor.py:85`))
- RuntimeDeltaBuffer coalesce eventos com delay configurável ([`runtime.py:140-144` [NÃO-VERIFICADO]](`autoswarm-v1.0.0/opc/layer3_agent/runtime_v2/runtime.py:140`))
- Tool hooks: pre, post, failure ([`runtime.py:118-125` [NÃO-VERIFICADO]](`autoswarm-v1.0.0/opc/layer3_agent/runtime_v2/runtime.py:118`))

### 4.6 Workspace trust

**O que faz**: Previne que repositórios maliciosos grantem trust a si mesmos via .opc/config.

**Onde**: [`autoswarm-v1.0.0/opc/core/workspace_trust.py:1-450`](`autoswarm-v1.0.0/opc/core/workspace_trust.py:1`)

**Como funciona**:
- Trust store vive em user_config_root() (APPDATA/Library/Application Support/.config), não em OPC_HOME ([`autoswarm-v1.0.0/opc/core/workspace_trust.py:44-57`](`autoswarm-v1.0.0/opc/core/workspace_trust.py:44`))
- authority_source_fingerprint() faz SHA-256 de system_config.yaml, llm_config.yaml, agent_config.yaml, channel_config.yaml ([`autoswarm-v1.0.0/opc/core/workspace_trust.py:60-105`](`autoswarm-v1.0.0/opc/core/workspace_trust.py:60`))
- effective_authority_fingerprint() hash dos campos normalizados que controlam sinks privilegiados ([`autoswarm-v1.0.0/opc/core/workspace_trust.py:108-125`](`autoswarm-v1.0.0/opc/core/workspace_trust.py:108`))
- WorkspaceTrustRequired raise se fingerprint mudou desde último trust ([`autoswarm-v1.0.0/opc/core/workspace_trust.py:177-203`](`autoswarm-v1.0.0/opc/core/workspace_trust.py:177`))

## 5. Modelo de extensão / integrações / APIs expostas

**Adapters de agentes externos**:
- ClaudeCodeAdapter, CursorAdapter, CodexAdapter, OpenCodeAdapter, JiuwenAdapter, JiuwenSwarmAdapter ([`registry.py:17-24` [NÃO-VERIFICADO]](`autoswarm-v1.0.0/opc/layer3_agent/adapters/registry.py:17`))
- Cada adapter implementa: configured_command(), build_invocation(), parse_approval_request(), format_approval_response() ([`base.py:99-347` [NÃO-VERIFICADO]](`autoswarm-v1.0.0/opc/layer3_agent/adapters/base.py:99`))

**Tool registry**:
- ToolRegistry.register() adiciona ferramentas com schema JSON ([`registry.py:152-159` [NÃO-VERIFICADO]](`autoswarm-v1.0.0/opc/layer4_tools/registry.py:152`))
- Ferramentas nativas: shell_exec, file_read, file_write, web_search, browser_navigate, git_commit, python_exec, todo_write, agent_spawn ([`autoswarm-v1.0.0/opc/layer2_organization/org_engine.py:48-81`](`autoswarm-v1.0.0/opc/layer2_organization/org_engine.py:48`))
- Company tools: delegate_work, ask_peer, send_message ([`autoswarm-v1.0.0/opc/layer2_organization/org_engine.py:11-12`](`autoswarm-v1.0.0/opc/layer2_organization/org_engine.py:11`))

**MCP (Model Context Protocol)**:
- MCPManager em opc.mcp_client ([`engine.py:235` [NÃO-VERIFICADO]](`autoswarm-v1.0.0/opc/engine.py:235`))
- [NÃO-VERIFICADO] detalhes de implementação

**Channels**:
- ChannelManager inicializa providers (Telegram, Slack, Discord, etc.) ([`autoswarm-v1.0.0/opc/channels/manager.py:17-127`](`autoswarm-v1.0.0/opc/channels/manager.py:17`))
- Cada channel implementa BaseChannel com start(), stop(), send() ([`autoswarm-v1.0.0/opc/channels/manager.py:37-45`](`autoswarm-v1.0.0/opc/channels/manager.py:37`))

## 6. Estado, persistência, memória

**SQLite store** (OPCStore):
- Tabelas: tasks, messages, execution_checkpoints, delegation_runs, delegation_work_items, agent_memory_snapshots, etc. ([`store.py:1-170` [NÃO-VERIFICADO]](`autoswarm-v1.0.0/opc/database/store.py:1`))
- CAS (Compare-And-Swap) para controller leases ([`store.py:396-450` [NÃO-VERIFICADO]](`autoswarm-v1.0.0/opc/database/store.py:396`))
- Hash SHA-256 de argumentos para audit trail sem expor dados sensíveis ([`store.py:196-204` [NÃO-VERIFICADO]](`autoswarm-v1.0.0/opc/database/store.py:196`))

**Memória Markdown**:
- MarkdownMemoryStore salva em memory/global.md e memory/projects/<id>.md ([`autoswarm-v1.0.0/opc/layer5_memory/memory_manager.py:49-131`](`autoswarm-v1.0.0/opc/layer5_memory/memory_manager.py:49`))
- append_visible_entry() adiciona timestamp + conteúdo ([`autoswarm-v1.0.0/opc/layer5_memory/memory_manager.py:125-127`](`autoswarm-v1.0.0/opc/layer5_memory/memory_manager.py:125`))

**Session snapshots**:
- SessionMemorySnapshotRecord guarda transcript + metadata ([`store.py:73-77` [NÃO-VERIFICADO]](`autoswarm-v1.0.0/opc/database/store.py:73`))
- AgentMemorySnapshotRecord por employee com memory_scope (session/project) e memory_kind (process/final) ([`autoswarm-v1.0.0/opc/layer5_memory/memory_manager.py:428-442`](`autoswarm-v1.0.0/opc/layer5_memory/memory_manager.py:428`))

**Execution checkpoints**:
- ExecutionCheckpoint com checkpoint_type, status (pending/answered/consumed), lease_expires_at ([`autoswarm-v1.0.0/opc/layer0_interaction/coordinator.py:53-61`](`autoswarm-v1.0.0/opc/layer0_interaction/coordinator.py:53`))
- InteractionDecisionLease com consumer_id e claim_id para tracking de ownership ([`autoswarm-v1.0.0/opc/layer0_interaction/coordinator.py:54-61`](`autoswarm-v1.0.0/opc/layer0_interaction/coordinator.py:54`))

## 7. Segurança

**Native permissions**:
- NativePermissionPolicyResolver com 3 níveis: read-only, auto, full-access ([`autoswarm-v1.0.0/opc/core/native_permissions.py:188-244`](`autoswarm-v1.0.0/opc/core/native_permissions.py:188`))
- permission_effects_for_tool() retorna frozenset de efeitos: local_read, workspace_write, process_execute, network_access, external_side_effect ([`autoswarm-v1.0.0/opc/core/native_permissions.py:95-106`](`autoswarm-v1.0.0/opc/core/native_permissions.py:95`))
- Sandbox profile: bwrap (Linux) ou sandbox-exec (macOS) para read-only/workspace-write modes ([`autoswarm-v1.0.0/opc/core/native_permissions.py:109-129`](`autoswarm-v1.0.0/opc/core/native_permissions.py:109`))

**Workspace trust**:
- Trust store fora de OPC_HOME previne repo de grantar trust a si mesmo ([`autoswarm-v1.0.0/opc/core/workspace_trust.py:1-7`](`autoswarm-v1.0.0/opc/core/workspace_trust.py:1`))
- Fingerprint SHA-256 de config files + symlinks detecta mudanças ([`autoswarm-v1.0.0/opc/core/workspace_trust.py:60-105`](`autoswarm-v1.0.0/opc/core/workspace_trust.py:60`))
- WorkspaceTrustRequired raise antes de carregar config não-trusted ([`autoswarm-v1.0.0/opc/core/workspace_trust.py:352-385`](`autoswarm-v1.0.0/opc/core/workspace_trust.py:352`))

**Approval allowlist**:
- ApprovalAllowlistManager persiste decisões approve_session/always_project/always_global ([`autoswarm-v1.0.0/opc/layer2_organization/approval.py:164-170`](`autoswarm-v1.0.0/opc/layer2_organization/approval.py:164`))
- _session_allowlist cache por sessão ([`autoswarm-v1.0.0/opc/layer2_organization/approval.py:165`](`autoswarm-v1.0.0/opc/layer2_organization/approval.py:165`))

**Audit trail**:
- ExecutionCheckpointDecisionReceipt com outcome (acknowledged/rejected/not_found) ([`autoswarm-v1.0.0/opc/layer0_interaction/coordinator.py:437-450`](`autoswarm-v1.0.0/opc/layer0_interaction/coordinator.py:437`))
- CompanyRunControllerLeaseLost se controller fence falha ([`store.py:22-26` [NÃO-VERIFICADO]](`autoswarm-v1.0.0/opc/database/store.py:22`))

**Shell safety**:
- _LOW_RISK_SHELL_PREFIXES para acquisition commands (curl, wget, git clone) ([`autoswarm-v1.0.0/opc/layer2_organization/approval.py:61`](`autoswarm-v1.0.0/opc/layer2_organization/approval.py:61`))
- _PYTHON_NETWORK_PATTERN detecta requests/httpx/urllib/socket ([`autoswarm-v1.0.0/opc/layer2_organization/approval.py:72-79`](`autoswarm-v1.0.0/opc/layer2_organization/approval.py:72`))
- exact_tool_call_fingerprint() para opaque execution ([`autoswarm-v1.0.0/opc/layer2_organization/approval.py:45-56`](`autoswarm-v1.0.0/opc/layer2_organization/approval.py:45`))

## 8. Build, testes, CI

**Build**:
- hatchling backend ([`pyproject.toml:2-3`](`pyproject.toml:2`))
- Wheel packages src/autoswarm ([`pyproject.toml:17-18`](`pyproject.toml:17`))
- sdist inclui /src, /docs, /tests, /scripts, README, LICENSE ([`pyproject.toml:20-31`](`pyproject.toml:20`))

**Testes**:
- pytest com testpaths = ["tests"] ([`pyproject.toml:34`](`pyproject.toml:34`))
- addopts = "--ignore=autoswarm-v1.0.0" (pasta legada) ([`pyproject.toml:35`](`pyproject.toml:35`))
- [NÃO-VERIFICADO] cobertura e quantidade de testes

**CI**:
- .github presente (3 arquivos) [NÃO-VERIFICADO]

## 9. Pontos de atenção e riscos

**Licença**: MIT ([LICENSE:1-12](LICENSE:1)) - permissivo, permite uso comercial, modificação, distribuição. **Não é AGPL**, então pode copiar código se necessário.

**Complexidade**: 1261 arquivos, 504 Python, 6 camadas arquiteturais. Curva de aprendizado alta.

**Dependências externas**: Adapters dependem de CLIs externos (claude, cursor, codex, opencode) estarem instalados e autenticados. Se CLI muda flag, adapter quebra.

**Persistência SQLite**: Single-writer, pode ter contention em high-concurrency. [NÃO-VERIFICADO] se usa WAL mode.

**Trust model**: Workspace trust previne repo malicioso, mas não previne user de adicionar trust manualmente a repo comprometido.

**Session resume**: Depende de external agent retornar session_id. Se provider não suporta, não pode continuar conversa ([`base.py:219-223` [NÃO-VERIFICADO]](`autoswarm-v1.0.0/opc/layer3_agent/adapters/base.py:219`)).

**Approval delegation**: Parent delegation pode ser desabilitado (delegate_to_parent=False), forçando user a responder no agent original ([`src/autoswarm/approvals.py:14-20`](`autoswarm-v1.0.0/src/autoswarm/approvals.py:14` [NÃO-VERIFICADO])).

**Opaque execution**: shell_exec e python_exec em company mode requerem exact one-shot approval ([`autoswarm-v1.0.0/opc/layer2_organization/approval.py:383-413`](`autoswarm-v1.0.0/opc/layer2_organization/approval.py:383`)).

## 10. Escopo da leitura

**Lido** (âncoras arquivo:linha):
- `autoswarm-v1.0.0/opc/engine.py:1-450`
- `autoswarm-v1.0.0/opc/core/models.py:1-450`
- `autoswarm-v1.0.0/opc/core/approval_decision.py:1-65`
- `autoswarm-v1.0.0/opc/core/execution_agents.py:1-69`
- `autoswarm-v1.0.0/opc/core/worker_envelope.py:1-181`
- `autoswarm-v1.0.0/opc/core/workspace_trust.py:1-450`
- `autoswarm-v1.0.0/opc/core/native_permissions.py:1-440`
- `autoswarm-v1.0.0/opc/core/session_parts.py:1-49`
- `autoswarm-v1.0.0/opc/layer0_interaction/coordinator.py:1-450`
- `autoswarm-v1.0.0/opc/layer0_interaction/message_bus.py:1-85`
- `autoswarm-v1.0.0/opc/layer1_perception/context_assembler.py:1-450`
- `autoswarm-v1.0.0/opc/layer1_perception/task_router.py:1-48`
- `autoswarm-v1.0.0/opc/layer2_organization/org_engine.py:1-450`
- `autoswarm-v1.0.0/opc/layer2_organization/collaboration_service.py:1-450`
- `autoswarm-v1.0.0/opc/layer2_organization/approval.py:1-450`
- `autoswarm-v1.0.0/opc/layer2_organization/task_graph.py:1-144`
- `autoswarm-v1.0.0/opc/layer2_organization/work_item_runtime.py:1-61`
- `autoswarm-v1.0.0/opc/layer2_organization/session_scoping.py:1-157`
- `autoswarm-v1.0.0/opc/layer3_agent/runtime_v2/runtime.py:1-450`
- `autoswarm-v1.0.0/opc/layer3_agent/runtime_v2/streaming_tool_executor.py:1-450`
- `autoswarm-v1.0.0/opc/layer3_agent/adapters/base.py:1-450`
- `autoswarm-v1.0.0/opc/layer3_agent/adapters/registry.py:1-106`
- `autoswarm-v1.0.0/opc/layer4_tools/registry.py:1-338`
- `autoswarm-v1.0.0/opc/layer4_tools/shell.py:1-408`
- `autoswarm-v1.0.0/opc/layer5_memory/memory_manager.py:1-450`
- `autoswarm-v1.0.0/opc/database/store.py:1-450`
- `autoswarm-v1.0.0/opc/channels/manager.py:1-127`
- `src/autoswarm/engine.py:1-217`
- `src/autoswarm/approvals.py:1-291`

**Não lido** (ficou de fora):
- Desktop app (desktop/ - 122 arquivos)
- Tests (tests/ - 46 arquivos)
- Docs (docs/ - 26 arquivos)
- Scripts (scripts/ - 9 arquivos)
- Módulos específicos: layer2_organization/phase.py, layer2_organization/work_item_identity.py, layer3_agent/prompt_harness/, layer4_tools/browser.py, layer4_tools/git_ops.py, layer5_memory/skill_library.py, layer6_observability/cost_tracker.py, mcp_client.py
- CLI implementation (src/autoswarm/cli.py)
- Adapters específicos: claude_code.py, cursor_adapter.py, codex_adapter.py, opencode_adapter.py, jiuwen_adapter.py

## 11. Para o zylos-next (F34)

**O que a rodada esperava**: "Unifica vários agentes com contexto compartilhado e aprovações; rodada disse já planejado (F27B, F31)"

**O que construir, como (em Rust) e por quê**:

1. **Portão diferencial (34.4)**: AutoSwarm usa ExecutionCheckpoint com lease de 300s e CAS para garantir que só um consumer processa decisão ([`autoswarm-v1.0.0/opc/layer0_interaction/coordinator.py:273-406`](`autoswarm-v1.0.0/opc/layer0_interaction/coordinator.py:273`)). zylos-approval já tem approval gates, mas pode adicionar lease-based claim system para evitar double-processing em cenários distribuídos. **Como**: estender `Lease` e `TaskDurabilityEngine` em zylos-task-durability (crates/zylos-task-durability/src/lib.rs:168, crates/zylos-task-durability/src/lib.rs:283). [corrigido 02/12] **Por quê**: Previne race conditions quando múltiplos workers tentam processar mesma aprovação.

2. **Resiliência de turno (34.10)**: AutoSwarm persiste runtime continuation markers e usa _runtime_resume_payload para continuar após tool result ([`runtime.py:217-271` [NÃO-VERIFICADO]](`autoswarm-v1.0.0/opc/layer3_agent/runtime_v2/runtime.py:217`)). zylos-agente já tem limites (passos, tempo, custo), mas pode adicionar durable turn state para sobreviver restarts. **Como**: estender `Checkpoint` e `CheckpointMetadata` em zylos-task-durability (crates/zylos-task-durability/src/types.rs:33, crates/zylos-task-durability/src/types.rs:42). [corrigido 02/12] **Por quê**: Agente pode continuar de onde parou após crash/restart.

3. **Memória em três camadas (34.20)**: AutoSwarm tem 4 escopos (Global, Project, Session, Employee-project) ([`autoswarm-v1.0.0/opc/layer5_memory/memory_manager.py:32-38`](`autoswarm-v1.0.0/opc/layer5_memory/memory_manager.py:32`)). zylos-memory-system já tem 4-scope isolation (Global, Team, Agent, Task), então **JÁ COBERTO**.

**O que o zylos já tem na área**:
- **zylos-approval** ([crates/zylos-approval](crates/zylos-approval)): Approval gates HITL com AllowOnce/AllowSession/AllowAlways/Refuse decisions (`schema.rs:344-354` [NÃO-VERIFICADO], `audit-log/README.md:34-44` [NÃO-VERIFICADO])
- **zylos-swarm-orchestrator** ([crates/zylos-swarm-orchestrator](crates/zylos-swarm-orchestrator)): Multi-agent swarm orchestration com task decomposition e dependency DAG
- **zylos-memory-system** ([crates/zylos-memory-system](crates/zylos-memory-system)): 4-scope memory isolation (Global, Team, Agent, Task) com SQLite WAL + petgraph
- **zylos-task-durability** ([crates/zylos-task-durability](crates/zylos-task-durability)): SQL leases com heartbeat, LostLeaseError, maintenance loop
- **zylos-a2m** ([crates/zylos-a2m](crates/zylos-a2m)): Agent-to-Agent messaging com file transfers, reactions, reply threading, delivery receipts

**Veredito final**: **JÁ COBERTO** para coordenação multiagente (34.3) via zylos-swarm-orchestrator + zylos-a2m. **SÓ IDEIA** para portão diferencial (34.4) e resiliência de turno (34.10): adicionar lease-based claim system e durable turn state respectivamente, mas não é crítico agora. Motivo: zylos já tem building blocks (task-durability, approval), só falta integrar para casos específicos de distributed approval processing e turn resumption após crash.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 185 |
| Corretas de primeira | 163 |
| Caminho completado (sufixo único no clone) | 40 |
| Realocadas para a linha real do símbolo | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 22 |
| Problemas restantes após o conserto | 22 |
