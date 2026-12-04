# Relatório factual — affaan-m/ecc

> Escopo: descrição factual para alimentar um plano de implementação. Não compara com nenhum outro sistema.
> Base: clone local somente-leitura, commit `4adeee6732a12d1540f49a4d50a38ce8c97f9a53`. Nenhum código do repositório foi executado e nenhuma dependência foi instalada.
> Convenção: caminhos são relativos à raiz do clone. `[NÃO-VERIFICADO]` = não conferido no código nesta passada.

## 1. Identificação

| Campo | Valor | Âncora |
|---|---|---|
| Repo | github.com/affaan-m/ecc. Os metadados de pacote apontam para `affaan-m/ECC` | `package.json` (`repository.url`), `.claude-plugin/plugin.json` |
| Commit | `4adeee6`, 2026-11-19, "Merge pull request #4052 … repair/combined-postmerge-20261119" | `git log -1` |
| Versão | 2.2.3 | `VERSION`, `package.json`, `.claude-plugin/plugin.json` |
| Licença | MIT, "Copyright (c) 2026 Affaan Mustafa". Cargo e pyproject também declaram MIT | `LICENSE`, `ecc2/Cargo.toml`, `pyproject.toml` |
| Pacote npm | `ecc-universal`, `engines.node >=18`, `publishConfig.access: public` | `package.json` |
| Linguagens (por nº de arquivos git) | 2928 `.md`, 1155 `.js`, 281 `.json`, 191 `.py`, 60 `.yaml`, 37 `.cjs`, 34 `.sh`, 23 `.ts`, 19 `.mjs`, 17 `.rs` | `git ls-files` |
| Linhas de código | JS (`.js/.mjs/.cjs`) ≈ 333.856, Python ≈ 49.575, Rust ≈ 56.297. Os maiores arquivos Rust: `tui/dashboard.rs` 15.505, `main.rs` 13.003, `session/store.rs` 8.986, `session/manager.rs` 8.859 | `git ls-files` + `xargs cat` + `wc -l` |
| Tamanho | 4951 arquivos versionados, ≈ 65,7 MB somando os arquivos versionados, 74 MB em disco sem `.git`. Maiores diretórios: `docs/` 1550 (1406 deles em subpastas de tradução), `skills/` 660, `tests/` 646, `scripts/` 416, `docker/` 333, `pi/` 223, `.kiro/` 155, `rules/` 122, `.agents/` 121 | `git ls-files`, `du -sh` |
| Histórico | O clone é raso (1 commit, 1 autor visível). Nº real de commits, contribuidores e cadência: [NÃO-VERIFICADO]. Números de PR chegam a #4052 | `git rev-list --count HEAD` = 1 |

## 2. Propósito e público

- Autodescrição: "Harness-native agent operating system for Codex, OpenCode, Cursor, Gemini, Claude Code, and terminal workflows - skills, hooks, rules, MCP conventions, and operator control-plane patterns" (`package.json` `description`).
- É um pacote de configuração e conteúdo para harnesses de agentes de código (agents, skills, comandos, hooks, rules, configs MCP), com um instalador que materializa esse conteúdo no diretório de configuração de cada harness (`scripts/install-apply.js`, help nas linhas ~27-80).
- Público: desenvolvedores e times de engenharia que usam Claude Code e harnesses vizinhos. O plugin se descreve como "Harness-native ECC plugin for engineering teams" (`.claude-plugin/plugin.json`).
- Há uma camada "ECC 2.0" em Rust, autodeclarada alpha: "control-plane scaffold … not the finished ECC 2.0 product" (`ecc2/README.md`).
- Há também uma biblioteca Python independente, "Provider-agnostic LLM abstraction layer", `llm-abstraction` 0.1.0, classificada como "Development Status :: 3 - Alpha" (`pyproject.toml`, `src/llm/`).

## 3. Arquitetura e stack

### Camadas (observadas no código)

1. **Conteúdo-fonte canônico** em Markdown com frontmatter: `agents/` (72 arquivos), `skills/` (328 diretórios com `SKILL.md`), `commands/` (99), `rules/` (`common/` com 10 arquivos mais 21 pastas por linguagem/framework), `contexts/`, `examples/`.
2. **Manifests de instalação** em JSON com schema: `manifests/install-profiles.json` (7 perfis: minimal 5 módulos, opencode 3, core 6, developer 9, security 7, research 9, full 36), `manifests/install-modules.json` (49 módulos), `manifests/install-components.json`, `manifests/context-packs/`, `manifests/context-profiles/`, `manifests/pi-core.json`. Os schemas ficam em `schemas/*.schema.json` (17 arquivos).
3. **Instalador / runtime Node**: entradas `install.sh` e `install.ps1`, ambas finas, que delegam para `scripts/install-apply.js`. A lógica fica em `scripts/lib/install-*.js`, `scripts/lib/install/` e `scripts/lib/install-targets/` (um adaptador por alvo: `claude-home.js`, `claude-project.js`, `codex-home.js`, `cursor-project.js`, `gemini-project.js`, `opencode-home.js`, `grok-home.js`, `hermes-home.js`, `qwen-home.js`, `zed-project.js`, `kimi-project.js`, `copilot-project.js` e outros, mais o `registry.js`).
4. **Cópias pré-geradas por harness** versionadas no repo: `.agents/`, `.kiro/`, `.cursor/`, `.opencode/`, `.codex/`, `.gemini/`, `.hermes/`, `.qwen/`, `.zed/`, `.trae/`, `.pi/`, `.openclaw/`, `.adal/`, `.codebuddy/`, `.kimi/`, e os manifests de plugin `.claude-plugin/`, `.codex-plugin/`, `.antigravity-plugin/`, `.grok-plugin/`, `.qoder-plugin/` e `plugins/ecc/`. O pacote npm também tem build: `prepack` → `build:opencode` (`scripts/build-opencode.js`), e o `main` aponta para `.opencode/dist/index.js` (`package.json`).
5. **Runtime de hooks**: `hooks/hooks.json` (Claude Code), `hooks/codex-hooks.json`, `hooks/antigravity-hooks.json`, `hooks/qoder-hooks.json`, `hooks/hermes/*.py`, `hooks/memory-persistence/`. Os scripts executores ficam em `scripts/hooks/` (64 entradas).
6. **CLIs e superfícies locais** (`package.json` `bin`): `ecc` e `ecc-universal` → `scripts/ecc.js`, `ecc-install` → `scripts/install-apply.js`, `ecc-control-pane` → `scripts/control-pane.js`, `ecc-memory-mcp` → `scripts/memory-mcp.mjs`, `ecc-plan-canvas` → `scripts/plan-canvas.js`, `ecc-ui-canvas` → `scripts/ui-canvas.js`.
7. **Control plane ECC 2.0 em Rust** (`ecc2/`, crate `ecc-tui`): TUI com ratatui/crossterm, tokio, rusqlite (bundled), git2 (ssh, vendored-openssl), ureq, clap e cron (`ecc2/Cargo.toml`).
8. **Dashboard Python** `ecc_dashboard.py` (956 linhas) com runtime em `scripts/lib/ecc_dashboard_runtime.py`, e biblioteca `src/llm/` com providers `claude`, `openai`, `openai_compat`, `ollama`, `minimax`, `atlas`, `astraflow` (`src/llm/providers/`).

### Fluxo de dados (instalação)

`install.sh`/`install.ps1` → `npm install --ignore-scripts` se `node_modules` não existir → `node scripts/install-apply.js` → parse de `--target/--profile/--modules/--with/--without/--skills/--config` (`scripts/lib/install/request.js`) → resolução nos manifests (`scripts/lib/install-manifests.js`) → plano de operações (`scripts/lib/install-executor.js`: estratégias `preserve-relative-path` e `merge-json`, `ownership: 'managed'`) → escrita no alvo → registro de install-state (`<configDir>/ecc/install-state.json` e `.claude/ecc/install-state.json`, em `scripts/lib/install/inventory.js:138-142`). Suporta `--dry-run` e `--json` (help em `scripts/install-apply.js`).

### Fluxo de dados (sessão Claude Code)

Eventos do Claude Code → `hooks/hooks.json` → `node -e` inline que resolve a raiz do plugin (`CLAUDE_PLUGIN_ROOT`) e chama `scripts/hooks/plugin-hook-bootstrap.js` (PreToolUse, UserPromptSubmit, PreCompact, SessionStart, PostToolUseFailure), `scripts/hooks/posttooluse-dispatcher.js` (PostToolUse) ou `scripts/hooks/lifecycle-hook-bootstrap.js` (Stop, SessionEnd). Esses scripts despacham para os módulos de `scripts/hooks/*.js`. Perfil e desabilitação são controlados pelas variáveis `ECC_HOOK_PROFILE` (minimal, standard ou strict) e `ECC_DISABLED_HOOKS` (`scripts/lib/hook-flags.js:7-8,77-89`). O estado vai para SQLite e arquivos (seção 6).

### Dependências declaradas

- npm runtime, todas fixadas: `@iarna/toml 2.2.5`, `ajv 8.20.0`, `js-yaml 5.5.0`, `sql.js 1.16.0`, `zod 4.6.7`. Dev: `eslint`, `markdownlint-cli`, `c8`, `typescript`, `@opencode-ai/plugin`, `express`, `@x402/core`, `@x402/evm`, `@x402/express` (`package.json`). Há dois lockfiles, `package-lock.json` e `yarn.lock`.
- Python: `anthropic>=0.120.2` e `openai>=2.34.0`, ambos sem limite superior (`pyproject.toml`).
- Rust: versões por major/minor em `ecc2/Cargo.toml`, com `ecc2/Cargo.lock` versionado.

## 4. Funcionalidades principais

Contagens feitas com `ls` / `git ls-files`, não com o README:

- **72 agents** em `agents/*.md`. Exemplo: `agents/code-reviewer.md`, com frontmatter `name`, `description`, `tools: Read, Grep, Glob, Bash` e `model: sonnet`, mais uma seção "Prompt Defense Baseline". Outros: `architect.md`, `build-error-resolver.md`, `agent-evaluator.md`, `swift-reviewer.md`, `flutter-reviewer.md`.
- **328 skills** em `skills/<id>/SKILL.md`. Exemplo: `skills/tdd-workflow/SKILL.md`, com frontmatter `name`, `description`, `argument-hint` e `metadata.origin: ECC`. Algumas skills trazem código próprio, por exemplo `skills/continuous-learning-v2/` (scripts shell/Python e agente observer) e `skills/skill-comply/scripts/runner.py`.
- **99 comandos** em `commands/*.md` (frontmatter `description`) e mais 13 arquivos em `legacy-command-shims/`. O `.claude-plugin/plugin.json` anuncia "72 agents, 328 skills, 99 legacy command shims". A relação exata entre `commands/` e `legacy-command-shims/` ficou [NÃO-VERIFICADO].
- **Rules** por linguagem: `rules/common/` (agents, code-review, coding-style, development-workflow, git-workflow, hooks, patterns, performance, security, testing) e 21 pastas (`typescript`, `python`, `rust`, `golang`, `java`, `kotlin`, `swift`, `cpp`, `csharp`, `php`, `ruby`, `dart`, `react`, `vue`, `angular`, `nuxt`, `web`, `perl`, `fsharp`, `arkts`, `react-native`).
- **29 hooks catalogados** em `hooks/hooks.metadata.json`. Os principais:
  - `pre:bash:dispatcher`: preflight de Bash para qualidade, tmux, push e GateGuard.
  - `pre:edit-write:gateguard-fact-force` (`scripts/hooks/gateguard-fact-force.js`): nega a primeira edição de cada arquivo e exige fatos (importers, API pública, schema). Comandos destrutivos pedem alvos e plano de rollback.
  - `pre:config-protection`: bloqueia edição de config de linter/formatter.
  - `pre:mcp-health-check` e `post:mcp-health-check`: bloqueiam MCP não saudável e tentam reconectar.
  - `pre:observe:continuous-learning`: captura observações de uso de ferramentas.
  - `pre:governance-capture`: opt-in via `ECC_GOVERNANCE_CAPTURE=1`.
  - `pre:hookify-runtime`, `prompt:hookify-runtime` e `stop:hookify-runtime`: regras de projeto.
  - `user-prompt:context-gate`: opt-in, checkpoint quando o contexto passa de 90%.
  - `pre:compact`: salva estado antes de compactar.
  - `session:start`: carrega o contexto anterior e detecta o package manager.
  - `stop:format-typecheck`: Biome/Prettier e `tsc` em lote no Stop.
  - `stop:check-console-log`.
  - `stop:session-end`: persiste o estado.
  - `stop:evaluate-session`: extrai padrões da sessão.
  - `stop:cost-tracker`: tokens e custo por sessão.
  - `stop:desktop-notify`.
  - `post:skill:track`: telemetria de falha de skill.
  - `session-start:plan-canvas-sessions` e `stop:plan-canvas-pending`.
- **Instalador multi-harness** com 19 alvos: claude, claude-project, cursor, antigravity, codex, copilot, gemini, opencode, codebuddy, joycode, qwen, zed, hermes, kimi, grok, openclaw, adal, mistral-vibe (help em `scripts/install-apply.js`). O alvo grok usa um ciclo plan/apply/receipt com `--trust`, `--consent-hooks`, `--consent-mcp` e `--source-sha`.
- **Consentimento explícito de hooks**: `--enable-hooks` / `--no-hooks`. Os grupos de capacidade divulgados incluem `automatic-source-writes`, `command-rewrite-and-process-control` e `transcript-derived-llm-egress` (`scripts/lib/install/hook-consent.js`).
- **CLI `ecc`** com subcomandos setup, welcome, install, plan, catalog, consult, profile, control-pane, ito, nasiko, memory, install-plan, list-installed, doctor, feedback, repair, auto-update, status, platform-audit, security-ioc-scan, sessions, work-items, session-inspect, loop-status e uninstall (`scripts/ecc.js:9-110`).
- **Auto-update**: `git fetch --all --prune` mais `git pull --ff-only`, depois reinstala os alvos a partir do install-state (`scripts/auto-update.js:279-280`).
- **Continuous learning v2 ("instincts")**: um loop observer lança a CLI `claude` em modo `--print`, com o modelo vindo de `ECC_OBSERVER_MODEL` (default haiku) e `--max-turns`, sobre as observações. No Windows ele pula por padrão, por causa da issue #295, a menos que `ECC_OBSERVER_ALLOW_WINDOWS=true` (`skills/continuous-learning-v2/agents/observer-loop.sh:211-216,391-399`). Há lock e intervalo mínimo entre execuções em `session-guardian.sh`.
- **ECC 2.0 (Rust)**: subcomandos `Dashboard`, `Start`, `Delegate` (sessão derivada de outra), `HarnessEval` (`Record` de candidato content-addressed, `ActivateInitial`, `Run` com seeds e gate de promoção) e outros (`ecc2/src/main.rs:110-472`). Também tem daemon (`ecc2/src/session/daemon.rs`), worktrees (`ecc2/src/worktree/mod.rs`), notificações e observabilidade (`ecc2/src/observability/mod.rs`, `ecc2/src/notifications.rs`).
- **Servidores locais HTTP** com bind padrão `127.0.0.1`:
  - control-pane na porta 8765, que executa ações (`spawn(action.command, action.args)`) a partir de uma lista de ações (`scripts/lib/control-pane/server.js:29,56,106`, `scripts/lib/control-pane/actions.js`);
  - plan-canvas (`scripts/lib/plan-canvas/server.js:33`);
  - dashboard web na porta 3456 (`scripts/dashboard-web.js:36`).
  - A checagem de Host/Origin é centralizada em `scripts/lib/loopback-guard.js` (citado em `server.js:17-24`). A implementação do guard não foi lida [NÃO-VERIFICADO].
- **Harnesses de avaliação** em `docker/context-profiles/` (corpora JSON, `ai-eval.js`, `run-sandbox.js`, `run-podman.js`, Dockerfile), `docker/gateguard-effectiveness/` (eval da eficácia do GateGuard com `fake-claude.js`) e `docker/plugin-setup/`. Também `scripts/eval-harness.js` e `examples/eval-harness/`.

## 5. Modelo de extensão, integrações e APIs expostas

- **Formatos de conteúdo**: agent é Markdown com frontmatter (`name`, `description`, `tools`, `model`), validado por `schemas/agent.schema.json` e `scripts/ci/validate-agents.js`. Skill é um diretório com `SKILL.md` (`scripts/ci/validate-skills.js`, `scripts/ci/validate-skill-host-compat.js`). Comando é Markdown com `description` (`scripts/ci/validate-commands.js`). Para hooks há `schemas/hooks.schema.json` e `schemas/hooks-metadata.schema.json`, e cada entrada tem `id`, `description` e `fingerprint` (`hooks/hooks.metadata.json`).
- **Plugin Claude Code**: `.claude-plugin/plugin.json` declara `userConfig.hooks_enabled` (default true) e `hook_profile` (default standard), `mcpServers: {}` e a lista de skills. Há também `.claude-plugin/marketplace.json`. Manifests equivalentes: `.codex-plugin/plugin.json`, `plugins/ecc/plugin.json`, `.antigravity-plugin/`, `.grok-plugin/`, `.qoder-plugin/`.
- **Conversão entre harnesses**: `scripts/agent-convert.js`, `scripts/lib/agent-ir.js` (representação intermediária), `scripts/gemini-adapt-agents.js`, `scripts/qwen-adapt-agents.js`, `scripts/build-opencode-agents.js`, `scripts/build-pi-core.js`, `scripts/lib/agent-emit-pi.js`.
- **Hookify**: regras de hook locais ao projeto, avaliadas em runtime (`scripts/hooks/hookify-runtime.js`, `scripts/hooks/hookify-frontmatter.js`). O formato exato da regra ficou [NÃO-VERIFICADO].
- **MCP exposto pelo próprio projeto**: `ecc-memory-mcp` (`scripts/memory-mcp.mjs`, 691 linhas), com as ferramentas `memory_save`, `memory_search`, `memory_read` e `memory_doctor` (linhas 54, 90, 117, 130).
- **MCPs de terceiros sugeridos**: `mcp-configs/mcp-servers.json` traz 37 entradas-modelo, entre elas github, firecrawl, supabase, jira (`mcp-atlassian==0.21.0`), context7, playwright, filesystem, exa, vercel/cloudflare/clickhouse (HTTP), memory e sequential-thinking. O `.mcp.json` da raiz ativa só `chrome-devtools-mcp@1.10.1` via `npx -y`.
- **Pacote `pi/core`**: subconjunto curado de skills e comandos para o harness "pi", com `CURATION.md`, `LICENSE` e `package.json` próprios (`pi/core/`), gerado por `scripts/build-pi-core.js`. As regras de curadoria em `manifests/pi-core.json` e `scripts/build-pi-core.js:263-300` rejeitam, entre outras coisas, download-e-execução por pipe para shell e `npx -y`.
- **Integração `integrations/aura`**: adapter Python com `THREAT_MODEL.md` e testes (`integrations/aura/adapter.py`, `integrations/aura/tests/test_adapter.py`). A semântica do adapter ficou [NÃO-VERIFICADO].
- **Biblioteca Python `llm`**: interface comum (`src/llm/core/interface.py`), resolver de provider (`src/llm/providers/resolver.py`), executor de tools (`src/llm/tools/executor.py`) e CLI `llm-select` (`pyproject.toml`, seção `project.scripts`).
- **Coordenação GitHub e Discord**: `scripts/lib/github-coordination/gh-api.js` e `scripts/lib/github-discussions.js` chamam a CLI `gh` via spawnSync. `scripts/discord/ecc-bot.mjs`, `register-commands.mjs` e `release-announce.mjs` fazem chamadas HTTP.

## 6. Estado, persistência e memória

| Armazenamento | Local padrão | Conteúdo | Âncora |
|---|---|---|---|
| State store SQLite (via `sql.js`, WASM) | `~/.claude/ecc/state.db`, diretório 0700 e arquivo 0600, com checagem de symlink/caminho inseguro e lock de arquivo | tabelas `schema_migrations`, `sessions`, `skill_runs`, `skill_versions`, `decisions`, `install_state`, `governance_events`, `work_items` | `scripts/lib/state-store/index.js:22-24`, `scripts/lib/state-store/migrations.js:4-111`, `scripts/lib/state-store/file-lock.js` |
| ECC 2.0 SQLite (rusqlite) | caminho [NÃO-VERIFICADO]; o control-pane aceita `--db <ecc2.db>` | `sessions`, `tool_log`, `session_profiles`, `messages`, `session_output`, `session_board`, `decision_log`, `context_graph_entities`, `context_graph_relations`, `context_graph_observations`, `context_graph_connector_checkpoints`, `pending_worktree_queue`, `scheduled_tasks`, `remote_dispatch_requests`, `conflict_incidents`, `daemon_activity`, `harness_candidates`, `harness_evaluations`, `active_harness_config`, `harness_eval_audit` | `ecc2/src/session/store.rs:221-491`, `scripts/lib/control-pane/server.js:29` |
| Install-state | `<configDir>/ecc/install-state.json` e `<projeto>/.claude/ecc/install-state.json`; variantes `ecc-install-state.json` | caminhos absolutos gerenciados, usados por repair, uninstall e auto-update | `scripts/lib/install/inventory.js:138-142`, `scripts/lib/install/antigravity-legacy-migration.js:13`, `scripts/lib/harness-adapter-compliance.js:365` |
| Memory vault (arquivos) | `<projeto>/.ecc/memory` ou `~/.ecc/memory`; escrita create-only via arquivo temporário (`O_EXCL` + `O_NOFOLLOW`), modo 0600, contida em trusted root | memórias do MCP `ecc-memory-mcp` | `scripts/lib/memory-vault.js:68-71,191-210`, `scripts/lib/path-safety.js` |
| Homunculus (continuous learning v2) | `CLV2_HOMUNCULUS_DIR`, senão `XDG_DATA_HOME/ecc-homunculus`, senão `~/.local/share/ecc-homunculus`, com `projects/` e `projects.json` | observações e instincts por projeto | `scripts/lib/observer-sessions.js:8-35`, `skills/continuous-learning-v2/scripts/instinct-cli.py` |
| Agent data home | `ECC_AGENT_DATA_HOME`, `CLAUDE_CONFIG_DIR`, `~/.claude` ou `~/.cursor/ecc`; config de projeto `.cursor/ecc-agent-data.json` | raiz de persistência de memória entre harnesses | `scripts/lib/agent-data-home.js:18-23` |
| Estado de sessão / pre-compact / GateGuard | [NÃO-VERIFICADO]: caminhos exatos não lidos | contexto anterior, checkpoints, estado da gate por sessão | `scripts/hooks/session-start.js`, `scripts/hooks/pre-compact.js`, `scripts/lib/gateguard-state.js` |

Schemas de estado: `schemas/state-store.schema.json`, `schemas/install-state.schema.json`, `schemas/memory.schema.json`.

## 7. Segurança, isolamento e supply-chain

### Lente REPO_ANALYSIS_PROTOCOL, etapa 0 (vetos)

- **threat-db**: nenhuma ocorrência de `affaan`, `everything-claude` ou `ecc` em `~/.claude/threat-db.yaml` (grep vazio).
- **oss-forensics** (`~/.claude/scripts/oss-forensics.mjs`, read-only): **exit 1, "NÃO CLONAR", score 5990, cobertura PARCIAL**, com cerca de 250 achados (40 exibidos mais 208 omitidos). As categorias exibidas são `colheita-credencial-alheia`, `exec-remoto` e `phone-home`, quase todas em `.md`, traduções e corpora de eval.
- **Triagem manual de 5 achados**: todos falsos positivos.
  - `agents/swift-reviewer.md:33-34` recomenda o *uso* do Keychain.
  - `agents/agent-evaluator.md:34` e `.agents/skills/tdd-workflow/SKILL.md:33` citam download-e-execução por pipe para shell como comando *proibido*.
  - `docker/context-profiles/ai-eval.js:17` menciona o Keychain como fonte de auth na mensagem de uso.
  - O `phone-home` em `docker/context-profiles/complex-eval/cases3/.../04-analytics/check.cjs:42-55` é `fetch` para `127.0.0.1`.
  - Os outros ~245 achados não foram triados [NÃO-VERIFICADO].
- **skillspector** (`~/.claude/scripts/skillspector.mjs`, read-only, sem consulta OSV): **exit 1, "NÃO INSTALAR", score 11470**, com os vetores taint, tool, memory e supply ativos.
  - Os achados de taint são quase todos `spawn`/`spawnSync`/`require` dinâmico em scripts que executam ferramentas por desenho: auto-update, format/typecheck, `gh`, `cargo`, MCP health-check, loader de hooks. Exemplos: `scripts/hooks/stop-format-typecheck.js:109` usa `spawnSync` com `shell: true` sobre o binário resolvido e a lista de arquivos editados. `scripts/hooks/mcp-health-check.js:454` faz `spawn` da linha de comando do servidor MCP. `scripts/hooks/run-with-flags.js:276` e `scripts/hooks/plugin-hook-bootstrap.js:202` fazem `require` de caminho calculado.
  - Também aparece um `memory-poisoning/url-encoding` em `docs/tr/the-security-guide.md`.
  - Nenhum desses fluxos foi provado explorável nesta passada [NÃO-VERIFICADO].
- **Leitura factual**: os dois scanners dão vermelho. Nas amostras triadas a causa são falsos positivos de texto (documentação de segurança que cita padrões perigosos) e execução de processos por desenho. Não há prova de malware. Também não há "LIMPO": a cobertura é parcial e a maior parte dos achados não foi triada.

### Fatos do código

- **Instalação**: `install.sh` e `install.ps1` não baixam nada além de `npm install --ignore-scripts --no-audit --no-fund`, executado só quando falta `node_modules`, e depois rodam `scripts/install-apply.js` local. Não há download-e-execução por pipe para shell nesses entrypoints. `package.json` não tem `preinstall`/`postinstall`. Tem `prepack` → `build:opencode`, que roda só ao empacotar.
  - No grep de arquivos não-`.md`, o padrão pipe-para-shell só aparece como regra de rejeição (`scripts/build-pi-core.js:300`, `manifests/pi-core.json`) e em testes (`tests/lib/shell-substitution.test.js:97`, `tests/opencode-plugin-hooks.test.js:605`).
  - Em `.md` ele aparece em 14 arquivos, cujo contexto não foi triado um a um [NÃO-VERIFICADO].
- **Escrita no ambiente do usuário**: o instalador escreve em `~/.claude/` (alvo default `claude`), `~/.codex/`, `~/.qwen/`, `~/.hermes/`, `~/.openclaw/`, `~/.grok/plugins/ecc/` ou em `./.<harness>/` do projeto. Arquivos JSON de config são *mesclados* (`merge-json`, `scripts/lib/install-executor.js:167-184`), e os scripts `scripts/codex/merge-codex-config.js` e `scripts/codex/merge-mcp-config.js` fazem o mesmo. Se a mesclagem faz backup antes de sobrescrever: [NÃO-VERIFICADO].
- **Hooks executam processos e podem gerar egress**. A própria divulgação de consentimento lista "Send transcript-derived conversation text to an external LLM" (`scripts/lib/install/hook-consent.js`). O observer do continuous learning chama a CLI `claude` em background (`observer-loop.sh:399`). Com hooks habilitados, `stop:format-typecheck` reescreve arquivos-fonte.
- **Auto-update** executa fetch e pull do git no próprio repo e reinstala (`scripts/auto-update.js:279-280`). Só roda quando invocado (`ecc auto-update`); se existe gatilho automático: [NÃO-VERIFICADO].
- **MCPs sugeridos** em `mcp-configs/mcp-servers.json`:
  - Sem versão fixa, via `npx`: `@modelcontextprotocol/server-github`, `firecrawl-mcp`, `exa-mcp-server`, `@railway/mcp-server`, `@playwright/mcp`, `fal-ai-mcp-server`, `token-optimizer-mcp`, `confluence-mcp-server`.
  - Com `@latest`: `@supabase/mcp-server-supabase`, `@upstash/context7-mcp`, `@magicuidesign/mcp`.
  - Fixados: `mcp-atlassian==0.21.0`, `@vshulcz/deja-vu@0.24.0`, `@mnemosyne_os/mcp@2.4.0`.
  - Os tokens são referenciados por nome de variável de ambiente (`GITHUB_PERSONAL_ACCESS_TOKEN`, `FIRECRAWL_API_KEY` etc.).
  - Há também endpoints HTTP remotos de terceiros (vercel, cloudflare, clickhouse, browser-use, memxus, arcmira, laraplugins).
- **Controles defensivos no código**:
  - GateGuard fact-forcing (`scripts/hooks/gateguard-fact-force.js`), com classificador de comando PowerShell destrutivo (`scripts/lib/powershell-destructive-command.js`) e extração de substituições de shell (`scripts/lib/shell-substitution.js`).
  - `block-no-verify.js`, `config-protection.js`, `hook-input-limits.js` e `hook-watchdog.js` (`scripts/hooks/`).
  - Contenção de caminho (`scripts/lib/path-safety.js`), escrita atômica (`scripts/lib/atomic-write.js`) e loopback guard (`scripts/lib/loopback-guard.js`).
  - Varredor de IOCs de supply-chain (`scripts/ci/scan-supply-chain-iocs.js`, script npm `security:ioc-scan`) e checagem de caracteres Unicode perigosos (`scripts/ci/check-unicode-safety.js`, primeiro passo do script npm `test`).
  - Validação de ausência de caminhos pessoais (`scripts/ci/validate-no-personal-paths.js`).
  - Os agents trazem uma seção "Prompt Defense Baseline" (`agents/code-reviewer.md`).
- **Isolamento**: não há sandbox do runtime de hooks. Os hooks rodam como processos Node do usuário. Containers aparecem só nos harnesses de eval e teste (`docker/context-profiles/Dockerfile`, `run-sandbox.js`, `run-podman.js`, `docker/plugin-setup/compose.yaml`).

- **CI / supply-chain de workflows**: as actions de terceiros são fixadas por SHA de 40 caracteres. O grep por `uses:` sem SHA em `.github/workflows/*.yml` voltou vazio. Exemplo: `actions/checkout@3d3c42e5…` (`ci.yml:53`). Há workflow SLSA3 (`generator-generic-ossf-slsa3-publish.yml`, com `contents: write` no job de publicação), `npmscan.yml` e `supply-chain-watch.yml`. Também há `pull_request_target` em `pr-burst-guard.yml`, com comentário dizendo que o SHA usado é o da branch default, não o da PR (linha 24). A seção Supply-Chain Rules do `SECURITY.md` declara a regra de pin por SHA e a de não interpolar contexto GitHub não confiável em blocos `run:`.
- **Secrets**: na raiz existe um arquivo de exemplo de variáveis de ambiente (3608 bytes, nome dotenv + sufixo example), mas a leitura foi bloqueada pela política local de credenciais e o conteúdo ficou [NÃO-VERIFICADO]. Existe `.gitleaksignore` (110 bytes) [conteúdo NÃO-VERIFICADO].
- **Dev-deps de pagamento**: `@x402/core`, `@x402/evm` e `@x402/express` aparecem em devDependencies, com testes em `tests/ci/agent-payment-x402-*.test.js`. O propósito dessas dependências ficou [NÃO-VERIFICADO].

## 8. Observabilidade, testes, CI e maturidade

- **Testes**: 542 arquivos de teste JS (`.test.js`, `.test.cjs`, `.test.mjs`) e 34 `test_*.py` em `tests/`. O runner é `tests/run-all.js`, e o Python tem `tests/conftest.py`. O script npm `test` encadeia 12 validadores (`scripts/ci/validate-*.js`, unicode, hooks schema, install manifests, context profiles, carrier closure, personal paths), `catalog:check`, `command-registry:check` e `tests/run-all.js` (`package.json:567`). Cobertura via `c8` (`coverage:js`) e `pytest-cov` (`coverage:python`). O Rust tem testes inline em `ecc2/src/session/store.rs` (blocos `CREATE TABLE` de fixture a partir da linha ~6080). Nenhum teste foi executado nesta análise, então o estado verde ou vermelho é [NÃO-VERIFICADO].
- **CI** (`.github/workflows/`, 15 arquivos): `ci.yml` roda uma matriz ubuntu/windows/macos × Node 18/20/22 × npm/pnpm/yarn/bun (linhas 33-49), mais verificação do instalador Copilot empacotado e checagem de identidade de revisão. Os demais: `reusable-test.yml`, `reusable-validate.yml`, `reusable-release.yml`, `release.yml`, `release-announce.yml`, `maintenance.yml`, `monthly-metrics.yml`, `npmscan.yml`, `supply-chain-watch.yml`, `taste-skills.yml`, `issue-submission-guard.yml`, `pr-burst-guard.yml`, `discussion-announce.yml` e o SLSA. Não foi verificado se algum workflow roda `cargo test` para `ecc2/` [NÃO-VERIFICADO].
- **Lint e revisão**: `eslint.config.js`, `.markdownlint.json`, `.prettierrc`, `commitlint.config.js`, `.coderabbit.yaml`, `greptile.json`, `.tool-versions`.
- **Observabilidade gerada**: `stop:cost-tracker` (tokens e custo), `post:skill:track` (falhas de skill), `governance_events` e `skill_runs` no state.db, `scripts/observability-readiness.js`, `scripts/operator-readiness-dashboard.js`, `scripts/gateguard-report.js` (métricas em `scripts/lib/gateguard-metrics.js`), statusline (`scripts/hooks/ecc-statusline.js`), `ecc-metrics-bridge.js` e, em Rust, `tracing`/`tracing-subscriber` e `ecc2/src/observability/mod.rs`.
- **Maturidade**: versão 2.2.3 no pacote principal. `CHANGELOG.md` (25 KB) abre com "## Unreleased". `ecc2/` e `src/llm` se declaram alpha. O workflow de release tem gate de aprovação (`scripts/release-approval-gate.js`). Stars, issues abertas e data de criação não foram consultados (sem `gh`, sem web) [NÃO-VERIFICADO].

## 9. Limitações e lacunas observadas

- **Conteúdo replicado em muitas árvores**: o mesmo material aparece em `agents/`, `skills/` e `rules/` e nas cópias por harness (`.agents/` 121, `.kiro/` 155, `.cursor/` 73, `.opencode/` 85…), além de 1406 arquivos de tradução em `docs/<locale>/`. Os scanners acusam o mesmo padrão várias vezes por causa disso (seção 7). Se todas as cópias são regeneradas por script ou se parte é mantida à mão: [NÃO-VERIFICADO].
- **Windows**: o observer do continuous learning é desligado por padrão no Windows por travamento conhecido (`observer-loop.sh:211`), e `stop:desktop-notify` se descreve como "macOS/WSL" (`hooks/hooks.metadata.json`). O instalador e o CI cobrem Windows (`install.ps1`, matriz `windows-latest` em `ci.yml`).
- **Superfície ampla de execução**: muitos hooks síncronos por evento (10 entradas PreToolUse e 8 Stop em `hooks/hooks.json`), todos via `node -e` inline. O custo de latência não foi medido [NÃO-VERIFICADO].
- **Camada 2.0 incompleta por declaração própria** (`ecc2/README.md`). Arquivos monolíticos grandes: `ecc2/src/tui/dashboard.rs` com 15,5 mil linhas e `ecc2/src/main.rs` com 13 mil.
- **Duas bibliotecas de persistência paralelas**: `sql.js` em `~/.claude/ecc/state.db` e `rusqlite` no ECC 2.0, com schemas diferentes. Como as duas se reconciliam: [NÃO-VERIFICADO].
- **Config MCP de exemplo** com placeholders (`/absolute/path/to/...`, `YOUR_PROJECT_REF`, `/path/to/your/projects`) e pacotes sem versão fixa (seção 7).
- **Contagens divergentes**: o plugin.json chama 99 itens de "legacy command shims", mas `legacy-command-shims/` tem 13 arquivos.
- **Python**: dependências sem teto de versão, e o email do autor em `pyproject.toml` é placeholder (`affaan@example.com`).
- **Esta análise**: clone raso, sem histórico. Nenhum teste rodado. A maior parte dos achados dos scanners não foi triada. O arquivo de exemplo de variáveis de ambiente não foi lido.

## 10. Lentes executadas e skips

| Lente | Status | Justificativa / artefato |
|---|---|---|
| REPO_ANALYSIS_PROTOCOL (etapas 0, 1, 2 parcial, 4) | **Executada pelo coordenador, não pelo especialista** | O despacho para `agente-avaliador-repo` falhou com "Concurrent subagent limit reached … Do not retry". A lente foi aplicada diretamente: threat-db (grep), `oss-forensics.mjs` e `skillspector.mjs`, mais leitura do código. As saídas dos scanners estão em `C:\Users\<usuario>\AppData\Local\Temp\claude\47e879206b499f3c\56bef4a6-839e-4b4f-b263-f6670fb1e8f7\scratchpad\ecc-forensics.txt` e `C:\Users\<usuario>\AppData\Local\Temp\claude\47e879206b499f3c\56bef4a6-839e-4b4f-b263-f6670fb1e8f7\scratchpad\ecc-skillspector.txt` (scratchpad, efêmero). **Desvio do papel**: a especialização e o juiz≠gerador não foram respeitados nesta passada. Recomenda-se uma auditoria isolada deste relatório. |
| Etapa 2 (atribuição/stars via `gh`), Etapa 5 (ecossistema), teste do nome do pacote npm | **SKIP** | O escopo pedido é descrição factual a partir do clone local, sem rede. `npm view ecc-universal` (repository/maintainers) não foi rodado [NÃO-VERIFICADO]. |
| Etapas 6-12 (cruzamento com stack, síntese, contribuição) | **SKIP** | O pedido proíbe comparação com outros sistemas. |
| OSV gate | **SKIP** | Sem rede nesta passada. O skillspector rodou sem `osvFetch` ("OSV: não-consultado"). |
| REA (reverse-engineer-anything) | **SKIP** | Não há binário distribuído no clone: `ecc2/` é fonte Rust não compilada e o pacote npm é JS-fonte. Nada foi executado. |
| mimic (API/tráfego) | **SKIP** | Não há API viva a capturar. Os servidores locais (control-pane, plan-canvas, dashboard-web) só existem se o código for executado, o que foi proibido. |
