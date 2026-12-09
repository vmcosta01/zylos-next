# Catálogo — lote 005

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 2 · garimpar 26 · descartar 20 · indisponível 2 · tempo do lote: 6 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [memodb-io/memobase](https://github.com/memodb-io/memobase) | analisar a fundo | Servidor de memória de usuário (perfis/eventos) com pipeline de extração e merge por LLM, MCP server próprio e clientes em 3 linguagens — mecanismo concreto que pode reaproveitar prompts/arquitetura, embora a F22 do plano já cubra memória semântica local |
| 2 | [zjunlp/lightrsi](https://github.com/zjunlp/lightrsi) | analisar a fundo | Não é memória/RAG: é o TokenPilot, um conjunto de adapters TypeScript (claude-code, codex, opencode, pi, openclaw, deepseek) que faz redução de contexto, eviction com estimator, prefixo estável e recuperação por MCP antes de cada chamada ao modelo; mecanismo concreto e testado, com sobreposição parcial mas não total com o plano. |
| 3 | [lucasrosati/claude-code-memory-setup](https://github.com/lucasrosati/claude-code-memory-setup) | garimpar | Scripts Python reais e pequenos de extração mecânica de transcrições e logs de sessão para Obsidian, com harness de medição de contexto sem LLM; útil só como peças isoladas, pois a memória do zylos já está coberta por F22 e 34.20. |
| 4 | [memorilabs/memori](https://github.com/memorilabs/memori) | garimpar | Núcleo Rust real e compacto com runtime de jobs em segundo plano e busca híbrida dense+BM25 bem desenhados, mas a maior parte do repositório é SDK Python/TS e docs de nuvem, e o plano zylos já cobre RAG e memória na F22. |
| 5 | [mempalace/mempalace](https://github.com/mempalace/mempalace) | garimpar | Motor vetorial Rust real e direto (cosine brute-force em memória sobre SQLite) que pode参考ar o F22, mas o grosso do projeto é plugin Python para harness de terceiros, fora do escopo do zylos. |
| 6 | [mindmuxai/brain.md](https://github.com/mindmuxai/brain.md) | garimpar | Código real em JavaScript/Node (CLI e instalador com testes) para memória de projeto em páginas Markdown com timeline append-only e wiki-links; não é Rust nem RAG vetorial, mas a mecânica da camada 'wiki' da memória (34.20/32.6) pode ser garimpada. |
| 7 | [natebjones-projects/ob1](https://github.com/natebjones-projects/ob1) | garimpar | Código real de servidor MCP de memória (Deno/Supabase/pgvector) com busca semântica e extração de metadados por LLM, mas todo na nuvem Supabase/OpenRouter e coberto pelo F22; só padrões menores valem garimpo. |
| 8 | [pierfrancescolijoi/mcp-brain](https://github.com/pierfrancescolijoi/mcp-brain) | garimpar | Código Python real e testado de indexação de código, BM25 e grafo de co-mudança, mas é Python fora do ecossistema Rust do zylos e a memória/RAG do plano (F22) já cobre busca híbrida; serve como referência de algoritmos, não como dependência. |
| 9 | [pskoett/pskoett-ai-skills](https://github.com/pskoett/pskoett-ai-skills) | garimpar | Pouco código real, mas tem dois mecanismos concretos e reaproveitáveis (detector de falha via hooks multi-runtime com testes, e recuperação de threads passadas relevantes no início da sessão) que ainda não estão desenhados no plano. |
| 10 | [pymupdf/rag](https://github.com/pymupdf/rag) | garimpar | Biblioteca Python real e testada de extração de PDF para Markdown/chunks, mas AGPL e fora do foco memória/RAG do plano — só vale como referência de algoritmos de fatiamento, não como código a copiar. |
| 11 | [radimsem/remindb](https://github.com/radimsem/remindb) | garimpar | Memória em grafo hierárquico SQLite com orçamento de tokens, temperatura/decay, snapshots e servidor MCP completo em Go — mecanismos concretos e testados, mas em linguagem diferente do zylos e parcialmente cobertos pelo plano. |
| 12 | [raguteam/ragu](https://github.com/raguteam/ragu) | garimpar | GraphRAG em Python com código real e testado (grafo de conhecimento, busca local/global/mix, sumarização de comunidades); mecanismos de grafo não cobertos pelo F22, mas é Python e não portável direto ao Rust |
| 13 | [raiyanyahya/recall](https://github.com/raiyanyahya/recall) | garimpar | Plugin Python (não Rust) que captura transcrições de sessão, redige segredos e gera context.md com resumo extrativo TextRank local — ideias úteis para F22/37.6, mas o código em si não é integrável ao zylos. |
| 14 | [rillmd/rill](https://github.com/rillmd/rill) | garimpar | Código real e bem testado, mas é bash/Python/Markdown para um cofre de notas com Claude Code — não é Rust nem um motor de memória/RAG; vale só como referência de mecanismos, não como dependência. |
| 15 | [scaccogatto/okf-skills](https://github.com/scaccogatto/okf-skills) | garimpar | Não é memória/RAG: é um framework de formato de conhecimento (OKF) em Markdown com validador, servidor MCP de leitura e hooks, além de benchmarks metodologicamente rigorosos que medem se agentes usam/mentem sobre fatos desatualizados — relevante para skills e avaliação do zylos, não para RAG. |
| 16 | [silverbulletmd/silverbullet](https://github.com/silverbulletmd/silverbullet) | garimpar | Base de código real e madura, mas é um app de notas pessoal: só o índice de busca com reconciliação incremental e o servidor MCP em Rust valem como referência, e o plano já cobre o essencial (F22, F27) |
| 17 | [sliamh11/deus](https://github.com/sliamh11/deus) | garimpar | Código TypeScript real e testado de um orquestrador multiagente com gateway de ingresso, canais e runtimes plugáveis, mas quase tudo tem equivalente no plano; vale garimpar padrões pontuais, não portar o sistema (que não é Rust e não é memória/RAG). |
| 18 | [sokistar24/multimodal-graph-rag](https://github.com/sokistar24/multimodal-graph-rag) | garimpar | Pacote Python de pesquisa (benchmark de RAG multimodal/grafos) com código real e disciplinado, mas fora de escopo direto do zylos; apenas mecanismos pontuais valem garimpo. |
| 19 | [sopaco/cortex-mem](https://github.com/sopaco/cortex-mem) | garimpar | Código Rust real e funcional de memória em arquivos com camadas L0/L1, busca vetorial e MCP, mas dependente de Qdrant e APIs externas de embedding/LLM, sem mecanismo que o plano F22/34.20 não cubra; vale garimpar ideias pontuais como o mecanismo de esquecimento e o disparo automático por inatividade. |
| 20 | [startrail-org/pixelrag](https://github.com/startrail-org/pixelrag) | garimpar | Pipeline Python real e bem testado de RAG visual (página→captura CDP→tiles de screenshot→embeddings→FAISS), com mecanismos concretos que informam o RAG multimodal do item 34.7, embora não seja Rust e não possa ser plugado direto no zylos. |
| 21 | [stratalab/strata-core](https://github.com/stratalab/strata-core) | garimpar | É um banco de dados multi-modelo real (vetor/gráfo/kv/json/evento) com runtime de inferência local/nuvem embutido; útil como referência, mas é um motor de storage completo, não uma biblioteca de memória plugável. |
| 22 | [supermemoryai/opencode-supermemory](https://github.com/supermemoryai/opencode-supermemory) | garimpar | Plugin TypeScript real e testado de memória para o OpenCode, mas acoplado ao SaaS Supermemory (api.supermemory.ai) e sem licença; vale garimpar mecanismos (dedupe de recall, captura por turnos, redação de privacidade), não o produto |
| 23 | [thedotmack/claude-mem](https://github.com/thedotmack/claude-mem) | garimpar | Código real e maduro de memória entre sessões via hooks de múltiplos harnesses, mas é TypeScript/Bun (não Rust) e o plano do zylos já cobre memória/RAG, hooks e MCP; aproveitável só como referência de design. |
| 24 | [tirth8205/code-review-graph](https://github.com/tirth8205/code-review-graph) | garimpar | Grafo de conhecimento de código em SQLite real e maduro (nodes/edges, raio de impacto, atualização incremental, servidor MCP) que complementa o F22 e o 37.18, mas em Python — só conceitos e heurísticas aproveitáveis, não código Rust. |
| 25 | [tobi/qmd](https://github.com/tobi/qmd) | garimpar | Motor de busca local completo (BM25+vetor+rerank local, chunking AST por tree-sitter, MCP com origin-guard) é código real e testado, mas em TypeScript e com boa parte já coberta pelo F22/F27A do plano. |
| 26 | [vectifyai/pageindex](https://github.com/vectifyai/pageindex) | garimpar | Código Python real e denso de extração de estrutura de PDF e RAG sem vetores por árvore de sumários; útil como referência algorítmica para o fatiamento estrutural do F22, mas é Python e não encaixa direto nos crates Rust. |
| 27 | [yishentu/claudian](https://github.com/yishentu/claudian) | garimpar | Não é memória/RAG: é um cliente de agentes maduro em TypeScript (Obsidian) com execução de sessão, rewind/branching, cliente ACP e skills, útil como referência de design para itens já planejados, não mecanismo novo a portar direto |
| 28 | [yoloshii/clawmem](https://github.com/yoloshii/clawmem) | garimpar | Código real e testado de memória híbrida (FTS+vetor, scoring composto, hooks de sessão, eval harness) em TypeScript/Bun, mas é ecossistema OpenClaw/host específico e não Rust, então só ideias e algoritmos aproveitáveis, não integração direta. |
| 29 | [kdsz001/openwiki](https://github.com/kdsz001/openwiki) | descartar | App Tauri pessoal de captura de área de transferência que gera wiki local com IA; não é memória/RAG para agentes e nada do mecanismo é reaproveitável pelo plano. |
| 30 | [knowledgexlab/memharness](https://github.com/knowledgexlab/memharness) | descartar | É um fork de research em RL para agentes (verl-agent/GiGPO) com ambientes ALFWorld/WebShop embutidos; a 'memória' é só histórico de passos em listas em memória para treino PPO/DQN, sem nada reaproveitável para memória/RAG em Rust. |
| 31 | [ledat98/nexusrag](https://github.com/ledat98/nexusrag) | descartar | RAG em Python/React sem licença, e tudo que o código faz já está coberto pelas fases F22, 34.7 e 27A do plano (que ainda por cima serão em Rust) |
| 32 | [lyonzin/knowledge-rag](https://github.com/lyonzin/knowledge-rag) | descartar | Código Python real e maduro de servidor MCP de RAG, mas o zylos já cobre memória/RAG local (F22: FastEmbed ONNX, sqlite-vec, BM25+RRF) e MCP completo (27A), não cabendo mais dependência Python externa. |
| 33 | [mem0ai/mem0](https://github.com/mem0ai/mem0) | descartar | Projeto Python/TS maduro de memória como serviço (SDK, REST, plataforma SaaS), mecanismo de extração de fatos por LLM e busca híbrida BM25+vetor que o zylos já cobre em Rust na F22/34.20; nada arquiteturalmente novo e não reaproveitável em Rust. |
| 34 | [mukul975/anthropic-cybersecurity-skills](https://github.com/mukul975/anthropic-cybersecurity-skills) | descartar | Coleção de skills de cibersegurança ofensiva/forense em Python autônomo (rodam ferramentas externas), sem relação com memória/RAG nem com a arquitetura Rust do zylos. |
| 35 | [mulfok/periodic-note-templates](https://github.com/mulfok/periodic-note-templates) | descartar | É um script JS de renderização de gráficos para o Obsidian (DataviewJS/Charts), sem relação com Rust, agentes, memória/RAG ou qualquer mecanismo reaproveitável ao zylos; a categoria MEMORIA_E_RAG não se sustenta pelo código. |
| 36 | [nashsu/llm_wiki](https://github.com/nashsu/llm_wiki) | descartar | App de wiki pessoal em React+Tauri (não Rust-núcleo para agentes), licença GPL incompatível, e tudo que tem de mecanismo (RAG/ingest, MCP, runtime de agente, skills) já é coberto pelo plano do zylos com escopo maior. |
| 37 | [onebrain-ai/onebrain](https://github.com/onebrain-ai/onebrain) | descartar | Não é memória/RAG: é um plugin de skills/hooks em Markdown e scripts de CI para Claude Code/Codex/Gemini sobre um cofre Obsidian; sem biblioteca ou motor reaproveitável em Rust. |
| 38 | [perplexityai/modelcontextprotocol](https://github.com/perplexityai/modelcontextprotocol) | descartar | Servidor MCP específico da API Perplexity (TypeScript/Node), sem mecanismo de memória/RAG reaproveitável que o plano já não cubra melhor em Rust. |
| 39 | [qhuang20/obsidian-skills](https://github.com/qhuang20/obsidian-skills) | descartar | Não há código real além de um hook shell de 1 KB; o resto são docs, specs e metadata de plugin de Obsidian, sem licença. |
| 40 | [rphobbyist/neuron-mapping](https://github.com/rphobbyist/neuron-mapping) | descartar | É um editor de mapas mentais em React/TypeScript rodando no navegador, sem qualquer mecanismo de memória, embeddings ou RAG — a categoria antiga MEMORIA_E_RAG não corresponde ao código. |
| 41 | [run-llama/llama_index](https://github.com/run-llama/llama_index) | descartar | Framework Python de RAG/agentes gigante e genérico; o plano do zylos (F22, F27, F30, F35.8) já cobre o que haveria de aproveitável, e é código Python não reaproveitável diretamente em Rust. |
| 42 | [sillytavern/sillytavern](https://github.com/sillytavern/sillytavern) | descartar | Front-end de roleplay em JavaScript/Express focado em cartas de personagem e presets; nada de mecanismo de memória/RAG reaproveitável para um agente Rust. |
| 43 | [superhq-ai/supercontext](https://github.com/superhq-ai/supercontext) | descartar | SaaS de memória em TypeScript (Hono+Postgres+Redis+React) que é um wrapper fino sobre APIs; o zylos já tem memória local planejada em Rust e não pode depender de serviço externo |
| 44 | [teng-lin/notebooklm-py](https://github.com/teng-lin/notebooklm-py) | descartar | É um cliente Python do serviço de nuvem Google NotebookLM (web+Android), não memória/RAG próprio; seu servidor MCP é consumível direto pelo cliente MCP que o plano já prevê, sem mecanismo interno reaproveitável ao Rust do zylos. |
| 45 | [topoteretes/cognee](https://github.com/topoteretes/cognee) | descartar | Memória/RAG em Python (não Rust), com grafo de conhecimento e ecossistema de conectores grandes demais para assimilar; o que vale (memória de sessão, avaliação de memória, custo de tokens) já é coberto ou só serve de ideia, não de código. |
| 46 | [vectifyai/openkb](https://github.com/vectifyai/openkb) | descartar | BKB de conhecimento em Python (FastAPI + React) com pipeline de compilação de PDF em wiki/skills, mas é outro produto completo em outra linguagem; o que tem de valor (ingestão de documentos, skills, memória) já está coberto pelas fases F22 e F37 do plano zylos. |
| 47 | [walm00/business-context-os](https://github.com/walm00/business-context-os) | descartar | Framework de disciplina de contexto/documentação para Claude Code em Python e shell, sem Rust nem motor de memória/RAG; tudo que interessa o plano já cobre (memória em camadas, hooks do laço, curadoria). |
| 48 | [wenshansilvia/attention_compressor](https://github.com/wenshansilvia/attention_compressor) | descartar | Pesquisa acadêmica em Python sobre compressão de contexto por atenção (clone de LLMLingua/QUITO), sem licença, sem Rust, e o plano já cobre compressão/contexto nas fases de RAG e memória. |
| 49 | [org/pixelrag](https://github.com/org/pixelrag) | indisponível | repositório inexistente ou privado |
| 50 | [quantellence/scientific-recall-bench](https://github.com/quantellence/scientific-recall-bench) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### memodb-io/memobase — analisar a fundo

- Código: 338 arquivos, 15 KB; linguagens: py 110 arq., go 7 arq., ts 7 arq., sh 3 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os prompts de extração/merge de perfil e o pipeline buffer→evento/perfil podem informar a F22 (memória do agente) e o item 34.20 (memória em três camadas). O servidor MCP de memória (src/mcp) serve de referência para o 27.5 (recursos de memória no MCP do zylos). A ideia de perfil estruturado por tópico/subtópico com merge incremental é o mecanismo mais reaproveitável.
- Já no plano: F22 (22.1-22.8), item 34.20, 27.5, 35.6

✓ Servidor MCP expõe ferramentas save_memory, search_memories e get_user_profiles sobre AsyncMemoBaseClient, com transporte SSE ou stdio — `src/mcp/src/main.py` · `save_memory`
✓ API FastAPI com rotas de users, blobs, profiles, buffer flush, eventos (busca por texto, tags e gists) e contexto de usuário; middleware de auth e OpenAPI gerado com BearerAuth — `src/server/api/api.py` · `custom_openapi`
✓ Esquema de dados com tabelas User, GeneralBlob, BufferZone e UserProfile geradas via SQLAlchemy — `src/server/api/build_init_sql.py` · `BufferZone`
✓ Cliente Python sync e async (MemoBaseClient/AsyncMemoBaseClient/ChatBlob) publicado como pacote versionado Apache-2.0 — `src/client/memobase/__init__.py` · `AsyncMemoBaseClient`
✓ Cliente TypeScript com testes Jest e cliente Go separados, além de patch do client OpenAI para capturar conversas — `src/client/memobase/patch/openai.py` · `openai`
✓ Prompts dedicados para tagging de eventos, extração de perfil, merge e organização de perfil e empacotamento de contexto de chat — `src/server/api/memobase_server/prompts/merge_profile.py` · `merge_profile`
✗ Pipeline de memória em modal/chat com etapas de extração, summary, merge, organize e merge_yolo, indicando extração de perfis de conversas via LLM — `src/server/api/memobase_server/controllers/modal/chat` · `__init__`
✗ Embeddings plugáveis (OpenAI, Jina, Ollama, LM Studio) com checagem de sanidade no startup do servidor — `src/server/api/memobase_server/llms/embeddings` · `check_embedding_sanity`

### zjunlp/lightrsi — analisar a fundo

- Código: 986 arquivos, 41 KB; linguagens: ts 531 arq., mjs 10 arq., sh 6 arq., vue 3 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As ideias de redução/eviction de contexto antes da chamada, prefixo estável de sistema para cache de prompt (37.7) e a ferramenta de recuperação de conteúdo arquivado complementam os itens 35.8 e 37.6 do plano. A arquitetura de adapters por host (claude-code, codex, ACP) é paralela ao 27B/27C e pode inspirar o desenho, mas o código é TypeScript e não Rust.
- Já no plano: Parcialmente: 35.8 (contexto em 3 camadas), 37.6 (compactação), 37.7 (cache de prompt) e 34.20 cobrem partes; eviction guiado por estimador de estado de tarefa e o protocolo de recuperação por ferramenta não estão cobertos

✓ Implementa pipeline de redução de contexto antes da chamada ao LLM (before-call) com memo persistido por sessão e contagem de caracteres economizados — `components/adapters/opencode/src/runtime.ts` · `runCanonicalBeforeCallReduction`
✓ Executa eviction de superfície de contexto guiado por um TaskStateEstimator, gravando substituições em overlay persistido no stateDir — `components/adapters/opencode/src/runtime.ts` · `runCanonicalSurfaceEviction`
✓ Estabiliza o prefixo do prompt de sistema reescrevendo linhas voláteis e separando-as em seção dinâmica, para melhorar cache de prompt — `components/adapters/pi/src/runtime.ts` · `rewriteTextForStablePrefix`
✓ Registra uma ferramenta nativa de recuperação (memory_fault_recover) que reexpõe conteúdo arquivado por dataKey com faixa de linhas — `components/adapters/pi/src/runtime.ts` · `resolveMemoryFaultRecover`
✓ Roda gateway/proxy local em background com CLI serve/start/stop/restart/status e daemon com estado em stateDir — `components/adapters/claude-code/src/cli.ts` · `startClaudeCodeDaemon`
✓ Adapter do Codex roda proxy do protocolo Responses com bridge WebSocket, codecs e journal de contexto reexecutável — `components/adapters/codex/src/cli.ts` · `startCodexResponsesProxy`
✓ Todos os hooks falham abertos (failOpen) com log por adapter, e o adapter opencode recarrega configuração ao mudar o arquivo tokenpilot.json — `components/adapters/opencode/src/runtime.ts` · `failOpen`
✓ Plugin para host genérico (Cordis) registra pre-steps de limpeza e eviction na ordem correta antes da compactação nativa — `components/adapters/deepseek-harness/src/index.ts` · `registerEvictionPreStep`

### lucasrosati/claude-code-memory-setup — garimpar

- Código: 26 arquivos, 52 KB; linguagens: py 7 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os dois scripts de benchmark sem LLM (run_payload e scan_transcripts) servem de referência para o conjunto de avaliação de RAG/memória do item 22.6 e para os benchmarks do 26.7, medindo redução de contexto de forma determinística. O parse de transcrições do autosave é um bom exemplo para o rastro bruto da memória em três camadas (34.20). O resto (Obsidian, wikilinks, comandos slash) não serve.
- Já no plano: 22.6, 26.7, 34.20

✓ Hook SessionEnd que parseia transcrições JSONL do Claude Code extraindo primeiro prompt, arquivos editados e comandos Bash, e grava um log de sessão em Markdown no vault do Obsidian, sem chamadas de LLM — `scripts/session_autosave.py` · `parse_transcript`
✓ Importador de chats Claude para Obsidian que gera frontmatter YAML, tags por mapa de palavras-chave e insere wikilinks para notas existentes, ignorando blocos de código — `scripts/claude_to_obsidian.py` · `insert_wikilinks`
✓ Medidor determinístico do payload de contexto de cada braço (A0/A1/A2) do comando de retomada, em caracteres/bytes, com self-test que valida reduções — `benchmarks/harness/run_payload.py` · `arm_a1`
✓ Scanner de transcrições que mede a ocupação de contexto (input + cache) antes/depois de cada invocação do comando /resume, excluindo sidechains e agregando mediana e p90 — `benchmarks/harness/scan_transcripts.py` · `scan_file`
✓ Sumarizador de ledgers pareados baseline/memória que valida campos de uso de tokens e calcula percentual de redução — `benchmarks/summarize.py` · `summarize`
✓ Validador de CI que confere que todo bloco ```json em Markdown parses de verdade (config copiável sem bug) — `.github/scripts/check_json_blocks.py` · `blocks_in`
✓ Cheque de paridade estrutural entre README em inglês e em português por contagem de seções H2 e blocos de código — `.github/scripts/check_parity.py` · `scan`
✗ Comandos slash em Markdown (save, resume, memorize, commit) como prompts versionados, não código executável — `commands/resume.md`

### memorilabs/memori — garimpar

- Código: 673 arquivos, 44 KB; linguagens: py 142 arq., ts 55 arq., rs 48 arq., js 7 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O padrão do WorkerRuntime (fila limitada com backpressure e flush/shutdown) serviria como referência para trabalho em segundo plano do F22.6/F22.8, e o re-ranqueamento BM25 sobre resultados densos reforça a busca híbrida do item 22.3. A abstração StorageBridge com buffer plano de embeddings é útil como desenho, não como dependência, já que o zylos usa sqlite-vec e SQLite local.
- Já no plano: F22 (22.1-22.8) cobre embeddings ONNX locais, índice vetorial e busca híbrida BM25+RRF; F32.6 e 34.20 cobrem memória em camadas e curadoria

✓ Busca híbrida em dois estágios: recuperação densa por cosseno seguida de re-ranqueamento léxico BM25 — `core/src/search/mod.rs` · `search_facts`
✓ Runtime de jobs em segundo plano dentro do processo com fila limitada, backpressure, concorrência limitada, flush e shutdown idempotente — `core/src/runtime/mod.rs` · `WorkerRuntime`
✓ Ponte de storage abstraída (trait) com implementações de driver para sqlite, postgresql e mysql, incluindo migrações por dialeto — `core/src/storage/mod.rs` · `StorageBridge`
✓ Embeddings locais via fastembed com utilitários de chunking e formatação/parse de embeddings no banco — `core/src/embeddings/mod.rs` · `SentenceTransformersEmbedder`
✓ Pipeline de augmentação que submete jobs, embute fatos de entidades e grava em lote no storage com spawn_blocking e fallback em caso de pânico — `core/src/lib.rs` · `submit_augmentation`
✓ Bindings Node que resolvem chamadas de storage via ThreadsafeFunction e fazem inferência ONNX em spawn_blocking para não bloquear o event loop — `core/bindings/node/src/engine.rs` · `MemoriEngine`
✓ Flatten/reformatagem de embeddings como buffer plano com shape [rows, cols], útil para sqlite-vec e FFI — `core/src/lib.rs` · `embed_texts`
✗ Pipeline de recuperação síncrona que embute a consulta localmente (fastembed/ONNX) e ranqueia fatos sobre uma ponte de storage fornecida pelo host — `core/src/lib.rs` · `EngineOrchestrator::retrieve`

### mempalace/mempalace — garimpar

- Código: 900 arquivos, 83 KB; linguagens: py 208 arq., sh 24 arq., vue 9 arq., js 6 arq., ts 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O núcleo Rust (VectorIndex com carga de embeddings do SQLite, heap de candidatos e busca paralela com rayon) é referência concreta para os itens 22.2/22.3 do F22 como alternativa leve ao sqlite-vec, e a suite de eval multilíngue com pt-BR serve de molde para o 22.6. O padrão de lease de escritor único e o watchdog de escrita travada são úteis ao 26.5 (réplicas) e à durabilidade do gateway. O resto (plugins de hooks, skill packs, hub HTTP) não interessa.
- Já no plano: F22 (22.1-22.8: embeddings locais, índice vetorial, busca híbrida, eval de 200 perguntas), 26.5 (lease de execução para réplicas)

✓ Índice vetorial em memória carregado do SQLite (coleção mempalace_drawers), com decodificação de blobs f32 little-endian, validação de dimensão e internamento de wings para filtragem — `crates/mempalace-core/src/lib.rs` · `VectorIndex::load_from_sqlite`
✓ Busca k-NN por cosine com heap limitado de candidatos e filtro opcional por wing, com caminho f64 (cosine_wide) para entradas numéricas instáveis — `crates/mempalace-core/src/lib.rs` · `query_parallel`
✓ CLI nativa com subcomandos de estatística, benchmark (p50/p95/p99, mono e multithread) e busca por vetor via stdin/JSON — `crates/mempalace-cli/src/main.rs` · `Commands::Bench`
✓ Lease de escritor único: servidor HTTP MCP espera com backoff até 120 s para adquirir o lock de escrita e cai em modo somente leitura se outro escritor mantém o palace — `mempalace/mcp_server/runtime.py` · `_acquire_writer_lease_for_http_startup`
✓ Servidor stdio MCP detecta hub HTTP vivo e encaminha JSON-RPC verbatim com bearer token, recusando reexecutar localmente chamadas mutantes que falharam no hub — `mempalace/mcp_server/runtime.py` · `_dispatch_stdio_request`
✓ Binding Python do índice nativo via pyo3, expondo query e query_parallel com conversão de erros tipada — `crates/mempalace-py/src/lib.rs` · `PyNativeVectorIndex`
✓ Watchdogs no laço stdio: pré-voo de integridade SQLite em thread separada, watchdog de escrita travada e saída automática ociosa ao perder o cliente — `mempalace/mcp_server/runtime.py` · `_run_stdio_loop`
✓ Suite própria de avaliação de memória (extração, calibração, classificação de rooms) com runner matricial de modelos e saída CSV por idioma, incluindo datasets pt-BR — `benchmarks/model_eval/orchestrator.py` · `load_candidates`

### mindmuxai/brain.md — garimpar

- Código: 25 arquivos, 67 KB; linguagens: mjs 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Padrões para a camada 'wiki' da memória em três camadas (34.20) e para o curador de memória (32.6): páginas com compiled_truth + timeline append-only escrita atomicamente, wiki-links lintados e reindexação. Também o formato de manifest idempotente do instalador serve ao empacotamento de skills (37.12). É JavaScript, então seria reescrito, não reaproveitado direto.
- Já no plano: parcialmente: 34.20 (memória em três camadas com wiki), 32.6 (curador de memória versionada), 37.12 (skills); não cobre o mecanismo específico de compiled_truth + timeline

✓ Instalador distribui pacotes de skills para runtimes de agente (Claude, Codex, OpenCode, Cursor, Pi) copiando com marcador de instalação e gravando manifest em XDG state, com backup e restauração do que já existia — `bin/lib/installer.mjs` · `runSetup`
✓ CLI de referência resolve o diretório de conhecimento via .mindmux/preferences.json (campo brainRoot) com fallback para ./brain sem lançar erro — `skills/brain-page/lib/brain.mjs` · `resolveBrainDir`
✓ Atualização de conhecimento substitui a seção compiled_truth e anexa entrada de timeline numa única escrita atômica, para que mudança e justificativa nunca se separem — `skills/brain-page/bin/brain.mjs` · `cmdUpdateTruth`
✓ Páginas têm categorias e statuses fixos validados (active/draft/archived) e ids em kebab-case rejeitados em duplicidade — `skills/brain-page/bin/brain.mjs` · `cmdCreatePage`
✓ Parser de wiki-links [[alvo]] que ignora conteúdo dentro de blocos de código e spans inline — `skills/brain-page/lib/brain.mjs` · `findWikiLinks`
✓ Parser de frontmatter deliberadamente mínimo (subconjunto YAML: escalares, aspas e arrays inline) suficiente para cabeçalhos de páginas — `skills/brain-page/lib/brain.mjs` · `parseFrontmatter`
✓ Reindexação e lint de links do diretório brain como subcomandos da CLI — `skills/brain-page/bin/brain.mjs` · `reindexBrain`
✓ Seis páginas-raiz fixas (background, architecture, flow, mindmap, stack, roadmap) com papéis semânticos definidos — `skills/brain-page/lib/brain.mjs` · `ROOT_PAGE_META`

### natebjones-projects/ob1 — garimpar

- Código: 1018 arquivos, 84 KB; linguagens: ts 123 arq., tsx 67 arq., mjs 52 arq., js 22 arq., py 12 arq.; licença detectada: LICENSE.md: # Functional Source License, Version 1.1, MIT Future License  (modelo: Functional Source License 1.1 (MIT Future License) — uso restrito a não-concorrência até virar MIT)
- Serve ao zylos: Pouco: o mecanismo central (pgvector no Supabase + embeddings de API) é o oposto do F22 (ONNX local + sqlite-vec + busca híbrida). Vale só garimpar o workaround do cabeçalho Accept para clientes MCP restritos (útil no 27A/37.16) e a ideia de metadados LLM-extractados por memória (pessoas, action_items, datas), que pode enriquecer o 22.5/34.20.
- Já no plano: F22 (22.1-22.5), 27A (27.1-27.4), 37.16; extração de metadados pode somar ao 34.20

✓ Servidor MCP central expõe ferramentas de busca semântica que geram embeddings via OpenRouter e chamam a função RPC match_thoughts do Supabase com match_threshold e match_count — `server/index.ts` · `getEmbedding`
✓ O mesmo servidor registra ferramentas MCP read-only compatíveis com conectores ChatGPT (search e fetch com annotations readOnlyHint) — `server/index.ts` · `buildServer`
✓ Extração de metadados de memórias (pessoas, action_items, datas, tópicos, tipo) feita por LLM com response_format json_object e fallback para {topics:['uncategorized']} — `server/index.ts` · `extractMetadata`
✓ Workaround concreto para Claude Desktop: reescreve a Request injetando o cabeçalho Accept text/event-stream exigido pelo StreamableHTTPTransport — `extensions/meal-planning/index.ts` · `StreamableHTTPTransport`
✓ Extensões MCP de domínio (calendário familiar, manutenção da casa, vagas de emprego) são servidores Hono+McpServer que fazem CRUD em tabelas Supabase filtrando por user_id — `extensions/job-hunt/index.ts` · `handleAddCompany`
✓ Ferramenta log_maintenance grava log e o trigger do banco recalcula last_completed/next_due da tarefa recorrente — `extensions/home-maintenance/index.ts` · `log_maintenance`
✓ Autenticação simples por chave compartilhada (query ?key ou header x-access-key comparado a MCP_ACCESS_KEY) e usuário único fixo em DEFAULT_USER_ID — sem multitenant real — `extensions/household-knowledge/index.ts` · `Deno.serve`

### pierfrancescolijoi/mcp-brain — garimpar

- Código: 165 arquivos, 62 KB; linguagens: py 79 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Como referência algorítmica para o F22: a penalidade de arquivos de teste no BM25, os boosts por tipo de termo e o grafo de co-mudança com half-life são ideias concretas que poderiam ser reimplementadas no zylos-rag/zylos-memoria. Os claims com TTL sobre arquivos também dialogam com a coordenação de agentes do item 34.3. Não serve como código direto: é Python, não Rust.
- Já no plano: 22.1-22.4 (F22, embeddings/BM25/índice vetorial) e 34.3 (coordenação no mesmo repositório) cobrem os propósitos; o grafo de co-mudança e a self-calibration não estão explicitamente no índice

✓ Índice BM25 escrito do zero em stdlib com boost por tipo de termo e penalidade para arquivos de teste, persistido como JSON — `src/brain/bm25.py` · `build_bm25_index`
✓ Grafo de dependências bidirecional de arquivos com resolução de imports Python (absolutos e relativos) e JS/TS, e índice reverso imported_by/called_by — `src/brain/code_graph.py` · `build_graph`
✓ Grafo de acoplamento histórico derivado de commits git com peso por recência (half-life) e normalização pelo tamanho do commit — `src/brain/cochange_graph.py` · `build_cochange_graph`
✓ Extração de símbolos por AST para Python e por regex para JS/TS, com dispatcher por extensão — `src/brain/ast_indexer.py` · `extract_symbols`
✓ Claims de arquivos por ticket com TTL, expiração automática e detecção de sobreposição entre tickets — `src/brain/claims_manager.py` · `claim_files`
✓ Self-calibration que mede a taxa de acerto do localizador no histórico do próprio repositório e gera um plano de leitura por faixas — `src/cli.py` · `calibrate`
✓ Servidor MCP (FastMCP) exposto como ferramenta de predição de arquivos, integrado via hook de post-commit — `src/tools/mcp_tools.py` · `mcp`
✗ Suite de testes real e extensa cobrindo grafo, BM25, hooks, reranqueador semântico e patch guard — `tests/test_code_graph.py` · `test_code_graph`

### pskoett/pskoett-ai-skills — garimpar

- Código: 331 arquivos, 36 KB; linguagens: sh 44 arq., py 10 arq., ts 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviriam dois mecanismos: (1) o contrato do detector de falha por hook multi-runtime com captura em ERRORS/LEARNINGS/HEALS e testes herméticos, útil para os ganchos do laço do agente (37.3) e para o laço de melhoria do próprio harness (34.18); (2) o fluxo do thread-relevance (busca de threads passadas relevantes no primeiro prompt com ranking por utilidade) como memória leve no início da sessão, complementando a memória em três camadas (34.20). O resto são SKILL.md em Markdown, sem valor direto.
- Já no plano: parcialmente: 37.3, 34.18, 32.6, 34.20 e 35.8 cobrem captura de aprendizados e memória em camadas; a busca de threads anteriores no início da sessão e o detector multi-runtime testado não estão cobertos

✓ Motor de sincronização que propaga skills canônicas para as distribuições nativa, portável (.agents) e instalada, com validação de frontmatter e remoção de drift — `scripts/sync_plugin.py` · `sync_skill`
✓ Função que injeta hooks do Claude (de assets/claude-hooks.json) no frontmatter gerado da skill, permitindo que a skill seja dona do próprio registro — `scripts/sync_plugin.py` · `build_skill_md`
✓ Testes que exercitam o contrato stdin/stdout do detector de falha (error-detector.sh) para os runtimes claude-code e github-copilot, sem depender dos agentes, garantindo que hooks não gravem learnings — `scripts/test-self-improvement-hooks.py` · `FailureHooks`
✓ Plugin do Amp que, no primeiro prompt da thread, busca threads anteriores relevantes (com escopo repo/visibilidade/90 dias) e as classifica por utilidade antes de injetar contexto — `amp-plugin/thread-relevance/index.ts` · `retrieve`
✓ Ranking de candidatos a memória via decisão do modelo com categorias useful/unrelated e limiares de probabilidade (0,35 no shortlist, 0,8 no final) — `amp-plugin/thread-relevance/index.ts` · `rank`
✓ Teste de empacotamento que garante contenção: rejeita traversal de caminho e symlinks que escapam do repositório no build do plugin — `scripts/test-validate-plugin.py` · `resolve_component`
✓ Injeção de lembrete oculto por turno para capturar correções, lacunas e descobertas reutilizáveis (self-improvement) sem duplicar entradas de HEAL — `amp-plugin/self-improvement.ts` · `PluginAPI`

### pymupdf/rag — garimpar

- Código: 90 arquivos, 130 KB; linguagens: py 37 arq.; licença detectada: AGPL (modelo: AGPL-3.0 (incompatível com cópia de código para o zylos))
- Serve ao zylos: Como o projeto é Python sob AGPL, não pode ser incorporado ao Rust do zylos; serve apenas como referência conceitual para o fatiamento estrutural do F22.4 (limites por título/parágrafo com orçamento de tokens) e para o RAG multimodal do item 34.7 (tabelas e OCR por página). A ideia de chunk com metadados, TOC e posições de página é o que mais vale guardar.
- Já no plano: F22 (22.4 fatiamento por estrutura, 22.3 busca híbrida), item 34.7 (RAG multimodal)

✓ API pública que converte documentos para Markdown/JSON/texto com caminhos alternativos (motor de layout quando disponível, fallback rag) e suporte a tabelas HTML — `src/__init__.py` · `to_markdown`
✓ Fatiamento de documentos em chunks com metadados, TOC e caixas de layout por página — `src/__init__.py` · `to_chunks`
✓ Dicionário de chunk por página com metadata, toc_items, page_boxes e texto, com posições (start/stop) preservadas — `src/helpers/document_layout.py` · `make_page_chunk`
✓ Extração de spans em sequência de leitura natural, juntando spans quebrados por coordenada vertical e recortando por clip — `src/helpers/get_text_lines.py` · `get_raw_lines`
✓ Detecção de páginas multicoluna devolvendo retângulos ordenados de blocos de texto, com junção por fases e ordenação por chave (y, x) — `src/helpers/multi_column.py` · `column_boxes`
✓ Reconstrução de tabelas a partir do grid do motor de layout, com células por bbox e conversão para Markdown — `src/helpers/document_layout.py` · `get_table_details`
✓ Conversão em lote com pool de processos e dimensionamento automático de workers por CPU/RAM/DPI — `src/worker_sizing.py` · `auto_workers`
✗ Pipeline de OCR múltiplos backends (RapidOCR, Paddle, Tesseract) com modelo ONNX para decidir quais páginas precisam de OCR — `src/ocr/ocr_decision_model.onnx` · `exec_ocr_interface`

### radimsem/remindb — garimpar

- Código: 395 arquivos, 26 KB; linguagens: go 125 arq., sh 6 arq., py 2 arq., ts 2 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de orçamento de tokens por fetch, temperatura/decaimento de memória com pin, e grafo de relações com rollback por snapshot são ideias reaproveitáveis para o F22 (memória semântica) e o 34.20 (memória em três camadas) — como referência de design, não como código, já que é Go. O servidor MCP completo reforça o 27A, mas o zylos já tem o próprio.
- Já no plano: F22 (22.1-22.8), 34.20, 27A

✓ Servidor MCP com transporte stdio e HTTP, registro de ~17 ferramentas de memória (MemoryFetch, MemorySearch, MemoryWrite, MemorySummarize, MemoryRollback, MemoryPin etc.) via SDK oficial do MCP — `pkg/mcp/server.go` · `registerTools`
✓ Busca/fetch com orçamento de tokens e ordenação em pontuação ascendente para colocar o resultado no fim do prompt onde a atenção do LLM é maior — `pkg/query/engine.go` · `Fetch`
✓ Compilação de arquivos/diretórios no banco SQLite com redação configurável e snapshots versionados — `cmd/remindb/compile.go` · `runCompile`
✓ Diff determinístico entre snapshots com operações add/mod/rem e snapshot/rollback da árvore de nós — `pkg/diff/engine.go` · `DiffFlat`
✓ Redaction de dados sensíveis com padrões configuráveis e testes de fuzz — `internal/redaction/redact.go` · `Redactor`
✓ Grafo de relações entre nós exposto como recurso MCP e com ferramentas MemoryRelate/MemoryRelated (grafo de conhecimento da memória) — `pkg/mcp/resources/graph.go` · `graphBody`
✓ Benchmark que mede a eficiência de tokens das ferramentas contra baseline de arquivos brutos — `internal/bench/bench.go` · `Run`
✗ Memória com temperatura: decaimento de nós frios, pin de proteção, notificação de cold nodes sugerindo MemorySummarize — `pkg/temperature/decay.go` · `Tracker`

### raguteam/ragu — garimpar

- Código: 210 arquivos, 112 KB; linguagens: py 75 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de técnicas para o F22 que o plano não menciona: sumarização hierárquica de comunidades (busca global estilo GraphRAG), chunker semântico por similaridade entre sentenças e a auditoria de consistência entre stores vetoriais/grafo/KV. A implementação em Python não é reaproveitável diretamente; seria traduzir as ideias para o motor local do zylos-rag.
- Já no plano: F22 cobre embeddings locais, sqlite-vec, busca híbrida BM25+vetor, fatiamento e reindexação (22.1-22.8); 34.7 cobre RAG multimodal; 34.20 cobre memória em camadas. Nada no plano cobre grafo de conhecimento/GraphRAG com comunidades.

✓ Index coordena três backends de storage (grafo, KV e vetorial) com checagem de consistência de dimensões de embedding entre stores e validação de IDs duplicados em upsert — `ragu/graph/index.py` · `Index`
✓ Relatório de auditoria de consistência do grafo com checks machine-readable e renderização em texto — `ragu/graph/index.py` · `ConsistencyReport`
✓ Chunker semântico que embute sentenças, calcula similaridade entre consecutivas e funde recursivamente até caber no limite de tokens — `ragu/chunker/chunkers.py` · `SemanticTextChunker`
✓ Motor de busca global por comunidades com streaming de eventos — `ragu/search_engine/global_search.py` · `GlobalSearchEngine`
✓ Plano de consulta como motor de busca distinto — `ragu/search_engine/query_plan.py` · `QueryPlanEngine`
✓ Extração de entidades/relações em duas etapas com validação por LLM — `ragu/triplet/two_stage_extractor.py` · `TwoStageArtifactsExtractorLLM`
✓ Pipeline de construção do grafo com sumarização de comunidades e artefatos — `ragu/graph/graph_builder_pipeline.py` · `InMemoryGraphBuilder`
✓ Script que sintetiza corpus, extrai artefatos e filtra exemplos ruins com juiz LLM (notas 1-10) para gerar exemplos few-shot ICL — `scripts/generate_icl_examples.py` · `JudgeRatingModel`

### raiyanyahya/recall — garimpar

- Código: 51 arquivos, 52 KB; linguagens: py 13 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria como referência de desenho para o F22/34.20: captura incremental de rastro de sessão, redação de segredos antes de persistir memória (reforça o 35.7) e compactação de contexto extrativa local sem LLM como camada barata antes do resumo semântico. O código Python em si não entra no zylos.
- Já no plano: parcialmente: 22.5/22.8 e 34.20 cobrem memória e reindexação, 35.7 cobre filtro de dados sensíveis, 37.6 cobre /compactar — mas compactação extrativa local sem LLM e captura incremental por offset não estão explicitamente cobertas

✓ Captura incremental de transcrição por offset de bytes, gravando só o novo em history.md a cada disparo do hook Stop/SessionEnd — `scripts/capture.py` · `capture_session`
✓ Redação de segredos aplicada antes de persistir o histórico em arquivo versionável — `scripts/capture.py` · `redact`
✓ Escrita sem seguir symlinks (O_NOFOLLOW) e confinamento do diretório de saída ao projeto para não gravar fora do cwd — `scripts/common.py` · `_open_nofollow`
✓ Resumo extrativo TextRank com backend numpy e fallback puro-Python, sem LLM nem rede, com equivalência entre backends verificada — `benchmarks/bench.py` · `_textrank_numpy`
✓ Heurística local de próximos passos que separa instruções/meta-frases de trabalho pendente real, via expressões regulares de pistas — `scripts/make_context.py` · `_next_steps`
✓ Geração determinística de context.md com objetivo, resumo, arquivos tocados, comandos e git ground-truth (diff --stat e log) — `scripts/make_context.py` · `build`
✓ Adaptador para outro harness (opencode) que fala só com a CLI pública (session list/export) e normaliza eventos ao mesmo formato do parser — `scripts/harness_opencode.py` · `collect_events`
✓ Config por projeto tolerante a falhas: apenas chaves conhecidas, coerção de tipo sobre os defaults, config corrompida cai no default — `scripts/config.py` · `_coerce`

### rillmd/rill — garimpar

- Código: 223 arquivos, 117 KB; linguagens: sh 17 arq., mjs 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco como código (é bash/Python/Markdown, não Rust). Ideias aproveitáveis: o verificador de registro de destilação com cobertura obrigatória e totais recalculados (inspiração para F34.20/F22), e o hook de PII com allowlist de comparação exata de valor e verificação por LLM (refina o 35.7). O formato de skills com testes de shell também dialoga com 37.12.
- Já no plano: Parcialmente: 35.7 (filtro de dados sensíveis), 34.20 (memória em camadas), 37.12 (skills completas), 35.9 (rotina por demonstração)

✓ Máquina de estados de workspace com transições fechadas (close/reopen/requeue/complete/snooze), fila de destilação via status distill-pending e registro append-only em JSONL verificado por regras de cobertura — `lib/workspace/rill_workspace.py` · `Record`
✓ Verificação estrita do registro de destilação: cobertura de arquivos, um desfecho por candidato, totais recalculados das linhas (nunca lidos do resumo) — `lib/workspace/rill_workspace.py` · `coverage_files`
✓ Hook pre-commit que detecta PII (telefones/e-mails) com allowlist por cofre de comparação exata de valor e verificação de falsos positivos via LLM (claude -p ou codex exec com fallback) — `bin/hooks/pre-commit-pii-check.sh` · `filter_allowlist_values`
✓ Verificador de renderização de livro que divide capítulos em headings com reconhecimento de blocos de código e projeta propostas (mini-PRs de conteúdo) alinhadas à seção alvo — `lib/book/build.mjs` · `parseInboxItems`
✓ Biblioteca de plugins com dedupe de sincronização por chave (arquivo .synced centralizado em plugins/.state) e checagem declarativa de dependências — `plugins/_lib.sh` · `is_already_synced`
✓ Hook pre-push que bloqueia commits com termos privados lidos de arquivo FORA do repositório (modo mecanismo-only sem o arquivo) — `bin/hooks/pre-push-pii-mapping-check.sh` · `scan_commit`
✗ Suite de testes em shell para skills, hooks, guardas de regex/PII e portabilidade, com asserções reutilizáveis — `test/assertions/lib.sh` · `check-frontmatter`

### scaccogatto/okf-skills — garimpar

- Código: 447 arquivos, 91 KB; linguagens: py 19 arq., js 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O protocolo de 'trust tier' e lifecycle de skills (stale_after, superseded_by, verificação humana vs máquina) enriquece as skills do 37.12 e a curadoria do 32.6; o benchmark gate/trust com nota determinística e análise pré-registrada serve de modelo para os evals do 22.6 e do noturno 13.7; o formato .okf de decisões datadas pode inspirar memória wiki do 34.20. Nada disso é memória vetorial/RAG, a categoria antiga estava errada.
- Já no plano: não

✓ Servidor MCP somente leitura sobre um bundle OKF com três ferramentas (search_concepts, read_concept, get_neighbors), regras de confiança por tiers, lifecycle e resolução de links — `servers/okf_mcp.py` · `trust`
✓ Runner de benchmark de confiança que monta trials com item + distratores e roda conversas tool-use contra CLI congelada, abortando em preflight — `benchmark/trust/run.py` · `discover_items`
✓ Derivação determinística da variante B (frontmatter reduzido a type/title/description) com verificação de identidade byte a byte do corpo — `benchmark/trust/run.py` · `strip_frontmatter_to_core`
✓ Pipeline de dois estágios (writer com AGENTS.md gate, consumer) com nota determinística a partir dos arquivos deixados, sem juiz de modelo — `benchmark/gate/pipeline.py` · `grade_writer`
✓ Análise pré-registrada com redução pareada, IC bootstrap e veredito pass/fail por efeito mínimo — `benchmark/gate/analyze.py` · `contrast`
✓ Hook de Stop opt-in que bloqueia fim de turno quando há mudanças não commitadas sem atualização correspondente do bundle .okf, inclusive repositórios aninhados — `hooks/okf-stop-check.sh` · `frontmatter_has`
✓ Especificação de skills/validação em Markdown com índice, decisões datadas e log de lifecycle — `.okf/skills/validate.md` · `validate`
✓ Parser de frontmatter estrito que rejeita chaves duplicadas e degrada a não-conceito em vez de quebrar — `servers/okf_mcp.py` · `UniqueKeyLoader`

### silverbulletmd/silverbullet — garimpar

- Código: 2379 arquivos, 79 KB; linguagens: ts 664 arq., rs 295 arq., tsx 158 arq., js 3 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O design do server-search (FileStamp + ChangeFeed + IndexSink com lotes e progresso) é uma referência limpa para o item 22.8 de reindexação incremental e para o motor de RAG do F22. O server-mcp em Rust serve de modelo compacto para o 27.1/27A (dispatcher JSON-RPC sem sessões, ToolSet injetável). O runtime Lua com budget é inspiração marginal para o F30, mas o plano já escolheu JS/Python via WASM.
- Já no plano: F22 (22.1-22.8), F27 27A (27.1-27.6), F30; conceito de skills aparece em server_space_tools::skills mas 37.12 já cobre skills

✓ Implementa um runtime Lua completo em TypeScript com metatables, stack de fechamento (__close), escopo por página e orçamento de execução (LuaBudget) para limitar avaliação — `client/space_lua/runtime.ts` · `LuaStackFrame`
✓ Expõe um sistema de indexação de objetos por página (tags, tasks, headers, relations, data blocks) com consultas via coleções Lua e esquemas JSON por tag — `plug-api/syscalls/index.ts` · `indexObjects`
✓ Servidor MCP em Rust sem sessões: dispatch JSON-RPC num único endpoint /.mcp, com ToolSet e Authenticate injetados pelo embedder e gate de ativação em runtime — `server-mcp/src/lib.rs` · `mcp_router`
✓ Abstração de índice com sincronização incremental: carimbos por arquivo (mtime+tamanho), feed de mudanças, lotes de apply com limites e estados de abertura (Reused/Resumed/Fresh) — `server-search/src/index.rs` · `IndexSink`
✓ Regra única do que o índice pode reter: só páginas Markdown legíveis, UTF-8 válido e abaixo de MAX_FILE_BYTES, recusando sem ler arquivos grandes — `server-search/src/index.rs` · `page_text`
✓ Camada de servidor comum em Rust define a abstração de armazenamento SpacePrimitives e módulos de crypto, reconciliação, revisões e upgrade — `server-common/src/lib.rs` · `SpacePrimitives`
✓ Transporte de cliente via Chrome headless com pool e supervisor, para o servidor avaliar Space Lua e responder à API de objetos — `server-runtime-chrome/src/lib.rs` · `ChromePool`
✓ Tipos centrais de objeto indexável com ref, tag raiz, tags herdadas (itags) e faixa de origem no texto — `plug-api/types/index.ts` · `ObjectValue`

### sliamh11/deus — garimpar

- Código: 1281 arquivos, 44 KB; linguagens: py 229 arq., ts 203 arq., rs 27 arq., sh 19 arq., tsx 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão do gateway de ingresso como chokepoint único (verify do handler antes do handle, controles transversais antes de qualquer rota) reforça o desenho do F18.5/F16.3; as primitivas de async e a taxonomia de erros são referência de disciplina para crates novos. O autorregistro de canais que se desativam sem credenciais é um detalhe útil para o F15.8/channels. Não há mecanismo novo que o plano não cubra.
- Já no plano: F16.3/F16.7/F18.5 (gateway, rate limit, filtro), F15.8 (canais), F13/F26 (qualidade e erros); skills/wardens em Markdown batem com F38 (obra/superpowers, mattpocock/skills)

✓ Orquestrador central que sobe proxy de credenciais, proxy de ferramentas, gateway de ingresso, banco, fila de grupos e registro de runtimes Claude/OpenAI/llama.cpp com desligamento gracioso em SIGTERM — `src/index.ts` · `initRuntimeRegistry`
✓ Gateway de ingresso único em Node http puro: allowlist de IP pelo peer não-falsificável, rate limit por IP, teto de bytes do corpo com 413 e despacho por prefixo de rota para handlers com verify() próprio — `src/ingress/gateway.ts` · `createIngressGateway`
✓ Taxonomia de erros em quatro classes disjuntas (retriável, usuário, fatal, base) com causa preservada e serialização para log — `src/errors/index.ts` · `RetryableError`
✓ Primitivas nomeadas de fronteira assíncrona: fire-and-forget com dono no log de falha, timeout com RetryableError e paralelo com política de falha por quórum em vez de short-circuit — `src/async/index.ts` · `allSettledOrThrow`
✓ Registro de runtimes de agente plugáveis (container, Claude, OpenAI, llama.cpp) com capacidades e sessões tipadas — `src/agent-runtimes/index.ts` · `RuntimeRegistry`
✓ Barrel de canais com autorregistro: WhatsApp, Telegram, Discord, Gmail, Outlook, Slack, Teams e webhook retornam null quando sem credenciais, então canais não configurados desativam sozinhos — `src/channels/index.ts` · `mcp-telegram`
✓ Provedores de autenticação Anthropic/OpenAI com cache de credenciais, refresh próativo de OAuth e registro lazily garantido para testes — `src/auth-providers/index.ts` · `AnthropicAuthProvider`
✓ Formatação de mensagens para contexto do modelo com escape XML, fuso horário e remoção de tags <internal> na resposta de saída — `src/router.ts` · `formatOutbound`

### sokistar24/multimodal-graph-rag — garimpar

- Código: 348 arquivos, 62 KB; linguagens: py 75 arq., ps1 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Os itens 34.7 (RAG multimodal com figuras/tabelas ligadas a seções) e F22 poderiam se inspirar no mecanismo de grafo de triplas com proveniência por documento e no bundle de evidências por modalidade. O cliente com custo contabilizado por chamada e snapshot de preços congelado também dialoga com o 25.2 (eficiência de tokens) e o 35.2 (gasto aprovado). É inspiração de método, não código Rust aproveitável diretamente.
- Já no plano: F22 (22.1-22.8) cobre embeddings locais, busca híbrida e memória; 34.7 cobre RAG multimodal; 25.2 e 35.2 cobrem custo de tokens. O grafo de triplas com proveniência e o bundle de evidências multimodal não estão explicitamente cobertos.

✓ Constrói grafo de conhecimento dirigido em NetworkX a partir de triplas [sujeito, relação, objeto] extraídas por LLM de cada chunk do corpus, com cache por chunk — `src/multimodal_graph_rag/retrieval/graph.py` · `KnowledgeGraph`
✓ Lookup no grafo casa entidades do query como palavras inteiras e renderiza triplas incidentes como fatos, com teto e deduplicação — `src/multimodal_graph_rag/retrieval/graph.py` · `facts_for_query`
✓ Cliente único de modelo que registra tokens, latência e custo por chamada a partir de snapshot de preços congelado, com orçamento de retentativas — `src/multimodal_graph_rag/clients.py` · `ModelClient`
✓ Snapshot de preços versionado (schema_version 1, captured_on) que recusa cobrar modelo sem preço congelado — `src/multimodal_graph_rag/clients.py` · `PricingSnapshot`
✓ Registro de execução versionado em JSONL com evidências (bundle por modalidade texto/grafos/imagem), métricas e custo — `src/multimodal_graph_rag/schemas.py` · `RunRecord`
✓ Registro de pergunta com fontes ouro, requisito de evidência e status de vazamento, com hash de conteúdo estável como id — `src/multimodal_graph_rag/schemas.py` · `QuestionRecord`
✓ Erros explícitos em vez de valores silenciosos (zero pontuado, lista vazia, cache reconstruído, preço adivinhado) — `src/multimodal_graph_rag/errors.py` · `MissingEvidenceError`
✓ Congelamento e validação de manifesto de release com checksums SHA-256 por arquivo de resultados — `src/multimodal_graph_rag/artifacts/manifest.py` · `freeze_manifest`

### sopaco/cortex-mem — garimpar

- Código: 242 arquivos, 43 KB; linguagens: rs 93 arq., ts 7 arq., svelte 5 arq., js 3 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A arquitetura de camadas de leitura progressiva (resumo/visão geral/conteúdo) e o serviço de esquecimento (memory_cleanup) são referências concretas para os itens 34.20 e F22 do plano, e o disparo automático de extração por inatividade do MCP pode inspirar o item 32.6 (curador de memória em segundo plano). A dependência de Qdrant e de APIs de embedding/LLM externas não serve: o zylos já definiu embeddings ONNX locais e sqlite-vec.
- Já no plano: F22 (22.1 a 22.8), 34.20 (memória em três camadas) e 32.6 já cobrem a maior parte; sobram apenas detalhes de curadoria a garimpar

✓ Sistema de memória baseado em arquivos com URI virtual cortex:// e leitura em camadas (resumo L0 e visão geral L1 em vez do conteúdo completo) — `cortex-mem-cli/src/main.rs` · `Commands::Get`
✓ Geração e manutenção de arquivos de camada .abstract.md e .overview.md por diretório, com regeneração dos que passam de 2K caracteres — `cortex-mem-cli/src/commands/layers.rs` · `ensure_all`
✓ Mecanismo de esquecimento de memórias (memory_cleanup) implementado como serviço com configuração e estatísticas — `cortex-mem-core/src/memory_cleanup.rs` · `MemoryCleanupService`
✓ Atualização incremental de memórias com rastreamento de versão e atualização em cascata das camadas com debouncer — `cortex-mem-core/src/cascade_layer_updater.rs` · `CascadeLayerUpdater`
✓ Servidor MCP real sobre rmcp com transporte stdio, extração automática de memórias por limiar de mensagens e tempo de inatividade — `cortex-mem-mcp/src/main.rs` · `MemoryMcpService`
✓ Motor de busca vetorial com análise de intenção por LLM que reescreve a consulta e ajusta limiar e pesos L0/L1/L2, desativável para reduzir latência — `cortex-mem-config/src/lib.rs` · `enable_intent_analysis`
✓ Armazenamento vetorial em Qdrant externo com sincronização e limpeza de vetores órfãos (status, reindex e prune com dry_run) — `cortex-mem-core/src/vector_store/qdrant.rs` · `QdrantVectorStore`
✓ Isolamento por tenant e usuário em toda a pilha, incluindo CLI, API HTTP em axum e seletor de tenant na UI de insights — `cortex-mem-service/src/routes/tenants.rs` · `AppState`

### startrail-org/pixelrag — garimpar

- Código: 410 arquivos, 55 KB; linguagens: py 135 arq., tsx 22 arq., sh 14 arq., mjs 7 arq., ts 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada plugável direto: é Python/torch/FAISS, e o F22 já defini embeddings ONNX locais + sqlite-vec + BM25 híbrido. O valor é conceitual para o item 34.7 (RAG multimodal): a ideia de fatiar páginas como tiles de screenshot com y_offsets/tile_heights como metadados de citação, o manifest de captura incompleta e o fluxo de captura CDP com estratégias múltiplas podem inspirar o design em Rust.
- Já no plano: F22 (22.1–22.8, memória semântica local) cobre o RAG textual; 34.7 cobre RAG multimodal — este repositório só informa esse último.

✓ Renderiza páginas e documentos locais em tiles de screenshot via CDP/Chrome, com múltiplas estratégias de captura (fullpage, multitab, pipelined, overlap) e workers paralelos — `render/src/pixelrag_render/render.py` · `render_urls`
✓ Constrói índice vetorial FAISS (IVFFlat e IVFPQ com pq_m/pq_nbits) a partir de shards .npz, com dedup vetorizado por chave int64 de (article_id, tile_index, chunk_index) — `embed/src/pixelrag_embed/index.py` · `build_ivf`
✓ Metadados do índice guardam y_offsets e tile_heights por tile, permitindo mapear hit vetorial de volta para a posição vertical da página (base de citações visuais) — `embed/src/pixelrag_embed/index.py` · `_dedup_keys`
✓ Benchmark de memória de construção do índice com validação por oracle (overlap@k com busca exata) comparando builder legado vs streaming, com medição de pico de RSS — `benchmarks/index_build_memory.py` · `build_streaming_ivf`
✓ Tool de agente que captura página como tiles e devolve caminhos ordenados para leitura visual, com manifest tiles.json sinalizando captura incompleta (complete: false) — `plugin/opencode/index.js` · `PixelbrowsePlugin`
✓ Demo de descoberta web via MCP cliente (Streamable HTTP) chamando web_search/web_fetch e alimentando o renderizador — `demos/parallel_search/run.py` · `search_pages`
✓ CLI guarda-chuva que despacha por estágio (chunk, embed, build-index, index, monitor, serve) com hint de instalação por pacote — `src/pixelrag/cli.py` · `STAGES`
✓ API de busca servida com backends e render sob demanda, incluindo orçamento e cache de tiles — `serve/src/pixelrag_serve/api.py` · `render_ondemand`

### stratalab/strata-core — garimpar

- Código: 3228 arquivos, 311 KB; linguagens: rs 642 arq., py 5 arq., sh 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referências para o F22 (índice vetorial com artefatos/manifest e política de índice, em vez de só sqlite-vec), para o 28.3/28.5 (ProviderStatus/InferenceCapability como modelo de capacidades e descoberta de provedores sem expor chave) e para o 35.1 (CommitDurability/receipt como inspiração de recibo de escrita). O MCP serve como exemplo de escopo de sessão, mas o zylos já tem MCP próprio no F27.
- Já no plano: F22 (22.1-22.8), 28.3/28.5, 27.1-27.6, 35.1

✓ Motor expõe serviço vetorial completo (coleções, métricas de distância, filtros de metadados, busca) na API pública do engine — `crates/engine/src/lib.rs` · `VectorService`
✓ Durabilidade configurável como modo explícito do banco, reexportada no contrato do engine — `crates/engine/src/lib.rs` · `DurabilityMode`
✓ Trait unificado de inferência com generate/embed_batch/rank e dim de embedding, provider-agnóstico (Local, Anthropic, OpenAI, Google) — `crates/inference/src/lib.rs` · `InferenceEngine`
✓ Runtime reporta diagnóstico pré-execução por provedor (chave presente, variável de ambiente, base_url, pronto) sem nunca expor a chave — `crates/inference/src/runtime.rs` · `ProviderStatus`
✓ Capacidade por modelo declarada antes de qualquer chamada (can_embed, can_rank, supports_tools, supports_json_schema) — `crates/inference/src/runtime.rs` · `InferenceCapability`
✓ Servidor MCP embutido na CLI, com escopo de sessão (branch/space) aplicado antes de servir stdio — `crates/cli/src/lib.rs` · `serve_mcp`
✓ Cache quente em GPU como tier residente sobre o store de registro, com arena, streams e PTX JIT via dlopen — `crates/gpu-cache/src/lib.rs` · `DeviceArena`
✗ Testes de vetor incluem HNSW, planejador de índice, artefatos e política de índice — `crates/engine/tests/engine_vector/index_hnsw.rs` · `index_hnsw`

### supermemoryai/opencode-supermemory — garimpar

- Código: 64 arquivos, 101 KB; linguagens: ts 36 arq., mjs 3 arq., sh 1 arq., tsx 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (nenhum LICENSE no repositório))
- Serve ao zylos: Os padrões de dedupe de consultas de recall, captura de turnos com redação de conteúdo privado e injeção de contexto request-local são reaproveitáveis como referência de design para o F22 e os itens 34.20/35.8 (contexto em camadas). A dependência do SaaS Supermemory e a ausência de licença impedem uso direto do código.
- Já no plano: F22 (22.1-22.8) cobre memória/RAG local; 34.20 (memória em três camadas), 35.8 (contexto em 3 camadas) e 35.6 (barreira de vazamento) cobrem captura, compactação e privacidade; falta coberto em nenhum item: dedupe de consultas de recall e cache por escopo de credencial

✓ Plugin V1 do OpenCode que intercepta chat.message e injeta contexto de memória e recall como partes sintéticas da mensagem — `src/index.ts` · `SupermemoryPlugin`
✓ Detecção de palavras-chave de memória (remember, keep in mind etc.) que remove blocos de código antes de testar o regex — `src/v2/runtime.ts` · `detectMemoryKeyword`
✓ Injeção de contexto na cópia local da última mensagem do usuário, reaplicada a cada chamada do modelo, com fallback para mensagens congeladas — `src/v2/runtime.ts` · `applyInjection`
✓ Agrupa a transcrição da sessão em turnos completos de usuário/assistente para captura, ignorando mensagens sintéticas e turnos totalmente privados — `src/v2/runtime.ts` · `buildTranscriptTurns`
✓ Redação de conteúdo antes de capturar: texto marcado como privado é removido e turno totalmente privado é ocultado — `src/v2/runtime.ts` · `sanitizeCaptureText`
✓ Escopo de dedupe/cache local derivado de SHA-256 da URL da API mais credencial, para não rebuscar recall idêntico — `src/config.ts` · `getDedupeScope`
✓ Fetch autenticado que resolve o bearer a cada envio, refletindo login/rotação/logout sem reiniciar — `src/config.ts` · `createAuthenticatedFetch`
✓ Comando de indexação de codebase é um prompt embutido em código que instrui o agente a salvar memórias tipadas com escopo projeto/usuário — `src/cli.ts` · `SUPERMEMORY_INDEX_COMMAND`

### thedotmack/claude-mem — garimpar

- Código: 4319 arquivos, 87 KB; linguagens: ts 1034 arq., tsx 180 arq., py 115 arq., mjs 56 arq., js 22 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serve como referência de design (não de código, pois é TS/Bun): ciclo de captura-observação-resumo por hooks, injeção de memória no system prompt com dedupe e limites, supervisão de worker com PID file e desligamento limpo, e clientes de memória para vários harnesses externos. Os mecanismos de memória semântica e cliente MCP já têm equivalentes no plano.
- Já no plano: F22 (memória semântica), 37.3 (ganchos do laço do agente), 35.8 (contexto em 3 camadas), 27.16/37.16 (cliente MCP), F20 (daemon/supervisor)

✓ CLI de instalação e runtime com subcomandos de worker, backup/restore do banco, importação de memórias de terceiros e servidor MCP stdio — `src/npx-cli/index.ts` · `parseInstallOptions`
✓ Supervisor de processo worker com verificação de PID file (estado alive/stale/invalid), varredura de árvores órfãs de chroma-mcp e cascata de desligamento com tratadores de sinal — `src/supervisor/index.ts` · `validateWorkerPidFile`
✓ Adaptadores de plataforma que normalizam hooks para mais de doze harnesses (claude-code, codex, cursor, gemini, kimi, windsurf etc.) numa interface comum — `src/cli/adapters/index.ts` · `getPlatformAdapter`
✓ Registro de handlers de eventos de hook (contexto, observação, summarize, session-end, file-edit, pós-compactação) com re-injeção de linha do tempo de memória após compactação — `src/cli/handlers/index.ts` · `getEventHandler`
✓ Integração OpenCode com injeção de contexto semântico configurável, cache por sessão de contexto de memória e timeout limitado de requisições ao worker — `src/integrations/opencode-plugin/core.ts` · `fetchSemanticForPrompt`
✓ Plugin para DeepSeek Harness que monta ferramentas de memória, skill de busca de memória e hooks de ciclo de vida sobre a API HTTP do worker local — `src/integrations/dsh-plugin/index.ts` · `applyMemoryTools`
✓ Extensão Pi com fila de captura serializada por sessão, ancoragem do prompt nativo persistido e injeção de memória no system prompt via transformação de mensagens — `src/integrations/pi-extension/index.ts` · `extractTextContent`

### tirth8205/code-review-graph — garimpar

- Código: 629 arquivos, 505 KB; linguagens: py 102 arq., ts 17 arq., mjs 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias para o F22 e o 37.18: índice híbrido FTS5+BM25 com tokens de camelCase para código, atualização incremental do grafo por diff de linhas (_ordered_pairs), marcação de arestas ambíguas com tier de confiança, e padrões de servidor MCP robusto (offload de thread, timeout com dica, multi-repo com repositório registrado obrigatório). Tudo em Python, então é transcrição de mecanismo, não dependência.
- Já no plano: Parcial: 22.3 (busca híbrida BM25+FTS5), 22.8 (reindexação incremental), 37.18 (inteligência de código via LSP), 27A (servidor MCP) e 34.2 (rastro vira teste); o grafo de conhecimento de código com raio de impacto não está coberto

✓ Guarda estrutura de código como nós (File, Class, Function, Type, Test, DocSection) e arestas (CALLS, IMPORTS_FROM, INHERITS, TESTED_BY, DEPENDS_ON) num grafo SQLite com consultas de raio de impacto e extração de subgrafo — `code_review_graph/graph.py` · `GraphStore`
✓ Coluna derivada name_tokens quebra camelCase/PascalCase para o FTS5 indexar sub-palavras que o tokenizer unicode61 não produz, melhorando BM25 de identificadores — `code_review_graph/graph.py` · `node_index_tokens`
✓ Chamada ambígua entre duas definições no mesmo arquivo não é ligada à primeira: a aresta fica com candidatos, tier AMBIGUOUS e confidence 0.4, e se religa quando resta uma só definição — `code_review_graph/graph.py` · `_bound_collision_extra`
✓ Servidor MCP (stdio ou HTTP em localhost) com mais de 30 ferramentas (get_impact_radius, semantic_search_nodes, detect_changes_func) rodadas em thread com timeout CRG_TOOL_TIMEOUT e selo de proveniência — `code_review_graph/main.py` · `_offload`
✓ Em modo --multi-repo, todo tool call precisa nomear um repositório registrado, sem fallback para cwd, evitando responder sobre repositório que o cliente não citou — `code_review_graph/main.py` · `_registered_repo_root`
✓ Emparelhamento por programação dinâmica de números de linha antigos/novos para religar arestas depois de uma edição sem reconstruir o grafo — `code_review_graph/graph.py` · `_ordered_pairs`
✓ CLI com build/update/watch incremental, daemon multi-repositório, wiki e benchmarks de eficiência de tokens (eval/token_benchmark.py, eval/benchmarks/incremental_fidelity.py) — `code_review_graph/cli.py` · `_BANNER_GROUPS`
✓ Loop de memória: resultados de perguntas/respostas salvos como Markdown com frontmatter YAML e nós relacionados para re-ingestão no grafo — `code_review_graph/memory.py` · `save_result`

### tobi/qmd — garimpar

- Código: 329 arquivos, 220 KB; linguagens: ts 57 arq., py 25 arq., mjs 6 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Como referência de design (não de código, que é TS): chunking AST por tree-sitter para arquivos de código no F22.4; reranker local GGUF (hoje o F22 só tem embeddings ONNX e RRF, sem rerank); padrões de servidor MCP com instruções dinâmicas do estado do índice, origin-guard e locks SQLite entre processos para o F27A e o F18.
- Já no plano: F22 (22.1-22.4, 22.6-22.8), F27A (27.1, 27.5), F18 (18.3), F26.2 (fuzzing) cobrem a maior parte; chunking AST e rerank local não estão no plano

✓ SDK de store com busca híbrida unificada (expansão de consulta + rerank LLM), busca lex (BM25) e busca vetorial separadas, com filtros de metadados e limite de candidatos — `src/index.ts` · `QMDStore`
✓ Chunking consciente de AST via web-tree-sitter para TS/JS/Python/Go/Rust, com queries s-expression por linguagem, pontuação de pontos de quebra (struct/trait/impl=100) e fallback para regex quando a gramática falha — `src/ast.ts` · `getASTBreakPoints`
✓ Servidor MCP que expõe busca e documentos como ferramentas e recursos qmd://, com instruções dinâmicas construídas do estado real do índice e cache TTL de 60s — `src/mcp/server.ts` · `createMcpServer`
✓ Guarda de origem de requisições para o servidor MCP, validando origem antes de aceitar chamadas — `src/mcp/server.ts` · `checkRequestOrigin`
✓ Filtro de metadados com gramática validada em runtime (parse de filtro e match com grupos, negações e condições), reexportado para todas as superfícies de busca — `src/index.ts` · `parseMetadataFilter`
✓ Benchmark de reranker local medindo paralelismo de contextos, VRAM por contexto e RSS, usando modelo GGUF Qwen3-Reranker-0.6B via node-llama-cpp — `src/bench-rerank.ts` · `benchmarkConfig`
✓ Config de coleções compartilhada entre processos (CLI, daemon MCP, SDK) com lock exclusivo em banco sidecar SQLite e publicação por rename atômico, além de config local por projeto em .qmd/ — `src/collections.ts` · `findLocalConfigPath`

### vectifyai/pageindex — garimpar

- Código: 189 arquivos, 302 KB; linguagens: py 103 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência algorítmica para o F22.4 (fatiamento por estrutura de títulos/parágrafos) e para o 34.7 (RAG multimodal com figuras e tabelas ligadas à seção): a árvore de outline extraída do PDF sem vetor é uma alternativa/complemento ao BM25+sqlite-vec do F22. A camada de ferramentas de agente (TOOL_CONTRACT) também inspira o desenho de recursos/pesquisa de documentos no MCP do 27.5. Como é Python, a assimilação seria re-implementar as heurísticas em Rust, não usar como dependência.
- Já no plano: F22.4, F22.2/F22.3, 34.7, 27.5

✓ Pipeline completo que extrai sumário (TOC) de PDF sem LLM: parse caractere a caracteres via PDFium, agrupamento em linhas/blocos, classificação de cabeçalho/rodapé/marca d'água, detecção de título e montagem de outline — `pageindex/flash/main.py` · `extract_toc`
✓ Serializa o outline em árvore JSON com títulos e intervalos de páginas (start_index/end_index), que é a base do RAG sem vetor — `pageindex/flash/main.py` · `OutlineNode`
✓ Contrato de ferramentas para agentes (browse_documents, get_document_structure, get_page_content) com esquemas JSON idênticos ao servidor MCP da nuvem e envelope de erro nunca-raising — `pageindex/agent_tools.py` · `TOOL_CONTRACT`
✓ Parsing de citações <doc=;page=;block= box=...> em respostas de chat, com deduplicação e validação de caixa normalizada — `pageindex/client.py` · `_parse_citations`
✓ Consumo de bookmarks embutidos do PDF de forma confiável (híbrido com estrutura detectada) — `pageindex/flash/main.py` · `use_embedded_toc`
✓ SDK de chat com stream tipado de eventos (thinking/answer/tool_call/tool_result) e visão de eventos sem efeito colateral de leitura — `pageindex/chat_stream.py` · `ChatStream`
✓ Pipeline paralelo de extração no nível de caractere (cmap, geometry, font_unicode, remerge) independente de qualquer API de nuvem — `pageindex/flash/parser_pdfium_charlevel/pipeline.py` · `pipeline`
✗ Otimização determinística da árvore para custo de busca, reportando complexidade de pior caso em páginas antes/depois — `run_pageindex.py` · `optimize_tree`

### yishentu/claudian — garimpar

- Código: 1883 arquivos, 32 KB; linguagens: ts 864 arq., mjs 22 arq., js 7 arq., cjs 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de implementação para F27 (ACP como cliente/agente, agentes externos tipo Claude/Codex CLI) e para itens do F37 (rewind 37.5, permissões nomeadas 37.4, skills 37.12, subagentes 37.13): a taxonomia de eventos de execução, o ledger de interações pendentes e o estado de segmentos de sessão são desenhos maduros para inspirar as traits Rust. Não há código portável direto (é TypeScript/Obsidian, não Rust).
- Já no plano: 27.15, 27.16, 27.9, 27.10, 37.4, 37.5, 37.12, 37.13, 34.15

✓ Cliente ACP completo: conexão JSON-RPC, subprocesso, normalização de eventos de sessão e adaptador de permissões para agentes externos — `src/providers/acp/index.ts` · `ACPClientConnection`
✓ Registry de provedores com transições de sessão, lease e hooks de transição para execuções de provedor — `src/core/execution/index.ts` · `ProviderExecutionLifecycleRegistry`
✓ Sessão de execução com rewind (voltar atrás em conversa) com modos e prévia de conflito — `src/core/execution/index.ts` · `RewindableExecutionSession`
✓ Branching de conversas com recuperação de estado e fork de sessões — `src/core/execution/index.ts` · `BranchableExecutionSession`
✓ Interações de aprovação e pergunta ao humano tipadas, com opções de decisão de aprovação — `src/core/execution/index.ts` · `ProviderApprovalInteractionRequest`
✓ Skills de agente com codec, validação por frontmatter e repositório, sincronizadas com Claude — `src/features/agent-skills/AgentSkillCodec.ts` · `AgentSkillCodec`
✓ Provedor Codex com gestão de segmentos de thread nativa, fork e replay de histórico ao desvincular — `src/providers/codex/types/index.ts` · `clearCodexResumeState`
✓ Snapshots de sessão com motivos de invalidação e status — `src/core/execution/index.ts` · `SessionSnapshotState`

### yoloshii/clawmem — garimpar

- Código: 494 arquivos, 144 KB; linguagens: ts 141 arq., py 4 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As ideias de scoring composto (meia-vida por tipo de memória, boost de acesso, pesos por intenção da consulta) e a memória auto-evolutiva com vínculos tipados contradizem/suportam podem refinar o F22 (memória semântica local) e o item 34.20 (memória em três camadas). O harness de eval offline com gold labels e o padrão de ganchos antes/depois de turno e antes de compactação servem ao F22.6 e ao 37.3. A implementação em TypeScript/Bun presa ao OpenClaw não é portável diretamente para o Rust do zylos.
- Já no plano: F22 (22.1-22.8), 34.20, 22.6 (evals), 37.3 (ganchos do laço do agente), 35.8 (contexto em camadas)

✓ Camada de scoring composto sobre busca bruta: decaimento por meia-vida por tipo de conteúdo, baseline de confiança por tipo, boost por frequência de acesso e pesos ajustados por intenção de recência na consulta — `src/memory.ts` · `compositeScore`
✓ Memórias classificadas em episódica/semântica/procedural inferidas do caminho e do corpo do documento — `src/memory.ts` · `inferMemoryType`
✓ Servidor REST local com busca keyword/semantic/hybrid (BM25 + vetor com merge e dedupe por caminho), token Bearer, guarda de Origin/Host e degradação reportada da perna vetorial — `src/server.ts` · `handleSearch`
✓ Busca híbrida com dedupe por filepath mantendo o maior score e enriquecimento com scoring composto e diversidade MMR — `src/server.ts` · `applyMMRDiversity`
✓ Harness de avaliação offline que repete consultas reais contra gold labels, calcula métricas por documento e falha duro em ambiguidade de identidade do documento recuperado — `src/eval/run.ts` · `EvalIntegrityError`
✓ Plugin de memória para host de agente: injeta contexto recuperado no prompt antes de cada turno e extrai estado (decisões, handoffs) antes da compactação, com ordem de ganchos justificada pelo comportamento do host — `src/openclaw/engine.ts` · `handleBeforePromptBuild`
✓ Sistema de memória auto-evolutiva: notas de memória geradas por LLM com palavras-chave/tags/contexto e vínculos tipados (semantic/supporting/contradicts) com confiança, com parsers tolerantes a JSON quebrado — `src/amem.ts` · `parseLinkGenerationFromLLM`
✓ Sidecar de rerank seq-cls servido em /v1/rerank, plugável por URL como perna opcional do pipeline de recuperação — `extras/rerankers/zerank-2-seq/server.py` · `rerank`

### kdsz001/openwiki — descartar

- Código: 254 arquivos, 114 KB; linguagens: rs 55 arq., tsx 24 arq., ts 23 arq., py 3 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ App Tauri (React/TS frontend, Rust backend) que captura clipboard e conteúdo de tela e grava em SQLite com migrações versionadas — `src-tauri/src/lib.rs` · `CaptureDetector`
✓ Servidor MCP embutido apenas para expor consultas read-only da wiki local a outros apps via stdio — `src-tauri/src/mcp_server.rs` · `serve_stdio`
✓ Geração de wiki por IA (Gemini/Codex) com motor que liga páginas por tags compartilhadas, não por embeddings — `src-tauri/src/ai/wiki_engine.rs` · `link_pages_by_shared_tags`
✓ Gerenciamento do ciclo de vida da permissão de automação do macOS com sondagem via osascript e persistência do status — `src-tauri/src/automation/mod.rs` · `AutomationStatus`
✓ Verificador de atualização que faz polling do manifest do TauriUpdater com fallback para a API do GitHub — `src-tauri/src/update/mod.rs` · `spawn_background_check`
✓ Jogo de futebol em canvas usado como animação de 'salvar' captura — recurso de UI, não infraestrutura de agente — `src/features/football/engine.ts` · `FootballEngine`
✗ Busca local com FTS e segmentação CJK no SQLite (migração de índice FTS da wiki) — `src-tauri/src/storage/migrations/015_wiki_fts_cjk_segment.sql` · `015_wiki_fts_cjk_segment`
✗ Filtro de conteúdo sensível aplicado na captura — `src-tauri/src/capture/sensitive_filter.rs` · `sensitive_filter`

### knowledgexlab/memharness — descartar

- Código: 982 arquivos, 83 KB; linguagens: py 364 arq., c 11 arq., h 11 arq., sh 10 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (mas o submódulo ff_planner é GPL-2.0, contaminante))
- Serve ao zylos: nada
- Já no plano: não

✓ A 'memória' é um buffer em memória que guarda passos (observação, ação) por ambiente e formata as últimas N interações como texto de prompt, sem persistência nem busca semântica — `agent_system/memory/memory.py` · `SimpleMemory`
✓ Não há embeddings nem índice vetorial; a classe de busca é apenas uma variação do mesmo buffer de histórico com formato de linha diferente — `agent_system/memory/memory.py` · `SearchMemory`
✓ Inclui uma memória de replay priorizada para treino por reforço (transições com recompensas acumuladas por desconto), mecanismo de RL, não de memória de agente — `agent_system/environments/env_package/alfworld/alfworld/agents/modules/memory.py` · `PrioritizedReplayMemory`
✓ Contém um ambiente WebShop completo com app Flask de simulação de compras, fora do escopo do zylos — `agent_system/environments/env_package/webshop/webshop/web_agent_site/app.py` · `item_page`
✓ Contém treino de detector visual (Mask R-CNN) para ALFWorld, código de treino de modelo e não de agente — `agent_system/environments/env_package/alfworld/alfworld/agents/detector/engine.py` · `train_one_epoch`
✓ Inclui um planejador PDDL clássico em C (Metric-FF), sem relação com memória/RAG — `agent_system/environments/env_package/alfworld/alfworld/gen/ff_planner/main.c` · `gcmd_line`
✓ Implementação de agente RL webshop com BERT/RCDQN e otimizador PyTorch, código de baseline de pesquisa — `agent_system/environments/env_package/webshop/webshop/baseline_models/agent.py` · `Agent`
✗ A maior parte da árvore são dados estáticos de layout de ambiente (.npy/.json de FloorPlan), não código de memória — `agent_system/environments/env_package/alfworld/alfworld/gen/layouts/FloorPlan1-layout.npy` · `FloorPlan1-layout.npy`

### ledat98/nexusrag — descartar

- Código: 144 arquivos, 21 KB; linguagens: py 52 arq., tsx 39 arq., ts 11 arq., sh 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada de código: é Python/TypeScript e o plano já cobre busca híbrida, citações, fatiamento por estrutura (22.3/22.4/22.7), RAG multimodal (34.7) e servidor MCP (27A). Como referência apenas, os campos de citação com heading_path e a recuperação de documentos travados no startup são ideias já equivalentes ou menores
- Já no plano: F22 (22.1–22.8), 34.7, 34.20, 27A (27.1–27.5), 22.7 citações no chat

✓ API FastAPI que no startup recria o schema via schema.sql, carimba a versão do Alembic e recupera documentos presos em PROCESSING/PARSING/INDEXING marcando como FAILED após timeout — `backend/app/main.py` · `lifespan`
✓ Servidor MCP em TypeScript com transporte stdio e Streamable HTTP, expondo ferramentas get_workspace_list, query, get_document_by_id e get_chunks contra a API REST — `mcp-server/src/index.ts` · `registerTool`
✓ Busca RAG com modos declarados 'hybrid', 'vector_only', 'naive', 'local', 'global' e resposta com chunks, contexto, citações e resumo de grafo de conhecimento — `frontend/src/types/index.ts` · `RAGQueryMode`
✓ Estrutura de citação com source_file, page_no e heading_path (caminho de títulos) por chunk recuperado — `frontend/src/types/index.ts` · `Citation`
✓ Tipagem de entidades e relacionamentos de grafo de conhecimento com analytics (top entidades, grau médio) — `frontend/src/types/index.ts` · `KGGraphData`
✓ Streaming de chat por SSE com passos de agente (analyzing, retrieving, generating) e fontes por mensagem — `frontend/src/types/index.ts` · `AgentStep`
✓ Frontend React/Vite de duas páginas (bases de conhecimento e workspace), sem relação com Leptos — `frontend/src/App.tsx` · `AppRoutes`
✓ Roteador agregando workspaces, documents, rag e config sob /api/v1 — `backend/app/api/router.py` · `api_router`

### lyonzin/knowledge-rag — descartar

- Código: 313 arquivos, 353 KB; linguagens: py 49 arq., js 2 arq., ps1 2 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada direto: é Python, enquanto o zylos já planeja o mesmo motor em Rust nativo na F22 (embeddings ONNX via fastembed, índice vetorial sqlite-vec, busca híbrida BM25+RRF) e um servidor MCP completo na F27A. Ideias como as habilidades rag-cite-sources e os testes de segurança (injeção de prompt, path traversal) já têm equivalentes nos itens 22.x, 35.6 e 26.4.
- Já no plano: F22 (22.1-22.8), F27A (27.1, 27.5), F26.4, 35.6

✓ Servidor MCP (SDK 2.x) com busca híbrida semântica + BM25 com fusão RRF, reranking por cross-encoder e chunking consciente de Markdown — `mcp_server/server.py` · `QueryCache`
✓ Índice léxico FTS5 com migração, snapshots e fast path, com erros dedicados — `mcp_server/fts5_index.py` · `Fts5LexicalIndex`
✓ Camada de segurança com middleware de autenticação Bearer, sanitização de conteúdo externo e validação de caminho — `mcp_server/security.py` · `BearerAuthMiddleware`
✓ Roteador de consultas que decide método de busca — `mcp_server/query_router.py` · `QueryRouter`
✓ Rate limiting aplicado a ferramentas MCP — `mcp_server/ratelimit.py` · `rate_limited`
✓ Wrapper npm que descobre Python, cria venv e instala o pacote do PyPI antes de rodar o servidor — `npm/bin/cli.js` · `ensureInstalled`
✓ Instalador multiplataforma que registra o servidor MCP em Claude, Cursor, Windsurf, VS Code, Cline, Gemini CLI e Zed com merge JSON idempotente e backup — `install.py` · `register_client`
✓ Benchmarks de throughput concorrente do índice BM25 com thread pool simulando agentes — `bench/test_bench_concurrent.py` · `BM25Index`

### mem0ai/mem0 — descartar

- Código: 1843 arquivos, 349 KB; linguagens: py 262 arq., ts 236 arq., tsx 76 arq., js 11 arq., sh 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouca coisa direta: o código é Python/TS e o mecanismo central (extração de fatos por LLM, busca híbrida, escopo por entidade) já está coberto pela F22 (embeddings ONNX locais, sqlite-vec, busca híbrida BM25+RRF) e pelo item 34.20 (memória em três camadas). Talvez valha como referência de design para 16.x/35.6 (não permitir que metadata coloque memória em outro escopo) e para o filtro de dados sensíveis do 35.7, mas como ideia, não como código.
- Já no plano: F22 (22.1-22.8), 34.20, parcialmente 35.6/35.7 e 16.x

✓ Núcleo de memória com busca híbrida BM25 (com lematização) e ranking combinado, além de fábricas de embedder, LLM, reranker e vector store — `mem0/memory/main.py` · `score_and_rank`
✓ Camada de proteção de escopo por tenant: chaves de identidade (user_id, agent_id, run_id, actor_id) são removidas de metadata fornecida pelo chamador — `mem0/memory/main.py` · `_strip_identity_keys`
✓ Redação de campos sensíveis (api_key, token, credenciais) antes de clonar/dumpar a configuração, com lista exata e por sufixo — `mem0/memory/main.py` · `_is_sensitive_field`
✓ Servidor REST FastAPI com autenticação JWT/chave de API, rate limit, log de requisições e redação de configuração sensível — `server/main.py` · `_redact_config`
✓ Cliente da plataforma Mem0 que injeta cabeçalhos de identidade com pilha delimitada de camadas (set-once e append-only) — `mem0/client/main.py` · `_bounded_stack`
✓ Proxy estilo OpenAI via litellm que captura mensagens, adiciona memória em thread assíncrona e injeta memórias relevantes no prompt — `mem0/proxy/main.py` · `Completions`
✓ Plugin de integração (openclaw) com isolamento por agente via namespace de userId, auto-recall antes do turno e auto-capture depois — `integrations/openclaw/index.ts` · `definePluginEntry`
✓ CLI Node com modo agente (--json), resolução de IDs de entidade e validação de chave por ping com timeout — `cli/node/src/index.ts` · `getBackendAndConfig`

### mukul975/anthropic-cybersecurity-skills — descartar

- Código: 4532 arquivos, 59 KB; linguagens: py 1103 arq., ps1 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada como código. No máximo, o padrão de estrutura das skills (SKILL.md + scripts + referências) serve como referência de formato para o sistema de skills do zylos (37.12), mas o plano já cobre isso.
- Já no plano: não

✓ Cada skill é um script Python CLI que orquestra ferramentas externas de pentest/forense via subprocess, não uma biblioteca reaproveitável — `skills/abusing-dpapi-for-credential-access/scripts/agent.py` · `sharpdpapi_triage`
✓ Módulo de análise de AP Android com androguard que calcula risco e mapeia MITRE, independente de qualquer framework de agentes — `skills/analyzing-android-malware-with-apktool/scripts/agent.py` · `full_analysis`
✓ Parser binário de ACL do Active Directory em Python puro, escopo restrito a detecção de permissões perigosas em LDAP — `skills/analyzing-active-directory-acl-abuse/scripts/agent.py` · `parse_acl`
✓ Aquisição forense de imagem de disco com dd/dcfldd e verificação SHA-256, domínio forense sem ligação com memória/RAG do zylos — `skills/acquiring-disk-image-with-dd-and-dcfldd/scripts/agent.py` · `verify_image`
✓ Análise de logs de gateway de API com pandas para detectar BOLA/IDOR e injeção, ferramenta de investigação avulsa — `skills/analyzing-api-gateway-access-logs/scripts/agent.py` · `detect_bola_attacks`
✓ Consultas KQL ao Azure Monitor para detecção de ameaças, acoplado ao ecossistema Azure e sem motor de embeddings/índice vetorial — `skills/analyzing-azure-activity-logs-for-threats/scripts/agent.py` · `run_kql`
✓ Mapeamento de grupos APT para camadas do ATT&CK Navigator com análise de lacunas de detecção, não mecanismo de memória — `skills/analyzing-apt-group-with-mitre-navigator/scripts/agent.py` · `build_navigator_layer`
✗ Scripts empacotados como skills do Claude (plugin marketplace), com documentação e referências, não código de runtime de agente — `.claude-plugin/marketplace.json` · `marketplace.json`

### mulfok/periodic-note-templates — descartar

- Código: 4 arquivos, 4 KB; linguagens: js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Classe única de gráficos para Obsidian via DataviewJS e Obsidian Charts, com métodos de renderização, não é código de memória/RAG — `Scripts/CustomJS/DvCharts.js` · `DvCharts`
✓ renderSingleAttrChart consulta páginas de diário com dv.pages e plota valores de um atributo nas últimas N páginas — `Scripts/CustomJS/DvCharts.js` · `renderSingleAttrChart`
✓ renderWeeklyChart agrega dados por dia da semana a partir do início da semana via dv.date("sow") — `Scripts/CustomJS/DvCharts.js` · `renderWeeklyChart`
✓ Renderização depende de API externa do plugin: window.renderChart(chartData, context.container) — `Scripts/CustomJS/DvCharts.js` · `window.renderChart`
✓ Sem licença definida e com caminhos fixos de vault do Obsidian ('01-Notes/Journal'), inútil fora do ecossistema Dataview — `Scripts/CustomJS/DvCharts.js` · `daysPath`
✗ Os outros arquivos são apenas templates Markdown de notas periódicas, sem código executável — `Daily Note Template.md` · `moment`

### nashsu/llm_wiki — descartar

- Código: 475 arquivos, 304 KB; linguagens: ts 150 arq., tsx 60 arq., rs 41 arq., js 5 arq., ps1 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada de direto: é React/TS com Rust de colagem, sob GPL, e os mecanismos (RAG híbrido, MCP servidor, skills de projeto, runtime de agente com cancelamento) já estão em fases próprias do plano (F22, 27A, 37.12, F14). No máximo inspiração no router conservador por intenção, que não vale uma fase.
- Já no plano: F22 (RAG/memória), 27.1-27.5 (servidor MCP), 37.12/37.13 (skills e subagentes), F19 (desktop Tauri), F14 (permissões/cancelamento no laço do agente)

✓ Runtime de agente em Rust dentro do Tauri, com laço de ferramentas, cancelamento e limites de custo/custo de tokens no backend — `src-tauri/src/agent/runtime.rs` · `AgentRuntime`
✓ Router heurístico por palavra-chave que classifica intenção (busca externa, grafo, escrita) e deliberadamente não força busca a wiki — `src-tauri/src/agent/router.rs` · `route_query`
✓ Política de permissões/capacidades aplicada antes de executar ferramentas como web.search e anytxt.search — `src-tauri/src/agent/runtime.rs` · `PermissionPolicy`
✓ Servidor MCP em TypeScript que expõe ferramentas llm_wiki_* sobre a API local do app, com vínculo de projeto por sessão — `mcp-server/src/index.ts` · `McpProjectBinding`
✓ Comandos Tauri para stream de turnos do agente com sink de eventos e registry de cancelamento — `src-tauri/src/lib.rs` · `agent_start_turn_stream`
✓ Pipeline de ingestão de fontes com fila, sanitização, deduplicação e commit coordenado — `src/lib/ingest-queue.ts` · `ingest-queue`
✓ Skills de projeto carregadas de .llm-wiki/skills e injetadas no turno do agente — `src-tauri/src/agent/skills.rs` · `load_project_skills`
✓ App desktop Tauri com bandeja, servidor API local e extensão de clipper de navegador — `src-tauri/src/lib.rs` · `api_server_status`

### onebrain-ai/onebrain — descartar

- Código: 145 arquivos, 44 KB; linguagens: py 5 arq., sh 4 arq.; licença detectada: sem arquivo de licença (modelo: dupla LICENSE-APACHE / LICENSE-MIT (Apache-2.0 ou MIT) no repositório, mas sem LICENSE na raiz indicada no resumo)
- Serve ao zylos: nada — é um pacote de prompts/hooks para harnesses de terceiros sobre um vault Obsidian; nenhuma mecânica de memória, embeddings, índice vetorial ou RAG está implementada aqui (o motor mora num CLI binário externo que não está no repo).
- Já no plano: não (e não precisa: F22 já cobre memória semântica local com ONNX/sqlite-vec/BM25, e 37.12 cobre skills completas)

✓ Hook PreToolUse que bloqueia leituras repetidas de .md já enviadas ao contexto, delegando o veredito a um comando externo `onebrain token check` que não está neste repositório — `.claude/plugins/onebrain/hooks/read-hook.sh` · `check`
✓ Hook PreToolUse que impõe uma cascata de busca (MCP antes de Grep) via jq e allowlists heurísticas de padrões estruturais, também fail-open e dependente de CLI externa — `.claude/plugins/onebrain/hooks/grep-gate.sh` · `grep`
✓ Hook SessionStart que compara SemVer do CLI em bash puro e emite JSON `decision: block` quando o CLI está ausente ou abaixo de 3.4.25 — `.claude/plugins/onebrain/hooks/check-cli-version.sh` · `version_gte`
✓ Script de CI que valida JSON/TOML rastreados e exige chaves obrigatórias nos manifests plugin.json/marketplace.json — `scripts/check-config.py` · `main`
✓ Script de CI que valida que os ganchos de ciclo de vida registrados para Claude, Codex e Gemini correspondem byte a byte aos comandos esperados, com fallback fail-open via `\|\|` — `scripts/check-lifecycle-hooks.py` · `assert_fail_open_command`
✓ Script de CI que confere se a contagem de skills documentada nos docs bate com os diretórios com SKILL.md (excluindo _shared, help, startup) — `scripts/check-skill-count.py` · `count_skills`
✗ O núcleo do repositório é um plugin de agente cujo conteúdo são arquivos Markdown de skills (SKILL.md) e agentes (agent/*.md), sem código de aplicação além de hooks shell e scripts de CI em Python — `.claude/plugins/onebrain/skills/capture/SKILL.md` · `SKILL.md`

### perplexityai/modelcontextprotocol — descartar

- Código: 31 arquivos, 58 KB; linguagens: ts 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial: é um wrapper de ferramentas do provedor Perplexity, não memória/RAG. No máximo, como servidor MCP de terceiros, poderia ser apenas um alvo de cliente no item 37.16 — o que o plano já cobre.
- Já no plano: 27A/27.1-27.6 (servidor MCP), 37.16 (cliente MCP completo), F22 (RAG/memória local)

✓ Servidor MCP via stdio que exige PERPLEXITY_API_KEY do ambiente e conecta com StdioServerTransport — `src/index.ts` · `StdioServerTransport`
✓ Cria o McpServer com ferramentas de busca/ask e presets fast/medium/high da Agent API — `src/server.ts` · `createPerplexityServer`
✓ Consumo manual de stream SSE da Agent API com parser de eventos e cancelamento server-side para parar cobrança — `src/server.ts` · `consumeAgentStream`
✓ Monta texto de citações '[n] url' mapeando ids de resultados de busca, sem reescrever o corpo da resposta — `src/server.ts` · `formatAgentResponseText`
✓ App Express com transporte MCP HTTP stateless, allowlist de Host e CORS com rejeição de origem — `src/http.ts` · `createHttpApp`
✓ Provedor de chave por chamada para multi-tenant que substitui a variável de ambiente sem fallback silencioso — `src/types.ts` · `ApiKeyProvider`
✓ Esquemas zod deliberadamente lenientes (passthrough) para respostas da Agent API e da Context API — `src/validation.ts` · `AgentResponseSchema`
✓ Fetch ciente de proxy via undici ProxyAgent lendo PERPLEXITY_PROXY/HTTPS_PROXY — `src/server.ts` · `proxyAwareFetch`

### qhuang20/obsidian-skills — descartar

- Código: 11 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Quase nada: a única mecânica aproveitável seria a detecção de diretório de projeto para injetar contexto na abertura de sessão (conceito análogo aos ganchos do laço do agente, item 37.3), mas o zylos já cobre isso em Rust. O conteúdo é skill/documentação de Obsidian, não memória/RAG.
- Já no plano: 37.3 (ganchos do laço do agente), 37.2 (instruções de projeto em arquivo); nada do lado memória/RAG além de F22 e 34.20, que já definem motor próprio

✓ Hook de SessionStart que percorre diretórios ascendentes procurando uma pasta .obsidian para detectar um vault do Obsidian — `hooks/inject-llm-wiki.sh` · `CLAUDE_PROJECT_DIR`
✓ Se não encontrar vault, o script sai silenciosamente com exit 0 sem emitir nada — `hooks/inject-llm-wiki.sh` · `vault_root`
✓ Ao detectar o vault, emite um payload JSON de additionalContext instruíando o Claude a carregar a skill llm-wiki como modo de colaboração da sessão — `hooks/inject-llm-wiki.sh` · `hookSpecificOutput`
✓ O JSON emitido declara hookEventName igual a SessionStart, formato de hook do Claude Code — `hooks/inject-llm-wiki.sh` · `hookEventName`
✓ Escapa o caminho do vault para embutir em JSON (barras invertidas e aspas) usando sed antes de emitir o payload — `hooks/inject-llm-wiki.sh` · `escaped_vault`

### rphobbyist/neuron-mapping — descartar

- Código: 368 arquivos, 22 KB; linguagens: ts 144 arq., tsx 69 arq., js 4 arq.; licença detectada: AGPL (modelo: AGPL-3.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicação React SPA com rotas de landing, templates e workspace de mapas mentais — `src/App.tsx` · `App`
✓ Prerenderização no servidor das páginas de templates via renderToString — `src/entry-server.tsx` · `render`
✓ Gerenciamento de sessões de mapas com autosave, retomada e descarte de alterações não salvas — `src/pages/Index.tsx` · `Workspace`
✓ Catálogo estático de templates de diagramas agrupados por categoria — `src/data/templates/index.ts` · `templates`
✓ Exportação de mapas para Markdown, OPML, texto e CSV via Blob — `src/utils/exporters/index.ts` · `exportOutline`
✓ Importação de arquivos txt, md, json, csv, xml, opml, nmm, FreeMind e XMind para nós de mapa — `src/utils/parsers/index.ts` · `parseFile`
✓ Camada de desenho/mapa com canvas, viewport e minimapa (componentes de UI, não backend) — `src/components/mindmap/MindMapCanvas.tsx` · `MindMapCanvas`
✓ Hooks de histórico, viewport e salvamento automático do editor — `src/hooks/useAutoSave.ts` · `useAutoSave`

### run-llama/llama_index — descartar

- Código: 9753 arquivos, 86 KB; linguagens: py 2126 arq., sh 3 arq., mjs 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de inspiração de design: o modelo de memória em blocos com prioridade e ejeção por pressão de tokens (F22/F35.8) e o padrão de eventos tipados para rastro (F14.6) são conceitos já previstos no plano. O código é Python e não é portável diretamente para os crates Rust do zylos.
- Já no plano: F22 (memória semântica), 35.8 (contexto em 3 camadas), 14.6 (rastro), 27.19 (ponte AG-UI)

✓ Módulo de memória com fila FIFO por limite de tokens que ejeta mensagens antigas para blocos de memória com prioridade e truncamento — `llama-index-core/llama_index/core/memory/memory.py` · `BaseMemoryBlock`
✓ Memória persistida em banco via store SQL assíncrono com chave de sessão — `llama-index-core/llama_index/core/memory/memory.py` · `AsyncDBChatStore`
✓ Instrumentação de eventos de agente (início/fim de passo, chamada de ferramenta) tipados com validação — `llama-index-core/llama_index/core/instrumentation/events/agent.py` · `AgentToolCallEvent`
✓ Implementação de grafo de conhecimento em SQL com busca recursiva por profundidade e exclusão em cascata de tripletos — `llama-index-integrations/graph_stores/llama-index-graph-stores-tidb/llama_index/graph_stores/tidb/graph.py` · `TiDBGraphStore`
✓ Protocolo AG-UI como workflow com streaming SSE de eventos (chunk de texto, snapshot e delta de estado, chamadas de ferramenta) — `llama-index-integrations/protocols/llama-index-protocols-ag-ui/llama_index/protocols/ag_ui/router.py` · `AGUIWorkflowRouter`
✓ Ferramentas de frontend do AG-UI convertidas em ferramentas pass-through não executadas no servidor, com injeção de estado no prompt — `llama-index-integrations/protocols/llama-index-protocols-ag-ui/llama_index/protocols/ag_ui/agent.py` · `AGUIChatWorkflow`
✓ Utilitários experimentais para criar/atualizar índices de busca vetorial e full-text com espera por prontidão — `llama-index-integrations/vector_stores/llama-index-vector-stores-mongodb/llama_index/vector_stores/mongodb/index.py` · `create_vector_search_index`

### sillytavern/sillytavern — descartar

- Código: 1012 arquivos, 73 KB; linguagens: js 101 arq., sh 3 arq., cjs 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express em Node com Electron embrulhando o servidor num BrowserWindow — `src/electron/index.js` · `createSillyTavernWindow`
✓ Parser de argumentos de linha de comando com configuração YAML, whitelist, CSRF e SSL — `src/command-line.js` · `CommandLineParser`
✓ Migração automática de chaves de configuração antigas para novas no config.yaml — `src/config-init.js` · `addMissingConfigValues`
✓ Funções que montam cabeçalhos de autenticação para dezenas de backends de inferência locais (vLLM, llama.cpp, KoboldCpp etc.) — `src/additional-headers.js` · `setAdditionalHeadersByType`
✓ Leitura e escrita de metadados de personagem em chunks tEXt de PNG (formato chara_card_v2/v3) — `src/character-card-parser.js` · `read`
✓ Parser de arquivos charx (ZIP) extraindo card.json e assets de sprites/fundos — `src/charx.js` · `CharXParser`
✓ Parser de formato BYAF convertendo lore em character_book do spec de carta — `src/byaf.js` · `ByafParser`

### superhq-ai/supercontext — descartar

- Código: 162 arquivos, 14 KB; linguagens: ts 55 arq., tsx 52 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F22 (22.1-22.8) cobre memória semântica local com embeddings ONNX e sqlite-vec; 27A cobre servidor MCP; 35.6 cobre isolamento de memória

✓ Servidor MCP que expõe ferramentas de memória fazendo chamadas HTTP para a API central com chave Bearer — `apps/mcp/src/index.ts` · `add_memories`
✓ Busca semântica de memórias delegada ao endpoint REST /memories/search do servidor — `apps/mcp/src/index.ts` · `search_memory`
✓ Ingestão automática de conteúdo de sites via llms.txt transformada em memórias — `apps/mcp/src/index.ts` · `fetch_and_store_llms_txt`
✓ API REST organizada em rotas de memórias, espaços, chaves de API e usuários sobre Hono — `apps/api/src/app.ts` · `app`
✓ Camada de dados é Postgres via drizzle-orm, exigindo servidor externo, não embutido — `apps/api/src/db/index.ts` · `db`
✓ Autenticação por sessão via biblioteca auth e middleware global que injeta usuário/sessão — `apps/api/src/app.ts` · `getSession`
✓ Fila de processamento de logs de acesso com worker Redis (BullMQ) inicializada no boot — `apps/api/src/server.ts` · `initAccessLogWorker`
✓ Painel web em React com páginas de memórias, espaços e gestão de usuários — `apps/web/src/router.tsx` · `createBrowserRouter`

### teng-lin/notebooklm-py — descartar

- Código: 2234 arquivos, 99 KB; linguagens: py 608 arq., sh 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: o zylos não embute Python e não precisa de cliente do NotebookLM; se quiser o serviço, basta apontar o cliente MCP do item 37.16 para o notebooklm-mcp como processo externo. As ideias de guarda de bind loopback e filtro read-only já têm equivalentes próprios no plano.
- Já no plano: 37.16 (cliente MCP completo), 27.2/27.1 (MCP servidor com stdio/HTTP e ferramentas), 28.7/28.9 (ferramenta HTTP e integrações)

✓ Cliente NotebookLMClient com fábrica from_storage ligada a perfil de autenticação local (cookies) e keepalive de 600 s — `src/notebooklm/mcp/server.py` · `NotebookLMClient`
✓ Servidor MCP em FastMCP que registra domínios de ferramentas (notebooks, sources, chat, studio, research, sharing) via register_all — `src/notebooklm/mcp/server.py` · `register_all`
✓ Filtro de registro read-only que só admite ferramentas com readOnlyHint=True no registro MCP — `src/notebooklm/mcp/server.py` · `ReadOnlyTools`
✓ Servidor MCP com transportes stdio e HTTP, guardas fail-closed de bind não-loopback e exigência de bearer/OAuth — `src/notebooklm/mcp/__main__.py` · `_check_http_auth_required`
✓ Servidor REST FastAPI single-tenant com limite de corpo JSON por rota e /v1 autenticado por bearer token — `src/notebooklm/server/app.py` · `create_app`
✓ CLI async com resolução de event loop no Windows (Proactor/Selector) e recusa de loop aninhado — `src/notebooklm/cli/runtime.py` · `run_async`
✓ Transporte POST autenticado como folha de cadeia de middleware (retry, refresh de auth, journal de idempotência) — `src/notebooklm/_web/transport/runtime.py` · `RuntimeTransport`
✓ Backend Android com bundle de colaboradores próprios (sessão, upload, bearer, phenotype) — `src/notebooklm/_android/runtime.py` · `AndroidRuntime`

### topoteretes/cognee — descartar

- Código: 5602 arquivos, 83 KB; linguagens: py 2061 arq., ts 310 arq., tsx 273 arq., sh 14 arq., js 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco como código (é Python); como ideia, o framework de avaliação de memória com custo de tokens (contraponto ao 22.6) e o modo de anúncio seletivo de ferramentas MCP com busca BM25 (relacionado ao 34.21 e 27A) valem uma olhada, mas não justificam assimilação.
- Já no plano: F22 (22.1-22.8, 22.6 avaliação), 34.20 (memória em três camadas), 34.21 (índice de ferramentas sob demanda), 27A (servidor MCP)

✓ Servidor MCP em Python com registro de ferramentas por tag e modo de anúncio (default/minimal/all) que limita tools/list via transformação BM25 de busca de ferramentas — `cognee-mcp/src/server.py` · `apply_tool_mode`
✓ Servidor MCP com proteção contra DNS rebinding via guarda de Host/Origin configurável por variáveis de ambiente — `cognee-mcp/src/server.py` · `_transport_security_kwargs`
✓ Middleware ASGI que trata todo chamador HTTP do MCP como remoto, reutilizando o escopo de chamador remoto do núcleo — `cognee-mcp/src/server.py` · `RemoteCallerMiddleware`
✓ Framework de avaliação de qualidade de memória executável end to end via `python -m cognee.eval_framework`, compartilhando argumentos com o comando CLI `cognee eval` — `cognee/eval_framework/__main__.py` · `run_eval`
✓ Análise de custo de tokens comparando memória do cognee contra prompt de contexto completo, com fatores de redução configuráveis — `cognee/eval_framework/token_usage_analysis/cli.py` · `parse_args`
✓ Decorador de memória de agente que valida configuração, resolve escopo de dataset por permissões de usuário (leitura e escrita) e guarda contexto por contextvar — `cognee/modules/agent_memory/runtime.py` · `AgentMemoryContext`
✓ Persistência de rastros de sessão na memória de agente, com resumo, conteúdo bruto opcional e nome do conjunto de nós — `cognee/modules/agent_memory/runtime.py` · `persist_session_trace_after`
✓ Ferramentas MCP buscam dica de correção para erros conhecidos via tabela de remediação com marcador no texto do erro — `cognee-mcp/src/server.py` · `find_remediation`

### vectifyai/openkb — descartar

- Código: 293 arquivos, 153 KB; linguagens: tsx 76 arq., py 56 arq., ts 14 arq., js 3 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco diretamente: o padrão de journal de mutação com rollback e recuperação em add_coordinator.py é uma referência de design para escrita transacional, mas zylos é Rust e o F22 já cobre memória/RAG local e o 37.12 já cobre skills. Nada reaproveitável como código.
- Já no plano: F22 (memória/RAG), 37.12 (skills), 34.20 (memória em três camadas)

✓ CLI construída sobre LiteLLM que resolve provedor a partir do modelo e propaga chaves de API para variáveis de ambiente específicas do provedor — `openkb/cli.py` · `_setup_llm_key`
✓ Validação de slug de skill (kebab-case, 1-64 caracteres, sem travessões consecutivos) usada como portão antes de criar skill — `openkb/cli.py` · `_validate_skill_name`
✓ Mutação de ingestão com snapshot de caminhos tocados, rollback best-effort e journal retido em disco para recuperação na próxima execução (padrão transacional de escrita) — `openkb/add_coordinator.py` · `run_add_mutation`
✓ Tratamento explícito de rollback sujo que impede o lote de continuar commitando sobre estado parcialmente aplicado — `openkb/add_coordinator.py` · `DirtyRollbackError`
✓ Pipeline de compilação de documento longo em árvore de páginas importado do módulo de compiler do agente — `openkb/cli.py` · `compile_long_doc`
✓ Locks de ingestão/leitura por KB com escrita atômica de JSON e texto como primitiva de concorrência — `openkb/cli.py` · `atomic_write_json`
✓ Interface web React/TypeScript (não Leptos) com autenticação por bearer token reativa a 401 e shell desktop detectável — `frontend/src/App.tsx` · `ConnectionDialog`

### walm00/business-context-os — descartar

- Código: 276 arquivos, 143 KB; linguagens: py 86 arq., sh 6 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de código reaproveitável: é Python/shell acoplado ao Claude Code, não Rust. No máximo a ideia de 'capturar sessão antes da compactação' já existe no plano (37.6, 34.20, 32.6).
- Já no plano: F22 (memória semântica), 34.20 (memória em três camadas), 32.6 (curador de memória), 37.3 (ganchos do laço do agente), 37.6 (/compactar)

✓ Dashboard local zero-dependência que serve painéis com cache TTL por painel e coletores isolados por _safe(), todo em Python stdlib — `.claude/scripts/bcos-dashboard/server.py` · `_Cache`
✓ Hook Stop do Claude Code que bloqueia a resposta a cada 15 mensagens humanas para forçar gravação de captura de sessão em docs/_inbox/sessions/ — `.claude/hooks/auto_save_session.sh` · `SAVE_INTERVAL`
✓ Hook PreCompact que sempre bloqueia a compactação para forçar salvamento de contexto antes da perda de detalhe — `.claude/hooks/precompact_save.sh` · `SESSIONS_DIR`
✓ Hook PostToolUse que valida frontmatter YAML de arquivos .md em docs/ com parser mínimo por regex, incluindo esquema de wiki por tipo de página — `.claude/hooks/post_edit_frontmatter_check.py` · `parse_wiki_schema`
✓ Hook PostToolUse de git commit que sugere (sem bloquear) captura de lições conforme padrões de arquivos alterados — `.claude/hooks/post_commit_context_check.py` · `analyze`
✓ Instalador bash que copia o framework para um repositório existente e cria shims de python3 para contornar o stub da Microsoft Store no Windows — `install.sh` · `copy_if_missing`
✓ Launcher do dashboard com ações POST (marcar resolvido, presets de agendamento, mover arquivos entre buckets de ciclo de vida em docs/) — `.claude/scripts/bcos-dashboard/run.py` · `_post_atlas_move`

### wenshansilvia/attention_compressor — descartar

- Código: 29 arquivos, 25 KB; linguagens: py 16 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada diretamente: é Python com PyTorch dependente de modelo local, enquanto o plano do zylos usa embeddings ONNX locais (22.1) e busca híbrida (22.3). A ideia de podar contexto por relevância já aparece em 35.8 (contexto em 3 camadas com poda).
- Já no plano: 22.1, 22.3, 22.4, 35.8 (poda/compactação de contexto)

✓ Calcula os pesos de atenção por forward pass e recorta a janela do documento removendo o prefixo do chat template (prefix=14) — `quito/utils.py` · `attention_score`
✓ Filtra frases por orçamento de tokens, escolhendo as de maior atenção até atingir ratio do comprimento — `quito/utils.py` · `sentence_filter`
✓ Pipeline de experimentos que monta prompts comprimidos dos datasets NQ/ASQA — `experiments/load_data.py` · `get_prompts`
✗ Comprime documentos selecionando palavras por pesos de atenção da última camada do modelo, com suavização gaussiana e filtros por razão — `quito/compressor.py` · `Compressor.compress`
✗ Variante com cross-attention do T5 usando a atenção do primeiro token do decoder — `quito/compressor.py` · `T5Compressor.t5_attn`
✗ Scripts de avaliação em NQ e ASQA com métricas ROUGE-L, EM e disambig-F1 — `eval/eval_on_asqa.py` · `asqa_bench.evaluate`
✗ Vendido um fork/vendoring do LLMLingua dentro do próprio repo — `experiments/llmlingua/prompt_compressor.py` · `prompt_compressor`

### org/pixelrag — indisponível

repositório inexistente ou privado

### quantellence/scientific-recall-bench — indisponível

repositório inexistente ou privado
