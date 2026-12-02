# Relatório de engenharia reversa por leitura: openverse-ai/MEMO
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
|---|---|
| Repo | openverse-ai/MEMO |
| Commit | `0685102c82b2de9cc4e8da867e47b1094ce8c089` |
| Data | 2026-05-10T00:24:27-07:00 |
| Licença | `pyproject.toml:11` aponta para `license = { file = "LICENSE" }`, mas o arquivo `LICENSE` **não consta** na árvore de arquivos versionados (`git ls-files`). Sem arquivo de licença = todos os direitos reservados: só ideias. |
| Linguagens | Python (31), Shell (6), JSON (3), Markdown (1), TOML (1), txt (1) |
| Arquivos versionados | 47 |
| Pastas de topo | `mpr/` (32), `scripts/` (8), raiz (6), `assets/` (1) |

Este repositório **não é trivial em mecanismo**, mas é estritamente acadêmico: um framework de pesquisa para evolução de prompts via self-play em jogos de texto baseados em LLMs, com memória de trajetórias e replay buffer. A rodada esperava "memória para jogos" e classificou como fora do escopo. O código confirma que é uma ferramenta de otimização de prompt para agentes de jogos (TextArena), não um sistema de memória genérico ou um motor de jogo.

## 2. Propósito e público

O README diz que o MEMO é um framework de self-play que trata o contexto de inferência como um objeto otimizável acoplando retenção e exploração (`README.md:33`). O código faz exatamente isso: a classe `SelfPlayPromptEvolution` (`mpr/self_play_prompt_evolution_memory.py:42`) orquestra gerações de torneios onde prompts competem entre si, extraem insights de trajetórias de jogo e evoluem via estratégias configuráveis.

Público: pesquisadores de IA e engenheiros de ML trabalhando com otimização de prompt e agentes LLM multi-turno em ambientes de jogos de texto. Não é uma biblioteca de uso geral nem um serviço.

## 3. Arquitetura e stack

Stack: Python >= 3.10 (`pyproject.toml:10`), TextArena (submódulo git, instalado via `file:./TextArena` em `pyproject.toml:13`), wandb, torch, vllm, ray, trueskill, pandas.

Arquitetura modular dentro de `mpr/`:

- **Orquestrador**: `SelfPlayPromptEvolution` (`mpr/self_play_prompt_evolution_memory.py:42`) controla o laço de gerações.
- **Evolução de Prompts**: `PromptEvolutionEngine` (`mpr/prompts/prompt_evolution_engine.py:61`) gerencia população, seleção de elites, crossover e geração guiada por memória.
- **Memória de Trajetórias**: `TrajectoryMemorySystem` e `TrajectoryAnalyzer` (`mpr/memory/trajectory_memory_system.py:236`) comprimem jogos, classificam estados e extraem insights estratégicos via LLM.
- **Replay Buffer**: `ReplayBuffer` (`mpr/replaybuffer/replaybuffer.py:10`) armazena estados de jogo com prioridade inversa de frequência para diversificar torneios.
- **Torneio**: `Tournament` (`mpr/tournament/tournament.py:32`) executa partidas usando `AgentPool` (`mpr/tournament/agent_pool.py:123`) e escalonadores round-robin/vs-baseline (`mpr/cores/tournament_scheduler.py:9`).
- **Templates e Parsing**: `apply_template` e `extract_action_and_format_feedback` (`mpr/cores/templates.py:49`, `mpr/cores/templates.py:68`) formatam observações e extraem ações via regex para cada jogo suportado.
- **Avaliação**: Módulos em `mpr/evaluation/` rodam torneios offline com threading (`mpr/cores/evaluation_threaded.py:214`) ou async (`mpr/cores/evaluation.py:182`).

Não há servidor web, API REST ou banco de dados relacional. Tudo é arquivo JSON e estado em memória.

## 4. Funcionalidades principais

### 4.1 Evolução de Prompts por Self-Play
**Onde**: `mpr/self_play_prompt_evolution_memory.py:281` (`run_evolution`)
**Como funciona**: Cria uma população inicial de variações de estilo de um prompt base (`mpr/prompts/prompt_evolution_engine.py:149`), roda torneios onde agentes com esses prompts jogam entre si, classifica por TrueSkill ou winrate, e gera a próxima geração aplicando proporções de keep, random, memory-guided, trajectory e crossover (`mpr/prompts/prompt_evolution_engine.py:305`). A validação garante que as proporções somem 1.0 (`mpr/self_play_prompt_evolution_memory.py:154`).

### 4.2 Sistema de Memória de Trajetórias (CRUD de Insights)
**Onde**: `mpr/memory/trajectory_memory_system.py:236` (`TrajectoryAnalyzer`), `mpr/memory/xml_crud_operations.py:10` (`XMLCRUDParser`)
**Como funciona**: Comprime trajetórias de jogos em objetos `CompressedGame` (`mpr/memory/trajectory_memory_system.py:44`). Envia lotes de jogos para um LLM analisador extrair princípios estratégicos abstratos (`mpr/memory/trajectory_memory_system.py:363`). Os insights são mantidos numa lista de strings atualizada via operações CRUD parseadas por regex de tags XML simples: `<add>`, `<edit number="N">`, `<remove number="N">` (`mpr/memory/xml_crud_operations.py:32-34`). Duplicatas são bloqueadas por sobreposição de palavras > 60% (`mpr/memory/xml_crud_operations.py:118`). Limite máximo de 15 insights (`mpr/memory/xml_crud_operations.py:62`).

### 4.3 Replay Buffer Prioritizado
**Onde**: `mpr/replaybuffer/replaybuffer.py:10`
**Como funciona**: Armazena estados de jogo num `deque` com capacidade máxima (`mpr/replaybuffer/replaybuffer.py:12`). Calcula hash SHA-256 das ações jogadas (`mpr/replaybuffer/replaybuffer.py:12`). A prioridade é o inverso da contagem de ocorrências do hash (`mpr/replaybuffer/replaybuffer.py:108`), garantindo que estados raros sejam amostrados com mais frequência (`mpr/replaybuffer/replaybuffer.py:142`). Durante o torneio, com probabilidade `beta`, um jogo começa a partir de um estado reamostrado do buffer (`mpr/evaluation/simple_memory_eval.py:161`).

### 4.4 Classificação de Estado de Jogo via LLM
**Onde**: `mpr/memory/trajectory_memory_system.py:141` (`StateClassifier`), `mpr/memory/trajectory_memory_system.py:69` (`StateRegistry`)
**Como funciona**: Usa um LLM (padrão `google/gemini-2.0-flash-001`) para classificar observações de jogo em categorias de estado. Mantém um registro persistente em `state_registry.json` (`mpr/state_registry.json:1`). Busca similaridade por sobreposição de palavras-chave e descrição (`mpr/memory/trajectory_memory_system.py:73`). Se a confiança for > 0.6 e não houver match, cria novo estado (`mpr/memory/trajectory_memory_system.py:204`).

### 4.5 Parsing de Ações Específico por Jogo
**Onde**: `mpr/cores/templates.py:68` (`extract_action_and_format_feedback`)
**Como funciona**: Despacha para funções `_parse_*` baseadas no `env_id` (TicTacToe, Kuhn Poker, Connect Four, Simple Negotiation, etc.). Tenta extrair ações de `\boxed{}` primeiro, depois `[col X]` ou `[Check]`, com modos strict/loose (`mpr/cores/templates.py:120-190`). Retorna feedback de formato usado para rastrear erros (`mpr/cores/game_runner.py:220`).

### 4.6 Avaliação vs Baseline e Generalização
**Onde**: `mpr/tournament/tournament.py:148` (`run_evaluation`)
**Como funciona**: O melhor candidato de cada geração joga contra uma lista de modelos de avaliação externos. Rastreia a evolução da taxa de vitória ao longo das gerações (`mpr/self_play_prompt_evolution_memory.py:134`). Suporta modo de generalização onde o prompt evoluído é testado em modelos diferentes do original (`mpr/tournament/tournament.py:409`).

## 5. Modelo de extensão / integrações / APIs expostas

Não expõe API de rede. É uma biblioteca/framework CLI.
- **Integração TextArena**: Depende do submódulo `TextArena` para ambientes de jogo (`pyproject.toml:13`). Novos jogos exigem implementação de parser em `mpr/cores/templates.py:68`.
- **Integração OpenRouter**: Agentes chamam LLMs via `ta.agents.OpenRouterAgent` ou `OpenAIOpenrouterAgent` (`mpr/tournament/agent_pool.py:70`).
- **W&B**: Telemetria de tokens, diversidade e métricas de torneio enviada para Weights & Biases (`mpr/self_play_prompt_evolution_memory.py:243`).
- **Extensibilidade de Estratégias**: Novas estratégias de evolução podem ser adicionadas em `evolve_generation` (`mpr/prompts/prompt_evolution_engine.py:305`), respeitando a soma de ratios = 1.0.

## 6. Estado, persistência, memória

- **Memória de curto prazo (runtime)**: `AgentPool` mantém dicionários em memória de agentes, performance e ratings TrueSkill (`mpr/tournament/agent_pool.py:127-133`).
- **Memória de longo prazo (insights)**: Lista de strings (máx 15) persistida em diretório de memória via `OutputManager` (`mpr/utils/output_manager.py:15`). Atualizada a cada geração (`mpr/self_play_prompt_evolution_memory.py:353`).
- **Replay Buffer**: Estado em memória (`collections.deque`), não persistido entre execuções (`mpr/replaybuffer/replaybuffer.py:12`).
- **State Registry**: Persistido em `state_registry.json` via `StateRegistry.save_registry` (`mpr/memory/trajectory_memory_system.py:73`).
- **Trajetórias e Sumários**: Salvos em disco como JSON organizados por geração e fase (`mpr/utils/output_manager.py:43`).
- **Sem banco de dados**: Zero uso de SQLite, Redis ou qualquer store persistente estruturado.

## 7. Segurança

- **Credenciais**: Carrega `OPENROUTER_API_KEY` e `WANDB_API_KEY` de arquivo `.env` via `dotenv` (`mpr/self_play_prompt_evolution_memory.py:21`). Nenhuma máscara ou criptografia.
- **Parsing inseguro**: O `XMLCRUDParser` usa regex com `re.DOTALL` (`mpr/memory/xml_crud_operations.py:32-34`). Se o LLM gerar conteúdo malicioso nas tags, ele será inserido diretamente nos prompts.
- **Execução de código**: Não há sandboxing. O código assume que o LLM retornará texto seguro.
- **Sem autenticação/autorização**: É uma ferramenta de linha de comando single-user.

## 8. Build, testes, CI

- **Build**: `setuptools` via `pyproject.toml:1-3`. Instalação editável `pip install -e .` (`README.md:89`).
- **Testes**: Não há pasta `tests/`, nenhum framework de teste (pytest/unittest) listado nas dependências. Scripts em `scripts/tests_latest/` são experimentos de execução, não testes automatizados.
- **CI**: Nenhum arquivo `.github/workflows`, `.gitlab-ci.yml` ou similar na árvore de 47 arquivos.
- **Submódulo problemático**: O README avisa explicitamente para não usar `--recurse-submodules` devido a um submódulo auto-referencial no TextArena (`README.md:85`).

## 9. Pontos de atenção e riscos

- **Licença ausente**: O arquivo `LICENSE` referenciado em `pyproject.toml:11` não está versionado. Código sem licença = todos os direitos reservados. Apenas ideias podem ser extraídas, nunca copiar código.
- **Acoplamento forte com TextArena**: O submódulo é instável (aviso de recursão infinita no README). Portar exige reescrever a camada de ambiente.
- **Dependência de LLM para tudo**: Classificação de estado, análise de trajetórias, geração de prompts e operações CRUD de memória dependem de chamadas a modelos externos. Falhas de parsing de JSON/XML do LLM são tratadas com fallbacks básicos (`mpr/memory/trajectory_memory_system.py:226`).
- **Custo computacional**: Torneios com 50+ jogos concorrentes (`scripts/run_example.sh:73`) e múltiplas gerações consomem volume massivo de tokens.
- **Fragilidade do Regex**: O parsing de ações (`mpr/cores/templates.py`) e o CRUD de memória (`mpr/memory/xml_crud_operations.py`) dependem inteiramente de regex. Qualquer variação de formato do LLM quebra o pipeline.
- **Sem concorrência segura**: O `AgentPool` usa dicionários puros atualizados por `ThreadPoolExecutor` (`mpr/evaluation/simple_memory_eval.py:152`). Condições de corrida em `update_game_result` são possíveis.

## 10. Escopo da leitura

**Lido integralmente na evidência**:
- `README.md`, `pyproject.toml`, `requirements.txt`
- `mpr/self_play_prompt_evolution_memory.py` (orquetrador principal)
- `mpr/memory/trajectory_memory_system.py`, `mpr/memory/xml_crud_operations.py`
- `mpr/memory/prompts/memory_merge/crud_skill_moreop_v2_prompts.py`, `mpr/memory/prompts/abstract_merge/xml_crud_state_abstract_v2_prompts.py`, `mpr/memory/prompts/abstract_gen/basic.py`
- `mpr/replaybuffer/replaybuffer.py`
- `mpr/prompts/prompt_evolution_engine.py`
- `mpr/tournament/tournament.py`, `mpr/tournament/agent_pool.py`
- `mpr/cores/game_runner.py`, `mpr/cores/tournament_scheduler.py`, `mpr/cores/evaluation.py`, `mpr/cores/evaluation_threaded.py`, `mpr/cores/templates.py`
- `mpr/evaluation/simple_eval.py`, `mpr/evaluation/simple_eval_list.py`, `mpr/evaluation/simple_memory_eval.py`
- `mpr/utils/output_manager.py`, `mpr/utils/evolution_reporter.py`
- `mpr/state_registry.json`
- `scripts/tests_latest/simplenegotiation.sh`, `scripts/tests_latest/simpletak.sh`, `scripts/tests_latest/briscola.sh`, `scripts/run_example.sh`, `scripts/analyze_winrate.py`

**Ficou de fora (não fornecido na evidência)**:
- Conteúdo do submódulo `TextArena/`
- `mpr/__init__.py`, `mpr/cores/__init__.py`, `mpr/memory/__init__.py` e outros inits
- `mpr/utils/check_api.py`, `mpr/utils/test_qwen.py`, `mpr/utils/test_vercel.py`
- `scripts/analyze_winrate_convergence.py`, `scripts/run_quick_test.sh`, `scripts/simple_neg_test.sh`
- `mpr/memory/prompts/__init__.py` e sub-inits

## 11. Para o zylos-next (F34): o que construir, como (em Rust) e por quê; o que o zylos já tem na área; veredito final

### O que o zylos já tem na área

As buscas por símbolos exatos do MEMO retornaram zero ocorrências no zylos, mas a **semântica** dos mecanismos já existe de forma superior:

- **Memória persistente e grafo de contexto**: `crates/zylos-memory-system` implementa `ContextGraph` com SQLite WAL + petgraph e isolamento em 4 escopos (Global, Team, Agent, Task). Supera largamente a lista plana de 15 strings em memória do MEMO.
- **Sincronização de memória cross-harness**: `crates/zylos-memory-sync` unifica memória entre frameworks.
- **Laço de aprendizado e anti-regressão**: `crates/zylos-learn` implementa o ciclo Aprender→Persistir→Aplicar com witness anti-regressão. Substitui a necessidade do CRUD manual de insights do MEMO.
- **Evolução/Aprimoramento de Skills**: `crates/zylos-skills` provê o SKILLS_REGISTRY soberano com index.json e JSON Schema compilado. O MEMO tenta fazer isso via prompts XML frágeis.
- **Orquestração Multiagente e DAG**: `crates/zylos-swarm-orchestrator` (Task decomposition, Dependency DAG) e `crates/zylos-bot-system` (`DagExecutor` em crates/zylos-bot-system/src/dag.rs:446) cobrem a coordenação que o MEMO faz de forma rudimentar. [corrigido 02/12]
- **Avaliação e Prova Determinística**: `crates/zylos-verification` (Ground levels, Proof engine) e `crates/zylos-proof` (SHA-256 evidence chains) substituem o tracking de winrate/TrueSkill do MEMO por verificação estrutural independente de LLM.
- **Resiliência e Durabilidade**: `crates/zylos-task-durability` (SQL leases, heartbeat, circuit breaker) resolve a fragilidade de concorrência do ThreadPoolExecutor do MEMO.

### O que construir (Ideias a portar, NÃO código)

Devido à ausência de licença, **nenhuma linha de Python pode ser copiada**. Apenas os conceitos algorítmicos devem inspirar implementações nativas em Rust para o zylos:

1. **NOVO: Prompt/Skill Evolution via Tournament (Item F34.x)**
   - **O quê**: Um motor de evolução de skills/prompts onde variantes competem em ambientes simulados e as melhores são retidas via algoritmos genéticos (keep, crossover, mutation).
   - **Como (Rust)**: Estender `crates/zylos-skills` (SkillEvolutionGraph em crates/zylos-skills/src/evolution.rs:92). Usar o `DagExecutor` do `zylos-bot-system` (crates/zylos-bot-system/src/dag.rs:446) para rodar torneios paralelos. Representar skills como structs serializáveis. Implementar operadores genéticos (crossover, mutation) puramente em Rust, usando o `zylos-pensar` apenas para gerar mutações semânticas quando necessário. Persistir populações no SQLite WAL do `zylos-memory-system`. [corrigido 02/12]
   - **Por quê**: O zylos tem registro de skills (`zylos-skills`) e aprendizado (`zylos-learn`), mas falta o laço de *competição darwiniana* automática entre versões de uma skill para encontrar o prompt/comportamento ótimo para uma tarefa específica.

2. **Integração de Replay Buffer Prioritizado no `zylos-learn`**
   - **O quê**: Amostragem de experiências passadas baseada em raridade (frequência inversa) para treinar/refinar comportamentos de agentes.
   - **Como (Rust)**: Adicionar um módulo `replay` em `crates/zylos-learn`. Usar uma fila circular (`std::collections::VecDeque`, presente em apps/zylos-desktop/src-tauri/src/gateway.rs:18) com hashing SHA-256 (já disponível via `zylos-evidence-ledger`) para rastrear frequências de estados. [corrigido 02/12]
   - **Por quê**: O `zylos-learn` atual foca em recorrência mecânica e desfechos. Um replay buffer permite que o agente revisite estados de decisão raros ou críticos durante fases de reflexão, evitando viés de confirmação em tarefas repetitivas.

3. **Extração de State Abstracts via `zylos-rag`**
   - **O quê**: Compressão de trajetórias longas em resumos estratégicos abstratos antes de armazenar na memória.
   - **Como (Rust)**: Utilizar o `pedacos` e `Embeddings` do `crates/zylos-rag` para fatiar logs de execução de agentes, enviar para um modelo barato via `zylos-model-config` (tier strategy) e armazenar os vetores resultantes no `zylos-memory-system`.
   - **Por quê**: O MEMO gasta tokens caros analisando jogos inteiros. O zylos já possui a infraestrutura RAG para fazer essa compressão de forma assíncrona e barata.

### Veredito Final

**SÓ IDEIA** para o item **34.18 (laço de melhoria do harness)** e **NOVO: Skill Evolution via Tournament**.
Motivo: O zylos já possui infraestrutura de memória (`zylos-memory-system`), aprendizado (`zylos-learn`) e orquestração (`zylos-swarm-orchestrator`) drasticamente superior ao MEMO. O repositório não é um sistema de memória para jogos no sentido de engine, mas sim um paper de ICML 2026 sobre otimização de prompts via algoritmos genéticos. Copiar código é proibido (sem licença), mas o conceito de torneio evolucionário de skills e o replay buffer prioritizado são padrões algorítmicos valiosos para implementar nativamente em Rust e alimentar o laço de melhoria contínua do zylos.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 64 |
| Corretas de primeira | 60 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 4 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
