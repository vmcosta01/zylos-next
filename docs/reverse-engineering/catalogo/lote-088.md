# Catálogo — lote 088

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 2 · garimpar 7 · descartar 38 · indisponível 3 · tempo do lote: 7 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [mistralai/mistral-vibe](https://github.com/mistralai/mistral-vibe) | analisar a fundo | Harness de agente maduro com motor Rust de sessões (checkpoint/rewind/restore), servidor de sessões JSON-RPC com leases e filas de turno, agente ACP completo e E2E por goldens — mecanismos concretos que complementam F36 (harness2) e 34.2 |
| 2 | [ordewell/ordewell](https://github.com/ordewell/ordewell) | analisar a fundo | Harness de agentes em TypeScript maduro (3308 arquivos com testes) com mecanismos concretos que o plano cobre só parcialmente: isolamento em worktree com merge gates e reparo de conflito, política de comandos por classificação, supervisor com níveis e leases de execução. |
| 3 | [minimax-ai/minimax-code](https://github.com/minimax-ai/minimax-code) | garimpar | Harness de agente maduro em TypeScript (não Rust) com mecanismos concretos — guarda antidescontrole, motor de permissões, árvore semântica de navegador — mas quase tudo já tem item correspondente no plano (F37, 34.x, 35.x); vale garimpar padrões de desenho, não código. |
| 4 | [montevive/autocache](https://github.com/montevive/autocache) | garimpar | Proxy em Go que injeta cache_control da Anthropic com cálculo de ROI e tokenizadores múltiplos; mecanismo concreto e reaproveitável (decidir onde pôr breakpoints de cache por custo) que o plano só menciona como 37.7 (medir taxa de acerto). |
| 5 | [nandhakishorm/laya](https://github.com/nandhakishorm/laya) | garimpar | Não é infra/devops como a categoria antiga diz: é um runtime de inferência local multiplataforma (Python/C++/Go/Java/C#/Rust) para modelos pequenos de decisão tipada com roteamento, calibração e confiança — código real e maduro, útil como classificador leve local, mas fora do foco do plano. |
| 6 | [nevamind-ai/memu](https://github.com/nevamind-ai/memu) | garimpar | Memória de agente madura em Python com padrão concreto de ponte sessão→jobs→commit/discard e adaptadores de host (CLAUDE.md/AGENTS.md/hooks) que o plano cobre só em parte, mas código não-Rust limita o aproveitamento direto. |
| 7 | [razzant/ouroboros](https://github.com/razzant/ouroboros) | garimpar | Plataforma Python de agentes autohospedada (supervisor, CLI, web UI, memória, benchmarks) com mecanismos reais de checkpoint de turno, journal de memória endereçado por SHA-256 e harness de benchmarks, mas a maior parte já está coberta pelo plano e a base é Python, não Rust. |
| 8 | [szarkans/multi](https://github.com/szarkans/multi) | garimpar | Projeto real em bash/python/js de revisão de código multi-agente sobre harnesses (Claude Code, Codex, OpenCode) com harness de avaliação às cegas e portão de uso; não é Rust e o plano já cobre a maior parte, mas a metodologia de eval e o usage gate são reaproveitáveis. |
| 9 | [tracewayapp/traceway](https://github.com/tracewayapp/traceway) | garimpar | Plataforma de observabilidade em Go/Svelte, não agente de IA, mas tem código real e maduro de ingestão OTLP, rastros de IA, servidor MCP montado no gateway e runner sintético com sandbox que podem servir de referência ao zylos. |
| 10 | [mit-han-lab/duo-attention](https://github.com/mit-han-lab/duo-attention) | descartar | Pesquisa de esparsidade de atenção (DuoAttention) para servir LLMs com contexto longo; código Python/CUDA de treino e inferência, sem relação com os mecanismos do zylos e já coberto pelo plano em F25.2/F28. |
| 11 | [mit-lcp/mimic-code](https://github.com/mit-lcp/mimic-code) | descartar | Pipeline de dados biomédicos (MIMIC) em SQL/Python para build e equivalência entre Postgres e DuckDB; nada mecanicamente reaproveitável para um gateway de agentes de IA em Rust. |
| 12 | [mizorewww/laya-mlx](https://github.com/mizorewww/laya-mlx) | descartar | Biblioteca Python de inferência MLX para o modelo de decisão Laya (classificador de perguntas estruturadas), sem relação com agentes Rust/gateway/cockpit do zylos; grande parte do repo são resultados de benchmark em JSON. |
| 13 | [mmiscool/brep](https://github.com/mmiscool/brep) | descartar | Kernel CAD 3D (B-rep, booleanos, chaparia, CAM) em TypeScript com three.js — projeto de modelagem geométrica, sem qualquer relação com agentes de IA, gateway, sandbox ou orquestração do zylos. |
| 14 | [modalminds/mm-eureka](https://github.com/modalminds/mm-eureka) | descartar | Código real, mas é um framework Python de treino RLHF multimodal (fork do OpenRLHF) para treinar modelos de matemática com visão — nada reaproveitável para o zylos em Rust. |
| 15 | [mull-project/mull](https://github.com/mull-project/mull) | descartar | Ferramenta de mutation testing C++/LLVM com camada Rust própria: código real e sólido, mas sem qualquer relação com agentes de IA, gateway, MCP, RAG ou coordenação do zylos. |
| 16 | [myhloli/docvortex](https://github.com/myhloli/docvortex) | descartar | Motor de extração/conversão de documentos (PDF/DOCX/PPTX/XLSX/EPUB/HTML) em Python+Rust; é um parser de documentos, não infraestrutura de agentes de IA, e nada do seu código serve diretamente ao zylos. |
| 17 | [nandhakishorm/cgm-remote-monitor](https://github.com/nandhakishorm/cgm-remote-monitor) | descartar | Nightscout é um servidor de monitoramento de glicose em JavaScript/Express com MongoDB; nada do código serve ao zylos, que é Rust e já cobre os mecanismos afins nas fases F14/F16/F23. |
| 18 | [nandhakishorm/idurar-erp-crm](https://github.com/nandhakishorm/idurar-erp-crm) | descartar | ERP/CRM web em Express+Mongoose/React, sem qualquer componente de agente de IA, gateway de modelos ou execução de código; nada aplicável ao zylos. |
| 19 | [nathangodey/qfilters](https://github.com/nathangodey/qfilters) | descartar | Pesquisa em Python de compressão de KV cache (Q-Filters/KNorm) para transformers/HuggingFace, sem licença, sem relação com Rust nem com qualquer área do plano do zylos. |
| 20 | [nf-core/rnaseq](https://github.com/nf-core/rnaseq) | descartar | Pipeline Nextflow de bioinformática (RNA-seq): domínio, linguagem e infraestrutura sem qualquer mecanismo reaproveitável para o zylos; os poucos scripts Python/R são utilitários de biologia. |
| 21 | [nf-core/sarek](https://github.com/nf-core/sarek) | descartar | Pipeline Nextflow de chamada de variantes em genômica (Nextflow/Groovy + configs e módulos de bioinformática); nenhum mecanismo aplicável a agentes de IA em Rust. |
| 22 | [nvidia/transformerengine](https://github.com/nvidia/transformerengine) | descartar | Biblioteca CUDA/C++ de kernels de baixa precisão (FP8/NVFP4) e roteamento MoE para treino de Transformers em PyTorch/JAX — nada reaproveitável para um projeto Rust de agentes de IA como o zylos. |
| 23 | [nx-nass/nasscad_4.2.7](https://github.com/nx-nass/nasscad_4.2.7) | descartar | CAD 3D em Electron/JavaScript com engine geométrico próprio (STEP/OpenSCAD); nada de agentes de IA, gateway de modelos, MCP ou SOAR. |
| 24 | [ocadml/omanifold](https://github.com/ocadml/omanifold) | descartar | Biblioteca OCaml de bindings para a lib C Manifold (geometria 3D/SDF/mesh), sem nenhum código-fonte legível no resumo e sem relação com agentes de IA, gateway, sandbox ou qualquer componente do zylos. |
| 25 | [open-mmlab/amphion](https://github.com/open-mmlab/amphion) | descartar | Toolkit Python de pesquisa em áudio/fala (TTS, SVC, codecs neurais, vocoder), sem relação com agentes de IA, gateway de modelos ou infra do zylos. |
| 26 | [openbmb/minicpm](https://github.com/openbmb/minicpm) | descartar | Repositório de modelos/demo do MiniCPM (Python): nada mecanicamente reaproveitável ao gateway Rust do zylos, exceto o imo-harness que é um avaliador matemático específico já coberto em espírito pelo plano. |
| 27 | [openhackai/openhack](https://github.com/openhackai/openhack) | descartar | Scanner de segurança de código em TypeScript/Bun (CLI + dashboard web React), ferramenta de produto e não infraestrutura de agentes; o único mecanismo tangível (clientes para Claude Code e Codex CLI) já está coberto pelo plano. |
| 28 | [overmind-core/overmind](https://github.com/overmind-core/overmind) | descartar | Plataforma web SaaS de observabilidade/avaliação/finetuning de agentes LLM (estilo LangSmith) em Python/Django+React, com front-end pesado e infraestrutura Modal/Clerk — fora do escopo Rust do zylos e o único módulo interessante (sandbox com Landlock) já é coberto pelo F17. |
| 29 | [owebeeone/anchorscad-core](https://github.com/owebeeone/anchorscad-core) | descartar | Biblioteca Python de modelagem CAD paramétrica para OpenSCAD (geometria 3D, extrusões, renderização), sem qualquer relação com agentes de IA, gateways de modelos, execução sandboxada, memória/RAG ou coordenação de agentes do zylos. |
| 30 | [pocketbase/pocketbase](https://github.com/pocketbase/pocketbase) | descartar | Backend BaaS em Go com código real e testado, mas infraestrutura web genérica sem mecanismo reaproveitável para agentes de IA em Rust que o plano já não cubra. |
| 31 | [primeintellect-ai/prime-rl](https://github.com/primeintellect-ai/prime-rl) | descartar | Framework Python de treino RL (GRPO/SFT) em GPU com vLLM, sem relação com gateway de modelos, agentes, MCP/ACP ou cockpit Rust do zylos |
| 32 | [prismhq/jev-router](https://github.com/prismhq/jev-router) | descartar | Roteador LLM em Python para o proxy LiteLLM, pequeno (11 KB), que escolhe modelo por preço/capacidade — o zylos (Rust) já cobre roteamento/eficiência de tokens no plano. |
| 33 | [razorback16/openjev](https://github.com/razorback16/openjev) | descartar | Servidor Python/FastAPI de leitura estruturada (classificação de rótulos) sobre DiffusionGemma/vLLM/MLX; código real e competente, mas é infra de inferência acoplada a modelos específicos, não Rust nem componente de agente, e o plano já cobre provedores locais via integração OpenAI-compatível. |
| 34 | [receptron/laya](https://github.com/receptron/laya) | descartar | Biblioteca TS/ONNX que responde perguntas tipadas (choice/score/noul) sobre um estado com um modelo pequeno treinado; não há mecanismo de infra/agentes que o plano não cobre já com provedores locais ONNX (F22.1). |
| 35 | [rianadon/dactyl-configurator](https://github.com/rianadon/dactyl-configurator) | descartar | Configurador web de teclados 3D (Svelte/JS, geradores ClojureScript, Manifold/OpenSCAD em WASM), sem relação com agentes de IA, Rust, gateway, MCP, RAG ou qualquer mecanismo do plano do zylos. |
| 36 | [rome-os/rome](https://github.com/rome-os/rome) | descartar | Produto TypeScript/React de mensageria com concierge e apps, stack e domínio distintos do zylos em Rust; mecanismos de aprovação e rastro já estão cobertos por fases próprias do plano |
| 37 | [sandbox-quantum/switch](https://github.com/sandbox-quantum/switch) | descartar | Plataforma Python/TypeScript de gateway multi-tenant com pontes de chat (Discord/Slack/Teams/Telegram), sem Rust e sem mecanismo que o plano ainda não cubra. |
| 38 | [scienthoon/luce](https://github.com/scienthoon/luce) | descartar | Projeto Python (PyTorch/FastAPI) de mini-cabeça de decisão calibrada sobre LLM para triagem de tickets; nada de Rust, agentes, gateway, sandbox ou MCP, e não há mecanismo reaproveitável que o plano não cubra. |
| 39 | [scitator/animus](https://github.com/scitator/animus) | descartar | Framework mínimo de experimentos de ML em Python (loops de treino, callbacks, engines de treino distribuído), sem relação com agentes de IA, gateway de modelos, sandbox, MCP ou qualquer infraestrutura do zylos. |
| 40 | [snellingio/system-one](https://github.com/snellingio/system-one) | descartar | É um microsserviço Python/MLX para decisões de classificação via logits mascarados (MLX/Metal, macOS); nada de Rust, agentes, gateway ou infra que o zylos aproveite. |
| 41 | [superiorlu/aitreasurebox](https://github.com/superiorlu/aitreasurebox) | descartar | É só um scraper Ruby de GitHub trending que reescreve tabelas de README — nada de agentes, gateway, execução ou memória; irrelevante ao zylos. |
| 42 | [taiki-e/pin-project](https://github.com/taiki-e/pin-project) | descartar | Biblioteca genérica de pin-projection em Rust (macro derive), infraestrutura de ecossistema Rust sem qualquer relação com agentes de IA, gateway, sandbox ou qualquer tema do zylos. |
| 43 | [taiki-e/pin-project-lite](https://github.com/taiki-e/pin-project-lite) | descartar | Crate utilitário maduro e conhecido (macro declarativa pin_project! para projeções de Pin), sem mecanismo novo a garimpar para o zylos; seria no máximo dependência direta, não material de plano. |
| 44 | [thudm/glm-130b](https://github.com/thudm/glm-130b) | descartar | Código real, mas é infraestrutura de inferência/avaliação do modelo GLM-130B em PyTorch/CUDA, sem mecanismo reaproveitável para o zylos. |
| 45 | [thudm/slime](https://github.com/thudm/slime) | descartar | É um framework Python de treino RL (GRPO) com Megatron+SGLang para GPU, domínio alheio ao zylos e sem mecanismo reaproveitável em Rust. |
| 46 | [tianyucodings/nanojev](https://github.com/tianyucodings/nanojev) | descartar | Repositório de pesquisa em RL/jogos (ViZDoom, APPO, navegação em grade) em Python/JS, sem qualquer infraestrutura de agentes de IA reaproveitável ao zylos |
| 47 | [tkem/cachetools](https://github.com/tkem/cachetools) | descartar | Biblioteca Python madura de caches em memória (LRU/LFU/TTL/FIFO/RR) com decorators; código real e bom, mas é infra genérica em Python, sem relação com agentes de IA, gateway, MCP, RAG ou qualquer mecanismo do zylos, e políticas de cache de respostas de provedor não aparecem como lacuna no plano. |
| 48 | [samples/aws-saas-factory-postgresql-rls](https://github.com/samples/aws-saas-factory-postgresql-rls) | indisponível | repositório inexistente ou privado |
| 49 | [sitter/tree-sitter](https://github.com/sitter/tree-sitter) | indisponível | repositório inexistente ou privado |
| 50 | [sitter/tree-sitter-html](https://github.com/sitter/tree-sitter-html) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### mistralai/mistral-vibe — analisar a fundo

- Código: 7073 arquivos, 388 KB; linguagens: py 2248 arq., rs 951 arq., sh 8 arq., c 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O motor do harness em Rust (checkpoint/rewind/restore por handle, sessões isoladas) é referência direta para o F36 (harness2) e para os itens 37.5 e 37.3; o protocolo de sessões do app_server (leases, turnos enfileirados com steer/interrupt, parked sessions) informa 34.19 e 37.15; a suíte de E2E por goldens com fixtures de efeitos é um modelo concreto para o 34.2 (testes de regressão herméticos).
- Já no plano: F36 (harness2), 37.3, 37.5, 37.13, 37.15, 27.15-27.28 (ACP), 34.2, 34.19

✓ Motor Rust de sessões com handles atômicos, registry thread-safe e checkpoint/restore/restauração em novo handle testado — `harness/core/src/engine.rs` · `HarnessEngine`
✓ Núcleo do harness compilado como crate sem host, com bindings opcionais para Node e Python via pyo3/maturin — `harness/core/src/lib.rs` · `python_binding`
✓ Configuração do harness com políticas de compactação, limites de ferramentas programáticas (max_effects, max_operations), subagentes e processos em segundo plano — `harness/core/src/engine.rs` · `ProgrammaticToolSettings`
✓ Servidor de app com protocolo JSON-RPC de sessões: spawn, fork, rewind, archive, mover entre peers, leases e turnos enfileirados/steering — `vibe/app_server/server.py` · `SessionBackend`
✓ Implementação de agente ACP completa: elicitation de perguntas ao usuário, permissões como tool calls, sessões AcpSession e comandos registrados — `vibe/acp/agent.py` · `_build_elicitation_schema`
✓ Load-test comparativo entre variants de build com portão de carga, orçamentos em TOML e gate no CI que falha se orçamentos forem excedidos — `scripts/perf/budget/__main__.py` · `Violation`
✓ Ganchos do laço do agente com timeout padrão configurável (pre_agent, pre_tool), ecoados na UI e bloqueáveis — `vibe/core/hooks/models.py` · `_DEFAULT_HOOK_TIMEOUT`
✗ Testes E2E de TUI com golden files (SVG e requests.json), fixtures de efeitos e infra de PTY própria — `client-e2e/e2e/app_server/golden.py` · `replay`

### ordewell/ordewell — analisar a fundo

- Código: 3308 arquivos, 92 KB; linguagens: ts 895 arq., tsx 119 arq., mjs 117 arq., sh 6 arq., js 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serve como referência de implementação para os itens do F37 (cuidar dos próprios PRs, modos de permissão nomeados, checkpoints) e 34.3 (coordenação de agentes no mesmo repositório): o par worktree-isolation + merge gates + interlock de pouso é o mecanismo mais completo que o plano desenha só no papel. A classificação determinística de comandos e o contrato de admissão do daemon também informam 34.1 e o F18/F20. É TypeScript, então seria tradução de desenho, não reuso direto.
- Já no plano: F37 (37.1, 37.4, 37.13, 37.15), 34.1, 34.3, 27.x (runners/ACP como dados em um conector), F20 (supervisor/daemon)

✓ Política de comandos classifica comandos em tiers (AUTO_COMMANDS, GIT_READONLY_SUBCOMMANDS, REFUSED_COMMANDS) com tipagem CommandTier/CommandClassification — mecanismo concreto equivalente ao item 34.1 do plano — `packages/core/src/index.ts` · `classifyCommand`
✓ Isolamento por git worktree com preview, merge e reparo de conflito implementado como serviço real (não só ADR) — `packages/core/src/index.ts` · `createWorktreeIsolation`
✓ Interlock de pouso: impede ações de git do usuário conflitarem com execução viva, com respostas tipadas — `packages/core/src/index.ts` · `landingInterlock`
✓ Daemon HTTP em Hono com middleware de admissão por token bearer e checagem de origem, recusando upgrade WebSocket não admitido — `packages/web/server/app.ts` · `decideAdmission`
✓ Rota /api/server expõe pid, versão e contrato do daemon (DAEMON_CONTRACT) para clientes verificarem compatibilidade antes de dirigir o daemon — `packages/web/server/app.ts` · `createApp`
✓ Modo não tripulado com tabela explícita de escalonamentos (UNATTENDED_WAIT) decidindo quem responde cada tipo de espera, com códigos de saída distintos (RUN_FAILED_EXIT=2, RUN_WAITS_EXIT=3) — `packages/cli/src/commands/run.ts` · `followExecution`
✓ Aprovações pendentes com política de aprovação configurável (ApprovalMode, allowlist de efeitos) — `packages/core/src/index.ts` · `ApprovalPolicy`
✓ TUI com laço action→reduce→draw→effects e orçamento de repaint (FRAME_INTERVAL_MS) que coalesce rajadas de log — padrão de desenho reaproveitável para cockpit/console — `packages/cli/src/tui/app.ts` · `createApp`

### minimax-ai/minimax-code — garimpar

- Código: 4881 arquivos, 22 KB; linguagens: ts 2755 arq., mjs 34 arq., py 11 arq., cjs 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de desenho para os itens F37 (ganchos do laço, modos de permissão, verificação de objetivo, SDK) e para 34.24 (árvore de acessibilidade com refs) — não para código, que é TypeScript e não é plugável no Rust do zylos. O runaway guard e o classificador de padrões perigosos de comando podem inspirar o item 34.1.
- Já no plano: F37 37.1-37.22 (paridade com Claude Code, hooks, modos de permissão, SDK, /objetivo), 34.24 (árvore de acessibilidade), 35.10 (preempção), 34.1 (classificador de risco de comando)

✓ Camada de extensões SPI com hooks antes/depois, lembretes e ferramentas que podem encerrar o turno — `packages/agent-runtime/src/index.ts` · `createAgentRuntime`
✓ Guarda antidescontrole com replay de trajetória, observações e política de ferramentas verificadas — `packages/agent-extension/src/index.ts` · `runawayGuardExtension`
✓ Modo plano e recuperação de limite de saída e terminal como extensões do laço — `packages/agent-extension/src/index.ts` · `planModeExtension`
✓ Configuração de sandbox com políticas de sistema de arquivos, rede e acesso local — `packages/config/src/index.ts` · `parseSandboxConfig`
✓ Verificação de objetivo com avaliador, evidências, subagente e políticas de verificação — `packages/config/src/index.ts` · `parseGoalConfig`
✓ Navegador que constrói árvore semântica da página com registro canônico de nós e refs — `packages/browser-core/src/index.ts` · `buildSemanticPageTree`
✓ SDK de código como thread programável com erros tipados (ocupado, protocolo, aborto) — `packages/code-sdk/src/index.ts` · `ThreadBusyError`

### montevive/autocache — garimpar

- Código: 86 arquivos, 72 KB; linguagens: go 11 arq., sh 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de injetar automaticamente breakpoints de cache de prompt (system/tools/mensagens) com decisão por custo/break-even é diretamente útil para o item 37.7 (cache de prompt nos provedores) e para a eficiência de tokens da 25.2. A lógica de ROI/tabela de preços por modelo pode ser portada para o gateway do zylos, embora precise de reescrita em Rust e generalização além da API da Anthropic.
- Já no plano: 37.7 (cache de prompt nos provedores), 25.2 (eficiência de tokens)

✓ Calcula candidatos a breakpoint de cache (system, tools, mensagens) com score de ROI e aplica cache_control nos últimos blocos — `internal/cache/injector.go` · `InjectCacheControl`
✓ Escolhe entre 4 modos de tokenizador (anthropic, offline, heuristic, hybrid) conforme config — `internal/cache/injector.go` · `NewCacheInjectorWithConfig`
✓ Calcula write cost, read savings e break-even de cada breakpoint de cache — `internal/pricing/pricing.go` · `EstimateBreakpointROI`
✓ Tabela de preços por modelo (Claude Sonnet/Opus/Haiku) com preços de cache write 5m/1h e read — `internal/pricing/pricing.go` · `NewPricingCalculator`
✓ Servidor HTTP proxy que intercepta /v1/messages, injeta cache e expõe /health e /metrics — `internal/server/handler.go` · `AutocacheHandler`
✓ Encaminha requisições SSE de streaming com flush imediato — `internal/client/anthropic.go` · `ForwardStreamingRequest`
✓ Shutdown gracioso do servidor ao receber SIGINT/SIGTERM — `cmd/autocache/main.go` · `waitForShutdown`
✗ Testes de regressão e comparação do tokenizador — `internal/tokenizer/tokenizer_comparison_test.go` · `tokenizer_comparison_test`

### nandhakishorm/laya — garimpar

- Código: 2433 arquivos, 317 KB; linguagens: py 191 arq., go 77 arq., java 47 arq., cs 34 arq., rs 30 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Poderia servir como classificador local leve (System 1) para o roteador por classificador (32.16/F25.1k): decidir urgência, risco e rota de modelo por request sem LLM, rodando localmente via ONNX. O padrão de calibração de confiança e gate de abstention também seria aproveitável na governança (F14) para abstener decisões de baixa confiança. O runtime em si (Python/Go/C++) não entra no zylos Rust direto, mas o conceito e os checkpoints são reaproveitáveis.
- Já no plano: parcialmente: 32.16 (roteador por classificador), 34.1 (classificador de risco — mas determinístico, sem ML), F25.2 (eficiência de tokens); nada cobre inferência local de decisões tipadas

✓ Roteador que escolhe entre checkpoints (english/multilingual/typed-decisions) por detecção de idioma e estimativa de tokens, com registro de aliases e resolução de nomes — `laya/router.py` · `RouteDecision`
✓ Agente de inferência em C++ sobre ONNX que carrega rl_agent_config.json e tokenizer, valida temperaturas fora de [0.5, 5] e reporta confiança não calibrada — `laya-cpp/src/agent.cpp` · `Agent::Open`
✓ Port do agente ONNX para Go, seguro para concorrência, com fechamento que espera chamadas em voo e verificação de digest SHA-256 do checkpoint — `laya-go/agent/agent.go` · `PredictBatch`
✓ Validador de grafo ONNX que confere dtype/rank/dims das entradas declaradas contra o grafo fundido — `laya-go/onnx/graph.go` · `GraphError`
✓ Sistema de hooks (registro, composição, timeout, hooks assíncronos) em volta de cada predição, com uso agregado — `laya/agent.py` · `HookRegistry`
✓ Calibração de confiança por temperatura e binning por pergunta/tipo, aplicável por checkpoint e por idioma — `laya/agent.py` · `fit_temperature_map`
✓ CLI local com modos routing (sem download, offline) e --predict, presets (triage, guardrail, moderation, router), batch em JSONL e porta de confiança mínima — `laya/cli.py` · `build_parser`
✓ Runtime Python com gate de leitura/escrita para fallback de GPU OOM para CPU sem corromper inferências concorrentes — `laya/agent.py` · `_InferenceGate`

### nevamind-ai/memu — garimpar

- Código: 360 arquivos, 37 KB; linguagens: py 164 arq., js 1 arq., ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O padrão de 'bridging' (fatiar transcrições de sessão em job files, rodar agente headless externo, verificação de recursos e commit/discard com exclusão da própria sessão) é um mecanismo concreto para os itens de autoevolução e memória em três camadas (34.18, 32.6, 34.20). O padrão de adaptadores de host com seam de injeção em CLAUDE.md/AGENTS.md e agente headless por CLI externo complementa 27.8-27.13 e 37.2/37.13. É Python, então valeria como referência de design, não como código a assimilar.
- Já no plano: Parcialmente: F22 (22.1-22.8) e 34.20 cobrem memória/RAG local; 27.8-27.13 cobrem agentes externos headless (Claude Code, Codex); 37.2/37.13 cobrem instruções em arquivo e subagentes; o pipeline de memorize/bridging e os seams por host não têm item específico (34.18/32.6 são os mais próximos)

✓ CLI do núcleo expõe retrieve/list-files/commit sobre um backend de memória agêntica configurável por env (MEMU_*) com SQLite local ou modo nuvem — `src/memu/cli.py` · `_build_backend`
✓ Pipeline de autoevolução 'memorize': prepara run em workspace privado com job files, gera prompt para agente externo e só depois commita ou descarta — `src/memu/cli.py` · `prepare_memorize`
✓ Registro plugável de clientes de embedding por identificador (sdk/httpx) em vez de editar a raiz de composição — `src/memu/embedding/gateway.py` · `EMBEDDING_CLIENT_BUILDERS`
✓ Adaptadores de host declarados como especificação compartilhada (diretório de sessões, arquivo de instrução, agente headless) reaproveitada por todos os CLIs de host — `src/memu/hosts/codex/cli.py` · `HostSpec`
✓ Seam de injeção no Claude Code: instruções de recuperação instaladas no CLAUDE.md global e procedimento instalado como skill em ~/.claude/skills — `src/memu/hosts/claude_code/cli.py` · `CLAUDE_MD`
✓ Correlação de sessão própria sem inspecionar conteúdo: o id da sessão vem de variável de ambiente exportada pelo host (CLAUDE_CODE_SESSION_ID) para o bridging não minerar a própria execução — `src/memu/hosts/claude_code/cli.py` · `SESSION_ID_ENV`
✓ Múltiplas fontes de transcrição por host (Claude Desktop, Codex, Cursor, Hermes, OpenClaw, pi) fatiam sessões novas em job files via TranscriptSource — `src/memu/hosts/codex/cli.py` · `CodexTranscriptSource`
✓ Adaptador do Cursor lida com particularidades reais do host: exigência de --trust para headless e mapeamento de CURSOR_CONVERSATION_ID para o nome do transcript JSONL — `src/memu/hosts/cursor/cli.py` · `SESSION_ID_ENV`

### razzant/ouroboros — garimpar

- Código: 6794 arquivos, 399 KB; linguagens: py 1416 arq., js 311 arq., sh 18 arq., java 11 arq., ps1 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de retomada de turno (continuação com relógio de cota, budget pause e checkpoint de trabalho) e o journal de memória endereçado por SHA-256 com dobras auditáveis são padrões concretos que informam os itens 34.10, 34.20 e 37.5. Os harnesses de benchmarks (GAIA, SWE-bench, terminal_bench, OSWorld) com runbooks e auditoria de contaminação servem de referência de método para a F22.6 e a F26.7. O restante (supervisor, UI, Android) não traz nada além do que as fases já desenham.
- Já no plano: Parcialmente: 34.10 (resiliência de turno/cota), 34.20 (memória em camadas), 37.5 (checkpoints), 22.6 (conjunto de avaliação), 26.7 (benchmarks), 20.1 (supervisor); o checkpoint de turno com relógio cumulativo e o journal de blocos com SHA-256 não têm equivalente exato

✓ Supervisor revive gerações em thread separada, com latches de prontidão, parada por sinal e watchdog de travamento do laço — `server.py` · `_start_supervisor_if_needed`
✓ Ao retomar uma tarefa, carrega e restaura continuações (owner_wait, budget_pause, working_recovery) com relógio de cota/carregamento cumulativo — `ouroboros/agent.py` · `_load_start_continuation`
✓ Falha de tarefa persiste resultado terminal com rastro da exceção, eixo de resultado e status verdadeiramente terminal que não é sobrescrito — `ouroboros/agent.py` · `_task_exception_terminal`
✓ Memória de rascunho em blocos com endereçamento por SHA-256 do conteúdo, journal JSONL e dobras (folds) auditáveis que substituem blocos exatos — `ouroboros/memory.py` · `scratchpad_block_sha256`
✓ Renderização única do scratchpad em Markdown com metadados de dobra e ponteiro para o journal de blocos substituídos — `ouroboros/memory.py` · `render_scratchpad_markdown`
✓ Cliente HTTP de CLI com streaming SSE, erros tipados de conexão/interrupção e verificação de integridade de artefato por SHA-256 — `ouroboros/cli.py` · `OuroborosHTTPClient`
✓ UI web orquestrada por módulos com snapshots de estado sequenciados e isolamento de salas de projeto por conjunto de IDs — `web/app.js` · `createStateSnapshotSequencer`
✓ Provisionamento do userspace Linux dentro de chroot no Android, com verificação de artefato antes de instalar — `android/provision/runtime.py` · `verify_artifact`

### szarkans/multi — garimpar

- Código: 100 arquivos, 38 KB; linguagens: sh 44 arq., py 10 arq., js 2 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A metodologia de eval de revisão de código (reverter fix em worktree, achados achatados, votos às cegas com rubrica estrita) pode alimentar os evals do zylos (F22.6, 37.17) e o noturno (F13.7). O portão de uso (usage-gate.sh) e a classificação de corridas mortas por forma do relatório são úteis para cotas por tenant (16.7) e resiliência de turno (34.10). Os plugins por harness ilustram distribuição de skills, mas 37.12 já cobre.
- Já no plano: 37.17, 37.12, 34.10, 34.11, 13.7, 22.6; a metodologia de avaliação às cegas não está explicitamente coberta

✓ Harness de recall que reverte correções em worktrees descartáveis e roda revisores externos (codex, opencode) sobre o diff, com modos revert/blind/intro — `evals/run.sh` · `run.sh`
✓ Comparação de braços (builtin vs multi) rodando `claude -p` headless com stream-json, extraindo custo, turnos e is_error do último evento de resultado — `evals/run-arms.sh` · `run_arm`
✓ Avaliação às cegas por braço: achados achatados em linhas `FILE:LINE \| claim` e três votos independentes de juiz com rubrica FOUND/PARTIAL/MISS, com cache invalidado por mtime — `evals/grade-arms.sh` · `grade-arms.sh`
✓ Portão de uso que consulta janelas de 5h/7d e espera quando utilização passou do limite, com testes offline que forçam espera para respostas não parseáveis — `evals/test-usage-gate.sh` · `usage-gate.sh`
✓ Plugin OpenCode que registra cada skill como Skill embutida e slash command, com `disableModelInvocation` por flag — `harnesses/opencode/index.js` · `Plugin.define`
✓ Extensão omp que registra um comando por skill e dispara turno com sendMessage triggerTurn — `harnesses/omp/index.js` · `multi`
✓ Detecção de corridas mortas por forma do relatório (mensagem de limite, custo 0, relatório de uma linha), não por evento de rate_limit do transcript — `evals/run-arms.sh` · `limit_hit`
✗ Teste offline do retry de braço com stub de `claude` reproduzindo formas de falha (limite, 403, vazio, killed_timeout) e verificação de que tentativas mortas são postas de lado — `evals/test-arm-retry.sh` · `arm_done`

### tracewayapp/traceway — garimpar

- Código: 5981 arquivos, 72 KB; linguagens: go 731 arq., svelte 383 arq., ts 211 arq., tsx 99 arq., sh 43 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de implementação para o rastro do agente (semântica de spans OTLP, golden files de AI traces de OpenAI/Anthropic/OpenRouter em otelcontrollers/testdata) e para o servidor MCP do F27A, que o traceway já monta no gateway com OAuth protected resource. O runner sintético com sandbox e o loadgen com benchmarks de percentis são modelos para o F21 e para o 26.7. É Go, então nada entra direto — é inspiração e contrato de referência.
- Já no plano: parcial: 14.6 (rastro com atributos), 27.1-27.6 (servidor MCP no gateway), 26.7 (benchmarks), 21.x (SOAR/webhook)

✓ Servidor gin que inicializa banco/migrações, middlewares de auth e acesso por projeto/organização, liga múltiplas portas e notifica o systemd — `backend/cmd/run.go` · `run`
✓ Gateway monta servidor MCP e endpoints well-known de OAuth protected resource para o MCP, com CORS próprio — `backend/cmd/run.go` · `mcpmount.GinHandler`
✓ Migrações de startup com heartbeat que estende o deadline do systemd durante a migração — `backend/cmd/run.go` · `runStartupMigrations`
✓ Runner de checagens sintéticas que faz long-poll do backend, roda specs Playwright e aplica sandbox bubblewrap com aviso quando desligado — `backend/cmd/traceway-runner/main.go` · `ResolveSandbox`
✓ Execução de job do runner isolada contra panic, mantendo o worker vivo e reportando a exceção — `backend/cmd/traceway-runner/main.go` · `executeGuarded`
✓ App de teste instrumentado com OTLP que exporta spans para o backend e grava erros com stack trace — `testing/devtesting-otel/main.go` · `initTracer`
✓ Gerador de carga de ingestão OTLP com fases de throughput, bisection de cliff e checkpoints atômicos de relatório parcial — `benchmarks/loadgen/main.go` · `runBatchSizeRamp`
✓ Benchmark de cache de sourcemaps medindo p50/p95/p99, pico de RSS e hit/miss de cache em disco e memória — `backend/tools/cachebench/run.go` · `runBench`

### mit-han-lab/duo-attention — descartar

- Código: 120 arquivos, 88 KB; linguagens: py 30 arq., sh 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada direto: é código de pesquisa PyTorch/CUDA para treinar e inferir LLMs com KV cache quantizado e atenção esparsa por cabeça, não um mecanismo integrável ao gateway, RAG ou agentes em Rust. No máximo, a ideia de poda de contexto/kv por relevância tangencia os itens de eficiência de tokens (25.2, 35.8) e o roteador por custo (32.16), mas sem implementação reaproveitável.
- Já no plano: não (conceitos tangenciais em 25.2, 35.8 e 32.16 não cobrem atenção esparsa/KV quantizado)

✓ Cache KV estático com quantização INT4 por grupo (escala e zero-point) para cabeças full e streaming, com kernel CUDA carregado em runtime — `demo/int4_kv.py` · `DuoAttentionStaticINT4KVCache`
✓ Funções de quantização/desquantização INT4 com zero-point por grupo que empacotam tensores em buffers pré-alocados — `demo/int4_kv.py` · `quantize_int4_with_zero_point_per_group`
✓ Implementação de atenção Llama sobre o backend QServe (W8A8KV4) que separa atenção de cabeças full e streaming com flash-attn — `demo/w8a8kv4_llama.py` · `LlamaAttention`
✓ Demo de pré-preenchimento em blocos (chunked prefilling) de 32000 tokens com medição de memória pico e latência por token — `demo/run_duo_w8a8kv4.py` · `test_with_chunked_prefilling`
✓ Dataset sintético de recuperação de múltiplas passkeys inseridas em profundidades variadas do haystack para treinar quais cabeças são full attention — `duo_attn/data.py` · `MultiplePasskeyRetrievalDataset`
✓ Treino distribuído com FSDP2 e destilação (hidden states original vs. podado) mais regularização L1 sobre os cabeças de atenção — `duo_attn/train.py` · `apply_fsdp`
✓ Configuração CLI de treino/avaliação com sink/recent size, sparsidade e implementação de atenção streaming — `duo_attn/utils.py` · `parse_args`

### mit-lcp/mimic-code — descartar

- Código: 879 arquivos, 37 KB; linguagens: sh 20 arq., py 15 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Transpilador SQL de BigQuery para Postgres/DuckDB via sqlglot, com dialetos customizados que corrigem DECIMAL(38,9) e diferenças de REGEXP_EXTRACT — `src/mimic_utils/transpile.py` · `transpile_query`
✓ Dialeto DuckDB próprio que reescreve REGEXP_EXTRACT com NULLIF e PARSE_DATETIME para STRPTIME — `src/mimic_utils/sqlglot_dialects/duckdb.py` · `MimicDuckDB`
✓ Dialeto Postgres próprio que renderiza DATETIME_DIFF, GENERATE_ARRAY e ROUND com CAST NUMERIC — `src/mimic_utils/sqlglot_dialects/postgres.py` · `MimicPostgres`
✓ Comparador de equivalência linha a linha entre tabelas derivadas em PostgreSQL e DuckDB, com tolerância numérica, que retorna exit code para travar o CI — `src/mimic_utils/compare_concepts.py` · `compare_concepts`
✓ Validador de sintaxe que tenta parsear todo .sql de concepts com sqlglot (dialeto bigquery) e falha o CI em erro de parse — `.github/scripts/check_sql_syntax.py` · `main`
✓ CLI de conversão de arquivos/pastas de SQL com schema_map e schema derivado — `src/mimic_utils/__main__.py` · `main`
✗ Script shell que cria dezenas de tabelas derivadas no BigQuery (bq query por concept) — `mimic-iii/concepts/make-concepts.sh` · `make-concepts.sh`

### mizorewww/laya-mlx — descartar

- Código: 355 arquivos, 262 KB; linguagens: py 88 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Runtime de inferência MLX que carrega checkpoints Laya do Hub, valida digestos e executa forward pass com hooks e calibração de temperatura — `laya_mlx/agent.py` · `Agent`
✓ Servidor MCP via stdio expondo ferramentas de decisão tipada (laya_decide, laya_predict, laya_route) com preloading controlado por ambiente — `laya_mlx/mcp/server.py` · `_ensure_router`
✓ Roteador entre três checkpoints (english, multilingual, typed-decisions) com detecção de língua e assinatura de schema de perguntas — `laya_mlx/router.py` · `RouteDecision`
✓ Verificação de orçamento de tokens janelado após hooks de início, recusando varreduras que deixariam partes do documento sem passar pelo modelo — `laya_mlx/runtime.py` · `_check_scan_budget`
✓ CLI de predição e conversão de checkpoint com subcomandos predict/convert — `laya_mlx/cli.py` · `main`
✓ Demo de terminal (jogo Snake) rodando inferência real do modelo com gravação JSONL — `laya_mlx/snake/cli.py` · `play`
✓ Executor de benchmarks sequenciais em processos isolados comparando backends torch-mps e mlx em float32/float16 — `benchmarks/run.py` · `main`

### mmiscool/brep — descartar

- Código: 1122 arquivos, 274 KB; linguagens: ts 412 arq., cpp 9 arq., h 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Kernel B-rep exportado como pacote com sólidos, história de features e solver de esboço 2D — `src/index.ts` · `PartHistory`
✓ Registro de features CAD (extrude, fillet, loft, chaparia etc.) mapeando tipo de feature para construtor — `src/FeatureRegistry.ts` · `FeatureRegistry`
✓ Operações booleanas e de malha sobre sólidos (union, subtract, intersect, remesh) — `src/BREP/SolidMethods/index.ts` · `booleanOps`
✓ Interface web CAD completa com armazenamento local/IndexDB e GitHub como workspace — `src/main.ts` · `runBusyUiTask`
✓ Sistema de 'workbenches' que filtra features, painéis e toolbar por contexto — `src/workbenches/index.ts` · `getAllowedFeatureClasses`
✓ Solver de restrições 2D standalone — `src/SketchSolver2D.ts` · `ConstraintSolver`
✓ Widget de diálogos de parâmetros de feature por tipo de campo — `src/UI/featureDialogWidgets/index.ts` · `getWidgetRenderer`
✓ História paramétrica com undo/redo e migração de entradas de feature — `src/PartHistory.ts` · `#runFeatureEntryMigrations`

### modalminds/mm-eureka — descartar

- Código: 70 arquivos, 51 KB; linguagens: py 51 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Empacota um fork do OpenRLHF como pacote PyPI 'mm-eureka', framework RLHF multimodal baseado em Ray — `setup.py` · `_fetch_package_name`
✓ Pipeline de avaliação de benchmarks de matemática multimodal via vLLM com prompts de sistema <think>/<answer> — `eval/mathverse/evaluate_mathverse.py` · `evaluate_chat_model`
✓ Extração e julgamento de respostas usando GPT-4o como juiz, com fallback de checagem por regex de <answer> e \boxed{} — `eval/mathverse/extract_calculate.py` · `build_mathverse_gpt4_extract_prompt`
✓ Comparação de respostas matemáticas com eval()/latex2sympy2 e inferência de alternativas — `eval/mathvision/extract_calculate.py` · `is_equal`
✓ Pós-checagem determinística por tipo de resposta (multi_choice, integer, float) antes de chamar o juiz — `eval/mathvista/extract_calculate.py` · `post_check`
✗ Treino PPO distribuído com Ray e vLLM (actor, critic, experience maker, KL controller) — `openrlhf/trainer/ray/ppo_actor.py` · `ppo_actor`
✗ Scripts de treino multi-nó para os modelos CPGD e MM-Eureka no Qwen 7B — `examples/scripts/train_cpgd_qwen_7b_multi_node.sh` · `train_cpgd_qwen_7b_multi_node.sh`

### mull-project/mull — descartar

- Código: 1013 arquivos, 42 KB; linguagens: h 54 arq., cpp 51 arq., rs 45 arq., sh 8 arq., py 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de mutation testing em C++ sobre LLVM, com finder de pontos de mutação e tasks paralelas de seleção/aplicação — `include/mull/MutationsFinder.h` · `MutationsFinder`
✓ Tool de reescrita de fontes C++ que transforma expressões em esquema de mutantes via switch controlado por variável de ambiente — `tools/mull-rewriter/main.cpp` · `SiteCollector`
✓ Cache de resultados de mutantes em SQLite com identidade de execução e fingerprint de conteúdo dos arquivos, compartilhando kills entre runs — `rust/mull-cache/src/lib.rs` · `RunIdentity`
✓ Chain de filtros de mutantes (git diff, cobertura, ranges, caminhos) com trait extensível — `rust/mull-filters/src/lib.rs` · `MutantFilter`
✓ Ponte CXX/FFI expondo config e diagnósticos Rust ao plugin C++ — `rust/mull-cxx-bridge/src/lib.rs` · `init_core_ffi`
✓ Reporters plugáveis (IDE, SQLite, SARIF, GitHub Annotations, patches) — `rust/mull-reporters/src/lib.rs` · `create_reporters`
✓ Config de runtime carregada de mull.yml com resolução de caminhos e diagnóstico — `rust/mull-core/src/lib.rs` · `MullCLI`
✗ Geração automática de devcontainers e workflows de CI a partir de templates mustache — `infrastructure/gh_workflow_gen.py` · `gh_workflow_gen`

### myhloli/docvortex — descartar

- Código: 1585 arquivos, 50 KB; linguagens: py 541 arq., rs 98 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI de conversão de documentos delega à API pública, com formatos markdown/html/latex/docx/epub/pdf e seleção de páginas de PDF — `src/docvortex/cli.py` · `convert_command`
✓ Recuperação de tabelas em PDF nativo por geração multi-candidato e arbitragem de alta confiança com prioridades por fonte (vector_grid, text_grid etc.) — `src/docvortex/analyzers/native/pdf/_table_recovery/engine.py` · `_select_candidate`
✓ Núcleo Rust de cálculo em lote, single-thread, sem acesso a Python ou PDFium, com função de mediana estável — `rust/docvortex-core/src/lib.rs` · `median`
✓ Ponte Rust direta ao ABI do PDFium lendo caracteres, fontes e pesos tipográficos de páginas de PDF — `rust/docvortex-pdfium/src/lib.rs` · `read_characters`
✓ Modelo de docx que apenas encaminha para DocxModel; conversores de office são wrappers finos — `src/docvortex/analyzers/native/office/docx/main.py` · `convert_binary`
✓ Conversores pptx e xlsx também são wrappers finos sobre os modelos PptxModel e XlsxModel — `src/docvortex/analyzers/native/office/pptx/main.py` · `PptxModel`
✓ Limpeza de tocos de numeração de página em sumários (números, romanos, letra única) no texto inline — `src/docvortex/render/_internal/common/index.py` · `strip_index_page_tail`

### nandhakishorm/cgm-remote-monitor — descartar

- Código: 655 arquivos, 70 KB; linguagens: js 198 arq., sh 10 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com rotas REST versionadas para dados de glicose (entries, treatments, profile), não agentes de IA — `lib/api/index.js` · `create`
✓ Autorização por API_SECRET e JWT com permissões estilo Shiro e atraso por IP após falha, domínio distinto do gateway de modelos do zylos — `lib/authorization/index.js` · `isPermitted`
✓ Sistema de plugins com registro cliente/servidor e hooks de notificação/visualização, tudo acoplado a jQuery/d3 no navegador — `lib/plugins/index.js` · `register`
✓ API v3 genérica sobre coleções MongoDB com CRUD operacionalizado (create/read/update/delete/history) e sockets de storage/alarme — `lib/api3/index.js` · `configure`
✓ Cliente web monolítico de 45 KB em JavaScript legado com jQuery e d3, sem relação com cockpit Leptos/WASM — `lib/client/index.js` · `init`
✓ RFCs de 'agent control plane' e 'actor identity' ficam só em docs/proposals, sem implementação no código — `docs/proposals/agent-control-plane-rfc.md` · `capability-snapshot.schema.json`
✓ Middleware Express trivial (bodyParser, compression, obscure-provenance) sem valor de engenharia para o zylos — `lib/middleware/index.js` · `configure`

### nandhakishorm/idurar-erp-crm — descartar

- Código: 458 arquivos, 9 KB; linguagens: jsx 172 arq., js 159 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express monta rotas de autenticação e API ERP com middleware de token, sem nada de agentes — `backend/src/app.js` · `app`
✓ Backend conecta ao MongoDB via Mongoose e apenas registra modelos com glob — `backend/src/server.js` · `mongoose.connect`
✓ Descoberta automática de controllers/modelos por varredura de arquivos (rota de fato padrão de CRUD) — `backend/src/models/utils/index.js` · `routesList`
✓ Fábrica genérica de controllers CRUD (create/read/update/remove/search) — `backend/src/controllers/middlewaresControllers/createCRUDController/index.js` · `createCRUDController`
✓ Geração de PDF de fatura/quote com pug + html-pdf — `backend/src/controllers/pdfController/index.js` · `generatePdf`
✓ Middleware de autenticação por token — `backend/src/controllers/middlewaresControllers/createAuthMiddleware/isValidAuthToken.js` · `isValidAuthToken`
✓ Frontend React/antd com módulos de CRUD e layouts de dashboard, sem cockpit de agentes — `frontend/src/modules/CrudModule/CrudModule.jsx` · `CrudModule`
✓ OPENAI_API_KEY lido de .env mas não há código de agente/LLM nos trechos; é só CRM/ERP clássico — `backend/src/server.js` · `OPENAI_API_KEY`

### nathangodey/qfilters — descartar

- Código: 22 arquivos, 183 KB; linguagens: py 10 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa dois caches KV customizados para transformers que podam tokens além de uma janela: KNorm usa a norma das chaves e Q-Filters usa filtros treinados por SVD — `src/hf_cache.py` · `QFiltersCache`
✓ A poda seleciona índices por topk da projeção e faz gather das chaves/valores, recatando a janela recente — `src/hf_cache.py` · `update`
✓ Define o módulo com os filtros treináveis por camada/cabeça como parâmetro — `src/utils.py` · `QFilters`
✓ Script que gera os filtros via SVD das queries coletadas em sequências de um dataset e os publica no HuggingFace Hub — `make_filters.py` · `svd_filters`
✓ Vendem cópias modificadas dos arquivos de modelagem do transformers (Llama, Mistral, Qwen2, Phi3, Olmo2) só para plugar os caches — `modeling/modeling_llama.py` · `LlamaAttention`
✓ Exemplo de uso é geração com DeepSeek-R1-Distill-Llama-8B passando o cache podado via past_key_values — `example.py` · `KNormCache`

### nf-core/rnaseq — descartar

- Código: 900 arquivos, 31 KB; linguagens: py 6 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook de pre-commit em bash que bloqueia commits contendo saídas de teste (diretório pipeline_info) na árvore do código — `.hooks/block_pipeline_outdir.sh` · `top_dir`
✓ Script de setup do devcontainer que só ajusta prompt do bash e roda `nextflow self-update` — `.devcontainer/setup.sh` · `PROMPT_DIRTRIM`
✓ Utilitário Python que calcula percentuais de biotipos e formata tabela para o MultiQC — `bin/mqc_features_stat.py` · `mqc_feature_stat`
✓ Filtro de GTF baseado nos nomes de sequência do FASTA, com suporte a gzip e verificação de transcript_id — `modules/nf-core/custom/gtffilter/templates/gtffilter.py` · `filter_gtf`
✓ Conversão de FASTA em GTF concatenando com FASTA/GTF existentes via shell — `modules/nf-core/custom/catadditionalfasta/templates/fasta2gtf.py` · `fasta_to_gtf`
✓ Mapeamento de transcritos para genes descobrindo o atributo do GTF por votação — `modules/nf-core/custom/tx2gene/templates/tx2gene.py` · `discover_transcript_attribute`
✓ Script de CI que cifra/decifra mensagens de licença com AES-GCM e verificação de expiração — `.github/actions/nf-test/license_message.py` · `decrypt_message`
✓ Template Python do módulo multiqccustombiotype que rejeita saída com cardinalidade alta demais para plotar — `modules/nf-core/custom/multiqccustombiotype/templates/mqc_features_stat.py` · `prepare_biotype_counts`

### nf-core/sarek — descartar

- Código: 885 arquivos, 11 KB; linguagens: sh 3 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Python que cifra mensagens com AES-GCM (12 bytes de nonce) e embute um timestamp antes do texto plano — `bin/license_message.py` · `encrypt_message`
✓ Função de decriptação que lança exceção própria quando a mensagem excede MESSAGE_TIMEOUT de 24 horas — `bin/license_message.py` · `decrypt_message`
✓ Exceção dedicada para mensagem de licença expirada — `bin/license_message.py` · `DecryptionTimeout`
✓ Geração de chave de 32 bytes com o módulo secrets — `bin/license_message.py` · `generate_key`
✓ CLI com argparse e subcomandos generate_key/encrypt/decrypt para mensagens de licença — `bin/license_message.py` · `parse_args`
✓ Workflow de benchmark que lê token de os.environ e publica resultados de variant calling via API REST do Zenodo com requests — `.github/workflows/upload.py` · `ACCESS_TOKEN`
✓ Shell script de pré-commit que bloqueia commits com saída de teste (pipeline_info) no código do pipeline — `.hooks/block_pipeline_outdir.sh` · `pipeline_info`

### nvidia/transformerengine — descartar

- Código: 1270 arquivos, 199 KB; linguagens: py 286 arq., h 84 arq., cpp 76 arq., sh 27 arq., cc 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Roteador MoE fundido para JAX com score function (softmax/sigmoid/sqrtsoftplus), top-k agrupado e perda auxiliar de balanceamento, com VJP customizado via jax.custom_vjp — `transformer_engine/jax/router.py` · `fused_topk_with_score_function`
✓ Primitive JAX FFI que descreve formas/dtypes de saída e empacota o routing_map em bitmap uint8 (ceil(num_experts/8)) LSB-first — `transformer_engine/jax/cpp_extensions/router.py` · `FusedTopkWithScoreFunctionFwdPrimitive`
✓ autograd.Function do PyTorch para top-k fundido com backward via kernels tex.fused_topk_with_score_function_bwd — `transformer_engine/pytorch/router.py` · `FusedTopkScoreFunction`
✓ Implementação C++/CUDA do FFI do XLA para o forward do roteador fundido, com buffers [num_tokens, num_experts] — `transformer_engine/jax/csrc/extensions/router.cpp` · `FusedTopkWithScoreFunctionForwardFFI`
✓ Suporte a CUDA Graphs em FP8 no PyTorch, com captura de callables, warmup e suporte a paralelismo de pipeline intercalado do Megatron — `transformer_engine/pytorch/graph.py` · `make_graphed_callables`
✓ Cache de grafos cuDNN com serialização de planos, diagnósticos opcionais por variável de ambiente NVTE_FUSED_ATTN_CACHE_DEBUG e specs de tensor para atenção THD/BSHD e escalas MXFP8 — `transformer_engine/common/cudnn/graph.py` · `GraphCache`
✓ Suíte de benchmarks de GEMM, atenção, linear agrupado e fusões (rht_cast, swiglu) para medir desempenho dos kernels — `benchmarks/attention/benchmark_attention.py` · `benchmark_attention`

### nx-nass/nasscad_4.2.7 — descartar

- Código: 126 arquivos, 5917 KB; linguagens: js 26 arq., cjs 7 arq., ps1 4 arq., cpp 2 arq., c 1 arq.; licença detectada: AGPL (modelo: AGPL-3.0)
- Serve ao zylos: nada
- Já no plano: não

✓ App Electron que sobe um motor nativo via pipe e espera /ping em até 30 s — `DESKTOP_SOURCE/electron/main.cjs` · `startMedusa`
✓ Protocolo customizado nasscad:// servindo assets com CSP restritiva — `DESKTOP_SOURCE/electron/main.cjs` · `serveAssets`
✓ Validação de origem IPC exigindo sender do webContents da janela — `DESKTOP_SOURCE/electron/main.cjs` · `trusted`
✓ Escrita em disco só para caminhos aprovados pelo diálogo Salvar — `DESKTOP_SOURCE/electron/main.cjs` · `allowedWrites`
✓ Bridge de fetch interceptando localhost:8765 para trocar mensagens binárias com o motor — `nasscad-core.js` · `nasLog`
✓ Auditoria de manifold STEP com round-trip import/export — `NASSCAD_Manifold_Audit.js` · `check`
✓ Simulação N-body do sistema solar como demo NassScript — `nass-demo-solar.js` · `solveKepler`

### ocadml/omanifold — descartar

- Código: 49 arquivos, 0 KB; linguagens: nenhuma; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ API pública principal exposta em interface OCaml (.mli) — `lib/OManifold.mli` · `OManifold`
✓ Pipeline de deploy só de documentação, sem CI de build/teste relevante — `.github/workflows/deploy-doc.yml` · `deploy-doc`
✗ Projeto OCaml com estrutura Dune (opam/dune-project), não Rust, não sendo aproveitável diretamente na base do zylos — `OManifold.opam` · `OManifold`
✗ Bindings OCaml para a biblioteca C Manifold, com descrições de funções C geradas — `c/manifold_c_function_descriptions.ml` · `manifold_c_function_descriptions`
✗ Operações de malha (mesh) e polígono, como cross-section e fill rules — `lib/crossSection.ml` · `crossSection`
✗ Modelagem por campos de distância assinados em 2D e 3D — `lib/sdf3.ml` · `sdf3`
✗ Exemplos de operações geométricas (hulling, morphs, sweep, extrusão cruzada) — `examples/hulling.ml` · `runner`
✗ Testes da biblioteca em OCaml — `test/manifold_test.ml` · `manifold_test`

### open-mmlab/amphion — descartar

- Código: 957 arquivos, 57 KB; linguagens: py 637 arq., sh 47 arq., js 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline de pré-processamento de áudio que separa fontes, faz diarização de falantes e ASR multilíngue com Whisper e pyannote — `preprocessors/Emilia/main.py` · `speaker_diarization`
✓ Normalização de volume e conversão de áudio para WAV mono 16 bits como etapa padrão do dataset Emilia — `preprocessors/Emilia/main.py` · `standardization`
✓ Corte e fusão de segmentos VAD por rótulo de falante com limites de comprimento (3s a 30s) — `preprocessors/Emilia/main.py` · `cut_by_speaker_label`
✓ Servidor Flask de visualização que seleciona passos de difusão via KMeans sobre embeddings de tempo — `visualization/SingVisio/webpage/server.py` · `select_steps_v2`
✓ Endpoint HTTP que carrega embeddings NumPy e devolve passos selecionados em JSON com CORS liberado para qualquer origem — `visualization/SingVisio/webpage/server.py` · `process`
✓ Scripts de experimento que orquestram preprocessamento, treino com accelerate e inferência por estágio para TTS — `egs/tts/VALLE/run.sh` · `running_stage`
✓ Script de métricas objetivas de áudio (F0, energia, similaridade de falante, CER/WER) chamando bins/calc_metrics.py — `egs/metrics/run.sh` · `align_method`
✓ Coleção de módulos de quantização vetorial para codecs neurais (RVQ, FVQ, LFQ) em treino de codecs de áudio — `models/codec/amphion_codec/quantize/residual_vq.py` · `ResidualVQ`

### openbmb/minicpm — descartar

- Código: 309 arquivos, 73 KB; linguagens: py 44 arq., sh 15 arq., js 2 arq., jsx 2 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada diretamente; é código de treino/demo/avaliação de modelos Python, não infraestrutura de agentes. A única ideia observável (harness de avaliação com mock HTTP determinístico e relatório canônico) já tem equivalentes no plano (evals do F22, benchmark do F30.10, noturno F13.7).
- Já no plano: F13.7 (testes noturnos), F22.6 (evals), F30.10 (benchmark); não cobre fine-tuning (fora do escopo)

✓ CLI de avaliação GVR que roda provas contra provedor HTTP ou API mock local, com validação de política de amostragem — `eval/imo-harness/src/imo_harness/cli.py` · `validate_policy`
✓ Motor de rodadas de geração/refinamento de provas com filas de verificação, concorrência e serialização de estado — `eval/imo-harness/src/imo_harness/engine.py` · `MathEngine`
✓ Dataclasses de candidato de prova com pontuação média e contagem de verificações válidas — `eval/imo-harness/src/imo_harness/_math/core.py` · `ProofCandidate`
✓ Pipeline de geração de survey com vLLM, agente em laço com ferramentas via HTTP e WebSocket para o frontend — `demo/minicpm4/SurveyGeneration/src/generation/run.py` · `rollout_with_env`
✓ Fine-tuning SFT/LoRA/QLoRA de modelo causal com dataset chat-ML — `finetune/finetune.py` · `SupervisedDataset`
✗ Skills apenas como Markdown de deploy/finetune por provedor, sem código executável genérico — `skills/minicpm5-deploy-ollama/SKILL.md` · `SKILL.md`
✗ Parser de tool call do modelo para function calling (demo pontual de modelo) — `demo/minicpm3/function_call/minicpm_tool_parser.py` · `minicpm_tool_parser`

### openhackai/openhack — descartar

- Código: 135 arquivos, 33 KB; linguagens: ts 47 arq., tsx 27 arq., sh 2 arq., js 1 arq., py 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Nada diretamente: é um scanner de vulnerabilidades em TypeScript, não uma base para os agentes Rust do zylos. No máximo inspiração pontual no zylos-cli doutor e no livro de evidências, mas o plano já cobre esses aspectos.
- Já no plano: 27.9 e 27.10 (clientes Claude Code e Codex CLI), 14.x/17.8 (evidências e diagnóstico)

✓ CLI com comandos scan/resume/scans/findings/status/note/config, com cancelamento por SIGINT/SIGTERM e código de saída por severidade — `src/cli/run.ts` · `runCli`
✓ Clientes de modelo que incluem wrappers de processos CLI externos Claude Code e Codex, com sonda de login de assinatura — `src/providers/index.ts` · `createClient`
✓ Dashboard HTTP local (Bun.serve em 127.0.0.1) com rotas REST para scans, findings, settings, credenciais e shutdown protegido por token com timingSafeEqual — `src/server/index.ts` · `startDashboard`
✓ Workspace local persistente com configuração, scans canceláveis/resumíveis e findings por projeto — `src/core/workspace.ts` · `LocalWorkspace`
✓ Dashboard web React com páginas de scans/findings/settings e polling de 3s — `web/src/App.tsx` · `App`
✓ Cabeçalhos de segurança e bloqueio de requisições não locais no servidor embutido — `src/server/security.ts` · `securityHeaders`
✗ Scanner/ferramenta de cobertura com grafo de código-fonte e leitura de fontes para encontrar vulnerabilidades — `src/harness/source-graph.ts` · `source-graph`

### overmind-core/overmind — descartar

- Código: 2396 arquivos, 36 KB; linguagens: py 701 arq., ts 601 arq., tsx 300 arq., sh 5 arq., mjs 3 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada de relevante como código: o sandbox usa Landlock/isolamento por uid em Python, coisa que o F17 (17.11) já cobre nativamente em Rust; o resto é SaaS de avaliação/finetuning com dependências de nuvem (Modal, Clerk) incompatíveis com o zylos local-first.
- Já no plano: F17 (17.1–17.12) já cobre executores e sandbox nativo (Landlock); avaliações/RAG já em F22 e 26.7; não há item pendente coberto por este repo

✓ Serviço HTTP de sandbox que autentica por token Bearer com HMAC, valida cabeçalho de modo (extract/package) com limites de bytes e reserva memória antes do upload — `sandbox/server.py` · `_authorized`
✓ Execução em sandbox Linux que exige rodar como root para isolar cada run por usuário e relata a ABI do Landlock disponível no host — `sandbox/__main__.py` · `can_trace`
✓ CLI Typer do overmind para sincronizar skills, datasets, experimentos e finetuning com o servidor — `overmind/overmind/__main__.py` · `finetune`
✓ Ponderação de arestas do grafo de agentes a partir de transições observadas entre capabilities em spans de traces — `overbae/services/capabilities/graph.py` · `observed_transitions`
✓ Seleção de engine de inferência (dedicada/serverless, vLLM por família) a partir de catálogo de modelos montado em imagem Modal — `modal_shared/serving/engine.py` · `serverless_engine`
✓ Front-end React/Clerk com módulos de billing, datasets, evaluations e finetuning — produto SaaS, não biblioteca — `frontend/src/main.tsx` · `getRouter`

### owebeeone/anchorscad-core — descartar

- Código: 251 arquivos, 304 KB; linguagens: py 151 arq., js 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (apenas src/anchorscad/LICENSE, de conteúdo não mostrado))
- Serve ao zylos: nada
- Já no plano: não

✓ Framework de formas CAD com âncoras nomeadas, partes e materiais renderizados para OpenSCAD, construído sobre datatrees e pythonopenscad — `src/anchorscad/core.py` · `ShapeNode`
✓ Extrusão linear/por camadas com splines cúbicas e quadráticas avaliadas sobre numpy e manifold3d — `src/anchorscad/extrude.py` · `CubicSpline`
✓ Extrusão flexível por camada com offset de polígono via manifold3d (join round/miter/square) — `src/anchorscad/extrude_flex.py` · `PathOffsetMaker`
✓ Conversão de shapes AnchorSCAD em objetos pythonopenscad com seleção de parte e material para renderização — `src/anchorscad/ad_viewer.py` · `make_poscbase`
✓ Definição de receitas de fabricação (STL, imagem, grafo) por classes Fabricator decoradas — `src/anchorscad/fabricate_lib.py` · `Fabricator`
✓ Servidor HTTP local com polling If-Modified-Since para monitorar saídas de exemplos gerados — `src/anchorscad/examples_monitor.py` · `Handler`
✓ Runner de fabricadores em subprocessos com gerenciamento de processos — `src/anchorscad/fabricate_runner.py` · `FabricatorSubprocessEntry`

### pocketbase/pocketbase — descartar

- Código: 928 arquivos, 100 KB; linguagens: go 263 arq., js 186 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de código reaproveitável: é Go, é BaaS genérico e os mecanismos equivalentes (migrações versionadas com user_version, backup/restauração, servidor embutido do cockpit) já estão no plano. No máximo referência de organização de rotas com testes por arquivo, o que não justifica garimpo.
- Já no plano: 18.3 (migrações versionadas user_version), 18.4 (backup/restauração), 18.5 (gateway serve o cockpit)

✓ Interface App central expõe bootstrap, dois bancos SQLite (concorrente/não-concorrente), cron, broker de subscriptions em tempo real e migrações de sistema/app — `core/app.go` · `App`
✓ Backup e restauração do diretório de dados com reinício do processo (marcado como experimental e só UNIX) — `core/app.go` · `RestoreBackup`
✓ Roteador genérico sobre http.ServeMux com grupos, middlewares encadeados por hook e ResponseWriter que rastreia status/escrita — `tools/router/router.go` · `BuildMux`
✓ Parser e builder de expressões SQL CREATE INDEX (colunas, collate, where, unique) — `tools/dbutils/index.go` · `ParseIndex`
✓ Abertura de URL no navegador padrão por plataforma (open/rundll32/xdg-open) — `tools/osutils/cmd.go` · `LaunchURL`
✓ Comando cobra de servidor web com flags de origens CORS, endereço HTTP e HTTPS automático — `cmd/serve.go` · `NewServeCommand`
✗ Camada de API extensa de CRUD, autenticação (senha, OAuth2, OTP, MFA, impersonate), rate limit e batch, cada rota com testes dedicados — `apis/middlewares_rate_limit.go` · `middlewares_rate_limit_test.go`

### primeintellect-ai/prime-rl — descartar

- Código: 799 arquivos, 202 KB; linguagens: py 411 arq., sh 5 arq., cpp 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Orquestrador RL async que gerencia política, checkpoints e pipeline de rollouts com componentes Dispatcher, TrainSink e EvalSink — `src/prime_rl/orchestrator/orchestrator.py` · `Orchestrator`
✓ Motor de inferência que prepara processo vLLM, ajusta limites de fd e supervisiona pd-sidecar do llm-d — `src/prime_rl/components/engine.py` · `setup_engine_process`
✓ Geração de configuração Envoy + Endpoint Picker do llm-d para roteamento prefill/decode de engines — `src/prime_rl/components/router.py` · `epp_config`
✓ API de controle FastAPI com ações, snapshot de config e listagem de checkpoints — `src/prime_rl/control/app.py` · `create_app`
✓ Servidor de controle em thread em segundo plano com exigência de admin token — `src/prime_rl/control/server.py` · `require_admin_token`
✓ Dashboard local FastAPI que lê métricas e traces de diretórios de run sem rede, com caches LRU — `src/prime_rl/dashboard/server.py` · `scan_runs`
✓ Configuração de ambiente do vLLM (spawn, JSON logging, deep gemm) antes do import do motor — `src/prime_rl/inference/server.py` · `setup_vllm_env`

### prismhq/jev-router — descartar

- Código: 14 arquivos, 11 KB; linguagens: py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook pre-call do proxy LiteLLM que troca o campo model do payload pelo modelo escolhido — `jev_router/hook.py` · `JevRouterLogger`
✓ Camada de decisão sem dependências que resume mensagens e filtra candidatos por visão, ferramentas e limite de saída — `jev_router/deciders.py` · `eligible`
✓ Baseline que escolhe o modelo elegível mais barato pela soma dos preços — `jev_router/deciders.py` · `RulesDecider`
✓ Decisor que chama a API externa da TypeSafe (Jev/System One) para escolher o modelo, com fallback em erro — `jev_router/deciders.py` · `JevDecider`
✓ Configuração lida de router.yaml com fallback, candidates, aliases e timeout do modelo jev — `jev_router/config.py` · `load_config`
✓ Resumo das mensagens recentes (últimas 8, 2000 caracteres) enviado ao decisor — `jev_router/deciders.py` · `summarize`
✗ Testes unitários do módulo de decisão — `tests/test_deciders.py` · `tests/test_deciders.py`

### razorback16/openjev — descartar

- Código: 35 arquivos, 85 KB; linguagens: py 14 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Como código, nada diretamente: é Python acoplado a vLLM/MLX e a checkpoints específicos (DiffusionGemma, Clef, JevK5). No máximo serve como provedor externo OpenAI-compatível para o gateway, caso que o item 28.5 (descoberta de provedores) já cobre, e a ideia de 'leitura estruturada em uma passada' seria só referência conceitual para eficiência de tokens (25.2).
- Já no plano: 28.1, 28.5 e 28.6 (provedores locais/OpenAI-compatíveis); 25.2 cobre eficiência de tokens

✓ Motor que semeia o template da resposta no canvas e faz uma passada de denoise para ler logprobs por slot de rótulo, com grupos de perguntas que cabem no canvas — `openjev/engine.py` · `Engine`
✓ API HTTP compatível com o contrato Jev/TypeSafe em POST /v1/systemone e GET /v1/models, com validação de imagens base64 e limites por corpo — `openjev/api.py` · `SystemOneRequest`
✓ Geração de texto OpenAI-compatível sobre o mesmo modelo de difusão, com normalização de campos que o vLLM recusa e extração de JSON — `openjev/chat.py` · `Generator`
✓ Configuração só por variáveis de ambiente com validação que recusa valores que virariam 500 ou travamento (canvas_step=0, semáforo 0) — `openjev/config.py` · `Settings`
✓ Backend alternativo rodando inferência de difusão em processo no MLX, com stream e cancelamento cuidadosos — `openjev/chat.py` · `MlxGenerator`
✓ Modelo Clef/Clef-flash registrado como modelo de pooling no vLLM, com cabeça JointSchemaHead carregada do checkpoint — `openjev/clef_vllm.py` · `ClefForDecision`
✓ Entry point que sobe o uvicorn local na porta 8080 — `openjev/__main__.py` · `create_app`
✓ Container que sobe o vLLM, espera o /health e depois o servidor OpenJev, com vários backends (clm, jevk5, clef) — `docker/entrypoint.sh` · `OPENJEV_BACKEND`

### receptron/laya — descartar

- Código: 27 arquivos, 30 KB; linguagens: ts 5 arq., js 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada direto: é uma biblioteca TS específica do checkpoint laya, não Rust, e os mecanismos equivalentes (inferência local ONNX, embeddings, calibração) já estão no plano F22/F28A.
- Já no plano: 22.1, 28.5 (provedores locais ONNX e descoberta); nada além disso

✓ Baixa o bundle ONNX do Hugging Face para cache local com verificação de tamanho e gravação atômica via arquivo temporário — `src/download.ts` · `ensureBundle`
✓ Constrói a sequência de entrada do modelo ([CLS] pergunta opções [MASK] estado) com scrub do token [MASK] contra injeção — `src/sequence.ts` · `buildSequence`
✓ Valida rótulos de opções repetidos/nulos antes de virar chave de resposta — `src/sequence.ts` · `checkChoiceLabels`
✓ Calibra confiança com temperaturas por cardinalidade de opções, com clamp contra NaN e aviso de dados inválidos — `src/sequence.ts` · `clampTemperatures`
✓ Calcula confiança como 1 - entropia normalizada da distribuição de respostas — `src/sequence.ts` · `confidenceFromProbs`
✓ Exporta o modelo decisional (ModernBERT + cabeça de decisão) para ONNX com verificação de paridade contra onnxruntime — `export/export_onnx.py` · `Wrapper`
✗ Roda inferência ONNX local via onnxruntime-node com tokenizer HF, respondendo várias perguntas tipadas sobre um estado em uma única passada — `src/laya.ts` · `Laya.systemOne`

### rianadon/dactyl-configurator — descartar

- Código: 90 arquivos, 29 KB; linguagens: svelte 15 arq., ts 14 arq., cjs 3 arq., js 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Web app Svelte que renderiza casos de teclado 3D: gera CSG/STL/SVG/SCAD via Web Worker e baixa os arquivos no navegador — `src/App.svelte` · `downloadSTL`
✓ Worker centraliza a geração geométrica usando manifold-3d (WASM) e despacha por tipo de mensagem (csg, stl, svg, scad) — `src/worker/index.ts` · `generateCSG`
✓ Renderiza STL no navegador com OpenSCAD compilado para WASM como alternativa de geração — `src/worker/index.ts` · `onSCADInit`
✓ Geradores de formas do teclado em ClojureScript (Dactyl Manuform, Lightcycle etc.) — `src/cljs/dactyl_generator/manuform.cljs` · `manuform`
✓ Schemas de configuração tipados para as duas famílias de teclado (Manuform/Original) — `src/lib/schema.ts` · `ManuformSchema`
✓ Telemetria de página e eventos de render integrada ao app — `src/lib/telemetry.ts` · `trackEvent`
✓ Serialização do estado do teclado na URL (hash) para compartilhar designs — `src/lib/serialize.ts` · `serialize`
✓ Exportação SVG da placa para corte a laser — `src/worker/SVGExporter.ts` · `svgExport`

### rome-os/rome — descartar

- Código: 5627 arquivos, 307 KB; linguagens: ts 1625 arq., tsx 490 arq., swift 289 arq., mjs 93 arq., js 53 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de ideias: os cartões de aprovação com pré-visualização estruturada (incluindo acesso a segredo com TTL) dialogam com F15/35.3, e a prévia de ação (preview) antes da aprovação é um refinamento possível; mas tudo em TypeScript, sem nada reaproveitável diretamente em Rust.
- Já no plano: F15 (15.1-15.9), F14 (14.8), 35.3, F28B (28.9), 32.14, F37 37.19

✓ SDK de runtime de apps define ActionConfig com sideEffects read-only/write e requiresApproval para cartões de aprovação — `packages/app-runtime-sdk/src/index.ts` · `ActionConfig`
✓ Tipos de pré-visualização de aprovação incluem cartões para mensagem sensível, acesso a segredo com TTL e concessão de acesso a conexão — `packages/app-runtime-sdk/src/index.ts` · `PreviewPayload`
✓ Core importa repositório de aprovações e cartão de aprovação enviado por canais — `packages/core/src/index.ts` · `ApprovalsRepository`
✓ Telemetria do SDK expõe spans nomeados com sessão corrente via bridge global — `packages/app-runtime-sdk/src/index.ts` · `withRomeSpan`
✓ Servidor CDP faz screencast por aba e navegação via chrome-remote-interface para visualização remota do navegador — `packages/cdp-client/src/server.ts` · `getOrCreateTabConnection`
✓ UI de teste de canais roda cenários como subprocesso, publica rastros por SSE e impede execução concorrente — `packages/channel-test-ui/src/server.ts` · `serve`
✓ Catálogo fixo de conectores de terceiros (Gmail, GitHub, Slack etc.) com apiHost por toolkit — `packages/app-runtime-sdk/src/index.ts` · `SUPPORTED_CONNECTORS`
✗ App de exemplo com migrações Drizzle, actions em YAML e web React — `example_apps/morning-brief/src/db/schema.ts` · `schema`

### sandbox-quantum/switch — descartar

- Código: 7137 arquivos, 315 KB; linguagens: ts 1539 arq., py 1045 arq., tsx 743 arq., sh 15 arq., mjs 14 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: F16 (identidade/isolamento por tenant), 15.8 (canais Telegram e outros), F20 (daemon/serviço), F27 (MCP) já cobrem o que seria aproveitável; o código é Python/TS e não reutilizável

✓ Core em Python (FastAPI + SQLAlchemy async + Postgres) monta o gateway com dezenas de routers REST, não é Rust nem se integra a um cockpit Leptos — `core/switch_core/gateway/app.py` · `create_gateway_app`
✓ Roteador decide, na transação que grava a mensagem da sala, para quais agentes ela se destina, inserindo eventos por agente com numeração em ordem de commit — `core/switch_core/delivery/router.py` · `MessageRouter`
✓ Isolamento por tenant aplicado na camada de sessão do banco, com classe de sessão que confere o tenant em cada leitura — `core/switch_core/db/engine.py` · `create_session_factory`
✓ Métricas de processo feitas à mão (lag do event loop, pausas de GC, RSS, descritores abertos) lidas de /proc/self — `core/switch_core/observability/runtime.py` · `RuntimeMetrics`
✓ Pontes de colaboração instaláveis para Discord, Slack, Teams e Telegram com serviços de instalação e webhooks — `core/switch_core/bridges/agent/app.py` · `create_agent_bridge_app`
✓ Console desktop em Electron/TypeScript com 54 migrações Drizzle e sidecar para servidor local — `console/apps/switch-console-desktop/electron-builder.config.ts` · `electron-builder`
✓ Leases de processo e engines dedicadas para renovação de lease com detecção de peer morto via opções de socket TCP — `core/switch_core/db/engine.py` · `create_lease_engine`

### scienthoon/luce — descartar

- Código: 69 arquivos, 112 KB; linguagens: py 34 arq., sh 1 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é um pipeline Python de treino/serviço de classificador calibrado, fora da stack Rust do zylos. A ideia marginal de 'confiança calibrada com fila de revisão para rotulagem' já é coberta de forma mais ampla pelo F14 (juiz por evidência, 32.3) e pelo roteador/classificador do F32.16/25.1k.
- Já no plano: não

✓ Motor de decisão que não gera texto: lê logits do próximo token nos rótulos A..Z e aplica softmax com temperature, via forward único por permutação de opções — `luce/core.py` · `JevLocal`
✓ Servidor HTTP local com endpoint POST /v1/ask que aceita perguntas tipadas choice/score/noul e devolve probabilidades calibradas — `luce/server.py` · `AskRequest`
✓ Fila de revisão: respostas com max-prob abaixo do limiar (padrão 0.9) são gravadas em JSONL para rotular e re-treinar — `luce/server.py` · `_maybe_review`
✓ CLI completa init/synth/baseline/train/eval/convert/serve que orquestra geração de dados sintéticos por professor LLM e treino LoRA — `luce/cli.py` · `cmd_train`
✓ Esquema de configuração luce.yaml com seções synth/model/eval/serve e resolução de endpoints compatíveis com OpenAI (URL\|modelo) para teacher e writer — `luce/config.py` · `Endpoint`
✓ Conversão de dados de treino: presets de datasets do HuggingFace (klue_ynat, nsmc, boolq, arc_easy) e CSV de logs de decisões para JSONL — `luce/convert.py` · `build_synthetic`
✓ Formato de dados JSONL com rótulos suaves (label_probs) e construtores de prompt bi/cross-encoder para treino e inferência consistentes — `luce/data.py` · `build_cross_prefix_with_options`

### scitator/animus — descartar

- Código: 52 arquivos, 20 KB; linguagens: py 9 arq., sh 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Loop de experimento com eventos de ciclo de vida (experimento/época/dataset/batch) e callbacks plugáveis — `animus/core.py` · `IExperiment`
✓ Early stopping por paciência e métrica com comparação min/max — `animus/callbacks.py` · `EarlyStoppingCallback`
✓ Checkpointer com top-K de checkpoints e índice em JSON no logdir — `animus/callbacks.py` · `ICheckpointerCallback`
✓ Persistência de checkpoints via pickle — `animus/callbacks.py` · `PickleCheckpointerCallback`
✓ Engines de treino CPU/GPU/DP/DDP/XLA sobre accelerate com redução de métricas DDP — `animus/torch/engine.py` · `DDPEngine`
✓ Semente global para numpy/torch/CUDA por época — `animus/core.py` · `set_global_seed`
✗ Scripts de verificação por backend (jax, keras, sklearn, torch) rodando os exemplos — `bin/check_torch_dl.sh` · `CUDA_VISIBLE_DEVICES`

### snellingio/system-one — descartar

- Código: 79 arquivos, 36 KB; linguagens: py 25 arq., ts 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor que roda um forward pass por pergunta e extrai probabilidades dos logits na posição mascarada das opções — `server/src/system_one_lite/engine.py` · `Engine`
✓ Validação de registro de códigos de resposta por token único com hash SHA-256 dos arquivos do tokenizer e revisão fixada no Hugging Face — `server/src/system_one_lite/engine.py` · `load_code_registry`
✓ Exige que todos os códigos de resposta caiam na mesma posição de corte de tokenização, ou falha — `server/src/system_one_lite/engine.py` · `letter_ids_after`
✓ SDK Python tipado com primitivas Choice/Score/Noul e respostas com probabilidades e confiança — `sdks/python/test_sdk.py` · `SystemOneResponse`
✓ Experimento de reuso de KV cache com prefill de prefixo compartilhado e batch de sufixos, verificando paridade de probabilidades — `server/tools/cache_experiment.py` · `cached_batch`
✓ Avaliação contra golds em JSONL com teste de permutação de opções e viés de ordem em 30 opções — `server/tools/evals.py` · `permute_choice`
✓ Benchmark aquecido com estatísticas medianas de prompt e inferência — `server/tools/benchmark.py` · `run_cases`

### superiorlu/aitreasurebox — descartar

- Código: 14 arquivos, 14 KB; linguagens: rb 3 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Faz scraping da página github.com/trending com Nokogiri e publica o JSON num endpoint externo — `lib/trending.rb` · `grab_github_trending`
✓ Busca JSON de um serviço externo (env REPOS_URL) e devolve hashes de repos com stars e descrição — `lib/add_repos.rb` · `fetch_repos`
✓ Reescreve a tabela de repos dentro do README entre marcadores de seção, ordenando por estrelas — `lib/add_repos.rb` · `update_repos`
✓ Consulta a API do GitHub com GITHUB_TOKEN e segue redirecionamentos 301 para obter contagem de estrelas — `lib/update_readme.rb` · `get_repo_info`
✓ Acumula mudança diária de estrelas comparando data e total anteriores gravados no próprio README — `lib/update_readme.rb` · `sync_today_stars`
✓ Gera decoração da tabela (setas de subida/queda e 🔥 por Popularidade) para o README — `lib/update_readme.rb` · `popularity_style`
✓ Atualiza badge de horário da última atualização dentro do README — `lib/update_readme.rb` · `last_update_time`

### taiki-e/pin-project — descartar

- Código: 250 arquivos, 66 KB; linguagens: rs 9 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 OU MIT (SPDX nos arquivos; LICENSE-APACHE e LICENSE-MIT na raiz))
- Serve ao zylos: nada
- Já no plano: não

✓ Macro atributo que gera tipos de projeção para structs e enums com campos estruturalmente pinados — `pin-project-internal/src/lib.rs` · `pin_project`
✓ Gera impl de Drop seguro para tipos pinados via atributo próprio, validando a assinatura do método drop — `pin-project-internal/src/pinned_drop.rs` · `validate_sig`
✓ Faz parsing dos argumentos do atributo (PinnedDrop, UnsafeUnpin, !Unpin, project, project_replace) — `pin-project-internal/src/pin_project/args.rs` · `parse_args`
✓ Define trait unsafe para implementação customizada de Unpin e helpers internos como Wrapper e UnsafeDropInPlaceGuard — `src/lib.rs` · `UnsafeUnpin`
✓ Utilitários de manipulação de tokens do proc-macro, incluindo substituição de self/Self no código gerado — `pin-project-internal/src/utils.rs` · `ReplaceReceiver`
✓ Script de manutenção que roda verificações (cspell, zizmor, tidy) dentro de container Docker ou Podman com rede desabilitada para a parte offline — `tools/tidy.sh` · `docker_run`

### taiki-e/pin-project-lite — descartar

- Código: 118 arquivos, 64 KB; linguagens: rs 1 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 OR MIT (arquivos LICENSE-APACHE e LICENSE-MIT presentes; o resumo marcou 'sem arquivo de licença', mas a árvore contradiz))
- Serve ao zylos: nada além de eventual dependência direta no Cargo.toml para tipos assíncronos com Pin no gateway/agente; não há mecanismo a assimilar. Como o zylos já tem proc-macro na árvore, o próprio README do crate diz que não há benefício em usá-lo.
- Já no plano: não

✓ Implementa a macro declarativa pin_project! que gera tipos de projeção com referências pinadas por campo marcado com #[pin] — `src/lib.rs` · `pin_project`
✓ Gera os métodos project e project_ref sobre Pin<&mut Self> para structs e enums — `src/lib.rs` · `project`
✓ Suporta projeção nomeada em enums via atributo #[project = EnumProj] para permitir pattern matching — `src/lib.rs` · `EnumProj`
✓ Suporta PinnedDrop, permitindo implementar Drop para tipos com campos estruturalmente pinados — `src/lib.rs` · `PinnedDrop`
✓ Suporta project_replace para substituir campos pinados e mover os não pinados — `src/lib.rs` · `project_replace`
✓ Crate no_std, sem dependências de proc-macro, com suporte a #[project(!Unpin)] via PhantomPinned — `src/lib.rs` · `PhantomPinned`
✓ Script de qualidade do repositório roda verificações em contêiner docker/podman com rede desativada — `tools/tidy.sh` · `docker_run`
✗ Possui cobertura extensa de testes de expansão e UI (testes de compile-fail e snapshots expandidos) — `tests/expand/default/struct.expanded.rs` · `__pin_project_internal`

### thudm/glm-130b — descartar

- Código: 100 arquivos, 17 KB; linguagens: py 26 arq., sh 8 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (com MODEL_LICENSE separada para os pesos))
- Serve ao zylos: Nada diretamente: é código de servir/avaliar um modelo de 130B em Python/CUDA, não componentes de agente, gateway, RAG ou protocolos que o zylos usa. No máximo serve de referência histórica de quantização INT4/INT8, tema já coberto pela F28A de provedores locais.
- Já no plano: F28 (28A provedores locais, 28.3/28.6) cobre integração com motores de inferência locais; nada deste repo agrega

✓ Gera texto preenchendo máscaras [gMASK]/[sMASK]/[MASK] com beam search e salvando saídas em arquivo — `generate.py` · `fill_blanks`
✓ Inicializa o modelo GLM130B via SwissArmyTransformer com quantização opcional (4/8 bits) e BMInf para pouca memória — `initialize.py` · `initialize_model_and_tokenizer`
✓ Descobre tarefas de avaliação por arquivos YAML e instancia classes de tarefa por módulo dinâmico — `evaluate.py` · `find_all_tasks`
✓ Mede latência de encode para sequências de 512/1024/2048 tokens com barreiras de torch.distributed — `benchmark.py` · `initialize_model_and_tokenizer`
✓ Configurações do modelo (70 camadas, hidden 12288, paralelismo de tensor MP_SIZE=8) em scripts shell — `configs/model_glm_130b.sh` · `MODEL_ARGS`
✗ Kernels CUDA de quantização do repositório (arquivo presente na árvore, sem trecho exibido) — `cuda/quantization.cu` · `quantization`
✗ Utilitário para converter checkpoints entre formatos de paralelismo de tensor — `tools/convert_tp.py` · `convert_tp`

### thudm/slime — descartar

- Código: 758 arquivos, 37 KB; linguagens: py 234 arq., sh 63 arq., h 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Loop de treino RL com Ray que alterna geração de rollout, treino do ator/crítico e sincronização de pesos com o motor de inferência — `train.py` · `train`
✓ Gerência de memória de buffers de parâmetro/gradiente via torch_memory_saver com backup de CPU opcional — `slime/backends/megatron_utils/memory.py` · `configure_buffer_allocation`
✓ Lança o servidor SGLang como subprocess e mata a árvore de processos com psutil esperando exit de zumbis antes de reutilizar GPUs — `slime/backends/sglang_utils/runtime.py` · `terminate_server_process`
✓ Script de compatibilidade de driver CUDA que injeta libcuda.so.1 do compat dir no LD_LIBRARY_PATH conforme a versão do driver — `docker/cuda-compat.sh` · `_slime_enable_cuda_compat`
✓ Configuração de paralelismo tensorial/pipeline/contexto/expert e argumentos GRPO para modelos GLM — `scripts/run-glm4.7-355B-A32B.sh` · `GRPO_ARGS`
✓ Empacotamento wheel com tag de plataforma manylinux via classe bdist_wheel customizada — `setup.py` · `bdist_wheel`
✗ Script de build conda que compila a pilha CUDA 13 completa (SGLang, Megatron, DeepGEMM, NCCL) com patches versionados — `build_conda.sh` · `_slime_enable_cuda_compat`

### tianyucodings/nanojev — descartar

- Código: 520 arquivos, 117 KB; linguagens: py 142 arq., mjs 20 arq., js 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Coleção de scripts Python que montam e congelam datasets de treinamento com auditoria de hash SHA256 e manifestos, sem chamadas de rede ou GPU — `scripts/assemble_pipeline_dataset.py` · `assemble`
✓ Ambiente espelhado do ViZDoom que compara física tick a tick entre dois jogos para gerar episódios de especialista — `scripts/appo_basic_data.py` · `MirroredEnvironment`
✓ Análise de novidade de observação que congela grupos de sobreposição de entradas iniciais de treino/teste por hash — `scripts/appo_observation_novelty.py` · `freeze`
✓ Construção de visualizações (ASCII vs coordenadas) de grades de navegação 2x2 com exposições D4 e slots de cobertura — `scripts/assemble_navigation_v3_views.py` · `build_views`
✓ Auditoria de referência externa via hash JSON reproduzido em Node.js, sem inferência — `scripts/audit_appo_jev_reference.py` · `js_hashes`
✓ Visualizador web de replays de episódios gravados (navegação, jogo da velha, Doom) com métricas pré-registradas — `web/app.js` · `renderBoard`
✗ Painel de resultados e protocolos em Markdown/JSON sob docs/ e research/, não código de serviço — `docs/UNIFIED_RESULTS.md` · `UNIFIED_RESULTS`

### tkem/cachetools — descartar

- Código: 46 arquivos, 61 KB; linguagens: py 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa coleções de cache com evicção por políticas FIFO, LFU, LRU, RR, TTL e TLRU sobre um MutableMapping base com maxsize e getsizeof — `src/cachetools/__init__.py` · `LRUCache`
✓ Decorator de memoização com variantes para lock, condition (anti-stampede) e contagem de hits/misses — `src/cachetools/_decorator.py` · `_ConditionMixin`
✓ Decorators compatíveis com functools.lru_cache para cada política de evicção, incluindo TTL com timer configurável — `src/cachetools/func.py` · `ttl_cache`
✓ Funções de chave de cache para argumentos simples, tipados e de métodos — `src/cachetools/keys.py` · `hashkey`
✓ Suporte a cache por método de instância via protocolo de descriptor, com substituição no __dict__ da instância e cuidado com super() — `src/cachetools/_descriptor.py` · `_MethodDescriptor`
✓ Wrappers dedicados para todas as combinações de lock/condition/info em decorators de função — `src/cachetools/_cached.py` · `_wrapper`
✓ Suite de testes ampla cobrindo threading e cada política de evicção — `tests/test_threading.py` · `__init__`

### samples/aws-saas-factory-postgresql-rls — indisponível

repositório inexistente ou privado

### sitter/tree-sitter — indisponível

repositório inexistente ou privado

### sitter/tree-sitter-html — indisponível

repositório inexistente ou privado
