# Catálogo — lote extra 03 (pedidos diretos: relatórios completos e retriagem)

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 2 · descartar 1 · tempo do lote: 0 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [temporalio/temporal](https://github.com/temporalio/temporal) | analisar a fundo | Servidor Go de orquestração durável (workflows/atividades) maduro e enorme; código real e sólido, mas é um motor distribuído de workflow, não código diretamente plugável em Rust no zylos — vale garimpar padrões (config dinâmica com precedência, roteamento por chave, verificação de dependências por branch), não assimilar. |
| 2 | [triggerdotdev/trigger.dev](https://github.com/triggerdotdev/trigger.dev) | analisar a fundo | Plataforma madura de jobs/agentes em TypeScript com mecanismos concretos e reaproveitáveis por referência de desenho (conectores de canal com verificação HMAC de webhook, aprovação de ferramenta pendente via botão no chat, espelho de plano), embora nada reaproveitável como código direto para Rust. |
| 3 | [flowiseai/flowise](https://github.com/flowiseai/flowise) | descartar | Construtor visual de fluxos em TypeScript/React sem mecanismo reaproveitável para o núcleo Rust do zylos; a comparação com o construtor visual já está coberta pelo plano (zylos-fluxos/F21.4 e cockpit F23). |

## Detalhe por repositório

### temporalio/temporal — analisar a fundo

- Código: 4373 arquivos, 68 KB; linguagens: go 2061 arq., sh 27 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria pouco como código (Go, escala de datacenter, MIT). As ideias aproveitáveis: config dinâmica com precedência por escopo (encaixa no F16 cotas/tenant e no F14), verificação de política de dependências por branch (reforça F13.9/F35.11) e a ideia de chave de roteamento/idempotência derivada de anotações de request (relacionada ao 35.1/32.4).
- Já no plano: parcial: durabilidade de execução já coberta por zylos-task-durability e F26.5; orchestration por fluxos já em F21/F31; não há fase cobrindo um motor de workflow distribuído dedicado (nem deveria)

✓ CLI do servidor sobe serviços selecionáveis (frontend, history, matching) com flags de config, autorizador e claim/audience mapper — `cmd/server/main.go` · `buildCLI`
✓ Política de dependências por tipo de branch (release/* exige semver tagged; cloud/* aceita pseudo-versão apontando para tag; main exige commit no branch padrão), verificada via git ls-remote — `cmd/tools/check-dependencies/main.go` · `validateCloudBranch`
✓ Geração de código de interceptadores gRPC que extraem workflow_id/run_id/task_token/activity_id/operation_id de mensagens de request por reflexão recursiva — `cmd/tools/genrpcserverinterceptors/main.go` · `workflowTagGetters`
✓ Geração de wrappers de cliente com balanceamento entre partições de task queue e timeouts distintos para long poll / sync de estado entre clusters — `cmd/tools/genrpcwrappers/main.go` · `loadBalancedMethod`
✓ Config dinâmica com precedência tipada (Global, Namespace, TaskQueue, ShardID, TaskType, Destination, ChasmTaskType) gerada por template de código — `cmd/tools/gendynamicconfig/main.go` · `dynamicConfigData`
✓ Extração automática de chave de roteamento (temporal-resource-id) de anotações em protos, convertendo caminho de campo em cadeia de getters Go — `cmd/tools/genroutingkeyextractor/main.go` · `methodEntryFromDescriptor`
✗ Framework CHASM interno de componentes (engine, fields, interceptors, statemachine, flowcontrol com controle de concorrência) para modelar estados de execução como componentes persistidos — `chasm/lib/flowcontrol/concurrency/component.go` · `handler`

### triggerdotdev/trigger.dev — analisar a fundo

- Código: 9286 arquivos, 152 KB; linguagens: ts 3187 arq., tsx 815 arq., mjs 25 arq., sh 20 arq., js 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referências de desenho para o zylos-channels (F15.8/35.10): verificação HMAC de webhook por provedor, deduplicação de entrega, sessão por thread, espelho de plano e aprovação de ferramenta pendente via botão no chat (casa com 37.19). O schemaToJsonSchema é um modelo para gerar esquemas de ferramentas a partir de tipos (30.5). Nada portável como código, pois é TypeScript/SaaS.
- Já no plano: 15.8, 27.2/27.16, 34.12, 37.19 cobrem canais, MCP e eventos externos; o mecanismo de espelho de plano/HITL por botão não tem item próprio

✓ Conector de canal Slack que verifica assinatura HMAC-SHA256 do webhook, faz handshake url_verification, deduplica por header de entrega e deriva uma sessão de agente por thread com template de chave — `packages/slack/src/index.ts` · `SLACK_VERIFIER`
✓ Conector Linear com verificação HMAC, guard de eventos de sessão de agente e chave de sessão por agentSession.id — `packages/linear/src/index.ts` · `LINEAR_VERIFIER`
✓ Ferramenta que o modelo chama para atualizar um plano/checklist renderizado na sessão do canal, substituída inteiramente a cada chamada — `packages/linear/src/index.ts` · `linearPlanTool`
✓ Renderização de interação para chamada de ferramenta pendente: botão Block Kit cujo clique resolve a chamada com o output, para HITL dentro do chat — `packages/slack/src/index.ts` · `SlackInteractionRenderer`
✓ Guardas de filtro declarativos sobre eventos de webhook para evitar laço do bot (bot_id == null) e admitir só eventos de sessão — `packages/slack/src/index.ts` · `SELF_MESSAGE_GUARD`
✓ Pacote de execução de Python que propaga contexto OTEL (TRACEPARENT) para subprocessos e registra spans com exitCode — `packages/python/src/index.ts` · `python`
✓ Conversão unificada de esquemas (Zod 3/4, Yup, ArkType, TypeBox, Effect) para JSON Schema Draft 7, para ferramentas de agente — `packages/schema-to-json/src/index.ts` · `schemaToJsonSchema`
✓ CLI com subcomandos mcp e install-mcp, além de skills, para servir e instalar MCP — `packages/cli-v3/src/cli/index.ts` · `configureMcpCommand`

### flowiseai/flowise — descartar

- Código: 2450 arquivos, 25 KB; linguagens: ts 1225 arq., jsx 286 arq., js 100 arq., tsx 69 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é TypeScript/React monorepo, enquanto o zylos é Rust; só serve como referência de UX para o rastro visual (23.9) e de ideias de validação de fluxo, que o plano já cobre. Mecanismos como SSE/HMAC/rate limit já existem ou estão em itens próprios (18.x, 16.7).
- Já no plano: F21.4 (fundir com Fluxos), 23.9 (rastro visual estilo LangSmith), 14.6/14.8 (rastro e evidências), 35.1 (recibos HMAC), 16.7 (cotas/rate limit)

✓ O construtor visual Agentflow é um componente React autônomo exportável que valida conexões e fluxos e expõe tipos de execução/nó — `packages/agentflow/src/index.ts` · `validateFlow`
✓ Há um pacote de observabilidade com visualizador de execuções, árvore de execução por nó e polling de status — `packages/observe/src/index.ts` · `useExecutionTree`
✓ O servidor Express inicializa TypeORM com migrações transacionais, pool de nós, rate limiters e SSE com heartbeat — `packages/server/src/index.ts` · `SSEStreamer`
✓ Existe verificação HMAC de corpo bruto de webhook antes do parse do JSON — `packages/server/src/index.ts` · `captureRawBody`
✓ Toolchain MCP com validações de segurança de comando/injeção e acesso a arquivo local — `packages/components/nodes/index.ts` · `validateCommandInjection`
✓ Modo fila opcional com BullMQ, painel de filas e assinante de eventos Redis — `packages/server/src/index.ts` · `RedisEventSubscriber`
✓ Agendador embutido que roda em ambos os modos (direto e fila) — `packages/server/src/index.ts` · `ScheduleBeat`
✗ Cliente HTTP com deduplicação de requisições usada pelo construtor — `packages/agentflow/src/infrastructure/api/deduplicatedClient.ts` · `deduplicatedClient`
