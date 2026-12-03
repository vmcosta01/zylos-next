# Relatório de engenharia reversa por leitura: lastmile-ai/mcp-agent
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
|---|---|
| Repo | lastmile-ai/mcp-agent |
| Commit | f62d849350816588b1c6294e7914bbe4d8b84072 |
| Data | 2026-01-25T11:35:15-05:00 |
| Licença | Apache License 2.0 (`LICENSE:1`) |
| Linguagens | Python (596 arquivos .py), TypeScript (15 .ts, 11 .tsx) |
| Arquivos versionados | 1176 |

Não é trivial. O repositório possui uma base de código substancial distribuída em `src/` (412 arquivos), `examples/` (483 arquivos) e `tests/` (155 arquivos). A rodada esperava padrões sobre MCP e execução durável, e afirmou que o item já estava coberto pelo zylos. O código confirma a presença de ambos os mecanismos, mas implementados em Python com dependência direta do SDK Temporal e do ecossistema MCP oficial em Python.

## 2. Propósito e público

O README diz que é um framework simples e componível para construir agentes efetivos usando o Model Context Protocol (MCP) (`README.md:38`). O público alvo são desenvolvedores Python que desejam orquestrar LLMs conectados a servidores MCP sem gerenciar manualmente o ciclo de vida das conexões ou implementar padrões de workflow do zero. O código faz: expõe uma classe `MCPApp` como ponto de entrada (`src/mcp_agent/app.py:66`) e um modelo `Agent` baseado em Pydantic que consome ferramentas agregadas de múltiplos servidores MCP (`src/mcp_agent/agents/agent.py:62`).

## 3. Arquitetura e stack

A arquitetura é baseada em injeção de contexto global e executores intercambiáveis.
Stack principal lida no `pyproject.toml:16-39`: Python >=3.10, Pydantic v2, FastAPI, httpx, OpenTelemetry, pacote oficial `mcp>=1.20.0`.
Execução assíncrona via `asyncio` por padrão, com suporte opcional a `temporalio` (`pyproject.toml:42-44`).

Componentes centrais lidos no código:
1. `MCPApp` (`src/mcp_agent/app.py:66`): gerencia estado global, inicializa o `Context`, carrega subagentes e registra workflows.
2. `Context` (`src/mcp_agent/core/context.py:66`): herda de `MCPContext` e atua como contêiner de estado compartilhado (registros, executor, sessões, telemetria).
3. `Executor` (`src/mcp_agent/executor/executor.py:53`): classe abstrata com implementação `AsyncioExecutor` (`src/mcp_agent/executor/executor.py:243`) e `TemporalExecutor` [NÃO-VERIFICADO na evidência fornecida, mas referenciado em `src/mcp_agent/core/context.py:432`].
4. `MCPAggregator` (`src/mcp_agent/mcp/mcp_aggregator.py:82`): agrega ferramentas, prompts e recursos de múltiplos servidores MCP, aplicando namespace por nome do servidor.
5. `MCPConnectionManager` (`src/mcp_agent/mcp/mcp_connection_manager.py:232`): gerencia o ciclo de vida de conexões persistentes com servidores MCP usando `anyio.TaskGroup`.
6. `ServerRegistry` (`src/mcp_agent/mcp/mcp_server_registry.py:64`): carrega configurações de servidores de um YAML e instancia transportes (stdio, sse, streamable_http, websocket).

## 4. Funcionalidades principais

**Inicialização de App e Contexto**
O que faz: Configura o ambiente, injeta variáveis de ambiente e prepara o executor.
Onde: `src/mcp_agent/app.py:282` (`initialize`), `src/mcp_agent/app.py:282` (`_apply_environment_bindings`).
Como funciona: Lê configurações via `get_settings()`, aplica bindings de `.env` (`src/mcp_agent/app.py:273`), instancia o `Context` chamando `initialize_context` e seleciona o executor (`AsyncioExecutor` ou Temporal) em `src/mcp_agent/core/context.py:424-439`.

**Gestão de Agentes e Agregação MCP**
O que faz: Conecta o agente a servidores MCP e expõe suas ferramentas ao LLM.
Onde: `src/mcp_agent/agents/agent.py:260` (`initialize`), `src/mcp_agent/mcp/mcp_aggregator.py:150` (`initialize`), `src/mcp_agent/mcp/mcp_aggregator.py:307` (`load_server`).
Como funciona: O `Agent.initialize` delega ao executor a tarefa de inicializar o agregador. O `MCPAggregator.load_server` busca capacidades do servidor, itera sobre as ferramentas retornadas e as armazena num mapa com namespace `server_name_tool_name` (`src/mcp_agent/mcp/mcp_aggregator.py:365`). Ferramentas podem ser filtradas por uma lista de permissão `allowed_tools` (`src/mcp_agent/config.py:274`, aplicada em `src/mcp_agent/mcp/mcp_aggregator.py:363`).

**Execução Durável e Workflows**
O que faz: Permite rodar workflows com pausar, retomar e cancelar.
Onde: `src/mcp_agent/executor/workflow.py:81` (`Workflow`), `src/mcp_agent/executor/workflow.py:200` (`run_async`), `src/mcp_agent/executor/workflow.py:373` (`resume`), `src/mcp_agent/executor/workflow.py:415` (`cancel`).
Como funciona: A classe base `Workflow` mantém um `WorkflowState` (`src/mcp_agent/executor/workflow.py:40`). O método `run_async` cria tarefas asyncio concorrentes para a execução e para escutar sinais de cancelamento (`src/mcp_agent/executor/workflow.py:308`). Se o motor for Temporal, delega o início para o `TemporalExecutor` (`src/mcp_agent/executor/workflow.py:242`).

**Sistema de Sinais**
O que faz: Comunicação assíncrona entre workflows e componentes externos.
Onde: `src/mcp_agent/executor/workflow_signal.py:15` (`Signal`), `src/mcp_agent/executor/workflow_signal.py:277` (`AsyncioSignalHandler`), `src/mcp_agent/executor/temporal/workflow_signal.py:23` (`TemporalSignalHandler`).
Como funciona: No modo asyncio, usa `asyncio.Event` para bloquear até que um sinal seja emitido (`src/mcp_agent/executor/workflow_signal.py:285-308`). No modo Temporal, usa um `SignalMailbox` com contador de versão determinístico acoplado a `workflow.wait_condition` (`src/mcp_agent/executor/temporal/workflow_signal.py:116-118`).

**Proxy de Sessão Temporal (SessionProxy)**
O que faz: Permite que código rodando dentro de workers do Temporal envie logs, notificações e requisições de volta para o cliente MCP original.
Onde: `src/mcp_agent/executor/temporal/session_proxy.py:30`.
Como funciona: Subclasse de `ServerSession` que ignora streams reais e roteia chamadas como `notify` e `request` através de atividades do Temporal (`SystemActivities` em `src/mcp_agent/executor/temporal/system_activities.py:16`) que fazem chamadas HTTP para um gateway interno (`src/mcp_agent/mcp/client_proxy.py:40-261`).

**Sampling e Elicitation com Aprovação Humana**
O que faz: Intercepta pedidos de sampling de servidores MCP e exige aprovação humana antes de gerar ou enviar respostas.
Onde: `src/mcp_agent/mcp/sampling_handler.py:94` (`SamplingHandler`), `src/mcp_agent/mcp/mcp_agent_client_session.py:363` (`_handle_sampling_callback`), `src/mcp_agent/mcp/mcp_agent_client_session.py:366` (`_handle_elicitation_callback`).
Como funciona: Se houver sessão upstream, repassa o pedido. Caso contrário, formata o pedido para revisão humana (`src/mcp_agent/mcp/sampling_handler.py:33`), aguarda callback de input humano e, se aprovado, gera a resposta via LLM configurado (`src/mcp_agent/mcp/sampling_handler.py:203-265`).

## 5. Modelo de extensão / integrações / APIs expostas

O código faz: expõe o próprio `MCPApp` como um servidor MCP utilizando `FastMCP` (`src/mcp_agent/app.py:25`, `src/mcp_agent/server/app_server.py:23`). Workflows registrados podem ser convertidos em ferramentas MCP dinamicamente (`src/mcp_agent/server/app_server.py:269-277`).
Integrações de transporte suportadas para clientes MCP: stdio, SSE, Streamable HTTP e WebSocket (`src/mcp_agent/config.py:227`, instanciados em `src/mcp_agent/mcp/mcp_server_registry.py:156-355`).
Suporte a OAuth para proteger o servidor MCP exposto (`src/mcp_agent/config.py:30-85` `MCPAuthorizationServerSettings`) e para autenticar contra servidores downstream (`src/mcp_agent/config.py:88-140` `MCPOAuthClientSettings`). Tokens podem ser armazenados em memória ou Redis (`src/mcp_agent/config.py:186`, `src/mcp_agent/app.py:328-345`).
Propagação de contexto OpenTelemetry nativa nas requisições MCP (`src/mcp_agent/mcp/mcp_agent_client_session.py:191-208`).

## 6. Estado, persistência, memória

O estado em memória é predominante. O `Context` guarda registros e sessões ativas durante a execução (`src/mcp_agent/core/context.py:66-114`).
O `WorkflowState` (`src/mcp_agent/executor/workflow.py:40`) armazena metadados e erros. Quando o executor é Temporal, o estado da classe `Workflow` é serializado e persistido pelo mecanismo de replay do Temporal automaticamente (`src/mcp_agent/executor/workflow.py:115-117`).
O `InMemoryWorkflowRegistry` (`src/mcp_agent/executor/workflow_registry.py:181`) mantém dicionários locais mapeando `run_id` para instâncias de Workflow. Não há banco de dados relacional embutido no framework base; persistência real depende inteiramente do backend Temporal ou de stores externas como Redis para tokens OAuth.

## 7. Segurança

Autenticação OAuth 2.0 completa com suporte a PKCE obrigatório por padrão (`src/mcp_agent/config.py:131`).
Validação de audiência RFC 9068 quando o servidor de autorização está habilitado (`src/mcp_agent/config.py:63-66`, validado em `src/mcp_agent/config.py:70-85`).
Filtragem de ferramentas por servidor via `allowed_tools` (`src/mcp_agent/config.py:274`), limitando a superfície de ataque de servidores MCP comprometidos ou verbosos.
Tokens de gateway usados para comunicação interna entre workers Temporal e o servidor proxy (`src/mcp_agent/mcp/client_proxy.py:53-56`).
Variáveis de ambiente sensíveis (chaves API) carregadas via `pydantic-settings` com aliases seguros (`src/mcp_agent/config.py:363-368`). Não há ofuscação em memória nativa no código lido.

## 8. Build, testes, CI

Build gerenciado por `hatchling` (`pyproject.toml:84-86`).
Testes presentes na árvore (155 arquivos em `tests/` segundo o digest), mas nenhum arquivo de teste específico foi incluído na evidência.
CI configurada via GitHub Actions (7 arquivos em `.github/` no digest) [NÃO-VERIFICADO o conteúdo exato dos yamls de CI].
Dependências de desenvolvimento incluem `pre-commit` (`pyproject.toml:90`).

## 9. Pontos de atenção e riscos

Licença Apache 2.0 (`LICENSE:1-3`). Permite uso comercial e modificação, exigindo apenas preservação de avisos. Não é AGPL, portanto copiar código é legalmente permitido, embora adaptar Python para Rust exija reescrita total.
Risco de acoplamento forte com o SDK Python do MCP e com o SDK Temporal Python. A lógica de proxy de sessão (`src/mcp_agent/executor/temporal/session_proxy.py:30`) depende de monkey-patching e interceptores específicos do ecossistema Temporal Python (`src/mcp_agent/executor/temporal/interceptor.py:58`).
Risco de vazamento de estado em contextos globais. O framework usa extensivamente `ContextVar` e singletons implícitos (`src/mcp_agent/core/request_context.py:14`, `src/mcp_agent/executor/workflow_task.py:16`), o que pode causar contaminação cruzada em cenários multi-tenant se não isolado corretamente.
Risco de segurança no gateway interno: a URL do gateway cai para `http://127.0.0.1:8000` [NÃO-VERIFICADO] por padrão (`src/mcp_agent/mcp/client_proxy.py:37`), e o token de autenticação é opcional dependendo da configuração de ambiente.

## 10. Escopo da leitura

Lido: `LICENSE`, `README.md`, `pyproject.toml`, `src/mcp_agent/app.py`, `src/mcp_agent/agents/agent.py`, `src/mcp_agent/config.py`, `src/mcp_agent/core/context.py`, `src/mcp_agent/core/request_context.py`, `src/mcp_agent/core/context_dependent.py`, `src/mcp_agent/executor/executor.py`, `src/mcp_agent/executor/workflow.py`, `src/mcp_agent/executor/workflow_task.py`, `src/mcp_agent/executor/workflow_signal.py`, `src/mcp_agent/executor/workflow_registry.py`, `src/mcp_agent/executor/decorator_registry.py`, `src/mcp_agent/executor/task_registry.py`, `src/mcp_agent/executor/signal_registry.py`, `src/mcp_agent/executor/errors.py`, `src/mcp_agent/executor/temporal/temporal_context.py`, `src/mcp_agent/executor/temporal/interceptor.py`, `src/mcp_agent/executor/temporal/workflow_registry.py`, `src/mcp_agent/executor/temporal/workflow_signal.py`, `src/mcp_agent/executor/temporal/system_activities.py`, `src/mcp_agent/executor/temporal/session_proxy.py`, `src/mcp_agent/executor/temporal/interactive_workflow.py`, `src/mcp_agent/mcp/mcp_connection_manager.py`, `src/mcp_agent/mcp/mcp_agent_client_session.py`, `src/mcp_agent/mcp/client_proxy.py`, `src/mcp_agent/mcp/mcp_aggregator.py`, `src/mcp_agent/mcp/mcp_server_registry.py`, `src/mcp_agent/mcp/gen_client.py`, `src/mcp_agent/mcp/sampling_handler.py`, `src/mcp_agent/server/app_server.py`.
Ficou de fora: Implementações específicas de workflows LLM (AugmentedLLM, provedores individuais), módulos de logging detalhados, rastreamento/telemetria profunda, todos os 483 exemplos, todos os 155 testes e scripts de build.

## 11. Para o zylos-next (F34): o que construir, como (em Rust) e por quê; o que o zylos já tem na área; veredito final

O que o mcp-agent faz bem é a abstração de um barramento de sinais interoperável entre motores (asyncio vs Temporal) e a camada de proxy de sessão que permite a workers remotos enviarem mensagens MCP de volta ao cliente original. Ele também implementa um fluxo estrito de aprovação humana dupla (request e response) para operações de Sampling MCP.

O zylos já cobre massivamente essa arquitetura:
- Execução durável e coordenação: `crates/zylos-task-durability` (leases SQL, heartbeat), `crates/zylos-bot-system` (DAGExecutor, lifecycle), `crates/zylos-swarm-orchestrator` (decomposição de tarefas e DAG topológico), `crates/zylos-resolver` (DAG com checkpoint/resume).
- Barramento de sinais e mensagens: `crates/zylos-a2m` (message bus persistente em SQLite para agentes offline/online).
- Aprovação humana (HITL): `crates/zylos-approval` (portões HITL para ações externas).
- Proxy/Gateway MCP: `crates/zylos-gateway` e `crates/zylos-mobile` (bridge AG-UI/MCP).
- Amostragem e ferramentas: `crates/zylos-ferramentas` (contrato de ferramenta, validação JSON Schema, limites).
- Segurança e auditoria: `crates/zylos-agent-shield`, `crates/zylos-audit-log`, `crates/zylos-vault`.

O que construir: A única lacuna conceitual específica é o **Fluxo de Amostragem Dupla com Bloqueio Determinístico** (pedir aprovação para o prompt, gerar, pedir aprovação para a resposta antes de devolver ao servidor MCP). No zylos, isso pode ser implementado como uma skill ou política dentro de `crates/zylos-approval` combinada com `crates/zylos-ferramentas`, onde chamadas de ferramentas classificadas como "sampling" disparam dois portões HITL sequenciais via `crates/zylos-a2m` antes de liberar o payload. Não requer nova crate, apenas configuração de fluxo.

Por quê: O padrão de "aprovar o pedido e aprovar a resposta" do mcp-agent (`src/mcp_agent/mcp/sampling_handler.py:121-143`) é excelente para evitar que o LLM gere conteúdo não autorizado em resposta a solicitações de servidores MCP de terceiros.

Veredito final: JÁ COBERTO. O zylos possui toda a infraestrutura de execução durável, barramento de sinais, proxy de sessão e portões HITL necessários para replicar o comportamento do mcp-agent. A mecânica específica de amostragem é apenas uma política de aprovação que roda sobre os crates existentes (`zylos-approval` + `zylos-a2m` + `zylos-ferramentas`), não justificando adoção de código ou novas estruturas arquiteturais.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 74 |
| Corretas de primeira | 69 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 4 |
| Rebaixadas para [NÃO-VERIFICADO] | 1 |
| Problemas restantes após o conserto | 1 |
