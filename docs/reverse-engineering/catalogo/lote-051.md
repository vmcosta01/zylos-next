# Catálogo — lote 051

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 8 · descartar 40 · indisponível 2 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [plastic-labs/honcho](https://github.com/plastic-labs/honcho) | garimpar | Plataforma de memória de agentes em Python/Postgres com mecanismos concretos (deriver assíncrono, dreamer de consolidação, agente dialectic com ferramentas, grafo de conclusões com linhagem e RLS por tenant) que podem inspirar o F22 e os itens 34.20/35.6/35.8, mas o zylos já cobre a busca híbrida local e é Rust local-first, então não é análise a fundo nem descarte. |
| 2 | [popov-do/vue-lsp](https://github.com/popov-do/vue-lsp) | garimpar | Multiplexador LSP real e pequeno (JS) que une dois servidores LSP com fallback por método e proxy de tsserver; nada a ver com memória/RAG, mas o mecanismo de roteamento LSP é reaproveitável no item 37.18. |
| 3 | [protectai/rebuff](https://github.com/protectai/rebuff) | garimpar | SDK cliente real (TS/Python) de detecção de prompt injection em três táticas, com mecanismo concreto de canary words; o núcleo pesado roda num servidor SaaS Supabase/Pinecone que não interessa ao zylos, mas a ideia de canário no prompt e a interface de táticas com limiares são reaproveitáveis. |
| 4 | [quartzunit/markgrab](https://github.com/quartzunit/markgrab) | garimpar | Código Python real e testado de extração web→markdown (HTTP com fallback para navegador, filtros de densidade/ruído, MCP server) útil como referência para ingestão do RAG e leitura de páginas, mas é Python e o plano já cobre leitura web e fatiamento. |
| 5 | [ralith/lru-slab](https://github.com/ralith/lru-slab) | garimpar | Crate pequeno e bem escrito de slab com rastreio LRU em tempo constante, no_std; útil como dependência interna (ex.: índice vetorial/cache do RAG), mas não é mecanismo novo que o plano não cubra. |
| 6 | [ramakay/claude-self-reflect](https://github.com/ramakay/claude-self-reflect) | garimpar | Motor RAG local maduro em Rust (HNSW, ONNX, reconciliação incremental, daemon) mais um crate próprio de detecção de staleness por evidência git; o plano já cobre o RAG, mas o padrão de geração/reconciliação do índice e o codewitness valem garimpo |
| 7 | [ricky-stevens/context-guardian](https://github.com/ricky-stevens/context-guardian) | garimpar | Código real e testado de compactação/restauração de contexto de sessão (checkpoints, handoff, poda de ruído) que inspira o F22/37.6, mas é plugin de hooks do Claude Code em JavaScript, não reaproveitável direto em Rust. |
| 8 | [rust-fuzz/cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) | garimpar | É a ferramenta canônica de fuzzing em Rust (libFuzzer/sancov), não tem nada de memória/RAG, mas sustenta diretamente o item 26.2 do plano. |
| 9 | [othersideai/self-operating-computer](https://github.com/othersideai/self-operating-computer) | descartar | É um agente de visão computacional em Python que controla mouse/teclado via pyautogui a partir de screenshots; nada de memória/RAG, sem Rust, sem mecanismo reaproveitável ao plano. |
| 10 | [outsourc-e/hermes-workspace](https://github.com/outsourc-e/hermes-workspace) | descartar | Workspace TypeScript/React (UI de chat, Electron, docs de jogo hermesworld) sem mecanismo de memória/RAG próprio em código real; o núcleo é um cliente WebSocket de gateway do Claude, não biblioteca reaproveitável em Rust. |
| 11 | [oven-sh/bun](https://github.com/oven-sh/bun) | descartar | Bun é um runtime JavaScript/bundler em Zig/Rust/TS, sem qualquer mecanismo de memória/RAG; a categoria antiga era erro de triagem. |
| 12 | [oxygen-fragment/claude-modular](https://github.com/oxygen-fragment/claude-modular) | descartar | Repositório sem nenhum código: são só arquivos Markdown de prompts/comandos/templates para o Claude Code (0 KB de código, nenhuma linguagem detectada). |
| 13 | [parkmycar/compact_str](https://github.com/parkmycar/compact_str) | descartar | Biblioteca de string compacta (inline SSO) sem relação com agentes de IA nem com memória/RAG; não há mecanismo do domínio do zylos a reaproveitar. |
| 14 | [phibr0/obsidian-charts](https://github.com/phibr0/obsidian-charts) | descartar | Plugin do Obsidian para renderizar gráficos com Chart.js; nada relevante a memória/RAG nem a qualquer mecanismo do zylos. |
| 15 | [pierre-louis242/git-bisect-pr-review](https://github.com/pierre-louis242/git-bisect-pr-review) | descartar | Sem nenhum código real: repositório só de documentação (dois SKILL.md em Markdown e um plugin.json), 0 bytes de código, nada reaproveitável para o zylos. |
| 16 | [pierre-louis242/sf-env-awareness](https://github.com/pierre-louis242/sf-env-awareness) | descartar | Não há código: 4 arquivos, zero bytes de código, só plugin.json, LICENSE, README e um SKILL.md de skill para Claude. |
| 17 | [pinecone-io/pinecone-claude-code-plugin](https://github.com/pinecone-io/pinecone-claude-code-plugin) | descartar | É só um plugin Claude Code com scripts Python que chamam o serviço SaaS Pinecone; nada de mecanismo de memória/RAG local reaproveitável em Rust, e o plano já cobre memória semântica local. |
| 18 | [pleaseprompto/notebooklm-skill](https://github.com/pleaseprompto/notebooklm-skill) | descartar | Skill Python de automação de navegador (patchright/Playwright) que faz scraping do NotebookLM via conta Google real; nada de memória/RAG local e mecanismos já cobertos pelo plano. |
| 19 | [plsyssec/fact](https://github.com/plsyssec/fact) | descartar | FaCT é uma DSL OCaml para escrever C constante-tempo (criptografia verificada com ctverif/SMACK), nada de memória/RAG em Rust nem mecanismo reaproveitável ao zylos |
| 20 | [plsyssec/haybale-pitchfork](https://github.com/plsyssec/haybale-pitchfork) | descartar | Análise formal de tempo constante via execução simbólica de bitcode LLVM (segurança de cripto em C/C++), sem qualquer relação com memória/RAG ou agentes de IA do zylos. |
| 21 | [pydantic/speedate](https://github.com/pydantic/speedate) | descartar | Biblioteca de parsing rápido de data/hora/duração/numéricos em Rust; nada a ver com memória/RAG e o plano já cobre utilitários equivalentes via chrono/stdlib. |
| 22 | [pyscaffold/pyscaffold](https://github.com/pyscaffold/pyscaffold) | descartar | PyScaffold é um gerador de esqueleto de projetos Python (scaffolding com ações e extensões), sem qualquer código de memória, embeddings ou RAG — a categoria antiga está errada e nada é reaproveitável ao zylos. |
| 23 | [pytest-dev/pytest](https://github.com/pytest-dev/pytest) | descartar | pytest é um framework de testes em Python sem qualquer mecanismo de memória/RAG; nada reaproveitável ao zylos e a categoria antiga (MEMORIA_E_RAG) não corresponde ao código |
| 24 | [pytorch/cpuinfo](https://github.com/pytorch/cpuinfo) | descartar | Biblioteca C madura de detecção de CPU/topologia de hardware, sem qualquer relação com memória/RAG nem mecanismo reaproveitável pelo zylos. |
| 25 | [rahilp/second-brain-cloudflare](https://github.com/rahilp/second-brain-cloudflare) | descartar | Código real e bem feito, mas é um serviço de memória 100% acoplado à Cloudflare (Worker, D1, KV, Vectorize), de arquitetura oposta ao zylos local-first, e as ideias de memória (busca híbrida, validez temporal, volatilidade, camadas) já são cobertas pelo plano — sobra apenas inspiração de design, não mecanismo reaproveitável. |
| 26 | [rahilp/second-brain-obsidian-plugin](https://github.com/rahilp/second-brain-obsidian-plugin) | descartar | É um plugin Obsidian cliente de um serviço externo de memória (worker HTTP); não há embeddings, índice vetorial nem busca semântica no código, então não traz mecanismo RAG reaproveitável ao zylos. |
| 27 | [revezone/revezone](https://github.com/revezone/revezone) | descartar | Editor de notas/quadros em Electron+React (BlockSuite/Tldraw), sem qualquer código de memória, RAG ou agentes de IA; categoria MEMORIA_E_RAG é propaganda, não código. |
| 28 | [ripplo/claude-plugin](https://github.com/ripplo/claude-plugin) | descartar | Repositório sem nenhum código real: só JSON de marketplace, SKILL.md e README, com licença proprietária (todos os direitos reservados), nada aproveitável ao zylos. |
| 29 | [rishav1305/dbt-toolkit](https://github.com/rishav1305/dbt-toolkit) | descartar | Toolkit Python/shell específico para projetos dbt (data warehouse), sem qualquer mecanismo de memória/RAG reutilizável; categoria antiga MEMORIA_E_RAG não corresponde ao código real. |
| 30 | [rob--w/proxy-from-env](https://github.com/rob--w/proxy-from-env) | descartar | Biblioteca JavaScript pequena que só resolve qual proxy usar a partir de variáveis de ambiente (HTTP_PROXY/NO_PROXY); nada de memória/RAG e o zylos é Rust, onde isso já é coberto por crates de HTTP. |
| 31 | [robvanbakel/gotiny-api](https://github.com/robvanbakel/gotiny-api) | descartar | Encurtador de URLs em TypeScript/Express/MongoDB sem qualquer relação com memória/RAG ou agentes; código real porém irrelevante ao zylos. |
| 32 | [rootly-ai-labs/claude-rootly-plugin](https://github.com/rootly-ai-labs/claude-rootly-plugin) | descartar | Plugin Claude em shell script glue (3 arquivos .sh sem nenhuma função definida) mais Markdown de skills/agentes; nenhum mecanismo reaproveitável para o zylos. |
| 33 | [rootly-ai-labs/rootly-claude-plugin](https://github.com/rootly-ai-labs/rootly-claude-plugin) | descartar | Plugin de Claude Code para a plataforma Rootly (bash + markdown), sem código reaproveitável para o núcleo Rust do zylos. |
| 34 | [rstackjs/rstack-examples](https://github.com/rstackjs/rstack-examples) | descartar | Coleção de exemplos didáticos do Rsbuild/Rspack em JavaScript/TypeScript, sem nenhuma relação com memória/RAG nem com agentes de IA. |
| 35 | [rust-fuzz/arbitrary](https://github.com/rust-fuzz/arbitrary) | descartar | Biblioteca de geração de valores arbitrários para fuzzing (trait Arbitrary/Unstructured), sem qualquer relação com memória/RAG; só tangencia o plano como dependência de cargo fuzz (26.2), o que não justifica garimpar. |
| 36 | [rust-lang/hashbrown](https://github.com/rust-lang/hashbrown) | descartar | Biblioteca de tabelas hash genérica (a própria base do std do Rust), código real e de alta qualidade, mas sem qualquer relação com memória semântica/RAG e sem mecanismo que o plano não cubra. |
| 37 | [rust-random/getrandom](https://github.com/rust-random/getrandom) | descartar | Código real e de alta qualidade, mas é uma biblioteca utilitária de bytes aleatórios do sistema, sem qualquer relação com memória, RAG ou agentes; não é um candidato a garimpo para o zylos. |
| 38 | [rustcrypto/utils](https://github.com/rustcrypto/utils) | descartar | Conjunto de utilitários criptográficos de baixo nível (buffers de bloco, padding, cmov, zeroize, detecção de features de CPU) sem qualquer relação com memória/RAG de agentes. |
| 39 | [rustls/pki-types](https://github.com/rustls/pki-types) | descartar | Biblioteca sólida de tipos X.509/PEM/DNS do ecossistema rustls, mas sem nenhuma relação com memória/RAG nem com qualquer subsistema do zylos. |
| 40 | [rustls/rustls](https://github.com/rustls/rustls) | descartar | Biblioteca TLS madura, sem relação com memória/RAG nem com agentes de IA; nada do domínio do zylos. |
| 41 | [rustls/rustls-platform-verifier](https://github.com/rustls/rustls-platform-verifier) | descartar | Crate de verificação de certificados TLS usando o verificador nativo de cada plataforma; nada de memória/RAG e o plano não pede TLS client. |
| 42 | [rustls/webpki](https://github.com/rustls/webpki) | descartar | Biblioteca madura de validação de certificados X.509/Web PKI (CRL, nome de sujeito, DER), sem relação com memória/RAG nem com qualquer fase do plano do zylos. |
| 43 | [ryancodrai/turbovec](https://github.com/ryancodrai/turbovec) | descartar | Biblioteca Rust/Python de busca vetorial quantizada (TurboQuant) sólida e com testes, mas é motor ANN de baixo nível; o zylos já planeja embeddings ONNX + sqlite-vec no F22, e a integração via Python não cabe no stack Rust do zylos. |
| 44 | [saiakhil066/cortex-ai-super-rag](https://github.com/saiakhil066/cortex-ai-super-rag) | descartar | Protótipo Python/Streamlit de RAG com Ollama/FAISS, técnicas padrão de RAG que o plano já cobre melhor em F22; nada reutilizável para um projeto Rust. |
| 45 | [salonyranjan/zenithrag](https://github.com/salonyranjan/zenithrag) | descartar | Demo Flask de RAG tutorial (upload→chunk→FAISS→Groq) com a maior parte dos 3998 arquivos sendo bibliotecas de terceiros vendorizadas (huggingface_hub, sentence_transformers, OpenSSL/lzma do venv), sem mecanismo próprio novo; tudo que faz já está coberto pelo F22 do plano. |
| 46 | [samitugal/knowledgegraphqa-langgraph](https://github.com/samitugal/knowledgegraphqa-langgraph) | descartar | Tutorial/demo pequena em Python (LangGraph + LangChain + Neo4j) que gera e consulta um grafo de conhecimento; nada mecanicamente reaproveitável para um projeto Rust, sem licença. |
| 47 | [samitugal/langgraph-nl2kg](https://github.com/samitugal/langgraph-nl2kg) | descartar | Tutorial em Python/LangGraph que gera grafo de conhecimento em Neo4j a partir de texto; não é código Rust, sem licença, e RAG/memória já estão cobertos pelas fases F22 e 34.20 do plano. |
| 48 | [samlewis0602/obsidian-custom-js](https://github.com/samlewis0602/obsidian-custom-js) | descartar | Plugin do Obsidian que carrega scripts JS do vault via eval; sem relação com memória/RAG nem com qualquer fase do plano zylos. |
| 49 | [overthelex/ua-statute-retrieval](https://github.com/overthelex/ua-statute-retrieval) | indisponível | repositório inexistente ou privado |
| 50 | [reneemgagnon/pearl_llm_memory](https://github.com/reneemgagnon/pearl_llm_memory) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### plastic-labs/honcho — garimpar

- Código: 1436 arquivos, 104 KB; linguagens: py 374 arq., ts 60 arq., sh 2 arq., tsx 2 arq.; licença detectada: AGPL (modelo: AGPL-3.0 (contagiosa para rede; não copiar código, só conceitos))
- Serve ao zylos: As ideias de deriver assíncrono de memória (fila + especialistas dedução/indução com surprisal), o acumulador de evidências (o que o agente leu, ligado ao 35.1/35.8) e a linhagem do grafo de conclusões podem refinar o F22 e o item 34.20 (memória em três camadas) como referência de design. O RLS por tenant reforça o F16/35.6, mas a implementação é Python/Postgres e não é portável direto.
- Já no plano: F22 (22.1–22.8), 34.20, 35.6, 35.8, F16

✓ API FastAPI que valida de forma fail-closed o esquema de embeddings contra as colunas pgvector físicas e o isolamento multi-tenant antes de servir tráfego — `src/main.py` · `validate_embedding_schema`
✓ Processo separado (deriver) que consome fila de itens para derivar memórias de forma assíncrona, com métricas Prometheus na porta 9090 e exit 1 se a validação de boot falha — `src/deriver/__main__.py` · `run_deriver`
✓ Agente 'Dialectic' que responde perguntas sobre um peer usando laço de ferramentas com teto de iterações, linha de orçamento de chamadas e allowlist de sessões que faila fechado — `src/dialectic/core.py` · `DialecticAgent`
✓ Orquestrador de 'dreams' que roda especialistas de dedução e indução sobre observações, com amostragem por surprisal geométrico como dicas de exploração e memória de trabalho com cursor — `src/dreamer/orchestrator.py` · `run_dream`
✓ CRUD do grafo de conclusões que monta nós/links/fontes ausentes via union_all em SQL, conta fontes não resolvidas por classe e calcula linhagem (complete/partial) sem carregar o grafo inteiro — `src/crud/graph.py` · `build_graph_columns`
✓ Runtime de LLM com plano por tentativa, troca para modelo de fallback na última tentativa e bump de temperatura de 0.0 para 0.2 em retries — `src/llm/runtime.py` · `AttemptPlan`
✓ Acumulador de evidência opcional que coleta as conclusões e mensagens lidas por uma execução do agente de memória — `src/dialectic/core.py` · `EvidenceAccumulator`
✓ Conectores de Discord e GitHub com cliente, export e follow próprios e testes unitários, usados como fontes de ingestão de memória — `connectors/github/src/honcho_github/client.py` · `honcho_github`

### popov-do/vue-lsp — garimpar

- Código: 17 arquivos, 26 KB; linguagens: js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de multiplexar vários servidores LSP atrás de um único endpoint com fallback por método e proxy de comandos serve de referência para o item 37.18 (inteligência de código via LSP) e para o 27.24 (servir servidores MCP/LSP vindos de editores via ACP). É a mecânica, não o código, que vale — o zylos reimplementaria em Rust. Nada de memória/RAG.
- Já no plano: 37.18 (LSP), 27.24; sem cobertura para multiplexação/fallback entre servidores LSP

✓ Faz parse e encode do framing JSON-RPC do LSP (Content-Length, buffer incremental com sobra) — `lib.js` · `parseMessages`
✓ Roteia cada request LSP entre o servidor Vue e o TypeScript: 'both' para didOpen/didChange, 'ts-only' para workspace/symbol, 'fallback' para hover/definition/references etc. — `lib.js` · `routeRequest`
✓ Multiplexa dois servidores LSP reais via stdio (vue-language-server primário e typescript-language-server) e captura o initialize do editor para inicializar o segundo servidor com as mesmas capabilities — `vue-lsp-server.js` · `initializeTs`
✓ Se a resposta do servidor primário é null/vazia, repete o pedido no servidor de TypeScript e devolve ao editor com o id original — `vue-lsp-server.js` · `pendingFallbacks`
✓ Proxy de tsserver/request do vue-ls para o ts-ls via workspace/executeCommand typescript.tsserverRequest, devolvendo tsserver/response — `lib.js` · `buildTsServerCommand`
✓ Resolve binários dos servidores por require.resolve, node_modules/.bin e PATH, com detecção de Windows — `vue-lsp-server.js` · `resolveBin`
✓ Resolve @vue/typescript-plugin e o tsserver.js do projeto (tsdk informado ou node_modules) na inicialização — `vue-lsp-server.js` · `pluginLocation`
✓ Teste de integração que sobe o servidor, abre um .vue e verifica initialize, documentSymbol, hover, definition e references — `test.js` · `waitForId`

### protectai/rebuff — garimpar

- Código: 121 arquivos, 19 KB; linguagens: ts 31 arq., tsx 15 arq., py 7 arq., js 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O mecanismo de canary words (injetar marcador no prompt e verificar vazamento na resposta) complementaria o detector de injeção do item 14.7/zylos-agent-shield como sinal adicional barato e local. O contrato de táticas com limiares por chamada (TacticOverride/TacticResult) é um bom modelo de API para o shield. O resto (SaaS Supabase/Pinecone/Chroma, cobrança por crédito) não serve.
- Já no plano: parcialmente: 14.7 (detector de injeção no resultado via zylos-agent-shield) e 32.1 (marcador de conteúdo não confiável com nonce por chamada) cobrem detecção de injeção e marcação de conteúdo; canary words de vazamento de prompt não estão cobertos explicitamente

✓ Mecanismo de canary word: gera palavra-canário aleatória, injeta como comentário no prompt e verifica vazamento na conclusão, registrando o vazamento via API — `javascript-sdk/src/api.ts` · `generateCanaryWord`
✓ Método que detecta se a palavra-canário apareceu na saída do modelo e chama o log do vazamento — `javascript-sdk/src/api.ts` · `isCanaryWordLeaked`
✓ Cliente que envia a entrada (base64) ao serviço hospedado em /api/detect e decide a detecção comparando heuristicScore, modelScore e vectorScore.topScore com os limiares — `javascript-sdk/src/api.ts` · `detectInjection`
✓ Arquitetura de táticas nomeadas (heurística, modelo de linguagem, base vetorial) com resultado tipado por tática: score, limiar e detected — `javascript-sdk/src/interface.ts` · `TacticName`
✓ Interface de sobreposição por tática que permite desligar uma tática ou trocar seu limiar por chamada — `javascript-sdk/src/interface.ts` · `TacticOverride`
✓ Configuração de base vetorial como união Pinecone ou Chroma (url, collectionName), mostrando dependência de serviços externos — `javascript-sdk/src/config.ts` · `VectorDbConfig`
✓ SDK expõe contrato Rebuff com detectInjection, addCanaryWord, isCanaryWordLeaked e logLeakage, mais erro tipado — `javascript-sdk/src/interface.ts` · `RebuffError`
✓ Servidor é app Next.js com Supabase auth, geração/renovação de chave de API e estatísticas de uso por usuário — SaaS de playground, não biblioteca local — `server/pages/api/account/index.ts` · `handler`

### quartzunit/markgrab — garimpar

- Código: 50 arquivos, 16 KB; linguagens: py 23 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de fallback HTTP→navegador por conteúdo raso e os filtros de densidade/ruído servem de referência para o zylos-rastreador (item 34.6) e para o fatiamento/ingestão do RAG (22.4). O formato ExtractResult com citação da fonte original é bom modelo para as citações do chat (22.7). O MCP server em si não serve — o zylos já tem MCP completo no F27.
- Já no plano: 34.6 (leitura de sites no zylos-rastreador), 22.4 (fatiamento), 22.7 (citações), F27 (MCP próprio); o fallback de navegador e os filtros de densidade não têm item equivalente

✓ Orquestrador que detecta o tipo pela URL (youtube/pdf/docx/html) e escolhe engine e parser, com fallback automático para navegador quando o conteúdo HTML tem menos de 50 palavras (página SPA) — `markgrab/core.py` · `extract`
✓ HTTP-first com fallback para Playwright: tenta HttpEngine e, em erro, troca para BrowserEngine — `markgrab/core.py` · `_fetch_with_fallback`
✓ Camada de engines abstrata com pool de User-Agents e suporte a proxy, separando fetch de parse — `markgrab/engine/base.py` · `Engine`
✓ Servidor MCP stdio expondo extração de URL única e em lote como ferramentas, retornando markdown pronto para LLM — `markgrab/mcp_server.py` · `extract_url`
✓ Parser dedicado de transcrição de YouTube com título via oEmbed e extração de video_id — `markgrab/parser/youtube.py` · `YouTubeParser`
✓ Script stealth para Playwright que remove o flag webdriver e finge plugins/WebGL para evitar detecção anti-bot — `markgrab/anti_bot/stealth.py` · `apply_stealth`
✓ Resultado tipado com título, texto, markdown, contagem de palavras, idioma, tipo de conteúdo e URL de origem — `markgrab/result.py` · `ExtractResult`
✗ Filtros de limpeza de HTML (densidade de conteúdo, ruído, truncamento) que alimentam o markdown final — `markgrab/filter/density.py` · `truncate_result`

### ralith/lru-slab — garimpar

- Código: 7 arquivos, 14 KB; linguagens: rs 1 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 / MIT / Zlib (arquivos LICENSE-APACHE, LICENSE-MIT, LICENSE-ZLIB; sem arquivo LICENSE único))
- Serve ao zylos: Poderia servir como estrutura de dados interna para caches com limite de memória (ex.: sessões, cache de embeddings ou de chunks do F22, pool de executors do F17), substituindo dependências maiores tipo lru por algo no_std e O(1). Não resolve nada por si só: é um utilitário de baixo nível.
- Já no plano: não

✓ Estrutura LruSlab<T> armazena slots pré-alocados com listas de LRU e free list ligadas por índices u32 (head, tail, free), em tempo constante — `src/lib.rs` · `LruSlab`
✓ Inserção cresce a capacidade dobrando e remapeando slots, garantindo que NONE nunca vire índice real — `src/lib.rs` · `insert`
✓ Acesso marca o slot como mais recentemente usado via freshen, que reinsere na cabeça da lista — `src/lib.rs` · `freshen`
✓ Remoção devolve o valor e devolve o slot à free list — `src/lib.rs` · `remove`
✓ Permite acesso sem tocar na ordem de recência (peek e peek_mut) — `src/lib.rs` · `peek_mut`
✓ Iteradores duplamente termináveis percorrem do mais ao menos recente, com ExactSizeIterator e FusedIterator — `src/lib.rs` · `IterState`
✓ Crate no_std com aloc externa e testes embutidos no próprio arquivo — `src/lib.rs` · `removing_vacant_slot_preserves_state`
✗ Licenças triplas Apache/MIT/Zlib em arquivos dedicados, sem LICENSE único — `LICENSE-MIT` · `LICENSE-MIT`

### ramakay/claude-self-reflect — garimpar

- Código: 1777 arquivos, 328 KB; linguagens: rs 743 arq., ts 21 arq., py 13 arq., sh 10 arq., js 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de geração/versionamento do índice vetorial com reconciliação incremental e backfill controlado serve de referência para o 22.2/22.8 (sqlite-vec). O codewitness (verificação zero-LLM de staleness por hash + ancestralidade git) é um mecanismo concreto que o plano não cobre e se encaixa no laço de evidências do F14/35.1. A divisão hooks-import-only vs daemon-servido ilustra o F18/F20.
- Já no plano: RAG local e reindexação incremental já cobertos por F22 (22.1–22.3, 22.8); memória em camadas por 34.20/32.6; MCP por F27A; recibos/evidências por 35.1 e 14.4; codewitness e reconciliação por geração de índice não estão no plano

✓ Engine central orquestra storage SQLite, embeddings ONNX, busca HNSW em memória, importação com watcher e servidor MCP; tem caminho de hook import-only que evita carregar/persistir o índice (skip_index_persistence) — `csr-engine/src/engine.rs` · `Engine`
✓ O daemon reconstrói/reconcilia o índice vetorial no arranque: backfill de pontos faltantes sobre a geração em disco, orçamento de dump e remapeamento após rebuild para não segurar ~1,1 GB no heap — `csr-engine/src/engine.rs` · `new_for_daemon`
✓ CLI do binário com dezenas de subcomandos: daemon de enriquecimento (watcher + camadas de enriquecimento), leitura de transcripts por views (receipt/stats/tools/files/slice/grep), mirror comprimido e ferramentas de geração vetorial (Vindex) — `csr-engine/src/main.rs` · `Commands`
✓ Biblioteca com módulos dedicados a embeddings, busca, index_gen (gerações do índice com publicação/ativação), mcp, governor, injection e redact — arquitetura de memória em camadas, não só RAG — `csr-engine/src/lib.rs` · `index_gen`
✓ Codewitness: detecção determinística e sem LLM de staleness de afirmações ancoradas em código, derivada de hashes de conteúdo e ancestralidade do grafo de commits git (Verdict, Witness, Stamp) — `codewitness/src/lib.rs` · `Auditor::discover`
✓ Instalador npm com instalação de binário segura: stage com O_CREAT\|O_EXCL + rename atômico, comparação semver exata por dígitos e detecção de binário desatualizado — `installer/lib.js` · `installBinary`
✓ Runtime tokio dimensionável para testes de soak (relógio CSR_TIME_SCALE) com QoS de thread no macOS e limites de workers/FD — `csr-engine/src/runtime.rs` · `time_scale`
✓ Hooks que delegam busca ao daemon via proxy quando ele está vivo (never rebuild a missing cache), evitando índice duplicado por processo — `csr-engine/src/engine.rs` · `from_parts_with_index_dir`

### ricky-stevens/context-guardian — garimpar

- Código: 67 arquivos, 73 KB; linguagens: mjs 22 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias concretas para o F22.8 (reindexação/compactação) e o item 37.6 (/compactar com foco): pipeline extrair→podar→validar→salvar, threshold adaptativo por janela, cabeçalho de orientação e dedução de ruído operacional. É referência de design; o código em si (mjs acoplado a hooks do Claude Code) não entra no zylos.
- Já no plano: F22 (22.4, 22.8), 37.6, 34.20/35.8 (contexto em camadas) cobrem o território; o mecanismo de threshold adaptativo e o header de estado são detalhes não explicitados

✓ Pipeline de compactação que extrai a conversa do transcript JSONL, limita o tamanho por start+end trim, valida conteúdo e grava checkpoint Markdown com rotação dos últimos 5 — `lib/checkpoint.mjs` · `performCompaction`
✓ Corte de checkpoint mantendo metade inicial e final com marcador de quantos caracteres foram removidos do meio — `lib/checkpoint.mjs` · `capCheckpointContent`
✓ Estado por sessão em JSON com tokens atuais, percentual, threshold adaptativo e headroom para alerta de pressão de contexto — `lib/checkpoint.mjs` · `writeCompactionState`
✓ Threshold adaptativo que escala com o tamanho da janela de contexto (200K→55%, 1M→30%) baseado em degradação de qualidade — `lib/config.mjs` · `computeAdaptiveThreshold`
✓ Pós-processamento que remove ruído operacional, agrupa chamadas de ferramenta consecutivas em uma linha e adiciona âncoras [N] por troca — `lib/compact-output.mjs` · `compactMessages`
✓ Detecção da raiz do projeto contando prefixos de diretório dos file_path de tool_use no transcript — `lib/compact-output.mjs` · `detectProjectRoot`
✓ Geração de cabeçalho de orientação (Goal, arquivos modificados, tópicos, última ação) com extração de entidades e IDs de tickets por regex — `lib/extract-helpers.mjs` · `generateStateHeader`
✓ Handoff persistente em .context-guardian/ com sessão sintética JSONL para retomar a conversa depois — `lib/handoff.mjs` · `performHandoff`

### rust-fuzz/cargo-fuzz — garimpar

- Código: 28 arquivos, 69 KB; linguagens: rs 16 arq.; licença detectada: sem arquivo de licença (modelo: Dupla Apache-2.0/MIT (LICENSE-APACHE e LICENSE-MIT presentes; sem arquivo LICENSE único))
- Serve ao zylos: Não há código a assimilar: é uma ferramenta CLI de terceiros que o zylos deve apenas adotar como dependência/comando no item 26.2 (fuzzing de parser de argumentos de ferramenta, egress e deep links). O trecho útil é saber que suporta sanitizadores múltiplos, LibAfl e coverage para desenhar o job de CI.
- Já no plano: 26.2 (F26) já prevê exatamente `cargo fuzz`; categoria antiga MEMORIA_E_RAG não corresponde ao código

✓ CLI com subcomandos Init/Add/Build/Check/List/Fmt/Run/Cmin/Tmin/Coverage via trait RunCommand e clap — `src/main.rs` · `RunCommand`
✓ Monta flags rustflags de instrumentação sancov (sanitizer-coverage-level, pc-table, trace-compares) e escolhe -Csanitizer ou -Zsanitizer conforme o rustc — `src/project.rs` · `FuzzProject`
✓ Detecta versão e canal do compilador (nightly via RUSTC_BOOTSTRAP) para decidir flags — `src/rustc_version.rs` · `RustVersion`
✓ Enum de sanitizadores Address/Leak/Memory/Thread/None e opções de build (build-std, careful mode, cfg fuzzing) — `src/options.rs` · `Sanitizer`
✓ Gera scaffolding do projeto de fuzz (Cargo.toml com libfuzzer-sys, fuzz_targets, .gitignore) por macros de template — `src/templates.rs` · `toml_template`
✓ Suporte a motores LibFuzzer e LibAfl via FuzzEngine — `src/options.rs` · `FuzzEngine`
✓ Cria targets com corpus e artifacts directories e template fuzz_target! — `src/project.rs` · `add_target`

### othersideai/self-operating-computer — descartar

- Código: 33 arquivos, 70 KB; linguagens: py 18 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Laço principal que envia screenshot ao modelo e executa operações click/write/press/done via pyautogui, com teto de 10 iterações — `operate/operate.py` · `main`
✓ Roteador de modelos que despacha para chamadas específicas de OpenAI, Gemini, Ollama, Claude e Qwen por nome de modelo — `operate/models/apis.py` · `get_next_action`
✓ Fluxo 'gpt-4-with-ocr' que captura a tela, comprime a imagem, envia em base64 e resolve coordenadas de clique via OCR (EasyOCR) — `operate/models/apis.py` · `call_gpt_4o_with_ocr`
✓ Variação 'som' que rotula elementos clicáveis com caixas vermelhas e IDs (~x) usando um modelo YOLO local (best.pt) — `operate/models/apis.py` · `call_gpt_4o_labeled`
✓ Prompts de sistema que descrevem as 4 operações e exemplificam sequências de ações para cada variante de modelo — `operate/models/prompts.py` · `get_system_prompt`
✓ Config singleton que inicializa clientes de provedores e salva chaves de API digitadas pelo usuário num arquivo .env — `operate/config.py` · `Config`
✓ Avaliação end-to-end com 2 casos de teste que julga o screenshot final com GPT-4o — `evaluate.py` · `evaluate_final_screenshot`
✓ Camada fina de execução de SO: press, write e mouse, sem sandbox nem governança — `operate/utils/operating_system.py` · `OperatingSystem`

### outsourc-e/hermes-workspace — descartar

- Código: 1173 arquivos, 139 KB; linguagens: ts 373 arq., tsx 341 arq., sh 8 arq., cjs 5 arq., js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (memória/RAG já é F22; identidade Ed25519 de plugins/skills já é 35.4)

✓ Cliente de gateway via WebSocket com handshake de protocolo, reconexão, heartbeat e circuit breaker — `src/server/gateway.ts` · `GatewayClient`
✓ Identidade de dispositivo Ed25519 gerada e persistida em arquivo (chave privada em PEM), assinando o payload de conexão — `src/server/gateway.ts` · `getDeviceIdentity`
✓ Construção de parâmetros de conexão com role 'operator', scopes e assinatura por partes concatenadas com nonce — `src/server/gateway.ts` · `buildConnectParams`
✓ Rota de UI de memória que só monta abas (memory/knowledge/external) e desativa quando o backend não expõe a feature — `src/routes/memory.tsx` · `MemoryRoute`
✓ Endpoint de API de memória que apenas repassa a chamada ao gateway e devolve 503 se a capacidade não existe — `src/routes/api/memory.ts` · `getMemory`
✓ Índice do viewer de memória é apenas barrel de componentes de interface (lista, editor, preview, busca) — `src/components/memory-viewer/index.ts` · `MemoryFileList`
✓ Roteador da aplicação com resolução de basepath para proxy reverso, sem lógica de agentes — `src/router.tsx` · `resolveRouterBasepath`
✓ Grande parte do repositório é documentação e arte de um jogo (hermesworld), não código funcional — `docs/hermesworld/MASTER-PLAN.md` · `hermesworld`

### oven-sh/bun — descartar

- Código: 102843 arquivos, 112 KB; linguagens: rs 4832 arq., h 753 arq., ts 694 arq., cpp 614 arq., mjs 228 arq.; licença detectada: LICENSE.md: Bun itself is MIT-licensed.  (modelo: MIT (LICENSE.md))
- Serve ao zylos: nada
- Já no plano: não

✓ Bun embarca o núcleo do runtime JavaScript com contagem de recursos usados (bitflags de features em u64) para analytics de crash-report, não armazenamento semântico — `src/analytics/lib.rs` · `define_features`
✓ Motor AOT que compila programas JS em imagens nativas com exclusão de código (FFI, eval, código fora da imagem) — é compilação, não memória — `src/aot/engine.rs` · `EngineRequest`
✓ Helpers de runtime do bundler (conversão CJS↔ESM, decorators) injetados no código gerado — `src/runtime.js` · `__toESM`
✓ Página de erro bonita para dev server/HMR em Preact, com stack frames e linhas de código — `packages/bun-error/index.tsx` · `FancyTypeError`
✓ Runtime Lambda que adapta handlers fetch/websocket do Bun ao protocolo AWS Lambda — `packages/bun-lambda/runtime.ts` · `receiveRequest`
✓ Plugin de bundler que carrega YAML como objeto — `packages/bun-plugin-yaml/index.ts` · `YamlPlugin`
✓ Pacote de protocolo de inspetor (debugador), sem relação com RAG — `packages/bun-inspector-protocol/index.ts` · `preview`
✗ Skills de agente existentes no repo tratam do próprio desenvolvimento do Bun (JSC, GC, testes lentos), não são memória de usuário — `.claude/skills/javascriptcore-garbage-collector/SKILL.md` · `SKILL`

### oxygen-fragment/claude-modular — descartar

- Código: 34 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Comandos em Markdown para deploy/rollback, não código executável — `.claude/commands/deployment/rollback-procedure.md` · `rollback-procedure`
✗ A árvore contém apenas arquivos .md, .json e de configuração do Claude Code; nenhum arquivo de código-fonte (não há .rs, .py, .ts etc.) — `Optimizing Agentic Development Workflows with Claude Code.md` · `README.md`
✗ Apenas definição de configuração por ambiente em JSON — `.claude/config/development.json` · `development.json`
✗ Templates de documento em Markdown, não de código — `templates/component-template.md` · `component-template`
✗ Tamanho total do repositório é 0 KB de código, com nenhum byte de linguagem de programação — `LICENSE` · `LICENSE`

### parkmycar/compact_str — descartar

- Código: 2283 arquivos, 162 KB; linguagens: rs 54 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Define um tipo `CompactString` que inlineia strings curtas (até size_of::<String>) na pilha e reusa o buffer de `String` no heap — `compact_str/src/lib.rs` · `CompactString`
✓ Implementa `try_new`/`try_with_capacity` que retornam `ReserveError` em vez de panicking em OOM — `compact_str/src/lib.rs` · `try_new`
✓ Representação interna `Repr` em 24 bytes com discriminante no último byte, variante de ponteiro/heap/inline/estático — `compact_str/src/repr/mod.rs` · `Repr`
✓ Criação constante em compile-time de `CompactString` a partir de `&'static str` — `compact_str/src/repr/mod.rs` · `const_new`
✓ Estratégia `new_panic` fora do caminho de `Result` para o hot path inline, com comentário sobre store-forwarding stall — `compact_str/src/repr/mod.rs` · `new_panic`
✓ Fuzzing com `Scenario` arbitrária que compara `CompactString` contra `String` de controle e verifica invariantes — `fuzz/src/lib.rs` · `Scenario`
✓ Feature-gates para serde, sqlx, diesel, rkyv, zeroize, pyo3, etc. — `compact_str/src/features/mod.rs` · `features`

### phibr0/obsidian-charts — descartar

- Código: 66 arquivos, 28 KB; linguagens: ts 9 arq., js 5 arq., mjs 2 arq., svelte 2 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Processa blocos de código Markdown 'chart' via YAML e delega a renderização ao renderer — `src/main.ts` · `postprocessor`
✓ Constrói configurações do Chart.js (bar, line, radar, polarArea, sankey) a partir de YAML — `src/chartRenderer.ts` · `datasetPrep`
✓ Extrai dados de tabelas Markdown para gerar blocos chart (orientação colunas/linhas) — `src/chartFromTable.ts` · `generateTableData`
✓ Renderiza gráfico em canvas offscreen e exporta como imagem base64 (PNG/JPEG/WebP) — `src/chartRenderer.ts` · `imageRenderer`
✓ Salva imagem exportada no vault do Obsidian e cola o link Markdown no editor — `src/util.ts` · `saveImageToVaultAndPaste`
✓ Calcula regressão linear por mínimos quadrados para linha de melhor ajuste — `src/main.ts` · `postprocessor`
✓ Adaptador de datas do Chart.js usando moment do Obsidian — `src/date-adapter/chartjs-adapter-moment.esm.js` · `parse`
✓ Ajusta cores do gráfico às variáveis CSS do tema do Obsidian — `src/chartRenderer.ts` · `ChartRenderChild`

### pierre-louis242/git-bisect-pr-review — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém arquivos de código; 'Linguagens (bytes de código): nenhuma' e o resumo declara 'nenhum arquivo de código encontrado' — `README.md` · `git-bisect-pr-review`
✓ Licença MIT presente, mas sem código licenciável aproveitável — `LICENSE` · `MIT`
✗ A árvore só tem 5 arquivos: plugin.json de plugin do Claude, LICENSE, README e dois SKILL.md — `.claude-plugin/plugin.json` · `plugin.json`
✗ Há uma skill de git bisect em Markdown (instruções de prompt, não implementação) — `skills/git-bisect/SKILL.md` · `SKILL.md`
✗ Há uma skill de revisão de PR em Markdown (instruções de prompt, não implementação) — `skills/pr-review/SKILL.md` · `SKILL.md`

### pierre-louis242/sf-env-awareness — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Licença MIT presente, mas sem implementação executável — `LICENSE` · `.`
✗ Repositório sem nenhum byte de código em nenhuma linguagem; apenas 4 arquivos — `.` · `.`
✗ Estrutura de plugin do Claude Code, não projeto Rust nem biblioteca — `.claude-plugin/plugin.json` · `plugin.json`
✗ Conteúdo principal é uma skill markdown para verificação de ambiente — `skills/sf-env-check/SKILL.md` · `SKILL.md`

### pinecone-io/pinecone-claude-code-plugin — descartar

- Código: 47 arquivos, 59 KB; linguagens: py 11 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F22 (22.1 a 22.8) e 34.20 cobrem memória semântica local, busca híbrida e memória em camadas; o plano exige local, não SaaS de vetores

✓ Scripts Python cli do plugin que conversam com Pinecone Assistant via SDK na nuvem, retornando respostas com citações de arquivos — `skills/assistant/scripts/chat.py` · `pc.assistants.chat`
✓ Recuperação de snippets de contexto da base de conhecimento remota do Pinecone, com score e páginas — `skills/assistant/scripts/context.py` · `pc.assistants.context`
✓ Sincronização de arquivos locais com o Assistant comparando mtime e tamanho em metadados remotos — `skills/assistant/scripts/sync.py` · `file_changed`
✓ Ingestão em JSONL para índice FTS do Pinecone com batch_upsert e polling de searchability por token sentinela — `skills/full-text-search/scripts/ingest.py` · `poll_until_searchable`
✓ Hook de SessionStart em bash que só checa PINECONE_API_KEY e CLI pc, injetando contexto via JSON no Claude Code — `hooks/pinecone-api-key-check.sh` · `json_escape`
✓ Regra do hook: a presença da chave não prova validade; instrui o modelo a validar silenciosamente chamando a ferramenta MCP na primeira operação — `hooks/pinecone-api-key-check.sh` · `mcp__pinecone__list-indexes`
✓ Upload restrito a documentação (.md, .txt, .pdf, .docx, .json), excluindo código e diretórios de build — `skills/assistant/scripts/upload.py` · `find_files`
✓ Estrutura de skills do plugin em Markdown (SKILL.md + references/) sem biblioteca ou motor embutido; tudo depende da API externa — `skills/quickstart/SKILL.md` · `quickstart`

### pleaseprompto/notebooklm-skill — descartar

- Código: 21 arquivos, 47 KB; linguagens: py 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script principal pergunta ao NotebookLM abrindo navegador Chromium com patchright e selecionando elementos da página web, sem API nem embeddings — `scripts/ask_question.py` · `ask_notebooklm`
✓ Autenticação é login manual interativo na conta Google do usuário, com estado de navegador salvo em disco — `scripts/auth_manager.py` · `AuthManager`
✓ Sessões de conversa são abas do navegador compartilhando um BrowserContext, com expiração por inatividade de 15 minutos — `scripts/browser_session.py` · `BrowserSession`
✓ Utilitários anti-detecção simulam comportamento humano (digitação com delays aleatórios, cliques realistas, user-agent fixo) — `scripts/browser_utils.py` · `StealthUtils`
✓ Configuração centraliza seletores CSS frágeis do DOM do NotebookLM (ex. textarea.query-box-input) e args de navegador como --disable-blink-features=AutomationControlled — `scripts/config.py` · `QUERY_INPUT_SELECTORS`
✓ Runner universal apenas garante venv própria (.venv) e repassa subprocess para os scripts — `scripts/run.py` · `ensure_venv`
✓ Gerenciador de limpeza apaga dados locais do skill (browser_state, library.json, auth_info) preservando o .venv — `scripts/cleanup_manager.py` · `CleanupManager`

### plsyssec/fact — descartar

- Código: 85 arquivos, 3 KB; linguagens: sh 4 arq.; licença detectada: BSD (modelo: BSD)
- Serve ao zylos: nada
- Já no plano: não

✓ Compila uma linguagem própria (.fact) para C via compilador OCaml completo (lexer, parser, typecheck, codegen) — `src/typecheck.ml` · `typecheck`
✓ Integração de verificação de constante-tempo via ctverif dentro de Docker, exigindo 'SMACK found no errors' na saída — `docker/build-ctverif/verif.sh` · `run_ctverif`
✓ Suporte a limites de desenrolamento de laço e pontos de entrada na verificação — `docker/build-ctverif/verif.sh` · `UNROLL_BOUND`
✓ Verificação de tipo inclui checagens de sanidade e detecção de ciclos como passes do compilador — `src/sanitycheck.ml` · `sanitycheck`
✓ Transformação separada por ramo/função/retorno no backend do compilador — `src/transbranch.ml` · `transbranch`
✗ Testes de falha cobrem fluxo de segredo para público e indexação por segredo (testes de linguagem de segurança, não de RAG) — `test/failures/publicPassedToSecret.fact` · `publicPassedToSecret`
✗ Scripts de build Docker mapeiam usuário host para dentro do contêiner via sed em /etc/passwd — `docker/build-fact/user-mapping.sh` · `user-mapping`

### plsyssec/haybale-pitchfork — descartar

- Código: 27 arquivos, 164 KB; linguagens: rs 13 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Executa execução simbólica sobre LLVM com backend secreto para detectar violações de tempo constante, retornando `ConstantTimeResultForFunction` com mensagens de violação por caminho — `src/lib.rs` · `check_for_ct_violation`
✓ Modela dados abstratos público/secreto (valores, ponteiros, structs, arrays) para inicializar memória na análise simbólica — `src/abstractdata.rs` · `CompleteAbstractData`
✓ Aloca e inicializa parâmetros de função como valores simbólicos públicos ou secretos dentro do estado do solver — `src/allocation.rs` · `allocate_args`
✓ Rastreia cobertura de blocos básicos visitados durante a execução simbólica por função — `src/coverage.rs` · `BlockCoverage`
✓ Hook padrão que classifica argumentos como público/secreto/desconhecido e aborta quando segredo alcança função sem definição — `src/default_hook.rs` · `is_or_points_to_secret`
✓ Hooks utilitários que propagam taint: retorno secreto se qualquer argumento é ou aponta para segredo — `src/hooks.rs` · `propagate_taint`
✓ Ajudantes de hooks que preenchem buffers simbólicos com dados secretos ou não restringidos e escrevem o comprimento — `src/hook_helpers.rs` · `fill_secret_with_length`

### pydantic/speedate — descartar

- Código: 32 arquivos, 101 KB; linguagens: rs 14 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Parser de datas RFC 3339 que trabalha direto em bytes com macros de dígito verificado — `src/date.rs` · `parse_bytes_rfc3339`
✓ Conversão de timestamps unix em segundos ou milissegundos com limite entre anos 0000 e 9999 — `src/date.rs` · `from_timestamp`
✓ Parsing de datetime com separadores flexíveis e offsets de fuso horário — `src/datetime.rs` · `parse_bytes_rfc3339_with_config`
✓ Parser de durações ISO 8601 com normalização de dias/segundos/microssegundos — `src/duration.rs` · `parse_iso_duration`
✓ Parsers numéricos rápidos de int e float sobre bytes — `src/numbers.rs` · `int_parse_bytes`
✓ Configuração de parsing via builders (unidade de timestamp, comportamento de overflow de precisão) — `src/config.rs` · `DateConfigBuilder`
✓ Crate no_std opcional (feature std), voltado a embutidos/otimização — `src/lib.rs` · `ParseError`
✓ Benchmarks comparando contra chrono e iso8601 e alvos de fuzz — `benches/main.rs` · `compare_datetime_ok_speedate`

### pyscaffold/pyscaffold — descartar

- Código: 207 arquivos, 51 KB; linguagens: py 31 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline de ações para gerar projetos Python: descoberta, registro e invocação de ações com ordenação antes/depois — `src/pyscaffold/actions.py` · `register`
✓ API pública que cria o projeto reduzindo (reduce) sobre um pipeline de ações — `src/pyscaffold/api.py` · `create_project`
✓ CLI argparse com opções como --pretend, --force, --update e listagem de ações planejadas — `src/pyscaffold/cli.py` · `parse_args`
✓ Sistema de extensões carregadas via entry points que aumentam o CLI do scaffolder — `src/pyscaffold/extensions/__init__.py` · `Extension`
✓ Manipulação de sistema de arquivos com suporte ao modo pretend (logar sem executar) — `src/pyscaffold/file_system.py` · `rm_rf`
✓ Utilitário de distância de Levenshtein para validar/corrigir identificadores de pacote — `src/pyscaffold/identification.py` · `levenshtein`
✗ Templates de arquivos para o projeto gerado, incluindo dezenas de licenças — `src/pyscaffold/templates/__init__.py` · `skeleton`

### pytest-dev/pytest — descartar

- Código: 665 arquivos, 162 KB; linguagens: py 214 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa o laço de execução de testes com sessão e coleção, sem nada de RAG ou embeddings — `src/_pytest/main.py` · `wrap_session`
✓ Plugin de cache em disco (JSON por chave) para opções como --lf/--ff, não é memória semântica nem índice vetorial — `src/_pytest/cacheprovider.py` · `Cache`
✓ Captura de stdout/stderr por teste com métodos fd/sys/no/tee-sys — `src/_pytest/capture.py` · `CaptureBase`
✓ Comparação aproximada de números/arrays/mappings para asserções — `src/_pytest/approx.py` · `Approx`
✓ Compatibilidade de versões do Python e utilitários de introspecção, sem relação com agentes — `src/_pytest/compat.py` · `getfuncargnames`
✓ Completação de linha de comando bash via argcomplete — `src/_pytest/_argcomplete.py` · `FastFilesCompleter`
✓ Shim de transição do antigo pylib expondo py.error e py.path — `src/py.py` · `error`

### pytorch/cpuinfo — descartar

- Código: 568 arquivos, 113 KB; linguagens: c 56 arq., h 22 arq., sh 20 arq., py 5 arq., cc 2 arq.; licença detectada: LICENSE: Copyright (c) 2019 Google LLC Copyright (c) 2017-2018 Facebook Inc. (modelo: Copyright (c) 2019 Google LLC; (c) 2017-2018 Facebook Inc. (BSD-style, sem texto SPDX no resumo))
- Serve ao zylos: nada
- Já no plano: não

✓ Expõe API pública C para consultar processadores, núcleos, clusters, pacotes e caches com contagem por nível — `src/api.c` · `cpuinfo_get_processors`
✓ Inicialização única por plataforma (pthread_once no Linux, InitOnceExecuteOnce no Windows) cobrindo x86, ARM, RISC-V e WASM — `src/init.c` · `cpuinfo_initialize`
✓ Decodifica tabela de caches por microarquitetura ARM com tamanho/associatividade/linha por modelo de núcleo — `src/arm/cache.c` · `cpuinfo_arm_decode_cache`
✓ Funções inline de extração de campos do registrador MIDR e pontuação de papéis big/LITTLE — `src/arm/midr.h` · `midr_score_core`
✓ Calcula o tamanho máximo de cache disponível por processador descendo L4 até L1d — `src/cache.c` · `cpuinfo_compute_max_cache_size`
✓ Retorna o núcleo corrente no Linux via syscall __NR_getcpu mapeando para a tabela de processadores — `src/api.c` · `cpuinfo_get_current_core`
✓ Log próprio com buffer de 1 KB na pilha e alocação em heap só quando o formato excede — `src/log.c` · `cpuinfo_vlog`

### rahilp/second-brain-cloudflare — descartar

- Código: 1234 arquivos, 303 KB; linguagens: ts 213 arq., rs 28 arq., js 16 arq., mjs 14 arq., ps1 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada diretamente: o motor depende de Cloudflare D1/KV/Vectorize e não roda local. Só conceitos — validade temporal (as_of/supersededBy), eixos de volatilidade e injeção de recall no início de sessão via hooks — valem como inspiração para os itens 22.x e 34.20, que já existem no plano.
- Já no plano: F22 (22.1–22.5), 34.20, 22.6

✓ Worker TypeScript que expõe um servidor MCP completo com OAuth (registro de clientes, tokens sem expiração, revogação) via @cloudflare/workers-oauth-provider — `src/index.ts` · `oauthProvider`
✓ Recall semântico sobre Cloudflare Vectorize com as_of temporal, hops de grafo, orçamento de truncamento e log de feedback implícito de recall — `src/mcp/server.ts` · `RECALL_DESCRIPTION`
✓ Guard de escrita FTS no ponto único de acesso ao banco: uma escrita com entries_fts quebrado conserta e retenta em vez de 500 — `src/index.ts` · `withFtsWriteGuard`
✓ Grafos de memória com arestas tipadas, gate por kind (decided/follows só entre episódicas) e bloqueio de link entre workspaces — `src/routes/graph.ts` · `createEdge`
✓ Hooks de session-start para Claude Code, Codex, Cursor, Copilot e Gemini injetando recall/brief no início da sessão, com cache de sessão e verificação de versão do worker — `integrations/agent-hooks-core/core.js` · `performRecall`
✓ Fusão de ingestão automática: provedores de calendário, e-mail IMAP e Notion espelhados no cérebro por cron com orçamento de subrequests — `src/integrations/index.ts` · `INTEGRATION_PROVIDERS`
✓ Rotatividade de workspaces e cron de compressão noturna, insights semanais e limpeza de memória, cada job com seu próprio orçamento de D1/CPU — `src/index.ts` · `runNightlyCompression`
✓ Instalador Tauri em Rust com provisionamento do worker, OAuth Cloudflare, rotação de senha e armazenamento seguro no keychain — `installer/src-tauri/src/cf/provision.rs` · `provision`

### rahilp/second-brain-obsidian-plugin — descartar

- Código: 28 arquivos, 130 KB; linguagens: mjs 2 arq., ts 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F22 (22.1-22.5 embeddings ONNX locais, sqlite-vec, busca híbrida) e 34.20 já cobrem memória/RAG de forma muito mais completa; nada deste repo agrega

✓ Faz sync de notas via requisições HTTP para um worker externo com endpoints /capture e /update, sem implementar memória local — `main.ts` · `syncFile`
✓ Fatiamento de texto por tamanho/overlap é o único trecho parecido com RAG, mas serve só para enviar chunks ao worker — `main.ts` · `chunkText`
✓ Valida respostas de captura do serviço externo (status 200 com id) — `team-runtime.ts` · `isValidCaptureResponse`
✓ Lógica de destinos de memória (personal/company com teamId/teamName) é específica de Obsidian/frontmatter — `team-runtime.ts` · `parseDestinationProperties`
✓ Resolução de team por nome, pura e sem rede, para o fluxo de destinos do plugin — `team-runtime.ts` · `resolveTeamByName`
✓ Sincronização automática de notas marcadas com tag, com debounce ao modificar arquivos — `main.ts` · `debouncedSyncIfTagged`
✓ Empacotamento local do plugin Obsidian (copia manifest/main/styles e zipa) — `scripts/package-local.mjs` · `zipResult`

### revezone/revezone — descartar

- Código: 127 arquivos, 27 KB; linguagens: tsx 45 arq., ts 34 arq., js 2 arq., cjs 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ App Electron que cria janela, registra protocolo deep link `revezone://` e expõe IPC de arquivos/fonts via `ipcMain.on` — `src/main/index.ts` · `createWindow`
✓ Preload expõe ponte `contextBridge` com apenas operações de arquivos e fontes (fileDataChange, addFile, dragAndDrop), nada de IA/embdings — `src/preload/index.ts` · `api`
✓ Renderer React com antd/jotai que abre arquivos por deep link e associa extensões; lógica é de UI de editor multi-abas — `src/renderer/src/App.tsx` · `doOpenFile`
✓ Árvore de arquivos persistida em IndexedDB (fileTreeIndexeddb), sem busca vetorial ou semântica — `src/renderer/src/store/fileTreeIndexeddb.ts` · `fileTreeIndexeddb`
✓ Utilitário de markdown apenas para conversão/extração de texto do editor — `src/renderer/src/utils/markdown.ts` · `markdown`
✓ Armazenamento local de arquivos no processo principal via fs do Node — `src/main/utils/localFilesStorage.ts` · `onFileDataChange`
✗ Editor de notas sobre BlockSuite e desenhos sobre Tldraw, com store em IndexedDB local — `src/renderer/src/store/blocksuite.ts` · `blocksuiteIndexeddb`

### ripplo/claude-plugin — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: © Ripplo LLC. All rights reserved. Use is subject to Ripplo's [Terms of Service](https://ripplo.ai/terms).  (modelo: Proprietária (© Ripplo LLC, todos os direitos reservados, sujeita aos Termos de Serviço da Ripplo))
- Serve ao zylos: nada
- Já no plano: não

✓ Licença proprietária que restringe o uso aos Termos de Serviço da Ripplo, impedindo reaproveitamento do conteúdo — `LICENSE` · `Ripplo LLC`
✗ A árvore não contém nenhum arquivo de código-fonte (bytes de código: nenhuma); só configs de marketplace, dois SKILL.md, README e LICENSE — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ O repositório é um plugin do Claude Code com skills de review e cover, não uma biblioteca ou implementação de memória/RAG — `.claude-plugin/plugin.json` · `plugin.json`
✗ Única estrutura técnica são skills em Markdown (cover e review), que são prompt/instrução, não mecanismo executável — `skills/review/SKILL.md` · `SKILL.md`
✗ Não há server, índice vetorial, embeddings nem qualquer mecanismo de memória ou RAG no código apresentado — `README.md` · `README.md`

### rishav1305/dbt-toolkit — descartar

- Código: 82 arquivos, 32 KB; linguagens: py 14 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI click unificada com subcomandos audit, coverage e freshness que leem artefatos JSON do dbt (manifest.json, sources.json) — `scripts/cli.py` · `cli`
✓ Parser dos artefatos do dbt que resume manifest, run_results e sources, contando modelos, testes e falhas — `scripts/artifacts.py` · `parse_run_results`
✓ Auditoria proativa do projeto dbt: cobertura de testes, modelos incrementais sem unique_key, chaves sort/dist do Redshift — `scripts/audit.py` · `run_audit`
✓ Banco de padrões de erro dbt/Redshift com regex, diagnóstico e sugestões de correção — `scripts/error_patterns.py` · `match_error`
✓ Config tipado descoberto subindo diretórios até achar dbt_project.yml e .dbt-toolkit/config.yaml, com opções de execução SSH e Docker — `scripts/config.py` · `ToolkitConfig`
✓ Hook de sessão shell que detecta projeto dbt e injeta contexto/resumo em cache na sessão do Claude — `hooks/session-start.sh` · `find_dbt_project`
✓ Cobertura de testes e documentação calculada a partir dos nós do manifest.json — `scripts/coverage.py` · `compute_test_coverage`

### rob--w/proxy-from-env — descartar

- Código: 11 arquivos, 27 KB; linguagens: cjs 2 arq., js 2 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — a semântica de proxy por ambiente em Rust já vem de crates como reqwest (com reqwest-proxy/system-proxy) e não há nada de memória/RAG aqui; no máximo serve como especificação de comportamento para NO_PROXY se o gateway precisar respeitar proxies corporativos.
- Já no plano: não

✓ Função principal que, dado um URL, devolve o proxy correspondente lendo as variáveis http_proxy/https_proxy/all_proxy por protocolo — `index.js` · `getProxyForUrl`
✓ Respeita NO_PROXY com correspondência exata de host, sufixo, porta e curingas (* e .*), retornando '' quando o host deve bypassar o proxy — `index.cjs` · `shouldProxy`
✓ Tabela de portas padrão por esquema (ftp 21, http 80, https 443, ws/wss 80/443) para casar entradas de NO_PROXY sem porta — `index.js` · `DEFAULT_PORTS`
✓ Lê a variável de ambiente indiferente a maiúsculas/minúsculas (testa minúsculas e MAIÚSCULAS) — `index.cjs` · `getEnv`
✓ Se o valor do proxy não tem esquema, assume o esquema do próprio URL pedido (ex.: https://... para HTTPS_PROXY sem esquema) — `index.js` · `getProxyForUrl`
✓ Suite de testes com node:test cobrindo URLs inválidos, prioridade minúscula sobre maiúscula, all_proxy, no_proxy com curingas e diferença entre url.parse e WHATWG URL — `test.js` · `testProxyUrl`
✓ Teste que roda a mesma suíte via require() em vez de import, reescrevendo test.js em tempo de execução — `test-require.cjs` · `replaceSource`

### robvanbakel/gotiny-api — descartar

- Código: 15 arquivos, 8 KB; linguagens: ts 9 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express expõe três rotas: redirecionamento por código, resolução do link original e criação de encurtações — `src/index.ts` · `app.get`
✓ Modelo Mongoose com campos long, code, customCode, lastActive, createdAt e visited — nada de embeddings ou documentos para RAG — `src/mongoose.ts` · `GoTinyObject`
✓ Validação de códigos personalizados (tamanho 4-32, regex de caracteres, checagem de duplicidade via GoTiny.exists) — `src/routes/generateCode.ts` · `customCodeRegex`
✓ Geração de código aleatório de 6 caracteres a partir de alfabeto fixo — `src/utils/getTiny.ts` · `chars`
✓ Extração de URLs de texto por regex, retornando matches como array de strings — `src/utils/urlCheck.ts` · `regex`
✓ Redirecionamento incrementa contador visited e atualiza lastActive no banco — `src/routes/redirectCode.ts` · `updateOne`
✓ Resolução do código devolve o link original em texto puro ou JSON e também incrementa visited — `src/routes/resolveCodeToLink.ts` · `goTinyObject`

### rootly-ai-labs/claude-rootly-plugin — descartar

- Código: 34 arquivos, 4 KB; linguagens: sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de hook consulta a API Rootly via curl com filtro JSON:API de incidentes críticos iniciados, silencioso se token ausente ou rede falha — `scripts/check-active-incidents.sh` · `ROOTLY_URL`
✓ Contagem de incidentes extraída do array data da resposta com jq ou python3 como fallback — `scripts/check-active-incidents.sh` · `COUNT`
✓ Script opcional lê stdin do PostToolUse, extrai tool_input.command e só age se o comando contém git push — `scripts/register-deploy.sh` · `COMMAND`
✓ Registro de deploy faz POST para /v1/deployments com commit_sha, branch e repositório obtidos de comandos git locais — `scripts/register-deploy.sh` · `COMMIT_SHA`
✓ Hook de SessionStart valida o token fazendo ping em /v1/users/me com timeout de 2s e só avisa em 401/403 — `scripts/validate-token.sh` · `HTTP_CODE`
✓ Não há código real além dos 3 scripts shell: skills e agentes são só arquivos Markdown de instrução (17 SKILL.md + 3 agentes) e 34 arquivos no total com ~4 KB — `scripts/validate-token.sh` · `ROOTLY_TOKEN`

### rootly-ai-labs/rootly-claude-plugin — descartar

- Código: 34 arquivos, 4 KB; linguagens: sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Script PostToolUse opcional que registra deployment no Rootly via POST /v1/deployments quando detecta git push no comando da ferramenta — `scripts/register-deploy.sh` · `register-deploy`
✓ Definição de hooks de sessão/PreToolUse em JSON que filtra comandos Bash relevantes — `hooks/hooks.json` · `hooks`
✓ Agentes definidos apenas como prompts markdown (deploy-guardian, incident-investigator, retro-analyst), sem lógica executável — `agents/incident-investigator.md` · `incident-investigator`
✓ Skills como documentação markdown de comandos slash (status, deploy-check, handoff, retro etc.), sem implementação de código — `skills/status/SKILL.md` · `status`
✗ Hook PreToolUse em bash que consulta a API REST do Rootly (JSON:API) para avisar sobre incidentes críticos ativos antes de git commit/push, com timeout curto e silêncio em falha de rede ou ausência de token — `scripts/check-active-incidents.sh` · `check-active-incidents`
✗ Hook SessionStart que valida token de API com ping em /v1/users/me e trata 401/403 como token inválido — `scripts/validate-token.sh` · `validate-token`
✗ Manifesto de plugin do Claude Code para distribuição no marketplace — `.claude-plugin/plugin.json` · `plugin.json`

### rstackjs/rstack-examples — descartar

- Código: 1554 arquivos, 8 KB; linguagens: js 246 arq., ts 231 arq., tsx 204 arq., jsx 28 arq., vue 15 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Exemplos que apenas iniciam servidores de desenvolvimento Rsbuild embutidos em Express/Fastify/HTTPS — `rsbuild/express/server.js` · `startDevServer`
✓ Exemplo de SSR com Express que injeta markup e tags de script/CSS de um manifest JSON em template HTML — `rsbuild/ssr-express-with-manifest/server.js` · `serverRender`
✓ Exemplo de RSC com TanStack Start apenas gera o comando de produção e faz spawn do processo 'srvx' — `rsbuild/tanstack-start-rsc/server.js` · `resolveStartCommand`
✓ Demonstrações de front-end (compras, streaming) sem mecanismo de memória, embedding ou recuperação — `rsbuild/tanstack-start-rsc/src/e-Commerce/components/AddToCartButton.tsx` · `AddToCartButton`
✓ Exemplo trivial de code-splitting com import dinâmico e escrita no DOM — `rspack/code-splitting/index.js` · `render`
✓ Exemplo de DLL/side effects apenas imprimindo módulos importados — `rspack/dll-reference/index.js` · `alpha`
✓ Kit de UI shadcn com button/card/input, sem lógica de agente — `rsbuild/shadcn-ui/src/components/ui/button.tsx` · `Button`

### rust-fuzz/arbitrary — descartar

- Código: 73 arquivos, 56 KB; linguagens: rs 55 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE presentes na raiz e em derive/) — o resumo que diz 'sem arquivo de licença' está errado)
- Serve ao zylos: Nada diretamente. Apenas poderia ser dependência transitória dos testes de fuzzing previstos no item 26.2 (cargo fuzz sobre parser de argumentos, egress etc.), mas isso é uso de crate pronta, não código a assimilar.
- Já no plano: 26.2 (fuzzing com cargo fuzz) já cobre o único ponto de contato; nada em MEMORIA_E_RAG (F22, 34.20) relaciona-se a este código

✓ Define a trait que gera valores estruturados tipados a partir de buffers de bytes crus destinados a fuzzers como AFL ou libFuzzer — `src/lib.rs` · `Arbitrary`
✓ Fornece o tipo central que consome bytes não estruturados e a partir deles constrói valores arbitrários — `src/lib.rs` · `Unstructured`
✓ Procedural macro de derive que gera implementações de arbitrary e arbitrary_take_rest para structs, enums e unions, com contagem recursiva via thread_local — `derive/src/lib.rs` · `derive_arbitrary`
✓ Enum de erros de geração: escolha vazia, dados insuficientes e formato incorreto — `src/error.rs` · `Error`
✓ Guardas contra recursão infinita no cálculo de size_hint com profundidade máxima de 20 — `src/size_hint.rs` · `try_recursion_guard`
✓ Implementações de Arbitrary para tipos de std/alloc/core (Vec, String, BTreeMap, HashMap, net, path etc.) organizadas em módulos — `src/foreign/std/mod.rs` · `collections`
✓ Testes que enumeram exaustivamente buffers de até 10 bytes para verificar que todas as saídas esperadas são geradas — `src/tests.rs` · `assert_generates`

### rust-lang/hashbrown — descartar

- Código: 54 arquivos, 419 KB; linguagens: rs 33 arq., sh 3 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença MIT OR Apache-2.0 (arquivos LICENSE-APACHE e LICENSE-MIT presentes na árvore, apesar do resumo indicar 'sem arquivo de licença'))
- Serve ao zylos: Nada diretamente: o zylos já usa HashMap do std e seu armazenamento (F22) é SQLite + sqlite-vec, não tabelas hash próprias. No máximo seria dependência transitiva de outros crates, nunca um alvo de garimpo.
- Já no plano: não

✓ Implementa HashMap/HashSet/HashTable com sondagem quadrática e busca SIMD, no_std por padrão — `src/lib.rs` · `HashMap`
✓ Seleção de implementação SIMD por arquitetura: SSE2 em x86, NEON em aarch64, LSX em loongarch64, versão genérica como fallback — `src/control/group/mod.rs` · `Group`
✓ Tabela bruta com sequência de sonda triangular e política de crescimento a 87,5% de carga — `src/raw.rs` · `RawTable`
✓ Abstração de alocador com três variantes (nightly allocator_api, allocator-api2 e fallback própria) — `src/alloc.rs` · `Allocator`
✓ Hasher padrão delegando para foldhash, com aviso explícito de não resistência a HashDoS — `src/hasher.rs` · `DefaultHashBuilder`
✓ Trai de equivalência de chave para consultas com tipo emprestado diferente da chave — `src/lib.rs` · `Equivalent`
✓ CI testando múltiplos alvos, incluindo no_std (thumbv6m-none-eabi) via cross e Miri — `ci/run.sh` · `NO_STD`
✗ Iteradores paralelos via rayon para mapas e conjuntos — `src/external_trait_impls/rayon/map.rs` · `RayonHashMap`

### rust-random/getrandom — descartar

- Código: 59 arquivos, 31 KB; linguagens: rs 39 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE presentes))
- Serve ao zylos: Nada diretamente para memória/RAG; no máximo o zylos já o consome indiretamente como dependência transitiva para geração de chaves/IDs aleatórios, sem precisar de garimpo.
- Já no plano: não

✓ Expõe função pública para preencher um buffer com bytes aleatórios do sistema — `src/lib.rs` · `fill`
✓ Preenche buffer MaybeUninit e retorna slice inicializada — `src/lib.rs` · `fill_uninit`
✓ Seleciona backend por plataforma em tempo de compilação (Windows, Apple, WASM, Linux etc.) — `src/backends.rs` · `fill_inner`
✓ Tipo de erro pequeno compatível com no_std com códigos internos e de OS — `src/error.rs` · `Error`
✓ Adaptador do RNG do sistema para a trait rand_core::TryRng — `src/sys_rng.rs` · `SysRng`
✓ Testa backend customizável com implementação própria de RNG (Xoshiro) via símbolo no_mangle — `custom_impl_test/src/lib.rs` · `__getrandom_v03_custom`
✓ Helper interno que gera u32 a partir de fill_uninit — `src/util.rs` · `inner_u32`

### rustcrypto/utils — descartar

- Código: 234 arquivos, 69 KB; linguagens: rs 84 arq.; licença detectada: sem arquivo de licença (modelo: Sem arquivo de licença na raiz; os crates individuais são duplamente licenciados MIT OR Apache-2.0 (LICENSE-APACHE/LICENSE-MIT por crate))
- Serve ao zylos: nada
- Já no plano: não

✓ Buffer de tamanho fixo para processamento de dados em blocos, com posicionamento eager/lazy e serialização — `block-buffer/src/lib.rs` · `BlockBuffer`
✓ Trait de algoritmos de padding de mensagens com implementações PKCS#7, ANSI X9.23, ISO 7816 e ISO 10126 — `block-padding/src/lib.rs` · `Padding`
✓ Movimento condicional em tempo constante sobre inteiros com fallbacks por arquitetura — `cmov/src/lib.rs` · `Cmov`
✓ Análogos em tempo constante de bool/Option e traits de comparação/seleção constantes — `ctutils/src/lib.rs` · `CtOption`
✓ Detecção de features de CPU (x86, aarch64, loongarch64) via macro com armazenamento atômico — `cpufeatures/src/lib.rs` · `InitToken`
✓ Crate para zerar memória sensível (com derive, backends aarch64/x86 e barreira de compilação) — `zeroize/src/lib.rs` · `Zeroize`
✓ Decodificador/encoder de blobs VLQ com deduplicação, usado em vetores de teste — `blobby/src/lib.rs` · `parse_into_vec`
✓ Duplicação em corpo de Galois GF(2^n) para blocos de 64/128/256 bits — `dbl/src/lib.rs` · `Dbl`

### rustls/pki-types — descartar

- Código: 75 arquivos, 132 KB; linguagens: rs 8 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença Apache-2.0 / MIT (arquivos LICENSE-APACHE e LICENSE-MIT))
- Serve ao zylos: Nada diretamente: é infraestrutura de PKI/TLS (certificados, chaves, SNI), não memória, RAG nem qualquer fase do plano. No máximo seria dependência transitiva se o gateway um dia fizer TLS próprio, o que não é o caso.
- Já no plano: não

✓ Define tipos DER para chaves privadas em três formatos (PKCS#1, Sec1, PKCS#8) com detecção de formato inspecionando bytes do SEQUENCE/INTEGER e implementação de Zeroize que apaga material secreto — `src/lib.rs` · `PrivateKeyDer`
✓ Trait genérico de decodificação PEM com iteradores sobre slice, arquivo e io::Read, incluindo filtro por tipo de seção — `src/pem.rs` · `PemObject`
✓ Decodificador base64 próprio com variantes side-channel-safe para dados secretos (branchless) e para dados públicos (tabela) — `src/base64.rs` · `decode_secret`
✓ Validação de nomes DNS conforme RFC1035 (com underscores), comparação e hash ignorando maiúsculas e remoção de ponto final — `src/server_name.rs` · `DnsName`
✓ Constantes de AlgorithmIdentifier codificadas em DER embutido via include_bytes, cobrindo ECDSA, RSA/PSS, Ed25519/Ed448 e ML-DSA pós-quântico — `src/alg_id.rs` · `AlgorithmIdentifier`
✓ Limita tamanho de seção PEM a 256 MB e trata rótulos de seção desconhecidos sem quebrar o iterador — `src/pem.rs` · `MAX_PEM_SECTION_SIZE`
✓ Alvo de fuzzing cobrindo caminhos de leitura PEM por reader e por slice para CertificateDer e PrivateKeyDer — `fuzz/fuzz_targets/pem.rs` · `pem_slice_iter`
✓ Benchmark Criterion de validação de nomes DNS com casos típicos, rejeição de IP e comprimento máximo — `benches/dns_name.rs` · `validate_all`

### rustls/rustls — descartar

- Código: 1072 arquivos, 162 KB; linguagens: rs 136 arq., py 1 arq.; licença detectada: MIT (modelo: MIT (com LICENSE-APACHE e LICENSE-ISC para partes/dependências))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa cliente/servidor TLS com API de conexão e handshake, testada contra a suíte BoGo do BoringSSL — `bogo/src/main.rs` · `Connection`
✓ Servidor TLS configurável com verificador de certificado de cliente, ALPN, tickets TLS 1.3 e early data — `bogo/src/server.rs` · `ServerConfig`
✓ Provedor criptográfico plugável baseado em aws-lc-rs, com suíte FIPS 140-3 e KEM pós-quânticos (ML-KEM) — `rustls-aws-lc-rs/src/lib.rs` · `DEFAULT_PROVIDER`
✓ Provedor criptográfico sem segurança dedicado a fuzzing com libFuzzer sobre a API de servidor — `fuzz/fuzzers/server.rs` · `fuzz_target`
✓ Benchmarks de instrução e memória de handshakes com comparação entre execuções no CI — `ci-bench/src/main.rs` · `RunAll`
✓ CLI de benchmark de throughput, handshake e memória com API Connection e States separadas — `rustls-bench/src/main.rs` · `bench_handshake`
✓ Resolvers de credencial e verificadores implementados sobre traits do provedor, permitindo autenticação mutável e personalizada — `bogo/src/server.rs` · `ServerCredentialResolver`
✗ Exemplos executáveis de cliente e servidor TLS, incluindo variants com mio e 0-RTT — `examples/src/bin/simple-client.rs` · `simple-client`

### rustls/rustls-platform-verifier — descartar

- Código: 90 arquivos, 47 KB; linguagens: rs 9 arq., kt 2 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença Apache-2.0 / MIT (LICENSE-APACHE e LICENSE-MIT presentes; sem arquivo de licença único na raiz))
- Serve ao zylos: Nada diretamente ao escopo do plano; no máximo, se o gateway ou o app desktop Tauri precisarem de TLS client com verificação nativa do SO (Windows em primeiro lugar no F17), seria uma dependência de crates.io pronta, não um código a assimilar.
- Já no plano: não

✓ Extension trait que configura o ClientConfig do rustls com o verificador de certificados da plataforma — `rustls-platform-verifier/src/lib.rs` · `BuilderVerifierExt`
✓ Seleção por cfg da implementação do Verifier por SO (unix/apple/android/windows) — `rustls-platform-verifier/src/verification/mod.rs` · `Verifier`
✓ Verificador Android que chama via JNI a classe Kotlin org.rustls.platformverifier.CertificateVerifier para validar cadeia, EKU, OCSP e revogação — `rustls-platform-verifier/src/verification/android.rs` · `verify_certificate`
✓ Verificador Apple usando SecTrust/SecPolicy do security-framework, com suporte a roots extras e data de verificação — `rustls-platform-verifier/src/verification/apple.rs` · `new_with_extra_roots`
✓ Inicialização JNI no Android com armazenamento global de JVM/context/class-loader — `rustls-platform-verifier/src/android.rs` · `init_with_env`
✓ Testes de verificação com certificados reais e mocks de OCSP (revogado, EKU errado, etc.) — `rustls-platform-verifier/src/tests/verification_real_world/mod.rs` · `Verifier`
✗ Crate-shim Android sem código Rust, apenas sincronização de versão SemVer entre Cargo e Gradle via repositório Maven local — `android-release-support/src/lib.rs` · `GlobalStorage`

### rustls/webpki — descartar

- Código: 322 arquivos, 121 KB; linguagens: rs 25 arq., py 1 arq.; licença detectada: LICENSE: Except as otherwise noted, this project is licensed under the following (ISC-style) terms: (modelo: ISC-style (LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca no_std de validação de certificados X.509 que exporta EndEntityCert, Cert e opções de revogação — `src/lib.rs` · `EndEntityCert`
✓ Verificação de revogação via CRL com builder configurável de profundidade, política de status desconhecido e expiração — `src/crl/mod.rs` · `RevocationOptionsBuilder`
✓ Verificação de restrições de nome (permitted/excluded subtrees) sobre GeneralName com orçamento de comparações — `src/subject_name/mod.rs` · `check_name_constraints`
✓ Parser de certificado X.509 que extrai serial, validade, SPKI, key usage, EKU, name constraints e SAN — `src/cert.rs` · `Cert`
✓ Parser DER próprio com iterador tipado e leitura de tag/limites de comprimento — `src/der.rs` · `DerIterator`
✓ Testes de verificação de assinatura sobre dados de teste do Chromium (ECDSA, RSA PKCS1/PSS) — `src/alg_tests.rs` · `test_verify_signed_data`
✓ Backend de algoritmos de assinatura sobre rustls_aws_lc_rs (ECDSA, Ed25519, RSA) — `src/aws_lc_rs_algs.rs` · `SUPPORTED_ALGORITHMS_IN_TESTS`

### ryancodrai/turbovec — descartar

- Código: 884 arquivos, 378 KB; linguagens: py 133 arq., sh 27 arq., rs 18 arq., c 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: é um motor ANN quantizado independente com binding Python, enquanto o F22 do plano já define embeddings locais ONNX (fastembed) e índice vetorial sqlite-vec com busca híbrida BM25. No máximo serve como referência de engenharia (validação de entrada, gates de changelog e de pisos de dependência no CI), não como código reaproveitável.
- Já no plano: F22 (22.1 embeddings ONNX, 22.2 índice vetorial sqlite-vec, 22.3 busca híbrida); engenharia de CI parcialmente coberta por 13.9 e 35.11

✓ Implementa índice de busca vetorial com compressão TurboQuant de 2-4 bits por coordenada, com busca concorrente via `&self` e caches inicializados com `OnceLock` — `turbovec/src/lib.rs` · `TurboQuantIndex`
✓ Binding Python com pyo3/numpy que corrige bypass de filtro de máscara lendo bytes de bool numpy como u8 (evita UB de `&bool`) — `turbovec-python/src/lib.rs` · `mask_bytes`
✓ Validação de entradas rejeitando NaN/Inf/magnitude excessiva antes de codificar, retornando posição do valor inválido — `turbovec/src/lib.rs` · `first_invalid_coord`
✓ Mapeamento de IDs externos para busca de associação (contains/remove) tratando valores fora do u64 — `turbovec-python/src/lib.rs` · `extract_membership_id`
✓ Persistência de índice em formato `.tv` com serialização única via to_bytes/from_bytes usada também no pickle — `turbovec-python/src/lib.rs` · `reduce_via_bytes`
✓ Gate de CI que falha PRs que mudam superfície pública sem entrada no CHANGELOG, com parser de comentários/strings/literais de Rust — `.github/scripts/changelog_gate.py` · `strip_literals`
✓ CI que testa os pisos de dependências declarados nos extras do pyproject convertendo >= em pins exatos — `.github/scripts/dep_floors.py` · `main`
✓ Benchmarks comparativos contra FAISS com métrica de média harmônica ponderada e veredito win/fail por operação — `benchmarks/whm.py` · `whm`

### saiakhil066/cortex-ai-super-rag — descartar

- Código: 41 arquivos, 84 KB; linguagens: py 15 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: as técnicas (RRF, CRAG, GraphRAG leve, eval com judge) já estão cobertas pelo F22 do plano com arquitetura melhor (ONNX local, sqlite-vec, busca híbrida). Só a ideia de detectar drift de embeddings no reindexador (22.8) e o esquema de golden set JSONL para o conjunto de avaliação (22.6) são micro-inspirações.
- Já no plano: F22 (22.1–22.8), parcialmente 34.7 e 34.20

✓ App monolítico Streamlit que carrega CrossEncoder via sentence_transformers e embeddings Ollama, com UI de chat e fontes — `app.py` · `load_reranker`
✓ Pipeline avançado de RAG com reescrita de pergunta, RAG-Fusion com RRF e grading CRAG, tudo como funções puras degradáveis — `utils/advanced_rag.py` · `reciprocal_rank_fusion`
✓ GraphRAG leve por coocorrência de entidades (NER heurístico com regex e networkx) ligando entidades a chunks — `utils/build_graph.py` · `build_knowledge_graph`
✓ Indexação resumível de documentos em FAISS com manifest por coleção e checkpoint a cada N arquivos — `eval/run_eval.py` · `ingest`
✓ Harness de avaliação com hit rate, MRR, acurácia por LLM judge e faithfulness por configuração de retrieval — `eval/metrics.py` · `summarize_retrieval`
✓ Análise estrita de respostas: detecção de recusa por regex e verificação numérica com tolerância de 2% — `eval/analyze_answers.py` · `numeric_match`
✓ Contextual Retrieval estilo Anthropic inserindo sentença situante no chunk antes de embutir, com teto configurável — `utils/doc_handler.py` · `_apply_contextual_retrieval`
✓ Detecção de drift de embeddings comparando vetores armazenados com novas embeddings antes de usar coleção antiga — `utils/doc_handler.py` · `load_collection_into_session`

### salonyranjan/zenithrag — descartar

- Código: 3998 arquivos, 113 KB; linguagens: py 2703 arq., h 384 arq., ps1 2 arq., sh 2 arq., c 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F22 (22.1 a 22.8 cobrem embeddings locais, índice vetorial, busca híbrida, fatiamento, reindexação incremental)

✓ Aplicação Flask com apenas três rotas (/upload, /query, /clear) que ingere PDF/TXT, divide com RecursiveCharacterTextSplitter e consulta LLM; é um tutorial de RAG, não mecanismo novo — `app/main.py` · `process_document`
✓ Índice vetorial local em FAISS inicializado a partir de caminho fixo em D:\, sem busca híbrida, sem reindexação incremental e sem metadados estruturados — `app/main.py` · `ZenithVectorStore`
✓ Camada de LLM dedicada com histórico de conversa que pode ser limpo, sobre o vector store; sem gateway, sem tenants, sem governança — `app/services/llm_service.py` · `LLMService`
✓ Código real mas mínimo: config do app e modelo do vector store são os únicos módulos próprios além de main.py — `app/models/vector_store.py` · `ZenithVectorStore`
✓ Sincronização do arquivo original para S3 (região de Estocolmo) antes de indexar; funcionalidade de storage externo sem relação com memória local — `app/services/storage_service.py` · `S3Storage`
✓ bootstrap_environment baixa segredos (.env) de um ID fixo do Google Drive via gdown — antipadrão de segurança que o zylos não pode aproveitar — `app/main.py` · `bootstrap_environment`
✓ A maior parte da árvore é dependência vendorizada: huggingface_hub, sentence_transformers, langchain_huggingface e até headers de OpenSSL/lzma do venv, não código do projeto — `external_lib/huggingface_hub/inference/_mcp/agent.py` · `Agent`
✓ Camadas de ingestão são apenas loaders padrão do LangChain (PyPDFLoader/TextLoader), sem fatiamento estrutural por títulos/parágrafos como o F22.4 — `app/main.py` · `RecursiveCharacterTextSplitter`

### samitugal/knowledgegraphqa-langgraph — descartar

- Código: 56 arquivos, 13 KB; linguagens: py 37 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Orquestra um grafo LangGraph com nós roteados condicionalmente (roteador, geração de grafo, execução de Cypher, busca web) — `src/graph.py` · `decide_to_generate`
✓ Define o estado do grafo como TypedDict com campos question, generation, is_relevant e operation_type — `src/state_model.py` · `GraphState`
✓ Modelos de saída pydantic para consultas Cypher e roteamento de operações — `src/output_models.py` · `CypherQueryList`
✓ Roteador decide entre gerar grafo de conhecimento e responder pergunta, via enum de tipos de operação — `src/output_models.py` · `OperationType`
✓ Endpoint FastAPI que apaga o banco e injeta consultas Cypher geradas por LLM — `src/server.py` · `generate_response`
✓ Carrega dataset SQuAD do Kaggle e concatena contextos e perguntas/respostas — `src/ContentProvider/content_provider.py` · `ContentProvider`
✓ UI Streamlit que invoca o grafo e exibe resultado ou visualização do grafo em HTML — `src/ui.py` · `main`
✓ Pipeline de LLM instanciado a partir de arquivos de configuração YAML (OpenAI/Bedrock) — `src/LLM/Pipeline.py` · `Pipeline`

### samitugal/langgraph-nl2kg — descartar

- Código: 56 arquivos, 13 KB; linguagens: py 37 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: F22 (22.1–22.8) e 34.20 já cobrem memória/RAG local em Rust; nada deste repositório é reaproveitável

✓ Pipeline LangGraph com roteador que decide entre gerar grafo de conhecimento e responder pergunta, em Python — `src/graph.py` · `decide_to_generate`
✓ Nós de geração de Cypher executados em banco de grafos Neo4j configurável via YAML — `src/Nodes/execute_cypher_query_node.py` · `execute_cypher_query_node`
✓ Modelos de saída Pydantic para consultas Cypher e roteamento de operação — `src/output_models.py` · `CypherQueryList`
✓ Servidor FastAPI com endpoint único que apaga e recria o grafo inteiro a cada chamada (flush_all) — `src/server.py` · `generate_response`
✓ Conteúdo de exemplo vem de dataset Kaggle (SQuAD dev-v1.1.json), não de memória persistente de usuário — `src/ContentProvider/content_provider.py` · `ContentProvider`
✓ UI Streamlit simples para invocar o grafo — `src/ui.py` · `main`
✓ Verificação de sanidade do grafo gerado antes de visualizar — `src/Nodes/graph_db_sanity_check_node.py` · `graph_db_sanity_check_node`

### samlewis0602/obsidian-custom-js — descartar

- Código: 17 arquivos, 16 KB; linguagens: ts 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Avalia arquivos .js do vault com debuggableEval e expõe as classes em window.customJS — `main.ts` · `evalFile`
✓ Recarrega os scripts quando um arquivo do vault é modificado — `main.ts` · `reloadIfNeeded`
✓ Executa scripts de startup definidos nas configurações ao carregar o layout — `main.ts` · `invokeScript`
✓ Registra scripts invocáveis como comandos do Obsidian com hotkey — `main.ts` · `registerInvocableScript`
✓ Chama deconstructors das classes carregadas ao descarregar o plugin ou recarregar — `main.ts` · `deconstructLoadedFiles`
✓ Exposição global via window.cJS que aguarda estado _ready e devolve módulo por nome — `main.ts` · `CustomJS`
✓ Configuração por arquivos individuais ou pasta inteira de scripts, com aba de settings — `main.ts` · `CustomJSSettingsTab`
✓ Bundle rollup para CJS com external obsidian e banner gerado — `rollup.config.js` · `cfg`

### overthelex/ua-statute-retrieval — indisponível

repositório inexistente ou privado

### reneemgagnon/pearl_llm_memory — indisponível

repositório inexistente ou privado
