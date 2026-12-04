# Catálogo — lote extra 02 (pedidos diretos)

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 2 · descartar 5 · tempo do lote: 1 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [activepieces/activepieces](https://github.com/activepieces/activepieces) | garimpar | Plataforma TS de automação com código real e denso, mas em TypeScript (não reaproveitável diretamente em Rust); vale garimpar mecanismos pontuais (classificador SSRF, waitpoints/barreiras, medição de custo de IA) que o plano só menciona parcialmente. |
| 2 | [windmill-labs/windmill](https://github.com/windmill-labs/windmill) | garimpar | Plataforma madura de jobs/workers/workflows com avaliação de agentes via LLM-judge; o núcleo de agente não é o foco, mas há mecanismos concretos reaproveitáveis que o plano cobre só parcialmente. |
| 3 | [apache/airflow](https://github.com/apache/airflow) | descartar | Orquestrador de DAGs em Python/Go/TS (Apache Airflow), sem relação com agentes de IA em Rust; nenhum mecanismo aproveitável além do que o plano já cobre. |
| 4 | [inngest/inngest](https://github.com/inngest/inngest) | descartar | Inngest é um orquestrador de funções duráveis/event-driven em Go (plataforma SaaS de execução), não um agente de IA em Rust; quase nada do mecanismo interno serve ao zylos e a licença SSPL é restritiva. |
| 5 | [kestra-io/kestra](https://github.com/kestra-io/kestra) | descartar | Orquestrador de workflows em Java/Vue (7114 arquivos), sem mecanismo Rust reaproveitável; o que toca agentes de IA, multi-tenant e agendamento o plano do zylos já cobre (F21, F16, F20). |
| 6 | [significant-gravitas/autogpt](https://github.com/significant-gravitas/autogpt) | descartar | Plataforma Python/TypeScript monolítica de fluxos gráficos na nuvem (Supabase, Redis, mitmproxy), sem Rust e sem mecanismo não coberto pelo plano; o único trecho com relevância (shim de executor local com auditoria em cadeia) já tem equivalentes diretos nas fases do zylos. |
| 7 | [simstudioai/sim](https://github.com/simstudioai/sim) | descartar | Plataforma TypeScript/Electron de agentes em nuvem (Sim), muito grande e em stack incompatível com o zylos (Rust/Leptos); o que vale já está coberto pelo plano. |

## Detalhe por repositório

### activepieces/activepieces — garimpar

- Código: 38256 arquivos, 44 KB; linguagens: ts 21687 arq., tsx 974 arq., sh 24 arq., mjs 22 arq., js 12 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Garimpar o padrão de decisões arquiteturais numeradas em markdown (para o brain/knowledge do zylos), o classificador SSRF como referência para o egress do F14.3, e a semântica de waitpoint/barreira com tombstone para pausa e retomada de execuções (F34/F37.5). O restante é plataforma SaaS de fluxos em TS, sem portabilidade direta.
- Já no plano: MCP (F27A/37.16), egress e SSRF (F14.3, 26.4), flow-run/barreiras parcialmente em F37.5; decisões em arquivo não cobertas (novo item F39)

✓ CLI de scaffolding e publicação de peças com comando de benchmark incluso — `packages/cli/src/index.ts` · `benchmarkCommand`
✓ Classificador de IP para proteção contra SSRF exportado das utilidades centrais — `packages/core/utils/src/index.ts` · `ssrfIpClassifier`
✓ Camada de execução extraída com primitivas de fluxo, run e waitpoint (barreira de retomada) — `packages/core/execution/src/index.ts` · `waitpoint`
✓ Contrato de eventos de agente no worker publicado pela camada de execução — `packages/core/execution/src/index.ts` · `agent-events`
✓ Fábrica de modelos de linguagem OpenAI-compatível com cabeçalhos e escolha automática de ferramenta — `packages/core/ai-providers/src/index.ts` · `createLanguageModel`
✓ SDK de embed com diálogo de aprovação OAuth do MCP via iframe e eventos tipados — `packages/ee/embed-sdk/src/index.ts` · `ActivepiecesClientMcpOAuthApproved`
✓ Modelo de conhecimento-base tratado como automação de projeto (exportado do shared) — `packages/core/shared/src/index.ts` · `knowledge-base`
✗ Registro de decisões de arquitetura em arquivos numerados versionados no repositório (ex.: revogação de grant MCP por lista no Redis) — `brain/knowledge/decisions/000033-a-revoked-mcp-grant-is-blocked-by-a-redis-revocation-list.md` · `000033`

### windmill-labs/windmill — garimpar

- Código: 11855 arquivos, 64 KB; linguagens: svelte 2121 arq., ts 1090 arq., rs 626 arq., js 70 arq., sh 69 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O harness de avaliação com juiz LLM (ai_evals) e o benchmark de fila/throughput podem informar o F26.7 e os evals de coordenador (31.9/34.x). O padrão de token assinado por serviço e gateway por prefixo serve de referência para o F18/F16. Os flows/workers em si não substituem o SOAR do F21.
- Já no plano: Parcialmente: F21/F14 (playbooks, evidências), F26.7 (benchmarks), 34.x (evals); avaliação com juiz LLM não está detalhada como está aqui

✓ Harness de avaliação de agentes com casos em YAML, múltiplos modelos, juiz LLM e registro de histórico em jsonl — `ai_evals/cli/index.ts` · `runSuite`
✓ Runner de avaliação de frontend/aplicativo com validação de backend e fixtures — `ai_evals/adapters/frontend/runtime.ts` · `runFrontendBenchmarkAdapter`
✓ Benchmark de throughput com workers paralelos, fila de jobs e exportação de métricas — `benchmarks/main.ts` · `getQueueCount`
✓ Gateway reverso de serviços por prefixo de URL com proxy HTTP e WebSocket — `multiplayer/gateway.mjs` · `resolve`
✓ Servidor colaborativo Y.js com verificação de token assinado, sala por workspace e teto de dados pré-autenticação — `multiplayer/server.mjs` · `setupWSConnection`
✓ Suite de testes de integração com migração entre versões via docker compose — `integration_tests/run.sh` · `common.sh`
✓ Skill de revisão de PR automatizada executada por shell — `.agents/skills/pr/review-round.sh` · `review-round.sh`

### apache/airflow — descartar

- Código: 15855 arquivos, 28 KB; linguagens: py 4026 arq., tsx 606 arq., ts 437 arq., sh 92 arq., go 74 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada para o núcleo; no máximo a ideia de protocolo supervisor↔binário de tarefa (msgpack/IPC com código de saída como estado final) como inspiração conceitual para executores do F17, mas o plano já cobre isso.
- Já no plano: F17 (executores e protocolo de execução), F31/F37.15 (coordenação de agentes) e 34.22 cobrem os conceitos relevantes

✓ CLI principal do Airflow parseia subcomandos e lida com configuração Kerberos; é orquestrador de workflows, não agente de IA — `airflow-core/src/airflow/__main__.py` · `main`
✓ SDK em TypeScript exporta tipos de DAG/tarefa (Dag, TaskHandler, triggerDagRun) para escrever workflows como código — `ts-sdk/src/index.ts` · `triggerDagRun`
✓ Runtime de execução em Go implementa protocolo de coordenação msgpack-over-IPC com supervisor Python, com timeouts e tratamento de sinais SIGINT/SIGTERM — `go-sdk/pkg/execution/server.go` · `Serve`
✓ Empacotador Go cria bundle executável autocontido com manifesto --airflow-metadata e trailer AFBNDL01 — `go-sdk/cmd/airflow-go-pack/main.go` · `newRootCmd`
✓ Gerador reescreve o esquema JSON de serialização de DAG em structs Go (DagSpec, TaskSpec, TaskGroupSpec) — `go-sdk/internal/genspec/main.go` · `writeFields`
✓ Tarefas em linguagens mistas registradas via bundle.Register e comunicação via XCom pelo Execution API — `kubernetes-tests/lang_sdk/go_example/main.go` · `goTransform`
✓ CLI ctl separada com structlog para stderr e chamada segura de comando — `airflow-ctl/src/airflowctl/__main__.py` · `safe_call_command`

### inngest/inngest — descartar

- Código: 16811 arquivos, 50 KB; linguagens: go 1057 arq., tsx 934 arq., ts 456 arq., lua 97 arq., sh 8 arq.; licença detectada: LICENSE.md: # Server Side Public License, Version 1.0, Oct 16, 2018 # Apache 2.0 Future License (modelo: Server Side Public License 1.0 (com promessa futura de Apache 2.0) — restritiva para uso como base)
- Serve ao zylos: Nada diretamente: é um motor de funções duráveis em Go/SSPL, arquitetura distinta do gateway+agentes Rust do zylos. No máximo inspiração conceitual para execução durável e conformance de SDK, que o plano já cobre (zylos-task-durability, 34.2, 37.x).
- Já no plano: não (temas afins já cobertos: F18 durabilidade, 34.2 rastro/fixtures, F20 daemon; nada específico)

✓ CLI em Go (urfave/cli v3) com comandos de dev server, API v2 e auth; não é Rust e não é um agente de IA — `cmd/apiv2cli/cmd.go` · `Command`
✓ Execução durável de funções por eventos com fila, pausas, debounce e singleton via API gRPC de debug — `cmd/debug/cmd.go` · `queueCommand`
✓ Store de constraints replicada com Raft, shards e RF, em memória, para coordenação de cluster — `cmd/constraintstore/cmd.go` · `nodeCommand`
✓ Login via OAuth device flow com revogação de sessão anterior e opção de armazenamento inseguro — `cmd/auth/cmd.go` · `login`
✓ Build/push/deploy de imagens Docker para o compute do Inngest — `cmd/compute/cmd.go` · `deployCommand`
✓ Conformance runner para SDKs com relatório gravável — `cmd/conformance/run.go` · `runCommand`
✗ Endpoint MCP exposto na API v2 (ferramentas MCP do servidor), mas dentro de plataforma Go — `pkg/api/v2/apiv2mcp/tools.go` · `tools_test`

### kestra-io/kestra — descartar

- Código: 7114 arquivos, 45 KB; linguagens: java 2105 arq., ts 734 arq., vue 598 arq., tsx 69 arq., mjs 18 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada de código aproveitável: é Java/Vue com motor de execução distribuído próprio. Apenas inspiração conceitual para os fluxos/SOAR (F21) e higiene de testes no cockpit, ambos já no plano.
- Já no plano: F21 (SOAR/fluxos, item 21.4), F16 (tenant), F23.4 (testes de navegador por aba)

✓ O núcleo tem módulo de agentes de IA com modelos de thread, chamadas de ferramenta e política de escrita, mas em Java e acoplado ao motor de execuções do Kestra — `core/src/main/java/io/kestra/core/ai/agent/models/AgentToolCall.java` · `AgentToolCall`
✓ CLI em Java com comandos de servidor, plugins e migrações de banco, arquitetura totalmente distinta do zylos-cli em Rust — `cli/src/main/java/io/kestra/cli/commands/migrations/MigrationCommand.java` · `MigrationCommand`
✓ O cockpit é Vue/Pinia com guarda de rota que força login/setup e intercepta 401 para reautenticação, não Leptos/WASM — `ui/src/main.ts` · `beforeResolve`
✓ Cliente HTTP do cockpit injeta token CSRF em todas as requisições via interceptador — `ui/src/main.ts` · `setupAxios`
✓ Design system próprio com carregamento assíncrono de componentes pesados (Monaco, ECharts, Shiki) para encolher o bundle inicial — `ui/packages/design-system/src/index.ts` · `asyncComponent`
✓ SDK tipado gerado com hey-api e plugin que normaliza erros Problem Details (RFC 7807) e respostas de event stream — `ui/packages/hey-api-plugin/src/index.ts` · `KestraProblemError`
✓ Regras de lint customizadas para higiene de testes (vazamento de globais, timers falsos não restaurados) carregadas via oxlint — `ui/lint-rules/index.js` · `no-direct-global-assignment`
✓ Multi-tenância já embutida no roteador e na CLI (seletor de tenant), mecanismo que o F16 do zylos já cobre de outra forma — `cli/src/main/java/io/kestra/cli/services/TenantIdSelectorService.java` · `TenantIdSelectorService`

### significant-gravitas/autogpt — descartar

- Código: 12641 arquivos, 108 KB; linguagens: py 2422 arq., tsx 1835 arq., ts 1547 arq., sh 37 arq., js 25 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de design apenas: o padrão de log de auditoria encadeado com verify/export e o shim de executor local com jail de arquivos são conceitualmente próximos do F14.4/F14.10 e F17, mas em Python e sem nada que o plano já não especifique em Rust. O modelo falso scriptado (scripted_model) é uma ideia interessante para o detector de simulação do F13.5 e fixtures herméticos do 34.2.
- Já no plano: F14 (14.4, 14.10), F17 (17.1-17.9), F20 (20.2, 20.3), F13.5, 34.2

✓ Executor local (shim) com daemon supervisionado, jail de arquivos por --allowed-root e autostart por launchd/systemd/Task Scheduler — `local_executor/autogpt_local_executor/cli.py` · `run_supervised`
✓ Log de auditoria com verificação de cadeia, rotação, exportação assinada e poda — `local_executor/autogpt_local_executor/cli.py` · `_cmd_audit`
✓ Backend sobe múltiplos processos (REST, WebSocket, ExecutionManager, Scheduler) com ciclo de vida gerenciado — `autogpt_platform/backend/backend/app.py` · `run_processes`
✓ Plataforma depende de Supabase, Redis Cluster e Prisma; nada roda local-first — `autogpt_platform/swap_proxy/swap_proxy/__main__.py` · `connect_redis`
✓ Proxy SOCKS5 com mitmproxy para troca de credenciais por caixa, com cota por usuário/caixa — `autogpt_platform/swap_proxy/swap_proxy/__main__.py` · `RequestQuota`
✓ Servidor de modelo falso roteável por script (Anthropic/OpenAI, Stripe/Postmark/MCP fake) para testes E2E — `autogpt_platform/scripted_model/scripted_model/server.py` · `ScriptedModelServer`
✓ Harness de benchmark direto de agentes com estratégias, modelos, paralelismo e modos maintain/improve/explore — `classic/direct_benchmark/direct_benchmark/__main__.py` · `BenchmarkHarness`
✓ Skills de orquestração de agentes no repositório são shell scripts para Claude Code, não código reaproveitável — `.claude/skills/orchestrate/scripts/spawn-agent.sh` · `spawn-agent.sh`

### simstudioai/sim — descartar

- Código: 27440 arquivos, 90 KB; linguagens: ts 17446 arq., tsx 1728 arq., sh 23 arq., py 10 arq., cjs 10 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco além de ideias: a categorização de ferramentas de navegador (observação vs. efeito) e a separação catálogo-versus-transporte do browser-protocol dialogam com o item 34.24; o restante é Electron/TypeScript/Postgres, sem reaproveitamento direto em Rust.
- Já no plano: 34.24, 32.14, 37.13/37.12 (skills e subagentes), F19 (desktop), 16.8 (auditoria)

✓ Catálogo versionado de ferramentas de navegador do agente com política de timeout por ferramenta e marcação de ferramentas só-observação — `packages/browser-protocol/src/index.ts` · `CURRENT_BROWSER_TOOL_NAMES`
✓ Protocolo tipado de extensão de navegador com schemas Zod para captura de página com limites de bytes — `packages/browser-extension-protocol/src/index.ts` · `pageSnapshotSchema`
✓ Ponte desktop com PTYs reais no processo principal do Electron, compartilhados entre usuário e agente — `packages/desktop-bridge/src/index.ts` · `SimDesktopTerminalApi`
✓ Controle nativo de computador (macOS) com permissões de acessibilidade/captura de tela e aprovação por app — `packages/desktop-bridge/src/index.ts` · `SimDesktopComputerUseApi`
✓ Registro ordenado de migrações de script com trava consultiva e diferrimento por erro tipado — `packages/db/script-migrations/index.ts` · `runScriptMigrations`
✓ Log de auditoria com correlação e rollup — `packages/audit/src/index.ts` · `recordAudit`
✓ Quantidade enorme de arquivos de skills e regras para agentes de código (mais de 100 SKILL.md/rules), não código de produto — `.agents/skills/add-tools/SKILL.md` · `SKILL.md`
