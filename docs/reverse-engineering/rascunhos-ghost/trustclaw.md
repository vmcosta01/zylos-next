<!-- rascunho GhostCLI; modelo: z-ai/glm-5.3; repo trustclaw @ 5b254d6e302b7ef8071e1084c20b4f188d61008b 2026-11-16 21:15:01 -0800; resumo 40286 chars; gerado em 2026-12-02T11:43:30.142Z; NAO conferido no codigo -->
## 1. Identificação

- Nome do repositório: **TrustClaw** (`trustclaw`), descrito como "seu IA que faz coisas enquanto você dorme. _Com segurança._" (`README.md`)
- Organização: `ComposioHQ`, repositório em `github.com/ComposioHQ/trustclaw` (`package.json`)
- Versão do pacote principal: `0.1.0`; CLI publicada como `@composio/trustclaw` versão `0.4.0` (`package.json`, `cli/package.json`)
- Autor/contato: Composio / Sarah Simionescu, `sarah@composio.dev` (`package.json`, `LICENSE`)
- Licença: MIT (`LICENSE`)
- Commit analisado: `5b254d6e302b7ef8071e1084c20b4f188d61008b`, com 320 arquivos versionados (resumo)
- Inspirado em [OpenClaw](https://github.com/openclaw/openclaw), "reconstruído para segurança" (`README.md`)

## 2. Propósito e público

- Propósito: assistente pessoal de IA 24/7 com mais de 1000 ferramentas via **OAuth** e **execução em sandbox**, que conversa pela web ou Telegram, mantém memória de longo prazo e automatiza tarefas recorrentes via cron (`README.md`)
- Público-alvo: usuários que desejam **self-host** na Vercel ("deploy em um comando, ~2 minutos") e desenvolvedores que contribuem com o projeto (`README.md`, `CONTRIBUTING.md`)
- Posicionamento explícito como resposta deliberada aos problemas de segurança de agentes de IA executados localmente (`README.md`, seção "Security model")

## 3. Arquitetura e stack

- Framework: **Next.js 15** (App Router) + **React 19** (`README.md`, `package.json`)
- Backend: **tRPC** para toda a lógica de servidor, dentro do app Next.js (`src/server/api/`) (`CLAUDE.md`)
- Autenticação: **Better Auth** com usuário/senha (sem provedores OAuth para login) (`CLAUDE.md`)
- Banco: **Prisma** + Postgres + **pgvector** para memória vetorial (`prisma/schema.prisma`, `README.md`)
- LLM e embeddings via **Vercel AI Gateway** (IDs de modelo como strings, ex.: `'claude-sonnet-4-5-20250929'`), sem chaves Anthropic/OpenAI diretas (`CLAUDE.md`, `README.md`)
- Integrações de ferramentas via **Composio SDK** (`@composio/core`, `@composio/vercel`) (`README.md`, `package.json`)
- **Redis** (opcional) para streams resumíveis e rate limiting (`README.md`, `package.json` — `ioredis`, `resumable-stream`)
- Frontend: Tailwind CSS + shadcn/ui, Radix UI, lucide-react, framer-motion, react-hook-form + Zod, Zustand (`CLAUDE.md`, `package.json`)
- CLI separada em `cli/` (pacote próprio, com `commander`, `@clack/prompts`) para deploy em um comando (`cli/package.json`, `cli/README.md`)
- Arquitetura de runtime do agente: fluxo `prepareAgentRun → ToolLoopAgent` dentro do tRPC (`README.md`, diagrama de arquitetura)
- Ambiente validado com `@t3-oss/env-nextjs` (`src/env.ts` presente; `package.json`)
- Fluxo de data/hora padronizado em `moment.js` / `moment-timezone` (`CLAUDE.md`, `package.json`)

## 4. Funcionalidades principais

- Chat com o agente em dashboard Next.js ou via **bot do Telegram** (`README.md`)
- **Memória de longo prazo** em Postgres + pgvector (`README.md`)
- **Gestão de contexto em 3 camadas** (poda, flush de memória, compactação por sumarização) para conversas indefinidas (`README.md`)
- **1000+ integrações Composio** (Gmail, GitHub, Slack, Notion, Linear, Calendar, Drive, Stripe, HubSpot, …) vinculadas às contas conectadas do usuário (`README.md`)
- **Execução agendada via cron** para tarefas recorrentes (`README.md`; procedimentos `getCronJobs`, `toggleCronJob`, `deleteCronJob` em `src/server/api/routers/trustclaw/index.ts`)
- Ferramentas nativas do agente: `memory_save`, `memory_search`, `schedule` (`src/server/api/routers/trustclaw/agent/tools/index.ts`)
- Memória de equipe **glen** (opcional): turnos gravados na memória do time e ferramenta `glen_search` para o agente (`README.md`, `saveGlenConnection` em `src/server/api/routers/trustclaw/index.ts`)
- Onboarding com estado salvo (`saveOnboardingState`) (`src/server/api/routers/trustclaw/index.ts`)
- Vínculo de conta Telegram por usuário (`linkTelegram`, `unlinkTelegram`) (`src/server/api/routers/trustclaw/index.ts`)
- Histórico de mensagens e leitura de mensagens em streaming (`getHistory`, `getStreamingMessage`) (`src/server/api/routers/trustclaw/index.ts`)
- CLI `trustclaw deploy`: faz fork do repositório no GitHub, cria projeto Vercel, provisiona Postgres/pgvector (e opcionalmente Upstash Redis), gera segredos, sincroniza Prisma, dispara deploy e opcionalmente configura o bot Telegram (`cli/README.md`)

## 5. Modelo de extensão, integrações e APIs expostas

- Extensão de capacidades acontece via **catálogo Composio** (1000+ toolkits), acessado server-side com chave global `COMPOSIO_API_KEY` dentro de procedimentos tRPC (`CLAUDE.md`, `README.md`)
- Router `toolkits` expõe `getToolkits` e `getAuthLink` para listar integrações e gerar links de autenticação OAuth (`src/server/api/routers/toolkits/index.ts`)
- Router `trustclaw` expõe 17 procedimentos, incluindo `getInstance`, `createInstance`, `updateSettings`, `deleteInstance`, cron, memórias e histórico (`src/server/api/routers/trustclaw/index.ts`)
- Rota de webhook externo: `/api/telegram-webhook`, autenticada por `TELEGRAM_WEBHOOK_SECRET` (`README.md`)
- Rotas cron autenticadas por `CRON_SECRET` em `/api/cron/*` (`README.md`)
- Rotas Better Auth em `src/app/api/auth/[...all]/route.ts` e tRPC em `src/app/api/trpc/` (`CLAUDE.md`)
- Ferramentas customizáveis do agente centralizadas em `createCustomTools(instanceId, userTimezone)` (`src/server/api/routers/trustclaw/agent/tools/index.ts`)
- Exportações públicas do módulo agente: `prepareAgentRun`, `computeNextRunAt`, `validateCronExpression` (`src/server/api/routers/trustclaw/agent/index.ts`)
- Extensões de desenvolvimento recomendadas: Context7 MCP para docs e shadcn MCP/CLI para componentes (`CLAUDE.md`)

## 6. Estado, persistência e memória

- Persistência principal: **Postgres via Prisma**, com **pgvector** para memória vetorial; migração versionada `20260513000000_add_invite_code` presente (`prisma/schema.prisma`, `prisma/migrations/`)
- Memória do agente: gravação (`memory_save`) e busca (`memory_search`) com contexto injetado via `searchMemoriesForContext` (`src/server/api/routers/trustclaw/agent/tools/index.ts`)
- **Redis** opcional para streams resumíveis e flags de aborto (`REDIS_URL`) (`README.md`)
- Sessão Better Auth: modelo `{ user, session }`, sem org/projeto (`CLAUDE.md`)
- Estado de onboarding e conexão glen persistidos por usuário (`saveOnboardingState`, `saveGlenConnection`) (`src/server/api/routers/trustclaw/index.ts`)
- Gestão de contexto em 3 camadas para conversas longas (poda, flush de memória, compactação) (`README.md`)
- `CRON_SECRET` auto-injetado na Vercel; cron do agente calculado com `computeNextRunAt` e validado com `validateCronExpression` (`README.md`, `src/server/api/routers/trustclaw/agent/index.ts`)

## 7. Segurança, isolamento e permissões

- Modelo de segurança declarado: **somente OAuth** para credenciais (nenhuma senha armazenada/compartilhada), credenciais criptografadas e gerenciadas pela Composio, **nenhuma chave de API bruta entregue ao agente**, execução em **sandbox remoto** isolado (nada roda na máquina do usuário), sem shell de longa duração — injeção de prompt via e-mail não consegue executar `rm -rf` local (`README.md`, seção "Security model")
- Trilha de auditoria: "log completo de ações" declarado na tabela comparativa do README (`README.md`)
- Revogação de acesso em um clique (via OAuth/Composio) (`README.md`)
- **Rate limiting** por usuário com Redis nos entrypoints de chat, cron e Telegram, configurável por `RATE_LIMIT_CHAT_PER_MINUTE`, `RATE_LIMIT_CHAT_PER_DAY`, `RATE_LIMIT_CRON_PER_DAY`, `RATE_LIMIT_TELEGRAM_PER_MINUTE`, `RATE_LIMIT_FAIL_MODE` (padrão `open` em dev, `closed` caso contrário) e `RATE_LIMIT_ENABLED` (`README.md`)
- **Cadastro por convite** (opt-in): `ALLOW_OPEN_SIGNUP=false` + `ADMIN_USER_ID`; novos usuários precisam de código de convite não utilizado; admin cria/revoga códigos em `/dashboard/admin/invites`; admin é casado por id de conta porque e-mails não são verificados (`README.md`; `createInviteCode`, `listInviteCodes`, `revokeCode` em `src/server/api/routers/trustclaw/admin/index.ts`)
- Recomendação explícita para instâncias públicas: adicionar cap mensal de mensagens/tool-calls por usuário e billing server-side (`README.md`)
- Divulgação de vulnerabilidades por e-mail direto (`sarah@composio.dev`), sem issue pública (`README.md`, `CONTRIBUTING.md`)
- Segredos de sessão (`BETTER_AUTH_SECRET`, 32+ bytes) e de cron (`CRON_SECRET`) gerados automaticamente pelo CLI (`README.md`, `cli/README.md`)
- Permissões tRPC: procedimentos `publicProcedure` e `protectedProcedure` (`CLAUDE.md`)

## 8. Observabilidade, testes, CI e maturidade

- Lint e checagem de tipos: `pnpm lint` (ESLint), `pnpm typecheck` (tsc), `pnpm check` (lint + tsc) (`package.json`, `CONTRIBUTING.md`)
- Formatação: Prettier com plugin Tailwind (`package.json`)
- Saúde: router `health` com procedimento `ping` (`src/server/api/routers/trustclaw/health/index.ts` — no resumo listado como `src/server/api/routers/health/index.ts`)
- Tratamento de erro padronizado no frontend: `<ErrorBoundary>`, `<ErrorDisplay>`, toasts tipados (`trpcToastOnError`, `showTrpcErrorToast`) (`CLAUDE.md`)
- **Testes automatizados: [NÃO CONSTA NO RESUMO]** — nenhum framework de teste aparece em `package.json` nem scripts de teste
- **CI/CD automatizado: [NÃO CONSTA NO RESUMO]** — nenhum arquivo de workflow (ex.: `.github/workflows`) aparece na árvore
- Observabilidade além do health ping e log de ações declarado no README: [NÃO CONSTA NO RESUMO]
- Maturidade: versão `0.1.0`, marcada como `private` no pacote principal; CLI em `0.4.0` publicada no npm; documentação extensa (README, CLAUDE.md, CONTRIBUTING.md, cli/README.md) (`package.json`, `cli/package.json`)

## 9. Limitações e lacunas observadas

- Limites do plano **Vercel Hobby** declarados no README: cron só pode rodar 1x/dia (janela de 60 min) — expressões mais frequentes **falham no deploy**; funções limitadas a 300s, o que pode interromper turnos longos do agente. O CLI ajusta automaticamente `vercel.json` para diário no Hobby; Pro permite cron por minuto e funções de até 800s (`README.md`)
- Ausência de billing/caps de uso server-side prontos: o README recomenda adicionar manualmente para instâncias públicas (`README.md`)
- E-mails de usuários **não são verificados** (motivo pelo qual o admin é casado por id) (`README.md`)
- Login exclusivamente usuário/senha via Better Auth — sem provedores OAuth de login (`CLAUDE.md`)
- Sem suíte de testes automatizada visível no resumo [NÃO CONSTA NO RESUMO]
- Sem pipeline de CI visível no resumo [NÃO CONSTA NO RESUMO]
- Redis é opcional: sem `REDIS_URL`, é preciso configurar `RATE_LIMIT_FAIL_MODE=open` ou `RATE_LIMIT_ENABLED=false` em produção (`README.md`)
- `pnpm build` executa `prisma db push --accept-data-loss`, o que implica risco de perda de dados em builds (`package.json`)

## 10. Multiagente, celular/remoto e outras superfícies

- **Multiusuário/multiagente**: cada usuário tem uma instância do agente (`createInstance`, `getInstance`, `deleteInstance` por usuário; ferramentas criadas com `instanceId`) (`src/server/api/routers/trustclaw/index.ts`, `src/server/api/routers/trustclaw/agent/tools/index.ts`)
- **Multiagente colaborativo**: memória de equipe via **glen** — cada usuário conecta sua própria conta glen no onboarding; turnos gravados na memória do time e `glen_search` permite ao agente buscar o que o time já resolveu (`README.md`)
- **Mobile**: regra explícita "mobile-first" — toda página/componente deve ser responsivo (`CLAUDE.md`)
- **Remoto**: acesso via dashboard web Next.js, **bot Telegram** (webhook autenticado) e execução agendada via cron — três superfícies de entrada ao agente (`README.md`, diagrama de arquitetura)
- Superfície de administração: `/dashboard/admin/invites` para gestão de códigos de convite (`README.md`)

## Funcionalidades marcantes

- **Deploy em um comando** (`npx @composio/trustclaw deploy`): o CLI faz fork no GitHub, cria projeto Vercel, provisiona Postgres/pgvector e Redis, gera segredos, sincroniza o schema Prisma, dispara o deploy, abre a URL no navegador e opcionalmente configura o bot Telegram — retomável de onde parou (`cli/README.md`)
- **Segurança como diferencial central**: nenhuma chave de API bruta no agente, execução 100% em sandbox remoto efêmero, OAuth via Composio para 1000+ apps, revogação em um clique (`README.md`)
- **Conversas indefinidas** via gestão de contexto em 3 camadas (poda, flush de memória, compactação por sumarização) (`README.md`)
- **Memória vetorial de longo prazo** em pgvector, com ferramentas `memory_save`/`memory_search` disponíveis ao próprio agente (`README.md`, `src/server/api/routers/trustclaw/agent/tools/index.ts`)
- **Autopilot via cron**: tarefas recorrentes executadas enquanto o usuário dorme, com validação de expressão cron (`validateCronExpression`) e ajuste automático ao plano Vercel (`README.md`, `src/server/api/routers/trustclaw/agent/index.ts`)
- **Memória de equipe glen** opcional, ligando o agente pessoal ao conhecimento coletivo do time (`README.md`)
- **Rate limiting granular por canal** (chat, cron, Telegram) com modo de falha configurável (`README.md`)
- **Gate de convites** opt-in para deployments confiáveis e pequenos, com painel de admin (`README.md`)
