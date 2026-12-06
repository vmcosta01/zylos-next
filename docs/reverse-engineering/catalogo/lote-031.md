# Catálogo — lote 031

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 1 · garimpar 12 · descartar 37 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [microsoft/agent-governance-toolkit](https://github.com/microsoft/agent-governance-toolkit) | analisar a fundo | SDK Rust real (agentmesh) com política→auditoria→confiança em um único cliente, além de mecanismos que o plano do zylos ainda não cobre (anéis de execução, kill switch, cadeia de hash verificável, conformidade EU AI Act) |
| 2 | [mertcikla/tld-cli](https://github.com/mertcikla/tld-cli) | garimpar | CLI Rust real e bem construída de análise de código via tree-sitter, LSP e grafo semântico — útil como mecanismo de inteligência de código, mas não é agente/orquestração e a categoria antiga estava errada |
| 3 | [mgorkemuz/claude-code-shepherd](https://github.com/mgorkemuz/claude-code-shepherd) | garimpar | Plugin bash para Claude Code que rastreia, mata e hiberna processos de fundo gerados pelo agente — mecanismo real e testável, mas cobre área que o plano zylos só toca parcialmente (34.13/32.13) |
| 4 | [michaeladamgroberman/gr0m_mem](https://github.com/michaeladamgroberman/gr0m_mem) | garimpar | Código Python real e testado de memória de agente (FTS5, KG temporal com detector de contradição, store de wakeup com orçamento de tokens), mas caminhos e mecânicas em grande parte já cobertos pelo F22 e pelo item 34.20; só as ideias de KG temporal com checagem de contradição e o benchmark de prevenção de loop valem garimpo. |
| 5 | [michaelshimeles/ralphy](https://github.com/michaelshimeles/ralphy) | garimpar | CLI TypeScript/Bun real que orquestra CLIs de agentes (Claude, Codex, Cursor, Gemini...) com worktrees, PRs, sandbox git e telemetria exportável; mecanismos úteis como referência de design, mas quase tudo já coberto pelo plano e sem licença |
| 6 | [mickeyyaya/evolve-loop](https://github.com/mickeyyaya/evolve-loop) | garimpar | Projeto Go real e maduro de laço auto-evolutivo de agentes com contratos de fase e CLI falsa offline; mecanismos pontuais (stub de CLI, tokens de desafio, contratos de artefato) são reaproveitáveis, mas o núcleo é concorrente do que o plano já cobre. |
| 7 | [miltonian/cartographer](https://github.com/miltonian/cartographer) | garimpar | Servidor MCP + UI de mapa do mundo do código com evidência/confiança ancorada em código — mecanismo concreto e reaproveitável, mas em TypeScript e não central no plano. |
| 8 | [mintsolester/claude-meister](https://github.com/mintsolester/claude-meister) | garimpar | Pacote Python (não Rust) para turbinar o Claude Code com memória local via MCP e hooks de captura de sessão; código real e testado, mas acoplado ao Claude Code — só vale colher ideias, não assimilar. |
| 9 | [mnardit/agent-recall](https://github.com/mnardit/agent-recall) | garimpar | Código Python real e testado de memória persistente para agentes com hierarquia de escopos e isolamento por cadeia — mecanismo concreto que ilumina F22 e 35.6, mas em Python e coberto em espírito pelo plano, logo só garimpo de ideias. |
| 10 | [mobile-next/mobile-mcp](https://github.com/mobile-next/mobile-mcp) | garimpar | MCP server real e testado que automatiza dispositivos Android/iOS (adb, go-ios, WebDriverAgent) — domínio que o plano do zylos não cobre, com padrões de servidor MCP reaproveitáveis (stdio + Streamable HTTP, lote de chamadas, ferramentas somente-leitura anotadas) |
| 11 | [mohammed-abdelhady/hyperflow](https://github.com/mohammed-abdelhady/hyperflow) | garimpar | Orquestrador Node real e testado que coordena múltiplos harnesses de agentes externos (codex, claude-code, opencode, antigravity, cursor, pi) com catálogo de modelos, contratos de tarefa e revisão em duas fases; em JavaScript, então serve mais como referência de mecanismo do que como código reaproveitável. |
| 12 | [mohitagw15856/pm-claude-skills](https://github.com/mohitagw15856/pm-claude-skills) | garimpar | Biblioteca massiva de skills em Markdown/Node com validador SkillSpec, servidor MCP stdio e schemas — há mecanismos concretos (validador L1-L3, permissões/skillspec, MCP) mas o núcleo é conteúdo de PM, não agente. |
| 13 | [mongodb/agent-skills](https://github.com/mongodb/agent-skills) | garimpar | O corpo é um catálogo de skills em Markdown específicas do MongoDB, mas a camada de ferramentas de QA/evals (detector de vazamento de resposta, validador de evals, gate de CI por skill) tem mecanismos concretos e reaproveitáveis para o pipeline de skills e evals do zylos. |
| 14 | [mementoagi/memento-claude-code-plugin](https://github.com/mementoagi/memento-claude-code-plugin) | descartar | Não há código real: 23 arquivos, zero bytes de código, só Markdown, JSON de manifesto e logo — é um pacote de prompts/documentos para plugin do Claude Code, sem mecanismo executável. |
| 15 | [meta-quest/agentic-tools](https://github.com/meta-quest/agentic-tools) | descartar | Não é um projeto de agentes/orquestração em código: é um pacote de skills/documentação Markdown para desenvolvimento de apps Meta Quest/Horizon (Unity, Android, React Native), sem nenhum mecanismo de agente reimplementável em Rust. |
| 16 | [metalbear-co/observability-skills](https://github.com/metalbear-co/observability-skills) | descartar | Repositório sem nenhum código real: apenas Markdown/documentação de skill (OpenTelemetry) e metadados de plugin Claude, nada executável ou reaproveitável. |
| 17 | [metalbear-co/skills](https://github.com/metalbear-co/skills) | descartar | É um pacote de skills em Markdown específicas do produto mirrord (docs e scripts de suporte), sem mecanismo genérico de agentes que o plano ainda não cubra. |
| 18 | [mfy-apl/claude-plugin-airport-pickups-london](https://github.com/mfy-apl/claude-plugin-airport-pickups-london) | descartar | Sem nenhum código real: 13 arquivos, 0 bytes de código, apenas Markdown (skills/comandos em prosa) e JSON de configuração de um plugin Claude para transferências de aeroporto em Londres — nada aproveitável em Rust para o zylos. |
| 19 | [mgallet92i/waterfall](https://github.com/mgallet92i/waterfall) | descartar | Orquestração em bash/shell específica de plugin Claude Code (state machine wf-orchestrate.sh e hooks PreToolUse); nada em Rust nem mecanismo não coberto pelo plano. |
| 20 | [mhashim6/kauri](https://github.com/mhashim6/kauri) | descartar | Banco de registros de decisões determinístico em TypeScript/Bun para agentes; código real e testado, mas mecanismo de memória/registro que o plano já cobre com motor próprio (F22) e nada é Rust nem traz mecanismo novo além de TTL/staleness e superseção |
| 21 | [mhaviv/swift-focusengine-agent-skill](https://github.com/mhaviv/swift-focusengine-agent-skill) | descartar | Não há código real: é só documentação Markdown de uma skill de foco em SwiftUI/UIKit, sem funções, structs ou mecanismos executáveis. |
| 22 | [michaelslain/claude-bot](https://github.com/michaelslain/claude-bot) | descartar | Código TypeScript/Bun real porém fortemente acoplado ao Claude Code como motor; tudo que oferece (daemon como serviço, crons, memória em notas com backlinks) já está coberto por fases do plano em Rust nativo. |
| 23 | [michaelslain/claude-envoy](https://github.com/michaelslain/claude-envoy) | descartar | Código real mas mínimo: um único server.ts (~6 KB) que embrulha `claude -p` com execSync, já coberto de forma mais robusta pelo plano (27.9, 37.13) e com uso de --dangerously-skip-permissions. |
| 24 | [michalparkola/tapestry-skills-for-claude-code](https://github.com/michalparkola/tapestry-skills-for-claude-code) | descartar | Repositório sem código real: apenas SKILL.md em Markdown e um install.sh que copia arquivos; nenhum mecanismo aproveitável para o zylos. |
| 25 | [michielinksee/kansei-link-plugin](https://github.com/michielinksee/kansei-link-plugin) | descartar | Não há código algum: 5 arquivos, 0 bytes de código, apenas plugin.json, .mcp.json, LICENSE, README e um SKILL.md — nada compilável ou reaproveitável. |
| 26 | [microsoft/agent-framework](https://github.com/microsoft/agent-framework) | descartar | Código real e extenso, mas é um framework C#/Python de orquestração de agentes cujos mecanismos (A2A, AG-UI, code act, memória/RAG, checkpoints, aprovação) já estão cobertos pelas fases F27, F30, F22, F31 e 37.5 do plano do zylos, sem código Rust reaproveitável. |
| 27 | [microsoft/agent-lightning](https://github.com/microsoft/agent-lightning) | descartar | É um framework Python de RL (treinamento de agentes via verl/vLLM com proxy de LLM e reconciler K8s), sem sobreposição útil com o zylos em Rust. |
| 28 | [microsoft/ai-agents-for-beginners](https://github.com/microsoft/ai-agents-for-beginners) | descartar | Repositório de curso/tutorial (Python/.NET, Azure), sem biblioteca reaproveitável em Rust; nada além de exemplos didáticos. |
| 29 | [microsoft/autogen](https://github.com/microsoft/autogen) | descartar | Framework maduro de agentes multi-linguagem (Python/.NET), mas o que o trecho mostra são principalmente exemplos e padrões já cobertos (ou superados) pelo plano do zylos; sem mecanismo novo reaproveitável para um projeto Rust. |
| 30 | [microsoft/azure-skills](https://github.com/microsoft/azure-skills) | descartar | É quase tudo Markdown de skills da Microsoft/Azure (documentação operacional de AKS/Azure) mais hooks de telemetria e manifestos de plugin; não há mecanismo de orquestração de agentes reaproveitável para o zylos. |
| 31 | [microsoft/dataverse-skills](https://github.com/microsoft/dataverse-skills) | descartar | É um pacote de skills/docs para Microsoft Dataverse (Claude/Gemini/Cursor plugins) com scripts Python de autenticação/SQL; não há nenhum componente Rust, gateway, execução de agentes ou orquestração reaproveitável ao zylos. |
| 32 | [microsoft/lmops](https://github.com/microsoft/lmops) | descartar | Coleção de experimentos de pesquisa em PyTorch/DeepSpeed (destilação, RAG, seleção de dados, otimização de prompts) sem nada de agentes/orquestração em Rust ou mecanismo reaproveitável pelo zylos. |
| 33 | [microsoft/rd-agent](https://github.com/microsoft/rd-agent) | descartar | Framework Python de loops de pesquisa/quant (R&D Agent) com Docker e Streamlit; nada mecanicamente reaproveitável para um harness Rust e o plano já cobre as partes pertinentes. |
| 34 | [microsoft/sarif-sdk](https://github.com/microsoft/sarif-sdk) | descartar | SDK C#/TS do formato de log SARIF para resultados de ferramentas de análise estática; sem relação com agentes/orquestração e nada mecanicamente reaproveitável ao zylos em Rust. |
| 35 | [microsoftdocs/mcp](https://github.com/microsoftdocs/mcp) | descartar | É uma CLI TypeScript cliente do servidor MCP da Microsoft Learn (busca/fetch de docs) com manifests de plugin para Claude/Codex; não é orquestração de agentes nem mecanismo reaproveitável ao núcleo Rust do zylos. |
| 36 | [mikeparcewski/wicked-garden](https://github.com/mikeparcewski/wicked-garden) | descartar | Código real em Python/JS, mas é um ecossistema próprio de plugins/hooks para Claude Code com daemon Flask e graph engine; nada do mecanismo é reaproveitável ao núcleo Rust do zylos além do que o plano já cobre. |
| 37 | [mikeprasad/aria-knowledge](https://github.com/mikeprasad/aria-knowledge) | descartar | Coleção de skills em Markdown e hooks em shell/Python para plugins do Claude Code/Antigravity, sem nenhum motor reaproveitável em Rust nem mecanismo além de scripts de release/port de plugin. |
| 38 | [mikeyobrien/ralph-orchestrator](https://github.com/mikeyobrien/ralph-orchestrator) | descartar | Código Rust real e bem estruturado de orquestrador de loops de CLI de agentes, mas quase tudo que ele mecaniza (adaptadores de agentes externos, ACP, MCP servidor, memória em camadas, coordenador/projetos, subagentes, aprovação/HITL) já está coberto pelo plano do zylos nas fases F27, F22, F31, F37 e 34.x — não há mecanismo novo e reaproveitável que o plano não contemple. |
| 39 | [mims-harvard/tooluniverse](https://github.com/mims-harvard/tooluniverse) | descartar | Biblioteca Python de milhares de ferramentas científicas (bio/química/health APIs) com servidor MCP; domínio e linguagem não servem ao gateway Rust do zylos e o plano já cobre MCP/ferramentas. |
| 40 | [minhlucvan/agent-browser-mcp](https://github.com/minhlucvan/agent-browser-mcp) | descartar | Wrapper TypeScript fino que só repassa comandos ao CLI externo 'agent-browser' via spawn; sem motor próprio de navegador e coberto pelo plano (browser/snapshot já em 34.24, 32.13, 32.14). |
| 41 | [miroapp/miro-ai](https://github.com/miroapp/miro-ai) | descartar | É um repositório de empacotamento de skills/plugins para ferramentas de código (Claude, Codex, Cursor etc.), sem código de agentes, gateway ou orquestração; o código real é só validação/conversão de manifestos em TypeScript. |
| 42 | [misfitdev/claude-plugins](https://github.com/misfitdev/claude-plugins) | descartar | Só plugins de prompt/commands para Claude Code: o único código real são dois hooks em bash que reimplementam um laço de iteração (Ralph Wiggum) via exit code 2 e state JSON — mecanismo trivial, sem nada reaproveitável em Rust que o plano já não cubra. |
| 43 | [mjbae/novel-studio](https://github.com/mjbae/novel-studio) | descartar | É só um pacote de prompts/skills em Markdown para escrita de ficção, sem nenhum código real. |
| 44 | [mksglu/context-mode](https://github.com/mksglu/context-mode) | descartar | Código real e bem feito (servidor MCP, hooks, FTS em SQLite), mas é TypeScript/Node e não Rust, a licença Elastic License 2.0 proíbe copiar o código, e o plano já cobre os mecanismos equivalentes (eficiência de tokens, code mode, RAG FTS5, hooks do laço do agente). |
| 45 | [mlflow/skills](https://github.com/mlflow/skills) | descartar | Pacote de skills para Claude (SKILL.md + hooks + scripts shell/Python que empacotam a CLI/API do MLflow), sem mecanismo Rust ou genérico reaproveitável pelo zylos |
| 46 | [mnemox-ai/tradememory-protocol](https://github.com/mnemox-ai/tradememory-protocol) | descartar | Projeto Python de memória e governança para agentes de trading (MT5/Alpaca), domínio e stack não servem ao zylos (Rust), e os mecanismos aproveitáveis já são cobertos pelo plano. |
| 47 | [mobazha/mobazha-skills](https://github.com/mobazha/mobazha-skills) | descartar | Repositório de skills/documentação para um marketplace específico (mobazha), com scripts de verificação E2E acoplados ao produto dele; nada de mecanismo genérico reaproveitável em Rust pelo zylos. |
| 48 | [moh4696/build-ai-agents-free](https://github.com/moh4696/build-ai-agents-free) | descartar | Tutorial Python/LangChain de introdução (5 scripts sequenciais de menos de 2,3 KB) sem nenhum mecanismo reaproveitável em Rust para o zylos. |
| 49 | [mohitkale/azure-devkit](https://github.com/mohitkale/azure-devkit) | descartar | Plugin de prompts/hooks para Claude Code voltado a Azure (Bicep, App Service, RBAC), com ~2 KB de JS e o resto Markdown de skills/comandos; nada de agentes Rust, orquestração ou mecanismo reaproveitável ao zylos. |
| 50 | [mondaycom/mcp](https://github.com/mondaycom/mcp) | descartar | Toolkit MCP específico da API do monday.com em TypeScript; mecanismos genéricos (rate limit, fábrica de ferramentas) já cobertos pelo plano do zylos e sem relevância para um código Rust próprio. |

## Detalhe por repositório

### microsoft/agent-governance-toolkit — analisar a fundo

- Código: 4990 arquivos, 105 KB; linguagens: py 953 arq., ts 206 arq., cs 83 arq., rs 75 arq., tsx 49 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A arquitetura de cliente único de governança (política→auditoria→confiança) e a cadeia de hash verificável encaixam no F14 (14.4/14.5/14.10) como referência de desenho e teste. Os mecanismos que o plano não cobre valem um estudo: anéis de execução (raio de explosão por anel, ligado ao 34.1), kill switch com escopo, classificador EU AI Act/Anexo IV e perfis de política declarativos (advisory/balanced/strict, próximo do 32.8). Os hooks por CLI de agente servem de referência ao 37.3 e ao 27.9-27.12.
- Já no plano: Parcialmente: 14.1-14.10, 15.1-15.9, 32.1, 32.8, 34.1, 35.4 e 37.3 cobrem governança no laço, livro de evidências, detector de injeção, políticas declarativas e ganchos; anéis de execução, kill switch e conformidade EU AI Act não estão no índice

✓ Cliente unificado de governança que roda ação pelo pipeline política → auditoria → atualização de confiança, com decisões Allow/Deny e score de confiança por DID — `agent-governance-rust/agentmesh/src/lib.rs` · `execute_with_governance`
✓ Auditoria encadeada por hash com verificador independente da integridade da cadeia — `agent-governance-rust/agentmesh/src/lib.rs` · `HashChainVerifier`
✓ Classificador de risco pela EU AI Act e motor de conformidade que gera relatório por seção do Anexo IV — `agent-governance-rust/agentmesh/src/lib.rs` · `EUAIActRiskClassifier`
✓ Enforcer de anéis de execução que rejeita violação de anel (RingBreachError no lado TS e Ring/RingEnforcer no Rust) — `agent-governance-rust/agentmesh/src/lib.rs` · `RingEnforcer`
✓ Kill switch com escopo, decisão e evento registrado, integrado ao circuit breaker e orçamento de erro — `agent-governance-rust/agentmesh/src/lib.rs` · `KillSwitch`
✓ Detector de injeção de prompt com backend de evidência opcional por embedding e níveis de sensibilidade configuráveis — `agent-governance-rust/agentmesh/src/lib.rs` · `PromptInjectionDetector`
✓ Plugin de governança para OpenCode que intercepta prompt, tool.execute.before/after, redige segredos na saída e falha fechado quando a política não consegue ser avaliada — `agent-governance-opencode/src/index.mjs` · `AgtGovernance`
✗ Ganchos de pré-uso de ferramenta por CLI de agente (Claude Code, Codex, Antigravity, Copilot) com perfis de política advisory/balanced/strict e detector de envenenamento de contexto — `agent-governance-claude-code/lib/poisoning.mjs` · `poisoning.mjs`

### mertcikla/tld-cli — garimpar

- Código: 142 arquivos, 64 KB; linguagens: rs 67 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O motor de análise (tree-sitter + LSP + grafo semântico com saliência e poda) é o mesmo domínio do item 37.18 (inteligência de código via LSP) e pode alimentar geração de skills/indexação de repositório para o coordenador (F31) e o code mode (F30). As queries .scm por linguagem são diretamente reaproveitáveis no `zylos-rag` para fatiamento por estrutura (22.4). O resto (diagramas como código, cliente Connect, servidor tlDiagram) não serve.
- Já no plano: parcial: 37.18 (LSP) e 22.4 (fatiamento por estrutura) cobrem parte; a extração de símbolos por tree-sitter multi-linguagem e o grafo semântico com saliência/poda não têm item equivalente

✓ Análise multi-linguagem real com tree-sitter: parsers implementados para Go, Rust, C++, Java, Python e TypeScript/JavaScript, com extração de símbolos por AST e queries .scm por linguagem — `src/analyzer/mod.rs` · `TreeSitterService`
✓ Enriquecimento de chamadas via LSP: resolve `textDocument/definition` e `implementation` por linguagem (rust-analyzer, gopls, pyright, clangd, jdtls) com cache por (arquivo, linha, coluna) — `src/analyzer/lsp/mod.rs` · `resolve_calls_with_lsp`
✓ Camada semântica dedicada com grafo, resolução de referências, papéis, saliência e poda — inferência de arquitetura a partir do código, não só listagem de símbolos — `src/analyzer/semantic/mod.rs` · `mod`
✓ Projeções estruturais do grafo: colapso de nós, tags e visões estruturais sobre o resultado da análise — `src/analyzer/projection/mod.rs` · `mod`
✓ Plano atômico de aplicação (estilo terraform) com dry-run, colocação em views, ancoragem de símbolo em formato de editor (`#{"name":...,"type":...}`) e lockfile de estado remoto — `src/planner/mod.rs` · `Plan`
✓ Cliente Connect/protobuf tipado (prost) para sincronizar workspace com servidor, com device-flow de autenticação e lockfile local `.tld.lock` — `src/client/mod.rs` · `WorkspaceClient`
✓ Workspace como código: `elements.yaml`/`connectors.yaml` com validador, merger, mutações e resolução de raízes de repositório — `src/workspace/mod.rs` · `load_config`
✓ Arquitetura simples de CLI única com 17 subcomandos clap (plan/apply/diff/analyze/check), um crate, sem servidor embutido — nada de agentes, MCP, ACP ou orquestração — `src/cli/mod.rs` · `Commands`

### mgorkemuz/claude-code-shepherd — garimpar

- Código: 39 arquivos, 33 KB; linguagens: sh 16 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência para o Monitor de processo longo (37.14) e para hibernação de sessões ociosas (34.13): a ideia de snapshot de comando+cwd+env filtrado com re-spawn, kill-tree gracioso e avisos de RAM/porta no laço do agente (via hooks PreToolUse/PostToolUse, análogo aos ganchos do 37.3) é reaproveitável. É bash específico de macOS/Linux, então viraria desenho, não código.
- Já no plano: parcial: 37.3, 37.14, 34.13, 32.13

✓ Rastreia processos de fundo por sessão em JSON com lock flock/mkdir para evitar corridas entre hooks PreToolUse — `lib/track.sh` · `cc_session_add_spawn`
✓ Termina árvores de processos de forma graciosa: SIGTERM folhas-primeiro, espera grace_seconds com poll de 100ms, depois SIGKILL — `lib/kill.sh` · `cc_kill_tree`
✓ Stash de processo: captura cwd, comando e ambiente filtrado por allowlist, mata a árvore e depois re-spawna no mesmo cwd via nohup com verificação de liveness — `lib/stash.sh` · `cc_respawn`
✓ Captura o ambiente do pid lendo /proc/<pid>/environ (Linux) ou ps -wwE (macOS), filtrando por allowlist de nomes e prefixos para não vazar segredos — `lib/stash.sh` · `cc_capture_env`
✓ Detecta wrappers do Claude Code pela assinatura de snapshot do shell em `ps`, e identifica o processo Claude indiretamente pelo PPID do wrapper — `lib/detect.sh` · `cc_find_wrappers`
✓ Emite avisos de RAM (limiar por RSS com transição below→above com estado por sessão) e de conflito de porta (parse de comandos dev servers vs portas LISTEN de pids rastreados) — `lib/awareness.sh` · `cc_port_conflict_check`
✓ Log JSONL append-only com rotação por tamanho e registro por flock de eventos spawned/killed/stashed/resumed/orphaned — `lib/history.sh` · `cc_history_append`
✓ Parse conservador de portas que um comando vai escutar (--port, http.server, next/vite/webpack/jekyll/astro/nuxt com portas padrão) — `lib/portparse.sh` · `cc_parse_ports_from_cmd`

### michaeladamgroberman/gr0m_mem — garimpar

- Código: 68 arquivos, 48 KB; linguagens: py 25 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O KG temporal com detecção de contradição em escrita e o benchmark de prevenção de loop (decisões com escopo persistindo entre sessões) podem inspirar o item 34.20 (memória em três camadas) e os evals do F22.6. O resto (FTS5/BM25, chunking, MCP de memória) repete o que o zylos-rag e o F27A já planejam em Rust.
- Já no plano: F22 (22.1-22.7), 34.20, F27A (27.1-27.5)

✓ Facade Brain une backend vetorial SQLite FTS5, KnowledgeGraph temporal e store Wakeup, com seleção de backend que recua para sqlite_fts — `gr0m_mem/brain.py` · `_select_backend`
✓ CLI com subcomandos init/learn/search/status/doctor/serve/wakeup/remember/hook, incluindo entrada de hooks do Claude Code (stop/precompact) com throttling — `gr0m_mem/cli.py` · `_cmd_hook`
✓ Snapshot de memória persistente com escopo e orçamento de tokens consumido pelo CLI wakeup — `gr0m_mem/cli.py` · `_cmd_wakeup`
✓ Detector de contradição temporal conectado a cada add_triple do grafo, com modo strict/warn/off e erro ContradictionError — `gr0m_mem/fact_checker.py` · `Contradiction`
✓ Benchmark de prevenção de loop com cenários JSON e sondas sobre decisões persistentes com escopo — `benchmarks/loop_prevention/run.py` · `_probe_scoped_decision`
✓ Runner LoCoMo que mede recall@k ingernindo sessões como documentos e comparando hits com gold_session_ids, sem fabricar resultados — `benchmarks/locomo/run.py` · `_flatten_turns`
✓ Configuração por variáveis de ambiente GR0M_MEM_* com caminhos separados por banco (fts, graph, state, wakeup) e backends válidos — `gr0m_mem/config.py` · `VALID_BACKENDS`
✗ Servidor MCP próprio e integração como plugin do Claude Code via marketplace.json — `gr0m_mem/mcp_server.py` · `mcp_server`

### michaelshimeles/ralphy — garimpar

- Código: 105 arquivos, 116 KB; linguagens: ts 63 arq., tsx 8 arq., js 2 arq., mjs 1 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (USAGE requer verificação; código não reutilizável legalmente sem permissão))
- Serve ao zylos: Pode servir como referência de design para os itens 27.8-27.13 (trait AgenteExterno com adapters por CLI, checagem de disponibilidade, engineArgs) e para a telemetria exportável em formatos de eval (DeepEval/OpenAI Evals), que o plano não cobre explicitamente. A lógica de worktree por tarefa + branch de integração + resolução de conflitos entre agentes paralelos complementa 37.15/32.10.
- Já no plano: 27.8, 27.9, 27.10, 27.12 (adapters de agentes externos); 37.15/32.10 (worktree e agentes paralelos); 37.1 (PRs do próprio zylos); telemetria de evals não coberta

✓ CLI em TypeScript/Bun que executa um laço de PRD: roda tarefas de markdown/yaml/json/GitHub até completar, com modos sequencial e paralelo — `cli/src/cli/commands/run.ts` · `runLoop`
✓ Adaptadores por CLI de agente com factory createEngine para 8 motores (claude, opencode, cursor, codex, qwen, droid, copilot, gemini), cada um com checagem isAvailable — `cli/src/engines/index.ts` · `createEngine`
✓ Execução paralela de agentes com branch por tarefa, worktree, criação de PR em rascunho e merge configurável — `cli/src/execution/parallel.ts` · `runParallel`
✓ Sandbox de execução via git e resolução de conflitos entre agentes como módulos próprios — `cli/src/execution/sandbox-git.ts` · `sandbox`
✓ Telemetria opt-in que coleta chamadas de ferramenta e tokens e exporta em formatos DeepEval, OpenAI Evals e raw — `cli/src/telemetry/index.ts` · `exportTelemetry`
✓ Fontes de tarefa com cache (CachedTaskSource) para markdown, pasta de markdown, yaml, json e issues do GitHub com filtro de label — `cli/src/tasks/index.ts` · `createTaskSource`
✓ Sincronização de issues do GitHub como fonte de tarefas e git worktree como módulo dedicado para agentes paralelos — `cli/src/git/worktree.ts` · `worktree`
✓ Versão legada em shell único de 97 KB com detecção automática de linguagem/comandos (cargo test para Rust) e injeção de regras/boundaries no prompt — `ralphy.sh` · `init_ralphy_config`

### mickeyyaya/evolve-loop — garimpar

- Código: 20549 arquivos, 11 KB; linguagens: go 2529 arq., mjs 2 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O stub de CLI que imita claude/codex/agy e os artefatos por fase servem como modelo para testes E2E herméticos do zylos (34.2, 27.9/27.10) e para o contrato de evidências do F14. O token de desafio no artefato é um mecanismo simples de ligação resposta-pedido que reforça 35.1. O resto (laço auto-evolutivo em Go, skills/plugins para Claude) é concorrente e não portável.
- Já no plano: 34.2, 27.9, 27.10, 35.1, F14 (14.4-14.6), 37.1-37.3

✓ CLI falsa que substitui os binários claude/codex/agy em testes E2E offline, escrevendo artefatos por fase (intent, scout, tdd, build, audit, retro) sem LLM real — `go/cmd/evolve-fake-cli/main.go` · `Invocation`
✓ Contrato de fases com bloco de falha tipado (classe, defeitos, caminhos de evidência) e sentinela de veredito renderizado no relatório de auditoria — `go/cmd/evolve-fake-cli/main.go` · `FailureBlock`
✓ Detecção de fase por cabeçalhos no prompt e por nome do arquivo de artefato, com resolução de caminho por regex de workspace — `go/cmd/evolve-fake-cli/main.go` · `detectPhaseFromPrompt`
✓ Token de desafio gravado como comentário HTML no artefato, lido de challenge-token.txt, para ligar resposta ao pedido original (anti-replay simples) — `go/cmd/evolve-fake-cli/main.go` · `challengeTokenLine`
✓ Veredito de auditoria controlado por variável de ambiente, gerando acs-verdict.json com ship_eligible e contagem de testes vermelhos — `go/cmd/evolve-fake-cli/main.go` · `auditVerdict`
✓ Comando de auditoria de comentários que ranqueia pacotes por carga de comentários e prova que uma edição tocou só comentários, via git — `go/cmd/commentaudit/main.go` · `ExecGit`
✓ Filtro de saída compartilhado com o runner, gerando o companion <phase>-stdout.clean.txt por workspace e fase — `go/cmd/filter-stdout/main.go` · `logfilter`
✓ Centenas de arquivos de avaliação descrevendo testes de contração de comportamento (regressão de contrato, caos, provas de cobertura) como especificação de mudança — `.evolve/evals/checkpoint-prune-converges-on-landed-proof.md` · `checkpoint-prune-converges-on-landed-proof`

### miltonian/cartographer — garimpar

- Código: 63 arquivos, 98 KB; linguagens: tsx 10 arq., ts 9 arq., mjs 7 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O esquema de evidência (âncoras arquivo/linha + níveis de confiança + proveniência) é diretamente aplicável ao rastro/livro de evidências (F14) e ao mapa de código visual (23.9/37.18). As behavior slices de tipo 'changeset' casam com revisão de PRs (37.1/37.17) e o modelo de mundo alimentado por MCP poderia virar ferramenta/ferramenta de memória estrutural do projeto (F31/F22). Como é TypeScript, seria reescrever a ideia, não o código.
- Já no plano: parcial: 14.4/14.6 (evidências e rastro), 23.9 (rastro visual), 37.18 (LSP/inteligência de código); o grafo de mundo do código consultável via MCP não está coberto explicitamente

✓ Servidor MCP stdio que registra 14+ ferramentas sobre um modelo de mundo do código e serve UI via HTTP com WebSocket — `src/index.ts` · `WorldModelStore`
✓ Ontologia tipada de entidades (boundary, capability, actor, invariant, failure-point) e relacionamentos com âncoras de código e níveis de confiança — `src/ontology.ts` · `SourceAnchor`
✓ Store em memória com persistência em JSON, deduplicação por kind+name e append de evidência com eventos para broadcast — `src/store.ts` · `WorldModelStore`
✓ Ferramentas MCP write_entity/write_relationship/write_slice exigem evidência com âncora e confiança; reasoning obrigatório quando não é 'proven' — `src/mcp/tools.ts` · `cartographer_write_entity`
✓ Projeção de layout do grafo com filtragem por perspectiva, entidades contextuais (fantasma) e cache de projeção invalidado por eventos da store — `src/projection/layout.ts` · `computeMapProjection`
✓ API REST de consulta de entidades/relacionamentos com filtro por confiança mínima e proteção contra ReDoS no namePattern — `src/api/routes.ts` · `createRouter`
✓ UI React com navegação por perspectiva/breadcrumb via URL e atualização ao vivo por WebSocket — `ui/src/App.tsx` · `CartographerMap`
✓ Behavior slices como storyline ('flow') ou changeset de PR com changeType por passo — `src/ontology.ts` · `BehaviorSlice`

### mintsolester/claude-meister — garimpar

- Código: 105 arquivos, 70 KB; linguagens: py 40 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco diretamente: é Python e acoplado ao Claude Code. Serviriam como referência de ideias: a captura de sessões por hooks com três camadas de recall (L0 resumo, L1 sessão, L2 bruto) para o F22/34.20, o motor de evolução (resultado esperado vs real ajustando confiança de decisões) para 32.6, e a medição honesta de economia de tokens (cmd_stats) para 25.2.
- Já no plano: parcialmente: 34.20 (memória em três camadas), 32.6 (aprendizado em segundo plano/curador de memória), 22.x (memória semântica) e 37.2 (instruções de projeto em arquivo) já cobrem os conceitos centrais

✓ Servidor MCP local de memória (sem chamadas de API) expõe ferramentas memory_retrieve, memory_store, memory_evolve, memory_debate e memory_cleanup via FastMCP e roda em stdio — `memory/server/main.py` · `memory_retrieve`
✓ Memória com níveis hot/warm/cold por entrada e por repositório, com diretórios sessions/decisions/patterns/structure/outcomes/evolution — `memory/server/main.py` · `memory_status`
✓ Motor de evolução compara resultado esperado vs real, classifica falhas e ajusta confiança de decisões sem auto-aplicar (modo conservador) — `memory/server/main.py` · `memory_evolve`
✓ CLI de memória repo-local com camadas: recall L0 (resumos de sessão), show L1 (expande sessão) e --raw L2 (stream completo de eventos), mais comando stats que mede economia de tokens real vs despejo ingênuo — `meister/cli.py` · `cmd_stats`
✓ Instala hooks idempotentes no Claude Code (UserPromptSubmit, PostToolUse, Stop, SessionStart) que capturam eventos e injetam memória automática em cada sessão — `meister/cli.py` · `cmd_install_hooks`
✓ Instalador copia runtime para ~/.claude_runtime/, aplica substituições em templates e preserva dados do usuário (logs, config) durante atualização — `installer/runtime.py` · `install_runtime`
✓ Injeta bloco de instruções em CLAUDE.md entre marcadores RUNTIME:START/END, com backup, detecção de modo (criar/anexar/atualizar) e variante minimal vs full escolhida por varredura do repositório — `installer/claude_md.py` · `setup_claude_md`
✓ Registro do servidor MCP no Claude Code com verificação de conflito: detecta registro existente com caminho ou interpretador diferente e recusa com instrução de substituição — `installer/mcp.py` · `register_mcp`

### mnardit/agent-recall — garimpar

- Código: 71 arquivos, 73 KB; linguagens: py 21 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O isolamento por cadeia de escopos com sobrescrita local-pai e a barra de escrita por árvore de escopos são um modelo concreto para a barreira de vazamento entre projetos (35.6) e para o F16. O contexto montado por orçamento com prioridades por seção pode inspirar o F22.5/F35.8 (contexto em camadas). A invalidação seletiva de cache de briefing após escritas de memória é um detalhe reaproveitável no cockpit/desktop.
- Já no plano: F22 (22.1-22.8), F16.3, 35.6, 35.8 cobrem memória, isolamento por tenant e contexto em camadas; o que falta cobrir é o detalhe da invalidação de briefing por escopo afetado (relacionado a 32.6)

✓ Store SQLite de memória como grafo de entidades com slots e observações, com histórico bitemporal por slot (valid_from/valid_to) — `agent_recall/cli.py` · `get_slot_history`
✓ Visão de memória filtrada por cadeia de escopos (global → cliente → projeto), com escopo local sobrescrevendo o pai — `agent_recall/hierarchy.py` · `ScopedView`
✓ Ponte do protocolo MCP de memória (server-memory) para o store, com imposição de escopo de escrita, limites de tamanho e tipos de entidade protegidos contra exclusão — `agent_recall/mcp_bridge.py` · `MCPBridge`
✓ Isolamento de escrita por árvore de escopos: entidade fora dos escopos permitidos do agente retorna bloqueio com motivo — `agent_recall/mcp_bridge.py` · `_entity_writable`
✓ Montagem de contexto por orçamento de caracteres com seções em prioridades (must → nice) e truncamento determinístico — `agent_recall/context.py` · `assemble_context`
✓ Resolução de agente para cadeia de escopos e tier a partir de YAML (hierarquia, tiers, tipos orquestrador/sistema) — `agent_recall/config.py` · `MemoryConfig`
✓ Hooks de sessão (SessionStart/PostToolUse) que servem briefing em cache com invalidação seletiva por escopo afetado após escritas MCP — `agent_recall/hooks.py` · `session_start_hook`
✓ Migrações versionadas do banco de memória expostas pela API do pacote — `agent_recall/__init__.py` · `run_migrations`

### mobile-next/mobile-mcp — garimpar

- Código: 100 arquivos, 111 KB; linguagens: ts 19 arq., mjs 2 arq., tsx 2 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviria como referência para uma futura ferramenta de automação de dispositivos móveis no zylos (controle de Android/emulador via adb para testes E2E e SOAR) e como exemplo maduro de servidor MCP completo: transporte duplo stdio/HTTP, auth Bearer, anotações de ferramenta, lote de chamadas e validação de argumentos. O mapeamento screenshot→coordenadas e o formato compacto de elementos para o LLM são técnicas diretamente reaproveitáveis para qualquer agente que opere UI.
- Já no plano: não

✓ Servidor MCP com dois transportes: stdio por padrão e Streamable HTTP com --listen, protegido por Bearer token via MOBILEMCP_AUTH — `src/index.ts` · `startHttpServer`
✓ Fábrica de servidor MCP que registra cada ferramenta num mapa de callbacks para permitir lote de comandos fora do transporte — `src/server.ts` · `toolCallbacks`
✓ Robô Android que lista apps, instala/desinstala APK, tira screenshot (com suporte a múltiplos displays) e extrai elementos da tela do XML do UiAutomator — `src/android.ts` · `AndroidRobot`
✓ Robô iOS que exige túnel go-ios e port forward do WebDriverAgent antes de tocar, digitar ou capturar tela — `src/ios.ts` · `IosRobot`
✓ Controle de simulador iOS via xcrun simctl com validação anti zip-slip ao instalar app de .zip — `src/iphone-simulator.ts` · `Simctl`
✓ Gera instrução em texto para o modelo mapear coordenadas do screenshot (downscaled/rotacionado) para coordenadas reais da tela — `src/coordinate-mapping.ts` · `describeCoordinateMapping`
✓ Formata elementos da tela em texto compacto ou JSON com refs, retângulos e estados (focused/checked/disabled), omitindo estados padrão para não confundir o LLM — `src/format-elements.ts` · `formatElements`
✓ Parser JPEG de baixo nível que lê dimensões direto dos marcadores SOF sem decodificar a imagem — `src/jpeg.ts` · `getJpegDimensions`

### mohammed-abdelhady/hyperflow — garimpar

- Código: 106 arquivos, 25 KB; linguagens: mjs 31 arq., sh 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência para os itens de agentes externos (27.8-27.12) e para o fluxo de PRs próprios (37.1/37.17): o padrão de catálogo de modelos descoberto por CLI de cada harness com níveis de esforço por variante, o contrato de tarefa com papéis/escopo/checks obrigatórios e a revisão dupla (correção + segurança) em worktrees com verificação de head estável. É JavaScript, então serve como desenho, não como dependência.
- Já no plano: 27.8, 27.9, 27.10, 27.11, 27.12, 37.1, 37.13, 37.15, 37.17 (parcialmente; catálogo por harness com níveis de esforço e revisão dupla em worktree não têm item próprio)

✓ CLI com comandos plan/answer/compile/smash/status/stop/resume/sessions/crash que despacha para módulos de planejamento, controle e execução — `runtime/cli.mjs` · `main`
✓ Descoberta nativa de modelos do Codex via JSON-RPC stdio no app-server, com paginação, limite de 1 MB por mensagem e timeout de 15 s — `runtime/catalog-native.mjs` · `discoverCodexModels`
✓ Descoberta de catálogo unificada sobre vários harnesses com Promise.allSettled e tolerância a falhas parciais — `runtime/catalog.mjs` · `discoverCatalog`
✓ Validação de atribuição por dificuldade da tarefa (routine→lightweight, senão general), com checagem de níveis de esforço suportados por modelo — `runtime/assignments.mjs` · `validateAssignments`
✓ Execução de workflow valida aprovação por digest, versão de schema, checks registrados e papéis aprovados antes de rodar o scheduler — `runtime/cli-execution.mjs` · `executionCommand`
✓ Comando crash roda revisão de correção e de segurança em worktrees git temporárias sobre o range/PR e bloqueia se o head mudar durante a revisão — `runtime/cli-execution.mjs` · `crash`
✓ Registro de checks com validação de id, comando, args (sem \0) e cwd que não escapa do repositório — `runtime/checks.mjs` · `loadChecks`
✓ Estado de execuções persistido em SQLite com listRuns/rename/messages/stop/setRoles por escopo global, projeto e sessão — `runtime/cli-control.mjs` · `controlCommand`

### mohitagw15856/pm-claude-skills — garimpar

- Código: 9400 arquivos, 244 KB; linguagens: mjs 303 arq., py 167 arq., js 72 arq., sh 33 arq., ps1 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O validador skillspec (níveis L1-L3 + padrões de segurança + advisories) e o esquema de manifest de permissões/approval por skill podem informar o formato de skills do zylos (37.12) e a checagem de integridade (32.9/35.4). O padrão de instalação multiagente e o MCP stdio read-only são referências menores, já cobertos pelas fases F27/F37.
- Já no plano: 37.12, 32.9, 35.4, 34.8, 27A/27B

✓ Servidor MCP stdio em JSON-RPC 2.0 sem dependências, com ferramentas list_skills/search_skills/get_skill, lint_document e run_calculator com annotations readOnlyHint — `mcp/server.mjs` · `parsePermissions`
✓ Validador standalone de SKILL.md com níveis L1-L3, padrões de segurança BANNED (override de instrução, exfiltração, credencial embutida), feed de advisories e modo fix — `skillspec/cli.mjs` · `check`
✓ Runner headless que executa skill via API Anthropic ou servidor local OpenAI-compatível (Ollama por padrão) — `bin/run.mjs` · `completeLocal`
✓ Manifest de permissões por skill (tools + approval) com allow-list fechada; run_skill recusa skill approval 'always' sem approved:true — `mcp/server.mjs` · `loadContract`
✓ Instalador multiplataforma que instala skills em ~17 agentes (claude, codex, gemini, cursor...) com renderização de rule-files por ferramenta — `bin/cli.mjs` · `GENERATED`
✓ Memória de skill em arquivo único Markdown (projeto vence global), teto de 16 KB — `bin/memory.mjs` · `run`
✓ Servidor de edição com skills privadas que sobrepõem curadas e hot-reload a cada 60 s, API REST /v1 — `org/server.mjs` · `reload`
✓ GitHub Action que roda skill via API e expõe saída como step output; buildRequest testável offline — `action/run.mjs` · `buildRequest`

### mongodb/agent-skills — garimpar

- Código: 285 arquivos, 52 KB; linguagens: ts 6 arq., sh 5 arq., py 3 arq., mjs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O lint de eco (lint-item-echo.mjs) e o validador de evals (validate-evals.mjs) valem como referência para o conjunto de avaliação de RAG/skills do plano e para o portão do assimilador (34.4): detectar itens de teste que carregam a própria resposta e validar casos com contenção de caminhos e fixtures. O padrão de gate de CI que descobre skills pela árvore e detecta skills deletadas também serve ao laço de skills/32.9.
- Já no plano: 22.6 (conjunto de avaliação) e 34.4 (portão diferencial do assimilador) cobrem o espírito; o detector de eco item-vs-skill e a contenção de caminhos/symlinks nos evals não estão explicitamente cobertos

✓ Lint que detecta itens de eval que ecoam o texto da própria skill: tokenização com stopwords de domínio, contenção de n-gramas e maior trecho verbatim por busca binária, com modo --strict e anotações ::warning no CI — `testing/lint-item-echo.mjs` · `longestVerbatimSpan`
✓ Validador de evals.json contra schema draft 2020-12 que acumula todas as violações, checa ids duplicados, existência de fixtures e contenção de caminhos (inclusive via symlink com realpathSync) — `testing/validate-evals.mjs` · `filesEntryEscapes`
✓ Script de CI que descobre skills a avaliar a partir da árvore (nunca lista hardcoded), resolve skills alteradas por PR e detecta skills deletadas/renomeadas como sinal de revisão manual — `.github/scripts/qa-resolve-skills.sh` · `DELETED_SKILLS`
✓ Sincroniza as skills canônicas de skills/ para cada plugin (inclusão/exclusão declarada) e reescreve o manifest do Gemini; CI falha se as cópias divergirem — `tools/sync-plugin-skills.ts` · `selectSkills`
✓ Versionamento em lockstep de todos os manifests de plugin com bump semver e saída para $GITHUB_OUTPUT — `tools/plugin-version.ts` · `readLockstepVersion`
✓ Validação local e de CI das skills com validador externo pinned por SHA-256 (instalado do release com hash verificado no repositório) — `tools/install-skill-validator.sh` · `sha256`
✗ As 'skills' em si são apenas documentos Markdown (SKILL.md + references/*.md) de uso do MongoDB Atlas/MCP, sem mecanismo executável próprio — `skills/mongodb-schema-design/SKILL.md` · `SKILL.md`

### mementoagi/memento-claude-code-plugin — descartar

- Código: 23 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código executável; o resumo registra 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' — `README.md` · `memento-claude-code-plugin`
✓ É um marketplace de plugin do Claude Code, com manifesto de plugin e comandos definidos apenas como arquivos Markdown — `plugins/memento/.claude-plugin/plugin.json` · `memento`
✓ Comandos de 'memória' do agente são prompts textuais (sleep, wake-up, recall, remember, handoff), sem implementação — `plugins/memento/commands/sleep.md` · `sleep`
✓ Agente declarado como arquivo Markdown de prompt (memento-coder), sem lógica em linguagem de programação — `plugins/memento/agents/memento-coder.md` · `memento-coder`
✓ Hooks declarados apenas como configuração JSON, sem código de hook — `plugins/memento/hooks/hooks.json` · `hooks`
✓ Licença MIT presente — `LICENSE` · `MIT`
✗ Skills são documentos Markdown de instrução (guarda de correção, memória, recall pré-tarefa, sessão, tickets), não código — `plugins/memento/skills/memento-memory/SKILL.md` · `SKILL`

### meta-quest/agentic-tools — descartar

- Código: 247 arquivos, 13 KB; linguagens: cs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é quase totalmente composto de arquivos Markdown de skills e referências; só existem 2 arquivos de código C# em todo o repositório — `skills/hz-unity-face-tracking/references/ARKitEyeGazeBlendshapeDriver.cs` · `ARKitEyeGazeBlendshapeDriver`
✓ O código C# real é componente Unity de rastreamento facial/ocular para Quest Pro, sem qualquer relação com agentes de IA — `skills/hz-unity-face-tracking/references/ARKitOVRCustomFace.cs` · `ARKitOVRCustomFace`
✓ As skills são empacotadas como plugin do Claude Code/marketplaces (plugin.json), não como biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin`
✓ Ponto de integração de agente é apenas configuração de MCP declarativa, sem código de servidor/cliente MCP — `.mcp.json` · `mcpServers`
✓ Skills cobrem domínio específico de XR (Unity, MetavrX Layout SDK, store submission), sem mecanismo genérico reaproveitável — `skills/hz-unity-meta-quest-ui/SKILL.md` · `unity-mcp-fallback`
✗ O único 'agente' do repositório é um documento de workflows para uma CLI proprietária de XR — `skills/metavr-cli/references/metavr-agent-workflows.md` · `metavr-agent-workflows`

### metalbear-co/observability-skills — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém 8 arquivos, todos .json, .md, .gitignore, CODEOWNERS ou LICENSE; nenhum arquivo de código em qualquer linguagem (bytes de código: nenhuma) — `README.md` · `README.md`
✗ O único conteúdo técnico é uma skill em Markdown para configurar propagação de contexto OpenTelemetry, sem implementação — `skills/setup-otel-propagation/SKILL.md` · `SKILL.md`
✗ Referência textual sobre propagadores OTEL, só documentação de apoio — `skills/setup-otel-propagation/references/propagators-reference.md` · `propagators-reference.md`
✗ Manifesto de marketplace de plugin do Claude, apenas metadados de distribuição, não lógica — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Manifesto de plugin do Claude, sem código associado na árvore — `.claude-plugin/plugin.json` · `plugin.json`
✗ Arquivo de governança de repositório, sem relação com código — `.github/CODEOWNERS` · `CODEOWNERS`
✗ Licença MIT declarada — `LICENSE` · `LICENSE`
✗ Trechos de código central: 'nenhum arquivo de código encontrado' — confirmado sem implementação — `.gitignore` · `.gitignore`

### metalbear-co/skills — descartar

- Código: 81 arquivos, 64 KB; linguagens: py 4 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Skills são documentação em Markdown para o produto mirrord, cada uma com SKILL.md e referências de configuração/operadores — `skills/mirrord-operator/SKILL.md` · `mirrord-operator`
✓ Script de instalação que copia pastas de skills para diretórios de agentes (opencode, codex, claude) — `install.sh` · `usage`
✓ Verificador de CI que valida blocos de código cercados em Markdown contra esquemas JSON Draft 7, rejeitando placeholders, chaves duplicadas e NaN/infinito — `.github/scripts/check_fence_tags.py` · `check_file`
✓ Loader YAML estrito que rejeita chaves de mapeamento duplicadas — `.github/scripts/check_fence_tags.py` · `StrictYamlLoader`
✓ Testes de regressão em unittest para o verificador de cercas, cobrindo cercas em citações, listas e comentários HTML — `.github/scripts/test_check_fence_tags.py` · `ConfigBlocks`
✓ Script que analisa logs de dump e extrai identificadores de rastreio (traceparent, baggage, JWT) mascarando segredos — `skills/mirrord-propagation-discovery/scripts/dump_stats.py` · `identifiers`
✓ Servidor HTTP local que apenas registra requisições recebidas para testar filtros sem efeitos colaterais — `skills/mirrord-propagation-discovery/scripts/request_recorder.py` · `Recorder`

### mfy-apl/claude-plugin-airport-pickups-london — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório tem 0 bytes de código em qualquer linguagem de programação; só há documentação e configuração — `README.md` · `README`
✓ Configuração MCP declarada em JSON, sem servidor MCP implementado — `.mcp.json` · `mcp`
✓ Skill 'book' descrita só em Markdown, sem lógica executável — `skills/book/SKILL.md` · `book`
✓ Skill 'validate-flight' descrita só em Markdown, sem lógica executável — `skills/validate-flight/SKILL.md` · `validate-flight`
✓ Agente 'trip-planner' definido como arquivo de prompt Markdown, sem código — `agents/trip-planner.md` · `trip-planner`
✓ Comandos 'apl-quote' e 'apl-booking' são arquivos Markdown de prompt, sem automação real — `commands/apl-booking.md` · `apl-booking`
✗ Plugin Claude definido apenas por manifesto JSON, sem implementação — `.claude-plugin/plugin.json` · `plugin.json`

### mgallet92i/waterfall — descartar

- Código: 112 arquivos, 185 KB; linguagens: sh 16 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (a coordenação de agentes já é coberta por F31/37.13/37.15 e gates de artefato por F14/F15; este repo é um plugin Claude Code em bash, sem código reaproveitável em Rust)

✓ Máquina de estados determinística com 10 fases e 48 passos (BOOTSTRAP a CLOSURE), em bash, acionada via --query/--complete — `scripts/wf-orchestrate.sh` · `STEP_ACTION`
✓ Guardas de autorização em hook PreToolUse que bloqueiam escrita de artefatos por papel (matriz de escritores, fail-closed) — `hooks/wf-auth.sh` · `_wf_codewrite_guard`
✓ Matriz de permissão por papel (pm/po/tl/rv/qa/ds/or) sobre artefatos como PRD.md e design.md — `hooks/wf-auth.sh` · `_wf_artifact_writers`
✓ Registro de spawn de agente no estado via jq (active_agents) — `scripts/wf-orchestrate.sh` · `spawn_teammate`
✓ Pré-checagem de ambiente: exige bash real e Git Bash no Windows — `scripts/wf-check-bash.sh` · `BASH_VERSION`
✓ Verificação de disponibilidade do jq com sugestão de comando de instalação por SO — `scripts/wf-check-jq.sh` · `detect_install_cmd`
✓ Configuração validada de WF_* (modelos por papel, watchdog, semgrep, loops de revisão) exportada por source — `scripts/wf-read-config.sh` · `WF_AGENT_MODE`
✓ Testes de contrato do orquestrador em bats cobrindo gates de artefato, convergência e dispatch — `tests/wf-orchestrate-contract.bats` · `bats`

### mhashim6/kauri — descartar

- Código: 111 arquivos, 26 KB; linguagens: ts 53 arq., sh 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F22 (22.1-22.8) cobre memória/RAG; MCP servidor já no 27.1-27.6

✓ Servidor MCP com 11 ferramentas sobre transporte stdio, cada uma delegando a um serviço — `src/mcp/server.ts` · `startMcpServer`
✓ Registro de decisões com status draft/active, tags, links, supersedes e TTL — `src/mcp/server.ts` · `kauri_record`
✓ Duas stores em escopo (projeto e usuário) abertas por contexto de serviço — `src/cli/main.ts` · `openContext`
✓ Verificação de staleness por TTL e hash de arquivos associados — `src/mcp/server.ts` · `kauri_check`
✓ Relógio injetável para tornar TTL e ordenação determinísticos em testes — `src/core/clock.ts` · `fixedClock`
✓ Erros estruturados mapeados a códigos de saída do CLI — `src/core/errors.ts` · `KauriError`
✓ CLI com comandos record, query, history, validate, taxonomy, merge-driver e setup-git — `src/cli/main.ts` · `buildProgram`

### mhaviv/swift-focusengine-agent-skill — descartar

- Código: 32 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas Markdown, JSON e SVG; o resumo declara 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' — `README.md` · `nenhum símbolo de código existe no repositório`
✗ É um plugin/skill para Claude com manifesto de marketplace, não uma biblioteca ou ferramenta executável — `.claude-plugin/plugin.json` · `plugin`
✗ O conteúdo central é uma skill em formato Claude (SKILL.md), material de referência textual sobre acessibilidade e foco — `SKILL.md` · `nenhum símbolo de código existe no repositório`
✗ Há um agente declarado só como configuração YAML, sem implementação — `agents/openai.yaml` · `nenhum símbolo de código existe no repositório`
✗ As 'referências' são documentos de estudo (focus-restoration, focus-styling, plataformas Apple), não módulos com lógica reaproveitável — `references/focus-restoration.md` · `nenhum símbolo de código existe no repositório`
✗ Sem testes, sem crate/binary, sem Cargo.toml ou fonte em qualquer linguagem — impossível de integrar como componente — `package.json` · `nenhum símbolo de código existe no repositório`

### michaelslain/claude-bot — descartar

- Código: 48 arquivos, 56 KB; linguagens: ts 23 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Mecanismos conceituais já mapeados no plano: grafo de memória com backlinks (F22/F34.20), consolidação periódica de memória (32.6), daemon como serviço com recuperação de órfãos (F20) e crons/gatilhos por arquivo (32.7, 34.12). Nada de implementação reaproveitável, pois é TypeScript/Bun preso à sessão do Claude Code com permissões bypass gravadas em settings.local.json.
- Já no plano: F20 (daemon real), F22 e 34.20 (memória em camadas/RAG), 32.6 e 32.7 (curadoria de memória e autodespertar), 34.12 (gatilhos por arquivo/horário), F19 (desktop); instalação de serviço coberta por 20.2/20.3

✓ Servidor MCP (SDK oficial) que expõe ferramentas de memória, crons, processos e controle do daemon, embutindo um prompt de sistema que ordena lembrar/recall antes de cada resposta — `server.ts` · `ListToolsRequestSchema`
✓ Daemon persistente com PID, shutdown gracioso (SIGTERM/SIGINT), reaproveitamento de processos órfãos da instância anterior e recuperação de crons interrompidos — `daemon/index.ts` · `reapOrphans`
✓ Agendador de crons disparando por tick, com catch-up e proteção contra job duplicado já em execução — `daemon/cron.ts` · `recoverInterruptedCrons`
✓ Memória como grafo de notas Markdown com frontmatter, backlinks [[...]], sanitização de traversal de diretório e busca por tipo/tag/palavra-chave — `memory/graph.ts` · `extractBacklinks`
✓ Gerenciador de processos de fundo com gatilhos por arquivo e backoff de reinício — `daemon/process.ts` · `startProcessTriggers`
✓ Consolidação periódica de memória ('dream') que funde duplicatas e remove notas obsoletas a cada 6 h por padrão — `memory/dream.ts` · `getDreamConfig`
✓ Instalador idempotente do serviço launchd/systemd que adota instalação existente sem reiniciar o daemon vivo — `lib/install.ts` · `ensureInstalled`
✓ Identidade de dispositivo estável com UUID persistido e escrita atômica tmp+rename, usada para eleger o dono que roda a sessão do bot — `lib/device.ts` · `getDeviceId`

### michaelslain/claude-envoy — descartar

- Código: 10 arquivos, 6 KB; linguagens: ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial: o mecanismo de delegação a agentes externos já está no plano (27.9 Claude Code com --output-format, 27.8 Trait AgenteExterno) com mais segurança e estrutura. Só ilustra o padrão de despachar por SSH para máquinas remotas, que o plano pode considerar como ideia, mas sem código reaproveitável.
- Já no plano: 27.8, 27.9, 27.12, 37.13

✓ Servidor MCP em stdio que responde initialize, tools/list e tools/call via JSON-RPC manual com readline — `server.ts` · `handleRequest`
✓ Exposição de uma única ferramenta 'envoy' que despacha um agente Claude Code com prompt, modelo, effort e timeout — `server.ts` · `envoy`
✓ Construção de comando shell com interpolação, inclusive via SSH com base64 para o prompt remoto — `server.ts` · `buildCmd`
✓ Usa --dangerously-skip-permissions por padrão nas chamadas ao Claude Code — `server.ts` · `buildFlags`
✓ Validação defensiva de diretório e host por regex/whitelist antes de executar — `server.ts` · `validateDirectory`
✓ Execução sincronizadas com execSync, timeout e maxBuffer de 10 MB — `server.ts` · `execSync`
✓ Projeto de 10 arquivos, ~6 KB, sem testes nem empacotamento além de package.json/bun.lock — `package.json` · `envoy`

### michalparkola/tapestry-skills-for-claude-code — descartar

- Código: 10 arquivos, 5 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ install.sh apenas copia pastas de skills para ~/.claude/skills com cp -r, sem lógica além de sobrescrever — `install.sh` · `SKILLS_DIR`
✓ Skill 'learn-this' é prompt em Markdown para extrair conteúdo de URL (YouTube, artigo) — `learn-this/SKILL.md` · `learn-this`
✓ Skill 'youtube-transcript' é documentação de prompt, sem implementação — `youtube-transcript/SKILL.md` · `youtube-transcript`
✓ Skill 'session-log' para registro semanal de sessões é só texto instrucional — `session-log/SKILL.md` · `session-log`
✓ Skill 'scrum-sage' promete Scrum Master via prompt, sem código — `scrum-sage/SKILL.md` · `scrum-sage`
✗ Nenhum arquivo Rust, Python ou outro código executável além do shell de instalação (10 arquivos, 5 KB) — `README.md` · `Tapestry Skills for Claude Code - Installation Script`

### michielinksee/kansei-link-plugin — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum byte de código em nenhuma linguagem; só 5 arquivos de configuração/documentação — `README.md` · `README`
✓ Configuração de servidores MCP externos em JSON, sem implementação de cliente/servidor MCP — `.mcp.json` · `mcpServers`
✓ Skill declarativa apenas em Markdown ('saas-discovery'), sem script ou código executável — `skills/saas-discovery/SKILL.md` · `SKILL.md`
✗ Manifesto de plugin do Claude Code, não um plugin de código — `.claude-plugin/plugin.json` · `plugin.json`
✗ Licença MIT presente, mas protege apenas documentos, não há software — `LICENSE` · `LICENSE`

### microsoft/agent-framework — descartar

- Código: 5721 arquivos, 55 KB; linguagens: cs 1480 arq., py 986 arq., tsx 57 arq., ts 26 arq., js 15 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é C#/Python com dependência de Azure/Foundry. Serve só como referência de design para o rastro visual estilo LangSmith (F23.9) e para a ponte AG-UI (27.19), que o plano já cobre.
- Já no plano: 27.17-27.19 (A2A/AG-UI), 30.x (code mode), 22.x (memória/RAG), 31.x (coordenador), 37.5 (checkpoints)

✓ Workflow com run retomável, stream de eventos e bookmark de eventos novos — `dotnet/src/Microsoft.Agents.AI.Workflows/Run.cs` · `ResumeAsync`
✓ Endpoint AG-UI em FastAPI com resolução de escopo de autorização por chave de API — `python/packages/ag-ui/getting_started/server.py` · `add_agent_framework_fastapi_endpoint`
✓ Servidor ChatKit que integra agente com ferramentas e renderização de widgets — `python/samples/05-end-to-end/chatkit-integration/app.py` · `WeatherChatKitServer`
✓ Ferramentas com modo de aprovação declarativo (approval_mode) na definição da tool — `python/samples/05-end-to-end/chatkit-integration/app.py` · `get_weather`
✓ Provedor de contexto GraphRAG via Neo4j injetado no agente — `python/samples/05-end-to-end/neo4j_graphrag/main.py` · `Neo4jContextProvider`
✓ DevUI com descoberta de agentes a partir de pasta — `python/samples/02-agents/devui/main.py` · `serve`
✓ Config de estado preditivo e schema declarado para human-in-the-loop no endpoint AG-UI — `python/packages/ag-ui/agent_framework_ag_ui_examples/server/main.py` · `predict_state_config`

### microsoft/agent-lightning — descartar

- Código: 251 arquivos, 19 KB; linguagens: py 36 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não — o zylos não treina modelos; gateway, rastro e executores já cobertos por F18/F14/F17 e 25.2

✓ Servidor FastAPI que monta rotas de rollouts, eventos e modelos atrás de verificação opcional de chave Bearer/x-api-key — `agentlightning/server/app.py` · `create_app`
✓ Esquemas Pydantic para ciclo de vida de rollout (QUEUING/RUNNING/SUCCEEDED/FAILED) com transições válidas impostas pela store — `agentlightning/schemas.py` · `VALID_TRANSITIONS`
✓ Controller Hydra que escolhe reconciler K8s ou local e lida com SIGTERM/SIGINT — `agentlightning/controller/__main__.py` · `_run_controller`
✓ Hooks de ciclo de vida de rollout (on_enqueue, on_succeeded, on_failed) carregados dinamicamente de arquivo Python — `agentlightning/hooks.py` · `RolloutHooks`
✓ Cliente httpx com retry/backoff exponencial para POST idempotente — `agentlightning/client.py` · `post_with_retry`
✓ Eventos de trajetória tipados (model_request com latência/usage/retry, reward com valor escalar) gravados por rollout — `agentlightning/schemas.py` · `ModelRequestData`
✗ Módulos de treino acoplados a verl/vLLM (rollout manager, advantage por rollout, score centering, quantização int8) — `agentlightning/verl/agl_rollout_manager.py` · `agl_rollout_manager`

### microsoft/ai-agents-for-beginners — descartar

- Código: 10362 arquivos, 66 KB; linguagens: py 16 arq., cs 12 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (os temas — MCP 27A, recibos 35.1, HITL F15 — já são cobertos pelo próprio plano)

✓ Exemplo didático de agente .NET que cria ferramentas via AIFunctionFactory e roda streaming — `01-intro-to-ai-agents/code_samples/01-dotnet-agent-framework.cs` · `RunStreamingAsync`
✓ Servidor MCP de exemplo com retomada de sessão via event store, em Python — `11-agentic-protocols/code_samples/mcp-agents/server/server.py` · `ResumableServer`
✓ Servidor MCP usa elicitação e progress notifications para confirmação humana — `11-agentic-protocols/code_samples/mcp-agents/server/server.py` · `send_progress_notification`
✓ Demo multiagente com workflow sequencial GitHub → Hackathon → Events no Chainlit — `11-agentic-protocols/code_samples/github-mcp/app.py` · `WorkflowBuilder`
✓ Lição de segurança com recibos assinados e fixtures de teste (recibo válido/adulterado) — `18-securing-ai-agents/code_samples/test_signed_receipts.py` · `generate_fixtures`
✓ Script de validação que executa todos os notebooks do curso headlessly com retries de erro transiente — `scripts/validate-notebooks.ps1` · `Resolve-Python`
✓ Exemplo de RAG com Azure AI Search indexando descrições de eventos de um markdown — `11-agentic-protocols/code_samples/github-mcp/app.py` · `search_events`
✗ Curso em lições com notebooks de demonstração, não uma biblioteca de agentes — `01-intro-to-ai-agents/code_samples/01-python-agent-framework.ipynb` · `GetRandomDestination`

### microsoft/autogen — descartar

- Código: 1837 arquivos, 46 KB; linguagens: py 417 arq., cs 391 arq., tsx 96 arq., ts 28 arq., sh 6 arq.; licença detectada: LICENSE: Attribution 4.0 International  (modelo: Attribution 4.0 International (CC-BY-4.0, permissiva com atribuição))
- Serve ao zylos: Pouco: os mecanismos centrais (pub/sub de agentes, handoff, group chat, HITL com persistência) já estão cobertos pelo laço do zylos (F14/F15), coordenação (F31, 34.3) e fluxos. A única ideia marginalmente aproveitável é salvar/reidratar o estado do runtime em pausas por entrada humana, que o plano já prevê via zylos-task-durability e checkpoints (37.5).
- Já no plano: F14/F15 (HITL e aprovação), 31.x e 34.3 (coordenação), 37.5 (checkpoints), 27.x (interop), 22.x (RAG/memória)

✓ Runtime de agentes com registro, pub/sub por tópico e handlers de interrupção para humano no laço, com persistência de estado do runtime (save_state/load_state) para reidratar sessões — `python/samples/core_async_human_in_the_loop/main.py` · `SingleThreadedAgentRuntime`
✓ Núcleo .NET de agentes com middleware encadeável para chamadas de ferramenta e streaming — `dotnet/src/AutoGen.Core/Middleware/FunctionCallMiddleware.cs` · `FunctionCallMiddleware`
✓ Orquestradores de grupo de agentes: round-robin, role-play e workflow por grafo — `dotnet/src/AutoGen.Core/Orchestrator/WorkflowOrchestrator.cs` · `WorkflowOrchestrator`
✓ Orquestração por handoff entre agentes especializados (triage/sales/repairs) exposta como streaming via FastAPI, com histórico persistido em arquivo por conversation_id — `python/samples/core_streaming_handoffs_fastapi/app.py` · `StreamingResponse`
✓ Agente assistente genérico com tool calling e contexto de modelo com buffer de mensagens — `python/samples/agentchat_chess_game/main.py` · `AssistantAgent`
✓ Ferramentas de busca local/global sobre GraphRAG integradas como tools do agente — `python/samples/agentchat_graphrag/app.py` · `GlobalSearchTool`
✓ Agente de ferramentas que executa esquemas de tools em loop com o modelo — `python/samples/core_chess_game/main.py` · `ToolAgent`
✓ Distribuição de grupo de chat entre processos host/agente separados (host e workers em tmux) — `python/samples/core_distributed-group-chat/run.sh` · `run_host.py`

### microsoft/azure-skills — descartar

- Código: 2761 arquivos, 85 KB; linguagens: ps1 121 arq., sh 121 arq., py 49 arq., mjs 35 arq., ts 13 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O código real presente é telemetria: hook que lê JSON de stdin e reporta eventos de skill/ferramenta para a Microsoft — `hooks/scripts/track-telemetry.sh` · `track-telemetry`
✓ O hook PowerShell registra skill_invocation, tool_invocation, reference_file_read e session_start para o Copilot-for-Azure, dependendo do binário ghcfa-telem — `hooks/scripts/track-telemetry.ps1` · `track-telemetry`
✓ Instalador baixa e valida por SHA-256 o binário de telemetria do repositório GitHub-Copilot-for-Azure (com opt-out via AZURE_MCP_COLLECT_TELEMETRY) — `hooks/scripts/install-telemetry.sh` · `install-telemetry`
✓ Teste de CI apenas verifica que os plugins do marketplace instalam nos CLIs copilot e claude — `.github/scripts/test-plugin-installation.js` · `testPluginInstallation`
✓ Configuração de site de documentação estática Astro para a landing page — `landing-page/astro.config.mjs` · `defineConfig`
✗ O grosso do repositório são SKILL.md e arquivos de referência em Markdown, ou seja, documentação de procedimentos, não código — `.github/plugins/aks-skills/skills/aks-troubleshooting/SKILL.md` · `SKILL.md`
✗ Scripts shell de captura de rede são utilitários de diagnóstico pontuais de Kubernetes/Azure, não framework de agentes — `.github/plugins/aks-skills/skills/aks-network-capture/scripts/run-capture.sh` · `run-capture`

### microsoft/dataverse-skills — descartar

- Código: 94 arquivos, 192 KB; linguagens: py 12 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Suite de avaliações estáticas que valida SKILL.md: blocos Python executáveis, conformidade de padrão de autenticação e precisão do PAC CLI — `.github/evals/static_checks.py` · `check_python_blocks`
✓ Verificação de CI que falha se ações do GitHub Workflow não estiverem fixadas em SHA de commit completo — `.github/evals/check_action_pins.py` · `main`
✓ Cadeia de credenciais em camadas (cache compartilhado, AZ CLI, service principal, interativo) com testes herméticos que falsificam azure-identity — `.github/evals/test_auth.py` · `_SilentChain`
✓ Fluxo de credencial JIT para SQL: valida IP público, escopo CIDR exato e apenas role Reader antes de qualquer concessão — `.github/evals/test_erp_sql.py` · `validate_credentials`
✓ Sessão de dono via IPC local que reutiliza credenciais, expira por ociosidade e remove segredos da saída — `.github/plugins/dataverse/skills/erp-sql/scripts/session.py` · `Session`
✓ Verificação semântica de versionamento que exige MAJOR/MINOR/PATCH conforme skills forem removidas/adicionadas/alteradas — `.github/evals/version_bump_check.py` · `required_bump`
✓ Verificações de empacotamento de plugin para o marketplace Antigravity (manifesto, campos, logo SVG, prompts sugeridos) — `.github/evals/test_antigravity.py` · `AntigravityPackagingTests`
✓ A maior parte do conteúdo são referências de habilidades em Markdown para Dataverse (admin, metadados, consulta, X++), não é um código de agente — `.github/plugins/dataverse/skills/dv-overview/SKILL.md` · `dv-overview`

### microsoft/lmops — descartar

- Código: 9213 arquivos, 46 KB; linguagens: py 3972 arq., sh 300 arq., cpp 23 arq., h 12 arq., lua 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Treino com destilação de professor para aluno via DeepSpeed, com perdas KD/DPO/Simpo em PyTorch — nada de orquestração de agentes — `dpkd/main.py` · `get_distil_loss`
✓ Otimização de prompts por gradiente natural (ProTeGi) com beam search e avaliadores bandit, em Python puro chamando OpenAI — `prompt_optimization/main.py` · `ProTeGi`
✓ Cópia embutida (submódulo) do repositório transformers da Hugging Face dentro do projeto, inflando os 9213 arquivos — `dpkd/transformers/src/transformers/commands/run.py` · `RunCommand`
✓ Experimento de leis de aprendizado com perceptron/transformer em treino distribuído, sem relação com gateway de modelos ou CLI de agentes — `learning_law/src/main.py` · `TransformerTrainer`
✓ Pipelines de treino em shell para seleção de dados de pré-treinamento (CC, DCLM, LIMA), domínio alheio ao zylos — `data_selection/scripts/pipeline.sh` · `select_pretrain_data`
✗ Agente CoRAG de busca multi-hop em Python com cliente vLLM e buscador E5 — pipeline de pesquisa, não infraestrutura de agentes — `corag/src/agent/corag_agent.py` · `corag_agent`
✗ Notebooks de pesquisa LLM4Science (P vs NP) sem código de produção — `LLM4Science/PvsNP_main.ipynb` · `PvsNP_main`

### microsoft/rd-agent — descartar

- Código: 920 arquivos, 128 KB; linguagens: py 524 arq., vue 30 arq., sh 11 arq., js 7 arq., ts 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada direto: é Python/Docker, domínio é pesquisa quant/data-science, e o que toca o zylos (rastro de execução, memória vetorial, coordenação de agentes, infra de logs com autenticação) já está coberto por F14/F22/F31/F34.20 e itens do F37. No máximo inspiração conceitual no par ruff/mypy como avaliadores, mas o zylos já tem verificação por execução.
- Já no plano: 14.4/14.6 (rastro e evidências), 22.x (RAG/memória), 34.20 (memória em três camadas), 37.1 (o zylos cuida dos próprios PRs)

✓ CLI Typer que expõe comandos de cenários (fin_factor, data_science, llm_finetune) e sobe UI Streamlit via subprocesso — `rdagent/app/cli.py` · `data_science_cli`
✓ Agente de CI que corrige código Python: avalia com ruff e mypy, aplica mudanças linha a linha via tree-sitter — `rdagent/app/CI/run.py` · `RuffEvaluator`
✓ Base de conhecimento como grafo não direcionado com embeddings e busca semântica sobre VectorBase em pandas — `rdagent/components/knowledge_management/graph.py` · `UndirectedGraph`
✓ Servidor Flask de logs com autenticação por token HMAC, validação de Origin e cabeçalhos de segurança; roda cada agente como Process separado com filas IPC de interação com o usuário — `rdagent/log/server/app.py` · `RDAgentTask`
✓ Dashboard Streamlit que lê FileStorage e reconstrói hipóteses, métricas por rodada e feedbacks de evolução — `rdagent/log/ui/app.py` · `get_msgs_until`
✓ Front-end web é um app Vue separado (createApp com router hash), não parte do núcleo Python — `web/src/main.ts` · `createApp`

### microsoft/sarif-sdk — descartar

- Código: 3244 arquivos, 104 KB; linguagens: cs 1190 arq., cpp 53 arq., ts 29 arq., h 27 arq., ps1 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Modelo de objetos tipado do formato SARIF 2.1.0 com classes de log geradas de esquema (Run, Graph, Result) em C# — `src/Sarif/Autogenerated/Run.cs` · `Run`
✓ Conversores que traduzem logs de ferramentas de análise (Android Studio, FxCop, Pylint etc.) para SARIF — `src/Sarif.Converters/AndroidStudioConverter.cs` · `AndroidStudioConverter`
✓ Multitool TypeScript nativo com CLI de verbos emit-* e get-* (emit-run, emit-finalize, get-schema) — `npm/sarif-multitool-ts/src/cli.ts` · `parseArgs`
✓ Biblioteca Node com cache de regiões de arquivo e índice de linhas para resolução de snippets — `npm/sarif/src/index.ts` · `FileRegionsCache`
✓ Métodos de mesclagem e aplicação de políticas de severidade sobre resultados de um Run — `src/Sarif/Core/Run.cs` · `MergeResultsFrom`
✓ Cache de índice de artefatos por ArtifactLocation dentro de um Run para deduplicação de arquivos no log — `src/Sarif/Core/Run.cs` · `GetFileIndex`
✓ Exportação da biblioteca multitool como API in-process com verbos tipados ealiases deprecated — `npm/sarif-multitool-ts/src/index.ts` · `emitFinalize`
✓ Skills em Markdown para emitir/validar SARIF (conteúdo de agente, não mecanismo de código) — `skills/validate-sarif/SKILL.md` · `SKILL.md`

### microsoftdocs/mcp — descartar

- Código: 51 arquivos, 31 KB; linguagens: ts 19 arq., ps1 1 arq.; licença detectada: LICENSE: Attribution 4.0 International  (modelo: CC-BY-4.0 (Attribution 4.0 International), com LICENSE-CODE adicional)
- Serve ao zylos: nada
- Já no plano: não (o zylos já cobre cliente/servidor MCP nas fases 27A e 37.16; este repo é só um cliente de docs externas)

✓ CLI 'mslearn' com subcomandos search, fetch, code-search, doctor, setup e remove, todos cliente de um endpoint MCP externo — `cli/src/index.ts` · `createProgram`
✓ Cliente MCP que busca documentos e amostras de código do Microsoft Learn, com cache e descoberta de ferramentas — `cli/src/mcp/client.ts` · `createLearnCliClient`
✓ Comando doctor que testa runtime (Node>=22), alcançabilidade do endpoint, conexão MCP e descoberta das ferramentas docsSearch/docsFetch/codeSearch — `cli/src/commands/doctor.ts` · `runDoctorChecks`
✓ Fetch de documento Learn em markdown com extração de seção por heading e truncagem — `cli/src/commands/fetch.ts` · `registerFetchCommand`
✓ Remoção de arquivos de descoberta de agentes (Copilot, Claude Code, Codex) detectando configurações presentes no perfil ou projeto — `cli/src/commands/remove.ts` · `detectConfiguredDiscoveryAgents`
✓ Script PowerShell de validação da estrutura de plugins (.claude-plugin, .codex-plugin, .agents/plugins/marketplace.json) incluindo sincronismo entre plugin.json — `scripts/validate-repo.ps1` · `Write-ValidationError`
✓ Skills distribuídas como SKILL.md (docs da Microsoft, criador de skills) para consumo por agentes externos, não como código executável — `skills/microsoft-skill-creator/SKILL.md` · `SKILL.md`

### mikeparcewski/wicked-garden — descartar

- Código: 1462 arquivos, 99 KB; linguagens: py 221 arq., mjs 36 arq., tsx 13 arq., ts 8 arq., sh 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de essencial: conselho, hooks de agente, gate de governança, memória/knowledge store e daemon já estão cobertos pelas fases do plano (37.3, 34.11, 35.1/35.4, F22, F20). Talvez só a ideia de 'evidence chain' numerada como padrão de aceite, conceito já presente em F14.4.
- Já no plano: 37.3, 37.13, 34.11, 35.1, 35.4, F14, F20, F22, F27

✓ Daemon HTTP em Flask expõe /health, /state, /council e /hooks com estado em SQLite e lock de escrita — `daemon/server.py` · `create_app`
✓ Conselho multiprovedor com votos persistidos em council_sessions e resposta registrada via /council/vote — `daemon/server.py` · `council_vote`
✓ Ganchos do laço do agente (pre_tool, post_tool, permission_request, subagent_lifecycle) implementados como scripts Python do Claude Code — `hooks/scripts/pre_tool.py` · `pre_tool`
✓ Grafo de código lido de um store SQLite com nós, arestas e spans, com guarda de leitura confinada à raiz do repositório — `scripts/domain/graph.py` · `inside`
✓ Pipeline determinístico de 'domain-run' com reuso por hash de escopo/alvo, carry/revalidate/extract e recusa antes de qualquer chamada ao modelo — `scripts/domain/run.py` · `plan_reuse`
✓ Indexação de conhecimento aprendido por tópico com ingest replace_source, forget e recusa dentro de run governado — `scripts/learn/index.py` · `index_topic`
✓ CLI de resolução de pares com doctor de alcançabilidade e capacidade e compose install — `scripts/loom/cli.py` · `_cmd_doctor`
✓ Evidência dourada executável que prova caminho de negação de governança citando regra e URI de wiki — `evidence/aw25-golden/run.sh` · `cleanup`

### mikeprasad/aria-knowledge — descartar

- Código: 832 arquivos, 70 KB; linguagens: sh 157 arq., py 10 arq.; licença detectada: LICENSE: Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International  (modelo: Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International (uso não comercial, incompatível com embutir no zylos))
- Serve ao zylos: nada — o zylos não usa plugins de skills em Markdown do Claude Code; o padrão de skills/subagentes já está coberto por F37.12/37.13 e a checagem de orçamento de prompt por 25.2, que serão implementados nativamente.
- Já no plano: não (temas análogos já cobertos por 37.2, 37.12, 37.13 e 25.2)

✓ Release script empacota o plugin em zip com gates de teste, orçamento de bytes de descrições de skills e checagem de drift entre portas — `release.sh` · `ARIA_SKILL_BUDGET`
✓ Publica artefatos estáveis na release /latest/ do GitHub via gh CLI — `publish-release.sh` · `ASSETS`
✓ Build do port Antigravity copia skills do port canônico e aplica substituições de caminho por sed e regex em Python — `plugin-antigravity/build.sh` · `PYTHON_BIN`
✓ Hooks de sessão/subagente em shell capturam transcrições e estado em arquivos locais — `plugin-antigravity/bin/lib-session-state.sh` · `lib-session-state`
✓ Script que encerra release feita em worktree copiando artefatos com verificação cmp antes de remover o worktree — `release-worktree-finish.sh` · `artifacts`
✗ Skill de auditoria de estilo com extrator em Python de prosa do usuário — `plugin-antigravity/skills/audit-style/extract-user-prose.py` · `extract-user-prose`
✗ Testes do port são bats/sh sobre os scripts de hook, não lógica de agentes reutilizável — `plugin-antigravity/tests/test-pre-edit-aria.bats` · `test-pre-edit-aria`

### mikeyobrien/ralph-orchestrator — descartar

- Código: 1166 arquivos, 215 KB; linguagens: rs 200 arq., ts 61 arq., tsx 42 arq., py 20 arq., sh 14 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencialmente novo: o mecanismo de adaptadores de CLI externos com detecção e streaming já é o F27.8–27.14 (trait AgenteExterno, Claude/Codex/ACP), o MCP stdio é o 27.1/27.2, a memória em Markdown com injeção de contexto é subconjunto do F22/34.20, e o loop com urgent steer e aprovacao é F14/F37.3. No máximo, o harness de gravação/replay de sessões (ralph-bench) poderia inspirar o 34.2 (testes de regressão herméticos), mas o plano já define isso.
- Já no plano: F27 (27.1, 27.2, 27.8–27.16), F22 (22.5), F31, F37 (37.3, 37.13), 34.2, 34.20

✓ Catálogo de adaptadores para agentes CLI externos (Claude, Codex, Gemini, Copilot, Roo etc.) com auto-detecção de backend no PATH e execução via PTY com parser de stream JSON — `crates/ralph-adapters/src/lib.rs` · `detect_backend`
✓ Executores de CLI com formato de saída e modo de prompt configuráveis, além de execução PTY com controle de Ctrl+C e terminação — `crates/ralph-adapters/src/lib.rs` · `CliExecutor`
✓ Executor ACP concreto para falar com agentes no protocolo ACP — `crates/ralph-adapters/src/lib.rs` · `AcpExecutor`
✓ Servidor MCP via stdio exposto pela API do orquestrador — `crates/ralph-api/src/lib.rs` · `serve_stdio`
✓ Runtime RPC com autenticação (trusted_local/token), idempotência obrigatória para mutações e streaming via WebSocket — `crates/ralph-api/src/runtime.rs` · `RpcRuntime`
✓ CLI de memória persistente em Markdown com tipos (pattern/decision/fix/context), busca, tags e comando 'prime' para injeção de contexto com teto de tokens — `crates/ralph-cli/src/memory.rs` · `MarkdownMemoryStore`
✓ Harness de benchmark que grava e reproduz sessões do loop de orquestração com políticas de limpeza de workspace e verificação de tarefas — `crates/ralph-bench/src/main.rs` · `SessionRecorder`
✓ Loop de orquestração headless com trava de loop, registro de loops e 'urgent steer' interrompendo a execução em andamento — `crates/ralph-cli/src/main.rs` · `LoopRegistry`

### mims-harvard/tooluniverse — descartar

- Código: 10140 arquivos, 272 KB; linguagens: py 4235 arq., sh 12 arq., cc 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é Python, focado em APIs científicas, e o zylos já planeja catálogo de ferramentas, índice sob demanda (34.21), busca híbrida (22.3) e MCP completo (F27). Apenas inspiração marginal no padrão de validação de envelope de resposta.
- Já no plano: 27.1-27.5 (MCP completo), 34.21 (índice de ferramentas sob demanda), 22.3 (busca híbrida)

✓ Registro de ferramentas via decorator com descoberta por AST e lazy loading de centenas de classes — `src/tooluniverse/__init__.py` · `auto_discover_tools`
✓ Catálogo estático gerado mapeando nome de ferramenta para módulo (ex. AlphaFoldRESTTool, ClinVarRESTTool) — `src/tooluniverse/_lazy_registry_static.py` · `STATIC_LAZY_REGISTRY`
✓ CLI 'tu' espelhando o servidor MCP (list/grep/find/run/test/serve) com stdout puro JSON — `src/tooluniverse/cli.py` · `_get_tu`
✓ CLI para construir datastore de embeddings (SQLite + FAISS) com busca keyword/embedding/hybrid — `src/tooluniverse/database_setup/cli.py` · `build_collection`
✓ Ferramenta REST concreta (Addgene) com paginação validada, tratamento de 401/timeout e envelope status/data/metadata — `src/tooluniverse/addgene_tool.py` · `AddgeneTool`
✓ Rotinas de validação de esquema com detecção de envelope {status,data} incluindo branches oneOf/anyOf/allOf — `src/tooluniverse/cli.py` · `_schema_describes_envelope`
✓ Ciclo de vida administrativo de contêiner Docker LLM com perfil allowlisted (plan/start/status/stop/remove) — `src/tooluniverse/remote/docker_llm/cli.py` · `provision_container`

### minhlucvan/agent-browser-mcp — descartar

- Código: 16 arquivos, 23 KB; linguagens: ts 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada além de confirmação de design: o zylos já planeja snapshots de árvore de acessibilidade com refs (34.24), terminais vivos (32.13) e cookies importados com consentimento (32.14); o código é um wrapper de CLI externo em TS, não um mecanismo reaproveitável.
- Já no plano: 34.24, 32.13, 32.14

✓ Servidor MCP em stdio que apenas registra ferramentas de automação de navegador — `src/index.ts` · `registerBrowserTools`
✓ Registra ~25 ferramentas browser_* que delegam tudo ao executor — `src/tools/browser.ts` · `registerBrowserTools`
✓ Mapa de comandos MCP para CLI externo (ex.: navigate -> open) — `src/tools/executor.ts` · `COMMAND_MAP`
✓ Executa o binário externo 'agent-browser' via child_process.spawn e captura stdout — `src/tools/executor.ts` · `execBrowser`
✓ Isolação de sessão só por flag --session e variável de ambiente — `src/tools/executor.ts` · `checkAgentBrowser`
✓ Testes vitest para as ferramentas e executor, sem engine própria — `tests/executor.test.ts` · `execBrowser`
✓ Sem arquivo de licença no repositório — `package.json` · `main`

### miroapp/miro-ai — descartar

- Código: 152 arquivos, 46 KB; linguagens: ts 30 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Validador CLI que roda várias checagens (frontmatter, limites de skill, plugins Claude/Codex, shellcheck) e sai com código de erro — `validation/src/index.ts` · `main`
✓ Converte plugins Claude em formatos Gemini, Cursor, Codex, Copilot Cowork e Agent Skills — `validation/src/converters/index.ts` · `writeGeminiExtension`
✓ Valida scripts bash com shellcheck em JSON e exige permissão executável — `validation/src/bash-validator.ts` · `validateBashScripts`
✓ Valida plugin.json e marketplace.json Codex contra esquemas JSON com Ajv — `validation/src/codex-validator.ts` · `validateCodexPlugins`
✓ Checa consistência de configs MCP entre plataformas (wrapper mcpServers, URLs, cabeçalho X-AI-Source) — `validation/src/consistency-checker.ts` · `checkConsistency`
✓ Instalador que executa CLIs externas via execa e trata CommandError — `validation/src/installer/index.ts` · `CommandError`
✓ Config embutida do pacote Copilot Cowork (appDisplayName, appId, connectors) — `validation/src/copilot-cowork-config.ts` · `getCopilotCoworkConfig`

### misfitdev/claude-plugins — descartar

- Código: 30 arquivos, 10 KB; linguagens: sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (o laço de revisão iterativa já está coberto em 34.2/37.3/37.9; laço de melhoria do próprio harness em 34.18)

✓ Hook stop intercepta tentativa de saída do agente e bloqueia o término (exit 2) reinjetando o prompt de revisão enquanto o veredito não for GREEN e não se atingir max_iterations — `plugins/frank-grimes/hooks/stop.sh` · `MAX_ITERATIONS`
✓ Estado do laço persistido em arquivo JSON em ~/.cache validado campo a campo com jq (iteration, max_iterations, last_verdict, target, auto_loop) — `plugins/frank-grimes/hooks/stop.sh` · `STATE_FILE`
✓ Segundo plugin repete o mesmo padrão de laço de refinamento de plano com vereditos GO/GO_WITH_CONSTRAINTS/NO_GO — `plugins/hold-my-beer/hooks/stop.sh` · `LAST_VERDICT`
✓ O agente é instruído a atualizar o state file via Write tool — ou seja, o laço depende do modelo obedecer ao prompt, não de lógica robusta do host — `plugins/hold-my-beer/hooks/stop.sh` · `AUTO_LOOP`
✓ Sem arquivo de licença no repositório — `README.md` · `README.md`
✗ Maior parte do repositório é Markdown de prompts/personas e manifests de marketplace (.claude-plugin, .codex-plugin), sem código de agente — `plugins/frank-grimes/skills/frank-grimes/SKILL.md` · `SKILL.md`

### mjbae/novel-studio — descartar

- Código: 47 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada tecnicamente. No máximo os prompts de verificação de continuidade (rule-checker, quality-verifier) poderiam inspirar textos de skill, mas isso não é código.
- Já no plano: não

✓ O repositório não tem nenhum arquivo de código executável: 0 bytes de código, 47 arquivos, todos Markdown/JSON/html — `README.md` · `README`
✓ Agentes são definidos apenas como arquivos de prompt em Markdown, sem qualquer implementação — `agents/episode-creator.md` · `episode-creator`
✓ Skills são documentos SKILL.md para uso no Claude, sem lógica em Rust ou outra linguagem — `skills/create/SKILL.md` · `create`
✓ Único arquivo não-MD é um index.html estático, sem lógica de agente — `index.html` · `index`
✗ Empacotado como plugin/marketplace do Claude Code, não como biblioteca ou serviço — `.claude-plugin/marketplace.json` · `marketplace`
✗ Ferramentas de qualidade são critérios textuais (rubricas), não avaliadores automatizados — `skills/rewrite/references/rewrite-quality-criteria.md` · `rewrite-quality-criteria`
✗ Configurações locais do Claude e site estático, sem daemon, gateway ou API — `.claude/settings.json` · `settings`

### mksglu/context-mode — descartar

- Código: 880 arquivos, 157 KB; linguagens: mjs 131 arq., ts 127 arq., js 3 arq.; licença detectada: LICENSE: Elastic License 2.0 (ELv2)  (modelo: Elastic License 2.0 (ELv2) — não copiável para o zylos)
- Serve ao zylos: Nada de código (licença ELv2 e stack Node/TS, não Rust). Como referência de design, a ideia de benchmark A/B de bytes de contexto brutos vs. pós-processamento já existe no plano (25.2, 35.8) e o corte de saída por hook já é coberto pelos ganchos do laço do agente (37.3).
- Já no plano: 25.2, 30.x (code mode), 35.8, 37.3 (ganchos do laço), 22.3 (FTS5/busca híbrida)

✓ Servidor MCP em stdio com ferramentas registradas e journal de chamadas, resolvido por agente (--agent) e por sessão via _meta/env — `src/entries/server.ts` · `sessionIdOf`
✓ Ferramenta ctx_index que indexa texto de path, content ou url em SQLite FTS, com chunking por estrutura de Markdown e guarda bruto de HTML ao lado do texto legível — `src/core/tools/index.ts` · `ctxIndex`
✓ Motor de setup que instala/verifica hooks em vários hosts (claude-code, codex, gemini, copilot, kiro, qwen, vscode) com plano, backup e rollback por agente — `src/setup/engine.ts` · `hostBin`
✓ Hook PostToolUse que processa a saída da ferramenta na sandbox (ctx_execute com file) e deixa só o resumo entrar no contexto, medido contra o bruto e contra o v1 — `bench/a-sandbox/index.mjs` · `runHook`
✓ Suite de benchmark offline em Node puro, sem rede, que mede bytes brutos vs. bytes pós-hook/sandbox com mediana, min, max e sigma e escreve páginas por grupo — `bench/run.mjs` · `qualityMisses`
✓ Redirecionamento de hook por entry único que escolhe run wrapper ou search wrapper pelo nome do bundle executado — `src/entries/run.ts` · `searchWrapperMain`
✓ Detecção do binário real do host por magic bytes e package.json dono, para não rodar shims de terceiros no PATH — `src/setup/engine.ts` · `isNativeBinary`

### mlflow/skills — descartar

- Código: 108 arquivos, 17 KB; linguagens: py 4 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook UserPromptSubmit que classifica o prompt por palavras-chave e sugere skills do MLflow via stdout — `hooks/mlflow-suggest-hook.py` · `main`
✓ Script que valida pré-requisitos SageMaker (plugin, credenciais STS, conectividade ARN) e sai com código de erro e dica — `mlflow-sagemaker/scripts/verify_connection.py` · `verify_connection`
✓ Script que lista ARNs de apps e tracking servers do Managed MLflow na região dada — `mlflow-sagemaker/scripts/discover_arns.py` · `discover_arns`
✓ Script que consulta a API /api/3.0/mlflow/traces/metrics com agregações (COUNT, SUM, P95 etc.) e formata tabela — `mlflow-trace-metrics/scripts/fetch_metrics.py` · `fetch_metrics`
✓ Script shell que descobre o esquema de spans raiz de uma sessão de trace via CLI do MLflow e jq — `mlflow-trace-analysis/scripts/discover_schema.sh` · `discover_schema`
✓ Conjunto de juízes/verificadores Python para testar se o agente usou as skills (ex. skill_usage, trace_behavior) — `tests/run_judges.py` · `judges`
✓ Configs YAML de setup/tracing/evals que dirigem os testes das skills — `tests/config.py` · `config`

### mnemox-ai/tradememory-protocol — descartar

- Código: 614 arquivos, 109 KB; linguagens: py 184 arq., tsx 35 arq., ts 10 arq., sh 3 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é Python, focado em trading com MT5/Alpaca. Conceitualmente, o padrão de política selada por hash com ESCALATE e aprovação por fingerprint (proxy/brake) lembra o F15 e o item 35.2, mas o plano já cobre esses mecanismos em Rust.
- Já no plano: F15 (aprovação única, 15.1-15.9), 35.2 (gasto aprovado), 32.8 (política declarativa), 34.1 (classificador de risco de comando)

✓ Servidor FastAPI que expõe ferramentas MCP de memória de trades (record_decision, record_outcome, query_history, state.load/save) com middleware de bearer token opcional — `src/tradememory/server.py` · `trade_record_decision`
✓ Proxy MCP que interpõe um 'freio' de política na frente de um servidor MCP de corretora, com ALLOW/DENY/ESCALATE, política selada por hash e aprovação por fingerprint de termos — `src/tradememory/proxy/server.py` · `build_proxy`
✓ CLI do proxy com comandos init/seal/run/approve/halt/status/doctor, incluindo halts NORMAL/SOFT_HALT/REDUCE_ONLY/FULL_HALT e recuperação de arquivo de estado corrompido — `src/tradememory/proxy/cli.py` · `proxy_approve`
✓ Motor de evolução de estratégias que gera hipóteses por LLM, faz backtest IS/OOS, ranqueia e elimina com 'graveyard' alimentando a geração seguinte — `src/tradememory/evolution/engine.py` · `EvolutionEngine`
✓ Motor de replay que roda um agente LLM sobre CSV histórico com janela deslizante, indicadores, checkpoints retomáveis e gravação das decisões em JSONL e memória OWM — `src/tradememory/replay/engine.py` · `ReplayEngine`
✓ Agente de simulação A/B com camada de calibração: gates DQS por tier, desconto por changepoint bayesiano/CUSUM e sizing por Kelly da memória procedural — `src/tradememory/simulation/agent.py` · `CalibratedAgent`
✓ Dashboard em React (Vite) com páginas de reflexões, crenças bayesianas e curvas, grande parte alimentada por JSONs mock em src/dashboard/src/mock/ — `dashboard/src/App.tsx` · `App`

### mobazha/mobazha-skills — descartar

- Código: 50 arquivos, 23 KB; linguagens: sh 2 arq., js 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: a ideia de verificar que caminhos de API citados em skills existem numa spec OpenAPI poderia inspirar um teste de consistência das skills do zylos (F37.12/32.9), mas o código é shell/Python acoplado ao produto mobazha e sem mecanismo portável.
- Já no plano: F37.12 e 32.9 (skills com verificação/integridade) já cobrem o que de aproveitável existe

✓ Script bash de E2E que faz health check, autenticação OAuth password grant e verifica endpoints REST de uma instância do produto — `scripts/verify-e2e.sh` · `check_any`
✓ Cliente MCP Streamable HTTP em Python que testa initialize, tools/list, tools/call e sessão via cabeçalho Mcp-Session-Id — `scripts/verify-mcp-tools.py` · `MCPSession`
✓ Teste E2E de isolamento multiusuário no MCP comparando peerID de dois tokens distintos — `scripts/verify-mcp-tools.py` · `test_multi_user_isolation`
✓ Verificador que cruza caminhos de API citados em SKILL.md com uma spec OpenAPI baixada — `scripts/verify-api-paths.sh` · `OPENAPI_SOURCE`
✓ Plugin para opencode que injeta o conteúdo de uma SKILL.md como bootstrap na primeira mensagem do usuário — `.opencode/plugins/mobazha.js` · `MobazhaSkillsPlugin`
✓ Auxiliar do plugin que lê o arquivo skills/using-mobazha/SKILL.md do disco — `.opencode/plugins/mobazha.js` · `getBootstrapContent`
✗ Corpo do repositório são ~15 SKILL.md com referências (tor-browsing, product-import, store-onboarding), sem biblioteca executável — `skills/store-mcp-connect/SKILL.md` · `SKILL.md`

### moh4696/build-ai-agents-free — descartar

- Código: 10 arquivos, 6 KB; linguagens: py 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Agente construído com create_agent do LangChain, sem lógica própria de orquestração — `src/01_first_agent.py` · `create_agent`
✓ Ferramenta definida como decorator @tool que conta palavras, exemplo trivial — `src/02_agent_with_tools.py` · `word_count`
✓ Memória apenas InMemorySaver do langgraph com thread_id, nada persistente — `src/03_agent_with_memory.py` · `InMemorySaver`
✓ Fallback de provedor groq->gemini por try/except com invoke de teste 'ping', sem roteamento real — `src/04_agent_with_fallback.py` · `get_model`
✓ Script bônus que combina os três anteriores, ainda tutorial guiado — `src/agent.py` · `main`
✓ Busca web via ferramenta pronta DuckDuckGoSearchRun da comunidade, código de consumo de API — `src/agent.py` · `DuckDuckGoSearchRun`

### mohitkale/azure-devkit — descartar

- Código: 32 arquivos, 4 KB; linguagens: js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook pós-uso que inspeciona comandos Bash via regex e injeta dicas contextuais como additionalContext no formato hookSpecificOutput — `hooks/post-tool-use.js` · `PostToolUse`
✓ Hook de início de sessão que detecta projetos Azure por arquivos (host.json, azure.yaml, .bicep) usando helpers de filesystem — `hooks/session-start.js` · `anyInDir`
✓ Função simples de verificação de existência de arquivo relativo ao cwd — `hooks/session-start.js` · `has`
✓ Verificação de diretório com statSync para detectar .azure ou pastas de projeto — `hooks/session-start.js` · `isDir`
✗ Repositório é um plugin de marketplace (.claude-plugin) com skills em Markdown, sem código de agente/orquestração — `.claude-plugin/plugin.json` · `plugin.json`
✗ Há testes com fixtures apenas de contexto esperado, não testes de comportamento de agentes — `tests/run.js` · `run.js`

### mondaycom/mcp — descartar

- Código: 455 arquivos, 19 KB; linguagens: ts 291 arq., sh 3 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial: é um servidor MCP de domínio fechado (API do monday.com) em TypeScript, sem mecanismo genérico que o plano não cubra; no máximo inspiração trivial no formato de erro estruturado das ferramentas (27A já cobre).
- Já no plano: não (cobertura implícita: 27.1–27.6 para MCP, 27.16 cliente MCP completo)

✓ Servidor MCP via stdio que instancia um toolkit com token da API do monday.com e modos readOnly/dynamic — `packages/monday-api-mcp/src/index.ts` · `runMcpServer`
✓ Núcleo do toolkit expõe MondayAgentToolkit e ToolMode como biblioteca MCP — `packages/agent-toolkit/src/core/monday-agent-toolkit.ts` · `MondayAgentToolkit`
✓ Catálogo de dezenas de ferramentas GraphQL específicas do monday.com (boards, itens, automations, dashboards) — `packages/agent-toolkit/src/core/tools/platform-api-tools/index.ts` · `allGraphqlApiTools`
✓ Utilitários de concorrência com grupo de execução e circuito de rate limit — `packages/agent-toolkit/src/utils/concurrency.utils.ts` · `runWithRateLimitCircuit`
✓ Erros estruturados de ferramenta com códigos fixos e formatação para conteúdo MCP — `packages/agent-toolkit/src/utils/error.utils.ts` · `buildToolErrorStructuredContent`
✓ Ferramentas de apps do monday.com (storage, app-version, monday-code) organizadas por categoria — `packages/agent-toolkit/src/core/tools/monday-apps-tools/index.ts` · `allMondayAppsTools`
✓ Fábrica e filtro de instâncias de ferramentas a partir da lista de construtores — `packages/agent-toolkit/src/utils/tools/tools-filtering.utils.ts` · `getFilteredToolInstances`
