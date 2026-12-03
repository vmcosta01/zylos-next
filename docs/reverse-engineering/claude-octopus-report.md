# Relatório de engenharia reversa por leitura: nyldn/claude-octopus

> <span style="color:#d4943a">Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.</span>
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> `[NÃO-VERIFICADO]` = não conferido no código.
> Paleta adotada: **obsidian-amber** (ferramenta de terminal/engenharia) — âmbar `#d4943a`, laranja-queimado `#b85c2a`, pergaminho `#e8dcc4`.
> Verificação 02/12 (espectro + GhostCLI, juiz≠gerador): 134 afirmações centrais conferidas contra o código do repo e do zylos; 14 edições aplicadas (5 correções de conteúdo, 9 marcadas [NÃO-VERIFICADO], 0 sobre o estado do zylos); 9 propostas do verificador descartadas por filtro mecânico.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | `github.com/nyldn/claude-octopus` (`package.json:57` `repository.url`) |
| Commit | `74c0f6373a044c46128b0e0300b831c4cbaab740`, 2026-12-01. Clone raso: `raso=true` no cabeçalho medido |
| Versão | `11.32.0` (`package.json:3`, `README.md:16` badge) |
| Licença | **MIT** (`LICENSE:1-22`; `package.json:71`) |
| Nome do pacote | `@anthropic-plugins/claude-octopus` (`package.json:2`) — o nome é autoatribuído e **não** reflete filiação; o README avisa explicitamente que o projeto é independente (`README.md:7`) |
| Engines | `node >=18` (`package.json:73`) |
| Provenance | `publishConfig.provenance = true` (`package.json:77`) |
| Linguagens | Shell/Bash (núcleo, `sh=804`), Markdown (docs/skills, `md=510`), Python (helpers/avaliadores, `py=94`), YAML (config/workflows, `yaml=76`+`yml=7`), JSON (schemas/estado, `json=74`), TypeScript (MCP server, `ts=42`+`tsx=1`+`mts=1`), CSV/TSV (`csv=38`, `tsv=6`) [NÃO-VERIFICADO] |
| Arquivos versionados | **1688** (cabeçalho medido) |

Medição de tamanho (contagem de arquivos por extensão vinda do cabeçalho; linhas não foram recontadas):

| Ext. | Arquivos |
|---|---|
| .sh | 804 |
| .md | 510 |
| .py | 94 |
| .yaml | 76 |
| .json | 74 |
| .ts | 42 |
| .csv | 38 |
| .yml | 7 |
| (sem ext.) | 7 |
| .tsv | 6 |
| .template | 6 |
| .mjs | 4 |
| .txt | 3 |
| .js | 3 |
| .css | 3 |
| .table | 2 |
| outros (.gitignore, .svg, .gif, .jpg, .npmignore, .map, .tsx, .mts, .toml) | 1 cada |

Distribuição de diretórios (contagem do cabeçalho): `tests/unit:523`, `scripts/lib:121`, `vendors/ui-ux-pro-max-skill:71`, `scripts/helpers:66`, `scripts/token-extraction:59`, `.claude/skills:58`, `.cursor-plugin/commands:57`, `agents/personas:31`, `tests/fixtures:26`, `tests/smoke:16`, `.claude/agents:10`, `.github/agents:10`, `agents/droids:10`, `codex-skills/blocks:10`, `skills/blocks:10`, `config/providers:7`, `config/templates:7`, além de `skills/flow-*`, `codex-skills/skill-*` e `tests/{benchmark,integration,live,helpers}`. [NÃO-VERIFICADO]

## 2. Propósito e público

- **O código faz:** orquestrador multi-LLM em shell que roda sobre o **Claude Code** como plugin (`scripts/orchestrate.sh` é o entrypoint, `package.json:5`). Distribui prompts para até doze provedores externos, Codex, Antigravity (`agy`), Copilot, Qwen, Ollama, Perplexity, OpenRouter, OrcaRouter, OpenCode, Cursor CLI, Grok, Kimi Code (`README.md:3`), e consolida respostas em *councils*, *debates*, *research*, *design-ui-ux*, *tdd*, *security*, *prd* (`README.md:483-497`). O fluxo principal é **Double Diamond** (`probe → grasp → tangle → ink`) e o macro-fluxo `embrace` encadeia as quatro fases (`skills/skill-parallel-agents/SKILL.md:267-332`). [corrigido 02/12]
- O README diz "Claude-native first, Octopus for escalation" (`README.md:5`): a planta é dormente por padrão e só acorda em comandos `/octo:*` (`README.md:191-204`).
- **Público:** usuários de Claude Code, Codex CLI, Cursor (via MCP), OpenCode e Factory Droid (`README.md:176-383`). Há instalação específica para WSL (`README.md:325-358`) e modo remoto (`README.md:442-481`).
- O repositório também hospeda um **MCP server** em `mcp-server/` (`README.md:295-323`) e um **CI workflow** de review automático de PRs com fallback para GitHub Copilot (`.github/workflows/claude-octopus.yml:178-220`).

## 3. Arquitetura e stack

A arquitetura é **shell-centric**: `scripts/orchestrate.sh` é o dispatcher monolítico que carrega libs de `scripts/lib/*.sh` (121 arquivos) e expõe subcomandos via `case` interno. Skills e commands são Markdown front-matter que o Claude Code lê e que resolvem para invocações do runner shell.

| Camada | Diretório/módulo | Peças-chave (âncora) |
|---|---|---|
| Orquestrador | `scripts/orchestrate.sh` | dispatcher de `council`, `embrace`, `probe/grasp/tangle/ink`, `auto`, `grapple`, `squeeze`, `code-review` (`tests/unit/test-pr-review-workflow.sh:15-27` valida alvos) |
| Libs de domínio | `scripts/lib/` | `council.sh` (6892 linhas), `parallel.sh` (1348 linhas), `benchmark-routing.sh`, `provider-failure.sh`, `event-monitor.sh`, `pr-review-state.sh`, `provider-policy.sh`, `provider-registry.sh`, `openai-compatible.sh`, `quota-watcher.sh` |
| Helpers | `scripts/helpers/` | `check-providers.sh`, `council-run-state.py`, `council-wait.sh`, `output-claim.py`, `ensure-plugin-root.sh`, `confined-read.py` [NÃO-VERIFICADO] |
| Commands (Markdown) | `commands/` | `council.md` e família; cada um exige `"$CLAUDE_PLUGIN_ROOT/scripts/orchestrate.sh" <sub> $ARGUMENTS` (`commands/council.md:14-22`) |
| Skills (Markdown) | `skills/`, `codex-skills/`, `.claude/skills/` | `skill-council`, `skill-parallel-agents`, `flow-parallel`, `skill-debug`, `skill-tdd`, `skill-code-review`, `skill-security-audit` |
| Personas | `agents/personas/` | 31 personas (`README.md:29`); roteamento em `agents/config.yaml:52-533` |
| Workflows declarativos | `config/workflows/schema.yaml` | schema YAML de fases/transições/quality gates (`config/workflows/schema.yaml:21-52`) [NÃO-VERIFICADO] |
| MCP server | `mcp-server/` | Node/TS, entry `mcp-server/src/index.ts` (`README.md:314`) |
| CI/CD | `.github/workflows/` | `claude-octopus.yml` (review/PR), `test.yml` (suite completa) |
| Schemas | `schemas/` | `design-review-synthesis-v1.schema.json` (JSON Schema 2020-12) |
| Hooks | `hooks/` | `agent-teams-phase-gate.sh` (TaskCompleted → quality gate) |
| Estado | `~/.claude-octopus/` | results, agents/registry, reactions/inbox, pr-state, bridge/task-ledger.json |

Stack efetiva em runtime: **Bash 3.2+** (floor documentado em `.github/workflows/test.yml:122-127` por causa do `/bin/bash` do macOS) [NÃO-VERIFICADO], **Python 3** para helpers JSON (`council-run-state.py`, `confined-read.py`, WBS validator em `skills/flow-parallel/SKILL.md:177-205`), **jq** obrigatório para quase toda lib (`scripts/lib/parallel.sh:667-684`), **gh** (GitHub CLI) para reações e PR reviews (`scripts/reactions.sh:171-176`, `.github/workflows/claude-octopus.yml:85`), **git worktree** para isolamento de WPs (`skills/flow-parallel/SKILL.md:450-488`), **Node ≥18** só para o MCP server. [corrigido 02/12]

## 4. Funcionalidades principais

- **Council multi-LLM** (`/octo:council`): goal `advice|decision|plan|implement|review`, domain `auto|architecture|product|security|business|research|docs`, style `balanced|adversarial|implementation|executive|red-team`, depth `quick|standard|deep`, members `auto|3|5|7`, persona pin, worktree isolation, budget em USD, corpus-mode `off|append|require`, research-first (`commands/council.md:84-101`, `skills/skill-council/SKILL.md:91-101`).
- **Procedimento do council** em 5 passos: independent advice → cross-critique → revision → chair synthesis → ratify/veto (`skills/skill-council/SKILL.md:114-121`). Verifier, red-team, security, legal, finance e medical personas podem vetar.
- **Double Diamond**: `probe`, `grasp`, `tangle`, `ink` encadeados via `embrace` com passagem automática de contexto (`skills/skill-parallel-agents/SKILL.md:267-332`).
- **Crossfire**: `grapple` (debate adversarial) e `squeeze` (red-team/blue-team) (`skills/skill-parallel-agents/SKILL.md:334-413`); princípios `security|performance|maintainability|general`.
- **Auto-routing**: `orchestrate.sh auto <prompt>` escolhe fase por palavras-chave (`skills/skill-parallel-agents/SKILL.md:417-437`).
- **Parallel / Team of Teams**: WBS em `.octo/parallel/wbs.json`, work packages WP-1..WP-N em git worktrees isolados, waves por dependência, monitor com timeout de 600s por wave (`skills/flow-parallel/SKILL.md:130-774`).
- **Reactions engine**: `scripts/reactions.sh` detecta eventos `ci_failed|changes_requested|approved|stuck|review_pending|merged` e dispara `forward_logs|forward_comments|notify|escalate|auto_merge` (`scripts/reactions.sh:35-44`, `:436-545`).
- **PR state round-aware**: `scripts/lib/pr-review-state.sh` mantém histórico por `(host,repo,pr)` e classifica findings em `addressed|persistent|new|regressed` (`scripts/lib/pr-review-state.sh:97-119`).
- **Agent registry** + **output claim**: `scripts/lib/parallel.sh:274-490` implementa lock de owner, reconciliação de seats órfãos e reclamação de outputs de runs que morreram.
- **HUD de eventos**: `scripts/lib/event-monitor.sh` faz tail colorido do JSONL de eventos (`scripts/lib/event-monitor.sh:77-99`).
- **Provider probe**: `octo_provider_probe` classifica 401/402 como `dead`, 403 como disponível (LiteLLM proxy), 429 como quota, erros de rede como fail-open (`tests/unit/test-provider-health-probe.sh:155-315`).
- **Benchmark routing**: `scripts/lib/benchmark-routing.sh` (referenciado em `scripts/lib/council.sh:84`) carrega snapshots do BullshitBench com peso de frescor (`tests/unit/test-council-command.sh:421-452`).

## 5. Modelo de extensão / integrações / APIs expostas

- **MCP server** em `mcp-server/src/index.ts` (`README.md:314`) exporta ferramentas `octopus_discover`, `octopus_review`, etc. para Cursor. Node ≥18, `OPENAI_API_KEY` como env (`README.md:309-321`).
- **Plugin system** do Claude Code: `.claude-plugin/plugin.json` registra `commands/` e `skills/`; validação em `tests/unit/test-council-command.sh:17-34`.
- **Skills Markdown** com front-matter (`disable-model-invocation`, `effort`, `execution_mode`, `validation_gates`, `aliases`) em `skills/skill-council/SKILL.md:1-6` e `skills/flow-parallel/SKILL.md:1-19`.
- **Hooks** do Claude Code: `hooks/agent-teams-phase-gate.sh` consome `task_id` via stdin, grava `bridge/task-ledger.json` e devolve `{decision,reason}` (`hooks/agent-teams-phase-gate.sh:19-67`).
- **Provider registry**: `scripts/lib/provider-registry.sh` e `scripts/lib/provider-policy.sh` (citados em `scripts/lib/council.sh:17-22`) — lista canônica de provedores acessada por `octo_provider_ids council`.
- **Agent spec**: `scripts/lib/agent-spec.sh` provê `octo_agent_spec_provider`, `octo_agent_spec_model_family`, `octo_agent_spec_slug` (`scripts/lib/council.sh:623`, `scripts/lib/parallel.sh:797-857`).
- **Config do usuário**: `~/.claude-octopus/config/providers.json` (wizard `/octo:model-config` grava `routing.features.parallel`, consumido por `_fan_out_agents_from_config` em `scripts/lib/parallel.sh:20-35`).
- **Corpus workspace**: detecta `03_knowledge_base`, `02_extracted_markdown` ou `graphify-out` (`scripts/lib/council.sh:262-278`); lê via `ConfinedRead.py` com budgets de 16 KiB (`scripts/lib/council.sh:326-339`).
- **Reactions override por projeto**: `.octo/reactions.conf` no formato pipe-delimited `EVENT|ACTION|MAX_RETRIES|ESCALATE_AFTER_MIN|ENABLED` (`scripts/reactions.sh:48-69`).
- **Workflows YAML** (`config/workflows/schema.yaml`) — schema declarativo lido pelo orchestrate em runtime.

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Estado global | `$HOME/.claude-octopus/` | `scripts/reactions.sh:19` `REACTIONS_DIR="${HOME}/.claude-octopus/agents/reactions"` |
| Run state do council (beacons, supersede) | `<pool>/run-status.json`, `.run-state.lock`, `.run-state-sequence` | `scripts/helpers/council-run-state.py:66-128` |
| Output claims | `$RESULTS_DIR/.<slug>-<task_id>.claim/owner` | `scripts/lib/parallel.sh:871-892` |
| Agent registry ledger | `<run_dir>/agents.jsonl` | `scripts/lib/parallel.sh:405-434` |
| PR review state | `$HOME/.claude-octopus/pr-state/<host>/<repo>/<pr>.json` | `scripts/lib/pr-review-state.sh:15-20` |
| Reaction inbox | `$HOME/.claude-octopus/agents/reactions/inbox/<agent_id>/` | `scripts/reactions.sh:184-186` |
| Retry counter | `$HOME/.claude-octopus/agents/reactions/<agent_id>.state` | `scripts/reactions.sh:83-147` |
| Provider dead-list | `$WORKSPACE_DIR/state/.provider-quota-dead` | `tests/unit/test-provider-health-probe.sh:131,271,306` |
| Provider cache | `~/.claude-octopus/.provider-cache` (1h TTL) | `skills/skill-parallel-agents/SKILL.md:265` |
| Bridge ledger | `$HOME/.claude-octopus/bridge/task-ledger.json` | `hooks/agent-teams-phase-gate.sh:16-17` |
| Session JSON | `$HOME/.claude-octopus/session.json` | `hooks/agent-teams-phase-gate.sh:105-113` [NÃO-VERIFICADO] |
| WBS / WP artifacts | `.octo/parallel/wbs.json`, `.octo/parallel/WP-N/{instructions.md,launch.sh,output.md,exit-code,.done,pid}` | `skills/flow-parallel/SKILL.md:142-165, 417-555` |
| Council run dir | `<output-dir>/<YYYYMMDD-HHMMSS-HEX[-N]>/` com `summary.json`, `responses/`, `critiques/`, `synthesis.md`, `implementation-plan.md` | `tests/unit/test-council-command.sh:680-751` |
| Escalation log | `$HOME/.claude-octopus/logs/escalations.log` | `scripts/reactions.sh:321-324` |

Persistência é **arquivo puro** — não há banco, SQLite ou vetor. Concorrência é tratada com `fcntl.flock` no Python (`scripts/helpers/council-run-state.py:14-31`) e com `exec 7>owner_lock` no Bash (`scripts/lib/parallel.sh:318-346`).

## 7. Segurança (leitura estática, sem execução)

> **threat-db/OSV não foram consultados nesta rodada.** Avaliação baseada apenas em CI, segredos, rede, binários versionados e telemetria visíveis no clone.

- **Segredos no CI**: `.github/workflows/claude-octopus.yml` usa `CLAUDE_CODE_OAUTH_TOKEN` (`:78`, `:165`, `:310`), `GH_TOKEN` (`:85`) e `GITHUB_TOKEN` (`:189`). Não há chaves hardcoded. O fallback Copilot usa `GITHUB_TOKEN` e `OCTOPUS_COPILOT_TOOL_POLICY: none` (`:186-191`), limitando ferramentas do modelo. [NÃO-VERIFICADO]
- **Injeção por comentário de PR**: sanitização em `.github/workflows/claude-octopus.yml:287-305`, remove metacaracteres, limita a 5000 chars, regex bloqueia `$(`, `` ` ``, `; cmd`, `&& cmd`, `| cmd`. Prompt trafega via env `OCTOPUS_PROMPT` (`:314`), não inline. [NÃO-VERIFICADO]
- **Fork PRs bloqueados**: o job `pr-review` só roda quando `github.event.pull_request.head.repo.full_name == github.repository` (`.github/workflows/claude-octopus.yml:129`); fork não recebe review automático porque secrets estariam indisponíveis.
- **Issue comment trust gate**: só OWNER/MEMBER/COLLABORATOR (`.github/workflows/claude-octopus.yml:267`); `author_association` é calculado pelo GitHub.
- **Sandbox-safe invocation**: `skills/skill-council/SKILL.md:19-29` e `codex-skills/skill-council/SKILL.md:30-40` exigem `orchestrate.sh` como primeiro token para casar com allowlist de sandbox; proibido `cd … &&` ou `VAR=…` inline.
- **Credential isolation em worktrees**: `skills/flow-parallel/SKILL.md:497-498` faz `unset OPENAI_API_KEY AGY_AUTH_TOKEN ANTIGRAVITY_API_KEY OPENROUTER_API_KEY PERPLEXITY_API_KEY` antes de chamar `claude -p`.
- **Antigravity env mínimo**: `config/providers/agy/CLAUDE.md:77-95` roda `agy` sob `env -i` com apenas HOME/PATH/TERM/TMPDIR/headers W3C/auth; `OCTOPUS_ALLOW_FULL_AGY_ENV=true` é opt-in explícito.
- **ShellCheck enforcement** com exclusões cirúrgicas (`SC2034,SC2155,SC1090,SC1091`) em `.github/workflows/test.yml:166-172`; comentários explicam por que cada exclusão existe.
- **Exec-bit lint** e `allow-mode-change` label em PRs (`.github/workflows/test.yml:178-199`).
- **Bash 3.2 floor check** proíbe `declare -A` e `declare -n` (`.github/workflows/test.yml:128-142`) para não quebrar macOS `/bin/bash`.
- **GNU-only sed grouping ban** (`sed '/p/,/p/{...}'`) em `.github/workflows/test.yml:104-120`.
- **Binários versionados**: `@anthropic-ai/claude-code@2.1.228` pinado em 3 jobs (`.github/workflows/claude-octopus.yml:73,153,285`); `@github/copilot@1.0.79` (`:180`); `actions/checkout@3d3c42e5...` (v7.0.1) e `actions/upload-artifact@cf430e03...` (`.github/workflows/test.yml:44`,213,225,246,328,336,385,424,436,444`); teste `tests/unit/test-pr-review-workflow.sh:58-68` garante que só commits v7 imutáveis conhecidos aparecem.
- **Node 22** em todos os jobs de Claude Code (`.github/workflows/claude-octopus.yml:70`,150,282`; `test.yml` não override).
- **pipefail** obrigatório em pipelines com `tee` (`.github/workflows/claude-octopus.yml:169`,192,316`; validado por `tests/unit/test-pr-review-workflow.sh:154-164`).
- **Actionlint** com suppress cirúrgico só para o falso-positivo `copilot-requests` (`.github/actionlint.yaml`, checado em `tests/unit/test-pr-review-workflow.sh:97-104`).
- **Concorrência de PRs**: `cancel-in-progress` restrito a `pull_request` para não cancelar a run da main que valida release tag (`.github/workflows/test.yml:22-33`).
- **Redaction** em `docs/COUNCIL.md:338-355`: stdout tail de falhas é redigido (bytes de controle removidos) antes de persistir; `OCTOPUS_SYNC_FAILURE_OUTPUT_TAIL_BYTES` default 2000, teto 65536. [corrigido 02/12]
- **Cron desabilitado** durante parallel exec (`CLAUDE_CODE_DISABLE_CRON=1` em `scripts/lib/parallel.sh:652-656`).
- **Path traversal em task IDs**: regex `^[A-Za-z0-9][A-Za-z0-9._-]*$` e rejeição de `..` em `scripts/lib/parallel.sh:749-757`.
- **Symlink defense** no corpus research: `council_research_path_is_safe` rejeita caminhos com symlinks em qualquer componente (`scripts/lib/council.sh:291-324`); teste `test-council-command.sh` [NÃO-VERIFICADO: linha não confirmada].
- **Fail-closed** em PR review: ambos os caminhos (Claude + Copilot fallback) precisam falhar para o job falhar; se ambos passarem, sucesso; diagnostics sempre upados em `always()` (`.github/workflows/claude-octopus.yml:198-232`; `tests/unit/test-pr-review-workflow.sh:124-137`).
- **Telemetria**: não vi beacon de analytics externo no código lido. O README menciona PostHog-server apenas no modelo de referência, não aqui. `[NÃO-VERIFICADO]` se `orchestrate.sh` emite telemetria de rede — as libs lidas (council.sh, parallel.sh, reactions.sh) não fazem curl próprio exceto o probe de provider.

## 8. Pontos de atenção (riscos e débito)

- **Tamanho do monólito shell**: `scripts/lib/council.sh` tem **6892 linhas** e `scripts/lib/parallel.sh` **1348**; manutenção pesada. O próprio repo extraiu `benchmark-routing.sh` para reduzir acoplamento (`tests/unit/test-council-command.sh:48-62`), sinal de que o problema é conhecido.
- **Dependência crítica de `jq`**: indisponibilidade de `jq` causa pass-through silencioso em hooks (`hooks/agent-teams-phase-gate.sh:37-40`). [corrigido 02/12]
- **Bash 3.2 como floor** força contornos (`declare -A` proibido, arrays com `${arr[@]}` sob `set -u` precisam de guarda em `scripts/lib/parallel.sh:530-537`).
- **Nome do pacote** `@anthropic-plugins/claude-octopus` (`package.json:2`) pode induzir confusão sobre filiação; o README mitiga (`README.md:7`), mas o escopo npm `@anthropic-plugins` não é reservado oficialmente. `[NÃO-VERIFICADO]` se existe registro/trademark.
- **Custo**: council profundo com 7 membros pode estourar budget; o cap default é `5.00 USD` para `deep` (`scripts/lib/council.sh:462-473`), mas o usuário pode subir.
- **Modelos "5.x"/"6.x"**: o README cita GPT-5.6 Sol, GPT-6.2 Astra, Claude Opus 5.5, Fable 5.1 (`README.md:53,115-127`), nomenclatura futura/placeholder. [NÃO-VERIFICADO]
- **Windows**: só via WSL ou SSH desktop (`README.md:186-189,325-358`); hooks abortam em Git Bash/MSYS2/Cygwin. [NÃO-VERIFICADO]
- **Concorrência de claims**: reconciliação via Python helper (`scripts/lib/parallel.sh:351-398`) é complexa e tem caminho de fallback quando Python some (`:367-373`); estado pode ficar inconsistente em SIGKILL durante publicação. [NÃO-VERIFICADO]

## 9. Comandos/fluxos centrais (mapeamento rápido)

| Fluxo | Entry | Arquivo principal |
|---|---|---|
| Council | `/octo:council` → `scripts/orchestrate.sh council …` | `scripts/lib/council.sh`, `commands/council.md` |
| Embrace (Double Diamond completo) | `orchestrate.sh embrace "<prompt>"` | `skills/skill-parallel-agents/SKILL.md:327-332` |
| Parallel / Team of Teams | `/octo:parallel`, `/octo:multi` | `skills/flow-parallel/SKILL.md`, `scripts/lib/parallel.sh` |
| Crossfire (debate adversarial) | `orchestrate.sh grapple` / `squeeze` | `skills/skill-parallel-agents/SKILL.md:334-413` |
| Code review de PR (CI) | workflow_dispatch/pull_request | `.github/workflows/claude-octopus.yml:125-255` |
| Reactions (CI→logs→retry→escalate) | `scripts/reactions.sh check <id>` | `scripts/reactions.sh:436-545` |
| Provider health probe | `check-providers.sh` | `scripts/helpers/check-providers.sh`, `scripts/lib/quota-watcher.sh` |
| Council wait/supersede | `scripts/helpers/council-wait.sh --pool/--run-dir` | `scripts/helpers/council-wait.sh:1-256` |

## 10. Cobertura da leitura

**Lidos integralmente ou em trecho (com numeração):** `README.md:1-500`, `LICENSE`, `package.json`, `.github/workflows/claude-octopus.yml`, `.github/workflows/test.yml`, `docs/COUNCIL.md`, `scripts/lib/council.sh` [NÃO-VERIFICADO: linha não confirmada], `scripts/helpers/council-run-state.py`, `scripts/helpers/council-wait.sh`, `skills/skill-council/SKILL.md`, `codex-skills/skill-council/SKILL.md`, `commands/council.md`, `.cursor-plugin/commands/octo-council.md`, `scripts/lib/parallel.sh` [NÃO-VERIFICADO: linha não confirmada], `skills/skill-parallel-agents/SKILL.md`, `skills/flow-parallel/SKILL.md:1-900`, `hooks/agent-teams-phase-gate.sh`, `scripts/reactions.sh`, `scripts/lib/event-monitor.sh`, `scripts/lib/provider-failure.sh`, `scripts/helpers/check-providers.sh`, `config/providers/agy/CLAUDE.md`, `tests/unit/test-council-command.sh` [NÃO-VERIFICADO: linha não confirmada], `tests/unit/test-flow-parallel-wave-gates.sh`, `tests/unit/test-provider-health-probe.sh`, `tests/smoke/test-council-command.sh`, `agents/config.yaml`, `config/workflows/schema.yaml`, `schemas/design-review-synthesis-v1.schema.json`, `scripts/lib/pr-review-state.sh`, `tests/unit/test-pr-review-workflow.sh`.

**Ficaram de fora** (não fornecidos na leitura): `scripts/orchestrate.sh` (dispatcher principal — só referenciado), `scripts/lib/benchmark-routing.sh`, `scripts/lib/provider-registry.sh`, `scripts/lib/provider-policy.sh`, `scripts/lib/quota-watcher.sh`, `scripts/lib/agent-spec.sh`, `scripts/lib/agent-sync.sh`, `scripts/lib/features.sh`, `scripts/lib/council-workers.sh`, `scripts/lib/dispatch.sh`, `scripts/lib/preflight.sh`, `scripts/lib/openai-compatible.sh`, `scripts/lib/review.sh`, `scripts/helpers/agy-exec.sh`, `scripts/helpers/output-claim.py`, `scripts/agent-registry.sh`, `scripts/refresh-benchmarks.sh`, `mcp-server/src/index.ts`, `agents/personas/*.md`, `scripts/reactions.conf` (override-example), `.claude-plugin/plugin.json`, `.codex-plugin/plugin.json`, `.github/actionlint.yaml`, o restante do `README.md` (linhas 500-947), `tests/unit/` além dos três arquivos fornecidos, `tests/integration/`, `tests/smoke/` além do fornecido, `skills/{flow-*,skill-*}` além dos mostrados.

## 11. Para o zylos-next (F34)

Licença do repositório: **MIT** (`LICENSE:1-22`) — permite cópia literal, modificação e redistribuição com atribuição. Código pode ser portado diretamente para Rust no zylos-next desde que o aviso de copyright seja preservado.

> zylos-next = runtime multiagente pessoal em Rust; todo código de sistema é Rust.

### F34.34.11 — Conselho multi-provedor, quórum 75%, verificação prévia, limite de paralelismo, fases com portões

| Conceito Octopus | Onde está | O que portar para Rust (zylos-next) |
|---|---|---|
| Council multi-provedor | `scripts/lib/council.sh:1-900`, `commands/council.md:82-101` | Estender o swarm orchestrator existente em `crates/zylos-swarm-orchestrator/src/lib.rs:398` (`SwarmOrchestrator`) para suportar conselho multi-provedor, reutilizando `SearchProvider` de `crates/zylos-ferramentas/src/web.rs:16` e os tipos de `Goal`, `Priority` e `Task` já definidos em `crates/zylos-goals/src/lib.rs:24`, `crates/zylos-goals/src/lib.rs:96` e `crates/zylos-swarm-orchestrator/src/lib.rs:99`. |
| Goal modes / styles | `skills/skill-council/SKILL.md:91-101` | Enum `CouncilGoal { Advice, Decision, Plan, Implement, Review }` e `CouncilStyle { Balanced, Adversarial, Implementation, Executive, RedTeam }` — mapeamento direto. |
| Quorum (75% em gates de fase) | `hooks/agent-teams-phase-gate.sh:85-93`, `skills/skill-parallel-agents/SKILL.md:443-447` | `QualityGate { threshold: f64, min_responses: usize }`; o padrão 0.75 cabe em `const DEFAULT_GATE_THRESHOLD: f64 = 0.75`. |
| Chair + non-chair quorum | `skills/skill-council/SKILL.md:107-112` | `quick` = 1 non-chair + chair; `standard/deep` = ≥2 non-chair + chair. Implementar como `fn check_quorum(responses: &[SeatResponse], depth: Depth) -> QuorumResult`. |
| Verificação prévia de providers | `skills/skill-parallel-agents/SKILL.md:229-265` (`detect-providers`), `docs/COUNCIL.md:3-15` (`/octo:preflight`) | `ProviderReadiness::probe(&self) -> Readiness` assíncrono, com cache TTL de 1h (espelhando `.provider-cache`). Retornar enum `{Available, Degraded(Reason), Unauthenticated, QuotaDead, NotInstalled}`. |
| Classificação de falha de provedor | `scripts/lib/provider-failure.sh` [NÃO-VERIFICADO: linha não confirmada] | `classify_provider_failure(provider, diagnostic) -> FailureClass { Retryable, Terminal, Other }` — regex compiladas uma vez via `lazy_static`. |
| Limite de paralelismo | `docs/COUNCIL.md:26-30` (`OCTOPUS_COUNCIL_MAX_PARALLEL`, `OCTOPUS_COUNCIL_PROVIDER_MAX_PARALLEL`), `scripts/lib/parallel.sh` [NÃO-VERIFICADO: linha não confirmada] (`MAX_PARALLEL=3`) | Estender o DAG executor existente que ja usa `tokio::sync::Semaphore` em `crates/zylos-bot-system/src/dag.rs:24` e `DashMap` em `crates/zylos-bot-system/Cargo.toml:16`. As variaveis de ambiente `OCTOPUS_COUNCIL_MAX_PARALLEL` e `OCTOPUS_COUNCIL_PROVIDER_MAX_PARALLEL` nao existem no zylos (trechos confirmam SEM OCORRÊNCIAS); usar `SearchProvider` de `crates/zylos-ferramentas/src/web.rs:16` como chave do `DashMap`. |
| Fases com portões (Double Diamond) | `skills/skill-parallel-agents/SKILL.md:267-332`, `hooks/agent-teams-phase-gate.sh` | State machine `Phase { Probe, Grasp, Tangle, Ink }` com `Transition { Auto, Approval, QualityGate, Event }`. Gate evaluation é um `fn evaluate(&self, artifacts: &PhaseArtifacts) -> GateDecision`. |
| Waves com dependências | `skills/flow-parallel/SKILL.md:249-336, 616-774` | Estender o DAG topologico existente que ja usa `petgraph` em `crates/zylos-bot-system/Cargo.toml:17` e `crates/zylos-bot-system/src/dag.rs:446` (`DagExecutor`), bem como `DagGraph` em `crates/zylos-resolver/src/lib.rs:232` e fluxos em `crates/zylos-fluxos/src/lib.rs:103` (`Fluxo`). Teste `tests/unit/test-flow-parallel-wave-gates.sh` e um contrato executavel que pode virar `#[test]`. |
| Worktree isolation | `skills/flow-parallel/SKILL.md:417-555` | Wrapper `git worktree add` em `tokio::process::Command`; branch por WP; validação pós-execução (`validate_worktree`). |
| Budget cap em USD | `scripts/lib/council.sh:447-456, 585-608` | `BudgetCap(Decimal)` com estimativa pré-fase; aborta antes da próxima fase se `projected > cap`. |
| Corpus append/require | `scripts/lib/council.sh:262-445` | Estender o sistema de memoria existente em `crates/zylos-memory-system/src/context_graph.rs:22` (`ContextGraph`) e `crates/zylos-rag/src/lib.rs:25` (`Embeddings`) / `crates/zylos-rag/src/indice.rs:118` (`Indice`) para persistencia de corpus. Os tipos `CorpusStore`, `KnowledgeBase`, `ExtractedMarkdown` e `Graphify` nao existem no zylos (trechos confirmam SEM OCORRÊNCIAS). |
| Research-first com preview confinada | `scripts/lib/council.sh:326-339` | Leitor com budget (16 KiB, 80 colunas) — `BoundedReader<R>` genérico. |
| Veto gates | `skills/skill-council/SKILL.md:120` | Estender o painel adversarial existente em `crates/zylos-panel/src/lib.rs:69` (`PanelDecision`), o verificador independente em `crates/zylos-independent-verifier/src/lib.rs:116` (`IndependentVerifier`), o agent-shield em `crates/zylos-agent-shield/src/lib.rs:279` (`AgentShield`) e as divisoes de personalidade em `crates/zylos-personalities/src/lib.rs:43` (`Division`) que ja incluem Security, Research, Finance e Legal (apps/zylos-cockpit/src/components/agent_avatars.rs:18). `VetoAuthority` e `red-team`/`medical` nao existem no zylos (trechos confirmam SEM OCORRÊNCIAS). |

**O que NÃO portar:**
- Shell como linguagem de orquestração — zylos é Rust.
- Dependência de `jq` em runtime — usar `serde_json`.
- Dependência de `gh` CLI — usar `octocrab` ou `reqwest` direto.
- Markdown como "código" (skills/commands) — manter prompts em arquivos, mas o roteamento deve ser Rust nativo.

### F34.34.5 — Motor de reação a eventos de PR (CI falhou → logs → 3 tentativas → escala)

| Conceito Octopus | Âncora | Tradução Rust para zylos-next |
|---|---|---|
| Tabela de reações default | `scripts/reactions.sh:35-44` | Estender o motor SOAR existente em `crates/zylos-soar/src/event.rs:81` (`ZylosSecurityEvent`), `crates/zylos-soar/src/playbook.rs:75` (`Playbook`) e `crates/zylos-soar/src/orchestrator.rs:113` (`SoarOrchestrator`), bem como as regras de alerta em `crates/zylos-sentinel/src/alert_rules.rs:112` (`AlertRule`). `ForwardLogs`, `forward_comments` e `CHANGES_REQUESTED` nao existem no zylos (trechos confirmam SEM OCORRÊNCIAS). |
| Formato pipe-delimited de override | `scripts/reactions.sh:130-151` | Parser `fn parse_reactions_conf(src: &str) -> HashMap<Event, ReactionRule>` — trivial em Rust, sem `sed`. |
| Estado por agente (retry count + first_seen) | `scripts/reactions.sh:83-147` | `struct AgentReactionState { retries: u32, first_seen: Option<SystemTime> }` persistido em `<state_dir>/<agent_id>.state` como JSON ou TOML; `O(1)` read/write. |
| `cmd_react` dispatcher | `scripts/reactions.sh:365-432` | `async fn react(agent: &AgentId, event: Event, ctx: &Context) -> ReactionOutcome` com branches `forward_logs / forward_comments / notify / escalate / auto_merge`. |
| `cmd_check` (detecta evento via GitHub state) | `scripts/reactions.sh:436-545` | `async fn check(agent: &AgentId) -> Option<Event>` usando `octocrab::pulls().get()` + `checks().list()`; sem shell-out para `gh`. |
| `cmd_check_all` (batch) | `scripts/reactions.sh:549-575` | Stream sobre `agent_registry.list_active().await`; `FuturesUnordered` para paralelismo limitado. |
| `forward_logs` (CI failure) | `scripts/reactions.sh:158-213` | Fetch via API do GitHub, grava Markdown em `reactions/inbox/<agent>/ci-failure-<ts>.md`. |
| `forward_comments` (review) | `scripts/reactions.sh:215-274` | Lista reviews `CHANGES_REQUESTED` + inline comments; concatena em `review-comments-<ts>.md`. |
| `escalate` | `scripts/reactions.sh:297-325` | Banner + append em `logs/escalations.log`. Em Rust, emitir `tracing::error!` estruturado e gravar no log rotacionado. |
| Escalation triggers | `scripts/reactions.sh:413-423` | `if r_max_retries > 0 && retry_count >= r_max_retries { escalate }` ou `if minutes_elapsed >= r_escalate_min { escalate }`. |
| Reset state | `scripts/reactions.sh:610-620` | `rm state_file`. |
| Integração com Agent Registry | `scripts/reactions.sh:210,272,394-396,503-535` | Registry como `DashMap<AgentId, AgentRecord>` com persistência append-only (`agents.jsonl`). |

**Contratos de teste para portar junto (valem como spec):**
- `tests/unit/test-provider-health-probe.sh` → vira `#[tokio::test]` em `zylos::provider::probe::tests`.
- `tests/unit/test-flow-parallel-wave-gates.sh` → `#[test]` em `zylos::parallel::wave::tests` com os 16 cenários (bad plans, successful plans, missing/failed dependency, timeout, same-wave dep).
- `tests/unit/test-pr-review-workflow.sh` → spec do contrato de CI: pin de versões, `pipefail`, always-post, fail-closed.

### Resumo do que vale copiar (com atribuição MIT)

- **Algoritmo de wave/DAG** (`skills/flow-parallel/SKILL.md:249-336`) — reimplementar em Rust.
- **Classificador de falha de provider** (`scripts/lib/provider-failure.sh:1-38`) — regex para Rust.
- **Reactions engine** (`scripts/reactions.sh:35-651`) -- estender o SOAR existente em `crates/zylos-soar/src/orchestrator.rs:82` (`SoarOrchestrator`) e o sentinela em `crates/zylos-sentinel/src/alert_rules.rs:174` (`AlertRulesEngine`) em vez de criar modulo novo. |
- **Quorum + budget + gate** (`scripts/lib/council.sh:447-608`, `:75-81`, `skills/skill-council/SKILL.md:107-127`) — modelo de domínio.
- **Output claim / owner lock** (`scripts/lib/parallel.sh` [NÃO-VERIFICADO: linha não confirmada], `scripts/helpers/council-run-state.py:14-31`) — padrão de concorrência com `flock` e atomic rename.
- **PR review state + finding classification** (`scripts/lib/pr-review-state.sh:97-119`) — útil para o histórico de reviews do zylos.
- **Provider probe sem fail-close em rede** (`tests/unit/test-provider-health-probe.sh`) — contrato: 401/402/429 = dead, 403 = open (proxy), rede = fail-open.

### O que adaptar, não copiar

- Substituir **Bash 3.2 + jq + gh** por **Rust + serde_json + octocrab/reqwest**.
- Substituir **git worktree** por abstração `Worktree` que pode usar worktree, clone raso ou overlay FS.
- Substituir **Markdown skills** por `PromptTemplate` em Rust (Handlebars/MiniJinja) — os prompts do Octopus podem virar assets `include_str!`.
- Trocar **estado em arquivos soltos** (`*.state`, `.done`, `exit-code`) por **event sourcing** em SQLite, estendendo stores existentes como `crates/zylos-task-durability/src/lib.rs:283` (`TaskDurabilityEngine`), `crates/zylos-audit-log/src/store.rs:13` (`AuditStore`) e `crates/zylos-channels/src/store.rs:27` (`ChannelsStore`), preservando os mesmos contratos observaveis. |

Atribuição: manter o aviso de copyright do `LICENSE` original em `zylos-next/THIRD_PARTY_NOTICES.md` citando `nyldn/claude-octopus` (MIT, 2026).

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 157 |
| Corretas de primeira | 147 |
| Realocadas para a linha real do símbolo | 3 |
| Caminho corrigido | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 7 |
| Problemas restantes após o conserto | 0 |

### Rechecagem das âncoras em 02/12 (depois da verificação)

| Medida | Valor |
|---|---|
| Âncoras no relatório | 172 |
| Corretas (arquivo, linha e símbolo) | 170 |
| Caminho completado | 0 |
| Realocadas para a linha real do símbolo | 2 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes | 0 |
