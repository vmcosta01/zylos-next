# Catálogo — lote 081

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 6 · descartar 43 · indisponível 1 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [digicatalyst-systems/dep-diff-mcp](https://github.com/digicatalyst-systems/dep-diff-mcp) | garimpar | Servidor MCP real e testado em TypeScript que analisa riscos de atualização de dependências (OSV, release notes, semver); mecanismo útil como ferramenta MCP externa, mas não cobre nada que o plano já não tenha |
| 2 | [epicsagas/llm-transpile](https://github.com/epicsagas/llm-transpile) | garimpar | Código Rust real e testado de transpilação de documentos para formato econômico em tokens (IR + compressão adaptativa por orçamento + streaming) que complementa o fatiamento do RAG, mas não cobre mecanismo do plano inteiro. |
| 3 | [farshidghyasi/spec-engine](https://github.com/farshidghyasi/spec-engine) | garimpar | Mecanismo real e bem engenhado de orquestração determinística de agentes (estado em JSON, ondas topológicas, worktrees, portões de qualidade), mas é um plugin do Claude Code em shell/Python — serviu de inspiração para os itens 37.x, não como código Rust reaproveitável. |
| 4 | [ferrumox/rabbit](https://github.com/ferrumox/rabbit) | garimpar | Motor de inferência local real em Rust (sem dependência de GPU/servidor externo) com servidor OpenAI-compatível e cache de experts em disco — código sério e testado, mas cobre área que o plano só ataca via provedores existentes. |
| 5 | [ggerganov/llama.cpp](https://github.com/ggerganov/llama.cpp) | garimpar | Motor de inferência C++ real e maduro, mas fora do escopo de assimilar código; vale garimpar mecanismos pontuais (gramática para JSON schema, parsers de tool call, modo router do servidor) já que o plano só o trata como provedor local. |
| 6 | [google/minja](https://github.com/google/minja) | garimpar | Motor Jinja completo em C++ header-only com detecção de capacidades de chat templates e polyfills para modelos sem suporte a ferramentas — mecanismo concreto e reaproveitável para o gateway de modelos do zylos. |
| 7 | [ddtraveller/lesson-builder](https://github.com/ddtraveller/lesson-builder) | descartar | Gerador de aulas de inglês em Python com scripts de validação de HTML e geração de imagens; nada reaproveitável para os mecanismos Rust do zylos. |
| 8 | [debug-js/debug](https://github.com/debug-js/debug) | descartar | Biblioteca JS de log por namespace (o utilitário `debug`), sem qualquer relação com agentes de IA, inferência ou modelos; nada reaproveitável para o zylos. |
| 9 | [decrystal/mineru-claude-plugin](https://github.com/decrystal/mineru-claude-plugin) | descartar | Não há nenhum código real: só arquivos de manifesto/JSON e docs de skill para um plugin externo (MinerU) com 0 bytes de código, sem licença. |
| 10 | [devinat1/learning-toolkit](https://github.com/devinat1/learning-toolkit) | descartar | Repositório sem nenhum código real: apenas arquivos Markdown (comandos/skills para o Claude) e um plugin.json; é conteúdo didático, não mecanismo reaproveitável. |
| 11 | [dmlc/tvm](https://github.com/dmlc/tvm) | descartar | Compilador de ML (C++/Python) para gerar e executar kernels de inferência; nada relacionado ao escopo de agentes do zylos em Rust. |
| 12 | [dnakode/vbnet-lsp-claude-plugin](https://github.com/dnakode/vbnet-lsp-claude-plugin) | descartar | Não há nenhum código real: só 4 arquivos de metadados/documentação (plugin.json, CI, LICENSE, README) e nenhum byte de código. |
| 13 | [docpler/docpler-claude-plugin](https://github.com/docpler/docpler-claude-plugin) | descartar | Sem código real: é apenas um instalador bash que baixa um binário pré-compilado ('docpler') de releases do GitHub, sem nenhuma lógica de inferência/modelos própria. |
| 14 | [domdomegg/airtable-mcp-server](https://github.com/domdomegg/airtable-mcp-server) | descartar | Servidor MCP específico do Airtable em TypeScript, sem mecanismo genérico reaproveitável pelo zylos. |
| 15 | [dongwonjo/fastkv](https://github.com/dongwonjo/fastkv) | descartar | É um repositório de pesquisa acadêmica em Python/PyTorch sobre compressão de KV cache (FastKV) com baselines e datasets LongBench/RULER, sem qualquer mecanismo reaproveitável ao gateway Rust do zylos. |
| 16 | [drumih/turbo-fieldfare](https://github.com/drumih/turbo-fieldfare) | descartar | Motor de inferência Gemma em Swift/Metal para Apple Silicon (macOS/iOS), sem qualquer Rust e incompatível com a pilha multiplataforma do zylos. |
| 17 | [dusty-nv/jetson-containers](https://github.com/dusty-nv/jetson-containers) | descartar | É um repositório de Dockerfiles e scripts de build/empacotamento de modelos para Jetson (Python/Bash), sem mecanismo reaproveitável em Rust para os domínios do zylos. |
| 18 | [dyad-sh/dyad](https://github.com/dyad-sh/dyad) | descartar | Código real, mas em TypeScript/Electron (não Rust), e os mecanismos concretos (consentimento MCP, permissões, i18n, checkpoints, diff de schema) já estão cobertos por itens do plano ou não se encaixam na stack do zylos. |
| 19 | [eclaire-labs/eclaire](https://github.com/eclaire-labs/eclaire) | descartar | Código real, mas é um assistente pessoal em TypeScript (segundo cérebro com notas/tarefas/fotos) cujos mecanismos de inferência, agente, MCP e skills já estão cobertos pelo plano e não são portáveis para o Rust do zylos. |
| 20 | [ekadetov/llm-wiki](https://github.com/ekadetov/llm-wiki) | descartar | Plugin de skill/prompts para Claude que gera wiki em Markdown; só há um shell script de instalação e um linter Python — nada reaproveitável em Rust para o zylos. |
| 21 | [endless-frontier/bigbang-v1](https://github.com/endless-frontier/bigbang-v1) | descartar | É um harness de avaliação em Python (BrowseComp/xbench/FrontierScience) para o modelo BigBang-v1, sem gateway, agentes, MCP, sandbox nem qualquer componente Rust reaproveitável ao zylos; o plano já cobre benchmarks com avaliação própria (22.6, 26.7, 30.10) e avaliador por LLM (32.3). |
| 22 | [enemyrr/mcp-server-pagespeed](https://github.com/enemyrr/mcp-server-pagespeed) | descartar | Servidor MCP trivial em TypeScript com uma única ferramenta que chama a API do Google PageSpeed via axios; mecanismo genérico que o plano já cobre e sem nada reaproveitável em Rust. |
| 23 | [epicgames/unreal-engine-skills-for-claude-code-plugin](https://github.com/epicgames/unreal-engine-skills-for-claude-code-plugin) | descartar | O único código real é um hook SessionStart em shell que injeta uma nota de contexto de projeto Unreal no Claude Code; sem motor, protocolo ou mecanismo reaproveitável, e o plano já cobre instruções de projeto, hooks e skills (37.2, 37.3, 37.12). |
| 24 | [eranshir/rehydrate](https://github.com/eranshir/rehydrate) | descartar | Código real e bem testado, mas é um conjunto de scripts Python de backup/restauração do $HOME no macOS (loja de objetos endereçada por SHA-256, GC estilo git); não tem relação com o zylos nem com a categoria antiga de inferência/modelos. |
| 25 | [evolvinglmms-lab/open-r1-multimodal](https://github.com/evolvinglmms-lab/open-r1-multimodal) | descartar | Fork do open-r1 da HuggingFace com scripts Python de treino SFT/GRPO multimodal (Qwen2-VL/Aria) via TRL/DeepSpeed/vLLM — infraestrutura de treino de modelos, sem nenhum mecanismo reaproveitável para um projeto Rust de agentes. |
| 26 | [ewolters/spc-tools](https://github.com/ewolters/spc-tools) | descartar | Não há código real: o único arquivo executável é um hook Python de 652 bytes que só instala pacotes pip de terceiros; o resto são SKILL.md e markdown de documentação. |
| 27 | [exo-explore/exo](https://github.com/exo-explore/exo) | descartar | Cluster distribuído de inferência de modelos (MLX/PyTorch) em Python/Swift, focado em servir LLMs e geração de imagens entre Macs; zylos consome modelos via provedores, não implementa inferência, e o plano já cobre provedores locais por integração (F28A), não rodando pesos. |
| 28 | [f/mcptools](https://github.com/f/mcptools) | descartar | CLI Go para inspecionar/chamar servidores MCP; já coberto pelo plano (F27, 34.21) e em linguagem errada para reaproveitar código. |
| 29 | [fanqingm/mm-eureka-v0](https://github.com/fanqingm/mm-eureka-v0) | descartar | Fork do open-r1 da Hugging Face para treinar modelos com GRPO/SFT em GPU (Python/Torch/vLLM); nada disso é código de agente ou infraestrutura reaproveitável pelo zylos em Rust. |
| 30 | [fareedkhan-dev/kimi-k3-in-c](https://github.com/fareedkhan-dev/kimi-k3-in-c) | descartar | Motor de inferência em C para o checkpoint Kimi K3 (cache de experts MoE em disco), código real e competente, mas fora do escopo do zylos, que consome provedores via gateway e não embute inferência. |
| 31 | [fazalmittu/finezip](https://github.com/fazalmittu/finezip) | descartar | Pesquisa de compressão de texto com LLM (LLMZip/FineZip) em Python; sem relação com agentes, gateway, ferramentas ou qualquer fase do plano do zylos. |
| 32 | [ferroit/solidskeleton](https://github.com/ferroit/solidskeleton) | descartar | Motor de CSG/tesselação 3D (SolidSKeleton) com pacotes Python/TypeScript — não há nada de inferência, agentes, gateway ou qualquer área do zylos; é um domínio totalmente alheio ao plano. |
| 33 | [ffuf/ffuf](https://github.com/ffuf/ffuf) | descartar | Fuzzer web de linha de comando em Go, sem relação com agentes de IA; nenhum mecanismo do plano é coberto ou superado por ele |
| 34 | [finaegis/defluff](https://github.com/finaegis/defluff) | descartar | Extensão de navegador/add-in em TypeScript para resumir e-mails e detectar mensagens escritas por IA; nada reaproveitável para o Rust do zylos e o plano já cobre provedores locais e detecção de conteúdo não confiável. |
| 35 | [frankbria/ralph-claude-code](https://github.com/frankbria/ralph-claude-code) | descartar | Loop bash/TS de orquestração do Claude Code (ralph loop, circuit breaker, sandboxes Docker/E2B) — mecanismo de laço com sessão externa que o plano já cobre de forma mais completa em Rust, sem componente reaproveitável novo. |
| 36 | [freecodexyz/free-code](https://github.com/freecodexyz/free-code) | descartar | É um snapshot compilado (output de bundler com sourcemaps inline e react-compiler runtime) do CLI do Claude Code em TypeScript, não um motor de inferência reaproveitável; sem licença e sem nada que o plano Rust do zylos não cubra. |
| 37 | [fstandhartinger/jevbench](https://github.com/fstandhartinger/jevbench) | descartar | Harness de benchmark em Python para medir acurácia/latência/custo de modelos de decisão tipados; é código real, mas de avaliação de modelos, não mecanismo de agente que o plano não cubra. |
| 38 | [gaodalie/dflash-langgraph](https://github.com/gaodalie/dflash-langgraph) | descartar | Código Python/PyTorch/MLX de decodificação especulativa (DFlash) e um grafo LangGraph de web scraping, sem licença e sem relação aproveitável com a stack Rust do zylos. |
| 39 | [geraldang702/vibeguard](https://github.com/geraldang702/vibeguard) | descartar | Um único script bash de scanner de segredos com grep para hooks do Claude Code; não é Rust e o plano já cobre segurança/egress de forma mais profunda. |
| 40 | [getsentry/plugin-claude](https://github.com/getsentry/plugin-claude) | descartar | Sem nenhum código real: 222 arquivos são apenas Markdown de skills/docs do Sentry, com 0 bytes de código em qualquer linguagem. |
| 41 | [gglucass/headroom-desktop](https://github.com/gglucass/headroom-desktop) | descartar | É um produto comercial fechado (proxy de compressão de tokens para Claude Code, com paywall/assinatura); os trechos mostram só o app React/Tauri de fachada e addons de terceiros, sem nenhum mecanismo reaproveitável para o zylos. |
| 42 | [ggml-org/llama.cpp](https://github.com/ggml-org/llama.cpp) | descartar | Motor de inferência em C++ completo e alheio ao zylos; o plano já o cobre apenas como provedor local (28.6), não como código a assimilar. |
| 43 | [ggml-org/llama.cpp-dev](https://github.com/ggml-org/llama.cpp-dev) | descartar | São apenas scripts de telemetria shell (medir tempos de compilação e contar TODOs do llama.cpp) sem relação com os domínios do zylos e sem licença. |
| 44 | [goba-ai-labs/moe-stream](https://github.com/goba-ai-labs/moe-stream) | descartar | Motor de inferência MoE próprio em Rust (GGUF, Metal/CUDA, streaming de SSD) — categoria antiga correta, mas é um runtime de LLM completo, não um componente que o plano do zylos precise reimplementar ou integrar. |
| 45 | [google/sentencepiece](https://github.com/google/sentencepiece) | descartar | Código C++ real e maduro de tokenização (BPE/unigram/normalizador NFKC), mas o zylos consome provedores via API e seu RAG usa embeddings ONNX; nada no plano pede treinar ou rodar tokenizadores locais. |
| 46 | [haandol/adr-writer](https://github.com/haandol/adr-writer) | descartar | Servidor MCP em TypeScript específico para escrever ADRs (documentação de decisões), sem mecanismo reaproveitável para agentes, execução, memória ou infraestrutura do zylos. |
| 47 | [haenara-shin/codex-hud](https://github.com/haenara-shin/codex-hud) | descartar | Plugin TypeScript para statusline/custos do Codex CLI no Claude Code, sem relação com agentes Rust do zylos além de telemetria de uso já coberta pelo plano. |
| 48 | [hauptsachenet/clickup-mcp](https://github.com/hauptsachenet/clickup-mcp) | descartar | Servidor MCP em TypeScript para a API do ClickUp: integração com serviço externo específico, sem mecanismo genérico que o zylos não já cubra. |
| 49 | [heejkoo/awesome-diffusion-models](https://github.com/heejkoo/awesome-diffusion-models) | descartar | É um catálogo de artigos/tutorial em Markdown/HTML, sem nenhum código de difusão ou inferência reaproveitável — apenas geradores de site estático com Jinja2 e scripts de conversão de README para JSON. |
| 50 | [google-deepmind/promptbreeder](https://github.com/google-deepmind/promptbreeder) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### digicatalyst-systems/dep-diff-mcp — garimpar

- Código: 35 arquivos, 48 KB; linguagens: ts 5 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência para uma ferramenta de análise de risco de atualização de dependências no laço do agente (recibos de revisão de PR, item 37.17, e quarentena de dependências 35.11): a lógica de classificação semver, consulta ao OSV por intervalo e extração de mudanças quebradoras de notas de release pode ser reimplementada em Rust como ferramenta nativa. Como é TypeScript, o zylos o consumiria como servidor MCP externo (37.16) ou reimplementaria a lógica; o mecanismo de ranking de risco por recommendationLevel é o reaproveitamento mais direto.
- Já no plano: 35.11 (quarentena de dependências novas no CI), 32.9 (integridade de plugins/skills/MCP com OSV), 37.17 (revisão de código sob pedido); análise de diff de dependências como ferramenta de agente não existe no plano

✓ Registra duas ferramentas MCP, analyze_package_change e analyze_packages_bulk, com esquemas de entrada/saída tipados por zod, e dois prompts registrados (review_dependabot_pr, explain_package_upgrade) — `src/index.ts` · `createMcpServer`
✓ Avalia vulnerabilidades do OSV por intervalo de versão manualmente, porque o OSV não enumera versões para o ecossistema GitHub Actions — `src/analyzer.ts` · `isVersionAffected`
✓ Seleciona CVEs corrigidos filtrando os que afetam a versão de origem e não afetam a de destino — `src/analyzer.ts` · `selectFixedCves`
✓ Extrai mudanças quebradoras de notas de release com regexes de verbos fortes e exclusão de bullets de chore/CI/docs — `src/analyzer.ts` · `STRONG_BULLET`
✓ Filtra releases do GitHub dentro do intervalo from->to, descartando pré-releases quando os extremos são estáveis — `src/analyzer.ts` · `filterReleasesInRange`
✓ Coleta até 5 páginas de releases com erro explícito para não fixar em cache negativo uma resposta com rate limit — `src/analyzer.ts` · `collectReleasePages`
✓ Classifica o upgrade em major/minor/patch/downgrade/unknown usando semver.coerce e semver.diff — `src/analyzer.ts` · `classifyBump`
✓ Serve transporte MCP streamable HTTP num Cloudflare Worker com server card em /.well-known/mcp/server-card.json e resolução de token por requisição — `src/worker.ts` · `resolveToken`

### epicsagas/llm-transpile — garimpar

- Código: 129 arquivos, 169 KB; linguagens: rs 14 arq., py 1 arq., ps1 1 arq., sh 1 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os módulos de IR, compressão adaptativa por orçamento e score de importância podem melhorar o fatiamento (F22.4) e alimentar a compactação de contexto (35.8/37.6) com compressão honesta medida por tokenizer real. A contagem dual de tokens e o portão de ROI também servem ao item 25.2 (eficiência de tokens). Não serve para gateway, sandbox, MCP ou coordenação.
- Já no plano: parcialmente: F22.4 (fatiamento por estrutura) e 35.8 (contexto em 3 camadas) cobrem o espaço; a compressão adaptativa medida por cl100k com portão de ROI é o detalhe novo

✓ Pipeline transpile() que parseia Markdown/HTML/texto para IR, comprime e rende no formato de ponte <D>/<H>/<B> com dicionário de símbolos PUA — `src/lib.rs` · `transpile`
✓ Compressor adaptativo em quatro estágios por uso do orçamento de tokens (stopwords, poda por importância, dedupe, trunca para primeira sentença) — `src/compressor.rs` · `AdaptiveCompressor`
✓ IR de documento com níveis de fidelidade (Lossless/Semantic/Compressed) e nós tipados (Header, Para com importance, Table, Code, List) — `src/ir.rs` · `FidelityLevel`
✓ Score heurístico de importância de parágrafo combinando posição (pirâmide invertida), tamanho e proximidade de cabeçalho — `src/parser.rs` · `calc_importance`
✓ Linearização de tabelas para formato token-eficiente (pares chave:valor até 5 linhas, senão colunas separadas por pipe) — `src/renderer.rs` · `linearize_table`
✓ Transpiler de streaming Tokio com chunks e contagem de tokens dual (heurística por script + tiktoken cl100k opcional via feature) — `src/stream.rs` · `StreamingTranspiler`
✓ Portão de ROI para internar termos no dicionário de símbolos: só quando economia de tokens líquida excede o overhead da entrada do dicionário — `src/lib.rs` · `auto_intern_frequent_terms`
✓ Suite de avaliação com datasets reais (HF docs, multilíngue, políticas) e relatório que admite inflação nas estimativas sem tiktoken — `eval/quality_bench.py` · `quality_bench`

### farshidghyasi/spec-engine — garimpar

- Código: 72 arquivos, 63 KB; linguagens: sh 11 arq., js 2 arq., py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Como referência de design para os itens 37.1 (fila de merge em lotes), 37.3 (ganchos do laço do agente), 34.2 (rastro/falha como teste de regressão) e 30.4 (teto de gasto por execução): as ideias de portões de fase, rollback com preservação de estado e orçamento de tokens por iteração valem. O código em si (bash/python/plugin do Claude Code) não entra no zylos em Rust.
- Já no plano: 37.1, 37.3, 37.4, 34.2, 32.8, 35.1 (parcialmente)

✓ Loop headless que roda um 'claude -p' por iteração, contabiliza tokens reais do JSON de saída e impõe teto de orçamento — `scripts/spec-loop.sh` · `CLAUDE_FLAGS`
✓ Rollback de segurança em falha: guarda HEAD antes da iteração e faz 'git reset --hard' preservando o state.json e o log de auditoria — `scripts/spec-loop.sh` · `HEAD_BEFORE`
✓ Estado determinístico fora do LLM: parse de tasks.md, ordenação topológica por algoritmo de Kahn com detecção de ciclo — `scripts/spec-state.py` · `compute_waves`
✓ Gravação de SHA-256 dos documentos requirements/design/tasks e verificação de integridade/drift contra o git — `scripts/spec-state.py` · `cmd_integrity`
✓ Portão de fase: recusa avançar se a fase atual é anterior à exigida — `scripts/spec-state.py` · `cmd_phase_gate`
✓ Ganchos PreToolUse/Stop do Claude Code que negam 'git commit' com estado pendente e recusam encerrar turno com lote inacabado — `scripts/hooks/commit-gate.sh` · `emit`
✓ Implementação paralela por tarefa em worktrees isolados, com fronteiras de arquivo e barreira entre grupos que conflitam — `workflows/wave.js` · `implPrompt`
✓ Detecção de estagnação: duas iterações sem mudança de código nem de estado encerram o loop — `scripts/spec-loop.sh` · `STALLS`

### ferrumox/rabbit — garimpar

- Código: 126 arquivos, 42 KB; linguagens: rs 67 arq., py 8 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE presentes))
- Serve ao zylos: Como provedor local opcional (F28A): um backend de inferência em Rust puro, sem instalar Ollama/llama.cpp, com API OpenAI-compatível que o gateway já sabe consumir, útil para Windows/destop (F19) e para o 34.17b (sugerir modelo local que cabe). O conversor de checkpoints FP8/INT4 e o cache de experts em disco são peças concretamente reaproveitáveis se o zylos quiser inferência local embutida; mas acoplar um motor inteiro de inferência é escopo novo que o plano hoje delega a provedores externos.
- Já no plano: 28A (provedores locais: Ollama, llama.cpp, vLLM) e 34.17b cobrem a mesma necessidade por outro caminho; um motor de inferência próprio não é coberto por nenhum item

✓ Servidor HTTP compatível com OpenAI (POST /v1/chat/completions, GET /v1/models, SSE streaming, chave de API com comparação em tempo constante) sobre tiny_http, single-thread — `src/server.rs` · `handle_chat_completions`
✓ CLI com três modos (prompt único, chat multi-turno com sessão persistente, servidor), incluindo flags de quantização e cache — `src/main.rs` · `run_chat`
✓ Cache de experts MoE com streaming de disco e mmap opcional, com métricas de hits/misses e tempo de I/O por passo — `src/main.rs` · `print_progress`
✓ Implementação própria da arquitetura Kimi Linear (KDA, atenção linear com porta por canal, híbrido 3:1 com MLA) com chat template e tokenizer — `src/kimi_linear/mod.rs` · `kda`
✓ Porta da arquitetura Qwen 3.8 MoE (GQA com RoPE parcial, Gated DeltaNet, 512 experts MXFP4 nativos) com nomes de tensores reais documentados — `src/qwen38/mod.rs` · `gdn`
✓ Conversor universal de checkpoints independente de arquitetura (classificação por padrão de nome, override de bits, FP8/NVFP4) — `src/convert/mod.rs` · `parse_bits_override`
✓ Estado de chat/KV persistido em arquivo com retomada de sessão (KvState::load/save) — `src/main.rs` · `KvState`
✓ Testes de verificação contra oráculos Python reais dos modelos (teacher forcing e fixtures de tokenizer) — `tests/teacher_forcing.rs` · `teacher_forcing`

### ggerganov/llama.cpp — garimpar

- Código: 4895 arquivos, 162 KB; linguagens: cpp 711 arq., ts 513 arq., svelte 457 arq., h 354 arq., py 199 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Não se assimila o motor (C++, enorme); serviria como provedor local no F28.6 (compatibilidade com o llama-server) e como referência para o item 37.10 (resposta com formato garantido via gramática/esquema) e para parsers robustos de tool call por família de modelo (28.3/28.4, modo sem ferramentas nativas).
- Já no plano: F28.6 (compatibilidade com o llama.cpp server), 28.3/28.4 (capacidades do modelo e modo sem ferramentas), 37.10 (formato garantido por esquema JSON)

✓ Tradutor de JSON Schema para gramática que permite amostragem restrita a um esquema, relevante para resposta em formato garantido — `common/json-schema-to-grammar.cpp` · `json-schema-to-grammar`
✓ Runtime Jinja completo (lexer, parser, AST executável) para aplicar templates de chat de modelos — `common/jinja/runtime.cpp` · `exec_statements`
✓ Parsers dedicados por família de modelo para extrair tool calls e raciocínio da saída do modelo — `common/parsers/qwen3-coder.cpp` · `parsers`
✓ Parser PEG reutilizável para extração estruturada da saída do modelo — `common/peg-parser.cpp` · `peg-parser`
✓ Servidor HTTP com rotas OpenAI, Anthropic (/v1/messages), embeddings, rerank, TTS e LoRA hotswap, funcionando como roteador quando não há modelo — `tools/server/server.cpp` · `server_register_routes`
✓ CLI com tratamento de sinal para interrupção limpa (Ctrl+C duplo, SIGTERM, SetConsoleCtrlHandler no Windows) — `tools/cli/cli.cpp` · `signal_handler`
✓ Parser automático de templates de chat com análise de dif para descobrir o formato do modelo — `common/chat-auto-parser-generator.cpp` · `chat-auto-parser`
✓ Cache de modelos do Hugging Face com download resumível — `common/hf-cache.cpp` · `hf-cache`

### google/minja — garimpar

- Código: 33 arquivos, 174 KB; linguagens: py 4 arq., hpp 2 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O gateway do zylos precisa formatar prompts corretamente para cada provedor/modelo, inclusive provedores locais (F28A) sem tool calling nativo. O mecanismo de detecção de capacidades (chat_template_caps) e os polyfills de ferramentas/system role dariam um caminho concreto para o item 28.4 (modo sem ferramentas nativas) e para validar templates no 28.6. A versão C++ é header-only MIT, mas o zylos é Rust — serviria mais como referência de algoritmo/porta do que como dependência direta.
- Já no plano: 28.4, 28.6 (parcialmente); não há item cobrindo renderização de chat templates

✓ Implementa um motor de templates Jinja completo em C++ header-only, com classe Value que imita semântica Python (arrays, objetos, callables, filtros) — `include/minja/minja.hpp` · `Value`
✓ Renderiza chat templates de modelos aplicando polyfills quando o template não suporta system role, tool calls ou tool responses (ex.: injeta prompt com lista de ferramentas em JSON e sintaxe de exemplo inferida) — `include/minja/chat-template.hpp` · `chat_template`
✓ Detecta capacidades do template por sondagem com needles (suporta tools, tool_calls paralelos, tool_call_id, content tipado, argumentos como objeto vs string) — `include/minja/chat-template.hpp` · `chat_template_caps`
✓ Inferência automática de exemplo de chamada de ferramenta comparando prefixo comum entre render com e sem tool_call (caso DeepSeek R1 com tags think tratado) — `include/minja/chat-template.hpp` · `try_raw_render`
✓ Versão Python da mesma detecção de capacidades e polyfills usada para gerar goldens de teste a partir de templates reais do Hugging Face — `scripts/fetch_templates_and_goldens.py` · `TemplateCaps`
✓ Gera tabela markdown de capacidades por modelo a partir de arquivos .caps.json produzidos nos testes — `scripts/analyze_capabilities.py` · `generate_markdown_table`
✗ Suite de testes C++ cobrindo sintaxe do template, polyfills, template real do Qwen3-Coder e fuzzing com fuzztest — `tests/test-fuzz.cpp` · `FUZZTEST_FUZZING_MODE`

### ddtraveller/lesson-builder — descartar

- Código: 56 arquivos, 71 KB; linguagens: py 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera imagens via API Replicate FLUX a partir de JSON/texto de prompts, com dry-run e download dos resultados — `generate_images.py` · `generate_image`
✓ Faz login manual no NotebookLM com Playwright, polling de cookies do Google e salvamento do storage_state — `notebooklm_login.py` · `has_google_session`
✓ Sonda de disponibilidade de backends (node, tavily, notebooklm, flux, heygen, remotion) retornando tuplas (bool, motivo) — `scripts/backend_probes.py` · `probe_heygen`
✓ Validador de veracidade de conteúdo que extrai itens do HTML gerado, amostra por taxas e confere via Tavily ou NotebookLM — `scripts/check_content.py` · `check_via_notebooklm`
✓ Verificador estrutural de questões de prova embutidas em questionBank JS (placeholders, índice correto, duplicatas) — `scripts/check_exams.py` · `find_issues`
✓ Verificador de links href/src que resolve refs locais e confere profundidade de caminhos relativos — `scripts/check_links.py` · `scan_file`
✗ Repositório centrado em templates/specs markdown e configs JSON de cursos TEFL, sem biblioteca ou serviço reutilizável — `SKILL.md` · `_extract_vocab_items`

### debug-js/debug — descartar

- Código: 13 arquivos, 24 KB; linguagens: js 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Faz detecção de ambiente (Electron renderer/nwjs vs Node) para escolher entre a implementação de browser e a de Node — `src/index.js` · `process.type`
✓ Fábrica de loggers com namespace, cache de habilitação e formatação por placeholders %o/%O/%j — `src/common.js` · `createDebug`
✓ Casamento de namespaces com curingas por backtracking linear — `src/common.js` · `matchesTemplate`
✓ Analisa string de namespaces (separada por vírgula, exclusões com '-') em listas de nomes e skips — `src/common.js` · `enable`
✓ Implementação Node que detecta TTY, aplica cores ANSI e lê opções de DEBUG_* do ambiente — `src/node.js` · `inspectOpts`
✓ Implementação de browser que persiste namespaces em localStorage e detecta suporte a cores via WebKit/Firefox — `src/browser.js` · `localstorage`
✓ Conjunto de testes de habilitação/desabilitação/extend de namespaces com mocha — `test.js` · `debug.disable`

### decrystal/mineru-claude-plugin — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém apenas 7 arquivos, todos manifestos JSON e Markdown, sem nenhum arquivo de código — `README.md` · `mineru-extract`
✗ Manifesto de plugin do Claude com metadados de marketplace, sem lógica — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de servidor MCP externo apontando para o serviço MinerU, não implementação — `.mcp.json` · `mcp.json`
✗ Definição de skill descritiva (SKILL.md) sem código executável — `skills/mineru-extract/SKILL.md` · `SKILL.md`
✗ Metadados de skill (clawhub.json/skill.json) sem corpo implementado — `skills/mineru-extract/skill.json` · `skill.json`
✗ Sem arquivo de licença e sem bytes de código em nenhuma linguagem — `.claude-plugin/marketplace.json` · `marketplace.json`

### devinat1/learning-toolkit — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É um pacote de prompts/skills didáticos para o Claude, sem código Rust ou mecanismo executável que o zylos pudesse aproveitar.
- Já no plano: não

✓ A árvore só tem arquivos .md, um LICENSE e um plugin.json; bytes de código por linguagem: nenhum — `README.md` · `plugin`
✓ Commands são documentos de tutorial, não código executável — `commands/socratic.md` · `socratic`
✓ Commands de chunking, syntax e understanding são instruções em Markdown — `commands/chunking.md` · `chunking`
✓ Skills são arquivos SKILL.md sem implementação — `skills/learn/SKILL.md` · `learn`
✓ Skill de verificação de prompt, apenas texto — `skills/prompt-check/SKILL.md` · `prompt-check`
✗ Configuração do plugin do Claude em JSON, único arquivo não-Markdown além da licença — `.claude-plugin/plugin.json` · `plugin.json`

### dmlc/tvm — descartar

- Código: 2270 arquivos, 155 KB; linguagens: py 637 arq., cc 428 arq., h 274 arq., sh 43 arq., java 38 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Utilitários de grafo de agendamento que constroem grafo de leitura e ordem topológica pós-DFS entre operações de tensor — `src/te/operation/graph.cc` · `CreateReadGraph`
✓ Operadores de indexação do grafo Relax com inferência de tipo para take e strided_slice — `src/relax/op/tensor/index.cc` · `InferTypeTake`
✓ Runtime WebAssembly em TypeScript que envolve memória WASM e acesso bruto a ponteiros — `web/src/memory.ts` · `Memory`
✓ Runtime JS de ~94 KB com FFI, WebGPU, cache de tensores e amostragem top-p para inferência no navegador — `web/src/runtime.ts` · `RuntimeContext`
✓ Servidor RPC C++ de linha de comando para execução remota em dispositivos (host/porta/tracker) — `apps/cpp_rpc/main.cc` · `RpcServerArgs`
✓ App Android de RPC em Java para executar o runtime em celulares — `apps/android_rpc/app/src/main/java/org/apache/tvm/tvmrpc/RPCActivity.java` · `RPCActivity`
✓ Cache de artefatos de modelo em IndexedDB/OPFS no navegador — `web/src/index.ts` · `ArtifactIndexedDBCache`

### dnakode/vbnet-lsp-claude-plugin — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Único artefato é um plugin do Claude, sem implementação — `.claude-plugin/plugin.json` · `plugin`
✗ A árvore tem apenas 4 arquivos e nenhum código em nenhuma linguagem — `.claude-plugin/plugin.json` · `plugin.json`
✗ CI presente mas sem código para construir ou testar — `.github/workflows/ci.yml` · `ci.yml`
✗ Documentação apenas em README, sem trechos de código extraídos — `README.md` · `README.md`
✗ Licença MIT declarada na raiz — `LICENSE` · `LICENSE`

### docpler/docpler-claude-plugin — descartar

- Código: 7 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: LICENSE: Elastic License 2.0  (modelo: Elastic License 2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de instalação que baixa binário da release mais recente via API do GitHub em vez de conter código de modelo/inferência — `scripts/install.sh` · `REPO`
✓ Respeita CLAUDE_PLUGIN_ROOT e pula a instalação se o binário já existe — `scripts/install.sh` · `BIN_DIR`
✓ Suporta apenas três alvos de plataforma (Linux x86_64 e dois Darwin), sem Windows — `scripts/install.sh` · `TARGET`
✗ Binário vazio (só .gitkeep); a funcionalidade real mora em outro repositório fechado — `bin/.gitkeep` · `.gitkeep`
✗ Empacotado apenas como plugin/marketplace do Claude Code, sem código fonte do docpler em si — `.claude-plugin/plugin.json` · `plugin.json`
✗ Único conteúdo visível é um 'skill' de conversão HWP (documentação, não implementação) — `skills/hwp-convert/SKILL.md` · `SKILL.md`

### domdomegg/airtable-mcp-server — descartar

- Código: 45 arquivos, 41 KB; linguagens: ts 25 arq., sh 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cria servidor MCP com registro de 16 ferramentas via função registerAll sobre o SDK oficial — `src/index.ts` · `createServer`
✓ Suporta transporte stdio e HTTP stateless (servidor e transporte novos por requisição para evitar colisão de JSON-RPC) — `src/main.ts` · `setupSignalHandlers`
✓ Serviço com CRUD completo de registros, tabelas e campos da API do Airtable com paginação por offset — `src/airtableService.ts` · `AirtableService`
✓ Busca constrói fórmula OR(FIND(...)) escapando aspas para evitar injeção de fórmula — `src/airtableService.ts` · `searchRecords`
✓ Valida respostas da API com esquemas Zod antes de retornar — `src/types.ts` · `FieldSchema`
✓ Ferramentas MCP com esquemas de entrada/saída tipados e anotações readOnlyHint/destructiveHint — `src/tools/create-comment.ts` · `registerCreateComment`
✓ Enriquecimento de erros da API com sugestões de diagnóstico do token — `src/enhanceAirtableError.ts` · `enhanceAirtableError`

### dongwonjo/fastkv — descartar

- Código: 165 arquivos, 79 KB; linguagens: py 31 arq., sh 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Aplica monkeypatch sobre transformers para trocar o forward de Llama/Mistral por variantes de compressão de KV cache — `baselines/monkeypatch.py` · `replace_llama`
✓ Implementa o método FastKV como atenção customizada com compressão — `baselines/fastkv/llama_model.py` · `LlamaFastKVAttention`
✓ Configura window_size, kernel_size, retain_rate e chama compress_fastkv por camada — `baselines/monkeypatch.py` · `compress_fastkv`
✓ Benchmark e2e mede latência e throughput de geração em GPU com eventos CUDA — `benchmark/e2e.py` · `cleanup_memory`
✓ Benchmark de latência de prefill em contextos de 8192 a 131072 tokens — `benchmark/prefill.py` · `main`
✓ Avaliação LongBench com métricas qa_f1/rouge por dataset — `eval/eval_longbench.py` · `scorer_e`
✓ Métrica RULER string_match_all e scores QA em chinês com jieba — `eval/metrics.py` · `string_match_all`
✗ Repositório é quase todo data (LongBench, RULER, essays) e scripts shell de avaliação, não biblioteca — `scripts/eval_e2e.sh` · `eval_e2e`

### drumih/turbo-fieldfare — descartar

- Código: 689 arquivos, 62 KB; linguagens: swift 278 arq., rb 5 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (o plano cobre provedores locais via Ollama/vLLM/llama.cpp em 28A e F28; inferência nativa on-device não é escopo)

✓ Executa inferência Gemma 4 com kernels Metal próprios, incluindo MoE e quantização INT4/INT8, direcionada a GPU Apple via MTLDevice — `Sources/TurboFieldfareCLI/Run.swift` · `MetalContext`
✓ Runtime de geração com cache KV, prefill em blocos e streaming de experts via pread — `Sources/TurboFieldfare/Runtime/Inference/RealForwardRunner.swift` · `RealForwardRunner`
✓ Servidor HTTP compatível com OpenAI sobre Swift NIO, com cache de prompt e fila — `Sources/TurboFieldfareServer/Core/HTTPServer.swift` · `TurboFieldfareHTTPServer`
✓ CLI local que carrega modelo, tokeniza, aplica chat template e avisa sobre transbordo de contexto e memória — `Sources/TurboFieldfareCLI/Run.swift` · `ContextAdmission`
✓ Reempacotamento streaming de checkpoints do Hugging Face para formato próprio .gturbo com verificação SHA-256 e receipt de instalação — `Sources/TurboFieldfareRepack/Core/Verification/Sha256Stream.swift` · `Sha256Stream`
✓ Serviço de decode separado do app, comunicando por socket Unix com protocolo dedicado — `Sources/TurboFieldfareDecodeProtocol/DecodeUnixSocket.swift` · `DecodeUnixSocket`
✓ Parser de chamadas de ferramenta no formato de tool call do Gemma — `Sources/TurboFieldfare/Tokenization/GemmaToolCallParser.swift` · `GemmaToolCallParser`
✓ App Mac em SwiftUI com histórico de conversas e pipeline de visão (pré-processamento de imagens) acoplado ao modelo — `Sources/TurboFieldfare/Runtime/Vision/VisionRuntime.swift` · `VisionRuntime`

### dusty-nv/jetson-containers — descartar

- Código: 2224 arquivos, 57 KB; linguagens: py 526 arq., sh 445 arq., cpp 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é infraestrutura de build de contêineres para hardware Jetson, em Python/Bash, e o zylos já cobre sandbox (F17, inclusive Docker/Podman), RAG local (F22), provedores locais (F28) e gateway/cockpit com código próprio em Rust. No máximo, serviu de referência conceitual para descoberta de provedores locais (28.5), já coberta.
- Já no plano: F17 (17.2 Docker/Podman), F22 (RAG local), F28 (28.1–28.6 provedores locais)

✓ Pipeline de plugins de LLM em Python que encadeia fontes e gera diagrama mermaid — `packages/llm/local_llm/agent.py` · `Agent`
✓ CLI de chat com histórico, streaming de tokens e kv_cache para inferência local — `packages/llm/local_llm/chat/__main__.py` · `ChatHistory`
✓ Servidor web Flask + websocket com protocolo binário de mensagens (cabeçalho de 32 bytes) — `packages/llm/local_llm/web/server.py` · `WebServer`
✓ App RAG de demonstração com Streamlit usando llama_index e Ollama — `packages/rag/jetson-copilot/app.py` · `VectorStoreIndex`
✓ Microserviço de VLM com fila REST, buffers de frames CUDA e monitoramento de alertas Prometheus — `packages/vlm/vila-microservice/src/main.py` · `VLMServer`
✓ Script que constrói comando docker run com dispositivos V4L2, I2C, X11 e segredos por arquivo — `run.sh` · `cleanup`
✓ Instalação de agente de terceiros via clone de repositório e pip/npm, sem código próprio de agente — `packages/agents/hermes-agent/build.sh` · `HERMES_AGENT_VERSION`
✗ Sistema de empacotamento de contêineres com script de build por pacote e metadados via config.py — `packages/llm/local_llm/build.sh` · `build.sh`

### dyad-sh/dyad — descartar

- Código: 4174 arquivos, 100 KB; linguagens: ts 1253 arq., tsx 527 arq., mjs 61 arq., sh 25 arq., js 22 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouca coisa direta: o classificador de SQL mutação/deleção é a ideia mais aproveitável como referência para o portão de segurança de execução (F17/F34.1), e o registro de consentimento MCP 'accept-always' confirma o desenho do 27.x. São conceitos, não código reaproveitável em Rust.
- Já no plano: 27.3/27.4 (consentimento e ferramentas MCP), 37.3/37.4 (ganchos e modos de permissão), 23.8 (i18n pt-BR), 18.3 (migrações versionadas), 34.1 (classificador de risco)

✓ Registro de entrada do usuário que persiste consentimento 'always' para ferramentas MCP e de agente — `src/user_input/main.ts` · `createUserInputRegistry`
✓ App Electron com composição de IPC, crash reporter, deep links e shutdown de clientes MCP — `src/main.ts` · `registerIpcHandlers`
✓ Classificador determinístico de SQL que detecta mutação de schema e deleção de dados, inclusive via funções de extensão — `packages/pg-schema-classifier/src/index.ts` · `detectSqlSchemaMutation`
✓ Geração de plano de migração PostgreSQL por diff de introspecção de schema — `packages/ts-pg-schema-diff/src/index.ts` · `generateSchemaDiff`
✓ Camada de máquinas distribuídas com portão de admissão por chave e protocolo remoto entre processos — `src/distributed_machines/index.ts` · `keyed_admission_gate`
✓ i18n com 9 locales incluindo pt-BR, bundle estático via i18next — `src/i18n/index.ts` · `initReactI18next`
✓ SQLite com WAL, migrações versionadas via drizzle e costura para teste com banco em memória — `src/db/index.ts` · `initializeDatabase`
✗ Hooks de permissão em Python com testes de comandos bloqueados, para o laço do agente — `.claude/hooks/gh-permission-hook.py` · `test_gh_permission_hook`

### eclaire-labs/eclaire — descartar

- Código: 1360 arquivos, 33 KB; linguagens: ts 653 arq., tsx 288 arq., sh 10 arq., js 6 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada diretamente: é TypeScript e tudo que tem de mecanismo (loop de agente, parser de tool calls em texto, skills, MCP, validação de capacidades de modelo, checagem de contexto) já aparece no plano como itens 27.x, 28.3/28.4, 37.12, 30.x e 22.x. No máximo serviria de referência de leitura para o 28.4 (modo sem ferramentas nativas), que o LLMStreamParser/parseTextToolContent implementa bem.
- Já no plano: 27.8-27.13, 28.3, 28.4, 28.6, 30.x, 37.12, 22.x

✓ Cliente de IA unificado multi-provedor com adapters por dialeto (anthropic, openai_compatible, mlx) e validação de capacidades por modelo — `packages/ai/src/index.ts` · `openaiCompatibleAdapter`
✓ Loop de agente com condições de parada compostáveis e execução de ferramentas (classe ToolLoopAgent com stepCountIs, maxTokens, noToolCalls) — `packages/ai/src/index.ts` · `ToolLoopAgent`
✓ Parser de stream SSE que extrai tool calls e conteúdo de raciocínio de respostas parciais — `packages/ai/src/index.ts` · `LLMStreamParser`
✓ Parser de texto para modelos sem tool calling nativo (extrai chamadas de ferramenta do texto) — `packages/ai/src/index.ts` · `parseTextToolContent`
✓ Registro MCP com helpers de teste que cria servidor MCP in-process — `apps/backend/src/lib/mcp/registry.ts` · `registry`
✓ Descoberta e cache de skills com ferramenta de carregamento progressivo (LOAD_SKILL_TOOL_NAME) — `packages/ai/src/index.ts` · `discoverSkills`
✓ Estimativa de tokens e verificação de cabimento de contexto — `packages/ai/src/index.ts` · `checkContextFit`
✗ Ferramentas de navegador do agente via Chrome MCP para browsing — `apps/backend/src/lib/agent/tools/browse-chrome.ts` · `browse-chrome`

### ekadetov/llm-wiki — descartar

- Código: 13 arquivos, 4 KB; linguagens: sh 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de hook instala dependências npm (qmd, marp-cli) com sentinelas e nunca falha, para não bloquear sessões — `scripts/install-deps.sh` · `SENTINEL`
✓ Linter determinístico de wiki que detecta wikilinks mortos, páginas órfãs e seção faltante — `scripts/lint-wiki.py` · `lint`
✓ Extração de wikilinks [[alvo\|alias]] por regex para grafo de links de entrada — `scripts/lint-wiki.py` · `WIKILINK_RE`
✓ Exige seção 'Counter-Arguments and Gaps' em páginas do tipo concept — `scripts/lint-wiki.py` · `check_frontmatter_section`
✗ Plugin é distribuído via marketplace do Claude, não é uma biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ A skill wiki é documentação/prompts, não código executável — `skills/wiki/SKILL.md` · `SKILL.md`

### endless-frontier/bigbang-v1 — descartar

- Código: 26 arquivos, 42 KB; linguagens: py 17 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Praticamente nada: é um harness de benchmark Python acoplado a serviços externos (E2B, Serper, Jina) e ao modelo BigBang-v1. A única ideia tangencial — política de descartar trajetória longa e forçar finalização sem ferramentas — já é coberta pela compactação e poda do plano (35.8, 37.6).
- Já no plano: 22.6 (conjunto de avaliação próprio), 26.7 (benchmarks), 30.10, 32.3 (juiz por evidência), 34.13

✓ Runner de agente de avaliação em Python que chama uma API compatível com OpenAI e executa ferramentas (busca Serper, visita via Jina, execução de código via E2B) até 500 chamadas — `evaluation/agent.py` · `AgentRunner`
✓ Política de contexto para BrowseComp que conta tokens com tokenizer do HuggingFace e decide entre continuar, descartar a trajetória ou forçar resposta final sem ferramentas — `evaluation/context_policy.py` · `BrowseCompAttemptPolicy`
✓ Contador de tokens que serializa a conversa com o chat template do Qwen/tokenizer BigBang-v1 com revisão fixada — `evaluation/context_policy.py` · `QwenRequestTokenCounter`
✓ Download de datasets de benchmarks (BrowseComp, xbench, FrontierScience, HLE, SWE-bench Pro, SciCode-Verified) com verificação de MD5 — `evaluation/benchmarks/download.py` · `download_benchmark`
✓ Juiz LLM que compara resposta com gabarito usando prompts específicos por benchmark e parsers estritos (A/B, yes/no, VERDICT) — `evaluation/benchmarks/judges.py` · `Judge`
✓ Carregamento dos datasets com descriptografia XOR dos CSVs cifrados do BrowseComp e xbench — `evaluation/benchmarks/data.py` · `_browsecomp_decrypt`
✓ Script de avaliação sequencial que grava registros JSONL com tentativas, trajetórias descartadas e tokens máximos — `scripts/run_eval.py` · `run_evaluation`
✓ Configuração de credenciais por variáveis de ambiente para modelos, juiz e ferramentas (Serper, Jina, E2B) — `evaluation/config.py` · `ModelConfig`

### enemyrr/mcp-server-pagespeed — descartar

- Código: 8 arquivos, 6 KB; linguagens: ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 27.1–27.7 (servidor MCP completo) e 34.6 (operações de leitura aprendidas para sites sem API) já cobrem integrações de ferramenta externa via MCP; uma ferramenta HTTP ao PageSpeed seria apenas configuração no 28.7/28.8

✓ Servidor MCP em Node que registra uma única ferramenta `analyze_pagespeed` via ListToolsRequestSchema/CallToolRequestSchema — `index.ts` · `PageSpeedServer`
✓ A análise é uma chamada HTTP GET à API do Google PageSpeed (`pagespeedonline/v5/runPagespeed`) usando axios, sem lógica local — `index.ts` · `setupToolHandlers`
✓ Processa o resultado do Lighthouse extraindo performanceScore, insights com score < 1 e métricas FCP/FID, ordenando os insights pelos piores — `index.ts` · `ProcessedPageSpeedResult`
✓ Formata a resposta como JSON text com resumo, loadingExperience e top 5 melhorias com percentual de impacto — `index.ts` · `topImprovements`
✓ Usa transporte stdio do SDK oficial do MCP — `index.ts` · `StdioServerTransport`
✓ Erros são repassados como ErrorCode.InternalError/MethodNotFound do SDK, sem tratamento além disso — `index.ts` · `run`
✗ Projeto minúsculo: 1 arquivo TS de ~6,5 KB, com um `package copy.json` residual indicando descuido — `package copy.json` · `package copy.json`

### epicgames/unreal-engine-skills-for-claude-code-plugin — descartar

- Código: 12 arquivos, 3 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.2 (instruções de projeto em arquivo), 37.3 (ganchos do laço do agente) e 37.12 (skills com carregamento progressivo) já cobrem o padrão de hooks de contexto e skills declarativas

✓ Script bash de hook SessionStart que detecta a raiz de um projeto Unreal subindo diretórios a partir de $PWD — `hooks/unreal-context.sh` · `find_project_root`
✓ Detecção de raiz por marcadores confiáveis (GenerateProjectFiles.* e *.uproject), evitando confundir a árvore do motor com um projeto — `hooks/unreal-context.sh` · `is_project_root`
✓ Diferencia árvore do motor de projeto de jogo via existência do diretório Engine — `hooks/unreal-context.sh` · `project_type`
✓ Verifica a presença de .mcp.json na raiz e inclui o sinal no contexto injetado — `hooks/unreal-context.sh` · `mcp_config_present`
✓ Emite JSON com additionalContext escapado manualmente (barra invertida antes de aspas) no formato hookSpecificOutput — `hooks/unreal-context.sh` · `escaped_context`
✓ Log de depuração opcional controlado pela variável CLAUDE_UE_HOOK_DEBUG — `hooks/unreal-context.sh` · `debug`

### eranshir/rehydrate — descartar

- Código: 61 arquivos, 97 KB; linguagens: py 14 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Snapshot copia arquivos para uma loja de objetos content-addressed (<objects>/<aa>/<bb>/<hash>) e emite um manifest validado por JSON Schema — `scripts/snapshot.py` · `_object_path`
✓ Restauração aplica um plano JSON escrevendo bytes no destino, com verificação de hash do objeto e recusa de alvos perigosos (raiz, ~/Library, $HOME ao vivo sem --live) — `scripts/restore-apply.py` · `_check_target_safety`
✓ Plano de restauração é read-only e computa ações create / skip-identical / overwrite-needs-confirm comparando hashes SHA-256 — `scripts/restore-plan.py` · `_compute_regular_action`
✓ GC de snapshots com regras keep-last / keep-after / keep-ids e remoção de objetos não referenciados, estilo git loose-object — `scripts/snapshot-gc.py` · `run_gc`
✓ Diff entre dois snapshots por categoria (added/modified/removed/unchanged) — `scripts/snapshot-diff.py` · `compute_diff`
✓ Log estruturalmente sem PII: API restrita que aceita só caminhos e hashes, nunca conteúdo de arquivos, com teste de introspecção das assinaturas — `scripts/no_pii_log.py` · `log_path`
✓ Coleta de estado imutável da máquina (sw_vers, sysctl, hostname, arch) só para macOS — `scripts/probe.py` · `probe`
✓ Camada de skills para backup/restore é só documentação Markdown para plugin Claude, não código — `skills/backup/SKILL.md` · `RESTORE-GUIDE.md.template`

### evolvinglmms-lab/open-r1-multimodal — descartar

- Código: 30 arquivos, 59 KB; linguagens: py 10 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (o plano cobre inferência/local em F28A e RAG em F22, nada de treino de modelos, e não há lacuna nessa área)

✓ Script de fine-tuning supervisionado que monta SFTTrainer com quantização, PEFT e tokenizer, voltado a treinar modelos de linguagem em GPUs (exemplo usa 8x H100) — `src/open_r1/sft.py` · `SFTTrainer`
✓ Script de treino GRPO para modelos de visão que define recompensas de precisão via verificação simbólica de matemática (math_verify) e recompensa de formato por regex de tags <think>/<answer> — `src/open_r1/grpo.py` · `accuracy_reward`
✓ Subclasse de Trainer customizada para GRPO multimodal, carregando Qwen2VLForConditionalGeneration e AriaForConditionalGeneration com modelo de referência e suporte a DeepSpeed ZeRO-3 — `src/open_r1/trainer/grpo_trainer.py` · `Qwen2VLGRPOTrainer`
✓ Pipeline de geração de dados sintéticos com distilabel contra servidor vLLM local, empurrando o resultado para o HuggingFace Hub — `src/open_r1/generate.py` · `build_distilabel_pipeline`
✓ Configuração de tarefas de avaliação matemática (aime24, math_500) para LightExtract metric do lighteval — `src/open_r1/evaluate.py` · `LightevalTaskConfig`
✓ Script de geração de dados CoT de visão chamando GPT-4o via AzureOpenAI com endpoint e chave literal 'YOUR_AZURE_ENDPOINT'/'YOUR_API_KEY' (código de fabricante específico, não genérico) — `local_scripts/create_vision_cot_data.py` · `gpt4o_query`
✓ Shell scripts de treino/avaliação para SLURM e configs DeepSpeed (zero2/zero3), dependências pesadas como vllm==0.6.6.post1 e deepspeed==0.15.4 — `setup.py` · `_deps`

### ewolters/spc-tools — descartar

- Código: 11 arquivos, 1 KB; linguagens: py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — é um plugin de documentação para Claude Code sobre SPC industrial; a única lógica é um instalador de dependências pip, sem mecanismo reaproveitável para agentes Rust do zylos
- Já no plano: não

✓ Script de hook SessionStart que verifica e instala três pacotes Python (forgespc, forgeviz, forgestat) via pip a partir de repositórios GitHub — `scripts/ensure-forge-deps.py` · `PACKAGES`
✓ Usa importlib.import_module para testar se cada pacote já está instalado antes de instalar — `scripts/ensure-forge-deps.py` · `importlib.import_module`
✓ Instala com subprocess.run chamando pip install --quiet com check=False (falha silenciosa) — `scripts/ensure-forge-deps.py` · `subprocess.run`
✗ Repositório é um plugin Claude com manifest em JSON, hooks e skills em markdown, não uma biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills de SPC (controle estatístico de processo) são só documentos: capability, control-chart, gage-rr e spc-spec — `skills/capability/SKILL.md` · `SKILL.md`
✗ Referência de API de forge é documentação estática em markdown, sem implementação — `skills/spc-spec/reference/forge-api-reference.md` · `forge-api-reference`

### exo-explore/exo — descartar

- Código: 1338 arquivos, 211 KB; linguagens: py 303 arq., swift 72 arq., svelte 31 arq., ts 21 arq., rs 11 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada. O zylos já consome provedores locais (Ollama, vLLM, llama.cpp) na F28A; exo é um servidor de inferência distribuída em Python/Swift/Mac, outro domínio, e seria uma dependência pesada e fora da stack Rust.
- Já no plano: F28A (28.1-28.6, provedores locais) cobre a integração com servidores de modelos; nada do mecanismo interno de cluster do exo está no plano e não há lacuna que ele preencha.

✓ O núcleo do exo é um cluster P2P que coordena nós para servir modelos distribuídos, com eleição de master, membership por quórum e replays de eventos — `src/exo/main.py` · `Node`
✓ A API expõe compatibilidade com Chat Completions, Claude, Ollama e OpenAI Responses sobre geração de texto distribuída — `src/exo/api/main.py` · `ClaudeMessagesRequest`
✓ O master aplica comandos idempotentes de criação de deployments e decide colocação de instâncias por memória/reachability — `src/exo/master/main.py` · `nodes_to_remove`
✓ O roteamento usa gossipsub via um crate Rust exo_rs (NetworkingHandle) chamado do Python, com tópicos tipados — `src/exo/routing/router.py` · `TopicRouter`
✓ O worker gerencia runners de instâncias com backoff por modelo/instância e supervisor de runner — `src/exo/worker/main.py` · `RunnerSupervisor`
✓ Grande parte do repositório é tipo stubs (.pyi) de mflux/MLX para geração de imagem Flux/Qwen, não código executável do agente — `.typings/mflux/models/flux/model/flux_transformer/transformer.pyi` · `transformer`
✓ O app macOS é empacotamento GUI com instalação de rede como root, sem relação com agentes — `app/EXO/EXO/main.swift` · `NetworkSetupHelper`

### f/mcptools — descartar

- Código: 68 arquivos, 82 KB; linguagens: go 25 arq., ts 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouca coisa como código (é Go, o zylos é Rust): a ideia de um proxy que filtra ferramentas MCP por allow/deny e a leitura de configs de MCP de editores têm eco nos itens F27A e 27.24, mas o plano já cobre. Serviria no máximo como referência de comportamento para o cliente MCP do 37.16 e para o filtro de ferramentas por perfil.
- Já no plano: F27 (27.1, 27.2, 27.16, 27.24, 37.16) e 34.21

✓ CLI cobra com comandos para listar e chamar ferramentas, recursos e prompts de servidores MCP via transporte stdio — `cmd/mcptools/main.go` · `RootCmd`
✓ Chamada de ferramenta MCP usando a biblioteca mcp-go com CallToolRequest e seleção de tipo por prefixo (tool:/res:/prompt:) — `cmd/mcptools/commands/call.go` · `CallCmd`
✓ Proxy 'guard' que filtra ferramentas/prompts/recursos do servidor por padrões allow/deny com curingas — `cmd/mcptools/commands/guard.go` · `GuardCmd`
✓ Proxy de guarda implementado como processo filho do servidor MCP filtrando as listas — `pkg/guard/guard_proxy.go` · `RunFilterServer`
✓ Servidor MCP simulado para testar clientes, com handshake initialize, tool calling e logging — `cmd/mcptools/commands/mock.go` · `RunMockServer`
✓ Gerenciador de apelidos para comandos de servidores MCP persistido em $HOME/.mcpt/aliases.json — `cmd/mcptools/commands/alias.go` · `AliasCmd`
✓ Leitura e escrita de configurações de servidores MCP de editores (Cursor, Claude Desktop, VS Code, Windsurf) com formatos mcpServers distintos — `cmd/mcptools/commands/configs.go` · `ServerConfig`
✓ Scaffolding de projetos MCP em TypeScript a partir de templates stdio/sse/http — `cmd/mcptools/commands/new.go` · `createProjectStructure`

### fanqingm/mm-eureka-v0 — descartar

- Código: 40 arquivos, 66 KB; linguagens: py 15 arq., sh 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Define recompensa de precisão que verifica respostas de matemática com math_verify e recompensa de formato com regex <think>/<answer> — `src/open_r1/grpo_vllm.py` · `accuracy_reward`
✓ Registra recompensas de treino em arquivo de log, gravando conteúdo e solução a cada avaliação — `src/open_r1/grpo_vllm.py` · `reward_funcs_registry`
✓ Trainer GRPO customizado para modelos visuais Qwen2.5-VL e Aria com vLLM e DeepSpeed ZeRO-3 — `src/open_r1/trainer/grpo_trainer_vllm.py` · `Qwen2VLGRPOTrainer`
✓ Script de fine-tuning supervisionado genérico com SFTTrainer e quantização opcional — `src/open_r1/sft.py` · `SFTTrainer`
✓ Tarefas de avaliação AIME24 e MATH-500 com extração de expressão/LaTeX via lighteval — `src/open_r1/evaluate.py` · `LightevalTaskConfig`
✓ Pipeline de geração de dados sintéticos via distilabel apontando para servidor vLLM local — `src/open_r1/generate.py` · `build_distilabel_pipeline`
✓ Avaliação do MathVista com vLLM e extração de respostas em script separado — `eval/evaluate_mathvista.py` · `evaluate_chat_model`
✓ Utilitário de padding de tensores para lotes de treino (copiado do trl) — `src/open_r1/trainer/utils.py` · `pad`

### fareedkhan-dev/kimi-k3-in-c — descartar

- Código: 364 arquivos, 78 KB; linguagens: py 26 arq., h 16 arq., c 11 arq., sh 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (o zylos já cobre provedores locais via F28A e o gateway não precisa de motor de inferência próprio em C)

✓ Cache de streaming de experts MoE com LRU, pinning e estados EMPTY/INFLIGHT, lendo experts de 17,55 MB por O_DIRECT com prefetch em lote de três fases — `src/cache/k3_cache.c` · `cache_getmany`
✓ Rastreio de acesso por (layer, expert) para simular políticas de substituição offline e histograma para pinar o hot set — `src/cache/k3_cache.h` · `k3_cache_dump_trace`
✓ Histórico de chat em JSONL com validação estrita de papéis e parsing de canal de raciocínio <think> do XTML do Kimi K3 — `src/chat/k3_chat.c` · `k3_chat_history_load`
✓ Reuso de estado de prefill entre turnos do REPL quando o novo prompt estende exatamente os tokens já alimentados — `src/chat/k3_prefix.h` · `k3_prefix_reuse`
✓ Amostragem determinística top-p/top-k com PCG32 semeado por seed e turno — `src/chat/k3_sampler.c` · `k3_sampler_next`
✓ Tratamento de Ctrl-C em dois estágios para salvar estado parcial da execução com código de saída 5 — `src/cli/k3_cancel.h` · `k3_cancel_on_sigint`

### fazalmittu/finezip — descartar

- Código: 8 arquivos, 54 KB; linguagens: py 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (o arithmeticcoding.py é de Project Nayuki, com licença própria não incluída))
- Serve ao zylos: nada
- Já no plano: não

✓ Codificador/decodificador aritmético de referência (Project Nayuki) usado para comprimir texto guiado pelas probabilidades de um LLM — `AC/arithmeticcoding.py` · `ArithmeticCoderBase`
✓ Classe que codifica tokens em batches usando logits do modelo como tabela de frequências para o codificador aritmético — `AC/eval_ac.py` · `AC_Encode`
✓ Classe que decodifica o fluxo de bits de volta ao texto usando as mesmas probabilidades do modelo — `AC/eval_ac.py` · `AC_Decode`
✓ Compressão por ranqueamento de tokens: guarda o rank do token seguinte na ordenação dos logits e comprime os ranks com bz2 — `finezip/eval_clean.py` · `ZipModel`
✓ Fine-tuning LoRA/QLoRA do modelo base em texto alvo para melhorar a compressão por memória — `finezip/finetune.py` · `finetune`
✓ Verificação de que o texto decodificado é idêntico ao original (compressão sem perdas) — `AC/eval_ac.py` · `verify_text`
✓ Utilitários de treinamento: wrapper do lm_head e contagem de parâmetros treináveis — `utils/finetune_utils.py` · `CastOutputToFloat`

### ferroit/solidskeleton — descartar

- Código: 130 arquivos, 40 KB; linguagens: py 18 arq., ts 15 arq., rs 9 arq., cjs 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor Rust de tesselação e CSG que processa documentos e retorna vértices e faces, usando a crate manifold-csg para booleans — `implementation/core/src/lib.rs` · `process`
✓ Avaliação de operações booleanas (add, intersect, subtract) sobre malhas tessaladas, com campo affects para alvos — `implementation/core/src/boolean.rs` · `evaluate`
✓ Binário Rust que lê JSON do stdin e imprime a malha resultante em JSON — `implementation/core/src/main.rs` · `process_json`
✓ CLI Python com comandos validate/convert/inspect para arquivos .ssk/.sskb/.glb — `implementation/packages/python/ssklib/cli.py` · `main`
✓ Ponte Python que chama o núcleo compilado (pyo3) e converte resultado em arrays numpy — `implementation/packages/python/ssklib/core.py` · `mesh_document`
✓ Pacote TypeScript que carrega o núcleo Rust compilado para WASM e expõe a mesma função JSON — `implementation/packages/typescript/src/core.ts` · `meshDocumentFromCore`
✓ Ponto de entrada WASM exposto via wasm_bindgen para uso no TypeScript — `implementation/core/src/lib.rs` · `mesh_document_json`
✓ Testes de geometria extensivos verificando contagens de vértices, bounding boxes e modos combinados — `implementation/core/src/deep_tests.rs` · `test_add_intersect_subtract_combo`

### ffuf/ffuf — descartar

- Código: 150 arquivos, 53 KB; linguagens: go 51 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de execução paralela com controle de taxa e threads, pausa/retomada via mutex de leitura-escrita e contadores atômicos — `pkg/engine/job.go` · `Job`
✓ Autocalibração que instala filtros de tamanho/palavras/linhas com base em respostas baseline (soft-404) — `pkg/engine/autocalibration.go` · `CalibrateIfNeeded`
✓ Histórico persistente de execuções com hash SHA-256 das opções, permitindo reconstruir e rebuscar uma requisição por FFUFHASH — `pkg/engine/history.go` · `WriteHistoryEntry`
✓ Fila de jobs de recursão/sniper protegida por mutex, com remoção por offset — `pkg/engine/jobqueue.go` · `jobQueue`
✓ Montagem testável do Job (input, runner, output, auditoria, scraper) fora do main para evitar deriva entre produção e teste — `pkg/assembly/build.go` · `BuildJob`
✓ Servidor HTTP mock determinístico com gravador de requisições para testes de integração herméticos — `pkg/testtarget/server.go` · `Target`
✗ Matchers e filtros de resposta (status, tamanho, linhas, palavras, regex, tempo) construídos a partir da configuração — `pkg/filter/filter.go` · `FromConfig`

### finaegis/defluff — descartar

- Código: 110 arquivos, 24 KB; linguagens: ts 35 arq., tsx 6 arq., mjs 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada: é TypeScript de extensão de navegador com detecção de mensagens de IA, domínio e stack distintos do zylos. A ideia de classificar texto não confiável já aparece no item 32.1 do plano e provedores OpenAI-compatíveis locais em 28.1-28.6.
- Já no plano: 32.1 (conteúdo não confiável), 28.1-28.6 (provedores locais/Ollama), 35.7 (filtro de dados antes do provedor)

✓ Resumo de e-mail via LLM com adaptadores para quatro provedores (Anthropic, OpenAI, Gemini e endpoints OpenAI-compatíveis como Ollama/LM Studio) — `packages/core/src/providers/index.ts` · `PROVIDER_KINDS`
✓ Função central de resumo exportada e usada pelos apps do monorepo — `packages/core/src/index.ts` · `summarize`
✓ Classificação de autoria (humano vs. prompt de IA) e veredito (ex.: golpe) com ícones e rótulos — `packages/core/src/index.ts` · `VERDICT_LABELS`
✓ Prompts de sistema dedicados, incluindo um modo 'bait' e resumo de thread — `packages/core/src/index.ts` · `BAIT_SYSTEM_PROMPT`
✓ Extensão de navegador que injeta botões em Gmail, Outlook Web e LinkedIn com permissões solicitadas por origem — `apps/extension/src/content/index.ts` · `startGmail`
✓ Página de opções que grava chave de API e baseUrl do provedor no chrome.storage.sync — `apps/extension/src/options/App.tsx` · `buildProviderConfig`
✓ Complemento do Outlook que renderiza balas, veredito e prompt invertido a partir do resumo — `apps/outlook-addin/src/playground/main.ts` · `renderSummary`
✓ Parsing de saída do LLM em balas e resumos de thread — `packages/core/src/index.ts` · `parseBullets`

### frankbria/ralph-claude-code — descartar

- Código: 267 arquivos, 66 KB; linguagens: sh 31 arq., ts 14 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de essencial: o laço com condições de término, checkpoints e trabalho em segundo plano já está em F37 (37.5, 37.8, 37.13-37.15), circuit breaker/estagnação equivale aos itens 34.18/34.19, e sandboxes já são F17 (Docker/WASM/nativo). Apenas a ideia de circuit breaker contra loops estagnados poderia inspirar um detalhe, mas o plano já trata resiliência de turno.
- Já no plano: F37 (37.1, 37.5, 37.8, 37.13-37.15), 34.18/34.19, F17, F20

✓ CLI TypeScript só expõe o comando `status`, lendo metas persistidas do loop fora da sessão do Claude Code — `packages/cli/src/main.ts` · `run`
✓ Contrato de contexto tipado (FileVersion com escrita otimista ifVersion) e provedores de contexto com prioridade e teto de tokens — `packages/context-packet/src/index.ts` · `ContextProvider`
✓ Circuit breaker em bash com estados CLOSED/HALF_OPEN/OPEN que detecta estagnação, erro repetido e quedas de saída para travar o loop — `lib/circuit_breaker.sh` · `record_loop_result`
✓ Helper Python que cria/executa/sincroniza sandboxes E2B na nuvem com segredos via ambiente e sync por marcador de arquivos alterados — `lib/e2b_helper.py` · `cmd_download`
✓ Utilitário de datas GNU/BSD para timestamps ISO usados nas transições do circuit breaker — `lib/date_utils.sh` · `iso_to_epoch_strict`
✓ Detecção de projeto e comandos de build/teste (npm, uv, cargo, go) para montar a estrutura .ralph/ — `lib/enable_core.sh` · `detect_project_context`
✓ Validação de integridade dos arquivos obrigatórios do projeto (.ralph/PROMPT.md, fix_plan.md, AGENT.md) antes de rodar o loop — `lib/file_protection.sh` · `validate_ralph_integrity`
✓ Núcleo do loop como biblioteca TS: controle, metas, transcrição e restauração de sessão — `packages/ralph-core/src/index.ts` · `restore`

### freecodexyz/free-code — descartar

- Código: 1948 arquivos, 831 KB; linguagens: ts 1356 arq., tsx 558 arq., js 18 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada diretamente: é JavaScript/TypeScript compilado de um produto fechado, sem licença, e os mecanismos que expõe (daemon, sessões em segundo plano, worktree, comandos slash, transporte SSE/WS, permissões) já estão planejados no zylos (F20, F14/F15, F37, F31).
- Já no plano: daemon/serviço (F20), sessões em segundo plano e monitor de processo longo (37.14, F20), worktree e rewind (32.10, 37.5), comandos de barra (37.11), modos de permissão (37.4), transporte de eventos SSE/WS (16.9), compactação de contexto (37.6), comandos /contexto /objetivo (37.6, 37.8)

✓ Código é output compilado de React com react-compiler-runtime e sourcemaps inline base64, indicando bundle de produção decompilado, não fonte original mantida — `src/components/App.tsx` · `AppStateProvider`
✓ Entrada do CLI com fast-paths para daemon, sessões em segundo plano, bridge de controle remoto e worktree+tmux — `src/entrypoints/cli.tsx` · `runDaemonWorker`
✓ Camada de bridge de controle remoto com transporte, JWT e dispositivo confiável — `src/bridge/bridgeMain.ts` · `bridgeMain`
✓ Transportes de I/O do CLI: SSE, WebSocket, NDJSON em lote e cliente CCR — `src/cli/transports/HybridTransport.ts` · `HybridTransport`
✓ Registro de comandos slash com carregamento sob demanda (import dinâmico) — `src/commands/agents/index.ts` · `Command`
✓ Flag de ablação do harness que desliga pensamento/compactação/memória via variáveis de ambiente — `src/entrypoints/cli.tsx` · `MACRO`
✓ Motor de consulta e tarefas no topo do projeto (núcleo do produto) — `src/QueryEngine.ts` · `QueryEngine`
✗ Execução de comandos em segundo plano com gerenciamento ps/logs/attach/kill — `src/entrypoints/cli.tsx` · `bgHandler`

### fstandhartinger/jevbench — descartar

- Código: 580 arquivos, 34 KB; linguagens: py 54 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: o padrão de ledger de custo com reserva/liquidação e o cálculo de p50/p95 de latência poderiam inspirar os benchmarks e cotas por tenant (F16.7, F26.7), mas o zylos já tem plano próprio de benchmark e avaliação (evals de RAG 22.6, F30.10). Não há mecanismo de agente, gateway ou ferramenta reaproveitável.
- Já no plano: F26.7 (refazer benchmarks), 22.6 (conjunto de avaliação) e 16.7 (cotas por tenant); nada do núcleo do jevbench (benchmark de modelos de decisão tipados) é coberto nem é necessário

✓ CLI de benchmark com subcomandos run/summarize/validate-data que roda tarefas JSONL contra ~18 adaptadores de endpoint e grava resultados e manifest — `jevbench/cli.py` · `cmd_run`
✓ Ledger de orçamento durável com lock de arquivo, reserva e liquidação de custo por chamada e teto em USD (BudgetExceeded ao estourar) — `jevbench/budget.py` · `Ledger`
✓ Métricas de calibração e acurácia: Brier multi-classe, ECE top-label em 10 bins, MAE ordinal, latência p50/p95 e consistência entre pares de paráfrases — `jevbench/metrics.py` · `ece_top_label`
✓ Pontuação composta pura (funções de agregados publicados) com eixos inteligência/calibração/velocidade/custo e média geométrica com presets de pesos — `jevbench/composite_v13.py` · `jevbench_score`
✓ Correção por acaso com histogramas de contagem de opções por tier para acurácia corrigida de adivinhação — `jevbench/composite_v13.py` · `chance_corrected_accuracy`
✓ Múltiplos adaptadores de modelo, incluindo compatível com OpenAI com preço por milhão de tokens e opções de requisição extra — `jevbench/cli.py` · `OpenAICompatAdapter`
✗ Maioria do repositório é dataset de imagens e Markdown de resultados, não código — `datasets/imagejev-box-v0.1/METHOD.md` · `FAMILIES`

### gaodalie/dflash-langgraph — descartar

- Código: 18 arquivos, 65 KB; linguagens: py 15 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada diretamente: é Python/MLX para Apple Silicon, não Rust. No máximo, a ideia de decodificação especulativa e o benchmark de aceitação são referência conceitual para o gateway de modelos, mas o plano (F25.2, 34.22, 37.9) já cobre eficiência de tokens e roteamento por modelo sem isso.
- Já no plano: não

✓ Implementa decodificação especulativa em blocos com rascunho, medindo aceitação e tok/s contra baseline — `dflash/model.py` · `dflash_generate`
✓ Modelo rascunho próprio em MLX com atenção que concatena chaves de contexto e ruído — `dflash/model_mlx.py` · `DFlashDraftModel`
✓ Benchmark que compara DFlash contra baseline nos datasets gsm8k, MATH-500, HumanEval, MBPP e MT-Bench — `dflash/benchmark.py` · `load_and_process_dataset`
✓ Grafo LangGraph de RAG que faz scraping com proxy, chunking e índice Chroma com retry condicional — `dflash/app.py` · `RAGState`
✓ Pipeline de pesquisa multi-nó planejador/raspador/avaliador/resumidor com laço de replanejamento — `web_scraper/graph.py` · `build_graph`
✓ Demo de geração com rascunho apontando para pesos hospedados de terceiros — `dflash/test.py` · `load_draft`
✓ Raspador com proxy comercial Dataimpulse e chave OpenAI obrigatória para embeddings — `dflash/app.py` · `scrape_url`

### geraldang702/vibeguard — descartar

- Código: 14 arquivos, 4 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F14.3 (egress de verdade), 26.2/26.3 (fuzzing e mascaramento de chaves), 35.7 (filtro de dados sensíveis) já cobrem prevenção de vazamento de segredos com muito mais profundidade

✓ Script bash que atua como hook PreToolUse do Claude Code, lendo JSON do stdin e bloqueando commits com código de saída 2 — `scripts/secret-scanner.sh` · `TOOL_NAME`
✓ Filtra apenas comandos 'git commit' antes de escanear — `scripts/secret-scanner.sh` · `COMMAND`
✓ Varre arquivos em staging com padrões regex de segredos (AWS AKIA, Anthropic sk-ant, OpenAI sk-proj, GitHub ghp_, Stripe, Supabase, PEM, conexões de banco, Slack, SendGrid, Clerk, NextAuth) — `scripts/secret-scanner.sh` · `REPORT_FILE`
✓ Bloqueia qualquer arquivo .env committed explicitamente — `scripts/secret-scanner.sh` · `.env.production`
✗ Resto do repositório é só Markdown de skills (audit, fix, harden) e JSON de configuração de plugin, sem código executável além do script — `skills/audit/SKILL.md` · `SKILL.md`
✗ Configuração de hooks em JSON, não em código — `hooks/hooks.json` · `hooks.json`

### getsentry/plugin-claude — descartar

- Código: 222 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Plugin empacotado como plugin do Claude Code com manifestos de marketplace, não como biblioteca ou ferramenta — `.claude-plugin/plugin.json` · `plugin`
✓ Skills são documentos de instruções em Markdown (ex.: criar alertas do Sentry) — `skills/sentry-create-alert/SKILL.md` · `sentry-create-alert`
✓ Skill de depuração de issues do Sentry com apenas referências conceituais em Markdown — `skills/sentry-debug-issue/SKILL.md` · `sentry-debug-issue`
✓ Skill de correção de stack traces com referências por plataforma (android, apple, dotnet, flutter, javascript) — `skills/sentry-fix-stack-traces/SKILL.md` · `sentry-fix-stack-traces`
✓ Skill de instrumentação só com documentação de semântica (otel, gen_ai, http etc.), sem implementação — `skills/sentry-instrument/SKILL.md` · `sentry-instrument`
✓ Licença MIT — `LICENSE` · `MIT`
✗ O repositório não tem nenhum arquivo de código executável (0 KB de código, nenhum trecho de código central encontrado) — `README.md` · `SKILL_TREE`

### gglucass/headroom-desktop — descartar

- Código: 274 arquivos, 1326 KB; linguagens: rs 33 arq., tsx 19 arq., ts 18 arq., py 15 arq., sh 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É a casca comercial de um proxy de economia de tokens que empacota ferramentas de terceiros; o núcleo de compressão nem aparece nos trechos e o zylos já cobre compressão/eficiência em 25.2 e 35.8, além de provedores locais em F28.
- Já no plano: 25.2, 35.8, F28, F23

✓ A UI é um launcher comercial com planos de upgrade, trial e notificações de cobrança, não um cockpit de agentes — `src/App.tsx` · `upgradePlanIntentLabel`
✓ O produto atua como proxy local de compressão de contexto para clientes de IA (Claude Code, Codex, OpenCode, Grok), com ícones de conectores fixos — `src/components/ConnectorIcon.tsx` · `CONNECTOR_ICON_PATHS`
✓ Envia telemetria para Sentry e mede uso antes de enviar, no desktop — `src/main.tsx` · `gateOnUsageData`
✓ Painel que liga/desliga uma linha de economia por conversa no Claude Code via invoke do backend — `src/components/ClaudeStatuslinePanel.tsx` · `get_claude_statusline_enabled`
✓ Feed de atividade mostra estatísticas de addons de terceiros (RTK, Serena) e diffs LCS de compressões — `src/components/ActivityFeed.tsx` · `diffLines`
✓ Formulário de login por e-mail e código de uso único como porta de paywall na instalação — `src/components/AuthCodeForm.tsx` · `AuthCodeFormProps`
✓ Plugin do OpenCode só aponta o proxy para 127.0.0.1:6767 e reexporta o bundle da wheel — `src-tauri/resources/opencode/index.js` · `HEADROOM_PROXY_URL`
✓ Os addons de valor (RTK, Serena, Codebase Memory, markitdown) são ferramentas externas instaladas e registradas via hooks/MCP, não código próprio de inferência — `src/App.tsx` · `addonCopy`

### ggml-org/llama.cpp — descartar

- Código: 4895 arquivos, 162 KB; linguagens: cpp 711 arq., ts 513 arq., svelte 457 arq., h 354 arq., py 199 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada como código: é C++, não Rust, e é um motor de inferência, não um agente. Como dependência externa opcional, o zylos já planeja apontar o provedor local para o servidor do llama.cpp (item 28.6).
- Já no plano: 28.6 (línguas compatíveis citam llama.cpp server), 28A/F28 provedores locais, 34.17b (sugerir modelo local por hardware)

✓ Servidor HTTP embutido com rotas OpenAI/Anthropic/realtime, incluindo /v1/chat/completions e /v1/messages — `tools/server/server.cpp` · `server_register_routes`
✓ Motor Jinja próprio (lexer/parser/runtime) para templates de chat em C++ — `common/jinja/runtime.cpp` · `exec_statements`
✓ Runtime Jinja com AST de statements (if/for/macro) e contexto com escopos pai/filho — `common/jinja/runtime.h` · `for_statement`
✓ CLI com tratamento de sinal (SIGINT/SIGTERM e Ctrl+C no Windows) — `tools/cli/cli.cpp` · `signal_handler`
✓ CI matriza builds em CUDA, ROCm, SYCL, Vulkan, WebGPU, MUSA, OpenVINO etc. — `ci/run.sh` · `gg_run_ctest_release`
✓ Runner unificado para Snapdragon via ADB/SSH com dezenas de flags Hexagon/OpenCL — `scripts/snapdragon/run.py` · `parse_target`
✓ Suporte especulativo decodificação (speculative decoding) como biblioteca comum — `common/speculative.cpp` · `common_speculative`
✗ Conversores de pesos para dezenas de arquiteturas de modelo em Python — `conversion/base.py` · `BaseModel`

### ggml-org/llama.cpp-dev — descartar

- Código: 15 arquivos, 18 KB; linguagens: sh 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script clona o llama.cpp e mede o tempo de compilação de cada arquivo a partir de compile_commands.json — `compile-times.sh` · `compile_commands.json`
✓ Medição cronometra cada comando de compilação removendo o output e avaliando o comando no diretório de build — `compile-times.sh` · `RESULTS_FILE`
✓ Gera histórico em CSV com colunas por diretório (ggml, src, common, tools, tests) — `compile-times.sh` · `DATA_FILE`
✓ Gera gráfico PNG de série temporal com gnuplot a partir do CSV — `compile-times.sh` · `GNUPLOT_SCRIPT`
✓ Script de instalação de dependências apenas instala gnuplot via brew/apt/dnf/yum/pacman/zypper — `setup.sh` · `OSTYPE`
✓ Script conta marcadores TODO/FIXME/XXX/HACK no código do llama.cpp com grep e agrega por diretório e arquivo via awk — `todo-counts.sh` · `MATCHES_FILE`
✓ Agregação awk produz matriz por diretório/marcador e totais gravados em CSV histórico — `todo-counts.sh` · `AGG_FILE`
✓ Workflows de GitHub Actions executam os dois scripts periodicamente — `.github/workflows/compile-time.yml` · `compile-times.sh`

### goba-ai-labs/moe-stream — descartar

- Código: 53 arquivos, 227 KB; linguagens: rs 30 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (arquivos LICENSE-APACHE e LICENSE-MIT; sem LICENSE único))
- Serve ao zylos: Nada diretamente: o zylos já trata provedores locais via F28 (Ollama, vLLM, llama.cpp) e não precisa de um motor de inferência próprio. No máximo, serve como referência de um provedor local compatível com OpenAI que poderia ser apontado pelo gateway como qualquer servidor OpenAI (item 28.5/28.6), sem código reaproveitável.
- Já no plano: F28 (28.5, 28.6) cobre provedores locais e línguas compatíveis; não há item de motor de inferência próprio e não deveria haver

✓ Servidor HTTP compatível com OpenAI com rotas de chat completions, modelos e health, mais servidor MCP via stdio usando rmcp — `moe-stream-server/src/main.rs` · `run_mcp_stdio`
✓ Engine MoE de geração autoregressiva com KV-cache, cache LRU de experts e detecção automática de modo de inferência por hardware — `moe-stream-core/src/model/engine.rs` · `Engine`
✓ Auto-seleção de modo de inferência (GPU residente, híbrido, RAM, streaming de SSD via mmap) baseada em RAM do sistema e tamanho do modelo — `moe-stream-core/src/config.rs` · `InferenceMode`
✓ Kernels Metal customizados para MXFP4/Q5_0/Q8_0 com pipelines em cache e ops fundidas (RMSNorm, RoPE, swiglu) — `moe-stream-core/src/metal/mod.rs` · `PipelineCache`
✓ Roteamento MoE com K dinâmico por entropia, tiers por profundidade de camada e skip adaptativo de experts por similaridade cosseno — `moe-stream-core/src/config.rs` · `LayerTierConfig`
✗ Sistema de chat templates com detecção automática de formato por nome/arquitetura do modelo (ChatML, Llama3, Mistral, Gemma etc.) — `moe-stream-core/src/chat_template.rs` · `ChatTemplate::detect`
✗ Leitor de GGUF próprio com dequantização e mapa de nomes de tensores — `moe-stream-core/src/gguf/reader.rs` · `GgufReader::open`

### google/sentencepiece — descartar

- Código: 212 arquivos, 72 KB; linguagens: cc 35 arq., h 29 arq., py 13 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa codificação BPE com merge por agenda de pares e BPE-dropout amostrável — `src/bpe_model.cc` · `SampleEncode`
✓ Modelo de codificação por caracteres como alternativa ao BPE — `src/char_model.cc` · `Model::Encode`
✓ Treinador BPE com fila de prioridade de bigramas e poda por busca global com Fenwick Tree — `src/bpe_model_trainer.cc` · `FenwickTree`
✓ Compila regras de normalização NFKC/case folding em blob de trie double-array pré-compilado — `src/builder.cc` · `CompileCharsMap`
✓ Normalizador em tempo de inferência com busca de maior prefixo sobre trie — `src/normalizer.cc` · `Normalizer`
✓ Fábrica que escolhe o modelo de segmentação (BPE, unigram, char, word) a partir do ModelProto — `src/model_factory.cc` · `ModelFactory`
✓ Camada lite amalgamada para embarcados com cache de codificação — `lite/cached_sentencepiece_lite.cc` · `CachedSentencePieceLite`

### haandol/adr-writer — descartar

- Código: 31 arquivos, 24 KB; linguagens: ts 6 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Registra um servidor MCP com ferramentas para o fluxo de escrita de ADRs via stdio — `src/index.ts` · `McpServer`
✓ Ferramentas que retornam o overview, o template MADR e guias por seção do ADR — `src/tools/templates/controller.ts` · `TemplateController`
✓ Serviço que faz CRUD de ADRs como arquivos Markdown com frontmatter parseado por regex — `src/tools/documents/service.ts` · `DocumentService`
✓ Carrega um PRD e extrai features por regex de cabeçalhos como 'F-001' para rastreabilidade — `src/tools/documents/service.ts` · `loadPrd`
✓ Valida seções completas antes de aceitar o status 'accepted' do ADR — `src/tools/documents/service.ts` · `updateAdrStatus`
✓ Define seções canônicas do ADR e seus títulos como constantes — `src/constants.ts` · `ADR_SECTION_TITLES`
✓ Delega controller para serviço que só lê templates e guias do disco — `src/tools/templates/service.ts` · `getSectionGuide`

### haenara-shin/codex-hud — descartar

- Código: 56 arquivos, 62 KB; linguagens: ts 11 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um plugin de observabilidade do Codex CLI em TypeScript para o Claude Code. A única ideia tangencial — rastrear custo/tokens/quota por sessão — já está coberta pelos itens 35.2 (gasto contabilizado em código) e 16.7 (cotas por tenant), e o zylos não usa o Codex via statusline.
- Já no plano: 35.2, 35.1, 16.7, 25.2

✓ Agrega uso local de sessões do Codex lendo JSONL de ~/.codex/sessions por data, com leitura por cauda (tail) para arquivos grandes — `src/local-logs.ts` · `aggregateLocalUsage`
✓ Consulta logs_2.sqlite do Codex via node:sqlite (ou CLI sqlite3) para eventos codex.rate_limits — `src/codex-db.ts` · `readDbTelemetry`
✓ Fala JSON-RPC com o app-server do Codex (conta/rateLimits/read) e guarda snapshot em cache com refresh em processo desanexado (stale-while-revalidate) — `src/codex-appserver.ts` · `readAppServerTelemetry`
✓ Busca custos e uso na API Admin da OpenAI e agrega por modelo/line item — `src/openai-api.ts` · `fetchCosts`
✓ Instala/desinstala a statusline editando ~/.claude/settings.json atomicamente, salvando a statusline anterior para restauração — `src/install-statusline.ts` · `installStatusline`
✓ Guarda a chave de Admin com permissões 0600 e aceita chave via stdin para não aparecer em argv — `src/config.ts` · `saveConfig`
✓ Formata linhas de resumo com custo, tokens, sessões e quota restante — `src/format.ts` · `formatSummaryLine`
✓ Subcomandos CLI de configuração de exibição (layout, barras, idioma en/ko) — `src/configure.ts` · `setConfigOption`

### hauptsachenet/clickup-mcp — descartar

- Código: 54 arquivos, 90 KB; linguagens: ts 20 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F27 (27.1-27.6 servidor MCP completo), 27.24 (servidores MCP vindos de terceiros) e 32.9 (integridade de MCP) já cobrem o que é aproveitável; o resto é lógica específica do ClickUp

✓ Servidor MCP com transporte stdio e instruções pré-carregadas com os espaços ativos do ClickUp — `src/index.ts` · `initializeServer`
✓ Registro de ferramentas filtrado por modo de operação (read-minimal, read, write) — `src/index.ts` · `registerTaskToolsWrite`
✓ CLI de teste que invoca ferramentas registradas diretamente e valida parâmetros com esquema Zod — `src/cli.ts` · `main`
✓ Smoke test que fala JSON-RPC com o servidor real via stdio para validar initialize, tools/list e tools/call — `src/protocol-smoke.ts` · `rpc`
✓ Bloqueio de upload de arquivos que parecem credenciais (chaves SSH, .env, diretórios .aws/.kube) e de sistemas virtuais como /proc — `src/shared/attachments.ts` · `assertNotSecretFile`
✓ Classificação de anexos por magic bytes e detecção de imagem real antes do upload — `src/shared/attachments.ts` · `classifyFile`
✓ Recursos MCP com ResourceTemplate dinâmico para espaços ClickUp (clickup://space/{spaceId}) — `src/resources/space-resources.ts` · `registerSpaceResources`
✓ Paginação de comentários com cursor e teto de páginas para respeitar o orçamento de 100 chamadas/minuto da API — `src/shared/comments.ts` · `fetchAllTopLevelComments`

### heejkoo/awesome-diffusion-models — descartar

- Código: 50 arquivos, 9 KB; linguagens: py 3 arq., js 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O código é só um gerador de site estático que renderiza HTML de papéis a partir de db.json via template Jinja2 — `website/main.py` · `build_paper`
✓ Converte o README.md do repositório (lista de papers) em db.json por parsing de linhas Markdown — `website/convert.py` · `dmy_to_ymd`
✓ Segundo conversor, para a seção '# Resources' do README, gerando resource.json — `website/convert_resource.py` · `dmy_to_ymd`
✓ Modelagem de dados trivial do catálogo (Paper/Field/Task) sem lógica de ML — `website/main.py` · `find_all_fields`
✓ Template Jinja2 usado para renderizar as páginas docs/*.html — `template/template.html` · `template`
✓ Scripts de front-end do site são apenas utilitários de tooltip do Bootstrap — `template/sidebars.js` · `tooltipTriggerList`
✓ A maior parte do repositório é HTML gerado do catálogo de papers por área (visão, áudio, NLP, etc.) — `docs/index.html` · `index.html`

### google-deepmind/promptbreeder — indisponível

repositório inexistente ou privado
