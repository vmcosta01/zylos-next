<!-- rascunho GhostCLI; modelo: gpt-6-astra; gerado em 2026-12-01T21:03:45; NAO conferido no codigo -->
## 1. Identificação
- **Nome:** Orca (`package.json`)
- **Versão:** 1.4.214 (`package.json`)
- **Licença:** MIT — copyright 2026 Lovecast Inc. (`LICENSE`)
- **Linguagens principais (por contagem de arquivos):** TypeScript/TSX (35.655 arquivos), Rust (27), Swift (77), Kotlin (32), Python (18), Bash (20), PowerShell (13) (seção de extensões)
- **Tamanho:** 38.553 arquivos versionados (cabeçalho do resumo)
- **Organização:** stablyai (`README.md`)

## 2. Propósito e público
- **Propósito:** "Next-gen IDE for parallel agentic development" (`package.json`); "Orquestrador de IA para builders 100x" / "AI orchestrator for 100x builders"; "Bots inside your agent IDE" (`README.md`, traduções em `docs/readme/README.pt.md`).
- **Público:** Desenvolvedores de software que trabalham com agentes de IA de linha de comando e querem orquestrar múltiplos worktrees/agentes paralelos com revisão humana em um IDE (`README.md`).

## 3. Arquitetura e stack
- **Monorepo pnpm** (`pnpm-workspace.yaml`, `pnpm-lock.yaml`) com Node 24 (`cloud/package.json`).
- **Aplicação desktop Electron:** `electron.vite.config.ts`, `vite.web.config.ts`, `src/main/` (processo principal), `src/preload/`, `src/renderer/` (12.636 arquivos).
- **Sidecars/crates Rust nativos:**
  - `native/orca-sidecar` — watcher de arquivos com `notify`/`inotify`
  - `native/orca-terminal-host` — PTY usando `alacritty_terminal` + `portable-pty`
  - `native/windows-agent-hook` e `native/windows-cli-launcher` — binários PE lançadores
  - `native/computer-use-{macos,windows,linux}`
  - `native/wayland-clipboard`, `native/windows-{notifications,registry,security}` (node-addon-API)
- **Pacote mobile:** Expo/React Native (`mobile/package.json` — `expo ~58.0.22`, `react 19.3.0`, `@xterm/xterm`, `expo-router`).
- **Cloud:** `cloud/apps/` com `connector-wake`, `push`, `relay`, `relay-edge`, `relay-fence-broker`, `relay-ingress`; `cloud/packages/` com contratos e esquemas Postgres (`cloud/package.json`).
- **Docs:** app Next.js 16 + fumadocs (`docs/site/package.json`).
- **Interfaces:** desktop (macOS/Windows/Linux — `.dmg`, `.exe`, `.AppImage`), CLI (`bin.orca` em `package.json`), mobile (iOS App Store, Google Play, APK), terminal (Chat UI ↔ CLI sem perda de contexto), Web (`src/renderer`, `docs/site`).

## 4. Funcionalidades principais
- **Orca Bots:** gatilhos vindos de Slack/Linear/GitHub que rodam o Claude Code/Codex próprio do usuário e abrem PR (`README.md`).
- **Chat ou Terminal:** mesma conversa transita entre Chat UI e CLI (`README.md`).
- **Orquestração de agentes:** agente coordenador divide tarefas em workers em workspaces isolados (`README.md`, `src/cli/orchestration/`).
- **Parallel Worktrees:** múltiplos worktrees git isolados rodando em paralelo (`README.md`).
- **Remote Anywhere:** pairing com servidor remoto Orca, SSH hosts, VMs por worktree; agentes continuam com o laptop dormindo (`README.md`).
- **Git / GitHub / Linear nativo:** PRs, issues, boards navegáveis dentro do app; envio de reviews falhos de volta ao agente (`README.md`).
- **Design Mode:** clica elemento no Chromium, copia HTML/CSS/seletor para o prompt do agente (`README.md`).
- **Review de AI Output:** diffs anotáveis linha-a-linha com feedback focado (`README.md`).
- **Automations / Schedules / Triggers:** prompts agendados, webhooks, bump de dependências noturno (`README.md`).
- **Computer Use:** agentes dirigem apps desktop e browsers externos quando não há API/CLI (`README.md`).
- **Dictation:** voz para o prompt do agente (`README.md`).
- **Mobile Emulator:** iOS Simulator / Android ao lado do agente (`README.md`).
- **Drag-files, Quick Open, Rich Previews (imagens/PDFs/Markdown), Split Panes, Themes/Plugins, Uso e contas multi-agentes** (`README.md`).

## 5. Modelo de extensão, integrações e APIs expostas
- **MCP:** suporte a servidores MCP (`src/main/mcp-servers/`, `mobile/src/mcp-servers/`, `src/shared/mcp/`).
- **ACP:** `src/main/acp/` (275 arquivos) — protocolo exposto.
- **A2A:** `[NÃO CONSTA NO RESUMO]`
- **Plugins:** `examples/plugins/` (components-gallery, hello-components, hello-orca, hello-tsx, hello-worker-panel, orca-gleam-syntax, test-fixtures); `config/plugin-authoring`, `skill-guides/orca-plugin-authoring/`; sistema de temas (app, terminal, ícones) e syntax highlighting via `contributes` em `orca-plugin.json` (`docs/reference/plugin-themes.md`, `docs/reference/plugin-syntax.md`).
- **Skills:** `skills/` (orca-cli, orca-computer-use, orca-emulator, orca-emulator-android, orca-jira, orca-linear, orca-per-workspace-env, orchestration…), `skill-guides/`, `skill-stubs/`, `resources/skills/` e `docs/agent-skill-sharing-implementation-checklist.md` (compartilhamento via Orca Cloud com GCS assinado, cancelamento, recuperação de processo).
- **Hooks de agente:** `src/main/agent-hooks/` (208 arquivos) e `native/windows-agent-hook/`.
- **Agent plugins:** `config/agent-plugins/.claude-plugin` e `orca-typescript`.

- **Integrações:** GitHub, GitLab, Bitbucket, Gitea, Azure DevOps (`src/main/`), Linear, Jira (`src/cli/jira`, `src/main/jira`), Slack (`src/cli/slack`), Google, SSH (`src/main/ssh/`), WSL (`src/main/wsl/`).
- **SDKs:** `[NÃO CONSTA NO RESUMO]`

## 6. Estado, persistência e memória
- **Persistência local:** `src/main/persistence/` (497 arquivos), `src/main/sqlite/`, `src/main/ai-vault/` + `ai-vault-search/`, `src/main/memory/`.
- **Sessões:** `mobile/src/session/` (660 arquivos), `src/shared/agent-session/` (386 arquivos), `src/shared/workspace-session/`, histórico de agente em `mobile/src/agent-history/`.
- **Memória de bots:** arquivos Markdown editáveis — `SOUL.md` e `MEMORY.md` (`README.md`); memória em workspaces (`src/shared/worktree/`).
- **Contas e uso:** `src/main/claude-accounts/`, `codex-accounts/`, `grok-accounts/`, `cursor-accounts/`, `managed-data-accounts/`, `src/main/usage/` e `*-usage/`; troca de contas sem logout (`README.md`).
- **Perfis:** `src/main/orca-profiles/` (83 arquivos) e perfis dev (`docs/development.md`: `orca-dev`, por-worktree, seed).
- **Cloud storage:** pacotes `cloud/packages/cloud-database`, `postgres-schema`, contratos de relay/push/connector.

## 7. Segurança, isolamento e permissões
- **Sandbox / isolamento:** worktrees git isolados, `native/computer-use-*`, `src/main/ephemeral-vm/`, `cloud/apps/relay-fence-broker/`, `cloud/apps/relay-edge/`, `cloud/apps/relay-ingress/`.
- **Segredos:** `src/shared/secure-storage/`, `src/main/macos-keychain/`, `src/main/linux-secret-service/`, `src/main/windows-dpapi/`, `src/main/ai-vault/`, `src/main/credentials/`; credenciais SSH criptografadas (`docs/agent-skill-sharing-implementation-checklist.md` menciona "encrypted physical-host credential").
- **Code signing Windows:** SignPath.io + SignPath Foundation (`README.md`, `docs/readme/ci-runners.md`).
- **Aprovação / permissões de comandos:** `[NÃO CONSTA NO RESUMO]` detalhes granulares de aprovação humana.
- **Rede:** `src/main/network/`, `src/main/rate-limits/` (114 arquivos), relay/push/connector apps; política de rede em `cloud/`.
- **Segurança de dependências:** `config/scripts/dependency-security/`, `audit:react-doctor`, `knip`, `ast-grep` (26 regras), `oxlint-plugins` (`package.json`).
- **Permissões de SO:** `src/main/macos-permissions/`, `src/main/macos-update-requirement/`, `native/windows-security/` (DACLs e herança de handles).
- **Privacidade/telemetria:** `docs/telemetry` citado; opt-out mencionado (`README.md`); pasta `docs/agents-md-refs/protected-telemetry-milestones/`.

## 8. Observabilidade, testes, CI e maturidade
- **CI/CD:** 106 actions + 55 workflows GitHub Actions (`.github/`), runners GitHub-hosted + Blacksmith para pacotes macOS, produção Windows via SignPath (`docs/readme/ci-runners.md`); `pnpm check:changed` como gate, "fleet perf gate" com cenários `idle`, `typing`, `streaming`, `switch`, `combined-load`, `burst`, `chat-memory`, `app-memory-soak` (`docs/readme/fleet-perf-gate.md`).
- **Testes:** `tests/` (304 arquivos) incluindo `tests/e2e/` (137), `golden-journeys`, cross-version wire, `tests/tools/benchmarks/`, `daemon-relocation-spike`; sharding unitário em `ubuntu-24.04-arm`.
- **Observabilidade:** `src/main/observability/`, `src/main/telemetry/`, `src/main/crash-reporting/` (36), `src/main/hang-watchdog/`, `src/main/diagnostics/`.
- **Maturidade:** versão 1.4.214, 38.553 arquivos versionados, ~500 contribuidores no gráfico (`README.md`), releases diários com changelog em `github.com/stablyai/orca/releases`.

## 9. Limitações e lacunas observadas
- **Benchmarks de terminal renderizado foram aposentados** por falhas recorrentes; relatório histórico não mede mais desempenho atual (`docs/readme/terminal-perf.md`).
- **Fleet perf gate:** cenário "keeps active interactions responsive at 50 ACK-backpressured OpenCode PTYs" falhou no runner hospedado (mediana 104 ms vs budget 75 ms) — possível limite do runner de 4 vCPU, não regressão confirmada (`docs/readme/terminal-perf.md`).
- **Arquivos grandes no syntax highlighting de plugin:** > 500.000 caracteres ou > 20.000 linhas ficam sem coloração; linhas > 1.000 chars / 50 ms fazem o restante do arquivo ficar em texto puro (`docs/reference/plugin-syntax.md`).
- **Sem seletor de linguagem por arquivo** para sintaxes contribuídas por plugin — desativar o plugin é o workaround (`docs/reference/plugin-syntax.md`).
- **Provisionamento de setup em native-chat:** política de criação em background aceita limitações P2 conhecidas (layouts antigos de hosts antigos podem retornar splits; propriedade de terminal e retry generalizados fora do escopo atual — `docs/native-chat-setup-provisioning-design.md`, `docs/automated-setup-tab-design.md`).
- **Plataformas:** macOS, Windows, Linux desktop; iOS/Android mobile. `[NÃO CONSTA NO RESUMO]` suporte a outras plataformas (ex.: BSD).
- **WSL/remote:** manutenção de APIs Node 18 no launcher e descoberta de host; código Node 24 não pode ser importado nesses caminhos (`docs/development.md`).

## 10. Multiagente, celular/remoto e outras superfícies
- **Multiagente / subagentes:** coordenador que distribui trabalho a worker agents em workspaces próprios; `src/cli/orchestration/` (55), `src/cli/bot-orchestration-eval/`, `docs/cli/orchestration` (`README.md`, árvore).
- **Celular:** app Expo/React Native (`mobile/`), distribuído em App Store, Google Play e APK; notificações, pairing com desktop, controle de workspaces (`README.md`, `mobile/package.json`).
- **Acesso remoto:** pairing com Remote Orca Server, hosts SSH, worktrees com VMs próprias, "agents keep running when laptop sleeps" (`README.md`); `src/main/ssh/` (202), `src/main/wsl/` (187), `cloud/apps/relay*`, `connector-cloud/`, `src/main/remote-policies/`.
- **Outras superfícies:** navegador embutido (Chromium) com Design Mode (`README.md`), terminal com render WebGL e scrollback persistente (`README.md`), dictation, emuladores móveis (`README.md`), IDE plugins (temas/sintaxe via `orca-plugin.json`).

### Funcionalidades marcantes
- Orquestração de agentes coordenador → workers em **parallel worktrees** git isolados, cada um com terminal/browser/diff próprios (`README.md`).
- **Bots dentro do IDE** que podem ser acionados por Slack/Linear/GitHub e usam o CLI agent próprio do usuário (Claude Code/Codex), com PR testado pronto ao voltar (`README.md`).
- **Transição transparente entre Chat UI e CLI** sem perda de contexto da conversa (`README.md`).
- **Design Mode**: captura de HTML/CSS/seletor de qualquer elemento do Chromium direto no prompt do agente (`README.md`).
- **Mobile companion** para notificar, responder e continuar trabalho longe do desktop, com emparelhamento nativo (`README.md`).
- **Memória de bots em Markdown legível** (`SOUL.md`, `MEMORY.md`) — auditável e editável pelo humano (`README.md`).
- **Compartilhamento de skills** via Orca Cloud com GCS assinado, cancelamento, extração com journal, recuperação após SIGKILL e descoberta de kill-switch (`docs/agent-skill-sharing-implementation-checklist.md`).
- **Fleet perf gate** sintético (~1.900 workspaces, ~1.800 abas de chat) com cenários de burst e soak de memória como gate de merge (`docs/readme/fleet-perf-gate.md`).
- **Sidecars Rust** (terminal host, sidecar, agent hooks, launcher) minimizados com `opt-level="z"`, LTO, `panic="abort"`, `strip=true` (`native/*/Cargo.toml`).