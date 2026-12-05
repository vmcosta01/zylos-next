# Relatório de engenharia reversa por leitura: rinadelph/Agent-MCP
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
|---|---|
| Repo | `rinadelph/Agent-MCP` |
| Commit | `13d98b2c9e770a97a77521e605e7e41db024852d` (2025-10-09T13:24:29-04:00) |
| Licença | AGPL-3.0 (`LICENSE:1`). **Atenção**: `pyproject.toml:14` declara `license = {text = "MIT"}`. O arquivo `LICENSE` e os cabeçalhos dos fontes Python (`agent_mcp/cli.py:7-18`) dizem AGPL-3.0. A licença real é AGPL-3.0, o metadado do pyproject está errado. |
| Linguagens | TypeScript (74), Python (69), TSX (61), Markdown (28), PNG (18), JS (13), JSON (11), SVG (5), PDF (4), Shell (2), TOML (2), TXT (2), MJS (2), gitignore (3), example (1) |
| Arquivos versionados | 299 |
| Pastas de topo | `agent_mcp` (161), `agent-mcp-node` (84), `assets` (17), `docs` (16), raiz (15), `testing-suite` (6) |

**Não é trivial**: 299 arquivos com duas implementações completas de servidor MCP (Python e Node.js), banco de dados SQLite com vetores, sistema RAG, comunicação entre agentes e orquestração via tmux.

## 2. Propósito e público

O README diz que é um "Multi-Agent Collaboration Protocol for coordinated AI software development" (`README.md:9`), voltado para desenvolvedores experientes em IA (`README.md:5`). O código faz um servidor MCP (Model Context Protocol) que expõe ferramentas para criar agentes especializados, gerenciar tarefas hierárquicas, compartilhar contexto via banco SQLite e buscar conhecimento indexado com vetores. Agentes rodam como sessões tmux independentes onde instâncias do Claude Code são injetadas via prompt.

## 3. Arquitetura e stack

Duas implementações paralelas que compartilham o mesmo schema de banco e a mesma lógica de ferramentas:

**Backend Python** (`agent_mcp/`): Starlette + Uvicorn (`pyproject.toml:24-25`), SDK MCP oficial (`mcp>=1.8.1`, `pyproject.toml:30`), SQLite com extensão `sqlite-vec` (`pyproject.toml:28`), OpenAI para embeddings e chat (`pyproject.toml:28`), anyio para concorrência (`pyproject.toml:28`), click para CLI (`pyproject.toml:28`).

**Backend Node.js** (`agent-mcp-node/`): TypeScript, `better-sqlite3` com `sqlite-vec` (`agent-mcp-node/src/db/connection.ts:4-5`), Zod para validação de schemas de ferramentas (`agent-mcp-node/src/tools/registry.ts:4`), SDK MCP do ModelContextProtocol (`agent-mcp-node/src/tools/registry.ts:5`).

**Banco de dados**: SQLite em modo WAL (`agent_mcp/db/connection.py:123`), arquivo em `.agent/mcp_state.db` (`agent-mcp-node/src/core/config.ts:18`). Schema idêntico nas duas implementações com tabelas: `agents`, `tasks`, `agent_actions`, `project_context`, `file_metadata`, `rag_chunks`, `rag_meta`, `agent_messages`, `claude_code_sessions` (`agent_mcp/db/schema.py:162-354`). Tabela virtual `rag_embeddings` usando `vec0` do sqlite-vec (`agent_mcp/db/schema.py:377-382`).

**Execução de agentes**: Não há runtime próprio de LLM. Agentes são sessões tmux onde o servidor envia prompts formatados e comandos como `claude --dangerously-skip-permissions` (`agent_mcp/tools/task_tools.py:319`).

## 4. Funcionalidades principais

### 4.1 Servidor MCP com transporte SSE
Onde: `agent_mcp/app/main_app.py:26-88`.
Como funciona: Instancia `MCPLowLevelServer("mcp-server")` na linha 26. Registra handlers `list_tools` (linha 30) e `call_tool` (linha 35). Transporte SSE configurado em `SseServerTransport("/messages/")` na linha 44. Rotas `/sse` (GET) e `/messages` (POST) adicionadas ao Starlette nas linhas 149-151. O despacho de ferramentas vai para `dispatch_tool_call` em `agent_mcp/tools/registry.py:111`.

### 4.2 Registro e despacho de ferramentas
Onde: `agent_mcp/tools/registry.py:48-222` e `agent-mcp-node/src/tools/registry.ts:45-258`.
Como funciona: Ferramentas se registram via `register_tool(nome, descricao, schema, implementação)` (`agent_mcp/tools/registry.py:48`). O despacho sanitiza argumentos JSON (`agent_mcp/tools/registry.py:151-164`), busca a implementação no dicionário `tool_implementations` (`agent_mcp/tools/registry.py:175`) e chama passando o dicionário de argumentos diretamente (`agent_mcp/tools/registry.py:213`). Na versão Node, usa Zod para parse e validação (`agent-mcp-node/src/tools/registry.ts:111`).

### 4.3 Comunicação entre agentes
Onde: `agent_mcp/tools/agent_communication_tools.py:63-238` e `agent-mcp-node/src/tools/agentCommunication.ts:46-178`.
Como funciona: `send_agent_message_tool_impl` autentica o remetente (`agent_mcp/tools/agent_communication_tools.py:63`), verifica permissão com `_can_agents_communicate` (linha 27), insere na tabela `agent_messages` (linha 120-125). Se `deliver_method` for "tmux", envia o texto direto para a sessão tmux do destinatário via `send_prompt_async` (linha 175). Comandos de parada enviam 4 teclas Escape com intervalo de 1 segundo via subprocess (`agent_mcp/tools/agent_communication_tools.py:145-153`). Broadcast admin itera sobre `g.active_agents` (linha 382).

### 4.4 Sistema RAG com indexação periódica
Onde: `agent_mcp/features/rag/indexing.py:142-450` e `agent_mcp/features/rag/query.py:23-337`.
Como funciona: Background task roda a cada N segundos (padrão 300, `agent_mcp/app/server_lifecycle.py:306`). Escaneia arquivos markdown e código (`agent_mcp/features/rag/indexing.py:252-342`), calcula SHA-256 (`agent_mcp/features/rag/indexing.py:306-308`), compara com hashes armazenados em `rag_meta` (`agent_mcp/features/rag/indexing.py:420-432`). Fontes alteradas são chunked (`agent_mcp/features/rag/chunking.py:10-48` para simples, `agent_mcp/features/rag/chunking.py:51-186` para markdown-aware). Embeddings gerados via OpenAI API em lotes de 50 com até 25 requisições concorrentes (`agent_mcp/features/rag/indexing.py:76-79`, `agent_mcp/features/rag/indexing.py:119-123`). Inseridos na tabela virtual `rag_embeddings` (`agent_mcp/db/schema.py:377-382`). Query combina contexto ao vivo da tabela `project_context`, tarefas por LIKE e busca vetorial com k=13 (`agent_mcp/features/rag/query.py:165-173`), monta prompt e chama chat completion (`agent_mcp/features/rag/query.py:312-320`).

### 4.5 Lançamento automático de agente de teste
Onde: `agent_mcp/tools/task_tools.py:109-362`.
Como funciona: Quando uma tarefa é concluída, `_launch_testing_agent_for_completed_task` pausa o agente original enviando 4 Escapes (`agent_mcp/tools/task_tools.py:68-106`), gera ID `test-{sufixo}`, cria token, insere na tabela `agents` (linha 175-191), cria sessão tmux (linha 229-234), registra o MCP server dentro da sessão com `claude mcp add -t sse AgentMCP` (linha 292), inicia o Claude com `claude --dangerously-skip-permissions` (linha 319) e envia o prompt enriquecido (linha 335).

### 4.6 Gerenciamento de contexto de projeto
Onde: `agent_mcp/tools/project_context_tools.py:154-420`.
Como funciona: CRUD na tabela `project_context`. View suporta filtros por chave, busca LIKE, análise de saúde (verifica JSON inválido, entradas obsoletas >30 dias, tamanho >10KB, `agent_mcp/tools/project_context_tools.py:18-95`), ordenação e paginação.

### 4.7 Fila de escrita serializada para SQLite
Onde: `agent_mcp/db/write_queue.py:8-175`.
Como funciona: `DatabaseWriteQueue` usa `asyncio.Queue` (linha 17) com um worker único (`_worker`, linha 84) que processa operações sequencialmente. Previne lock contention do SQLite quando múltiplos agentes escrevem simultaneamente. Iniciada no startup (`agent_mcp/app/server_lifecycle.py:281-283`).

### 4.8 Persistência de sessão MCP
Onde: `agent-mcp-node/src/utils/sessionPersistence.ts:37-391` e `agent-mcp-node/src/db/schema.ts:360-409`.
Como funciona: Tabelas `mcp_session_persistence` e `agent_session_state` guardam estado de transporte, contexto do agente e histórico de conversa. Heartbeat a cada 30 segundos (`agent-mcp-node/src/utils/sessionPersistence.ts:12`). Janela de recuperação de 10 minutos após desconexão (`agent-mcp-node/src/utils/sessionPersistence.ts:9`). Limpeza periódica a cada 5 minutos (`agent-mcp-node/src/utils/sessionPersistence.ts:391`). Só presente na implementação Node.

### 4.9 Isolamento via Git Worktree
Onde: `agent_mcp/features/worktree_integration.py:39-313`.
Como funciona: `WorktreeManager` cria worktrees isolados por agente (`create_agent_worktree`, linha 75), detecta comandos de setup do projeto automaticamente (linha 118), rastreia branch e caminho. Cleanup configurável: manual, on_terminate ou smart (linha 36).

### 4.10 Validação de posicionamento de tarefas via RAG
Onde: `agent_mcp/features/task_placement/suggestions.py:1-174`.
Como funciona: Analisa resposta do RAG para sugerir pai e dependências de tarefas. Detecta violações de hierarquia (apenas uma root permitida, linha 44-47), duplicatas com similaridade >90% (linha 165), e decide se deve escalar para admin (linha 138-173).

## 5. Modelo de extensão / integrações / APIs expostas

**MCP Tools expostas** (registradas via `register_tool`): `send_agent_message`, `get_agent_messages`, `broadcast_admin_message` (`agent_mcp/tools/agent_communication_tools.py:415-450`), `ask_project_rag` (`agent_mcp/tools/rag_tools.py:49-63`), `view_project_context`, `update_project_context` (`project_context_tools.py`). O README lista também `create_agent`, `assign_task`, `query_project_context`, `manage_agent_communication` (`README.md:147-160`), mas as implementações exatas destas últimas não estão nos trechos fornecidos [NÃO-VERIFICADO].

**Endpoints HTTP/SSE**: `/sse` (GET, conexão SSE), `/messages/` (POST, chamadas de ferramenta) (`agent_mcp/app/main_app.py:149-151`). CORS configurado para aceitar origens localhost:3847, :3000, :3001 e `*` (`agent_mcp/app/main_app.py:116-122`).

**Provedores de embedding** (Node.js): OpenAI, Ollama, Gemini, HuggingFace, servidor local compatível com OpenAI (`agent-mcp-node/src/core/config.ts:30`). Cadeia de fallback configurável via `EMBEDDING_PROVIDERS` (linha 30-31).

**Integração tmux**: Agentes são controlados via comandos `tmux send-keys` e `tmux new-session` (`agent_mcp/tools/task_tools.py:229`, `agent_mcp/tools/agent_communication_tools.py:146`).

## 6. Estado, persistência, memória

**Persistência principal**: SQLite WAL em `.agent/mcp_state.db` (`agent_mcp/db/connection.py:119-123`).

**Estado em memória**: Dicionários globais `g.active_agents`, `g.tasks`, `g.agent_working_dirs`, `g.agent_tmux_sessions`, `g.file_map`, `g.audit_log` (`agent_mcp/app/server_lifecycle.py:212-248`). Carregados do banco no startup (`agent_mcp/app/server_lifecycle.py:193-267`).

**Memória compartilhada (knowledge graph)**: Implementada como tabela relacional `project_context` (chave-valor JSON) combinada com busca vetorial em `rag_embeddings` + `rag_chunks`. Não é um grafo de conhecimento no sentido de nós e arestas com semântica RDF/property graph; é um store de contexto com busca híbrida (LIKE + vetorial).

**RAG**: Chunks em `rag_chunks`, embeddings em `rag_embeddings` (virtual table vec0), metadados de indexação em `rag_meta` (`agent_mcp/db/schema.py:253-297`).

**Mensagens inter-agentes**: Tabela `agent_messages` com flags `delivered` e `read` (`agent_mcp/db/schema.py:300-325`).

**Sessões MCP** (só Node): Tabelas `mcp_session_persistence` e `agent_session_state` (`agent-mcp-node/src/db/schema.ts:360-409`).

## 7. Segurança

**Autenticação por token opaco**: Cada agente tem um token (`agents.token`, `agent_mcp/db/schema.py:165`). Verificado via `verify_token` e `get_agent_id` antes de cada operação (`agent_mcp/tools/project_context_tools.py:174`). Admin token persistido na tabela `project_context` sob chave `config_admin_token` (`agent_mcp/app/server_lifecycle.py:97-164`).

**Vazamento de credenciais no log**: `agent_mcp/cli.py:47` imprime os primeiros 10 caracteres da `OPENAI_API_KEY` no stdout durante o carregamento do .env. `agent_mcp/app/server_lifecycle.py:167` imprime o admin token completo no log: `logger.info(f"MCP Admin Token ...: {g.admin_token}")`.

**CORS aberto**: `allow_origins=['*']` como fallback (`agent_mcp/app/main_app.py:121`) com `allow_credentials=True` (`agent_mcp/app/main_app.py:123`). Qualquer origem pode fazer requests autenticados.

**Execução de shell direta**: `subprocess.run(['tmux', 'send-keys', ...])` (`agent_mcp/tools/agent_communication_tools.py:146`) e `claude --dangerously-skip-permissions` (`agent_mcp/tools/task_tools.py:319`). Sem sandboxing do processo filho.

**SQL injection mitigado parcialmente**: Uso consistente de parâmetros `?` nas queries. Mas `max_results` é interpolado diretamente via f-string (`agent_mcp/tools/project_context_tools.py:233`: `base_query += f" LIMIT {max_results}"`), embora venha de argumento tipado.

**Conflito de licença**: `pyproject.toml:14` diz MIT, `LICENSE:1` e cabeçalhos dizem AGPL-3.0. O arquivo LICENSE prevalece legalmente, mas a contradição gera incerteza.

## 8. Build, testes, CI

**Build Python**: setuptools via `pyproject.toml` (`pyproject.toml:1-3`). Scripts rye definidos para run, test, lint, format, index (`pyproject.toml:58-66`).

**Build Node**: npm com `npm run build` e `npm start` (`README.md:103-104`). Instalação global suportada (`README.md:107`).

**Testes**: pytest listado como dependência dev (`pyproject.toml:35-36`). Pasta `testing-suite/` existe com 6 arquivos [NÃO-VERIFICADO conteúdo]. Agente de teste automático é funcionalidade do produto, não teste unitário do framework (`agent_mcp/tools/task_tools.py:109`).

**CI**: Nenhum arquivo `.github/workflows`, `.gitlab-ci.yml` ou similar encontrado na evidência [NÃO-VERIFICADO].

**Linting/Format**: ruff e black configurados (`pyproject.toml:55-70`).

## 9. Pontos de atenção e riscos

**Licença AGPL-3.0 confirmada** (`LICENSE:1-2`): O código é copyleft forte para uso em rede. O zylos não pode copiar nenhuma implementação deste repositório. Apenas ideias abstratas podem ser extraídas. O `pyproject.toml:14` dizendo MIT é um erro do autor; o arquivo `LICENSE` e os cabeçalhos (`agent_mcp/cli.py:7-18`) vinculam à AGPL-3.0.

**Token no log** (`agent_mcp/app/server_lifecycle.py:167`): Prática insegura que expõe credenciais administrativas.

**CORS wildcard com credentials** (`agent_mcp/app/main_app.py:121-123`): Vulnerabilidade de CSRF cross-origin.

**Sem sandbox real**: Agentes rodam como processos tmux com `--dangerously-skip-permissions` (`agent_mcp/tools/task_tools.py:319`), acesso total ao filesystem do host.

**Knowledge graph é relacional, não grafo**: Apesar do nome, o "shared knowledge graph" do README é uma tabela chave-valor + busca vetorial. Não há modelagem de entidades, relações ou traversal de grafo.

**Implementação duplicada**: Python e Node.js mantêm schemas e lógicas separadas que precisam ser sincronizadas manualmente. Risco alto de divergência.

**Escrita direta em f-string SQL** (`agent_mcp/tools/project_context_tools.py:233`): Vetor de injeção menor, mas presente.

## 10. Escopo da leitura

**Lido integralmente**: `LICENSE`, `README.md`, `package.json`, `pyproject.toml`, `agent_mcp/cli.py`, `agent_mcp/app/main_app.py`, `agent_mcp/app/server_lifecycle.py`, `agent_mcp/db/schema.py`, `agent_mcp/db/connection.py`, `agent_mcp/db/write_queue.py`, `agent_mcp/db/actions/context_db.py`, `agent_mcp/db/actions/agent_actions_db.py`, `agent_mcp/db/actions/task_db.py`, `agent_mcp/db/actions/rag_db.py` (vazio), `agent_mcp/tools/registry.py`, `agent_mcp/tools/project_context_tools.py`, `agent_mcp/tools/agent_communication_tools.py`, `agent_mcp/tools/task_tools.py`, `agent_mcp/tools/rag_tools.py`, `agent_mcp/features/rag/indexing.py`, `agent_mcp/features/rag/query.py`, `agent_mcp/features/rag/chunking.py`, `agent_mcp/features/task_placement/suggestions.py`, `agent_mcp/features/worktree_integration.py`, `agent-mcp-node/src/core/config.ts`, `agent-mcp-node/src/db/schema.ts`, `agent-mcp-node/src/db/connection.ts`, `agent-mcp-node/src/tools/registry.ts`, `agent-mcp-node/src/tools/project_context.ts`, `agent-mcp-node/src/tools/agentCommunication.ts`, `agent-mcp-node/src/features/rag/vectorSearch.ts`, `agent-mcp-node/src/features/rag/indexing.ts`, `agent-mcp-node/src/resources/agents.ts`, `agent-mcp-node/src/utils/sessionPersistence.ts`.

**Fora do escopo (não lido)**: Dashboard React/TSX (61 arquivos tsx), assets (imagens/PDFs), docs, testing-suite, módulos internos não incluídos na evidência (auth.py, globals.py, config.py, routes.py, openai_service.py, signal_utils.py, tmux_utils.py, audit_utils.py, json_utils.py, code_chunking.py, validator.py, worktree_utils.py, prompt_templates.py, sessionDetection.ts, etc.).

## 11. Para o zylos-next (F34)

**O que a rodada esperava**: AGPL-3.0 confirmado. Grafo de conhecimento compartilhado entre agentes e agentes de vida curta. Ideia já coberta.

**Veredito da leitura contra expectativa**:
- "Grafo de conhecimento compartilhado": O código **desmente** a nomenclatura. Não há grafo. Há uma tabela `project_context` (chave-valor JSON) e busca vetorial RAG sobre chunks de documentos. É memória compartilhada relacional/vetorial, não um grafo.
- "Agentes de vida curta": O código **confirma**. Agentes de teste são criados sob demanda quando uma tarefa completa (`agent_mcp/tools/task_tools.py:109-362`), recebem um prompt, executam e a sessão tmux pode ser morta (`agent_mcp/tools/task_tools.py:147`). São efêmeros por design.

**O que construir no zylos (em Rust)**: Nada novo a construir a partir deste repo. O conceito de "agente efêmero de validação lançado ao completar tarefa" já é coberto pelo fluxo do `zylos-agente` (laço pensar→ferramenta→observar com limites e aprovação) combinado com `zylos-bot-system` (LifecycleManager spawn/kill via Tokio JoinSet + CancellationToken) e `zylos-approval` (gates HITL). A memória compartilhada já é coberta por `zylos-memory-system` (ContextGraph petgraph + SQLite WAL com 4 escopos: Global, Team, Agent, Task), que é **realmente** um grafo, ao contrário do Agent-MCP.

**Itens do zylos que já cobrem os achados**:
- `crates/zylos-memory-system`: ContextGraph com petgraph DiGraph + rusqlite WAL, isolamento por escopo (Global/Team/Agent/Task), VectorStore trait, TypedSemanticMemory. Cobre e supera o "knowledge graph" relacional do Agent-MCP.
- `crates/zylos-bot-system`: LifecycleManager com spawn/kill/suspend via Tokio JoinSet + CancellationToken. Cobre os agentes efêmeros de vida curta.
- `crates/zylos-a2m`: Message bus inter-agentes com persistência SQLite, entrega em reconexão, file transfers. Cobre o `agent_messages` + entrega tmux do Agent-MCP.
- `crates/zylos-rag`: Busca por significado com `sqlite-vec` (`crates/zylos-rag/src/indice.rs:191-203`), chunking com sobreposição. Cobre o pipeline RAG.
- `crates/zylos-task-durability`: Leases SQL com heartbeat, LostLeaseError, circuit breaker. Cobre a persistência de sessão MCP do Node.
- `crates/zylos-swarm-orchestrator`: Decomposição de tarefas em DAG com scheduling topológico. Cobre a hierarquia de tasks com parent/depends_on.

**Ideias abstratas aproveitáveis (sem copiar código, AGPL-3.0)**:
1. O padrão de "lançar agente de teste adversarial automaticamente ao concluir tarefa" (pausar executor, spawn validador efêmero com contexto da tarefa) poderia inspirar um fluxo no `zylos-fluxos` ou `zylos-swarm-orchestrator`, mas o zylos já tem `zylos-independent-verifier` (T8.1.4: verificador adversarial que recebe apenas outputs) e `zylos-panel` (detector de falso-sucesso com votação por refutação).
2. A fila de escrita serializada para SQLite (`write_queue.py`) é um padrão que o zylos resolve nativamente via WAL mode + sqlx no `zylos-channels` e `zylos-memory-system`.

**Veredito final**: **JÁ COBERTO**, O zylos já possui infraestrutura superior em todas as dimensões relevantes (grafo real vs relacional, lifecycle manager nativo vs tmux hacks, message bus persistente vs INSERT em tabela, verificador adversarial dedicado vs agente tmux improvisado); a única ideia marginal (spawn automático de validador pós-tarefa) já é atendida por `zylos-independent-verifier` + `zylos-bot-system` (item 34.3 coordenação multiagente).

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 101 |
| Corretas de primeira | 100 |
| Caminho completado (sufixo único no clone) | 54 |
| Realocadas para a linha real do símbolo | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 1 |
