# Relatório de engenharia reversa por leitura: tomascupr/sandstorm
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
| :--- | :--- |
| Repo | `tomascupr/sandstorm` |
| Commit | `4ddae977a99bbc5be46eab39d75525cc882d15fa` (2026-04-25) |
| Licença | MIT (`LICENSE:1`) |
| Linguagens | Python (79), XSD (78), Markdown (53), JSON (20), YAML (8), TypeScript (3), XML (5), JS (1), TOML (2) |
| Arquivos versionados | 261 |
| Pastas de topo | `.claude` (124), `src` (45), `tests` (21), raiz (19), `docs` (17), `examples` (16), `.github` (7), `clients` (7), `deploy` (3), `api` (1), `scripts` (1) |

O repositório **não é trivial**. Possui 79 arquivos Python, 21 arquivos de teste e um runner TypeScript que executa dentro de sandbox E2B. O código confirma a existência de um servidor FastAPI completo, integração Slack via `slack-bolt`, sistema de memória em três camadas, triggers (cron/webhook/reaction), telemetria OpenTelemetry e gestão de ciclo de vida de sandbox.

## 2. Propósito e público

O README diz que é "Claude Agent SDK, or any LLM, as a sandboxed agent in your Slack, on your infra" (`README.md:3`). O público alvo são equipes que precisam de agentes estilo Claude Managed Agents no Slack, mas exigem infraestrutura própria, suporte a múltiplos provedores de LLM e exportação de telemetria para backends abertos (`README.md:29-34`).

O código faz: expõe uma API HTTP (`src/sandstorm/main.py:248-253`), uma CLI (`pyproject.toml:68-69`), um bot Slack (`src/sandstorm/slack_routes.py:40-53`) e um cliente Python assíncrono (`src/sandstorm/client.py:33-136`). Cada requisição cria ou reconecta a um sandbox E2B (`src/sandstorm/sandbox.py:164-172`), injeta o runner Node.js (`src/sandstorm/runner.mjs:1-59`) que chama o `@anthropic-ai/claude-agent-sdk`, e transmite os eventos via SSE (`src/sandstorm/main.py:394-446`).

## 3. Arquitetura e stack

*   **Runtime principal**: Python 3.11+ (`pyproject.toml:8`), FastAPI (`pyproject.toml:10`), Uvicorn (`pyproject.toml:11`).
*   **Sandbox**: E2B (`pyproject.toml:12`). O código cria sandboxes com templates customizados ou cai para o template `claude-code` instalando o SDK em tempo de execução (`src/sandstorm/sandbox.py:40-41`, `src/sandstorm/sandbox.py:100-122`).
*   **Runner do Agente**: Node.js/TypeScript (`src/sandstorm/runner.mjs:1-59`). Executa dentro do sandbox E2B, importando `query` do `@anthropic-ai/claude-agent-sdk` (`src/sandstorm/runner.mjs:8`).
*   **Slack**: `slack-bolt` assíncrono montado como rota FastAPI (`src/sandstorm/slack_routes.py:22`).
*   **Persistência**: Estritamente em memória (Python `deque`) com append-only JSONL no disco para sobrevivência a reinícios (`src/sandstorm/store.py:60-68`, `src/sandstorm/memory.py:54-61`). Sem banco de dados relacional.
*   **Telemetria**: OpenTelemetry opcional (`pyproject.toml:47-53`), ativado pela variável `SANDSTORM_TELEMETRY=1` (`src/sandstorm/telemetry.py:60`). Exporta traces, métricas e logs via OTLP gRPC ou HTTP (`src/sandstorm/telemetry.py:101`).

## 4. Funcionalidades principais

### 4.1 Sandbox fresco por thread (E2B)
O que faz: Cria um sandbox isolado por requisição ou reconecta a um existente usando `AsyncSandbox.connect` (`src/sandstorm/sandbox.py:221-226`).
Como funciona: A função `run_agent_in_sandbox` (`src/sandstorm/sandbox.py:164`) monta o ambiente, faz upload de skills e arquivos (`src/sandstorm/sandbox.py:335`), escreve o `agent_config.json` (`src/sandstorm/sandbox.py:327-344`) e executa `node /opt/agent-runner/runner.mjs` (`src/sandstorm/sandbox.py:370-375`). A saída stdout é enfileirada num `asyncio.Queue` (`src/sandstorm/sandbox.py:174-200`) e consumida pelo gerador SSE. Ao final, se `keep_alive=True` (padrão no Slack), o sandbox é pausado (`src/sandstorm/sandbox.py:439-441`) para preservar estado e parar cobrança, sendo retomado na próxima mensagem da thread.

### 4.2 Multi-provedor (Não apenas Claude)
O que faz: Permite rotear para Vertex AI, Bedrock, Azure Foundry ou qualquer URL base compatível com OpenAI/OpenRouter.
Como funciona: Variáveis de ambiente específicas (`CLAUDE_CODE_USE_VERTEX`, etc.) são lidas em `src/sandstorm/config.py:22-46` e injetadas no ambiente do sandbox (`src/sandstorm/sandbox.py:257-273`). Se houver `ANTHROPIC_BASE_URL` e `ANTHROPIC_AUTH_TOKEN`, a chave oficial da Anthropic é zerada para evitar validação de modelo pelo SDK (`src/sandstorm/sandbox.py:272-273`). O runner.mjs passa essas configurações diretamente para o SDK da Anthropic (`src/sandstorm/runner.mjs:25-41`).

### 4.3 Rastro OpenTelemetry
O que faz: Emite spans e métricas para qualquer backend OTLP.
Como funciona: O módulo `src/sandstorm/telemetry.py` inicializa providers se habilitado (`src/sandstorm/telemetry.py:226`). Spans cobrem criação de sandbox (`src/sandstorm/sandbox.py:86-88`), execução do agente (`src/sandstorm/sandbox.py:380-387`), webhooks E2B (`src/sandstorm/main.py:332`) e queries HTTP (`src/sandstorm/main.py:419-427`). Métricas incluem contadores de requisições, histogramas de duração e contadores de erros (`src/sandstorm/telemetry.py:226`). Quando desabilitado, usa classes `_NoOpTracer` e `_NoOpSpan` para custo zero (`src/sandstorm/telemetry.py:21-42`).

### 4.4 Replay de sessão com outro modelo
O que faz: Retoma uma execução anterior alterando parâmetros.
Como funciona: O `QueryRequest` aceita `resume` (ID da sessão do SDK) e `fork_session` (`src/sandstorm/models.py:96-106`). O `RunStore` persiste o `agent_session_id` extraído do evento `result` ou `system init` do SDK (`src/sandstorm/main.py:438-443`, `src/sandstorm/store.py:31`). No replay, esses valores são passados ao `agent_config.json` (`src/sandstorm/config.py:412-413`) e mapeados para as opções do SDK no runner (`src/sandstorm/runner.mjs:33-35`), permitindo bifurcar a transcrição com um modelo diferente.

### 4.5 Integração Slack nativa
O que faz: Responde a menções, DMs, comandos barra e reações.
Como funciona: Eventos chegam em `/slack/events` (`src/sandstorm/slack_routes.py:40-53`), delegados ao `slack-bolt`. O histórico da thread é baixado com paginação (`src/sandstorm/slack.py:140-161`), formatado como contexto (`src/sandstorm/slack.py:189-226`), e arquivos até 50MB são baixados e classificados como texto ou binários (`src/sandstorm/slack.py:320`). A ponte `_stream_to_slack` consome o gerador SSE e atualiza a mensagem no Slack via `streamer.append` (`src/sandstorm/slack.py:320-450`).

### 4.6 Memória em três escopos
O que faz: Persiste fatos nos níveis `user`, `channel` e `team`.
Como funciona: `MemoryStore` (`src/sandstorm/memory.py:54-306`) armazena objetos `Memory` num `deque` limitado a 10.000 itens e num arquivo `.sandstorm/memories.jsonl` (`src/sandstorm/memory.py:57`). Deleções usam registros "tombstone" (`src/sandstorm/memory.py:161`). Na montagem do prompt, as memórias são concatenadas na ordem team -> channel -> user e anexadas ao `system_prompt` (`src/sandstorm/memory.py:246-262`, `src/sandstorm/config.py:376-380`).

### 4.7 Triggers (Cron, Webhook, Reaction)
O que faz: Dispara execuções de agente automaticamente.
Como funciona: Definidos em `sandstorm.json`, validados em `src/sandstorm/triggers.py:53-184`. Cron usa `croniter` num loop asyncio (`src/sandstorm/triggers.py:276-323`). Webhooks montam rotas POST dinâmicas no FastAPI com verificação de segredo (`src/sandstorm/main.py:175-205`). Prompts suportam interpolação segura com envelope XML (`<trigger_value>`) para mitigar injeção de prompt via payload do webhook (`src/sandstorm/triggers.py:289`).

## 5. Modelo de extensão / integrações / APIs expostas

*   **HTTP API**: `POST /query` (execução principal, SSE) (`src/sandstorm/main.py:373-450`), `GET /runs` (histórico) (`src/sandstorm/main.py:261`), `POST /webhooks/e2b` (ciclo de vida do sandbox) (`src/sandstorm/main.py:309`). Rotas de trigger são montadas dinamicamente (`src/sandstorm/main.py:198-204`).
*   **MCP Servers**: Configurados via `sandstorm.json` (`mcp_servers`). Suporta resolução de placeholders `${VAR}` e `${VAR:-default}` (`src/sandstorm/config.py:238-269`). Toolpacks embutidos (Linear, Notion, Firecrawl, Exa, GitHub) definidos em `src/sandstorm/toolpacks.py:47-115`.
*   **Skills**: Diretórios locais contendo `SKILL.md` são carregados (`src/sandstorm/files.py:75-116`), filtrados por whitelist (`src/sandstorm/config.py:326-328`) e enviados para o caminho `/home/user/.claude/skills/` no sandbox (`src/sandstorm/files.py:126-161`).
*   **Cliente Python**: Classe `SandstormClient` (`src/sandstorm/client.py:33-136`) consome o stream SSE via `httpx-sse`.

## 6. Estado, persistência, memória

Não há banco de dados. Todo o estado é mantido em estruturas Python em memória com espelhamento append-only em arquivos JSONL na pasta `.sandstorm/`:

*   **Runs**: `RunStore` (`src/sandstorm/store.py:60-282`), `deque(maxlen=200)`, arquivo `.sandstorm/runs.jsonl`. Compactação automática se o arquivo exceder 10x o maxlen (`src/sandstorm/store.py:71-100`).
*   **Memórias**: `MemoryStore` (`src/sandstorm/memory.py:54-306`), `deque(maxlen=10000)`, arquivo `.sandstorm/memories.jsonl`.
*   **Cancelamento**: Dicionário estritamente em memória `_active_runs: dict[str, asyncio.Event]` (`src/sandstorm/cancellation.py:25`). Perdido no restart, o que o código considera aceitável pois runs em andamento não sobrevivem a restarts de qualquer forma (`src/sandstorm/cancellation.py:25`).
*   **Estado do Sandbox**: O ID do sandbox e o ID da sessão do agente são salvos no registro da run (`src/sandstorm/store.py:31-32`). O Slack usa isso para reconectar threads após restarts (`src/sandstorm/store.py:217-233`).

## 7. Segurança

*   **Autenticação API**: Bearer token via `SANDSTORM_API_KEY` (mínimo 32 chars). Usa `secrets.compare_digest` para comparação em tempo constante (`src/sandstorm/auth.py:64`). Desabilitada por padrão se a variável não estiver presente (`src/sandstorm/auth.py:21-24`).
*   **Webhooks E2B**: Assinatura HMAC-SHA256 verificada com `hmac.compare_digest` (`src/sandstorm/main.py:334-344`).
*   **Injeção de Prompt em Triggers**: Valores interpolados em templates de webhook são encapsulados em tags XML `<trigger_value>` com escape de entidades (`&lt;`, `&gt;`, `&amp;`) para impedir que payloads quebrem o wrapper (`src/sandstorm/triggers.py:187-230`).
*   **Permissões no Sandbox**: O runner.mjs seta `permissionMode: "bypassPermissions"` e `allowDangerouslySkipPermissions: true` (`src/sandstorm/runner.mjs:18-19`). O isolamento depende inteiramente do E2B.
*   **Validação de Caminhos**: Upload de arquivos rejeita caminhos absolutos e traversals (`..`) (`src/sandstorm/models.py:192-198`). Scaffolding de starters valida resolução contra o diretório raiz de destino (`src/sandstorm/cli.py:219-227`).
*   **Arquivo de Memória**: Criado com permissão `0o600` para evitar vazamento de credenciais salvas acidentalmente pelos usuários (`src/sandstorm/memory.py:34`, `src/sandstorm/memory.py:271-272`).

## 8. Build, testes, CI

*   **Build**: Hatchling (`pyproject.toml:62`). Empacota o `runner.mjs` e manifestos Slack como artefatos (`pyproject.toml:61-65`).
*   **Lint/Typecheck**: Ruff (`pyproject.toml:81-86`) e Pyright (`pyproject.toml:88-90`).
*   **Testes**: Pytest (`pyproject.toml:47`). A evidência contém suítes densas para `store` (compactação JSONL, evicção, compatibilidade pré-upgrade), `memory` (escopos, tombstones, ownership gates), `triggers` (validação cron, paths reservados, safe wrap), `telemetry` (estado no-op vs habilitado) e `sandbox_skills` (whitelists, merges).
*   **CI**: Badge aponta para `.github/workflows/ci.yml` (`README.md:9`).

## 9. Pontos de atenção e riscos

*   **Licença**: MIT (`LICENSE:1`). Permite cópia, modificação e uso comercial sem restrições copyleft.
*   **Dependência Crítica de Terceiros**: O runtime é acoplado ao E2B (`_RUNTIME_PROVIDERS = frozenset({"e2b"})` em `src/sandstorm/config.py:52`). Não há backend de sandbox local (Docker/gVisor) implementado no código. Se o E2B cair ou mudar a API, o sistema para.
*   **Persistência Frágil**: JSONL append-only com compactação básica. Não suporta concorrência multi-processo (várias instâncias do servidor sobrescreverão ou corromperão o arquivo).
*   **Risco de Comando no Runner**: `bypassPermissions` (`src/sandstorm/runner.mjs:18`) significa que o LLM tem execução arbitrária dentro do container E2B. O risco é mitigado pelo isolamento do microVM do E2B, mas um exploit de fuga de VM comprometeria a infraestrutura.
*   **Vazamento de Secrets via Memória**: Usuários podem usar `/remember minha senha é X`. O código tenta mitigar com chmod 600 (`src/sandstorm/memory.py:34`), mas o texto vai limpo para o prompt do LLM e para o provedor.
*   **Falta de Durabilidade em Triggers**: O código admite explicitamente que triggers cron perdidos durante downtime não são executados retroativamente ("No durable queue in v0.9.1" - `src/sandstorm/triggers.py:8-10`).

## 10. Escopo da leitura

*   **Lido integralmente**: `LICENSE`, `README.md`, `pyproject.toml`, `src/sandstorm/main.py`, `cli.py`, `runner.mjs`, `sandbox.py`, `e2b_api.py`, `slack.py`, `slack_routes.py`, `memory.py`, `store.py`, `telemetry.py`, `triggers.py`, `cancellation.py`, `config.py`, `models.py`, `toolpacks.py`, `files.py`, `channels.py`, `auth.py`, `app_home.py`, `client.py`, `starter_catalog.py`, `doctor.py`, `api/index.py`. Testes: `test_sandbox_skills.py`, `test_memory.py`, `test_slack_routes.py`, `test_telemetry.py`, `test_triggers.py`, `test_store.py`, `test_cancellation.py`. Buscas no mapa zylos.
*   **Fora do escopo (não lido)**: Conteúdo das pastas `.claude/` (124 arquivos, provavelmente definições de skills/agentes), `docs/` (17 arquivos), `examples/` (16 arquivos), `clients/` (7 arquivos), `deploy/` (3 arquivos), scripts auxiliares e arquivos XSD/JSON/YAML restantes.

## 11. Para o zylos-next (F34): o que construir, como (em Rust) e por quê; o que o zylos já tem na área; veredito final

A rodada esperava deste repo: Agente em sandbox novo por conversa do Slack, rastro OTel, replay de uma execução com outro modelo. O código confirma integralmente essas três capacidades.

**O que o zylos já tem na área:**
*   *Sandbox por conversa*: O zylos possui `crates/zylos-docker` (isolamento Docker por agente), `crates/zylos-sandbox` (WASM snapshot/resume, Docker per-agent) e `crates/zylos-channels` (persistência SQLite de canais/mensagens). A busca por `thread_sandbox_id` no zylos retornou SEM OCORRÊNCIAS, indicando que o mapeamento exato 1:1 entre thread de chat e sandbox pausado ainda não está formalizado com esse nome, mas a infraestrutura de isolamento existe.
*   *Rastro OTel*: O zylos possui `crates/zylos-analytics` (coleta de eventos, latência, custo) e `crates/zylos-audit-log` (trilha de auditoria com hash de argumentos). A busca por `OtelTracer` retornou SEM OCORRÊNCIAS, sugerindo que a exportação OTLP nativa padronizada pode não estar centralizada num tracer único com este nome, mas a coleta analítica está presente.
*   *Replay com outro modelo*: O zylos possui `crates/zylos-cerebelo` (checkpoint/rollback com shadow-git), `crates/zylos-model-config` (Multi-Model Selector com herança global->bot->conversation) e `crates/zylos-store`/memória. A busca por `replay_session` retornou SEM OCORRÊNCIAS.
*   *Integração Slack/Chat*: `crates/zylos-live-comm` (AG-UI streaming, EventBus), `crates/zylos-channels` (SQLite). Busca por `SlackSocketMode` retornou SEM OCORRÊNCIAS.
*   *Memória em camadas*: `crates/zylos-memory-system` (ContextGraph, 4-scope isolation: Global, Team, Agent, Task) e `crates/zylos-memory-sync`. O Sandstorm tem 3 escopos (Team, Channel, User) em JSONL; o zylos já tem uma arquitetura superior em SQLite WAL + petgraph.
*   *Triggers/Eventos*: `crates/zylos-bot-system` (LifecycleManager, DAGExecutor). Busca por `TriggerScheduler` retornou SEM OCORRÊNCIAS.

**O que construir (Ideias a extrair):**
1.  **Mapeamento Thread-to-Sandbox (Item 34.23 / 34.19)**: Implementar no `zylos-gateway` ou `zylos-channels` uma tabela de associação que vincule `(workspace_id, channel_id, thread_ts)` a um `sandbox_id` ou `wasm_snapshot_id` específico. Quando uma nova mensagem chega na thread, o `zylos-sandbox` deve chamar `resume()` no snapshot correspondente em vez de criar um novo ambiente. Isso materializa a continuidade de contexto do Sandstorm usando WASM/Docker em vez de depender do E2B.
2.  **Exportador OTLP Nativo para Analytics (Item 34.2)**: O `zylos-analytics` coleta dados, mas o Sandstorm demonstra o valor de emitir traces estruturados (spans de criação de sandbox, execução de ferramenta, custo) diretamente para backends OTLP. Construir um adapter no `zylos-analytics` que traduza os eventos internos do zylos para o formato OpenTelemetry Rust (`opentelemetry-otlp` crate), permitindo que o item 34.2 (rastro -> teste de regressão) consuma traces padronizados.
3.  **Bifurcação de Sessão para Replay (Item 34.2 / 34.18)**: O mecanismo de `fork_session` do Sandstorm (`src/sandstorm/models.py:103-106`) é valioso para o laço de melhoria do harness (34.18). No `zylos-cerebelo` ou `zylos-agente`, implementar a capacidade de carregar um checkpoint de uma execução passada, duplicar o grafo de estado (shadow-git branch) e submeter o mesmo prompt original a um modelo mais barato ou diferente (`zylos-model-config`), comparando os rastros resultantes para gerar testes de regressão automáticos.
4.  **Safe Wrap para Gatilhos de Webhook (Item 34.12)**: O Sandstorm encapsula variáveis interpoladas de webhooks em tags XML escapadas (`src/sandstorm/triggers.py:227-230`) para evitar injeção de prompt. O `zylos-gateway` ou o módulo responsável por receber webhooks externos deve adotar essa mesma estratégia de sanitização determinística antes de injetar payloads no contexto do agente.

**Veredito final:**
SÓ IDEIA (para os itens 34.2, 34.19, 34.23): O Sandstorm prova o valor do modelo "um sandbox pausado por thread", "replay bifurcado" e "OTel nativo", mas sua implementação é acoplada ao E2B, escrita em Python e usa persistência JSONL frágil. O zylos já possui a infraestrutura pesada equivalente e superior em Rust (`zylos-sandbox`, `zylos-cerebelo`, `zylos-memory-system`, `zylos-analytics`). Copiar código é desnecessário e inviável pela diferença de linguagem; adotar a arquitetura de mapeamento thread-sandbox e a estratégia de safe-wrapping de triggers como especificação comportamental para os crates existentes do zylos é o caminho correto.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 100 |
| Corretas de primeira | 100 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
