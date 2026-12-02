# Relatório de engenharia reversa por leitura: melgarafael/DeskcommCRM
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
| Repo | `melgarafael/DeskcommCRM` |
| Commit | `7024f372601de27ac8dc1ce93c3462655a315860` |
| Data | 2026-12-02T07:47:17-03:00 |
| Licença | MIT (`LICENSE:1`) |
| Linguagens | TypeScript (7972 .ts, 1912 .tsx), SQL (822 .sql), Shell (158 .sh), Python (15 .py) |
| Arquivos versionados | 13046 |

Este repositório **não é trivial**. A rodada esperava um CRM com agentes que vendem no WhatsApp e classificou como fora do escopo. O código confirma a expectativa: é um CRM multi-tenant massivo, centrado em atendimento via WhatsApp com agentes de IA, filas duráveis, crons, handoff humano e LGPD nativa. São 13046 arquivos, 7972 em TypeScript, 822 em SQL, com worker dedicado, integrações reais e documentação extensa. A classificação da rodada como "fora do escopo" mantém-se válida para o zylos (que é infraestrutura de agentes em Rust, não SaaS vertical de vendas), mas o código prova que o projeto é substancial e maduro.

## 2. Propósito e público

O README diz ser "o Sistema Operacional de Vendas com IA, open source, pro WhatsApp" (`README.md:10`), uma alternativa aberta a Kommo, Octadesk e Intercom (`README.md:13`). O público são empresas brasileiras (ou lusófonas) que querem auto-hospedar um CRM onde agentes de IA atendem, qualificam e vendem via WhatsApp, sem mensalidade de SaaS. O `package.json` descreve como "sistema operacional de vendas open source com agentes de IA nativos e WhatsApp (WAHA). Self-hosted, multi-tenant, LGPD by-design" (`package.json:5`).

## 3. Arquitetura e stack

A arquitetura está documentada em `ARCHITECTURE.md:1-100`. O código confirma cada camada:

* **Frontend/API**: Next.js 16 App Router (`package.json:10`, `ARCHITECTURE.md:9`). Server Components por padrão, rotas em `app/api/v1/`.
* **Banco**: Supabase Postgres com RLS multi-tenant (`ARCHITECTURE.md:10`). Schema base em `supabase/baseline.sql`. Migrations versionadas.
* **Autenticação**: Supabase Auth + `@supabase/ssr` (`package.json:79`, `ARCHITECTURE.md:11`). MFA TOTP opcional.
* **WhatsApp**: WAHA Plus / engine NOWEB (`ARCHITECTURE.md:14`). Webhooks HMAC-SHA512, throttle anti-banimento.
* **Filas**: Event sourcing leve via tabela `event_log` + workers cron (`ARCHITECTURE.md:15`). Worker dedicado 24/7 em `workers/agent-worker/main.ts`.
* **IA**: Vercel AI SDK (`package.json:86`), provedores Anthropic (`package.json:55`), OpenAI (`package.json:57`), Google (`package.json:56`).
* **Rate limit**: Upstash Redis (`package.json:84`, `ARCHITECTURE.md:16`).
* **Observabilidade**: Sentry (`package.json:78`, `workers/agent-worker/main.ts:41`).
* **Worker isolado**: Processo Node longo rodando via `tsx` (`Dockerfile.worker:41`, `package.json:41`), separado do Next.js.

## 4. Funcionalidades principais

### 4.1 Motor de Agente de IA (Turnos)
O que faz: processa mensagens inbound do WhatsApp, roda turnos de IA com ferramentas, checkpoints e handoff humano.
Onde: `workers/agent-worker/main.ts:90-97` importa handlers de turno (`inbound-turn`, `followup-turn`, `case-reply-turn`, `operator-turn`, `history-analysis`).
Como funciona: o worker consome jobs de `job_queue` (`workers/agent-worker/main.ts:137-143`). Cada job tem um `kind` mapeado para um handler (`workers/agent-worker/main.ts:432-434`). O turno envolve chamadas LLM, uso de ferramentas MCP, e se o orçamento estourar, faz handoff para humano antes de descartar (`workers/agent-worker/main.ts:175-184`). Vetos permanentes de negócio (ex: orçamento excedido) são distinguidos de incidentes de sistema via propriedade `terminal` (`workers/agent-worker/main.ts:191-195`).

### 4.2 Fila Durável e Reaper
O que faz: garante que nenhum job de agente se perca, recupera jobs órfãos.
Onde: `workers/agent-worker/main.ts:243-248` (reap no boot), `workers/agent-worker/main.ts:268-291` (timer do reaper).
Como funciona: verifica schema no boot exigindo tabelas `job_queue`, `lead_checkpoints`, `agent_inbox_items`, `send_ledger` (`workers/agent-worker/main.ts:201-214`). Um timer periódico chama `reapExpiredJobs` devolvendo leases expirados para a fila (`workers/agent-worker/main.ts:277-281`).

### 4.3 Gestão de Casos e Handoff Humano
O que faz: permite que humanos resolvam, peçam info ou escalem casos abertos pela IA.
Onde: `app/api/v1/ai/cases/[id]/reply/route.ts:83-264`.
Como funciona: aceita ações `resolved`, `need_lead_info`, `escalate` validadas por Zod (`app/api/v1/ai/cases/[id]/reply/route.ts:60-65`). Transição de estado e enqueue do job rodam na mesma transação SQL (`app/api/v1/ai/cases/[id]/reply/route.ts:224-235`). Escalonamento gera briefing de passagem com checkpoint da conversa (`app/api/v1/ai/cases/[id]/reply/route.ts:165-176`) e chama `performHumanHandoff` (`app/api/v1/ai/cases/[id]/reply/route.ts:177-192`).

### 4.4 Follow-up e Gatilhos de Silêncio
O que faz: motor de relógio para follow-ups e varredura de contatos silenciosos.
Onde: `app/api/v1/cron/followup-flow-worker/route.ts:1-333`.
Como funciona: cron HTTP drena `followup_enrollments` via `runFollowupTick` (`app/api/v1/cron/followup-flow-worker/route.ts:108`). Depois roda `runSilenceSweep` achando pointers `trigger_config.kind='silence'` e criando enrollments (`app/api/v1/cron/followup-flow-worker/route.ts:169-173`). Enfileira jobs `followup_turn` direto no banco (`app/api/v1/cron/followup-flow-worker/route.ts:49-58`). Usa portão de piso ocioso para não gastar requisições vazias (`app/api/v1/cron/followup-flow-worker/route.ts:90-94`).

### 4.5 Roteamento de Conversas
O que faz: distribui conversas sem dono (round-robin ou manual).
Onde: `app/api/v1/cron/routing-worker/route.ts:43-135`.
Como funciona: drena `conversation.routing_requested` do `event_log` (`app/api/v1/cron/routing-worker/route.ts:4-5`). Acorda canais quando jornada abre (`app/api/v1/cron/routing-worker/route.ts:81`). Aplica portão de recurso ocioso (`app/api/v1/cron/routing-worker/route.ts:94`).

### 4.6 Anonimização LGPD
O que faz: apaga dados pessoais em cascata sob demanda.
Onde: `supabase/baseline.sql:349-450` (função `fn_lgpd_cascade_redact_contact`).
Como funciona: função PL/pgSQL `SECURITY DEFINER` que zera nome, email, telefone, CPF criptografado, marca `is_anonymized = true` (`supabase/baseline.sql:385-402`), limpa metadados de conversas (`supabase/baseline.sql:407-411`), substitui corpo de mensagens por `[mensagem anonimizada]` (`supabase/baseline.sql:416-428`) e limpa payloads de atividades do CRM (`supabase/baseline.sql:436-439`).

### 4.7 Telemetria e Auditoria de Execuções de IA
O que faz: painel de falhas de IA explicando o que fazer.
Onde: `app/api/v1/ai/runs/route.ts:94-214`.
Como funciona: lê `llm_calls` filtrando por propósito, status e provedor (`app/api/v1/ai/runs/route.ts:119-126`). Mapeia códigos de erro para instruções acionáveis em português (`app/api/v1/ai/runs/route.ts:41-66`). Distingue falhas do modelo principal cobertas pelo modelo reserva ("Jev") (`app/api/v1/ai/runs/route.ts:166-173`).

### 4.8 Onboarding e Criação de Agente Padrão
O que faz: cria o primeiro agente de IA da organização.
Onde: `app/actions/onboarding/createDefaultAgent.ts:107-313`.
Como funciona: valida input com Zod, escolhe template de prompt (`ecommerce_friendly`, etc.) injetando nome e ramo do negócio (`app/actions/onboarding/createDefaultAgent.ts:40-47`, `145`). Upsert idempotente garantindo apenas um default por org (`app/actions/onboarding/createDefaultAgent.ts:159-165`). Publica primeira versão e grava regras da casa na memória da org (`app/actions/onboarding/createDefaultAgent.ts:216-220`).

### 4.9 Extensões / Módulos Externos
O que faz: permite módulos conectados lerem eventos via cursor.
Onde: `app/api/v1/extensions/events/route.ts:34-100`.
Como funciona: autenticação por assinatura HMAC nos headers `X-Module-*` (`app/api/v1/extensions/events/route.ts:25-26`). Rate limit por IP e instalação (`app/api/v1/extensions/events/route.ts:46-57`). Leitura paginada por cursor (`app/api/v1/extensions/events/route.ts:61-69`).

## 5. Modelo de extensão / integrações / APIs expostas

* **MCP (Model Context Protocol)**: o CRM expõe tools para agentes via `app/api/mcp/` e `lib/mcp/` (`ARCHITECTURE.md:79`). Autenticação Bearer contra `api_tokens` (`ARCHITECTURE.md:52`).
* **API REST `/api/v1/`**: 166 handlers (`ARCHITECTURE.md:37`). JSON snake_case, UUID v4, auth dual (cookie ou Bearer).
* **Webhooks WhatsApp**: HMAC-SHA512, registro automático ou manual via rota `app/api/v1/channels/official/webhook/route.ts:36-100`.
* **Integrações externas**: Nuvemshop (e-commerce, tokens OAuth cifrados com `pgp_sym_encrypt` em `supabase/baseline.sql:308-319`), Resend (email), Sentry.
* **Extensões de módulos**: API de eventos assinada por HMAC (`app/api/v1/extensions/events/route.ts:24-26`).

## 6. Estado, persistência, memória

* **Banco de dados**: Postgres via Supabase. Toda tabela tenant-aware tem `organization_id uuid not null` (`ARCHITECTURE.md:22`).
* **Filas e Jobs**: tabela `job_queue` consumida pelo worker (`workers/agent-worker/main.ts:202`).
* **Event Log**: tabela `event_log` alimentada por triggers Postgres (`supabase/baseline.sql:69-99`, função `emit_event`). Triggers nunca fazem HTTP diretamente (`ARCHITECTURE.md:15`).
* **Checkpoints de Lead**: tabela `lead_checkpoints` guarda compromissos, objeções, próxima ação e resumo acumulado (`app/api/v1/ai/cases/[id]/reply/route.ts:280-283`).
* **Memória da Organização**: regras da casa publicadas via `publicarMemoriaDaOrg` (`app/actions/onboarding/createDefaultAgent.ts:216`).
* **Rate Limit**: contador de janela fixa no Upstash Redis, fallback in-memory (`ARCHITECTURE.md:16`).

## 7. Segurança

* **Multi-tenancy via RLS**: Row Level Security em todas as tabelas usando `fn_user_org_ids()`. Service role bypassa RLS, então handlers admin filtram `organization_id` manualmente de fonte confiável, nunca do body (`ARCHITECTURE.md:22`).
* **LGPD**: anonimização em cascata no banco (`supabase/baseline.sql:349`).
* **PII Scrubbing**: Sentry configurado com `beforeSend` que higieniza CPF/email/telefone e headers sensíveis (`ARCHITECTURE.md:18`, `workers/agent-worker/main.ts:67`). Logs truncam erros na primeira linha, máx 300 chars (`workers/agent-worker/main.ts:151-154`).
* **Criptografia**: tokens OAuth Nuvemshop cifrados no banco com AES256 via `pgp_sym_encrypt` (`supabase/baseline.sql:318`).
* **Auth**: MFA TOTP opcional (`ARCHITECTURE.md:11`). Crons autenticados por `INTERNAL_CRON_SECRET` fail-closed (`app/api/v1/cron/followup-flow-worker/route.ts:63-65`).
* **Idempotência**: webhooks e criações usam chaves de idempotência (`ARCHITECTURE.md:32`).

## 8. Build, testes, CI

* **Build**: `next build` (`package.json:12`). Worker roda TS direto via `tsx` sem build (`Dockerfile.worker:2`).
* **Testes**: Vitest para unitários (`package.json:25`), Playwright para E2E (`package.json:21`), testes de shell (`package.json:30`), testes de DB (`package.json:27`).
* **Lint/Format**: ESLint, Prettier, typecheck estrito (`package.json:15-18`).
* **CI**: GitHub Actions (`README.md:19`). Script `gov:verify` roda typecheck, lint e testes unitários (`package.json:40`).
* **Docker**: Imagem para o worker baseada em `node:22-alpine` (`Dockerfile.worker:4`).

## 9. Pontos de atenção e riscos

* **Licença MIT** (`LICENSE:1`): permissiva, permite cópia e modificação. Não há risco de contaminação AGPL.
* **Complexidade extrema**: 13046 arquivos, forte acoplamento com Supabase (RLS, triggers, RPCs, `pgp_sym_encrypt`). Migrar ou extrair lógica exige reescrever camadas inteiras de banco.
* **Dependência de Supabase Cloud/Self-hosted**: o app não sobe sem Supabase (`ARCHITECTURE.md:72`).
* **Worker frágil a deploys**: o worker recusa subir se a migration `0050_agent_harness` não estiver aplicada (`workers/agent-worker/main.ts:210-213`).
* **Custo de LLM**: o sistema tem proteção de orçamento (`workers/agent-worker/main.ts:162-170`), mas turnos complexos com múltiplas chamadas e 11 portões de saída (`.agents/skills/deskcomm-prompt/references/anatomia-e-antipadroes.md:16-19`) podem gerar custos altos.

## 10. Escopo da leitura

* **Lido**: `LICENSE`, `README.md`, `package.json`, `ARCHITECTURE.md`, `Dockerfile.worker`, `workers/agent-worker/main.ts`, `supabase/baseline.sql`, rotas de API (`cases/reply`, `runs`, `messages`, `webhook`, `cron/*`, `extensions/events`), action de onboarding, script de dev-crons, doc de anatomia de prompt. Buscas no mapa zylos.
* **Não lido (ficou de fora)**: os ~7900 outros arquivos TypeScript, componentes React (`components/`), hooks, migrations específicas em `supabase/migrations/`, specs detalhadas em `docs/specs/`, código do WAHA adapter, implementações internas de `lib/agent-engine/` (apenas imports vistos).

## 11. Para o zylos-next (F34)

A rodada esperava um CRM com agentes de WhatsApp e disse "fora do escopo". O código confirma: é um produto vertical completo, não uma biblioteca de agentes. O zylos não deve adotar este CRM nem seu domínio de vendas. Porém, os **padrões de engenharia** observados no código são valiosos para itens específicos do F34:

1. **Fila durável com reaper e distinção de vetos terminais** (`workers/agent-worker/main.ts:191-195`, `268-291`): o Deskcomm separa erros de sistema (retry) de vetos de negócio (cancela sem retry infinito). Isso é exatamente o que `zylos-task-durability` e `zylos-triage` precisam refinar.
   * **Item**: 34.10 resiliência de turno.
   * **Como (Rust)**: no `zylos-task-durability` (crates/zylos-task-durability/src/lib.rs:126), estender `LostLeaseError` ou `TaskDurabilityError` com variante de erro terminal, fazendo o heartbeat parar imediatamente e mover para DLQ sem atingir o limite de retentativas. [corrigido 02/12]
   * **Por quê**: evita afogar alertas críticos com retries inúteis de limites de orçamento ou bloqueios de política.

2. **Portão de piso ocioso** (`app/api/v1/cron/followup-flow-worker/route.ts:90-94`, `app/api/v1/cron/routing-worker/route.ts:94`): verificar se há trabalho antes de rodar o loop inteiro.
   * **Item**: 34.4 portão diferencial.
   * **Como (Rust)**: no `zylos-swarm-orchestrator` ou `zylos-bot-system`, adicionar checagem rápida (cache ou query leve) antes de iterar o DAG ou acordar agentes.
   * **Por quê**: reduz consumo de CPU/DB em instalações ociosas.

3. **Briefing de passagem estruturado no handoff** (`app/api/v1/ai/cases/[id]/reply/route.ts:165-176`): ao passar para humano, monta contexto, motivo e checkpoint.
   * **Item**: 34.3 coordenação multiagente.
   * **Como (Rust)**: no `zylos-a2m` ou `zylos-approval`, garantir que o payload de handoff inclua snapshot serializado do `ContextGraph` (crates/zylos-memory-system/src/context_graph.rs:22) e não apenas o ID da tarefa. [corrigido 02/12]
   * **Por quê**: quem assume precisa do histórico resumido, não só do ponteiro.

4. **Anatomia de prompt e anti-padrões** (`.agents/skills/deskcomm-prompt/references/anatomia-e-antipadroes.md`): lista de vetos pós-geração e proibição de jargão interno no prompt.
   * **Item**: 34.22 forte planeja/barato executa (e 34.1 risco de comando).
   * **Como (Rust)**: usar `zylos-agent-shield` e `zylos-router` para aplicar guardrails determinísticos pós-LLM (como os 11 portões deles) em vez de pedir ao LLM para "não fazer X".
   * **Por quê**: instruir o LLM a não inventar preços ou não usar jargão falha; o gate mecânico não.

**Vereditos finais:**
* ADOTAR (item 34.10): padrão de veto terminal na fila durável.
* ADOTAR (item 34.4): padrão de portão de piso ocioso pré-execução.
* ADOTAR (item 34.3): estrutura de briefing no payload de handoff.
* SÓ IDEIA (item 34.22): os 11 portões de saída deles são inspiração para os guardrails do `zylos-agent-shield`, mas a implementação será nativa em Rust via traits.
* FORA DO ESCOPO: o domínio de CRM, funil de vendas, integração WAHA/Nuvemshop, e o produto como um todo. O zylos é infraestrutura de agentes, não SaaS de vendas.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 103 |
| Corretas de primeira | 102 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
