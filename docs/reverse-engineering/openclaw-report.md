# OpenClaw: relatório factual de engenharia reversa (lente de repositório)

> Alvo: `github.com/openclaw/openclaw` (pedido como `openclaw/openclaw`; `git remote -v` e `package.json` `repository.url` = `git+https://github.com/openclaw/openclaw.git`, sem redirecionamento nem troca de nome) @ `ac0aca0c8e338371447e4b5ffb1acd62ce420b10` (commit de 2026-12-02 02:21:12 +0000, "fix(ci): skip packaged worker tests for unit fixture edits (#210376)").
> Clone lido: `C:/Users/<usuario>/espectro-repos/openclaw` (git `--depth 1`, somente leitura; nenhum código, build, teste ou script do alvo foi executado).
> Os caminhos abaixo são relativos à raiz do clone. "(só doc)" quer dizer que a afirmação vem de README/doc/comentário e não foi conferida no código que a implementa. `[NÃO-VERIFICADO]` quer dizer que não foi conferida.
> Escopo: só descrição. Não há comparação com nenhum outro sistema.

## 1. Identificação

| item | valor | fonte |
|---|---|---|
| Nome | `openclaw`; descrição do pacote: "Multi-channel AI gateway with extensible messaging integrations" | `package.json` (`name`, `description`) |
| Histórico do nome | Warelay -> Clawdbot -> Moltbot -> OpenClaw (só doc) | `VISION.md` |
| Versão | `2026.11.12` (versionamento por data); esquemas de estado declarados `state: 42`, `agent: 45`; motores `sqlite` e `postgres` | `package.json` (`version`, `openclaw.schemaVersions`, `openclaw.databaseEngines`) |
| Licença | MIT, "Copyright (c) 2026 OpenClaw Foundation" | `LICENSE`, `package.json` (`license`) |
| Autoria / governança | `author = "OpenClaw Foundation (https://openclaw.org)"`; fundação 501(c)(3) que emprega o time central e assina releases; doadores "none of them own or direct the project" (só doc) | `package.json`, `README.md` (linhas 20, 112, 126) |
| Binário | `openclaw` -> `openclaw.mjs` | `package.json` (`bin`) |
| Runtime exigido | Node `>=24.16.0 <25 \|\| >=26.1.0` | `package.json` (`engines`) |
| Tamanho | 68.617 arquivos versionados. Por extensão: 53.665 `.ts`, 2.596 `.md`, 2.054 `.swift`, 1.759 `.tsx`, 1.395 `.json`, 1.227 `.mjs`, 855 `.mts`, 691 `.kt`. Por diretório: `src` 30.974, `extensions` 13.568, `ui` 8.166, `apps` 3.920, `scripts` 3.653, `test` 2.989, `packages` 1.662, `docs` 1.515 | `git ls-files` (medido) |
| Testes versionados | 23.436 arquivos `*.test.ts/tsx/mts`, dos quais 1.674 `*.e2e.test.*`/`*.live.test.*` | `git ls-files \| grep` (medido) |
| Histórico | clone raso (1 commit); cadência não medível pelo git. `CHANGELOG/` tem 151 arquivos por versão | `git log`, `ls CHANGELOG` (medido) |

## 2. Propósito e público

- Assistente de IA open-source que roda no computador do usuário e atende nos canais de mensagem que ele já usa; um único Gateway roda como assistente pessoal ou como "multiplayer claw" compartilhado, "configuration is the only difference" (só doc: `README.md`, linha 18).
- Estado, memória e credenciais no hardware do usuário; modelos e "agent harnesses" (Claude, Codex, modelos locais) são plugins; sem plano pago, serviço hospedado nem token (só doc: `README.md`, linha 20).
- Público: usuários finais (instalação via npm/instalador, onboarding, apps nativos) e times num Gateway compartilhado, onde "the same session can carry several humans, their credit, and their history" (só doc: `VISION.md`).
- Prioridades declaradas, em ordem: segurança e defaults seguros, correção de bugs/estabilidade, primeira execução fácil (só doc: `VISION.md`).

## 3. Arquitetura e stack

### 3.1 Núcleo TypeScript (`src/`, 124 entradas de topo, medido)
| área | papel (conferido no código) |
|---|---|
| `src/gateway/` (3.165 entradas, medido) | plano de controle: servidor HTTP+WebSocket num único porto multiplexado (`DEFAULT_GATEWAY_PORT = 18789` em `src/config/paths.ts`; comentário "Single multiplexed port for Gateway WS + HTTP" em `src/config/zod-schema.gateway.ts`). Usa `node:http` (`src/gateway/server/http-listen.ts`) e `WebSocketServer` da lib `ws` (`src/gateway/server/ws-connection.ts`). Não usa Express no Gateway; Express aparece só nas extensões `browser` e `msteams` (`extensions/browser/src/server.ts`, `extensions/msteams/src/monitor.ts`) |
| `src/gateway/net.ts` | modos de bind: `loopback` (padrão, `127.0.0.1`), `tailnet` (IP Tailscale), `auto` (todas as interfaces só em contêiner), `custom` (`resolveGatewayBindHost`) |
| `src/agents/` (5.682 arquivos, medido) | runtime do agente: ferramentas em `src/agents/tools/` (sessões, subagentes, cron, mensagens, nós, web fetch/search, mídia, terminal, computer use, segredos etc.), sandbox (`src/agents/sandbox/`), subagentes (`src/agents/subagents/`) |
| `src/state/` | persistência: esquemas SQL `openclaw-state-schema.sql` (2.812 linhas, 135 `CREATE TABLE`) e `openclaw-agent-schema.sql` (946 linhas, 49 `CREATE TABLE`) (medido), mais 57 arquivos `.sql` incluindo esquemas Postgres gerados em `src/state/postgres-schema.generated/` |
| outros | `src/cli/`, `src/tui/` (TUI própria), `src/mcp/`, `src/cron/`, `src/memory/`, `src/pairing/`, `src/secrets/`, `src/plugins/`, `src/plugin-sdk/`, `src/channels/`, `src/acp/`, `src/canvas/`, `src/talk/`, `src/tts/`, `src/update/`, `src/web-search/` (`ls src`) |

### 3.2 Pacotes e crates
- **Workspace pnpm** (`pnpm-workspace.yaml`); `npm install` na raiz não é suportado (só doc: `README.md`, linha 98). `packages/` contém 26 pacotes internos, entre eles `gateway-protocol` (esquemas e validadores do protocolo), `plugin-sdk`, `agent-core`, `acp-core`, `llm-core`, `net-policy`, `tool-call-repair`, `worker-runtime`, `memory-host-sdk`, `workboard-contract` (`ls packages`).
- **Workspace Rust** `crates/Cargo.toml` com membros `openclaw-gateway-client` ("Reusable Rust transport and policy for OpenClaw Gateway clients") e `openclaw-node-host` ("Reusable Rust OpenClaw node runtime and headless host"). Fora do workspace, com `[workspace]` próprio: `openclaw-iroh-ffi` ("Native Swift and Kotlin transport primitives for the OpenClaw ID tunnel") e `openclaw-iroh-node` (binding napi-rs de iroh para Node) (`crates/*/Cargo.toml`).
- **Dependências centrais**: `ws` 8.22.0, `kysely` 0.29.7, `pg` 8.23.1, `zod` 4.6.7, `typebox` 1.4.3, `undici` 8.12.4, `sqlite-vec` 0.1.9, `@modelcontextprotocol/{client,core,server}` 2.4.0 e `@modelcontextprotocol/sdk` 1.32.2 (`package.json`).
- **Control UI** (`ui/`): SolidJS `2.0.0-rc.18`, Vite 8.3.5, Vitest 5.0.5 com Playwright (Chromium e um subconjunto em WebKit), CodeMirror, markdown-it, noVNC, `ghostty-web`, `@modelcontextprotocol/ext-apps` (`ui/package.json`, `ui/vitest.config.ts`).
- **Kysely**: declarações geradas a partir dos SQL de `src/state` em `.artifacts/kysely/` (ignorado) na instalação (só doc: `CONTRIBUTING.md`, linhas 59-63).

### 3.3 Interfaces
- **CLI** `openclaw` (`openclaw.mjs`, `src/cli/`): inclui `onboard --install-daemon`, `dashboard`, `pairing approve <channel> <code>`, `gateway --bind --port` (só doc para os três primeiros: `README.md`; `gateway` conferido em `docker-compose.yml` e `src/cli/gateway-cli/`).
- **Control UI web** (`ui/`), **TUI** (`src/tui/`, `packages/terminal-core/`).
- **Apps nativos no repo**: `apps/macos` (Swift Package), `apps/ios` (app + `WatchApp`, `ShareExtension`, `ActivityWidget`), `apps/android` (`app`, `wear`, `wear-shared`), `apps/linux` (Tauri em `apps/linux/src-tauri`), `apps/shared` (`OpenClawKit`, `OpenClawWatchRTC`, `OpenClawMLXTTSProtocol`), `apps/swabble`, `apps/macos-mlx-tts` (`ls apps`).
- **Windows**: não há código de app Windows no repo; o workflow `.github/workflows/windows-node-release.yml` promove instaladores de um release do repositório separado `openclaw-windows-node` ("Exact openclaw-windows-node release tag to promote").

## 4. Funcionalidades principais

- **Canais de mensagem como plugins**: 28 plugins declaram `"channels": [...]` no manifesto (medido em `extensions/*/openclaw.plugin.json`): a2a, buzz, clickclack, discord, feishu, googlechat, imessage, irc, line, matrix, mattermost, msteams, nextcloud-talk, nostr, qa-channel, raft, reef, signal, slack, sms, synology-chat, telegram, tlon, twitch, whatsapp, x, zalo, zalouser. O README fala em "20+ more" (só doc).
- **Provedores de modelo**: 57 plugins com categoria `models` (medido), p.ex. `anthropic`, `openai`, `google`, `amazon-bedrock`, `ollama`, `lmstudio`, `llama-cpp`, `vllm`, `openrouter`, `deepseek`, `mistral` (`extensions/`).
- **Harnesses de agente** (categoria `agent-runtimes`): `codex` ("Codex app-server harness and native session supervision"), `acpx` ("ACP runtime backend"), `muse`, `copilot`, `agentsapi` (`extensions/*/package.json`, `openclaw.plugin.json`).
- **Multiagente no runtime**: ferramentas `sessions-spawn-tool.ts`, `sessions-send-tool.ts` (com variante `sessions-send-tool.a2a.ts`), `subagents-tool.ts`, `agents-list-tool.ts`, `agents-wait-tool.ts`, `openclaw-delegate-tool.ts` (`src/agents/tools/`); entrega de conclusão de subagente em `src/agents/subagents/announce/`.
- **Automação**: ferramenta e subsistema cron (`src/agents/tools/cron-tool*.ts`, `src/cron/`); escopo `operator.cron` dá automações "self" e owner dá "manage" (`src/gateway/operator-admission.ts`, `decideTurnGrant`).
- **Nós de dispositivo**: iOS/Android/macOS conectam ao Gateway como `role: node` para chat, voz, aprovações, tela e automação ciente do dispositivo (só doc: `apps/ios/README.md`, `apps/android/README.md`); ferramentas `nodes-tool.ts`, `screen-tool.ts`, `computer-tool*.ts` (`src/agents/tools/`); host Rust headless em `crates/openclaw-node-host`.
- **Mídia e voz**: geração de imagem, vídeo e música, TTS, transcrição em tempo real (`src/agents/tools/image-generate-tool.ts`, `video-generate-tool.ts`, `music-generate-tool.ts`, `tts-tool.ts`; `src/realtime-transcription/`); 16 plugins de categoria `voice` (medido).
- **Skills empacotadas**: 52 `skills/*/SKILL.md` (medido), p.ex. `1password`, `github`, `notion`, `obsidian`, `tmux`, `coding-agent`, `skill-creator`, cada uma com metadados `openclaw.requires`/`install` no frontmatter (`skills/1password/SKILL.md`).
- **Atualização**: checagem diária ligada por padrão, opt-out `update.checkOnStart: false` (só doc: `README.md`, linha 22; a chave existe em `src/config/zod-schema.root-shape.ts`, linha 225; o envio em si `[NÃO-VERIFICADO]`).

## 5. Modelo de extensão, integrações e APIs expostas

- **Plugins**: 197 entradas em `extensions/`, 189 com `openclaw.plugin.json` (medido). O manifesto declara `id`, `categories`, `channels`/`providers`, `activation.onStartup`, `configSchema` (JSON Schema), `doctorContract` (reparo de config e migrações de estado) e `recommendedPrompts` (`extensions/telegram/openclaw.plugin.json`). SDK em `packages/plugin-sdk` e `src/plugin-sdk/`; distribuição por npm e ClawHub (`.github/workflows/plugin-npm-release.yml`, `plugin-clawhub-release.yml`; `clawhub.ai` só doc).
- **MCP (servidor e cliente)**: o Gateway expõe servidores MCP próprios: `src/mcp/channel-server.ts` (ponte de canais com modo "Claude channel"), `src/mcp/tools-stdio-server.ts`, `openclaw-tools-serve.ts`, `plugin-tools-serve.ts`; dependências `@modelcontextprotocol/server` e `client` na raiz (`package.json`). A UI usa o cliente MCP e `ext-apps` (`ui/package.json`).
- **A2A**: plugin de canal `extensions/a2a` ("OpenClaw A2A v1.0 Agent-to-Agent protocol channel plugin"), JSON-RPC 2.0 e agent card em `/.well-known/agent-card.json` e `/.well-known/agent.json` (`extensions/a2a/src/channel.ts`, linhas 63-121).
- **ACP**: `src/acp/`, `packages/acp-core`, CLI `src/cli/acp-cli.ts`; ferramenta `sessions-spawn-acp-availability.ts`.
- **Protocolo do Gateway**: esquemas e validadores tipados em `packages/gateway-protocol/src/` (frames, erros, pareamento, aprovações, cron, limites de payload); clientes em `packages/gateway-client` (TS) e `crates/openclaw-gateway-client` (Rust). Especificação formal publicada fora do código `[NÃO-VERIFICADO]`.
- **Observabilidade como plugin**: `extensions/diagnostics-otel` e `extensions/diagnostics-prometheus`; Prometheus usa "the existing authenticated Gateway route" (comentário em `docker-compose.yml`).
- **Migração**: plugins `migrate-claude` e `migrate-hermes` ("... to OpenClaw migration provider") (`extensions/*/package.json`).
- **Segredos externos**: `extensions/vault` (HashiCorp Vault SecretRef), `extensions/onepassword` (`extensions/*/package.json`, `openclaw.plugin.json`).

## 6. Estado, persistência e memória

- **Regra de projeto**: "State and caches: SQLite, not new JSON/JSONL/sidecar stores"; arquivos só para artefatos nomeados, imports/exports, anexos, logs, backups e contratos de ferramentas externas (`AGENTS.md`, linha 75).
- **Dois bancos lógicos** (`state` e `agent`) com versões de esquema 42 e 45 (`package.json`); 184 tabelas somadas nos dois SQL principais (medido). O esquema `agent` tem tabelas de sessões, conversas, transcrições (incl. arquivo frio em chunks), eventos de trajetória, uso de ferramentas, perfis de autenticação, cache e índice de memória (`src/state/openclaw-agent-schema.sql`), com FTS5 em `standing_intents_fts` e `session_transcript_fts` (linhas 795, 868).
- **Postgres** é motor suportado, não só referência: `databaseEngines: ["sqlite","postgres"]`, famílias `state`, `agent`, `workboard`, `logbook`, `team-reports` (`package.json`); esquemas gerados em `src/state/postgres-schema.generated/`; ação de CI `.github/actions/postgres-conformance/`.
- **Memória**: plugin `memory-core` com busca por palavra-chave e vetorial via `sqlite-vec` (`extensions/memory-core/src/memory/manager-db.ts`, `keyword-query.ts`); tabelas `memory_index_chunks` e afins no esquema `agent`; alternativas `memory-lancedb` (LanceDB com auto-recall/auto-capture), `memory-wiki`, `active-memory` (`extensions/*/package.json`).
- **Pareamento**: armazenado em SQLite (`src/pairing/pairing-store-sqlite.ts`).
- **Segredos**: há store SQLite de segredos e `.env` em `src/secrets/store/` (`secret-store-sqlite.ts`, `dotenv.ts`, listados por `git ls-files`). Criptografia em repouso `[NÃO-VERIFICADO]` (o conteúdo desses arquivos não foi lido; ver §9). O app Android declara credenciais do Gateway "stored encrypted" (só doc: `apps/android/README.md`).
- Docker: config, workspace e segredos de perfis de autenticação montados como volumes do host (`docker-compose.yml`).

## 7. Segurança, isolamento e permissões

- **Admissão de operador**: `decideOperatorAdmission` decide a autoridade uma vez por turno/requisição num `TurnGrant`; tokens, assinaturas e IDs armazenados "are not authority" (`AGENTS.md`, linha 7). Conferido: `decideTurnGrant` é "The only producer of what a turn may do" e devolve `Object.freeze({ owner, automations, skillAuthoring, questionReplace, commands })` derivado dos escopos `operator.admin`, `operator.sessions.write`, `operator.cron` (`src/gateway/operator-admission.ts`, linhas 232-247). Processos locais do operador (CLI, MCP standalone) recebem `LOCAL_HOST` = owner (linha 250).
- Textos de recusa centralizados em `src/gateway/operator-refusal.ts` (153 linhas, medido); `AGENTS.md` proíbe re-checagens de papel/escopo após o início sem aval de mantenedor (linha 9).
- **DM**: `dmPolicy` em `["pairing","allowlist","open","disabled"]`, padrão `"pairing"` (`src/config/zod-schema.core.ts`, linha 473; `src/config/zod-schema.channel-messaging-common.ts`, linha 70). `allowlist` exige `allowFrom` não vazio (comentário na linha 624 de `zod-schema.core.ts`).
- **Sandbox de ferramentas**: modos `"off" | "non-main" | "all"` (`src/agents/sandbox/types.ts`, linha 111); backends embutidos `docker`, `podman`, `ssh` (`src/agents/sandbox/backend.ts`, linhas 315-327) e extensíveis por `registerSandboxBackend`; plugins `openshell` (NVIDIA OpenShell via SSH) e `mxc`. Sem sandbox configurado, ferramentas da sessão principal rodam no host (só doc: `README.md`, linha 83).
- **Bind padrão loopback** (`src/gateway/net.ts`); o `docker-compose.yml` usa `--bind lan` por padrão e publica 18789, 18790 e 3978.
- **Contêiner**: `USER node` (`Dockerfile`, linha 494); `cap_drop: [NET_RAW, NET_ADMIN]`, `no-new-privileges:true`, `init: true`; socket Docker para sandbox comentado por padrão (`docker-compose.yml`).
- **Túnel OpenClaw ID**: ingress privado por socket Unix (0600 em diretório 0700), token de proxy por boot entregue por IPC, chave do par autenticada vinda do handshake QUIC; requisições relayadas nunca contam como loopback direto (comentário de cabeçalho em `src/gateway/openclaw-id/ingress-listener.ts`; implementação `[NÃO-VERIFICADO]` além do comentário).
- **Egress de segredos**: existe um proxy de egress em `src/secrets/egress-proxy/` (arquivos `proxy-server.ts`, `stream-substitution.ts`, `connect-tunnel.ts`), além de `model-egress.ts` e `job-egress.ts`; comportamento `[NÃO-VERIFICADO]` (conteúdo não lido).
- **Análise estática / CI de segurança**: 24 configurações CodeQL por fronteira (p.ex. `codeql-plugin-trust-boundary-critical-security.yml`, `codeql-process-exec-boundary-critical-security.yml`, `codeql-network-ssrf-boundary-critical-security.yml`) e um pack de queries próprio `.github/codeql/openclaw-boundary/` (medido); `.github/zizmor.yml`; `.github/workflows/security-review.yml` com `.github/security-review-policy.yml`; `SECURITY.md` (408 linhas, medido).

## 8. Observabilidade, testes, CI e maturidade

- **Observabilidade**: export OTLP/HTTP de traces, métricas e logs a partir do Gateway (variáveis `OTEL_EXPORTER_OTLP_*` em `docker-compose.yml`; plugin `extensions/diagnostics-otel`); Prometheus por rota autenticada (`extensions/diagnostics-prometheus`); healthcheck `dist/docker-healthcheck.js` (`docker-compose.yml`, fonte `src/docker-healthcheck.ts`); saúde do event loop em `src/gateway/server/event-loop-health.ts`.
- **Testes**: 23.436 arquivos de teste, 1.674 e2e/live (medido). Vitest na raiz e na UI; UI testada em navegador real via Playwright Chromium e WebKit (`ui/vitest.config.ts`). Testes locais e `pnpm dev` usam um fork pinado do Bun (só doc: `CONTRIBUTING.md`, linha 89). Cenários de QA em `qa/scenarios/`, `qa/maturity-scores.yaml`. Nenhum teste foi executado nesta análise.
- **CI**: 133 workflows em `.github/workflows/` (medido), incluindo `ci.yml`, família `full-release-*`, `openclaw-release-checks.yml`, `install-smoke.yml`, `maturity-scorecard.yml`, `iroh-ffi.yml`/`iroh-ffi-audit.yml`/`iroh-node.yml`, `ios-store-release.yml`, `android-store-release.yml`, `windows-node-release.yml`, `windows-gateway-release.yml`, `docker-release.yml`, `vercel-container-registry-publish.yml`.
- **Baselines** de orçamento/qualidade versionadas em `config/` (p.ex. `control-ui-startup-budget-baseline.json`, `postgres-conformance-timings.json`, `assertion-safety-baseline.txt`).
- **Deploy**: `Dockerfile` multi-stage (base Debian trixie), `docker-compose.yml`, `fly.toml`, `render.yaml`, `deploy/` (`ls`).
- **Maturidade**: versão 2026.11.12, 151 notas de versão em `CHANGELOG/`; `VISION.md` diz "We are still early, so iteration is fast" (só doc).
- **Ferramental de mantenedor**: `.agents/skills/` com 52 skills (medido) para agentes de codificação que mantêm o repo (QA, release, triagem de PR, E2E de Discord/Slack/Telegram/iOS, desempenho de testes), mais `.agents/resume`, `.agents/setup` e `custodian-skills/` (4 skills: `add-model-provider`, `cloud-image-bake`, `configure-channel`, `diagnose-gateway`). Não são parte do runtime do produto.

## 9. Limitações e lacunas observadas

- Ferramentas rodam no host para a sessão principal a menos que se configure sandbox (só doc: `README.md`, linha 83); o modo sandbox `non-main` existe mas o padrão efetivo `[NÃO-VERIFICADO]`.
- O `docker-compose.yml` publica o Gateway com `--bind lan` por padrão, diferente do padrão `loopback` do código (`src/gateway/net.ts`).
- Checagem de atualização diária ligada por padrão; o serviço da fundação registra versão/plataforma e deriva localização aproximada; contagens de instalação sem identificador podem ser enviadas sem opt-in quando o receptor anuncia suporte (só doc: `README.md`, linha 22).
- Desenvolvimento só via pnpm; Node 22, 23 e 25 não suportados; Node antigo pode truncar leituras TEXT do SQLite (só doc: `CONTRIBUTING.md`, linha 88). Com npm <= 11.15 é preciso omitir `--allow-scripts=openclaw` (só doc: `README.md`, linhas 46-47).
- PRs só de refatoração não são aceitos sem pedido de mantenedor; limite de 20 PRs abertos por autor com auto-fechamento (`CONTRIBUTING.md`, linhas 22, 45).
- App Windows não está neste repositório (vem de `openclaw-windows-node`, ver §3.3).
- Control UI depende de SolidJS em release candidate (`2.0.0-rc.18`, `ui/package.json`).
- Escala: `src/gateway` sozinho tem 3.165 entradas e `src/agents` 5.682 arquivos (medido); esta leitura amostrou pontos de entrada, não cobre o todo.
- LOC não medido: a soma de linhas de `src/`/`extensions/` excedeu o tempo do comando de leitura e foi abandonada.

## 10. Lentes executadas e skips

- **Lente executada**: só a de repositório (leitura estática do clone com Read/Grep/`git ls-files`/`wc`/`sed`/`head`/`grep`). Nenhum código, build, teste ou script do alvo foi executado. Lentes REA (binário/runtime) e mimic (tráfego) não executadas: fora do escopo pedido e exigiriam rodar o alvo.
- **Delegação**: leitura feita diretamente pelo coordenador, sem subagentes (exigência do brief).
- **Bloqueio**: a leitura de conteúdo de arquivos em `src/secrets/` foi negada pelo classificador de permissões do ambiente; só os nomes (via `git ls-files`) foram usados. Por isso criptografia em repouso e proxy de egress ficaram `[NÃO-VERIFICADO]`.
- **Ponto de partida**: rascunho GhostCLI `docs/reverse-engineering/rascunhos-ghost/openclaw.md` (zylos-next), não conferido. Das ~85 afirmações dele, **12 foram corrigidas ou removidas** (itens 1-9 e 11 abaixo; o item 3 soma três), as citações a fontes inexistentes foram trocadas por caminhos reais e as 7 lacunas `[NÃO CONSTA NO RESUMO]` foram preenchidas ou marcadas `[NÃO-VERIFICADO]`. Exemplos:
  1. "Workspace Rust com membros `openclaw-gateway-client` e `openclaw-node-host`": correto, mas incompleto; há mais dois crates fora do workspace (`openclaw-iroh-ffi`, `openclaw-iroh-node`) que formam o transporte do túnel OpenClaw ID (`crates/*/Cargo.toml`).
  2. "Apps nativos para ... Windows em `apps/`": não há app Windows em `apps/`; o instalador vem do repo `openclaw-windows-node` (`.github/workflows/windows-node-release.yml`).
  3. "Projeto nativamente multiagente: há pasta `.agents/` com skills `claw-score`, `telegram-e2e-userbot`...": `.agents/skills/` é ferramental de mantenedor para agentes de codificação; o multiagente do produto está em `src/agents/tools/` (`sessions-spawn`, `subagents`, `agents-list`, `openclaw-delegate`). Também removidos "integração com Telegram userbot" e "integrações Slack/Discord/Telegram via skills E2E": os canais são plugins em `extensions/`, as skills E2E são testes.
  4. "Suporte a MCP via dependências no UI": o Gateway também expõe servidores MCP (`src/mcp/channel-server.ts`, `tools-stdio-server.ts`), com `@modelcontextprotocol/server` na raiz.
  5. "Há referência a Postgres": Postgres é motor de banco suportado com esquemas gerados (`package.json` `databaseEngines`, `src/state/postgres-schema.generated/`).
  6. "Worktrees em `.openclaw/worktree-profiles/`" como persistência: é configuração de desenvolvimento do repo; removido da §6.
  7. "TUI: existe skill `prototype-openclaw-tui`": a TUI está implementada em `src/tui/`.
  8. "CodeQL com mais de 25 perfis": são 24 configurações + um pack de queries próprio (medido).
  9. "Fork Bun ... (`ui/package.json`)": a fonte é só `CONTRIBUTING.md`; marcado (só doc).
  10. Lacuna "framework HTTP do Gateway": preenchida (`node:http` + `ws`; Express só em extensões).
  11. "Cada skill possui `SKILL.md` e workflows (`AGENTS.md`)": fonte errada; substituído pela contagem de 52 skills de produto em `skills/` e 52 de mantenedor em `.agents/skills/`.
  12. Lacuna "uso de LLMs específicos": preenchida (57 plugins `models`, 5 `agent-runtimes`).
  13. Substituídas todas as citações a fontes inexistentes ("`RESUMO DO REPOSITÓRIO`", "`árvore`") por caminhos ou comandos reais.
- Itens acrescentados que o rascunho não tinha: plugin A2A real com agent card, `TurnGrant` conferido no código, `dmPolicy` com padrão `pairing` conferido, modos e backends de sandbox, modos de bind, túnel OpenClaw ID, memória com `sqlite-vec`/FTS5/LanceDB, contagem de tabelas, contagem de testes, plugins de migração e de cofres de segredo.

## Funcionalidades marcantes

- **Autoridade decidida uma vez e congelada por turno**: `decideTurnGrant` como único produtor do que um turno pode fazer, objeto `Object.freeze` derivado de escopos (`src/gateway/operator-admission.ts`; regra em `AGENTS.md`).
- **Um Gateway, dezenas de canais**: 28 plugins de canal declarados por manifesto, incluindo A2A, Nostr, Matrix, SMS e canal E2E criptografado claw-a-claw `reef` (`extensions/*/openclaw.plugin.json`, `extensions/reef/package.json`).
- **Plugins com contrato de reparo**: manifesto com `doctorContract` (reparo de config e migrações de estado por fase) e `configSchema` estrito (`extensions/telegram/openclaw.plugin.json`).
- **Dispositivos como nós do agente**: iOS (com Watch, Share Extension, widget), Android (com Wear OS), macOS, Linux Tauri e host Rust headless conectam como `role: node` (`apps/`, `crates/openclaw-node-host/Cargo.toml`; papel só doc em `apps/ios/README.md`).
- **Sandbox plugável**: modos `off`/`non-main`/`all` com backends docker, podman e ssh, mais OpenShell e MXC por plugin (`src/agents/sandbox/types.ts`, `src/agents/sandbox/backend.ts`, `extensions/openshell`, `extensions/mxc`).
- **Estado em SQL com duplo motor**: SQLite ou Postgres, 184 tabelas em dois esquemas versionados, FTS5 para transcrições e busca vetorial via `sqlite-vec` (`src/state/*.sql`, `package.json`, `extensions/memory-core/src/memory/manager-db.ts`).
- **Gateway como servidor MCP e agente A2A**: servidores MCP de canais/ferramentas e agent card A2A (`src/mcp/channel-server.ts`, `extensions/a2a/src/channel.ts`).
- **CodeQL por fronteira de confiança**: 24 perfis por fronteira (plugin trust, process exec, SSRF, auth/segredos) e pack de queries próprio (`.github/codeql/`).
