# Relatório factual: CopilotKit/openmuse (produto "OpenFuse")

- **Alvo:** github.com/CopilotKit/openmuse
- **Commit:** `34007f164c87831ccdf32c2fcdeb6564c9fb3d8d` (2026-11-25)
- **Data do relatório:** 2026-11-29
- **Modo:** só leitura sobre um clone local. Nenhum código do repositório foi executado, nenhuma dependência foi instalada e nenhum script foi rodado.
- **Caminhos:** são relativos à raiz do clone.

O documento descreve o projeto e não o compara com nenhum outro sistema. Item que não foi conferido aparece marcado como **[NÃO-VERIFICADO]**.

---

## 1. Identificação

### Nome e versões

- **Nome do produto:** em todo o código o produto se chama **OpenFuse**.
- **"openmuse":** sobra só como nome legado, em quatro lugares:
  - `apps/server/src/config.ts:102`: diretório `.openmuse`;
  - `apps/server/src/config.ts:111`: variável `OPENMUSE_ACCESS_KEY`;
  - `packages/integrations/src/vault.ts:13`: AAD legado;
  - `apps/computer/Dockerfile:12`: symlink `/opt/openmuse`.
- **Versão:**
  - `package.json` declara `0.1.0`;
  - `CHANGELOG.md` tem uma única entrada, "0.1.0-alpha — 2026-09-15".

### Licença

MIT, conferida em `LICENSE` ("Copyright (c) 2026 OpenFuse contributors"). O `README.md` avisa que o CopilotKit Intelligence é um serviço separado e não está coberto por essa licença.

### Linguagens

Contagem por extensão sobre `git ls-files`, que lista 220 arquivos rastreados:

| Extensão | Arquivos |
|---|---|
| ts | 136 |
| tsx | 28 |
| md | 19 |
| json | 11 |
| yaml | 4 |
| png | 4 |
| yml | 3 |
| js | 2 |
| py | 1 |
| pdf | 1 |
| patch | 1 |
| mjs | 1 |

### Tamanho

São cerca de 64,4 mil linhas no total, distribuídas assim:

- **TypeScript:** cerca de 29,2 mil linhas `.ts` e 9,3 mil `.tsx`;
- **testes:** os `*.test.ts` somam cerca de 15,5 mil linhas;
- **YAML:** cerca de 14,3 mil linhas, quase todas do `pnpm-lock.yaml`;
- **Python:** 103 linhas, em `apps/computer/files.py`.

### Histórico git

- O clone é **shallow**: `git rev-parse --is-shallow-repository` retorna `true`.
- Só um commit está visível, de um único autor: "Tell readers and their agents that OpenFuse now lives in OpenBot (#233)".
- A idade real do projeto e o número real de commits e autores ficam **[NÃO-VERIFICADO]**.

## 2. Propósito e público

### O que o README alega

- O `README.md` se apresenta como "A personal agent with a browser, terminal, files, and work that keeps going".
- É um app de agente pessoal para iOS, Android e web, pensado para um único dono hospedar o próprio servidor.

### Estado declarado

O projeto está **sem manutenção**:

- `README.md:13` mostra o badge "no longer maintained";
- `README.md:17` informa que o OpenFuse foi fundido ao OpenBot (https://open.bot) como "skin";
- o CHANGELOG o classifica como alpha.

### O que o código mostra

- O modelo é de um dono por deployment: o owner é sempre o literal `"local-user"` (`apps/server/src/auth.ts:26`).
- O `SECURITY.md` declara acesso único, sem multi-tenant.
- O público é um indivíduo técnico que hospeda o próprio servidor.

## 3. Arquitetura e stack

### Camadas

O diagrama mermaid do `README.md` foi conferido contra o código.

1. **Cliente:** Expo e React Native, em `apps/mobile`.
   - `apps/mobile/package.json` declara:
     - `expo ~54.0.0`, `react-native 0.81.5`, `react 19.1.0`;
     - `@copilotkit/react-native 1.70.1`;
     - `react-native-web ^0.21.0`, `react-native-webview 13.15.0`, `react-native-pdf ^7.0.3`.
2. **API:** Hono com o runtime do CopilotKit, em `apps/server/src/app.ts`.
   - Não tem `package.json` próprio: as dependências vêm do `package.json` da raiz.
   - Base: `hono ^4.11.4`, `@hono/node-server ^1.19.0`, `@copilotkit/runtime 1.70.1`, `@ag-ui/client` e `@ag-ui/core 0.0.59`.
   - LLM: `@tanstack/ai ^0.59.0`, mais os adaptadores `-openai`, `-anthropic` e `-gemini`.
   - Demais: `@modelcontextprotocol/sdk ^1.30.0`, `@electric-sql/pglite ^0.3.14`, `pg ^8.16.3`, `pdf-lib`, `zod ^4.1.0`, `@e2b/desktop 2.4.0`, `@typesafe-ai/sdk 0.6.0`.
   - Dev: `@copilotkit/aimock`, `typescript ~5.9.2`, `@biomejs/biome ^2.4.0`.
3. **Worker de tarefas durável:** `apps/server/src/engine/worker.ts`.
   - Roda dentro do processo da API ou isolado, via `apps/server/src/worker-entry.ts`.
4. **Browser worker:** Playwright, em `apps/worker`.
   - `apps/worker/package.json` declara `playwright 1.62.1`.
   - A imagem base é `mcr.microsoft.com/playwright:v1.62.1-noble` (`apps/worker/Dockerfile:1`).
5. **"Computer" opcional**, em duas variantes:
   - container Docker Linux: `apps/computer/Dockerfile`, base `node:22.22.0-bookworm-slim`;
   - VM E2B Desktop: `apps/server/src/computer-e2b-desktop.ts`.
6. **Pacotes compartilhados**, sem `package.json` próprio:
   - são importados por caminho relativo (ex.: `app.ts:13` importa `../../../packages/domain/src/index.ts`);
   - `packages/domain` traz tipos e validação zod;
   - `packages/integrations` traz `google.ts`, `pdf.ts` e `vault.ts`;
   - `packages/backends/src/openbot.ts` traz o adapter OpenBot.

### Workspace pnpm

- `pnpm-workspace.yaml` declara só `apps/mobile` e `apps/worker`.
- O `package.json` raiz fixa `packageManager pnpm@11.19.0` e `engines node >=22`.
- O README pede Node 24 LTS, o que diverge do engine declarado.

### Fluxo de dados

1. O cliente fala AG-UI/SSE com `/api/copilotkit/*` (`app.ts:341-358`) e REST autenticado com Bearer.
2. As threads de chat são persistidas no **CopilotKit Intelligence**, um serviço externo instanciado em `app.ts:51` (`new CopilotKitIntelligence({ apiKey })`).
3. O estado local fica em PGlite ou Postgres (`apps/server/src/db.ts`).
4. As ações externas (Gmail e Calendar) seguem o ciclo proposta → revisão vinculada a hash → execução (`apps/server/src/actions.ts`).
5. O browser é acessado pelo worker via HTTP com token. O computer é acessado pelo Docker CLI ou pelo SDK E2B.

## 4. Funcionalidades principais

### Chat com agente e ferramentas

- **Backends:** `sample`, `model` e `agui` (`apps/server/src/config.ts:126-128`).
- **AG-UI externo:** usa `HttpAgent` (`apps/server/src/agent.ts:18,46-47`).
- **Ferramentas do chat:** `search_mail`, `read_mail_thread`, `read_calendar`, `browse_web`, `search_web`, `watch_page`, `create_goal`, `delegate_task`, `remember_fact`, `present_choices`, `agent_status`. Estão definidas em `apps/server/src/`.

### Tarefas delegadas duráveis

- **O que fazem:** plano, checkpoint, lease em SQL com `leaseId` e `leaseUntil`, heartbeat, pause, resume, cancel, retry e pedido de input ao usuário.
- **Onde:** `apps/server/src/engine/worker.ts:126-243` e `apps/server/src/engine/service.ts`.
- **Ferramentas da tarefa** (`apps/server/src/engine/model.ts`): `set_plan`, `ask_user`, `finish_task`, `save_artifact`, `read_workspace`, `read_web`, `inspect_pdf`, `fill_pdf`, `import_pdf`, `prepare_email`, `prepare_event`, além das ferramentas de computer.
- **Paralelismo:** chamadas de ferramenta paralelas são serializadas (`model.ts:47-56`).

### Revisão de ações externas

- A ação fica vinculada a hash, versão e conta, tem expiração e é reivindicada por claim atômico (`apps/server/src/db.ts:140-152`).
- Ações que estavam em execução durante um crash passam a `outcome_unknown` e não são repetidas automaticamente (`db.ts:153-157`).

### Integrações e ferramentas de trabalho

- **Gmail e Calendar via OAuth:** `apps/server/src/google-auth.ts` e `packages/integrations/src/google.ts`.
  - Os escopos são somente leitura por padrão (`google-auth.ts:112-114`).
  - `gmail.send` e `calendar.events` só entram quando se pede escrita (`:118-119`).
- **PDF:** inspeção e preenchimento de AcroForm (`packages/integrations/src/pdf.ts:128,152`).
- **Monitores de página pública com diff:** `apps/server/src/engine/page-diff.ts`.
- **Resumo financeiro a partir de CSV:** `apps/server/src/engine/finance.ts`.
- **Browser persistente** com console de takeover por URL assinada: `apps/server/src/browser.ts` e `apps/worker/src/browser.ts`.
- **Computer Linux:**
  - comandos com teto de 30 s;
  - arquivos em `/workspace`;
  - código em `apps/server/src/computer.ts`, `computer-backend.ts`, `computer-tools.ts` e `apps/computer/files.py`.

### Itens auxiliares

- **"Jev" (UI generativa):** ranqueia opções via TypeSafe, com os modos off, sample e live (`apps/server/src/jev/adapter.ts`, `config.ts:131-136`).
- **Adapter OpenBot:**
  - está pinado em `OPENBOT_CONTRACT_REF` (`packages/backends/src/openbot.ts:4`);
  - só `tests/openbot.test.ts:7` o importa, nenhum código de `apps/` o usa;
  - em runtime existe apenas uma entrada de catálogo com `openbotConfigured: false` (`apps/server/src/workspace.ts:357-366`).

## 5. Modelo de extensão, integrações e APIs expostas

### Rotas HTTP

Todas estão em `apps/server/src/app.ts` e nos sub-roteadores.

**Sem autenticação:**

- `GET /api/health` (linha 99);
- `POST /api/session` (linha 109), com limite de 30 tentativas por minuto;
- `GET /api/google/callback` (linha 123);
- `GET /` (linha 359).

**Com Bearer:** o middleware está nas linhas 134-148. URLs assinadas por HMAC só valem para `files/:id/content` e `browsers/:id/preview|console`. Rotas protegidas:

- **Sessão e workspace:** `DELETE /api/session` e `GET /api/workspace`.
- **`/api/agent/*`** (`apps/server/src/engine/routes.ts`):
  - tarefas: `tasks`, `tasks/:id`, `tasks/:id/control`, `tasks/:id/input`;
  - metas: `goals`, `goals/:id`, `goals/:id/milestones/:mid`;
  - monitores: `monitors`, `monitors/:id/control`;
  - ideias: `ideas/refresh`, `ideas/:id`.
- **`/api/computer/*`** (`apps/server/src/computer-routes.ts`):
  - ciclo de vida: `start`, `stop`;
  - desktop: `desktop`, `desktop/actions`, `desktop/screenshot`;
  - execução: `commands`;
  - arquivos: `files`, `files/read`, `files/write`, `files/mkdir`, `files/import`, `files/export`.
- **Calendário e e-mail:** `/api/calendars`, `/api/calendar/events`, `/api/mail/threads/:id`, `/api/mail/import-attachment`.
- **Ações:** `/api/actions` e `/api/actions/:id/decide`.
- **Rascunhos e conversa:** `/api/drafts`, `/api/main-thread`, `/api/conversation` (GET e PUT).
- **Arquivos:** `/api/files`, `/api/files/:id/content`, `/api/files/:id/fill`.
- **Google:** `/api/google/connect` e `/api/google/disconnect`.
- **Browsers:** `/api/browsers` e `/api/browsers/:id/{navigate,close,read,reopen,import-downloads,preview,console}`.
- **Runtime:** `ALL /api/copilotkit/*`.

### Protocolos

- **AG-UI.**
- **MCP como cliente**, via Streamable HTTP, para `https://search.parallel.ai/mcp` (`apps/server/src/search.ts:65`).
- **HTTP com token** para o browser worker (`apps/worker/src/server.ts:42-62`):
  - o token deve ter 32 caracteres ou mais;
  - a comparação usa `timingSafeEqual`.

### Provedores de LLM

- O modelo é escolhido por prefixo de string: `openai/…`, `anthropic/…` e `google|gemini/…` (`apps/server/src/engine/tanstack-agent.ts:26-77`).
- A base URL é configurável, e há um modo chat-completions para uso com gateway.
- O padrão no Render é `openai/gpt-5` (`render.yaml`).

### Serviços externos que o código contata

- **CopilotKit Intelligence:** obrigatório, porque `config.ts:169` exige `CPK_INTELLIGENCE_API_KEY`.
- **Telemetria CopilotKit:**
  - `docs/TELEMETRY.md` aponta o destino `https://telemetry.copilotkit.ai/ingest`;
  - `config.ts:28` define a amostragem padrão como `"1"`.
- **Parallel Search.**
- **Google APIs.**
- **TypeSafe:** usado no Jev em modo live.
- **E2B:** opcional.

### Variáveis de ambiente

Só os nomes, extraídos de `process.env.*` no código. O `.env.example` não foi lido porque a regra de bloqueio de caminho barrou a leitura, e ela não foi contornada.

| Grupo | Variáveis |
|---|---|
| Servidor e modo | `WORKSPACE_MODE`, `AGENT_BACKEND`, `AGENT_URL`, `AGENT_TOKEN`, `MODEL`, `HOST`, `PORT`, `PUBLIC_API_URL`, `ALLOWED_ORIGINS`, `TRUST_PROXY`, `DATA_DIR`, `DATABASE_URL`, `TASK_WORKER_ENABLED`, `WEB_SEARCH_ENABLED` |
| Credenciais e telemetria | `OPENFUSE_ACCESS_KEY` (legado: `OPENMUSE_ACCESS_KEY`), `TOKEN_ENCRYPTION_KEY`, `CPK_INTELLIGENCE_API_KEY`, `COPILOTKIT_TELEMETRY_SAMPLE_RATE` |
| LLM | `OPENAI_API_KEY`, `OPENAI_BASE_URL`, `OPENAI_CHAT_COMPLETIONS`, `ANTHROPIC_API_KEY`, `ANTHROPIC_BASE_URL`, `GOOGLE_API_KEY`, `GOOGLE_GENERATIVE_AI_BASE_URL` |
| Google OAuth | `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET` |
| Browser worker | `BROWSER_WORKER_URL`, `WORKER_TOKEN`, `WORKER_HOST`, `WORKER_DATA_DIR` |
| Computer | `COMPUTER_ENABLED`, `COMPUTER_PROVIDER`, `COMPUTER_IMAGE`, `COMPUTER_DEPLOYMENT_ID`, `COMPUTER_E2B_TEMPLATE`, `E2B_API_KEY` |
| Jev | `JEV_MODE`, `JEV_MODEL`, `TYPESAFE_API_KEY` |
| Cliente | `EXPO_PUBLIC_API_URL` |
| Demo | `DEMO_*` |

Variáveis citadas só na documentação, sem uso direto encontrado no código:

- `CPK_TELEMETRY_ID`;
- `COPILOTKIT_TELEMETRY_DISABLED` e `DO_NOT_TRACK`, que seriam lidas pelo SDK **[NÃO-VERIFICADO]**.

## 6. Estado, persistência e memória

- **Tabela única** `records(owner, kind, id, data jsonb, updated_at, PK(owner,kind,id))`, um document store sobre Postgres (`apps/server/src/db.ts:200-202`).
  - O padrão é PGlite embutido. Com `DATABASE_URL` definida, usa `pg.Pool` (`db.ts:184-199`).
- **Concorrência:**
  - `compareAndSwap` com `data @> expected` (`db.ts:93-105`);
  - `insertIfAbsent`;
  - `take`, que faz `DELETE ... RETURNING`.
- **Arquivos locais:**
  - dados, PDFs e a chave de assinatura ficam em `.openfuse/`;
  - a `session-signing-key` é criada de forma atômica via `link()`, sem sobrescrever (`apps/server/src/auth.ts:77-104`);
  - os perfis do Chromium ficam em `.openfuse/browser-profiles/`, segundo o README.
- **Sessões:**
  - o servidor guarda o sha256 do token, com TTL de 24 h (`auth.ts:23-28`);
  - as URLs assinadas por HMAC valem 15 min (`auth.ts:51-57`).
- **Memória do agente:**
  - existe a ferramenta `remember_fact`, e o README fala em "memories" editáveis;
  - o mecanismo de recuperação fica **[NÃO-VERIFICADO]**.
- **Threads de chat:** ficam fora da máquina, no CopilotKit Intelligence (`app.ts:51`; README, seção Rich Threads).

## 7. Segurança, isolamento e supply-chain

### Acesso

- **Modo live:**
  - a chave compartilhada é comparada com `timingSafeEqual` sobre sha256 (`apps/server/src/auth.ts:15-22`);
  - a config exige chave de 24 caracteres ou mais e uma chave de criptografia (`config.ts:191-197`).
- **Modo `sample`:** não exige chave de acesso. A única defesa é `HOST` precisar ser loopback (`config.ts:198-199`).

### Tokens Google

- Cifrados com AES-256-GCM, nonce de 12 bytes e AAD versionada.
- O envelope tem o formato `v1.nonce.tag.ct` (`packages/integrations/src/vault.ts:15-27`).

### Container do computer

As flags estão em `apps/server/src/computer-backend.ts:230-272`:

- `--pull never`, `--user 1000:1000`, `--restart no`;
- `--read-only`, `--cap-drop ALL`, `--security-opt no-new-privileges`;
- `--network none`, `--ipc private`;
- `--memory 512m`, `--memory-swap 512m`, `--cpus 1`, `--pids-limit 128`;
- tmpfs `/tmp` com `noexec` e 64 MB;
- volume nomeado montado em `/workspace`.

### E2B

O `SECURITY.md:29` admite estes riscos, e `computer-tools.ts:17` repete os avisos ao modelo:

- saída de rede aberta;
- sudo sem senha;
- portas públicas `https://<port>-<sandboxId>.e2b.app` sem autenticação;
- VNC com senha efetiva de 8 caracteres.

### Browser worker

- **Allowlist de IP público** com resolução DNS (`apps/worker/src/network.ts:48-91`).
- **Bloqueio de hostnames** `localhost`, `local`, `internal`, `home` e `lan` (`network.ts:71`).
- **Validação de rotas:** todo request passa por `context.route` validado (`apps/worker/src/browser.ts:223-231`).
- **Rede:**
  - WebSocket fechado;
  - tráfego sai por um proxy local (`apps/worker/src/proxy.ts`);
  - o Chromium recebe `--host-resolver-rules=MAP * ~NOTFOUND`, `--disable-quic` e o bloqueio de WebRTC não proxiado (`browser.ts:183-202`).
- **Limites admitidos** pelo `SECURITY.md:13`:
  - o sandbox interno do Chromium está desligado, que é o padrão do Playwright;
  - não há isolamento de rede pelo kernel.

### API

Em `app.ts:54-97` e `apps/server/src/rate-limit.ts:17-19`:

- allowlist de Origin, com resposta 403 fora dela, e CORS por allowlist;
- cabeçalhos `nosniff`, `no-referrer` e `no-store`;
- corpo limitado a 12 MB;
- rate limit de 120 requisições por minuto, mantido em memória;
- erros respondem sem stack trace.

### Segredos e telemetria

- As chaves ficam no servidor.
- A config avisa quando o `.env` é sombreado por variáveis de ambiente (`config.ts:5-25`).
- A telemetria está ligada com amostragem de 100% por padrão: `config.ts:28` faz `process.env.COPILOTKIT_TELEMETRY_SAMPLE_RATE ??= "1"`. Desligar exige ação explícita do usuário.

### Supply-chain

- **`patches/metro@0.83.3.patch`:**
  - altera uma linha de `src/Assets.js`: `getAssetData` passa a ler os bytes com `fs.readFileSync` e a entregar o buffer ao `image-size`;
  - o patch acompanha o override `image-size: 2.0.4` declarado em `pnpm-workspace.yaml`;
  - não mexe em rede nem em execução de código.
- **Scripts de ciclo de vida:**
  - não há `preinstall`, `install`, `postinstall` nem `prepare` em nenhum `package.json`;
  - `pnpm-workspace.yaml` usa `allowBuilds` para liberar só `esbuild` e `@biomejs/biome`, e nega `@scarf/scarf`, `@google/genai` e `protobufjs`;
  - há também um `minimumReleaseAgeExclude` com 5 pacotes `@tanstack/*` (o valor do release-age mínimo fica **[NÃO-VERIFICADO]**).
- **Worker:** `apps/worker/Dockerfile:4` roda `npm ci --omit=dev --ignore-scripts`.
- **`.npmrc`:** contém só `auto-install-peers=false` e `strict-peer-dependencies=false`, sem registry e sem token.
- **`renovate.json`:** usa só `config:recommended`.

### CI

Arquivo `.github/workflows/ci.yml`:

- `permissions: contents: read` e `persist-credentials: false`;
- actions **pinadas por SHA**, com a tag em comentário: `actions/checkout@11d5960a…`, `actions/setup-node@49933ea5…`, `pnpm/action-setup@b906affc…` (linhas 17, 20 e 23);
- 5 jobs: quality, platform (matriz web/ios/android), browser, browser-container e computer-container;
- nenhum `pull_request_target` e nenhum segredo usado.

### Deploy

O `render.yaml` define três serviços:

- **`openfuse-api`:** disco de 1 GB, `WORKSPACE_MODE=live`, com as chaves de acesso e de criptografia geradas por `generateValue`.
- **`openfuse-browser`:** serviço privado em Docker.
- **`openfuse-web`:** site estático.

Ponto de atenção: `vault.ts:3-8` exige uma chave base64 de exatamente 32 bytes. Se o formato que o Render gera atende a isso fica **[NÃO-VERIFICADO]**.

### Outros fatos

- **GPU:** não há dependência de GPU nem de modelo local.
- **threat-db:** a consulta a `~/.claude/threat-db.yaml` por `openmuse|copilotkit|openfuse` voltou vazia.

### Veredito da lente de repositório

**SKIP para instalar ou usar; ADOTAR-IDEIAS para estudo de padrões.**

Por que SKIP:

- o projeto está sem manutenção;
- depende obrigatoriamente de um SaaS de terceiro (`config.ts:169`);
- a telemetria vem a 100% por padrão;
- as threads saem da máquina;
- é alpha e de dono único.

Padrões observados que valem estudo, todos com âncora acima:

- lease com heartbeat e fencing por `leaseId` (`engine/worker.ts`);
- ação externa vinculada a hash, versão e conta, com claim atômico e `outcome_unknown` sem replay (`db.ts:140-157`, `actions.ts`);
- argv fechado de `docker container create` (`computer-backend.ts:230-272`);
- envelope AES-GCM versionado com AAD (`vault.ts`);
- defesa SSRF em três camadas (`apps/worker/src/network.ts`, `browser.ts`);
- `readOrCreate` atômico via `link()` (`auth.ts:85-104`);
- aviso de `.env` sombreado (`config.ts:5-25`).

## 8. Observabilidade, testes, CI e maturidade

- **Logs:**
  - `apps/server/src/log.ts` define `backgroundFailure`;
  - `console.error` registra só o nome do erro (`app.ts:88`).
- **Telemetria:** vai para a CopilotKit (`docs/TELEMETRY.md`). Não foram encontradas métricas nem tracing próprios **[NÃO-VERIFICADO além do grep]**.
- **Testes:**
  - são 65 arquivos `*.test.ts`, contados com `git ls-files`;
  - 52 estão em `tests/` (unit, contrato e workflow);
  - 8 estão em `apps/mobile/test`;
  - 3 estão em `apps/worker/tests` e usam Chromium real e Docker;
  - 2 estão em `apps/computer` e são smoke tests com Docker e E2B;
  - o runner é `node:test` via `tsx --test` (script `test` no `package.json`);
  - uma regex por `test(` e `it(` acha cerca de 496 ocorrências (contagem aproximada).
- **Divergência com a documentação:** `docs/VERIFICATION.md` afirma "154 tests pass", o que está desatualizado em relação ao código. A suíte **não foi rodada** nesta análise, então nenhum resultado de teste é afirmado aqui.
- **CI:** detalhado na seção 7. O resultado remoto da CI fica **[NÃO-VERIFICADO]**, e o badge do README aponta para `CopilotKit/openfuse`.
- **Maturidade:**
  - o `CHANGELOG.md` tem uma única entrada alpha;
  - o `ROADMAP.md` lista 5 itens de aceitação pendentes: Google live, Rich Threads live, modelo live, Android em dispositivo e ponte OpenBot;
  - o `ROADMAP.md` também lista extensões futuras, como autenticação multiusuário e hardening;
  - o status declarado é "no longer maintained";
  - a idade do histórico fica **[NÃO-VERIFICADO]**, porque o clone é shallow.

## 9. Limitações e lacunas observadas

- **Manutenção:** o projeto está sem manutenção, e o caminho upstream passou a ser o OpenBot (`README.md:13-17`).
- **Dependência externa e telemetria:**
  - o CopilotKit Intelligence é obrigatório (`config.ts:169`);
  - a telemetria vem a 100% por padrão (`config.ts:28`).
- **Dono único:** o owner é a constante `"local-user"` e não há RBAC (`auth.ts:26`).
- **Modo sample sem chave:** depende só de o `HOST` ser loopback (`auth.ts:16-17`, `config.ts:198-199`).
- **Escala:**
  - o rate limit fica em memória e não vale entre instâncias (`rate-limit.ts`);
  - o PGlite não pode ser compartilhado entre processos.
- **Browser:** o sandbox interno do Chromium está desligado, e a saída de rede é filtrada só na aplicação (`SECURITY.md:13`).
- **E2B:** expõe portas públicas sem autenticação e usa VNC com senha de 8 caracteres (`SECURITY.md:29`).
- **Computer:** o volume não tem quota de disco [inferência a partir do argv em `computer-backend.ts:230-272`; nenhuma flag de quota foi encontrada].
- **Código morto:** o adapter OpenBot não é usado em runtime (`packages/backends/src/openbot.ts`, importado só por `tests/openbot.test.ts`).
- **Documentação divergente do código:**
  - 154 testes alegados contra cerca de 496 casos contados;
  - Node 24 pedido no README contra `>=22` no engine.
- **Aceitação live nunca feita** para Google, modelo e Android (`ROADMAP.md`, `docs/VERIFICATION.md`).
- **Pacotes internos:** não têm `package.json` próprio e são importados por caminho relativo.

## 10. Lentes executadas e skips

| Lente | Status | Justificativa |
|---|---|---|
| REPO_ANALYSIS_PROTOCOL (agente-avaliador-repo) | **EXECUTADA** | Leitura do clone, consulta ao threat-db e análise de supply-chain. O coordenador conferiu à parte as âncoras críticas: `config.ts:28,169,198-199`, `auth.ts:15-28`, as flags de `computer-backend.ts`, AES-256-GCM em `vault.ts:18,54`, a contagem de 65 testes, os SHAs pinados do `ci.yml`, o clone shallow e as referências a OpenBot em `apps/`. |
| REA (reverse-engineer-anything) | **SKIP** | Não há binário distribuído. Uma busca em `git ls-files` por `.exe`, `.dll`, `.so`, `.wasm`, `.bin`, `.jar`, `.apk`, `.ipa`, `.zip` e `.tgz` voltou vazia. Os únicos arquivos não-texto são 4 PNG e o PDF de fixture `apps/worker/tests/fixtures/document.pdf`. Todo o comportamento está no código-fonte. |
| mimic (API dinâmica e tráfego) | **SKIP** | O projeto não tem uma API pública própria em produção para capturar, e o código está sem manutenção. As APIs que ele contata são de terceiros (CopilotKit Intelligence, telemetry.copilotkit.ai, search.parallel.ai, Google, E2B, TypeSafe). Capturar esse tráfego exigiria rodar o código, o que está fora do escopo. |

**Bloqueio declarado:** a regra de bloqueio de caminho impediu a leitura do `.env.example`, e o bloqueio não foi contornado.
