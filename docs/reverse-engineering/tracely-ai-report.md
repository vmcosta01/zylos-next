# Relatório de engenharia reversa por leitura: jwuthri-cloud/Tracely-ai

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "# Relatório de engenharia reversa por leitura: jwuthri-cloud/Tracely-ai

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/jwuthri-cloud/Tracely-ai (`README.md:18` link docs, `sdk/pyproject.toml:26` Source) |
| Commit | `8c5c3d7e4ace9d8e2735049c8cfb8a4d91a6e1d4`, de 07/11/2026. Clone raso: true |
| Versão | backend `0.1.0` (`backend/pyproject.toml:3`); SDK `0.0.1` (`sdk/pyproject.toml:5`) |
| Licença | MIT (`LICENSE:1`) |
| Linguagens | Python (backend, workers, SDK), TypeScript/TSX (frontend Next.js), YAML (CI, compose), Markdown (docs/design), SQL (migrations) |
| Arquivos versionados | 1093 |

Medição de tamanho, com o comando `for e in ...; do git ls-files "*.$e" | wc -l; git ls-files -z "*.$e" | xargs -0 cat | wc -l; done`:

| Ext. | Arquivos | Linhas |
|---|---|---|
| .py | 381 | [NÃO-VERIFICADO — cabeçalho só dá contagem de arquivos] |
| .tsx | 172 | [NÃO-VERIFICADO] |
| .ts | 148 | [NÃO-VERIFICADO] |
| .md | 176 | [NÃO-VERIFICADO] |
| .yml / .yaml | 10 / 9 | [NÃO-VERIFICADO] |
| .json | 25 | [NÃO-VERIFICADO] |
| .sql | 6 | [NÃO-VERIFICADO] |
| .sh | 4 | [NÃO-VERIFICADO] |

Fonte (.py) por diretório: backend/tracely 191 arquivos · backend/tests 86 · sdk/tracely_sdk 11 · sdk/tests 14 · sdk/examples 27 · workers/tracely_workers 2. Frontend (tsx/ts): frontend/app 322. Design/docs: design/part2-tracely 17, design/part1-langfuse 12, docs/pages 30.

## 2. Propósito e público

- **O código faz:** plataforma de observabilidade e teste de regressão para agentes de IA. Ingesta rastros OTLP, promove falhas de produção a casos de teste herméticos (fixtures de LLM e ferramenta), agrupa falhas em clusters/issues, avalia cada execução com juízes estruturais e LLM, e bloqueia PRs via gate no CI sem chave de modelo e sem gasto. O README diz: "Production failures become regression tests" (`README.md:8`).
- **Público:** engenheiros de plataforma de IA, devs de agentes multiagente, equipes de MLOps que precisam garantir que correções de comportamento não regridam.

## 3. Arquitetura e stack

Docker Compose multi-serviço (`docker-compose.yml:144-343`): clickhouse, postgres (pgvector), redis, minio, backend (FastAPI), worker (Celery), frontend (Next.js). Build com uv (Python) e pnpm (Node).

| Camada | Componente | Peças-chave (âncora) |
|---|---|---|
| Ingestão OTLP | FastAPI router | `otlp_traces` em `backend/tracely/api/routers/otlp.py:18` |
| Parser OTLP | Protobuf + JSON | `parse_otlp_traces` em `backend/tracely/otel/parser.py:37`, `parse_otlp_traces_json` em `:44` |
| Pipeline worker | Celery task | `IngestionService.process_blob` em `backend/tracely/services/ingestion_service.py:55` |
| Avaliação LLM | LangChain + OpenRouter | `LLMJudgeEvaluator.run` em `backend/tracely/domain/evaluation/evaluators/llm_judge.py:216` |
| Clustering | UMAP + HDBSCAN | `ClusterEngine.labels_for` em `backend/tracely/domain/failure/clustering.py:32` |
| Contrato fail-to-pass | Puro (sem I/O) | `evaluate_assertions` em `backend/tracely/domain/regression/contract.py:87` |
| Fixtures herméticas | Dataclass + S3 | `FixtureBundle.capture` em `backend/tracely/domain/regression/fixtures.py:34` |
| Gate CI | Serviço + CLI | `GateService.run_gate` em `backend/tracely/services/gate_service.py:207`; `cmd_gate` em `sdk/tracely_sdk/cli.py:566` |
| Replay | CLI SDK | `cmd_replay` em `sdk/tracely_sdk/cli.py:855` |
| Avisos soft | Delta puro | `delta_warnings` em `backend/tracely/domain/gate/warnings.py:11` |
| Replay visual | Script de UI | `build_replay` em `backend/tracely/domain/traces/replay.py:218` |
| Frontend | Next.js 15 App Router | `docker-compose.yml:312-342` |
| OLAP | ClickHouse ReplacingMergeTree | `README.md:492` (o doc diz) |
| OLTP | Postgres + pgvector + Alembic | `README.md:493` (o doc diz) |

Stack (`backend/pyproject.toml:6-60`): FastAPI ≥0.111, SQLAlchemy ≥2.1.1, asyncpg, clickhouse-connect, celery[redis], opentelemetry-proto, langgraph ≥1.0, langchain ≥1.3, scikit-learn, umap-learn, hdbscan, pyjwt, argon2-cffi, cryptography, mcp ≥1.27, stripe, jinja2, simpleeval. SDK (`sdk/pyproject.toml:18-21`): opentelemetry-sdk, opentelemetry-exporter-otlp-proto-http.

### Fluxo de dados (OTLP até o gate)

1. Agente instrumentado envia OTLP/HTTP para `POST /v1/traces` (`backend/tracely/api/routers/otlp.py:18`).
2. `ingest_otlp` grava o blob cru no S3/MinIO e enfileira tarefa Celery (`backend/tracely/services/ingestion_service.py:31-48`).
3. Worker lê o blob, parseia (`backend/tracely/otel/parser.py:37` ou `:44`), mapeia spans, promove atributos de agente/conversa/turno/passo, resolve registry, insere no ClickHouse (`backend/tracely/services/ingestion_service.py:55-94`).
4. Avaliação online dispara juízes (estruturais + LLM) por execução (`backend/tracely/domain/evaluation/evaluators/llm_judge.py:216`).
5. Falhas agrupadas por assinatura estrutural + embedding (`backend/tracely/domain/failure/clustering.py:32`).
6. Promoção: traço com falha vira `EvaluationCase` com fixtures (`fixtures.py` [NÃO-VERIFICADO: linha não confirmada]) e contrato fail-to-pass (`backend/tracely/domain/regression/contract.py:79`).
7. CI roda `tracely replay` ou `tracely gate` (`sdk/tracely_sdk/cli.py:855`, `:566`), que consome fixtures gravadas e avalia contra asserções sem chamar modelo.

## 4. Funcionalidades principais (Foco F34 34.2)

### Ingestão OTLP
O endpoint `otlp_traces` em `backend/tracely/api/routers/otlp.py:18` aceita protobuf e JSON. Valida tamanho por Content-Length e por bytes reais (`:31-36`). Delega para `ingest_otlp` (`:39`) que grava no S3 antes de enfileirar. O parser `events_from_request` em `backend/tracely/otel/parser.py:16` itera resource_spans/scope_spans/spans e chama `_map_span`. Detecta convenção de mensagem (`gen_ai/structured`, `openinference`, `tracely/manual`) em `backend/tracely/otel/convention.py:20`.

### Promoção de agent.id / conversation.id / turn / step
`_attribute_default_agent` em `backend/tracely/services/ingestion_service.py:180` resolve o agente por traço: se há `tracely.tenant.id`, todo span herda o tenant como agent_slug (`:211-216`); senão herda do root ou do primeiro irmão (`:217-225`). O slug herdado É gravado em `agent_slug` e espelhado em `metadata["tracely.agent.id.inherited"]` (não em `tracely.agent.id`), para a UI distinguir slug declarado de back-fill (`:211-225`). Se `default_agent_slug` estiver vazio, nada é herdado (`:195-197`). `_resolve_registry_ids` (`:261`) converte slug em UUID de registry. Conversation ID vem de `session.id`, `gen_ai.conversation.id` ou `tracely.conversation.id` (testes em `backend/tests/test_otel_mapping.py:573-594`). Turn index vem de `tracely.turn.index`; step id/name vêm de `tracely.step.id`/`tracely.step.name` ou, na falta, de atributos LangGraph (`langgraph_step`, `langgraph_node`) (`backend/tracely/otel/span_mapper.py:155-164`; testes `backend/tests/test_otel_mapping.py:207-248`).

### Avaliação por execução
`LLMJudgeEvaluator.run` em `backend/tracely/domain/evaluation/evaluators/llm_judge.py:216` despacha por nível: CONVERSATION (`:397`), AGENT_RUN/message (`:252`), STEP_LEVELS (`:320`). Suporta modos batch e sequential (`:152`). Tipos de saída: score, number, boolean, text, json (`:84`). Modelos de decisão (TypeSafe Jev) em `backend/tracely/domain/evaluation/decision.py:48` para classificação binária/multiclasse/multilabel sem rubrica LLM.

### Agrupamento de falhas em issues
`ClusterEngine.labels_for` em `backend/tracely/domain/failure/clustering.py:32` escolhe regime: n < 4 → grupo único (`:38-39`); n < umap_min_n → HDBSCAN direto sobre distância cosseno (`:43-52`); senão UMAP + HDBSCAN (`:54-66`). Imports lazy de numpy/hdbscan/umap (`:34`, `:41`, `:54`).

### Conversão de rastro com falha em caso hermético
`FixtureBundle.capture` em `backend/tracely/domain/regression/fixtures.py:34` percorre spans e extrai chamadas TOOL e GENERATION ordenadas, preservando args, output, error e tool_call_id (`:36-55`). Serializa para JSON (`:57-80`). `decode` (`:82-97`) rejeita blob vazio ou inválido com ValueError explícito (`:89-96`).

### Contrato fail-to-pass
`evaluate_assertions` em `backend/tracely/domain/regression/contract.py:87` verifica required_tools, forbidden_tools, match_mode (superset/subset/strict/unordered), no_error, allow_tool_errors, max_tool_calls, tool_args (`:98-122`). Retorna tupla ("PASS"/"FAIL", detail_dict) (`:140`). Testes em `backend/tests/test_regression_promote.py` [NÃO-VERIFICADO: linha não confirmada] validam que falha silenciosa (tool pedida mas não executada) gera required_tools correto e que o fix passa.

### Comando gate no CI sem chave e sem gasto
`cmd_gate` em `sdk/tracely_sdk/cli.py:566` usa apenas `TRACELY_API` e `TRACELY_KEY` (chave de ingestão, não de LLM). Faz POST `/api/gate` (`:579`), renderiza console (`:588`), posta status de commit e comentário no PR (`:590`). Exit code: 0=PASS, 1=FAIL ou NO_COVERAGE, 2=INCOMPLETE/ERROR/inalcançável (`:558-563`). Action composta em `.github/actions/tracely-gate/action.yml:68-130` instala SDK via pip e invoca `tracely simulate` ou `tracely gate` (`:104-129`). Sem chave de modelo **no CI**; mas o `tracely gate` não roda o agente nem lê fixtures: ele pede ao servidor, que pareia os casos promovidos com traços já ingeridos (por `run_id` ou digest do input, `backend/tracely/services/gate_service.py:225-232`) e os gradua com `evaluate_contract`, que pode rodar juízes LLM de qualidade no servidor quando o caso exige `assertions.quality` (`backend/tracely/services/case_grading.py:61-99`). Logo "sem gasto" vale para o CI, não necessariamente para o servidor.

### Avisos
`delta_warnings` em `backend/tracely/domain/gate/warnings.py:11` compara latência e tokens contra baseline do último gate PASS. Piso de 50ms para latência evita ruído em replay hermético (`:8`). Thresholds vêm de settings (`:22`, `:28`). Warnings são anexados ao GateRun (`backend/tracely/services/gate_service.py:302-303`) e podem bloquear se `gate_block_on_warnings` estiver ativo (`:311-312`). NO_COVERAGE (o gate não exercitou nada) vira check de commit `failure` e exit 1 (`sdk/tracely_sdk/cli.py:495-498`, `:559`).

### Replay
`cmd_replay` em `sdk/tracely_sdk/cli.py:855` baixa suite via `/api/gate/suite` (`:865`), carrega entrypoint Python ou comando shell (`:887-888`), inicializa SDK com fixtures (`:898`), executa o agente contra input gravado, espera ingestão dos traços (`:806-825`), e dispara gate. Modos: recorded (hermético), lenient (fixtures + live fallback), live (`:886`). Run ID escopo garante pareamento correto (`:774-780`).

Replay visual (UI): `build_replay` em `backend/tracely/domain/traces/replay.py:218` transforma spans em script temporal com atores, estações (desk/computer/library/peer), delegações e bolhas de fala. Puro, sem I/O.

## 5. Modelo de extensão / integrações / APIs expostas

- **Endpoint OTLP:** `POST /v1/traces` (`backend/tracely/api/routers/otlp.py:18`). Qualquer exporter OTLP/HTTP funciona.
- **MCP Server:** montado em `/mcp` (`backend/pyproject.toml:49-51` o doc diz; `mcp≥1.27`). Permite agente de coding ler traços e criar avaliadores.
- **CLI `tracely`:** entry point `tracely_sdk.cli:main` (`sdk/pyproject.toml:60`). Subcomandos: gate, replay, simulate.
- **GitHub Action composta:** `.github/actions/tracely-gate/action.yml:68`. Inputs: mode, agent, api, key, min-pass-rate, max-score-drop, timeout. Usa `GITHUB_TOKEN` para commit status e PR comment (`sdk/tracely_sdk/cli.py:479-504`).
- **SDK Python:** `tracely.init()`, `tracely.trace()`, `@observe`, context managers `agent`/`tool`/`llm`. Extras opcionais para openai, anthropic, google, langchain, etc. (`sdk/pyproject.toml:29-57`).
- **API REST interna:** `/api/gate`, `/api/gate/suite`, `/api/gate/simulate`, `/api/gates/{id}`, `/api/scenarios`, `/api/share` (links públicos de gate). Chamadas via urllib stdlib na CLI (`sdk/tracely_sdk/cli.py:58-69`).

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Traços e scores (OLAP) | ClickHouse ReplacingMergeTree | `README.md:492` (doc); inserção em `backend/tracely/services/ingestion_service.py:71` |
| Registry (agentes, casos, suites, gates) | Postgres + pgvector + SQLAlchemy + Alembic | `README.md:493` (doc); modelos importados em `backend/tracely/services/gate_service.py:51-59` |
| Blobs (fixtures, traços crus) | MinIO/S3 | `backend/tracely/services/ingestion_service.py:42-43`; `backend/tracely/domain/regression/fixtures.py:26-27` (docstring) |
| Fila / cache | Redis + Celery | `docker-compose.yml:180-189`; `backend/tracely/services/ingestion_service.py:44` |
| Checkpoints de juiz sequencial | Postgres (LangGraph checkpointer) | `backend/pyproject.toml:33`; `backend/tracely/domain/evaluation/evaluators/llm_judge.py:193-197` |
| Estado de billing/quota | Postgres (via Stripe) | `backend/pyproject.toml:54` |

Não há banco vetorial externo além do pgvector no Postgres. Embeddings para clustering rodam em memória no worker (numpy/umap/hdbscan lazy-loaded, `backend/tracely/domain/failure/clustering.py:34-54`).

## 7. Segurança

Avaliação estática, sem execução. Threat-db/OSV não foram consultados nesta rodada.

- **Segredos:** Chaves de API (OPENROUTER_API_KEY, STRIPE_SECRET_KEY, CLERK_SECRET_KEY, etc.) passadas por variáveis de ambiente (`docker-compose.yml:39-142`). Chave de ingestão usada como Bearer token no OTLP (`backend/tracely/api/routers/otlp.py:21`). SECRETS_ENCRYPTION_KEY para criptografar chaves OpenRouter de workspaces em repouso via Fernet (`backend/pyproject.toml:44-47`).
- **CI:** Workflows usam `secrets.TRACELY_API` e `secrets.TRACELY_KEY` (`.github/workflows/tracely-gate.yml:45-46`). Fork/Dependabot PRs não recebem secrets; o gate pula com exit 0 e notice (`.github/actions/tracely-gate/action.yml:100-103`, `.github/workflows/tracely-gate.yml:52-55`). Isso é seguro: não pinta vermelho falso, mas também não valida forks.
- **Rede:** Backend escuta 0.0.0.0:8000 (`docker-compose.yml:248`). ALLOW_PRIVATE_URLS controla acesso a endpoints internos por cenários (`docker-compose.yml:136`).
- **Auth:** Três modos: dev (aberto, só ingest key), local (email/password + Argon2), clerk (JWT RS256/JWKS) (`docker-compose.yml:97-103`; `backend/pyproject.toml:41-43`).
- **Telemetria:** PostHog opcional para sessões de juiz/assistente (`backend/pyproject.toml:36-40`; `docker-compose.yml:73-74`). Sentry opcional (`:110-111`).
- **Inputs de usuário:** Alertas usam Jinja2 sandboxed e simpleeval com allowlist (`backend/pyproject.toml:55-59`). Action composta passa inputs como env vars, nunca interpolados no shell (`.github/actions/tracely-gate/action.yml:77-78`).
- **Binários versionados:** Imagens Docker pinadas por tag (clickhouse:24.8, pgvector:pg17, redis:7) (`docker-compose.yml:147-181`). MinIO usa imagem comunitária pgsty/minio pois oficial sumiu (`:191-194`).
- **Audit:** pip-audit e pnpm audit rodados em CI com `continue-on-error: true` (informativo, não bloqueia) (`.github/workflows/ci.yml:114-125`).

## 8. Qualidade de código e testes

- Testes unitários puros (sem infra) para mapping OTLP (`backend/tests/test_otel_mapping.py`, 766 linhas, 40+ testes cobrindo gen_ai, OpenInference, LangChain, Vercel AI, LiteLLM, Anthropic thinking blocks, tool enrichment cross-trace).
- Testes de contrato fail-to-pass (`backend/tests/test_regression_promote.py:47-86`): falha silenciosa, fix, superset, dedup.
- Testes de fixtures e decode (`backend/tests/test_replay_suite_fixtures.py:61-93`): bundle carregado, erro propagado, lixo rejeitado.
- Testes de gate eval (`backend/tests/test_gate_eval.py:35-185`): evaluate_case PASS/FAIL, delta_warnings, _final_status (all-skip=NO_COVERAGE, no-cases=PASS), targeting/sampling desligado no gate.
- CI: ruff check + pytest backend/sdk (`.github/workflows/ci.yml:36-38`), next build com retry 3x (`:69-76`), docker build de ambas imagens (`:81-104`).
- Código denso, docstrings longas e precisas (ex: `backend/tracely/domain/evaluation/evaluators/llm_judge.py:1-45`, `backend/tracely/domain/traces/replay.py:1-12`, `backend/tracely/domain/regression/fixtures.py:1-6`). Funções puras isoladas para lógica crítica (`contract.py`, `warnings.py`, `clustering.py`).

## 9. Pontos de atenção e riscos

- **Celery solo pool:** Default `--pool=solo --concurrency=1` (`docker-compose.yml:281`). Tarefas de ingestão bloqueiam avaliação se houver gargalo. Prod exige prefork (`:276-280` o doc diz).
- **UMAP/HDBSCAN fork-fragile:** Comentário explícito (`docker-compose.yml:22-23`). Solo pool é mitigação, mas limita throughput.
- **ClickHouse system logs sem TTL:** Crescem indefinidamente. Beat sweep noturno limita (`docker-compose.yml:15-18`).
- **Action gate em fork PRs:** Pula silenciosamente (`.github/actions/tracely-gate/action.yml:100-103`). Um atacante pode abrir PR de fork sem gate rodar. Mitigação: branch protection exigindo status check de branches internas.
- **Custo de assistente in-app:** Roda com chave própria do Tracely (`docker-compose.yml:54-65`). Budget USD por conversa (`:65`), mas sem rate-limit global visível.
- **Decision model fallback:** Se Jev falha ou contexto estoura, cai para LLM com schema gerado dinamicamente (`backend/tracely/domain/evaluation/decision.py:208-285`). Custo inesperado se fallback for frequente.

## 10. Escopo da leitura

**Lidos integralmente ou parcialmente (com numeração):**
`README.md` (1-500), `LICENSE`, `backend/pyproject.toml`, `sdk/pyproject.toml`, `Makefile`, `docker-compose.yml`, `.github/workflows/ci.yml`, `.github/workflows/tracely-gate.yml`, `.github/actions/tracely-gate/action.yml`, `backend/tracely/api/routers/otlp.py`, `backend/tracely/otel/parser.py`, `backend/tracely/otel/convention.py`, `backend/tracely/otel/attributes.py`, `backend/tracely/services/ingestion_service.py`, `backend/tracely/domain/evaluation/evaluators/llm_judge.py`, `backend/tracely/domain/evaluation/decision.py`, `backend/tracely/domain/failure/clustering.py`, `backend/tracely/domain/regression/contract.py`, `backend/tracely/domain/regression/fixtures.py`, `backend/tracely/domain/gate/warnings.py`, `backend/tracely/services/gate_service.py` (1-900), `backend/tracely/domain/traces/replay.py`, `backend/tests/test_otel_mapping.py`, `backend/tests/test_regression_promote.py`, `backend/tests/test_replay_suite_fixtures.py`, `backend/tests/test_gate_eval.py`, `sdk/tracely_sdk/cli.py` (1-900), `design/part2-tracely/05-regression-testing.md`.

**Fora do escopo (não lidos):**
Frontend TSX/TS (322+ arquivos), migrations SQL/Alembic (40+ arquivos), workers/tracely_workers (2 arquivos), sdk/tracely_sdk export/init/fixtures internals, docs Nextra, scripts de seed, deploy EKS/Railway/Coolify, skills/.agents/.claude, consortium/, demo/.

## 11. Para o zylos-next (F34)

O zylos-next é runtime multiagente pessoal em Rust. Os itens F34 34.2 mapeiam diretamente para o que o Tracely implementa. Abaixo, o que vale portar, como, e a questão de licença.

**Licença:** MIT (`LICENSE:1-22`). Permite cópia direta de código com atribuição. Pode-se copiar trechos para Rust reescritos, ou usar como referência arquitetural livre.

### Ingestão OTLP e promoção de agent.id/conversation.id/turn/step
O Tracely recebe OTLP protobuf/JSON e promove atributos a colunas indexadas. No zylos (Rust), usar `opentelemetry-proto` crate para decodificar `ExportTraceServiceRequest`. A lógica de promoção de `tracely.agent.id`, `tracely.conversation.id`, `turn.index`, `step.name` é pura extração de atributos (`backend/tracely/otel/span_mapper.py:137-164`; `attributes.py` só decodifica `AnyValue`, não promove nada). Portar como função Rust `promote_agent_semantics(spans: &mut [Span])` que extrai tenant/agent/conversation/turn/step dos attributes e os coloca em campos tipados do struct de evento interno. A regra de herança (tenant > root > sibling > default) em `backend/tracely/services/ingestion_service.py:180-225` é diretamente traduzível.

### Avaliação por execução
O Tracely avalia por trace/run/span com juízes estruturais e LLM (`backend/tracely/domain/evaluation/evaluators/llm_judge.py:216-235`). No zylos, a avaliação estrutural (required_tools, no_error, match_mode) é o núcleo. Portar `evaluate_assertions` (`backend/tracely/domain/regression/contract.py:87-140`) como `fn evaluate_contract(assertions: &Assertions, trajectory: &Trajectory) -> Verdict` em Rust. É função pura, sem I/O, perfeita para sistema. Juízes LLM podem ser delegados a provedor externo via tool call do próprio agente.

### Agrupamento de falhas em issues
Clustering com UMAP+HDBSCAN (`backend/tracely/domain/failure/clustering.py:32-66`) depende de numpy/scikit. No zylos, usar uma assinatura hash barata como primeira camada de grouping, como o Tracely faz antes do embedding — mas note que a assinatura do Tracely NÃO é sequência de tools + padrão de erro: é o conjunto de avaliadores que falharam + o texto da falha mascarado (ids/números/strings) → sha256, com fallback por sobreposição de tokens (`backend/tracely/domain/failure/signature.py:1-12`). Para similaridade semântica, usar embeddings via crate `fastembed` ou chamada a provider, armazenar em SQLite com vetor (sqlite-vec) ou Qdrant embutido. O limiar de merge (`CLUSTER_MERGE_SIMILARITY`, sobreposição de tokens, padrão 0.5) em `docker-compose.yml:90-93` é configurável.

### Conversão de rastro com falha em caso hermético (fixtures + fail-to-pass)
Este é o item mais valioso. `FixtureBundle.capture` (`backend/tracely/domain/regression/fixtures.py:34-55`) grava tool calls e LLM calls ordenadas com args/output/error. Em Rust: `struct FixtureCall { name: String, args: Value, output: Value, error: Option<String>, tool_call_id: String }` e `struct FixtureBundle { tools: Vec<FixtureCall>, llm: Vec<FixtureCall> }`. Serializar via serde_json. O contrato fail-to-pass (`backend/tracely/domain/regression/contract.py:87-140`, embrulhado por `evaluate_contract` em `backend/tracely/domain/regression/outcome.py:107-128`, que soma os juízes de qualidade) já deve ser portado como dito acima. O ciclo completo: falha detectada → snapshot dos spans em FixtureBundle → armazenamento local (arquivo JSON no workspace do agente) → registro do caso com required_tools derivado da trajetória.

### Comando gate no CI sem chave e sem gasto
O gate do Tracely (`sdk/tracely_sdk/cli.py:566-591`) não é offline nem lê fixtures: faz POST ao servidor, que pareia casos promovidos com traços já ingeridos (gerados antes por `tracely replay`, que é quem serve as fixtures) e gradua estrutural + juízes LLM de qualidade opcionais (`backend/tracely/services/case_grading.py:61-99`). O desenho abaixo para o zylos (gate local que já faz o replay) é, portanto, uma fusão de `replay`+`gate`, não uma cópia. No zylos, implementar `zylos gate` como subcomando Rust que: (1) lista casos promovidos do storage local, (2) para cada caso, carrega fixtures, (3) injeta fixtures no runtime do agente via seam `call_tool`/`call_llm` mockado, (4) coleta trajetória produzida, (5) roda `evaluate_contract`, (6) agrega PASS/FAIL, (7) exit code 0/1. Zero chamadas de rede, zero chaves de LLM. A action GitHub (`.github/actions/tracely-gate/action.yml:68-130`) serve de template para `zylos-gate-action`.

### Avisos
`delta_warnings` (`backend/tracely/domain/gate/warnings.py:11-32`) compara métricas contra baseline. Em Rust: armazenar último gate PASS em arquivo state (JSON/TOML no `.zylos/`), calcular deltas percentuais de latência e tokens, emitir warnings como annotations no stdout (formato `::warning::` do Actions).

### Replay
O replay visual (`backend/tracely/domain/traces/replay.py:218`) é específico para UI web. Para o zylos, o replay relevante é o hermético de CI (`sdk/tracely_sdk/cli.py:855-900`). A mecânica de interceptar tool/LLM calls e servir fixtures é implementável em Rust via trait `ToolProvider` e `LlmProvider` com modo `Replay` que consulta `FixtureBundle` por `(name, args_hash)` antes de chamar o real. O run_id scoping (`sdk/tracely_sdk/cli.py:774-780`, `:880-881`) garante que traços antigos não contaminem o gate atual.

### Resumo de portabilidade

| Item F34 | Módulo Tracely | Portar para zylos (Rust) | Complexidade |
|---|---|---|---|
| Ingestão OTLP + promoção | `otlp.py`, `ingestion_service.py` | Sim (opentelemetry-proto crate + fn pura) | Média |
| Avaliação por execução | `llm_judge.py`, `contract.py` | Parcial (só estrutural; LLM via provider) | Baixa |
| Agrupamento em issues | `clustering.py` | Assinatura hash + embeddings externos | Média |
| Caso hermético + fixtures | `fixtures.py` | Sim (serde structs diretos) | Baixa |
| Fail-to-pass contract | `contract.py` | Sim (tradução 1:1 para Rust) | Baixa |
| Gate CI sem chave/gasto | `sdk/tracely_sdk/cli.py:566`, `action.yml` | Sim (subcomando `zylos gate`) | Média |
| Avisos delta | `warnings.py` | Sim (state file + stdout annotations) | Baixa |
| Replay hermético | `sdk/tracely_sdk/cli.py:855`, `fixtures.py` | Sim (mock providers via traits) | Alta |

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 115 |
| Corretas de primeira | 99 |
| Realocadas para a linha real do símbolo | 3 |
| Caminho corrigido | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 13 |
| Problemas restantes após o conserto | 0 |
| Afirmações conferidas pelo espectro | 19 |
| Corrigidas pelo espectro | 8 |

Correções do espectro:
- Herança de agente: "vai para metadata, não para `agent_slug` direto" → o slug herdado é gravado em `agent_slug` E espelhado em `metadata["tracely.agent.id.inherited"]`; sem `default_agent_slug` nada é herdado (`backend/tracely/services/ingestion_service.py:195-225`).
- Turn/step: "turn index e step vêm de atributos LangGraph" → turn index vem de `tracely.turn.index`; step de `tracely.step.*` com fallback LangGraph (`backend/tracely/otel/span_mapper.py:155-164`).
- Exit code do gate: "1=FAIL, 2=ERROR" → 1=FAIL ou NO_COVERAGE, 2=INCOMPLETE/ERROR/inalcançável (`sdk/tracely_sdk/cli.py:558-563`).
- Gate "sem chave e sem gasto": era absoluto → vale para o CI; o servidor pode rodar juízes LLM de qualidade ao graduar o caso (`backend/tracely/services/case_grading.py:61-99`).
- NO_COVERAGE: `cli.py` [NÃO-VERIFICADO] → check `failure` + exit 1 (`sdk/tracely_sdk/cli.py:495-498`, `:559`).
- §11 promoção: âncora `attributes.py` → `backend/tracely/otel/span_mapper.py:137-164` (`attributes.py` só decodifica AnyValue).
- §11 agrupamento: "assinatura = sequência de tools + padrão de erro, idêntica ao Tracely" → assinatura do Tracely = avaliadores que falharam + texto mascarado → sha256, com fallback por sobreposição de tokens (`backend/tracely/domain/failure/signature.py:1-12`; `docker-compose.yml:90-93`).
- §11 gate: "consome fixtures gravadas e roda avaliação estrutural offline" → POST ao servidor, que pareia casos promovidos com traços já ingeridos (fixtures são servidas pelo `tracely replay`) e gradua estrutural + juízes opcionais (`sdk/tracely_sdk/cli.py:566-591`; `backend/tracely/services/gate_service.py:225-232`).

Âncoras [NÃO-VERIFICADO] da §11 preenchidas após leitura (conteúdo correto): `ingestion_service.py:180-225`, `llm_judge.py:216-235`, `clustering.py:32-66`, `contract.py:87-140`, `replay.py:218`, `cli.py:855-900`, `cli.py:774-780`/`:880-881`.
