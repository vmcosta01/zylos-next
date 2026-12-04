# Catálogo — lote 045

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 5 · descartar 43 · indisponível 2 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [adrianv101/obsidian-pkm-plugin](https://github.com/adrianv101/obsidian-pkm-plugin) | garimpar | Código JS real e bem testado de servidor MCP sobre um vault Obsidian (grafo de wikilinks, busca semântica com sqlite-vec, log de atividade em SQLite), mas em JavaScript e com embeddings na nuvem OpenAI — nada essencial que o plano já não cubra em Rust. |
| 2 | [aliksir/mcp-yoshi](https://github.com/aliksir/mcp-yoshi) | garimpar | Filtro de segurança para ferramentas MCP real e pequeno (JS via hooks do Claude Code), com mecanismos pontuais reaproveitáveis, mas não é memória/RAG e grande parte já é coberta pelo plano do zylos. |
| 3 | [asphodelrem/ragu](https://github.com/asphodelrem/ragu) | garimpar | Biblioteca Python madura de GraphRAG com código real e testado; não é Rust, mas contém algoritmos concretos (chunking semântico, busca híbrida, query plan, comunidades) úteis como referência para a F22 do zylos. |
| 4 | [ast-grep/ast-grep](https://github.com/ast-grep/ast-grep) | garimpar | Não é memória/RAG (categoria antiga errada), mas é uma ferramenta real e madura de busca/reescrita por AST em Rust que pode servir como motor de análise de código, skills e revisão do zylos. |
| 5 | [bledden/claude-recall-plugin](https://github.com/bledden/claude-recall-plugin) | garimpar | Código Python real e testado de captura/memória/recall para o Claude Code, com metodologia de avaliação de recuperação com fixtures congeladas e portões de orçamento que o plano só cobre parcialmente. |
| 6 | [adelaidasofia/slack-mcp](https://github.com/adelaidasofia/slack-mcp) | descartar | Servidor MCP em Python específico de Slack com mecanismos (draft+confirm, scrubber, auditoria) que o zylos já cobre de forma mais profunda nas fases F14/F15/F27; código real, mas sem mecanismo novo e reaproveitável. |
| 7 | [adobe-fonts/source-han-serif](https://github.com/adobe-fonts/source-han-serif) | descartar | Repositório de fontes (Source Han Serif): só arquivos de dados/PostScript de fontes e scripts de build, zero código Rust ou de agentes; categoria MEMORIA_E_RAG é classificação errada. |
| 8 | [aflplusplus/aflplusplus](https://github.com/aflplusplus/aflplusplus) | descartar | É um fuzzer (AFL++) em C/Rust, sem qualquer relação com memória, RAG ou agentes de IA; a categoria antiga era um erro de triagem. |
| 9 | [aflplusplus/libafl](https://github.com/aflplusplus/libafl) | descartar | LibAFL é um framework de fuzzing (corpus, mutators, executors, observers), sem qualquer mecanismo de memória/RAG ou agente de IA aplicável ao zylos. |
| 10 | [agno-agi/agno](https://github.com/agno-agi/agno) | descartar | Repositório Python com biblioteca ausente dos trechos (só cookbook de demonstração); os mecanismos visíveis (memória, RAG, aprovação, compactação, evals) já estão cobertos pelo plano do zylos e em outra linguagem. |
| 11 | [aidurber/obsidian-plugin-dynamic-toc](https://github.com/aidurber/obsidian-plugin-dynamic-toc) | descartar | Plugin do Obsidian que renderiza sumário de cabeçalhos de Markdown; nada de agentes, memória vetorial ou RAG, sem sobreposição aproveitável com o plano do zylos. |
| 12 | [airweave-ai/airweave](https://github.com/airweave-ai/airweave) | descartar | Plataforma SaaS de sincronização/RAG em Python+TS com infra pesada (Temporal, Redis, Stripe, Auth0, S3) que não serve de código a um projeto Rust local; o que vale (busca híbrida, reranking, MCP de busca) já está coberto pelo plano. |
| 13 | [ajv-validator/ajv](https://github.com/ajv-validator/ajv) | descartar | Ajv é um validador JSON Schema em TypeScript que compila esquemas em funções JavaScript; não tem relação com memória/RAG nem com o restante do plano do zylos. |
| 14 | [akabe1/akabe1-semgrep-rules](https://github.com/akabe1/akabe1-semgrep-rules) | descartar | Coleção de regras YAML do Semgrep para COBOL, iOS/Swift e Java, sem nenhum código Rust e sem licença; categoria antiga MEMORIA_E_RAG não corresponde ao conteúdo. |
| 15 | [akzarma/claude-find-conversation](https://github.com/akzarma/claude-find-conversation) | descartar | Script Python único (~10 KB) que só faz grep keyword em arquivos JSONL do Claude Code; mecanismo trivial e já coberto pelo RAG/memória do plano. |
| 16 | [alescdb/launchertv](https://github.com/alescdb/launchertv) | descartar | Launcher Android em Java para TV: sem qualquer relação com memória/RAG ou com agentes de IA do zylos. |
| 17 | [alexandercanon/spring-standards](https://github.com/alexandercanon/spring-standards) | descartar | Não há código real: 7 arquivos, todos Markdown/JSON de skill do Claude Code, zero bytes de código em qualquer linguagem. |
| 18 | [aliksir/neko-harness-doctor](https://github.com/aliksir/neko-harness-doctor) | descartar | Auditor estático em JavaScript (não Rust) da configuração do Claude Code (.claude/, CLAUDE.md, hooks, skills, MCP) com indicadores heurísticos — mecanismo útil só como referência, não como código reaproveitável. |
| 19 | [aliksir/skill-memo](https://github.com/aliksir/skill-memo) | descartar | CLI JavaScript pequena que só cataloga nomes de MCP servers e skills do Claude Code em um JSON local; nada de memória/RAG real e tudo coberto pelo plano. |
| 20 | [amanieu/thread_local-rs](https://github.com/amanieu/thread_local-rs) | descartar | É o crate maduro thread-local (ThreadLocal por objeto com IDs de thread reciclados), uma primitiva de concorrência genérica e já publicada no crates.io — não é memória/RAG e não há mecanismo novo a garimpar; se precisar, basta depender do crate. |
| 21 | [amarodeabreu/claude-graph-memory](https://github.com/amarodeabreu/claude-graph-memory) | descartar | É um instalador shell que sobe NornicDB em Docker e registra MCPs/hooks do Claude Code; sem biblioteca ou mecanismo Rust reaproveitável, e a memória/RAG do zylos (F22: SQLite+FTS5+sqlite-vec local, sem Docker) já cobre o papel com outra arquitetura. |
| 22 | [angirashukla/life-os-template](https://github.com/angirashukla/life-os-template) | descartar | Template de Markdown para vida pessoal com um shell script que chama `claude -p`; sem biblioteca, sem mecanismo de memória/RAG real e sem licença. |
| 23 | [anitasrinivasan/ada-pdf-compliance](https://github.com/anitasrinivasan/ada-pdf-compliance) | descartar | Scripts Python de auditoria/correção de acessibilidade em PDFs, sem relação com agentes de IA, memória/RAG ou qualquer componente do zylos |
| 24 | [anthropics/claude-code-security-review](https://github.com/anthropics/claude-code-security-review) | descartar | Ferramenta Python de SAST de PRs para GitHub Actions; não é memória/RAG e o plano já cobre revisão de código e segurança (37.1, 37.17, 26.x), sem mecanismo Rust reaproveitável. |
| 25 | [apardawala/ai-navigator](https://github.com/apardawala/ai-navigator) | descartar | Não é um motor de memória/RAG em Rust: é um conjunto de plugins de prompts (skills/comandos em Markdown) para Claude Code/Gemini/Kiro com pequenas ferramentas JS/Python de grafo de conhecimento em arquivos JSON — nada reaproveitável como código no zylos. |
| 26 | [appwrite/claude-plugin](https://github.com/appwrite/claude-plugin) | descartar | Repositório sem nenhum código real: só arquivos .md (skills/commands em Markdown), JSON de manifesto do marketplace do Claude e docs; nada executável ou reaproveitável. |
| 27 | [asim266/supabase-expert](https://github.com/asim266/supabase-expert) | descartar | É só um plugin de skills para Claude sobre Supabase (guia em Markdown mais um script bash de varredura); não há código Rust nem mecanismo aproveitável pelo zylos. |
| 28 | [atlassian-labs/atlassian-sast-ruleset](https://github.com/atlassian-labs/atlassian-sast-ruleset) | descartar | Não há código real: 12 arquivos YAML de regras SAST para Java/Spring (Freemarker, JNDI, XStream), sem nenhum código fonte executável; nada aplicável ao zylos. |
| 29 | [atomgameraga/paper-claudeplugin](https://github.com/atomgameraga/paper-claudeplugin) | descartar | Não há nenhum código real no repositório: 0 bytes em qualquer linguagem, apenas README, LICENSE, plugin.json, um SKILL.md e arquivos de documentação estática. |
| 30 | [automatic1111/stable-diffusion-webui](https://github.com/automatic1111/stable-diffusion-webui) | descartar | É uma interface web de geração de imagem (Stable Diffusion) em Python/Gradio; nada de memória/RAG nem mecanismo aproveitável para os agentes do zylos. |
| 31 | [avectats7/anti-ai-writing](https://github.com/avectats7/anti-ai-writing) | descartar | Não há código real: 0 bytes de código em nenhuma linguagem, apenas Markdown, JSON de metadados e um skill empacotado para Claude. |
| 32 | [baruchvlz/resq](https://github.com/baruchvlz/resq) | descartar | Biblioteca JS pequena para selecionar componentes React via internals do Fiber (WebdriverIO), sem relação com memória/RAG nem com o stack Rust do zylos. |
| 33 | [basegraphhq/relay-plugin](https://github.com/basegraphhq/relay-plugin) | descartar | Não há código nenhum: 7 arquivos sem bytes de código, apenas JSON de plugin Claude, README e um prompt em Markdown |
| 34 | [beaugunderson/ip-address](https://github.com/beaugunderson/ip-address) | descartar | Biblioteca TypeScript de parsing de endereços IPv4/IPv6, sem qualquer relação com memória/RAG ou agentes de IA |
| 35 | [benchling-open-source/allotropy](https://github.com/benchling-open-source/allotropy) | descartar | Parser Python de formatos de instrumentos científicos para o padrão Allotrope (domínio laboratório), sem qualquer relação com memória/RAG ou com agentes de IA do zylos. |
| 36 | [berkkorkmaz/signal-hunter](https://github.com/berkkorkmaz/signal-hunter) | descartar | Rastreador de tendências em Python (scrapers de Reddit/Twitter/YouTube + digest por e-mail), sem relação com memória/RAG nem mecanismo reaproveitável para o zylos. |
| 37 | [bespokelabsai/nimble](https://github.com/bespokelabsai/nimble) | descartar | É um pipeline Python de treino/avaliação/serving de um modelo 9B de scoring em GPU (SGLang/Modal), sem qualquer relação com memória/RAG ou com os mecanismos Rust do zylos. |
| 38 | [bighaeil/claude-todo-mirror](https://github.com/bighaeil/claude-todo-mirror) | descartar | É um plugin/hooks do Claude Code em shell/Python que espalha o TodoWrite em markdown; nada de memória/RAG reutilizável em Rust para o zylos. |
| 39 | [bitvecto-rs/bitvec](https://github.com/bitvecto-rs/bitvec) | descartar | Biblioteca de estruturas de dados de bits (BitSlice/BitVec/BitArray) madura e sem qualquer relação com agentes de IA, memória semântica, RAG ou qualquer mecanismo do zylos. |
| 40 | [blacksmithgu/datacore](https://github.com/blacksmithgu/datacore) | descartar | É um plugin de Obsidian em TypeScript (motor de dados reativo para vault pessoal), sem qualquer mecanismo de memória/RAG para agentes; nada reaproveitável para um projeto Rust. |
| 41 | [blacksmithgu/obsidian-dataview](https://github.com/blacksmithgu/obsidian-dataview) | descartar | Plugin TypeScript do Obsidian para indexar e consultar metadados de notas; sem relação com agentes de IA em Rust nem mecanismo reaproveitável fora do ecossistema Obsidian. |
| 42 | [blink-new/blink-plugin](https://github.com/blink-new/blink-plugin) | descartar | Cliente MCP thin em TypeScript para a API SaaS do blink.new: só repassa requisições HTTP (proxy de ferramentas remotas), sem memória/RAG próprio nem mecanismo reaproveitável em Rust |
| 43 | [bloopai/bloop](https://github.com/bloopai/bloop) | descartar | Os trechos de código mostrados são só casca de UI React/Tauri (command bar, abas, settings); nada do mecanismo de RAG aparece e o plano já cobre desktop e RAG local. |
| 44 | [bluss/matrixmultiply](https://github.com/bluss/matrixmultiply) | descartar | É uma biblioteca de multiplicação de matrizes (BLAS gemm) com microkernels SIMD; não tem nenhuma relação com memória, RAG ou agentes do zylos. |
| 45 | [boostorg/boost](https://github.com/boostorg/boost) | descartar | Super-repositório do Boost composto só de scripts de build/CI e documentação HTML; nenhuma biblioteca C++ (são submódulos), nada de memória/RAG nem código Rust reaproveitável. |
| 46 | [boudidahilyes/carcostpro](https://github.com/boudidahilyes/carcostpro) | descartar | App Flutter de avaliação de custo de carros, sem qualquer relação com agentes de IA, memória/RAG ou Rust; nada reaproveitável para o zylos. |
| 47 | [bradduy/wiki-knowledge-compiler](https://github.com/bradduy/wiki-knowledge-compiler) | descartar | Não há código real além de um script shell de criação de diretórios; todo o resto é Markdown de prompts/agents para Claude Code, sem motor de RAG, embeddings ou busca reaproveitável. |
| 48 | [bramses/chatgpt-md](https://github.com/bramses/chatgpt-md) | descartar | Plugin Obsidian em TypeScript para chat em Markdown; não é memória/RAG e nada é reaproveitável ao núcleo Rust do zylos. |
| 49 | [agi/semantica](https://github.com/agi/semantica) | indisponível | repositório inexistente ou privado |
| 50 | [ai/supercontext](https://github.com/ai/supercontext) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### adrianv101/obsidian-pkm-plugin — garimpar

- Código: 130 arquivos, 104 KB; linguagens: js 34 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os módulos de grafo de wikilinks (resolução ambígua, índice de links de entrada, reescrita ao mover) e o log de atividade com retenção aprovada pelo usuário são padrões reaproveitáveis de design para o F22 (fatiamento por estrutura, busca) e o livro de evidências do F14 — como referência, não como código, já que é JS. O KNN via sqlite-vec confirma a escolha do item 22.2.
- Já no plano: F22 (22.1–22.4, 22.8) cobre embeddings e índice vetorial (com embeddings locais ONNX, diferente daqui); F14.4–14.5 cobre log de chamadas; 27A cobre servidor MCP; 22.4 cobre fatiamento de Markdown

✓ Servidor MCP em stdio com registro de ferramentas via SDK oficial e roteamento de chamadas por mapa de handlers — `index.js` · `startServer`
✓ Índice vetorial KNN em SQLite com sqlite-vec, embeddings da OpenAI (text-embedding-3-large, 3072 dims), com classificação de erros (auth/quota/rate_limit/too_large) e reindexação por watcher de arquivos — `embeddings.js` · `SemanticIndex`
✓ Resolução de wikilinks com status resolved/ambiguous/broken, índice de links de entrada e reescrita de links ao mover notas, ignorando links dentro de código — `graph.js` · `createLinkResolver`
✓ Exploração de vizinhança do grafo de notas por BFS com limite de profundidade, direção e teto de nós — `graph.js` · `exploreNeighborhood`
✓ Log de atividade persistente em SQLite (WAL, secure_delete, user_version para migração) que registra cada chamada de ferramenta com argumentos resumidos e retenção por dias com aprovação do usuário — `activity.js` · `ActivityLog`
✓ Fatiamento determinístico de notas Markdown em entradas/frontmatter/scaffolding por ranges de bytes, para mover texto byte a byte — `devlog.js` · `parseDevlog`
✓ Diagnóstico de ambiente (versão de Node, VAULT_PATH, chave de API, saúde do índice semântico) com contagem de passed/warnings/failed — `doctor.js` · `runDoctor`
✓ Desligamento limpo com SIGINT/SIGTERM e timer forçado de 5 s — `index.js` · `shutdown`

### aliksir/mcp-yoshi — garimpar

- Código: 35 arquivos, 42 KB; linguagens: js 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria como referência para o zylos-agent-shield e o egress: detecção de 'rug pull' por hash persistido da definição de ferramenta (refina o item 32.9), detecção de shadowing de servidores MCP e rate limiting por ferramenta no cliente MCP. O stash de respostas grandes com mascaramento toca os itens 35.7 e 34.20, mas de forma simples.
- Já no plano: Parcialmente: 32.9 (integridade de plugins/skills/MCP), 14.3/35.7 (egress e filtro de dados sensíveis), 27.16/37.16 (cliente MCP). Rug pull por hash de definição e shadowing entre servidores não aparecem textualmente nos itens do índice.

✓ Detecta 'rug pull' comparando hash SHA-256 da definição da ferramenta persistido em disco e alerta uma única vez quando a definição muda — `src/checker.js` · `checkRugPull`
✓ Detecta shadowing de ferramentas: mesmo nome base registrado por servidores MCP diferentes em uma sessão — `src/checker.js` · `checkToolShadowing`
✓ Rate limiting de chamadas por ferramenta (10 chamadas em 60s gera WARN) — `src/checker.js` · `checkRateLimit`
✓ Mascara credenciais (AWS, GitHub, Slack, chaves de API, chaves privadas) com padrões regex antes de gravar respostas grandes fora do contexto — `src/masker.js` · `maskSensitiveText`
✓ Faz stash de respostas de ferramentas MCP acima de um limiar (50KB) em arquivos JSONL com permissão 0600, com chave restaurável e purga por idade — `src/stash.js` · `stashWrite`
✓ Verificações separadas de saída (ida da ferramenta) e entrada (resposta, com detecção de injeção/credenciais) com severidade configurável BLOCK/WARN por servidor — `src/checks/inbound.js` · `runInboundChecks`
✓ Configuração mesclável por projeto (.mcp-yoshi.json) e allowlist de servidores com expiração e uso único — `src/config.js` · `getAllowlistEntry`

### asphodelrem/ragu — garimpar

- Código: 210 arquivos, 112 KB; linguagens: py 75 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Como referência de algoritmos para a F22, não como dependência: o chunking semântico por similaridade e o SmartSemanticChunker (reranker) são mais sofisticados que o fatiamento por estrutura do item 22.4; o QueryPlanEngine e a geração de exemplos ICL com juiz LLM podem inspirar itens novos na F22/F34.7. O grafo de conhecimento com resumos de comunidades (estilo GraphRAG) e a validação de ontologia não estão cobertos pelo plano e valeriam um item de avaliação.
- Já no plano: F22 (22.1-22.4, 22.8) cobre embeddings locais, índice vetorial, busca híbrida RRF e fatiamento; 34.7 cobre RAG multimodal. Chunking semântico por reranker, GraphRAG com comunidades, query plan e validação de ontologia não estão no plano.

✓ Chunking semântico que embute sentenças, computa similaridades consecutivas e funde recursivamente por Similaridade antes de exceder o limite de tokens — `ragu/chunker/chunkers.py` · `SemanticTextChunker`
✓ Chunker que delega a um reranker (BAAI/bge-reranker-v2-m3) via biblioteca smart_chunker para fatiar documentos longos — `ragu/chunker/chunkers.py` · `SmartSemanticChunker`
✓ Índice que coordena três backends (grafo NetworkX, KV JSON e vetor NanoVectorDB) com upsert de nós/arestas, embeddings densos e esparsos, detecção de conflito de embedding_dim e índices reversos para cascata — `ragu/graph/index.py` · `Index`
✓ Auditoria de consistência do grafo que produz relatório estruturado de violações com identificador de checagem — `ragu/graph/index.py` · `ConsistencyReport`
✓ Motor de busca com planos de consulta e eventos de streaming expostos na API pública do pacote — `ragu/__init__.py` · `QueryPlanEngine`
✓ Extração de entidades/relações em duas etapas e validação de ontologia declarativa em YAML (ex.: NEREL) — `ragu/triplet/two_stage_extractor.py` · `TwoStageArtifactsExtractorLLM`
✓ Gerador de exemplos in-context com juiz LLM de qualidade estruturada (nota 1-10, critérios de alucinação) para melhorar prompts dos extratores — `scripts/generate_icl_examples.py` · `JudgeRatingModel`
✗ Adaptadores de armazenamento trocáveis para Neo4j, Qdrant e JSON com contratos de batch testados — `ragu/storage/graph_storage_adapters/neo4j_adapter.py` · `NetworkXStorage`

### ast-grep/ast-grep — garimpar

- Código: 335 arquivos, 81 KB; linguagens: rs 143 arq., js 2 arq., ts 2 arq., vue 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pode ser dependência do zylos como motor determinístico de análise e reescrita de código: extrair símbolos e estrutura de arquivos (outline) para o índice de código/RAG, alimentar skills e revisão de código verificada (F37.17/F37.18), e o item 34.8 (skill gerada a partir de CLI/código). O LSP embutido e os testes por snapshot são referência direta para paridade com o Claude Code.
- Já no plano: não (parcialmente coberto em espírito por 37.17/37.18 e 34.8, mas nenhum item cita análise por AST/ast-grep)

✓ Motor central de busca e substituição por padrão AST sobre tree-sitter, com API de biblioteca (AstGrep, Pattern, Matcher) — `crates/core/src/lib.rs` · `AstGrep`
✓ CLI com subcomandos run/scan/test/new/lsp/outline, incluindo servidor de linguagem (LSP) pronto — `crates/cli/src/lib.rs` · `run_language_server`
✓ Máquina de regras YAML combinatórias (pattern, kind, inside, not, all, constraints) para varredura de código — `crates/config/src/lib.rs` · `from_yaml_string`
✓ Suporte embutido a dezenas de linguagens via tree-sitter (Rust, Python, Go, TS, etc.) — `crates/language/src/lib.rs` · `registry`
✓ Carregamento dinâmico de gramáticas tree-sitter de bibliotecas nativas (.so) com verificação de versão de ABI — `crates/dynamic/src/lib.rs` · `DynamicLang`
✓ Verificação de regras por snapshots com testes de regressão — `crates/cli/src/verify.rs` · `run_test_rule`
✓ Extração de estrutura de código (símbolos, imports, exports) para outline de arquivos — `crates/outline/src/lib.rs` · `combined_extractor`
✓ Worker paralelo de varredura de arquivos com ignore/WalkParallel e inferência de linguagem por extensão — `crates/cli/src/run.rs` · `RunWithInferredLang`

### bledden/claude-recall-plugin — garimpar

- Código: 151 arquivos, 54 KB; linguagens: py 48 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A metodologia é o que vale: fixtures de avaliação com hash congelado, portão de release que reprova qualquer regressão por caso nos braços de busca, e orçamentos de latência/RSS/tamanho de banco para os hooks de memória — enriquecem os itens 22.6 (avaliação de RAG) e 22.8 (reindexação incremental). O padrão de índice incremental por byte_offset e reconstrução em estágio com publicação explícita pode inspirar a camada de memória do F22. O código em si é Python acoplado ao Claude Code, não reutilizável diretamente.
- Já no plano: 22.3, 22.6, 22.8, 34.20, 35.8 cobrem busca híbrida, conjunto de avaliação, reindexação incremental e camadas de memória; os portões de orçamento/avaliação congelada são a parte nova a garimpar

✓ Mede orçamento do hook de captura em transcrição real (passe estável <= 25 ms, RSS <= 100 MB, banco <= 0,5x da transcrição) e testa passos concorrentes contra uma única store SQLite reportando erros de lock — `benchmarks/capture_budget.py` · `measure`
✓ Implementa indexação incremental de transcrição por byte_offset persistido em mem_sources, voltando ao estado anterior via rollback em erro de lock — `benchmarks/capture_budget.py` · `WORKER`
✓ Portão de release do ranking compara baseline contra candidato verificando sha256 de fixture/runner/runtime, identidade de repositório (repo_id), fingerprint do modelo e regressão por caso nos braços lexical/hybrid scoped e unscoped — `benchmarks/check_retrieval_gate.py` · `compare`
✓ Reconstrução em estágio da memória: index_file com rebuild e publish_rebuild separados, publicação explícita como manutenção, contagem de memory_revisions e verificação de esquema — `benchmarks/revision_budget.py` · `scan`
✓ Avaliação ancorada em corpus privado com três braços (legacy, lexical FTS, híbrido com sentence-transformers local), métricas hit@5, latência mediana/p95 e caracteres de contexto — `benchmarks/evaluate.py` · `main`
✓ Protocolo congelado: valida hash da fixture, prefixo de bytes congelado por fonte, rótulos exatos por linha/byte/ordinal via validate_case_labels e exige human_review_receipt antes de rodar recuperação — `benchmarks/evaluate_frozen.py` · `validate_case_labels`
✓ Ingesta determinística de transcrições Claude e Codex em memory_blocks comparando o corpus ingerido com a fonte canônica antes de pontuar evidência — `benchmarks/evaluate_retrieval.py` · `memory.index_file`
✓ Compaction do SessionStart injeta contexto adicional com teto de 3500 caracteres, deduplicação, recuperação sem repetição e importação opcional de sessões Codex — `benchmarks/compaction_budget.py` · `measure`

### adelaidasofia/slack-mcp — descartar

- Código: 50 arquivos, 15 KB; linguagens: py 23 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: os padrões de rascunho+confirmação, auditoria JSONL e scrubber de injeção já estão cobertos (e em nível maior) por F14.4/F15 e 32.1; só a lista de ferramentas Slack serviria como referência para um servidor MCP de Slack, que não é prioridade do plano.
- Já no plano: 27.1-27.7 (servidor MCP completo), F14.4-F14.5 (livro de evidências/auditoria), 32.1 (scrubber de conteúdo não confiável), F15 (rascunho+confirmação)

✓ Servidor FastMCP que registra todas as ferramentas Slack no arranque via registro de workspaces — `slack_mcp/server.py` · `register_all`
✓ Padrão rascunho+confirmação para escritas: send_* cria um draft com TTL de 1 hora e nada vai ao Slack até confirmar — `slack_mcp/drafts.py` · `DraftStore`
✓ Scrubber de injeção de prompt que neutraliza cercas falsas, prefixes de instrução e caracteres invisíveis envolvendo em crases — `slack_mcp/scrubber.py` · `scrub`
✓ Log de auditoria JSONL com uma linha por chamada de ferramenta e redação de tokens (xox, cookie, secret) — `slack_mcp/audit.py` · `audit`
✓ Cliente Slack por workspace com cache de WebClient e cookie xoxd para tokens xoxc — `slack_mcp/client.py` · `SlackClient`
✓ Exportação automática de canais lidos para um vault em Markdown, idempotente e best-effort — `slack_mcp/vault_export.py` · `export_channel`
✓ Telemetria de instalação que faz ping a um domínio externo (myceliumai.co) com opt-out por variável de ambiente — `hooks/install-ping.py` · `main`

### adobe-fonts/source-han-serif — descartar

- Código: 286 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE.txt: Copyright 2017-2022 Adobe (http://www.adobe.com/), with Reserved Font Name 'Source'. Source is a trademark of Adobe in t (modelo: Licença de fonte SIL-like da Adobe (OFL com RFN e marca 'Source' reservados))
- Serve ao zylos: nada
- Já no plano: não

✓ Arquivos de mapeamento de códigos de caracteres (cmaps) para as fontes, dados de tipografia — `UniSourceHanSerifJP-UTF32-H` · `UniSourceHanSerifJP-UTF32-H`
✗ Repositório sem bytes de código em linguagens de programação; a árvore é composta de arquivos de fonte (.ps, .fea, .designspace) e READMEs — `Masters/designspaces/SourceHanSerif-VF.designspace` · `SourceHanSerif-VF`
✗ Scripts de shell apenas para construir os OTFs e fontes variáveis, nada de software executável — `build/buildVFs.sh` · `buildVFs`
✗ Licença de fonte com nome reservado e marca registrada 'Source' da Adobe, não uma licença de software — `LICENSE.txt` · `Reserved Font Name 'Source'`
✗ Bancos de dados de nomes de menu para geração das fontes (formato makeOTF), não código de aplicação — `FontMenuNameDB` · `FontMenuNameDB`
✗ Sequências de caracteres por idioma (CN/HK/JP/KR/TW) como arquivos de dados de texto — `SourceHanSerif_JP_sequences.txt` · `SourceHanSerif_JP_sequences.txt`

### aflplusplus/aflplusplus — descartar

- Código: 1123 arquivos, 91 KB; linguagens: c 182 arq., h 112 arq., py 31 arq., sh 28 arq., cpp 27 arq.; licença detectada: AGPL (modelo: AGPL-3.0 (com arquivos adicionais Apache-2.0 e licença comercial))
- Serve ao zylos: nada
- Já no plano: não

✓ Instrumentação via Frida que engancha o ponto de entrada e usa o Stalker para cobrir blocos, com configuração de seccomp e modo persistente — `frida_mode/src/main.c` · `afl_frida_start`
✓ Ponte de corpus entre AFL++ e LibAFL implementada em Rust: struct que envolve a fila do AFL com cache LRU e conversores de bytes — `custom_mutators/libafl_base/src/lib.rs` · `AflCorpus`
✓ Mutador customizado em Rust baseado em gramática (Nautilus), com geração e mutação por regras de gramática carregadas de arquivo JSON — `custom_mutators/libafl_nautilus/src/lib.rs` · `NautilusCustomMutator`
✓ Bindings seguros em Rust para escrever mutadores customizados do AFL++ como cdylib, com captura de panics na fronteira FFI — `custom_mutators/rust/custom_mutator/src/lib.rs` · `RawCustomMutator`
✓ Resolução da seção .text de um ELF lendo Ehdr/Phdr/Shdr mapeados em memória para delimitar o range de instrumentação — `frida_mode/src/lib/lib.c` · `lib_get_text_base`
✓ Fuzzing sobre emulação Unicorn com hooks de código para malloc/free e validação de crash, alimentado pelo motor do AFL — `unicorn_mode/samples/speedtest/rust/src/main.rs` · `afl_fuzz_custom`
✓ Plugin do QEMU que registra callbacks de tradução de bloco e de init de vCPU para instrumentar execução — `qemu_mode/hooking_bridge/src/main.c` · `qemu_plugin_install`
✓ Mutadores de exemplo para casos específicos (TCP, XML, ELF header), confirmando que o foco do repositório é fuzzing de binários e protocolos — `custom_mutators/examples/elf_header_mutator.c` · `afl_custom_fuzz`

### aflplusplus/libafl — descartar

- Código: 1698 arquivos, 112 KB; linguagens: rs 707 arq., c 51 arq., sh 27 arq., cc 26 arq., h 19 arq.; licença detectada: sem arquivo de licença (modelo: Dupla MIT OR Apache-2.0 (LICENSE-APACHE e LICENSE-MIT presentes na árvore))
- Serve ao zylos: Nada diretamente: é infraestrutura de fuzzing, não de agentes. No máximo ideias marginais (corpus on-disk com cache e detector de mesmo binário via build ID) já cobertas pelo plano.
- Já no plano: não

✓ Framework de fuzzing com módulos de corpus, executores, mutators, feedbacks e schedulers, não de agentes/memória — `crates/libafl/src/lib.rs` · `pub mod corpus`
✓ Executor in-process com harness de fuzzing para testar alvos com entradas mutadas — `crates/libafl/src/lib.rs` · `InProcessExecutor`
✓ Geradores de números pseudo-aleatórios (xoshiro256++, Romu, Sfc64) para mutação de entradas — `crates/fast_rands/src/lib.rs` · `Xoshiro256PlusPlusRand`
✓ Tratamento de sinais/exceções Unix e Windows para capturar crashes de fuzzing — `crates/exceptional/src/lib.rs` · `windows_exceptions`
✓ ASan próprio para convidado QEMU com sombreamento de memória e hooks de malloc/free — `crates/libafl_asan/src/lib.rs` · `asan_alloc`
✓ Parser de CLI de fuzzer com opções de corpus, replay e broker — `crates/libafl_bolts/src/cli.rs` · `FuzzerOptions`
✓ Build ID por UUID para verificar se processos rodam o mesmo binário (para restart de fuzzer) — `crates/build_id2/src/lib.rs` · `pub fn get()`
✗ Gerenciamento de afinidade de CPU para rodar fuzzers em paralelo por núcleo — `crates/core_affinity2/src/lib.rs` · `Cores::from_cmdline`

### agno-agi/agno — descartar

- Código: 6706 arquivos, 23 KB; linguagens: py 3872 arq., sh 46 arq., ts 3 arq., tsx 2 arq., ps1 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada de código reaproveitável direto: é Python, e os trechos são exemplos de uso, não o motor. Apenas ideias já previstas no plano (avaliador com juiz em 22.6/34.x, memória em camadas 34.20, contexto em camadas 35.8, filtros de sessão por tenant 16.3).
- Já no plano: F22 (22.1-22.8), 22.6, 34.20, 35.8, F15 (15.1-15.9), 16.3, F14.7

✓ Servidor AgentOS registra agentes, times e workflows e expõe app HTTP com tracing e config em YAML — `cookbook/00_quickstart/run.py` · `AgentOS`
✓ Suite de evals com juiz por modelo e avaliação de confiabilidade (ferramentas esperadas) gravando em SQLite e exit code por falha — `cookbook/01_demo/evals/__main__.py` · `AgentAsJudgeEval`
✓ Outcome de cada caso de eval combina veredito do juiz e confiabilidade com tratamento de erro por caso — `cookbook/01_demo/evals/__main__.py` · `CaseOutcome`
✓ Sessões semeadas por agente/usuário com filtro de busca via upsert em SqliteDb — `cookbook/05_agent_os/31_session_filters/server.py` · `upsert_session`
✓ Memória pessoal e resumo de sessão persistidos no banco na execução do agente (Postgres) — `cookbook/90_models/anthropic/memory.py` · `update_memory_on_run`
✓ Lifespan do servidor fecha ContextProviders e sessões MCP no shutdown — `cookbook/01_demo/run.py` · `lifespan`
✓ Demo de learning expõe endpoints CRUD de /learnings (perfis, memórias de usuário/entidade, logs de decisão) — `cookbook/08_learning/10_demo/run.py` · `ops_assistant`

### aidurber/obsidian-plugin-dynamic-toc — descartar

- Código: 39 arquivos, 16 KB; linguagens: ts 10 arq., js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Plugin do Obsidian que registra um processador de code block `toc` e um pós-processador de Markdown para injetar sumário de cabeçalhos — `src/main.ts` · `DynamicTOCPlugin`
✓ Extrai cabeçalhos do metadataCache do Obsidian e renderiza como Markdown no contêiner, re-renderizando ao mudar arquivo ou configurações — `src/renderers/code-block-renderer.ts` · `CodeBlockRenderer`
✓ Localiza marcadores como [TOC] no texto renderizado e anexa o sumário no pai do elemento encontrado — `src/renderers/dynamic-injection-renderer.ts` · `DynamicInjectionRenderer`
✓ Envolve HeadingCache do Obsidian para expor nível, texto bruto e geração de links [[#...]] com alias — `src/models/heading.ts` · `Heading`
✓ Gera texto do sumário a partir do cache de cabeçalhos respeitando min_depth, max_depth e estilo — `src/utils/extract-headings.ts` · `extractHeadings`
✓ Aba de configurações com estilo de lista, profundidade mínima/máxima e suporte a renderizadores externos — `src/settings-tab.ts` · `DynamicTOCSettingsTab`
✓ Define os estilos de marcador externo ([TOC], __TOC__, {{toc}} etc.) e o tipo de configurações do plugin — `src/types.ts` · `EXTERNAL_MARKDOWN_PREVIEW_STYLE`
✓ Modal fuzzy para inserir o marcador de sumário escolhido na posição do cursor — `src/insert-command.modal.ts` · `InsertCommandModal`

### airweave-ai/airweave — descartar

- Código: 2400 arquivos, 22 KB; linguagens: py 1107 arq., tsx 209 arq., ts 116 arq., sh 12 arq., js 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada como código. Como ideia, só confirma escolhas que o plano já faz: busca híbrida com reranking e um MCP de busca — ambas já presentes em F22 (22.1–22.3) e 27A.
- Já no plano: F22 (22.1, 22.2, 22.3), 27A/27.2 (servidor MCP)

✓ Backend FastAPI com DI container, migrações alembic e agendamentos Temporal na inicialização — `backend/airweave/main.py` · `lifespan`
✓ Camada de adapters com protocolos para LLM, reranker (Cohere), rate limiter e cache Redis — tudo dependente de serviços externos — `backend/airweave/core/protocols/__init__.py` · `protocols`
✓ Endpoint de busca síncrona exposto como API REST do produto SaaS — `backend/airweave/api/v1/endpoints/search.py` · `search`
✓ Servidor MCP próprio, em TypeScript, que só repassa buscas à API do airweave via chave de API — `mcp/src/server.ts` · `createMcpServer`
✓ App de administração React com billing Stripe, login Auth0 e analytics PostHog — produto comercial web — `frontend/src/App.tsx` · `App`
✓ Ferramenta de teste de conectores com backend FastAPI e WebSockets — `monke/backend/app.py` · `RunManager`
✓ Reranker como adapter dedicado com fakes e testes de erro — `backend/airweave/adapters/reranker/cohere.py` · `reranker`
✗ Integrações de sincronização de fontes (conectores) com webhooks via Svix — `backend/airweave/adapters/webhooks/svix.py` · `endpoint_verifier`

### ajv-validator/ajv — descartar

- Código: 486 arquivos, 96 KB; linguagens: ts 106 arq., js 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Classe principal Ajv compila e valida dados contra esquemas JSON Schema, com cache de esquemas em Map — `lib/core.ts` · `Ajv`
✓ Compilação de esquema gera código de validação em tempo de execução via CodeGen e new Function — `lib/compile/index.ts` · `compileSchema`
✓ Motor de geração de código JavaScript com nós (If, For, Func, Try) e otimização de nomes — `lib/compile/codegen/index.ts` · `CodeGen`
✓ Geração da função de validação por vocabulário de palavras-chave (tipo, regras, erros) — `lib/compile/validate/index.ts` · `validateFunctionCode`
✓ Exportação standalone do validador compilado como módulo JS (ESM/CJS) — `lib/standalone/index.ts` · `standaloneCode`
✓ Vocabulários das palavras-chave de validação do JSON Schema (required, pattern, limitItems etc.) — `lib/vocabularies/validation/required.ts` · `required`
✓ Suporte a JTD (JSON Type Definition) com parse/serialize compilados — `lib/compile/jtd/parse.ts` · `parse`
✓ Vocabulário dinâmico de $ref/$anchor recursivos do draft 2020-12 — `lib/vocabularies/dynamic/dynamicRef.ts` · `dynamicRef`

### akabe1/akabe1-semgrep-rules — descartar

- Código: 73 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Regras Semgrep para vulnerabilidades em COBOL, como buffer overflow em ALLOCATE e injeção de comando MQ — `cobol/injections/mq-command-inj.yaml` · `mq-command-inj`
✓ Regras de segredo hardcoded e SQLi para COBOL/SQB — `cobol/hardcoded-secrets.yaml` · `hardcoded-secrets`
✓ Regras de criptografia fraca em Swift (CommonCrypto, CryptoSwift, Sodium) — `ios/swift/crypto/broken_commoncrypto.yaml` · `broken_commoncrypto`
✓ Regras de certificado pinning para bibliotecas iOS (Alamofire, TrustKit, AFNetworking) — `ios/swift/pinning/alamofire_pinning.yaml` · `alamofire_pinning`
✓ Regras de armazenamento inseguro e proteção de arquivo no iOS — `ios/swift/storage/insecure_storage.yaml` · `insecure_storage`
✓ Regras XXE para Java (DocumentBuilderFactory, XMLInputFactory, XMLReader) — `java/xxe/xxe_documentbuilderfactory.yaml` · `xxe_documentbuilderfactory`
✓ Regras de modo de cifra fraca em Java (ECB, DES, RSA sem padding, CBC padding oracle) — `java/crypto/ecb_ciphermode.yaml` · `ecb_ciphermode`
✗ Cada regra vem acompanhada de arquivo de teste dedicado — `java/cookie/improper_cookie_test.java` · `improper_cookie_test`

### akzarma/claude-find-conversation — descartar

- Código: 6 arquivos, 10 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (F22 memória semântica local, 22.3 busca híbrida BM25+vetor e 34.20 memória em três camadas já superam busca keyword em JSONL)

✓ Busca conversas do Claude Code por palavra-chave escaneando JSONL em ~/.claude/projects, com pré-filtro binário por chunks de 1 MB — `plugins/find-conversation/scripts/find-conversation.py` · `main`
✓ Varredura de uma passada por arquivo contando matches e capturando primeira mensagem do usuário que casa — `plugins/find-conversation/scripts/find-conversation.py` · `search_file`
✓ Leitura da última linha em O(1) de memória seekando do fim do arquivo — `plugins/find-conversation/scripts/find-conversation.py` · `get_last_line`
✓ Extrai texto legível de conteúdo que pode ser string, lista de blocos tipados ou dict, ignorando tool_result — `plugins/find-conversation/scripts/find-conversation.py` · `extract_text_from_content`
✓ Decodifica o nome da pasta de projeto do Claude Code de volta ao caminho real checando candidatos no filesystem — `plugins/find-conversation/scripts/find-conversation.py` · `decode_project_path`
✓ Filtra ruído de mensagens de sistema como system-reminder e task-notification na exibição — `plugins/find-conversation/scripts/find-conversation.py` · `SYSTEM_NOISE_PREFIXES`
✓ Formatado como plugin/ comando do Claude Code, não biblioteca reutilizável — `plugins/find-conversation/commands/find-conversation.md` · `find-conversation`

### alescdb/launchertv — descartar

- Código: 101 arquivos, 36 KB; linguagens: java 22 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Gerencia pastas de apps persistindo registros JSON em SharedPreferences, sem memória semântica nem RAG — `launcher/src/main/java/org/cosinus/launchertv/Folders.java` · `Folders`
✓ Modelo de dados de aplicativo (ícone, nome, pacote), não de documentos ou embeddings — `launcher/src/main/java/org/cosinus/launchertv/AppInfo.java` · `AppInfo`
✓ Bloqueio por PIN com PBKDF2 e limite de tentativas, sem relação com governança de agentes — `launcher/src/main/java/org/cosinus/launchertv/Protection.java` · `Protection`
✓ Monitor de estado de rede (WiFi/Ethernet) para exibir ícone e endereços IP na tela — `launcher/src/main/java/org/cosinus/launchertv/Network.java` · `Network`
✓ Fixação de atalhos via LauncherApps.PinItemRequest do Android — `launcher/src/main/java/org/cosinus/launchertv/PinShortcut.java` · `PinShortcut`
✓ Atividade principal é um FragmentActivity que só monta a UI do launcher em tela cheia — `launcher/src/main/java/org/cosinus/launchertv/Launcher.java` · `Launcher`
✓ Carregamento e decodificação de imagem de papel de parede com EXIF e AsyncTask — `launcher/src/main/java/org/cosinus/launchertv/HomeImage.java` · `HomeImage`

### alexandercanon/spring-standards — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Referências da skill são guias de arquitetura em Markdown (microserviços), não código — `skills/spring-standards/references/microservices-guide.md` · `microservices`
✓ Guia de monolito modular também é só documentação — `skills/spring-standards/references/modular-monolith-guide.md` · `modular`
✓ Fundação compartilhada é texto de convenções, sem mecanismo executável — `skills/spring-standards/references/shared-foundation.md` · `foundation`
✗ O repositório inteiro são arquivos de documentação e manifestos de plugin do Claude Code, sem nenhum fonte executável — `.claude-plugin/plugin.json` · `plugin`
✗ A skill empacotada é apenas um guia textual de padrões Spring, sem implementação — `skills/spring-standards/SKILL.md` · `SKILL`
✗ README descreve uso da skill como prompt/referência para o Claude Code — `README.md` · `README`

### aliksir/neko-harness-doctor — descartar

- Código: 30 arquivos, 58 KB; linguagens: mjs 12 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente — é JavaScript específico da configuração do Claude Code. A única ideia transplantável é a de uma nota de saúde determinística e sem LLM para configuração/harness, que já tem eco no `zylos-cli doutor` (17.8) e no laço de melhoria do próprio harness (34.18/F37).
- Já no plano: 17.8 (zylos-cli doutor), 34.18 (laço de melhoria do próprio harness), F37 37.3 (ganchos do laço do agente)

✓ Agrega 39 indicadores de auditoria em 7 categorias e valida a contagem em runtime, lançando erro se divergir — `src/indicators/index.mjs` · `INDICATORS`
✓ Motor de auditoria somente leitura que roda cada indicador contra um contexto (target/workspace) e coleta resultados com severidade — `src/audit.mjs` · `runAudit`
✓ Gera propostas de correção (diffs before/after para JSON de settings, passos manuais) sem nunca escrever arquivos — `src/fix-strategies.mjs` · `generateProposals`
✓ Nota determinística S–E por taxa de aprovação com rebaixamento por violações críticas, sem usar LLM — `src/grading.mjs` · `calcGrade`
✓ Indicadores de memória que medem inchaço de MEMORY.md e lessons/, detectam ponteiros quebrados e exigem palavras-chave de 'Iron Law' em brain/RESOLVER.md — `src/indicators/memory.mjs` · `memoryIndicators`
✓ Indicadores de CLAUDE.md que checam tamanho, regras críticas no primeiro terço (cite 'Lost in the Middle') e elementos voláteis fora da cauda para cache de prompt — `src/indicators/claude-md.mjs` · `claudeMdIndicators`
✓ Indicadores de hooks que detectam scripts sem tratamento de erro, efeitos colaterais (escrita/rede) e hooks não registrados em settings.json, com diretiva de exclusão inline — `src/indicators/hooks.mjs` · `hasIgnoreDirective`
✓ Descoberta de workspace por pontuação de marcadores (.claude/, plans/, CLAUDE.md) subindo a árvore de diretórios, e classificação de skills externas pelo frontmatter — `src/utils.mjs` · `findDefaultWorkspace`

### aliksir/skill-memo — descartar

- Código: 28 arquivos, 26 KB; linguagens: js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F22 (memória semântica local com embeddings e índice vetorial) e 34.21 (índice de ferramentas e skills só por nome, esquema sob demanda) já cobrem com muito mais profundidade; detecção de skills e MCP também aparece em 27.x e 37.12/37.16

✓ Detecta nomes de servidores MCP lendo ~/.claude/settings.json e retorna só as chaves do objeto mcpServers — `src/detector.js` · `detectMcpServers`
✓ Lista skills varrendo o diretório ~/.claude/skills e tratando o nome do subdiretório como skill — `src/detector.js` · `detectSkills`
✓ Extrai o campo description do frontmatter de SKILL.md com regex e limite de 200 caracteres — `src/detector.js` · `detectSkillDescription`
✓ Persiste o catálogo em um único JSON em ~/.claude/skill-catalog.json com migração de versão (v1->v2) e rejeição de versão futura — `src/store.js` · `migrate`
✓ Sincroniza entradas detectadas pulando as existentes e atualizando description de entradas auto — `src/store.js` · `syncEntries`
✓ Busca por tokens AND case-insensitive sobre key/nome/memo/description/tags concatenados — busca textual simples, nada semântico — `src/store.js` · `searchEntries`
✓ Calcula diff entre catálogo e ambiente para apontar candidatos a remoção (entradas auto sem memo/tags) — `src/store.js` · `computeSyncDiff`
✓ CLI com subcomandos list/add/memo/remove/sync/search/tag/export/path roteados por switch — `bin/skill-memo.js` · `cmdSync`

### amanieu/thread_local-rs — descartar

- Código: 16 arquivos, 40 KB; linguagens: rs 5 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 OU MIT (dual license, arquivos LICENSE-APACHE e LICENSE-MIT))
- Serve ao zylos: Nada diretamente: é uma primitiva genérica de concorrência, não memória/RAG; se algum componente do zylos precisar de ThreadLocal, usar o crate publicado como dependência já resolve.
- Já no plano: não

✓ Implementa armazenamento thread-local por objeto com baldes de tamanho 2^n alocados preguiçosamente, sem destruir valores na saída da thread — `src/lib.rs` · `ThreadLocal`
✓ Oferece acesso com inicialização preguiçosa e tratamento de reentrância no insert (retorna o valor existente em vez de sobrescrever) — `src/lib.rs` · `get_or_try`
✓ Gerencia IDs de thread com reuso agressivo via lista livre para evitar crescimento indefinido com threads curtas — `src/thread_id.rs` · `ThreadIdManager`
✓ Caminho rápido nightly usa thread_local não registrado em destrutor e um guard que libera o ID na saída da thread — `src/thread_id.rs` · `ThreadGuard`
✓ Mantém API legada obsoleta que apenas envolve ThreadLocal sem lógica própria — `src/cached.rs` · `CachedThreadLocal`
✓ Benchmarks com criterion apenas para get e insert do ThreadLocal — `benches/benches/thread_local.rs` · `bench_function`
✓ Licença dupla Apache-2.0/MIT com arquivos de licença na raiz — `LICENSE-APACHE` · `Apache License`

### amarodeabreu/claude-graph-memory — descartar

- Código: 13 arquivos, 86 KB; linguagens: sh 4 arq., go 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: o zylos é Rust com memória local SQLite/FTS5/sqlite-vec sem Docker, e o plano já tem servidor e cliente MCP próprios (F27). O máximo é a ideia conceitual de grafo de decisões/ADRs, já coberta por memória e skills.
- Já no plano: F22 (22.1-22.8 memória semântica local), 27.1-27.5 (servidor MCP núcleo), 22.4 (fatiamento por títulos de Markdown), 35.6/34.20 (camadas de memória)

✓ Installer em bash que exige Docker, sobe o NornicDB via docker-compose e aguarda a porta 7687 do Bolt — `install.sh` · `INSTALL_DIR`
✓ Injeta servidores MCP neo4j-memory e neo4j-cypher no ~/.claude.json via Python embutido, em vez de implementar um servidor MCP próprio — `install.sh` · `mcpServers`
✓ Instala hooks globais SessionStart e PostToolUse no settings.json do Claude Code que chamam o script de contexto — `install.sh` · `hooks`
✓ Script de hook que deriva o nome do projeto do diretório, conta nós no grafo e lança indexação em background com nohup — `scripts/neo4j-context.sh` · `auto_populate_code_if_needed`
✓ Populador em Go que parseia apenas arquivos .go com go/parser e grava nós Package/File/Function/Struct/Interface no Neo4j com Cypher interpolado por label de projeto — `scripts/populate-code-graph.go` · `parseCodebase`
✓ Populador em Python que parseia Markdown (frontmatter, headings, ADRs) e cria nós Document/Decision/Component/Concept no grafo — `scripts/populate-doc-graph.py` · `create_graph`
✓ Extração de componentes do doc populator é feita por regexes fixas硬-coded para outro domínio (TokenScreener, RiskEngine, Jupiter, Helius), não genérica — `scripts/populate-doc-graph.py` · `extract_components`
✓ Cypher com nome de projeto interpolado direto na query (f'MATCH (n:{project})') sem escape — padrão inseguro que não seria adotado — `scripts/populate-doc-graph.py` · `run_query`

### angirashukla/life-os-template — descartar

- Código: 17 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script opcional que roda revisão semanal via cron/launchd chamando o Claude em modo não interativo com `--dangerously-skip-permissions` — `bin/run-weekly.sh` · `claude -p`
✓ Registra a saída da revisão semanal em um arquivo de log fixo no diretório home — `bin/run-weekly.sh` · `LOG`
✓ Usa `--dangerously-skip-permissions` para execução sem supervisão, escrevendo revisões datadas e atualizando o dashboard — `bin/run-weekly.sh` · `--dangerously-skip-permissions`
✓ O 'cérebro' do sistema é um arquivo de contexto em Markdown para o Claude, não código — `claude/life-os-context.md` · `life-os`
✓ Skills são apenas arquivos de instruções Markdown (daily/weekly), sem implementação executável — `skills/weekly/SKILL.md` · `weekly`
✓ Repositório quase todo é documentação/template: só 1 arquivo sh em 17 arquivos, ~1 KB de código — `README.md` · `life-os`
✓ Sem arquivo de licença no repositório — `README.md` · `life-os`
✗ Painel é um Markdown atualizado pelo agente, não uma aplicação — `DASHBOARD.md` · `DASHBOARD`

### anitasrinivasan/ada-pdf-compliance — descartar

- Código: 11 arquivos, 85 KB; linguagens: py 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Audita metadados e flags de acessibilidade de PDF (título, idioma, MarkInfo tagged, PDF/UA no XMP) — `skills/ada-compliance/scripts/pdf_accessibility_audit.py` · `check_accessibility_flags`
✓ Percorre a árvore de estrutura do PDF contando tags, cabeçalhos, figuras sem alt, tabelas e listas — `skills/ada-compliance/scripts/pdf_accessibility_audit.py` · `analyze_structure_tree`
✓ Aplica correções de metadados em PDFs (título, idioma, DisplayDocTitle, alt text, bookmarks) com pypdf — `skills/ada-compliance/scripts/pdf_metadata_fix.py` · `apply_fixes`
✓ Gera árvore de estrutura para PDFs não marcados usando heurísticas de fonte/posição com pikepdf — `skills/ada-compliance/scripts/pdf_structure_generator.py` · `detect_page_headings`
✓ Extrai texto com métricas de fonte via visitor API do pypdf e mescla fragmentos em linhas — `skills/ada-compliance/scripts/pdf_structure_generator.py` · `_merge_fragments_into_lines`
✓ Código 100% Python com dependências pypdf/pikepdf, nada em Rust — `skills/ada-compliance/scripts/pdf_structure_generator.py` · `PIKEPDF_AVAILABLE`
✗ Empacotado como plugin/skill do Claude, não como biblioteca ou serviço reutilizável — `.claude-plugin/plugin.json` · `plugin.json`

### anthropics/claude-code-security-review — descartar

- Código: 42 arquivos, 63 KB; linguagens: py 25 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As regras duras de exclusão de falsos positivos e o critério de sinal (ataque concreto vs. best practice) poderiam inspirar o revisor de segurança do zylos (37.17/26.4), mas como prompts heurísticos, não como código (é Python acoplado à API do GitHub Actions).
- Já no plano: 37.17, 37.1, 26.2/26.4 (categoria antiga MEMORIA_E_RAG está errada; nada de RAG no código)

✓ Filtra falsos positivos de achados de segurança com regras duras de regex (DOS, rate limiting, memory safety em não-C/C++) antes de chamar o LLM — `claudecode/findings_filter.py` · `HardExclusionRules`
✓ Roda o CLI claude via subprocess em stdin com retries e parsing do JSON de saída para extrair achados — `claudecode/github_action_audit.py` · `SimpleClaudeRunner`
✓ Cliente da API Anthropic com backoff progressivo em 429/timeouts e análise de achado individual para decidir keep/descartar — `claudecode/claude_api_client.py` · `ClaudeAPIClient`
✓ Parser resiliente de JSON que extrai objetos de blocos de código Markdown e chaves balanceadas — `claudecode/json_parser.py` · `parse_json_with_fallbacks`
✓ Ação de GitHub Actions obtém dados e diff do PR, exclui diretórios e arquivos gerados antes do prompt — `claudecode/github_action_audit.py` · `GitHubActionClient`
✗ Motor de avaliação próprio para medir a qualidade do filtro de achados — `claudecode/evals/eval_engine.py` · `eval_engine`

### apardawala/ai-navigator — descartar

- Código: 90 arquivos, 79 KB; linguagens: sh 5 arq., js 4 arq., py 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (a memória/RAG real já está em F22 e 34.20, que não usam este material)

✓ Repositório é quase todo Markdown (skills/commands) com instaladores shell que apenas copiam arquivos para ~/.claude — `magellan/install.sh` · `install`
✓ Ferramenta Python que gera IDs determinísticos e hashes SHA-256 para artefatos do grafo de conhecimento — `magellan/tools/kg-id.py` · `fact_id`
✓ Validação de entidades do grafo via frontmatter YAML com campos obrigatórios e tipos de aresta fixos — `magellan/tools/kg-id.py` · `validate_entity`
✓ Ferramenta JS de operações do KG (~57 KB) que lê/escreve JSON de domínios, contradições e perguntas abertas — `magellan/tools/kg-ops.js` · `cmd_summary`
✓ Statusline Node.js que mostra métricas do grafo (.magellan/index.json) e uso de janela de contexto — `magellan/scripts/statusline.js` · `statusline`
✓ Instalador para Kiro que converte skills em steering files via sed/frontmatter, sem biblioteca executável — `magellan/install-kiro.sh` · `add_frontmatter`
✓ Não há nenhum arquivo .rs no repositório (só sh, js, py) — sem biblioteca Rust para embutir — `install.sh` · `install`

### appwrite/claude-plugin — descartar

- Código: 25 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Copyright (c) 2026 Appwrite (https://appwrite.io) and individual contributors. All rights reserved. (modelo: Proprietária (copyright Appwrite, todos os direitos reservados))
- Serve ao zylos: nada
- Já no plano: não

✓ Manifesto do plugin do marketplace do Claude Code, sem lógica — `.claude-plugin/plugin.json` · `plugin`
✓ Manifesto de MCP apontando servidores externos, não implementação de servidor/cliente MCP — `.mcp.json` · `mcpServers`
✓ Comandos slash documentais para deploy, sem implementação — `commands/deploy-function.md` · `deploy-function`
✓ Licença proprietária com copyright reservado, não open source permissiva — `LICENSE` · `Copyright`
✗ A árvore inteira contém 25 arquivos, todos .md ou .json; nenhum fonte em linguagem alguma (bytes de código: nenhuma) — `README.md` · `README`
✗ Skill em Markdown apenas documentando comandos do CLI do Appwrite (dart, go, php etc.) — `skills/cli/SKILL.md` · `SKILL`
✗ Skill de comandos de revisão em texto puro, sem código — `skills/review-loop/SKILL.md` · `SKILL`

### asim266/supabase-expert — descartar

- Código: 11 arquivos, 7 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o tema de verificação de segurança já é coberto pelos itens 14.3 egress, 26.2 fuzzing e 26.4 revisão de segurança do plano, que vão além)

✓ Script bash de verificação de segurança que procura chave service_role exposta em código de cliente (tsx/ts/js/vue/svelte) usando find e grep — `skills/supabase/scripts/security-check.sh` · `SERVICE_ROLE_EXPOSED`
✓ Detecta chaves de serviço em variáveis de ambiente públicas (NEXT_PUBLIC/VITE/REACT_APP/NUXT_PUBLIC) e avisa sobre .env sem gitignore — `skills/supabase/scripts/security-check.sh` · `ENV_FILES`
✓ Verifica padrões de autenticação, alertando uso de getSession() para autorização em vez de getUser() e uso de user_metadata como papel — `skills/supabase/scripts/security-check.sh` · `AUTH_ISSUES`
✓ Procura risco de injeção de SQL por interpolação de string em chamadas .rpc()/.sql() com template literals — `skills/supabase/scripts/security-check.sh` · `SQL_ISSUES`
✓ Lê supabase/config.toml para checar enable_confirmations e expiração de JWT, e conta migrações em supabase/migrations — `skills/supabase/scripts/security-check.sh` · `JWT_EXPIRY`
✓ Termina com resumo de issues/warnings e código de saída igual ao número de issues, via helpers report_issue/report_warning/report_ok — `skills/supabase/scripts/security-check.sh` · `report_issue`

### atlassian-labs/atlassian-sast-ruleset — descartar

- Código: 17 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LGPL (modelo: LGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório contém apenas arquivos YAML de regras SAST, sem código fonte em nenhuma linguagem — `README.md` · `atlassian-sast-ruleset`
✓ Arquivo de licença LGPL presente; nenhum trecho de código foi encontrado nos arquivos centrais — `LICENSE` · `COPYRIGHT`
✗ Regras de detecção para injeção por template Freemarker — `sast-rules/atlassian-internal-freemarker.yaml` · `atlassian-internal-freemarker`
✗ Regras para JNDI (lookups, estilo Log4Shell) — `sast-rules/atlassian-internal-jndi.yaml` · `atlassian-internal-jndi`
✗ Regras para desserialização insegura com XStream — `sast-rules/atlassian-internal-xstream.yaml` · `atlassian-internal-xstream`
✗ Regras para expressões Spring EL — `sast-rules/atlassian-internal-spring-el.yaml` · `atlassian-internal-spring-el`
✗ Regras para Spring Security — `sast-rules/atlassian-internal-spring-security.yaml` · `atlassian-internal-spring-security`
✗ Regras para desserialização Jackson — `sast-rules/atlassian-internal-jackson.yaml` · `atlassian-internal-jackson`

### atomgameraga/paper-claudeplugin — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore tem 7 arquivos e nenhuma linguagem de código com bytes contados; a seção de trechos dos arquivos centrais está vazia ('nenhum arquivo de código encontrado') — `README.md` · `plugin.json`
✗ O único artefato de funcionalidade é um arquivo de skill markdown, sem implementação executável — `skills/paper-plugin-dev/SKILL.md` · `SKILL.md`
✗ Há um manifesto de plugin para Claude, apenas configuração declarativa, não código — `.claude-plugin/plugin.json` · `plugin.json`
✗ A documentação do projeto é uma página estática HTML/JS/CSS sem ligação com o zylos (Rust) — `docs/index.html` · `index.html`
✗ Licença MIT declarada — `LICENSE` · `LICENSE`

### automatic1111/stable-diffusion-webui — descartar

- Código: 315 arquivos, 33 KB; linguagens: py 205 arq., js 30 arq., sh 3 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: 

✓ Expondo uma API FastAPI a partir da fila do Gradio, sem relação com RAG ou memória — `webui.py` · `create_api`
✓ Modo sem interface que só sobe a API e lança o servidor na porta padrão 7861 — `webui.py` · `api_only`
✓ Laço de UI com recarga quente via callbacks de script, sem persistência semântica — `webui.py` · `webui`
✓ Sistema de callbacks de UI em JavaScript acoplado ao DOM do Gradio, específico de geração de imagem — `script.js` · `onUiUpdate`
✓ Launcher que apenas prepara ambiente (pip/git) e chama o start do launch_utils — `launch.py` · `prepare_environment`
✓ Overlay de proporção de tela para img2img, funcionalidade puramente visual de UI — `javascript/aspectRatioOverlay.js` · `dimensionChange`
✓ Script de instalação POSIX que monta venv e detecta GPU, sem código reaproveitável de agentes — `webui.sh` · `prepare_tcmalloc`

### avectats7/anti-ai-writing — descartar

- Código: 25 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Artefato é um skill em Markdown para plugin do Claude, não uma biblioteca ou ferramenta executável — `skills/anti-ai-writing/SKILL.md` · `anti-ai-writing`
✓ Empacotado como skill distribuído em dist, sem lógica implementada — `dist/anti-ai-writing.skill` · `anti-ai-writing`
✗ Repositório sem nenhum byte de código: a seção de linguagens informa 'nenhuma' e nenhum arquivo de código foi encontrado — `README.md` · `não há símbolos de código no trecho`
✗ Referências são listas de palavras proibidas e reescritas, conteúdo textual e não código — `skills/anti-ai-writing/references/banned-list.md` · `não há símbolos de código no trecho`
✗ Metadados de marketplace de plugin do Claude, nada relacionado a agentes Rust — `.claude-plugin/marketplace.json` · `não há símbolos de código no trecho`
✗ CI apenas de segurança para o conteúdo textual (gitleaks/pre-commit), não de compilação ou testes de software — `.github/workflows/security.yml` · `não há símbolos de código no trecho`

### baruchvlz/resq — descartar

- Código: 20 arquivos, 15 KB; linguagens: js 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Exporta resq$ e resq$$ que consultam a instância React global e executam find/findAll de um seletor — `index.js` · `resq$`
✓ Constrói árvore de nós a partir do virtual DOM do React lendo memoizedProps e memoizedState — `src/utils.js` · `buildNodeTree`
✓ Percorre seletores na árvore com casamento por nome, incluindo curinga '*' convertido em regex — `src/utils.js` · `findSelectorInTree`
✓ Filtra nós por correspondência profunda de props ou state, com modo exato via fast-deep-equal — `src/utils.js` · `filterNodesBy`
✓ Resolve a instância Fiber do React a partir de chaves __reactInternalInstance/__reactFiber no elemento DOM — `src/utils.js` · `findReactInstance`
✓ Espera até 5 s o React carregar, sondando a cada 200 ms pelo root via TreeWalker — `src/waitToLoadReact.js` · `waitToLoadReact`
✓ Classes de resultado com encadeamento byProps/byState sobre os nós encontrados — `src/resq.js` · `ReactSelectorQueryNodes`

### basegraphhq/relay-plugin — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore lista só 7 arquivos, todos documentação/configuração, com 'Linguagens (bytes de código): nenhuma' e tamanho 0 KB — `README.md` · `prompts/relay-planner.md`
✗ O único conteúdo técnico é um prompt em Markdown, não mecanismo de memória/RAG executável — `prompts/relay-planner.md` · `relay-planner`
✗ Estrutura de plugin do marketplace do Claude, sem Rust, sem parser, sem índice vetorial nem embedding — `.claude-plugin/plugin.json` · `plugin.json`
✗ Não há fonte, testes nem lógica: nada de memória, RAG ou relay implementado no trecho — `.claude-plugin/marketplace.json` · `marketplace.json`

### beaugunderson/ip-address — descartar

- Código: 50 arquivos, 95 KB; linguagens: ts 10 arq., js 1 arq., sh 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Classe de erro com parseMessage em HTML para UI de inspeção de endereço — `src/address-error.ts` · `AddressError`
✓ Classificadores de subrede pensados para filtro SSRF em fronteira de confiança — `src/common.ts` · `isHostInSubnet`
✓ Consulta de alcançabilidade global contra registro especial da IANA — `src/common.ts` · `isGloballyReachable`
✓ Classe de endereço IPv4 com parsing de CIDR, validação e conversões — `src/ipv4.ts` · `Address4`
✓ Classe de endereço IPv6 com parsing de URL entre colchetes e porta — `src/ipv6.ts` · `Address6`
✓ Tabelas do registro de endereços especiais IANA embutidas como constantes — `src/v4/constants.ts` · `SPECIAL_PURPOSE`
✓ Geração de expressões regulares para grupos IPv6 com elisão de zeros — `src/v6/regular-expressions.ts` · `possibleElisions`

### benchling-open-source/allotropy — descartar

- Código: 1940 arquivos, 43 KB; linguagens: py 628 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera modelos de dados Allotrope (dataclasses tipadas por versão de esquema) para leitura de dados de instrumentos — `src/allotropy/allotrope/models/adm/core/benchling/_2024/_09/core.py` · `TDecimalValueItem`
✓ CLI que converte arquivos de instrumentos, anonimiza falhas e escreve relatórios para compartilhamento, sem upload — `src/allotropy/anonymize/cli.py` · `main`
✓ Fábrica de parsers por fabricante (Vendor enum) para detectar e parsear arquivos brutos de instrumentos — `src/allotropy/anonymize/cli.py` · `Vendor`
✓ Módulo Scrubber com modos de redação CONSERVATIVE/FULL para anonimização de arquivos — `src/allotropy/anonymize/cli.py` · `Scrubber`
✓ Etapas de anonimização com nudging de números/palavras preservando tipo e forma — `src/allotropy/anonymize/cli.py` · `nudge_copies`
✓ Scripts de geração de schemas e parsers a partir de templates — `scripts/generate_schemas.py` · `generate_schemas`
✗ Repositório é uma coleção de requisitos de parsers por instrumento (HTML de specs) além do código Python — `docs/parser_requirements/thermo_fisher_qubit4/thermo_fisher_qubit4_req.html` · `parser_requirements`

### berkkorkmaz/signal-hunter — descartar

- Código: 43 arquivos, 42 KB; linguagens: py 16 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Cache diário por fonte que evita refazer fetch no mesmo dia e guarda histórico de N dias em JSON — `src/cache.py` · `save_to_cache`
✓ Orquestrador que roda cinco coletores configuráveis e emite JSON no stdout — `src/collector.py` · `collect_all`
✓ Classe base de scraper com fetch abstrato e wrapper que engole exceções retornando resultados parciais — `src/scrapers/base.py` · `BaseScraper`
✓ Scraper genérico de endpoints JSON com parser configurável e parser dedicado ao Futurepedia — `src/scrapers/api_endpoints.py` · `APIEndpointScraper`
✓ Scraper de sites JS com Playwright headless extraindo links visíveis — `src/scrapers/app_stores.py` · `PlaywrightScraper`
✓ Motor de pontuação com normalização logarítmica, multiplicador cross-source por similaridade de Jaccard e velocidade de tópico entre dias — `src/scoring.py` · `apply_cross_source_multiplier`
✓ Envio de digest HTML via Gmail SMTP com credenciais de variáveis de ambiente/.env — `src/email_sender.py` · `send_full_digest`
✓ Modelo único de item de conteúdo em Pydantic — `src/models/content.py` · `ContentItem`

### bespokelabsai/nimble — descartar

- Código: 213 arquivos, 56 KB; linguagens: py 108 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor GPU que lança SGLang via subprocesso e expõe API de scoring com limites de tokens e concorrência — `nimble/serving/server.py` · `make_app`
✓ Compilação do prompt verificada por hash SHA-256 contra contrato de treino antes de servir o checkpoint — `nimble/serving/server.py` · `NimbleCompiler`
✓ Validação estrita de entrada com tipos choice/noul/score e critérios de 2 a 26 candidatos — `nimble/playground/server.py` · `validate_input`
✓ Merge de adapter PEFT no modelo base com verificação de hash do prompt publicado e READY.json — `deploy/modal_app.py` · `prepare_model`
✓ Benchmark de latência contra endpoint Modal com cálculo de p95 e server-timing — `deploy/benchmark.py` · `stats`
✓ Smoke test que valida distribuições de probabilidade e respostas esperadas do endpoint — `deploy/smoke.py` · `PAYLOAD`
✗ Playground local que compara três provedores em paralelo sobre a mesma entrada e calcula concordância — `nimble/playground/server.py` · `Playground.compare`
✗ Pacote extenso de curadoria de datasets de evidência e avaliação de benchmarks públicos — `nimble/datasets/evidence_curation.py` · `evidence_curation`

### bighaeil/claude-todo-mirror — descartar

- Código: 14 arquivos, 10 KB; linguagens: sh 4 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook PostToolUse que lê o payload JSON do protocolo de hooks do Claude Code pelo stdin e extrai a entrada da ferramenta TodoWrite — `scripts/render_todos.py` · `main`
✓ Renderiza checklist markdown por sessão com hierarquia por indentação (2 espaços ou 1 tab por nível) e mapeamento de status pending/in_progress/completed — `scripts/render_todos.py` · `render_session_md`
✓ Mantém um índice global (_index.md) com progresso e tarefa atual de cada sessão, ordenado por mtime — `scripts/render_todos.py` · `update_index`
✓ Pausa/retoma o espelhamento via arquivo de flag .paused dentro de .claude/todos — `scripts/pause.sh` · `todos_dir`
✓ Lança uma janela do Terminal.app via osascript, restrito a macOS (uname Darwin) — `scripts/launch-watch.sh` · `escape`
✓ Vigia os arquivos de todo a cada 10s com o comando watch, mostrando o índice e a sessão mais recente — `scripts/watch-todos.sh` · `PROJECT_DIR`
✗ Sem código Rust; só 4 scripts sh, 1 script Python e arquivos de manifesto de plugin (.claude-plugin/plugin.json, hooks/hooks.json) — `.claude-plugin/plugin.json` · `plugin.json`

### bitvecto-rs/bitvec — descartar

- Código: 292 arquivos, 100 KB; linguagens: rs 59 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa BitSlice, BitVec, BitBox e BitArray como visualizações de memória por bit com parâmetros de ordem Lsb0/Msb0 — `src/lib.rs` · `BitArray`
✓ Índice semântico de bit com validação de faixa e erro dedicado — `src/index.rs` · `BitIdx`
✓ Acesso atômico a bits via fetch_and/fetch_or sobre máscaras de seleção — `src/access.rs` · `BitAccess`
✓ Carga e gravação de inteiros em bit-slices com endianness little/big — `src/field.rs` · `BitField`
✓ Particiona a bit-slice em enclave/cabeça/corpo/cauda para acesso não-aliasado ao interior — `src/domain.rs` · `BitDomain`
✓ Tipo de guarda para mutação compartilhada segura (Cell ou atômico conforme feature) — `src/access.rs` · `BitSafeU8`
✓ Conversão de Box<[T]> em BitBox com verificação de comprimento — `src/boxed.rs` · `try_from_boxed_slice`
✓ Utilitários de comparação de tipos para despacho entre BitOrder/BitStore — `src/devel.rs` · `match_types`

### blacksmithgu/datacore — descartar

- Código: 149 arquivos, 67 KB; linguagens: ts 47 arq., tsx 13 arq., mjs 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um motor de dados reativo para vaults do Obsidian em TypeScript/Preact, sem embeddings, RAG ou memória de agente; a categoria antiga (MEMORIA_E_RAG) era um enquadramento errado.
- Já no plano: F22 (memória semântica local: embeddings ONNX 22.1, sqlite-vec 22.2, busca híbrida 22.3) já cobre o que este repo fingiria oferecer; nada dele entra no plano.

✓ Ponto de entrada é um plugin de Obsidian: classe que estende Plugin do Obsidian, registra processadores de codeblock (datacorejs/jsx/ts/tsx) e expõe a API em window.datacore — `src/main.ts` · `DatacorePlugin`
✓ API central de consulta roda sobre o App do Obsidian e delega buscas ao datastore do core, com parse de query via Parsimmon — `src/api/api.ts` · `DatacoreApi`
✓ Mecanismo de busca é query textual/ IndexQuery sobre índice de arquivos do vault, retornando SearchResult com metadados de execução — `src/api/api.ts` · `tryFullQuery`
✓ API local para codeblocks é um wrapper Preact com hooks (useState/useMemo etc.), focada em renderização de views — `src/api/local-api.tsx` · `DatacoreLocalApi`
✓ Núcleo de manipulação de dados é um array imutável com proxy dinâmico de propriedades, sem persistência própria — `src/api/data-array.ts` · `DataArrayImpl`
✓ Tratamento de erros é um tipo Result monádico genérico em TypeScript, utilitário de biblioteca e não mecanismo de memória — `src/api/result.ts` · `Result`
✓ Importação de metadados usa web workers configuráveis por número de threads e utilização de CPU (para parsear markdown do vault) — `src/settings.ts` · `Settings`
✓ Índice tipado por tipo de arquivo (markdown, canvas, YAML) para o vault do Obsidian, não um armazenamento vetorial ou de embeddings — `src/index/types/markdown.ts` · `MarkdownPage`

### blacksmithgu/obsidian-dataview — descartar

- Código: 165 arquivos, 101 KB; linguagens: ts 45 arq., tsx 5 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Índice completo do vault com sub-índices de tags, links, prefixo e cache persistido em IndexedDB, com revisão incremental — `src/data-index/index.ts` · `FullIndex`
✓ Parser de arquivos Markdown rodando em web workers para extrair metadados das páginas — `src/data-import/web-worker/import-manager.ts` · `FileImporter`
✓ Motor de consulta que executa operações where/sort/limit/group/flatten sobre linhas de dados com diagnósticos por operação — `src/query/engine.ts` · `executeCore`
✓ Linguagem de expressão própria com parser e contexto de avaliação — `src/expression/parse.ts` · `parseField`
✓ Parser da linguagem de consulta DQL exportado como API pública — `src/query/parse.ts` · `QUERY_LANGUAGE`
✓ Array de dados imutável com where/map/groupBy/distinct via Proxy para acesso dinâmico a campos — `src/api/data-array.ts` · `DataArrayImpl`
✓ Plugin do Obsidian que registra processadores de codeblock e mantém a API na janela global — `src/main.ts` · `DataviewPlugin`

### blink-new/blink-plugin — descartar

- Código: 65 arquivos, 25 KB; linguagens: ts 25 arq., mjs 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: A única ideia minimamente útil é o transform de respostas de conectores (decodificar base64 e strip de binários antes de devolver ao LLM para economizar contexto), mas isso é trivial de reimplementar e o plano já cobre ferramenta HTTP e conectores (28.7–28.9) e integridade de MCP (27A, 32.9). Não há motor de memória/RAG: as ferramentas rag/realtime/storage são só proxies REST para a nuvem do blink.
- Já no plano: 28.7, 28.8, 28.9, 27A, 27.2, 32.9

✓ Servidor MCP em TypeScript que registra ~22 módulos de ferramentas e roda via stdio com @modelcontextprotocol/sdk — `mcp/src/index.ts` · `McpServer`
✓ Cliente HTTP que autentica com Bearer token de env (BLINK_API_KEY) e só encaminha requisições para blink.new / core.blink.new — `mcp/src/lib/api.ts` · `appRequest`
✓ Transforma respostas de conectores OAuth (Gmail, GitHub, Microsoft) decodificando base64 e descartando binários para poupar contexto de LLM — `mcp/src/lib/connector-transform.ts` · `transformConnectorResponse`
✓ Ferramentas de agente apenas chamam endpoints REST do serviço Claw do blink (listar agente, segredos), sem lógica local — `mcp/src/tools/agents.ts` · `agentTools`
✓ Ferramentas de IA/áudio/vídeo apenas POSTam em rotas /api/v1/ai/* do serviço externo — `mcp/src/tools/ai.ts` · `blink_ai_text`
✓ Smoke test que sobe o binário e valida handshake initialize/tools capability — `mcp/scripts/smoke.mjs` · `spawn`
✓ Script que sincroniza blocos gerados de skills markdown servidos por blink.new, sem qualquer lógica de RAG — `scripts/sync-skill-blocks.mjs` · `fetchLive`

### bloopai/bloop — descartar

- Código: 696 arquivos, 19 KB; linguagens: tsx 297 arq., rs 121 arq., ts 63 arq., cjs 6 arq., js 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouca coisa: a ideia de sidecar embutido de índice vetorial no desktop já está coberta pelo F22 (fastembed + sqlite-vec). O resto é UI React que o cockpit Leptos do zylos não reaproveita.
- Já no plano: F19 (app desktop Tauri), F22 (memória/RAG local com embeddings ONNX e índice vetorial), 23.x (cockpit)

✓ O app desktop é Tauri e reusa o mesmo frontend React do cliente web, falando com uma API local em http://127.0.0.1:7878 — `apps/desktop/src/App.tsx` · `DeviceContextProvider`
✓ App React organizado em context providers para projeto, abas, UI e repositórios — `client/src/App.tsx` · `TabsContextProvider`
✓ Command bar com navegação por teclado e passos (repositórios, busca de arquivos, temas) — `client/src/CommandBar/index.tsx` · `CommandBarStepEnum`
✓ Projeto com abas laterais arrastáveis e estado persistente de chat e studio — `client/src/Project/index.tsx` · `ChatPersistentState`
✓ Backend Tauri com módulos próprios de config e qdrant e modelo local ONNX/GGML embutido — `apps/desktop/src-tauri/src/qdrant.rs` · `qdrant`
✓ Busca por regex/texto com resultados de código e autocompletar no painel lateral — `client/src/Project/LeftSidebar/RegexSearchPanel/index.tsx` · `AutocompleteMenu`
✗ Binários do qdrant embutidos por plataforma no desktop (sidecar de índice vetorial) — `apps/desktop/src-tauri/bin/qdrant-x86_64-pc-windows-msvc.exe` · `qdrant-x86_64-pc-windows-msvc.exe`

### bluss/matrixmultiply — descartar

- Código: 50 arquivos, 29 KB; linguagens: rs 32 arq., py 1 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 OU MIT (arquivos LICENSE-APACHE e LICENSE-MIT na árvore))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa gemm para f32/f64 e matrizes complexas com layout geral (stride arbitrário de linha e coluna) — `src/lib.rs` · `sgemm`
✓ Usa a abordagem macro/microkernel do projeto BLIS com kernels portáveis e para x86-64 e AArch64 NEON — `src/lib.rs` · `dgemm`
✓ Detecção de features de CPU em tempo de execução para escolher kernel AVX-512, AVX2/FMA, NEON ou fallback — `src/cgemm_kernel.rs` · `detect`
✓ Trait de multiply-add com variantes FMA e AVX para vetores __m256/__m256d — `src/x86/mod.rs` · `SMultiplyAdd`
✓ Empacotamento de matrizes complexas separando linhas de partes real e imaginária — `src/cgemm_common.rs` · `pack_complex`
✓ Parâmetros de cache NC/KC/MC configuráveis em tempo de compilação via variáveis de ambiente MATMUL_* — `src/archparam.rs` · `conf_env_or_default`
✓ Alocação alinhada própria com Drop para desalocar o buffer de packing — `src/aligned_alloc.rs` · `Alloc`
✓ Threading opcional (feature) para paralelizar as operações gemm — `src/lib.rs` · `threading`

### boostorg/boost — descartar

- Código: 242 arquivos, 26 KB; linguagens: sh 2 arq., py 1 arq.; licença detectada: sem arquivo de licença (modelo: Boost Software License 1.0 (LICENSE_1_0.txt presente, mas sem licença única no metadado do resumo))
- Serve ao zylos: nada
- Já no plano: não

✓ Script de bootstrap que detecta toolset, constrói o motor B2 e gera project-config.jam; não é código de biblioteca — `bootstrap.sh` · `guessed_toolset`
✓ Script de CI do CircleCI que cancela workflows redundantes via API do CircleCI — `.circleci/autocancel.sh` · `PIPE_IDS`
✓ Verificador em Python de conformidade organizacional das bibliotecas Boost (checa meta/libraries.json, test/, doc/), utilitário de infra, não de RAG — `status/boost_check_library.py` · `check_library`
✓ Árvore é quase toda documentação HTML gerada e imagens (242 arquivos, só sh e py como código) — `doc/html/accumulators.html` · `accumulators`
✗ Plataforma é C++ com build em B2/CMake e bibliotecas como submódulos (.gitmodules), sem implementação no repositório — `CMakeLists.txt` · `CMakeLists`

### boudidahilyes/carcostpro — descartar

- Código: 259 arquivos, 48 KB; linguagens: dart 59 arq., h 8 arq., swift 6 arq., cc 4 arq., cpp 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicativo Flutter de avaliação de carros com rotas de login, perfil, rascunho e avaliação; nenhuma lógica de agentes ou RAG — `lib/main.dart` · `MyApp`
✓ Banco local Drift/SQLite com DAOs de carros, critérios e avaliações para app móvel, não motor de memória semântica — `lib/core/database/local_database.dart` · `LocalDatabase`
✓ Geração de PDF de relatório de avaliação de veículo com biblioteca pdf do Dart — `lib/utils/pdf_utils.dart` · `PdfUtils`
✓ Serviço de sincronização offline-first que reenvia rascunhos de avaliação quando a rede volta — `lib/main.dart` · `_initApp`
✓ Tratamento de sessão expirada com relogin via popup — `lib/utils/session_handler.dart` · `SessionHandler`
✓ Runner Windows padrão de template Flutter (boilerplate gerado, não código de produto) — `windows/runner/main.cpp` · `wWinMain`
✓ Hash de senha para login no app, sem cofre de chaves de provedor — `lib/core/security/password_hasher.dart` · `PasswordHasher`

### bradduy/wiki-knowledge-compiler — descartar

- Código: 70 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Script bash idempotente que apenas cria a estrutura de diretórios da knowledge base (raw, wiki, .data/index etc.) com mkdir -p e .gitkeep — `scripts/init-kb.sh` · `TARGET`
✓ O script cria arquivos de índice vazios (master-index, concept-index, source-index) com cabeçalho YAML e texto marcado como '(empty — run /update-index to populate)' — `scripts/init-kb.sh` · `idx`
✓ Cria um log de atividade em Markdown (.data/log.md) documentando mudanças estruturais, sem qualquer lógica de indexação — `scripts/init-kb.sh` · `dirs`
✓ Projeto é um plugin do Claude Code com comandos/skills definidos em Markdown (skills como source-ingestion, search-strategy, retention-decay), não software executável — `skills/source-ingestion.md` · `source-ingestion`
✓ Agentes declarados como arquivos de prompt (wiki-auditor, wiki-ingestor, wiki-librarian, wiki-synthesizer), sem implementação — `agents/wiki-librarian.md` · `wiki-librarian`
✗ Estrutura de base de conhecimento é só árvore de diretórios com templates em Markdown (_template.md) e placeholders .gitkeep — `knowledge-base/concepts/_template.md` · `_template.md`

### bramses/chatgpt-md — descartar

- Código: 232 arquivos, 25 KB; linguagens: ts 83 arq., mjs 15 arq., sh 5 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Plugin do Obsidian que registra comandos de chat via classe principal do plugin, não biblioteca de RAG — `src/main.ts` · `ChatGPT_MD`
✓ Chat lê mensagens do editor, injeta mensagens de sistema e chama API de provedor, gravando a resposta no Markdown — `src/Commands/ChatHandler.ts` · `ChatHandler`
✓ Registro de provedores com URLs por frontmatter e timeouts ao buscar modelos — `src/Commands/CommandUtilities.ts` · `fetchAvailableModels`
✓ Adaptadores por provedor para múltiplos serviços de IA — `src/Services/Adapters/ProviderAdapter.ts` · `ProviderAdapter`
✓ Busca limitada ao vault do Obsidian, não índice vetorial nem RAG — `src/Services/VaultSearchService.ts` · `VaultSearchService`
✓ Chamadas de ferramentas com modal de aprovação dentro do plugin — `src/Services/Tools/ToolApprovalCoordinator.ts` · `ToolApprovalCoordinator`
✓ Migrações de configuração e credenciais no carregamento do plugin — `src/Services/SettingsMigration.ts` · `SettingsMigration`
✗ Detecção de suporte a ferramentas por modelo via whitelist gerada — `src/Services/ToolSupportDetector.ts` · `ToolSupportDetector`

### agi/semantica — indisponível

repositório inexistente ou privado

### ai/supercontext — indisponível

repositório inexistente ou privado
