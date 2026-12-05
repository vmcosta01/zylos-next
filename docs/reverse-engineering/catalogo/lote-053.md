# Catálogo — lote 053

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 1 · garimpar 4 · descartar 44 · indisponível 1 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [topoteretes/cognee-rs](https://github.com/topoteretes/cognee-rs) | analisar a fundo | Motor de memória/grafos de conhecimento em Rust real e maduro, com mecanismos concretos (chunking, grafo de código, extração sem LLM, memoriafy/distilação de lições) que vão além do que a F22 do plano cobre. |
| 2 | [vectorize-io/hindsight](https://github.com/vectorize-io/hindsight) | garimpar | Código real e robusto de memória semântica (Python/TS/Rust CLI) com observações consolidadas, knowledge banks e extensão de tenant, mas depende de PostgreSQL e o plano já cobre o núcleo de memória/RAG local (F22, 34.20) |
| 3 | [wynelson94/longhand](https://github.com/wynelson94/longhand) | garimpar | Código Python real e denso de memória local para agentes (parser de JSONL de Claude Code e Codex, replay de edições, recall, redação de segredos, MCP server) — mecanismos concretos que o F22 do plano cobre só parcialmente. |
| 4 | [xiaolai/tdd-guardian-for-claude](https://github.com/xiaolai/tdd-guardian-for-claude) | garimpar | Código JS real e robusto de portões de qualidade com hooks (PreToolUse/TaskCompleted), recibos vermelhos e merge de cobertura multi-formato — mecanismo de laço de qualidade do agente que o plano cobre apenas parcialmente (F14/F37). |
| 5 | [zjunlp/lightmem2](https://github.com/zjunlp/lightmem2) | garimpar | Apesar do nome, não é memória/RAG: é o TokenPilot, um conjunto de adaptadores (Claude Code, Codex, OpenCode, pi, DeepSeek, OpenClaw) com código real e testado de redução de contexto, eviction com overlay, prefixo estável de prompt e ferramenta de recuperação de conteúdo arquivado — mecanismo concreto que o plano só cobre de forma parcial (35.8/37.6). |
| 6 | [trailofbits/claude-code-devcontainer](https://github.com/trailofbits/claude-code-devcontainer) | descartar | É apenas um template de devcontainer/CLI shell para rodar o Claude Code em Docker; não há biblioteca nem mecanismo de memória/RAG reaproveitável em Rust. |
| 7 | [trailofbits/mewt](https://github.com/trailofbits/mewt) | descartar | mewt é um framework de mutation testing baseado em tree-sitter (Rust/C/C++/Go/JS/Solidity/Move/DAML/Ruby), sem nada de memória, embeddings ou RAG; a categoria antiga MEMORIA_E_RAG está errada. |
| 8 | [trailofbits/ruzzy](https://github.com/trailofbits/ruzzy) | descartar | Fuzzer coverage-guided para Ruby/C-extensions em Ruby (não Rust), sem relação com memória/RAG nem com qualquer pilar do zylos. |
| 9 | [trailofbits/trailmark](https://github.com/trailofbits/trailmark) | descartar | Ferramenta Python de análise estática de código (code graph via tree-sitter) para auditoria de segurança, não é memória/RAG de agentes e não há mecanismo reaproveitável que o plano não cubra. |
| 10 | [transformeroptimus/superagi](https://github.com/transformeroptimus/superagi) | descartar | Plataforma Python monolítica (FastAPI+Postgres+Celery+Next.js) de agentes AutoGPT-like; o pouco de memória/RAG é via vector DBs externos, sem mecanismo reaproveitável para o zylos em Rust, e usa `eval()` em configurações (risco grave). |
| 11 | [truelayer/reqwest-middleware](https://github.com/truelayer/reqwest-middleware) | descartar | Biblioteca madura de middleware HTTP (retry/tracing) já coberta pelo ecossistema padrão do plano; categoria MEMORIA_E_RAG não tem relação com o código. |
| 12 | [typesense/typesense](https://github.com/typesense/typesense) | descartar | Motor de busca vetorial/textual em C++ sob GPL, servidor completo e não biblioteca embutível; o que ele cobre (busca híbrida BM25+vetor, embeddings) já está coberto pelo F22 do plano. |
| 13 | [uclouvain/openjpeg](https://github.com/uclouvain/openjpeg) | descartar | Biblioteca C de codificação/decodificação JPEG 2000, sem qualquer relação com memória/RAG ou agentes de IA do zylos. |
| 14 | [ultracontext/ultracontext-python](https://github.com/ultracontext/ultracontext-python) | descartar | É apenas um cliente HTTP fino (httpx) para uma API SaaS de terceiros (api.ultracontext.ai); sem mecanismo próprio de memória/RAG, em Python, nada reaproveitável ao plano Rust local do zylos. |
| 15 | [unicode-org/icu](https://github.com/unicode-org/icu) | descartar | Biblioteca C/C++/Java de internacionalização Unicode; nada relacionado a memória, RAG ou agentes de IA. |
| 16 | [unicode-org/icu4x](https://github.com/unicode-org/icu4x) | descartar | Biblioteca de internacionalização (calendários, casing, colação, formatação) sem qualquer mecanismo de memória, embeddings ou RAG; categoria antiga errada e nada reaproveitável ao zylos. |
| 17 | [urbanmorph/mdshare](https://github.com/urbanmorph/mdshare) | descartar | Serviço web de compartilhamento de Markdown (Cloudflare Workers) com servidor/CLI MCP próprio, em TypeScript/JavaScript — nada de memória/RAG nem mecanismo reaproveitável ao núcleo Rust do zylos. |
| 18 | [utkarshjain98/claude-code-workflow](https://github.com/utkarshjain98/claude-code-workflow) | descartar | Repositório sem nenhum código real: apenas arquivos Markdown de skills e README, sem mecânica executável. |
| 19 | [v-khanna/obsidianbrain](https://github.com/v-khanna/obsidianbrain) | descartar | É um template de cofre Obsidian com dois hooks shell para Claude Code; não há código Rust, memória vetorial nem RAG — só Markdown, pastas .gitkeep e scripts de lembrete. |
| 20 | [valorisa/reverse-engineer-anything](https://github.com/valorisa/reverse-engineer-anything) | descartar | Não há código algum: só README, LICENSE e .gitignore, nenhum arquivo de código-fonte. |
| 21 | [vantainc/vanta-mcp-plugin](https://github.com/vantainc/vanta-mcp-plugin) | descartar | Não há nenhum código real: só arquivos de configuração e documentação (SKILL.md, plugin.json, README), zero bytes de código em qualquer linguagem. |
| 22 | [vellus-ai/sdlc-kit](https://github.com/vellus-ai/sdlc-kit) | descartar | Kit Python de vault Markdown/SQLite para plugin Claude, sem Rust nem mecanismo de memória/RAG reaproveitável ao zylos |
| 23 | [vindu939/gh-file-attach-plugin](https://github.com/vindu939/gh-file-attach-plugin) | descartar | Plugin em bash para anexar arquivos a issues do GitHub; nada de memória/RAG e nada em Rust, mecanismo trivial sem proveito ao plano. |
| 24 | [virustotal/yara-x](https://github.com/virustotal/yara-x) | descartar | YARA-X é um compilador e scanner de regras YARA para detecção de malware, sem qualquer relação com memória/RAG nem com as necessidades do zylos. |
| 25 | [wadizaatour/taskpilot](https://github.com/wadizaatour/taskpilot) | descartar | App Nuxt/Vue de lista de tarefas com gamificação local, sem qualquer relação com memória/RAG, Rust ou agentes de IA. |
| 26 | [websockets/ws](https://github.com/websockets/ws) | descartar | Biblioteca WebSocket madura em JavaScript (Node), sem relação com memória/RAG nem com o Rust do zylos; nada do domínio indicado. |
| 27 | [whatwg/html](https://github.com/whatwg/html) | descartar | O repositório é a fonte da especificação HTML (texto normativo, demos e scripts de navegação da página da spec), sem código de memória/RAG reaproveitável ao zylos. |
| 28 | [wojciechkapala/claude-chronicle](https://github.com/wojciechkapala/claude-chronicle) | descartar | É um único script Bash de hook do Claude Code que injeta resumos de tela (Codex Chronicle) no contexto da sessão — não há motor de memória/RAG real, apenas formatação de Markdown e controle de delta por last-seen. |
| 29 | [wukongsheld/cleanercat-mac](https://github.com/wukongsheld/cleanercat-mac) | descartar | Sem nenhum código real: é só um pacote de plugin/skills com arquivos Markdown e JSON, zero bytes de código em qualquer linguagem. |
| 30 | [x64dbg/x64dbg](https://github.com/x64dbg/x64dbg) | descartar | x64dbg é um depurador de código nativo para Windows em C++/Qt (e um experimento Qt cross-platform); não tem absolutamente nada de memória/RAG — a categoria antiga era um erro de classificação e nada daqui serve ao zylos. |
| 31 | [xhtoken/spark-mlx-llm](https://github.com/xhtoken/spark-mlx-llm) | descartar | Projeto Python/C++/Metal de inferência MLX para o modelo Spark2_5 no macOS, sem relação com memória/RAG e sem Rust reaproveitável ao zylos. |
| 32 | [xiaolai/echo-sleuth-for-claude](https://github.com/xiaolai/echo-sleuth-for-claude) | descartar | Ferramentas em shell/Python para minerar sessões JSONL do Claude Code e gerenciar arquivos de memória em Markdown — nada disso é Rust nem mecanismo novo para o plano |
| 33 | [xiph/flac](https://github.com/xiph/flac) | descartar | Codec de áudio FLAC em C/C++ sem qualquer relação com memória/RAG ou agentes; a categoria antiga é claramente um erro de triagem. |
| 34 | [xnhyacinth/hyco2](https://github.com/xnhyacinth/hyco2) | descartar | Pesquisa acadêmica em PyTorch de RAG generativo (embeddings de recuperação injetados no LLM) sem relação com o pipeline Rust de agentes do zylos e sem licença. |
| 35 | [xuyongfu/rag-anything-0630](https://github.com/xuyongfu/rag-anything-0630) | descartar | É um wrapper Python fino em cima de LightRAG e do binário MinerU, com chamadas via subprocess — nada portável para o Rust do zylos, e o conceito de RAG multimodal já está coberto no plano. |
| 36 | [yelp/detect-secrets](https://github.com/yelp/detect-secrets) | descartar | Código real e maduro, mas é ferramenta Python de detecção de segredos em código-fonte, sem relação com memória/RAG nem mecanismo reaproveitável que o plano do zylos não cubra (segredos já ficam no zylos-vault e mascaramento no 35.7). |
| 37 | [yiing99/knowmine-claude-plugin](https://github.com/yiing99/knowmine-claude-plugin) | descartar | Repositório sem nenhum código: apenas manifestos JSON, LICENSE e dois SKILL.md de documentação/marketing de plugin Claude. |
| 38 | [yinanli1917-cloud/searching-apple-notes](https://github.com/yinanli1917-cloud/searching-apple-notes) | descartar | RAG local de Apple Notes em Python (FastMCP + ChromaDB + Qwen3 embeddings) real, mas o zylos já planeja motor equivalente e mais completo em Rust (F22) e servidor MCP (27A) |
| 39 | [z-lab/flash-colreduce](https://github.com/z-lab/flash-colreduce) | descartar | Código Python/Triton real, mas é um kernel de redução colunar de softmax de atenção (otimização de inferência em GPU), sem qualquer relação com memória/RAG ou agentes; categoria antiga não condiz com o conteúdo. |
| 40 | [zero-to-mastery/url-shortener-ztm](https://github.com/zero-to-mastery/url-shortener-ztm) | descartar | Encurtador de URLs completo (axum/SQLite/Postgres, auth JWT, templates, testes), sem qualquer relação com memória/RAG nem com agentes de IA. |
| 41 | [zhubit/cowork-semantic-search](https://github.com/zhubit/cowork-semantic-search) | descartar | RAG semântico real, mas em Python (FastMCP + LanceDB + SentenceTransformer) e funcionalmente já coberto pela fase F22 do plano, que fará o mesmo em Rust (sqlite-vec, BM25+RRF, reindexação incremental). |
| 42 | [zilliztech/claude-context](https://github.com/zilliztech/claude-context) | descartar | RAG de código TypeScript dependente de Milvus/Zilliz Cloud; o zylos já tem F22 com embeddings ONNX locais e sqlite-vec, sem serviço externo. |
| 43 | [zoom/arlo-meeting-assistant](https://github.com/zoom/arlo-meeting-assistant) | descartar | Aplicação React/Node específica de Zoom para assistência a reuniões (OAuth Zoom, RTMS, transcrição) sem nenhum mecanismo de memória/RAG real reaproveitável pelo zylos. |
| 44 | [zoom/meetingsdk-windows-local-recording-container-sample](https://github.com/zoom/meetingsdk-windows-local-recording-container-sample) | descartar | Sample C++/Windows do Zoom SDK para entrar em reunião e gravar localmente dentro de container; nada relacionado a memória/RAG nem a qualquer componente do zylos. |
| 45 | [zoom/node.js-chatbot-cli](https://github.com/zoom/node.js-chatbot-cli) | descartar | É um gerador de scaffolding de bots em JavaScript (copiar templates de npm para criar projetos), sem nada de memória, RAG, agentes ou chatbot de verdade. |
| 46 | [zoom/rtms-meeting-assistant-starter-kit](https://github.com/zoom/rtms-meeting-assistant-starter-kit) | descartar | Starter kit Zoom RTMS em JavaScript para resumir reuniões via OpenRouter; nada de memória/RAG ou mecanismo reaproveitável para o zylos, sem licença. |
| 47 | [zoom/sample-registration-app](https://github.com/zoom/sample-registration-app) | descartar | App de exemplo da Zoom (Express/Handlebars/Mongoose) para inscrição em webinars; nada relacionado a memória/RAG ou agentes. |
| 48 | [zoom/server-to-server-oauth-starter-api](https://github.com/zoom/server-to-server-oauth-starter-api) | descartar | Starter em JavaScript/Express para OAuth servidor-a-servidor do Zoom com proxy de CRUD de reuniões/webinars/usuários — nada de memória/RAG nem mecanismo reaproveitável para o zylos. |
| 49 | [zoom/videosdk-linux-raw-recording-sample](https://github.com/zoom/videosdk-linux-raw-recording-sample) | descartar | Amostra C++ oficial do Zoom Video SDK para gravar vídeo/áudio bruto de reuniões no Linux; mecanismo específico do Zoom, sem relação com agentes de IA, memória/RAG ou qualquer fase do plano do zylos. |
| 50 | [ultracontext/ultra](https://github.com/ultracontext/ultra) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### topoteretes/cognee-rs — analisar a fundo

- Código: 1704 arquivos, 86 KB; linguagens: rs 720 arq., java 45 arq., py 41 arq., sh 37 arq., ts 15 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (LICENSE-APACHE e LICENSE-MIT na raiz))
- Serve ao zylos: A F22 cobre RAG semântico local (ONNX + sqlite-vec + híbrido), mas o cognee-rs traz peças além disso: grafo de código determinístico determinístico sobre repositório (útil ao code mode/F30 e ao coordenador de projetos F31 como mapa estrutural), extração de grafo sem LLM como fallback barato, chunking estruturado com contadores de token e o mecanismo de 'memify' que destila sessões em lições/skills versionadas — análogo direto ao item 32.6/34.20 do plano e ao 30.8. Vale garimpar o `code-graph`, o `chunking` e a ideação de destilação de memória como referências de implementação.
- Já no plano: parcialmente: F22 (22.1–22.8) cobre embeddings/índice vetorial/busca híbrida; 32.6 e 34.20 cobrem curador de memória e camadas; grafo de código e extração sem LLM não têm fase dedicada (aproximação de F30/F31)

✓ Pipeline de chunking com hierarquia palavra→frase→parágrafo em tokens, trait `Chunker` plugável com implementações (texto, recursivo/langchain, CSV, JSON list, overlap) e contadores de token plugáveis (Word/HuggingFace/TikToken), compilável para wasm32 — `crates/chunking/src/lib.rs` · `Chunker`
✓ Grafo de código determinístico gerado a partir de snapshots do enola: roda `enola --generate`, mapeia fatos em 15 tipos de nós de código, resolve arestas tipadas e escreve no grafo, com testes golden que exigem paridade byte a byte com a saída Python — `crates/code-graph/src/lib.rs` · `load_code_graph`
✓ Índice de contexto global (resumos de bucket e raiz acima do dataset) com método configurável (`GlobalContextIndexMethod`) e opções de índice via LLM — `crates/cognify/src/lib.rs` · `build_global_context_index`
✓ Memify/estágio 'improve': distilação de sessões em lições persistidas no grafo de conhecimento (`ProposedLesson`, `WrittenLesson`), aplicação de pesos de feedback e construção de subespaço de verdade (`build_truth_subspace`) — `crates/cognify/src/lib.rs` · `distill_sessions_in_knowledge_graph`
✓ Política de roteamento de cognify decide a rota de tarefa por item de dado (CODE, CODE_REPO etc.), com `CognifyRoute` e `CodeRepoLoadMode` — `crates/cognify/src/lib.rs` · `cognify_route_for`
✓ CLI completa (add, cognify, search, remember, recall, forget, export COGX, vector-reindex, edge-reindex, bench) sobre um `ComponentManager` com configuração estrita e teardown ordenado — `crates/cli/src/main.rs` · `ComponentManager`
✓ Reparo de arestas órfãs após queda do processo: `edge-reindex` encontra `EdgeType` sem linha vetorial e re-embute, documentando inclusive o chão constante de arestas estruturais sem vetor — `crates/cli/src/cli.rs` · `EdgeReindexArgs`
✗ Backends de extração de grafo sem LLM (`GraphBackendFactory`/`register_graph_backend`), incluindo `MockChunkGraphExtractor`, com backend resolvido via opções de cognify ou registro de componentes — `crates/cognify/src/lib.rs` · `GraphBackendFactory`

### vectorize-io/hindsight — garimpar

- Código: 5651 arquivos, 194 KB; linguagens: py 1013 arq., ts 400 arq., go 271 arq., tsx 155 arq., sh 56 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O motor de consolidação de observações (fatos brutos viram observações duráveis com história versionada) e o espelhamento do bank como pasta markdown viva são ideias concretas para a F22/34.20. O padrão de extensão de tenant e a sonda prévia de bind de porta do daemon servem de referência para F16 e F20. O código é Python/Postgres, então só os mecanismos e o esquema migram, não o código.
- Já no plano: F22 (22.1-22.8), 34.20 (memória em três camadas), 16.1-16.3 (tenant), 20.1/20.3 (daemon/serviço), 27.1 (MCP)

✓ Motor de memória MemoryEngine é instanciado e servido por FastAPI/uvicorn com MCP opcional montado em /mcp — `hindsight-api-slim/hindsight_api/server.py` · `create_app`
✓ Servidor embutido roda o MemoryEngine numa thread em segundo plano com porta livre automática e providers groq/openai/ollama/gemini — `hindsight-all/hindsight/server.py` · `start_server`
✓ CLI em Rust com subcomandos para banks, memórias, documentos, entidades, mental models, webhooks, auditoria e TUI — `hindsight-cli/src/main.rs` · `Commands`
✓ Subcomando Fs espelha as páginas de um bank como pasta local de arquivos markdown vivos — `hindsight-cli/src/main.rs` · `FsCommands`
✓ Daemonizacão do serviço de API com resolve de host/porta, sonda prévia de bind de porta para evitar tempestade de reinício e tratamento de SIGINT/SIGTERM — `hindsight-api-slim/hindsight_api/main.py` · `resolve_daemon_host_port`
✓ Modo multi-inquilino via extensão TenantExtension carregada no servidor e injetada no MemoryEngine — `hindsight-api-slim/hindsight_api/server.py` · `TenantExtension`
✓ Wrapper Node gerencia ciclo de vida do daemon local (profile create --merge, start, polling de /health, stop com timeout) — `hindsight-all-npm/src/server.ts` · `HindsightServer`
✓ Diversas migrações Alembic mostram evolução real do esquema: memórias com chunks, observações com história, índice vetorial por bank e fila de manutenção de grafo — `hindsight-api-slim/hindsight_api/alembic/versions/d5e6f7a8b9c0_add_bank_internal_id_and_per_bank_hnsw.py` · `upgrade`

### wynelson94/longhand — garimpar

- Código: 170 arquivos, 211 KB; linguagens: py 57 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O F22 do zylos cobre embeddings ONNX, sqlite-vec e busca híbrida, mas não cobre os mecanismos que este repo tem maduros: replay de estado de arquivo a partir de edições gravadas, triagem/drift de tipos desconhecidos do transcript (row do doctor), ingestão de rollouts do Codex como segunda fonte, e redação de segredos no ingest. Vale garimpar parser e replay como referência de design para o rastro bruto (34.20) e a camada de memória em três camadas.
- Já no plano: F22 (22.1–22.5), parcialmente 34.20 e 35.7; replay de edições e ingestão de transcripts externos (Claude Code/Codex) não estão no índice

✓ Parser JSONL de sessões do Claude Code que preserva tool calls, thinking e edições verbatim, com limites anti-OOM e triagem de tipos desconhecidos (KNOWN_SKIP_ENTRY_TYPES / TRIAGED_UNKNOWN_ENTRY_TYPES) — `longhand/parser.py` · `JSONLParser`
✓ Adaptador que ingere rollouts JSONL do Codex Desktop (~/.codex/sessions) no mesmo modelo de Event, com namespaces 'codex:' e detecção de subagentes — `longhand/codex.py` · `CodexAdapter`
✓ ReplayEngine reconstrói o estado de um arquivo em qualquer ponto da sessão aplicando edições Edit/Write/MultiEdit em sequência — `longhand/replay.py` · `ReplayEngine`
✓ Redação opt-in de segredos por padrão (AWS, GitHub, OpenAI, JWT, cartão com Luhn) aplicada no parse, antes de SQLite e índice vetorial — `longhand/redaction.py` · `redact_event`
✓ Servidor MCP completo de leitura sobre o arquivo local (busca semântica com Chroma/ONNX, timeline, replay, reconcile) com anotações readOnlyHint — `longhand/mcp_server.py` · `recall_project_status`
✓ Servidor MCP leve alternativo de recuperação por palavra-chave, sem modelo vetorial, com orçamento de scan via set_progress_handler — `longhand/lightweight_mcp.py` · `get_session_timeline`
✓ Pipeline de recall com extração de episódios, inferência de projeto e buscas de episódios/segmentos — `longhand/recall/recall_pipeline.py` · `staleness_banner`
✓ Instalação de hooks SessionEnd/Stop no Claude Code para ingestão ao fim da sessão e live-tail por turno, com detecção de hook obsoleto — `longhand/setup_commands.py` · `hook_install`

### xiaolai/tdd-guardian-for-claude — garimpar

- Código: 135 arquivos, 120 KB; linguagens: js 8 arq., py 1 arq.; licença detectada: LICENSE: ISC License  (modelo: ISC License (LICENSE))
- Serve ao zylos: O mecanismo de portões ligados a gatilhos do laço do agente (antes de commit/push/fim de tarefa), com negação estruturada e bypass explícito, enriquece o F14.3/F37.3; a classificação teste-falhou vs. ambiente-quebrou e o baseline de cobertura 'no-decrease' servem ao F37.1 (zylos cuidando dos próprios PRs) e ao F13.5 (detector de simulação). O conceito de recibo vermelho assinado/fingerprinted dialoga com os recibos HMAC do 35.1.
- Já no plano: parcial: F14 (14.1, 14.3, 14.5), F37.3, F13.5, 35.1

✓ Hook PreToolUse que classifica comandos Bash de commit/push e nega (ou avisa) se as lanes exigidas não têm passe fresco, com bypass por variável de ambiente — `scripts/tdd-guardian/pretool_guard.js` · `main`
✓ CLI de recibos vermelhos que roda a lane, faz fingerprint SHA-256 dos arquivos de teste antes/depois e recusa gravar se arquivos mudaram durante o run — `scripts/tdd-guardian/receipt.js` · `cmdRecord`
✓ Hook TaskCompleted que roda lanes, aplica portão de cobertura (modos absolute/no-decrease com baseline por branch e criticalPaths) e verifica recibos — `scripts/tdd-guardian/taskcompleted_gate.js` · `runCoverageGate`
✓ Parser e merge de múltiplos formatos de cobertura (lcov, cobertura, jacoco, go-cover, istanbul, coverage-py, clover, simplecov) com convenção null = não medido — `scripts/tdd-guardian/lib/coverage.js` · `mergeReports`
✓ Classificação de resultado de execução distinguindo falha de teste de falha de ambiente/runner, com heurísticas de upgrade por stderr e parsers de contagem por runner — `scripts/tdd-guardian/lib/exec.js` · `classify`
✓ Esquema de config v2 com lanes (tiers de teste) ligadas a gatilhos taskCompleted/commit/push/manual, migração v1→v2 preservando comportamento e validação estrita de criticalPaths — `scripts/tdd-guardian/lib/config.js` · `migrate`
✓ Escrita de recibos sob lock com recusa em sobrescrever recibo válido por um inválido, evitando perder evidência em re-runs — `scripts/tdd-guardian/receipt.js` · `updateReceipts`
✓ CI que atesta via hash de conteúdo SHA-256 que artefatos de linguagem natural não mudaram desde a pontuação registrada — `scripts/ci/nl-artifacts-hash.py` · `compute`

### zjunlp/lightmem2 — garimpar

- Código: 986 arquivos, 41 KB; linguagens: ts 531 arq., mjs 10 arq., sh 6 arq., vue 3 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de eviction com overlay persistido, IDs estáveis por segmento e a ferramenta de recuperação (dataKey/startLine/endLine) enriqueceria os itens 35.8 (contexto em 3 camadas) e 37.6 (/contexto e /compactar) com a ideia de arquivar conteúdo podado em vez de descartá-lo. O padrão de prefixo estável de prompt com linhas voláteis separadas também serve à eficiência de tokens do 25.2. São TypeScript, então seria reimplementação em Rust, não dependência direta.
- Já no plano: 35.8, 37.6, 25.2, F22 (parcialmente)

✓ Runtime do OpenCode aplica prefixo estável de sistema, overlay de eviction persistido por sessão e redução before-call com memo persistido em stateDir — `components/adapters/opencode/src/runtime.ts` · `OpenCodeTokenPilotRuntime`
✓ Runtime do pi registra seção de protocolo de recuperação no prompt e ferramenta nativa memory_fault_recover sobre um resolvedor compartilhado — `components/adapters/pi/src/runtime.ts` · `PiTokenPilotRuntime`
✓ Ferramenta de recuperação aceita dataKey, startLine e endLine para recuperar parcialmente payload arquivado por notice de trimming — `components/adapters/pi/src/runtime.ts` · `RECOVERY_TOOL_SCHEMA`
✓ Adaptador Claude Code expõe gateway local com comandos serve/start/stop/restart/status e daemon de fundo — `components/adapters/claude-code/src/cli.ts` · `startClaudeCodeGatewayRuntime`
✓ Adaptador Codex roda proxy do protocolo Responses com estimator de estado de tarefa configurável por env — `components/adapters/codex/src/cli.ts` · `startCodexResponsesProxy`
✓ Plugin DeepSeek (Cordis) encadeia pre-steps de eviction e cleaner na frente do handler de compaction nativo, com skip se o cleaner reclamou o payload — `components/adapters/deepseek-harness/src/index.ts` · `registerEvictionPreStep`
✓ Plugin OpenClaw registra engine de contexto em camadas, hooks de tool call e ferramenta de recuperação de memória com falha recuperável — `components/adapters/openclaw/src/index.ts` · `registerMemoryFaultRecoverTool`
✓ Resumo de redução distingue caracteres salvos por passe (passSavedChars) e grava turn binding com modelo e blocos alterados — `components/adapters/pi/src/runtime.ts` · `passSavedChars`

### trailofbits/claude-code-devcontainer — descartar

- Código: 12 arquivos, 39 KB; linguagens: sh 1 arq., py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — é infraestrutura de ambiente de desenvolvimento (Docker/devcontainer + shell scripts), não código de memória, RAG ou agente; o zylos já tem sandbox próprio (F17) e não usa devcontainers.
- Já no plano: não

✓ CLI em bash `devc` que instala template, sobe, reconstrói e destrói devcontainers com devcontainer CLI e jq — `install.sh` · `cmd_template`
✓ Verifica se a configuração do devcontainer pede SYS_ADMIN/privileged e falha fechando o contêiner se pedir — `install.sh` · `check_no_sys_admin`
✓ Preserva montagens customizadas de devcontainer.json ao reinstalar o template, extraídas com jq para arquivo temporário — `install.sh` · `extract_mounts_to_file`
✓ Após subir o contêiner, inspeciona o contêiner real e o para se ganhar privilégios que derrotam o mount read-only — `install.sh` · `devcontainer_up`
✓ Python pós-instalação que semeia ~/.claude.json para pular o onboarding quando CLAUDE_CODE_OAUTH_TOKEN está definido — `post_install.py` · `setup_onboarding_bypass`
✓ Configura o Claude Code com modo bypassPermissions em settings.json dentro do contêiner — `post_install.py` · `setup_claude_settings`
✓ Escreve .tmux.conf com histórico de 200k linhas, mouse e teclas vi — `post_install.py` · `setup_tmux_config`
✓ Corrige ownership de volumes montados via sudo chown para uid/gid do contêiner — `post_install.py` · `fix_directory_ownership`

### trailofbits/mewt — descartar

- Código: 451 arquivos, 57 KB; linguagens: rs 85 arq., h 40 arq., c 21 arq., js 14 arq., sh 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada para memória/RAG. O único cruzamento tangencial seria a mecânica de mutation testing como idea de verificação de testes (34.x), mas o plano não tem fase de mutation testing e não é lacuna atual.
- Já no plano: não

✓ CLI de campanha de mutação com subcomandos Init, Run, Mutate, Results, Status, Test, Purge — `src/core/cli.rs` · `Commands`
✓ Motor por linguagem que gera mutantes via AST do tree-sitter (troca de operadores, condições true/false, remoção de !) — `src/languages/cpp/engine.rs` · `CppLanguageEngine`
✓ Executa campanha de mutação agrupando alvos por comando de teste e rodando baseline por grupo — `src/core/cmds/run.rs` · `execute_run`
✓ Runner de testes que roda mutantes contra o comando de teste configurado — `src/core/cmds/run.rs` · `TestRunner`
✓ Persistência dos mutantes e resultados em SQLite via sqlx (migrations/001_init.sql e .sqlx/) — `src/lib.rs` · `SqlStore`
✓ Trait de extensão por linguagem com método mutate para gerar Mutants — `src/lib.rs` · `LanguageEngine`
✓ Mutante representado como substituição parcial de texto com byte_offset e line_offset — `src/languages/daml/engine.rs` · `PartialMutant`
✓ Registro de resolvedores de linguagem (Rust, Go, JS, Solidity, Move, DAML, Ruby, C++) — `src/main.rs` · `LanguageRegistry`

### trailofbits/ruzzy — descartar

- Código: 31 arquivos, 38 KB; linguagens: rb 6 arq., c 2 arq., sh 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Expõe Ruzzy.fuzz que roda libFuzzer como biblioteca via LLVMFuzzerRunDriver chamando um proc Ruby por entrada — `lib/ruzzy.rb` · `fuzz`
✓ FuzzedDataProvider divide bytes do fuzzer em valores tipados, consumindo strings do início e inteiros do fim do buffer, no estilo libFuzzer — `lib/ruzzy/fuzzed_data_provider.rb` · `consume_int_in_range`
✓ Monkey-patch das operações de Integer para emitir cobertura de comparação/divisão via SanitizerCoverage — `lib/ruzzy/hooks.rb` · `c_trace_cmp8`
✓ Sintetiza strings de exemplo a partir do AST de Regexp para dar cobertura a padrões de regex no fuzzer — `lib/ruzzy/regex_samples.rb` · `sample_for`
✓ Extensão C registra contadores de 8 bits e tabela de PCs e usa hooks de evento do Ruby para cobertura de branches — `ext/cruzzy/cruzzy.c` · `event_hook_branch`
✓ extconf localiza e funde libFuzzer e ASan/UBSan em uma única biblioteca para LD_PRELOAD/DYLD_INSERT_LIBRARIES — `ext/cruzzy/extconf.rb` · `merge_sanitizer_libfuzzer_lib`
✓ Entrypoint do contêiner pré-carrega o runtime ASan+libFuzzer antes do Ruby — `entrypoint.sh` · `RUZZY_ARGV0`

### trailofbits/trailmark — descartar

- Código: 1072 arquivos, 93 KB; linguagens: py 242 arq., js 14 arq., c 11 arq., h 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — é uma ferramenta de análise estática de segurança em Python, não um sistema de memória/RAG; o zylos já cobre código/LSP e índice semântico em F22, 37.18 e 34.21.
- Já no plano: 22.x (RAG/memória), 37.18 (LSP/inteligência de código), 34.21 (índice de ferramentas) — nada dele cobre análise estática, que não é objetivo do zylos

✓ CLI que parseia código-fonte em grafos consultáveis, com comandos analyze, diff, entrypoints, augment e binary — `src/trailmark/cli.py` · `build_parser`
✓ Container de grafo de código com nós, arestas, anotações, call sites e snapshots versionados com digest de fontes — `src/trailmark/models/graph.py` · `CodeGraph`
✓ API pública de parse que resolve parsers por linguagem e faz merge de grafos de diretórios — `src/trailmark/parse.py` · `parse_directory`
✓ Geração de diagramas Mermaid a partir do grafo (call graph, hierarquia de classes, dependências de módulos) — `src/trailmark/diagram.py` · `emit_call_graph`
✓ ~45 parsers front-end por linguagem baseados em tree-sitter, incluindo Rust — `src/trailmark/parsers/rust/parser.py` · `RustParser`
✓ Motor de consultas sobre o grafo construído a partir do diretório analisado — `src/trailmark/query/api.py` · `QueryEngine`
✗ Motor de grafo em SQLite para persistir/consultar o grafo de código — `src/trailmark/storage/graph_store.py` · `graph_store`

### transformeroptimus/superagi — descartar

- Código: 771 arquivos, 68 KB; linguagens: py 306 arq., js 56 arq., sh 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cria agentes com configuração persistida em pares chave/valor e dispara execuções via Celery — `superagi/controllers/api/agent.py` · `create_run`
✓ Avalia valores de configuração do agente com `eval()` do Python, incluindo listas de goals e constraints — `superagi/models/agent.py` · `eval_agent_config`
✓ Na inicialização semeia workflows de agente prontos (goal-based, task-based, sales, recruitment, coding) — `main.py` · `startup_event`
✓ Server de API FastAPI com JWT e CORS liberado para `*`, roteando agents, toolkits, knowledges e vector DBs — `main.py` · `create_access_token`
✓ Agendamento de agentes com recorrência, expiração por data e por número de execuções — `superagi/controllers/agent.py` · `create_and_schedule_agent`
✓ CLI que só orquestra subprocessos (uvicorn, Celery, npm) e pede nome/goals por input interativo — `cli2.py` · `run_server`
✓ Instalação de dependências de ferramentas por diretório (requirements.txt/requirements_apt.txt por tool) executada via shell — `install_tool_dependencies.sh` · `requirements_apt.txt`

### truelayer/reqwest-middleware — descartar

- Código: 49 arquivos, 46 KB; linguagens: rs 14 arq.; licença detectada: sem arquivo de licença (modelo: MIT OU Apache-2.0 (LICENSE-MIT e LICENSE-APACHE presentes; o resumo dizia 'sem arquivo de licença', incorreto))
- Serve ao zylos: Nada essencial: é utilitário HTTP genérico, não memória/RAG. No máximo o retry com backoff e o tracing OTEL seriam dependências de conveniência nas chamadas HTTP do gateway, já presumíveis no plano.
- Já no plano: não

✓ Client wrapper que executa uma cadeia de middlewares em cada requisição — `reqwest-middleware/src/client.rs` · `ClientWithMiddleware`
✓ Trait de middleware com método async handle que encaminha via Next — `reqwest-middleware/src/middleware.rs` · `Middleware`
✓ Retry com política configurável e backoff exponencial com jitter — `reqwest-retry/src/middleware.rs` · `RetryTransientMiddleware`
✓ Classificação de erros transientes para decidir retry — `reqwest-retry/src/retryable.rs` · `Retryable`
✓ Middleware de tracing OpenTelemetry com span builder customizável — `reqwest-tracing/src/lib.rs` · `TracingMiddleware`
✓ Inicializadores de requisição que injetam extensões/autenticação — `reqwest-middleware/src/req_init.rs` · `RequestInitialiser`
✓ Erro com utilitários para remover informação sensível da URL — `reqwest-middleware/src/error.rs` · `without_url`
✓ Integração tower_service implementada sobre o cliente com middleware — `reqwest-middleware/src/client.rs` · `tower_service`

### typesense/typesense — descartar

- Código: 511 arquivos, 574 KB; linguagens: h 103 arq., cpp 77 arq., ts 33 arq., sh 8 arq., hpp 5 arq.; licença detectada: GPL (modelo: GPL-3.0 (LICENSE.txt; resumo indica GPL) — incompatível com incorporação de código no zylos)
- Serve ao zylos: nada diretamente: é um servidor C++ sob GPL, não uma biblioteca Rust embutível; a arquitetura (índice invertido + HNSW + analytics) é inspiração, não código reaproveitável. A fase F22 já cobre embeddings locais ONNX, índice vetorial sqlite-vec e busca híbrida BM25+vetor no zylos-rag.
- Já no plano: F22 (22.1 embeddings ONNX, 22.2 índice vetorial, 22.3 busca híbrida, 22.4 fatiamento); benchmark de RAG em 22.6

✓ Servidor de busca completo: singleton CollectionManager inicializa a Store no disco, cria coleções com campos tipados e índice, e faz load na subida — `src/main/main.cpp` · `CollectionManager`
✓ Busca textual com prefixo, typos, infix, sinônimos, facets, group_by, cutoff e ordenação, tudo empacotado na struct search_args usada pelo índice — `include/index.h` · `search_args`
✓ Busca vetorial híbrida embutida no índice via hnswlib (include de hnswlib.h e campo vector_query em search_args) — `include/index.h` · `vector_query_t`
✓ Trie própria (adi_tree) para ranquear agregações por chave, com index/rank/remove por seq_id — `src/adi_tree.cpp` · `adi_tree_t`
✓ Analytics de busca e eventos de documento com rate limit por IP, persistência em banco e envio ao líder do raft — `src/analytics_manager.cpp` · `AnalyticsManager`
✓ Pipeline de indexação de registros guarda doc antigo/novo, resultado de embedding e status do embedding por registro — `include/index.h` · `index_record`
✓ Harness de testes E2E que sobe servidores single/multi-node, reinicia com snapshot e roda fases em paralelo com Bun — `api_tests/src/index.ts` · `TypesenseTestRunner`
✗ Embedders e modelos de conversa são gerenciados por módulos próprios (embedder_manager.h, conversation_model_manager.h), mas os trechos desses arquivos não vieram no resumo — `include/embedder_manager.h` · `nenhum símbolo literal disponível no trecho`

### uclouvain/openjpeg — descartar

- Código: 468 arquivos, 93 KB; linguagens: c 174 arq., h 112 arq., java 15 arq., cpp 14 arq., sh 7 arq.; licença detectada: BSD (modelo: BSD 2-cláusulas)
- Serve ao zylos: nada
- Já no plano: não

✓ Escreve índice estruturado do codestream em arquivo texto, com posições e distorção por tile/pacote — `src/bin/jp2/index.c` · `write_index_file`
✓ Conversão de espaço de cor sYCC/ICC/CMYK para RGB nas ferramentas de linha de comando — `src/bin/common/color.c` · `color_sycc_to_rgb`
✓ Define os formatos de arquivo suportados pelos conversores (PXM, BMP, TIF, PNG, RAW etc.) — `src/bin/common/format_defs.h` · `PNG_DFMT`
✓ Suporte a streaming progressivo JPIP com cache e sessões no lado servidor/cliente — `src/lib/openjpip/session_manager.c` · `session_manager`
✓ Fuzzers de decodificação J2K/JP2 integrados ao OSS-Fuzz — `tests/fuzzers/opj_decompress_fuzzer_J2K.cpp` · `LLVMFuzzerTestOneInput`
✓ Sparse array para regiões de imagem esparsas dentro da biblioteca — `src/lib/openjp2/sparse_array.c` · `opj_sparse_array_int32`
✗ Biblioteca central de JPEG 2000 com codec, wavelet DWT, entropia MQC e gerenciamento de tiles — `src/lib/openjp2/openjpeg.c` · `opj_codestream_info_t`

### ultracontext/ultracontext-python — descartar

- Código: 9 arquivos, 15 KB; linguagens: py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (memória/RAG local é coberto por F22 e 34.20, ambos com motores próprios locais; este repositório é só cliente de SaaS externo)

✓ Cliente sincrono que faz requisições HTTP com httpx para a API pública https://api.ultracontext.ai, com chave via header Authorization Bearer — `ultracontext/client.py` · `UltraContext`
✓ Operações de contexto são CRUD remoto: criar, listar, fazer append, atualizar e excluir mensagens em /contexts no servidor externo — `ultracontext/client.py` · `append`
✓ Fork de contexto é apenas parâmetro enviado ao serviço remoto (from_, version, at, before), sem lógica local de versionamento — `ultracontext/client.py` · `create`
✓ Cliente assíncrono que espelha o síncrono usando httpx.AsyncClient, mesmo CRUD remoto — `ultracontext/client.py` · `AsyncUltraContext`
✓ Tipos são apenas TypedDicts de resposta (Context, Message, Version), sem qualquer implementação de índice, embedding ou busca — `ultracontext/types.py` · `GetContextResponse`
✓ Tratamento de erro limitado a levantar exceção com status/URL/corpo da resposta HTTP — `ultracontext/exceptions.py` · `UltraContextHttpError`

### unicode-org/icu — descartar

- Código: 14069 arquivos, 42 KB; linguagens: java 814 arq., h 590 arq., cpp 569 arq., py 35 arq., c 30 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa transliteração e formatação de datas por locale em C++ (exemplo, não biblioteca de agentes) — `icu4c/source/samples/translit/main.cpp` · `Transliterator::createInstance`
✓ Ferramenta Python que gera regras de build dos dados binários do ICU (makefile ou execução direta) — `icu4c/source/python/icutools/databuilder/__main__.py` · `Config`
✓ Ferramenta Java de manutenção de mapeamento de códigos ISO 4217 de moedas — `tools/currency/src/com/ibm/icu/dev/tool/currency/Main.java` · `checkData`
✓ Ferramenta Java que gera relatórios HTML a partir de logs do errorprone no Maven — `icu4j/tools/errorprone_report/src/main/java/com/ibm/icu/dev/tool/errorprone/Main.java` · `ErrorProneReport`
✓ Script shell que desempacota jars de dados (icudata, icutzdata, testdata) nos módulos icu4j — `icu4j/extract-data-files.sh` · `icudata.jar`
✓ Script de empacotamento de binários Windows do ICU em zip via 7-Zip — `icu4c/packaging/distrelease.ps1` · `Compress-7Zip`
✓ Script de release icu4j que coleta relatórios de API com ferramentas com.ibm.icu.dev.tool.docs — `icu4j/releases_tools/api_reports.sh` · `CollectAPI`
✓ Script Python simples que lista arquivos com BOM UTF-8 na árvore — `icu4c/as_is/bomlist.py` · `os.walk`

### unicode-org/icu4x — descartar

- Código: 11441 arquivos, 53 KB; linguagens: rs 1041 arq., hpp 393 arq., h 391 arq., mjs 209 arq., dart 199 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Formata datas em mais de uma dúzia de calendários via DateTimeFormatter com field sets tipados — `components/datetime/src/lib.rs` · `DateTimeFormatter`
✓ Implementa conversão entre calendários (ISO, indiano, budista etc.) com o tipo Date e trait Calendar — `components/calendar/src/lib.rs` · `Date`
✓ Colação sensível a locale com níveis de força (primária, secundária, terciária) — `components/collator/src/lib.rs` · `Collator`
✓ Mapeamento de caixa Unicode com CaseMapper e opções de titlecase — `components/casemap/src/lib.rs` · `CaseMapper`
✓ Estruturas compactas de dados Unicode (tries de code point e listas de inversão) — `components/collections/src/lib.rs` · `CodePointTrie`
✓ Formatação de decimais por locale com sistemas de numeração alternativos — `components/decimal/src/lib.rs` · `DecimalFormatter`
✓ Gerenciamento de dados de locale via DataProvider com fallback e blobs — `components/icu/src/lib.rs` · `BlobDataProvider`

### urbanmorph/mdshare — descartar

- Código: 208 arquivos, 54 KB; linguagens: ts 68 arq., tsx 12 arq., mjs 4 arq., js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um serviço SaaS de hospedagem/compartilhamento de Markdown, não memória/RAG; o padrão CLI+MCP no mesmo pacote e o base_hash de escrita otimista já são cobertos pelos itens 27.1/27.2 do plano.
- Já no plano: não (nada do repositório é coberto; os padrões genéricos já aparecem em 27.1, 27.2)

✓ Pacote único que atua como servidor MCP stdio quando iniciado sem argumentos ou como CLI quando recebe comando — `mcp/index.js` · `serve`
✓ Servidor MCP stdio que expõe as ferramentas de TOOLS via ListToolsRequestSchema/CallToolRequestSchema — `mcp/src/server.js` · `StdioServerTransport`
✓ Núcleo de ferramentas compartilhado entre CLI e servidor MCP (upload_markdown, read_document, update_document) para não divergirem, com store local de chaves admin em JSON 0600 — `mcp/src/core.js` · `handleTool`
✓ CLI com comandos upload/read/link/revoke/expire/comments/versions que chama handleTool, com códigos de saída 0/1/2 — `mcp/src/cli.js` · `COMMANDS`
✓ Portão de autorização por query ?key nas rotas da API de documentos, com 404/410/403 e exclusão de documento expirado — `lib/authorize.ts` · `authorize`
✓ Concorrência otimista em escrita de documento via hash de conteúdo (header x-base-hash); write defeso não sobrescreve — `lib/base-hash.ts` · `isStaleWrite`
✓ Broadcast de atualização de documento a clientes WebSocket via Durable Object após escritas na API — `lib/broadcast.ts` · `broadcastUpdate`

### utkarshjain98/claude-code-workflow — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (F37.12 cobre skills completas, mas de forma própria e executável)

✗ Árvore contém 8 arquivos, todos .md ou LICENSE, com zero bytes de código em qualquer linguagem — `README.md` · `README`
✗ Skills são definições em Markdown para o Claude Code (checkpoint, context, diff-review, rollback, scope, verify), não implementação — `skills/checkpoint/SKILL.md` · `SKILL.md`
✗ Sem Cargo.toml, crate Rust ou módulo compilável no repositório — `LICENSE` · `LICENSE`

### v-khanna/obsidianbrain — descartar

- Código: 44 arquivos, 2 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook SessionStart em bash que apenas emite mensagem de contexto sugerindo /brain-triage e /brain-record; não escreve nada nem bloqueia — `hooks/brain-session-start.sh` · `BRAIN_DIR`
✓ Hook Stop que conta arquivos alterados no git do cofre e imprime um systemMessage de lembrete — `hooks/brain-stop-nudge.sh` · `dirty`
✓ Skills são só arquivos Markdown de instruções (SKILL.md), sem código executável — `skills/brain-triage/SKILL.md` · `SKILL.md`
✗ Configuração de plugins da comunidade do Obsidian, não código próprio — `.obsidian/community-plugins.json` · `community-plugins.json`
✗ Estrutura do cofre é de templates de revisão e workspaces em Markdown/YAML, sem implementação — `_System/workspaces.yaml` · `workspaces.yaml`
✗ Diretórios de sessões do Claude contêm apenas .gitkeep (vazios) — `_Claude/sessions/.gitkeep` · `.gitkeep`

### valorisa/reverse-engineer-anything — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Licença MIT presente, mas sem implementação a avaliar — `LICENSE` · `MIT`
✗ Árvore contém apenas .gitignore, LICENSE e README.md, sem qualquer fonte — `README.md` · `reverse-engineer-anything`
✗ Zero bytes de código em qualquer linguagem, nenhum trecho de código recuperado — `README.md` · `reverse-engineer-anything`

### vantainc/vanta-mcp-plugin — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (a memória/RAG real já é coberta pela F22; este repo não adiciona nada)

✗ A árvore tem 11 arquivos e a seção de trechos de código diz explicitamente 'nenhum arquivo de código encontrado' — `README.md` · `AGENTS.md`
✗ Contém apenas definições de skills em Markdown (correção de testes, listagem de testes, remediação) sem implementação — `skills/test-remediation/SKILL.md` · `skills/fix-test/SKILL.md`
✗ Estrutura de plugin do Claude (marketplace e plugin) sem nenhum executor, índice vetorial, embedding ou store — `.claude-plugin/marketplace.json` · `plugins/vanta/.claude-plugin/plugin.json`

### vellus-ai/sdlc-kit — descartar

- Código: 230 arquivos, 27 KB; linguagens: py 59 arq., ps1 2 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com três comandos (init-db, scan, status) que abre SQLite em um vault Markdown e imprime contagens JSON — `core/cli.py` · `_status`
✓ Gerenciador de migrações SQLite idempotentes com tabela schema_version e PRAGMA WAL/foreign_keys — `core/db.py` · `run_migrations`
✓ Parser best-effort de frontmatter YAML stdlib-only com render round-trippable — `core/frontmatter.py` · `parse_frontmatter_text`
✓ Sincroniza git worktrees e status de PRs do gh para uma tabela SQLite worktrees — `core/git.py` · `sync_worktrees`
✓ Parser de Markdown que extrai frontmatter, corpo e wikilinks [[title\|alias]] — `core/parser.py` · `parse`
✓ Módulo de i18n com ~120 strings pt-br/en e fallback por chave, só para renderizar _INDEX.md — `core/i18n.py` · `t`
✓ Scanner que indexa notas/tarefas/decisões do vault no banco (sem embeddings nem busca vetorial) — `core/scanner.py` · `scan`

### vindu939/gh-file-attach-plugin — descartar

- Código: 11 arquivos, 7 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script bash que varre o projeto atrás de mídias anexáveis usando listas canônicas de extensões por tipo (imagem, vídeo, áudio, documento, código, arquivo compactado) — `skills/file-attach/scripts/scan-media.sh` · `file_type`
✓ Extrai metadados com ferramentas externas opcionais (identify/ffprobe/pdfinfo) para dimensões, duração e contagem de páginas — `skills/file-attach/scripts/scan-media.sh` · `get_metadata`
✓ Varredura em 5 camadas de prioridade: diretórios de teste, assets, arquivos recentes por .git/HEAD, git status e sinal de nada encontrado — `skills/file-attach/scripts/scan-media.sh` · `do_find`
✓ Segurança explícita: recusa varrer ~/Desktop, ~/Downloads, ~/Pictures etc., devolvendo __NO_FILES_FOUND__ para o chamador pedir caminho ao usuário — `skills/file-attach/scripts/scan-media.sh` · `output_results`
✓ Limita resultados a 50 e marca truncamento para não travar em repositórios grandes — `skills/file-attach/scripts/scan-media.sh` · `get_mtime`
✗ Empacotado como plugin/estrutura de skills do Claude (marketplace.json, plugin.json, SKILL.md), não é biblioteca nem serviço — `skills/file-attach/SKILL.md` · `SKILL.md`

### virustotal/yara-x — descartar

- Código: 2235 arquivos, 222 KB; linguagens: rs 256 arq., ts 35 arq., go 3 arq., js 3 arq., py 2 arq.; licença detectada: LICENSE: Copyright (c) 2024. The YARA-X Authors. All Rights Reserved.  (modelo: Copyright (c) 2024 The YARA-X Authors (BSD-style, conforme LICENSE do projeto))
- Serve ao zylos: nada
- Já no plano: não

✓ Compilador que converte código-fonte YARA em regras compiladas via add_source e build — `lib/src/compiler/mod.rs` · `Compiler`
✓ Scanner que aplica regras compiladas a dados, com timeout, mmap e modo de varredura rápida — `lib/src/scanner/mod.rs` · `Scanner`
✓ Motor de expressões regulares próprio com duas implementações (Thompson/Pike VM e FastVM) — `lib/src/re/mod.rs` · `RegexpAtom`
✓ Sistema de módulos YARA registráveis via macro que extraem estruturas de formatos (PE, ELF, ZIP etc.) — `lib/src/modules/mod.rs` · `register_module`
✓ API que permite invocar módulos de parsing de arquivos independentemente de regras YARA — `lib/src/modules/mod.rs` · `invoke`
✓ Tabela de símbolos empilhada usada pelo compilador para resolver identificadores — `lib/src/symbols/mod.rs` · `StackedSymbolTable`
✓ CLI completa (compile, scan, fmt, fix, dump, debug) como binário yr — `cli/src/main.rs` · `commands`
✗ Módulo WASM para uso no navegador com testes end-to-end em JS — `js-wasm/src/lib.rs` · `wasm_api`

### wadizaatour/taskpilot — descartar

- Código: 35 arquivos, 22 KB; linguagens: vue 15 arq., ts 5 arq., js 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicação Nuxt com módulos Tailwind e Pinia, sem dependências de IA, Rust ou RAG — `nuxt.config.ts` · `defineNuxtConfig`
✓ Estado de tarefas client-side via store Pinia, com marcação done/missed/pending — `components/Dashboard.vue` · `useTaskStore`
✓ Persistência apenas local via store.load() no onMounted, sem backend ou banco — `components/Dashboard.vue` · `onMounted`
✓ Composable de analytics calculando tendências semanais e calendário de streak em memória — `components/AnalyticsChart.vue` · `useAnalytics`
✓ Gamificação com pontos, níveis e badges derivados do estado local — `components/BadgeCard.vue` · `useGamification`
✓ Testes de componentes com Vitest e happy-dom, sem lógica de agente ou embeddings — `vitest.config.ts` · `defineConfig`

### websockets/ws — descartar

- Código: 64 arquivos, 51 KB; linguagens: js 19 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Exporta cliente WebSocket, servidor WebSocketServer, stream, Sender e Receiver da RFC 6455 — `index.js` · `WebSocketServer`
✓ Implementa parser de frames HyBi com máquina de estados (GET_INFO, GET_PAYLOAD_LENGTH_16, GET_MASK, GET_DATA) — `lib/receiver.js` · `Receiver`
✓ Implementa compressão permessage-deflate com negociação de extensões e limite de concorrência do zlib — `lib/permessage-deflate.js` · `PerMessageDeflate`
✓ Emula interface EventTarget/Event/MessageEvent para o cliente — `lib/event-target.js` · `MessageEvent`
✓ Faz mask/unmask de payloads de frames, usando aceleradores nativos opcionais (bufferutil) — `lib/buffer-util.js` · `_unmask`
✓ Fila de trabalhos simples com concorrência ajustável usada pelo zlib — `lib/limiter.js` · `Limiter`
✓ Parseia e formata o cabeçalho Sec-WebSocket-Extensions — `lib/extension.js` · `format`
✓ Sem qualquer código de embeddings, índice vetorial, busca ou memória; só protocolo WebSocket e exemplos — `lib/validation.js` · `isValidUTF8`

### whatwg/html — descartar

- Código: 132 arquivos, 15 KB; linguagens: js 18 arq.; licença detectada: BSD (modelo: BSD)
- Serve ao zylos: nada
- Já no plano: não

✓ Arquivo html-dfn.js é script de interface da spec: painel de referências cruzadas ao clicar em definições, carregando xrefs.json — `html-dfn.js` · `loadReferences`
✓ Script de busca find-as-you-type da versão multipage, filtrando entradas de search-index.json por regex — `dev/search.js` · `findSections`
✓ Script que corrige fragmentos quebrados consultando /multipage/fragment-links.json e redirecionando — `link-fixup.js` · `fragmentLinks`
✓ Script de destaque de variáveis em algoritmos da spec ao clicar, atribuindo cores por uso — `var-click-highlighting.js` · `highlightSameAlgoVars`
✓ Demo de worker que paraleliza um laço entre início e fim via mensagens postMessage — `demos/workers/multicore/core.js` · `work`
✓ Demo didática de criptografia em worker dedicado/compartilhado com valores falsos (Math.random como 'chave') — `demos/workers/crypto/libcrypto-v1.js` · `handleMessage`
✗ A maior parte da árvore são imagens, fontes, fontes de build da spec (review-drafts/*.wattsi) e templates de issue do GitHub, não código de produto — `review-drafts/2026-07.wattsi` · `handleClick`

### wojciechkapala/claude-chronicle — descartar

- Código: 10 arquivos, 12 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook injeta resumos em dois modos: SessionStart injeta as últimas entradas completas mais um manifesto de todos os arquivos, UserPromptSubmit injeta só o delta desde o último seen — `hooks/scripts/inject-chronicle-context.sh` · `SessionStart`
✓ Estado incremental persistido num arquivo last-seen com o mtime mais recente já mostrado — `hooks/scripts/inject-chronicle-context.sh` · `LAST_SEEN_FILE`
✓ Lê diretório de crônicas com arquivos rollup de 10min e 6h, ordenados por mtime via find e sort — `hooks/scripts/inject-chronicle-context.sh` · `all_pairs`
✓ Detecta se o processo gravador está vivo via pidfile (running/stale/off) com kill -0 — `hooks/scripts/inject-chronicle-context.sh` · `chronicle_proc_state`
✓ Reporta frames de tela mais recentes e sidecars de OCR para busca por rg e leitura pelo agente — `hooks/scripts/inject-chronicle-context.sh` · `RECORDINGS_DIR`
✓ Retorna o contexto como systemMessage JSON emitido via jq, silenciado quando não há dados — `hooks/scripts/inject-chronicle-context.sh` · `emit_silent`
✗ Distribuição como plugin do Claude Code (marketplace.json com hooks e skill de lembrete) — `.claude-plugin/marketplace.json` · `hooks/hooks.json`

### wukongsheld/cleanercat-mac — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. Não há mecanismo, algoritmo ou implementação reaproveitável — apenas prompts descritivos para tarefas de limpeza de macOS, sem relação com memória/RAG ou com o resto do plano.
- Já no plano: não

✓ Configuração de servidor MCP declarada como JSON, sem servidor implementado — `.mcp.json` · `mcp`
✓ Binário declarado sem código-fonte correspondente na árvore — `bin/cleanercat-mcp` · `cleanercat-mcp`
✗ Repositório com 10 arquivos e nenhuma linguagem de programação (0 bytes de código) — `README.md` · `cleanercat-mcp`
✗ Definição de plugin Claude apenas como metadado JSON, sem implementação — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills são só documentos Markdown (limpeza de lixo do Mac) — `skills/mac-clean-junk/SKILL.md` · `SKILL.md`
✗ Skill de verificação de disco como documento, sem lógica — `skills/mac-disk-check/SKILL.md` · `SKILL.md`
✗ Skill de busca de duplicados apenas descritiva — `skills/mac-find-duplicates/SKILL.md` · `SKILL.md`
✗ Skill de localização de arquivos grandes apenas descritiva — `skills/mac-find-large-files/SKILL.md` · `SKILL.md`

### x64dbg/x64dbg — descartar

- Código: 2132 arquivos, 51 KB; linguagens: h 387 arq., cpp 335 arq., c 7 arq., py 2 arq., sh 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ O núcleo é uma DLL de depuração que enumera páginas de memória do processo depurado via VirtualQueryEx e monta um mapa de memória — `src/dbg/memory.cpp` · `QueryMemPages`
✓ API de memória do depurador: leitura/escrita, alocação remota e busca de padrão de bytes nas páginas — `src/dbg/memory.h` · `MemFindInMap`
✓ A enumeração de páginas alinha seções de módulos PE e lida com a página de hotpatching do Windows 11 24H2 (build 26100) — `src/dbg/memory.cpp` · `ProcessFileSections`
✓ Ponto de entrada do núcleo é um DllMain que resolve o diretório do programa; não é um daemon nem serviço — `src/dbg/main.cpp` · `DllMain`
✓ Existe um cliente Qt6 alternativo (cross-platform) que carrega configurações e abre a janela principal do depurador — `src/cross/debugger/main.cpp` · `SettingsStore`
✓ Um servidor Python via WebSocket com JSON-RPC expõe apenas um método de tabela de exemplo (demo), sem ligação real com o depurador — `src/cross/remote_server/main.py` · `rpc_methods`
✓ Visores independentes (hex e minidump) reutilizam a mesma aplicação Qt escura — `src/cross/hex_viewer/main.cpp` · `QDarkApplication`

### xhtoken/spark-mlx-llm — descartar

- Código: 116 arquivos, 86 KB; linguagens: py 62 arq., cpp 4 arq., h 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (a categoria MEMORIA_E_RAG não se aplica; provedores locais já cobertos por F28/F28A sem código Rust aproveitável aqui)

✓ É um pacote Python de inferência MLX para o modelo Spark2_5, com carregamento que rejeita qualquer model_type diferente de 'spark2_5'. — `spark_mlx_llm/loader.py` · `_get_model_classes`
✓ Implementa conversão de checkpoints BF16/INT4 do Spark para MLX, validando cabeçalhos safetensors e layouts de quantização. — `spark_mlx_llm/conversion.py` · `convert_to_mlx`
✓ Implementa decodificação especulativa (draft/verificação) com CLI de inspeção de checkpoint e benchmark pareado baseline/dspark. — `spark_mlx_llm/dspark/cli.py` · `_run_runtime`
✓ Define o modelo Transformer com atenção deslizante/total alternada, caches RotatingKVCache e portão de saída de atenção por cabeça. — `spark_mlx_llm/model.py` · `Spark2_5Model`
✓ Configuração de geração com quantização opcional de KV (4/8 bits) e validação estrita de parâmetros de amostragem. — `spark_mlx_llm/generation.py` · `GenerationConfig`
✓ Lock exclusivo de GPU Metal via flock com metadados de posse e monitor de VM nativo do macOS — utilitário só para benchmarks neste host. — `spark_mlx_llm/benchmark/runtime.py` · `DeviceLock`
✓ O comando 'server' apenas repassa argumentos para o servidor upstream do mlx_lm, não é um gateway próprio. — `spark_mlx_llm/commands/server.py` · `upstream_arguments`
✗ Kernel Metal customizado para matvec/matmul quantizados w8a8 e w4a16 via extensão C++ com bindings pybind. — `extensions/spark-mlx-ext/src/bindings.cpp` · `bindings.cpp`

### xiaolai/echo-sleuth-for-claude — descartar

- Código: 54 arquivos, 58 KB; linguagens: sh 12 arq., py 1 arq.; licença detectada: LICENSE: ISC License  (modelo: ISC License)
- Serve ao zylos: Ideia de minerar o rastro JSONL das execuções próprias para virar memória/lições existe conceitualmente no plano (34.2, 34.20, 32.6), que já prevê rastro como teste e memória em camadas; nada do código Python/bash é reaproveitável num projeto Rust. No máximo, os padrões de regex de correção/aprovação de extract-knowledge.sh servem de inspiração.
- Já no plano: 34.2, 34.20, 32.6 (parcialmente)

✓ Biblioteca central de parsing de JSONL de sessões, stdlib-only, com classes Record/SessionMeta/Memory e funções de extração de mensagens, ferramentas e arquivos alterados — `scripts/echolib.py` · `Record`
✓ Constrói índice de cache (sessions-index.json) para projetos de sessão sem índice — `scripts/build-index.sh` · `build_fallback_index`
✓ Extração heurística de conhecimento por regex: correções, aprovações, imperativos, URLs e valores a partir das mensagens da sessão — `scripts/extract-knowledge.sh` · `value_patterns`
✓ Extrai chamadas de ferramenta com resultados, com filtros por nome, apenas erros e limite — `scripts/extract-tools.sh` · `extract_tools`
✓ Lista arquivos editados na sessão via leitura reversa do último snapshot — `scripts/extract-files-changed.sh` · `extract_files_changed`
✓ Agrupa commits do git em sessões de trabalho por intervalo de tempo configurável — `scripts/git-sessions.sh` · `sessions`
✓ Detecção de esquema de arquivo JSONL com contagem de tipos, campos, modelos e versões — `scripts/echolib.py` · `detect_schema`
✓ Leitura de frontmatter e cálculo de obsolescência heurística de arquivos de memória — `scripts/echolib.py` · `staleness_score`

### xiph/flac — descartar

- Código: 553 arquivos, 163 KB; linguagens: c 92 arq., h 86 arq., cpp 11 arq., cc 7 arq., hpp 5 arq.; licença detectada: GPL (modelo: GPL (COPYING.GPL; BSD-style nos fontes da libFLAC, mas o projeto é GPL))
- Serve ao zylos: nada
- Já no plano: não

✓ CLI de codificação/decodificação FLAC com centenas de opções (compressão, Ogg, ReplayGain) em C puro — `src/flac/main.c` · `parse_options`
✓ Alocação de memória alinhada para arrays de áudio (int32/uint32/int64/real) com checagem de overflow — `src/libFLAC/memory.c` · `FLAC__memory_alloc_aligned_int32_array`
✓ Editor de metadados FLAC via linha de comando (metaflac) — `src/metaflac/main.c` · `do_operations`
✓ Teste de seeking que valida decodificação com callbacks de escrita/metadados/erro e busca aleatória — `src/test_seeking/main.c` · `seek_barrage`
✓ Gerador de padrões de teste PCM (senoides, little/big endian) para os testes do codec — `src/test_streams/main.c` · `generate_sine16_2`
✓ Fuzzers de OSS-Fuzz para encoder/decoder/reencoder do codec — `oss-fuzz/encoder.cc` · `LLVMFuzzerTestOneInput`
✓ Parser e emissor de cuesheet na biblioteca grabbag — `src/test_grabbag/cuesheet/main.c` · `grabbag__cuesheet_parse`

### xnhyacinth/hyco2 — descartar

- Código: 63 arquivos, 121 KB; linguagens: py 39 arq., sh 9 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: F22 (22.1-22.8) e 34.7/34.20 já cobrem memória/RAG do zylos

✓ Pipeline de RAG que comprime documentos sentence a sentence com um modelo EXIT via PEFT, escolhendo frases relevantes por logit Yes/No — `src/eval/rag.py` · `ExitRAG`
✓ Geração de respostas com embeddings de recuperação passados ao LLM via inputs_embeds, em vez de texto de contexto — `src/eval/run_eval.py` · `llm_for_open_generation`
✓ Preparação em lote dos embeddings do retriever a partir dos documentos de fundo, com tokenização truncada a 4096 — `src/eval/e.py` · `prepare_retrieval_embeds`
✓ Família de modelos modificados que aceitam embeddings de recuperação, incluindo variantes Mistral, Mixtral, Llama e Qwen2 — `src/model/xqwen/modeling_qwen2.py` · `XQwen2ForCausalLM`
✓ Treino com DeepSpeed/FSDP do projetor gateado (pré-treino e fine-tuning) para o RAG generativo — `src/language_modeling/train.py` · `train`
✓ Avaliação em benchmarks de QA aberto (nq, triviaqa, hotpotqa, 2wikimqa) com substring match, F1 e rouge — `src/eval/utils.py` · `eval_fact_checking`
✓ Extração de palavras-chave TF-IDF como baseline de compressão de contexto — `src/eval/utils.py` · `keyword_extraction_with_tfidf`
✓ Scripts orquestram pré-treino, fine-tune e avaliação paralela por GPU com checkpoints gateados — `scripts/run.sh` · `gate_pt`

### xuyongfu/rag-anything-0630 — descartar

- Código: 28 arquivos, 110 KB; linguagens: py 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é Python e dependência de dois serviços externos (LightRAG e binário MinerU). Como referência conceitual, reforça o item 34.7 (RAG multimodal com figuras/tabelas/equações ligadas à seção), já previsto no plano.
- Já no plano: 34.7 (RAG multimodal) e F22 (memória semântica local, 22.1-22.4) cobrem o território

✓ Parser de PDF que executa o CLI externo 'mineru' via subprocess e lê os arquivos .md/.json gerados — `raganything/mineru_parser.py` · `_run_mineru_command`
✓ parse_pdf monta diretório de saída, roda o mineru e devolve tupla (content_list, md_content) — `raganything/mineru_parser.py` · `parse_pdf`
✓ BaseModalProcessor insere chunks e entidades diretamente nas stores do LightRAG (text_chunks_db, chunks_vdb, entities_vdb) e cria relação 'belongs_to' no grafo — `raganything/modalprocessors.py` · `_insert_done`
✓ Processador de imagem codifica a imagem em base64 e chama um modelo de visão (modal_caption_func) com prompt que pede JSON com descrição e entity_info — `raganything/modalprocessors.py` · `ImageModalProcessor`
✓ Pipeline que separa o conteúdo do MinerU em texto puro versus itens multimodais e escolhe um processador por tipo (image/table/equation/generic) — `raganything/raganything.py` · `_initialize_processors`
✓ Roteamento de parser por extensão do arquivo (PDF, imagens, Office, fallback genérico) — `raganything/raganything.py` · `parse_document`
✓ Inserção de texto puro delegada inteiramente ao método ainsert do LightRAG — `raganything/raganything.py` · `_insert_text_content`
✓ Pacote é só metadata de PyPI; só 5 arquivos Python, dependência externa 'mineru[core]' obrigatória — `setup.py` · `retrieve_metadata`

### yelp/detect-secrets — descartar

- Código: 214 arquivos, 33 KB; linguagens: py 103 arq., sh 2 arq., php 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada direto: é um scanner Python de segredos em repositórios, ferramenta de devsecops, não componente de agente. No máximo inspiração conceitual para o mascaramento de dados sensíveis (35.7) e cofre (16.5), que o plano já cobre.
- Já no plano: não

✓ CLI com ações scan e audit que gera baseline de segredos em JSON — `detect_secrets/main.py` · `handle_scan_action`
✓ Hook de pre-commit que compara segredos novos contra o baseline e bloqueia o commit, atualizando o baseline quando a versão muda — `detect_secrets/pre_commit_hook.py` · `should_update_baseline`
✓ Coleção de segredos com suporte a merge, trim e comparação exata — `detect_secrets/core/secrets_collection.py` · `SecretsCollection`
✓ Sistema de plugins por tipo de segredo (AWS, GitHub, Stripe, Telegram, JWT, OpenAI etc.) inicializados por nome de classe — `detect_secrets/core/plugins/initialize.py` · `initialize`
✓ Filtros configuráveis por caminho de função, com injeção de dependências e cache — `detect_secrets/settings.py` · `get_filters`
✓ Filtro de wordlist com hash do arquivo para excluir segredos conhecidos — `detect_secrets/filters/wordlist.py` · `should_exclude_secret`
✓ Transformadores que pré-processam YAML/config antes da varredura — `detect_secrets/transformers/yaml.py` · `YAMLTransformer`
✗ Detecção de strings de alta entropia (Base64/hex) com limite configurável — `detect_secrets/plugins/high_entropy_strings.py` · `HighEntropyStringPlugin`

### yiing99/knowmine-claude-plugin — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório contém apenas 6 arquivos, todos de manifesto, documentação ou licença, com zero bytes de código em qualquer linguagem — `.claude-plugin/plugin.json` · `plugin`
✓ Há registro de marketplace de plugin, estrutura típica de distribuição para Claude, sem lógica executável — `.claude-plugin/marketplace.json` · `marketplace`
✓ Existe apenas um arquivo markdown declarando a skill knowmine, sem implementação — `skills/knowmine/SKILL.md` · `knowmine`
✓ Existe apenas um arquivo markdown declarando a skill conversation-distill, sem implementação — `skills/conversation-distill/SKILL.md` · `conversation-distill`
✓ O resumo indica explicitamente 'nenhum arquivo de código encontrado' e '0 KB' de código — `README.md` · `knowmine`

### yinanli1917-cloud/searching-apple-notes — descartar

- Código: 92 arquivos, 36 KB; linguagens: py 16 arq., sh 4 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias menores para o F22: codificação assimétrica query/documento (instrução só na query), asserção de dimensão antes de gravar no índice e coleção nomeada por modelo de embedding para impedir mistura de espaços vetoriais. O servidor MCP e a indexação incremental já são cobertos pelo plano em Rust.
- Já no plano: F22 (22.1, 22.2, 22.3, 22.8), F27 27A (27.1, 27.5), F34 34.20

✓ Servidor MCP FastMCP com ferramentas search_notes, refine_search, refresh_index e get_stats sobre transporte stdio — `scripts/server.py` · `search_notes`
✓ Busca refinada com filtro de data construído como cláusula where do ChromaDB ($gte/$lte) — `scripts/server.py` · `refine_search`
✓ Backend de embeddings assimétrico: query recebe prefixo de instrução, documento não; truncamento Matryoshka até 1024 dims — `scripts/embedding_backend.py` · `encode_query`
✓ Guardas de memória com teto de sequência e lote pequeno (2048 tokens, batch 4) documentados a partir de crashes reais no MPS — `scripts/embedding_backend.py` · `QWEN_MAX_SEQ_TOKENS`
✓ Asserção de dimensão que recusa gravar vetores com dims erradas, evitando corrupção silenciosa do índice — `scripts/embedding_backend.py` · `_assert_dimension`
✓ Indexação incremental por timestamp de atualização com upsert e estado de última sincronização em arquivo — `scripts/indexer.py` · `incremental_index`
✓ Uma coleção Chroma por modelo, com a coleção legada de BGE-M3 preservada sem escrita — `scripts/embedding_backend.py` · `COLLECTION_NAME`
✓ Correção de mojibake UTF-8/Latin-1 nos textos exportados do Apple Notes — `scripts/fix_encoding.py` · `fix_encoding`

### z-lab/flash-colreduce — descartar

- Código: 13 arquivos, 16 KB; linguagens: py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Kernel Triton fundido que calcula redução colunar (sum/mean/max) da matriz de atenção softmax sem materializá-la, com softmax online e máscara causal alinhada à direita — `flash_colreduce/flash.py` · `_flash_colreduce_kernel`
✓ Atualiza estatísticas de softmax online (LSE running) por bloco de chaves durante o loop do kernel — `flash_colreduce/flash.py` · `_update_softmax_lse`
✓ Acumula estatísticas colunais via atomic_add/atomic_max sobre o tensor de saída — `flash_colreduce/flash.py` · `_update_softmax_cstats`
✓ Implementação ingênua de referência que materializa a matriz de atenção completa com matmul e softmax — `flash_colreduce/naive.py` · `naive_colreduce`
✓ Benchmark que mede latência e memória pico em CUDA comparando flash vs naive em várias configurações, com execução em blocos para lidar com OOM — `benchmarks/run.py` · `chunked_run`
✓ Teste de correção comparando kernel flash contra a versão ingênua — `tests/test_correctness.py` · `test_correctness`
✓ Empacotamento PyPI com workflows de release e logs de benchmark para GPU RTX Pro 6000 — `pyproject.toml` · `flash_colreduce`

### zero-to-mastery/url-shortener-ztm — descartar

- Código: 140 arquivos, 20 KB; linguagens: rs 53 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Serviço web de encurtamento de URLs com rotas de encurtar, redirecionar, saúde e painel admin — `src/routes/mod.rs` · `post_shorten`
✓ Camada de banco com trait de abstração e implementações SQLite e Postgres — `src/database/mod.rs` · `UrlDatabase`
✓ Persistência de URL com upsert e busca por código curto — `src/database/mod.rs` · `insert_url`
✓ Geradores de código curto com factory entre motor nanoid e sequência persistida — `src/generator/mod.rs` · `ShortCodeGenerator`
✓ Filtro de Bloom para verificação rápida de códigos existentes, com snapshot salvo no banco — `src/shortcode/bloom_filter.rs` · `bloom_filter`
✓ Testes de integração de API incluindo limitação de taxa e redirecionamento — `tests/api/rate_limiting.rs` · `rate_limiting`
✗ Autenticação por chave de API com middleware e extração de usuário, JWT e senha — `src/core/security/jwt.rs` · `jwt`
✗ Migrações SQL para usuários, sessões e desafios de autenticação — `migrations/pg/20251109223721_add_auth_challenges.up.sql` · `auth_challenges`

### zhubit/cowork-semantic-search — descartar

- Código: 30 arquivos, 21 KB; linguagens: py 7 arq., sh 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Quase nada diretamente: é Python, não Rust, e o F22 do plano já especifica busca híbrida com RRF (22.3), embeddings locais (22.1) e reindexação incremental por hash (22.8) em cima de SQLite/sqlite-vec. No máximo serve como referência de comportamento e parâmetros (chunk 400/80, rrf_k=60) para os testes do F22.6.
- Já no plano: F22 (22.1, 22.2, 22.3, 22.4, 22.6, 22.8)

✓ Servidor MCP FastMCP com quatro ferramentas: index_folder, semantic_search, get_index_status e reindex_file, com anotações readOnlyHint/idempotentHint — `server/main.py` · `index_folder`
✓ Busca híbrida combinando vetor e full-text com Reciprocal Rank Fusion (rrf_k=60) — `server/store.py` · `hybrid_search`
✓ Índice vetorial em LanceDB com esquema fixo de 384 dimensões e filtros por pasta e tipo de arquivo via cláusula where prefilter — `server/store.py` · `VectorStore`
✓ Indexação incremental por hash SHA-256 do arquivo: pula inalterados, apaga chunks de arquivos removidos — `server/indexer.py` · `index_folder`
✓ Embeddings com sentence-transformers (modelo paraphrase-multilingual-MiniLM-L12-v2) em lotes de 64, normalizados — `server/indexer.py` · `embed_chunks`
✓ Extração de texto de PDF, DOCX, PPTX, CSV, TXT e MD, preservando metadados de página/slide — `server/parsers.py` · `extract_text`
✓ Fatiamento com RecursiveCharacterTextSplitter (chunk_size 400, overlap 80) preservando metadados por parte — `server/chunker.py` · `chunk_document`
✗ Testes unitários reais para chunker, indexer, parsers, search, store e ferramentas MCP — `tests/test_store.py` · `test_store`

### zilliztech/claude-context — descartar

- Código: 186 arquivos, 50 KB; linguagens: ts 45 arq., py 18 arq., js 9 arq., mjs 2 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F22 (22.1-22.8) já cobre RAG local, híbrido e reindexação incremental; 34.7 cobre RAG multimodal

✓ Servidor MCP com ferramentas index_codebase, search_code, clear_index e get_indexing_status sobre transporte stdio — `packages/mcp/src/index.ts` · `ContextMcpServer`
✓ Fatiamento de código AST com tree-sitter e fallback por caracteres, com interface Splitter — `packages/core/src/splitter/index.ts` · `Splitter`
✓ Abstrações de busca vetorial e híbrida com rerank, todas apontando para Milvus/Zilliz — `packages/core/src/vectordb/index.ts` · `MilvusVectorDatabase`
✓ Snapshot com árvore de Merkle para sincronização incremental de arquivos indexados — `packages/core/src/sync/merkle.ts` · `Merkle`
✓ Extensão Chrome refaz indexação e busca com embeddings OpenAI e adapter REST do Milvus — `packages/chrome-extension/src/background.ts` · `MilvusVectorDB`
✓ Extensão VSCode substitui splitter AST e banco vetorial por stubs no bundle — `packages/vscode-extension/webpack.config.js` · `NormalModuleReplacementPlugin`
✗ Provedores de embedding via API de nuvem (OpenAI, VoyageAI, Gemini) e Ollama — `packages/core/src/embedding/index.ts` · `OllamaEmbedding`

### zoom/arlo-meeting-assistant — descartar

- Código: 275 arquivos, 47 KB; linguagens: js 110 arq., sh 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com rotas de API, CSP restritiva, rate limiting por endpoint e proxy para o frontend com verificação de saúde — `backend/src/server.js` · `globalLimiter`
✓ Serviço de OpenRouter que centraliza chamadas a modelos de IA a partir do backend — `backend/src/services/openrouter.js` · `openrouter`
✓ Verificação de assinatura HMAC-SHA256 de webhook do Zoom com proteção anti-replay por timestamp (janela de 5 minutos) e comparação timing-safe — `rtms/src/index.js` · `verifyWebhookSignature`
✓ Gerência de sessões RTMS ativas em Map com failover por rtms_stream_id e varredura TTL de sessões obsoletas (>24h) — `rtms/src/index.js` · `activeSessions`
✓ Serviço de criptografia para comunicação em tempo real entre backend e serviços — `backend/src/services/realtimeEncryption.js` · `realtimeEncryption`
✓ Roteamento React com contexto de SDK do Zoom, fluxo PKCE in-client e modo convidado — `frontend/src/App.js` · `RootView`
✓ Painéis verticais por indústria (saúde com notas SOAP, jurídico com detecção de contradições) como módulos de UI, não de memória/RAG — `frontend/src/features/healthcare/index.js` · `SOAPNotesPanel`
✓ Store de memória em memória usada como persistência leve do backend, sem embeddings nem busca vetorial — `backend/src/lib/memoryStore.js` · `require`
✓ Helper de shell de deploy que aguarda URL ficar disponível com tentativas e atraso configuráveis — `deploy/common/lib.sh` · `wait_for_url`

### zoom/meetingsdk-windows-local-recording-container-sample — descartar

- Código: 25 arquivos, 36 KB; linguagens: cpp 7 arq., h 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Autentica no SDK do Zoom com JWT e encadeia callbacks até entrar na reunião — `MSDK_LocalRecording.cpp` · `SDKAuth`
✓ Carrega JWT, número da reunião, senha e fonte de vídeo de um config.json com fallback para entrada manual — `MSDK_LocalRecording.cpp` · `LoadConfig`
✓ Verifica permissão de gravação e pede privilégio ao anfitrião quando não tem — `MSDK_LocalRecording.cpp` · `CanIStartLocalRecording`
✓ Inicia a gravação local via controlador de gravação da reunião — `MSDK_LocalRecording.cpp` · `attemptToStartLocalRecording`
✓ Recebe callbacks de mudança de anfitrião/coanfitrião e repassa para ponteiros de função — `MeetingParticipantsCtrlEventListener.cpp` · `onHostChangeNotification`
✓ Callback de permissão de gravação concedida dispara o início da gravação — `MeetingRecordingCtrlEventListener.cpp` · `onRecordPrivilegeChanged`
✓ Não há nenhum código de embeddings, índice vetorial, armazenamento de memória ou RAG em todo o repositório — `MSDK_LocalRecording.cpp` · `InitSDK`
✗ Entra na reunião como usuário sem login (convidado) com áudio e vídeo desligados — `MSDK_LocalReading.cpp` · `JoinMeeting`

### zoom/node.js-chatbot-cli — descartar

- Código: 22 arquivos, 17 KB; linguagens: js 7 arq.; licença detectada: LICENSE.md:  Use of this CLI is subject to our [Terms of Use](https://zoom.us/docs/en-us/zoom_api_license_and_tou.html) (modelo: Licença proprietária por referência: LICENSE.md remete aos Termos de Uso da Zoom API (zoom_api_license_and_tou))
- Serve ao zylos: nada
- Já no plano: não

✓ CLI commander com comando 'create' que pergunta o modo via inquirer e chama pipeline.copy para copiar templates (@zoomus/zoombottemplates) — `index.js` · `pipeline.copy`
✓ Baixa/atualiza o pacote de templates via npm (spawn.sync npm i) antes de copiar — `src/pipeline.js` · `preHandle`
✓ Verifica atualização do pacote de templates com update-notifier, com retries por setTimeout — `src/checkRepo.js` · `checkNpmRepo`
✓ Cópia de arquivos de resource e ajuste de package.json/serverless JSON do projeto gerado — `src/mount.js` · `copy`
✓ Resolve o caminho dos templates em node_modules e instala se não existir — `src/getInstallRepo.js` · `getInstallRepo`
✓ Utilitários triviais: wrapper de promise to(), getRepoPath, getRootDir, print com chalk — `src/utils.js` · `getRepoPath`
✓ Testes jest apenas de pipeline e utils, com mocks de serviços; nada de memória/RAG/embeddings — `tests/units/pipeline.test.js` · `pipeline`

### zoom/rtms-meeting-assistant-starter-kit — descartar

- Código: 32 arquivos, 86 KB; linguagens: js 13 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express recebe webhooks do Zoom RTMS com verificação de assinatura HMAC e validação de endpoint — `index.js` · `verifyZoomWebhookRequest`
✓ Carrega provedores de IA dinamicamente por variável de ambiente (gemma, qwen, deepseek, openrouter), todos via OpenRouter — `index.js` · `loadAIProvider`
✓ Grava áudio PCM bruto por participante, preenchendo lacunas com silêncio quando o intervalo passa de 500 ms — `saveRawAudioAdvance.js` · `saveRawAudio`
✓ Escreve transcrição em VTT e gera resumo pós-reunião a partir de prompts em Markdown com placeholders — `index.js` · `generateRealTimeSummary`
✓ Converte e muxa mídia com ffmpeg usando execFile por argv (sem shell) — `convertMeetingMedia.js` · `convertMeetingMedia`
✓ Gera sugestões de diálogo e análise de sentimento do transcript, com fallbacks hardcoded em caso de erro — `chatWithDeepSeek.js` · `analyzeSentiment`
✓ Faz 'síntese contextual' consultando dois modelos em paralelo e sintetizando com um terceiro apenas no console — `chatWithOpenrouter.js` · `contextualSynthesisFromMultipleModels`

### zoom/sample-registration-app — descartar

- Código: 19 arquivos, 13 KB; linguagens: js 6 arq.; licença detectada: LICENSE.md: Use of this sample app is subject to our [Terms of Use](https://zoom.us/docs/en-us/zoom_api_license_and_tou.html).  (modelo: Zoom API License and Terms of Use (LICENSE.md) — uso do app de exemplo sujeito aos termos da Zoom; não é licença open source permissiva)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera token JWT para autenticar na API do Zoom com chave e segredo de variáveis de ambiente — `app.js` · `generateJWT`
✓ Aplica o JWT no cabeçalho Authorization do axios e define a baseURL da API do Zoom — `app.js` · `setAuthHeader`
✓ Limita a 30 requisições por segundo para respeitar o rate limit da API do Zoom — `app.js` · `axiosThrottle.use`
✓ Usa um MongoDB em memória (mongodb-memory-server) para persistir os inscritos — `server/index.js` · `MongoMemoryServer`
✓ Define o esquema Mongoose de inscrito (nome, email, topic, joinURL, registrantId) — `server/models/registrant.js` · `registrantSchema`
✓ Busca os dados do webinar pela API do Zoom antes de renderizar a página de inscrição — `server/routes/registration.js` · `getWebinar`
✓ Cria o inscrito via API do Zoom e faz cache do resultado no banco para evitar chamadas repetidas — `server/routes/registration.js` · `addWebinarRegistrant`
✓ Valida e sanitiza os parâmetros do webhook/rota com express-validator — `server/routes/registration.js` · `sanitize`

### zoom/server-to-server-oauth-starter-api — descartar

- Código: 20 arquivos, 20 KB; linguagens: js 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Middleware que verifica token de acesso do Zoom no Redis e, se ausente/expirado, busca um novo via grant account_credentials e injeta Authorization Bearer — `middlewares/tokenCheck.js` · `tokenCheck`
✓ Obtém access_token do Zoom com Basic auth (client_id:client_secret) e o grava no Redis com expiração — `utils/token.js` · `getToken`
✓ Grava o token no Redis com TTL de expires_in — `utils/token.js` · `setToken`
✓ Encerramento gracioso que apaga access_token do Redis e fecha servidor HTTP nos sinais SIGTERM/SIGINT — `index.js` · `cleanup`
✓ Rotas CRUD de reuniões do Zoom (buscar, criar, atualizar, deletar, relatório de participantes, apagar gravações) — `routes/api/meetings.js` · `errorHandler`
✓ Rotas de usuários do Zoom, incluindo listagens de reuniões, webinars e gravações por usuário com next_page_token — `routes/api/users.js` · `router`
✓ Rotas de webinars com gestão de inscritos (registrants) e relatórios de participantes — `routes/api/webinars.js` · `router`
✓ Cliente Redis fixado ao host docker-compose 'redis' porta 6379 — `configs/redis.js` · `createClient`

### zoom/videosdk-linux-raw-recording-sample — descartar

- Código: 21 arquivos, 9 KB; linguagens: cpp 6 arq., h 5 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Assina frames brutos de vídeo YUV I420 a 360p de um usuário do Zoom via pipe de raw data — `src/ZoomVideoSDKRawDataPipeDelegate.cpp` · `onRawDataFrameReceived`
✓ Mantém lista estática de instâncias por usuário e permite parar a codificação (comentário menciona ffmpeg, mas o corpo está vazio) — `src/ZoomVideoSDKRawDataPipeDelegate.cpp` · `stop_encoding_for`
✓ Implementa fonte de compartilhamento de tela com callbacks de envio vazios (só printf) — `src/ZoomVideoSDKShareSource.cpp` · `onShareSendStarted`
✓ Implementa microfone virtual que envia áudio bruto pelo sender do SDK — `src/ZoomVideoSDKVirtualAudioMic.cpp` · `SendRawAudio`
✓ Implementa fonte de vídeo virtual com callback onInitialize recebendo o sender — `src/ZoomVideoSDKVideoSource.cpp` · `onInitialize`
✓ Funções de log e tratamento de erro são vazias (corpo vazio), indicando código de exemplo incompleto — `src/ZoomVideoSDKRawDataPipeDelegate.cpp` · `log`
✗ Projeto C++ compilado com CMake, com Dockerfile e script de PulseAudio para bot do Zoom no Linux — `CMakeLists.txt` · `CMakeLists.txt`

### ultracontext/ultra — indisponível

repositório inexistente ou privado
