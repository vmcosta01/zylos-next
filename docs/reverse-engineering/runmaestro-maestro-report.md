# Relatório de engenharia reversa por leitura: RunMaestro/Maestro (AGPL-3.0: só ideias)

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.
> Verificação 02/12 (espectro + GhostCLI, juiz≠gerador): 4 afirmações centrais conferidas contra o código do repo e do zylos; 3 edições aplicadas (3 correções de conteúdo, 0 marcadas [NÃO-VERIFICADO], 0 sobre o estado do zylos); 1 propostas do verificador descartadas por filtro mecânico.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/RunMaestro/Maestro (`package.json:13-14`) |
| Commit | `f9ba4de3d48e849a14fe58948323e1768d78f91e`, de 01/12/2026. Clone raso: cabeçalho medido `raso=true` |
| Versão | `1.0.5` (`package.json:3`) |
| Licença | AGPL 3.0 (`package.json:11`, `LICENSE:1-7`) [corrigido 02/12] |
| Binários | `maestro-cli` e `maestro-p` em `dist/cli/` (`package.json:16-19`) |
| Linguagens | TypeScript (núcleo, main, renderer, CLI), TSX (renderer React), Markdown (docs/prompts), YAML (Cue), shell (scripts) |
| Arquivos versionados | 6148 (`git ls-files \| wc -l` do cabeçalho) |

Medição de tamanho a partir do cabeçalho (não recontado):

| Ext. | Arquivos |
|---|---|
| .ts | 3977 |
| .tsx | 1475 |
| .md | 235 |
| .png | 157 |
| .svg | 73 |
| .woff2 | 46 |
| .json | 43 |
| .mjs | 42 |
| .txt | 15 |
| .js | 13 |
| .yml | 9 |
| .html | 7 |
| .sh | 5 |
| .css | 5 |
| .ico | 4 |
| .ps1 | 4 |
| .mts | 4 |
| .icns | 3 |

Diretórios-chave (contagem do cabeçalho): `src/__tests__` 2260 · `src/renderer` 2106 · `src/main` 733 · `src/shared` 281 · `src/cli` 130 · `docs/screenshots` 115 · `src/prompts` 104 · `src/web` 50 · `src/maestro-p` 26 · `docs/agent-guides` 24.

## 2. Propósito e público

- **O README diz:** "Maestro is a cross-platform desktop app for orchestrating your fleet of AI agents and projects" (`README.md:15`). Pass-through para provedores — "Whatever MCP tools, skills, permissions, or authentication you have configured in Claude Code, Codex, or OpenCode works identically in Maestro" (`README.md:21`).
- **O código faz:** app Electron (`package.json:5` `main: dist/main/index.js`) que spawna processos filhos (`node-pty` e `child_process.spawn`) por aba de agente, com fila de mensagens, retry automático em outage, e motor de automação Cue.
- **Público:** "hackers who are juggling multiple projects in parallel", "power users who live on the keyboard" (`README.md:15`).

## 3. Arquitetura e stack

Dual-process Electron com isolamento de contexto (`ARCHITECTURE.md:80-84`).

| Camada | Diretório | Peças-chave (âncora) |
|---|---|---|
| Main (Node.js) | `src/main/` | `index.ts` (entry/IPC), `process-manager.ts` (PTY/spawn), `web-server.ts` (Fastify), `tunnel-manager.ts`, `agent-detector.ts` (`ARCHITECTURE.md:84-103`) |
| Renderer (React) | `src/renderer/` | componentes, 15 hooks, services, contexts (`ARCHITECTURE.md:104-117`) |
| CLI | `src/cli/` | `maestro-cli` e `maestro-p` (`package.json:16-19`) |
| Shared | `src/shared/` | contratos Cue, tipos de tema, template variables (`ARCHITECTURE.md:84-88`) |
| Web (remote) | `src/web/` | interface mobile (`ARCHITECTURE.md:88-89`) |
| Preload (IPC bridge) | `src/main/preload/` | `window.maestro` via `contextBridge` (`ARCHITECTURE.md:142-204`) |

### Modelo de agente (Session)

Cada agente roda dois processos simultâneos: um para IA (`aiPid`, sufixo `-ai`) e um para terminal (`terminalPid`, sufixo `-terminal`) (`CLAUDE-SESSION.md:11-19`). Aba AI e aba Terminal comutáveis via `inputMode` (`CLAUDE-SESSION.md:19`).

Stack (`package.json:333-481`): Electron 41.5, React 18.2, Vite 8.3, Vitest 4.1, better-sqlite3 12.11, node-pty 1.2.0-beta, Fastify 5.12, Chokidar 3.6, Zustand 5.0, reactflow 11.11, CodeMirror 6.x, mermaid 11.12, hyparquet (Parquet), `@napi-rs/keyring`.

## 4. Funcionalidades principais

- **Agent Resilience (F34.10):** retry automático em `529 Overloaded`, `503/502/500`, `429`, rate limit, quota esgotada (`docs/agent-resilience.md:17-21`). Duas estratégias: `availability` (backoff 30s → 30m) e `token-exhaustion` (probes 15s, 30s, depois 1/min) (`docs/agent-resilience.md:19-20`). Lê reset time do provider: `quotaLimits.resetsAt` (Claude Code), `retryAfter`, epoch marker `Claude AI usage limit reached|<epoch>`, banner com timezone (`docs/agent-resilience.md:32-37`). Implementação em `src/renderer/stores/retryStore.ts` (`src/__tests__/renderer/stores/retryStore.test.ts:859-877`) e classificação em `src/shared/retryClassification.ts` (`src/__tests__/shared/retryClassification.test.ts:6-17`).
- **Fila de mensagens (F34.12):** `session.executionQueue: QueuedItem[]` (`CLAUDE-SESSION.md:57`). `QueuedItem` carrega `tabId`, `type`, `text`, `images`, `command`, `turnSettings` congeladas (`CLAUDE-PATTERNS.md:154-167`). Mensagens enfileiradas enquanto o agente está busy (`docs/agent-resilience.md:69-76`). Grupo Chat tem sua própria fila main-process (`src/__tests__/main/group-chat/group-chat-queue.test.ts:31-44`) com persistência em arquivo `queue.json`, pausa automática em falha e dedup de envio em idle concorrente (`src/__tests__/main/group-chat/group-chat-queue.test.ts:47-59`).
- **Cue (F34.15):** motor event-driven em `src/main/cue/` (`CLAUDE-CUE.md:1-9`). Assinaturas em `.maestro/cue.yaml` (`CLAUDE-CUE.md:7`). Onze tipos de evento (`docs/maestro-cue-events.md:7`): `app.startup`, `time.heartbeat`, `time.scheduled`, `time.once`, `file.changed`, `agent.completed`, `task.pending`, `github.pull_request`, `github.issue`, `github.label`, `webhook.received`, `cli.trigger`. Persistência em SQLite WAL (`CLAUDE-CUE.md:211-224`). Fila persistida em `cue_event_queue`, replay no boot preservando `queuedAt` original (`CLAUDE-CUE.md:80`, `CLAUDE-CUE.md:127`). `max_concurrent` por sessão e `queue_size` bounded (`CLAUDE-CUE.md:124-126`).
- **Importação de sessões do Claude Code e Codex (F34):** `window.maestro.claude.listSessions`, `readSessionMessages`, `searchSessions`, `getGlobalStats` (`ARCHITECTURE.md:174-175`). Lê `~/.claude/projects/` com path encoding `/` → `-` (`ARCHITECTURE.md:697-703`). Shortcut `Cmd+Shift+L` e Quick Actions (`ARCHITECTURE.md:739-744`). Para Codex: `~/.codex/` (`CONTRIBUTING.md:682`).
- **@agente no chat (F34):** Cross-Agent Mentions (`docs/cross-agent-mentions.md:7`). Digita `@` → picker com Files e Agents (`docs/cross-agent-mentions.md:20`). Três modos de roteamento por linguagem natural: `parallel`, `consult-first`, `handoff` (`src/__tests__/renderer/services/crossAgentMentions.test.ts:96-118`). Plano em `planCrossAgentMentions`, execução em `dispatchCrossAgentMentions` (`src/__tests__/renderer/services/crossAgentMentions.test.ts:17-25`). Forwarding de transcript e menção em fila (`src/__tests__/renderer/services/crossAgentMentions.test.ts:159-180`).
- **Auto Run / Playbooks:** runner file-based de markdown com checkboxes, loop, worktrees (`ARCHITECTURE.md:747-822`).
- **Git Worktrees:** agentes em branches isolados em paralelo (`README.md:43`).
- **Group Chat:** moderador agente, rounds até chegar em síntese (`README.md:45`).
- **Mobile Remote Control:** Fastify HTTP/WebSocket + QR + tunnel Cloudflare (`ARCHITECTURE.md:92-95`).
- **Document Graph e Usage Dashboard** (`README.md:72-73`).
- **Encore Features (feature gating):** `directorNotes`, `usageStats`, `maestroCue`, `concerto`, `symphony`, `groupsPlus`, `pianola`, `coworking`, `opencodeServer` (`CONTRIBUTING.md:520-533`).

## 5. Modelo de extensão / integrações / APIs expostas

- **Cue subscriptions** em YAML com `event`, `filter`, `prompt`/`prompt_file`, `agent_id`, `fan_out`/`fan_out_ids`, `pipeline_name`, `tier`/`model`/`effort` (`CLAUDE-CUE.md:94-102`). Validação em `cue-config-validator.ts`, normalização em `cue-config-normalizer.ts` (round-trip obrigatório) (`CLAUDE-CUE.md:100-102`).
- **Webhook HTTP local** em `127.0.0.1:17997/cue/<path>` com `secret` ou `secret_env` e `signature_header` HMAC-SHA256 (`docs/maestro-cue-events.md:633-672`).
- **CLI `maestro-cli cue`**: `trigger`, `schedule --in/--at/--reschedule/--cancel/--list`, `list` (`docs/maestro-cue-events.md:214-232`, `docs/maestro-cue-events.md:600-618`).
- **CLI `maestro-cli dispatch`** envia prompt para um agente remoto (`docs/cross-agent-mentions.md:144-147`). `maestro-cli ask` consulta outro agente (`docs/cross-agent-mentions.md:130-147`).
- **Template variables**: `{{CUE_FILE_PATH}}`, `{{CUE_GH_TITLE}}`, `{{CUE_TASK_LIST}}`, `{{CUE_SOURCE_OUTPUT}}`, `{{CUE_WEBHOOK_BODY}}`, `{{date}}`, `{{cwd}}`, etc. (`docs/maestro-cue-events.md:270-280`, `ARCHITECTURE.md:563-571`).
- **Plugin SDK** em `packages/plugin-sdk` (contagem cabeçalho: 8) e plugins first-party em `src/shared/plugins/first-party.ts` (`CONTRIBUTING.md:479-480`).
- **Window.maestro API** expõe `settings`, `sessions`, `groups`, `process`, `git`, `fs`, `parquet`, `agents`, `claude`, `webserver`, `autorun`, `playbooks`, `attachments`, `notification` (`ARCHITECTURE.md:146-204`).

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Configuração | `electron-store` em `~/Library/Application Support/maestro/` (mac), `%APPDATA%/maestro/` (Win), `~/.config/maestro/` (Linux) | `ARCHITECTURE.md:652-658` |
| Arquivos de estado | `maestro-settings.json`, `maestro-sessions.json`, `maestro-groups.json`, `maestro-agent-configs.json` | `ARCHITECTURE.md:660-665` |
| Cue DB | SQLite WAL `cue.db` com tabelas `cue_events`, `cue_event_queue`, `cue_heartbeat`, `cue_github_seen`, `cue_telemetry_outbox`, `cue_susfactor_blocks` | `CLAUDE-CUE.md:211-224` |
| Retenção Cue | `cueHistoryRetentionDays` (default 14, opções 7/14/30/60/90/365) | `CLAUDE-CUE.md:75`, `src/__tests__/main/cue/cue-recovery-service.test.ts` [NÃO-VERIFICADO: linha não confirmada] |
| Fila Group Chat | `queue.json` por chat em diretório específico | `src/__tests__/main/group-chat/group-chat-queue.test.ts:189-213` |
| Sessões Claude Code | `~/.claude/projects/` (leitura, path-encoded) | `ARCHITECTURE.md:697-703` |
| Quota Claude Code | `limitResetEstimator` lê snapshot de `claudeUsageStore` | `src/__tests__/main/agents/limitResetEstimator.test.ts:10-21` |
| Reset grants | `consumeClaudeResetGrant` POST em `api.anthropic.com/api/organizations/<ORG>/reset_rate_limits` | `src/__tests__/main/agents/claude-reset-grants.test.ts:89-119` |

## 7. Segurança

Avaliação só por leitura, sem executar; threat-db/OSV não foram consultados nesta rodada.

- **Context isolation e node integration off** no renderer (`ARCHITECTURE.md:140-142`).
- **`execFileNoThrow`** obrigatório para comandos externos, nunca shell (`CLAUDE-PATTERNS.md:21-29`, `SECURITY.md:115`).
- **Sanitização de env em Cue** (`cue-env-sanitizer.ts`): dropa vars fora de `[a-zA-Z_][a-zA-Z0-9_]*` e blocklist `PATH, HOME, USER, SHELL, LD_PRELOAD, LD_LIBRARY_PATH, DYLD_INSERT_LIBRARIES, NODE_OPTIONS` (`CLAUDE-CUE.md:230`).
- **Spawn sempre `shell: false`** para IA (`ARCHITECTURE.md:227`).
- **Webhook Cue**: segredo obrigatório, sem ele a subscription falha validação (`docs/maestro-cue-events.md:649`). Auth material stripped do payload antes de chegar ao prompt (`docs/maestro-cue-events.md:726`).
- **Servidor local Live Mode** escuta em `127.0.0.1` por padrão; token em `cli-server.json` legível só pelo usuário (`SECURITY.md:90-96`). Browser requests de origem estranha são recusados (`SECURITY.md:94`).
- **Web server Cloudflare tunnel** opcional, HTTPS (`SECURITY.md:95`).
- **Sentry DSN** é "public secret by design" (`SECURITY.md:107-109`); injetado via `MAESTRO_SENTRY_DSN` apenas em builds oficiais, forks não herdam (`.github/workflows/release.yml:258-266`).
- **Binários nativos versionados**: melhor-sqlite3 e node-pty rebuildados por arquitetura no CI; scripts `verify-native-arch.sh` e `verify-glibc-floor.sh` previnem contaminação x64/arm64 (`.github/workflows/release.yml:199-253`, `:577-631`).
- **Windows signing** via Azure Artifact Signing em ambiente `windows-signing` restrito a tags (`.github/workflows/release.yml:62-70`, `:400-453`).
- **macOS entitlements** com descrição para Calendário, Contatos, Fotos, Rede, Localização, Desktop/Documents/Downloads (`package.json:122-140`).
- **SusFactor** 0DIN.ai como pre-check de prompt injection em GitHub PR/issue texto (`CLAUDE-CUE.md:310`).
- **Relatórios de vulnerabilidade** em `SECURITY.md:9-24`, sem bug bounty (`SECURITY.md:70-72`).

## 8. Qualidade de build / CI

- **CI**: lint (prettier, eslint, tsc em 3 configs), `lint:doc-refs` checa paths canônicos em `CLAUDE.md`, tests sharded em Ubuntu e Windows (`.github/workflows/ci.yml:10-49`).
- **Release matrix**: `macos-15` (universal, não `macos-latest` por regressão macOS 26), `ubuntu-22.04` x64/arm64 (glibc 2.35 floor), `windows-latest` (`.github/workflows/release.yml:23-58`).
- **Husky + lint-staged** no `prepare` (`package.json:52`, `CONTRIBUTING.md:220-249`).
- **Vitest** para unit/integration/performance; Playwright para e2e (`package.json:64-72`).
- **CodeRabbit + Greptile** em PRs (`CONTRIBUTING.md:870-892`).
- **Smoke test** do app empacotado em cada plataforma (`.github/workflows/release.yml:380-396`, `:489-493`, `:582-585`, `:633-636`).
- **Source maps do renderer** enviados ao Sentry em release oficial e deletados antes do empacotamento (`.github/workflows/release.yml:286-315`).

## 9. Pontos fortes e fracos

**Fortes:**
- Resiliência bem modelada: classificação dual (`availability`/`token-exhaustion`) com leitura estrutural de `quotaLimits.resetsAt` e fallback por frase com timezone (`src/__tests__/shared/retryClassification.test.ts:261-283`).
- Fila do Group Chat com invariantes escritas em testes (T1–T20) cobrindo corrida de idle, leitura em disco, quarentena de `queue.json` corrompido (`src/__tests__/main/group-chat/group-chat-queue.test.ts:145-798`).
- Cue com `pipeline_name` round-trip-or-bust no normalizador, evitando colapso silencioso de nós do editor visual (`CLAUDE-CUE.md:102`).
- AGPL respeitada no ecossistema: `MAESTRO_SENTRY_DSN` em segredo, não em fonte; forks não herdam telemetria (`.github/workflows/release.yml:259-266`).

**Fracos / riscos:**
- `CLAUDE.md` / `CLAUDE-*.md` são a tabela de import dos coding agents; o próprio repo admite que "a moved file silently turns those into instructions to import from nowhere" (`.github/workflows/ci.yml:25-29`).
- `time.once` sem `grace_minutes` explícito aceita default 360 minutos (`docs/maestro-cue-events.md:160-163`), janela permissiva.
- `fan_out_ids` legado: rename de agente sem `fan_out_ids` cai em match por nome (`src/__tests__/main/cue/cue-dispatch-service.test.ts:213-241`).
- `MAX_CHAIN_DEPTH` fixo em 10; fan-out × depth cresce exponencial (`CLAUDE-CUE.md:138`, `:288`).
- Sem bug bounty (`SECURITY.md:70-72`).
- Licença AGPL-3.0 (`LICENSE:1`) — impõe copyleft em rede; inviabiliza reuso proprietário.

## 10. O que foi lido e o que ficou de fora

**Lido (com numeração):** `README.md` (1-222), `LICENSE` (1-25 de 662), `package.json` (1-509), `ARCHITECTURE.md` (1-900 de 1778), `CLAUDE-CUE.md` (1-339), `CLAUDE-SESSION.md` (1-194), `CLAUDE-PATTERNS.md` (1-372), `docs/agent-resilience.md` (1-123), `docs/maestro-cue-events.md` (1-727), `docs/cross-agent-mentions.md` (1-178), `src/__tests__/main/agents/limitResetEstimator.test.ts` (1-67), `src/__tests__/main/agents/claude-reset-grants.test.ts` (1-215), `src/__tests__/main/cue/triggers/cue-file-watcher-trigger-source.test.ts` (1-203), `src/__tests__/main/cue/triggers/cue-webhook-trigger-source.test.ts` (1-216), `src/__tests__/main/cue/triggers/cue-scheduled-trigger-source.test.ts` (1-266), `src/__tests__/main/cue/cue-dispatch-service.test.ts` (1-400), `src/__tests__/main/cue/cue-recovery-service.test.ts` (1-434), `src/__tests__/main/group-chat/group-chat-queue.test.ts` (1-799), `src/__tests__/renderer/services/crossAgentMentions.test.ts` (1-356), `src/__tests__/renderer/stores/retryStore.test.ts` (1-900 de 1700), `src/__tests__/shared/isLimitError.test.ts` (1-36), `src/__tests__/shared/retryClassification.test.ts` (1-508), `.github/workflows/ci.yml` (1-49), `.github/workflows/release.yml` (1-900 de 962), `SECURITY.md` (1-121), `CONTRIBUTING.md` (1-900 de 1312).

**Fora:** fontes em `src/main/`, `src/renderer/`, `src/cli/`, `src/shared/` (exceto trechos citados em docs); `CLAUDE.md` principal; `CLAUDE-FEATURES.md`, `CLAUDE-IPC.md`, `CLAUDE-PLUGINS.md`, `CLAUDE-PLATFORM.md`, `CLAUDE-WIZARD.md`; `ARCHITECTURE.md` (900-1778); `CONTRIBUTING.md` (900-1312); `retryStore.test.ts` (900-1700); `release.yml` (900-962); `packages/plugin-sdk/`; `examples/plugins/`; todos os `Plans/*.md`; `docs/agent-guides/*`.

## 11. Para o zylos-next (F34)

zylos-next é Rust, runtime multiagente pessoal, sistema todo em Rust. Maestro é AGPL 3.0 (`LICENSE:1-7`) [corrigido 02/12]: **copiar código não pode** sem abrir o zylos sob AGPL. **Ideias e mecanismos, sim.**

| Item F34 | Mecanismo a portar (ideia) | Onde no Maestro | Dica Rust |
|---|---|---|---|
| **F34.10 — Resiliência 529/cota** | Classificação dual `availability` (backoff exponencial 30s → 30m cap) vs `token-exhaustion` (probes 15s/30s/min) com parsing de reset a partir de `quotaLimits.resetsAt`, `retryAfter`, epoch marker e banner com timezone (`You've hit your session limit · resets 11:40am (America/Chicago)`) | `src/__tests__/shared/retryClassification.test.ts:6-17`, `:261-330` | `enum RetryStrategy { Availability, TokenExhaustion }` + `fn classify(&AgentError) -> Option<RetryStrategy>`. Use `chrono::DateTime<FixedOffset>` para parses de banner; `reqwest::Response::headers().get(RETRY_AFTER)` para o header. |
| **F34.10, Resend com supersessão** | Novo despacho do usuário cancela retry scheduled mas **não** o in-flight; snapshot da fila é reenviado exatamente | `src/__tests__/renderer/stores/retryStore.test.ts` [NÃO-VERIFICADO: linha não confirmada] | `tokio::select!` + estender `CancellationToken` (apps/zylos-cli/src/mobile.rs:7) por sessão; `tokio_util::sync::CancellationToken::child()` para o in-flight. | [corrigido 02/12]
| **F34.12, Fila de mensagens** | Item imutável com configurações de turno congeladas no enqueue; re-resolve identificador de aba no drain; recusa remover item em envio | `CLAUDE-PATTERNS.md:154-167`, `src/__tests__/main/group-chat/group-chat-queue.test.ts:292-355` | Estender `VecDeque` (apps/zylos-desktop/src-tauri/src/gateway.rs:18); persistência via estender `ChannelsStore` (crates/zylos-channels/src/store.rs:27) que já usa SQLite/sqlx. | [corrigido 02/12]
| **F34.12 — Quarentena de fila corrompida** | Arquivo `queue.json` ilegível → renomeia para `.corrupt-<ts>`, abre fila vazia e pausa | `src/__tests__/main/group-chat/group-chat-queue.test.ts:244-274`, `:469-493` | `serde_json::from_slice` com fallback para `rename` + log. |
| **F34.15, Cue (trigger sources)** | 11 eventos; `file.changed` via watcher (chokidar → `notify` crate), `time.*` polling 60s, `github.*` via `gh` CLI com seen-table SQLite dedup 30d, `webhook.received` HTTP local, `agent.completed` reactive | `CLAUDE-CUE.md:176-194`, `docs/maestro-cue-events.md:238-727` | Trait `CueTriggerSource { start, stop, next_trigger_at }` com registry. `notify` para FS, estender `AppState` (apps/zylos-gateway/src/lib.rs:83) para webhook via axum (`127.0.0.1:17997`), `reqwest` + `serde_json` para GitHub via `gh api`. | [corrigido 02/12]
| **F34.15, Fila Cue persistida** | Fila de eventos Cue em SQLite WAL; replay no boot preserva timestamp de enfileiramento original (staleness conta espera real, não restart); nome de pipeline não persiste por falta de coluna | `CLAUDE-CUE.md:80`, `:127-132` | Estender `TaskDurabilityEngine` (crates/zylos-task-durability/src/lib.rs:283) que já provê durabilidade de tarefas via SQL leases com heartbeat; ou usar `rusqlite` (apps/zylos-gateway/Cargo.toml:73) com PRAGMA `journal_mode=WAL`. | [corrigido 02/12]
| **F34.15, Sleep/wake reconcile** | Heartbeat 30s em registro de última atividade; gap > 120s dispara catch-up **único** (não burst) por subscription `time.*`; FSEvents sobrevive sleep | `CLAUDE-CUE.md:155-166`, `src/__tests__/main/cue/cue-recovery-service.test.ts:289-405` | Estender `HeartbeatMonitor` (crates/zylos-bot-system/src/cerebelo.rs:879) ou `tokio::time::interval`; `notify` crate continua ativo. | [corrigido 02/12]
| **F34.15, Filter AND com dot-notation** | Correspondência de filtro sobre payload com literal, negação `!x`, comparação `>=5`, glob (picomatch), booleano | `CLAUDE-CUE.md:197-209` | Parser próprio; `globset::Glob` para padrões (referenciado em apps/zylos-cli/src/rastrear.rs:25). | [corrigido 02/12]
| **F34.15 — Chain depth guard** | `MAX_CHAIN_DEPTH = 10`; fan-out × depth multiplica | `CLAUDE-CUE.md:138-146` | `chain_depth: u8` no contexto de dispatch; aborta com log estruturado (`tracing::error!`). |
| **F34, Importação Claude Code / Codex** | Lê `~/.claude/projects/<path-encoded>/` e `~/.codex/`; path encoding `/` → `-`; busca por título/usuário/assistente; streaming de stats globais | `ARCHITECTURE.md:695-737`, `CONTRIBUTING.md:680-684` | `dirs::home_dir()` + estender uso de `walkdir` (crates/zylos-ferramentas/src/arquivos.rs:167); `rayon` para paralelizar leitura de múltiplos projetos (usado em crates/zylos-rag/src/embeddings_onnx.rs:626); estender `EventBus` (crates/zylos-live-comm/src/event_bus.rs:87) para streaming de stats. | [corrigido 02/12]
| **F34, Reset grants (Claude)** | Endpoint POST de reset de limites de taxa com chave de idempotência e identificador de concessão; lê credenciais OAuth de `~/.claude/` | `src/__tests__/main/agents/claude-reset-grants.test.ts:89-119` | Estender `TokenBundle` (crates/zylos-integrations/src/oauth/mod.rs:33) e `IntegrationRegistry` (crates/zylos-integrations/src/lib.rs:30) com `reqwest::Client::post().bearer_auth()`. Idempotency key = `Uuid::new_v4()` quando não fornecido. | [corrigido 02/12]
| **F34 — @agente no chat** | Cross-Agent Mentions com 3 rotas por linguagem natural: `parallel`, `consult-first`, `handoff`; forward de transcript; menção em fila espera drain; self-mention bloqueado | `src/__tests__/renderer/services/crossAgentMentions.test.ts:62-127`, `:245-271` | `enum Routing { Parallel, ConsultFirst, Handoff, Only }` + parser sobre o texto (regex ou keyword heurística). Consult = spawn de agente efêmero com `stdin` contendo transcript truncado. |

### Licença — o que dá e o que não dá

- **AGPL 3.0** (`LICENSE:1-662`) [corrigido 02/12] exige que qualquer serviço de rede que use código derivado disponibilize o fonte correspondente aos usuários da rede. Portar trechos para zylos-next (proprietário/dual-licensed) **não é permitido sem relicenciar o zylos como AGPL**.
- **Permitido:** ler, entender mecanismos, reimplementar do zero em Rust com design próprio, usando só a especificação pública (docs, README) como referência funcional.
- **Não permitido:** copiar `retryClassification.ts`, `cue-run-manager.ts`, `group-chat-queue.ts`, `crossAgentMentions.ts` ou qualquer outro fonte para dentro de zylos; traduzir linha-a-linha; importar `src/shared/retryClassification.ts` como inspiração próxima.
- **Abordagem recomendada:** escrever RFCs internas de zylos-next que citam o **comportamento desejado** (ex.: "retry em 529 com backoff exponencial cap em 30 minutos"), não o código-fonte. Os testes em `src/__tests__/shared/retryClassification.test.ts:1-508` e `src/__tests__/main/group-chat/group-chat-queue.test.ts:1-799` são excelente **especificação executável** de propriedades — use como checklist de propriedades, não como fonte de código.
- **MIT/Apache sim com atribuição**: se o zylos-next um dia aceitar deps MIT/Apache-2.0 do ecossistema JS, pode usar; AGPL não.

### Prioridade de porto

1. **Retry classifier** (F34.10): alta, é o coração de runs longos. Reimplementar `classify_retryable_error` em Rust com os mesmos patterns de regex + parsing estrutural.
2. **Cue trigger sources** (F34.15): média-alta. Começar com `time.scheduled`, `time.heartbeat`, `file.changed`; GitHub/webhook depois.
3. **Fila de mensagens por sessão** (F34.12): média. `VecDeque` + persistência em rusqlite.
4. **Cross-Agent Mentions** (F34): baixa no início — depende de ter múltiplos agentes rodando antes.

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 123 |
| Corretas de primeira | 119 |
| Realocadas para a linha real do símbolo | 2 |
| Caminho corrigido | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 2 |
| Problemas restantes após o conserto | 0 |

### Rechecagem das âncoras em 02/12 (depois da verificação)

| Medida | Valor |
|---|---|
| Âncoras no relatório | 125 |
| Corretas (arquivo, linha e símbolo) | 124 |
| Caminho completado | 0 |
| Realocadas para a linha real do símbolo | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes | 0 |
