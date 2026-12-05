# Paperclip (paperclipai/paperclip): descrição factual

- **Alvo:** github.com/paperclipai/paperclip
- **Commit analisado:** `629281b1e8a4bae014d682a99aa6cd790508414d` (2026-11-28)
- **Data da análise:** 2026-11-29
- **Método:** leitura do clone local, sem executar código do repositório (sem instalar dependências, sem rodar scripts).
- **Caminhos:** todos são relativos à raiz do clone.
- **Pendências:** o que não foi conferido está marcado como **[NÃO-VERIFICADO]**.
- **Escopo:** documento descritivo. Não compara o Paperclip com nenhum outro sistema.

## 1. Identificação

| Campo | Valor | Fonte |
|---|---|---|
| Repositório | paperclipai/paperclip | — |
| Commit | 629281b1 (HEAD 2026-11-28, autor "Dotta") | `git log -1` |
| Licença | MIT, "Copyright (c) 2025 Paperclip AI" | `LICENSE`; também `packages/paperclip-runner/runner/Cargo.toml` |
| Monorepo | pnpm@9.15.4 + turbo 2.11.10 | `package.json`, `pnpm-workspace.yaml`, `turbo.json` |
| Node exigido | `>=24.11.0` (`.nvmrc` = 24) | `package.json` (engines) |
| Versão de cli e server | 0.3.1 | `cli/package.json`, `server/package.json` |
| Arquivos rastreados | 16.865 | `git ls-files` |

**Arquivos por extensão:**

| Extensão | Arquivos |
|---|---|
| ts | 10.512 |
| tsx | 1.849 |
| md | 1.319 |
| json | 885 |
| mjs | 804 |
| sql | 513 |
| rs | 122 |
| yaml/yml | 124 |
| sh | 59 |
| py | 40 |

**Linhas aproximadas** (contagem de linhas com git grep):

| Linguagem | Linhas |
|---|---|
| ts | ~2,79M |
| tsx | ~503k |
| md | ~305k |
| mjs | ~139k |
| rs | ~120k |
| sql | ~17k |
| py | ~9k |

**Onde ficam as linguagens secundárias:**
- Rust: concentrado em `packages/paperclip-runner/runner`.
- Python: espalhado em `server/src`, `tests/runner-e2e` e outras pastas.

**Clone raso:** o repositório tem 1 commit (`git rev-parse --is-shallow-repository` = true). Histórico, número de contribuidores e estrelas: **[NÃO-VERIFICADO]**.

## 2. Propósito e público

**Definição** (`README.md`): "Node.js server and React UI that orchestrates a team of AI agents to run a business". O próprio README resume com "If OpenClaw is an employee, Paperclip is the company".

**Modelo de empresa:** metas, organograma, orçamentos, governança e aprovações.

**Agentes:** são CLIs e serviços de terceiros, "hired" por heartbeat:
- Claude Code, Codex, Cursor
- Gemini, OpenCode, Pi
- Hermes, Grok, Kimi, OpenClaw

**Pilares declarados no README:**
- Agentic Task Manager
- Org Chart
- Agent Training
- Agentic OS

**Público:** operadores que coordenam muitos agentes continuamente e precisam de controle de custo e auditoria. O README cita uma lista de espera para "Paperclip Cloud".

**Deploy atual declarado:** "single-tenant, self-hosted, single-node" (`doc/plugins/PLUGIN_SPEC.md` L15-19).

## 3. Arquitetura e stack

### Pacotes do workspace

O workspace está definido em `pnpm-workspace.yaml` e reúne `packages/*`, `packages/adapters/*`, `packages/plugins/*`, `server`, `ui` e `cli`. Ficam de fora:
- `packages/plugins/sandbox-providers/**`
- um exemplo de plugin

| Camada | Pacote | Stack ou papel | Fonte |
|---|---|---|---|
| Servidor | `@paperclipai/server` | Ver lista abaixo da tabela | `server/package.json`, `server/src/app.ts:530` |
| UI | `@paperclipai/ui` | React 19, Vite 8, react-router 7, TanStack Query 5, Tailwind 4, Storybook | `ui/package.json` |
| CLI | `paperclipai` (npm) | Comandos de operação | `cli/package.json`, `cli/src/commands/` |
| Banco | `packages/db` | Schema drizzle e migrações | `packages/db/drizzle.config.ts` |
| Contrato de adapter | `packages/adapter-utils` | `ServerAdapterModule` e `AdapterExecutionResult` | `packages/adapter-utils/src/types.ts:102-130, 508+` |
| Adapters | `packages/adapters/*` | 12 adapters (lista abaixo da tabela) | `packages/adapters/` |
| MCP | `@paperclipai/mcp-server` | Cliente MCP (stdio) sobre a REST | `packages/mcp-server/` |
| Runner nativo | `packages/paperclip-runner` | Produção em Rust; TS como referência e oráculo | `packages/paperclip-runner/README.md` |
| Plugins | `@paperclipai/plugin-sdk` | SDK de plugin e scaffolder `create-paperclip-plugin` | `packages/plugins/sdk/src` |
| Outros | Ver lista abaixo da tabela | — | `packages/` |

**Stack do servidor:**
- HTTP: Express ^5.1
- Banco: drizzle-orm ^0.45 sobre `postgres` ^3.4, com embedded-postgres ^18.1.0-beta.16
- Autenticação e validação: better-auth 1.7.16, zod 4
- Rede, log e arquivos: ws, pino, multer, @aws-sdk/client-s3
- Observabilidade: OpenTelemetry, Sentry

**Os 12 adapters:**
- claude-local, codex-local
- cursor-local, cursor-cloud
- gemini-local, grok-local, kimi-local
- opencode-local, pi-local
- hermes, hermes-gateway, openclaw-gateway

**Outros pacotes:**
- `paperclip-eval-kernel`
- `skills-catalog`, `teams-catalog`
- `tailscale-https-broker`
- `shared` (telemetria e tipos)
- `google-sheets-mcp-server`, `kv-demo-mcp-server`

**Tamanho do servidor:**
- 135 arquivos em `server/src/routes`
- 1.376 arquivos em `server/src/services`
- ~1.164 registros `router.get/post/put/patch/delete`
- `server/src/services/heartbeat.ts` sozinho tem 4.903 linhas

### Fluxo de dados de uma execução de agente

1. **Disparo.** A entrada é `heartbeatService().invoke(agentId, source)`, que chama `trackWakeup` (`server/src/services/heartbeat.ts:4608-4626`).
   - `source` aceita quatro valores: `timer`, `assignment`, `on_demand` e `automation`.
   - O mesmo serviço tem `tickTimers`, `resumeQueuedRuns` e `cancelRun` (L4815-4861).
2. **Fila e admissão.** Ficam em `server/src/services/heartbeat/{queue,run-admission,run-slot-admission,scheduling}.ts`. O orçamento é checado em `services/budget-admission-controls.ts`.
3. **Preparação.** `heartbeat/run-preparation.ts` e `workspace-preparation.ts`.
4. **Execução.** `heartbeat/runtime-execution.ts:899` chama `adapter.execute(ctx)`.
   - O retorno traz `exitCode`, `signal`, `timedOut`, `usage`, `usageByModel` e `costUsd` (`packages/adapter-utils/src/types.ts:102-130`).
   - Exemplo: o claude-local executa `claude --print --output-format stream-json --verbose`, com `--resume`, a flag de pular permissões (ver §7), `--model`, `--effort` e `--max-turns` opcionais (`packages/adapters/claude-local/src/server/execute.ts:881-895`).
5. **Fechamento.** `heartbeat/run-completion.ts`, com a contabilidade de custo em `services/run-cost-accounting.ts`.
6. **Tempo real.** Os eventos vão para a UI por WebSocket (`server/src/realtime/live-events-ws.ts`).

## 4. Funcionalidades principais

Os itens seguem o `ROADMAP.md`, que marca 25 itens como entregues (✅), 2 como parciais (🟡) e 6 como planejados (⚪). Cada um está ancorado no código.

1. **Heartbeats e wakeups** por timer ou atribuição: `server/src/services/heartbeat.ts`, `heartbeat/timer-policy.ts`.
2. **Issues e tarefas** com checkout/release: `server/src/routes/issues.ts`, `routes/issues-checkout-wakeup.ts`.
3. **Metas, projetos e empresas:** `routes/goals.ts`, `routes/projects.ts`, `routes/companies.ts`.
4. **Organograma:** `routes/org-chart-svg.ts`.
5. **Aprovações e review gates:** `routes/approvals.ts`, `services/approvals.ts`.
6. **Orçamento e custos** com reserva e bloqueio: `services/budgets.ts`, `services/budget-reservations.ts`, `services/budget-enforcement-worker.ts`, `routes/costs.ts`.
7. **Rotinas agendadas** e webhooks públicos de rotina: `server/src/middleware/auth.ts:271`.
8. **Skills da empresa**, com política e catálogo: `routes/company-skills.ts`, `routes/company-skill-policy.ts`, `packages/skills-catalog`.
9. **Gateway MCP e MCP Apps**, com OAuth: `routes/mcp-apps.ts`, `routes/public-mcp.ts`, `app.ts:1155`.
10. **Segredos por agente** e redação de segredos nos logs de execução: `routes/secrets.ts`, `services/agent-secret-bindings.ts`, `services/run-secret-redaction.ts`.
11. **Canais de chat** (Slack, Discord, Telegram, Teams, GitHub): `routes/chat-channels.ts` e os patches `@chat-adapter/*` em `patches/`.
12. **Log de atividade:** `routes/activity.ts`.
13. **Recuperação de runs interrompidos:** `heartbeat/recovery.ts`, `services/recovery/work.ts`.
14. **Ambientes e sandboxes remotos:** `routes/environments.ts`, com 9 provedores em `packages/plugins/sandbox-providers/` (boxd, cloudflare, createos, daytona, e2b, exe-dev, kubernetes, modal, novita).
15. **Backup do banco:** `routes/instance-database-backups.ts`, `packages/db/src/backup-lib.ts`.
16. **Prevenção de prompt injection:** `routes/prompt-injection-prevention.ts`, `services/prompt-injection-prevention.ts`. O conteúdo está **[NÃO-VERIFICADO]**.
17. **Import e export de empresas:** `routes/company-import-paths.ts`.
18. **Chat com agentes:** `routes/board-chat.ts`, `routes/agent-chat-messages.ts`.
19. **OpenAPI e llms:** `routes/openapi.ts`, `routes/llms.ts`.

## 5. Extensão, integrações e APIs expostas

### Adapters

Cada adapter implementa `ServerAdapterModule` (`packages/adapter-utils/src/types.ts:508+`). Métodos do contrato:
- `execute`, `testEnvironment`
- `listSkills`, `syncSkills`
- `sessionCodec`, `getQuotaWindows`
- `detectModel`, `getConfigSchema`, `onHireApproved`

O guia de autoria está em `packages/adapters/AUTHORING.md`.

### Plugins

- **SDK:** `packages/plugins/sdk/src` (`define-plugin.ts`, `protocol.ts`, `worker-rpc-host.ts`, `workspace-provider.ts`, `ui/`).
- **Processo separado:** cada worker de plugin roda em processo próprio, via `fork()` (`server/src/services/plugin-worker-manager.ts:26, 3112`).
- **Capabilities:** as chamadas RPC ao host passam por capabilities (`doc/plugins/PLUGIN_SPEC.md` §5.7).
- **UI não é fronteira de segurança:** a UI do plugin roda como JS same-origin, e o próprio spec diz "Treat plugin UI as trusted code" (`PLUGIN_SPEC.md:23-24`).
- **Instalação em runtime:** usa npm e o registry (`PLUGIN_SPEC.md:25-26`).
- **Plugins incluídos:** `plugin-llm-wiki`, `plugin-workspace-diff`, `paperclip-plugin-fake-sandbox`.

### Skills

- 9 em `skills/`: agentmail, complain, paperclip, paperclip-board, paperclip-converting-plans-to-tasks, paperclip-create-agent, para-memory-files, slack, suggestion-box.
- Outras em `.agents/skills/`.

### MCP server

- Fica em `packages/mcp-server`, com transporte stdio (`src/stdio.ts`).
- Autentica com `PAPERCLIP_API_KEY`.
- Expõe 42 ferramentas `paperclip*` (`src/tools.ts`), por exemplo `paperclipCreateIssue`, `paperclipCheckoutIssue`, `paperclipApprovalDecision` e `paperclipApiRequest`.

### REST

- `/api` (`server/src/app.ts:532-586`).
- Gateways MCP em `/mcp/gateways/gw_<hex32>` (`server/src/middleware/auth.ts:273`).

### WebSocket

- `server/src/realtime/live-events-ws.ts`
- `plugin-api-ws.ts`
- `runner-prp-ws.ts` (protocolo PRP do runner)
- `environment-custom-image-terminal-ws.ts`

### CLI

Comandos em `cli/src/commands/`:
- Instalação e configuração: onboard, configure, doctor, env, install, uninstall, update, auth-bootstrap-ceo
- Execução: heartbeat-run, run, routines, test-drive
- Integrações e serviços: mcp, service, channels, managed-agent
- Manutenção: worktree, db-backup

### Integrações externas observadas

- **CLIs dos provedores:** claude, codex, cursor, gemini e outros.
- **Sandboxes pagos:** Daytona, E2B, Modal, Cloudflare e outros.
- **AWS:** S3, Secrets Manager, Bedrock AgentCore (citado no runner Rust).
- **Telemetria e erros:** PostHog e Sentry.
- **Rede:** Tailscale.
- **Chat:** Slack, Discord, Telegram, Teams, GitHub.

## 6. Estado, persistência e memória

**Banco:**
- PostgreSQL via drizzle, com `DATABASE_URL` (`packages/db/drizzle.config.ts`).
- Por padrão o servidor sobe um Postgres embutido (`server/src/embedded-postgres-supervisor.ts`).

**Migrações:**
- 509 arquivos `.sql` em `packages/db/src/migrations`, de `0000_mature_masked_marvel.sql` a `0510_clear_speedball.sql`.
- O schema declara 112 `pgTable` distintos em `packages/db/src`.
- Dois guardas de higiene: `packages/db/src/check-migration-safety.ts` e `check-migration-numbering.ts`.

**Arquivos:** disco local ou S3, com suporte a multipart (`server/src/storage/{local-disk-provider,s3-provider,s3-multipart,file-crypto-pool}.ts`).

**Segredos:**
- Provedores em `server/src/secrets/`: local criptografado, AWS Secrets Manager e stubs externos.
- A chave mestra vem de `PAPERCLIP_SECRETS_MASTER_KEY_FILE` (`server/src/config.ts:435`).
- Com `deploymentMode = "authenticated"`, o `strictMode` fica ligado por padrão (`config.ts:196`).
- O conteúdo de `server/src/secrets/*` está **[NÃO-VERIFICADO]**: a denylist de path local bloqueou a leitura, e o bloqueio foi respeitado.

**Memória de agente:**
- O `ROADMAP.md:117-119` marca memória como parcial (🟡).
- `doc/connections/MEMORY.md` descreve conexões experimentais (Mem0, Zep, Supermemory, Cognee, Honcho). Esse arquivo não foi lido: **[NÃO-VERIFICADO]**.
- `plugin-llm-wiki` está em alfa e guarda dados em arquivos `raw/` e `wiki/`, além de um namespace próprio no banco.
- A skill `skills/para-memory-files` guarda memória em arquivos sob `$AGENT_HOME`.

## 7. Segurança, isolamento e supply-chain

### Autenticação e modos de deploy

- **Modo padrão:** `deploymentMode = "local_trusted"` (`server/src/config-file.ts:79`, conferido), com host padrão `127.0.0.1` (`config.ts:212`).
- **Sem login local:** em `local_trusted`, toda requisição recebe o ator `local-board` com `isInstanceAdmin: true` e `source: "local_implicit"` (`server/src/middleware/auth.ts:277-290`, conferido).
- **Modo `authenticated`:** usa better-auth (`server/src/auth/better-auth.ts`).
- **Imagem Docker:** já define `PAPERCLIP_DEPLOYMENT_MODE=authenticated` com exposição `private` (`Dockerfile`).
- **Agentes:** autenticam por JWT HS256 (`server/src/agent-auth-jwt.ts:26`).
- **Guardas em `server/src/middleware/`:**
  - `board-mutation-guard`
  - `private-hostname-guard`
  - `local-agent-process-boundary`
  - `redact-sensitive`
  - `http-log-redaction`
- **Autorização por rota:** vários arquivos `routes/*authz*`.

### Isolamento das execuções

Por padrão, os adapters locais desligam a sandbox e as aprovações do próprio CLI:

| Adapter | Padrão | Flag resultante | Fonte |
|---|---|---|---|
| claude-local | `asBoolean(config.dangerouslySkipPermissions, true)` | flag de pular permissões do Claude CLI | `packages/adapters/claude-local/src/server/execute.ts:449` (conferido), `permissions.ts:11-12` |
| codex-local | `DEFAULT_CODEX_LOCAL_BYPASS_APPROVALS_AND_SANDBOX = true` | flag de bypass de aprovações e sandbox do Codex CLI | `packages/adapters/codex-local/src/index.ts:20` (conferido), `server/codex-args.ts:61` |
| cursor-local | sempre ligado | `--yolo` | `packages/adapters/cursor-local/.../execute.ts:608` |
| hermes | sempre ligado | `--yolo` | `packages/adapters/hermes/.../execute.ts:492` |
| gemini (Docker) | — | `GEMINI_SANDBOX=false` | `Dockerfile` |

- **Fallback do codex:** só se o operador desligar o bypass ele passa a usar `sandbox_mode="workspace-write"`.
- **Isolamento real:** depende de um sandbox provider remoto. `packages/plugins/sandbox-providers/SANDBOX-REQUIREMENTS.md` trata a sandbox como não confiável e protege só dois poderes: escrever arquivos no host (pela sincronização de saída) e chamar a API (pela bridge HTTP). O mesmo documento avisa que "A local run has a different boundary".

### Credenciais do usuário (lidas por design)

- `packages/adapters/claude-local/src/server/quota.ts` lê o token do Claude em `~/.claude` ou no Keychain do macOS. A única URL do arquivo é `https://api.anthropic.com/api/oauth/usage` (L275), usada para consultar cota.
- `packages/adapters/codex-local/src/server/codex-home.ts` faz symlink ou cópia de `~/.codex/auth.json` para o CODEX_HOME de cada agente (L13, L41).

### Telemetria

- **Ligada por padrão (opt-out)** (`packages/shared/src/telemetry/config.ts:71-85`, conferido). Desliga com qualquer um destes:
  - `PAPERCLIP_TELEMETRY_DISABLED=1`
  - `DO_NOT_TRACK=1`
  - execução em CI
  - `enabled:false` no arquivo de config
- **Transporte:** PostHog (`cli/src/telemetry.ts:56`). O host padrão está **[NÃO-VERIFICADO]**. `us.i.posthog.com` aparece em `server/src/services/cloud-posthog-config.ts`.
- **Sentry:** só liga se houver variável `SENTRY_DSN*` (`server/src/sentry-dsn.ts`).

### `SECURITY.md`

Só orienta a reportar por GitHub Security Advisory. Não traz política técnica.

### Dockerfile

- Build multi-stage. O estágio runner usa `node:24.22.3-bookworm`, fixado por digest sha256.
- Baixa o Tailscale 1.104.5 conferindo sha256 por arquitetura.
- Instala as dependências com lockfile congelado e scripts de ciclo de vida desligados (`--frozen-lockfile`, `--ignore-scripts`).
- Usa `tini` como PID 1.
- `EXPOSE 3100`.
- A forense marcou `docker/agent-runtime/Dockerfile.base` com o padrão "download e execução por pipe para shell". O arquivo não foi lido: **[NÃO-VERIFICADO]**.

### Script postinstall

O `package.json` roda `node scripts/link-plugin-dev-sdk.mjs` no postinstall. O script:
- cria o symlink `node_modules/@paperclipai/plugin-sdk` apontando para `packages/plugins/sdk` nos plugins que ficam fora do workspace;
- usa só fs local, sem rede nem execução externa;
- segundo o comentário do próprio arquivo, fica fora do package.json dos plugins de propósito, para que os tarballs publicados não carreguem lifecycle script.

### Patches de dependências

- **Volume:** `patches/` tem 13 arquivos e 8.804 linhas.
- **Ligados em `pnpm.patchedDependencies` (11):**
  - embedded-postgres, postgres (altera `dist`, inclusive `postgres/src/connection.js`)
  - acpx, claude-agent-acp, codex-acp
  - 5× `@chat-adapter`, `@discordjs/ws`
- **Aplicado pelos scripts do runner:** `pi-acp@0.0.33.patch`, em `packages/paperclip-runner/scripts/materialize-pi-distribution.mjs`.
- **Aparentemente órfão:** `brace-expansion@5.0.9.patch` não tem referência em nenhum arquivo (`git grep`).

### Outros pontos de supply-chain

- **Overrides:** fixam `@openai/codex` 0.170.0 e `@anthropic-ai/claude-agent-sdk` 0.3.328 dentro dos pacotes ACP, além de `rollup >=4.59.0`, react e codemirror.
- **Lockfile:** `pnpm-lock.yaml` com 18.401 linhas.
- **`.npmrc`:** `auto-install-peers=false`.
- **Dependências notáveis:** embedded-postgres em versão beta, typescript ^7, vitest ^5.

### Resultado da lente REPO_ANALYSIS_PROTOCOL

- **threat-db** (`~/.claude/threat-db.yaml` v2.27.0): sem ocorrência de `paperclip`, `acpx`, `agentmail` ou `embedded-postgres`.
- **oss-forensics:** deu "NÃO CLONAR, cobertura parcial", com score 7170 e mais de 350 achados. A maioria fica em docs (`.md`, `doc/`, `maps/`).
  - Os achados em código triados (`quota.ts`, `codex-home.ts`, um comentário em `packages/adapter-utils/src/execution-target.ts:1134`, `.github/scripts/get-bot-token.mjs` que só chama `api.github.com`) têm finalidade legítima. Não há sinal de exfiltração.
  - Os outros ~314 achados não foram triados: **[NÃO-VERIFICADO]**.
- **Veredito:**
  - Não é malware.
  - **Instalar: não.** Pesam o plano de controle residente pesado (Postgres embutido, Node 24, workers de plugin), o bypass de sandbox por padrão, a ausência de login no modo local, a telemetria opt-out e a leitura de credenciais dos CLIs.
  - **Garimpo: só ideias, sem consumir código.** Peças candidatas:
    - o contrato `ServerAdapterModule` e `AdapterExecutionResult`;
    - a admissão de orçamento com reserva;
    - `SANDBOX-REQUIREMENTS.md`;
    - `check-migration-safety`;
    - o worker de plugin via fork com capabilities RPC.
  - **GPU local:** nenhum indício de uso.

## 8. Observabilidade, testes, CI e maturidade

### Observabilidade

- Logs com pino.
- OpenTelemetry em `server/src/instrumentation.ts`.
- Sentry opcional.
- `event-loop-stall-monitor.ts`.
- `routes/instance-server-metrics.ts` e `routes/agent-observability.ts`.

### Testes

- 4.726 arquivos `*.test` / `*.spec` (contagem conferida).
- vitest configurado na raiz (`vitest.config.ts`, `scripts/run-vitest-stable.mjs`).
- Playwright para e2e, storybook-visual, release-smoke e canary-onboarding.
- `tests/` tem 20 subpastas, entre elas e2e, runner-e2e, runner-acceptance, runner-recovery, restart-chaos, lifecycle-baseline e perf.
- Avaliações: `evals/promptfoo` (promptfoo@0.103.3) e `packages/paperclip-eval-kernel`.

### CI

`.github/workflows` tem 41 workflows (contagem conferida). Exemplos:
- PR e merge: pr, pr-trusted, merge-queue-checks
- Testes: e2e, runner-chaos-evals, runner-live-evals, runner-windows, macos-runner-runtime, crash-points
- Release: release, release-smoke, release-verify
- Visual e Docker: storybook-visual, docker*
- Contratos e lockfile: sentry-contract, refresh-lockfile

Há também `dependabot.yml` e `CODEOWNERS`.

### Release

- Scripts `scripts/release.sh` (canary e stable) e `scripts/rollback-latest.sh`.
- `releases/` tem 35 notas. A mais recente é `v2026.916.1.md`, depois de `v0.2.7` e `v0.3.0`: o versionamento passou de semver para CalVer.

### Maturidade

- O HEAD é de 2026-11-28, então há atividade recente.
- O tamanho e a cadência apontam para um projeto grande e em mudança rápida: 509 migrações, 41 workflows e cerca de 3,4M de linhas ts/tsx.
- Histórico e número de contribuidores: **[NÃO-VERIFICADO]** (clone raso).

## 9. Limitações e lacunas observadas

### Partes experimentais e incompletas

- Protótipos: `prototype:dot` (`package.json`, `scripts/dot-runner-demo.ts`, `doc/dot-runner-prototype.md`) e `doc/experimental/issue-worktree-support.md`.
- 29 arquivos de rotas citam "experimental" (`routes/experimental-api-*.ts`).
- Memória está como parcial (🟡) e LLM Wiki em alfa.
- Os sandbox providers ficam fora do workspace.

### Limites declarados pelo próprio projeto (`doc/plugins/PLUGIN_SPEC.md:15-30`)

- single-tenant e single-node;
- a UI de plugin não é fronteira de segurança;
- a instalação dinâmica de plugin não está pronta para cloud ou ambientes efêmeros;
- a instalação depende de npm e do registry.

### Postura insegura por padrão no modo local

Ver §7:
- admin implícito;
- bypass de sandbox e de aprovações;
- telemetria opt-out.

### Dependências externas

- CLIs e contas dos provedores de modelo;
- sandboxes pagos;
- AWS;
- PostHog;
- `npx` em tempo de teste (mintlify, promptfoo, playwright).

### Complexidade

- `server/src/services/heartbeat.ts` tem 4.903 linhas.
- Há mais de 1.376 arquivos de serviço e 509 migrações.
- Só 21 marcadores TODO/FIXME/HACK/XXX em ts/tsx/rs/mjs, contagem baixa para esse volume.

### Pendências desta análise

- `server/src/secrets/*` não lido (denylist).
- Conteúdo de `prompt-injection-prevention` não lido.
- Host padrão da telemetria não confirmado.
- `doc/connections/MEMORY.md` e `docker/agent-runtime/Dockerfile.base` não lidos.
- ~314 achados da forense não triados.
- Nome do pacote npm `paperclipai` / `@paperclipai/*` não conferido contra o repo (sem `npm view`).
- Histórico git indisponível (clone raso).

## 10. Lentes executadas e skips

| Lente | Status | Justificativa e prova |
|---|---|---|
| REPO_ANALYSIS_PROTOCOL (agente-avaliador-repo) | **Executada** | Leitura do clone, threat-db, `oss-forensics.mjs` (somente leitura) e triagem manual dos achados em código. Nenhum código do repo foi executado. |
| REA (reverse-engineer-anything) | **SKIP** | Não há binário distribuído no escopo. O alvo é código-fonte, e o Rust do runner está em fonte (`packages/paperclip-runner/runner`). |
| mimic (API dinâmica e tráfego) | **SKIP** | Não há instância viva para capturar, e a regra era não executar o repo. As APIs foram descritas a partir das rotas (`server/src/routes`, `app.ts:532-586`). |

**Conferência do coordenador:** as afirmações abaixo foram reconferidas no clone com comandos de leitura.

| Afirmação | Fonte |
|---|---|
| Licença MIT | `LICENSE` |
| `engines.node >=24.11.0` | `package.json` |
| Padrão `dangerouslySkipPermissions = true` | `claude-local/src/server/execute.ts:449` |
| Bypass por padrão no codex-local | `codex-local/src/index.ts:20` |
| Ator `local_trusted` com `isInstanceAdmin` | `middleware/auth.ts:277-290` |
| Padrão `local_trusted` | `config-file.ts:79` |
| Telemetria opt-out | `telemetry/config.ts:71-85` |
| 509 migrações `.sql` | `packages/db/src/migrations` |
| 41 workflows | `.github/workflows` |
| 4.726 arquivos de teste | `git ls-files` |

As demais afirmações vêm do relatório da lente e não foram reconferidas uma a uma.
