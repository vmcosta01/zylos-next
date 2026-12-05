# Catálogo — lote 055

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 4 · descartar 41 · indisponível 5 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [coreyhaines31/marketingskills](https://github.com/coreyhaines31/marketingskills) | garimpar | Pacote de skills de marketing em Markdown, mas com código real de validação, empacotamento e avaliação de skills; o único mecanismo aproveitável é o detector de conteúdo oculto/injeção em arquivos de skill. |
| 2 | [evermind-ai/skillcorpus](https://github.com/evermind-ai/skillcorpus) | garimpar | Código real (Python/TS, não Rust) de curadoria e recuperação de skills com fusão RRF, gate por LLM e fontes múltiplas; conceitos úteis para F22/37.12, mas a base já está no plano e a linguagem não é Rust. |
| 3 | [firecrawl/firecrawl-mcp-server](https://github.com/firecrawl/firecrawl-mcp-server) | garimpar | Servidor MCP TypeScript maduro (145 arquivos, testes de contrato) com mecanismos concretos reaproveitáveis de orçamento de tokens, ferramentas sob demanda e transporte múltiplo que o plano cobre só parcialmente |
| 4 | [fomyio/claude-context-monitor](https://github.com/fomyio/claude-context-monitor) | garimpar | Plugin shell/JS para monitorar contexto e custo de sessões do Claude Code via hooks e statusline; código real e sólido, mas focado no ecossistema Claude Code e não no plano do zylos. |
| 5 | [coatisoftware/sourcetrail](https://github.com/coatisoftware/sourcetrail) | descartar | Visualizador de código em C++/Qt (não Rust) sob GPL, sem mecanismo reaproveitável que o plano do zylos não cubra. |
| 6 | [codemirror/codemirror](https://github.com/codemirror/codemirror) | descartar | Editor de texto em JavaScript puro (CodeMirror 5), sem relação com agentes de IA, gateway, MCP, RAG ou qualquer subsistema do zylos. |
| 7 | [coffeefuelbump/csv-data-summarizer-claude-skill](https://github.com/coffeefuelbump/csv-data-summarizer-claude-skill) | descartar | Skill Python de nicho (pandas/matplotlib) sem licença, sem relação com Rust/agentes; mecanismo trivial e já coberto pelo plano de skills do zylos. |
| 8 | [coinpaprika/claude-marketplace](https://github.com/coinpaprika/claude-marketplace) | descartar | Não há código real: só JSONs de manifesto, Markdown de skills/agents e um teste Node, sem nenhuma linguagem de programação (0 bytes de código); é um marketplace de plugins Claude, não um mecanismo reaproveitável. |
| 9 | [colineberhardt/claude-running-coach](https://github.com/colineberhardt/claude-running-coach) | descartar | Skills de treinamento de corrida em Markdown com dois scripts Python de cálculo de ritmo/intervalos; nada reaproveitável para gateway, agentes, sandbox ou cockpit do zylos. |
| 10 | [currenjin/tidy-skills](https://github.com/currenjin/tidy-skills) | descartar | Não há código algum: apenas um plugin.json, um README e um SKILL.md de markdown, sem licença e sem mecanismo executável. |
| 11 | [cutthechexx/open-rx](https://github.com/cutthechexx/open-rx) | descartar | Repositório só de Markdown (skills/prompts em SKILL.md), sem nenhum código executável, com licença proprietária — nada reaproveitável para o zylos. |
| 12 | [cymcymcymcym/notes-to-video](https://github.com/cymcymcymcym/notes-to-video) | descartar | Gerador de vídeos educativos com Manim+TTS em Python/JS, domínio e tecnologia sem relação com o código Rust de agentes do zylos. |
| 13 | [darkknight4563/gatekeeper-ai-procurement](https://github.com/darkknight4563/gatekeeper-ai-procurement) | descartar | Sem nenhum código real: só Markdown, JSON de configuração e um OpenAPI/HTML; nada executável ou reaproveitável ao projeto Rust do zylos. |
| 14 | [darthjaja6/skillbase-plugin](https://github.com/darthjaja6/skillbase-plugin) | descartar | Não há código real além de um script shell de ~1 KB que só consulta uma API externa de skills; o resto são SKILL.md (markdown) e JSON de configuração sem trechos exibidos. |
| 15 | [daviscook477/basemod](https://github.com/daviscook477/basemod) | descartar | Mod Java para o jogo Slay the Spire (API de modding, console de dev e UI ImGui), sem qualquer relação com agentes de IA, gateways de modelo ou infraestrutura Rust do zylos. |
| 16 | [decibelsystems/homebase](https://github.com/decibelsystems/homebase) | descartar | Repositório sem nenhum código: apenas markdown de skills (SKILL.md), manifests de plugin e README, 0 bytes de código real. |
| 17 | [deepan-g2/claude-statusline-plugin](https://github.com/deepan-g2/claude-statusline-plugin) | descartar | Plugin de statusline para Claude Code em bash/jq, sem Rust nem mecanismo reaproveitável ao zylos; é utilitário de interface, não de agentes. |
| 18 | [derickr/vld](https://github.com/derickr/vld) | descartar | Extensão PHP em C para despejar opcodes/branches do Zend Engine, sem relação com Rust, agentes de IA ou qualquer subsistema do zylos. |
| 19 | [dhruvtilva/dev-env-doctor](https://github.com/dhruvtilva/dev-env-doctor) | descartar | Pequeno conjunto de scripts Node para diagnosticar ambiente dev (env vars, portas, versões); não cobre nada que o plano já trate melhor e não é Rust. |
| 20 | [dpivot/attive-mcp-plugin](https://github.com/dpivot/attive-mcp-plugin) | descartar | Não há código real: só 3 arquivos de configuração/documentação, bytes de código zero e nenhum trecho com símbolos. |
| 21 | [drakecaraker/alfred](https://github.com/drakecaraker/alfred) | descartar | Coleção de comandos Markdown, hooks shell e dois scripts Python de telemetria/anonimização para plugins do Claude Code — sem relação com gateway de modelos, execução de agentes em Rust ou qualquer mecanismo do zylos. |
| 22 | [dropbox/dropbox-ai-plugins](https://github.com/dropbox/dropbox-ai-plugins) | descartar | Repositório de empacotamento de skills/manifestos para o MCP remoto do Dropbox (documentos SKILL.md + testes de consistência de pacote), sem mecanismo reaproveitável para o zylos. |
| 23 | [duckroverload/duckr-plugins](https://github.com/duckroverload/duckr-plugins) | descartar | Não há código real: 8 arquivos só de Markdown/JSON de marketplace, 0 bytes de código, sem licença; é um 'skill' documental de orquestração para Claude, não mecanismo reaproveitável. |
| 24 | [easysend-co/easysend-claude-plugin](https://github.com/easysend-co/easysend-claude-plugin) | descartar | Sem nenhum código real: apenas markdown (skills/commands) e JSON de configuração para um plugin de compartilhamento de arquivos, nada reaproveitável ao zylos. |
| 25 | [efanworks/commit-plugin](https://github.com/efanworks/commit-plugin) | descartar | Repositório sem nenhum código real: só Markdown e um plugin.json, 0 KB de código, sem licença. |
| 26 | [eigenpal/docx-template-skill](https://github.com/eigenpal/docx-template-skill) | descartar | Skill TypeScript/Node para gerar e refinar templates .docx (docxtemplater/pizzip), sem relação com agentes Rust, gateway, sandbox, MCP ou qualquer pilar do zylos. |
| 27 | [ejwisner/ghost-architect-plugin](https://github.com/ejwisner/ghost-architect-plugin) | descartar | Não há código algum: só 3 arquivos (plugin.json, README e um SKILL.md), 0 bytes de código e sem licença; é um pacote de prompt/skill para Claude, nada aproveitável pelo zylos. |
| 28 | [estevanhernandez-stack-ed/thesis-engine](https://github.com/estevanhernandez-stack-ed/thesis-engine) | descartar | Repositório só de empacotamento de plugins Claude (markdown/validador de frontmatter/zip), sem mecanismo Rust reutilizável para o zylos. |
| 29 | [fabio-rovai/open-ontologies](https://github.com/fabio-rovai/open-ontologies) | descartar | Motor de ontologias RDF/OWL (oxigraph, SHACL, tableaux, provas Lean/Dafny) em Rust sólido e com servidor MCP, mas domínio alheio ao zylos; nada de orquestração de agentes, gateway de modelos, sandbox ou SOAR. |
| 30 | [farjmand/code-architecture-review](https://github.com/farjmand/code-architecture-review) | descartar | É só um plugin de skill com um script bash que imprime a árvore do projeto e métricas triviais; sem mecanismo reaproveitável para o zylos. |
| 31 | [feedox/alt-gpt](https://github.com/feedox/alt-gpt) | descartar | Projeto web Vue/TypeScript antigo e esqueleto de app ('Hello World') sem mecanismo reaproveitável para o núcleo Rust do zylos. |
| 32 | [felores/perplexity-sonar-mcp](https://github.com/felores/perplexity-sonar-mcp) | descartar | Servidor MCP em TypeScript que só repassa a API do Perplexity Sonar como ferramenta; zylos já tem MCP servidor/cliente próprios (F27) e não precisa de um wrapper Node de um único provedor. |
| 33 | [findemdev/findem-studio-claude-plugin](https://github.com/findemdev/findem-studio-claude-plugin) | descartar | Repositório sem código real: só arquivos de documentação/configuração (JSON, Markdown), nenhum fonte em nenhuma linguagem, sem licença. |
| 34 | [flexcompute/plugin-marketplace](https://github.com/flexcompute/plugin-marketplace) | descartar | Marketplace de plugins/skills em Markdown para ferramentas alheias (Claude Code, Codex, Copilot, Cursor) com instaladores shell; quase sem código real e nada mecanicamente reaproveitável ao plano. |
| 35 | [fmmmlee/gw2-addon-manager](https://github.com/fmmmlee/gw2-addon-manager) | descartar | Gerenciador de addons de jogo em C#/WPF, sem nenhum mecanismo relevante a agentes de IA, gateway de modelos ou qualquer componente do zylos. |
| 36 | [foogunlana/oya-plugin](https://github.com/foogunlana/oya-plugin) | descartar | Não há nenhum código real: 12 arquivos são só Markdown/JSON de metadados de plugin Claude, sem bytes de código em nenhuma linguagem. |
| 37 | [forcedotcom/informatica-claude-plugins](https://github.com/forcedotcom/informatica-claude-plugins) | descartar | Repositório sem nenhum código (só Markdown e JSON de configuração, 0 bytes de código): é um pacote de skills/documentação para a plataforma Informatica, sem mecanismo reaproveitável para o zylos. |
| 38 | [fuckuwurst/sandbox-yfinance-skill](https://github.com/fuckuwurst/sandbox-yfinance-skill) | descartar | Repositório sem qualquer código: é só documentação/Markdown de um plugin de skill Claude para yfinance, sem mecanismo executável reaproveitável para o zylos. |
| 39 | [garg-aayush/cv-skills](https://github.com/garg-aayush/cv-skills) | descartar | Pacote de skills de manipulação de imagem (CLI Python com Pillow/OpenCV) para Claude Code, sem relação com agentes Rust, gateway, MCP, RAG ou qualquer mecanismo do zylos. |
| 40 | [geoff-lew/numeric-toolkit](https://github.com/geoff-lew/numeric-toolkit) | descartar | Toolkit contábil em Python para a plataforma Numeric (fechamento mensal, aging, auditoria): código real, mas domínio e stack (scripts Python + SKILL.md para Claude) não servem ao núcleo Rust do zylos. |
| 41 | [govtribe/claude-plugin](https://github.com/govtribe/claude-plugin) | descartar | Repositório só de skills/prompts/documentação (0 bytes de código, nenhum trecho de código encontrado); nada executável ou reaproveitável como mecanismo para o zylos. |
| 42 | [grafana/ai-marketplace](https://github.com/grafana/ai-marketplace) | descartar | É apenas um marketplace de manifestos JSON para plugins MCP da Grafana gerado por scripts Node; não há código de agente Rust nem mecanismo reaproveitável que o plano não cubra. |
| 43 | [haunchen/n8n-skills](https://github.com/haunchen/n8n-skills) | descartar | Gerador de skills/documentação Markdown para nós do n8n em TypeScript; domínio (workflows n8n) e formato de saída (skills estáticas) não trazem mecanismo reaproveitável para o zylos. |
| 44 | [heygen-com/hyperframes](https://github.com/heygen-com/hyperframes) | descartar | Projeto TypeScript de renderização de vídeo em HTML (página seekable → vídeo via Chrome/FFmpeg), com skills para animação e CLI própria; sem relação com agentes de IA, gateway, MCP, sandbox ou coordenação de agentes do zylos. |
| 45 | [hunter-io/claude-plugin](https://github.com/hunter-io/claude-plugin) | descartar | Não há código real: só arquivos de manifesto e SKILL.md de uma integração SaaS de prospecção (Hunter.io), sem nenhuma linha de código executável. |
| 46 | [company/devops-plugin](https://github.com/company/devops-plugin) | indisponível | repositório inexistente ou privado |
| 47 | [company/enterprise-plugin](https://github.com/company/enterprise-plugin) | indisponível | repositório inexistente ou privado |
| 48 | [darko893/haunt-mcp-server](https://github.com/darko893/haunt-mcp-server) | indisponível | repositório inexistente ou privado |
| 49 | [eversince-ai/plugin](https://github.com/eversince-ai/plugin) | indisponível | repositório inexistente ou privado |
| 50 | [example/code-quality-plugin](https://github.com/example/code-quality-plugin) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### coreyhaines31/marketingskills — garimpar

- Código: 905 arquivos, 63 KB; linguagens: js 70 arq., mjs 6 arq., py 3 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O detector de conteúdo oculto (check-hidden-content.mjs) é um mecanismo concreto e reaproveitável para inspecionar skills/plugins/MCP de terceiros que o zylos importa, complementando a integridade por hash do item 32.9 (ele pega injeção dentro do conteúdo, que hash não pega). Os avaliadores de gatilho/tool-awareness podem inspirar evals do carregamento progressivo de skills (37.12). O restante é específico de marketing e não serve.
- Já no plano: 37.12 (skills completas), 34.8 (skill gerada e verificada por execução), 32.9 (integridade de plugins/skills/MCP, cobre hash mas não varredura de conteúdo)

✓ Script que valida cada pasta de skills contra a especificação oficial skills-ref, instalando a ferramenta e reportando passe/falha por skill — `validate-skills-official.sh` · `find_activate`
✓ Scanner de conteúdo não visível no Markdown renderizado: comentários HTML, unicode invisível/bidi, pipe-to-shell, webhooks de exfiltração e segredos, com allowlist por regra e linha — `scripts/check-hidden-content.mjs` · `scanText`
✓ Carregamento do allowlist que valida entries com path/rule/line/reason e proíbe allowlist para regras blank-run, nul-byte e symlink — `scripts/check-hidden-content.mjs` · `loadAllowlist`
✓ Verificação de consistência de versionamento: metadata.version de cada SKILL.md contra VERSIONS.md, orçamento de 500/24.000 caracteres de descrições e bumps obrigatórios vs base — `scripts/check-versions.mjs` · `skillVersion`
✓ Empacotador determinístico de skills em ZIPs por alvo (source, claude-web, perplexity) com limites de tamanho, inventário SHA-256 e substituição revisada de descrição — `scripts/package_skills.py` · `build`
✓ Avaliador de gatilho que roda prompts pelo Claude Code headless (claude -p), extrai skills invocadas do stream-json e pontua pass/wrong-skill/false-trigger — `scripts/trigger-eval.mjs` · `skillsInvoked`
✓ Avaliador de consciência de ferramenta que pontua a resposta: nomeia o assunto, cita alternativas, menciona risco — `scripts/tool-awareness-eval.mjs` · `scoreReply`
✗ Corpo do repositório é skills em Markdown com evals JSON e referências, não biblioteca de runtime — `skills/link-building/SKILL.md` · `SKILL.md`

### evermind-ai/skillcorpus — garimpar

- Código: 380 arquivos, 101 KB; linguagens: py 138 arq., ts 41 arq., sh 6 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Ideias para F22/37.12: gate que descarta skills cujas ferramentas o agente não tem no turno, over-fetch + RRF ponderado entre fontes (local, catálogo, marketplace) com isolamento de falha por fonte, e materialise sob demanda de bundles remotos. Tudo precisaria ser reescrito em Rust.
- Já no plano: 22.3 (busca híbrida BM25+vetor com RRF), 37.12 (skills com carregamento progressivo), 34.21 (índice de skills por nome com esquema sob demanda), 32.9/35.4 (integridade de plugins/skills)

✓ Motor de recuperação por turno que reescreve a consulta, faz fan-out para fontes locais e catálogos remotos, funde por RRF ponderado, hidrata corpos e aplica gate por LLM; nunca lança exceção ao chamador — `skillcorpus_plugin/engine-python/skillsearch/engine.py` · `SkillSearch`
✓ Roteador que busca em cada fonte com over-fetch (k*over_fetch_factor) e isola falha por fonte (exceção vira lista vazia) — `skillcorpus_plugin/engine-python/skillsearch/router.py` · `SkillForgeRouter`
✓ Motor TypeScript equivalente com diagnóstico por fonte, materialise de bundles remotos e resolução de placeholders ({baseDir}, {{SKILL_DIR}}) em corpos de skills — `skillcorpus_plugin/engine-typescript/src/engine.ts` · `SkillSearchEngine`
✓ Plugin que registra ferramenta skill_search em modo on_demand ou injeta bloco de skills a cada turno em modo auto, com metadados de quais ids foram injetados — `skillcorpus_plugin/engine-typescript/src/index.ts` · `SKILL_SEARCH_DESCRIPTION`
✓ Pipeline de curadoria com classificação, dedup por juiz LLM, juiz de qualidade 0-10, gate de segurança e auditoria de licença sobre SQLite com embeddings — `skillcorpus/cli.py` · `SkillLibrary`
✓ Fusão RRF ponderada com dedup por chave configurável (name ou qualifiedId) e constante RRF_K — `skillcorpus_plugin/engine-python/skillsearch/fusion.py` · `rrf_merge_weighted`
✓ Filtro de gate que descarta skills cujas ferramentas exigidas o agente não possui neste turno, via callable get_tools — `skillcorpus_plugin/engine-python/skillsearch/gate.py` · `LLMGateFilter`
✓ Avaliadores LLM-as-judge de benchmarks (GDPval com rubricas por ocupação, QwenClawBench, SkillsBench com docker/tmux) — `skillcorpus/evaluate/gdpval/gdpval_grader/evaluator.py` · `grade_workspace`

### firecrawl/firecrawl-mcp-server — garimpar

- Código: 145 arquivos, 264 KB; linguagens: ts 37 arq., mjs 4 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de resposta de ferramenta com orçamento de tokens (prévia + workspace + nextTool de paginação) e o clipping iterativo servem ao item 35.8 e ao 30.4 do plano; o padrão de snapshots de contrato e scripts de diff de superfície (stdio vs HTTP) cabe no 27A/37.16 como teste de conformidade MCP; os refs de feedback com TTL são modelo para recibos do 35.1. O restante é serviço Firecrawl cloud (Alexandria, OAuth hospedado), sem uso direto.
- Já no plano: 27A, 27.16, 35.1, 35.8, 30.4

✓ Servidor MCP com uma definição única servindo stdio, Streamable HTTP stateless e SSE legado, cobrindo revisões do protocolo de 2024-11-05 a 2026-07-28 — `src/mcp/runtime.ts` · `McpRuntime`
✓ Biblioteca embutível com registrar de ferramentas tipado, sessão por conexão e hooks de serviço — `src/server.ts` · `createFirecrawlMcpServer`
✓ Orçamento de tokens em bytes/4 para resposta de busca, com clipe iterativo de linhas/chars/keys até caber — `src/alexandria-output.ts` · `previewItem`
✓ Resultado maior que o orçamento inline é retido em workspace com prévia e nextTool jq para paginar fatias sem recobrar o provedor — `src/alexandria-output.ts` · `INLINE_TOKEN_BUDGET`
✓ Orçamento de bytes dedicado à resposta de busca — `src/search-budget.ts` · `searchByteBudget`
✓ Refs curtos de feedback por sessão com TTL, limite e registro keyed por credencial+sessionId — `src/alexandria-feedback-tokens.ts` · `FeedbackTokenStore`
✓ Guard que envolve ferramentas no perfil hospedado — `src/service/index.ts` · `createToolGuard`
✓ Verificação de superfície de ferramentas por transporte e snapshots de contrato nos testes — `tests/contract-snapshot.test.mjs` · `contract`

### fomyio/claude-context-monitor — garimpar

- Código: 31 arquivos, 40 KB; linguagens: sh 8 arq., js 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As heurísticas de compact score (pressão de tokens + deriva de tópico + conclusão de tarefa) e o rastreamento de burn rate/custo/eficiência de cache por sessão podem inspirar os itens de contexto do plano (35.8 contexto em 3 camadas, 37.6 /contexto e /compactar) e a métrica de custo do 16.7. A ideia de estado de sessão persistido com escrita atômica também é reaproveitável. Não há mecanismo novo estrutural: são scripts shell/JS acoplados ao Claude Code.
- Já no plano: parcialmente: 35.8, 37.6, 37.7 (cache de prompt), 16.7 (cotas/custo); nada cobre o compact score com juiz de relevância

✓ Analisa transcrições JSONL do Claude Code e calcula uso de contexto, burn rate, custo estimado e eficiência de cache por modelo — `src/analyze.js` · `analyzeTranscript`
✓ Calcula um compact score somando pressão de tokens, detecção de conclusão de tarefa e deriva de tópico avaliada por chamada Haiku — `src/advisor.js` · `runHaikuEval`
✓ Resolve janela de contexto do modelo com detecção de sufixo [1m], casamento por id exato e por prefixo de família — `src/context-limit.js` · `lookupLimit`
✓ Extrai resumo leve (últimos turnos do usuário + última resposta do assistente) da transcrição para avaliar relevância — `src/fingerprint.js` · `buildFingerprint`
✓ Persiste estado de sessão (limite real, tokens usados, modelo) em arquivo JSON com escrita atômica temp+rename — `src/statusline.sh` · `resolveLimit`
✓ Hooks de ciclo de sessão (init, pré/pós-compact, update-state) que integram o monitor ao Claude Code — `hooks/check.sh` · `check.sh`
✓ Renderiza dashboard CLI de sessão com barra de uso, custo, burn rate e recomendação — `src/dashboard.js` · `analyzeTranscript`

### coatisoftware/sourcetrail — descartar

- Código: 2409 arquivos, 18 KB; linguagens: h 725 arq., cpp 520 arq., java 166 arq., sh 50 arq., py 9 arq.; licença detectada: GPL (modelo: GPL (LICENSE.txt); incompatível com incorporação em código não-GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicativo Qt com modo headless via CommandLineParser e modo GUI, despachando mensagens como MessageLoadProject — `src/app/main.cpp` · `CommandLineParser`
✓ Indexer roda como processo separado comunicado por UUID/ID de processo via InterprocessIndexer — `src/indexer/main.cpp` · `InterprocessIndexer`
✓ Modelo de grafo em memória com nós e arestas tipados, cópias e remoção recursiva de membros — `src/lib/data/graph/Graph.cpp` · `createEdge`
✓ Cabeçalho do grafo expõe TrailMode e navegação por callbacks sobre Token/Node/Edge — `src/lib/data/graph/Graph.h` · `addNodeAndAllChildrenAsPlainCopy`
✓ Pacotes de linguagem (C++, Java, Python) plugados condicionalmente em tempo de compilação via SourceGroupFactory — `src/app/main.cpp` · `SourceGroupFactory`
✓ Grande volume de assets estáticos de GUI (CSS, imagens, fontes) e um projeto Java de exemplo embutido em bin/app/user/projects/javaparser — `bin/app/user/projects/javaparser/src/main/java/com/github/javaparser/JavaParser.java` · `JavaParser`
✗ Build CMake com CI legado (Travis/AppVeyor), sem Rust ou componentes web — `CMakeLists.txt` · `CMakeLists.txt`

### codemirror/codemirror — descartar

- Código: 582 arquivos, 18 KB; linguagens: js 277 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um componente de UI de editor web em JS, e o cockpit do zylos é Leptos/WASM com o plano já tratando editor via LSP (37.18), não via CodeMirror. No máximo serviria de referência de UX se um editor de código fosse adicionado ao cockpit, o que não é item do plano.
- Já no plano: não

✓ Constructor do editor registra estilos de entrada (textarea/contenteditable) e define extensões no prototype — `src/edit/main.js` · `CodeMirror`
✓ Registro de modos de linguagem por nome e MIME, com resolução de spec — `src/modes.js` · `defineMode`
✓ Destaque sintático incremental em background com limite de tempo (workTime/workDelay) — `src/display/highlight_worker.js` · `highlightWorker`
✓ Construção do DOM do editor: scroller, gutters, cursores, medição de linhas — `src/display/Display.js` · `Display`
✓ Cálculo e re-render dos gutters e números de linha — `src/display/gutters.js` · `renderGutters`
✓ Alinhamento horizontal do gutter e atualização da largura dos números de linha — `src/display/line_numbers.js` · `maybeUpdateLineNumberWidth`
✓ Reset do estado de modo do documento ao trocar de linguagem — `src/display/mode_state.js` · `resetModeState`

### coffeefuelbump/csv-data-summarizer-claude-skill — descartar

- Código: 9 arquivos, 7 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: 37.12 (skills completas), 34.8 (skill gerada de CLI), F33 trilha B (skills)

✓ Script único de análise de CSV que lê o arquivo com pandas e monta relatório textual de dimensões, tipos e valores faltantes — `analyze.py` · `summarize_csv`
✓ Gera mapa de calor de correlações com seaborn e salva PNG no diretório atual — `analyze.py` · `sns.heatmap`
✓ Detecta colunas de data por nome ('date'/'time') e faz agregação diária com gráfico de linha — `analyze.py` · `pd.to_datetime`
✓ Plota histogramas e barras horizontais das primeiras 4 colunas numéricas/categóricas — `analyze.py` · `plt.subplots`
✓ Não há testes, nem tratamento de erros além de fluxo com argc no main — `analyze.py` · `__main__`
✓ Sem arquivo de licença no repositório (9 arquivos, ~7 KB) — `README.md` · `README.md`
✗ É empacotado como skill do Claude (SKILL.md + zip), não como biblioteca ou serviço — `SKILL.md` · `SKILL.md`

### coinpaprika/claude-marketplace — descartar

- Código: 20 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem arquivos de código executável: o resumo não encontra nenhuma linguagem de programação e o trecho de arquivos centrais está vazio — `README.md` · `coinpaprika`
✓ Manifesto do marketplace do Claude com lista de plugins (distribuição de skills, não lógica) — `.claude-plugin/marketplace.json` · `marketplace`
✓ Skill de busca de mercado cripto descrita apenas em Markdown (instruções de prompt, sem implementação) — `plugins/coinpaprika-claude-plugin/skills/crypto-market-search/SKILL.md` · `crypto-market-search`
✓ Plugin de DeFi com skills só em Markdown (analisador técnico, segurança de token, pools em alta) — `plugins/dexpaprika-claude-plugin/skills/token-security-analyzer/SKILL.md` · `token-security-analyzer`
✓ Agente definido só como prompt em Markdown, sem código — `plugins/dexpaprika-claude-plugin/agents/defi-data-analyst.md` · `defi-data-analyst`
✓ Único arquivo de teste é um script Node de segurança de agente, num repo sem código-fonte para testar — `test/agent-safety.test.mjs` · `agent-safety`
✗ Configuração indicando plugin hospedado via MCP (apontando para serviço externo da CoinPaprika) — `plugins/coinpaprika-claude-plugin/.mcp-hosted.json` · `mcp-hosted`

### colineberhardt/claude-running-coach — descartar

- Código: 15 arquivos, 15 KB; linguagens: py 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que empacota a pasta do plugin em ZIP com zipfile e os.walk — `package.py` · `zipfile.ZipFile`
✓ Calcula ritmos de treino (Easy, Threshold, VO2max etc.) via fórmula de Riegel a partir de distância e tempo de prova — `running-race-coach/skills/training-plan/scripts/calculate_paces.py` · `calculate_paces`
✓ Converte strings de tempo HH:MM:SS ou MM:SS em segundos — `running-race-coach/skills/training-plan/scripts/calculate_paces.py` · `parse_time`
✓ Calcula distância e tempo totais de sessão de intervalos com aquecimento, recuperação e volta à calma — `running-race-coach/skills/training-plan/scripts/interval_calculator.py` · `parse_pace`
✓ Parser de distâncias com unidades (km, mi, m) convertido para quilômetros — `running-race-coach/skills/training-plan/scripts/interval_calculator.py` · `parse_distance`
✗ Repositório é essencialmente documentação de skills (SKILL.md, guia de treinadores) sem código de infraestrutura de agentes — `running-race-coach/skills/strava-sync/SKILL.md` · `SKILL.md`

### currenjin/tidy-skills — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório inteiro tem 3 arquivos e 0 KB de código, sem nenhuma linguagem de programação detectada — `README.md` · `README`
✗ Estrutura de plugin do Claude Code definida só por metadados JSON, sem implementação — `.claude-plugin/plugin.json` · `plugin`
✗ Único conteúdo é uma skill em Markdown (prompt/procedimento textual), não código — `skills/augmented-coding/SKILL.md` · `SKILL`
✗ Sem arquivo de licença declarado — `README.md` · `README`

### cutthechexx/open-rx — descartar

- Código: 41 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Open RX — Proprietary License  (modelo: Open RX — Proprietary License (proprietária))
- Serve ao zylos: nada
- Já no plano: não

✓ Hooks declarativos em JSON sem implementação de código executável no repositório — `hooks/hooks.json` · `hooks`
✓ Licença proprietária ('Open RX — Proprietary License'), impedindo assimilação no projeto — `LICENSE` · `Open RX — Proprietary License`
✗ A árvore contém apenas arquivos .md, .json de metadados e LICENSE; nenhum arquivo Rust, TS ou Python e zero bytes de código de linguagem nenhuma — `README.md` · `nenhum`
✗ Manifesto de plugin do Claude Code, indicando que o pacote é uma coleção de skills/hooks para o Claude, não uma biblioteca — `.claude-plugin/plugin.json` · `plugin`
✗ Skills são apenas documentos de instruções textuais (ex.: receitas de endpoints), não ferramentas ou funções — `skills/api-craft/SKILL.md` · `SKILL.md`
✗ Referências textuais de padrões React, sem componentes ou código compilável — `skills/react-architecture/references/advanced-patterns.md` · `advanced-patterns.md`
✗ Receitas de Stripe em texto puro, sem integração programática — `skills/saas-patterns/references/stripe-recipes.md` · `stripe-recipes.md`

### cymcymcymcym/notes-to-video — descartar

- Código: 20 arquivos, 32 KB; linguagens: py 8 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Instalador npm copia a skill para ~/.claude/skills e os utilitários para ~/tools/video_utils — `bin/notes-to-video.js` · `install`
✓ Gera legendas SRT a partir de durations.json com tempo cumulativo por sentença — `video_utils/captions.py` · `generate_srt`
✓ Helpers do Manim com correção de kerning (render 8x e escala) e detecção de fonte CMU Serif — `video_utils/manim_helpers.py` · `CText`
✓ TTS via edge-tts com estimativa de cues por proporção de caracteres na sentença — `video_utils/tts_edge.py` · `_estimate_cue_time`
✓ Pipeline TTS totalmente local com Chatterbox e timestamps por palavra do faster-whisper — `video_utils/tts_local.py` · `_get_word_timestamps`
✓ TTS em nuvem via API MiniMax lendo chaves de .env — `video_utils/tts_minimax.py` · `_generate_sentence`
✓ Validação de cenas Manim utilitária carregada pelo __init__ — `video_utils/validate_scenes.py` · `validate_scene_class`

### darkknight4563/gatekeeper-ai-procurement — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore não contém nenhum arquivo de código-fonte; as linguagens por bytes dão 'nenhuma' e o tamanho total é 0 KB — `README.md` · `README`
✗ É um plugin do Claude definido apenas por manifesto, sem implementação — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de MCP declarativa, sem servidor implementado no repositório — `.mcp.json` · `.mcp.json`
✗ Comandos do plugin são apenas arquivos Markdown de instruções (analyze, dashboard, evaluate) — `commands/evaluate.md` · `evaluate.md`
✗ O 'agente' de procurement é somente um prompt em Markdown — `agents/procurement-analyst.md` · `procurement-analyst.md`
✗ Skill também é só documento de instruções, não código — `skills/procurement-analysis.md` · `procurement-analysis.md`
✗ Integração GPT via instruções em texto e um JSON OpenAPI, sem servidor que a implemente — `openai-gpt/gatekeeper_ai_openapi.json` · `gatekeeper_ai_openapi.json`
✗ Política de privacidade é página HTML estática, não lógica do sistema — `openai-gpt/privacy-policy.html` · `privacy-policy.html`

### darthjaja6/skillbase-plugin — descartar

- Código: 5 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada — é um mecanismo mínimo de checagem de atualização de skills Markdown atrelado a um serviço externo (skillbase.work), sem lógica reaproveitável além de uma comparação trivial de versões que o plano já cobre melhor (32.6, 32.9, 35.4, 37.12).
- Já no plano: 32.6, 32.9, 35.4, 37.12

✓ Script shell que verifica atualizações de skills lendo um manifesto local em $HOME/.claude/skills/.base-manifest.json e sai imediatamente se o arquivo não existir — `scripts/check-updates.sh` · `MANIFEST`
✓ Consulta a API remota https://skillbase.work/api/skills/s/$username/$skill via curl e extrai a versão remota com grep sobre o JSON — `scripts/check-updates.sh` · `remote_version`
✓ Parseia o manifesto com grep como caminho principal e recorre a python3 para ler os campos username\|name\|version de cada skill — `scripts/check-updates.sh` · `local_version`
✓ Ao detectar diferença de versão, apenas imprime uma mensagem sugerindo rodar /base-pull; não baixa nem instala nada — `scripts/check-updates.sh` · `UPDATES`
✗ Plugin se declara via hook de início de sessão configurado em hooks/hooks.json, mas o conteúdo desse arquivo e do plugin.json não foi exibido — `hooks/hooks.json` · `hooks.json`
✗ As duas skills (base-pull, base-call) são arquivos SKILL.md de instruções, sem código executável nos trechos — `skills/base-call/SKILL.md` · `SKILL.md`

### daviscook477/basemod — descartar

- Código: 534 arquivos, 179 KB; linguagens: java 469 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Registra dezenas de interfaces de subscriber de eventos do jogo (PostDrawSubscriber, OnCardUseSubscriber etc.) mantidas em ArrayLists e despachadas pelo núcleo do mod — `mod/src/main/java/basemod/BaseMod.java` · `PostDrawSubscriber`
✓ Descobre e instancia classes de cartas por varredura do JAR do mod com reflection/classpool, aplicando anotações @Seen/@Ignore — `mod/src/main/java/basemod/AutoAdd.java` · `AutoAdd`
✓ Console de desenvolvedor com autocompletar de comandos por tokens, busca linear de sugestões e pares de intervalo empilhados — `mod/src/main/java/basemod/AutoComplete.java` · `fillInSuggestion`
✓ Painel de depuração ImGui em tempo de execução para editar HP, ouro, energia, deck e mão do jogador, e inspecionar/remover ações da fila — `mod/src/main/java/basemod/BaseModImGuiUI.java` · `actionQueueWindow`
✓ Comandos de console de dev organizados por domínio (deck, hand, relic, potions, statics) herdados de ConsoleCommand — `mod/src/main/java/basemod/devcommands/ConsoleCommand.java` · `ConsoleCommand`
✓ Patches bytecode (javassist/Spire) injetando hooks no loop do jogo, como TurnStartHooks e DamageHooks — `mod/src/main/java/basemod/patches/com/megacrit/cardcrawl/characters/AbstractPlayer/TurnStartHooks.java` · `TurnStartHooks`
✓ Utilitário de reflexão para ler/gravar campos privados do jogo — `mod/src/main/java/basemod/ReflectionHacks.java` · `ReflectionHacks`
✓ Alvo de clique para aplicar poderes a criaturas via console, com instanciação por múltiplos construtores via reflexão — `mod/src/main/java/basemod/ConsoleTargetedPower.java` · `instantiatePower`

### decibelsystems/homebase — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém 7 arquivos, todos .json, .md ou LICENSE; nenhuma linguagem de programação com bytes de código — `README.md` · `homebase`
✓ Conteúdo é skill em markdown para plugins de Claude, não código executável — `skills/verification/SKILL.md` · `verification`
✓ Segunda skill, também só documentação textual — `skills/decibel-conventions/SKILL.md` · `decibel-conventions`
✗ Não há arquivo de código; o trecho central informa 'nenhum arquivo de código encontrado' — `package.json` · `package.json`
✗ Manifest de marketplace de plugin Claude, sem lógica — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Manifest de plugin Claude, sem lógica — `.claude-plugin/plugin.json` · `plugin.json`

### deepan-g2/claude-statusline-plugin — descartar

- Código: 29 arquivos, 17 KB; linguagens: sh 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Renderiza uma linha de status lendo JSON via jq do stdin (custo, tokens, contexto, git) — `scripts/statusline.sh` · `STATUS_LINE`
✓ Gerencia temas escrevendo um JSON de configuração com jq — `scripts/apply-theme.sh` · `apply_theme`
✓ Liga/desliga recursos editando o campo enabled_features do config — `scripts/toggle-feature.sh` · `toggle_feature`
✓ CLI repassadora que despacha para os outros scripts — `scripts/statusline-cli.sh` · `show_help`
✓ Gera payload de teste com dados fictícios de sessão do Claude Code — `scripts/test-statusline-data.sh` · `cat`
✓ Calcula percentual de uso de janela de contexto e razão de acerto de cache — `scripts/statusline.sh` · `CACHE_HIT_PERCENT`
✓ Detecção de branch git com status de mudanças não commitadas e commits não enviados — `scripts/statusline.sh` · `GIT_BRANCH`

### derickr/vld — descartar

- Código: 42 arquivos, 59 KB; linguagens: c 4 arq., h 4 arq., sh 3 arq., php 3 arq.; licença detectada: LICENSE: Copyright (c) 2002-2019, Derick Rethans  (modelo: BSD 2-Clause (Copyright 2002-2019, indicado no LICENSE e nos cabeçalhos))
- Serve ao zylos: nada
- Já no plano: não

✓ Módulo PHP que analiza opcodes do Zend, construindo informação de branches e caminhos de execução — `branchinfo.c` · `vld_branch_info_create`
✓ Busca recursiva de caminhos de branches com limite de 255 caminhos — `branchinfo.c` · `vld_branch_find_path`
✓ Dump de branches e caminhos em formato Graphviz (subgraph/cluster) e texto — `branchinfo.c` · `vld_branch_info_dump`
✓ Estruturas de branch com linhas de início/fim e até 32 saltos de saída — `branchinfo.h` · `vld_branch`
✓ Conjunto de bits para marcar entry points, starts e ends de branches — `set.c` · `vld_set_add`
✓ Tabela estática de nomes de opcodes PHP com flags de uso de operandos, condicionada por versão do PHP — `srm_oparray.c` · `opcodes`
✓ Globals do módulo com opções como execute, verbosity, dump_paths e save_dir — `php_vld.h` · `ZEND_BEGIN_MODULE_GLOBALS`
✓ Script de build que roda phpize/configure/make para várias versões de PHP instaladas — `rebuild-all.sh` · `rebuild.sh`

### dhruvtilva/dev-env-doctor — descartar

- Código: 13 arquivos, 13 KB; linguagens: js 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de um 'zylos-cli doutor' já existe no plano (17.8) com escopo maior (executores, serviços, provedores). No máximo, o conceito de detectar requisitos de versão por rust-toolchain/pyproject é trivial de reimplementar; nada de código vale a pena.
- Já no plano: 17.8 (zylos-cli doutor, GET /sistema/executores)

✓ Verifica portas TCP de serviços (postgres, redis, kafka etc.) lendo docker-compose.yml e arquivos .env para detectar quais checar — `scripts/check_services.js` · `detectPortsFromCompose`
✓ Testa conectividade TCP com timeout curto de 800ms e devolve status ok/down por serviço — `scripts/check_services.js` · `checkPort`
✓ Lê requisitos de versão de .nvmrc, pyproject.toml, go.mod e rust-toolchain.toml e compara com os binários instalados — `scripts/check_versions.js` · `readRequiredVersions`
✓ Varre arquivos de texto e .env* para coletar chaves de variáveis de ambiente esperadas e reporta as ausentes no ambiente — `scripts/scan_env_files.js` · `collectFiles`
✓ Orquestra os três diagnósticos e renderiza um relatório textual com status global OK/WARN — `scripts/doctor.js` · `render`
✓ Gera passos de correção priorizados a partir dos resultados dos diagnósticos — `scripts/suggest_fixes.js` · `main`
✗ Estrutura como plugin do Claude Code com comandos em markdown, não como biblioteca reutilizável — `.claude-plugin/plugin.json` · `plugin.json`

### dpivot/attive-mcp-plugin — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore completa tem apenas 3 arquivos (.claude-plugin/plugin.json, .mcp.json e um SKILL.md), sem qualquer fonte Rust ou outra — `.claude-plugin/plugin.json` · `plugin.json`
✗ Relatório indica 'nenhum' byte de código e 'nenhum arquivo de código encontrado' nos trechos centrais — `.mcp.json` · `.mcp.json`
✗ Sem arquivo de licença — `skills/attive-mcp-client-setup/SKILL.md` · `SKILL.md`

### drakecaraker/alfred — descartar

- Código: 127 arquivos, 43 KB; linguagens: sh 23 arq., py 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Quase nada. O anonimizador por regex é a única ideia tangível, mas o zylos já cobre filtro de dados sensíveis antes do provedor (35.7) e barreira de vazamento de memória (35.6) com desenho mais forte. Skills de curadoria de feedback ('promover correção a regra') tangenciam 32.6/37.12, mas aqui é só prompt e shell, não mecanismo.
- Já no plano: 35.6, 35.7, 32.6, 37.12

✓ Script que converte arquivos de memória de feedback em 'sinais' anonimizados com classificação por palavras-chave, contagem de ocorrências e detecção de promoção a regra/hook — `collective/aggregator.py` · `process_memories`
✓ Anonimizador de texto via regex que remove caminhos, URLs, e-mails, tokens, hashes e nomes próprios antes de virar sinal — `collective/anonymizer.py` · `anonymize`
✓ Hook pós-escrita que formata arquivos por extensão (ruff/black/prettier/gofmt/rustfmt) e espelha edições de .claude/commands e .claude/hooks para diretórios de topo — `hooks/format-on-write.sh` · `alfred-config`
✓ Hook de Stop que, mediante consentimento versionado, grava telemetria de sessão em JSON e empurra sinais coletivos com debounce de 30 minutos — `hooks/pilot-telemetry.sh` · `collective-sync`
✓ Hook de início de sessão que faz warm-up: status do git, checagem de branch, drift com origin, consentimento de coleta e contador de sessões — `hooks/session-start.sh` · `MAIN_BRANCH`
✓ Hook PreCompact que agrega e empurra sinais pendentes antes da compactação do contexto — `hooks/pre-compact.sh` · `collective-pending`
✗ Skill empacotada como plugin de marketplace do Claude Code (manifesto e catálogo), sem código Rust ou binário — `.claude-plugin/plugin.json` · `plugin.json`

### dropbox/dropbox-ai-plugins — descartar

- Código: 42 arquivos, 18 KB; linguagens: py 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A ideia de validar que skills só referenciam ferramentas existentes no catálogo poderia inspirar um cheque de consistência no F37.12/F34.8, mas aqui é só teste de empacotamento para o MCP remoto do Dropbox, sem lógica a portar. Nada além disso.
- Já no plano: não

✓ Suite de testes que valida manifestos de plugin (claude/cursor/antigravity): JSON válido, arquivos de skill listados existem e ficam dentro da raiz do host — `package_validation_tests.py` · `test_mcp_host_manifest_path_references_are_valid`
✓ Teste que garante que os configs MCP apontam só para endpoints de produção do Dropbox (esquema http serverUrl) — `package_validation_tests.py` · `test_mcp_configs_use_only_production_dropbox_endpoints`
✓ Varredura do pacote público contra regexes de segredos/URLs privadas (tokens ghp_, sk-, bearer, localhost) — `package_validation_tests.py` · `test_public_package_files_do_not_contain_private_or_secret_material`
✓ Parser de seção '## Tools' em SKILL.md que extrai nomes de ferramentas e valida contra o conjunto de ferramentas suportadas por host — `mcp_host_skills_tests.py` · `_tools_from_skill`
✓ Exige que skills de mesmo nome com ferramentas iguais sejam idênticas entre os três hosts — `mcp_host_skills_tests.py` · `test_same_named_mcp_host_skills_are_identical_when_tools_match`
✓ Validação de schema do manifest antigravity (versão semver, campos obrigatórios, licença) — `package_validation_tests.py` · `test_antigravity_manifest_uses_supported_fields`
✗ Conteúdo real dos skills é só Markdown (SKILL.md) descrevendo uso das ferramentas Dropbox; nenhum código de runtime além dos dois arquivos de teste Python — `claude/skills/inspect-dropbox-file/SKILL.md` · `SKILL.md`

### duckroverload/duckr-plugins — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum byte de código em nenhuma linguagem; só documentação e metadados — `.gitignore` · `(nenhum símbolo — arquivo sem código)`
✗ Manifesto de marketplace de plugins do Claude (nada de implementação) — `.claude-plugin/marketplace.json` · `(nenhum símbolo — JSON declarativo)`
✗ Plugin declarado só por JSON de metadados, sem fonte — `plugins/orchestrator-workflow-plugin/.claude-plugin/plugin.json` · `(nenhum símbolo — JSON declarativo)`
✗ Skill documental com instruções em Markdown, não lógica executável — `plugins/orchestrator-workflow-plugin/skills/orchestrator-workflow/SKILL.md` · `(nenhum símbolo — Markdown)`
✗ Protocolo de orquestrador descrito em prosa, sem código — `plugins/orchestrator-workflow-plugin/skills/orchestrator-workflow/references/orchestrator-protocol.md` · `(nenhum símbolo — Markdown)`
✗ Protocolo de revisor em texto apenas — `plugins/orchestrator-workflow-plugin/skills/orchestrator-workflow/references/reviewer-protocol.md` · `(nenhum símbolo — Markdown)`
✗ Protocolo de worker em texto apenas — `plugins/orchestrator-workflow-plugin/skills/orchestrator-workflow/references/worker-protocol.md` · `(nenhum símbolo — Markdown)`
✗ Template de projeto em texto apenas — `plugins/orchestrator-workflow-plugin/skills/orchestrator-workflow/references/project-template.md` · `(nenhum símbolo — Markdown)`

### easysend-co/easysend-claude-plugin — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Define um plugin Claude com comando slash chamado easysend — `commands/easysend.md` · `easysend`
✓ Declara skills de upload para o serviço easysend — `skills/upload/SKILL.md` · `upload`
✓ Declara skill de download de arquivos — `skills/download/SKILL.md` · `download`
✓ Declara skill de compartilhamento de arquivos — `skills/share/SKILL.md` · `share`
✓ Configura servidores MCP externos via arquivo de config do Claude — `.mcp.json` · `mcpServers`
✓ Licença MIT declarada no arquivo de licença — `LICENSE` · `MIT`
✗ O repositório não contém nenhum arquivo de código (bytes de código: nenhuma); só 9 arquivos de markdown e JSON de configuração — `README.md` · `easysend-claude-plugin`

### efanworks/commit-plugin — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório tem apenas 4 arquivos, todos documentação ou manifesto, sem nenhum byte de código — `.claude-plugin/plugin.json` · `plugin`
✗ O conteúdo central é uma skill de commit em Markdown (instruções de prompt, não código executável) — `skills/commit/SKILL.md` · `SKILL.md`
✗ Inclui um arquivo de descrição de commit em Markdown, ainda documentação — `skills/commit/cl-description.md` · `cl-description.md`
✗ README como único material explicativo, sem implementação — `README.md` · `README.md`
✗ Sem arquivo de licença, inviável assimilação segura — `README.md` · `README.md`

### eigenpal/docx-template-skill — descartar

- Código: 21 arquivos, 35 KB; linguagens: ts 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Analisa arquivos .docx abrindo o ZIP e extraindo parágrafos, runs com estilos (negrito/itálico/fonte), tabelas, cabeçalhos e rodapés via XML do WordprocessingML — `skills/docx-template/agent/analyze.ts` · `analyze`
✓ Injeta tags docxtemplater em um .docx existente: substituição de variáveis preservando estilos, loops em linhas de tabela e seções condicionais — `skills/docx-template/agent/generate.ts` · `processXmlPart`
✓ Substituição de texto que só toca os nós w:t sobrepostos ao trecho, preservando w:rPr dos demais runs — `skills/docx-template/agent/generate.ts` · `replaceInParagraph`
✓ Aplica modificações declarativas em JSON ao template (replaceTag, addVariable, removeTag, wrapLoop, addConditional, mergeFloatingTables) — `skills/docx-template/agent/refine.ts` · `applyModification`
✓ Funde tabelas flutuantes detectadas via w:tblpPr em uma única tabela inline com grade de colunas — `skills/docx-template/agent/refine.ts` · `mergeFloatingTables`
✓ Valida o template resultante instanciando o Docxtemplater e listando as tags restantes — `skills/docx-template/agent/generate.ts` · `validateTemplate`
✓ É empacotado como plugin do Claude (marketplace.json, plugin.json) com instruções de agente em Markdown, não como biblioteca — `skills/docx-template/SKILL.md` · `AGENT_INSTRUCTIONS`

### ejwisner/ghost-architect-plugin — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório contém apenas 3 arquivos, nenhum código fonte (nenhuma linguagem com bytes de código) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Único conteúdo além do manifest e do README é uma pasta de skill de triagem em Markdown — `skills/triage/SKILL.md` · `SKILL.md`
✗ Tamanho total do repositório é 0 KB de código e não há arquivo de licença — `README.md` · `README.md`
✗ Estrutura é de plugin do Claude (.claude-plugin), não um projeto Rust ou biblioteca reaproveitável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Nenhuma função, struct ou mecanismo executável aparece nos trechos (nenhum arquivo de código encontrado) — `README.md` · `README.md`
✗ A skill de triagem é documento de instruções, não implementação de funcionalidade — `skills/triage/SKILL.md` · `SKILL.md`

### estevanhernandez-stack-ed/thesis-engine — descartar

- Código: 25 arquivos, 10 KB; linguagens: py 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — no máximo a ideia genérica de validar SKILL.md/frontmatter, que o item 32.9 já cobre com assinatura e integridade mais fortes.
- Já no plano: 32.9, 35.4, 37.12 (skills completas) já cobrem integridade e carregamento de skills

✓ Script que empacota arquivos em .plugin com regras do marketplace Cowork (barras normais, sem pasta raiz, exclusões) — `scripts/build-cowork-plugin.py` · `build`
✓ Validador estático de plugin que analisa frontmatter YAML de SKILL.md e comandos e detecta sombreamento de comando — `scripts/check-plugin.js` · `parseFrontmatter`
✓ Regra de sombreamento: comando com mesmo nome de skill precisa apontar para ${CLAUDE_PLUGIN_ROOT}/skills/ — `scripts/check-plugin.js` · `checkScalar`
✓ Empacotamento de skill como zip renomeado para .skill para instalar no Claude Desktop/VS Code — `plugins/thesis-engine/skills/thesis-engine/scripts/package_skill.py` · `package`
✓ CI que roda o validador de plugin — `.github/workflows/check.yml` · `check`
✓ Documento de spec/escopo, sem código funcional por trás — `docs/spec.md` · `spec`
✗ Plugin de tese definido apenas como comandos markdown (run, write, blog, discover) e SKILL.md — `plugins/thesis-engine/.claude-plugin/plugin.json` · `plugin.json`

### fabio-rovai/open-ontologies — descartar

- Código: 2976 arquivos, 574 KB; linguagens: py 152 arq., rs 119 arq., sh 33 arq., ts 31 arq., tsx 17 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Muito tangencial: o padrão de perfil/filtro de ferramentas MCP (toolfilter) tangencia 34.21 e o embed ONNX local tangencia 22.1, mas ambos já estão cobertos por outras referências; o núcleo (razão OWL, SHACL, provas formais) não serve ao produto.
- Já no plano: 34.21 (índice de ferramentas por nome/esquema sob demanda), 22.1 (embeddings ONNX locais), 27.1-27.2 (servidor MCP)

✓ Store RDF em memória/persistente sobre Oxigraph com escopo de leitura tipado e ledger de truth maintenance para derivar e retirar inferências — `src/graph.rs` · `GraphStore`
✓ Servidor MCP (rmcp) via stdio/HTTP com roteador de ferramentas e prompts, registros de ontologia e vecstore por sessão — `src/server.rs` · `OpenOntologiesServer`
✓ Filtro de superfície de ferramentas MCP por perfil nomeado (authoring, validation, reasoning...) e ferramentas gated por Cargo feature — `src/server.rs` · `tool_surface`
✓ Razor CLI com subcomandos init/serve/serve-http e configuração TOML extensa (cache, storage, embeddings, reasoner) — `src/main.rs` · `Commands`
✓ Knobs de runtime espelhados de Config em globais atômicas para limites do reasoner e timeouts — `src/runtime.rs` · `init_from_config`
✓ Embeddings locais ONNX (MiniLM) com fingerprint de configuração e HNSW opcional — `src/server.rs` · `shared_embeddings`
✓ Fronteira de certificados traduzida de Rust para Lean via Aeneas/Charon, com mutação de prova Dafny obrigatória — `aeneas/run.sh` · `AENEAS_TAG`
✓ Módulos proprietários como claimcheck, vecstore, hnsw_index e mcp_handshake atrás de Cargo features — `src/lib.rs` · `vecstore`

### farjmand/code-architecture-review — descartar

- Código: 8 arquivos, 3 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script bash que gera snapshot da estrutura do projeto usando `tree` com exclusões (node_modules, target, vendor) e fallback com `find`/`awk` — `skills/code-architecture-review/scripts/scan_structure.sh` · `scan_structure.sh`
✓ Procura arquivos de dependência/configuração (Cargo.toml, go.mod, pom.xml, package.json, etc.) até profundidade 3 — `skills/code-architecture-review/scripts/scan_structure.sh` · `DEPENDENCY / CONFIG FILES`
✓ Conta arquivos por tipo e lista os 15 maiores arquivos de código como candidatos a 'God files' via `wc -l` — `skills/code-architecture-review/scripts/scan_structure.sh` · `LARGEST FILES (potential God files)`
✓ Verificação de imports circulares delegada a ferramenta externa `madge`, só para JS/TS, e apenas se estiver instalada — `skills/code-architecture-review/scripts/scan_structure.sh` · `madge --circular`
✓ Calcula razão teste/fonte contando arquivos .test/.spec contra arquivos de código (não inclui *.rs na razão) — `skills/code-architecture-review/scripts/scan_structure.sh` · `Test/source ratio`
✗ Empacotado como plugin do Claude com manifest .claude-plugin/plugin.json e SKILL.md com referências em Markdown — `skills/code-architecture-review/SKILL.md` · `SKILL.md`

### feedox/alt-gpt — descartar

- Código: 76 arquivos, 18 KB; linguagens: ts 21 arq., vue 9 arq., js 2 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Janela de chat em Vue que chama streaming de completions do OpenAI com callback onDelta — `src/components/chat-window.vue` · `createChatCompletionStream`
✓ Fluxo de 'smart completion' que seleciona plugins por intenção e executa chamadas com eventos por passo — `src/components/chat-window.vue` · `performSmartCompletion`
✓ Persistência local das mensagens da conversa via ProxyCache chaveado por botId — `src/components/chat-window.vue` · `ProxyCache`
✓ Replay de conversa: trunca mensagens após um ponto e reenvia a última mensagem do usuário — `src/components/chat-window.vue` · `replay`
✓ API em Express/Cloud Functions com rotas /plugins, /fetcher e /foo, esta última apenas para teste — `functions/src/index.ts` · `getExpress`
✓ Ponto de entrada do frontend é scaffold que só imprime 'Hello World!' e retorna true — `src/scripts/ts/Main.ts` · `Program`
✗ Página principal é placeholder com apenas 'Hello' e dados vazios — `src/views/main.vue` · `App`

### felores/perplexity-sonar-mcp — descartar

- Código: 13 arquivos, 18 KB; linguagens: ts 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F27 (27.1 núcleo MCP compartilhado, 27.2 transporte stdio, 27.5 recursos e prompts, 37.16 cliente MCP completo) já cobre tudo que este repositório faria

✓ Registra uma única ferramenta MCP 'perplexity-chat' com esquema Zod que repassa parâmetros (modelo, mensagens, filtros de busca) para a API do Perplexity — `src/index.ts` · `perplexity-chat`
✓ Implementação da ferramenta: faz fetch para https://api.perplexity.ai/chat/completions com chave via variável de ambiente PERPLEXITY_API_KEY e retorna texto ou erro — `src/perplexity.ts` · `perplexityChat`
✓ Valida e formata a resposta do Sonar (choices e citations) em markdown ou JSON cru usando esquema Zod — `src/perplexity.ts` · `perplexityResponseSchema`
✓ Suporta transporte stdio (Claude Desktop/inspector) e SSE via Express com sessões por sessionId — `src/index.ts` · `startServer`
✓ Tratamento manual de sinais SIGINT/SIGTERM, uncaughtException e keepalive de stdin para não encerrar o processo do servidor MCP — `src/index.ts` · `createLogger`
✓ Script de validação que sobe o servidor compilado, envia listTools por stdin e confere a resposta em até 5 segundos — `scripts/validate-server.ts` · `listToolsMessage`
✓ Esquema de entrada da ferramenta exportado e reutilizado entre o registro e o cliente de exemplo — `src/perplexity.ts` · `perplexityChatInputSchema`

### findemdev/findem-studio-claude-plugin — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada — não há mecanismo implementado para reaproveitar; no máximo texto de roteamento de skill, que o plano já cobre (37.12).
- Já no plano: 37.12, 32.9

✗ Árvore contém apenas 9 arquivos, todos Markdown ou JSON, nenhum arquivo de código em nenhuma linguagem — `ANTHROPIC_SUBMISSION.md` · `(nenhum símbolo de código; arquivo é documentação de submissão)`
✗ Plugin é apenas declaração de marketplace, sem implementação — `plugins/findem-studio/.claude-plugin/plugin.json` · `plugin.json (somente metadados, sem funções)`
✗ Configuração MCP é só apontamento de servidor, não código — `plugins/findem-studio/.mcp.json` · `(configuração JSON, sem símbolos)`
✗ Único conteúdo técnico é uma skill em texto instrucional — `plugins/findem-studio/skills/findem-routing/SKILL.md` · `(Markdown, sem funções/structs)`
✗ Resumo confirma 'Tamanho: 0 KB' e 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' — `README.md` · `(sem símbolos; arquivo é documentação)`

### flexcompute/plugin-marketplace — descartar

- Código: 205 arquivos, 36 KB; linguagens: py 1 arq., ps1 1 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: sim: 37.12 (skills completas), 35.4 (assinatura de plugins/skills), 32.9 (integridade de plugins, skills e MCP por SHA-256 + OSV) e o F38 já cobre rodadas de skills

✓ Instalador PowerShell que detecta clientes de IA instalados e configura plugins via CLI de cada cliente — `install.ps1` · `Get-ClientPluginState`
✓ Instalador bash espelhado, que instala uv/uvx e registra o marketplace nos clientes — `install.sh` · `client_plugin_state`
✓ Guard de PreToolUse em Python que intercepta comandos Bash e corrige modelos que digitam nome de ferramenta MCP como comando de shell — `claude-code/tidy3d/hooks/tidy3d-tool-guard.py` · `verdict`
✓ Função que remove heredocs, comentários e argumentos entre aspas antes de decidir se o texto é execução real — `claude-code/tidy3d/hooks/tidy3d-tool-guard.py` · `executable_text`
✓ Verificação de que o comando MCP tidy3d-mcp inicia corretamente via uvx antes de configurar o cliente — `install.sh` · `check_tidy3d_mcp`
✗ Cada plugin/skill é documentado apenas em Markdown, sem implementação de código no repositório — `claude-code/tidy3d/skills/flexagent/SKILL.md` · `SKILL.md (arquivo só de documentação, sem símbolos executáveis)`

### fmmmlee/gw2-addon-manager — descartar

- Código: 280 arquivos, 29 KB; linguagens: cs 30 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicação WPF de desktop para instalar/atualizar addons do Guild Wars 2, com tratamento global de exceções e log em arquivo — `application/GW2 Addon Manager/App/App.xaml.cs` · `AppDispatcherUnhandledException`
✓ Atualizador separado que extrai um zip de atualização após esperar o app principal fechar — `application/UOAOM Updater/Program.cs` · `ZipArchive`
✓ Leitura de metadados de addons a partir de YAML para decidir o que instalar — `application/GW2 Addon Manager/Backend/Addons/AddonYamlReader.cs` · `AddonYamlReader`
✓ Lista aprovada de addons controlando o que pode ser instalado — `application/GW2 Addon Manager/Backend/Addons/ApprovedList.cs` · `ApprovedList`
✓ Atualização automática do próprio aplicativo — `application/GW2 Addon Manager/Backend/Configuration/SelfUpdate.cs` · `SelfUpdate`
✓ Gerenciamento de plugins instalados no diretório do jogo — `application/GW2 Addon Manager/Backend/Configuration/PluginManagement.cs` · `PluginManagement`
✓ Localização de strings da interface em cinco idiomas — `application/Localization/StaticText.Designer.cs` · `StaticText`

### foogunlana/oya-plugin — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore contém apenas .md, .json e templates; nenhuma linguagem de programação registrada (bytes de código: nenhuma) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Repositório é um plugin de skill 'oya' para Claude com templates de documentos (diário/semanal), não software executável — `skills/oya/SKILL.md` · `SKILL.md`
✗ Assets são templates de documentos para o usuário preencher, sem lógica — `skills/oya/assets/templates/daily.md` · `daily.md`
✗ Documentação de publicação/submissão, indicando material de marketplace e não de engenharia — `PUBLISHING.md` · `PUBLISHING.md`
✗ Referências de branding e configuração em texto, sem implementação — `skills/oya/references/branding.md` · `branding.md`
✗ Sem arquivo de licença detectado no resumo — `README.md` · `README.md`

### forcedotcom/informatica-claude-plugins — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore tem 12 arquivos, todos .md ou de configuração, e nenhuma linguagem de programação com bytes de código — `README.md` · `informatica-for-claude-platform`
✓ Não há arquivo de código-fonte em lugar nenhum da árvore; o resumo declara 'nenhum arquivo de código encontrado' — `CLAUDE.md` · `CLAUDE.md`
✓ O único conteúdo de plugin é um manifesto JSON de plugin Claude, sem lógica — `informatica-for-claude-platform/.claude-plugin/plugin.json` · `plugin`
✓ Configuração de servidores MCP declarativa, sem implementação de servidor/cliente — `informatica-for-claude-platform/.mcp.json` · `mcpServers`
✗ Skill em Markdown puro para descoberta de catálogo/dados, sem código executável — `informatica-for-claude-platform/skills/catalog-and-data-discovery/SKILL.md` · `SKILL.md`
✗ Arquivos de governança de repositório apenas (segurança, contribuição, código de conduta), sem mecanismo técnico — `SECURITY.md` · `SECURITY.md`

### fuckuwurst/sandbox-yfinance-skill — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório tem apenas 7 arquivos, todos Markdown/JSON de metadados, com zero bytes de código em qualquer linguagem — `.claude-plugin/plugin.json` · `plugin.json`
✗ A 'skill' é definida só por um documento de instruções em Markdown, sem implementação executável — `sandbox-yfinance/SKILL.md` · `SKILL.md`
✗ Há um arquivo de referência com tickers, conteúdo estático documental — `sandbox-yfinance/references/tickers.md` · `tickers.md`
✗ Setup descrito como tutorial em Markdown, sem scripts ou código — `sandbox-yfinance/setup/SETUP.md` · `SETUP.md`
✗ Licença MIT declarada no repositório — `LICENSE` · `LICENSE`
✗ Página de privacidade em Markdown, sem lógica associada — `PRIVACY.md` · `PRIVACY.md`
✗ O README descreve o plugin, mas nenhuma árvore contém funções, structs ou módulos executáveis — `README.md` · `README.md`

### garg-aayush/cv-skills — descartar

- Código: 28 arquivos, 106 KB; linguagens: py 7 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Scripts CLI Python reais de processamento de imagem via Pillow/OpenCV com subcomandos argparse — `skills/color-adjust/scripts/color_adjustment.py` · `cmd_tone`
✓ Detecção de bordas, limiarização e morfologia com OpenCV — `skills/edges-masks/scripts/segment_morphology.py` · `cmd_canny`
✓ Composição alfa, blend e marca d'água em imagens — `skills/image-combine/scripts/compositing_blending.py` · `cmd_watermark`
✓ Filtros de blur, bilateral, sharpen e denoise — `skills/image-filters/scripts/filters_enhancement.py` · `cmd_denoise`
✓ Conversão de formato, EXIF, alpha e suporte HEIC opcional — `skills/image-format/scripts/format_io.py` · `cmd_convert`
✓ Hooks PreToolUse que negam execução se renderizador SVG (resvg/cairosvg) ou uv estiverem ausentes — `scripts/check-svg-renderer.sh` · `permissionDecision`
✗ Empacotado como plugin do Claude Code com marketplace e hooks — `.claude-plugin/plugin.json` · `plugin.json`

### geoff-lew/numeric-toolkit — descartar

- Código: 125 arquivos, 211 KB; linguagens: py 22 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Diagnóstico do checklist de fechamento: parseia TSV/CSV do Numeric, calcula janela do close em dias úteis e gera achados com severidade — `skills/close-checklist-diagnostic/run_diagnostic.py` · `parse_tasks`
✓ Constrói workbook Excel de AR/AP aging com aging FIFO por contraparte e reconciliação com saldo do GL — `skills/ar-ap-aging/scripts/build.py` · `fifo_age`
✓ Exporta evidências de auditoria para Excel, incluindo log de atividades e notas de revisão, a partir de JSONs extraídos — `skills/audit-evidence-export/scripts/build_workbook.py` · `build_activity_log`
✓ Agrega linhas de transação por fornecedor/cliente/departamento/classe e mês para suportar explicação de fluxo — `skills/automatically-draft-flux-explanations/scripts/aggregate_txn_by_dimension.py` · `top_n`
✓ Converte planilhas de checklist (FloQast/BlackLine) para import no Numeric com detecção automática de colunas por sinônimos — `skills/checklist-to-numeric/scripts/convert.py` · `detect_columns`
✓ Calcula métricas de retrospectiva do close (turnaround, handoff, reaberturas, back-loading) a partir de tasks.json e events.json — `skills/close-retro/scripts/compute_metrics.py` · `compute`
✓ Estrutura de skills para Claude (SKILL.md + agentes em Markdown) sem nenhum código Rust no repositório — `skills/accounting-skill-builder/SKILL.md` · `SKILL.md`

### govtribe/claude-plugin — descartar

- Código: 158 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Licença Apache-2.0 em arquivo — `LICENSE` · `LICENSE`
✗ O resumo informa bytes de código nenhuma e nenhum arquivo de código central encontrado: é um pacote de skills em Markdown para plugin do Claude — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills de domínio de contratos federais dos EUA (capture, docs, pricing, proposal), irrelevantes para o zylos — `skills/govtribe-capture-workflows/SKILL.md` · `SKILL.md`
✗ Eval de gate com graders apenas em Markdown (outcome.md, skill-fired.md), sem harness de código — `evals/capture-gate/graders/outcome.md` · `outcome.md`
✗ Marketplace de plugins declarativo em JSON, não código — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Workflows de GitHub para validação, não lógica do produto — `.github/workflows/validate.yml` · `validate.yml`
✗ Configuração MCP declarativa apontando para serviço externo, sem implementação de servidor/cliente MCP — `.mcp.json` · `.mcp.json`
✗ Templates de documentos de proposta em Markdown, não ferramentas executáveis — `skills/govtribe-file-templates/references/proposal-response.md` · `proposal-response.md`

### grafana/ai-marketplace — descartar

- Código: 46 arquivos, 38 KB; linguagens: mjs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A ideia de declarar um plugin uma vez e gerar manifestos por plataforma poderia inspirar o item 32.9 (integridade de plugins/skills/MCP), mas o zylos já planeja distribuição assinada e o código é um gerador Node de JSON, sem lógica de agente. Nada de código para reaproveitar.
- Já no plano: 32.9 (integridade de plugins/skills/MCP com SHA-256), 37.12/37.13 (skills e subagentes declarados em arquivo), 35.4 (assinatura de plugins e skills)

✓ Gera manifestos de plugin por plataforma (Claude, Cursor, Kiro, Grok, Codex, Antigravity) a partir de um único arquivo-fonte JSON — `scripts/generate.mjs` · `generatedFiles`
✓ Valida que cada servidor MCP é declarado uma vez e cada plataforma adiciona seu próprio campo de transporte — `scripts/generate.mjs` · `typedMcpServers`
✓ Gera a configuração MCP do Antigravity com variáveis userConfig que pedem segredos na instalação e guardam no keychain do SO — `scripts/generate.mjs` · `antigravityMcpConfig`
✓ Valida o manifesto do marketplace: nomes kebab-case, dono, plugins não vazio, pluginRoot seguro e paths referenciados existentes — `scripts/validate-template.mjs` · `validateFormat`
✓ Valida frontmatter YAML de skills, agents, commands e rules dentro de cada plugin — `scripts/validate-template.mjs` · `validateComponentFrontmatter`
✓ Verifica consistência entre os marketplaces cursor-plugin e claude-plugin (versão e lista de plugins) — `scripts/validate-template.mjs` · `validateDualFormatConsistency`
✓ Flag --check falha em CI quando um arquivo gerado está desatualizado em vez de reescrever — `scripts/generate.mjs` · `check`
✓ Conteúdo dos plugins é só documentação (SKILL.md, README, steering) apontando para servidores MCP da Grafana, sem implementação — `plugins/grafana-mcp/mcp.json` · `mcpServers`

### haunchen/n8n-skills — descartar

- Código: 129 arquivos, 34 KB; linguagens: ts 49 arq., js 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada diretamente; talvez a ideia de gerar documentação de ferramentas a partir de metadados inspire itens como 34.8 (skill gerada de --help), mas o código em si é específico do n8n e em TypeScript.
- Já no plano: 34.8 e 37.12 (skills) já cobrem a geração/estrutura de skills no zylos de forma própria

✓ Orquestra coleta de nós de npm e API do n8n.io e geração de skills; a função quickBuild nem roda — lança erro e manda usar CLI — `src/index.ts` · `quickBuild`
✓ Coleta templates do n8n.io com retry e calcula estatísticas de uso de nós — `src/collectors/api-collector.ts` · `ApiCollector`
✓ Constrói matriz de compatibilidade de conexões entre nós com pontuação heurística — `src/analyzers/compatibility-analyzer.ts` · `CompatibilityAnalyzer`
✓ Analisa workflow do n8n e gera descrição estruturada em Markdown (tabela de nós, conexões, resumo) — `src/analyzers/workflow-analyzer.ts` · `WorkflowAnalyzer`
✓ Exporta apenas coletores, parsers, organizadores e geradores — nenhum runtime de agente ou execução — `src/collectors/index.ts` · `CommunityCollector`
✓ SkillGenerator produz arquivos Markdown de conhecimento, não código executável — `src/generators/index.ts` · `SkillGenerator`
✓ Prioriza nós por frequência/uso em níveis (PriorityTier) — `src/organizers/index.ts` · `PriorityRanker`

### heygen-com/hyperframes — descartar

- Código: 11267 arquivos, 101 KB; linguagens: ts 2537 arq., tsx 299 arq., mjs 268 arq., js 55 arq., sh 13 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Node com dezenas de comandos lazy-loaded para criar, renderizar e inspecionar composições de vídeo em HTML (init, render, capture, transcribe, tts, lambda, cloudrun), nada de orquestração de agentes — `packages/cli/src/cli.ts` · `commandLoaders`
✓ Engine de renderização captura frames de página web via Chrome/CDP e codifica vídeo com FFmpeg, incluindo paralelismo e pool de navegadores — pipeline de mídia, não de agentes — `packages/engine/src/index.ts` · `executeParallelCapture`
✓ Adaptador AWS Lambda para renderização distribuída com Step Functions, S3 e CDK (plan/renderChunk/assemble) — `packages/aws-lambda/src/index.ts` · `renderToLambda`
✓ Adaptador GCP Cloud Run com handler HTTP (Hono) para os mesmos primitivos de render distribuído — `packages/gcp-cloud-run/src/server.ts` · `dispatch`
✓ Skills do repositório são artes de animação/legendas para vídeo (overlay de legendas, vídeo de changelog, doutrina de motion), conteúdo estático + scripts mjs de apoio, não skills de agente — `.claude/skills/changelog-video/SKILL.md` · `align-captions`
✓ Servidor HTTP de inspeção restringido a loopback para inspecionar componentes/timeline da composição — depuração de UI de vídeo — `packages/inspector/src/server.ts` · `createInspectorServer`
✓ Core exporta tipos de timeline/ composição de vídeo, parsers GSAP e color grading (LUTs, tone mapping HDR) — `packages/core/src/index.ts` · `parseCubeLut`

### hunter-io/claude-plugin — descartar

- Código: 21 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (F33/F38 tratam de skills próprias e de terceiros, mas aqui não há implementação a aproveitar)

✗ Repositório sem bytes de código em nenhuma linguagem; o resumo lista 'Linguagens (bytes de código): nenhuma' e nenhum arquivo central com trecho — `README.md` · `(nenhum símbolo — não há código no repositório)`
✗ É um plugin do Claude Code publicado via marketplace, definido apenas por JSON de manifesto — `.claude-plugin/marketplace.json` · `(sem código)`
✗ Contém também manifesto para o Codex (plugin do Claude Plugin para Codex) — `.codex-plugin/plugin.json` · `(sem código)`
✗ Configura um servidor MCP externo do serviço Hunter — `.mcp.json` · `(sem código)`
✗ As 14 'skills' são só documentos Markdown de uso da API do Hunter (email-finder, enrichment, prospecting, push-to-crm etc.) — `skills/email-finder/SKILL.md` · `(sem código)`
✗ Manifesto do servidor incluído na raiz, sem implementação local — `server.json` · `(sem código)`

### company/devops-plugin — indisponível

repositório inexistente ou privado

### company/enterprise-plugin — indisponível

repositório inexistente ou privado

### darko893/haunt-mcp-server — indisponível

repositório inexistente ou privado

### eversince-ai/plugin — indisponível

repositório inexistente ou privado

### example/code-quality-plugin — indisponível

repositório inexistente ou privado
