# TrustClaw: relatório factual de engenharia reversa (lente de repositório)

> Alvo: `github.com/ComposioHQ/trustclaw` (pedido como ComposioHQ/trustclaw; `git remote -v` e `package.json` apontam para o mesmo repositório, sem redirecionamento) @ `5b254d6e302b7ef8071e1084c20b4f188d61008b` (commit de 2026-11-16 21:15:01 -0800, "feat(auth): add invite-only signup mode for production deployments (#28)").
> Clone lido: `C:/Users/<usuario>/espectro-repos/trustclaw` (clone raso, somente leitura; nenhum código do alvo foi executado).
> Os caminhos abaixo são relativos à raiz do clone. "(só doc)" quer dizer que a afirmação vem de README/CLAUDE.md/comentário e não foi conferida no código que a implementa. `[NÃO-VERIFICADO]` quer dizer que não foi conferida.
> Escopo: só descrição. Não há comparação com nenhum outro sistema.

## 1. Identificação

| item | valor | fonte |
|---|---|---|
| Nome | TrustClaw, "Your AI that does things while you sleep. _Securely._" | `README.md` |
| Pacotes | app `trustclaw` 0.1.0 (`private: true`); CLI `@composio/trustclaw` 0.4.0 com binário `trustclaw` | `package.json`, `cli/package.json` |
| Autor | "Composio" nos manifests; titular do copyright no `LICENSE` é uma pessoa física | `package.json`, `cli/package.json`, `LICENSE` |
| Licença | MIT (raiz e CLI) | `LICENSE`, `cli/LICENSE` |
| Tamanho | 320 arquivos versionados; 15.339 linhas em `src/**/*.ts(x)`; 2.348 linhas em `cli/src/*.ts` (medido com `git ls-files` + `wc -l`) | clone |
| Origem declarada | "Inspired by OpenClaw, rebuilt for security" (só doc). No código, comentários de proveniência citam trechos adaptados do openclaw (poda de contexto) e do pi-mono (heurística de tokens) | `README.md`; `src/server/api/routers/trustclaw/agent/context/context-pruning.ts` l.1-2; `context/token-estimation.ts` l.1 |
| Runtime | Node `>=22.12.0 <23 \|\| >=24.0.0`, pnpm 10.28.2; scaffold create-t3-app 7.40.0 | `package.json` (`engines`, `packageManager`, `ct3aMetadata`) |

## 2. Propósito e público

- Assistente pessoal de IA 24/7 que conversa pela web ou pelo Telegram, guarda memória de longo prazo e executa tarefas agendadas por cron, com ferramentas de terceiros via Composio (`README.md`; entradas reais em `src/app/api/chat/route.ts`, `src/app/api/telegram-webhook/route.ts`, `src/app/api/cron/trustclaw/execute/route.ts`).
- Público: quem quer **self-host na Vercel**, por botão de template ou por `npx @composio/trustclaw deploy` (`README.md`, `cli/README.md`); contribuidores (`CONTRIBUTING.md`, `CLAUDE.md` com 652 linhas de convenções para agentes de código, medido).
- Modelo de uso: **uma instância de agente por usuário** (`ComposioClawInstance.userId @unique` em `prisma/schema.prisma`). Vários usuários podem se cadastrar no mesmo deploy (cadastro aberto por padrão: `ALLOW_OPEN_SIGNUP` default `"true"` em `src/env.ts`).

## 3. Arquitetura e stack

- **App único Next.js 15 (App Router) + React 19**, toda a lógica de servidor em tRPC 11 dentro do próprio app (`package.json`; `src/server/api/root.ts`, `src/app/api/trpc/[trpc]/route.ts`). SSE do tRPC fecha em 50 s para não estourar o limite da função (`src/server/api/trpc.ts`, `maxDurationMs: 50_000`).
- **Agente**: `ToolLoopAgent` do Vercel AI SDK v6 (`ai` ^6.0.78), limite `stepCountIs(100)`, montado por `prepareAgentRun` (`src/server/api/routers/trustclaw/agent/setup.ts`). Modelo é string `anthropic/<id>` roteada pelo AI Gateway; não há SDK Anthropic/OpenAI direto nas dependências (`package.json`, `setup.ts`). Modelos aceitos: `claude-sonnet-4-5-20250929`, `claude-opus-4-6`, `claude-haiku-4-5-20251001` (`src/server/api/routers/trustclaw/createInstance.schema.ts`, `ALLOWED_ANTHROPIC_MODELS`).
- **Prompt caching**: `cacheControl: ephemeral` no system prompt e na última mensagem de histórico antes da nova mensagem do usuário (`setup.ts`).
- **Ferramentas**: sessão Composio por usuário (`composio.create(userId, { manageConnections: { waitForConnections: true } })` + `session.tools()`) mais 3 ferramentas próprias e, se habilitado, `glen_search`; todo `execute` é embrulhado por `sanitizeToolResults` que troca surrogates Unicode inválidos (`setup.ts`; `src/server/clients/composio.ts` usa `VercelProvider`).
- **Persistência**: Prisma 7 + Postgres + extensão `vector` (`prisma/schema.prisma`, `previewFeatures = ["postgresqlExtensions"]`; adapter `@prisma/adapter-pg`).
- **Redis opcional** (`ioredis`, `resumable-stream`): streams retomáveis, chave do stream ativo, dedupe de updates do Telegram e sinal de aborto (`src/server/clients/redis.ts`, `src/app/api/chat/stream-store.ts`).
- **Auth**: Better Auth com email+senha e plugin `username`, sem provedor OAuth de login, sem verificação de email (`src/server/auth.ts`).
- **Cron**: biblioteca `croner` para validar expressões e calcular próxima execução (`src/server/api/routers/trustclaw/agent/tools/cron-utils.ts`); `moment`/`moment-timezone` também estão nas dependências (`package.json`).
- **Frontend**: Tailwind 4, shadcn/ui (Radix), framer-motion, react-hook-form, Zustand, react-virtuoso, react-markdown (`package.json`, `components.json`, `src/components/ui/`).
- **Env** validado por `@t3-oss/env-nextjs`; `SKIP_ENV_VALIDATION` é ignorado em produção (`src/env.ts`).
- **CLI separada** em `cli/` (deps: `@clack/prompts`, `commander`, `open`), executa `git`, `npx vercel`, `npx prisma` via `child_process` (`cli/package.json`, `cli/src/cron-config.ts`, `cli/src/migrate.ts`, `cli/src/stores.ts`).

## 4. Funcionalidades principais

- **Chat web** com streaming (`agent.stream` + `smoothStream`), parada pelo `request.signal` e retomada de stream via `GET /api/chat?streamId=` quando há Redis (`src/app/api/chat/route.ts`).
- **Bot Telegram** só em chat privado; vínculo por token aleatório de 16 bytes com TTL de 15 min enviado em `/start <token>`; resposta em background via `after()`; mensagens de progresso por passo; uma mensagem nova aborta a geração anterior da mesma instância (`src/app/api/telegram-webhook/route.ts`, `src/server/api/routers/trustclaw/linkTelegram.ts`).
- **Ferramentas próprias do agente**: `memory_save`, `memory_search`, `schedule` (create/list/delete) (`src/server/api/routers/trustclaw/agent/tools/index.ts`, `schedule.ts`). Criar cron só existe pela ferramenta do agente; a UI/tRPC lista, liga/desliga e apaga (`getCronJobs`, `toggleCronJob`, `deleteCronJob` em `src/server/api/routers/trustclaw/index.ts`).
- **Ferramentas Composio via "Tool Router"**: o system prompt instrui o fluxo `COMPOSIO_SEARCH_TOOLS` → `COMPOSIO_MANAGE_CONNECTIONS` → `COMPOSIO_WAIT_FOR_CONNECTIONS` → `COMPOSIO_MULTI_EXECUTE_TOOL`, com `COMPOSIO_REMOTE_WORKBENCH` ("persistent Python sandbox") para dados grandes (`src/server/api/routers/trustclaw/agent/system-prompt.ts` l.47-80). A UI também renderiza `REMOTE_BASH_TOOL` (`src/app/(authenticated)/dashboard/_components/tool-results/workbench/schema.ts`). O número "1000+ integrações" é do README (só doc).
- **Gestão de contexto em 3 camadas** (conferida no código):
  1. *Poda* antes de cada turno: a partir de 30% da janela (estimada em chars/4, janela fixa de 200k tokens) corta resultados de ferramenta > 4.000 chars para cabeça+cauda de 1.500; a partir de 50% substitui resultados ≥ 50.000 chars por placeholder; protege as 3 últimas respostas do assistente (`context/context-pruning.ts`, `context/context-window.ts`).
  2. *Memory flush*: perto do limite (janela − 20k reserva − 4k) roda um turno separado só com `memory_save`/`memory_search`, até 3 passos e 1.000 tokens de saída, com claim atômico no contador (`compaction/memory-flush.ts`, `context/token-estimation.ts`).
  3. *Compactação* por sumarização, com resumo em estágios e fusão quando grande, mantendo ~20k tokens recentes (`compaction/run-compaction.ts`, `compaction/prompts.ts`). Ambos rodam fire-and-forget após a resposta (`context/build-context.ts`, `runPostResponseTasks`).
- **Onboarding** em passos (nome, estilo de escrita, personalidade, emoji, "lore", modelo, integrações, Telegram, glen), estado persistido em `OnboardingState` (`src/app/(authenticated)/dashboard/_components/onboarding/`, `prisma/schema.prisma`, `saveOnboardingState.ts`).
- **Memória de equipe glen** (opcional, `GLEN_ENABLED`): ferramenta `glen_search` e gravação de cada turno em `https://app.tryglen.com/api/mcp/trpc/turn` com idempotência pelo id da mensagem (`src/server/clients/glen.ts`, `glen.consts.ts`).
- **Painel admin de convites** em `/dashboard/admin/invites` (`src/app/(authenticated)/dashboard/admin/invites/page.tsx`).
- **CLI de deploy**: fork do repositório via API do GitHub, projeto Vercel, Neon Postgres via `vercel integration add neon`, Redis opcional, geração de segredos, `prisma db push`, ajuste de plano, deploy, setup do Telegram; reaproveita variáveis já presentes no projeto para pular perguntas em reexecuções (`cli/src/deploy.ts`, `github.ts`, `stores.ts`, `env-vars.ts`, `migrate.ts`, `telegram-setup.ts`).

## 5. Modelo de extensão, integrações e APIs expostas

- **Extensão de capacidades = catálogo Composio**, com uma `COMPOSIO_API_KEY` global do deploy; cada usuário tem suas conexões OAuth na Composio indexadas pelo `userId` (`src/server/clients/composio.ts`; `composio.create(instance.userId, ...)` em `setup.ts`; `session.authorize(toolkit, { callbackUrl })` em `src/server/api/routers/toolkits/getAuthLink.ts`). Não há sistema de plugins, skills ou MCP próprio no repo (nenhum arquivo correspondente em `git ls-files`, medido).
- **tRPC** (`src/server/api/root.ts`): `health.ping`; `toolkits.getToolkits`, `toolkits.getAuthLink`; `trustclaw.*` com 17 procedimentos (`getInstance`, `getStatus`, `createInstance`, `updateSettings`, `deleteInstance`, `linkTelegram`, `unlinkTelegram`, `getCronJobs`, `toggleCronJob`, `deleteCronJob`, `getHistory`, `getStreamingMessage`, `getMemories`, `getIntegrationAuthLinks`, `saveOnboardingState`, `saveGlenConnection`, `checkConnectionStatus`) e sub-router `trustclaw.admin` com `createInviteCode`, `listInviteCodes`, `revokeInviteCode` (`src/server/api/routers/trustclaw/index.ts`, `admin/index.ts`). Ocorrências medidas nos routers: 38 `protectedProcedure`, 6 `adminProcedure`, 2 `publicProcedure` (grep, inclui imports).
- **Rotas HTTP**: `/api/auth/[...all]` (Better Auth), `/api/trpc/[trpc]`, `/api/chat` (POST/GET), `/api/telegram-webhook` (POST), `/api/cron/trustclaw` (GET, dispatcher) e `/api/cron/trustclaw/execute` (POST, executor) (`src/app/api/`).
- **Exports do módulo agente**: `prepareAgentRun`, `computeNextRunAt`, `validateCronExpression` (`src/server/api/routers/trustclaw/agent/index.ts`).
- **Integrações externas chamadas pelo servidor**: AI Gateway (LLM e embeddings `openai/text-embedding-3-large` com 1024 dimensões), Composio, Telegram Bot API, glen (`setup.ts`, `tools/memory-search.ts`, `src/server/clients/telegram.ts`, `src/server/clients/glen.ts`).
- **Convenções para agentes de código** (só doc): `CLAUDE.md` recomenda Context7 MCP e shadcn MCP/CLI, regra mobile-first e padrões de erro do frontend; há também `src/app/api/cron/trustclaw/CLAUDE.md` e `src/server/api/routers/trustclaw/agent/CLAUDE.md`.

## 6. Estado, persistência e memória

- **Modelos Prisma**: `User`, `Session`, `Account`, `Verification` (Better Auth), `InviteCode`, `ComposioClawInstance` (modelo, vínculo Telegram, prompts de identidade `soulPrompt`/`identityPrompt`/`userPrompt`, contadores e último resumo de compactação), `Message` (role, `content` JSON, `source` web/telegram/cron, `messageType` regular/compaction_summary/memory_flush/hidden, tokens de entrada/saída/cache), `Memory` (`embedding VECTOR(1024)`), `CronJob` (expressão, prompt, fuso, `lockedAt`/`lockedBy`/`lastError`), `OnboardingState` (`prisma/schema.prisma`).
- **Schema aplicado por `prisma db push --accept-data-loss`** no `build` do app e na CLI; só existe 1 migração versionada (`prisma/migrations/20260513000000_add_invite_code/migration.sql`; 2 arquivos em `prisma/migrations`, medido) (`package.json` script `build`; `cli/src/migrate.ts`).
- **Histórico**: cada turno cria a mensagem do usuário e pré-cria a do assistente, atualizada no `onFinish` com texto e partes `dynamic-tool` (input e output de cada chamada) e tokens (`setup.ts`). O contexto carrega só `messageType: "regular"` desde a última compactação, até 200 mensagens mais recentes (`context/build-context.ts`, `MESSAGE_SAFETY_CAP = 200`).
- **Memória vetorial**: `memory_save` grava texto + embedding por SQL cru; `memory_search` e a injeção automática no system prompt usam distância de cosseno pgvector (`<=>`), top 5 e corte de similaridade > 0,5 (`tools/memory-save.ts`, `tools/memory-search.ts`, `system-prompt.ts` seção "Relevant Memories").
- **Redis**: chave `streaming:<instanceId>` com TTL, claim `SET NX EX` do `update_id` do Telegram, marcador da geração ativa para aborto, contadores de rate limit, armazenamento do rate limit do Better Auth (`src/server/clients/redis.ts`, `src/server/clients/rate-limit.ts`, `src/server/auth.ts`).
- **Segredo do glen** do usuário cifrado com `symmetricEncrypt` usando `BETTER_AUTH_SECRET`; se o segredo mudar, o glen deixa de funcionar e o chat segue (`saveGlenConnection.ts`, `src/server/clients/glen.ts`).
- **Apagar instância** remove mensagens, crons, memórias e a instância numa transação (`deleteInstance.ts`).

## 7. Segurança, isolamento e permissões

- **Modelo declarado** (só doc, `README.md` "Security model"): credenciais cifradas e geridas pela Composio, nenhuma chave bruta entregue ao agente, execução em sandbox remoto, sem shell local, "Full action log", revogação "One click". O que dá para conferir neste repo:
  - O agente recebe ferramentas da sessão Composio, não tokens OAuth (`setup.ts`). O isolamento do sandbox remoto fica do lado Composio e **não é conferível** a partir deste repositório.
  - Há sim um shell/execução de código, remoto: `REMOTE_BASH_TOOL` e `COMPOSIO_REMOTE_WORKBENCH`, que o próprio system prompt descreve como "persistent Python sandbox - variables persist across calls", em tensão com o "gone when the task is done" do README (`system-prompt.ts` l.78-80, `README.md`).
  - "Full action log": não há tabela de auditoria; o registro é o histórico `Message` com input/output das ferramentas por instância (`prisma/schema.prisma`, `setup.ts`).
  - "Revocation: One click": nenhum código do repo revoga conexões Composio; `deleteInstance` apaga só dados locais (grep por `revoke|disconnect` fora de convites, medido; `deleteInstance.ts`).
- **Sem gate de aprovação humana por ferramenta**: o loop roda até 100 passos sem confirmação (`setup.ts`). A defesa contra prompt injection é textual no system prompt: não criar cron a partir de conteúdo externo, tratar `<scheduled-task>`, resumo de compactação e retorno do glen como conteúdo não confiável (`system-prompt.ts` l.127-153; `glen.ts`). Memórias salvas pelo próprio agente são reinjetadas no system prompt sem filtro (`setup.ts`, `system-prompt.ts` l.203-205).
- **Autenticação de rotas**: cron dispatcher e executor exigem `Authorization: Bearer <CRON_SECRET>` com `timingSafeEqual` e recusam (503) se o segredo faltar; **em `NODE_ENV=development` ficam sem autenticação** e aceitam `?now=` para simular horário (`src/app/api/cron/trustclaw/route.ts`, `execute/route.ts`). Webhook Telegram compara o header `x-telegram-bot-api-secret-token` em tempo constante (`telegram-webhook/route.ts`). Executor de cron só roda jobs cujo `lockedBy` bate com o `invocationId` (fencing).
- **Admin**: `adminProcedure` exige `session.user.id === ADMIN_USER_ID` (`src/server/api/trpc.ts` l.65).
- **Cadastro por convite** (opt-in): com `ALLOW_OPEN_SIGNUP=false`, o hook `user.create.before` consome atomicamente um código não usado e não expirado (`updateMany` com `count === 1`) (`src/server/auth.ts`). O consumo acontece antes da criação do usuário; se a criação falhar depois, o código fica marcado como usado [NÃO-VERIFICADO: comportamento transacional do Better Auth].
- **Rate limiting**: janela fixa com `INCR`/`EXPIRE` por usuário e tipo; defaults chat 20/min e 500/dia, cron 100/dia, Telegram 20/min; `RATE_LIMIT_FAIL_MODE` `open` em dev e `closed` fora; sem Redis cai no modo de falha (`src/server/clients/rate-limit.ts`, `src/env.ts`). Better Auth tem limite próprio: 100/60 s global, 5/10 s em `/sign-in/username`, 5/60 s em `/sign-up/email` (`src/server/auth.ts`).
- **Headers HTTP**: X-Frame-Options DENY, nosniff, HSTS com preload, Permissions-Policy; CSP só em produção, com `script-src 'self' 'unsafe-inline'` (comentário admite nonce como correção pendente) e `connect-src 'self' *.composio.dev` (`next.config.js`).
- **Segredos gerados pela CLI**: `BETTER_AUTH_SECRET` (32 bytes base64), `CRON_SECRET` (32 bytes base64url), segredo do webhook Telegram (24 bytes hex) (`cli/src/env-vars.ts`, `cli/src/telegram-setup.ts`). O arquivo `.env.example` existe na raiz e não foi lido (bloqueado pela política de leitura de arquivos `.env*` desta análise).
- **Supply-chain**: `pnpm.onlyBuiltDependencies` limita scripts de instalação a `prisma`, `@prisma/client`, `sharp`, `unrs-resolver` (`package.json`). A migração da CLI roda `npx -y prisma@^7.3.0` (faixa de versão, sem pin exato) (`cli/src/migrate.ts`). Não há dependabot, CodeQL nem workflows (não existe `.github/`, medido).
- Divulgação de vulnerabilidades por email direto, sem issue pública (só doc: `README.md`).

## 8. Observabilidade, testes, CI e maturidade

- **Observabilidade**: só `console.*` (18 chamadas em `src/**/*.ts(x)`, medido); nenhuma lib de telemetria/APM (grep por sentry/opentelemetry/posthog/datadog/@vercel/analytics sem resultado, medido). Uso de tokens por mensagem fica gravado em `Message` (`prisma/schema.prisma`). `health.ping` existe em `src/server/api/routers/health/ping.ts`.
- **Testes**: nenhum. Não há framework de teste em `package.json`/`cli/package.json`, nem script `test`, nem arquivo de teste em `git ls-files` (os únicos casamentos de "test" são imagens e o componente `testimonials-section.tsx`, medido).
- **CI/CD**: nenhum workflow versionado (sem `.github/`, medido). Qualidade local por `pnpm check` (`next lint && tsc --noEmit`), `typecheck`, `format:check` com Prettier + plugin Tailwind (`package.json`, `prettier.config.js`, `eslint.config.js`). Deploy é responsabilidade da Vercel.
- **Maturidade**: app 0.1.0 privado; CLI 0.4.0; histórico raso no clone (só o último commit visível). Documentação extensa para humanos e agentes (`README.md`, `CONTRIBUTING.md`, `CLAUDE.md`, `cli/README.md`).

## 9. Limitações e lacunas observadas

- **Limites de plano Vercel divergem entre doc e código**: o README diz Hobby = 300 s e Pro = até 800 s; a CLI usa Hobby = 60 s e Pro = 300 s (comentário "Hobby caps function execution at 60s. Pro+ allows up to 300s") e reescreve `maxDuration` e `maxDurationMs` do tRPC conforme o plano, com commit automático (`README.md`; `cli/src/cron-config.ts` l.9-19, l.93-130). No commit analisado, `vercel.json` vem com cron diário `0 0 * * *` e as rotas de chat/Telegram/executor com `maxDuration = 60` (`vercel.json`, `src/app/api/chat/route.ts`, `telegram-webhook/route.ts`, `cron/trustclaw/execute/route.ts`).
- **Doc interna desatualizada**: `src/app/api/cron/trustclaw/CLAUDE.md` diz que o cron roda "every minute" (o `vercel.json` versionado é diário) e aponta `agent/run.ts`/`runAgent()`, arquivo que não existe (o executor chama `prepareAgentRun` + `agent.generate`).
- **Cron por instância roda em um único turno**: jobs devidos da mesma instância são concatenados em blocos `<scheduled-task>` e executados juntos; o resultado só chega ao usuário se houver Telegram vinculado (`cron/trustclaw/execute/route.ts`). Lock vencido é retomado após 10 min (`cron/trustclaw/route.ts`).
- **Janela de contexto fixa em 200k** para qualquer modelo (`context/context-window.ts`); estimativa de tokens por chars/4.
- **`build` faz `prisma db push --accept-data-loss`**: mudanças destrutivas de schema são aplicadas em todo deploy (`package.json`).
- **Emails não verificados** (`requireEmailVerification: false`), por isso o admin é casado por id (`src/server/auth.ts`; só doc no motivo: `README.md`).
- **Sem limite mensal nem billing**: o README recomenda adicioná-los para instâncias públicas (só doc).
- **Sem testes, sem CI, sem telemetria** (seção 8).
- **Código morto pequeno**: em `POST /api/chat`, o `if (!authResult)` nunca é alcançado, pois `getAuthenticatedInstance` lança erro (`src/app/api/chat/route.ts`).
- **Não conferível aqui**: comportamento do sandbox, cifragem de credenciais e trilha de ações do lado Composio; comportamento do glen.

## 10. Lentes executadas e skips

- **Lente executada**: só a de repositório (leitura estática do clone com Read/Grep/`git ls-files`/`git log -1`/`wc`/`sed`/`cat`). Nenhum código, build, teste, instalador ou script do alvo foi executado. Lentes REA (binário/runtime) e mimic (tráfego) não executadas: fora do escopo pedido e exigiriam rodar o alvo e ter contas Composio/Vercel.
- **Delegação**: leitura feita diretamente pelo coordenador, sem subagentes (exigência do brief).
- **Arquivo não lido**: `.env.example` (leitura negada pela política de permissão desta sessão).
- **Ponto de partida**: rascunho GhostCLI `docs/reverse-engineering/rascunhos-ghost/trustclaw.md` (zylos-next), não conferido. Das 87 afirmações em lista dele (medido por `grep -c '^- '`), **11 foram corrigidas ou removidas** e as lacunas `[NÃO CONSTA NO RESUMO]` foram preenchidas lendo o código. Exemplos:
  1. Procedimento admin "`revokeCode`": o nome real é `revokeInviteCode` (`src/server/api/routers/trustclaw/admin/index.ts`).
  2. Router health em "`src/server/api/routers/trustclaw/health/index.ts`": não existe; o caminho real é `src/server/api/routers/health/index.ts`.
  3. Limites "Hobby 300 s / Pro 800 s" como fato: é só doc; a CLI usa 60 s / 300 s e as rotas versionadas têm `maxDuration = 60` (`cli/src/cron-config.ts`).
  4. "Multiagente colaborativo via glen": removido. glen é um serviço externo de memória de equipe chamado por HTTP; não há múltiplos agentes cooperando no código, só uma instância por usuário (`src/server/clients/glen.ts`, `prisma/schema.prisma`).
  5. "Trilha de auditoria / log completo de ações" e "revogação em um clique" como garantias: rebaixados para (só doc); não há tabela de auditoria nem código de revogação de conexões Composio.
  6. "Sem shell" / "sandbox efêmero": o repo expõe `REMOTE_BASH_TOOL` e um workbench Python descrito como persistente (`system-prompt.ts`), o que contradiz parte do README.
  7. Fonte "(resumo)" para 320 arquivos e para tamanhos: substituída por medição com `git ls-files`/`wc -l`.
  8. Autoria "Sarah Simionescu, email (package.json, LICENSE)": os manifests dizem "Composio"; o nome pessoal é só o titular do copyright no `LICENSE`.
  9. Seção 10 do rascunho ("Multiagente, celular/remoto") não segue o modelo; o conteúdo válido foi realocado (Telegram em 4, mobile-first como só doc em 5) e o restante descartado.
  10. Cron listado como recurso do router tRPC: criação de cron só existe pela ferramenta `schedule` do agente; tRPC apenas lista/alterna/apaga.
  11. "Migração versionada presente" sem contexto: só há 1 migração e o schema é aplicado por `db push --accept-data-loss`.
- Itens acrescentados que o rascunho não tinha: fluxo de meta-ferramentas da Composio, parâmetros numéricos da poda/flush/compactação, embeddings 1024-d com corte 0,5, claim atômico e fencing do cron, cron sem autenticação em dev, ausência de gate de aprovação por ferramenta, defesas anti-injection só textuais, CSP com `unsafe-inline`, `onlyBuiltDependencies`, divergência da doc interna de cron, cifragem do segredo glen com `BETTER_AUTH_SECRET`.

## Funcionalidades marcantes

- **Cron serverless com claim atômico e fencing**: um `UPDATE ... RETURNING` reivindica jobs devidos ou com lock vencido (> 10 min), zera `nextRunAt`, agrupa por instância e despacha um POST por instância; o executor só aceita jobs com `lockedBy` igual ao `invocationId` e libera cada lock recalculando a próxima execução (`src/app/api/cron/trustclaw/route.ts`, `src/app/api/cron/trustclaw/execute/route.ts`).
- **Gestão de contexto em três camadas com limiares explícitos**: poda soft/hard de resultados de ferramentas, turno dedicado de memory flush com claim atômico e compactação por sumarização em estágios (`agent/context/context-pruning.ts`, `agent/compaction/memory-flush.ts`, `agent/compaction/run-compaction.ts`).
- **Memória vetorial pgvector por instância**, injetada automaticamente no system prompt a cada turno e acessível ao agente por `memory_save`/`memory_search` (`agent/tools/memory-search.ts`, `agent/tools/memory-save.ts`, `prisma/schema.prisma`).
- **Telegram com dedupe e preempção**: claim `SET NX EX` do `update_id` contra reenvios, processamento em `after()` e aborto da geração anterior quando chega mensagem nova (`src/app/api/telegram-webhook/route.ts`, `src/server/clients/redis.ts`).
- **CLI de deploy de um comando, idempotente**: fork, projeto Vercel, Neon, Redis opcional, segredos, `db push`, ajuste de cron/duração conforme o plano com commit automático e reaproveitamento de variáveis já configuradas (`cli/src/deploy.ts`, `cli/src/cron-config.ts`, `cli/src/env-vars.ts`).
- **Cadastro por convite com consumo atômico** no hook do Better Auth e painel admin casado por id de conta (`src/server/auth.ts`, `src/server/api/trpc.ts`, `src/server/api/routers/trustclaw/admin/`).
- **Rate limiting por usuário e por canal** com modo de falha configurável (`src/server/clients/rate-limit.ts`, `src/env.ts`).
- **Defesas textuais contra prompt injection persistente**: o system prompt proíbe agendar tarefas pedidas por conteúdo externo e trata tarefas agendadas, resumos de compactação e retornos do glen como não confiáveis (`agent/system-prompt.ts`, `src/server/clients/glen.ts`).
