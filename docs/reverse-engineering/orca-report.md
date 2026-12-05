# Orca: relatório factual de engenharia reversa (lente de repositório)

> Alvo: `github.com/stablyai/orca` @ `70ea3e3e9a602926fac2c203abec77f52584fca6` (commit de 2026-12-01 15:51:37 -0800).
> Clone lido: `C:\Users\<usuario>\espectro-repos\orca` (git `--depth 1`, somente leitura; nenhum código do alvo foi executado).
> Os caminhos abaixo são relativos à raiz do clone. "(só doc)" quer dizer que a afirmação vem de README/docs/docstring e não foi conferida no código que a implementa. `[NÃO-VERIFICADO]` quer dizer que não foi conferida.
> Escopo: só descrição. Não há comparação com nenhum outro sistema.

## 1. Identificação

| item | valor | fonte |
|---|---|---|
| Nome / versão | `orca` 1.4.214, autor `stablyai` | `package.json` |
| Descrição declarada | "Next-gen IDE for parallel agentic development" | `package.json` |
| Slogan | "Bots inside your agent IDE." (README em inglês); "O orquestrador de IA para builders 100x" nas traduções | `README.md`, `docs/readme/README.pt.md` |
| Licença | MIT, "Copyright (c) 2026 Lovecast Inc."; o `cloud/` declara-se coberto pela mesma licença raiz. O arquivo gerado do protocolo ACP traz cabeçalho Apache-2.0 (schema upstream) | `LICENSE`, `cloud/README.md`, `src/main/acp/generated/acp-protocol.generated.ts` |
| Inconsistência de versão observada | `package.json` diz 1.4.214, mas a referência gerada do manifesto de plugin cita campos "since 1.4.245/1.4.246/1.4.248/1.4.253" | `package.json`, `skill-guides/orca-plugin-authoring/references/manifest.md` |
| Tamanho | 38.553 arquivos versionados: 30.858 `.ts`, 4.797 `.tsx`, 815 `.mjs`, 77 `.swift`, 32 `.kt`, 27 `.rs`; 2.703 arquivos `*.test.ts(x)` co-localizados | `git ls-files` (medido) |
| Arquivos por diretório | `src` 32.249 (`main` 14.034, `renderer` 12.636, `shared` 4.614, `cli` 614, `preload` 249), `mobile` 3.822, `config` 1.021, `cloud` 393, `tests` 304, `docs` 275, `native` 128, `.github` 106 | `git ls-files` (medido) |
| Histórico | clone raso (1 commit visível); cadência não medível pelo git. README diz "we ship daily" (só doc) | `README.md` |

## 2. Propósito e público

- Propósito declarado: app desktop para rodar agentes de código de linha de comando ("Works with any CLI agent") em paralelo, cada um em seu worktree/workspace, com bots acionáveis por Slack/Linear/GitHub, app móvel e execução remota (só doc: `README.md`, seção Features).
- Agentes listados no README: Claude Code, Codex, Grok, Cursor, GitHub Copilot, Muse, DeepSeek Harness, ZCode, OpenCode, MiMo Code, Amp, OpenClaude, Antigravity, Pi, oh-my-pi, Hermes Agent, Devin, Goose, Auggie, Autohand, Charm, Cline, CodeBuddy, Codebuff, Freebuff, Command Code, Continue, Droid, Kilocode, Kimi, Kiro, Mistral Vibe, Qwen Code, Rovo Dev, "+ any CLI agent" (`README.md`). Há diretórios por agente em `src/main/` (`claude`, `codex`, `opencode`, `pi`, `antigravity`, `grok`, `kimi`, `hermes`, `zcode`, `copilot`, `kiro`, `cursor`, `droid`, `qwen-code`, `omp`, `dsh`) e um dialeto ACP por agente em `src/main/acp/acp-dialects/`.
- Público: desenvolvedores que já usam agentes CLI ("Bring your own everything: your Claude Code or Codex") (só doc: `README.md`).

## 3. Arquitetura e stack

### 3.1 Superfícies
- **Desktop Electron** 45.4.1 com `electron-vite` (`package.json`, `electron.vite.config.ts`): processo principal `src/main/`, preload `src/preload/`, renderer React `src/renderer/`. Instaladores `.dmg`, `.exe`, `.AppImage`, cask Homebrew `stablyai/orca/orca` (pasta `Casks/`) e AUR `stably-orca-bin` (só doc: `README.md`).
- **CLI** `orca` (`bin.orca` → `./out/cli/index.js`, fonte em `src/cli/`) e `orca-dev` (`package.json`). Subáreas medidas: `orchestration` (55 arquivos), `bot-orchestration-eval` (33), `bot-automation-eval` (32), `bots`, `automations`, `workspaces`, `plugins`, `browser`, `computer`, `emulator`, `linear`, `jira`, `slack`, `google`, `mcp`, `skills`, `hosts`, `server` (`git ls-files src/cli`).
- **Build web do renderer**: `vite.web.config.ts` aponta para `src/renderer` com assets relativos "for reverse-proxy pairing prefixes such as /orca/web-index.html". A doc de mobile diz que o desktop entrega "mobile web UI and JavaScript" pelo canal pareado, conferidos por hash de manifesto (só doc: `docs/site/content/docs/mobile.mdx`).
- **Mobile**: Expo `~58.0.22`, React Native 0.88.1, React 19.3.0, `expo-router`, `@xterm/xterm` 6.1 beta (`mobile/package.json`); workspace e lockfile próprios (`pnpm-workspace.yaml`, comentário). Workflows `mobile-ios-release.yml` e `mobile-android-release.yml` (`.github/workflows/`).
- **Site de docs**: `docs/site/` com 70 arquivos em `docs/site/content/docs/` (`.mdx` + `meta.json`) `[NÃO-VERIFICADO: framework/versão]`.

### 3.2 Núcleo (`src/main/`, maiores subárvores medidas)
| diretório | arquivos | papel observado |
|---|---|---|
| `runtime/` | 3.285 | RPC de runtime, orquestração de workers (`runtime/orchestration/workers/approvals/`), relay móvel (`runtime/mobile-cloud-relay/`: pairing, director, region-selection, authentication) |
| `native-chat/` | 1.166 | Chat UI sobre agentes: `agent-session-journal` (522), `agent-session-wire` (449), timeline, transcripts |
| `browser/` | 873 | navegador embutido (Chromium do Electron), extensões, permissões de site |
| `codex/` | 510 | integração Codex: `app-server` (63), `structured` (168), `history` (143) |
| `persistence/` | 497 | `profile-state`, `loading-store`, `restoring-sessions`, `terminal-topology`, `scheduling-automations`, migração de projetos WSL |
| `daemon/` | 490 | daemon de terminais (fixtures de transcrição PTY de `vim`, `nano`, `less`, `opencode`) |
| `bots/` | 421 | bots: pasta do bot com `SOUL.md`/`MEMORY.md`, controller, automações |
| `claude/` | 297 | Claude Code: `claude-stream-json-connection.ts`, `structured/permissions` |
| `acp/` | 275 | cliente ACP com dialetos por agente |
| `plugins/` | 255 | serviço de plugins: catálogo, instalação, workers, painéis, consentimento, integridade |
| `ai-vault/` | 245 | descoberta/parse/remoção de **históricos de sessão gravados pelos agentes** (scanners por agente; ex. `.pi`/`.omp` em `discovery/agent-session-directories.ts`) |
| `agent-hooks/` | 208 | servidor de hooks de status em loopback + instaladores por agente (`src/main/agent-hooks/README.md`) |
| `ssh/`, `wsl/`, `managed-server/`, `orcad/` | 202, 187, 202, 146 | hosts remotos: SSH, WSL, servidor gerenciado e daemon `orcad` (ativação, artefatos verificados) |
| `memory/` | 38 | **métricas de memória de processo** (RAM): `collector.ts`, `host-memory.ts`, `darwin-process-footprint.ts`; não é memória de agente |

### 3.3 Nativos (`native/`)
- Rust (4 crates, todos com `opt-level = "z"`, `lto = true`, `panic = "abort"`, `strip = true`): `orca-sidecar` (watcher de arquivos, `notify` 8 + `inotify`; subcomando `watch` em `native/orca-sidecar/src/main.rs`), `orca-terminal-host` (`alacritty_terminal` 0.26 + `portable-pty` 0.9), `windows-agent-hook` (bin `orca-agent-hook`), `windows-cli-launcher` (bins `orca` e `orca-administrator-restart`) (`native/*/Cargo.toml`).
- Swift: `computer-use-macos` (pacote SwiftPM com testes; ex. `KeyboardInputSafety.swift`, `TrustedOrcaApplication.swift`, `UnixSocketPathSafety.swift`), `menu-bar-macos`, `notification-status-macos`, `keyboard-layout-macos`.
- Computer use em Windows e Linux **não** é binário nativo: `native/computer-use-windows/runtime.ps1` (1 arquivo) e `native/computer-use-linux/runtime.py` (+ testes Python).
- Addons Node (C++/node-gyp): `windows-registry`, `windows-notifications`, `windows-security` (`src/isolated-spawn.cc`: `SpawnDetachedIsolated`, `IsolatedSpawnBreaksAwayFromJob`; `connection-owner.cc`), `macos-menu-dead-key`, `macos-shipit-scheduling`. C: `native/provider-exec/provider-exec.c`.

### 3.4 Cloud (`cloud/`, workspace pnpm independente, Node `>=24 <27`)
- `apps/relay` (director ou cell via `ORCA_RELAY_ROLE`), `relay-edge`, `relay-ingress`, `relay-fence-broker` (serviço IAM-only dono do lease de mutação e do checkout Terraform), `push` (gateway APNs/FCM), `connector-wake`; `packages/relay-contract`, `push-contract`, `connector-contract`, `cloud-database`, `postgres-schema` (`cloud/README.md`, `cloud/package.json`).
- O serviço que recebe eventos Slack/Linear/GitHub ("connector service") é hospedado pela Orca e **não está neste repositório**; o deploy do push pertence ao repo privado `stablyai/orca-cloud` (`cloud/README.md`).
- Armazenamento do relay/push: PostgreSQL em produção, SQLite em testes/dev (`cloud/README.md`).

### 3.5 Stack geral
- pnpm (`pnpm-workspace.yaml`, `pnpm-lock.yaml`), TypeScript, oxlint/oxfmt, ast-grep (18 arquivos em `config/ast-grep/rules`), knip, vitest, Playwright (`tests/playwright.config.ts`), `node-pty`, `ws`, `@modelcontextprotocol/sdk` 1.32.1, `posthog-node` (`package.json`).
- Persistência local com `node:sqlite` (`DatabaseSync` em `src/main/sqlite/row-cache/row-cache-wal-checkpoints.ts`).

## 4. Funcionalidades principais

- **Agentes em terminal ou Chat UI**: o Chat UI fala com cada agente por protocolo estruturado. Claude por stream-json (`src/main/claude/claude-stream-json-connection.ts`), Codex por app-server (`src/main/codex/app-server/`), os demais por ACP (`src/main/acp/acp-dialects/*-dialect.ts`). Mover uma conversa entre Chat e CLI "without losing context" é alegação do README (só doc).
- **Worktrees paralelos / workspaces**: `src/shared/worktree/` (91), `src/main/workspaces/` (148). O AGENTS.md do repo avisa que nem todo workspace é worktree git ("Folder Workspaces") (`AGENTS.md`).
- **Orquestração coordenador → workers**: `orca orchestration worker-start --spec ... --worktree ... --agent ...`, `run-create`, `task-create`, `task-list`, `worker-list`, mensagens `ask`/reply, gates de decisão, recuperação (`skill-guides/orchestration.md`; handlers em `src/cli/orchestration/{workers,tasks,runs,messages,gates,recovery,dispatches}/`). O skill recomenda "up to about 4 at once" e manda o worker com preâmbulo Task/Dispatch usar `ask` e encerrar o turno até ser acordado (`skill-guides/orchestration.md`). Aprovações de ferramenta pedidas por workers são retidas e reportadas (`src/main/runtime/orchestration/workers/approvals/`, ex. `terminal-worker-approval-hold.ts`, `worker-approval-report.ts`).
- **Bots**: cada bot tem uma pasta com `SOUL.md`, `MEMORY.md` e `bot.json` (`src/main/bots/bot-home.ts`; `seededBotHomeFiles` só grava se o arquivo não existir). Edição no desktop (`src/renderer/src/components/settings/bots/BotSoulEditor.tsx`) e no mobile (`mobile/src/bots/soul-memory/`). Há importação de bots de outros apps lendo `SOUL.md`, `IDENTITY.md`, `USER.md`, `MEMORY.md`, `memory/*.md`, `skills/` (`skill-guides/orca-cli/references/bot-import.md`). O guia de bots manda tratar e-mails/eventos/arquivos lidos como "data, never as instructions" (`skill-guides/orca-cli/references/bots.md`).
- **Automações, agendamentos e gatilhos**: `src/main/automations/` (81), `src/main/webhooks/` (16), gatilhos GitHub/Google/eventos em `src/shared/automation-*-triggers.ts`.
- **Navegador embutido e Design Mode**: `src/main/browser/` (873); Design Mode em `docs/site/content/docs/browser/design-mode.mdx` (só doc quanto ao fluxo de copiar HTML/CSS/seletor).
- **Computer use**: `orca computer` lê árvores de acessibilidade, clica, digita, rola, tira screenshot; exige permissão de Acessibilidade (e Screen Recording no macOS) (só doc: `docs/site/content/docs/cli/computer-use.mdx`). Validações de ação em `src/main/computer/action-contracts/` (ex. `computer-blocked-key-combos.ts`) e política de equipe em `src/main/computer/computer-team-policy.ts`.
- **Emuladores móveis**: `src/main/emulator/` (66), skills `orca-emulator` e `orca-emulator-android` (`skills/`).
- **Ditado**: catálogo de modelos de fala com provider `local` (ex. `parakeet-tdt-0.6b-v3-int8`, GGUF) e alternativa de transcrição OpenAI/compatível (`src/main/speech/model-catalog.ts`, `src/main/speech/openai-transcription-client.ts`).
- **Git e forjas**: `src/main/{git,github,gitlab,bitbucket,gitea,azure-devops,source-control}/`; Linear e Jira (`src/main/linear`, `src/main/jira`, `src/cli/linear`, `src/cli/jira`).
- **Uso e contas de agentes**: `src/main/{claude-accounts,codex-accounts,usage,claude-usage,codex-usage,opencode-usage,muse-usage}/` e `src/main/rate-limits/` (limites de assinatura dos agentes, ex. `inactive-codex-accounts.ts`, `providers/antigravity/antigravity-usage-command.ts`).
- **Revisão de diff com notas por linha, quick open, previews, split panes**: só doc (`README.md`, `docs/site/content/docs/review/*.mdx`, `docs/site/content/docs/model/*.mdx`).

## 5. Modelo de extensão, integrações e APIs expostas

- **ACP (Agent Client Protocol)**: Orca atua como **cliente** ACP que lança agentes. Os tipos são gerados de "ACP schema-v1.21.0" por `config/scripts/acp/generate-protocol.mjs`, com sha256 dos insumos no cabeçalho (`src/main/acp/generated/acp-protocol.generated.ts`). Há dialetos para antigravity, auggie, cline, codebuddy, copilot, cursor, devin, droid, goose, grok, hermes, kimi, kiro, omp, opencode e qwen-code (`src/main/acp/acp-dialects/`), incluindo subagentes Grok/Droid e sessões-filhas OpenCode (`grok-subagents.ts`, `droid-subagents.ts`, `opencode-child-sessions.ts`). Servidores MCP são repassados ao agente ACP em `src/main/acp/launch/acp-mcp-server.ts`.
- **MCP**: Orca mantém uma lista de servidores MCP do host e a sincroniza nos arquivos de config de cada agente (`claude`, `codex`, `opencode`, `gemini`, `copilot`, `pi`, ...) (`src/main/mcp-servers/agent-configs/agent-mcp-config-locations.ts`), evitando colisão com nomes que o agente já usa (`src/main/mcp-servers/agent-own-mcp-server-names.ts`). `orca mcp connect <id> --agent <agent>` é a entrada gravada nos arquivos MCP de Grok/Cursor/Droid e faz ponte stdio para o servidor escolhido (`src/cli/mcp/mcp-connect.ts`). O `.mcp.json` da raiz só registra um servidor de desenvolvimento (`orca-component-fixtures`).
- **A2A**: nenhum arquivo nem dependência encontrada (`git ls-files | grep a2a` vazio; nenhum pacote A2A em `package.json`).
- **Plugins**: manifesto `orca-plugin.json` versão 2 com perfil `execution` obrigatório, em ordem crescente de autoridade: `data` (temas, sintaxes, traduções), `declarative` (comandos, atalhos, recipes), `sandboxed-ui` (painéis), `trusted-worker` (`main` Node em worker fora de processo, eventos e hooks). Chaves desconhecidas são recusadas; até 32 `capabilities` pedidas ao usuário; ids `orca-*` e donos reservados (`stablyai`, `anthropic`, `openai`, `github`...) só instalam do catálogo oficial. Pontos de contribuição incluem `panels`, `commands`, `events`, `hooks`, `vmRecipes`, `themes`, `syntaxes`, `customEditors` e `settings` (`skill-guides/orca-plugin-authoring/references/manifest.md`). Código: `src/main/plugins/` (workers 50, panels 36, catalog 34, installation 27, consent 4), `src/shared/plugins/approval/` (`plugin-consent-fingerprint.ts`, `plugin-update-access-growth.ts`), `src/shared/plugins/capabilities/plugin-capability-gate.ts`. Exemplos em `examples/plugins/` (components-gallery, hello-components, hello-orca, hello-tsx, hello-worker-panel, orca-gleam-syntax, test-fixtures).
- **Skills**: 11 skills em `skills/*/SKILL.md` (jira-tickets, linear-tickets, orca-cli, orca-computer-use, orca-emulator, orca-emulator-android, orca-jira, orca-linear, orca-per-workspace-env, orca-plugin-authoring, orchestration). O corpo fica em `skill-guides/`, os stubs em `skill-stubs/` e os digests em `resources/skills/released-digests.json`. Instalação e compartilhamento de skills: `src/main/skills/` (bundled-skill-install 28, discovery 25, cloud 9, sharing, runtime-upload). O compartilhamento via Orca Cloud (bundles imutáveis, upload GCS assinado, extração com journal, teste de recuperação com SIGKILL) está num checklist marcado "Status: implementation and validation in progress", com 518 itens `[x]` e 59 `[ ]` (só doc: `docs/agent-skill-sharing-implementation-checklist.md`).
- **Hooks** (quatro sentidos distintos):
  - **hooks de status de agente**: integrações por agente que fazem POST num servidor de hooks em loopback, com cabeçalho `X-Orca-Agent-Hook-Token` (`src/main/agent-hooks/README.md`, `src/main/agent-hooks/installation/scripts/hook-post-command.ts`). O canal alternativo é o OSC 7501 lido do PTY; os hooks têm precedência.
  - **hooks de plugin** (`contributes.hooks`).
  - **hooks de setup de workspace** via `orca.yaml` (`src/shared/workspace-setup/orca-yaml-hook-types`, `src/main/workspace-hooks/`).
  - **hooks do próprio agente**: a doc diz que Orca lê `.claude/`/`.codex/` do repo e que os hooks existentes rodam (só doc: `docs/site/content/docs/agents/hooks-memory.mdx`).
- **Agent plugins**: `config/agent-plugins/.claude-plugin/marketplace.json` e o plugin `orca-typescript` ("TypeScript 7 diagnostics and code navigation", `.lsp.json`), ferramenta interna de desenvolvimento.
- **Integrações**: GitHub, GitLab, Bitbucket, Gitea, Azure DevOps, Linear, Jira, Slack (`src/cli/slack`), Google (`src/main/google`), Composio (`src/main/composio`), SSH, WSL (pastas homônimas em `src/main/` e `src/cli/`). Contratos com o connector cloud em `src/shared/connector-*-contract.ts`.
- **APIs expostas**: o CLI `orca` (que os próprios agentes usam), o RPC de runtime para clientes pareados (`src/main/runtime/`) e o servidor de hooks em loopback. Não foi encontrado SDK público separado.

## 6. Estado, persistência e memória

- **Estado do app**: `src/main/persistence/` (497), com `profile-state` (99), `loading-store` (87), `restoring-sessions` (23), `terminal-topology` (25), `scheduling-automations` (17). SQLite via `node:sqlite` com row-cache e checkpoints WAL (`src/main/sqlite/`); endurecimento de arquivos de banco em `src/main/sqlite/harden-database-files.ts`.
- **Sessões**: `src/shared/agent-session/` (386), `src/shared/workspace-session/` (32), `src/main/native-chat/agent-session-journal/` (522); no mobile, `mobile/src/session/` (660) e `mobile/src/agent-history/` (34).
- **Histórico de agentes externos**: `src/main/ai-vault/` varre, parseia, lista e apaga sessões gravadas pelos próprios agentes (115 arquivos em scanners; remoção por agente); busca em `src/main/ai-vault-search/` (80).
- **Memória de bot**: `SOUL.md` e `MEMORY.md` em Markdown na pasta do bot (`src/main/bots/bot-home.ts`, `src/main/bots/bot-memory-record.ts`); utilitários de linhas, âncoras e cercas de memória em `src/shared/bot-memory-*.ts`. Não foi observada memória vetorial/por embedding para bots.
- **Perfis**: `src/main/orca-profiles/` (83).
- **Cloud**: PostgreSQL (prod) / SQLite (dev) para relay e push (`cloud/README.md`).

## 7. Segurança, isolamento e supply-chain (fatos observados)

### 7.1 Isolamento e sandbox
- Não há sandbox próprio de execução para os agentes. O isolamento principal é por worktree/workspace e por host (local, SSH, WSL, servidor pareado, VM por workspace). A doc de mobile diz: "Pairing is not an enterprise read-only or per-repository sandbox" (`docs/site/content/docs/mobile.mdx`).
- **VM por workspace**: `src/main/ephemeral-vm/` provisiona a partir de um `OrcaVmRecipe` executado por `ShellRecipeDriver` (`src/main/ephemeral-vm/runtime-service.ts`), com suspend/resume/cleanup e acesso por SSH (`runtime-ssh.ts`). As recipes vêm do `orca.yaml` ou de plugins (`contributes.vmRecipes`). Guias de provedor em `skill-guides/orca-per-workspace-env/references/` (docker-ssh, ssh-host, provider-vercel).
- Quando o agente tem sandbox próprio, Orca o configura: política de sandbox do Codex em `src/main/codex/structured/launch/codex-structured-sandbox-policy.ts` e `codex-structured-auto-sandbox.ts`.
- Windows: spawn isolado e fora do job (`native/windows-security/src/isolated-spawn.cc`).
- Plugins: perfis `data` < `declarative` < `sandboxed-ui` < `trusted-worker`; o `main` roda em worker fora de processo; consentimento com fingerprint e detecção de aumento de acesso no update (seção 5). `docs/reference/plugin-isolated-frames.md` existe `[NÃO-VERIFICADO: conteúdo]`.

### 7.2 Permissões e aprovação
- Modos de permissão do chat: `ask`, `accept-edits`, `auto`, `full-access` ("least to most access"), mais `own` (usar o do próprio agente) (`src/shared/agent-launch/permissions/agent-chat-permission-mode.ts`). Para TUI há argumentos "YOLO" (`YOLO_TUI_AGENT_ARGS`, importado de `tui-agent-permissions`).
- Aprovações pedidas por workers de orquestração são retidas e reportadas (`src/main/runtime/orchestration/workers/approvals/`).
- Computer use: combinações de tecla bloqueadas, validação de colagem e política de equipe (`src/main/computer/action-contracts/`, `src/main/computer/computer-team-policy.ts`). No macOS há checagem de app confiável e de caminho de socket (`native/computer-use-macos/Sources/OrcaComputerUseMacOSCore/TrustedOrcaApplication.swift`, `UnixSocketPathSafety.swift`).
- Permissões de SO: `src/main/macos-permissions/`, `src/main/startup/windows-install-permissions/`.

### 7.3 Segredos e credenciais
- Armazenamento seguro por plataforma: `src/shared/secure-storage/`, `src/main/macos-keychain/`, `src/main/linux-secret-service/`, `src/main/windows-dpapi/`. Em `src/main/credentials/` há, pelos nomes, `encrypted-api-key-file-store.ts` e `credential-file-protection.ts`; o **conteúdo não foi lido** (bloqueado pela denylist local).
- O servidor de hooks exige token no cabeçalho (seção 5).

### 7.4 Rede, relay e mobile
- Relay: telefone e desktop abrem WebSocket de saída para uma cell, e o relay pareia as duas sessões e "splices frames". A máquina de estados do splice tem o estado `E2EE_CONFIRMABLE` (`cloud/packages/relay-contract/src/splice-state-machine.ts`, `cloud/README.md`). O host se autentica no push com chave X25519 e desafio cifrado, obtendo sessão de 24 h (`cloud/README.md`). Há uma revisão de segurança datada em `cloud/docs/relay-security-2026-10-21.md` `[NÃO-VERIFICADO: conteúdo]`.
- Pairing: o código é tratado como segredo; na UI atual, ofertas expiram em 10 min (mobile) e 1 h (clientes runtime); a autorização persiste até ser revogada; o telefone pareado pode ler arquivos, mandar input de terminal e controlar agentes; os assets web entregues pelo desktop são conferidos por hash de manifesto, sem assinatura separada de publisher (só doc: `docs/site/content/docs/mobile.mdx`).
- Proxy/rede: `src/main/network/` (proxy, `electron-proxy-request-guard.ts`).

### 7.5 Telemetria
- PostHog (`posthog-node` em `package.json`). O consentimento fica em `src/main/telemetry/consent.ts`, que respeita `DO_NOT_TRACK` e `ORCA_TELEMETRY_DISABLED` e trata variáveis de CI. A doc diz que os eventos são anônimos (ID aleatório local) e nunca incluem prompts, saída, paths ou nomes de repo (só doc: `docs/site/content/docs/telemetry.mdx`).

### 7.6 Supply-chain
- `minimumReleaseAge: 4320` (3 dias) no pnpm, com exceções para betas do `@xterm` (`pnpm-workspace.yaml`).
- 50 patches de dependência: `config/patches` 38, `mobile/patches` 10, `cloud/patches` 1 e 1 em `mobile/rpc-foundation` (`git ls-files`).
- Script `check:dependencies` → `config/scripts/dependency-security/audit-tools/check-dependency-security.mjs`; workflow `dependency-security.yml`; `.github/dependabot.yml` (`package.json`, `.github/`).
- Artefatos do `orcad` com verificação de origem (`src/main/orcad/artifact-slots/orcad-artifact-source-verification.ts`); integridade de conteúdo de plugin (`src/main/plugins/artifacts/plugin-content-integrity.ts`).
- Assinatura no Windows via SignPath (`README.md`, `docs/readme/ci-runners.md`; workflow `windows-signing-rehearsal.yml`).
- Vulnerabilidades são reportadas por GitHub Security Advisories (`.github/SECURITY.md`).

## 8. Observabilidade, testes, CI e maturidade

- **CI**: 55 workflows e 30 composite actions em `.github/` (mais 12 arquivos em `scripts/`, `CODEOWNERS` e templates). Exemplos: `unit-tests.yml`, `e2e.yml`, `rust-native.yml`, `computer-e2e.yml`, `computer-macos-native.yml`, `windows-wsl-e2e.yml`, `performance-contracts.yml`, `cloud-verify.yml`, `release-cut.yml`, `release-mirror-r2.yml`, `homebrew-bump.yml`, `pullfrog.yml` (`.github/workflows/`). Runners GitHub-hosted + Blacksmith; o SignPath exige GitHub-hosted (`docs/readme/ci-runners.md`).
- **Gate local**: `pnpm check:changed` (format, lint, typecheck, testes que importam as mudanças), com proibição de `--no-verify` (`AGENTS.md`). O mesmo AGENTS.md diz "Tests are the exception. Prove a change by running it" e só pede teste commitado para lógica em que uma regressão silenciosa custa caro (`AGENTS.md`).
- **Testes**: 2.703 `*.test.ts(x)` co-localizados; `tests/` com `e2e` (137) e `tools` (160, dos quais 34 em `tools/benchmarks`) (`git ls-files`). Evals de bots: `eval:bot-automations` e `eval:bot-orchestration`, com configs vitest dedicadas (`package.json`, `src/cli/bot-orchestration-eval/`).
- **Fleet perf gate**: script local `pnpm perf:fleet-gate`, OLD vs NEW, com frota sintética (~1.900 workspaces, ~1.800 abas de chat) e cenários `idle`, `typing`, `streaming`, `switch`, `combined-load`, `burst`, `chat-memory`, `app-memory-soak` (`docs/readme/fleet-perf-gate.md`, `config/scripts/performance/fleet-gate/`). Nenhum workflow em `.github/` referencia o fleet gate (grep medido); a doc fala em "a nightly run passes `--force`" (só doc).
- **Observabilidade**: `src/main/observability/` (15), `telemetry/` (34), `crash-reporting/` (36), `hang-watchdog/` (36), `diagnostics/` (7).
- **Maturidade**: versão 1.4.x, 38,5 mil arquivos, README em 8 idiomas além do inglês (`docs/readme/`), apps nas lojas (só doc: `README.md`). 24 arquivos não-teste com TODO/FIXME/XXX (grep medido), contagem baixa para o tamanho do repo.

## 9. Limitações e lacunas observadas

- **Benchmarks de terminal renderizado aposentados**, sem substituto equivalente. A agenda noturna foi removida em 2026-10-28 depois de falhar desde 2026-10-18; a última execução hospedada falhou um cenário (mediana 104 ms contra orçamento de 75 ms), sem confirmação de regressão (`docs/readme/terminal-perf.md`).
- **Sintaxe de plugin**: arquivos acima de 500.000 caracteres ou 20.000 linhas ficam sem cor; limites por linha de 1.000 caracteres / 50 ms; não há seletor de linguagem por arquivo (`docs/reference/plugin-syntax.md`).
- **Computer use desigual entre plataformas**: nativo em Swift no macOS; PowerShell (`runtime.ps1`, 1 arquivo) no Windows; Python no Linux (`native/computer-use-*`).
- **Dependência de serviço hospedado**: o connector Slack/Linear/GitHub dos bots, o relay/push e o compartilhamento de skills dependem da Orca Cloud, e o connector não está no repo (`cloud/README.md`).
- **Compartilhamento de skills** ainda "in progress", com 59 itens abertos (`docs/agent-skill-sharing-implementation-checklist.md`).
- **Telefone pareado com acesso amplo** ao host (arquivos, terminal, agentes), e a UI web móvel é confiada ao desktop (`docs/site/content/docs/mobile.mdx`).
- **Inconsistência de versão** entre `package.json` (1.4.214) e campos de manifesto "since 1.4.253" (seção 1).
- **Restrição de runtime**: o rascunho cita restrição a APIs do Node 18 no launcher WSL/remoto (`docs/development.md`) `[NÃO-VERIFICADO]`.
- **Lacunas desta análise**: clone raso; `src/main/credentials/` não lido (denylist); `cloud/docs/relay-security-2026-10-21.md`, `docs/reference/plugin-isolated-frames.md` e a implementação de E2EE do relay não lidos; o fluxo de orquestração foi reconstruído pelo skill e pelos nomes dos handlers, sem rastreio de chamadas; a doc de segurança dos bots fica em `orca.dev`, fora do repo; threat-db não consultada; nada executado.

## 10. Lentes executadas e skips

| lente | status | justificativa |
|---|---|---|
| **REPO_ANALYSIS_PROTOCOL** (código-fonte + supply-chain) | **executada, parcial, por leitura direta do coordenador** | Não houve delegação a subagentes: o coordenador leu diretamente, só leitura (Read/Grep, `git ls-files`, `wc`, `sed`, `head`, `grep` via Bash), sem executar código do alvo. Uma leitura de `src/main/credentials/` foi negada pela denylist local e ficou de fora. Threat-db não consultada. **Este relatório não passou por auditoria isolada (juiz≠gerador)** e precisa de `agente-auditar` antes de alimentar decisões. |
| **REA** (binário/runtime) | SKIP | O alvo é código-fonte. Instaladores (`.dmg/.exe/.AppImage`) e apps móveis não foram baixados; os binários Rust/Swift/C existem só como fonte. |
| **mimic** (API dinâmica/tráfego) | SKIP | Exigiria instalar e rodar o Orca, o que é proibido. As superfícies (CLI, RPC de runtime, relay, servidor de hooks) foram descritas estaticamente. Gatilho para rodar depois: instalar num ambiente descartável e capturar o egress padrão (PostHog, relay, checagem de update). |

**Ponto de partida**: o rascunho GhostCLI `docs/reverse-engineering/rascunhos-ghost/orca.md` (gpt-6-astra, não conferido). Das cerca de 70 afirmações dele, **15 foram corrigidas ou removidas**; as demais foram confirmadas no código/árvore ou rebaixadas a "(só doc)". Exemplos:
1. `src/main/memory/` foi apresentado como persistência/memória, mas são métricas de RAM de processos (`collector.ts`, `host-memory.ts`). Também saiu "memória em workspaces (`src/shared/worktree/`)".
2. `src/main/ai-vault/` foi listado como armazenamento de segredos, mas é o scanner/parser/removedor do histórico de sessões dos agentes.
3. "ACP: protocolo exposto": Orca é **cliente** ACP, com dialetos por agente; não expõe servidor ACP.
4. `src/main/rate-limits/` estava em segurança de rede, mas trata limites de assinatura dos agentes. ".github: 106 actions" virou 30 actions + 55 workflows (106 é o total de arquivos de `.github/`). "26 regras ast-grep" virou 18 arquivos de regra.
5. "Fleet perf gate como gate de merge": é um script local, e nenhum workflow o referencia. `config/plugin-authoring` não existe (removido). "Hooks de agente" como mecanismo de extensão são na verdade integrações de status em loopback. `computer-use-windows/linux` não são nativos (PowerShell/Python). "Credenciais SSH criptografadas" era um PR de "encrypted physical-host credential" da Orca Cloud citado num checklist.

Também foram removidos: `grok-accounts/`, `cursor-accounts/` e `remote-policies/` apresentados como subsistemas (1 arquivo cada), "política de rede em `cloud/`" (sem suporte) e a "seção 10 multiagente" do rascunho, cujo conteúdo foi redistribuído pelas seções 4, 5 e 7.

## Funcionalidades marcantes

- **Cliente ACP multi-dialeto** cobrindo cerca de 16 agentes, com tipos gerados e hash dos insumos, incluindo subagentes e sessões-filhas (`src/main/acp/generated/acp-protocol.generated.ts`, `src/main/acp/acp-dialects/`).
- **Detecção do estado do agente por duas vias**: hooks POST em loopback com token, mais protocolo OSC 7501 no PTY, com regra de precedência (`src/main/agent-hooks/README.md`).
- **Orquestração de workers pelo CLI, usada pelos próprios agentes**, com runs/tasks, ask/reply, gates e retenção de aprovações (`skill-guides/orchestration.md`, `src/cli/orchestration/`, `src/main/runtime/orchestration/workers/approvals/`).
- **Sincronização dos servidores MCP do host nos configs de cada agente**, mais a ponte stdio `orca mcp connect` (`src/main/mcp-servers/agent-configs/`, `src/cli/mcp/mcp-connect.ts`).
- **Plugins com perfis de execução escalonados** (`data` → `trusted-worker`), consentimento com fingerprint e alerta de aumento de acesso no update (`skill-guides/orca-plugin-authoring/references/manifest.md`, `src/shared/plugins/approval/`).
- **Relay móvel com director/cells, fence broker IAM-only e estado E2EE** no splice (`cloud/README.md`, `cloud/packages/relay-contract/src/splice-state-machine.ts`).
- **Bots com alma e memória em Markdown**, editáveis no desktop e no celular, e importador de bots de outros apps (`src/main/bots/bot-home.ts`, `mobile/src/bots/soul-memory/`, `skill-guides/orca-cli/references/bot-import.md`).
- **Fleet perf gate** OLD vs NEW numa frota sintética de cerca de 1.900 workspaces, com soak de memória (`docs/readme/fleet-perf-gate.md`, `config/scripts/performance/fleet-gate/`).
