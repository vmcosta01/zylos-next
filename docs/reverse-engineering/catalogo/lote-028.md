# Catálogo — lote 028

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 13 · descartar 34 · indisponível 3 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [kanevry/session-orchestrator](https://github.com/kanevry/session-orchestrator) | garimpar | Harness de sessões para Claude Code/Codex em Node (não Rust), mas com código real e três mecanismos concretos que o plano não cobre explicitamente: avaliação de ablação de instruções, motor de avaliação determinística de sessões por rubrica e lease de sessão por repositório. |
| 2 | [karellen/karellen-lsp-mcp](https://github.com/karellen/karellen-lsp-mcp) | garimpar | Código Python real e testado de servidor MCP sobre LSP com daemon compartilhado; mecanismo de inteligência de código reaproveitável, mas o plano já tem item correspondente (37.18). |
| 3 | [kefapps/rtk](https://github.com/kefapps/rtk) | garimpar | CLI real em Rust que reduz tokens de saída de comandos com parser em três tiers e filtros TOML por ferramenta — mecanismo concreto e direto para o item 25.2 (eficiência de tokens) do zylos. |
| 4 | [kenryu42/claude-code-safety-net](https://github.com/kenryu42/claude-code-safety-net) | garimpar | Código TypeScript real e maduro de camada de segurança por hooks (bloqueio de comandos destrutivos, proteção de segredos, auditoria, explain/doctor, parser de shell) — mecanismo concreto que interessa ao laço de governança do zylos, mas em TS/para hosts Claude Code e afins, não Rust. |
| 5 | [keshrath/agent-comm](https://github.com/keshrath/agent-comm) | garimpar | Servidor MCP em TypeScript com coordenação real de agentes (estado compartilhado com CAS, mensagens, canais, hooks de coordenação de arquivos e bench com subagentes do Claude Code) — mecanismo concreto, mas em JS/TS e o plano já cobre a maior parte no lado Rust. |
| 6 | [keshrath/agent-discover](https://github.com/keshrath/agent-discover) | garimpar | Gateway MCP em TypeScript bem construído (descoberta de servidores, indexação de ferramentas, pins/quarentena de confiança, elicitation encaminhada) cujos mecanismos de índice e confiança têm peças aproveitáveis, embora o plano já cubra MCP em F27/F37 |
| 7 | [keshrath/agent-knowledge](https://github.com/keshrath/agent-knowledge) | garimpar | Código TypeScript real e testado de memória/RAG/knowledge graph para agentes, com mecanismos (grafo temporal, wakeup com orçamento de tokens, BM25/TF-IDF+MMR) que têm paridade parcial no plano mas detalhes reaproveitáveis |
| 8 | [keshrath/agent-tasks](https://github.com/keshrath/agent-tasks) | garimpar | Código real e testado de gerenciamento de tarefas entre agentes via MCP/REST, mas é TypeScript fora da pilha Rust do zylos e o plano já cobre a maior parte das ideias (tarefas, aprovações, coordenador, dashboard). |
| 9 | [kevin-hs-sohn/hipocampus](https://github.com/kevin-hs-sohn/hipocampus) | garimpar | Código JS real e funcional de compactação mecânica de memória em três camadas (diária→semanal→mensal→root) com redação de segredos, mas é harness para CLIs de terceiros em Node, não Rust, e só partes conceituais serviriam ao zylos. |
| 10 | [korchasa/foxcode](https://github.com/korchasa/foxcode) | garimpar | Código Node/JS real e testado, mas é uma ponte MCP↔Firefox fora do escopo Rust do plano; só padrões pontuais (auth por token no WebSocket, registro de sessões irmãs por pasta) valem como referência. |
| 11 | [kylenesium/upkeep](https://github.com/kylenesium/upkeep) | garimpar | Shell/bash (não Rust) para manutenção de máquina do usuário; não é agente/orquestração, mas traz padrões concretos de portão de aprovação, sanitização e validador de paths que valem para o zylos. |
| 12 | [labyrinth-analytics/loreconvo](https://github.com/labyrinth-analytics/loreconvo) | garimpar | Código Python real e maduro de memória de sessões persistentes com busca híbrida e hooks de captura automática, útil como referência para F22/F34.20, mas é produto comercial com camadas Pro/licença, não diretamente reaproveitável em Rust. |
| 13 | [labyrinth-analytics/loredocs](https://github.com/labyrinth-analytics/loredocs) | garimpar | Servidor MCP real de gestão de conhecimento (vaults/FTS5/semântico) em Python, não Rust, com mecanismos pontuais reutilizáveis mas cobertura já ampla no plano |
| 14 | [kakarot-dev/deepmiro](https://github.com/kakarot-dev/deepmiro) | descartar | Plataforma Python/TS de simulação social multiagente (MiroFish) sem Rust; nada de mecanismo reaproveitável que o plano não cubra já (MCP, RAG, orquestração). |
| 15 | [kamesh231/billingplane](https://github.com/kamesh231/billingplane) | descartar | Repositório é só um pacote de skills/comandos markdown para Claude com um único script grep consultivo de segurança de cobrança; sem código Rust ou mecanismo geral reaproveitável além de um pré-commit por regex que o plano já cobre melhor. |
| 16 | [karl-cta/meeting-bots](https://github.com/karl-cta/meeting-bots) | descartar | Plugin de prompts/skills para o Claude Code (arquivos .md de personas) com só dois hooks Python de contagem de tokens; nada é código de agente reaproveitável em Rust e é específico do ecossistema Claude. |
| 17 | [karolusd/fellowship](https://github.com/karolusd/fellowship) | descartar | Plugin/prompts de hooks para Claude Code em JS/Markdown de orquestração de subagentes e avaliação de 'voz'; sem mecanismo Rust reaproveitável que o plano não cubra. |
| 18 | [karpathy/llm-council](https://github.com/karpathy/llm-council) | descartar | Código real, mas é um app FastAPI/React pequeno que consulta OpenRouter em paralelo e faz ranking por prompt com parsing de regex; o zylos já cobre conselho multiprovedor (34.11) e orquestração de agentes, tornando-o redundante como antes. |
| 19 | [keepgoing-dev/claude-plugin](https://github.com/keepgoing-dev/claude-plugin) | descartar | Não há código real: é só um pacote de skills/hooks em Markdown para Claude Code, sem nenhum byte de código executável. |
| 20 | [keitashimoda24-maker/devils-advocate](https://github.com/keitashimoda24-maker/devils-advocate) | descartar | Repositório sem nenhum código real: só plugin de markdown do Claude Code (arquivos .md e plugin.json), 0 KB de código. |
| 21 | [kennethleungty/claude-music](https://github.com/kennethleungty/claude-music) | descartar | Plugin Claude Code em bash para tocar música de fundo; sem relação com agentes Rust, gateway, MCP, SOAR ou qualquer componente do zylos. |
| 22 | [kennethleungty/code-music](https://github.com/kennethleungty/code-music) | descartar | Plugin de música de fundo para o Claude Code em shell script (hooks, statusline, controle de mpv/yt-dlp), sem mecanismo reaproveitável para o zylos. |
| 23 | [kensho-technologies/spglobal-agent-skills](https://github.com/kensho-technologies/spglobal-agent-skills) | descartar | Sem nenhum código: só manifestos de plugin e skills em Markdown (documentos de prompt para Claude/Codex), nada executável ou mecanismo reaproveitável. |
| 24 | [keshab0310/agent-memory](https://github.com/keshab0310/agent-memory) | descartar | Pipeline Python acoplado à API Anthropic (perfis de plano, cache de prompt, condensação) que replica mecanismos que o plano do zylos já cobre em Rust, sem nada concreto e reaproveitável que falte. |
| 25 | [keygraphhq/shannon](https://github.com/keygraphhq/shannon) | descartar | Pipeline de pentest de segurança ofensiva em TypeScript sob AGPL-3.0 (incompatível com o zylos, projeto Rust) e dominado por prompts de domínio; os mecanismos genéricos que tem (governança de tool call, auditoria, timeout de bash, git worktree) já estão cobertos pelo plano. |
| 26 | [kienbui1995/magic-powers](https://github.com/kienbui1995/magic-powers) | descartar | Coleção de ~300 arquivos Markdown de skills/agentes prompt-only para Claude Code e ferramentas afins, com shell scripts de instalação/conversão — sem código executável de agentes que sirva ao zylos. |
| 27 | [kilo-org/kilocode](https://github.com/kilo-org/kilocode) | descartar | Fork do opencode (TypeScript/Effect/Kotlin, extensões VS Code e JetBrains + console web em SolidJS); sem código Rust e mecanismos que o plano zylos já cobre em F27/F31/F37. |
| 28 | [klarity-ai/klarity-mcp](https://github.com/klarity-ai/klarity-mcp) | descartar | Não é um servidor/agente MCP implementado: é só uma fábrica de manifestos JSON para distribuir um plugin que aponta para uma API remota fechada (api.within.ai), sem código de agente, ferramenta ou protocolo. |
| 29 | [kobiton/automate](https://github.com/kobiton/automate) | descartar | É um plugin de distribuição de skills/CLI para teste de dispositivos móveis no Kobiton, não um mecanismo de agentes/orquestração reutilizável pelo zylos. |
| 30 | [koenvdheide/prep-compact](https://github.com/koenvdheide/prep-compact) | descartar | Plugin TypeScript de um arquivo só para Claude Code que injeta um texto fixo de orientação na compactação e mostra um botão de aviso; ideia já coberta pelo plano e não reaproveitável em Rust. |
| 31 | [kompassdev/kompass](https://github.com/kompassdev/kompass) | descartar | É um plugin TypeScript/Markdown para o opencode que resolve agentes, comandos e ferramentas via templates de prompt e shell (git/gh), sem mecanismo em Rust reaproveitável que o plano não cubra (F37 já cobre PRs, skills, subagentes e ganchos). |
| 32 | [kondukto-io/semgrep-rules](https://github.com/kondukto-io/semgrep-rules) | descartar | Coleção de ~20 regras Semgrep para vulnerabilidades Java/Go/PHP/Dockerfile, sem licença e sem Rust; não tem mecanismo de agente/orquestração e o plano já cobre auditoria de segurança por outras vias |
| 33 | [kosiakmd/artillery-mcp](https://github.com/kosiakmd/artillery-mcp) | descartar | MCP servidor TypeScript específico para o CLI de load testing Artillery; código real e testado, mas domínio e linguagem não servem ao zylos. |
| 34 | [kosiakmd/artillery-mcp-plugin](https://github.com/kosiakmd/artillery-mcp-plugin) | descartar | Não há código algum: 8 arquivos, 0 bytes de código, apenas JSON de manifesto, README, checklist de release, workflow de validação e um SKILL.md de tutorial — é um pacote de skill de documentação para o Claude Code, não um mecanismo executável. |
| 35 | [kotaroyamame/formal-agent-contracts](https://github.com/kotaroyamame/formal-agent-contracts) | descartar | Projeto TypeScript de skills/docs para contratos formais VDM-SL com avaliação de mutação; não há mecanismo executável reaproveitável ao zylos (Rust), apenas o code mode como plugin Claude e relatórios de avaliação |
| 36 | [koz-tv/viral-launch-pipeline](https://github.com/koz-tv/viral-launch-pipeline) | descartar | Não há código real: só arquivos Markdown de prompts/referências de um skill de marketing de lançamento, sem mecanismo executável. |
| 37 | [ksimback/hermes-ecosystem](https://github.com/ksimback/hermes-ecosystem) | descartar | É um site/catálogo (Hermes Atlas) em JavaScript/HTML com pipeline de build e RAG próprio, sem nenhum código de agente, gateway, orquestração ou mecanismo reaproveitável para o núcleo Rust do zylos. |
| 38 | [kubernetes-sigs/agent-sandbox](https://github.com/kubernetes-sigs/agent-sandbox) | descartar | Controlador Kubernetes em Go para sandboxes de agentes em pods; muito sólido como projeto, mas incompatível com a arquitetura Rust local-first do zylos (Windows primeiro, sem Docker) e já coberto pelas fases de sandbox e daemon. |
| 39 | [kubernetes/autoscaler](https://github.com/kubernetes/autoscaler) | descartar | Autoscaling de infraestrutura Kubernetes (HPA/VPA/CA) em Go, sem relação com agentes de IA; nada reaproveitável ao zylos. |
| 40 | [kucherenko/gangsta](https://github.com/kucherenko/gangsta) | descartar | Pacote de prompts/skills em Markdown para plugins de editores (Claude Code, OpenCode, pi, Antigravity), sem engine em Rust nem mecanismo reutilizável para o zylos. |
| 41 | [kudosity/kudosity-claude-sms-plugin](https://github.com/kudosity/kudosity-claude-sms-plugin) | descartar | Não há código real: são 13 arquivos de configuração/markdown de um plugin de SMS para Claude Code, sem nenhum byte de código em nenhuma linguagem de programação. |
| 42 | [kyoon3/claude-strategy-pack](https://github.com/kyoon3/claude-strategy-pack) | descartar | Não há código real: só arquivos Markdown de agentes/comandos e JSON de manifesto de plugin do Claude, sem nenhuma linguagem de programação. |
| 43 | [l-filice89/agentic-guardrails](https://github.com/l-filice89/agentic-guardrails) | descartar | Apesar do nome 'agentic-guardrails', o código real é a coleção de skills BMAD (Markdown/prompts) mais um CLI Python de automação de stories via tmux/arquivos de estado — nada de guardrails nem orquestração em Rust reutilizável pelo zylos. |
| 44 | [labring/fastgpt](https://github.com/labring/fastgpt) | descartar | Plataforma TypeScript massiva de workflows/RAG sobre MongoDB/OceanBase/Redis; o que o código mostra de reaproveitável (runtime de banco multi-dialeto, leases Redis, fila BullMQ) já está coberto pelas fases de persistência/lease do plano, e o restante é orquestração web que o zylos já tem como escopo próprio. |
| 45 | [lanchuske/local-mcp-claude-plugin](https://github.com/lanchuske/local-mcp-claude-plugin) | descartar | Não há nenhum código: é só um pacote de skills em Markdown com metadados de plugin do Claude Code, sem qualquer implementação. |
| 46 | [langchain-ai/langgraphjs](https://github.com/langchain-ai/langgraphjs) | descartar | Biblioteca TypeScript de grafo de agentes com o grosso do trecho em docs/exemplos/testes de exportação; o único mecanismo concreto (checkpointer Postgres) já é coberto pelas fases de persistência e checkpoints do plano e não é portável para Rust sem reescrever tudo. |
| 47 | [langflow-ai/langflow](https://github.com/langflow-ai/langflow) | descartar | Plataforma visual em Python/React de fluxos LangChain, arquitetura e domínio incompatíveis com o zylos em Rust; nada de mecanismo concreto que o plano já não cubra melhor. |
| 48 | [klausfreiberufler/devflow-mcp](https://github.com/klausfreiberufler/devflow-mcp) | indisponível | repositório inexistente ou privado |
| 49 | [kodflow/claude-flow](https://github.com/kodflow/claude-flow) | indisponível | repositório inexistente ou privado |
| 50 | [labs/agent-skills](https://github.com/labs/agent-skills) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### kanevry/session-orchestrator — garimpar

- Código: 1691 arquivos, 102 KB; linguagens: mjs 729 arq., sh 17 arq., tsx 6 arq., ts 5 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O motor de avaliação determinística de sessões (rubricas pré-registradas, replay verificável, atribuição por session-id) e o runner de ablação de instruções serviriam de referência para os evals do F31.9/26.7 e para medir o efeito das regras do F37 (37.2/37.3). O lease de session.lock e o dispatcher de repositórios livres conversam com 34.3 (coordenação no mesmo repositório) e 32.10 (agentes paralelos com worktree). O resto (skills em markdown, portfólio GitLab) é material de estudo apenas.
- Já no plano: F37 (37.2, 37.3, 37.12, 37.13) cobre regras/skills/subagentes; 34.3 e 32.10 cobrem coordenação e locks parcialmente; o motor de eval determinístico e a ablação de instruções não têm item equivalente (F36 é vago)

✓ Runner de avaliação por ablação que monta diretórios de trabalho descartáveis com variantes de superfície de instrução (v0-full, v1-no-top3, v2-no-rules), planta fixtures, roda `claude -p` e aplica oráculos mecânicos (file-exists, file-matches) sobre o resultado, com custo por célula estimado — `evals/instruction-ablation/run.mjs` · `runCell`
✓ Servidor MCP público somente levia em node:http sem dependências, transport Streamable HTTP sem estado, rejeita lotes, rate limit por IP com trusted proxies e invariantes de privacidade (não registra corpo nem IP) — `server/mcp/server.mjs` · `createServer`
✓ Motor de avaliação determinística de sessões contra rubric-v3 (verification-evidence, plan-fidelity, gate-health, process-safety, guard-friction, efficiency-kpis) que pontua de arquivos locais sessions.jsonl/events.jsonl, com contrato de determinismo (sem Date.now na pontuação) e verificação de replay byte-idêntica — `scripts/lib/eval/engine.mjs` · `isFailedGateEvent`
✓ Atribuição de eventos por session-id em vez de janela de tempo para não contaminar a pontuação quando sessões rodam em paralelo, com dupla marcação raw/semantic id (#1068) — `scripts/lib/eval/engine.mjs` · `countAttributedEvents`
✓ Dispatcher de autopilot multi-repositório: enumera candidatos sob a raiz de confinamento, resolve livres/ocupados por lease de session.lock, ranqueia e separa a leitura não mutante da claim atômica, com --json e códigos de saída documentados — `scripts/lib/dispatcher/cli.mjs` · `claimRepo`
✓ Parser tolerante do bloco YAML `memory:` com proposta de memória escrita pelo agente, cota por onda (quota-per-wave) e piso de confiança (confidence-floor) — `scripts/lib/config/memory.mjs` · `_parseMemory`
✓ CLI de portfólio GitLab com guarda de travessia de caminho (lexical e symlink, CWE-22) restringindo o vault ao diretório home — `scripts/lib/gitlab-portfolio/cli.mjs` · `validatePathInsideProject`
✗ Corpo principal é documentação de skills/regras (SKILL.md, .claude/rules) replicada em três diretórios de plugin (.agents, .codex-plugin, .cursor); 729 dos 1691 arquivos são .mjs mas os trechos centrais mostram biblioteca de scripts Node, não produto instalável — `.claude-plugin/plugin.json` · `plugin.json`

### karellen/karellen-lsp-mcp — garimpar

- Código: 44 arquivos, 194 KB; linguagens: py 23 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviria como referência de design para o item 37.18 (inteligência de código via LSP): arquitetura de daemon LSP compartilhado entre sessões com refcount, normalização de respostas LSP para consumo por LLM e ferramentas MCP tipadas de navegação de código. A detecção automática de projeto/build (_merge_details_by_credibility) também é reaproveitável como ideia para o assistente de configuração.
- Já no plano: 37.18 (parcialmente 27A e F23)

✓ Servidor MCP stdio fino que expõe ferramentas LSP (definição, referências, hover, hierarquias de chamada e tipo, diagnósticos) delegando a um daemon via DaemonClient — `src/main/python/karellen_lsp_mcp/server.py` · `lsp_register_project`
✓ Daemon com ciclo de vida próprio escuta em Unix socket e gerencia múltiplas sessões/registros de projeto com refcount compartilhado — `src/integrationtest/python/daemon_lsp_integration_tests.py` · `Daemon`
✓ Detecção automática de projeto: sistemas de build (CMake, Gradle, Maven, Cargo), metadados de IDE e layout Python com hierarquia de credibilidade — `src/unittest/python/detector_tests.py` · `_merge_details_by_credibility`
✓ Normalização de respostas LSP cruas (URI→caminho, posições 0-based→1-based, LocationLink, hover multi-partes, árvores de chamada/tipo recursivas) — `src/unittest/python/daemon_tests.py` · `_parse_call_hierarchy`
✓ Testes de integração ponta a ponta reais com clangd e jdtls rodando round-trip completo de ferramentas MCP — `src/integrationtest/python/server_integration_tests.py` · `ServerEndToEndTest`
✓ Registro de projetos mantém project_id/registration_id e status de indexação (indexing/ready) consultável — `src/integrationtest/python/jdtls_integration_tests.py` · `test_02_register_with_autodetection`
✗ Adaptadores por linguagem com detecção de venv, layout de código e toolchain Rust para escolher/comandar o servidor LSP adequado — `src/main/python/karellen_lsp_mcp/lsp_adapter.py` · `lsp_adapter`

### kefapps/rtk — garimpar

- Código: 324 arquivos, 125 KB; linguagens: rs 102 arq., sh 19 arq., ts 8 arq., rb 1 arq., py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O mecanismo de filtro/compactação de saída de ferramentas (tiers de parser, marcador de passthrough, filtros TOML por comando) encaixa direto no item 25.2 de eficiência de tokens e na ideia do 34.21 de reduzir carga de contexto. O `learn` (correções aprendidas de CLI) tem overlap com o 32.6/34.20 e é secundário. Os hooks por agente externo não servem, pois o zylos já tem ACP/MCP no F27.
- Já no plano: 25.2 cobre eficiência de tokens de forma genérica; o mecanismo concreto deste repo (filtros por comando, tiers de parse com passthrough marcado) não está detalhado em nenhum item — complementar ao 25.2 e 34.21

✓ CLI proxy em Rust com subcomandos compactos (ls, tree, read, grep, git, docker, test, err) que filtram a saída antes de ir ao LLM, com modo ultra_compact — `src/main.rs` · `Cli`
✓ Parser de saída com degradação em três tiers (Full, Degraded, Passthrough com marcador [RTK:PASSTHROUGH]) para nunca retornar dado falso silenciosamente — `src/parser/mod.rs` · `ParseResult`
✓ Trait unificada de parser de saída de ferramentas com parse e truncamento configurável — `src/parser/mod.rs` · `OutputParser`
✓ Filtros TOML declarativos por comando (cargo, gcc, pytest, terraform, kubectl etc., ~60 arquivos) para resumir saídas específicas — `src/filters/jq.toml` · `jq`
✓ Descoberta que escaneia sessões de agentes de código, classifica comandos e estima economia de tokens por categoria — `src/discover/mod.rs` · `classify_command`
✓ Detector de erros repetidos de CLI em sessões que gera regras de correção e escreve arquivo de regras — `src/learn/mod.rs` · `find_corrections`
✓ Extração robusta de objeto JSON de saídas com prefixos não-JSON (banners de pnpm/dotenv) por balanceamento de chaves — `src/parser/mod.rs` · `extract_json_object`
✓ Instalação de hooks para múltiplos agentes (Claude, Cursor, Windsurf, Cline, Kilo, Antigravity) e verificação de integridade dos hooks — `src/hooks/mod.rs` · `integrity`

### kenryu42/claude-code-safety-net — garimpar

- Código: 758 arquivos, 83 KB; linguagens: ts 308 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As ideias dos guardas determinísticos pré-execução (classificador de risco de comando, proteção de segredos/egress, explain da decisão, auditoria por evento) mapeiam direto no F14 (governança/egress/livro de evidências) e no 34.1 (classificador de risco por raio de explosão). O parser de shell estrutural e os testes-negativos (evals) são referência para o egress e o detector de injeção. O código em si é TS/plugin de hosts externos, então serve como referência de desenho, não como dependência.
- Já no plano: F14 (14.2, 14.3, 14.4), 34.1, parcialmente 32.8 e F26

✓ Pipeline de guarda que avalia invocações de ferramenta e escreve auditoria, com classificação de erros de análise (limite de análise, comando não parseável) — `src/hosts/runtime.ts` · `evaluateRuntimeGuard`
✓ Regras determinísticas de comandos destrutivos com metadados e overrides por regra — `src/core/rules/destructive.ts` · `DESTRUCTIVE_COMMAND_RULE_METADATA`
✓ Proteção de segredos em comandos, com razão e intenção de bloqueio expostas — `src/gui/index.ts` · `SECRET_PROTECTION_RULE_METADATA`
✓ Parser de shell estrutural (heredoc, posix, powershell) para analisar comandos antes de permitir — `src/core/shell/parse.ts` · `parse`
✓ Escrita atômica e leitura segura de arquivos de política, com escopo de filesystem vinculado à política — `src/core/io/safe-read.ts` · `bindPolicyFilesystemScope`
✓ CLI com doctor que testa o próprio motor, detecta hooks e deriva diagnósticos — `src/cli/doctor/index.ts` · `runDoctor`
✓ Comando explain que traça a decisão de bloqueio em JSON ou texto humano — `src/cli/explain/run.ts` · `explainCommand`
✗ Redação de dados sensíveis no núcleo — `src/core/redaction.ts` · `redaction`

### keshrath/agent-comm — garimpar

- Código: 154 arquivos, 78 KB; linguagens: ts 35 arq., js 27 arq., mjs 5 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de coordenação entre agentes no mesmo repositório (estado compartilhado com CAS para reivindicar arquivos, hooks que impõem claim-before-edit e bash-guard, eventos de handoff) são referência direta para os itens 34.3 e 37.15 do plano, e o bench com subagentes do Claude Code orquestrados com teto de custo dá metodologia para validar o F31 e o 37.1. A modelagem de mensagens com ack/importância/threads pode inspirar o canal entre conversas do F31. Nada do código TS em si seria importado — só ideias e protocolo.
- Já no plano: 34.3 (coordenação de agentes no mesmo repositório), 37.15 (fluxos de muitos agentes), 31.3/31.4 (ferramentas e conversas do coordenador), 27A/27.9 (MCP e subagentes Claude Code), 25.2 (eficiência de tokens); 16.7 (cotas/rate limit) cobre o RateLimiter

✓ Servidor MCP via stdio (JSON-RPC) que auto-inicia um dashboard HTTP com eleição de líder ao receber 'initialize' — `src/index.ts` · `startMcpServer`
✓ Raiz de injeção de dependência que cria serviços de domínio (agentes, canais, mensagens, estado, limpeza, rate limit, feed, ramos) sobre um banco com retenção configurável — `src/context.ts` · `createContext`
✓ Estado compartilhado entre agentes com entradas em namespace com expiração e exclusão lenta, incluindo primitiva CAS usada para reivindicar trabalho — `src/types.ts` · `StateEntry`
✓ Mensagens com importância, ack obrigatório, threads e ramos de thread entre agentes — `src/types.ts` · `MessageSendInput`
✓ Dashboard com REST, WebSocket e renderização incremental por eventos (agente entrou, mensagem enviada, estado mudou) com fingerprint para evitar re-render — `src/server.ts` · `startDashboard`
✓ Driver de benchmark que gera subagentes headless do Claude Code com teto de custo por agente, dif de arquivos editados, leitura de subgoals e verificação por teste — `bench/drivers/cli.ts` · `spawnClaude`
✓ Rate limiter como serviço de domínio dedicado dentro do contexto da aplicação — `src/lib.ts` · `RateLimiter`
✗ Hooks PreToolUse que impõem claim-before-edit e guardam comandos bash, coordenando agentes no mesmo repositório via REST — `scripts/hooks/file-coord.mjs` · `workspace-awareness.mjs (hooks bash-guard.mjs e _fail-open.mjs no mesmo diretório)`

### keshrath/agent-discover — garimpar

- Código: 227 arquivos, 38 KB; linguagens: ts 69 arq., js 21 arq., mjs 2 arq., tsx 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de pins/drift/quarentena e higiene de descrições de ferramentas (TrustService) é um referencial concreto para os itens 32.9 e 35.4 do plano (integridade/assinatura de plugins, skills e MCP). O índice de ferramentas com busca semântica + ranking híbrido sobre esquemas de upstream interessa ao item 34.21 (catálogo de ferramentas só por nome). As chamadas estacionadas com elicitation (MRTR) são um mecanismo raro e útil para o F27A/F37.16. É TypeScript/Node, então só o desenho aproveita, não o código.
- Já no plano: F27 (27.1-27.6, 27.16), F37 (37.16), 32.9, 35.4, 34.21

✓ É um gateway MCP: shim stdio que garante um daemon com REST + /mcp, que instala outros servidores MCP, indexa suas ferramentas e faz proxy das chamadas — `src/index.ts` · `runShim`
✓ O servidor MCP calcula tools/list por requisição a partir do banco e expõe ferramentas de upstream como <server>__<tool>, com meta-tools como search_tools/call_tool — `src/mcp/server.ts` · `createMcpFactory`
✓ Chamadas upstream podem ser estacionadas quando o servidor faz elicitation; a resposta do downstream religa a pergunta ao chamada original com TTL de 2 minutos — `src/mcp/server.ts` · `ParkedCall`
✓ Serviço de confiança faz pin da primeira indexação, quarentena por drift dos pins, higiene de descrições de ferramentas e auditoria de chamadas com argumentos mascarados contra segredos — `src/domain/trust/index.ts` · `TrustService`
✓ Aprovação exige que o conjunto de hashes das ferramentas revisadas bata com o atual, rejeitando mudanças silenciosas — `src/domain/trust/index.ts` · `approve`
✓ Índice de ferramentas com ranking híbrido e embeddings (local/OpenAI/none) com similaridade de cosseno e codificação base64 em SQLite — `src/embeddings/index.ts` · `cosineSimilarity`
✓ Benchmarks reais de recuperação comparando o índice híbrido contra baselines bm25, regex e texto puro — `bench/retrieval/run.ts` · `baselines`
✓ Instalação gera plano com proveniência e requisitos, sincronizável em arquivo de configuração — `src/lib.ts` · `buildInstallPlan`

### keshrath/agent-knowledge — garimpar

- Código: 233 arquivos, 46 KB; linguagens: ts 80 arq., mjs 6 arq., js 3 arq., tsx 2 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de wakeup com orçamento de tokens por seção, o grafo de conhecimento com validade temporal (contradicts/supersedes) e o benchmark de recall/diversidade do RAG complementam F22 (memória semântica) e 34.20 (memória em três camadas); o adapter de sessões plugável serve ao rastro/sessões portáteis (37.21).
- Já no plano: F22 (22.1-22.8), 34.20, 35.8 parcialmente; detalhes de grafo temporal e wakeup por orçamento não cobertos

✓ Servidor MCP via stdio que compartilha porta REST com eleição de líder e indexador em segundo plano — `src/index.ts` · `serveRestWhenFree`
✓ Ferramenta wakeup que monta bundle de contexto com orçamento de tokens e priorização por seções (identidade, tarefas, decisões, gotchas) — `src/server.ts` · `KNOWLEDGE_TOOL`
✓ Grafo de conhecimento em SQLite com arestas tipadas, validade temporal (valid_from/valid_to) e travessia BFS direcional — `src/knowledge/graph.ts` · `KnowledgeGraph`
✓ Importação em lote de arestas de estrutura de código (calls/imports/inherits) extraídas por tree-sitter — `src/knowledge/graph.ts` · `bulkLink`
✓ Busca híbrida TF-IDF + embeddings semânticos com MMR, boost por categoria e modo com escopos (erros, planos, decisões) — `src/knowledge/search.ts` · `searchKnowledge`
✓ Pontuação de entradas com decaimento temporal e maturidade, e promoção de conhecimento com portões de score/recall — `src/knowledge/scoring.ts` · `computeFinalScore`
✓ Adapter de sessões plugável (registro por prefixo) para indexar conversas de outras ferramentas — `src/sessions/adapters/index.ts` · `SessionAdapter`
✓ Benchmark de recall R@5/R@10 e diversidade@5 sobre fixtures para o motor de busca — `bench/run.ts` · `searchKnowledge`

### keshrath/agent-tasks — garimpar

- Código: 208 arquivos, 42 KB; linguagens: ts 39 arq., js 17 arq., tsx 3 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco diretamente (código é TypeScript, não reaproveitável como crate Rust), mas os padrões valem como referência: eleição de líder por porta para REST local quando vários processos servem o cockpit, claims/holders de tarefa por processo MCP para coordenação entre agentes (relacionado ao 34.3/F31), e o benchmark comparando coordenação com/sem backlog compartilhado como modelo para avaliações do noturno (31.9).
- Já no plano: Parcialmente: F31 (projetos com coordenador, 31.1-31.9), F15/F27 (aprovações e MCP), 34.3, 35.3; eleição de líder e holders não aparecem explicitamente no índice

✓ Servidor MCP em stdio que também elege um processo líder para servir REST local na porta 3422, passando o porto quando a sessão ativa sai — `src/index.ts` · `serveRestWhenFree`
✓ Eleição de líder por tentativa de bind da porta REST com retry de 5s em EADDRINUSE, mantendo o board vivo entre processos — `src/server.ts` · `startRestServer`
✓ Contexto com injeção de dependências que fia serviços de domínio: tarefas, comentários, colaboradores, aprovações, eventos, holders e limpeza por retenção — `src/context.ts` · `createContext`
✓ Serviço de holders que registra claims de tarefas por processo MCP enquanto ele roda — `src/context.ts` · `HolderService`
✓ Serviço de aprovações com estados tipados (ApprovalStatus, TaskApproval) integrado ao barramento de eventos — `src/lib.ts` · `ApprovalService`
✓ Driver de benchmark que semeia um backlog em SQLite compartilhado e dispara subagentes Claude Code em paralelo com teto de custo por agente, comparando condição com e sem claim de tarefas — `bench/drivers/cli.ts` · `makeCliDriver`
✓ Guarda de requisição REST que valida cada pedido antes do roteador, com host padrão 127.0.0.1 — `src/server.ts` · `createRequestGuard`
✓ Pipeline de tarefas com estágios e portões (StageGate, GateConfig) e validação de transições — `src/lib.ts` · `StageGate`

### kevin-hs-sohn/hipocampus — garimpar

- Código: 31 arquivos, 72 KB; linguagens: mjs 3 arq., sh 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de compactação mecânica em camadas com limiares por linha, marcação needs-summarization para o LLM só nos casos grandes, e redação de segredos antes de persistir memória é diretamente aplicável ao F22 (memória semântica) e aos itens 34.20 e 35.6/35.7 do plano. Também ilustra o 37.6 (compactação) com um caminho sem LLM que economiza tokens. Não serve o código em si (Node, amarrado a hooks do Claude Code/OpenCode), só os mecanismos.
- Já no plano: parcial: F22 (22.1-22.8), 34.20, 35.6, 35.7, 37.6 cobrem memória e compactação, mas nenhuma descreve a escada diária/semanal/mensal mecânica com limiar e redação de segredos no log bruto

✓ Compactação mecânica do transcript JSONL em log diário Markdown, com contagem de linhas e estado incremental em .compaction-state.json — `cli/compact.mjs` · `extractTranscript`
✓ Escada de compactação diária→semanal→mensal com limiares por linhas e marcação needs-summarization para o agente resumir acima do limite — `cli/compact.mjs` · `DAILY_THRESHOLD`
✓ Scanner de segredos com padrões regex (api_key, sk-, ghp_, chave privada) que redige linhas antes de gravar a memória — `cli/compact.mjs` · `scanSecrets`
✓ CLI de init idempotente que detecta plataforma (claude-code, opencode, codex, openclaw), cria memory/daily\|weekly\|monthly e instala skills — `cli/init.mjs` · `copyTemplate`
✓ Desinstalador que remove hooks, skills e bloco de protocolo de CLAUDE.md/AGENTS.md mantendo os dados de memória, com opção --purge e suporte a tenant — `cli/uninstall.mjs` · `MARKER_START`
✓ Hook de SessionStart que injeta protocolo obrigatório de memória no stdout e cria os diretórios e stubs se faltarem — `hooks/session-start.sh` · `PROTOCOL`
✓ Plugin OpenCode que roda a compactação em eventos session.idle e session.compacted, equivalente aos hooks PreCompact/TaskCompleted — `platforms/opencode/plugin/hipocampus.js` · `HipocampusPlugin`
✗ Teste do módulo de compactação presente no repositório — `cli/compact.test.mjs` · `extractTranscript`

### korchasa/foxcode — garimpar

- Código: 132 arquivos, 46 KB; linguagens: mjs 23 arq., js 8 arq., sh 7 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco diretamente: é JS/Node e o navegador do zylos está em outro contexto (F19.G/32.14). Serviriam como referência o padrão de ponte MCP stdio↔WebSocket com token no upgrade (28.7/27A), o registro de sessões irmãs por pasta e os testes de aceitação de transporte MCP estrito (37.16/27.28).
- Já no plano: Parcialmente: 32.14 (navegador com cookies importados, F19.G), 27A/27.2 (servidor MCP stdio), 37.16 (cliente MCP), 28.7 (ferramenta HTTP); a ponte navegador-agente em si não tem item equivalente

✓ Servidor MCP stdio que faz ponte entre o host (Claude Code/OpenCode) e uma extensão Firefox via WebSocket local, com auth por token no upgrade HTTP — `foxcode/channel/server.mjs` · `requestFromBrowser`
✓ Ferramentas MCP expostas: status, launchBrowser (idempotente, via web-ext) e evalInBrowser com validação de sintaxe antes de executar JS no navegador — `foxcode/channel/lib.mjs` · `TOOL_DEFINITIONS`
✓ Armazenamento de senha com geração aleatória e permissões 0o600/0o700 no arquivo em ~/.foxcode — `foxcode/channel/lib.mjs` · `passwordStorage`
✓ Bind de porta com arquivo de persistência (~/.foxcode/port) e verificação de EADDRINUSE para evitar corrida TOCTOU — `foxcode/channel/lib.mjs` · `createHttpServer`
✓ Registro por pasta que anuncia portas de sessões MCP irmãs no pong, permitindo que um navegador compartilhado atenda várias sessões — `foxcode/channel/server.mjs` · `buildStatusPayload`
✓ Plugin OpenCode que registra hook session.created, verifica pré-requisitos e emite snippet MCP sem editar opencode.json automaticamente — `opencode/index.mjs` · `FoxCodeOpencodePlugin`
✓ Testes de aceitação que exercem o caminho completo MCP stdio + bridge WebSocket sem Firefox real, incluindo um host MCP estrito que falha com qualquer linha não-JSON no stdout — `scripts/check.sh` · `strict-mcp-host`
✓ Pacote de build que monta payloads de plugin para hosts Claude e Codex a partir de um único arquivo de versão (foxcode/.claude-plugin/plugin.json) — `scripts/build-plugin-payload.mjs` · `buildPluginPayload`

### kylenesium/upkeep — garimpar

- Código: 113 arquivos, 162 KB; linguagens: sh 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de implementação para itens já planejados, não como código reaproveitável (é bash, não Rust): sanitização contra injeção de prompt em dados não confiáveis antes do portão de aprovação (35.x/F14/F15), validador de paths com recusa de symlink e safe roots para ferramentas de arquivo do agente (F16.4/F26), e diagnóstico determinístico por tabela de padrões no lugar de agente LLM (34.5, playbook SOAR).
- Já no plano: parcial: 34.5, 32.1, 35.7, F14.3, F26.4, F16.4

✓ Plano/apply em duas invocações com allowlist fixa do dispatcher, ignorando comandos vindos do sintetizador e sanitizando descoberta (cap de 256 chars e denylist) — `upkeep/skills/update/scripts/update.sh` · `_cmd_plan`
✓ Descoberta paralela determinística em bash+jq substituindo agentes LLM, com detecção de OS compartilhada e Overrides de teste (UPKEEP_OS_OVERRIDE) — `upkeep/skills/update/scripts/discover.sh` · `_detect_os`
✓ Sintetizador de plano determinístico com avisos de compatibilidade materializados por arestas de bump major/minor/patch e recusa numérica por disco cheio — `upkeep/skills/update/scripts/synthesize.sh` · `skills_actionable`
✓ Diagnóstico de falha por tabela de padrões estática (Ruby velho, permissão, dyld, lock de apt/dpkg) substituindo agente LLM, com saída JSON de opções de correção nunca auto-executadas — `upkeep/skills/update/scripts/diagnose.sh` · `_diagnose_one`
✓ Validador de segurança para exclusão: canonicalização, recusa de symlink e ancestral symlink, SAFE_ROOTS/PROTECTED e checagem de forma por ação — `upkeep/skills/upkeep/scripts/clean-validate.sh` · `_clean_validate`
✓ Motor de limpeza em duas fases (discover/apply) com manifest em JSON lines e itens não-path com identificador sintético fora do validador de paths — `upkeep/skills/upkeep/scripts/clean.sh` · `_emit_nonpath`
✓ Sanitização de injeção de prompt em URLs/paths de repos não confiáveis antes de renderizar o portão de aprovação (controle de terminal, metacaracteres de shell) — `upkeep/skills/update/scripts/update.sh` · `_cmd_plan`
✓ Pré-aquecimento desanexado em background no início de sessão, desligado por padrão com flag/TTL para não bloquear o scan de disco — `upkeep/hooks/prewarm.sh` · `_engine`

### labyrinth-analytics/loreconvo — garimpar

- Código: 100 arquivos, 176 KB; linguagens: py 52 arq., sh 9 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referência de design para a memória semântica do F22 (busca híbrida, consolidação proativa, redação de segredos, teto diário atômico) e para o item 34.20 (memória em camadas com resumo por LLM). Os hooks de captura automática de sessão também informam o 32.6/34.20. Não há código Rust aproveitável diretamente.
- Já no plano: F22 (22.1-22.8), 34.20, 32.6, 35.8

✓ Servidor MCP real com FastMCP e ferramentas save_session/search_sessions/get_context_for para memória persistente entre sessões — `src/server.py` · `save_session`
✓ Backend que implementa a API de memória memory_20250818 da Anthropic (view/create/str_replace/insert) sobre SQLite — `src/anthropic_bridge.py` · `LoreConvoMemoryBackend`
✓ Busca híbrida vetorial+BM25 (LanceDB) como opção semântica de nível Pro — `src/cli.py` · `search_sessions`
✓ Resumidor assíncrono de sessões com teto diário atômico via BEGIN EXCLUSIVE em SQLite e backends de LLM plugáveis — `src/session_summarizer.py` · `_claim_cap_slot`
✓ Consolidação proativa disparada por limiares de sinais/mensagens no hook SessionEnd — `src/proactive_consolidate.py` · `HeuristicConsolidator`
✓ Redação de segredos aplicada antes de salvar/exportar memória — `src/core/secret_redaction.py` · `redact_secrets`
✓ Modelo comercial com gating Pro: exportação 'shared' e 'anthropic-v1' bloqueadas sem licença Ed25519 — `src/cli.py` · `is_pro`
✗ Hooks de ciclo de vida do Claude Code (auto_save, auto_load, pre_compact, session_end) que capturam sessões automaticamente — `hooks/scripts/auto_save.py` · `post_turn_capture`

### labyrinth-analytics/loredocs — garimpar

- Código: 67 arquivos, 232 KB; linguagens: py 29 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Ideias pontuais para o F22/F27: sanitização de FTS5 (o zylos usa FTS5 na busca híbrida), watchdog de ociosidade com liberação de recursos para servidores MCP stdio, e verificação de compatibilidade de versão do SDK MCP. O produto em si (vault de conhecimento Python) é redundante com o zylos-rag e não portável para a stack Rust.
- Já no plano: F22 (22.2, 22.3, 22.5), F27A (27.2, 27.6), 35.6

✓ Servidor MCP stdio com FastMCP expõe ferramentas de vaults/documentos com cache de injeção LRU por sessão — `loredocs/server.py` · `_InjectionCacheEntry`
✓ Sanitização robusta de consultas FTS5 (frases, prefixo, operadores AND/OR/NOT) para SQLite MATCH — `loredocs/fts_query.py` · `sanitize_fts_query`
✓ Watchdog de ociosidade que libera recursos em vez de matar o processo quando o cliente mantém o pipe aberto — `loredocs/idle_watchdog.py` · `IdleWatchdog`
✓ Guarda de compatibilidade que compara versão do SDK MCP instalada com versão testada, com status estruturado — `loredocs/compat_check.py` · `check`
✓ Validação offline de licença Ed25519 com revogação e persistência durável — `loredocs/license.py` · `validate_license_key`
✓ CLI completa de vaults e documentos (criar, listar, arquivar, restaurar) sobre SQLite — `loredocs/cli.py` · `VaultStorage`
✓ Importação do Notion com checkpoint e retomada — `loredocs/cli.py` · `import_notion`
✗ Busca semântica com embeddings e backfill de embeddings de documentos — `loredocs/semantic_search.py` · `semantic_search`

### kakarot-dev/deepmiro — descartar

- Código: 208 arquivos, 38 KB; linguagens: py 60 arq., vue 39 arq., ts 32 arq., sh 2 arq., mjs 1 arq.; licença detectada: AGPL (modelo: AGPL-3.0)
- Serve ao zylos: nada — é simulação social de personas em Python/TS/Vue, sem código Rust; os mecanismos adjacentes (servidor MCP com sessões, retry de erros transitórios, sidecar de embeddings) já são cobertos pelo plano F27A e F22, e a licença AGPL-3.0 é viral.
- Já no plano: 27A/27.1 (servidor MCP completo), 27.5 (recursos e prompts), F22 (embeddings e busca), F31 (coordenador de agentes)

✓ Servidor MCP em TypeScript com transporte stdio e HTTP Streamable, sessões por UUID com TTL e autenticação por chave/origin — `mcp-server/src/index.ts` · `startHttpTransport`
✓ Registro de ferramentas MCP (criar/cancelar/consultar simulações) e recurso de leitura por URI 'prediction://latest' com notificações de atualização — `mcp-server/src/server.ts` · `createMcpServer`
✓ Backend Flask com pipeline de documentos: upload, geração de ontologia por LLM e construção de grafo em tarefa assíncrona — `engine/app/api/graph.py` · `generate_ontology`
✓ Sidecar FastAPI que carrega TWHIN-BERT uma vez por pod e serve embeddings 768-dim por HTTP para subprocessos de simulação — `twhin-sidecar/twhin_sidecar/main.py` · `_load_model`
✓ Erros MCP tipados com conversão para McpError e retry exponencial para falhas transitórias (429, 5xx, ECONNREFUSED) — `mcp-server/src/errors/index.ts` · `withRetry`
✓ Simulações com máquina de estados de ciclo de vida persistida, com watchdog e eventos — `engine/app/services/lifecycle/store.py` · `lifecycle`
✓ Frontend Vue com painel de grafo e feed de ações dos agentes da simulação — `web/src/components/GraphPanel.vue` · `GraphPanel`
✓ Skill de predição empacotada como plugin do Claude Code com polling em segundo plano — `skills/predict/SKILL.md` · `predict`

### kamesh231/billingplane — descartar

- Código: 18 arquivos, 3 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada de estrutural; no máximo a ideia de um verificador consultivo por padrão antes de escrever arquivos, que o zylos já planeja de forma mais forte no egress (F14.3), no detector de injeção (F14.7) e nos ganchos do laço do agente (37.3).
- Já no plano: F14.3, F14.7, 26.3, 37.3

✓ Script de pré-escrita que examina o conteúdo passado via $1 e conta violações em uma variável antes de permitir a escrita — `hooks/scripts/check-billing-safety.sh` · `FILE_CONTENT`
✓ Detecta chaves secretas do Stripe hardcoded com a regex 'sk_(live\|test)_[a-zA-Z0-9]{10,}' (Regra 2) — `hooks/scripts/check-billing-safety.sh` · `sk_(live\|test)_[a-zA-Z0-9]{10,}`
✓ Verifica se handler de webhook assina o evento, exigindo a presença de constructEvent/constructEventAsync (Regra 7) — `hooks/scripts/check-billing-safety.sh` · `constructEvent`
✓ Sinaliza mudança de estado de cobrança em handler de success URL (Regra 5) e dedução de saldo não atômica (Regra 15) — `hooks/scripts/check-billing-safety.sh` · `VIOLATIONS`
✓ É explicitamente consultivo: nunca bloqueia, sempre sai com exit 0 — `hooks/scripts/check-billing-safety.sh` · `exit 0`

### karl-cta/meeting-bots — descartar

- Código: 38 arquivos, 6 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (contagem/custo por subagente já coberto por F25.2 e 16.7/37.7 no plano)

✓ O repositório é quase todo Markdown: 36 dos 38 arquivos são definições de personas de subagentes em .md para plugin do Claude Code, sem lógica própria — `plugins/meeting-bots/agents/dev-boss.md` · `dev-boss`
✓ Hook PostToolUse que filtra tool_name == "Agent", extrai usage do tool_response e grava uma linha JSON por chamada de subagente em .meeting-bots-tokens.jsonl — `plugins/meeting-bots/hooks/log-tokens.py` · `main`
✓ Hook Stop que agrega o ledger JSONL, calcula custo com tabela PRICING (opus-4.7/sonnet-4.6) e anexa seção '## Token report' ao transcript em Markdown — `plugins/meeting-bots/hooks/finalize-tokens.py` · `main`
✓ O custeio é um cálculo simples de tabela fixa (fresh*in + cache_w + cache_r + out)/1_000_000, sem integração com gateway ou faturamento — `plugins/meeting-bots/hooks/finalize-tokens.py` · `cost_for`
✓ Mapeamento de modelo é hardcoded por sufixo do nome do subagente (boss → opus, resto → sonnet) — `plugins/meeting-bots/hooks/finalize-tokens.py` · `model_for`
✗ Infra de plugin é só manifestos JSON do marketplace do Claude Code, não um mecanismo de orquestração — `plugins/meeting-bots/.claude-plugin/plugin.json` · `plugin`
✗ A 'reunião' em si é skill em Markdown, sem código executável — `plugins/meeting-bots/skills/meeting/SKILL.md` · `SKILL`

### karolusd/fellowship — descartar

- Código: 247 arquivos, 83 KB; linguagens: py 14 arq., mjs 10 arq., sh 3 arq., js 1 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um plugin de prompts/hooks para o Claude Code, não biblioteca Rust. Apenas ideias conceituais (gate de plano antes de editar, detecção de drift de docs, eval com baseline) já aparecem no plano (F14, F34.2, F37).
- Já no plano: F14.1 (gate antes de editar ~ laço de governança), F34.2 (regressão a partir de rastro), F34.2/F37.3 (avaliações e ganchos do laço), F37.12 (skills); detecção de subagente ~ F37.13

✓ Hooks em JavaScript que monitoram a janela de contexto do Claude Code e emitem avisos de Warning/Critical em limiares fixos, com estado por sessão em arquivo temporário — `hooks/fellowship-context-monitor.mjs` · `WARNING_THRESHOLD`
✓ SessionStart hook que injeta status do projeto (commits recentes, itens do quest-log, memórias) via stdout do hook, com marcador de sessão gravado por write-then-rename — `hooks/fellowship-opener-session-start.mjs` · `writeMarker`
✓ Gate PreToolUse que impede subagente de editar sem arquivo de plano (gimli-plan-*.md), com mecanismo de detecção de subagente por marcador de sessão — `hooks/fellowship-plan-gate.mjs` · `isSubagentContext`
✓ SessionEnd hook que faz reconciliação de status de artefatos (Status: DONE/APPROVED no transcript), ledger JSONL e arquivamento de specs/plans/handoffs — `hooks/fellowship-session-end.mjs` · `parseFrontmatter`
✓ Runner de avaliação que dirige conversas multi-turno via `claude --print --continue` e compara assertivas contra baseline para detectar regressões — `evals/voice-persistence/run.mjs` · `driveConversation`
✓ Servidor WebSocket/HTTP em Node puro para o agente publicar telas de exploração visual e receber eventos do usuário — `skills/visual-exploration/scripts/server.cjs` · `decodeFrame`
✓ Hook de SessionStart que verifica drift da árvore docs/fellowship contra um conjunto canônico de diretórios — `hooks/fellowship-drift-check-session-start.mjs` · `CANONICAL_TOP_LEVEL`

### karpathy/llm-council — descartar

- Código: 39 arquivos, 31 KB; linguagens: py 7 arq., jsx 7 arq., js 3 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório)
- Serve ao zylos: Nada além de confirmação de design: o padrão de respostas paralelas com ranking anonimizado e síntese final já está coberto e de forma mais robusta pelo item 34.11 (conselho multiprovedor com quórum e divergência registrada). A persistência em JSON e o parsing por regex são inferiores ao que o plano já prevê.
- Já no plano: 34.11 (conselho multiprovedor com quórum e limite por provedor); tangencialmente 37.9 (conselheiro) e 35.8 (contexto em camadas)

✓ Orquestra 3 estágios: coleta respostas paralelas dos modelos, cada modelo ranking anonimizado (Response A/B) e um chairman sintetiza a resposta final — `backend/council.py` · `run_full_council`
✓ Consultas aos modelos via OpenRouter com httpx e execução paralela com asyncio.gather, retornando None em falha — `backend/openrouter.py` · `query_models_parallel`
✓ Ranking dos modelos é extraído por regex do texto livre ('FINAL RANKING:' seguido de 'Response X'), sem formato estruturado — `backend/council.py` · `parse_ranking_from_text`
✓ Agrega rankings calculando posição média por modelo e ordenando do melhor para o pior — `backend/council.py` · `calculate_aggregate_rankings`
✓ API FastAPI com endpoint SSE que transmite o progresso dos 3 estágios como eventos stage1_start/complete etc. — `backend/main.py` · `send_message_stream`
✓ Persistência de conversas em arquivos JSON por UUID num diretório de dados, sem banco — `backend/storage.py` · `save_conversation`
✓ Modelos do conselho fixados em lista de identificadores OpenRouter e chairman fixo, lidos de variáveis de ambiente só para a chave — `backend/config.py` · `COUNCIL_MODELS`

### keepgoing-dev/claude-plugin — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (a área de skills já é coberta por 37.12 e 32.9, mas este repositório não acrescenta código a elas)

✓ Arquivos de documentação dominam o repositório (CLAUDE.md, README.md, CHANGELOG.md), confirmando natureza de conteúdo e não de código — `CLAUDE.md` · `CLAUDE.md`
✗ Árvore com 14 arquivos e nenhum byte de código em nenhuma linguagem; só JSON de configuração e Markdown — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills são definidas apenas como arquivos SKILL.md (briefing, handoff, hot, progress, reentry, save), sem implementação — `skills/save/SKILL.md` · `SKILL.md`
✗ Hooks declarados só como configuração JSON, sem código que os implemente — `hooks/hooks.json` · `hooks.json`
✗ Configuração de servidor MCP apenas referenciada em JSON, sem servidor próprio — `.mcp.json` · `.mcp.json`
✗ Registro no marketplace do Claude Code, ou seja, é conteúdo para aquela plataforma, não um motor reaproveitável — `.claude-plugin/marketplace.json` · `marketplace.json`

### keitashimoda24-maker/devils-advocate — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Definição do agente é um prompt em markdown, não código — `agents/devils-advocate.md` · `devils-advocate`
✓ Comando é um prompt em markdown, não implementação — `commands/devils-advocate.md` · `devils-advocate`
✗ Árvore contém apenas um plugin de Claude Code com manifest JSON e dois arquivos markdown, sem fonte executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Resumo declara 5 arquivos, 0 KB e nenhuma linguagem de código — `README.md` · `README.md`
✗ Sem trechos de código central: 'nenhum arquivo de código encontrado' — `LICENSE` · `LICENSE`

### kennethleungty/claude-music — descartar

- Código: 48 arquivos, 93 KB; linguagens: sh 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Controlador único de áudio em bash que detecta player (mpv/ffplay/afplay), gerencia PID e estado em JSON — `scripts/music-controller.sh` · `detect_player`
✓ Hook de início de sessão que injeta contexto de plataforma e tenta instalar mpv e yt-dlp automaticamente — `hooks/session-start.sh` · `escape_for_json`
✓ Hook de prompt com easter egg por palavra-chave sem LLM — `hooks/prompt-check.sh` · `USER_INPUT`
✓ Detecção de plataforma (SO, WSL, gerenciador de pacotes, backend de áudio) emitida como JSON — `scripts/platform-detect.sh` · `detect_platform`
✓ Verificação/correção de áudio no WSL e teste de som com múltiplos backends — `scripts/setup-audio.sh` · `check_audio`
✓ Status line do Claude Code mostrando agora tocando, modelo e porcentagem de contexto — `scripts/statusline.sh` · `json_val`
✗ Hook de fim de sessão que mata player, watchdog e timer pomodoro e limpa state.json — `hooks/session-end.sh` · `kill_player`

### kennethleungty/code-music — descartar

- Código: 48 arquivos, 93 KB; linguagens: sh 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um plugin de música em bash, sem relação com agentes, gateway ou orquestração. O único padrão tangencial — hooks de ciclo de sessão com saída JSON e listas de palavras-chave determinísticas sem LLM — já é coberto de forma mais completa pelo item 37.3 (ganchos do laço do agente).
- Já no plano: 37.3 (ganchos do laço do agente) cobre o único mecanismo tangencial; o resto é domínio fora do escopo

✓ Controller único de áudio com helpers de JSON com fallback jq/python3/sed e parser YAML mínimo embutido — `scripts/music-controller.sh` · `json_get`
✓ Autodetecção de player em ordem de prioridade (mpv, ffplay, afplay, play, mpv.exe, powershell.exe) com cache de resultado — `scripts/music-controller.sh` · `detect_player`
✓ Watchdog em subshell que mata o player quando o TTY do terminal desaparece, evitando o PID efêmero do Bash tool — `scripts/music-controller.sh` · `start_watchdog`
✓ Função de limpeza que encerra watchdog e player via PID files e limpa o socket do mpv — `scripts/music-controller.sh` · `kill_player`
✓ Hook SessionStart que injeta contexto determinístico de plataforma/áudio na sessão e valida gênero contra lista branca para evitar injeção via preferências — `hooks/session-start.sh` · `escape_for_json`
✓ Hook UserPromptSubmit que lê JSON do stdin e dispara som por lista de palavras-chave sem LLM — `hooks/prompt-check.sh` · `grep`
✓ Detecção de plataforma/áudio (WSL1/2, PulseAudio, PipeWire, ALSA, WASAPI) emitindo JSON — `scripts/platform-detect.sh` · `detect_platform`
✓ Verificação e diagnóstico de áudio funcional, incluindo teste com tom gerado via mpv/ffplay/speaker-test — `scripts/setup-audio.sh` · `check_audio`

### kensho-technologies/spglobal-agent-skills — descartar

- Código: 22 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Manifesto de marketplace do Claude Plugin, sem implementação — `.claude-plugin/marketplace.json` · `marketplace`
✓ Plugin com configuração de servidor MCP declarada, mas nenhum servidor implementado no repo — `plugins/spglobal-plugin/.mcp.json` · `mcp`
✗ Repositório sem bytes de código em nenhuma linguagem; 22 arquivos, todos JSON de manifesto ou Markdown — `README.md` · `README`
✗ Skill 'earnings-preview-beta' é só SKILL.md com template de relatório em Markdown — `plugins/spglobal-plugin/skills/earnings-preview-beta/report-template.md` · `report-template`
✗ Skill 'funding-digest' com referências em Markdown, sem lógica — `plugins/spglobal-plugin/skills/funding-digest/references/sector-seeds.md` · `sector-seeds`
✗ Skill 'tear-sheet' com referências de pesquisa financeira em Markdown — `plugins/spglobal-plugin/skills/tear-sheet/references/equity-research.md` · `equity-research`
✗ Manifesto para Codex plugin também declarativo — `plugins/spglobal-plugin/.codex-plugin/plugin.json` · `plugin.json`

### keshab0310/agent-memory — descartar

- Código: 50 arquivos, 59 KB; linguagens: py 28 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouca coisa: a ideia de observações estruturadas condensadas em resumos e a métrica de taxa de acerto de cache de prompt já são cobertas pelos itens 22.5/34.20 (memória em camadas) e 37.7 (cache de prompt). O restante é Python específico de Claude/plano de assinatura, sem mecanismo novo para o plano.
- Já no plano: 22.5, 34.20, 35.8, 37.7, F22, F32.6

✓ Orquestrador deixa um modelo barato decompor o pedido num DAG de tarefas e executa com semáforo e propagação de falha de dependências — `src/orchestrator/router.py` · `Orchestrator`
✓ Agente base injeta contexto episódico da memória, chama a API Anthropic e grava observações extraídas de blocos XML <observation> — `src/agents/base.py` · `Agent`
✓ Condensador comprime N observações num resumo via LLM e marca as originais como condensadas — `src/memory/condenser.py` · `MemoryCondenser`
✓ Camada de cache de prompt com breakpoints em system prompt e contexto compartilhado e cálculo de economia — `src/cache/prompt_cache.py` · `build_cached_messages`
✓ Perfis estáticos por plano/modelo (pro, max, api, local) definindo orçamentos de memória e limites de saída — `src/profiles.py` · `ModelProfile`
✓ Rate limiter token-bucket thread-safe para RPM/TPM com retry exponencial — `src/cache/rate_limiter.py` · `RateLimiter`
✓ Adaptador para LLM local via endpoint OpenAI-compatível (Ollama) com condensação local — `src/agents/local_llm.py` · `LocalLLMAgent`
✓ Registro de tipos de agente (researcher, coder, reviewer, summarizer, planner) com prompts padrão — `src/agents/registry.py` · `get_agent_config`

### keygraphhq/shannon — descartar

- Código: 410 arquivos, 26 KB; linguagens: ts 215 arq., sh 3 arq.; licença detectada: AGPL (modelo: AGPL-3.0 (AGPL declarado; LICENSES traz ainda Apache-2.0 e MIT-Pi para partes))
- Serve ao zylos: Nada diretamente: é TypeScript/Node com licença AGPL, e os mecanismos genéricos (gate de timeout em tool call, auditoria append-only, confinamento de ferramentas, trace por turno) já existem nas fases F14, 34.1, 37.3 e no rastro do zylos. O pipeline SAST/pentest é domínio que o plano não persegue.
- Já no plano: 14.1-14.3 e 14.6 (governança e rastro de ferramentas), 34.1 (classificador de risco de comando), 37.3 (ganchos do laço do agente), 37.14 (trabalho em segundo plano monitorado)

✓ CLI de pentest com dois modos (local e npx via Docker), comandos start/stop/logs/scans, e que bloqueia execução como root/sudo e em Windows nativo (exige WSL2) — `apps/cli/src/index.ts` · `blockSudo`
✓ Probe experimental php2shell que roda só na CLI, sem worker/Docker, com confirmação e exit code não-zero para CI quando detecta o vetor — `apps/cli/src/exp-php2shell/run.ts` · `runExpPhp2shell`
✓ Sistema de auditoria crash-safe append-only com rastreamento de métricas por sessão de pentest — `apps/worker/src/audit/index.ts` · `AuditSession`
✓ Extensão que intercepta todo tool call de bash e bloqueia execução sem timeout ou acima de 600s, devolvendo mensagem corretiva ao modelo — `apps/worker/src/ai/extensions/bash-timeout/index.ts` · `evaluateBashTimeout`
✓ Executor de agente (pi) com sistema de permissões, geração estruturada e emissor de trace de turnos — `apps/worker/src/ai/pi/permission-system.ts` · `permission-system`
✓ Ferramentas de repositório com confinamento (orçamento de operações e arquivo confinado) para o agente SAST Capella — `apps/worker/src/ai/sast/capella/tools/index.ts` · `RepositoryConfinement`
✓ Serviços de domínio puros sem dependência de Temporal, com DI container e gerenciamento git com rollback de workspace — `apps/worker/src/services/index.ts` · `AgentExecutionService`
✓ Pipeline SAST em fases (arquitetura, calibrate, critic, dedupe, plan, triage, threat_model) com workflows e activities do Temporal e exportação SARIF — `apps/worker/src/ai/sast/capella/temporal/workflow.ts` · `workflow`
✓ Barrel de tipos compartilhados do worker (audit, config, metrics, result) — `apps/worker/src/types/index.ts` · `activity-logger`

### kienbui1995/magic-powers — descartar

- Código: 345 arquivos, 35 KB; linguagens: sh 13 arq., js 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O binário npm é só um launcher que executa o script shell de instalação; não há lógica de agentes em código — `bin/magic-powers.js` · `execSync`
✓ A 'conversão' para outras ferramentas é cópia/transformação de arquivos Markdown via shell, não um protocolo de interoperabilidade — `scripts/convert.sh` · `convert_codex`
✓ Auditoria de segurança baseada em greps de padrões (segredos, injeção de prompt, exfiltração) sobre texto Markdown — `scripts/security-audit.sh` · `audit_file`
✓ Validação de formato das skills só confere frontmatter, seções e tamanho mínimo do arquivo — `scripts/quality-audit.sh` · `check_skill`
✓ Verifica referências quebradas entre skills pelo prefixo 'magic-powers:' — `scripts/link-audit.sh` · `check_refs_in_file`
✓ Instalador detecta a ferramenta alvo (Cursor, Codex, Kiro etc.) e copia os Markdowns convertidos para os diretórios dela — `scripts/install.sh` · `detect_tool`
✓ Setup gera CLAUDE.md e skill de convenções detectando stack por existência de arquivos (Cargo.toml, package.json), sem analisar código — `scripts/setup.sh` · `detect`
✓ Não há nenhum arquivo .rs, .py ou outro código de execução de agentes na árvore — só sh, js e mjs — `package.json` · `magic-powers`

### kilo-org/kilocode — descartar

- Código: 11296 arquivos, 75 KB; linguagens: ts 3274 arq., tsx 1004 arq., kt 742 arq., mjs 29 arq., sh 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F27 (agentes externos/MCP/ACP), F31 (projetos com coordenador), F37 (paridade com Claude Code) já cobrem o que o kilocode faz; a base é opencode, sem nada em Rust para reaproveitar

✓ Registro de agentes como serviço Effect com estado em Map, seleção de agente padrão e exclusão de subagentes da seleção — `packages/core/src/agent.ts` · `AgentV2`
✓ Geração de clientes (Effect e Promise) a partir de um contrato HttpApi, com detecção de colisões de nomes e esquemas de erro por status — `packages/httpapi-codegen/src/index.ts` · `compile`
✓ Cliente SQLite sobre node:sqlite com WAL, semáforo de conexão única e transações como aquisição interrompível — `packages/effect-sqlite-node/src/index.ts` · `SqliteClient`
✓ Gravação de HTTP/WebSocket em cassetes para testes, com política de redação e correspondência de requisições — `packages/http-recorder/src/index.ts` · `HttpRecorder`
✓ Cliente tipado gerado do servidor, com tipo de diff de arquivo para eventos de sessão — `packages/client/src/index.ts` · `FileDiffInfo`
✓ Console web em SolidJS com rotas de projetos, configuração e perfil — `packages/kilo-console/src/index.tsx` · `routes`
✗ Migração contínua v2 do upstream opencode com gate de portabilidade e testes em .mjs, não código de runtime — `.github/v2-port/gate.mjs` · `gate`

### klarity-ai/klarity-mcp — descartar

- Código: 82 arquivos, 16 KB; linguagens: py 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera e verifica manifestos de plugin (claude, codex, gemini) a partir de metadados, com --write e --check para detectar drift — `within_mcp/cli.py` · `build_manifest_texts`
✓ Constrói o manifesto do plugin Claude Code como dicionário estático com nome, versão, autor e ponteiro para .mcp.json — `within_mcp/builders.py` · `build_claude_plugin_manifest`
✓ Constrói a configuração do servidor MCP apontando para URL HTTP remota, sem implementar servidor — `within_mcp/builders.py` · `build_claude_mcp_config`
✓ Define dataclass congelada com metadados do produto (mcp_url=https://api.within.ai/mcp, oauth_resource) e caminhos de marketplace — `within_mcp/metadata.py` · `WithinMCPMetadata`
✓ Serializa payloads de manifesto em texto JSON com newline final — `within_mcp/builders.py` · `render_manifest`
✗ Teste único de empacotamento; só 5 arquivos Python em todo o repositório, o resto é documentação MDX e skills zipadas — `tests/test_packaging.py` · `test_packaging`

### kobiton/automate — descartar

- Código: 153 arquivos, 48 KB; linguagens: js 18 arq., sh 14 arq., ps1 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Wrapper bash que resolve binário da CLI do Kobiton em cache, carrega credenciais em formato INI e detecta qual host de IA (Claude/Copilot/Gemini/Codex) está chamando para atribuir identidade da sessão — `skills/run-interactive-session/scripts/run.sh` · `trim`
✓ Instalador idempotente que baixa build fixado (pin em CLI_VERSION) com verificação obrigatória de sha256 e instala o entry point ~/.kobiton/bin/kobiton (symlink ou exec-shim no Windows) — `scripts/install-cli.sh` · `download_version`
✓ Impõe a flag --hide em 'session create' e falha fechado se o build resolvido não suportar a flag, para não vazar bearer token no transcript do agente — `skills/run-interactive-session/scripts/run.sh` · `MISSING`
✓ Script que espelha skills/, assets/, scripts/ e hooks/ como arquivos reais em .codex/ (o instalador de plugins do Codex pula symlinks) e renderiza comandos slash como SKILL.md — `scripts/sync-codex-artifacts.js` · `syncCodexArtifacts`
✓ Renderização de comando markdown em skill Codex: reduz frontmatter a name/description e reescreve o caminho do próprio arquivo — `scripts/sync-codex-artifacts.js` · `renderCommandSkill`
✓ Sincroniza a versão do plugin em todos os manifests de hosts (Claude, Codex, Cursor, Gemini, server.json do MCP Registry) a partir do package.json, com gate no CHANGELOG — `scripts/sync-version.js` · `syncVersion`
✓ Build de catálogo combinado de definições de ferramentas MCP a partir dos YAML de tools/ — `scripts/build-tool-definitions.js` · `buildToolDefinitions`
✓ Publicação de pacote npm com dist-tag derivado da versão: estável só sai de refs/heads/main, canal de prerelease vira o próprio tag — `scripts/mcp-tools-dist-tag.js` · `distTagFor`

### koenvdheide/prep-compact — descartar

- Código: 13 arquivos, 4 KB; linguagens: tsx 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de um 'brief' estruturado (objetivo, próximo passo, arquivos, decisões, bloqueadores) como instruções de compactação é um detalhe útil para o 37.6/34.20, mas o código em si é um plugin TS específico da API de plugins do Claude Code, com ~4 KB e um único arquivo real; nada mecanicamente reaproveitável.
- Já no plano: 37.6 (/contexto e /compactar com foco, compactação ociosa), 34.20 (memória em três camadas), 32.6/37.3 (ganchos do laço do agente)

✓ Define uma constante BRIEF com instruções de preservação (objetivo, próximo passo, arquivos, decisões, bloqueadores, estado) anexada às instruções de compactação — `hooks/register.tsx` · `BRIEF`
✓ Gancho em session.compact que mescla instruções do usuário com o BRIEF e chama next — `hooks/register.tsx` · `register`
✓ Aviso quando o contexto passa de 45% da janela (WARN_AT_PERCENT), sem depender de contagem de tokens fixa — `hooks/register.tsx` · `WARN_AT_PERCENT`
✓ Gancho session.measure lê a porcentagem de uso do contexto e ativa/desativa o aviso — `hooks/register.tsx` · `offer`
✓ Renderiza um componente Button acima do prompt que roda /compact ao ser clicado — `hooks/register.tsx` · `ui.render`
✓ Limpa o aviso em session.end para que /clear não mantenha nudge obsoleto — `hooks/register.tsx` · `session.end`
✓ Testes de hooks e medição presentes na árvore — `hooks/compact.test.ts` · `compact`

### kompassdev/kompass — descartar

- Código: 222 arquivos, 36 KB; linguagens: ts 30 arq., sh 3 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F37 (37.1 zylos cuida dos próprios PRs, 37.3 ganchos do laço, 37.12 skills, 37.13 subagentes) e 34.5 (modo GitHub @zylos em PR/issue) já cobrem o que este repo faz

✓ Registra ferramentas de PR/ticket como wrappers que executam shell e delegam a definições criadas no core — `packages/opencode/index.ts` · `opencodeToolCreators`
✓ Cria ferramentas a partir de um registro de criadores filtrado pela configuração habilitada — `packages/core/tools/index.ts` · `createTools`
✓ Resolve agentes (worker, reviewer, planner) lendo prompts de arquivos Markdown e aplicando template — `packages/core/agents/index.ts` · `resolveAgents`
✓ Definições de comandos são pares descrição+templatePath (Markdown), sem lógica de execução própria — `packages/core/commands/index.ts` · `commandDefinitions`
✓ Plugin injeta agentes e comandos na configuração do opencode lendo definições resolvidas com cache — `packages/opencode/config.ts` · `applyAgentsConfig`
✓ Cache por projectRoot das configurações mescladas e definições resolvidas — `packages/opencode/cache.ts` · `loadMergedKompassConfig`
✓ Shell próprio sobre execFile do Node com escape e resultado estruturado — `packages/opencode/index.ts` · `createNodeShell`
✓ Logger do plugin que escreve no log do app do opencode e cai para console em falha — `packages/opencode/logging.ts` · `createPluginLogger`

### kondukto-io/semgrep-rules — descartar

- Código: 20 arquivos, 3 KB; linguagens: java 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Regras Semgrep para Dockerfile que detectam usuário root, ausência de healthcheck e stage de build ausente — `dockerfile/missing-healthcheck.yaml` · `missing-healthcheck`
✓ Regra de auditoria para rotinas WebSocket com verificação de origem ausente no framework Gorilla — `go/go.gorilla.security.audit.websocket-checkorigin-missing.yaml` · `websocket-checkorigin-missing`
✓ Arquivo Java propositalmente vulnerável usado como alvo de teste da regra de injeção de lookup do Log4j — `java/VulnerableLog4jExampleHandler.java` · `VulnerableLog4jExampleHandler`
✓ Arquivo Java de exemplo com XXE via JAXB/SAXParserFactory sem desativar entidades externas — `java/jaxb-xxe.java` · `XmlToObject`
✓ Regra Semgrep para SQL injection simples em Laravel/PHP — `php/lang/laravel/security/simple-sql-injection.yaml` · `simple-sql-injection`
✓ Regra de desserialização insegura genérica em PHP — `php/lang/security/insecure-deserialization.yaml` · `insecure-deserialization`
✓ Código de controle Java com caso vulnerável e caso corrigido de path traversal em servlet, marcado com 'ruleid' e 'ok' — `java/x-forwarded-for-control.java` · `doPost`

### kosiakmd/artillery-mcp — descartar

- Código: 61 arquivos, 82 KB; linguagens: ts 31 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em TypeScript com transporte stdio via SDK oficial @modelcontextprotocol — `src/server.ts` · `McpServer`
✓ Executa testes de carga montando argumentos do CLI (run, run-fargate) como processo filho — `src/lib/artillery.ts` · `runTestFromFile`
✓ 20 ferramentas MCP tipadas (rodar teste, parsear resultados, salvar configs, wizard) registradas uma a uma — `src/tools/index.ts` · `RunTestFromFileTool`
✓ Descoberta de config de projeto caminhando diretórios acima do cwd (até 32 níveis) — `src/lib/config-loader.ts` · `walkUp`
✓ Agrupamento configurável de contadores por regras de regex em buckets — `src/lib/counter-breakdown.ts` · `buildCounterBreakdown`
✓ CLI de scaffolding idempotente que cria config e SKILL.md para agentes — `src/init.ts` · `runCli`
✗ Envolve o binário externo do Artillery, detectando-o no PATH antes de iniciar — `src/lib/artillery.ts` · `ArtilleryWrapper.detectBinary`
✗ Armazenamento de configurações salvas em arquivos com índice JSON e escrita atômica (tmp+rename) — `src/lib/config-storage.ts` · `ConfigStorage.writeIndex`

### kosiakmd/artillery-mcp-plugin — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore não contém nenhum arquivo de código executável; os resumos dizem 'nenhum arquivo de código encontrado' e 'Linguagens (bytes de código): nenhuma' — `README.md` · `artillery-mcp`
✓ O repositório é empacotado como plugin/skill para o Claude Code (manifestos de plugin e marketplace), não uma ferramenta Rust ou de servidor autônoma — `plugins/artillery-mcp/.claude-plugin/plugin.json` · `artillery-mcp`
✓ O conteúdo principal é um SKILL.md, isto é, documentação de skill em Markdown, não lógica implementada — `plugins/artillery-mcp/skills/artillery-mcp/SKILL.md` · `artillery-mcp`
✓ Há um workflow de CI apenas para validar o formato do plugin, não para compilar ou testar código — `.github/workflows/validate.yml` · `validate`
✗ O repositório é distribuído via índice de marketplace de plugins, confirmando que é um pacote de instruções e não uma biblioteca — `.claude-plugin/marketplace.json` · `marketplace`
✗ A existência de checklist de release e LICENSE confirma que é um artefato de publicação documental, sem mecanismo reaproveitável — `RELEASE_CHECKLIST.md` · `RELEASE_CHECKLIST`

### kotaroyamame/formal-agent-contracts — descartar

- Código: 248 arquivos, 83 KB; linguagens: ts 36 arq., mjs 4 arq., js 2 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que extrai blocos VDM-SL de Markdown e os verifica com VDMJ via spawnSync, classificando blocos como module/wrapped/fragment com marcadores de opt-out — `scripts/check-skill-vdmsl.mjs` · `collectBlocks`
✓ Gera mutações de operadores (ex. <= para <) em código TypeScript e roda Jest para medir taxa de mutantes mortos — `eval/scripts/mutation-test-runner.js` · `generateMutations`
✓ Classificação de resultados do Jest exigindo evidência de execução (eventos run_start/run_finish/hook_failure) para não contar falha de infra como mutante morto — `eval/scripts/mutation-test-runner.js` · `classifyJest`
✓ Ponte de compatibilidade TS que apenas reexporta a implementação JS (300 bytes) — `eval/scripts/mutation-test-runner.ts` · `main`
✓ Runner de avaliação heurística por palavras-chave (M1, M2, M4, M6) que apenas re-agrega métricas históricas, sem rodar testes — `eval/scripts/eval-runner.ts` · `scoreM1`
✓ Regenera evidências do exemplo rodando VDMJ (PO e QuickCheck), z3 em SMT-LIB e testes npm, gravando verification.json com sha256 — `scripts/regenerate-example-evidence.mjs` · `seededVariant`
✓ Lint de documentação com lista de padrões proibidos e verificação de contagem de skills — `scripts/lint-docs.mjs` · `loadAllowList`
✓ Verifica que blocos de instalação do plugin são idênticos em README, docs e dicionários do site companheiro — `scripts/lint-install-block.mjs` · `MUST_HAVE_COMMUNITY`

### koz-tv/viral-launch-pipeline — descartar

- Código: 34 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Protocolo de orquestração descrito apenas como documento de referência, sem implementação — `skills/viral-launch/references/orchestrator-protocol.md` · `protocol`
✓ Esquema de artefatos só em Markdown, sem schema executável — `skills/viral-launch/references/artifact-schema.md` · `schema`
✓ Templates de busca em texto para pesquisa manual, sem código de rede — `skills/viral-launch/references/search-query-templates.md` · `templates`
✓ Template de envio de submissões em docs, sem automação — `docs/submission-templates.md` · `templates`
✓ Licença MIT declarada no repositório — `LICENSE` · `MIT`
✗ Repositório é empacotado como plugin do Claude (marketplace/plugin), não biblioteca nem ferramenta Rust — `.claude-plugin/plugin.json` · `plugin`
✗ Conteúdo central é um skill com SKILL.md e 21 prompts de escrita em Markdown — `skills/viral-launch/SKILL.md` · `SKILL`
✗ Prompts são texto fixo por papel de redator/revisor (ex.: especialista em controvérsia), sem lógica — `skills/viral-launch/prompts/14_controversy_specialist.md` · `prompt`

### ksimback/hermes-ecosystem — descartar

- Código: 1265 arquivos, 36 KB; linguagens: js 54 arq., py 2 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Site estático gerado: build script que atualiza páginas HTML e commita artefatos gerados, não lógica de agentes — `lib/build-artifacts.js` · `stageGeneratedArtifacts`
✓ Classificação de saúde de catálogo de repositórios via GitHub GraphQL (repos mortos/renomeados), função de diretório de ecossistema — `lib/catalog-health.js` · `findDeadRepos`
✓ Store de chunks RAG próprio com embeddings em float32 bruto em .bin, para o site responder perguntas — `lib/chunk-store.js` · `parseChunkStore`
✓ Fatiamento de Markdown em chunks com sobreposição para embeddings (splitter, não memória de agente) — `lib/chunk-text.js` · `chunkText`
✓ Coleta de estrelas de repositórios via GraphQL em lotes concorrentes — `lib/github-stars.js` · `fetchGitHubStars`
✓ Escala de concorrência genérica para chamadas de API, não orquestração de agentes — `lib/bounded-concurrency.js` · `mapWithConcurrency`
✓ Escrita atômica de JSON com retry de rename para Windows, ponto de checkpoint do pipeline de build — `lib/json-checkpoint.js` · `writeJsonCheckpoint`
✓ Conjunto de workflows de CI para auditar o catálogo de plugins/repos sugeridos, não runtime de agentes — `.github/workflows/audit-plugins.yml` · `audit-plugins`

### kubernetes-sigs/agent-sandbox — descartar

- Código: 2069 arquivos, 92 KB; linguagens: go 181 arq., py 115 arq., ts 19 arq., sh 7 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco além de referências de design: a ideia de ExecutionPolicy com tetos de tempo/saída e o reaper de processos órfãos dialogam com os itens 17.x e 20.x do plano, mas o código é Go, dependente de cluster Kubernetes, e o zylos já planeja executores nativos (Landlock/Seatbelt/Job Object) em vez de pods.
- Já no plano: F17 (17.1–17.12 executores e sandbox nativo), F20 (20.1 supervisor/daemon), 34.23 (sandbox persistente)

✓ Daemon sandboxd executa processos dentro do sandbox via gRPC ProcessService com streaming de stdout/stderr e API REST de filesystem — `packages/sandboxd/cmd/sandboxd/main.go` · `run`
✓ Servidor do sandbox confina operações a um RootDir obrigatório e aplica ExecutionPolicy com limites de tempo e de bytes de saída — `packages/sandboxd/pkg/server/server.go` · `New`
✓ Encerramento gracioso que manda SIGTERM, espera grace period e depois SIGKILL a todos os processos filhos registrados — `packages/sandboxd/pkg/server/server.go` · `ShutdownProcesses`
✓ Reaper de processos órfãos quando o daemon é PID 1 (coleta de netos re-parentados) — `packages/sandboxd/cmd/sandboxd/main.go` · `RunReaper`
✓ Autenticação por bearer token comparando digest SHA-256 via interceptors gRPC e middleware REST — `packages/sandboxd/pkg/server/server.go` · `GRPCServerOptions`
✓ Controller de Sandbox/SandboxClaim/SandboxWarmPool com warm pool, reabastecimento com pacing e grace periods configuráveis — `cmd/agent-sandbox-controller/main.go` · `main`
✓ Validação do endereço do Gateway para prevenir SSRF (rejeita path, query, userinfo e hostnames inválidos) — `clients/go/sandbox/gateway.go` · `extractGatewayAddress`
✓ Cliente Go de sandbox com estratégias de conexão, port-forward, túneis e operações de arquivos e processos — `clients/go/sandbox/sandbox.go` · `gatewayStrategy`

### kubernetes/autoscaler — descartar

- Código: 8865 arquivos, 68 KB; linguagens: go 3374 arq., sh 59 arq., py 7 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Controller balancer reconcilia CRDs Balancer ajustando réplicas de alvos via scale subresource — `balancer/pkg/controller/core.go` · `ProcessBalancer`
✓ Cluster Autoscaler roda laço periódico de autoscaling com ScanInterval ou loop frequente — `cluster-autoscaler/main.go` · `RunAutoscalerOnce`
✓ Leader election via Lease do Kubernetes para instância única do autoscaler — `cluster-autoscaler/main.go` · `leaderelection.NewLeaderElector`
✓ Admission controller do VPA muta pods com recomendações de recursos via webhook HTTPS — `vertical-pod-autoscaler/pkg/admission-controller/main.go` · `NewAdmissionServer`
✓ Recomendador do VPA calcula recomendações de CPU/memória observando histórico de pods — `vertical-pod-autoscaler/pkg/recommender/main.go` · `NewRecommenderController`
✓ Updater do VPA despeja pods conforme recomendações com rate limit de eviction e suporte a atualização in-place — `vertical-pod-autoscaler/pkg/updater/main.go` · `NewUpdater`
✓ Nanny do addon-resizer ajusta recursos de um pod 'nanny' com estimador — `addon-resizer/nanny/nanny_lib.go` · `Estimator`
✗ Provedores de nuvem são plugáveis via import em branco com build tags — `cluster-autoscaler/cloudprovider/router` · `cloudprovider`

### kucherenko/gangsta — descartar

- Código: 118 arquivos, 33 KB; linguagens: sh 4 arq., js 2 arq., ts 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um pacote de prompts e hooks para editores de código, sem lógica de execução, sandbox, memória ou gateway; o zylos já cobre skills (37.12), subagentes (37.13) e hooks do laço do agente (37.3) de forma nativa em Rust.
- Já no plano: 37.12, 37.13, 37.3

✓ Plugin para OpenCode registra skills e agentes lendo diretórios de Markdown e injeta bootstrap no system prompt — `.opencode/plugins/gangsta.js` · `setup`
✓ Parser próprio de frontmatter YAML (subconjunto: escalares, block scalars com chomping) — `.opencode/plugins/gangsta.js` · `parseFrontmatter`
✓ Extensão pi.dev apenas concatena um prompt de bootstrap ao systemPrompt do agente — `.pi/extensions/gangsta/index.ts` · `GANGSTA_BOOTSTRAP_PROMPT`
✓ Shim de entrada para instalação por diretório no OpenCode — `index.js` · `default`
✓ Script valida manifest do plugin Claude Code contra schema JSON e prefixo './' nos caminhos — `scripts/validate-manifest.sh` · `Draft7Validator`
✓ Hook de shell que arquiva 'Heists' concluídos em vault/, mortos em boneyard/, reescrevendo referências via git — `scripts/check-vault-sweep.sh` · `checkpoint`
✓ Teste que verifica contrato V1 e V2 do plugin OpenCode com contexto falso — `scripts/check-opencode-plugin.mjs` · `parseFrontmatter`
✗ Hierarquia de agentes (Don, Consigliere, Underboss, Capo) é só texto de prompt, sem código de orquestração — `agents/associate.md` · `SKILL.md`

### kudosity/kudosity-claude-sms-plugin — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório com 13 arquivos e nenhum byte de código em nenhuma linguagem; a árvore só tem JSON, Markdown e .gitignore — `README.md` · `kudosity-claude-sms-plugin`
✓ Configuração MCP declarativa em JSON, sem servidor implementado no repositório — `.mcp.json` · `mcpServers`
✓ Instruções de skill em Markdown, não implementação — `skills/send-sms/SKILL.md` · `send-sms`
✓ Definição de agente em Markdown, sem lógica em Rust/outra linguagem — `agents/kudosity-assistant.md` · `kudosity-assistant`
✓ Comando de setup documentado em Markdown — `commands/setup.md` · `setup`
✓ Changelog e licença MIT presentes, mas nenhum fonte — `CHANGELOG.md` · `CHANGELOG`
✗ Manifesto de plugin do Claude Code (marketplace), não código executável — `.claude-plugin/marketplace.json` · `plugin.json`

### kyoon3/claude-strategy-pack — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Contém apenas definições de personas em Markdown, como agente de crítica de negócio — `agents/business-critic.md` · `business-critic`
✓ Contém persona de agente de gerente de produto em Markdown — `agents/pm.md` · `pm`
✓ Contém persona de agente de consultoria de produto em Markdown — `agents/product-advisor.md` · `product-advisor`
✓ Comandos são arquivos Markdown para o Claude Code, não implementação executável — `commands/align.md` · `align`
✓ Comando em Markdown para invocar a persona de crítica de negócio — `commands/business-critic.md` · `business-critic`
✗ Repositório sem bytes de código em nenhuma linguagem de programação; total de 13 arquivos, todos .md, .json ou de metadados — `README.md` · `agents/pm.md`
✗ Manifesto de marketplace do plugin Claude, sem lógica — `.claude-plugin/marketplace.json` · `plugin.json`

### l-filice89/agentic-guardrails — descartar

- Código: 2063 arquivos, 77 KB; linguagens: py 58 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Python 'story-automator' com comandos como parse-epic, monitor-session e tmux-wrapper, sem relação com guardrails de agentes — `.agents/skills/bmad-story-automator/src/story_automator/cli.py` · `main`
✓ Helpers de orquestração baseados em arquivos de estado Markdown com frontmatter e marker JSON com heartbeat, não em runtime de agentes — `.agents/skills/bmad-story-automator/src/story_automator/commands/orchestrator.py` · `cmd_orchestrator_helper`
✓ Marcador ativo em arquivo JSON com heartbeat e pid, atualizado por escrita atômica — `.agents/skills/bmad-story-automator/src/story_automator/commands/orchestrator.py` · `_marker`
✓ Merge estrutural de configuração TOML em quatro camadas para o framework BMAD — `_bmad/scripts/resolve_config.py` · `deep_merge`
✓ Resolução de customização por skill em três camadas (defaults, team, user) — `_bmad/scripts/resolve_customization.py` · `load_toml`
✓ Scanner que enumera skills irmãs com customize.toml e classifica superfície agent/workflow — `.agents/skills/bmad-customize/scripts/list_customizable_skills.py` · `scan_skills`
✗ Massa dominante do repositório (~2000 arquivos) são SKILL.md, templates e CSVs de prompts do BMAD, não código executável — `.agents/skills/bmad-story-automator/SKILL.md` · `SKILL.md`

### labring/fastgpt — descartar

- Código: 9976 arquivos, 38 KB; linguagens: ts 3162 arq., tsx 1088 arq., java 164 arq., mjs 27 arq., go 23 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada direto: o zylos é Rust com SQLite, não precisa de DAL multi-dialeto Mongo/OceanBase nem de BullMQ/Redis. As ideias de lease e fechamento ordenado já constam do plano (lease de execução no F26.5, encerramento limpo no F18.7).
- Já no plano: 26.5 (lease de execução), 18.7 (encerramento limpo), 18.3 (migrações versionadas), 34.23/35.x não aplicáveis; orquestração/RAG/skills cobertos por F22, F27, F31 e F37.12/37.13

✓ Runtime de banco em nível de processo com roteamento de dialeto (mongo/oceanbase), topologia de réplica de leitura e pool de log separado, com limiares de query lenta de 500ms/2000ms — `packages/dal/db/runtime.ts` · `DbRuntime`
✓ Configuração idempotente do runtime com chave de topologia e fail-closed ao trocar dialeto, suportando HMR do Next.js — `packages/dal/db/runtime.ts` · `configureDbRuntime`
✓ Middleware de observabilidade para Schemas Mongoose que cronometra operações e reporta ao recordOperation do runtime — `packages/dal/db/mongo/runtime.ts` · `installDalMongoObservabilityMiddleware`
✓ Runtime OceanBase com pools Kysely/mysql2 de criação lazy, réplica de leitura só para leitura não-transactional e fechamento idempotente — `packages/dal/db/oceanbase/runtime.ts` · `createOceanBaseRuntimeDeps`
✓ Runtime BullMQ com gerenciamento de ciclo de vida de Queue/Worker e fechamento ordenado (worker antes da fila antes do Redis) — `packages/dal/redis/bullmq/runtime.ts` · `RedisBullMQRuntime`
✓ Cache de lease em Redis com erros tipados de aquisição/perda/indisponibilidade — `packages/dal/redis/caches/index.ts` · `LeaseCache`
✓ Espaço de chaves Redis com prefixo lógico e conversão lógica→física — `packages/dal/redis/runtime/index.ts` · `createRedisLogicalKey`

### lanchuske/local-mcp-claude-plugin — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório tem 13 arquivos e nenhum byte de código em qualquer linguagem; só Markdown, JSON e imagem — `README.md` · `local-mcp`
✓ Manifesto do plugin do Claude Code que só declara metadados, sem lógica — `.claude-plugin/plugin.json` · `plugin`
✓ Listagem de marketplace, também apenas dados declarativos — `.claude-plugin/marketplace.json` · `marketplace`
✗ Skill documental que descreve operações de calendário local, sem código que as execute — `skills/local-mcp-calendar/SKILL.md` · `SKILL`
✗ Skill documental de e-mail, mesmo padrão de texto puro — `skills/local-mcp-email/SKILL.md` · `SKILL`
✗ Skill documental de manipulação de arquivos, sem implementação — `skills/local-mcp-files/SKILL.md` · `SKILL`
✗ Nove skills todas no mesmo formato .md, confirmando ausência total de implementação — `skills/local-mcp-pdf-to-sheet/SKILL.md` · `SKILL`

### langchain-ai/langgraphjs — descartar

- Código: 2059 arquivos, 50 KB; linguagens: ts 351 arq., js 26 arq., tsx 10 arq., mjs 8 arq., cjs 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de código aproveitável diretamente: é TypeScript e o que existe de concreto (checkpointer Postgres com poda delta e migrações versionadas) repete ideias que o plano já tem com SQLite/user_version e checkpoints (F18, 37.5). A ideia de podas de checkpoint com estratégias (keep_latest) e writes determinísticos poderia inspirar detalhes, mas não justifica garimpo.
- Já no plano: F18 (18.2, 18.3), 37.5 (checkpoints e voltar atrás), 34.2 (contratos de execução)

✓ Define um checkpointer em Postgres que estende BaseCheckpointSaver, com migrações versionadas executadas em setup() — `libs/checkpoint-postgres/src/index.ts` · `PostgresSaver`
✓ Lê checkpoints com caminhada de ancestrais por canal em páginas (delta), replicando o comportamento do Python — `libs/checkpoint-postgres/src/index.ts` · `tryAdvanceWalk`
✓ Erro dedicado para poda 'keep_latest' recusando threads com DeltaChannel, listando os threadIds recusados — `libs/checkpoint-postgres/src/index.ts` · `DeltaChannelPruneError`
✓ Ordenação determinística de writes pendentes independentemente da collation do banco — `libs/checkpoint-postgres/src/index.ts` · `writesSortKey`
✓ Graph de estado com canais e reducer (concat de mensagens), compilável e executável no navegador/edge via pacote web — `internal/environment_tests/test-exports-cf/src/index.ts` · `StateGraph`
✓ Agente ReAct pronto (prebuilt) que aceita modelo fake e ferramentas em stream — `internal/environment_tests/test-exports-cjs/src/index.mjs` · `createReactAgent`
✓ Grande parte do repositório é documentação e exemplos em notebook, não código de runtime — `docs/docs/agents/human-in-the-loop.md` · `human-in-the-loop`

### langflow-ai/langflow — descartar

- Código: 11952 arquivos, 194 KB; linguagens: py 2448 arq., tsx 926 arq., ts 728 arq., jsx 207 arq., sh 19 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F14 (governança), F18 (gateway/cockpit), F21 (SOAR), F22 (memória/RAG), F23 (cockpit) já cobrem os papéis equivalentes com arquitetura própria

✓ Backend FastAPI que monta o app com lifespan, middlewares e registro de hooks de lifespan empresariais — `src/backend/base/langflow/main.py` · `get_lifespan`
✓ CLI em Typer com ProcessManager que trata SIGTERM/SIGINT e encerra o processo filho do backend — `src/backend/base/langflow/__main__.py` · `ProcessManager`
✓ Servidor Gunicorn com worker Uvicorn customizado, tratamento de fork e handlers de log — `src/backend/base/langflow/server.py` · `LangflowUvicornWorker`
✓ Memória de chat em SQLModel com escopo rígido de flow_id/user_id resolvido a partir de contexto do grafo — `src/backend/base/langflow/memory.py` · `aget_messages`
✓ Frontend React com react-router e tema claro/escuro via store Zustand — `src/frontend/src/App.tsx` · `App`
✓ Arestas customizadas do editor visual de fluxos com React Flow e menu de contexto de exclusão — `src/frontend/src/CustomEdges/index.tsx` · `DefaultEdge`
✗ Repositório enorme (11952 arquivos, 2448 arquivos Python) voltado a componente visual de fluxos LLM, não a agentes locais com sandbox/governança — `docs/agents/ARCHITECTURE.md` · `ARCHITECTURE`

### klausfreiberufler/devflow-mcp — indisponível

repositório inexistente ou privado

### kodflow/claude-flow — indisponível

repositório inexistente ou privado

### labs/agent-skills — indisponível

repositório inexistente ou privado
