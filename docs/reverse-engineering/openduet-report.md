# OpenDuet: engenharia reversa factual

| campo | valor |
|---|---|
| Alvo | github.com/CopilotKit/OpenDuet, commit `55f1ef113584e748bc2abb7c0d8d97753e9748db` (2026-11-24) |
| Método | leitura do clone local, sem executar código, instalar dependências ou rodar scripts do repo |
| Lente executada | REPO_ANALYSIS_PROTOCOL, delegada ao `agente-avaliador-repo` |
| Conferência | o coordenador reconferiu 8 afirmações centrais contra o clone (ver §10) |
| Convenção | caminhos relativos à raiz do clone; `[NÃO-VERIFICADO]` = não conferido |

> **Aviso de status:** o próprio repositório se declara descontinuado.
>
> - `README.md:12` traz o badge "no longer maintained".
> - `README.md:21` diz que o OpenDuet "is no longer maintained" e foi fundido ao OpenBot como skin (código em https://github.com/CopilotKit/OpenBot).
> - O código real está vendorizado em `openbot/`.

## 1. Identificação

- **Licença:** MIT, "Copyright (c) 2026 CopilotKit" (`LICENSE`).
- **Raiz:** é uma casca. `package.json` define "openduet" 0.1.0, que aponta para `openbot/`. Lá, `openbot/package.json` define "openbot" 0.2.0, com workspaces bun `app`, `server`, `worker`, `shared` e `toolkit`.
- **Tamanho:** 2.367 arquivos rastreados (`git ls-files`).

**Linhas por linguagem** (`wc -l`):

| linguagem | linhas |
|---|---|
| TypeScript (.ts) | ~385k |
| TSX | ~125k |
| Rust | ~43k |
| Markdown | ~12k |
| Python (62 arquivos) | ~9k |
| YAML | ~5,6k |
| SQL | ~1,9k |

**Linhas por pacote** (código):

| pacote | linhas |
|---|---|
| `openbot/server` | ~304k |
| `openbot/app` | ~157k |
| `openbot/desktop` | ~51k |
| `openbot/agent-computer` | ~16k |
| `openbot/scripts` | ~8k |
| `openbot/shared` | ~5k |
| `openbot/toolkit` | ~4k |
| harnesses `agent-*`, `mobile`, `supervisor` | 0,3k a 2,5k cada |

**Histórico:** só 1 commit (squash), com 1 autor (`git rev-list --count HEAD` = 1). Idade real e número de contribuidores ficam `[NÃO-VERIFICADO]`.

## 2. Propósito e público

**O que o README alega** (`README.md`, seção em `<details>`):
- É um "proactive agent" self-hosted.
- Faz brief matinal e triagem de Gmail e Calendar.
- Cada agente tem um "computer" próprio: browser, `/workspace` e shell.
- Pede aprovação antes de agir.
- Senhas ficam em caixa mascarada.
- A mensagem que sai é checada contra dado sensível.

**O que o código confirma:**
- O módulo do produto existe em `openbot/server/src/openduet/`: `brief.ts`, `triage.ts`, `tasks.ts`, `pages.ts`, `replies.ts`, `channels.ts` e `setup.ts`.
- O pacote de tenant fica em `openbot/examples/openduet/`: `agents.yaml`, `brand.yaml`, `channels.yaml`, `knowledge.yaml`, `model.yaml` e `skills.yaml`.
- O `model.yaml` define provider openai, `default_model: gpt-5.6-terra` e `credential_secret_ref: openai-api-key`.

**Divergência entre README e código:** o README diz que um número de cartão ou um dado de saúde não sai. O código contradiz em parte:
- `openbot/server/src/plugins/content-governance.ts:1-8` diz "This deliberately detects credentials, not general PII".
- O que existe sobre pagamento é um regex de *intenção de pagamento* no gate de aprovação (`openbot/server/src/approvals/policy.ts:106`), não uma varredura de conteúdo.
- Não foi achado nenhum filtro de PII ou de saúde na saída. Esse filtro fica `[NÃO-VERIFICADO]`, com evidência contrária.

**Público:** quem quer hospedar o próprio agente. Há recursos de empresa: SSO, SCIM, RBAC e chart Helm (`openbot/charts/openbot`).

## 3. Arquitetura e stack

**Serviços** (`openbot/docs/architecture.md:14-24`):

| serviço | porta | papel |
|---|---|---|
| `app` | 3010 | UI React/Vite |
| `server` | 3001 | API Hono |
| `agent-computer` | 4100 | Chromium + shell + `/workspace`, um por Bot |
| `agent-bot` | 4200 | Bot de prova de conceito (`architecture.md:19`) |
| `agent-langgraph` | 4201 | Bot LangGraph |
| harness escolhido | 4202 | Bot do harness selecionado |
| `supervisor` | 4500 / 4300 | cria um container por Bot via Docker socket |
| PostgreSQL 17 + pgvector | 5432 | banco |
| CopilotKit Intelligence | externo | threads, memória, gateway realtime |

**Pacotes e dependências notáveis:**
- `openbot/server/package.json`:
  - HTTP e auth: hono ^4.10, better-auth ^1.7.1 (sso, scim, expo, electron).
  - Agentes e protocolo: @copilotkit/runtime 1.77.0, @ag-ui/client e core 1.0.1, @ag-ui/mastra, @mastra/core, @modelcontextprotocol/sdk ^1.30.
  - Dados e política: drizzle-orm ^0.45.2, postgres, cel-js, zod ^4.
  - Conectores: @composio/core, @arcadeai/arcadejs, twilio, web-bot-auth.
  - Observabilidade: OpenTelemetry logs.
- `openbot/app/package.json`: react ^19.2, @copilotkit/react-core e a2ui-renderer 1.77.0, TanStack (router, query e form), shadcn, @base-ui/react, streamdown e motion. O build usa Vite.
- `openbot/worker`: worker de routines. `openbot/shared`: tipos compartilhados. `openbot/toolkit`: ferramentas AG-UI e CopilotKit.
- `openbot/agent-computer/package.json`: playwright 1.62.1, spiffe e web-bot-auth.
- `openbot/supervisor/package.json`: dockerode 5.0.1 e hono.
- `openbot/desktop`: Tauri 2 (`src-tauri/Cargo.toml`), com tauri-plugin-shell, portable-pty, reqwest/rustls, zip, tar e sha2.
- `openbot/mobile`: Expo ~55, react-native 0.83 e better-auth/expo.
- Harnesses de Bot com `requirements.txt` ou `package.json` próprio: langgraph, mastra, crewai, adk, ag2, agno, llamaindex, langroid, strands, pydantic-ai, microsoft, claude-sdk (`claude-agent-sdk==0.2.152`) e antigravity.

**Fluxo de dados de um turno** (`openbot/docs/architecture.md:30-47`):
1. O app abre um canal.
2. O server resolve o ator e o coworker.
3. O CopilotKit runtime envia o turno ao endpoint AG-UI do Bot.
4. As tool calls (browser, arquivo, MCP) voltam ao gateway do server (`openbot/server/src/computer/gateway.ts`).
5. O gateway resolve o alvo, avalia a política CEL, grava a auditoria e então chama o computer.
6. O resultado volta por stream ao app e à thread no Intelligence.

## 4. Funcionalidades principais

Caminhos relativos a `openbot/`.

| funcionalidade | onde está |
|---|---|
| Triagem de e-mail ("needs_you" ou "can_wait") | `server/src/openduet/triage.ts` |
| Brief matinal | `server/src/openduet/brief.ts`, `server/src/channels/morning-brief.ts` |
| Tasks | `server/src/openduet/{tasks,task-store,task-threads,task-report}.ts` |
| Páginas geradas ("Make") | `server/src/openduet/pages.ts` |
| Chips de resposta | `server/src/openduet/replies.ts` |
| Canais e grupos | `server/src/channels/*` |
| Computer por Bot: Chromium, screencast, live page, shell e workspace | `agent-computer/src/{browser-runtime,screencast,live-page,shell,workspace}.ts` |
| Shell do computer | `/bin/bash -c` em `agent-computer/src/shell.ts:266` |
| Gate de aprovação com níveis `allow`, `pre_approved`, `ask`, `hand_off` | `server/src/approvals/{policy,service,execute,questions}.ts`, níveis em `policy.ts:24-29` |
| Política de ação em CEL, fail-closed | `server/src/computer/policy.ts`, `docs/architecture.md:49-73` |
| Egress por Bot: `allow_all`, `defaults_plus_allowlist`, `allowlist_only`, `deny_all` | `agent-computer/src/egress.ts`, `server/src/computer/policy-network.ts` |
| Senhas salvas e mascaradas | `server/src/passwords/*`, `agent-computer/src/secret-masking.ts` |
| Routines agendadas | `server/src/routines/*` e `worker/` |
| Fila `work_items` com `for update skip locked` | `docs/architecture.md:186-191` |
| Responsabilidades | `server/src/responsibilities/` |
| Sugestões proativas | `server/src/proactive/engine.ts` |
| Handoff assinado entre Bots | `server/src/agents/handoff*.ts` |
| Memória | `server/src/memory/*` |
| Voz e ditado | `server/src/voice/*`, `server/src/dictation/` |
| Demonstrações | `server/src/demonstrations/` |
| Componentes de UI generativa | `server/src/components/` |
| Auditoria, retenção e export CSV | `server/src/audit.ts`, `audit-retention.ts`, `docs/architecture.md:131-139` |
| Entrega por Slack/Teams via OpenTag | `server/src/delivery/opentag.ts` |
| Entrega por Twilio e push | `server/src/delivery/{twilio,push}.ts` |
| App desktop | `desktop/src-tauri/src/*.rs` |
| Acesso a pastas do host com denylist | `desktop/src-tauri/src/host_access.rs:1458-1490`, com teste em `:2036` |

A denylist de pastas do host cobre `.ssh`, `.aws`, `.gnupg`, `.claude`, `.codex`, keyrings e perfis de navegador.

## 5. Extensão, integrações e APIs expostas

- **LLM:** o server aceita openai ou anthropic (`openbot/server/src/copilot.ts:195,239-252`). Os harnesses listados no §3 permitem trocar o framework do Bot.
- **Protocolo:** todo Bot é um endpoint **AG-UI**. O app usa CopilotKit e o renderer A2UI.
- **MCP:** só como **cliente**, via `StreamableHTTPClientTransport` (`openbot/server/src/plugins/mcp.ts:2,359`). Não foi achado MCP server exposto.
- **Conectores:** Composio, Arcade e REST do Google Drive e Workspace (`openbot/server/src/plugins/*`).
- **Extensão principal:** um *pacote de tenant* (`TENANT_PACKAGE_DIR`) define agents, skills, channels, model e brand. O exemplo é `openbot/examples/openduet/`.
- **HTTP:** cerca de 245 literais de rota únicos em `openbot/server/src`, fora de testes.
  - Exemplos de `app.ts`: `/api/me`, `/api/channels`, `/api/groups`, `/api/admin/{audit-events,people,package,enterprise,identity-providers,status}`, `/api/agent-tools/call`, `/internal/routines/run`, `/health`.
  - A lista completa e os métodos de cada rota ficaram `[NÃO-VERIFICADO]`.
- **CLI e SDK:** só scripts bun (`openbot/package.json`, `scripts/start.sh`). Todos os pacotes são `private: true`, ou seja, não há SDK publicado.

## 6. Estado, persistência e memória

- **Migrations:** os 68 arquivos `.sql` são todos migrations Drizzle de PostgreSQL, em `openbot/server/drizzle/`, de `0000_schema.sql` a `0067_morning_brief_on.sql` (contagem reconferida), com snapshots em `meta/`.
- **Banco:** `drizzle.config.ts` define `dialect: "postgresql"` e lista 24 arquivos de schema em `server/src/db/schema/`. `0000_schema.sql:10` faz `CREATE EXTENSION IF NOT EXISTS vector`. A imagem é `pgvector/pgvector:pg17`.
- **Tabelas:** cerca de 103 `CREATE TABLE` distintos. Principais grupos:

| grupo | tabelas |
|---|---|
| identidade e auth | users, sessions, accounts, sso_providers, scim_* |
| agentes e grants | agents, agent_profiles, plugin_grants, mcp_servers, mcp_tools, skills |
| aprovações | approval_requests, approval_rules, approval_team_rules |
| auditoria | audit_events, action_records |
| documentos e RAG | documents, chunks, document_acls |
| trabalho e agendamento | work_items, routines, routine_runs, responsibilities* |
| memória | personal_memories, memory_sources |
| entrega | delivery_inbox, delivery_outbox, push_devices |
| rede | network_policies |
| logins | saved_logins |
| produto OpenDuet | openduet_pages, openduet_tasks, openduet_channels |

- **Threads e memória duráveis:** ficam no serviço externo **CopilotKit Intelligence**. A memória pessoal foi migrada para lá (`openbot/CHANGELOG.md`, entrada "0054_memory_on_intelligence").
- **Intelligence é obrigatório:** `openbot/server/src/config.ts:991-1010` lança `"CopilotKit Intelligence is required and is not configured"` se faltar `INTELLIGENCE_API_URL`, `INTELLIGENCE_GATEWAY_WS_URL` ou `INTELLIGENCE_API_KEY` (reconferido). O comentário cita um Intelligence self-hosted, cuja viabilidade fica `[NÃO-VERIFICADO]`.

## 7. Segurança, isolamento e supply-chain

### Autenticação
- Usa better-auth. Há SSO Google, Microsoft e Okta (`openbot/server/src/config.ts:97`), SCIM (`server/src/auth/scim.ts`) e os papéis `admin` e `user` (`server/src/auth/roles.ts:5`).
- **Modo dev sem login:** `server/src/auth/dev-actor.ts` cria um administrador fixo quando não há provedor de identidade. O comentário diz que, se esse modo não for declarado, o servidor se recusa a subir. Esse bloqueio fica `[NÃO-VERIFICADO]`.

### Segredos
`.env.example` e `server/src/credentials.ts` não foram lidos, porque a denylist do harness bloqueou e o bloqueio foi respeitado. Os nomes de variáveis abaixo vêm de `server/src/config.ts`, sem valores:

| área | variáveis |
|---|---|
| Intelligence e licença | `INTELLIGENCE_API_KEY`, `INTELLIGENCE_API_URL`, `INTELLIGENCE_GATEWAY_WS_URL`, `COPILOTKIT_LICENSE_TOKEN` |
| auth | `BETTER_AUTH_SECRET`, `GITHUB_APP_CLIENT_SECRET` |
| criptografia | `KEY_ENCRYPTION_KEY` |
| tokens internos | `COMPUTER_TOKEN`, `SUPERVISOR_TOKEN`, `AGENT_TOOL_TOKEN`, `WORKER_SHARED_SECRET` |
| conectores | `COMPOSIO_API_KEY`, `ARCADE_API_KEY` |
| banco | `DATABASE_URL` |

O README cita ainda `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `BOT_PROVIDER` e `BOT_MODEL`. O esquema de criptografia de credenciais fica `[NÃO-VERIFICADO]`.

### Isolamento
- **Container por Bot:** criado pelo supervisor, que monta o Docker socket `:ro` (`openbot/docker-compose.yml:181,252`) e fica preso a 127.0.0.1.
- **gVisor:** `runsc` é opcional (`openbot/supervisor/src/docker.ts:388`).
- **Rede:** o banco fica numa rede `data` separada dos computers.
- **Egress:** passa por proxy, com cloud metadata sempre negado. A própria doc admite que raw socket fura o proxy e que é preciso NetworkPolicy (`docs/architecture.md:79-87`).
- **Shell:** herda um env reduzido.
- **Política padrão:** permissiva, `allow: ["true"]` (`docs/architecture.md:71`).

### Supply-chain
- **Scripts de lifecycle:**
  - A raiz tem `postinstall: bun install --cwd openbot`, um install aninhado (`package.json`).
  - O `app` tem `prebuild`, `predev` e `pretypecheck`, que geram config.
  - Não há `trustedDependencies`, então o bun não roda scripts de dependências.
  - O CI de mobile usa `npm ci --ignore-scripts`.
- **Fixação de versões:** misturada.
  - Muitas deps usam `^`.
  - `openbot/agent-mastra/package.json` declara as deps como `"*"`.
  - Os `requirements.txt` Python quase não fixam versão. A exceção é `claude-agent-sdk==0.2.152`.
- **Lockfiles e manutenção:**
  - `openbot/bun.lock` e mais 6 `bun.lock`, `Cargo.lock`, `mobile/package-lock.json` e `Chart.lock`.
  - Há override de `lodash-es` 4.18.0.
  - Renovate estende `local>CopilotKit/renovate`.
- **GitHub Actions:** `.github/workflows/ci.yml` (27 `uses:`) e `security_zizmor.yml` (lint zizmor). Todas as `uses:` são pinadas por SHA de 40 caracteres (reconferido por grep). O CI usa `--frozen-lockfile`, com uma exceção sem frozen em `ci.yml:361`.
- **Imagens base** (`openbot/Dockerfile:20-23`): `oven/bun:1.4.3` pinada por digest sha256. `node:24.18.1-bookworm-slim` e `ubuntu:24.04` só por tag.
- **Telemetria:**
  - O runtime envia telemetria para `https://telemetry.copilotkit.ai/ingest` (`openbot/docs/telemetry.md`).
  - `openbot/server/src/telemetry.ts:30` força `COPILOTKIT_TELEMETRY_SAMPLE_RATE ||= "1"`, isto é captura total, contra o padrão de 5% do SDK (reconferido).
  - Dá para desligar com `COPILOTKIT_TELEMETRY_DISABLED=true` ou `DO_NOT_TRACK=1`.
- **GPU local:** não foi achada exigência. Os modelos são via API.

### Resultado da lente de repo
- **threat-db:** `grep -i copilotkit|openduet|openbot` em `~/.claude/threat-db.yaml` não achou nada.
- **`oss-forensics.mjs`:** deu exit 1, "NÃO CLONAR", score 2290, com cobertura parcial.
  - **Achados vermelhos ("colheita-credencial-alheia"):** os 6 foram conferidos à mão e são **falso-positivos**. São a denylist defensiva em `host_access.rs`, comentários anti-path-traversal em `agent-computer/src/workspace.ts:7,159`, um comentário sobre `--password-store=basic` em `profiles.ts:72` e a prosa "local state" em `connections.ts:1791` e `.gitignore:4`.
  - **Achados amarelos:** são o SDK lendo as próprias variáveis de ambiente.
  - **Achados não revisados:** cerca de 135, que a ferramenta não exibiu (`[NÃO-VERIFICADO]`).
- **Veredito:** não há sinal de malware nos achados inspecionados. Os riscos são operacionais:
  - SaaS externo obrigatório;
  - telemetria a 100%;
  - Docker socket no supervisor;
  - shell arbitrário por Bot;
  - política padrão allow-all;
  - projeto declarado descontinuado.

## 8. Observabilidade, testes, CI e maturidade

- **Observabilidade:** OpenTelemetry logs com exporter OTLP-HTTP (deps de `openbot/server/package.json`). A auditoria registra `initiator_kind` (`docs/architecture.md:89-127`).
- **Testes:**

| tipo | quantidade |
|---|---|
| arquivos `*.test.ts(x)` | 820 (server 436, app 279, agent-computer 46, shared 19, outros) |
| chamadas `test(`/`it(` | ~8.022 |
| `#[test]` em Rust | 706 |
| arquivos de teste Python | 39 |

  - Frameworks: `bun test` e `cargo test`. Pytest é presumido pelos `requirements-test.txt`, que não foram abertos (`[NÃO-VERIFICADO]`).
  - Existe um script `test:mutations` (`openbot/scripts/mutation-register.ts`), que não foi aberto.
- **evals/:**
  - **`evals/triage/`:** mede precision, recall e accuracy em 62 e-mails sintéticos, usando o mesmo `triage.ts` do server. Resultados gravados em `evals/triage/results-*.md`, todos de 2026-10-23:

    | modelo | resultado |
    |---|---|
    | claude-sonnet-5-5 | 100% em 62 |
    | gpt-5.6-terra | precision 96,2%, recall 100%, accuracy 98,3% em 60 decididos |
    | só regras | 100% de 12 decididos |

  - **`evals/reply-chips/`:** critério estrutural de 2 a 3 chips em pelo menos 7 de 10 turnos. O próprio README da eval diz que é heurística, não qualidade semântica.
  - **`evals/voice/`:** mede tamanho e estilo. Mediana até 45 palavras, máximo 80.
  - As evals ao vivo exigem o stack rodando.
- **CI (`.github/workflows/ci.yml`):** jobs static (format, biome lint, typecheck), deployables, mobile, computer-browser (Playwright + xvfb), chart (helm lint), test (migra e roda `test:ci`), startup e python-harness.
- **Maturidade:**
  - O código é extenso e muito testado, e há `openbot/CHANGELOG.md` ativo, com seção "Unreleased".
  - O histórico git, porém, é 1 squash commit de 1 autor, e o README declara o projeto descontinuado em favor de `CopilotKit/OpenBot`.
  - `openbot/.github/CODEOWNERS` existe, mas não foi lido.

## 9. Limitações e lacunas observadas

- **Filtro de PII e saúde:** está alegado no README, mas não foi encontrado. O código declara detectar só credenciais (§2).
- **`channels.allowed_groups`:** é declarado mas não aplicado, porque `users.groups` nunca é preenchido. A própria doc admite (`openbot/docs/architecture.md:173-177`).
- **Egress:** não cobre raw socket (`docs/architecture.md:83`).
- **Política padrão:** é allow-all (`docs/architecture.md:71`).
- **`agent-bot`:** é declarado proof-of-concept (`docs/architecture.md:19`).
- **Harness CrewAI:** tem conflito de versões litellm/mcp documentado (`openbot/agent-crewai/requirements.txt`).
- **Execução 100% local:** não roda sem um CopilotKit Intelligence, managed ou self-hosted (`server/src/config.ts:991-1010`).
- **TODO/FIXME:** só 4 marcadores. Exemplo: `server/src/plugins/plugin-store/connections.ts:1719`.
- **Manutenção:** o upstream ativo agora é outro repo (OpenBot), então este snapshot não deve receber correções.

## 10. Lentes executadas e skips

| lente | status | justificativa e evidência |
|---|---|---|
| REPO_ANALYSIS_PROTOCOL (`agente-avaliador-repo`) | **executada** | threat-db; `oss-forensics.mjs` com triagem manual dos vermelhos; leitura de LICENSE, README (~150 linhas iniciais), todos os manifestos e lockfiles, `architecture.md:1-220`, `drizzle.config.ts`, workflows, Dockerfile, telemetria, config, auth, content-governance, approvals e evals; contagem de LOC e de testes |
| REA (reverse-engineer-anything) | **SKIP** | não há binário distribuído no escopo. O app Tauri e as imagens Docker existem só como fonte, e o pedido vedou build e execução |
| mimic (API dinâmica e tráfego) | **SKIP** | não há instância viva para capturar. Subir o stack exigiria instalar dependências e credenciais de SaaS (Intelligence), o que foi vedado |

**Reconferido pelo coordenador** (o juiz não é o gerador do relatório da lente):
- 1 commit;
- aviso "no longer maintained" (`README.md:12,21`);
- `telemetry.ts:30`;
- cabeçalho de `content-governance.ts:1-8`;
- 68 migrations;
- throw do Intelligence em `config.ts:1007-1010`;
- todas as Actions pinadas por SHA;
- licença MIT.

**Fora da cobertura** (`[NÃO-VERIFICADO]`):
- `.env.example` e `credentials.ts`, bloqueados pela denylist;
- osv-gate e skillspector, não rodados;
- os ~135 achados ocultos da forense;
- o resto do README e de `openbot/docs/*`;
- o conteúdo dos 24 schemas;
- a UI do app;
- os módulos Rust além de `host_access.rs`;
- mobile, `spire/`, templates Helm e harnesses Python linha a linha;
- o mapa completo de rotas;
- os metadados do GitHub (stars, fork, atribuição).
