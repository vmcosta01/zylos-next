# Catálogo — lote 025

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 12 · descartar 37 · indisponível 1 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [haandol/alps-writer-mcp](https://github.com/haandol/alps-writer-mcp) | garimpar | Servidor MCP em TypeScript para escrever docs ALPS/ADR, quase tudo é prompt/docs, mas o harness de avaliação de comportamento de agente (cenários repetidos com taxa de acerto + juiz GEval com obrigações e citações verificadas) é código real e mecanismo que o plano não cobre |
| 2 | [haoranc/agent-estimate](https://github.com/haoranc/agent-estimate) | garimpar | Código Python real e testado de estimativa de tempo/custo de execução de agentes (PERT, backtest, calibração em SQLite), útil como referência para previsão de custo e duração, mas não cobre nenhum núcleo do zylos. |
| 3 | [hazyhaar/context-vault](https://github.com/hazyhaar/context-vault) | garimpar | Código Go real de memória persistente de sessões de agentes (vault SQLite + servidor MCP stdio + daemon TCP para multiagente worker/supervisor), útil como referência, mas é para Claude Code em Go, fora do ecossistema Rust do plano |
| 4 | [hegemonart/get-design-done](https://github.com/hegemonart/get-design-done) | garimpar | SDK TypeScript real e bem construído (estado com lock/transition gates, event-stream JSONL, fingerprints determinísticos), mas focado em pipeline de design; só partes genéricas interessam ao zylos. |
| 5 | [hidai25/eval-view](https://github.com/hidai25/eval-view) | garimpar | Framework Python real e maduro de avaliação/regressão de agentes (adapters, snapshot/check, golden traces, juiz LLM) que serve de referência para os evals e benchmarks do zylos, embora não cubra nenhum mecanismo central do plano. |
| 6 | [hih-diman/idea-to-deploy](https://github.com/hih-diman/idea-to-deploy) | garimpar | Harness Claude Code em Python (não Rust) com mecanismos concretos de portão de commit, revisão independente com keyring assinado e memória de contratos — úteis como referência de desenho para F14/F37, mas linguagem e escopo diferentes do zylos. |
| 7 | [hipvlady/agent-coherence](https://github.com/hipvlady/agent-coherence) | garimpar | Código Python real e sofisticado de coerência de cache (MESI + OCC/CAS) entre agentes, com servidor MCP de guarda contra escrita obsoleta; não é Rust e o plano só tangencia isso em 34.3, então vale garimpar ideias, não portar direto. |
| 8 | [hmakt99/akf](https://github.com/hmakt99/akf) | garimpar | Formato de metadados de confiança/provência para arquivos tocados por agentes (Python/TS, não Rust), com mecanismo concreto de replay-verify de evidência e decay de confiança que o plano cobre só parcialmente. |
| 9 | [honeydew-ai/honeydew-ai-coding-agents-plugins](https://github.com/honeydew-ai/honeydew-ai-coding-agents-plugins) | garimpar | Mecanismo real de hooks PreToolUse que bloqueia chamadas de ferramenta até a skill correspondente estar carregada no transcript, com marcação atômica por sessão e falha aberta — útil como referência para ganchos do laço do agente, mas em bash e acoplado a Claude Code/Codex |
| 10 | [hotredmat/ensembra](https://github.com/hotredmat/ensembra) | garimpar | Código real e enxuto (servidor MCP Python com 9 papéis, cofre de chaves do SO e filtro de segredos na saída), mas quase tudo que ele faz o plano do zylos já cobre; só vale garimpar detalhes como a lista de padrões de scrub e o diagnóstico de resolução de chave. |
| 11 | [houseofwolvesllc/claudescrumskill](https://github.com/houseofwolvesllc/claudescrumskill) | garimpar | Código real e testado em JavaScript (workflows de orquestração de sprint estilo Claude Code) com mecanismos concretos de coordenação multiprovedor de agentes que o plano não cobre por inteiro, mas é focado em skill do Claude e não em biblioteca Rust. |
| 12 | [huggingface/skills](https://github.com/huggingface/skills) | garimpar | Código real (Python) só de empacotamento/validação/distribuição de skills — nada de agentes em si, mas o mecanismo de catálogo com digest SHA-256 e validação de frontmatter é referência direta para as skills do plano. |
| 13 | [gustavo-meilus/superpipelines](https://github.com/gustavo-meilus/superpipelines) | descartar | É essencialmente um pacote de skills/agentes em Markdown para harnesses de terceiros (Claude Code, Codex, Cursor), com scripts Node/Shell apenas de instalação e verificação de higienização de documentos — não há orquestração executável que o zylos não já cubra no plano. |
| 14 | [guy-hartstein/company-research-agent](https://github.com/guy-hartstein/company-research-agent) | descartar | Agente LangGraph em Python bem feito, mas domínio é pesquisa de empresas (Tavily/OpenRouter) e tudo que tem de mecânica reutilizável (grafo paralelo, SSE de progresso) o plano do zylos já cobre. |
| 15 | [gvzq/githubclip](https://github.com/gvzq/githubclip) | descartar | Não há código real: é um plugin de prompts/skills em Markdown para Claude Code, sem nenhum mecanismo executável reaproveitável em Rust. |
| 16 | [gyoz-ai/auto-research](https://github.com/gyoz-ai/auto-research) | descartar | Não há nenhum código real: 5 arquivos, zero bytes de código, apenas plugin.json, README, LICENSE, .gitignore e um SKILL.md (prompt/tutorial em Markdown). |
| 17 | [gyoz-ai/gyoza-recipes](https://github.com/gyoz-ai/gyoza-recipes) | descartar | Repositório sem nenhum código (0 bytes de código em 9 arquivos): é apenas um plugin de docs/prompts Markdown para o Claude, com skills e exemplos em texto — nada executável para o zylos. |
| 18 | [gzleeon/claude-train-prep](https://github.com/gzleeon/claude-train-prep) | descartar | Sem nenhum código real: só um plugin/skill em Markdown (SKILL.md e guia) para preparação de treino, nada reaproveitável ao zylos. |
| 19 | [hallucinogen/agent-viewer](https://github.com/hallucinogen/agent-viewer) | descartar | Visualizador Node.js/Express de sessões tmux do Claude Code, atado a tmux e à CLI do Claude, sem licença e sem mecanismo reaproveitável que o plano já não cubra melhor. |
| 20 | [hamzashahbaz/liquid-dev](https://github.com/hamzashahbaz/liquid-dev) | descartar | Sem nenhum código real: é só um plugin de Markdown (skills e agente em .md) para desenvolvimento Shopify/Liquid, sem qualquer mecanismo executável em Rust. |
| 21 | [hanlogy/steering-log](https://github.com/hanlogy/steering-log) | descartar | Plugin TypeScript específico do Claude Code que captura 'steering' do humano via hooks e grava episódios em Markdown; sem mecanismo reaproveitável que o plano não cubra (F22/F34.20/F37.2 já tratam memória e instruções de projeto). |
| 22 | [harnessrouter/systemoneharness](https://github.com/harnessrouter/systemoneharness) | descartar | Harness Python de um protocolo próprio (UHP) para modelos 'System One' de decisão única, sem sobreposição real com as fases Rust do zylos já cobertas pelo plano. |
| 23 | [harshal2802/pdd-skill](https://github.com/harshal2802/pdd-skill) | descartar | É essencialmente documentação/prompts Markdown para metodologia PDD com pouquíssimo código real (2 scripts Python de renderização/verificação de estrutura), sem mecanismo de agentes reaproveitável em Rust. |
| 24 | [hassamsheikh/dynos-audit](https://github.com/hassamsheikh/dynos-audit) | descartar | Pipeline Python/TSX de orquestração de agentes de auditoria (dynos-work) host em Claude, sem mecanismo reaproveitável que o plano zylos já não cubra com melhor encaixe Rust. |
| 25 | [hassan-mohiddin/orchestra](https://github.com/hassan-mohiddin/orchestra) | descartar | É um framework Python de disciplina de documentação/governança para uso com o Claude Code (skills, hooks, revisão de specs com sub-judges), não um sistema de agentes/orquestração em Rust; nada do código serve ao zylos como mecanismo. |
| 26 | [hdeibler/universal-design-principles](https://github.com/hdeibler/universal-design-principles) | descartar | Sem nenhum código: 326 arquivos são só SKILL.md/references/docs de princípios de design de UI em formato de plugins Claude/Codex/Cursor; bytes de código = 0. |
| 27 | [helderberto/tracerkit](https://github.com/helderberto/tracerkit) | descartar | CLI TypeScript que só copia arquivos Markdown de skills para ~/.claude/skills — instalador de prompts, sem motor de agentes; nada mecanicamente reaproveitável ao zylos e em TypeScript, não Rust |
| 28 | [heleninsights-dot/phd-deepread-workflow](https://github.com/heleninsights-dot/phd-deepread-workflow) | descartar | Pipeline Python de leitura profunda de PDFs acadêmicos (extração PyMuPDF/OCR, prompts para Claude Code, canvas Obsidian) sem nenhum mecanismo de agente/orquestração reaproveitável ao zylos |
| 29 | [hellotern/sextant](https://github.com/hellotern/sextant) | descartar | É só um pacote de skills em Markdown para Claude Code/Cursor com dois scripts Python de instalação; nenhum mecanismo de agente em Rust e nada que o plano não cubra melhor. |
| 30 | [helpcode-ai/anythingmcp](https://github.com/helpcode-ai/anythingmcp) | descartar | Plataforma TypeScript/NestJS de conectores SaaS para MCP (não Rust), com licença AGPL e quase tudo já coberto pelo F27/F28 do plano. |
| 31 | [hermitsh-ai/hermitsh-shrimp-plugin](https://github.com/hermitsh-ai/hermitsh-shrimp-plugin) | descartar | Não há código real apresentado: o resumo não traz trechos de nenhum arquivo, apenas a árvore de um empacotamento de plugin (manifestos, skill em Markdown e um único .mjs sem conteúdo visível), e as âncoras da primeira resposta não conferiram. |
| 32 | [heymrun/heym](https://github.com/heymrun/heym) | descartar | Plataforma de workflows de IA em Python/Vue (estilo n8n auto-hospedado), não Rust; tudo que é relevante (MCP, RAG/vetorial, HITL, A2A, memória de agente) já está coberto pelas fases do plano e a base tecnológica é incompatível. |
| 33 | [hiskudn/claude-notify](https://github.com/hiskudn/claude-notify) | descartar | Ferramenta de notificações macOS (Swift+shell) para hooks do Claude Code/Cursor; código real mas fora do escopo Rust do zylos e coberto pelo plano. |
| 34 | [holistics/skills](https://github.com/holistics/skills) | descartar | É essencialmente um marketplace de skills em Markdown específicas do Holistics (AQL/AML/dashboards); o único código real são scripts de build/validação triviais, sem mecanismo reaproveitável que o plano não cubra |
| 35 | [honeycombio/agent-skill](https://github.com/honeycombio/agent-skill) | descartar | É um pacote de skills em Markdown e hooks em bash específicos do Honeycomb (observabilidade); quase sem código de mecanismo geral e nada reaproveitável além do padrão de hooks que o plano já cobre. |
| 36 | [hongdangmoo49/oh-my-obsidian](https://github.com/hongdangmoo49/oh-my-obsidian) | descartar | Plugin Claude Code/Codex para persistir sessões em vault Obsidian via hooks em shell/PowerShell/Node; sem Rust e sem mecanismo orquestração de agentes reaproveitável. |
| 37 | [hopding/pdf-lib](https://github.com/hopding/pdf-lib) | descartar | Biblioteca TypeScript de manipulação de PDF (criar/editar/formulários), sem qualquer relação com agentes, orquestração ou o stack Rust do zylos. |
| 38 | [hostinger/claude-plugin](https://github.com/hostinger/claude-plugin) | descartar | Plugin Claude Code específico de hospedagem Hostinger (WordPress/VPS): skills em Markdown e scripts mjs de domínio, sem mecanismo genérico que o plano do zylos ainda não cubra e sem licença. |
| 39 | [houseofmvps/ultraship](https://github.com/houseofmvps/ultraship) | descartar | Pacote de prompts/skills/hooks em Markdown e scripts Node para auditar projetos web (Claude Code plugin); não há Rust nem mecanismo que o plano do zylos já não cubra. |
| 40 | [hrsandrabi/diataxis](https://github.com/hrsandrabi/diataxis) | descartar | Não há nenhum código real: 12 arquivos, 0 bytes de código, apenas SKILL.md em Markdown de documentação no estilo Diátaxis para o Claude. |
| 41 | [hu-shukang/lambda-api-plugin](https://github.com/hu-shukang/lambda-api-plugin) | descartar | Pacote de skills/agentes/hooks em Markdown e scripts para desenvolvimento de API AWS Lambda com Claude Code (TypeScript/CDK), sem mecanismo reaproveitável para um projeto Rust de agentes |
| 42 | [hua-labs/tap](https://github.com/hua-labs/tap) | descartar | Código TypeScript real e testado, mas é orquestração de CLIs externas (Claude Code, Codex, Gemini) via pontes/arquivos compartilhados — nada que o plano do zylos ainda não cubra melhor nas fases F27/F31/F37, e é JS/TS, não Rust. |
| 43 | [huangbaixun/harness-engineering](https://github.com/huangbaixun/harness-engineering) | descartar | Repositório de skills/hooks/prompts em Markdown e scripts Python para Claude Code/Codex, sem Rust ou mecanismos de agente/orquestração reutilizáveis pelo zylos |
| 44 | [hummer98/using-cmux](https://github.com/hummer98/using-cmux) | descartar | Não há código real: 0 bytes de código, apenas Markdown (skills/comandos para Claude Code), JSON de marketplace e scripts bin sem fonte — é um pacote de skills/docs para usar o tmux com o Claude Code, nada reaproveitável. |
| 45 | [humworkai/humwork-mcp](https://github.com/humworkai/humwork-mcp) | descartar | Pacote de hooks shell (bash+jq+curl) para Claude Code, sem nenhum código Rust nem servidor MCP real; só automação de escalonamento a humano, já coberta pelo plano. |
| 46 | [huzhexin/ziprl](https://github.com/huzhexin/ziprl) | descartar | É um fork do verl (treinamento RL em Python com Ray/vLLM/FSDP) para treinar um mecanismo de compressão de contexto; nada disso é código de runtime de agentes em Rust reaproveitável pelo zylos, e não há arquivo de licença. |
| 47 | [hyhmrright/brooks-lint](https://github.com/hyhmrright/brooks-lint) | descartar | É um plugin de skills em Markdown para Claude/Codex/Gemini com cola em Node; código real existe, mas é distribuição de prompts de revisão/auditoria, sem mecanismo que o plano do zylos ainda não cubra. |
| 48 | [hyperium/http](https://github.com/hyperium/http) | descartar | Biblioteca madura de tipos HTTP (Request/Response/Uri/HeaderMap) sem nenhum mecanismo de agentes, orquestração ou IA; nada no plano depende de reimplementar tipos HTTP. |
| 49 | [hyperscope-sh/hyperscope-plugins](https://github.com/hyperscope-sh/hyperscope-plugins) | descartar | Sem código real: é apenas um instalador shell que baixa um SKILL.md (Markdown) de um serviço externo pago via API key, sem qualquer mecanismo reutilizável. |
| 50 | [hq/agentos](https://github.com/hq/agentos) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### haandol/alps-writer-mcp — garimpar

- Código: 941 arquivos, 98 KB; linguagens: mjs 287 arq., js 14 arq., ts 13 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O harness de avaliação serve: cenários que reproduzem defeitos de agente com taxa de acerto em N execuções, juiz com obrigações verificáveis e citações verbatim contra evidência (workspace antes/depois + eventos JSONL), e regressão semântica baseline/candidate. Isso complementa o item 22.6 (que só prevê 200 perguntas de RAG) e o 31.9/34.2. O servidor ALPS/ADR em si não serve nada.
- Já no plano: não (22.6 cobre só eval de RAG; o resto do plano não tem harness de avaliação comportamental de agente com juiz semântico)

✓ Servidor MCP via stdio que expõe ferramentas de documentos e templates ALPS (init/load/save/status/export) com fluxo de aprovação por seção — `plugins/alps-writer/src/index.ts` · `McpServer`
✓ Runner de cenários que roda cada caso N vezes contra um agente real e reporta taxa de acerto por verificação, tratando defeito intermitente como achado, não gate de CI — `plugins/adr-writer/evals/run.mjs` · `runOnce`
✓ Carrega cenários de evals/scenarios/*.mjs com export de obrigações semânticas e checks mecânicos opcionais por cenário — `plugins/adr-writer/evals/run.mjs` · `loadScenarios`
✓ Juiz GEval sobre DeepEval que valida veredito com citações verbatim das fontes, repara formatação de citação uma vez e rejeita score fora de {0,1} ou veredito sem evidência — `plugins/adr-writer/evals/deepeval/engine.mjs` · `makeJudge`
✓ Avaliação a partir de evidência (workspace antes/depois, eventos de ferramentas em JSONL, respostas) em vez de só do texto do agente — `plugins/adr-writer/evals/deepeval/engine.mjs` · `evaluateEvidence`
✓ Reúso de execução capturada (--from) com checagem de identidade de casos, variante baseline/candidate e contagem de repetições antes de re-julgar — `plugins/adr-writer/evals/deepeval/run.mjs` · `loadExecutionReport`
✓ Regressão semântica comparando plugin em HEAD contra baseline via git cat-file, com injetação de falhas de ferramenta e mudanças de fixture entre turnos — `plugins/adr-writer/evals/regression/run.mjs` · `copyPlugin`
✓ Parte central do produto é documentação em Markdown e prompts (skills/agents/templates), não biblioteca reaproveitável; stubs que apenas lançam erro — `stubs/opentelemetry-exporter-trace-otlp-grpc/index.js` · `Error`

### haoranc/agent-estimate — garimpar

- Código: 145 arquivos, 54 KB; linguagens: py 46 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A lógica de calibração (erro estimado vs. real por tipo de tarefa, percentis semanais) e o backtest serviriam de referência para o item 25.2 (eficiência de tokens) e para previsão de custo/duração de execuções no gateway (cotas do 16.7 e gasto aprovado do 35.2). O scrubber de dados sensíveis do audit.py é um exemplo concreto para o 35.7. Não há nada reaproveitável como componente direto, pois é Python e focado em estimativa de prazo.
- Já no plano: parcial: 25.2, 35.2 e 35.7 tangenciam custo/estimativa e mascaramento, mas nada cobre previsão de duração/calibração de execução

✓ CLI Typer com comandos estimate, calibrate, backtest, validate e session para estimar entrega de tarefas de agentes — `src/agent_estimate/cli/app.py` · `app`
✓ Logger de auditoria estruturado em JSON que mascara chaves sensíveis (tokens GitHub, Bearer, e-mails) antes de escrever — `src/agent_estimate/audit.py` · `AuditLogger`
✓ Store de calibração em SQLite com WAL, foreign keys, agregação de erro por semana/tipo de tarefa (mediana, p10, p90) e piso de k-anonimato para exportação — `src/agent_estimate/adapters/sqlite_store.py` · `SQLiteCalibrationStore`
✓ Adaptador REST do GitHub com retry respeitando retry-after e x-ratelimit-reset para buscar issues como tarefas — `src/agent_estimate/adapters/github_rest.py` · `GitHubRestAdapter`
✓ Adaptador alternativo via gh CLI para ingestion de issues, com auditoria de cada chamada — `src/agent_estimate/adapters/github_ghcli.py` · `GitHubGhCliAdapter`
✓ Descoberta de perfis de agente via entry points de plugin, mesclados sobre perfis YAML — `src/agent_estimate/adapters/config_loader.py` · `discover_plugin_profiles`
✓ Loader YAML que rejeita chaves duplicadas e valida via modelos Pydantic com erros por campo pontilhado — `src/agent_estimate/adapters/spec_loader.py` · `_UniqueKeyLoader`

### hazyhaar/context-vault — garimpar

- Código: 22 arquivos, 108 KB; linguagens: go 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O modelo de vault de entidades tipadas (todo/decision/constraint/checkpoint) com sensibilidade e relações, e o mecanismo de checkpoint bloqueante respondido pelo supervisor e entregue como evento de canal ao agente, são referências diretas para a F22 (memória), F31 (coordenador/projetos) e 35.3 (catálogo tipado de pedidos ao humano). A estimativa de tokens não processados para gatilho de resumo/compressão informa o 37.6 e 35.8. Nada é reaproveitável como código (Go, acoplado a hooks do Claude Code); vale como desenho.
- Já no plano: F22 (22.5, 22.8), F31 (31.1, 31.6), 35.3, 35.8, 37.6

✓ Daemon TCP JSON-RPC em localhost:9743 que é o único escritor do vault.db, com registro de clientes por session_id e papéis worker/supervisor — `cmd/context-vault-daemon/main.go` · `daemon`
✓ Impõe supervisor único via tabela agents: se outro supervisor conectado existir, a conexão é recusada; restauração de papel ao reconectar — `cmd/context-vault-daemon/main.go` · `handleAssumeRole`
✓ Servidor MCP stdio com 10 ferramentas vault_* (get_context, search_entities, upsert_entity, todo_transition, create_relation, add_steps, step_done etc.) — `cmd/context-vault/mcp.go` · `handleMCPRequest`
✓ Servidor HTTP de hooks do Claude Code que persiste eventos de sessão em SQLite JSONB e injeta contexto reconstruído (todos, decisões, contraintes) no SessionStart e pós-compactação — `cmd/context-vault/main.go` · `buildStartContext`
✓ Ring buffer por sessão que estima tokens não processados (total/4 > 2000) e sinaliza no hook do prompt para o agente chamar 'prends-note' — `cmd/context-vault/main.go` · `RingDumper`
✓ Schema SQLite com entities/relations/buffer/todo_steps/compact_log/agents, sensibilidade 0-2 e migrações forward-only com dedup de passos por step_key — `internal/vault/schema.go` · `Migrate`
✓ Rejeita entidade do tipo credential que contenha chave 'value' no meta, e faz merge de meta com json_patch (RFC 7396) — `internal/vault/vault.go` · `UpsertEntity`
✓ Cliente MCP fino que repassa tools/call ao daemon via TCP com mux de respostas/notificações, retry de conexão e timeout de 10s; encaminha respostas de checkpoint como eventos de canal — `cmd/context-vault-mcp/main.go` · `startMux`

### hegemonart/get-design-done — garimpar

- Código: 2019 arquivos, 76 KB; linguagens: cjs 259 arq., ts 103 arq., mjs 21 arq., js 14 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O event-stream JSONL com eventos de peer-call e o probe de conexão com backoff/fallback são padrões diretamente reaproveitáveis no rastro e nas integrações do zylos (F14, 27.17/27.18). A taxonomia de erros para tool-result e o diff de catálogo de provedores (28.5/28.6) são referências de desenho úteis. O resto é um harness de pipeline de design em Markdown/TypeScript, fora do escopo.
- Já no plano: parcial: 14.6 (rastro), 27.17-27.19 (delegação A2A), 28.5-28.6 (descoberta de provedores), 34.2 (rastro vira teste) cobrem a maior parte; o event-stream JSONL persistido e o connection-probe com fallback degradado são os detalhes não cobertos

✓ CLI gdd-sdk com dispatcher de subcomandos (run, stage, query, audit, init, build, dashboard) e códigos de saída contratuais — `sdk/cli/index.ts` · `dispatch`
✓ Taxonomia de erros unificada com serialização lossless para tool-result, incluindo erro de contenção de lockfile e falha de gate de transição — `sdk/errors/index.ts` · `StateConflictError`
✓ Stream de telemetria JSONL com persistência durável (append primeiro, bus depois) e tipos de eventos de chamadas entre agentes (PeerCallStarted, PeerCallFailed) — `sdk/event-stream/index.ts` · `appendEvent`
✓ Estado STATE.md com read-modify-write atômico sob lock, gates de transição e dual-write opcional para SQLite com detecção de migração — `sdk/state/index.ts` · `migrationActive`
✓ Fingerprints estruturais determinísticos (sha256, canonicalização cross-OS) que classificam mudança em NONE/COSMETIC/STRUCTURAL para re-mapeamento incremental — `sdk/fingerprint/index.ts` · `compareFingerprints`
✓ Diff do catálogo de modelos OpenRouter classificando new-model/withdrawn/deprecated/pricing-change com controle de ruído (surfaced) — `scripts/lib/authority-watcher/index.cjs` · `diffOpenRouterCatalog`
✓ Probe de conexão com timeout, retries, backoff com jitter, fallback degradado e estado persistido com escrita atômica tmp+rename — `scripts/lib/connection-probe/index.cjs` · `probe`
✓ Hooks de harness concretos: enforcing de orçamento, scanner de injeção em leituras, circuit breaker de MCP, snapshot pré-compactação — `hooks/hooks.json` · `gdd-read-injection-scanner`

### hidai25/eval-view — garimpar

- Código: 691 arquivos, 42 KB; linguagens: py 258 arq., sh 5 arq., ts 2 arq., cjs 1 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serve como referência de método para os evals e benchmarks do zylos: baseline/snapshot com detecção de regressão (26.7), avaliação em duas fases determinística+juiz (22.6, 31.9, 32.3) e caos injetado em ferramentas (13.8). Os adaptadores por framework também ilustram como padronizar rastro de execuções (14.6), mas o código é Python e não deve ser portado inteiro.
- Já no plano: 22.6, 26.7, 13.8, 14.6; nada cobre um harness geral de regressão de agentes como esse

✓ CLI com dezenas de comandos organizados em seções (run, snapshot, check, judge, drift, benchmark) para testes de regressão de agentes — `evalview/cli.py` · `OrderedGroup`
✓ Orquestrador de avaliação em duas fases: checagem determinística sem LLM seguida de juiz por rubrica, com média ponderada 60/40 e casos negativos — `evalview/skills/evaluators/orchestrator.py` · `SkillTestOrchestrator`
✓ Registro de adaptadores para mais de 20 frameworks/provedores de agentes (LangGraph, CrewAI, Pydantic AI, Ollama, MCP, OpenAI Assistants etc.) — `evalview/adapters/registry.py` · `registry`
✓ Agente demo FastAPI que expõe /execute e retorna chamadas de ferramenta, custo, latência e tokens para os testes — `demo-agent/agent.py` · `ExecuteResponse`
✓ Harness de dogfooding que envolve o modo chat do próprio EvalView como agente HTTP, com lista de comandos permitidos e verificação de comandos não aprovados — `dogfood/agent.py` · `ALLOWED_COMMANDS`
✓ Agente de suporte em LangGraph com caos injetável nas ferramentas para testar resiliência (timeout etc.) — `gym/agents/support-bot/agent.py` · `chaos_tool`
✓ Benchmark comparativo entre modelos (Sonnet, Gemma, Qwen) com reset de fixtures, captura de baseline via snapshot e checagem de regressão — `demo/run_benchmark.sh` · `run_test_sequential`
✓ SDK Node middleware como integração externa do framework de testes — `sdks/node/src/index.ts` · `createEvalViewMiddleware`

### hih-diman/idea-to-deploy — garimpar

- Código: 2108 arquivos, 64 KB; linguagens: py 98 arq., sh 37 arq., ts 11 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os portões de commit por sinal de risco (34.2/F37.3 já esboçam, mas o desenho de sinais estreitos com sentinelas de sessão e falha-fechada por cache de veredito é mais maduro que o plano) e o padrão de keyring de provenance assinada (converge com 35.4, mas traz esquema de registro por modelo/vendedor). O review broker como fila HTTP de revisões independentes pode inspirar o 14.10. Resto é Python/Claude Code específico — não reaproveitável em código.
- Já no plano: Parcialmente: 34.2, 35.1, 35.4, 37.2, 37.3, 14.10, 32.2 cobrem gates, recibos, assinatura e verificador; o que falta no plano é o desenho de sentinelas por sessão com fallback temporal e o keyring com campos de provenance por modelo.

✓ Hook PreToolUse que detecta comandos destrutivos (rm -rf, git push --force, DROP TABLE) e injeta aviso de confirmação no contexto sem bloquear — `hooks/careful.sh` · `DESTRUCTIVE_PATTERNS`
✓ Portão que bloqueia git commit quando mudança em skills/<nome>/SKILL.md não vem acompanhada de references, gatilho no hook e fixture de teste — `hooks/check-commit-completeness.sh` · `validate`
✓ Portão Definition-of-Done que mapeia sinais de risco no diff staged (migração, pagamentos/auth, memória de agente, código novo sem teste) para skills obrigatórias antes de permitir o commit — `hooks/check-dod-before-commit.sh` · `required_skills`
✓ Servidor HTTP single-worker com fila de jobs SQLite, semáforo limitado (503 quando cheio), reconciliação de jobs interrompidos e retry com backoff no worker — `services/review_broker/server.py` · `BrokerWorker`
✓ Validação de keyring de chaves públicas de provenance (Ed25519 em base64url de 32 bytes, status active/revoked, campos obrigatórios por registro) — `services/review_broker/server.py` · `validate_public_keyring`
✓ Verificação de segurança falha-fechada: o portão consulta cache de veredito de revisão aceita cujo contexto completo ainda bate com o candidato staged — `hooks/check-dod-before-commit.sh` · `security_review_was_done`
✓ Memória de projeto estruturada em contratos por unidade de trabalho (GOAL.json com unidades in_progress, contratos Scope/Verification/Exclusions, avisos consultivos) — `hooks/check-dod-before-commit.sh` · `task_contract_advisory`
✓ Runner de checagens por projeto opt-in (.itd/checks/) executado sobre os arquivos staged, degradando em no-op neutro se o runner faltar — `hooks/check-dod-before-commit.sh` · `run_project_checks`

### hipvlady/agent-coherence — garimpar

- Código: 1013 arquivos, 161 KB; linguagens: py 175 arq., sh 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O mecanismo de escrita OCC com CAS por versão e erro tipado, e o portão 'leitura→ação irreversível revalidada' (swg_gate), são diretamente aplicáveis à coordenação de agentes no mesmo repositório (34.3) e aos recibos/portões do F35. O padrão de recusa estruturada (reason/recover/retryable/next_step) serve ao F15 e às ferramentas do zylos. O motor de simulação determinística com injeção de falhas inspiraria testes de caos (13.8) em formato tick-lógico.
- Já no plano: 34.3 (coordenação de agentes no mesmo repositório), 35.1 (recibos de execução), F15 (aprovação/portões), 13.8 (testes de caos); o núcleo MESI/OCC como store compartilhada não é coberto por nenhum item do índice

✓ Runtime de agente com escrita otimista (OCC) que nunca adquire EXCLUSIVE: lê, re-deriva conteúdo por tentativa via make_content, comita via coordinator.commit_cas com versão esperada, re-lê em ConflictDetail e termina com erro tipado CasRetriesExhausted — `src/ccs/agent/runtime.py` · `write_cas`
✓ Sweep de recuperação de crash limitado por taxa: janela de heartbeat_timeout_ticks // 2, fase 1 reclama o slot sob _sweep_lock, fase 2 roda o sweep sem lock, fase 3 emite diagnóstico único; falha de sweep é best-effort e nunca propaga — `src/ccs/adapters/base.py` · `_maybe_sweep`
✓ Servidor MCP stdio FastMCP 'stale-write-guard-fs' que recusa escrita obsoleta (stale_view), exige swg_write_cas com expected_version e um portão swg_gate (versão + owner_generation) antes de ações irreversíveis decididas por uma leitura — `src/ccs/mcp/server.py` · `SERVER_NAME`
✓ Store substituta do BaseStore do LangGraph com coerência MESI: escrita de peer invalida cópias de outros agentes, leitura seguinte vira miss no coordenador; modo on_error='degrade' cai para dict local sem propagar erro — `src/ccs/adapters/ccsstore.py` · `CCSStore`
✓ Adaptadores de framework (AutoGen, LangGraph, CrewAI, OpenAI Agents) com ganchos por turno: pre_turn_context busca conteúdo atual dos artefatos antes do turno e post_turn_commit devolve versões — `src/ccs/adapters/autogen.py` · `pre_turn_context`
✓ Motor de simulação determinística com relógio lógico, injeção de falhas (kill/busy/restore por tick), recuperação de crash e contadores de custo (refetches desperdiçados, invalidações) para comparar estratégias — `src/ccs/simulation/engine.py` · `SimulationEngine`
✓ Adaptadores opcionais carregados preguiçosamente via __getattr__ com tabela _EXPORTS, para que dependência ausente não quebre o pacote inteiro — `src/ccs/adapters/__init__.py` · `__getattr__`

### hmakt99/akf — garimpar

- Código: 512 arquivos, 142 KB; linguagens: py 77 arq., tsx 62 arq., ts 36 arq., js 3 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de replay-verify de evidência (alegação com receita de verificação que pode ser re-executada e detectar drift dos insumos) complementa os recibos do 35.1 e o livro de evidências do 14.4; o decay temporal e os tiers de autoridade podem calibrar o juiz de objetivo do 32.3. O resto (selagem de arquivos, extensões Office/Obsidian, demo React) não serve.
- Já no plano: F14 (14.4, 14.5, 14.6, 14.7), 35.1, 35.4, 32.1, 32.3, 26.3

✓ Servidor MCP expõe 11 ferramentas, incluindo replay_file que re-executa a 'receita de sonda' gravada num selo para confirmar ou refutar a alegação (CONFIRMED / CONFIRMED_DRIFTED / REFUTED / UNREPLAYABLE) — `packages/mcp-server-akf/mcp_server_akf/server.py` · `replay_file`
✓ Motor de confiança efetiva combina confiança declarada, tier de autoridade 1-5 e decay temporal, com decisão e breakdown — `packages/mcp-server-akf/mcp_server_akf/server.py` · `trust_score`
✓ Agente que consome um unidade AKF filtra alegações por limiar de confiança, aplica penalidade de transformação e adiciona hop de provência com agent_profile e duration_ms — `python/akf/agent.py` · `consume`
✓ Gera JSON Schema para saída estruturada de LLM e extrai/valida AKF de respostas de LLM (parse direto, bloco de código ou objeto no texto) — `python/akf/agent.py` · `response_schema`
✓ Validador implementa regras 1-11: versão obrigatória, confiança 0-1, tier 1-5, hops de provência sequenciais com penalidade negativa, hash com prefixo de algoritmo, timestamps ISO-8601 — `python/akf/core.py` · `validate`
✓ Gancho PostToolUse do Claude Code selia automaticamente arquivos escritos pelo agente, e gancho post-commit sela o commit HEAD, sempre saindo 0 para não bloquear o agente — `python/akf/cli.py` · `hook_claude`
✓ CLI 'akf replay' re-verifica a evidência alegada por um selo, com --run opcional executando o comando gravado (código arbitrário, exige confiança) — `python/akf/cli.py` · `replay_cmd`
✓ GitHub Action valida todos os .akf no workspace e falha o CI se alegações ficarem abaixo do limiar de confiança ou com classificação inválida — `extensions/github-action/index.js` · `validateAkfFile`

### honeydew-ai/honeydew-ai-coding-agents-plugins — garimpar

- Código: 81 arquivos, 32 KB; linguagens: sh 7 arq., ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O padrão de gancho 'bloquear uma vez, ensinar, deixar passar' com prova estrutural de skill carregada e marcação atômica por sessão serve de referência para os ganchos do laço do agente (37.3) e para o carregamento progressivo de skills (37.12). Os validadores de registro/versão de skills ilustram integridade de plugins (32.9/35.4), mas tudo é bash/TS para outros harnesses, não código Rust reaproveitável direto.
- Já no plano: 37.3, 37.12, 37.13, 32.9, 35.4

✓ Hook PreToolUse que nega a chamada de ferramenta uma única vez por (sessão, skill) quando o transcript não prova que a skill foi carregada — `hooks/lib.sh` · `hd_should_block`
✓ Teste estrutural de carregamento de skill no transcript, com padrões distintos por harness (Claude Code vs Codex) e aviso explícito de que casar caminho de SKILL.md é um bug — `hooks/lib.sh` · `hd_skill_loaded`
✓ Marcação atômica test-and-set via mkdir para que apenas uma chamada em lote paralelo ganhe o bloqueio — `hooks/lib.sh` · `hd_first_time`
✓ Classifica o payload YAML da ferramenta (métrica, atributo, entidade, relações) para exigir a skill correta, inclusive duas skills num único payload — `hooks/guide-creation.sh` · `skill_hints`
✓ Estado de sessão em diretório temporário com limpeza de marcadores com mais de uma semana — `hooks/lib.sh` · `hd_sweep_old_state`
✓ Validador de frontmatter YAML de agents/skills/commands em TypeScript com pré-escapagem de caracteres especiais — `.github/scripts/validate-frontmatter.ts` · `parseFrontmatter`
✗ Validador que confere se cada skill está registrada no plugin.json do Copilot, nos symlinks do Cursor e na tabela do README, detectando drift entre os três — `scripts/validate-skills.sh` · `copy_if_exists`

### hotredmat/ensembra — garimpar

- Código: 77 arquivos, 26 KB; linguagens: py 13 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A lista de padrões regex do scrub_outbound e a ideia de marcar 429 como quota esgotada podem enriquecer o egress do F14.3 e o roteador por provedor do 34.11. A cascata de resolução de chave com diagnóstico das fontes testadas é um bom modelo para o zylos-cli doutor (17.8) e o cofre por tenant (16.5). O resto é um plugin do Claude Code em Python, sem mecanismo novo para o núcleo Rust.
- Já no plano: 27.1/27.2 (servidor MCP), 14.3 e 35.7 (filtro de dados sensíveis antes do provedor), 16.5 (cofre de chaves), 34.11 (conselho multiprovedor), 17.8 (diagnóstico)

✓ Servidor MCP em Python sobre stdio/JSON-RPC que expõe uma ferramenta por papel (9 papéis) e despacha via tabela REGISTRY construída do módulo de cada papel — `mcp-servers/gemini-ensembra/server.py` · `handle_tools_call`
✓ Redator de segredos na saída: lista de padrões de chaves (Gemini, OpenAI, Anthropic, GitHub, Slack, AWS, JWT, Bearer) e linhas .env, substituindo por [REDACTED:tipo] antes do prompt ir para o provedor — `mcp-servers/gemini-ensembra/gemini_client.py` · `scrub_outbound`
✓ Cliente REST do Gemini com retry único para 5xx com backoff, erro de 429 marcado com prefixo [QUOTA_EXHAUSTED] e corpo de erro truncado sem vazar a chave — `mcp-servers/gemini-ensembra/gemini_client.py` · `call_gemini`
✓ Resolução de chave com cascata env → cofre do SO (Keychain, secret-tool, Credential Manager via CredReadW) com cache e diagnóstico de todas as fontes testadas quando falha — `mcp-servers/gemini-ensembra/keychain.py` · `resolve_api_key`
✓ Registry de papéis onde cada módulo declara TOOL_NAME, DEFAULT_MODEL, TEMPERATURE, RESPONSE_MIME_TYPE e SYSTEM_PROMPT, virando ferramenta MCP gerada automaticamente — `mcp-servers/gemini-ensembra/roles/__init__.py` · `ALL_ROLES`
✓ Papel de auditor final com contrato de saída JSON (verdict pass\|fail\|rework, consensus_rate, issues com severidade) para julgamento de consenso do pipeline — `mcp-servers/gemini-ensembra/roles/final_auditor.py` · `final_auditor_deliberate`
✓ Grande parte do repositório é conteúdo, não código: prompts de agentes em Markdown (agents/*.md), presets YAML, schemas JSON e skills em SKILL.md — `agents/orchestrator.md` · `orchestrator`

### houseofwolvesllc/claudescrumskill — garimpar

- Código: 259 arquivos, 161 KB; linguagens: mjs 21 arq., js 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os mecanismos de coordenação multiprojetos são reaproveitáveis: tiering de agentes por estágio/dificuldade (relacionado a 34.22 e 37.9), gate de frescor de artefato e asserção de identidade de árvore podem virar itens de F31 (projetos com coordenador) e F37 (fluxos re-executáveis, 37.15). A separação failed vs infrastructure-failed também alimenta o 34.2 (rastro vira teste de regressão).
- Já no plano: parcialmente: 34.2, 34.22, 37.13, 37.15 cobrem coordenação e subagentes, mas tiering por dificuldade, frescor de artefato e identidade de árvore não aparecem

✓ Pipeline de sprint executa cada história em cadeia implement→review→verify→PR com worktrees git isolados e concorrência limitada por disco e núcleos — `lib/workflows/sprint_pipeline.js` · `resolve_worktree_concurrency`
✓ Classificador puro escolhe entre execução em worktree e serial-in-tree conforme dependências rastreáveis/provisionáveis — `lib/workflows/_shared/detect_repo_layout.mjs` · `classifyIsolationStrategy`
✓ Verificação adversária com agente cético e juiz que pesam achados de emulação com esquemas de saída estruturados — `lib/workflows/adversarial_verify.js` · `VERDICT_SCHEMA`
✓ Mapa de estágio/dificuldade para (modelo, esforço) com proibição de rebaixamento para persona ops ou prioridade P0-critical — `lib/workflows/_shared/resolve_agent_tier.mjs` · `resolveAgentTier`
✓ Frescorimento de artefato: fase só é considerada completa se o arquivo foi escrito após o início da fase (mtime comparado em dados) — `lib/workflows/_shared/artifact_freshness.mjs` · `artifactIsFresh`
✓ Asserção de identidade da árvore antes de o estágio verificar relatar algo, comparando SHA atribuído com HEAD observado — `lib/workflows/_shared/assert_tree_identity.mjs` · `mismatchedHead`
✓ Classificação de falha separa defeito de código de falha de infraestrutura (dependência não provisionada ou árvore errada) — `lib/workflows/_shared/classify_story_failure.mjs` · `dependencySetupFailure`
✓ Sincronização de blocos inlined entre módulos canônicos e scripts de workflow garantida por teste — `lib/workflows/_shared/inline_sync.test.mjs` · `inline_sync`

### huggingface/skills — garimpar

- Código: 158 arquivos, 65 KB; linguagens: py 41 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serve como referência de formato e distribuição de skills: validação de frontmatter, empacotamento com digest SHA-256 por arquivo, catálogo indexável por seções e política de versionamento sincronizado de manifests. Não traz código de agente/orquestração reaproveitável em Rust.
- Já no plano: 37.12 (skills completas), 32.9 e 35.4 (integridade SHA-256/assinatura de plugins e skills), 34.8 e 34.9 (skills e pacote de método)

✓ Valida SKILL.md por frontmatter YAML: nome (regex de nome de skill), descrição de 1-1024 caracteres, license, compatibility e metadata como mapa string->string — `scripts/build_skill_distribution.py` · `validate_frontmatter`
✓ Gera manifest de recursos com URI, digest sha256 e tamanho de cada arquivo publicado da skill — `scripts/build_skill_distribution.py` · `write_skill_files`
✓ Empacota skills multiarquivo como tar.gz determinístico (mtime=0, uid=0) para consumo por clientes legados — `scripts/build_skill_distribution.py` · `write_archive`
✓ Indexa skills para busca: fatia por seções de Markdown com heading_path e chunking com sobreposição de 800 caracteres — `scripts/build_skills_index.py` · `split_sections`
✓ Gera marketplace plugin.json e AGENTS.md a partir dos SKILL.md, validando que nomes e fontes batem e bloqueando entradas extras no marketplace do cliente — `scripts/generate_agents.py` · `validate_external_marketplace`
✓ CI exige bump de versão semântica sincronizada entre todos os manifests quando conteúdo publicado muda — `scripts/plugin_versions.py` · `check_bump`
✓ Verifica por assinatura sha256 que artefatos gerados (AGENTS.md, marketplaces, .mcp.json) estão atualizados antes de publicar — `scripts/publish.sh` · `run_check`
✓ Skills em si são quase só Markdown (SKILL.md + references); o único código útil por skill é script de configuração/deploy para o ecossistema Hugging Face (SageMaker, Spaces, treinamento) — `skills/hf-cloud-sagemaker-production-defaults/scripts/deploy.py` · `deploy`

### gustavo-meilus/superpipelines — descartar

- Código: 595 arquivos, 42 KB; linguagens: js 11 arq., sh 4 arq., ts 2 arq., ps1 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: a ideia de 'one spec, multiple adapters' (spec canônica de agente traduzida para formatos de harnesses externos) dialoga com F27.8/F27.9, mas o zylos já planeja isso com trait AgenteExterno e código real. As checagens de higienização de skills são verificadores de documentos, não mecanismos de runtime.
- Já no plano: 27.8, 27.9, 37.2, 37.12, 37.13

✓ Instalador universal que detecta plataformas (Claude Code, Codex, Cursor, Windsurf, Cline, Antigravity) e emite comandos de instalação de plugin/skills por plataforma — `bin/install.js` · `PLATFORMS`
✓ Paridade mecânica de tradutores CAD→formatos nativos: valida por fixtures douradas as funções de tradução para CC, OpenCode e Codex — `scripts/check-materialization-parity.js` · `translateToCC`
✓ Checagem mecânica de regras de autoria: limite de 500 linhas no corpo de SKILL.md, descrição ≤1536 chars, agentes zero-body e detecção de IDs de modelo obsoletos — `scripts/check-authoring-rules.js` · `splitFrontmatter`
✓ Verificação de higienização de arquivos CAD: exige seções '## Protocol', '## Completion Criterion' e <invariants> e reprova campos de invocação no frontmatter — `scripts/check-cad-hygiene.js` · `checkCadFiles`
✓ Script de bump de versão em vários arquivos declarados em .version-bump.json, com detecção de drift e auditoria por grep no repositório — `scripts/bump-version.sh` · `cmd_audit`
✓ Guardas de remoção de passo: assegura que o protocolo STEP-DELETE exige manifest de conclusão com status edited/copied-unchanged/deleted — `scripts/check-delete-step-guards.js` · `assertIncludes`
✓ Repositório contém pipelines e agents definidos só como Markdown/JSON/TOML (topology.json, registry.json, SKILL.md) sem runtime próprio — `plugins/superpipelines/skills/creating-a-pipeline/SKILL.md` · `SKILL.md`

### guy-hartstein/company-research-agent — descartar

- Código: 144 arquivos, 51 KB; linguagens: py 26 arq., tsx 14 arq., ts 7 arq., js 3 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é Python/LangGraph para relatório de due diligence de empresa. O padrão de fã-out paralelo + collector já existe no zylos (F31, 37.15) e o streaming de progresso é equivalente ao agui_api/rastro (F14.6, 23.9).
- Já no plano: F31 (31.3-31.4), 37.15, 23.9, 14.6

✓ Monta um grafo LangGraph com 4 nós de pesquisa em paralelo (financial, news, industry, company) ligados a um coletor, curador, enriquecedor, briefing e editor — `backend/graph.py` · `_build_workflow`
✓ Define o workflow em um StateGraph tipado por InputState, com entry point 'grounding' e finish point 'editor' — `backend/graph.py` · `StateGraph`
✓ API FastAPI cria job com UUID, roda o grafo em tarefa de fundo e atualiza job_status por etapa — `application.py` · `process_research`
✓ Endpoint de SSE emite eventos FIFO de progresso por nó e estado do job, lendo de EventQueue com espera por timeout — `application.py` · `stream_research`
✓ UI React consome o stream por EventSource e mapeia nomes de nós para fases (Search/Enriching/Briefing/Finalizing) — `ui/src/App.tsx` · `streamResults`
✓ Frontend mostra consultas de busca gerando em streaming (query_generating/query_generated) com contadores de enriquecimento por categoria — `ui/src/App.tsx` · `getStepName`
✓ Catálogo de modelos do OpenRouter com cache TTL de 3600 s e preços por milhão de tokens — `application.py` · `list_models`
✓ Pesquisadores são classes concretas que recebem chave Tavily e LLMConfig resolvida; nada de abstração de provedores genérica — `backend/graph.py` · `FinancialAnalyst`

### gvzq/githubclip — descartar

- Código: 51 arquivos, 6 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ A orquestração de agentes é definida apenas como prompt em Markdown (persona de orquestrador), não em código — `templates/personas/orchestrator/SOUL.md` · `SOUL`
✓ Comportamento do agente é comandado por arquivos de comandos em Markdown do plugin Claude Code, não por implementação — `commands/heartbeat.md` · `heartbeat`
✓ Mapeamento de status do GitHub é documentação de referência, sem código que a implemente — `references/github-status-mapping.md` · `status`
✓ Configuração do plugin é apenas JSON declarativo de marketplace, sem lógica — `.claude-plugin/marketplace.json` · `plugin`
✓ Hooks declarados em JSON, apenas apontando eventos, sem implementação de lógica — `hooks/hooks.json` · `hooks`
✗ Único arquivo executável do repositório é um script shell de setup de testes que cria issues e projeto no GitHub via gh CLI, sem lógica de orquestração própria — `scripts/setup-phase1-testing.sh` · `setup-phase1-testing`
✗ Habilidades (skills) são arquivos SKILL.md em Markdown, sem funções ou estruturas — `skills/heartbeat/SKILL.md` · `SKILL`

### gyoz-ai/auto-research — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore inteira tem 5 arquivos e nenhuma linguagem com bytes de código; o resumo indica explicitamente 'nenhum arquivo de código encontrado' — `README.md` · `auto-research`
✓ Único conteúdo potencial é uma skill em Markdown, formato de prompt/documento e não código executável — `skills/auto-research/SKILL.md` · `auto-research`
✓ Licença MIT declarada no repositório, mas não há código licenciado a reaproveitar — `LICENSE` · `MIT`
✓ Não há estruturas, funções nem mecanismos: nada de orquestração, loop de agentes, gateway ou execução no repositório — `skills/auto-research/SKILL.md` · `auto-research`
✗ Arquivo de manifesto de plugin do Claude (metadado, não implementação) — `.claude-plugin/plugin.json` · `plugin`

### gyoz-ai/gyoza-recipes — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém só Markdown, JSON de manifesto de plugin e LICENSE; nenhuma linguagem de código com bytes registrados — `README.md` · `gyoza-recipes`
✗ Manifesto de plugin do Claude (formato .claude-plugin), não biblioteca ou binário Rust — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill definida apenas como documento de instruções em Markdown, sem implementação — `skills/gyoza-recipes/SKILL.md` · `SKILL.md`
✗ Comando do Claude definido como prompt em Markdown — `commands/create-recipe.md` · `create-recipe.md`
✗ Exemplos são textos de referência (casos de uso escritos), não código — `skills/gyoza-recipes/examples/freshcart.txt` · `freshcart.txt`
✗ Guia de seleção em prosa, sem mecanismo executável — `skills/gyoza-recipes/references/selector-guide.md` · `selector-guide.md`

### gzleeon/claude-train-prep — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Arquivo de manifesto de plugin do Claude, sem código executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Definição de skill em Markdown (prompt/guia), não um mecanismo de código — `skills/Train_Prep/SKILL.md` · `SKILL.md`
✗ Guia de fluxo de trabalho em Markdown, apenas documentação — `skills/Train_Prep/references/workflow-guide.md` · `workflow-guide.md`
✗ README do repositório, sem implementação — `README.md` · `README.md`
✗ Repositório com 6 arquivos e zero bytes de código em qualquer linguagem — `.gitignore` · `.gitignore`
✗ Licença MIT, sem arquivo fonte real na árvore — `LICENSE` · `LICENSE`

### hallucinogen/agent-viewer — descartar

- Código: 11 arquivos, 43 KB; linguagens: js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express que serve uma página estática e expõe API JSON na porta 4200 — `server.js` · `app`
✓ Descobre agentes varrendo a árvore de processos do sistema em busca de descendentes do binário claude — `server.js` · `hasClaudeDescendant`
✓ Descoberta e captura de saída via comandos tmux (list-sessions, capture-pane) com execSync — `server.js` · `capturePaneOutput`
✓ Registro de agentes descobertos persistido em arquivo JSON local — `server.js` · `saveRegistry`
✓ Gera rótulos curtos para tarefas chamando a CLI do claude via shell em arquivo temporário — `server.js` · `callClaude`
✓ Remove sequências de escape ANSI (CSI, OSC, DCS) da saída do terminal — `server.js` · `stripAnsi`
✓ Detecta e descarta automaticamente prompts de inicialização do Claude Code enviando teclas no tmux — `server.js` · `waitForClaudeReady`

### hamzashahbaz/liquid-dev — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório não tem licença relevante para código: apenas MIT com documentação — `LICENSE` · `MIT`
✗ Nenhum arquivo de código foi encontrado: 7 arquivos, 0 bytes de código em qualquer linguagem — `README.md` · `(nenhum símbolo — sem código)`
✗ Definição de agente em Markdown para desenvolvedor Shopify — `agents/shopify-developer.md` · `(markdown, sem símbolos)`
✗ Skill de desenvolvimento de temas Shopify em Markdown — `skills/theme-dev/SKILL.md` · `(markdown, sem símbolos)`
✗ Skill de templates Liquid em Markdown — `skills/liquid/SKILL.md` · `(markdown, sem símbolos)`
✗ Empacotado como plugin do Claude Code (manifesto JSON) — `.claude-plugin/plugin.json` · `plugin.json`

### hanlogy/steering-log — descartar

- Código: 84 arquivos, 12 KB; linguagens: ts 37 arq., mjs 2 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é TypeScript acoplado aos hooks do Claude Code e o zylos já planeja memória em três camadas (34.20), extração de preferências e instruções de projeto (37.2). A ideia de detectar correções do humano para virar memória/skill já está coberta por 32.6/34.20.
- Já no plano: 34.20, 32.6, 37.2, F22

✓ Captura eventos de hooks do Claude Code (SessionStart, PostCompact, SessionEnd, Stop, UserPromptSubmit) como payload de stdin — `src/constants.ts` · `HOOK_EVENT_NAMES`
✓ Classifica momentos do humano em cinco tipos de steering (pushback, direction, correction, scope-change, preference) via agente detector — `src/types.ts` · `STEERING_TYPES`
✓ Detector lê buffer JSONL, extrai par humano/assistente não processado e grava contexto em arquivo — `src/helpers/advanceDetector.ts` · `advanceDetector`
✓ Summarizer consome fila de gatilhos e monta janela de mensagens com contagem de clear/compact para resumo — `src/helpers/advanceSummarizer.ts` · `advanceSummarizer`
✓ Gera nome de arquivo de episódio a partir de timestamp ISO e tópico com slug — `src/helpers/buildEpisodeFileName.ts` · `buildEpisodeFileName`
✓ Pipeline de dois agentes LLM (detector com Haiku, summarizer com Sonnet) com retentativas e spawn de scripts — `src/helpers/spawnAgents.ts` · `SpawnAgentParams`
✗ Gravação do histórico em buffer JSONL (buffer.jsonl) por sessão — `src/scripts/appendToBuffer.ts` · `appendToBuffer`

### harnessrouter/systemoneharness — descartar

- Código: 56 arquivos, 66 KB; linguagens: py 21 arq., js 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A ideia de espelhar cada passo do agente em uma única chamada de modelo com perguntas compiladas e gate por risco dialoga com F14/F15, mas o zylos já tem aprovação, governança e agentes de código próprios em Rust; a arquitetura de 'reflexo sem plano' (sem memória, sem geração de texto) é incompatível com o desenho do zylos. No máximo, o formato de trace JSON e o handoff estruturado seriam referência conceitual.
- Já no plano: 14.1-14.9 (governança e rastro), 15.1-15.9 (aprovação), 27.20-27.21 (sessões e turno), F37 37.3 (ganchos de laço)

✓ Controlador que roda o laço observar-codificar-decidir-gate-executar e registra cada passo, com detecção de ação repetida por hash de estado e handoff ao esbarrar em recusas — `systemone_harness/controller.py` · `Controller`
✓ Espaço de ações declarativo que compila tudo em um único mapa de perguntas por passo, rejeitando parâmetros de texto livre e limitando opções a 255 — `systemone_harness/actions.py` · `ActionSpace`
✓ Gate com limiares por risco (read/write/destructive) que julga as respostas do modelo e devolve veredito com confiança mais fraca e limiar — `systemone_harness/gate.py` · `Gate`
✓ CLI `s1` que roda objetivo contra ambientes (browser, MCP, stdio, workflow), serve o laço via UHP e faz benchmark com custo em USD por execução — `systemone_harness/cli.py` · `cmd_serve`
✓ Servidor UHP que registra harnesses com fábrica de ambiente e valida chave de API via cabeçalho Bearer — `systemone_harness/uhp.py` · `HarnessDef`
✓ Extensão de Chrome que é só cliente do protocolo UHP: conecta, lista harnesses, inicia tarefa e consome SSE de `/v1/responses` — `extension/sidepanel.js` · `start`
✓ Configuração versionada em YAML que compila skills de SKILL.md para dentro das instruções com teto de 12.000 caracteres — `systemone_harness/config.py` · `Config`
✓ Avaliação de objetivo declarada no YAML (pass/failure/metrics) com relatório e comparação de scoreboards — `systemone_harness/objective.py` · `evaluate`

### harshal2802/pdd-skill — descartar

- Código: 126 arquivos, 32 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não — skills e instruções de projeto já estão cobertas por 37.2 e 37.12, e nada aqui vai além do que essas fases já preveem

✓ Script Python que renderiza tabelas de comandos de workflows a partir de metadados JSON (adapter-docs, workflows, help, routing) para múltiplos provedores (claude, copilot, codex, antigravity) — `scripts/render_workflow_tables.py` · `render_help_document`
✓ Script que apenas valida a existência de arquivos Markdown/JSON e symlinks da estrutura multi-provedor, sem qualquer lógica de execução de agentes — `scripts/verify_structure.py` · `assert_symlink`
✓ Composição única de código: 2 arquivos Python em 126 arquivos (32 KB total); todo o resto é Markdown de prompts, workflows e referências — `core/metadata/workflows.json` · `workflows`
✓ A metodologia gira em torno de arquivos de prompt e contexto por recurso (pdd/prompts, pdd/context, pdd/evals) — padrão de documentação, não de código — `core/examples/task-management-api/pdd/prompts/features/tasks/create-task-endpoint.md` · `create-task-endpoint`
✓ CI apenas renderiza tabelas e verifica consistência de documentação entre provedores — `.github/workflows/consistency.yml` · `consistency`
✗ Só há testes de consistência de estrutura/empacotamento (shell e pytest), não de comportamento de agente — `tests/test_provider_packaging.py` · `test_provider_packaging`
✗ Distribuição como plugin/skill para provedores externos (Claude, Copilot, Codex, Antigravity) via JSON de metadados e symlinks — `providers/claude/plugin/plugin.json` · `plugin`

### hassamsheikh/dynos-audit — descartar

- Código: 760 arquivos, 179 KB; linguagens: py 138 arq., tsx 24 arq., ts 8 arq., js 3 arq., c 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de recibos por passo encadeados e pisos de versão por etapa já tem análogo melhor no zylos (livro de evidências F14, recibos HMAC 35.1) e o roteador de modelos (modelo forte planeja, barato executa) já é o item 34.22. O resto é amarrado a prompts do Claude em markdown e a um pipeline Python fora do escopo Rust.
- Já no plano: F14.4-14.6, 35.1, 34.22

✓ Roteador determinístico pré-carrega política, efetividade e registry em cache por build de plano e escolhe modelo por papel/tier com exploração epsilon-greedy e UCB — `hooks/router.py` · `RouterContext`
✓ Cada passo do pipeline grava recibo JSON em .dynos/task-{id}/receipts e o passo seguinte recusa prosseguir sem o recibo anterior, com pisos de contract_version por etapa — `hooks/receipts/core.py` · `RECEIPT_CONTRACT_VERSION`
✓ Validação de cadeia de recibos via CLI que lista lacunas da cadeia da tarefa — `hooks/receipts/cli.py` · `cmd_validate_chain`
✓ Cadeia de recibo exige justificativa humana e aprovador para força-sobrepor de gate — `hooks/receipts/core.py` · `receipt_force_override`
✓ Biblioteca de controles determinísticos reexporta módulos lib_* com transições de estágio, fila de automação e trajetórias de tarefa — `hooks/lib.py` · `ALLOWED_STAGE_TRANSITIONS`
✓ Cadastro de agentes aprendidos com avaliação aplicada ao registry e resolução de rota por entrada — `hooks/lib.py` · `apply_evaluation_to_registry`
✓ Dashboard React/TSX com páginas Home, RepoPage e TaskDetail consumindo API do projeto — `hooks/dashboard-ui/src/App.tsx` · `ProjectProvider`
✓ Fluxo de trabalho é definido por ~50 arquivos markdown de agentes (auditores/executores) para o host Claude, não código executável — `agents/security-auditor.md` · `security-auditor`

### hassan-mohiddin/orchestra — descartar

- Código: 383 arquivos, 50 KB; linguagens: py 40 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — o mecanismo central é disciplina de docs e revisão de specs em Python para o ecossistema Claude Code; ideias como quarentena de saída e recusa de iteração vazia já estão cobertas de forma mais ampla pelo plano (ex.: 32.1, 35.1, 34.2).
- Já no plano: F14/F26 (governança e quarentena de saída, 32.1), 34.2 (rastro vira teste), 35.1 (recibos de execução); nada novo além disso

✓ Runner de avaliação que executa cenários JSON (setup, exercício, asserts de arquivo/código de saída) em diretório temporário — `eval/run.py` · `run_scenario`
✓ Agregador determinístico de achados de sub-judges: dedup por hash fuzzy, severidade máxima e união de raised_by — `cli/aggregator.py` · `aggregate_findings`
✓ Sanitização de campo location contra injeção (caminhos de sistema, HTML, control chars) antes de dedup — `cli/aggregator.py` · `sanitize_location`
✓ Quarentena de saída que redige vazamento de credenciais (AWS, GitHub, Stripe, JWT, chaves PEM) em saídas de sub-judge — `cli/failure_attestation.py` · `quarantine_output`
✓ Delta-review que carrega atestado da iteração anterior, recupera bytes via git blob SHA e recusa iteração sem diff — `cli/delta_review.py` · `assert_diff_non_empty`
✓ Sonda de compactação de contexto que extrai palavras-chave de TLDRs e verifica se sobrevivem a um resumo via API Anthropic — `cli/compaction_probe.py` · `probe_keyword_survival`
✓ Carregador/validador de configuração .claude/orchestra.json com merge profundo e validação sem jsonschema — `cli/config.py` · `load_config`
✓ Índice automático de ADRs que extrai relações Supersedes/Superseded by e detecta links não bidirecionais — `cli/decisions_index.py` · `collect_adrs`

### hdeibler/universal-design-principles — descartar

- Código: 326 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório só tem Markdown e JSON de manifesto; nenhuma linguagem de programação com bytes de código — `README.md` · `universal-design-principles`
✓ Pacote distribuído como plugin de agentes (marketplace) com manifesto de plugin — `.claude-plugin/marketplace.json` · `marketplace`
✓ Skills são documentos de princípios de design (ex.: lei de Hick, affordance), com referências em Markdown — `plugins/cognition-and-learnability-principles/skills/hicks-law/SKILL.md` · `hicks-law`
✓ Há routers de skills por categoria, mas também só em Markdown — `plugins/aesthetics-and-emotion-principles/skills/aesthetics-router/SKILL.md` · `aesthetics-router`
✓ Categorias de plugins cobrem estética, cognição, interação, percepção e processo/robustez — `plugins/perception-and-hierarchy-principles/README.md` · `perception-and-hierarchy-principles`
✓ Não há Cargo.toml, crates, src/ nem qualquer arquivo Rust na árvore — `docs/architecture.md` · `architecture`
✗ Conteúdo voltado a design de produto/UI, não a orquestração, execução de código, memória ou protocolos de agentes — `docs/how-skills-trigger.md` · `how-skills-trigger`

### helderberto/tracerkit — descartar

- Código: 62 arquivos, 9 KB; linguagens: ts 12 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um instalador de skills em Markdown para o Claude Code, em TypeScript; o zylos já planeja skills completas (37.12), skills por método (34.9) e estrutura .tracerkit-like, com mecanismo próprio mais rico
- Já no plano: 37.12, 34.9, 30.8, F33 (trilha de skills)

✓ CLI com comandos init/update/uninstall que apenas instala e sincroniza arquivos de skills, sem lógica de execução de agentes — `src/cli.ts` · `run`
✓ Instala skills com prefixo tk: copiando de um diretório de templates para .claude/skills/ — `src/templates.ts` · `copyTemplates`
✓ Detecção de arquivos modificados por hash SHA-256 para decidir o que sobrescrever no update — `src/templates.ts` · `diffTemplates`
✓ Cinco skills de processo (brief, prd, plan, build, check) que são só Markdown, não código — `src/constants.ts` · `SKILL_NAMES`
✓ Update preserva arquivos editados pelo usuário e remove skills deprecadas — `src/commands/update.ts` · `update`
✓ Uninstall remove os diretórios de skills mantendo artefatos em .tracerkit/ — `src/commands/uninstall.ts` · `uninstall`
✓ Init delega ao update quando skills já existem — `src/commands/init.ts` · `init`

### heleninsights-dot/phd-deepread-workflow — descartar

- Código: 51 arquivos, 68 KB; linguagens: py 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Python que despacha subcomandos (doctor, extract, generate, canvas, batch, verify) para scripts separados via subprocess — `scripts/phd_deepread.py` · `main`
✓ Extração de PDF com árvore de decisão Text-First: pré-varre páginas com PyMuPDF e cai para Tesseract OCR quando texto pesquisável é insuficiente — `scripts/extract.py` · `assess_pdf_searchability`
✓ Geração de prompt de literature note que injeta texto extraído e template .clauderules para colar manualmente no Claude Code (não é orquestração de agente) — `scripts/generate.py` · `create_claude_prompt`
✓ Cria template JSON Canvas de 9 nós de pensamento crítico, com preenchimento best-effort por regex a partir de nota gerada — `scripts/canvas.py` · `create_canvas_template`
✓ Processamento em lote de PDFs de uma pasta chamando o CLI por subprocess, com pulo de saídas existentes — `scripts/batch.py` · `run_step`
✓ Verificação de dependências (PyMuPDF, pytesseract, Pillow, binário tesseract, templates empacotados) com códigos de saída — `scripts/doctor.py` · `check_package`
✓ Pipeline completo em processo que invoca mains de outros scripts manipulando sys.argv com argv sintético — `scripts/process.py` · `run_all`
✓ Empacotado como plugin do Claude (.claude-plugin/marketplace.json) com SKILL.md; nada de gateway, memória/RAG, sandbox ou MCP — `scripts/__init__.py` · `cli_main`

### hellotern/sextant — descartar

- Código: 29 arquivos, 12 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: sim: skills e instruções de projeto já estão em 37.12 e 37.2, e hooks no laço do agente em 37.3; nada aqui vai além

✓ Script instalador que resolve diretivas '! include' e gera regras .mdc e comandos para o Cursor — `.cursor-plugin/install.py` · `resolve_includes`
✓ Remove YAML frontmatter do início de arquivos Markdown replicando comportamento de awk — `skills/principles/strip_frontmatter.py` · `strip_frontmatter`
✓ Catálogo de comandos derivados das skills (fix-bug, add-feature, plan, ship etc.) — `.cursor-plugin/install.py` · `COMMANDS`
✓ Instalação e desinstalação escrevendo/removendo arquivos em .cursor/rules e .cursor/commands — `.cursor-plugin/install.py` · `install`
✓ Geração de comando embute o corpo das skills com frontmatter de descrição renderizado — `.cursor-plugin/install.py` · `build_command`
✗ Plugin distribui skills em Markdown para Claude Code, Codex e Cursor via arquivos de manifesto de marketplace, sem código de agente — `.claude-plugin/plugin.json` · `plugin.json`

### helpcode-ai/anythingmcp — descartar

- Código: 5626 arquivos, 128 KB; linguagens: ts 608 arq., tsx 133 arq., mjs 38 arq., py 27 arq., sh 16 arq.; licença detectada: AGPL (modelo: AGPL (com parte EE separada em deploy/ee/LICENSE))
- Serve ao zylos: Pouco: as ideias de servidor MCP multi-tenant com chave por servidor, importação de especificações (SOAP/OpenAPI/GraphQL) e teste E2E de injeção já estão no F27A, 28.8 e 26.2. O desligamento gracioso com deadline é detalhe útil para o item 18.7, mas em outro stack.
- Já no plano: F27A (27.1–27.6 servidor MCP), 28.8 (importar OpenAPI), 26.2 (fuzzing/testes), 18.7 (encerramento limpo)

✓ Servidor MCP embutido como microserviço NestJS com endpoint global e por servidor (/mcp e /mcp/:serverId), montado via estratégia mcp-nest antes do listen — `packages/backend/src/main.ts` · `mcpStrategy`
✓ Teste E2E que cria conectores REST, SOAP, GraphQL e DATABASE, gera chave de API vinculada ao servidor MCP e invoca ferramentas reais via StreamableHTTPClientTransport, incluindo teste de injeção SQL — `scripts/smoke-test/main.ts` · `callMcpTool`
✓ Editor web de ferramentas que mapeia templates REST/GraphQL/SOAP/SQL/OData para chamadas, com detecção automática de parâmetros de caminho e de corpo — `packages/frontend/src/components/tool-editor/index.tsx` · `ToolEditor`
✓ Desligamento gracioso com prazo: fecha conexões ociosas, corta keep-alive após meia janela e força exit no deadline — `packages/backend/src/main.ts` · `shutdownTimeoutMs`
✓ Gerador de repositórios satélite derivados de catálogo JSON de adaptadores, com verificação de que promessas do About têm ferramenta correspondente — `scripts/satellites/lib.mjs` · `checkSatellite`
✓ CLI de gerenciamento que chama o servidor MCP e a API de gerenciamento, com chave só por stdin/env e confirmação para ferramentas destrutivas — `packages/cli/src/index.ts` · `confirmDestructive`
✓ Serviço EE em Python de extração de arquivos (PDF, Office, OCR) com guarda de zip — `deploy/ee/file-extractor/app/main.py` · `worker`
✓ CI robusta com Playwright, CodeQL, Trivy e docker-publish no próprio repositório — `.github/workflows/ci.yml` · `ci`

### hermitsh-ai/hermitsh-shrimp-plugin — descartar

- Código: 8 arquivos, 720 KB; linguagens: mjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore tem 8 arquivos, todos de configuração/documentação de plugin (.claude-plugin, .mcp.json, README, commands, skills), sem nenhum trecho de código central — `.claude-plugin/plugin.json` · `plugin.json`
✗ Existe um único arquivo JavaScript no servidor MCP, mas o resumo marca 'nenhum arquivo de código encontrado', ou seja, nada aproveitável foi demonstrado — `servers/shrimp-mcp.mjs` · `shrimp-mcp.mjs`
✗ A interface com o usuário é um comando em Markdown, não lógica de código — `commands/shrimp-pair.md` · `shrimp-pair.md`
✗ O conteúdo funcional principal é uma skill em Markdown com referências de ferramentas, típico de empacotamento para Claude Code, sem mecanismo próprio — `skills/hermitsh-shrimp/SKILL.md` · `SKILL.md`
✗ Não há arquivo de licença no repositório — `README.md` · `README.md`

### heymrun/heym — descartar

- Código: 2890 arquivos, 61 KB; linguagens: py 734 arq., vue 415 arq., ts 299 arq., sh 14 arq., js 3 arq.; licença detectada: MIT (modelo: MIT (com COMMONS-CLAUSE.md presente, o que pode restringir uso comercial de partes))
- Serve ao zylos: nada diretamente: é Python/Vue, não Rust, e os mecanismos equivalentes (MCP servidor/cliente, A2A, RAG vetorial, HITL/aprovação, memória de agente, triggers) já estão nas fases F21, F22, F27 e F15 do plano. No máximo serviria como referência funcional de UX de workflow, que o plano já cobre nos Fluxos.
- Já no plano: F27 (27A/27C MCP e A2A), F22 (memória/RAG), F21 (SOAR/triggers), F15 (aprovação/HITL)

✓ Backend FastAPI com 163 migrações Alembic que criam tabelas de workflows, credenciais (~30 tipos de integração), OAuth, HITL, dashboards, suites de agentes e servidores MCP — `backend/alembic/versions/163_mcp_api_key_version.py` · `alembic`
✓ Executor de workflows com recuperação de execuções, cancelamento via barramento e filas de execução no arranque do app — `backend/app/main.py` · `execution_recovery_service`
✓ API A2A exposta como módulo de rotas do backend — `backend/app/api/a2a.py` · `a2a`
✓ API de memória de agente como módulo de rotas separado — `backend/app/api/agent_memory.py` · `agent_memory`
✓ RAG via Qdrant/pgvector com pools aquecidos no arranque e ingest jobs de vector store — `backend/app/main.py` · `warm_up_qdrant_pools`
✓ Serviço de sandbox com workspaces de arquivos de chat e janitor de sandbox Kubernetes — `backend/app/services/sandbox/kubernetes/janitor.py` · `run_janitor`
✓ Frontend Vue 3 com arquitetura de ports (injeção de dependências entre hosts) para HITL, voz e credenciais — `frontend/src/ports/index.ts` · `usePort`
✓ Triggers por polling de Gmail/IMAP/Outlook/Google e consumidores RabbitMQ/WebSocket iniciados no lifespan — `backend/app/services/imap_trigger_service.py` · `imap_trigger_manager`

### hiskudn/claude-notify — descartar

- Código: 22 arquivos, 25 KB; linguagens: sh 4 arq., swift 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (aprox.: F15 aprovação fora do cockpit item 15.8 — Telegram e canais; notificações do app desktop já cobertas pelo F19)

✓ Installer detecta ~/.claude e injeta hooks Stop/PermissionRequest no settings.json via script Python embutido — `install.sh` · `installed_any`
✓ Script de notificação extrai contexto da ferramenta pedindo aprovação (Bash command, Write/Edit file) do JSON do hook — `notify.sh` · `permission_context`
✓ Notificador macOS usa NSUserNotification com botão Allow e, ao clicar, ativa o editor via AppleScript/accessibility — `notifier/Notifier.swift` · `userActivated`
✓ AppActivator foca a janela correta via AXUIElement (raise por título de janela) e CLI --reuse-window do editor — `notifier/AppActivator.swift` · `activate`
✓ App nativo é construído com swiftc, assinado ad hoc para TCC (AXIsProcessTrusted) — `build.sh` · `codesign`
✓ Uninstaller remove os hooks injetados filtrando comandos pelo prefixo do notify.sh — `uninstall.sh` · `prefix`

### holistics/skills — descartar

- Código: 803 arquivos, 12 KB; linguagens: sh 5 arq., js 3 arq., ts 1 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada além de confirmação de padrão: o formato de skill com frontmatter e carregamento progressivo já está no item 37.12, e a validação de frontmatter é trivial. O conteúdo das skills é específico do produto Holistics (AQL/AML), sem transferência para o zylos.
- Já no plano: 37.12 (skills completas), 37.3 (ganchos do laço do agente), F13.5 (detector de simulação/validação em CI)

✓ Validador que percorre todos os SKILL.md via glob e exige campos de frontmatter 'name' e 'description' não vazios, falhando com lista de erros — `scripts/validate-frontmatter.js` · `REQUIRED_FIELDS`
✓ Script de bump de versão que atualiza plugin.json e marketplace.json para ecossistemas Claude e Cursor em lockstep e gera CHANGELOG com conventional-changelog — `scripts/bump.js` · `ecosystems`
✓ Script que sincroniza diretórios marcados com arquivo .link copiando o conteúdo da origem e regravando o ponteiro — `scripts/sync-links.sh` · `sync_link`
✓ Runner de testes que descobre e executa todos os arquivos *.test.sh sob tests/ e retorna erro se algum falhar — `scripts/test.sh` · `total`
✓ Configuração de commitlint com enums de escopo por plugin e tipos extras 'security' e 'release' — `.commitlintrc.ts` · `Configuration`
✗ Script que renderiza templates de agentes substituindo diretivas `<!-- include: <path> -->` pelo conteúdo do arquivo referenciado, com modo --check que falha se o agente renderizado está desatualizado — `scripts/build-agents.js` · `RE_INCLUDE_NOT_LITERAL__USE: INCLUDE`
✗ Arquivo de definição de hooks do plugin de desenvolvimento, acompanhado de um hook shell de validação de AML — `plugins/holistics-development/hooks/hooks.json` · `hooks.json`

### honeycombio/agent-skill — descartar

- Código: 103 arquivos, 17 KB; linguagens: sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de mecanismo novo: o padrão de hooks antes/depois de ferramenta com cache consultivo já está coberto pelos itens 37.3 (ganchos do laço do agente) e F14 (governança, 14.7). O conteúdo dos skills é específico do Honeycomb/OTel e não é código.
- Já no plano: 37.3, 14.1-14.7 (F14), 14.7

✓ Script que sobe um OTel Collector via Docker com config gerada em temp, exportando para Honeycomb ou só arquivos NDJSON, com trap de limpeza — `honeycomb/scripts/start-collector.sh` · `cleanup`
✓ Hook PostToolUse que extrai nomes de colunas da resposta de ferramenta MCP, junta em cache por sessão e marca completude só quando o schema inteiro (get_dataset_columns, total_pages <= 1) foi cacheado — `honeycomb/hooks/scripts/cache-columns.sh` · `complete_marker`
✓ Hook PreToolUse que valida colunas do query_spec contra o cache, sempre consultivo (systemMessage, nunca deny), com ajuste de firmeza conforme completude do cache — `honeycomb/hooks/scripts/validate-query.sh` · `is_wellknown`
✓ Validação ignora prefixos relacionais de consulta (any./root./none./parent./child.) antes de comparar com o cache — `honeycomb/hooks/scripts/validate-query.sh` · `strip_relational_prefix`
✓ Sugestões de correção de colunas por fuzzy match com difflib do Python, para o modelo se autocorrigir sem ida e volta à API — `honeycomb/hooks/scripts/validate-query.sh` · `suggestions`
✓ Definições de colunas bem conhecidas estruturais que passam validação mesmo fora do cache — `honeycomb/hooks/scripts/validate-query.sh` · `WELLKNOWN`
✗ O núcleo do repositório são skills em Markdown para plugins Claude/Codex/Cursor (observabilidade Honeycomb), sem lógica de runtime além de scripts bash e testes em Python — `honeycomb/.claude-plugin/plugin.json` · `plugin`

### hongdangmoo49/oh-my-obsidian — descartar

- Código: 153 arquivos, 56 KB; linguagens: mjs 29 arq., sh 13 arq., ps1 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook de Stop que executa runner Node para salvar contexto da sessão no vault Obsidian — `hooks/stop-hook.sh` · `codex-hook-runner.mjs`
✓ Script de migração que edita settings.json do Claude Code com verificação de estado e backup antes de aplicar — `scripts/claude-auto-save.mjs` · `privateJsonAtomic`
✓ Instalador Windows que cria estrutura de diretórios de registro de trabalho no vault e define variável de ambiente — `scripts/install.ps1` · `Write-Info`
✓ Preflight que detecta instalação do Obsidian via registro, winget, CLI e recomenda instalação automática — `scripts/obsidian-app-preflight.ps1` · `Test-ObsidianProtocol`
✓ Script bash extenso que verifica git, contexto (container/wsl/native) e gera relatório JSON de preflight — `scripts/obsidian-app-preflight.sh` · `detect_context`
✓ Setup que baixa, valida e instala o plugin obsidian-git no vault com presets safe/team-sync e estado versionado — `scripts/obsidian-git-setup.mjs` · `applySetup`
✓ Testes em Node para hooks e scripts, incluindo avaliação de recall com fixtures — `plugins/oh-my-obsidian/tests/recall-evaluation.test.mjs` · `recall-evaluation`
✗ Configuração de hooks do Codex com scripts de recuperação e segurança de sessão — `.codex/hooks/oh-my-obsidian/auto-session-recovery.mjs` · `auto-session-recovery`

### hopding/pdf-lib — descartar

- Código: 759 arquivos, 15 KB; linguagens: ts 143 arq., js 10 arq., java 2 arq., h 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ API pública de documentos PDF com criação, carregamento e salvamento de bytes — `src/api/index.ts` · `PDFDocument`
✓ Camada core com parser e escritor de objetos PDF próprios — `src/core/index.ts` · `PDFParser`
✓ Suporte a formulários AcroForm com campos tipados — `src/api/form/index.ts` · `PDFForm`
✓ Modelo de objetos PDF de baixo nível (dict, array, stream, refs) — `src/core/index.ts` · `PDFObject`
✓ Incorporação de fontes padrão, customizadas e subconjuntos — `src/core/index.ts` · `CustomFontSubsetEmbedder`
✓ Parser dedicado a cross-reference streams — `src/core/index.ts` · `PDFXRefStreamParser`
✓ Scripts de teste manuais em múltiplos runtimes (Node, Deno, RN, web), não teste automatizado de unidade — `apps/deno/index.ts` · `main`

### hostinger/claude-plugin — descartar

- Código: 80 arquivos, 107 KB; linguagens: mjs 16 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada essencial: o cliente MCP por stdio, o rastro de execuções com eventos, skills em Markdown e o lease de sessão já são cobertos pelas fases 27B/27.16, 37.12, 14.x e 26.5 do plano. O máximo aproveitável seria a ideia de desambiguar PID reutilizado pelo horário de início no gerenciamento de processos do daemon (F20), detalhe pequeno.
- Já no plano: 37.16, 37.12, 14.5/14.6 (livro de evidências e rastro), 26.5 (lease de execução), F20

✓ Cliente MCP local completo sobre stdio com JSON-RPC delimitado por linha, mapa de chamadas pendentes, timeout por chamada e handshake initialize/notifications-initialized — `skills/hostinger-headless/hostinger-mcp.mjs` · `connect`
✓ Criação de conteúdo WordPress em lote a partir de um JSON único, com validação declarativa de formas (SHAPES), slugs únicos e pais antes de filhos para idempotência de re-execução — `skills/hostinger-headless/push-content.mjs` · `validate`
✓ Log de execução por domínio com eventos tipados (issue, feedback, skill_gap, good), estágios, relatórios e deduplicação de achados já registrados — `skills/hostinger-headless/run-log.mjs` · `claimLock`
✓ Lock de sessão que identifica o dono subindo a árvore de processos (descartando wrappers como sh/bash/codex-linux-sandbox) e distingue lock own/live/dead/unverified pelo tempo de início do PID — `skills/hostinger-headless/run-log.mjs` · `currentHolder`
✓ Tabela de processos via Get-CimInstance no Windows e ps no Unix, com sinalização de grupo (taskkill /T no Windows, kill de grupo no Unix) e desambiguação de PID reutilizado pelo horário de início — `skills/hostinger-headless/processes.mjs` · `signalGroup`
✓ Gerenciador de servidores locais de dev: escolhe porta livre, faz spawn destacado com log em arquivo, espera o HTTP responder e grava estado em servers.json para parar tudo no fim do run — `skills/hostinger-headless/servers.mjs` · `startServer`
✓ Subagentes de verificação visual escrevem answer.txt por rodada, e o script converte achados em eventos de issue, marcando resolvido quando a re-checagem responde 'fixed' — `skills/hostinger-headless/check-findings.mjs` · `parseArgs`
✓ Sincronizador que baixa skills do pacote npm @hostinger/mcp e valida o frontmatter name de cada SKILL.md antes de copiar — `scripts/sync-skills.mjs` · `resolveSkillsRoot`

### houseofmvps/ultraship — descartar

- Código: 208 arquivos, 42 KB; linguagens: mjs 47 arq., sh 8 arq., js 2 arq., cjs 1 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de ideias: os ganchos determinísticos (guard-bash, currency-guard) são equivalentes simplificados de itens que o zylos já planeja com mais profundidade (F14, 34.1, 37.3). Nada de código reaproveitável em Rust.
- Já no plano: F14 (14.1-14.8), 34.1 (classificador de risco de comando), 37.3 (ganchos do laço do agente), 37.2 (instruções em arquivo tipo CLAUDE.md)

✓ CLI Node standalone que roda ferramentas de auditoria (SEO, a11y, segredos, deps) como subprocessos e imprime scorecard — `bin/ultraship.mjs` · `runShip`
✓ Servidor HTTP/WebSocket manual que serve telas HTML de brainstorm e grava eventos de escolha em arquivo — `skills/brainstorming/scripts/server.cjs` · `decodeFrame`
✓ Hook PreToolUse que bloqueia comandos Bash destrutivos por regex (rm -rf, DROP TABLE, force-push) — `hooks/guard-bash.sh` · `BLOCKED`
✓ Hook de prompt que injeta diretriz determinística de verificação de fontes atualizadas para perguntas sensíveis a versão — `hooks/currency-guard.sh` · `inject`
✓ Pós-compactação re-injeta contexto de sessão e checa idade do CLAUDE.md — `hooks/post-compact.sh` · `CONTEXT`
✓ Hook SessionStart que exige leitura de MEMORY.md antes de tarefas — `hooks/session-start.sh` · `json_context`
✓ Hook que restringe edições a um diretório congelado via arquivo de estado — `hooks/guard-edit.sh` · `FREEZE_FILE`
✓ Ranqueador de severidade de achados de auditoria compartilhado entre scorecard e gate bloqueante — `tools/lib/ship-scoring.mjs` · `computeShipScores`

### hrsandrabi/diataxis — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: são apenas arquivos de instruções em Markdown para o Claude escrever documentação, sem mecanismo, trait ou implementação reaproveitável. No máximo inspiração textual para guias de escrita de docs do zylos, o que não exige código deste repo.
- Já no plano: não (e nada a cobrir — não há código)

✗ O repositório não contém nenhum arquivo de código executável (nenhuma linguagem, 0 KB de código) — `README.md` · `(nenhum símbolo — o trecho não traz código)`
✗ É distribuído como plugin do Claude, não como biblioteca ou serviço — `.claude-plugin/plugin.json` · `(nenhum símbolo — só manifesto JSON do plugin)`
✗ Define uma skill por quadrante da Diátaxis (tutorial, how-to, referência, explicação) — `skills/tutorial/SKILL.md` · `(nenhum símbolo — apenas texto em Markdown)`
✗ Cobertura completa dos tipos de documento Diátaxis, incluindo survey e escrita de docs — `skills/write-doc/SKILL.md` · `(nenhum símbolo — apenas texto em Markdown)`
✗ Guia de survey próprio do repositório — `skills/survey/DIATAXIS.md` · `(nenhum símbolo — apenas texto em Markdown)`
✗ Licença MIT declarada no repositório — `LICENSE` · `(nenhum símbolo)`

### hu-shukang/lambda-api-plugin — descartar

- Código: 33 arquivos, 23 KB; linguagens: js 2 arq., sh 1 arq., ts 1 arq., py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: 37.12 (skills completas), 37.13 (subagentes declarados) e 37.3 (ganchos do laço do agente) já cobrem o padrão skills/subagentes/hooks de forma mais completa

✓ Plugin com agentes definidos só como arquivos Markdown (biome-check, generate-lambda, run-tests, setup-project, write-tests), sem código de orquestração — `agents/generate-lambda.md` · `generate-lambda`
✓ Hooks são scripts Node triviais que leem JSON do stdin no evento SubagentStart e apenas imprimem log com agent_type e agent_id — `hooks/scripts/log-subagent-start.js` · `agentId`
✓ Hook de parada igualmente trivial: imprime tipo, id e últimos 120 caracteres da mensagem do assistente — `hooks/scripts/log-subagent-stop.js` · `lastMessage`
✓ Script bash de validação de stack CDK: detecta linguagem do projeto, roda `cdk synth --quiet` e conta recursos dos templates com jq — `skills/aws-cdk-development/scripts/validate-stack.sh` · `detect_language`
✓ Script Python de diagnóstico de projeto TypeScript: verifica tsconfig, ferramentas no package.json e roda `npx tsc --noEmit` para contar erros — `skills/typescript-expert/scripts/ts_diagnostic.py` · `check_type_errors`
✓ Biblioteca de tipos utilitários TypeScript (Brand, Result com ok/err, DeepReadonly) para copiar em projetos, não para executar — `skills/typescript-expert/references/utility-types.ts` · `assertNever`
✗ Skills são documentos de referência (Middy, OpenAPI, Powertools, Zod) com assets estáticos de utilitários de logger/response — `skills/lambda-api-developer/assets/logger.util.ts` · `logger.util.ts`

### hua-labs/tap — descartar

- Código: 474 arquivos, 34 KB; linguagens: ts 198 arq., sh 13 arq., ps1 10 arq., mjs 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Pouco: a ideia de saúde de runtime com detecção de turno preso e classificação de bindings (stuck-turn/stale-owner) pode inspirar o 'zylos-cli doutor' (17.8), mas o mecanismo depende de IPC proprietário do Codex e de arquivos compartilhados, incompatível com a arquitetura de gateway/aprovação do zylos.
- Já no plano: F27 (27.8–27.12 agentes externos, ACP/A2A), 17.8 (diagnóstico), 31.x (projetos com coordenador), 37.13 (subagentes)

✓ CLI com dezenas de comandos (init, bridge, up/down, headless, serve MCP stdio, doctor) que configura comunicação entre agentes de runtimes externos — `src/cli.ts` · `serveCommand`
✓ Registro de adapters para runtimes externos claude, codex e gemini — `src/adapters/index.ts` · `getAdapter`
✓ Ponte via WebSocket para o app-server do Codex (SDK externo, não protocolo aberto) — `bridges/codex-app-server-bridge.ts` · `codex-app-server-bridge`
✓ Transporte experimental de controle do Codex via named pipe do Windows, para iniciar turnos no agente externo — `src/transport/experimental/codex-ipc-control.ts` · `buildFollowerStartTurnParams`
✓ Saúde do runtime Codex classificando turnos presos/obsoletos com recomendações de recuperação — `src/codex-health/index.ts` · `classifyCodexBindings`
✓ Recibos de consentimento com TTL para entregar mensagens entre agentes — `src/transport/consent.ts` · `consumeConsentReceipt`
✓ Emissão de prompt para mensagem roteada entre agentes (interpolação em texto do CLI) — `src/routing/tap-message-prompt.ts` · `buildTapMessagePrompt`
✗ Coordenação de instâncias por diretório de arquivos compartilhado (inbox, claims, presença) em vez de gateway — `packages/tap-plugin/channels/tap-claims.ts` · `tap-claims`

### huangbaixun/harness-engineering — descartar

- Código: 364 arquivos, 63 KB; linguagens: sh 11 arq., py 8 arq., js 2 arq., cjs 1 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Runtime de hooks que injeta contexto de sessão e bloqueia término se verificação configurada falhar, em Python, não Rust — `scripts/harness_runtime.py` · `run_verification`
✓ Adapter de hooks stdin do Claude Code que protege acesso direto a arquivos secretos como .env e id_rsa — `scripts/claude_hook.py` · `protect`
✓ Sincronização bidirecional features.json ↔ GitHub Issues via CLI gh, com lock por mkdir e cópia-sombra de fingerprints — `scripts/harness_sync.py` · `acquire_lock`
✓ Servidor WebSocket RFC 6455 em Node para companheiro visual de brainstorming, com token de sessão em cookie — `skills/brainstorming/scripts/server.cjs` · `computeAcceptKey`
✓ Inicializador offline de projeto que copia skills/templates com detecção de conflitos e criação exclusiva de arquivos — `scripts/harness_init.py` · `build_plan`
✓ Checkpoint mínimo de progresso com escrita atômica via tempfile e os.replace — `scripts/harness_state.py` · `write_json_atomic`
✗ A maior parte do repositório são docs, evals, skills em Markdown e templates, não código executável de agentes — `docs/decisions/0001-skill-based-architecture.md` · `features.json`

### hummer98/using-cmux — descartar

- Código: 27 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum byte de código; a árvore só tem .md, .json, imagens e scripts bin sem fonte visível — `README.md` · `using-cmux`
✓ Comandos slash definidos apenas como documentação Markdown (cfork, cmux, ctab), sem implementação — `commands/cfork.md` · `cfork`
✓ Skill de wrapper em Markdown descrevendo uso do tmux via CLI binária, sem lógica própria — `skills/ctab/SKILL.md` · `ctab`
✓ Scripts executáveis sem código-fonte na árvore, impossíveis de auditar ou portar — `bin/cmux-send` · `cmux-send`
✗ Plugin empacotado para Claude Code com marketplace.json e plugin.json, não uma biblioteca ou ferramenta autônoma — `.claude-plugin/plugin.json` · `plugin`
✗ Especificação de equipe ('.team/specs') com requisitos/tarefas, não mecanismo executável — `.team/specs/design.md` · `design`

### humworkai/humwork-mcp — descartar

- Código: 20 arquivos, 6 KB; linguagens: sh 7 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada em código: é bash para hooks do Claude Code, sem Rust, sem MCP. A ideia de 'detectar agente travado em rejeições e escalar para humano' já está melhor coberta pelo plano (ganchos do laço do agente e catálogo de pedidos ao humano).
- Já no plano: 37.3 (ganchos do laço do agente), 35.3 (catálogo tipado de pedidos ao humano), 34.5 (investigador de CI / playbook)

✓ Limpa os arquivos de estado da sessão em /tmp ao terminar (edits, user_turn, attempted) — `humwork/hooks/cleanup.sh` · `session_id`
✓ Envia a mensagem do usuário a um endpoint remoto (humwork-backend.onrender.com/api/v1/classify-feedback) via curl com timeout de 4s e, em falha, marca como rejeição por padrão — `humwork/hooks/mark-user-turn.sh` · `is_rejection`
✓ Conta rejeições acumuladas e, a partir de 2 reeditações sem consult_expert, sugere ajuda humana (não bloqueante) — `humwork/hooks/pre-edit-check.sh` · `total_edits`
✓ No PostToolUse, injeta contexto no modelo e no usuário via hookSpecificOutput/systemMessage quando o contador atinge 2+ — `humwork/hooks/track-edit.sh` · `hookSpecificOutput`
✓ Detecta falha de teste/build/lint por regex sobre a resposta da ferramenta e marca a sessão para contar a próxima edição como rejeição — `humwork/hooks/track-test-failure.sh` · `tool_response`
✓ Ao chamar consult_expert, marca a tentativa e zera os contadores da sessão — `humwork/hooks/reset-counter.sh` · `humwork_attempted_`
✓ O próprio pre-edit-check admite em comentário ser quase no-op, pois PreToolUse só suporta allow/deny — o mecanismo real é só um nudge textual — `humwork/hooks/pre-edit-check.sh` · `state_file`

### huzhexin/ziprl — descartar

- Código: 919 arquivos, 162 KB; linguagens: py 449 arq., sh 91 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório (cabeçalhos Apache 2.0 herdados do verl))
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é essencialmente o verl da Bytedance: cabeçalhos Apache e infraestrutura de RL (Ray, TensorDict) no núcleo do protocolo de dados — `verl/protocol.py` · `DataProto`
✓ Configuração base de dataclasses com campos imutáveis e interface de dicionário, infraestrutura de treinamento, não de agentes — `verl/base_config.py` · `BaseConfig`
✓ Loop de agente experimental para compressão de contexto existe na árvore, mas só com configs YAML e scripts shell; não é um mecanismo executável independente — `verl/experimental/agent_loop/context_zip_agent_loop.py` · `AgentLoop`
✓ Avaliador em Python que chama APIs OpenAI/Anthropic com rotação de chaves e URLs para load balancing, script de avaliação de pesquisa — `eval/evaluate.py` · `ModelEvaluator`
✓ Avaliador ReAct com prompt de sistema embutido e parser de saída em formato próprio de chamadas de função — `eval/evaluate_react.py` · `ParsedOutput`
✓ Ferramenta para fundir checkpoints FSDP/Megatron de volta ao formato HuggingFace, utilidade de treino — `verl/model_merger/__main__.py` · `FSDPModelMerger`
✗ Utilitário de qualidade de compressão de contexto acompanha o experimento, ligado ao pipeline de treino GRPO — `verl/context_zip_util/compression_quality.py` · `compression_quality`

### hyhmrright/brooks-lint — descartar

- Código: 703 arquivos, 37 KB; linguagens: mjs 34 arq., py 8 arq., js 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouca coisa: o formato de SKILL.md com frontmatter e o benchmark de parser com corpus congelado são padrões que o zylos já prevê em 37.12 e 34.2; o portão de changelog poderia inspirar o 37.1, mas é trivial. Nada mecânico novo.
- Já no plano: 37.12 (skills completas), 37.17 (revisão de código sob pedido), 37.1 (zylos cuida dos próprios PRs), 34.2 (testes de regressão a partir de rastros), 13.5 (detector de simulação)

✓ Catálogo de skills lido do frontmatter de SKILL.md e registrado num provedor de registry de skills com rank fixo — `lib/index.js` · `parseSkill`
✓ CLI que instala as skills em pastas de plataformas (Claude, Codex etc.) com verificação de sobreposição de caminhos antes de copiar — `bin/brooks-lint.mjs` · `contains`
✓ Hook de sessão que instala comandos em ~/.claude/commands e injeta contexto com a lista das seis skills — `hooks/session-start.mjs` · `installCommands`
✓ Montagem de prompt de sistema por modo, lendo guias de _shared e do modo, compartilhada por CI e runner de evals — `scripts/assemble-prompt.mjs` · `assembleSystemPrompt`
✓ Benchmark de fidelidade do parser de relatórios contra corpus congelado, medindo precisão/recall de códigos de risco e validade SARIF — `scripts/benchmark.mjs` · `scoreReport`
✓ Auditoria de cobertura de changelog que deriva o range da última tag e falha se um PR mesclado não for citado — `scripts/changelog-audit.mjs` · `coverageVerdict`
✓ Portão de release que bloqueia publicação se o CI Validate não tiver passado no commit limpo exato — `scripts/check-release-ci.mjs` · `successfulRun`

### hyperium/http — descartar

- Código: 48 arquivos, 100 KB; linguagens: rs 32 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença MIT e Apache-2.0 (LICENSE-MIT e LICENSE-APACHE na raiz))
- Serve ao zylos: nada — o zylos já usa crates HTTP prontos; nenhum mecanismo daqui é específico de agentes e reimplementar tipos HTTP não aparece em nenhuma fase.
- Já no plano: não — e não precisa: nada do índice trata de tipos HTTP próprios (F28.7 usa ferramenta HTTP existente)

✓ Crate é apenas a biblioteca de tipos comuns do HTTP, sem cliente nem servidor: 'You will notably *not* find an implementation of sending requests or spinning up a server in this crate' — `src/lib.rs` · `Request`
✓ HeaderMap é um multimap especializado para cabeçalhos com múltiplos valores por nome — `src/header/mod.rs` · `HeaderMap`
✓ Parsing de URI com tabela de caracteres válidos e limite de 64 KB, com variantes origin-form/absolute-form/authority-form/asterisk-form — `src/uri/mod.rs` · `Uri`
✓ Mapa de extensões tipado por TypeId para carregar dados extras em Request/Response — `src/extensions.rs` · `Extensions`
✓ Tipo de erro agregado que envolve InvalidStatusCode, InvalidMethod, InvalidUri, InvalidHeaderName e InvalidHeaderValue — `src/error.rs` · `ErrorKind`
✓ String UTF-8 zero-cópia sobre bytes::Bytes com verificação de UTF-8 em debug — `src/byte_str.rs` · `ByteStr`
✓ Benchmarks dedicados a header map, header name/value, method e uri — `benches/src/header_map/basic.rs` · `HeaderMap`
✓ Utilitário gerador de documentação das constantes de cabeçalhos padrão — `util/src/main.rs` · `standard_headers`

### hyperscope-sh/hyperscope-plugins — descartar

- Código: 7 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada de código; no máximo a ideia trivial de instalar skills por diretório, que o plano já cobre melhor nos itens 37.12 e 34.9. Depender de API key de serviço externo fechado contradiz a linha local-first do zylos.
- Já no plano: 37.12 (skills completas), 34.9 (pacote de skills), 35.4 (assinatura de plugins/skills)

✓ Script bash que copia SKILL.md e .env.example de um repositório remoto para diretórios de skills do Claude Code, sem lógica de agente — `install.sh` · `SKILLS_DIR`
✓ Instalação apenas de documentação Markdown como skill, nenhum código executável além do próprio instalador — `plugins/hyperscope/skills/hyperliquid/SKILL.md` · `SKILL.md`
✓ Chave de API escrita em .env com chmod 600 e persistida em ~/.hyperscope/.env como fonte única — `install.sh` · `ENV_KEY`
✓ Escopo de instalação local (./.claude/skills) ou global (~/.claude/skills) decidido por git rev-parse — `install.sh` · `SCOPE`
✓ Modelo de serviço externo: sem chave usa 'free tier' com limites, tudo depende de https://hyperscope.sh — `install.sh` · `HYPERSCOPE_API_KEY`
✓ Sem arquivo de licença e sem código Rust; 1 arquivo sh e demais arquivos de configuração/documentação — `README.md` · `README.md`
✗ Catálogo de plugin de marketplace com um único plugin listado — `.claude-plugin/marketplace.json` · `marketplace.json`

### hq/agentos — indisponível

repositório inexistente ou privado
