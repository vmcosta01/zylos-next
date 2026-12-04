# OpenDots — descrição factual (engenharia reversa por leitura de código)

- **Alvo:** github.com/CopilotKit/OpenDots @ `f59b1d32c91ed70eaf8435caace4732ed438acf1` (2026-11-25, merge do PR #188)
- **Clone analisado (somente leitura):** `C:\Users\<usuario>\AppData\Local\Temp\claude\47e879206b499f3c\56bef4a6-839e-4b4f-b263-f6670fb1e8f7\scratchpad\repos\CopilotKit__OpenDots`. Todos os caminhos abaixo são relativos a ele.
- **Data da análise:** 2026-11-29. Nenhum código do repositório foi executado.
- **Convenção:** `[NÃO-VERIFICADO]` = não conferido no clone. "Julgamento" = leitura do analista, não fato.

---

## 1. Identificação

| item | valor | âncora |
|---|---|---|
| Repositório | CopilotKit/OpenDots | `README.md` |
| Commit | f59b1d3 (o clone é shallow: 1 commit) | `git rev-parse --is-shallow-repository` = `true` |
| Licença | MIT, "Copyright (c) Atai Barkai" | `LICENSE` |
| Licença do código OpenBot embutido | MIT, "Copyright (c) 2026 CopilotKit" | `deployment/computers/LICENSE.openbot` |
| package.json | `private: true`, versão 0.1.0, `engines.node >=24`, `license: MIT` | `package.json` |
| Arquivos rastreados | 209 | `git ls-files` |
| Linguagens | TypeScript (108 `.ts`, 15.579 linhas; 33 `.tsx`, 6.942 linhas), CSS (2 arquivos, 5.507 linhas), SQL/HogQL (4 arquivos, 115 linhas), JS/MJS (4 arquivos, ~91 linhas), YAML (4 arquivos, 176 linhas), Markdown (12 arquivos, 980 linhas) | `git ls-files` + `wc -l` |
| Tamanho útil | `src/**/*.ts(x)` ≈ 13,7k linhas; `tests/*` ≈ 8,8k linhas. O JSON (≈15,9k linhas) é quase todo `package-lock.json` | idem |
| Maiores arquivos | `src/client/App.tsx` (965), `ComputerPanel.tsx` (694), `WorkspaceDialog.tsx` (566), `Chat.tsx` (489), `src/server/dot-agent.ts` (476), `workspace.ts` (413), `computer-service.ts` (397) | `wc -l` |

**Status do projeto:** **descontinuado.** O `README.md` traz o badge "no longer maintained" (l.13) e diz: "OpenDots is no longer maintained. We've merged it into OpenBot as a skin" (l.22). O desenvolvimento segue em CopilotKit/OpenBot. O README original fica dentro de um bloco `<details>` (l.43-46).

## 2. Propósito e público

- **Autodescrição** (`README.md`): "Always-on AI coworkers that move between text, calls, and Slack". Também: "An open-source template for persistent AI agents, each with its own computer" e "A template, not a hosted product".
- **Público:** desenvolvedores que querem uma base self-hosted para um workspace de agentes especialistas (os "Dots").
- **O código confirma:**
  - Modelo de um único dono: `OWNER_ID` padrão `'opendots-owner'` (`src/server/index.ts:32`). O `SECURITY.md` diz "local prototype is single-owner ... not a security-audited autonomous agent".
  - Cada Dot é um agente com nome, instruções, ferramentas, modelo e `reasoningEffort` próprios (`src/server/workspace.ts:23`, `:28-37`).

## 3. Arquitetura e stack

### Camadas
1. **Frontend.** React 19 + Vite 8 (`vite.config.ts`: saída `dist/client`, proxy de `/api` para `127.0.0.1:4310`).
   - Componentes em `src/client/*.tsx`.
   - Editor rico TipTap 3.31.3 (`src/client/editor/RichEditor.tsx`, `slash-commands.ts`, `autosave.ts`, `markdown.ts`).
   - Voz no navegador em `src/client/useVoice.ts`.
2. **Servidor de aplicação.** Hono sobre `@hono/node-server`, entrada em `src/server/index.ts`.
   - Escuta em `127.0.0.1:4310` por padrão (`:18-19`).
   - Serve `dist/client` como estático (`:113-114`).
   - Envia header CSP fixo (`:103-111`).
3. **Runtime de agente.** `CopilotRuntime` + `CopilotKitIntelligence` (`src/server/platform.ts:50-110`), montado em `ALL /api/copilotkit/*` (`src/server/workspace-routes.ts:237`).
   - Cada Dot vira um `DotAgent` (`src/server/dot-agent.ts`), um `BuiltInAgent` do tipo `tanstack`.
   - O modelo é criado por `openaiCompatibleText(dot.model || config.model, {baseURL, api:'chat-completions'})` (`dot-agent.ts:332-337`).
   - Saída limitada a 2200 tokens e `reasoning_effort` por Dot. O loop roda até 5 iterações, ou 10 com Composio/skills (`dot-agent.ts:395-406`).
4. **Serviço "browser" separado.** `src/browser/index.ts`, Playwright Chromium, porta 4311.
5. **"Computers" por Dot.** O código não é deste repo: usa o supervisor e a imagem do OpenBot, presos no commit `b6932d31a8d6e7896c15139dfc27a6c6911deb27` (`compose.computers.yml`).
   - O supervisor (`deployment/computers/supervisor.Dockerfile`, base `oven/bun:1.3.14-alpine`) cria um container por Dot.
   - No build, `deployment/computers/harden-supervisor.mjs` troca o token-mestre por um token por Dot, `HMAC-SHA256(master, "opendots-computer:"+botId)`. O app deriva o mesmo token em `src/server/computer-service.ts:42-46`.

### Fluxo de dados
1. A UI fala AG-UI com o CopilotRuntime.
2. O runtime aciona o DotAgent, que chama um modelo OpenAI-compatível via TanStack AI.
3. O agente chama suas ferramentas: páginas, pesquisa web, browser, computer, MCP e Composio.
4. O **histórico das conversas** vai para os Threads do CopilotKit Intelligence, um serviço remoto. O WebSocket padrão é `wss://realtime.intelligence.copilotkit.ai` (`src/server/index.ts:92-94`).
5. Spaces, páginas, Dots, tarefas, memórias e auditoria ficam em SQLite local (seção 6).

### Dependências-chave (`package.json`)
- **AG-UI e CopilotKit:** `@ag-ui/client` e `@ag-ui/core` ^0.0.59; `@copilotkit/core`, `@copilotkit/react-core` e `@copilotkit/runtime` ^1.75.0; `@copilotkit/channels` ^0.11.0.
- **Modelo:** `@tanstack/ai` ^0.63, `@tanstack/ai-openai` ^0.25.1.
- **Servidor e validação:** `hono` ^4.13, `zod` ^4.6.
- **Integrações:** `@modelcontextprotocol/sdk` ^1.31, `@composio/core` ^0.22, `playwright` ^1.63.
- **UI:** `react` ^19.3, `react-markdown`, `lucide-react`.
- **Override:** `undici` ^6.29.0.
- **Dev:** vitest 4, eslint 10, knip 6.41.0, typescript 6, tsx, prettier.

## 4. Funcionalidades principais

| funcionalidade | âncora |
|---|---|
| Spaces e páginas, com subpáginas e revisão otimista | `src/server/pages.ts:60-61` (tabelas `pages`, `page_threads`); `src/server/page-routes.ts` |
| Ferramentas de página para o agente: `list_authorized_spaces`, `list_space_pages`, `read_space_page`, `create_space_page`, `edit_space_page` | `src/server/page-tools.ts:58-85` |
| Revisão humana antes de salvar (HITL): rascunho guardado em `page_reviews` | `src/server/pages.ts:51`; `src/client/PageReviewCard.tsx`; `src/shared/page-review.ts` |
| CRUD de Dots especialistas, com modelo e `reasoningEffort` por Dot e acesso a vários Spaces | `src/server/workspace-routes.ts:27,77,117,129`; `src/server/workspace.ts:35-36,56,230-251` (`dot_spaces`) |
| Pesquisa web (`search_web`, `read_public_page`), provedor `parallel`, `browser` ou `disabled`; o Parallel é acessado via MCP em `https://search.parallel.ai/mcp` | `src/server/dot-agent.ts:181,275,292`; `src/server/parallel.ts:9-19,168` |
| Leitura de página pelo serviço browser: JS desligado, só GET, no máximo 50 recursos, timeout de 40 s, texto cortado em 30k, screenshot JPEG | `src/browser/index.ts:28-109` |
| Computer por Dot: ações `navigate read snapshot screenshot click type key scroll files_list files_read files_write exec` e versões `human_*`, expostas como `computer_<ação>` | `src/shared/computer-types.ts:49-106`; `src/server/computer-tools.ts:14` |
| Permissões browser/files/shell por Dot, todas desligadas no início; takeover humano com `take` e `release`; log de auditoria | `src/server/computer-service.ts:53-60`; `src/server/computer-routes.ts:40-43`; `src/server/computer-store.ts:10` (`computer_audit`); `docs/COMPUTERS.md` |
| Conexões MCP por Dot (Streamable HTTP). Ferramenta sem `readOnlyHint` exige aprovação; cada ferramenta pode ser ligada ou desligada | `src/server/connections.ts:40,188-198`; `src/server/connection-tools.ts:32` (`approval_required`) |
| Composio (apps reais do dono), com allowlist de toolkits por Dot | `src/server/composio.ts`; `src/server/composio-tools.ts` |
| Tarefas agendadas e em background: `Runner` com lease de 180 s, intervalo de 60 s a 1 ano | `src/server/store.ts:16-17`; `src/server/app.ts:13,110-185`; `src/server/index.ts:75-91` |
| Voz via OpenAI Realtime (`/v1/realtime/calls`, transcrição `gpt-4o-mini-transcribe`), com rota que delega trabalho ao agente | `src/server/voice.ts:81-114`; `src/server/workspace-routes.ts:178-221` |
| Slack via Channels SDK, com allowlist de time e de usuários e um Dot fixo | `src/server/slack-channel.ts`; `src/server/platform.ts:59-78` |
| "Learned skills" do Intelligence (`copilotkit_load_skill`, `copilotkit_read_skill_file`) | `src/server/tanstack-tools.ts:21-49`; `src/server/learning.ts` |
| Autosave do editor, com checagem de revisão | `src/client/editor/autosave.ts`; `use-page-autosave.ts` |

## 5. Modelo de extensão, integrações e APIs expostas

**Rotas HTTP:**
- **Estado, tarefas, settings e memórias** (`src/server/app.ts`): `GET /api/state`, `POST|GET /api/tasks`, `POST /api/tasks/:id/actions`, `PUT /api/tasks/:id/schedule`, `PATCH /api/settings`, `POST|PUT|DELETE /api/memories`.
- **Computer** (`src/server/computer-routes.ts`): `/api/dots/:id/computer` com `permissions`, `start`, `stop`, `take`, `release` e `actions`.
- **MCP** (`src/server/connection-routes.ts`): `/api/dots/:id/connections`, `/api/connections/:id/{refresh,tools/:name}`, e aprovações e ações em `/api/conversations/:id/connection-*`.
- **Páginas** (`src/server/page-routes.ts`): `/api/spaces/:spaceId/pages*`, `/api/conversations/:id/{page,page-context,reviewed-page}`.
- **Workspace e voz** (`src/server/workspace-routes.ts`): `/api/workspace`, `/api/spaces`, `/api/dots`, `/api/conversations`, `/api/setup-telemetry`, `/api/voice/calls*`.
- **Runtime:** `ALL /api/copilotkit/*`.
- **Serviço browser** (`src/browser/index.ts`): `POST /browse`, `GET /health`.

**Protocolos e provedores:**
- AG-UI, via CopilotKit.
- MCP apenas como **cliente**. Não foi encontrado servidor MCP próprio.
- OpenAI Realtime para voz, fixo na OpenAI (`src/server/voice.ts:114,261`).
- LLM principal: qualquer endpoint OpenAI-compatível em modo chat-completions, via `OPENAI_BASE_URL` (padrão `https://api.openai.com/v1`).

**Pontos de extensão:**
- Um Dot novo, com instruções e ferramentas.
- Um servidor MCP externo.
- Um toolkit Composio.
- Não há sistema de plugins.

## 6. Estado, persistência e memória

**Banco local:**
- SQLite nativo do Node (`node:sqlite` / `DatabaseSync`), em modo WAL, com `busy_timeout=5000` (`src/server/store.ts:1,29-30`).
- Arquivo definido por `DATABASE_PATH`, padrão `data/opendots.sqlite`. No container fica em `/data/opendots.sqlite`, num volume nomeado (`Dockerfile`, `compose.yml`).
- As migrations são **ad hoc**: `ALTER TABLE ... ADD COLUMN` condicionado a `PRAGMA table_info` (`src/server/workspace.ts:28-46`). Não há ferramenta nem versão de schema.

**Tabelas:**
- `settings`, `tasks`, `runs`, `events`, `memories`, `setup_telemetry` (`store.ts:31-39`).
- `spaces`, `dots`, `thread_bindings`, `task_threads`, `calls`, `captures`, `dot_spaces` (`workspace.ts:22-27,56`).
- `pages`, `page_threads`, `page_reviews` (`pages.ts`).
- `mcp_connections`, `mcp_approvals`, `mcp_actions` (`connection-store.ts:18-20`).
- `computer_permissions`, `computer_audit` (`computer-store.ts`).

**Histórico das conversas:** fica **fora** do SQLite, nos Threads do CopilotKit Intelligence. Sem chave Intelligence, `requireReady()` falha com "Conversations require CopilotKit Intelligence" (`src/server/platform.ts:49,118-124`).

**"Memória" do agente:**
- É a tabela `memories(id,text,createdAt)`, com texto de até 2000 caracteres (`src/server/app.ts:211-241`).
- Não há busca nem ranking. Quando `memoryAllowed` está ligado no global e no Dot, **todas** as memórias entram no system prompt como `Preferences: ${JSON.stringify(...)}` (`src/server/dot-agent.ts:328-331`, `:364`). O Runner também recebe todas (`src/server/runner.ts:86`).

**PR #188 ("per-dot-model-and-auto-recall"):**
- A parte "per-dot model" está no código (`workspace.ts:35-36`; `dot-agent.ts:332,403`).
- Para "auto-recall", `grep -rni recall src/` só encontra `requireCall` em `src/server/voice.ts`; **não existe símbolo de recall**. O mais próximo é a injeção integral de memórias e as learned skills (`learning.ts`).
- O diff do PR: [NÃO-VERIFICADO], porque o clone é shallow.

**Computers:** volumes nomeados do supervisor guardam arquivos e perfil de browser por Dot (`compose.computers.yml`; `docs/COMPUTERS.md`).

## 7. Segurança, isolamento e supply-chain

### Resultado da lente REPO_ANALYSIS_PROTOCOL
- **threat-db:** `grep -i "copilotkit|opendots"` em `~/.claude/threat-db.yaml` não encontrou nada (exit 1).
- **`oss-forensics.mjs`** (scanner local, somente leitura): veredito "NÃO CLONAR (score 370)", com dois alertas vermelhos, ambos analisados abaixo.
  - **phone-home** (`src/server/setup-telemetry.ts`): é telemetria de setup **declarada**, enviada a `https://telemetry.copilotkit.ai/ingest` (`:85`) e documentada em `docs/TELEMETRY.md`.
    - Opt-out por `DO_NOT_TRACK=1/true`, `COPILOTKIT_TELEMETRY_DISABLED=1/true` ou `COPILOTKIT_TELEMETRY_SAMPLE_RATE=0` (`:151-164`).
    - **Vem ligada por padrão:** o compose usa `DO_NOT_TRACK:-0` e `SAMPLE_RATE:-1` (`compose.yml:18-19`).
    - O cliente só chama o endpoint local `/api/setup-telemetry` (`src/client/setup-telemetry.ts:13`).
  - **"ofuscação"** (`dot-agent.ts:364`): é o system prompt numa única linha longa, não código ofuscado.
  - **Julgamento:** nenhum sinal de malware. O vermelho vem da telemetria de produto, que é documentada e desligável.

### Autenticação (`src/server/app.ts`, `src/server/index.ts`)
- Bearer `OWNER_TOKEN` comparado com `timingSafeEqual` (`app.ts:72-85`).
- Bind fora de loopback exige token de 24 caracteres ou mais (`index.ts:21-27`).
- Sem token, só aceita Host loopback ou o de `APP_ORIGIN` (`app.ts:58-65`).
- Bloqueia Origin fora da allowlist e `sec-fetch-site: cross-site` (`:66-71`).
- Exige JSON em métodos de escrita (`:86-90`) e limita o body a 1 MB (`:31-37`).
- Os tokens do browser e do supervisor também exigem 24 caracteres ou mais (`src/browser/index.ts:10-12`; `deployment/computers/harden-supervisor.mjs:16`).

### Isolamento
- **`compose.yml`:** `cap_drop: ALL` e `no-new-privileges` no app e no browser. O browser roda com `read_only: true`, tmpfs `/tmp` e a rede `browser-link` com `internal: true`. As portas só são publicadas em `127.0.0.1`.
- **O supervisor monta o socket do Docker** (`compose.computers.yml:32`, variável `ENGINE_SOCKET` com padrão `/var/run/docker.sock`). Isso equivale a controle de root do host pelo supervisor. Os containers filhos usam `COMPUTER_NETWORK: ''` e 2 GB de RAM por padrão.
- **Guarda de SSRF do browser** (`src/browser/security.ts`): só http/https, sem credenciais na URL, só portas 80/443. Bloqueia localhost, `.local` e faixas privadas/especiais v4/v6, com DNS validado antes e depois da navegação (`src/browser/index.ts:50,96`).
- **Conexões MCP não têm guarda de SSRF:** só validam o protocolo http(s) e a ausência de credenciais embutidas (`src/server/connections.ts:20-29`), sem bloquear IP privado. O token MCP fica em texto puro em `mcp_connections.token`.
- **Defesa contra prompt injection:** o system prompt manda tratar páginas e saídas de ferramentas como dados não confiáveis (`dot-agent.ts:364`). Mensagens `system`/`developer` vindas do cliente são descartadas (`dot-agent.ts:381-386`).

### Segredos
- O `.env.example` **não foi lido**: a denylist de segredos do harness bloqueou o arquivo.
- Nomes de variáveis levantados no código (`process.env` em `src/`) e em `compose*.yml`, sem valores:
  - **Servidor:** `HOST`, `PORT`, `NODE_ENV`, `DATABASE_PATH`, `AGENT_RUN_TIMEOUT_MS`.
  - **Dono e origem:** `OWNER_TOKEN`, `OWNER_ID`, `APP_ORIGIN`.
  - **Intelligence:** `INTELLIGENCE_API_KEY`, `CPK_INTELLIGENCE_API_KEY`, `INTELLIGENCE_API_URL`, `INTELLIGENCE_GATEWAY_WS_URL`, `INTELLIGENCE_WS_URL`.
  - **Telemetria:** `CPK_TELEMETRY_ID`, `DO_NOT_TRACK`, `COPILOTKIT_TELEMETRY_SAMPLE_RATE`, `COPILOTKIT_TELEMETRY_DISABLED`.
  - **Modelo:** `OPENAI_API_KEY`, `OPENAI_BASE_URL`, `OPENAI_MODEL`.
  - **Pesquisa e browser:** `WEB_SEARCH_PROVIDER`, `PARALLEL_API_KEY`, `BROWSER_URL`, `BROWSER_SECRET`, `BROWSER_HOST`, `BROWSER_PORT`.
  - **Composio:** `COMPOSIO_API_KEY`.
  - **Computers:** `COMPUTER_SUPERVISOR_URL`, `COMPUTER_SUPERVISOR_TOKEN`, `COMPUTER_TOKEN`, `COMPUTER_NAMESPACE`, `COMPUTER_MEMORY_BYTES`, `COMPUTER_RUNTIME`, `ENGINE_SOCKET`.
  - **Voz:** `VOICE_API_KEY`, `VOICE_MODEL`, `VOICE_NAME`.
  - **Slack:** `SLACK_CHANNEL_NAME`, `SLACK_TEAM_ID`, `SLACK_USER_IDS`, `SLACK_DOT_ID`.

### `SECURITY.md`
Declara o modelo single-owner e que o projeto "not a security-audited autonomous agent". Recomenda auth + HTTPS em deploy remoto e não expor o serviço browser. Não há SLA nem bounty.

### Supply-chain
- `renovate.json` usa só `config:recommended`.
- `package-lock.json` está em lockfileVersion 3, e todos os 1136 `resolved` apontam para `registry.npmjs.org`.
- `hasInstallScript` aparece em `@scarf/scarf` 1.4.0 (postinstall de analytics de instalação, puxado por `@copilotkit/react-core` e `@copilotkit/runtime`; `package-lock.json:1051,1846,5150`), em `esbuild` e em `fsevents`.
- O `package.json` do projeto não tem `preinstall` nem `postinstall`.
- `Dockerfile`: multi-stage sobre `node:24-bookworm-slim`, **tag sem digest**, com `USER node`. O estágio browser roda `npx playwright install --with-deps chromium`.
- O supervisor é construído a partir do OpenBot preso por SHA, mas a base `oven/bun:1.3.14-alpine` também não tem digest.
- O CI não roda `npm audit` (seção 8).

## 8. Observabilidade, testes, CI e maturidade

**Observabilidade:**
- `console.error` com mensagens sanitizadas (`src/server/app.ts:242-251`; `safeFailure` em `slack-channel.ts`).
- Telemetria de setup para a CopilotKit, com consultas HogQL em `docs/telemetry/*.sql`.
- Auditoria das ações de computer (`computer_audit`).
- Não há métricas, tracing nem logger estruturado.

**Testes:**
- 56 arquivos em `tests/`, mais `tests/fixtures/`. Cerca de 308 casos `it(`/`test(` (contagem por grep), sem `skip`, `only` ou `todo`.
- Todos rodam em vitest, como unitários ou integração em processo: SQLite `:memory:`, fetch e transport injetados, `react-test-renderer` e fixture de stream do modelo (`tests/fixtures/model-stream.ts`).
- `tests/fixtures/learning-skills.zip` é sintético, com 2 entradas.
- Não há e2e nem testes contra serviços reais.
- `npm test` força `DO_NOT_TRACK=1`.

**CI** (`.github/workflows/ci.yml`):
- Roda em push e PR, com `permissions: contents: read` e Node 24.
- Passos: `npm ci`, knip (só relatório), checagem de formato, lint, typecheck, test e build.
- Não roda cobertura, `npm audit` nem build de imagem Docker.

**Maturidade:**
- Contagem de commits, contribuidores e idade: [NÃO-VERIFICADO], porque o clone é shallow. O HEAD é o merge do PR #188, feito por "Nathan Tarbert".
- O número do PR sugere 188 PRs ou mais no histórico (inferência).
- O projeto é declarado descontinuado (`README.md:13,22`).
- Stars e data de criação: [NÃO-VERIFICADO], pois o GitHub não foi consultado.

## 9. Limitações e lacunas observadas

1. **Descontinuado.** Este repo é um snapshot; o desenvolvimento seguiu no OpenBot (`README.md:22,43`).
2. **Dependência obrigatória de serviço em nuvem.** Sem chave CopilotKit Intelligence não há conversa, e o histórico fica no terceiro (`src/server/platform.ts:49,118-124`; `index.ts:92-94`).
3. **Telemetria ligada por padrão** (`compose.yml:18-19`), além do postinstall do `@scarf/scarf` nas dependências.
4. **Memória ingênua.** Todas as memórias entram no prompt a cada execução, sem recall e sem limite de quantidade (`dot-agent.ts:328-331,364`). O nome do PR #188 fala em "auto-recall", mas não há símbolo de recall em `src/`.
5. **Single-owner**, sem multiusuário nem RBAC (`SECURITY.md`; `OWNER_ID` fixo em `platform.ts:84-87`).
6. **Supervisor com acesso ao socket do Docker**, o que equivale a root do host (`compose.computers.yml:32`).
7. **MCP sem guarda de SSRF**, com token em texto puro no SQLite (`connections.ts:20-29`).
8. **Voz presa à OpenAI.** O LLM principal aceita qualquer endpoint OpenAI-compatível, mas só em chat-completions (`dot-agent.ts:332-337`; `voice.ts:114`).
9. **Pinning parcial.** As imagens base não têm digest, e a maioria das dependências usa `^`.
10. **Migrations ad hoc**, sem versionamento de schema (`workspace.ts:28-46`).
11. **Sem e2e.** Computer, Slack, voz e Composio ao vivo não são testados no CI.
12. **Computers exigem Docker Engine com BuildKit** e build do OpenBot a partir do git. No Windows, o socket padrão Unix provavelmente exige ajustar `ENGINE_SOCKET` [NÃO-VERIFICADO].
13. **GPU local:** não é usada. Não há torch, CUDA, ollama nem llama.cpp nas dependências (`package.json`).

## 10. Lentes executadas e skips

| lente | estado | justificativa |
|---|---|---|
| **REPO_ANALYSIS_PROTOCOL** (agente-avaliador-repo) | **EXECUTADA** | Leitura do clone: protocolo, grep no threat-db, `git log`/`ls-files`/`rev-parse`, `wc -l`, leitura e grep de `package.json`, `Dockerfile`, `compose*.yml`, `ci.yml`, `renovate.json`, `SECURITY.md`, `README.md`, `docs/*.md` e dos arquivos de `src/` citados; grep no lockfile; contagem de testes; `unzip -l` da fixture; `oss-forensics.mjs` (somente leitura). O coordenador reconferiu por amostragem 9 alegações de peso (licença, descontinuação, `requireReady`, injeção de memórias, socket do Docker, validação MCP, padrão de telemetria, ausência de recall, shallow e número de testes, scarf, base do Dockerfile); todas bateram. |
| **REA** (reverse-engineer-anything) | **SKIP** | Não há binário distribuído a analisar. O alvo é código-fonte TS legível, e os containers do OpenBot são referências por SHA, não artefatos baixados. |
| **mimic** (API dinâmica/tráfego) | **SKIP** | Não há API viva a capturar, e a tarefa proíbe executar o repo. As rotas foram levantadas estaticamente (seção 5). |

**Não executado (por regra ou por limitação):**
- `npm install`, testes, build e qualquer container do repo: proibido pela tarefa.
- Leitura do `.env.example`: bloqueada pela denylist.
- Diff do PR #188: o clone é shallow.
- Metadados do GitHub: sem consulta à rede.
- `osv-gate`.
- Leitura integral de `src/client`: a UI foi lida pela estrutura e por grep.
