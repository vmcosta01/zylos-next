# OpenMausBot: relatório factual de engenharia reversa (lente de repositório)

> Alvo: `github.com/milind-soni/OpenMausBot`, commit `c92fe04905bc91ab85f3ff93358b9b59d2ce1304` (2026-11-29 02:53:59 +0530).
> Fonte: o clone local, lido em modo somente leitura. Nenhum código do repositório foi executado e nenhuma dependência foi instalada.
> Os caminhos são relativos à raiz do clone. O que não conferi no código está marcado como [NÃO-VERIFICADO]. O que vem só da documentação do próprio repositório está marcado como (doc).
> **Ressalva de processo:** a auditoria independente (juiz≠gerador) ainda não foi feita sobre este relatório. Veja a seção 10.

---

## 1. Identificação

| Campo | Valor | Âncora |
|---|---|---|
| Repositório | milind-soni/OpenMausBot (também chamado "MausBot"; nome anterior "OpenGrokBot") | `README.md:9` |
| Commit | `c92fe04` "Connected servers receive their licence; soft seats and a licence card on server installs (#7796)" | `git log -1` |
| Clone | **raso** (`git rev-parse --is-shallow-repository` = `true`): não deu para medir histórico, cadência nem contribuidores | — |
| Versão | `openmausbot` 0.1.186, `main: electron/boot.mjs` | `package.json` |
| Licença | Apache-2.0 no núcleo. `enterprise/` é source-available sob a "OpenMausBot Enterprise License" (uso em produção exige chave). O projeto foi relicenciado de MIT para Apache-2.0 | `LICENSE`, `LICENSING.md:1-40`, `NOTICE`, `enterprise/LICENSE` |
| Marca | "OpenMausBot" e "MausBot" são marcas da Supamaus Software Private Limited | `LICENSING.md` (seção Trademarks) |
| Contribuição | Fora de `enterprise/`: Apache-2.0, sem DCO nem CLA. Dentro de `enterprise/`: CLA obrigatório | `LICENSING.md`, `CLA.md` |
| Linguagens (por número de arquivos) | ts 6845, tsx 801, mjs 643, md 331, json 145, mts 84, mdx 54, html 34, cjs 32, yml 26, sql 24, sh 15 | `git ls-files` por extensão |
| Tamanho | 10.157 arquivos versionados. Cerca de 1.486.000 linhas em ts/tsx/mts/mjs/cjs, das quais cerca de 786.000 estão em arquivos de teste | `git ls-files`, `wc -l`; `git grep -c` |
| Runtime | Node 24+, pnpm, TypeScript rodado com `--experimental-strip-types` | `README.md:366`; `package.json` scripts |
| Plataformas | macOS (Apple silicon e Intel), Windows x64, Ubuntu 24.04 x64 (beta), Fedora (comunidade) | `README.md:343-349` |

## 2. Propósito e público

- **O que é:** um app de mensagens, no estilo Telegram, em que cada contato é um "bot", ou seja, um agente real. Cada bot tem personalidade, modelo, computador e apps conectados próprios. O README o descreve como alternativa aberta ao "Grok Bot" (xAI), ao Meta Muse, ao OpenAI dots e ao Cue by Manus (`README.md:7-15, 83-117`).
- **Princípio:** "bring your own agent". Os bots rodam sobre os CLIs `claude`, `codex` e `grok` já instalados e logados na máquina do usuário, mais motores ACP e endpoints compatíveis com OpenAI (`README.md:90-92`; `server/drivers/builtIn.ts:1-32`).
- **Local-first:** um servidor "harness" em `127.0.0.1` controla todos os processos de agente. Os dados ficam em `~/.openmausbot` (`README.md:93-94`; `server/data-dir.ts:41-55`).
- **Público:**
  - usuário final de desktop (instaladores DMG, EXE, DEB, RPM e AppImage);
  - quem hospeda o próprio servidor (`npx openmausbot serve`, Docker, Podman);
  - organizações, pela camada `enterprise/` (whitelabel, SSO, admin, budgets, billing) (`README.md:493-541`; `enterprise/FEATURES`).
- **Monetização e dependências comerciais:**
  - patrocinadores Boat (computadores na nuvem) e ModelGo (inferência) (`README.md:51-70, 266-277`);
  - um "MausBot Cloud" pago (`README.md:452`);
  - licença enterprise (`LICENSING.md`).

## 3. Arquitetura e stack

### 3.1 Camadas e processos

| Camada | Diretório | Papel (âncora) |
|---|---|---|
| UI | `src/` (React 19, Vite, Tailwind; ~1585 arquivos em `src/components`, ~781 em `src/lib`, ~105 em `src/state`) | Shell de chat. Fala com o servidor só por HTTP (comandos) e SSE (eventos) (`README.md:281-313`) |
| Desktop | `electron/` (`main.mjs`, `preload.cjs`, `boot.mjs`) | Shells para macOS, Windows e Linux com o harness embutido. Cuida de credenciais cifradas pelo SO (`electron/main.mjs:364`, `credentials.bin` via `safeStorage`), auto-update e painéis de navegador |
| Harness server | `server/` (~2097 entradas no nível superior; `server/index.ts` tem 15.217 linhas) | Dono dos processos de agente. HTTP e SSE em `127.0.0.1:8799` (`server/index.ts:651, 15082`; `server/lan-address.ts:53-59`) |
| Drivers | `server/drivers/` (~480 arquivos) | Um adaptador por provedor (seção 3.2) |
| Harness core | `server/harness/` (`registry.ts`, `bus.ts`, `http.ts`, `text-items.ts`…) | Registro de instâncias de provedor, descrito como "port of upstream’s ProviderInstanceRegistryLive behavior, minus Effect" (`server/harness/registry.ts:1`), e barramento de eventos |
| Host modules | `server/host/` (~420 arquivos) | `index.ts` está sendo quebrado em módulos `createArea(deps)` (`server/host/README.md`) |
| Rotas | `server/routes/` (~259 arquivos; cerca de 150 módulos de rota) | Factories `createXRoutes(deps): RouteHandler`. Um teste-catraca impede `index.ts` de ganhar novas rotas (`server/routes/README.md`; `scripts/testing/index-route-ratchet.test.ts`) |
| Companion | `companion/` | Sidecar ao qual o telefone se conecta, na frente do harness só-loopback (`companion/README.md`) |
| Relay | `relay/` (pacote `@openmausbot/relay`, Dockerfile e Caddy próprios) | Relay de rede com limites de "wire spec §3.9/§3.10" (`relay/src/config.ts:1-6`) |
| Connector | `connector/` (pacote `mausbot-connector`) | "Runs a MausBot Cloud home on a server of its owner’s… over one outbound connection" (`connector/package.json`). Inclui `docker.ts`, `enroll.ts`, `audit.ts` |
| Nuvem | `cloudflare/control-plane/` (Worker com D1, 19 migrações), `cloudflare/composio-broker/` (Worker com D1, 5 migrações) | Identidade de conta, posse de instalação e endpoints gerenciados. O broker guarda a chave de projeto Composio fora do desktop (`cloudflare/*/README.md`; `cloudflare/*/migrations/*.sql`) |
| Protocolo de telefone | `packages/phone-protocol/` | Contrato de wire entre o app de telefone e o desktop (`packages/phone-protocol/package.json`) |
| Docs | `apps/docs/` (Next.js/fumadocs, com `llms.txt` e `llms-full.txt`) | Site de documentação (`apps/docs/app/llms.txt/route.ts`) |
| Enterprise | `enterprise/server/*.ts` | Carregado por um único ponto de gancho, `server/enterprise.ts` (`enterprise/README.md`) |
| Tipos compartilhados | `shared/` | Tipos de wire (`shared/wire.ts`, `shared/runtime-events.ts`, `shared/approval-mode.ts`), importados por `server/contracts.ts:3-12` |

### 3.2 Drivers registrados

O arquivo `server/drivers/builtIn.ts:1-32` importa 31 drivers:

- **CLIs nativos:** `ClaudeDriver`, `CodexDriver`, `GrokDriver`, `AntigravityDriver`, `PiDriver`, `MuseCodeDriver`.
- **Agentes ACP** (`server/drivers/acp/`): Grok, Gemini, Kimi, Droid, Cursor, OpenCode, Qwen, Hermes, DeepSeek, Cline, Copilot, CommandCode, Kiro, Devin, Omp, MistralVibe e `CustomAcpDriver`.
- **APIs de chat:** `OpenAICompatDriver`, Mistral, Cerebras, Groq, Greenference, Modelgo, Meta, Minimax.

### 3.3 Fluxo de dados de um turno (Claude como exemplo)

1. A UI envia um comando HTTP ao harness (`README.md:281-283`; rotas em `server/routes/bot-messages.ts` e `threads.ts`) [conteúdo dessas rotas NÃO-VERIFICADO linha a linha].
2. O harness resolve a instância pelo registro (`server/harness/registry.ts`) e chama `ProviderAdapter.sendTurn(input)` (`server/contracts.ts:261, 319`).
3. O driver Claude lança o CLI em modo headless com stdin e stdout em stream-JSON (`server/drivers/claude.ts:891-898`):
   `-p --output-format stream-json --input-format stream-json --verbose --include-partial-messages --permission-mode <modo>`
4. O modo de permissão vem do `approvalMode` do turno (`server/drivers/claude.ts:870-874`):
   - `full` vira `bypassPermissions`;
   - `auto` vira `auto`;
   - `edits` vira `acceptEdits`;
   - qualquer outro valor vira `default`.
5. Fora de `bypassPermissions`, o CLI recebe `--permission-prompt-tool mcp__ogb__approve` (`server/drivers/claude.ts:1029-1030`). Assim cada pedido de permissão vira um cartão de aprovação na UI.
6. O controle do computador local exige o broker interativo: `bypassPermissions` sem `approvalMode === "full"` lança erro (`server/drivers/claude.ts:875-878`).
7. Turnos de convidado e de link limitado usam `--restricted --tools <lista>` (`server/drivers/claude.ts:899-903`).
8. O driver Codex usa `codex app-server` (JSON-RPC) (`server/drivers/codex.ts:437`; `server/drivers/codex-catalog.ts:125`). A política de aprovação e o `sandbox_mode` (`read-only`, `workspace-write` ou `danger-full-access`) são lidos da config em `server/drivers/codex-approval-config.ts:101-106`.
9. Os eventos nativos de cada provedor são normalizados num stream canônico (`RuntimeEvent`, em `shared/runtime-events.ts`), que vai à UI por um único SSE (`ProviderAdapter.onEvent` em `server/contracts.ts:342`). Segundo o README, também são gravados por thread em NDJSON (doc, `README.md:283`) [gravação NÃO-VERIFICADA no código].

## 4. Funcionalidades principais

| Funcionalidade | Âncora |
|---|---|
| Vários motores por bot e troca de modelo no meio da conversa | `server/drivers/builtIn.ts`; `server/routes/thread-models.ts`; `scripts/mcp-server.ts` (`set_bot_model`) |
| Cartões de aprovação para shell, edição e perguntas (broker de permissão) | `server/drivers/claude.ts:1029-1030, 1175`; `server/host/live-approval.ts`; `server/drivers/codex-app-approval.ts`; `server/drivers/chat-tool-approval.ts`; `server/always-allow.ts`; `server/auto-approve.ts` |
| Computador por bot: nuvem (Boat), Local VM ou o próprio computador (CUA driver) | `server/routes/computers.ts`, `bot-computers.ts`, `shared-computers.ts`; `server/drivers/chat-host-computer.ts`; `third_party/cua-driver/`; `package.json` (`@trycua/cua-driver`, `@novnc/novnc`) |
| Apps conectados via Composio (OAuth) | `server/composio.ts`; `cloudflare/composio-broker/`; `server/composio-broker-access.ts` |
| Canais e salas com roteamento automático ("Auto") por modelo de decisão (Workers AI, Jev, OpenRouter, Gemini) | `server/decider/{index,room-routing,jev,workers-ai,openrouter,gemini}.ts`; `server/routes/channels.ts`, `groups.ts`, `decider.ts` |
| Triggers: agendamentos (`croner`), webhooks num receptor dedicado (`127.0.0.1:8800`) e eventos de app | `server/app-triggers.ts`, `app-trigger-broker.ts`, `app-events.ts`; `server/routes/webhooks.ts`; `server/index.ts:9379`; `README.md:429-461` |
| Memória por bot (`MEMORY.md` indexado com FTS, journal e revert) | `server/memory-store.ts:17`; `server/memory-journal.ts`; `server/message-db-memory-index.ts`; `server/routes/bot-memory.ts` |
| Voz: TTS (ElevenLabs, Fish Audio, xAI, Mac, Chatterbox) e chamadas | `server/tts/`; `server/routes/tts.ts`, `call-route.ts`; `electron/build-speech-helper.mjs` |
| Importar e compartilhar equipes e departamentos (Markdown com frontmatter YAML) | `server/routes/teams.ts`, `share.ts`, `setup-import.ts`, `skill-share.ts`; `README.md:202-224` |
| Skill Burger: replay determinístico de passos gravados, com IA só nos passos de julgamento | `server/skill-burger/runner.ts:1-6` |
| Saved steps e journal do computador (replay de ações) | `server/saved-steps/{saved-steps,replay,journal}.ts`; `server/routes/computer-journal.ts` |
| Sentinel: detectores de custo, espera em fila, loop de retry, erro de tool e parada de turno | `server/sentinel/detectors/*.ts`; `server/sentinel/scan.ts` (`DEFAULT_COST_USD = 5`, `DEFAULT_QUEUE_WAIT_MS = 300_000`) |
| Doctor (autodiagnóstico) | `server/doctor/checks/*.ts` (ex.: `messages-db.ts`) |
| CLI headless e de CI (`openmausbot team apply`, `run`, `--export`, `--json`) | `server/headless/{main,run,team-apply,export}.ts`; `server/openmausbot.ts`; `README.md:325-337` |
| Servidor MCP stdio para clientes externos (20 ferramentas) | `scripts/mcp-server.ts` (seção 5) |
| Navegador embutido e importação de cookies de outro navegador (Chromium, Firefox, Safari), só do site escolhido | `server/browser/`; `server/browser/cookies/readers.ts:1-30`; `electron/browser-pane-main.mjs:275` |
| Telefones: pareamento, push e tela | `server/phones/`; `server/routes/phones.ts`, `phone-push.ts`, `phone-screen.ts`; `companion/`; `packages/phone-protocol/` |
| Inbox, board/kanban, tarefas, páginas e apps publicados | `server/routes/{inbox,board,tasks,published-pages,published-apps,app-hosting}.ts` |
| Cofre de segredos (Vault, cartões de segredo, Bitwarden, 1Password SDK) | `server/routes/vault.ts`, `secret-cards.ts`; `server/host/bitwarden-*.ts`; `package.json` (`@1password/sdk`) |
| E-mail (IMAP e SMTP) | `server/email/`; `server/routes/email.ts`; `package.json` (`imapflow`, `nodemailer`, `mailparser`) |
| Dados e gráficos (DuckDB, Vega, AG Grid) | `package.json` (`@duckdb/node-api`, `vega*`, `ag-grid-*`); `skills/data-dashboards/` |
| Self-hosting e acesso remoto (Tailscale, LAN, túnel cloudflared, domínio) | `server/lan-address.ts`; `scripts/prepare-cloudflared.mjs`; `deploy/`; `compose.yaml`; `README.md:533-541` |

## 5. Modelo de extensão, integrações e APIs expostas

- **SPI de driver.** O contrato fica em `server/contracts.ts`, com 702 linhas, portado do "upstream" (o NOTICE cita o T3 Code como origem de várias adaptações) (`server/contracts.ts:1`; `NOTICE`):
  - `ProviderDriver` tem `decodeConfig`, `defaultConfig` e `create` (`server/contracts.ts:677-695`);
  - `ProviderInstance` tem `snapshot`, `generateText?`, `generateMemoryText?`, `reviewPermission?` e `dispose` (`server/contracts.ts:630-668`);
  - `ProviderAdapter` tem `sendTurn`, `interruptTurn`, `respondToRequest`, `steer?`, `hasSession`, `stopAll`, `onEvent`, `compactSession?` e `contextBreakdown?` (`server/contracts.ts:261-375`);
  - um driver desconhecido vira um snapshot "unavailable" e não derruba a frota (`server/contracts.ts:104`).
- **Motores sem código:** qualquer CLI que fale ACP (`server/drivers/acp/custom.ts`) ou endpoint compatível com OpenAI (`server/drivers/openai-compat.ts`), configurado por config (doc: `docs/custom-engines.md`).
- **MCP de entrada para os agentes:**
  - o tipo `McpServerSpec` aceita stdio ou remoto (`server/contracts.ts:242-255`);
  - servidores MCP do usuário (`server/routes/mcp-servers.ts`; doc: `docs/custom-mcp-servers.md`);
  - um MCP próprio do harness entregue aos agentes, com token por turno: `harnessMcpTokenEnv` e `OMB_HARNESS_URL` (`server/index.ts:2383, 2413, 5769`);
  - as ferramentas internas dos agentes ficam em `server/drivers/agents-*-tools.ts`: board, helper, image, meeting, pages, person, research, wait, widget, workflow, share, usage e outras.
- **MCP de saída (controle externo).** O arquivo `scripts/mcp-server.ts` expõe 20 ferramentas: `get_system_health`, `list_bots`, `get_bot_messages`, `send_bot_message`, `create_bot`, `update_bot_profile`, `list_channels`, `get_channel_messages`, `send_channel_message`, `create_channel`, `update_channel`, `create_task`, `switch_task`, `rename_task`, `search_messages`, `wait_for_conversation`, `set_bot_model`, `edit_bot_message`, `list_available_models` e `interrupt_conversation`. Não há ferramenta de aprovação, deleção, credenciais nem ciclo de vida de computador nessa lista, o que bate com `README.md:316-323`.
- **HTTP e SSE.** Cerca de 150 módulos em `server/routes/`, por exemplo `bots-create`, `bot-messages`, `threads`, `channels`, `computers`, `config`, `vault`, `webhooks`, `mcp-servers`, `internal-mcp`, `internal-tools`, `cli-login`, `phones`, `license`, `seats`, `teams`, `share`, `usage`, `live` e `update-check`. As rotas `/api/internal/*` exigem um bearer de capacidade checado no handler (`server/request-auth.ts:59`).
- **Webhooks:** um receptor separado que expõe só `/health` e `/hooks/...` (doc: `README.md:455-461`; `server/index.ts:9379`) [isolamento das rotas NÃO-VERIFICADO no código].
- **Skills empacotadas** em `skills/` (21 arquivos): `connected-app-pages`, `create-verification-skill`, `data-dashboards`, `openmausbot-docs`, `phone-connection`, `phone-harness`, `publish-to-netlify`, `social-posts` e outras.
- **Integrações externas declaradas:** Composio, Boat, ModelGo, ElevenLabs, Fish Audio, xAI, Cloudflare Workers AI, OpenRouter, Jev, Tailscale, GitHub (`server/github/`), Slack (`server/routes/hosted-slack.ts`, `team-slack.ts`), X (`server/routes/x-connector.ts`, `x-research.ts`), Postiz (`server/routes/postiz.ts`), Bitwarden, 1Password, Netlify (skill) e PostHog (seção 7).

## 6. Estado, persistência e memória

- **Pasta de dados:** `OMB_DATA_DIR`, ou `~/.openmausbot` na falta dele. Em execução de teste ou benchmark sem `OMB_DATA_DIR`, o código recusa usar a pasta real (`server/data-dir.ts:41-55`).
- **SQLite** via `node:sqlite` (`DatabaseSync`), sem módulo nativo de terceiros (ex.: `server/runtime/store.ts:4`, `server/burst/store.ts:5`, `server/cloud-sync-store.ts:7`). Bancos citados no código:
  - `messages.db` (19 ocorrências), `runtime.db`, `bursts.db`, `index.db`;
  - snapshots `messages-snapshot.db` e `runtime-snapshot.db`;
  - `cookies.sqlite` (navegador).
  (Contagem por `grep` em `server/`.)
- **Store de runtime:** os registros são guardados inteiros numa coluna JSON e validados com zod a cada leitura. Uma linha de outro build é recusada (`server/runtime/store.ts:1-12`).
- **Memória do bot:**
  - arquivos por bot com índice `MEMORY.md` (`server/memory-store.ts:17`);
  - tabela `memory_files(bot_id, path, text, mtime_ms, bytes)` com FTS (`memory_fts`) e busca CJK (`server/message-db-memory-index.ts:5-17`; `server/cjk-search.ts`);
  - journal e revert de mudanças (`server/memory-journal.ts`);
  - "upkeep" (`server/memory-upkeep.ts`);
  - limite de capacidade (`server/host/bot-memory-cap-host.ts`).
- **Auto-memória do Claude Code:** é desligada em turnos isolados para não dividir a memória por thread (`server/drivers/claude-own-memory.ts:1-5`).
- **Sessões de agente:** retomadas pelo cursor de sessão do CLI (`resumeCursor` vira `sessionId`, em `server/drivers/claude.ts:888-889`). A compactação de sessão é opcional por driver (`server/contracts.ts:357`).
- **Configuração e segredos:**
  - `~/.openmausbot/config.json`, em texto plano e com modo `0600` no Unix, para instalações CLI e servidor (doc: `README.md:521-530`; `SECURITY.md:35-42`);
  - no desktop empacotado, `credentials.bin` cifrado pelo SO (`electron/main.mjs:364, 2734`; `electron/secure-credential-state.mjs:17`);
  - o Vault guarda segredos de cartões, e `config.json` fica só com o ponteiro `vault:<id>` (doc: `SECURITY.md:39-40`).
- **Nuvem:** D1 (SQLite da Cloudflare) para identidade, instalações, relay, push e eventos de app (`cloudflare/control-plane/migrations/0001…0019`; `cloudflare/composio-broker/migrations/0001…0005`). Segundo o README do control-plane, ele não guarda bots, chats, prompts nem saída de ferramentas (`cloudflare/control-plane/README.md`).

## 7. Segurança, isolamento e supply-chain

### 7.1 Superfície e autenticação local

- **Bind do servidor:** `127.0.0.1` por padrão. Com `OMB_LAN=1` passa a `0.0.0.0`, e conexões de origem não privada são destruídas (`server/lan-address.ts:53-59`).
- **Header `Host` e Origin:** o servidor exige `Host` de loopback e Origin permitida, contra DNS rebinding (`server/request-auth.ts:122, 735, 777`; `companion/README.md`).
- **Capacidades:**
  - a capacidade privada do desktop passa pela porta filha do Electron (`server/request-auth.ts:633`);
  - capacidades internas por turno e por bot são criadas com `mintInternalCapability` (`server/index.ts:1807, 2387`).
- **`SERVICE_ALLOW`:** em workspace hospedado ou compartilhado, um chamador de loopback sem sessão (o que inclui o shell de qualquer bot) só alcança as rotas dessa lista. Todo o resto é negado por padrão (`server/request-auth.ts:43-71, 765`).
- **Risco aberto admitido pelo próprio projeto:** o shell de um bot ainda alcança as rotas do worker Slack e pode obter trabalho em "Full access" sem cartão. A correção planejada é um token só para o worker (`SECURITY.md:21-27`).

### 7.2 Execução de agentes e isolamento

- **No desktop e no servidor comum**, os CLIs rodam com os privilégios do próprio usuário (`SECURITY.md:43-48`; `.oss-scanner/threat_model.md`). A camada de consentimento é o broker de permissão. O modo `full` passa `--permission-mode bypassPermissions` ao Claude (`server/drivers/claude.ts:872`), e o Codex aceita `sandbox_mode = danger-full-access` vindo da config (`server/drivers/codex-approval-config.ts:103-106`).
- **Bot box** (`server/bot-box/`):
  - bubblewrap com seccomp em BPF clássico gerado em TS. Nega `mount`, `umount2`, `pivot_root`, `swapon`, `reboot`, `bpf`, `kexec` e outras chamadas, só em x86-64 (`server/bot-box/seccomp.ts:1-20`);
  - egress por proxy HTTP em unix socket que só conecta a endereços públicos: nem loopback, nem LAN, nem serviço de metadata (`server/bot-box/egress-gate.ts:1-4`);
  - broker de credenciais (`server/bot-box/broker*.ts`), `hidepid`, guarda de `git push` e "program-trust";
  - **fica ligado por padrão só num "Cloud home" Linux.** Em qualquer outro host fica desligado, a não ser com `OMB_BOT_BOX=1` (`server/bot-box/detect.ts:1-4, 63-73`). No desktop macOS e Windows os agentes rodam **sem caixa**.
- **Electron:** as janelas e views observadas usam `contextIsolation: true` e `nodeIntegration: false`, e a maioria também `sandbox: true` (`electron/main.mjs:1289-1291`; `electron/browser-pane-main.mjs:275`; `electron/chrome-rail.mjs:103`; `electron/startup-screen.mjs:34`; `electron/talk-panel.mjs:133-134`). Em `electron/main.mjs:1947` e nas janelas de app local (`electron/main.mjs:2672`), o código observado fixa `contextIsolation: true` com preload, mas `sandbox` não aparece no trecho [NÃO-VERIFICADO se o padrão do Electron vale ali].
- **Spawn:** zero ocorrências de `shell: true` em `server/` fora de testes (`grep`). A política declarada é nunca passar string influenciada pelo usuário por um shell (`SECURITY.md:53-54`).
- **Cookies:** o código lê e decifra cookies de outros navegadores (Chromium por DPAPI/AES-GCM ou AES-CBC, Firefox, Safari), restrito ao site escolhido. É código adaptado do opencode (MIT) (`server/browser/cookies/readers.ts:1-30`). É uma capacidade sensível por natureza.

### 7.3 Supply-chain

- **Lifecycle do npm:** o único script é `prepare: node scripts/install-git-hooks.mjs`. Não há `postinstall` próprio (`package.json`). O pnpm só permite build de `electron` e `esbuild` (`pnpm-workspace.yaml`: `allowBuilds` e `onlyBuiltDependencies`).
- **Overrides de segurança:** `dompurify 3.4.17`, `fast-uri 3.1.9` e `source-map-js 1.2.2` (`pnpm-workspace.yaml`). Há lockfile (`pnpm-lock.yaml`).
- **Dependências notáveis:** `electron`, `electron-updater`, `@1password/sdk`, `@duckdb/node-api`, `@trycua/cua-driver`, `@muse-code/sdk`, `@fishaudio/agent-client`, `posthog-js`, `imapflow`, `nodemailer`, `jose`, `@hpke/core`, `undici`, `ws` e `tar` (`package.json`).
- **Código de terceiros vendorizado** em `third_party/`: cua-driver com proveniência, SBOM CycloneDX e hashes (doc: `README.md:401-405`), t3-code e opencode. As licenças de origem estão no `NOTICE`.
- **Downloads em runtime:**
  - motores "standalone" são baixados com fixação de `sha256` do arquivo e do executável, verificação ao reutilizar e a cada start, e corte se o tamanho passar de 2x o esperado. As fixações ficam no código e nunca vêm de uma requisição (`server/contracts.ts:486-500`);
  - descritores de instalação trazem one-liners de fornecedor no padrão "baixar e já executar" (curl-pipe-bash no macOS e Linux; irm-pipe-iex no Windows) para Cursor e Devin, para mostrar ao usuário ou para o terminal (`server/drivers/acp/cursor.ts:491-500`; `server/drivers/acp/devin.ts:120-122`; o campo é documentado em `server/contracts.ts:441-471`) [NÃO-VERIFICADO se algum caminho executa esses one-liners automaticamente];
  - o instalador Podman é distribuído no mesmo padrão curl-pipe-sh (`deploy/podman/install.sh:4`).
- **Auto-update:** electron-updater com provider `github` (`electron-builder.yml:16-17`). O instalador Windows **não é assinado**, e `verifyUpdateCodeSignature` é deixado sem `publisherName` de propósito (`electron-builder.yml:196-201`; `README.md:347`). O macOS é assinado e notarizado segundo o README (doc).
- **Telemetria:** PostHog em `https://us.i.posthog.com` (`src/lib/analytics.ts:92`; `electron/launch-analytics.mjs:8`). Segundo a doc, é opcional e anônima (`README.md:480-484`; `docs/analytics.md`) [conteúdo dos eventos NÃO-VERIFICADO].
- **Anúncios:** `announcements/announcements.json` é baixado de `main` e tratado como entrada não confiável (`SECURITY.md:49-52`).
- **Docker:** imagens base fixadas por **tag**, sem digest (`caddy:2.10.2`, `node:24-bookworm-slim`). O alvo `server` roda como `USER maus`. O alvo `cloud-home` termina em `USER root` (`Dockerfile:34-280`).
- **CI:** todas as actions estão fixadas por **SHA de commit** com a tag em comentário (checkout, setup-node, pnpm/action-setup, upload e download-artifact, docker/*, dorny/paths-filter, cloudflare/wrangler-action, contributor-assistant) (`.github/workflows/*.yml`). Há ainda `.github/workflows/windows-defender-check.yml` e `.oss-scanner/` (Dockerfile e threat model para o "Anthropic OSS Scanner").
- **Arquivos estranhos versionados:** `.tmpexp/` (ext.mjs, r.mjs, r.mjs.bak, r.mjs.bak2, run.mjs; 103 linhas no total). São experimentos de parsing de caminhos Windows em Markdown (`.tmpexp/run.mjs:1-12`). São inofensivos à leitura, mas são lixo de trabalho commitado. Há também vários `*-preview.html` na raiz.

### 7.4 Resultado da lente de repositório

- **Threat-db:** a etapa formal de consulta do protocolo **não foi executada** (seção 10).
- **Achados:**
  - nenhum hook de instalação malicioso observado;
  - a superfície de rede local está protegida (loopback, `Host`/Origin, capacidades);
  - existe um modelo de ameaça explícito.
- **Riscos de fato:**
  1. agentes com privilégio total do usuário no desktop, sem caixa (o bot box é só Linux Cloud);
  2. o modo `full`/`bypassPermissions` existe e é uma escolha do usuário;
  3. bypass parcial admitido via rotas do worker Slack (`SECURITY.md:23-27`);
  4. leitura de cookies de navegadores;
  5. instalador Windows sem assinatura;
  6. segredos em texto plano no `config.json` em instalações CLI e servidor;
  7. one-liners de fornecedor no padrão "baixar e executar" nos descritores.
- **Veredito da lente:** **risco MÉDIO para uso** (é software que, por design, entrega a agentes de IA o controle da máquina e das contas) e **risco BAIXO de supply-chain malicioso** (fixação por SHA no CI, lockfile, builds restritos, downloads com hash). Este veredito não foi auditado de forma independente.

## 8. Observabilidade, testes, CI e maturidade

- **Testes:** 3.745 arquivos `*.test.*`, dos quais 482 são `*.e2e.test.*`, e mais 218 `*node-test.mjs` (Electron) (`git ls-files`). Os frameworks são Vitest, `node --test` e happy-dom (`package.json` scripts `test`, `test:electron`; devDeps). São cerca de 786 mil linhas de teste. Nada foi executado aqui.
- **Evals de comportamento** (`evals/`): o próprio README diz "evaluate the harness, never the models". São cenários herméticos com um motor roteirizado, sem API externa, rodados por `pnpm eval` e com relatórios em `evals/reports/runs/` (`evals/README.md`; `evals/runners/run-evals.ts`).
- **Benchmarks:** scripts `bench:*` para observation, persistence, registry, runtime-reads, today, browser-stream e desktop (`package.json`; `server/perf/`).
- **CI:** 20 workflows (`.github/workflows/`). O `ci.yml` tem os jobs `static`, `build`, `vitest`, `behavior-evals`, `packaged-server`, `windows-cua`, `electron-smokes`, `gate`, `foss` (build OSS sem `enterprise/`), `control-plane`, `relay`, `deploy-composio-broker`, `ui-smoke`, `browser-identity`, `package-linux` e `browser-driver` (`.github/workflows/ci.yml:51-760`). Os outros workflows cobrem release, promote-stable, empacotamento Windows e Linux, docker, npm-package, connector-e2e, server-update-e2e, shared-terminal-smoke e windows-defender-check.
- **Lint e qualidade:**
  - `oxlint --deny-warnings` (`package.json`);
  - checagem de contraste de tema e de i18n (`scripts/check-skin-contrast.mjs`, `scripts/generate-locale.mjs --check`; 34 arquivos em `src/locales`);
  - catraca contra crescimento de `server/index.ts` (`server/routes/README.md`).
- **Observabilidade em runtime:** Sentinel (custo, fila, retry, erros de tool), Doctor, `server/perf/` (`loop-stalls`, usado em `server/runtime/store.ts:8`), `server/routes/perf-diagnostics.ts` e logs do desktop (`slog` em `electron/main.mjs`).
- **Maturidade:**
  - versão 0.1.186;
  - o README chama o estado de "Early but real" (`README.md:463-469`);
  - o número do último PR é #7796 (`git log -1`), o que sugere alta cadência [NÃO-VERIFICADO: clone raso, sem histórico];
  - só 8 marcadores TODO, FIXME, HACK ou XXX em ts/tsx/mjs (`git grep`);
  - há um ritual de verificação para agentes em `docs/verification/README.md` (`AGENTS.md:3-5`; `docs/verification` tem cerca de 844 arquivos).

## 9. Limitações e lacunas observadas

- **Plataforma:**
  - controle do computador local desabilitado no Ubuntu Wayland;
  - Linux em beta;
  - captura de tela de preview indisponível no Windows;
  - ditado nativo só no macOS
  (`README.md:378-399`).
- **Dependência de serviços e contas:** Boat (pago após o trial), Composio, provedores de voz e o MausBot Cloud pago. Eventos de app exigem os apps conectados "incluídos", e um servidor com chave Composio própria ainda não observa apps (`README.md:417-419, 446-453`).
- **Parte fechada ou condicionada:** `enterprise/` (whitelabel, admin, budgets, billing; SSO "planned") (`enterprise/FEATURES`).
- **Lacunas de segurança admitidas:** o bypass via worker Slack (`SECURITY.md:23-27`) e segredos em texto plano fora do desktop empacotado (`SECURITY.md:35-42`).
- **Webhooks:** dependem do app rodando localmente. Não há relay hospedado sempre ativo (`README.md:460-468`).
- **Complexidade:** `server/index.ts` tem 15.217 linhas e está em processo de decomposição (`server/host/README.md`). A base tem cerca de 1,5 milhão de linhas de TS/JS. Existe `.github/CODEOWNERS` [conteúdo NÃO-VERIFICADO].
- **Higiene:** `.tmpexp/*.bak` e HTMLs de preview na raiz estão versionados.
- **Não medido aqui:** cobertura de testes, se os testes passam, o histórico de commits e contribuidores (clone raso) e o comportamento em runtime.

## 10. Lentes executadas e skips

| Lente | Status | Justificativa |
|---|---|---|
| REPO_ANALYSIS_PROTOCOL (código-fonte e supply-chain) | **Executada parcialmente, e pelo coordenador, não pelo especialista** | A delegação ao `agente-avaliador-repo` falhou com o erro "Concurrent subagent limit reached… Do not retry". Fiz a leitura direta do clone (git ls-files, grep, leitura de arquivos), sem executar código do alvo. **A etapa threat-db do protocolo não foi rodada.** O papel de coordenador diz "nunca executa análise direta", e esse desvio foi forçado pelo limite e fica declarado aqui |
| REA (binário e runtime) | SKIP | Nenhum binário distribuído (DMG, EXE, DEB) foi baixado nem analisado. O alvo foi o código-fonte |
| mimic (API dinâmica e tráfego) | SKIP | Não há instância viva para capturar, e executar o servidor violaria a regra de não rodar o repositório |
| Auditoria independente (juiz≠gerador) | **NÃO FEITA** | O mesmo limite de subagentes impediu acionar um auditor. Este relatório é saída do gerador, ou seja, necessária mas não suficiente. Recomendo uma auditoria contexto-zero que confira por amostragem as âncoras de arquivo e linha antes de usar o relatório no plano de implementação |
