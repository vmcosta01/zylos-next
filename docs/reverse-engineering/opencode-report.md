# opencode: relatório factual de engenharia reversa (lente de repositório)

> Alvo: `github.com/sst/opencode` (o remote redireciona para `anomalyco/opencode`, nome usado em `README.md` e `SECURITY.md`) @ `ae5cdf10fdaef94859250bd4c21d635e9cac931c` (commit de 2026-12-01 17:55 -0600).
> Clone lido: `C:/Users/<usuario>/espectro-repos/opencode` (git `--depth 1`, somente leitura; nenhum código do alvo foi executado).
> Os caminhos abaixo são relativos à raiz do clone. "(só doc)" quer dizer que a afirmação vem de README/AGENTS/comentário e não foi conferida no código que a implementa. `[NÃO-VERIFICADO]` quer dizer que não foi conferida.
> Escopo: só descrição. Não há comparação com nenhum outro sistema.

## 1. Identificação

| item | valor | fonte |
|---|---|---|
| Nome / versão | `opencode` 2.4.3 (raiz, privado); os pacotes `@opencode/*` também estão em 2.4.3 | `package.json`, `packages/*/package.json` |
| Descrição declarada | "The open source AI coding agent." / "AI-powered development tool" | `README.md`, `package.json` |
| Licença | MIT, "Copyright (c) 2025 opencode". O workspace Rust e o daemon de PTY também declaram MIT | `LICENSE`, `packages/cli-rs/Cargo.toml`, `packages/process-daemon/Cargo.toml` |
| Organização | `anomalyco` (links de release, segurança, issues); a extensão VS Code é publicada como `sst-dev` | `README.md`, `SECURITY.md`, `sdks/vscode/package.json` |
| Linguagens | TypeScript/TSX (6935 `.ts`, 1177 `.tsx`), Rust (739 `.rs`), MDX/Markdown (1908 `.mdx`, 433 `.md`) | `git ls-files` (medido) |
| Tamanho | 15748 arquivos versionados. Por diretório: `services` 3707, `packages/cli-rs` 2195, `packages/ui` 1808, `packages/app` 1411, `packages/gui-plugins` 1299, `packages/core` 1141, `packages/ai` 829, `packages/tui` 585, `packages/desktop` 442 | `git ls-files` (medido) |
| Gerenciador / runtime | Bun 1.4.4 (`packageManager`), monorepo com workspaces `packages/*`, `packages/plugins/*`, `services/*`, `packages/data/*`; Turbo para typecheck | `package.json`, `turbo.json` |
| Histórico | clone raso (1 commit); branch padrão declarada é `dev`; sem Changesets | `AGENTS.md` (só doc) |

## 2. Propósito e público

- Agente de programação com IA que roda localmente, com ferramentas de shell, operações de arquivo e acesso à web (`SECURITY.md`, "Threat Model").
- Público: desenvolvedores, via terminal (TUI/CLI), app desktop, interface web e editor (ACP, extensão VS Code) — ver seção 3.1.
- O README existe em 22 idiomas (`README.*.md`).

## 3. Arquitetura e stack

### 3.1 Superfícies (interfaces)
- **CLI**: entrypoint `packages/cli/src/index.ts`; árvore de comandos em `packages/cli/src/commands/commands.ts` (`Spec.make`): `upgrade`, `uninstall`, `acp`, `api`, `debug`, `auth`, `login`, `mcp`, `plugin`, `models`, `stats`, `mini`, `run`, `session`, `service`, `reload`, `machine`, `pair`, `serve`.
- **TUI (TypeScript)**: `packages/tui`, sobre `@opentui/solid` + `solid-js` (`packages/tui/package.json`).
- **Cliente nativo em Rust (não lançado)**: `packages/cli-rs`, binário `opencode-native`, "built on OpenTUI's Rust crates", cliente HTTP do servidor TypeScript, "does not ship yet" (`packages/cli-rs/README.md`; crate `opentui =0.9.12` em `packages/cli-rs/Cargo.toml`). 17 crates em `packages/cli-rs/crates/` (acp, api, tui, plugin, plugin-abi, store, service, etc.).
- **Web**: `packages/app` (SolidJS + Vite 8.2.4, `packages/app/package.json`), servida por `opencode serve` ("Start the v2 API and web server", `commands.ts`).
- **Desktop**: Electron 44.9.1 + electron-builder (`packages/desktop/package.json`); downloads para macOS, Windows e Linux (`README.md`, seção "Desktop App (BETA)").
- **IDE**: extensão VS Code que abre/foca um terminal chamado `opencode` (`sdks/vscode/src/extension.ts`); ACP em `packages/cli/src/acp/` (ver 5).

### 3.2 Pacotes do núcleo
Camadas declaradas (`CONTRIBUTING.md`, conferidas pela existência dos pacotes): `schema` (contratos de wire/storage) → `core` (domínio e persistência) e `protocol` (API pública) → `server` (HTTP e composição); `client` (clientes TS gerados); `sdk` compõe client, core e server (`AGENTS.md`, só doc).
- `packages/core/src/`: agentes (`agent.ts`, `plugin/agent.ts`), permissões (`permission.ts`, `permission/policy.ts`), sessões (`session/`), ferramentas (`tool/plugin/*.ts`), MCP (`mcp/`), skills (`skill/`), máquinas remotas (`machine/`), workspaces (`workspace/`), automações (`automation.ts`), PTY (`pty.ts`, `persistent-pty.ts`), banco (`database/`).
- `packages/ai`: camada de provedores LLM, 78 entradas em `packages/ai/src/providers/` (anthropic, openai, google-vertex, amazon-bedrock, azure, groq, mistral, deepseek, cohere, cloudflare-workers-ai, além de provedores de voz como elevenlabs, deepgram, assemblyai, cartesia). Geração de imagem/vídeo existe como ferramenta (`tool/plugin/image-generate.ts`, `video-generate.ts`). Embeddings: `[NÃO-VERIFICADO]`.
- `packages/core/src/plugin/provider/`: plugins de provedor adicionais (github-copilot, openrouter, ollama, lmstudio, vllm, xai, databricks, snowflake-cortex, sap-ai-core, chatgpt, `claude-agent`, etc.).
- `packages/server/src/workerd.ts`: perfil que roda core+server dentro de um Cloudflare Durable Object, com SQLite do Durable Object e hibernação por `alarm()` (comentário do arquivo).
- `packages/process-daemon`: `opencode-pty` 0.6.0, "Persistent PTY service" em Rust com `portable-pty` e `libghostty-vt`, socket local autenticado (Unix socket / named pipe) (`Cargo.toml`, `README.md`; o README o chama de "Experimental").

### 3.3 Stack
Bun; Effect 4 em todo o núcleo (`@effect/*` no catálogo de `package.json`; regra de lint `lint:effect-patterns`); SQLite via Drizzle (`packages/core/package.json`, `packages/core/src/database/`); SolidJS; Rust 2024 + Tokio (`packages/cli-rs/Cargo.toml`); Cloudflare Workers/D1 em `services/` (`services/update/src/index.ts` usa `D1Database`); OpenTelemetry (`packages/util/src/observability.ts`).

## 4. Funcionalidades principais

- **Agentes embutidos** (código, `packages/core/src/plugin/agent.ts` e `plugin/plan.ts`):
  - `build` ("Build"): primário, padrão (`Agent.defaultID = "build"` em `core/src/agent.ts`).
  - `plan` ("Plan"): primário; nega `edit` em `*`, permite `edit` só em `~/.opencode/plan/*`; um hook `execute.after` reescreve o erro de `edit`/`write`/`patch` bloqueado. "Pede permissão antes de bash" é (só doc: `README.md`) — o plugin não adiciona regra de shell; a regra sem correspondência vira `ask` (`permission/policy.ts:88`).
  - `general`: subagente, nega `question` e `subagent`.
  - `explore`: subagente só-leitura por prompt; permissões `deny *` com `allow` para shell, grep, glob, read, webfetch, websearch, `ask` para `*.env`.
  - Ocultos: `compaction`, `title`, `summary` (os dois últimos com `deny *`).
- **Ferramentas** (`packages/core/src/tool/plugin/`): read, write, edit, patch, glob, grep, shell, cd, webfetch, websearch, todo, question, skill, subagent, session-search, session-interrupt, artifact, automation, machine, mcp-resource, image-generate, video-generate, file-diff.
- **Code Mode**: interpretador puro de uma linguagem tipo JavaScript (`psychoscript` 0.6.0) que só alcança o mundo por ferramentas do host, com limite de tempo, de chamadas e de saída (`packages/codemode/README.md`, `packages/codemode/package.json`). Defaults para servidores MCP conhecidos em `core/src/plugin/mcp-codemode-defaults.ts`.
- **Modo objetivo (`/goal`)**: plugin que mantém um objetivo por sessão, com até 50 rodadas, 3 travamentos e pausa após 30 min aguardando; um "juiz" decide `done/continue/blocked/paused/wait` usando só evidência da conversa ("The assistant claiming the goal is met is not evidence") (`core/src/plugin/goal.ts`, `core/src/plugin/goal/judge.txt`).
- **Compactação de contexto** (`core/src/session/compaction.ts`, `compaction-subagents.ts`, `compaction-background.ts`).
- **Automações agendadas** com `Cron` do Effect (`core/src/automation.ts`) e regras `Unattended` de permissão para trabalho sem ninguém presente (`core/src/permission.ts`).
- **Provedor `claude-agent`**: usa `@anthropic-ai/claude-agent-sdk` e procura o binário `claude` (`OPENCODE_CLAUDE_PATH` ou PATH) (`core/src/plugin/provider/claude-agent/claude/io.ts`).
- **Renderização**: LaTeX (`packages/latex`) e Mermaid (`packages/merman`) (existência dos pacotes; interno `[NÃO-VERIFICADO]`).
- **Plugins GUI embutidos** (`packages/gui-plugins/src/`): browser, btw, context, debug, details, file, goal, microsoft-office, pairing, review, ssh, terminal, updater, wsl.

## 5. Modelo de extensão, integrações e APIs expostas

- **Plugins**: API Effect (`@opencode/plugin/effect`) e Promise (`@opencode/plugin`). Dois mecanismos: `transform` sobre domínios (agent, command, integration, mcp, model, provider, reference, skill, tool, vcs, websearch) e `hook` em pontos de extensão (ex.: `ctx.aisdk.hook("sdk")`, `ctx.session.hook("context" | "retry" | "experimental.idle")`, `ctx.tool.hook("execute.after")`) (`packages/plugin/src/README.md`; uso real em `core/src/plugin/plan.ts`). CLI: `opencode plugin list|add|check|update|remove` (`commands.ts`). As funções internas (agentes, plan, goal, home-memory) são elas mesmas plugins (`core/src/plugin/*.ts`).
- **Plugins do cliente Rust**: plugins TS de TUI num processo Bun próprio e "script plugins" (`plugin.toml` + `init.ts`) em JavaScript confinado via psychoscript (`packages/cli-rs/README.md`, só doc; dependência `psychoscript` em `Cargo.toml`).
- **Skills**: arquivos `SKILL.md`; config `skills.paths` e `skills.urls` (`core/src/config/normalize.ts:254-265`); download/cache de skills remotas em `core/src/skill/discovery.ts`. O próprio repo traz 8 skills em `.opencode/skills/*/SKILL.md`. O plugin Figma registra o MCP `https://mcp.figma.com/mcp` e um conjunto de skills (`packages/plugins/figma/index.ts`).
- **Descoberta de configuração**: diretórios `.claude`, `.agents`, `.opencode` (projeto) e `~/.claude` (global) (`core/src/config/discovery.ts:81,93`).
- **MCP (cliente)**: `@modelcontextprotocol/client` 2.4.0; stdio, socket, OAuth, pool (`core/src/mcp/`); CLI `opencode mcp list|add|auth|logout`. `@modelcontextprotocol/server` aparece só no provedor `claude-agent` (`core/src/plugin/provider/claude-agent/tools/server.ts`), para expor ferramentas ao processo Claude.
- **ACP (Agent Client Protocol)**: `@agentclientprotocol/sdk` 1.6.0 (`packages/cli/package.json`), implementação em `packages/cli/src/acp/` (agent, permission, elicitation, replay…), comando `opencode acp`; crate `opencode-acp` no cliente Rust.
- **A2A**: não encontrado. `grep -i 'a2a|agent2agent'` em `packages/**/*.ts` só retorna falsos-positivos (`packages/data/app/src/share/card.ts`, `packages/ui/.../procedural-*.ts`).
- **API HTTP**: `HttpApi` em `packages/protocol`/`packages/server`; clientes gerados em `packages/client` (`bun run generate`, `AGENTS.md`); SDK `@opencode/sdk` aceita `workspaceProviders` e plugins (`packages/sdk/src/internal/host.ts`).

## 6. Estado, persistência e memória

- **Banco**: SQLite (`opencode.db`, ou `opencode-<canal>.db`, sobrescrevível por `OPENCODE_DB`) (`packages/cli/src/database-path.ts`); Drizzle com 67 entradas em `core/src/database/migration/`; drivers bun/node/workerd (`core/src/database/sqlite.*.ts`); migração de v1 (`v1-migration.bun.ts`).
- **Tabelas** (conferidas): `SessionTable`, `SessionMessageTable`, `SessionPartTable`, `SessionInboxTable`, `InstructionEntry/Blob/State`, `Blob`, `BlobRef` (`core/src/session/sql.ts`); `PermissionTable` (aprovações salvas, `core/src/permission/sql.ts`); `MachineTable` (`core/src/machine/sql.ts`); `ProjectTable`, `ProjectDirectoryTable` (`core/src/project/sql.ts`); `account`, `kv`, `workspace`, `event_sequence`.
- **Busca em sessões passadas**: índice FTS5 (`CREATE VIRTUAL TABLE ... USING fts5`) em `core/src/session/search-index.ts:321-322`, exposto pela ferramenta `session-search`.
- **Memória de longo prazo ("home memory")**: plugin atrás da flag `home_memory` (`core/src/plugin/home-memory.ts:66`). Dá ao agente um workspace pessoal com `memory/` (incl. `memory/projects/<nome>/`), `docs/`, `scripts/` e skills próprias; nada é carregado automaticamente. Uma manutenção diária (intervalo `DAY`, linha 113) envia ao agente as conversas desde a última execução (limites 4.000/40.000/200.000 caracteres) para extrair, atualizar, reorganizar e transformar fluxos recorrentes em skills.
- **Estado de plugin**: armazenamento por plugin (`ctx.storage`, usado em `goal.ts`); KV (`core/src/kv.ts`).
- **Serviços na nuvem**: Cloudflare D1 em `services/update`; o site de dados usa R2 SQL → PlanetScale (`packages/data/README.md`, só doc).

## 7. Segurança, isolamento e permissões

- **Sem sandbox do agente (declarado)**: "OpenCode does **not** sandbox the agent. The permission system exists as a UX feature"; isolamento real = Docker ou VM (`SECURITY.md`).
- **Permissões**: regras `{action, resource, effect}` com `allow | ask | deny`; sem regra correspondente → `ask` (`core/src/permission/policy.ts:88`); agente sem permissões → `deny *` (`core/src/permission.ts`); aprovações persistidas em `PermissionTable`; regras `Unattended` negam o que não estiver liberado quando ninguém pode responder (`permission.ts`).
- **Scanner de shell**: parser portável de comandos que gera prefixos de permissão ("`docker ps -a` approves `docker ps`") e diretórios tocados, inclusive flags de PowerShell (`core/src/shell/parse.ts`); comando não analisável (ex.: `eval`) com regra de deny configurada falha com `UnverifiableError` (`core/src/shell/permissions.ts`).
- **Ambientes "workspace sandbox"**: o núcleo tem o conceito de ambiente remoto/sandbox fornecido por driver (`core/src/workspace/driver.ts`, `core/src/environment/index.ts:132`), registrado via SDK (`workspaceProviders`). Nenhum driver concreto foi encontrado em `packages/core` ou `packages/sdk` (busca por `WorkspaceDriver`).
- **Code Mode**: confinamento por construção (só as features implementadas do interpretador; sem rede/FS/processo) (`packages/codemode/README.md`, só doc).
- **Servidor**: autenticação HTTP Basic com senha de `OPENCODE_PASSWORD` ou `OPENCODE_SERVER_PASSWORD` (`packages/cli/src/env.ts:10-11`), também aceita `auth_token` na query (`packages/server/src/middleware/authorization.ts`); sem senha roda sem autenticação, com aviso (`SECURITY.md`, só doc). Pareamento por código de uso único de 16 bytes, TTL de 5 min (`packages/server/src/pairing.ts`).
- **Segredos**: o log de argumentos da CLI troca por `<redacted>` os valores de `service set` (`packages/cli/src/index.ts:44-49`); o processo do servidor apaga as variáveis de senha do próprio ambiente (`packages/cli/src/server-process.ts:88-89`); `.gitleaksignore` na raiz.
- **Fora do escopo declarado**: acesso ao servidor quando ligado, escapes de "sandbox", dados no provedor LLM, comportamento de servidores MCP, arquivos de config maliciosos; relatórios de segurança gerados por IA levam a banimento (`SECURITY.md`).
- **Supply-chain**: versões fixadas em catálogo (`package.json`); `cargo deny` para licenças/bans/sources/advisories e `deps-allow.txt` no cliente Rust (`packages/cli-rs/package.json`, `packages/cli-rs/deny.toml`); `unsafe_code = "deny"` no workspace Rust (`packages/cli-rs/Cargo.toml`); `postinstall` roda `fix-node-pty` (`package.json`); dependência git fixada por `rev` (`psychoscript` em `Cargo.toml`).

## 8. Observabilidade, testes, CI e maturidade

- **Observabilidade**: exportador OTLP (`OTEL_EXPORTER_OTLP_ENDPOINT`/`_HEADERS`) e loggers (`packages/util/src/observability.ts`); pacotes `@opentelemetry/*` em `packages/util/package.json`; `cpu-profile.ts` e `heap.ts` na CLI.
- **Testes**: 1911 arquivos `*.test.ts(x)` e 133 `*.spec.ts` (medido). E2E Playwright em `packages/app/e2e/` (inclui regressões mobile). Suítes de paridade do cliente Rust contra o TS (`parity:acp|cli|pty|sim|machines`, `packages/cli-rs/package.json`; tabela em `packages/cli-rs/docs/testing.md`). Gravação e replay de HTTP/WebSocket em cassetes JSON (`packages/http-recorder/src/index.ts`, `README.md`). Pacote `packages/simulation` `[NÃO-VERIFICADO]` quanto ao conteúdo. A raiz proíbe rodar testes ("do not run tests from root", `package.json`).
- **CI**: 24 workflows em `.github/workflows/` (check, check-test, check-cli-rs, check-process-daemon, check-nix, check-docs, release, release-cli-rs, nightly-beta, deploy*, triage-*), incluindo `triage-slop.yml`, que fecha PRs marcados `slop`. Scripts de release publicam em npm, Homebrew, AUR, winget, Docker, Discord e assinam binários macOS (`.github/release/*.sh`). Hook git: só `.husky/pre-push` (verifica a versão do Bun).
- **Lint**: oxlint + regras ast-grep próprias (padrões Effect, tamanho de diálogo, cores) (`package.json`).
- **Maturidade**: versão 2.x; desktop marcado BETA (`README.md`); cliente Rust e daemon de PTY descritos como não lançado/experimental (READMEs).

## 9. Limitações e lacunas observadas

- Sem sandbox do agente; permissões são UX (`SECURITY.md`).
- Servidor sem senha fica sem autenticação (`SECURITY.md`); `opencode pair --remote` expõe o servidor à internet via OpenTunnel, com consentimento explícito (`packages/cli/src/commands/handlers/pair.ts`, `remoteWarning`).
- Subagentes não aninham por padrão: `experimental.subagent_depth` padrão 1 (`core/src/session/subagent-depth.ts:14`); `general` e `explore` têm `subagent: deny`.
- Memória de longo prazo só com a flag `home_memory` ligada.
- Nenhum driver concreto de workspace sandbox no repositório (seção 7).
- Sem app nativo de celular: nenhum diretório iOS/Android/Capacitor/Expo em `git ls-files`; o acesso móvel é a web app responsiva + pareamento.
- Sem A2A.
- Scanner de shell não analisa execução dinâmica (`UnverifiableError`).
- Clone raso: sem medida de cadência ou contribuidores.

## 10. Lentes executadas e skips

- **Executada**: lente de repositório (leitura estática). Comandos: `git log -1`, `git ls-files` + contagens, `Read`/`grep`/`sed -n`/`head` em arquivos citados. Nenhum código do alvo foi executado (sem bun/npm/cargo/scripts).
- **Skip**: lente binária/runtime (REA) e lente de tráfego dinâmico (mimic) — exigiriam executar o alvo, proibido nesta tarefa.
- **Delegação**: não houve subagentes; a leitura foi feita diretamente, só leitura.
- **Bloqueio**: uma leitura de `packages/core/src/credential.ts` foi negada pela camada de permissão (denylist de credenciais); o armazenamento de credenciais ficou `[NÃO-VERIFICADO]`.
- **Ponto de partida**: rascunho GhostCLI `docs/reverse-engineering/rascunhos-ghost/opencode.md` (não conferido). Resultado da conferência: 8 afirmações corrigidas ou removidas e 3 lacunas "[NÃO CONSTA NO RESUMO]" preenchidas; o restante (versão, licença, camadas, Electron, codemode/psychoscript, MCP/ACP, Basic Auth, OTel, D1) confirmado no código. Exemplos:
  1. "Hooks: Husky para git hooks" → errado no tema: `.husky/` só tem `pre-push` checando a versão do Bun; o sistema de hooks real é o de plugins (`ctx.*.hook`).
  2. "TUI construída com SolidJS renderizado via Rust (`opentui` em `cli-rs/Cargo.toml`)" → mistura dois clientes: a TUI lançada é TS com `@opentui/solid`; o cliente Rust (`opencode-native`) é separado, sem Solid, e "does not ship yet".
  3. "Multiagente: `build`, `plan` e `@general`" → incompleto: há também `explore` e os ocultos `compaction`/`title`/`summary`; subagentes sempre rodam em background e a profundidade padrão é 1.
  4. "Memória de longo prazo: [NÃO CONSTA]" e "Celular/remoto: [NÃO CONSTA]" → preenchidos: plugin `home_memory` com manutenção diária; `opencode pair` (links de uso único + QR), `--remote` via OpenTunnel, `opencode machine` com link Iroh/WebSocket.
  5. "Suporte a provedores ... sem depender de gateways externos" → removido: o núcleo depende de `@ai-sdk/provider` e `@ai-sdk/openai-compatible` (`packages/core/package.json`) e há provedores de gateway (openrouter, cloudflare-ai-gateway); "plan pede permissão para bash" rebaixado a (só doc).
  - Estrutural: a seção 10 do rascunho era "Multiagente, celular/remoto"; foi redistribuída nas seções 4, 5, 9 e substituída pelo registro de lentes.

## Funcionalidades marcantes

- **Juiz de objetivo que não aceita autodeclaração**: `/goal` com veredito JSON de um revisor que só considera evidência de ferramenta e trata o objetivo como dado não confiável (`packages/core/src/plugin/goal.ts`, `packages/core/src/plugin/goal/judge.txt`).
- **Code Mode por interpretador próprio** em vez de sandbox de JavaScript: só as features implementadas existem (`packages/codemode/README.md`, `packages/codemode/package.json`).
- **Funções do produto como plugins**: agentes, plan, goal e memória são registrados pela mesma API `define`/`transform`/`hook` oferecida a terceiros (`packages/core/src/plugin/agent.ts`, `plan.ts`, `home-memory.ts`).
- **Memória pessoal com manutenção diária pelo próprio agente**, que também escreve skills (`packages/core/src/plugin/home-memory.ts`).
- **Máquinas pareadas** por Iroh (QUIC, ALPN `opencode-link/1`) ou WebSocket, com handshake Noise/X25519 (`packages/core/src/machine/iroh.ts`, `noise.ts`, `x25519.ts`).
- **Mesmo core rodando em Cloudflare Durable Object** com SQLite do DO e hibernação (`packages/server/src/workerd.ts`).
- **Scanner de permissões de shell** com prefixos semânticos e suporte a PowerShell (`packages/core/src/shell/parse.ts`, `permissions.ts`).
- **Daemon de PTY persistente** em Rust com estado de terminal via `libghostty-vt` (`packages/process-daemon/Cargo.toml`, `README.md`).
- **Paridade Rust×TS testada** por suítes dedicadas e registro de desvios (`packages/cli-rs/parity/`, `packages/cli-rs/docs/testing.md`).
- **Cassetes HTTP/WebSocket** para testes determinísticos (`packages/http-recorder/src/index.ts`).
- **Provedor que dirige o Claude Code** via `@anthropic-ai/claude-agent-sdk` (`packages/core/src/plugin/provider/claude-agent/claude/io.ts`).
