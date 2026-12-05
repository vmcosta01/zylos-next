# Catálogo — lote 052

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 1 · garimpar 7 · descartar 39 · indisponível 3 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [shvmvrshny/memex](https://github.com/shvmvrshny/memex) | analisar a fundo | Código Go real com mecanismo concreto e testado que o plano ainda não cobre: mineração de memória de transcritos de sessão classificada em 9 tipos, grafo de conhecimento em SQLite e indexação de código via AST gerando fatos (chamadas/dependências) — complementa F22/F34.20, não o duplica. |
| 2 | [shipwright-ai/shipwright-brain](https://github.com/shipwright-ai/shipwright-brain) | garimpar | Código JS real e pequeno de memória em Markdown com embeddings locais e MCP; mecanismos pontuais (detecção de duplicatas na criação, back-refs sincronizados, progresso agregado por checkboxes, cache JSONL de boot em duas fases) complementam o F22, mas o núcleo (busca semântica local, MCP) já está no plano e é JS, não Rust. |
| 3 | [sindresorhus/execa](https://github.com/sindresorhus/execa) | garimpar | Biblioteca JS de execução de processos com mecânica concreta e reaproveitável de escape/invocação de comandos no Windows (algoritmo do BatBadBut, resolução de shebang, PATHEXT) que serve de referência direta para os executores do F17 e o classificador de risco de comando do 34.1, mesmo sem cobrir memória/RAG. |
| 4 | [smrf1093/avicenna](https://github.com/smrf1093/avicenna) | garimpar | Implementação real (Python) de grafo de conhecimento de código com tree-sitter, embeddings FastEmbed locais, indexação incremental e servidor MCP, com ideias aproveitáveis para o F22/F30 do zylos apesar de não ser Rust. |
| 5 | [srijs/rust-gearhash](https://github.com/srijs/rust-gearhash) | garimpar | Crate minúsculo, maduro e testado de hash rolante GEAR com SIMD — mecanismo concreto reaproveitável como bloco de chunking por conteúdo para o RAG/memória do zylos. |
| 6 | [stebalien/tempfile](https://github.com/stebalien/tempfile) | garimpar | Biblioteca madura e robusta de arquivos/diretórios temporários com cleanup garantido e segurança, útil como dependência ou padrão de implementação para os executores do F17, mas não é memória/RAG. |
| 7 | [supermemoryai/company-brain](https://github.com/supermemoryai/company-brain) | garimpar | Código real e denso de agente Slack com memória em árvore/tenant, lease de execução e writeback transacional; nada mecânico, mas a memória versionada por epoch e os container tags por usuário têm peças reaproveitáveis que o plano cobre só parcialmente. |
| 8 | [theglitchking/babel-fish](https://github.com/theglitchking/babel-fish) | garimpar | Código real (Python/JS/sh) que gera, gradua e mantém um mapa de contexto do repositório com orçamento de contexto e verificação de ponteiros — não é memória/RAG como a categoria sugere, mas o mecanismo de mapa/contexto é aproveitável. |
| 9 | [santiago-vargas-de-kruijf/claude-overkill](https://github.com/santiago-vargas-de-kruijf/claude-overkill) | descartar | Sem nenhum código real: 6 arquivos, zero bytes de código, só manifests JSON, README e um SKILL.md de plugin do Claude. |
| 10 | [sap-samples/hana-cli-claude-plugin](https://github.com/sap-samples/hana-cli-claude-plugin) | descartar | Não há nenhum código: só arquivos de configuração do plugin Claude (plugin.json, .mcp.json), README e metadados REUSE; bytes de código igual a zero e nenhum trecho de implementação. |
| 11 | [sap/open-ux-tools](https://github.com/sap/open-ux-tools) | descartar | Tooling TypeScript/VSCode do SAP Fiori (geradores, prompts ABAP, middleware); nada de memória/RAG além de um pacote que só serve arquivos de embeddings pré-gerados, sem motor de busca ou índice — irrelevante ao zylos em Rust. |
| 12 | [schemar/obsidian-tasks](https://github.com/schemar/obsidian-tasks) | descartar | Plugin de gerenciamento de tarefas em Markdown dentro do Obsidian (TypeScript), sem nenhum mecanismo de memória/RAG reaproveitável para o zylos |
| 13 | [scverse/scvi-tools](https://github.com/scverse/scvi-tools) | descartar | Biblioteca Python de modelos variacionais para genômica de célula única (PyTorch/Lightning/Ray), sem qualquer mecanismo de memória/RAG reaproveitável para agentes de IA. |
| 14 | [seehiong/ai-knowledge-assistant](https://github.com/seehiong/ai-knowledge-assistant) | descartar | Tutorial pequeno em Python (LangGraph/LangChain) que cobre RAG e orquestração sequencial já muito mais cobertos pelo plano do zylos; nada reaproveitável em Rust. |
| 15 | [servo/rust-url](https://github.com/servo/rust-url) | descartar | Biblioteca madura de parsing/serialização de URL (padrão WHATWG) com utilitários de codificação percentual e IDNA; nada de memória, RAG ou agentes, e o zylos já a usa implicitamente como dependência de ecossistema, não como código a garimpar. |
| 16 | [seunggyuyoon-rgb/git-weekly-changelog](https://github.com/seunggyuyoon-rgb/git-weekly-changelog) | descartar | Sem nenhum código real: 3 arquivos, 0 bytes de código, apenas um plugin de skill em Markdown (SKILL.md) e README — nada reaproveitável para o zylos. |
| 17 | [shandar/pwp-plugin](https://github.com/shandar/pwp-plugin) | descartar | Sem nenhum código real: são só arquivos de documentação (SKILL.md em Markdown e JSONs de plugin/marketplace do Claude), 0 bytes de código; e as âncoras de trecho anteriores não conferiram, então nem é possível citar símbolos literais do código. |
| 18 | [shanraisshan/claude-code-best-practice](https://github.com/shanraisshan/claude-code-best-practice) | descartar | Repositório de documentação/tutorial sobre boas práticas do Claude Code, sem biblioteca ou mecanismo reaproveitável em Rust; o único código real (sons de hooks em Python, estúdio de vídeo em JS) não serve ao zylos. |
| 19 | [sharooncs/claude-memory-compactor](https://github.com/sharooncs/claude-memory-compactor) | descartar | Não é código de memória/RAG: são dois scripts bash idênticos de ~2,7 KB que apenas instalam um gancho PostToolUse no Claude Code que avisa quando MEMORY.md passa de um limite de linhas |
| 20 | [shauigewhite/learning-tutor](https://github.com/shauigewhite/learning-tutor) | descartar | Plugin de Claude Code com skills em Markdown e um único hook shell de lembrete; sem código Rust ou mecanismo reaproveitável para o zylos. |
| 21 | [shawnzam/keynot](https://github.com/shawnzam/keynot) | descartar | Não há código real: o repositório é só um plugin/skill de apresentação (SKILL.md, JSONs e exemplos estáticos), sem nenhum arquivo de código e zero bytes de código, nada a ver com memória/RAG. |
| 22 | [sindresorhus/emittery](https://github.com/sindresorhus/emittery) | descartar | Emissor de eventos assíncrono em JavaScript/TypeScript genérico, sem qualquer relação com agentes de IA, RAG, gateway ou Rust; nada reaproveitável ao plano. |
| 23 | [skovalik/perception-first-design](https://github.com/skovalik/perception-first-design) | descartar | Repositório de documentação/framework de design em Markdown com um único script Python que gera índices; não há código Rust nem mecanismo de memória/RAG. |
| 24 | [snlabat/pokemon-pokedex-plugin](https://github.com/snlabat/pokemon-pokedex-plugin) | descartar | É só um plugin Claude de consulta a dados de Pokédex em JSON com um script Python de filtragem; não tem memória, RAG, embeddings nem índice vetorial — nada serve ao zylos. |
| 25 | [snu-mllab/context-memory](https://github.com/snu-mllab/context-memory) | descartar | Pesquisa acadêmica em PyTorch que comprime contexto de LLM em tokens <COMP> modificando a arquitetura do modelo (atención/LoRA treinada), não um componente de memória/RAG reaproveitável pelo stack Rust do zylos. |
| 26 | [soc/dirs-rs](https://github.com/soc/dirs-rs) | descartar | Biblioteca minúscula e madura de resolução de diretórios por plataforma (XDG/Known Folders), sem qualquer relação com memória/RAG; como dependência é trivial de adicionar e não justifica garimpo. |
| 27 | [spyfighting/learning-planner](https://github.com/spyfighting/learning-planner) | descartar | Não há código nenhum: só um plugin.json, README e um SKILL.md de prompt, sem nenhum arquivo de código executável. |
| 28 | [sqshq/sampler](https://github.com/sqshq/sampler) | descartar | Sampler é um dashboard TUI em Go para visualização de métricas de shell (runchart, sparkline, gauge); nada de memória, RAG ou agentes, e é GPL |
| 29 | [sunny-b/livechat](https://github.com/sunny-b/livechat) | descartar | Chat anônimo em pares com Socket.IO/Express, sem relação com memória/RAG nem com qualquer fase do zylos; categoria antiga estava errada. |
| 30 | [syst3mctl/usectl-plugin](https://github.com/syst3mctl/usectl-plugin) | descartar | Repositório sem nenhum código real: só 7 arquivos Markdown/JSON de plugin Claude, 0 bytes de código e sem licença. |
| 31 | [talgolan/session-continuity](https://github.com/talgolan/session-continuity) | descartar | É um plugin de hooks shell para Claude Code (continuidade de sessão via LEARNINGS/primer), sem nada de memória/RAG real e com os mecanismos de ganchos já cobertos pelo F37 do plano. |
| 32 | [teammates/teammates](https://github.com/teammates/teammates) | descartar | Sistema Java/Angular de avaliação de feedback entre colegas para ensino, sem qualquer relação com agentes de IA, memória/RAG ou infraestrutura do zylos. |
| 33 | [tencent/rapidjson](https://github.com/tencent/rapidjson) | descartar | É uma biblioteca C++ de parse/serialização JSON (header-only), sem qualquer mecanismo de memória, embeddings ou RAG; não há código aplicável ao zylos nessa categoria. |
| 34 | [tensorflow/tensorflow](https://github.com/tensorflow/tensorflow) | descartar | TensorFlow é um framework de ML em C++/Python sem qualquer mecanismo de memória/RAG reaproveitável ao zylos; o único trecho de agente (revisor de PR em Python com ADK/Gemini) é específico do GitHub e já coberto pelo F37. |
| 35 | [theglitchking/hit-em-with-the-docs](https://github.com/theglitchking/hit-em-with-the-docs) | descartar | É um sistema TypeScript de manutenção/gestão de documentação Markdown com índices, links e knowledge-base de fatos; não é memória/RAG para agentes em Rust e nada do mecanismo é reaproveitável ao plano. |
| 36 | [thejoshwolfe/yauzl](https://github.com/thejoshwolfe/yauzl) | descartar | Leitor de arquivos ZIP em JavaScript puro para Node.js, sem qualquer relação com memória/RAG ou com o plano do zylos. |
| 37 | [thejoshwolfe/yazl](https://github.com/thejoshwolfe/yazl) | descartar | Biblioteca JavaScript (Node.js) para escrever arquivos ZIP, sem qualquer relação com memória/RAG ou agentes de IA. |
| 38 | [thinkupfront/upfront](https://github.com/thinkupfront/upfront) | descartar | Plugin Claude Code em Go para trilha de auditoria de fases de definição de feature (via hook PostToolUse), não é memória/RAG e não traz mecanismo reaproveitável que o plano já não cubra melhor. |
| 39 | [thu-coai/glyph](https://github.com/thu-coai/glyph) | descartar | Projeto Python de demo/avaliação que renderiza texto em imagens PNG para um VLM de contexto longo; não é memória/RAG e não tem componente Rust nem licença. |
| 40 | [tidwall/gjson](https://github.com/tidwall/gjson) | descartar | Biblioteca Go de consulta a JSON por caminho (gjson.go), código real e maduro, mas em Go e fora da categoria MEMORIA_E_RAG — não é memória nem RAG e não pode ser reaproveitada diretamente num projeto Rust. |
| 41 | [tkaitchuck/ahash](https://github.com/tkaitchuck/ahash) | descartar | Biblioteca de hashing Rust (aHash) madura e útil como dependência, mas sem relação com memória/RAG nem mecanismo novo a assimilar; o zylos a consumiria via crates.io, não por garimpo de código. |
| 42 | [tlsfuzzer/tlsfuzzer](https://github.com/tlsfuzzer/tlsfuzzer) | descartar | Suíte de testes/fuzzing de TLS em Python, sem relação com agentes de IA, memória/RAG ou qualquer pilar do zylos; os trechos mostram infraestrutura de empacotamento e servidores auxiliares, não mecanismo reaproveitável. |
| 43 | [tmargolis/career-navigator](https://github.com/tmargolis/career-navigator) | descartar | Projeto Python de prompts/skills para carreira com um servidor MCP de transcrição de áudio; não é Rust e não tem nada de memória/RAG real |
| 44 | [tokio-rs/mio](https://github.com/tokio-rs/mio) | descartar | Mio é uma biblioteca de I/O não bloqueante e multiplexação de eventos (epoll/kqueue/IOCP/WASI), sem qualquer relação com memória ou RAG, categoria em que foi triado. |
| 45 | [tokio-rs/slab](https://github.com/tokio-rs/slab) | descartar | slab é uma estrutura de dados genérica de armazenamento pré-alocado, sem qualquer relação com memória/RAG de agentes; o plano já cobre memória (F22, 34.20) e isso não adiciona mecanismo novo |
| 46 | [tokio-rs/tokio](https://github.com/tokio-rs/tokio) | descartar | Tokio é um runtime assíncrono genérico para Rust (tasks, I/O, sync, codec); não tem nada de memória, embeddings ou RAG, e o zylos já o usa como dependência de base, não como código a assimilar. |
| 47 | [tongyi-zhiwen/qwenlong-cprs](https://github.com/tongyi-zhiwen/qwenlong-cprs) | descartar | É um serviço Python/PyTorch específico para um modelo Qwen2 treinado com cabeça BIO de compressão/extração de palavras-chave, sem licença e sem relação direta com a stack Rust do zylos. |
| 48 | [shrestha/token-efficiency-lex](https://github.com/shrestha/token-efficiency-lex) | indisponível | repositório inexistente ou privado |
| 49 | [smart-ai-memory/attune-lite](https://github.com/smart-ai-memory/attune-lite) | indisponível | repositório inexistente ou privado |
| 50 | [sourabh-garg-tech/obsidian](https://github.com/sourabh-garg-tech/obsidian) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### shvmvrshny/memex — analisar a fundo

- Código: 129 arquivos, 23 KB; linguagens: go 22 arq., tsx 8 arq., ts 6 arq., sh 2 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: O classificador de memória em tipos e o minerador de transcritos podem alimentar a memória em três camadas (34.20) e o curador de memória/skills (32.6) com um enfoque determinístico que o F22 não cobre. O grafo de fatos de código via AST e a ideia de expiração de fatos podem inspirar a inteligência de código (37.18) e a memória semântica (F22). Os hooks de sessão são equivalentes ao que os itens 37.3 e 34.12 já planejam.
- Já no plano: F22 cobre embeddings/índice vetorial/busca híbrida; 34.20 cobre memória em três camadas; 32.6 cobre curador de memória; 37.18 cobre inteligência de código via LSP — mas classificação tipada de memórias, mineração de transcritos e grafo de fatos de código com expiração não aparecem no índice

✓ Servidor HTTP com rotas de memória (salvar, buscar, similar, expandir, pin) sobre Qdrant+Ollama — `internal/server.go` · `RunServe`
✓ Classificador determinístico de memórias em 9 tipos (decision, preference, discovery, procedure...) por regex com score de confiança e desambiguação problema→descoberta — `internal/classifier.go` · `Classifier`
✓ Indexador de código extrai fatos estruturais do AST Go: função contida, chamadas resolvidas/não resolvidas, dependência de pacote, teste-de — `internal/code_indexer.go` · `CodeIndexer`
✓ Grafo de conhecimento persistido em SQLite com rotas de consulta, estatísticas, arquitetura e expiração de fatos — `internal/server.go` · `NewKnowledgeGraph`
✓ Minerador de transcritos de sessão em JSONL com fixtures de teste (decisão, descoberta, loop de debug, procedimento) — `internal/mine_cmd.go` · `RunMine`
✓ Servidor MCP embutido no binário (comando mcp) expondo as ferramentas de memória — `cmd/memex/main.go` · `RunMCP`
✓ Resumo de checkpoint em formato compacto ('caveman') a partir de eventos de rastro, com contagem de uso de ferramentas — `internal/distill.go` · `Distill`
✓ Hooks de sessão Claude Code (session-start, pre/post-tool-use) integrando memória no laço do agente — `internal/hook.go` · `RunHook`

### shipwright-ai/shipwright-brain — garimpar

- Código: 41 arquivos, 81 KB; linguagens: js 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias a garimpar para o F22/F27A: verificação de duplicatas por similaridade de embedding na criação de memórias, back-refs bidirecionais sincronizados nos arquivos, progresso agregado de checklists entre memórias aninhadas, e cache JSONL com boot em duas fases (restauração rápida + verificação em segundo plano) para o arranque do MCP. O motor em si (embeddings ONNX, busca híbrida) já é superado pelo que o F22 planeja em Rust.
- Já no plano: F22 (22.1-22.8: embeddings ONNX locais, índice vetorial, busca híbrida, memória do agente), 27.5 (recursos MCP de coleções de documentos) e 34.20 (memória em camadas) cobrem o núcleo; os mecanismos de duplicata/back-refs/progresso agregado/cache de boot não estão explicitamente no plano.

✓ Memórias são pastas com memory.md + frontmatter (gray-matter), indexadas em cache em memória restaurado de cache JSONL no disco para inicialização rápida do MCP, com verificação de staleness em segundo plano — `src/core.js` · `loadDiskCache`
✓ Embeddings locais com @xenova/transformers (all-MiniLM-L6-v2, 384 dims), CoreML no macOS e CPU em outros, com similaridade de cosseno implementada à mão — `src/embeddings.js` · `cosineSimilarity`
✓ Fila assíncrona de embedding que não bloqueia a carga de entradas e persiste o cache após cada computação — `src/core.js` · `processEmbeddingQueue`
✓ Na criação de memória via MCP, busca similares por embedding e bloqueia com aviso de duplicatas (>=90%) exigindo confirm_create para forçar, além de adicionar relacionadas como refs automaticamente — `src/mcp.js` · `create_memory`
✓ Referências derivadas de links Markdown no conteúdo são unidas às do frontmatter e sincronizadas como back-refs escritos nos arquivos alvo (diff de refs ao reprocessar) — `src/core.js` · `diffRefs`
✓ Progresso agregado de checkboxes (- [x]/- [ ]) por memória e recursivamente pela cadeia de pais, com status not-started/in-progress/done — `src/core.js` · `computeAggregateProgress`
✓ Servidor MCP com recurso dinâmico brain://overview (kinds, tags, contagens) e ferramentas create/browse/search com filtros por tags, status e agente — `src/mcp.js` · `registerResource`
✓ Servidor HTTP com API JSON (/api/browse, /api/search, /api/memory) e UI embutida que serve anexos e busca em tempo real — `src/http.js` · `parseQuery`

### sindresorhus/execa — garimpar

- Código: 686 arquivos, 26 KB; linguagens: ts 129 arq., js 111 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria como referência de implementação para o executor de comandos do F17 no Windows: o algoritmo de escapeArgument (mitigação do BatBadBut/CVE-2024-24576), a resolução de shebang e o tratamento de PATHEXT podem ser traduzidos para o nativo_windows.rs e informar o classificador de risco do 34.1. A estrutura de validação de opções com erros acionáveis também é um bom padrão para as ferramentas do zylos.
- Já no plano: Parcialmente: F17 (17.10 sandbox nativo no Windows, 17.1-17.9 executores) e 34.1 (classificador de risco de comando por raio de explosão) cobrem execução segura de comandos, mas nenhum item cita explicitamente o problema de escape de cmd.exe/batch (BatBadBut).

✓ Cada comando é montado por uma factory que cria variantes execa/execaSync/execaNode/$ a partir da mesma criação — `index.js` · `createExeca`
✓ No Windows, resolve o arquivo via PATH/PATHEXT, lê shebang dos primeiros 150 bytes para achar o interpretador e roda tudo via cmd.exe com /e:on /v:off, rejeitando CR/LF para evitar injeção de comando — `lib/arguments/command-file.js` · `resolveWithShebang`
✓ Implementa o mesmo algoritmo de escape de argumentos do Rust std (append_bat_arg) que corrigiu o CVE-2024-24576: dobra contrabarras antes de aspas, duplica aspas e neutraliza % com %%cd:~,% — `lib/arguments/command-file.js` · `escapeArgument`
✓ Gera a linha de comando exibida, escapando caracteres de controle e ANSI, e cita argumentos de forma dependente da plataforma (aspas duplas no Windows, aspas simples POSIX) — `lib/arguments/escape.js` · `joinCommand`
✓ Normaliza e valida a opção cwd com mensagens de erro distintas para caminho inexistente e caminho que não é diretório — `lib/arguments/cwd.js` · `normalizeCwd`
✓ Valida a opção encoding contra um conjunto canônico com apelidos (utf-8, ucs2, binary) e sugere a grafia correta no erro — `lib/arguments/encoding-option.js` · `validateEncoding`
✓ Valida descritores de arquivo nomeados (stdin/stdout/stderr/all/fd3) ao conectar streams entre subprocessos, guardando opções por subprocesso num WeakMap — `lib/arguments/fd-options.js` · `getFromStream`
✓ Verificação de tipos das opções públicas em TypeScript (test-d) cobrindo stdio, ipc, transforms e resultados — `test-d/stdio/option/pipe.test-d.ts` · `stdio`

### smrf1093/avicenna — garimpar

- Código: 73 arquivos, 36 KB; linguagens: py 38 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A indexação incremental com hash de arquivos (espelha o item 22.8 de reindexação) e a divulgação progressiva de resultados são diretamente aproveitáveis para o F22 (memória/RAG). O padrão de skills com frontmatter, prioridade e resolução de conflitos por fonte serve de referência para o 37.12. O grafo de dependências de código por tree-sitter é uma referência para o F30/F38 (codegraph), mas tudo em Python — seria reimplementação em Rust, não reaproveito direto de código.
- Já no plano: 22.1, 22.3, 22.8 (RAG/memória), 37.12 (skills), F30/F38 (codegraph); não cobre o grafo de dependências de código como tal

✓ Indexa repositórios de forma incremental com hash de arquivos e estado persistido, retornando contagem de arquivos novos/alterados/deletados e entidades — `src/avicenna/indexer/repository_indexer.py` · `index_repository`
✓ Faz busca semântica de skills com embeddings FastEmbed e similaridade de cosseno, mais boosts heurísticos de trigger e framework — `src/avicenna/advisor/matcher.py` · `SkillMatcher`
✓ Executa código com SQLite em modo WAL como grafo por repositório e LanceDB como banco vetorial, criados sob demanda por repo_id — `src/avicenna/graph/engines.py` · `get_engines`
✓ Servidor MCP com transporte stdio ou HTTP expõe ferramentas de busca de código, símbolos e dependências — `src/avicenna/server/mcp_server.py` · `run_server`
✓ Sistema de skills com frontmatter YAML validado, descoberta em três níveis (builtin, usuário, projeto) e resolução de conflitos por prioridade — `src/avicenna/advisor/registry.py` · `SkillRegistry`
✓ CLI que indexa, registra servidor MCP no ~/.claude.json e mede economia de tokens com relatório diário — `src/avicenna/cli.py` · `main`
✓ Divulgação progressiva nas respostas: só o resultado primário inclui o corpo completo da skill, os demais trazem apenas metadados — `src/avicenna/advisor/formatter.py` · `format_advise_response`
✗ Parser multi-linguagem baseado em tree-sitter com consultas específicas por linguagem (Python, TypeScript, JavaScript) — `src/avicenna/parser/tree_sitter_parser.py` · `tree_sitter_parser`

### srijs/rust-gearhash — garimpar

- Código: 24 arquivos, 28 KB; linguagens: rs 12 arq.; licença detectada: sem arquivo de licença (modelo: MIT OU Apache-2.0 (LICENSE-MIT e LICENSE-APACHE no repositório; sem campo de licença visível no Cargo.toml do resumo))
- Serve ao zylos: O F22 (memória semântica local) faz fatiamento 'por estrutura'; o gearhash permitiria adicionar fatiamento por conteúdo (FastCDC) no zylos-rag, fatiando documentos de tamanho variável de forma determinística e muito rápida, também útil para dedupe/diff de documentos na memória. É uma dependência pequena e sem engrenagem de agente, então entra como utilitário do F22.4, não como fase nova.
- Já no plano: F22 (22.4 fatiamento melhor) cobre o ponto de uso; nada cita chunking por conteúdo/FastCDC explicitamente

✓ Implementa o hash GEAR rolante para chunking definido por conteúdo, indicado como bloco de construção do FastCDC; API expõe Hasher com next_match que encontra fronteiras de chunk por máscara — `src/lib.rs` · `Hasher`
✓ Despacha automaticamente entre AVX2, SSE4.2 e NEON conforme detecção de CPU em tempo de execução, caindo para implementação escalar — `src/simd.rs` · `next_match`
✓ Versão AVX2 processa em chunks de 1024 bytes com 4 faixas paralelas, usando _mm256_slli_epi64/_mm256_add_epi64 e comparando hash & mask com movemask para achar o limite mais cedo — `src/simd/avx2.rs` · `next_match`
✓ Versão NEON desdobra 4 bytes por iteração com vetores de hashes parciais e testa todas as lanes com vtstq_u64 antes de cair para o caminho escalar — `src/simd/neon.rs` · `next_match`
✓ Tabela de hash é um array estático de 256 u64 (DEFAULT_TABLE), estado do hasher é um u64 acumulado com shift+wrapping_add — `src/table.rs` · `DEFAULT_TABLE`
✓ Testes de propriedade com quickcheck garantem que as versões SIMD concordam com a escalar em hash e offset — `src/simd.rs` · `agrees_with_scalar`
✓ Alvos de fuzz dedicados para cada backend SIMD (avx2, neon, sse42) — `fuzz/fuzz_targets/avx2.rs` · `fuzz_target`
✗ Licença dupla Apache-2.0/MIT presente nos arquivos LICENSE-APACHE e LICENSE-MIT — `Cargo.toml` · `next_match`

### stebalien/tempfile — garimpar

- Código: 34 arquivos, 93 KB; linguagens: rs 14 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença MIT OU Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE na raiz))
- Serve ao zylos: Como dependência direta (crate tempfile) para materializar payloads e workspaces efêmeros dos executores de código do F17 e do sandbox (arquivos de entrada/saída do item 17.9), evitando reimplementar lógica frágil de cleanup. Também serve como referência de robustez (retries, re-seed de RNG, erro com caminho) para os crates de arquivos/egress.
- Já no plano: não

✓ Criação de arquivos temporários sem nome que o SO remove ao fechar o último handle, não dependendo de destructors Rust — `src/file/mod.rs` · `tempfile`
✓ Persistência atômica de arquivo temporário em caminho final, com variante que falha se o destino já existe — `src/file/mod.rs` · `TempPath`
✓ Diretório temporário com deletação recursiva automática no drop — `src/dir/mod.rs` · `TempDir`
✓ Arquivo em memória que rola para disco ao atingir max_size — `src/spooled.rs` · `SpooledTempFile`
✓ Geração de nomes aleatórios com re-seed de entropia do sistema após 3 falhas, mitigando ataques de predição de nome — `src/util.rs` · `create_helper`
✓ Permite sobrescrever uma única vez o diretório temporário padrão do programa — `src/env.rs` · `override_temp_dir`
✓ Builder com prefixo/sufixo, permissões e flag disable_cleanup para customizar temporários — `src/lib.rs` · `Builder`
✓ Config de qualidade com cargo deny para auditoria de dependências — `deny.toml` · `deny`

### supermemoryai/company-brain — garimpar

- Código: 423 arquivos, 34 KB; linguagens: ts 308 arq., tsx 46 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O padrão de lease com TTL/owner/heartbeat e roubo forçado de lease órfã serve de referência para o 26.5 (réplicas) e o 21.x (SOAR). A memória em árvore com epoch de reset, container tags por usuário e barreira de leitura por escopo informa o F22 e o 35.6 (barreira de vazamento entre projetos). A mecânica de beats com pisos de repetição e cancelamento de agendamentos duplicados é útil para os check-ins proativos do 35.5 e o 32.7.
- Já no plano: F22 (memória semântica), 35.6 (barreira de vazamento), 34.20 (memória em três camadas), 26.5 (lease de execução), 35.5 e 32.7 (check-ins/agenda proativa)

✓ Escrita de memória com epoch de reset esperado: se o epoch mudou no meio da escrita, o documento recém-gravado é apagado e a escrita é descartada, evitando memória obsoleta após reset da organização — `src/brain/memory/index.ts` · `writeMemory`
✓ Writeback de memórias do Slack mapeia documentos em caminhos de nó de árvore (pickNodePaths/upsertBrainMemoryNode) e dispara divisão assíncrona do nó (maybeSplitNode) após gravar — `src/brain/memory/index.ts` · `writeMemories`
✓ Lease de execução com TTL, heartbeat e owner token em tabela SQL para impedir duas gatilhos de rodar a mesma org ao mesmo tempo; renova entre jobs, e force rouba lease órfã de run morto — `src/brain/auto-research/run.ts` · `acquireAutoResearchLease`
✓ Motor de jornada com beats/gradões (rungs), guardrails de supressão com pisos de repetição (rate_limited, paused) e rearme cancelando ticks pendentes duplicados antes de agendar o próximo — `src/brain/journey/engine.ts` · `runJourneyTick`
✓ Rota de grafo de memória filtra entradas por container tags permitidos (cérebro compartilhado da equipe + container privado do usuário) no servidor, impedindo vazamento entre colegas — `src/routes/graph.ts` · `brainGraphRoutes`
✓ Camada de banco sobre D1/Drizzle sem transação real: comentário documenta que D1 rejeita BEGIN/COMMIT e todo caller converge para upserts ou claim token, com batch() para atomicidade — `src/db/index.ts` · `withTransaction`
✓ Configuração de brain com camada Effect que injeta VectorDBService apontando para o cliente de memória, e modelo rápido (fastModel) separado para chamadas de triagem dentro do turno — `src/config/index.ts` · `makeAppLayer`
✓ Normalização de tags antes da escrita: canonicaliza tags propostas contra as já registradas no container e bloqueia a escrita se nenhuma tag válida sobrar — `src/brain/memory/index.ts` · `isSuccessfulMemoryWrite`

### theglitchking/babel-fish — garimpar

- Código: 163 arquivos, 153 KB; linguagens: py 10 arq., sh 7 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As ideias do mapa de projeto gerado por AST (19 seções, checksums incrementais, redação de segredos, graduador ponderado) e do checador de orçamento/ponteiros do contexto auto-carregado poderiam inspirar um builder de contexto do zylos e o documento ZYLOS.md do F37.2 — mas o código é Python/sh para o Claude Code, não portável diretamente para Rust.
- Já no plano: Parcialmente: F37.2 (ZYLOS.md/AGENTS.md hierárquico), F37.12 (skills com carregamento progressivo) e F33 trilha B/34.4 (portão do assimilador) cobrem parte; não há item para gerador de mapa de contexto com orçamento verificado.

✓ Script de 81 KB que introspeciona a árvore do repo (rotas Python via AST, arquivos vigiados, import chains) e escreve um mapa em 19 seções sob .claude/project-map/sections, com redação de segredos por regex antes de gravar — `.claude/project-map/generate.py` · `PythonRouteParser`
✓ Verificação de orçamento do contexto auto-carregado (CLAUDE.md + .claude/rules) com limite de 150k do harness, validação de que cada ponteiro '→ `path.md`' aponta para arquivo existente e checagem de formato '- ALWAYS\|NEVER … → doc' — `.claude/project-map/context-check.py` · `unresolved`
✓ Graduador ponderado de 0-100 em 7 categorias (completude de seções 25%, acurácia de vocabulário 20%, segurança de segredos como falha dura -25 por vazamento) que produz relatório e código de saída — `.claude/project-map/grader.py` · `GradeResult`
✓ Regeneração incremental por checksum SHA-256 dos arquivos vigiados (mtime) e docs por caminho apenas, pulando gravação quando nada mudou; a listagem usa 'git ls-files' com fallback os.walk podando IGNORE_DIRS — `.claude/project-map/generate.py` · `compute_checksum`
✓ Mineração de vocabulário de sessões passadas do Claude Code rodando destacada no SessionStart, com cursor de transcripts, nunca bloqueando ou falhando a sessão — `hooks/session-start.js` · `mineVocabulary`
✓ Instalador que detecta stack, roda generate.py com até 3 iterações de nota (limiar 90%), renderiza skill e 12 arquivos de regras de templates e instala hook pre-commit que regenera o mapa — `.claude/install.sh` · `_render_rule_once`
✓ Verificação estrutural opcional de que arquivos ficam onde um manifest .claude/structure.toml manda, com --detect e --bootstrap que nunca sobrescreve — `.claude/project-map/structure-check.py` · `structure-check`
✓ Distribuição como plugin do Claude Code e CLI npm (init/dry-run/regen/grade) com verificação de checksum SHA-256 do instalador baixado por curl\|bash — `bin/babel-fish.js` · `requireBash`

### santiago-vargas-de-kruijf/claude-overkill — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. Não há mecanismo, função ou estrutura em código; é só empacotamento de skill/documento para o Claude.
- Já no plano: não

✗ Árvore inteira tem 6 arquivos, nenhum com código (nenhuma linguagem com bytes de código) — `README.md` · `(nenhum símbolo; nenhum código no repositório)`
✗ É um pacote de plugin do Claude (manifesto de marketplace), não uma biblioteca ou serviço — `.claude-plugin/marketplace.json` · `(manifesto JSON, sem símbolos)`
✗ Conteúdo principal é um único arquivo de skill em Markdown — `plugins/overkill/skills/overkill/SKILL.md` · `(markdown, sem símbolos)`
✗ Manifesto de plugin dentro de plugins/overkill, apenas metadados — `plugins/overkill/.claude-plugin/plugin.json` · `(manifesto JSON, sem símbolos)`
✗ Documentação de privacidade, sem código — `PRIVACY.md` · `(markdown, sem símbolos)`
✗ Licença MIT presente, mas nada de implementação para reaproveitar — `LICENSE` · `(texto legal, sem símbolos)`

### sap-samples/hana-cli-claude-plugin — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: Apache-2.0 (LICENSES/Apache-2.0.txt))
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore tem 6 arquivos, todos configuração/documentação, sem nenhum arquivo de código — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de servidor MCP declarada apenas como JSON, sem implementação — `.mcp.json` · `.mcp.json`
✗ Licença Apache-2.0 presente como texto, mas sem arquivo de licença raiz segundo o resumo — `LICENSES/Apache-2.0.txt` · `Apache-2.0`
✗ Metadados de conformidade REUSE, sem lógica — `REUSE.toml` · `REUSE.toml`
✗ Nenhum trecho de código central encontrado no resumo (seção vazia) — `README.md` · `README.md`

### sap/open-ux-tools — descartar

- Código: 9839 arquivos, 11 KB; linguagens: ts 1951 arq., tsx 222 arq., mjs 203 arq., js 115 arq., cjs 24 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote de embeddings é só acesso a arquivos de dados estáticos: retorna caminhos e checa se o diretório existe, sem indexação, busca ou inferência — `packages/fiori-docs-embeddings/index.js` · `getEmbeddingsPath`
✓ Pacote de prompts para deploy ABAP baseado em inquirer, com estado global de respostas — `packages/abap-deploy-config-inquirer/src/index.ts` · `getPrompts`
✓ Escritor de configuração de deploy ABAP que manipula ui5.yaml via mem-fs-editor — `packages/abap-deploy-config-writer/src/index.ts` · `generate`
✓ Tooling de adaptação de aplicativos ADP com escritores e geradores de mudanças — `packages/adp-tooling/src/index.ts` · `generateChange`
✓ Extensão axios para serviços OData ABAP, incluindo autenticação e proxy — `packages/axios-extension/src/index.ts` · `isAxiosError`
✓ Middleware de proxy para backends locais e de destino — `packages/backend-proxy-middleware/src/index.ts` · `createProxy`
✓ Escritor de configurações de app Fiori (smart links, ESLint, navegação, variantes) — `packages/app-config-writer/src/index.ts` · `generateSmartLinksConfig`
✓ Habilidades de agente (SKILL.md) para geração de adaptação e suporte MCP a building blocks, mas são apenas documentação/referências, não código executável — `.agents/skills/mcp-add-bb-support/SKILL.md` · `wire-into-mcp-server`

### schemar/obsidian-tasks — descartar

- Código: 1877 arquivos, 717 KB; linguagens: ts 213 arq., js 39 arq., svelte 7 arq., mjs 6 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Plugin do Obsidian que gerencia tarefas em checkboxes de arquivos Markdown, com cache de tarefas via metadataCache do Obsidian — `src/main.ts` · `TasksPlugin`
✓ Cache lê tarefas do vault do Obsidian (vault, metadataCache, workspace), sem embeddings nem índice vetorial — `src/main.ts` · `Cache`
✓ Interface de consulta de tarefas por API pública que retorna tarefas filtradas, sem busca semântica — `src/Api/index.ts` · `queryTasks`
✓ Serializador de tarefas analisa/escreve a linha de texto de uma tarefa (datas, prioridade, recorrência), formato de campo tipado — `src/TaskSerializer/index.ts` · `TaskSerializer`
✓ Sistema de sugestões no editor com informações de exibição/inserção, é autocomplete de sintaxe de tarefa, não recuperação de conhecimento — `src/Suggestor/index.ts` · `SuggestInfo`
✓ Registro de statuses de tarefa customizáveis aplicados ao registry — `src/main.ts` · `StatusRegistry`
✓ Grande parte do repositório é documentação e vaults de exemplo, com plugins de terceiros empacotados dentro de contributing/ e docs/ — `contributing/.obsidian/plugins/cmdr/main.js` · `PluginSettingTab`

### scverse/scvi-tools — descartar

- Código: 564 arquivos, 54 KB; linguagens: py 249 arq.; licença detectada: BSD (modelo: BSD)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca de modelos variacionais para single-cell com módulos de dados, dataloaders e distribuições PyTorch, sem nada de RAG ou memória de agentes — `src/scvi/__init__.py` · `scvi_logger`
✓ Gerenciador de configuração global da biblioteca (seed, batch_size, verbosity), específico de treinamento de modelos — `src/scvi/_settings.py` · `ScviConfig`
✓ Varredura de hiperparâmetros com Ray Tune para treinar modelos Lightning, domínio bioinformática — `src/scvi/autotune/_tune.py` · `run_autotune`
✓ Experimento de autotune com callbacks de métricas de benchmark biológico (scib-metrics) — `src/scvi/autotune/_experiment.py` · `ScibTuneReportCheckpointCallback`
✓ Registro de chaves de tensores do anndata (X, batch, labels), estrutura interna do dataset — `src/scvi/_constants.py` · `REGISTRY_KEYS`
✓ Pipeline de análise de datasets genômicos embutidos (download e setup de dados 10x, PBMC etc.) — `src/scvi/data/_download.py` · `_download`
✓ Modelos externos de biologia integrados (CelAssign, DRVI, MRVI), todos treinamento de modelos neurais — `src/scvi/external/cellassign/_model.py` · `_model`

### seehiong/ai-knowledge-assistant — descartar

- Código: 7 arquivos, 15 KB; linguagens: py 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: F22 (22.1–22.8 memória/RAG local, embeddings ONNX, busca híbrida, avaliação) e F31/F27 cobrem orquestração multiagente muito além disso

✓ Pipeline LangGraph de 4 nós sequenciais (retriever → researcher → writer → critic) compilado em StateGraph — `main.py` · `workflow.add_edge`
✓ RAG via busca de similaridade em vetorstore Chroma com embeddings Ollama — `main.py` · `vectorstore.similarity_search`
✓ Ingestão de documentos PDF/TXT/MD com divisão de 1000/200 caracteres e adição ao vetorstore — `processor.py` · `RecursiveCharacterTextSplitter`
✓ API FastAPI com /query, /status e servidor de UI estática — `api.py` · `query_knowledge_base`
✓ Chamadas LLM por interpolação de prompt para analisar, redigir e revisar sem qualquer governança, egress ou isolamento — `main.py` · `critic_agent`
✓ Código real e funcional (Python), mas é um tutorial de 3 arquivos sem testes, sem CLI, sem daemon — `main.py` · `chain`
✓ Metadados de documentos processados com fonte, tipo e data — `processor.py` · `process_directory`

### servo/rust-url — descartar

- Código: 79 arquivos, 160 KB; linguagens: rs 21 arq., py 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT e Apache-2.0 (LICENSE-MIT e LICENSE-APACHE na raiz e em cada subcrate))
- Serve ao zylos: Nada diretamente: é infraestrutura padrão de URL que o gateway, o rastreador e a ferramenta http já obtêm via crates.io; não há mecanismo novo de memória/RAG a assimilar. No máximo usar `percent_encoding`/`url` como dependência em egress e http.requisitar (F28).
- Já no plano: não

✓ Implementa o processamento de URLs `data:` conforme o Fetch Standard, com decodificação em streaming do corpo — `data-url/src/lib.rs` · `DataUrl::process`
✓ Implementa IDNA/UTS #46 (domínio para ASCII/Punycode) com detecção de erros — `idna/src/lib.rs` · `domain_to_ascii_cow`
✓ Codificação e decodificação percentual com conjuntos configuráveis de ASCII — `percent_encoding/src/lib.rs` · `utf8_percent_encode`
✓ Parser completo da URL Standard com componentes, joins relativos e opções (base_url, callback de SyntaxViolation) — `url/src/lib.rs` · `Url::parse`
✗ Decodificador base64 tolerante (forgiving) da Infra Standard com streaming por feed/finish — `data-url/src/forgiving_base64.rs` · `Decoder::feed`
✗ Parser e serializer de `application/x-www-form-urlencoded` — `form_urlencoded/src/lib.rs` · `Serializer::append_pair`
✗ Crate dividido em subcrates (url, idna, percent_encoding, form_urlencoded, data-url), com testes WPT e fuzz targets — `url/fuzz/fuzz_targets/fuzz-url.rs` · `fuzz_url`

### seunggyuyoon-rgb/git-weekly-changelog — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem qualquer arquivo de código-fonte; linguagens por bytes de código retornam 'nenhuma' e o resumo indica 'nenhum arquivo de código encontrado' — `README.md` · `SKILL.md`
✓ O único conteúdo é uma skill de Claude em Markdown, não um mecanismo de memória/RAG — `skills/git-weekly-changelog/SKILL.md` · `git-weekly-changelog`
✓ Sem arquivo de licença no repositório — `README.md` · `SKILL.md`
✗ A árvore tem só 3 arquivos, todos configuração/documentação, nenhum .rs, .py, .ts ou similar — `.claude-plugin/plugin.json` · `plugin`
✗ Categoria antiga MEMORIA_E_RAG não se sustenta: nada no trecho implementa embeddings, índice vetorial ou busca semântica — `skills/git-weekly-changelog/SKILL.md` · `SKILL.md`

### shandar/pwp-plugin — descartar

- Código: 16 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um plugin de skills em Markdown para o Claude, não uma biblioteca executável — `.claude-plugin/plugin.json` · `plugin`
✓ Contém manifesto de marketplace do Claude, estrutura própria de distribuição de skills, não de crates Rust — `.claude-plugin/marketplace.json` · `marketplace`
✗ A árvore tem 16 arquivos e nenhuma linguagem com bytes de código (0 KB) — `.` · `nenhum`
✗ As 'skills' são arquivos de documentação de processo (design de API, revisão de código, auditoria de segurança, bootstrap), sem lógica implementada — `skills/pwp-security-audit/SKILL.md` · `SKILL.md`
✗ Não há trechos de código central ('nenhum arquivo de código encontrado'), impedindo a citação de símbolos literais — `.` · `nenhum`
✗ Licença MIT declarada, sem relevance técnica adicional — `LICENSE` · `LICENSE`

### shanraisshan/claude-code-best-practice — descartar

- Código: 465 arquivos, 41 KB; linguagens: py 2 arq., cjs 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada como código. A taxonomia dos 30 eventos de hook pode inspirar nominalmente os ganchos do item 37.3, mas isso é documentação, não implementação.
- Já no plano: não

✓ Handler de hooks do Claude Code que apenas toca arquivos de som para 30 eventos de hook, mapeando evento para pasta de áudio — `.claude/hooks/scripts/hooks.py` · `HOOK_SOUND_MAP`
✓ Verificação de configuração com fallback hooks-config.local.json -> hooks-config.json para desabilitar hooks e logging — `.claude/hooks/scripts/hooks.py` · `is_hook_disabled`
✓ Handler equivalente para o Codex CLI com 8 hooks, que também grava log JSONL de eventos — `.codex/hooks/scripts/hooks.py` · `log_hook_data`
✓ Parser de argumentos dos hooks do Codex que lê JSON do stdin e devolve (event_type, input_data) — `.codex/hooks/scripts/hooks.py` · `parse_args`
✓ Motor de renderização de vídeo narrado (TTS Kokoro local + Playwright + ffmpeg) para produzir MP4 com legendas — `video-studio/engine/build.cjs` · `readScript`
✓ Geração de fala por frase com cache por tag de voz/velocidade/texto, usando modelo ONNX Kokoro-82M local — `video-studio/engine/tts.mjs` · `KokoroTTS`
✗ Conteúdo principal do repositório são Markdowns de prática (comandos, skills, subagentes, memória) e SKILL.md de exemplo, não código de memória/RAG — `best-practice/claude-memory.md` · `claude-memory.md`
✗ Memória de agente de exemplo é apenas Markdown estático, sem mecanismo de embedding ou busca — `.claude/agent-memory/weather-agent/MEMORY.md` · `MEMORY.md`

### sharooncs/claude-memory-compactor — descartar

- Código: 7 arquivos, 5 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de instalação que injeta um gancho PostToolUse no settings.json do Claude Code, disparado em Write\|Edit — `scripts/install.sh` · `HOOK_ENTRY`
✓ O gancho extrai file_path do JSON de entrada via python embutido e só age se o caminho cair em um diretório memory/ — `scripts/install.sh` · `HOOK_CMD`
✓ Conta as linhas de MEMORY.md com wc -l e, acima do limite configurável (padrão 30), emite additionalContext pedindo para compactar (mover conteúdo para arquivos de tópico, manter índice-tabela) — `scripts/install.sh` · `THRESHOLD`
✓ Faz merge idempotente no JSON das configurações, detectando instalação prévia pela string 'MEMORY.md' no comando — `scripts/install.sh` · `ALREADY_INSTALLED`
✓ O mesmo script duplicado no diretório de skill, confirmando que o único código real do repositório é este instalador — `skills/memory-compactor/scripts/install.sh` · `install.sh`
✗ O resto do repositório é só documentação/metadados (SKILL.md, plugin.json, LICENSE), sem qualquer implementação de compação — `skills/memory-compactor/SKILL.md` · `SKILL.md`

### shauigewhite/learning-tutor — descartar

- Código: 14 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook de pós-sessão deriva um slug do projeto a partir do diretório atual para localizar a memória de aprendizado — `hooks/scripts/check-learning-update.sh` · `PROJECT_SLUG`
✓ Verifica se existe marcador de sessão ativa e encerra sem aviso caso não haja — `hooks/scripts/check-learning-update.sh` · `MARKER`
✓ Compara a data de modificação do arquivo de plano de aprendizado com a data de hoje e emite aviso se não foi atualizado — `hooks/scripts/check-learning-update.sh` · `PLAN_FILE`
✓ Faz a mesma checagem de atualização diária para o arquivo de progresso do domínio — `hooks/scripts/check-learning-update.sh` · `PROGRESS_FILE`
✓ Acumula avisos e imprime um lembrete único ao fim da sessão — `hooks/scripts/check-learning-update.sh` · `warnings`

### shawnzam/keynot — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório com 14 arquivos e nenhum byte de código em nenhuma linguagem; os 'trechos dos arquivos centrais' vêm vazios — `README.md` · `(nenhum símbolo — arquivo sem código)`
✗ Estrutura de plugin do Claude (marketplace e plugin manifest), não biblioteca ou serviço — `.claude-plugin/plugin.json` · `(manifesto JSON, sem símbolos)`
✗ Skill de geração de apresentações (pptx/pdf) definida só em Markdown — `skills/keynot/SKILL.md` · `(sem código, apenas documento)`
✗ Exemplos são artefatos finais (HTML/PDF/PPTX) e um script Python de demonstração, não um motor de memória/RAG — `examples/keynot-for-zombies-pptx.py` · `(script de exemplo isolado)`
✗ Configuração para o Codex, reforçando que é um pacote de instruções para agentes, não código reutilizável — `.codex/config.toml` · `(config TOML, sem símbolos)`
✗ Licença MIT presente, mas irrelevante dado que não há implementação — `LICENSE` · `(texto legal, sem símbolos)`

### sindresorhus/emittery — descartar

- Código: 21 arquivos, 45 KB; linguagens: js 1 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Classe de emissor de eventos com listeners em Map, eventos meta listenerAdded/listenerRemoved e mixin estático — `index.js` · `Emittery`
✓ Iterador assíncrono de eventos com abort via AbortSignal e descarte (Symbol.asyncDispose) — `index.js` · `iterator`
✓ Bufferização de eventos para assinantes via producers com fila — `index.js` · `enqueueProducers`
✓ Mixin que instala propriedade e métodos do emissor no protótipo de outra classe — `index.js` · `mixin`
✓ Ciclo de vida init/deinit por evento chamado ao primeiro assinante — `index.js` · `callInitFn`
✓ Supressão de enfileiramento de eventos durante reentrada — `index.js` · `withSuppressedEnqueue`
✓ Testes de tipo estrito para eventos tipados, once, onAny e iteradores — `index.test-d.ts` · `expectTypeOf`

### skovalik/perception-first-design — descartar

- Código: 84 arquivos, 4 KB; linguagens: py 1 arq.; licença detectada: LICENSE: Attribution-ShareAlike 4.0 International  (modelo: CC BY-SA 4.0 (Attribution-ShareAlike 4.0 International))
- Serve ao zylos: nada
- Já no plano: não

✓ O único código executável do repositório é um script Python que gera arquivos de índice (_index.md e _search.json) a partir do frontmatter YAML de arquivos Markdown de aprendizados — `scripts/gen-pfd-index.py` · `parse_atom`
✓ O script varre recursivamente skills/pfd/references/learnings glob de Markdown e extrai campos obrigatórios id, title, layer e date do frontmatter — `scripts/gen-pfd-index.py` · `collect_atoms`
✓ A saída legível agrupa os aprendizados por camadas fixas (L0 a L4, meta, cross) ordenados por data decrescente — `scripts/gen-pfd-index.py` · `render_index_md`
✓ A saída para máquina é apenas um array JSON plano com metadados dos átomos, sem busca vetorial ou semântica — `scripts/gen-pfd-index.py` · `render_search_json`
✗ O conteúdo do projeto é corpus estático de heurísticas e regras de design (YAML e Markdown), não código de memória de agente — `corpus/heuristics/universal/l2-rules.yaml` · `LAYER_NAMES`
✗ É empacotado como plugin/skill para Claude (marketplace.json e SKILL.md), não como biblioteca ou serviço — `.claude-plugin/plugin.json` · `main`

### snlabat/pokemon-pokedex-plugin — descartar

- Código: 10 arquivos, 17 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Carrega e busca dados estáticos de Pokémon de arquivos JSON empacotados, sem banco nem índice — `skills/pokemon-pokedex/scripts/search_pokemon.py` · `load_data`
✓ Busca por nome, número, tipo, geração, cor, habitat e espécie sobre listas em memória — `skills/pokemon-pokedex/scripts/search_pokemon.py` · `search_by_name`
✓ Cruzamento de dados extras por número da Pokédex (habilidades, stats, lendário) — `skills/pokemon-pokedex/scripts/search_pokemon.py` · `get_extra`
✓ Filtro por BST e por lendário/mítico/pseudo-lendário — `skills/pokemon-pokedex/scripts/search_pokemon.py` · `filter_by_bst`
✓ Cálculo de efetividade combinada de tipos duplos a partir de tabela estática — `skills/pokemon-pokedex/scripts/search_pokemon.py` · `dual_type_lookup`
✓ Busca de golpes com filtros de tipo, categoria e poder — `skills/pokemon-pokedex/scripts/search_pokemon.py` · `search_moves`
✓ Estrutura de plugin/skill do Claude Code com manifestos e referências, não uma biblioteca Rust — `skills/pokemon-pokedex/SKILL.md` · `SKILL.md`

### snu-mllab/context-memory — descartar

- Código: 80 arquivos, 65 KB; linguagens: py 48 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada como código direto: requer fine-tuning de adapters por modelo e alteração da arquitetura de atenção, incompatível com o gateway de modelos pluggable do zylos (F22 usa embeddings ONNX + sqlite-vec). No máximo, a ideia de compressão de contexto serve de referência conceitual para o item 35.8 (contexto em 3 camadas).
- Já no plano: não (F22 cobre memória semântica local com RAG/ONNX/sqlite-vec; 34.20/35.8 cobrem memória em camadas — nada disso precisa deste repo)

✓ Compressão de contexto treinada como adaptador LoRA com embeddings separados para tokens <COMP>, escolhida por tipo de modelo (T5, Llama, Mistral) — `src/model.py` · `get_conditional_lora`
✓ Implementações de arquitetura de modelo alteradas para compressão recursiva de memória em attention types concat_recur/merge_recur — `src/arch/ccm_llama.py` · `LlamaForCausalLM_CCM`
✓ Modo de inferência streaming que comprime janelas de KV-cache em tokens de memória fixos (window_size/comp_size) — `src/test_stream.py` · `compression`
✓ Loop interativo de chat que mantém memória comprimida entre turnos via past_key_values — `src/test_interact.py` · `generate_and_compress`
✓ Motor de execução é wrapper de treinamento HuggingFace/Hydra com wandb, não um serviço de memória — `src/arguments.py` · `CompressionTrainingArguments`
✓ Pipeline depende de datasets acadêmicos (MetaICL, SODA, LaMP, RedPajama) e GPU CUDA — `run.py` · `run`
✓ Teste de compressão recursiva extrai KV dos tokens <COMP> do past_key_values para formar a memória — `src/test_case.py` · `test_generation`

### soc/dirs-rs — descartar

- Código: 11 arquivos, 23 KB; linguagens: rs 5 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE presentes, sem campo no Cargo.toml resumido))
- Serve ao zylos: Só como dependência comum para padronizar onde o gateway/daemon/desktop guardam dados e configuração (tópico do item 18.1, `ZYLOS_DADOS`), inclusive no Windows em primeiro lugar. Não é memória nem RAG; não há mecanismo a garimpar além de chamar as funções.
- Já no plano: 18.1 e 18.2 já tratam do diretório de dados único; nada no plano cita esta biblioteca

✓ Expõe 18 funções públicas que devolvem caminhos de configuração, cache e dados por plataforma, delegando a um módulo `sys` escolhido por `cfg` de alvo — `src/lib.rs` · `home_dir`
✓ No Linux resolve os diretórios pelas variáveis XDG com fallback para `$HOME/.config`, `$HOME/.local/share` etc., validando caminho absoluto — `src/lin.rs` · `config_dir`
✓ No Windows usa Known Folders do sistema (profile, RoamingAppData, LocalAppData) via `dirs_sys` — `src/win.rs` · `data_local_dir`
✓ No macOS deriva tudo de `$HOME/Library/...` e devolve `None` para runtime/state/executable — `src/mac.rs` · `preference_dir`
✓ O alvo wasm32 é só um stub que retorna `None` para todas as funções, apenas para compilar — `src/wasm.rs` · `audio_dir`
✓ Diferencia `data_dir` (roaming) de `data_local_dir` (local) e expõe `state_dir` e `runtime_dir` para dados transitórios — `src/lib.rs` · `runtime_dir`

### spyfighting/learning-planner — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. Não há mecanismo implementável: é apenas documentação/prompt de planejamento de estudos, sem código Rust ou de qualquer outra linguagem.
- Já no plano: não

✓ A árvore tem 5 arquivos e nenhuma linguagem de código (0 bytes de código) — `README.md` · `learning-planner`
✓ Licença MIT presente — `LICENSE` · `MIT`
✗ O repositório é um plugin do Claude empacotado como skill, não uma biblioteca ou ferramenta — `.claude-plugin/plugin.json` · `plugin`
✗ Conteúdo do skill é instrução de prompt, não lógica executável — `skills/learning-planner/SKILL.md` · `SKILL`
✗ Arquivos centrais sem trecho de código algum (nenhum arquivo de código encontrado) — `.gitignore` · `gitignore`

### sqshq/sampler — descartar

- Código: 58 arquivos, 63 KB; linguagens: go 42 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Amostragem de dados roda em goroutines com rate em ms por componente — `main.go` · `data.NewSampler`
✓ Reprodutor de áudio opcional que toca um beep MP3 embutido; falha de som não impede a subida — `asset/player.go` · `NewAudioPlayer`
✓ Arquivo de áudio e fontes ASCII embutidos no binário via go-bindata gerado — `asset/bindata.go` · `bindataRead`
✓ Triggers avaliam dados amostrados e disparam alertas com título, texto e cor — `component/alert.go` · `RenderAlert`
✗ Compõe a interface com componentes termui (runchart, sparkline, barchart, gauge) iniciados como Samplers com taxa de amostragem — `main.go` · `Starter.startAll`
✗ Menu interativo de mover/redimensionar componentes no terminal — `component/menu.go` · `Menu.Choose`
✗ Leitura de dados incluiPTY no Windows (execução de comando via pty) para coletar métricas — `data/int_pty_windows.go` · `int_pty_windows`

### sunny-b/livechat — descartar

- Código: 45 arquivos, 6 KB; linguagens: js 4 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com Socket.IO que cria um ChatApp e serve views Jade — `app.js` · `ChatApp`
✓ Emparelhamento de usuários via lista de espera: procura complemento, adiciona ou emite 'waiting' — `modules/chatapp.js` · `findPair`
✓ Salto para novo par registra o par antigo como exceção e reemparelha — `modules/chatapp.js` · `handleHop`
✓ Usuário mantém conjunto de exceções e verifica compatibilidade antes de conectar — `modules/user.js` · `canConnectTo`
✓ Lista de espera percorre a lista para achar par compatível — `modules/waitlist.js` · `findComplement`
✓ Reencaminhamento de mensagens de digitação e bate-papo apenas para o par atual — `modules/chatapp.js` · `addMessage`
✓ Remoção do usuário da lista de espera e aviso ao par ao desconectar — `modules/chatapp.js` · `dropUser`
✓ Implantação via SSH reiniciando container Docker com auth básico no staging — `ci/scripts/deploy.sh` · `docker run`

### syst3mctl/usectl-plugin — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém apenas plugin.json, .mcp.json, README e comandos em Markdown, nenhum arquivo de código — `.claude-plugin/plugin.json` · `plugin`
✓ Configuração de servidores MCP para plugin Claude Code, não implementação — `.mcp.json` · `mcpServers`
✓ Comando de deploy é só documento de instruções, sem lógica executável — `commands/deploy.md` · `deploy`
✓ Comando de logs é só documento de instruções — `commands/logs.md` · `logs`
✓ Comando de status é só documento de instruções — `commands/status.md` · `status`
✓ Skill de deploy é definida apenas em Markdown, sem código que a implemente — `skills/usectl-deploy/SKILL.md` · `usectl-deploy`
✓ Sem bytes de código em nenhuma linguagem e sem arquivo de licença (0 KB) — `README.md` · `usectl`

### talgolan/session-continuity — descartar

- Código: 185 arquivos, 25 KB; linguagens: sh 37 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As ideias de portas determinísticas de comando (bloquear git destrutivo e cp/mv/rm ambíguo no laço do agente) e de superfície de lições por regex poderiam inspirar o F14/F37, mas o código é shell acoplado ao formato de hooks do Claude Code — nada aproveitável diretamente em Rust.
- Já no plano: F37 37.3 (ganchos do laço do agente antes/depois de ferramenta) e 34.1 (classificador de risco de comando); F14 cobre o laço de governança

✓ Porta de conteúdo no commit que bloqueia planos que citam 'backend(s)' sem nomear ao menos dois backends concretos (docker, podman etc.), com escape 'Backend-parity: N/A' — `hooks/backend-parity-gate.sh` · `backend_parity_check`
✓ Driver de processo único que agrupa oito portas de commit, aquecendo cache memoizado de arquivos staged antes de rodar cada gate na mesma ordem do hooks.json — `hooks/commit-gate-multiplexer.sh` · `gate_scan_staged`
✓ Porta bloqueante que nega cp/mv/rm 'nus' em chamadas Bash (travam com alias -i não interativo), com escape SESSION_CONTINUITY_SKIP_CP_MV_RM_GATE=1 — `hooks/cp-mv-rm-gate.sh` · `cmrg_offending_segment`
✓ Porta que nega git reset --hard / checkout / restore descartando mudanças não commitadas quando a árvore está suja — `hooks/dirty-tree-gate.sh` · `dtg_is_destructive`
✓ Gancho não bloqueante (PreToolUse allow) que injeta lembretes de LEARNINGS.md cujas entradas têm 'Trigger: <tool> /<regex>/' antes da ação rodar — `hooks/learnings-surface.sh` · `entries`
✓ Porta de commit que exige 'Mechanism: <causa>' ao chamar falha de 'flaky/transient', tanto na mensagem de commit quanto em LEARNINGS.md — `hooks/flaky-gate.sh` · `flaky_check_message`
✓ Porta que bloqueia prompts que mandam o modelo calcular duração por época, contar 'no olho' ou comparar valores manualmente, empurrando a matemática para scripts — `hooks/derived-value-gate.sh` · `derived_value_check`

### teammates/teammates — descartar

- Código: 2384 arquivos, 15 KB; linguagens: java 659 arq., ts 449 arq., js 13 arq., mjs 1 arq., sh 1 arq.; licença detectada: LGPL (modelo: LGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Frontend Angular com roteamento por papéis (student/instructor/admin/maintainer) e guarda por chave de sessão, nada de cockpit de agentes — `src/web/app/app.routes.ts` · `SessionKeyGuard`
✓ Componente raiz apenas bootstrap Angular com tooltip, sem lógica de modelos ou gateway — `src/web/main.ts` · `bootstrapApplication`
✓ Lógica de permissões de instrutor como datatransfer Java, sem equivalente ao modelo de tenants/ferramentas do zylos — `src/main/java/teammates/common/datatransfer/InstructorPrivileges.java` · `InstructorPrivileges`
✓ Testes E2E Selenium apenas de páginas de feedback, sem mecanismo reutilizável de agentes — `src/e2e/java/teammates/e2e/cases/BaseE2ETestCase.java` · `BaseE2ETestCase`
✓ Chaves de sessão e decisões de acesso como tipos Java de domínio educacional, não protocolo de agentes (ACP/MCP/A2A) — `src/main/java/teammates/common/datatransfer/SessionKeyAccessDecision.java` · `SessionKeyAccessDecision`
✗ Aplicação web monolítica Java no App Engine com filas e Docker apenas para deploy, sem agentes ou IA — `src/main/appengine/app.template.yaml` · `app.template.yaml`

### tencent/rapidjson — descartar

- Código: 313 arquivos, 203 KB; linguagens: h 38 arq., js 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. O zylos é Rust e já usa serde; nada daqui toca memória semântica, RAG, embeddings ou índice vetorial (F22 cobre isso com fastembed/sqlite-vec).
- Já no plano: não

✓ Implementa alocadores de memória para o parser e o DOM, incluindo pool de chunks e wrapper do malloc do C — `include/rapidjson/allocators.h` · `MemoryPoolAllocator`
✓ Define o DOM de JSON com valores genéricos, membros e iteradores de acesso aleatório — `include/rapidjson/document.h` · `GenericValue`
✓ Fornece wrappers de stream de arquivo para leitura e escrita de JSON via fread/fwrite — `include/rapidjson/filereadstream.h` · `FileReadStream`
✓ Implementa codificações UTF-8/16/32 com validação de UTF-8 por DFA e detecção de BOM — `include/rapidjson/encodings.h` · `UTF8`
✓ Detecta automaticamente a codificação do stream de entrada (BOM ou padrão RFC 4627) — `include/rapidjson/encodedstream.h` · `AutoUTFInputStream`
✓ Conta linha e coluna do stream para relatar erros de parse — `include/rapidjson/cursorstreamwrapper.h` · `CursorStreamWrapper`
✓ Inclui suporte a JSON Schema, ponteiros JSON e testes unitários/perf próprios — `include/rapidjson/schema.h` · `SchemaValidator`

### tensorflow/tensorflow — descartar

- Código: 38856 arquivos, 149 KB; linguagens: cc 4841 arq., h 3731 arq., py 1544 arq., sh 175 arq., java 102 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de grafo DAG de computação com nós, arestas e classes de operação (Switch, Merge, While etc.), núcleo do framework ML, nada ligado a memória/RAG — `tensorflow/core/graph/graph.h` · `class Node`
✓ Implementação do grafo com tabela de classes de nó por tipo de operação e atualização de propriedades tipadas — `tensorflow/core/graph/graph.cc` · `GetNodeClassForOp`
✓ Binding Go do C API do TensorFlow para construir/importar grafos de computação — `tensorflow/go/graph.go` · `NewGraph`
✓ Agente de revisão de PRs em Python que consulta GraphQL do GitHub, classifica o PR e publica review com comentários inline — `pr_review_agent/agent/agent.py` · `submit_pr_code_review`
✓ Orquestrador do agente de revisão com pool de modelos Gemini e fallback por erro de API (404/429/5xx) — `pr_review_agent/agent/main.py` · `is_fallback_eligible_error`
✓ CLI em Go que gera código de funções para ops do TensorFlow a partir de arquivos api_def pbtxt — `tensorflow/go/genop/main.go` · `main`
✗ API C experimental de filesystem modular com plugins GCS/POSIX/Windows, infraestrutura de I/O do framework — `tensorflow/c/experimental/filesystem/modular_filesystem.h` · `modular_filesystem`

### theglitchking/hit-em-with-the-docs — descartar

- Código: 540 arquivos, 142 KB; linguagens: ts 104 arq., js 4 arq., mjs 3 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em TypeScript com comandos init, maintain, index e graph que gerencia uma árvore .documentation — `src/cli/index.ts` · `program`
✓ Orquestrador de manutenção que roda sincronização de metadados, regeneração de índices, checagem de links e auditoria, calculando um health_score — `src/core/maintain/orchestrator.ts` · `run_maintenance`
✓ Gerador determinístico de facts/INDEX.md que agrupa fatos por tags e nível de confiança (high/medium/low/hypothesis) — `src/generators/facts-index.ts` · `write_facts_index`
✓ Índice de incidentes ordenado por data com severidade e status de resolução — `src/generators/incidents-index.ts` · `render_incidents_index`
✓ Gerador de INDEX.md raiz e por domínio a partir de definições de domínio — `src/generators/index-generator.ts` · `generate_root_index`
✓ GitHub Action com comandos init/maintain/metadata-sync/link-check/audit/discover e falha por limiar de health score — `src/action/index.ts` · `run_action`
✓ Inventário de superfícies de código (rotas HTTP, jobs, flags de CLI) com detectores e mascaramento de valores sensíveis nos nomes — `src/core/coverage/surfaces/index.ts` · `detect_surfaces`
✓ Verificação de integridade dos domínios documentais (pastas, INDEX.md e REGISTRY.md ausentes) — `src/core/maintain/orchestrator.ts` · `check_domain_health`

### thejoshwolfe/yauzl — descartar

- Código: 104 arquivos, 51 KB; linguagens: js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Abrir arquivos ZIP por caminho, fd, buffer ou leitor de acesso aleatório, com opções como lazyEntries e validateEntrySizes — `index.js` · `open`
✓ Busca reversa da assinatura do End of Central Directory (0x06054b50) e suporte a ZIP64 (0x07064b50 e 0x06064b50) — `index.js` · `fromRandomAccessReader`
✓ Classe central que emite entradas como EventEmitter e controla autoClose/lazyEntries/decodeStrings — `index.js` · `ZipFile`
✓ Validação de nomes de entrada (proteção contra path traversal) exposta publicamente — `index.js` · `validateFileName`
✓ Implementação própria de CRC-32 com tabela Int32Array, usando zlib.crc32 se disponível — `crc32.js` · `crc32`
✓ Fatiamento de fd e de buffer com leitura serializada (pend.max = 1) e contagem de referências para fechar o fd — `fd-slicer.js` · `FdSlicer`
✓ Classe de entrada de ZIP com cabeçalho local e metadados — `index.js` · `Entry`
✗ Conjunto extenso de zips de teste de falha e sucesso (zip64, criptografia, unicode, truncamento) — `test/test.js` · `test.js`

### thejoshwolfe/yazl — descartar

- Código: 9 arquivos, 32 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cria arquivos ZIP via stream com entradas de arquivo, buffer, stream e diretório vazio — `index.js` · `ZipFile`
✓ Adiciona arquivos reais ao ZIP lendo do disco e calculando tamanho e mtime via fs.stat — `index.js` · `addFile`
✓ Adiciona conteúdo de buffer com CRC32 e compressão deflateRaw — `index.js` · `addBuffer`
✓ Adiciona entrada de stream com abertura preguiçosa via callback — `index.js` · `addReadStreamLazy`
✓ Calcula o tamanho total antecipado do ZIP, incluindo formato ZIP64 quando necessário — `index.js` · `calculateTotalSize`
✓ Escreve o registro de fim do diretório central com suporte ZIP64 — `index.js` · `getEndOfCentralDirectoryRecord`
✓ Bombeia as entradas em ordem, escrevendo cabeçalho local, dados e diretório central no outputStream — `index.js` · `pumpEntries`

### thinkupfront/upfront — descartar

- Código: 119 arquivos, 41 KB; linguagens: go 6 arq., sh 4 arq., ps1 1 arq., mjs 1 arq., ts 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não (o equivalente no zylos já existe e é mais ambicioso: livro de evidências e rastro do F14 14.4-14.6, ganchos do laço do agente 37.3)

✓ CLI em Go com subcomandos que processa eventos de hook do Claude Code vindos do stdin e grava em fila JSONL local — `cmd/upfront/main.go` · `cmdHook`
✓ Extrai eventos apenas de invocações da skill 'feature', parseando '### Thinking Record:' por regex — `internal/hook/handler.go` · `ExtractEvents`
✓ Fila JSONL com append O_APPEND + fsync, lock de flush via O_EXCL, drain atômico por rename e recuperação de crash via .flushing — `internal/queue/queue.go` · `Flush`
✓ Schema de evento de auditoria com session_id, project_id (hash SHA-256 do git remote), fase e resumo do raciocínio — `internal/format/event.go` · `Event`
✓ Instalador que registra hook PostToolUse no settings.json do Claude Code e instala plugin no cache — `cmd/upfront/update.go` · `installPlugin`
✓ A maior parte do repositório é documentação Markdown de skills/commands do plugin, sem lógica executável — `plugin/skills/feature/SKILL.md` · `feature`
✗ Envio best-effort dos eventos a endpoint remoto via POST HTTP com cabeçalho de autorização configurável — `internal/remote/sender.go` · `Sender.Send`

### thu-coai/glyph — descartar

- Código: 39 arquivos, 69 KB; linguagens: py 15 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório)
- Serve ao zylos: nada
- Já no plano: não

✓ Renderiza texto em PDF e depois em imagens PNG por páginas, com fontes, margens, cores e recorte adaptativo, dependendo de reportlab e pdf2image — `scripts/word2png_function.py` · `text_to_images`
✓ Serviço Gradio que converte texto em imagens, codifica em base64 e envia ao modelo Glyph via API OpenAI-compatível em streaming — `demo/inference_pipeline_gradio_flow_en.py` · `vlm_inference_stream`
✓ Compara respostas do modelo de texto (Qwen3-8B) contra o pipeline imagem para medir a razão de tokens — `demo/inference_pipeline_gradio_flow_en.py` · `generate_and_ask`
✓ Cliente VLM autônomo que envia imagens base64 a um endpoint /v1/chat/completions e retorna o conteúdo da resposta — `scripts/vlm_inference.py` · `vlm_inference`
✓ Pipeline de inferência que só usa o caminho Glyph (texto→imagem→VLM), com separação de raciocínio e resposta — `demo/inference_pipeline_gradio_flow_en_only_glyph.py` · `encode_image_with_max_pixels`
✓ Prepara datasets do LongBench adicionando unique_id e configuração de renderização por idioma para os benchmarks — `evaluation/longbench/scripts/add_uid_jsonl.py` · `main`
✓ Limpa previsões removendo blocos <think> e tags de modelo antes das métricas de avaliação — `evaluation/longbench/scripts/clear_pred.py` · `extract_answer_from_text`

### tidwall/gjson — descartar

- Código: 10 arquivos, 77 KB; linguagens: go 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Busca de valores em strings JSON por caminho, retornando Result com tipo e índice do trecho bruto — `gjson.go` · `Get`
✓ Tipo Result com Type, Raw, Str, Num, Index e Indexes (posições de casamentos com '#') — `gjson.go` · `Result`
✓ Parser que não valida JSON e não causa pânico em entrada inválida; documenta que se deve usar Valid antes em fontes não confiáveis — `gjson.go` · `Parse`
✓ Conversões de Result para bool, int64, uint64 e float64 com fallback ao texto bruto — `gjson.go` · `Int`
✓ Iteração de objetos e arrays via callback com chave e valor — `gjson.go` · `ForEach`
✓ Detecção de objeto/array por inspeção do primeiro caractere do bruto — `gjson.go` · `IsObject`
✓ Função interna que extrai o valor completo respeitando aninhamento e strings escapadas — `gjson.go` · `squash`
✗ Testes cobrindo o comportamento do pacote — `gjson_test.go` · `gjson_test.go`

### tkaitchuck/ahash — descartar

- Código: 47 arquivos, 39 KB; linguagens: rs 17 arq., py 2 arq., sh 1 arq., cpp 1 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT/Apache-2.0 (LICENSE-APACHE e LICENSE-MIT presentes))
- Serve ao zylos: Nada diretamente: é um hasher genérico, não memória/RAG. No máximo serviria como dependência de desempenho em HashMaps internos (ex.: índices do zylos-rag), o que é uma troca de crate, não assimilação de código.
- Já no plano: não

✓ Implementa um Hasher chaveado que usa instruções AES de hardware quando disponíveis e cai para um algoritmo alternativo (fallback_hash) sem elas — `src/lib.rs` · `AHasher`
✓ Núcleo do hasher com AES: estado de 3 valores u128 (echo, sum, chain) atualizado por aesenc/aesdec em caminhos de 8/16/128 bytes e oito lanes para entradas longas — `src/aes_hash.rs` · `hash_in_long`
✓ Fornece RandomState com várias formas de semente (new, with_seed, with_seeds, with_fixed_keys) e aliases AHashMap/AHashSet sobre std e hashbrown — `src/lib.rs` · `RandomState`
✓ Conversão zero-copy entre tipos primitivos e bytes via macro convert! e leitura de slices (read_u128x2, read_last_u64) usada no caminho quente do hash — `src/convert.rs` · `ReadFromSlice`
✓ Técnicas de especialização (min_specialization) para caminho fixo de um único valor, com finish dedicado — `src/aes_hash.rs` · `fixed_finish`
✓ Testes de qualidade de hash e não-pânico garantem que hashes com chaves iguais não colidem nem retornam 0 — `src/lib.rs` · `test_non_zero`
✓ Suporta no_std com alocador alternativo (wee_alloc), validado por binário dedicado — `no_std_test/src/main.rs` · `main`
✓ Ferramentas próprias de benchmark e comparação com SMHasher, inclusive bindings C (ahash64) — `smhasher/ahash-cbindings/src/lib.rs` · `ahash64`

### tlsfuzzer/tlsfuzzer — descartar

- Código: 550 arquivos, 6 KB; linguagens: py 367 arq., java 1 arq.; licença detectada: LGPL (modelo: GPLv2 (cabeçalho do setup.py; metadados indicam LGPL))
- Serve ao zylos: nada
- Já no plano: não

✓ Projeto é um pacote Python de suíte de testes e fuzzer de TLS, com extras opcionais para análise estatística (matplotlib, numpy, pandas, scipy) e extração de pacotes — `setup.py` · `setup`
✓ Script auxiliar em Java que sobe um servidor HTTPS simples na porta 4433 para testes, com keystore JKS e SSLContext — `3rd-party-scripts/SimpleHTTPSServer.java` · `SimpleHTTPSServer`
✓ Handler do servidor HTTPS de teste responde sempre 'This is the response' com cabeçalho CORS liberado — `3rd-party-scripts/SimpleHTTPSServer.java` · `MyHandler`
✓ Stub de entry-point que importa dinamicamente os scripts de teste do diretório tlsfuzzer/_apps pelo nome do arquivo — `scripts/_stub.py` · `cli_app_module`
✓ Não há código Rust nem componentes de agente, gateway, memória, RAG ou orquestração na árvore — `setup.py` · `packages`
✗ Árvore dominada por ~370 arquivos Python, quase todos scripts de teste de protocolo TLS específicos (bleichenbacher, lucky13, tls13 etc.), e não biblioteca de serviço — `scripts/test-bleichenbacher-timing-marvin.py` · `main`

### tmargolis/career-navigator — descartar

- Código: 79 arquivos, 45 KB; linguagens: py 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP local de transcrição em lote com seleção automática de backend mlx-whisper (Apple Silicon) ou faster-whisper (CPU), via FastMCP/stdio — `mcp-transcribe/server/main.py` · `_detect_backend`
✓ Ferramenta MCP transcribe_file escreve transcrição e segmentos em JSON no disco e retorna payload com duração, velocidade e contagem de segmentos — `mcp-transcribe/server/main.py` · `transcribe_file`
✓ Ferramenta MCP backend_info relata plataforma, presença de ffmpeg/ffprobe e backend ativo para diagnóstico — `mcp-transcribe/server/main.py` · `backend_info`
✓ Instalador que valida pré-requisitos (uv, ffmpeg, config do Claude Desktop), faz backup e registra o servidor MCP por stdio — `mcp-transcribe/install_transcribe_mcp.py` · `main`
✓ CLI standalone de transcrição que carrega vocabulário local gitignored e injeta nomes próprios no initial_prompt do Whisper — `mcp-transcribe/cli/transcribe.py` · `load_vocabulary`
✓ Script que gera linha do tempo HTML autônoma (vanilla JS/SVG) a partir de tracker.json de candidaturas — `scripts/build_timeline.py` · `glyph_for`
✗ Grande volume de skills em Markdown (prompts para Claude), não código executável — `skills/pipeline-status/SKILL.md` · `n/a`

### tokio-rs/mio — descartar

- Código: 89 arquivos, 35 KB; linguagens: rs 61 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É infraestrutura de polling de I/O que o tokio já abstrai; o zylos não precisa escrever seletores próprios nem faz parte dos objetivos do plano (nenhum item lida com multiplexação de sockets em nível de SO).
- Já no plano: não

✓ Biblioteca de I/O não bloqueante focada em notificação de eventos do SO, sem qualquer código de embeddings, índice vetorial ou memória — `src/lib.rs` · `Poll`
✓ Expõe primitivas de rede não bloqueantes: TCP, UDP e sockets de domínio Unix — `src/net/mod.rs` · `UdpSocket`
✓ Define o tipo de evento de prontidão e a coleção de eventos devolvidos pelo poll — `src/event/mod.rs` · `Events`
✓ Seletores específicos por SO escolhidos por cfg: epoll no Linux, kqueue no BSD/macOS, event ports no Solaris, poll(2) para plataformas sem suporte — `src/sys/unix/mod.rs` · `syscall`
✓ Implementação de selector sobre WASI poll_oneoff com assinaturas de leitura/escrita e timeout por clock monotônico — `src/sys/wasip1/mod.rs` · `Selector`
✓ Implementação vazia ('shell') que entra em pânico se compilada sem a feature os-poll — `src/sys/shell/mod.rs` · `os_required`
✓ Suporte a Windows via módulo dedicado (afd, iocp, named_pipe visíveis na árvore) — `src/sys/mod.rs` · `Selector`

### tokio-rs/slab — descartar

- Código: 13 arquivos, 51 KB; linguagens: rs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente; seria apenas uma dependência opcional de baixo nível (já amplamente usada no ecossistema tokio) para pools de identificadores, não um mecanismo de memória/RAG. O plano F22 usa embeddings ONNX + sqlite-vec/FTS5, que não têm relação com isso.
- Já no plano: não

✓ Crate no_std que oferece armazenamento pré-alocado para um tipo uniforme, retornando chave usize ao inserir — `src/lib.rs` · `Slab`
✓ Slots internos são Vec de enum Occupied/Vacant com lista ligada de vagos mantida no campo next — `src/lib.rs` · `Entry`
✓ API de entrada vaga que permite construir o valor já com a chave atribuída — `src/lib.rs` · `VacantEntry`
✓ Acesso mutável simultâneo a múltiplos índices com erro tipado — `src/lib.rs` · `GetDisjointMutError`
✓ Construção de slab a partir de pares (chave, valor), reconstruindo a lista de vagos quando quebrada — `src/builder.rs` · `Builder`
✓ Serialização serde do slab como mapa chave-valor — `src/serde.rs` · `SlabVisitor`
✗ Testes cobrem o comportamento da coleção e a serde — `tests/slab.rs` · `tests`

### tokio-rs/tokio — descartar

- Código: 892 arquivos, 67 KB; linguagens: rs 485 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Runtime assíncrono com scheduler current-thread e multi-thread, configurado por Builder — `tokio/src/lib.rs` · `Builder`
✓ Macro de atributo que expande para criação do runtime em funções main/test — `tokio-macros/src/lib.rs` · `main`
✓ Utilitários de Stream com adaptadores (map, filter, merge, timeout etc.) — `tokio-stream/src/lib.rs` · `StreamExt`
✓ Camada de codec que transforma AsyncRead/AsyncWrite em Stream/Sink de frames com Decoder e Encoder — `tokio-util/src/codec/mod.rs` · `Decoder`
✓ Helpers de IO incluindo ponte entre I/O assíncrono e síncrono — `tokio-util/src/io/mod.rs` · `SyncIoBridge`
✓ Trait unificadora de listeners TCP/Unix para aceitar conexões — `tokio-util/src/net/mod.rs` · `Listener`
✓ Primitivas de sincronização (oneshot, mpsc, watch, broadcast, Mutex) documentadas no núcleo — `tokio/src/lib.rs` · `Mutex`
✓ Utilitário de teste que roda future em runtime current-thread — `tokio-test/src/lib.rs` · `block_on`

### tongyi-zhiwen/qwenlong-cprs — descartar

- Código: 25 arquivos, 57 KB; linguagens: py 11 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (o dataset.py menciona MIT da Microsoft em comentário, mas o repositório não tem LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor FastAPI que recebe mensagens e retorna palavras-chave extraídas por classificação BIO de tokens — `src/api_utils/run_api.py` · `qwen_long_compress_server`
✓ Fatiamento de contexto longo em janelas de tokens com offset_mapping por chunk — `src/api_utils/dataset.py` · `build_request_samples`
✓ Correção heurística de sequência de rótulos B/I/E/O para delimitar trechos — `src/api_utils/run_api.py` · `correct_tag_pred`
✓ Extração de trechos previstos a partir dos rótulos e offsets de caracteres — `src/api_utils/run_api.py` · `get_pred_set_bi`
✓ Modelo Qwen2 modificado com atenção bidirecional a partir de um índice de camada (BiLLM) — `src/qwen_long_cprs/modeling_qwen2.py` · `Qwen2Model`
✓ Perda focal para treinar o cabeçalho de classificação de tokens — `src/qwen_long_cprs/model_utils/focal_loss.py` · `FocalLoss`
✓ Configuração mínima só com variável de ambiente do índice BiLLM — `src/qwen_long_cprs/config.py` · `BiLLM_START_INDEX`

### shrestha/token-efficiency-lex — indisponível

repositório inexistente ou privado

### smart-ai-memory/attune-lite — indisponível

repositório inexistente ou privado

### sourabh-garg-tech/obsidian — indisponível

repositório inexistente ou privado
